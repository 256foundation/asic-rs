use std::time::Duration;

use anyhow::{Context, Result, ensure};
use asic_rs_core::{
    data::{
        collector::{DataCollector, DataExtensions, DataField},
        firmware::{FirmwareImage, FirmwareStats, FirmwareUpdate, miners_tools},
    },
    traits::miner::{APIClient, GetMinerData},
};
use jiff::civil::Date;
use reqwest::{Client, StatusCode, Url, header};
use semver::Version;

use crate::firmware::microbt;

use super::{
    package::{CONTAINER_BYTES, supports_platform},
    update::{MAX_PACKAGE_SIZE, inspect_firmware, platform_version},
};

fn model_key(model: &str) -> String {
    let key = miners_tools::model_key(model);
    match key.rsplit_once('v') {
        Some((family, revision)) if revision.bytes().any(|byte| byte.is_ascii_digit()) => {
            family.to_owned()
        }
        _ => key,
    }
}

fn firmware_version(value: &str) -> Option<Version> {
    let (date, build) = value.split_once('.')?;
    if date.len() != 8 {
        return None;
    }
    Date::new(
        date.get(..4)?.parse().ok()?,
        date.get(4..6)?.parse().ok()?,
        date.get(6..)?.parse().ok()?,
    )
    .ok()?;
    let build = build.split('.').next()?.parse().ok()?;
    Some(Version::new(date.parse().ok()?, build, 0))
}

fn release_version(filename: &str) -> Option<Version> {
    let name = filename.to_ascii_lowercase();
    let name = name.strip_prefix("whatsminer-")?.strip_suffix(".bin")?;
    let (_, release) = name.rsplit_once('-')?;
    (release.matches('.').count() == 1)
        .then(|| firmware_version(release))
        .flatten()
}

pub(in crate::backends) struct Release {
    filename: String,
    url: Url,
    size: usize,
    digest: Digest,
}

enum Digest {
    Sha256(String),
    S3Md5(String),
}

async fn official_release(
    client: &Client,
    model: &str,
    platform: &str,
    generation: Option<u8>,
) -> Result<Option<(Version, Release)>> {
    let mut candidates: Vec<_> = microbt::firmware_list(client, model)
        .await?
        .into_iter()
        .filter_map(|artifact| Some((release_version(&artifact.filename)?, artifact)))
        .collect();
    candidates.sort_by(|(left, _), (right, _)| right.cmp(left));
    for (version, microbt::Artifact { filename, url }) in candidates {
        let (header, size, etag) = bundle_header(client, &url).await?;
        // The official catalog omits the release line. Require an exact
        // descriptor generation, with unversioned members on the legacy line.
        if !supports_platform(&header, size, platform, Some(generation.unwrap_or(0)))? {
            continue;
        }
        let Some(md5) = etag.as_deref().and_then(microbt::s3_md5) else {
            continue;
        };
        return Ok(Some((
            version,
            Release {
                filename,
                url,
                size,
                digest: Digest::S3Md5(md5.to_owned()),
            },
        )));
    }
    Ok(None)
}

fn release_paths(page: &str) -> impl Iterator<Item = (&str, &str)> {
    page.split("href=\"")
        .filter_map(|link| link.split_once('"').map(|(path, _)| path))
        .filter_map(|path| {
            // Platform-specific attachments are standalone payloads. The stock
            // RPC uploaders require a bundle so they can select the right member.
            let relative = path.strip_prefix("/downloads/whatsminer/firmware/any/")?;
            let (_, filename) = relative.split_once('/')?;
            Some((filename, path))
        })
}

pub(in crate::backends) async fn check(
    miner: &dyn GetMinerData,
    client: &dyn APIClient,
    model: &str,
) -> Result<(FirmwareStats, Option<Release>)> {
    let installed = DataCollector::new_with_client(miner, client)
        .collect(&[DataField::ControlBoardVersion, DataField::FirmwareVersion])
        .await;
    let platform = miner
        .parse_control_board_version(&installed)
        .filter(|board| board.known)
        .context("Unknown WhatsMiner control board")?
        .name
        .to_ascii_lowercase();
    let installed_version = installed
        .extract::<String>(DataField::FirmwareVersion)
        .context("Unknown installed WhatsMiner firmware version")?;
    let generation = platform_version(&platform, "", &installed_version);
    let channel = installed_version
        .split('.')
        .nth(2)
        .map(str::to_ascii_lowercase);
    let channel = match channel.as_deref() {
        Some("rel" | "rel1") => "rel",
        Some("rel2") => "rel2",
        _ => anyhow::bail!("Unknown WhatsMiner firmware release line"),
    };
    let mut stats = FirmwareStats {
        current_version: firmware_version(&installed_version),
        ..FirmwareStats::default()
    };
    let client = Client::builder()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(20))
        .build()?;
    let model = model_key(model);
    let release = match official_release(&client, &model, &platform, generation).await {
        Ok(release) => release,
        Err(error) => {
            tracing::debug!(%error, "WhatsMiner official firmware lookup failed");
            None
        }
    };
    let release = match release {
        Some(release) => Some(release),
        None => mirror_release(&client, &model, channel, &platform, generation).await?,
    };
    if let Some((version, release)) = release {
        stats.latest_version = Some(version);
        stats.firmware = Some(FirmwareUpdate::Remote(release.url.to_string()));
        return Ok((stats, Some(release)));
    }
    Ok((stats, None))
}

async fn mirror_release(
    client: &Client,
    model: &str,
    channel: &str,
    platform: &str,
    generation: Option<u8>,
) -> Result<Option<(Version, Release)>> {
    let Some((slug, artifacts)) = miners_tools::firmware_list("whatsminer", model).await? else {
        return Ok(None);
    };
    // The release pages supply the channel and attachment paths missing from the API.
    let base = Url::parse(&format!("https://{}", miners_tools::HOST))?;
    let response = client
        .get(base.join(&format!("/en/whatsminer/{slug}/{channel}/"))?)
        .send()
        .await?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    let page = response.error_for_status()?.text().await?;
    let paths: std::collections::HashMap<_, _> = release_paths(&page).collect();
    let mut candidates: Vec<_> = artifacts
        .into_iter()
        .filter_map(|artifact| {
            let path = *paths.get(artifact.filename.as_str())?;
            let version = release_version(&artifact.filename)?;
            let url = base.join(path).ok()?;
            Some((version, artifact, url))
        })
        .collect();
    candidates.sort_by(|(left, ..), (right, ..)| right.cmp(left));
    for (version, artifact, url) in candidates {
        let (header, size, _) = bundle_header(client, &url).await?;
        ensure!(
            artifact.size.is_none_or(|expected| size == expected),
            "WhatsMiner firmware size does not match the catalog"
        );
        if supports_platform(&header, size, platform, generation)? {
            return Ok(Some((
                version,
                Release {
                    filename: artifact.filename,
                    url,
                    size,
                    digest: Digest::Sha256(artifact.id),
                },
            )));
        }
    }
    Ok(None)
}

async fn bundle_header(client: &Client, url: &Url) -> Result<(Vec<u8>, usize, Option<String>)> {
    let end = CONTAINER_BYTES - 1;
    let mut response = client
        .get(url.clone())
        .header(header::RANGE, format!("bytes=0-{end}"))
        .send()
        .await?
        .error_for_status()?;
    ensure!(
        response.status() == StatusCode::PARTIAL_CONTENT,
        "Expected a partial WhatsMiner firmware response"
    );
    let size: usize = response
        .headers()
        .get(header::CONTENT_RANGE)
        .and_then(|range| range.to_str().ok())
        .and_then(|range| range.strip_prefix(&format!("bytes 0-{end}/")))
        .context("Unexpected WhatsMiner firmware byte range")?
        .parse()?;
    let etag = response
        .headers()
        .get(header::ETAG)
        .and_then(|tag| tag.to_str().ok())
        .map(str::to_owned);
    let mut header = Vec::with_capacity(CONTAINER_BYTES);
    while let Some(chunk) = response.chunk().await? {
        ensure!(
            chunk.len() <= CONTAINER_BYTES - header.len(),
            "WhatsMiner firmware header exceeds the requested range"
        );
        header.extend_from_slice(&chunk);
    }
    ensure!(
        header.len() == CONTAINER_BYTES,
        "Truncated WhatsMiner firmware header"
    );
    Ok((header, size, etag))
}

pub(in crate::backends) async fn download(release: Release) -> Result<FirmwareImage> {
    let Release {
        filename,
        url,
        size,
        digest,
    } = release;
    let (algorithm, hash) = match &digest {
        Digest::Sha256(hash) => {
            ensure!(
                hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit()),
                "WhatsMiner firmware has no published SHA-256 digest"
            );
            ("sha256", hash)
        }
        Digest::S3Md5(hash) => ("s3-md5", hash),
    };
    let key = format!("{url}#{algorithm}={hash}&size={size}");
    FirmwareImage::cached_download(&key, async {
        let image = FirmwareImage::download_https(url, filename, size.min(MAX_PACKAGE_SIZE))
            .await
            .context("Could not download WhatsMiner firmware")?;
        ensure!(
            size == image.bytes.len(),
            "WhatsMiner firmware download does not match the expected size"
        );
        let inspection = inspect_firmware(&image.bytes)?;
        ensure!(
            match digest {
                Digest::Sha256(hash) => inspection.sha256.eq_ignore_ascii_case(&hash),
                Digest::S3Md5(hash) =>
                    format!("{:x}", md5::compute(&image.bytes)).eq_ignore_ascii_case(&hash),
            },
            "WhatsMiner firmware does not match the expected digest"
        );
        ensure!(
            !inspection.members.is_empty(),
            "Automatic WhatsMiner updates require a combined bundle"
        );
        Ok(image)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use asic_rs_core::{
        data::command::MinerCommand, test::api::MockAPIClient, traits::miner::Miner,
    };
    use asic_rs_makes_whatsminer::models::WhatsMinerModel;
    use serde_json::json;

    use crate::backends::{WhatsMinerV1, WhatsMinerV2, WhatsMinerV3};

    #[tokio::test]
    async fn all_backends_require_the_reported_board_before_catalog_lookup() {
        let ip = "127.0.0.1".parse().unwrap();
        let model = WhatsMinerModel::M30SVH30;
        let cases: [(Box<dyn Miner>, Vec<_>); 3] = [
            (
                Box::new(WhatsMinerV1::new(ip, model.clone())),
                vec![
                    (
                        "summary",
                        json!({"SUMMARY": [{"CB Platform": "ALLWINNER_H3"}]}),
                    ),
                    (
                        "get_version",
                        json!({"Msg": {"fw_ver": "20241108.23.UNKNOWN"}}),
                    ),
                ],
            ),
            (
                Box::new(WhatsMinerV2::new(ip, model.clone())),
                vec![(
                    "get_version",
                    json!({"Msg": {"platform": "H6OS", "fw_ver": "20241108.23.UNKNOWN"}}),
                )],
            ),
            (
                Box::new(WhatsMinerV3::new(ip, model)),
                vec![(
                    "get.device.info",
                    json!({"msg": {"system": {"platform": "H616", "fwversion": "20241108.23.UNKNOWN"}}}),
                )],
            ),
        ];
        for (miner, responses) in cases {
            let missing = miner
                .check_firmware_update_with_client(&MockAPIClient::new(Default::default()))
                .await
                .unwrap_err();
            assert_eq!(missing.to_string(), "Unknown WhatsMiner control board");
            let client = MockAPIClient::new(
                responses
                    .into_iter()
                    .map(|(command, response)| {
                        (
                            MinerCommand::RPC {
                                command,
                                parameters: None,
                            },
                            response,
                        )
                    })
                    .collect(),
            );
            let detected = miner
                .check_firmware_update_with_client(&client)
                .await
                .unwrap_err();
            assert_eq!(
                detected.to_string(),
                "Unknown WhatsMiner firmware release line"
            );
        }
    }

    #[test]
    fn maps_model_revision_and_excludes_standalone_downloads() {
        assert_eq!(model_key("M30SPlusPlusVE30"), "m30splusplus");
        assert_eq!(model_key("M50V10"), "m50");
        assert_eq!(
            release_version("Whatsminer-all-20260416.14.bin"),
            Some(Version::new(20260416, 14, 0))
        );
        assert!(release_version("Whatsminer-all-20231213.17.NeedUpgradeAgain.bin").is_none());
        assert!(firmware_version("20260431.18.REL").is_none());
        let page = r#"<a href="/downloads/whatsminer/firmware/any/all/Whatsminer-all-20260416.14.bin"></a>
            <a href="/downloads/whatsminer/firmware/h616/m3x/whatsminer-M3x-ALL-h616-20250811.18.bin"></a>"#;
        assert_eq!(release_paths(page).count(), 1);
    }
}
