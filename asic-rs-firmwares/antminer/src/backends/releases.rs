use anyhow::{Context, Result, ensure};
use asic_rs_core::{
    data::{
        collector::{DataCollector, DataField},
        firmware::{
            FirmwareImage, FirmwareStats, FirmwareUpdate,
            miners_tools::{self, Artifact},
        },
    },
    traits::miner::{
        APIClient, GetControlBoardVersion, GetDeviceInfo, GetFirmwareVersion, MinerInterface,
    },
};
use jiff::civil::Date;
use semver::Version;

use crate::firmware::parse_version_date;

fn date_version(date: &str) -> Option<Version> {
    let date = Date::new(
        date.get(..4)?.parse().ok()?,
        date.get(4..6)?.parse().ok()?,
        date.get(6..8)?.parse().ok()?,
    )
    .ok()?;
    Some(Version::new(
        date.year() as u64,
        date.month() as u64,
        date.day() as u64,
    ))
}

fn installed_version(value: &str) -> Option<Version> {
    parse_version_date(value).or_else(|| {
        // Current stock firmware can report FR-1.12(251009-S21).
        let (_, build) = value.split_once('(')?;
        let (date, _) = build.split_once('-')?;
        match date.len() {
            6 => date_version(&format!("20{date}")),
            8 => date_version(date),
            _ => None,
        }
    })
}

fn release_build(filename: &str, model: &str, board: Option<&str>) -> Option<(Version, u64)> {
    let name = filename.to_ascii_lowercase();
    let name = name.strip_prefix("antminer-")?;
    let (product, stamp) = if let Some(name) = name.strip_suffix(".bmu") {
        name.split_once("-release-")?
    } else {
        let name = name.strip_suffix(".tar.gz")?;
        if let Some(release) = name.split_once("-user-release-") {
            release
        } else {
            let (product, build) = name.split_once("-xilinx-")?;
            if board != Some("Xilinx") || !build.ends_with("-sig") {
                return None;
            }
            (product, build.split_once('-')?.0)
        }
    };
    let mut product = product.trim_end_matches('.');
    if let Some((base, suffix)) = product.rsplit_once('-') {
        match suffix {
            "merge" => product = base,
            "aml" | "cv" | "xilinx" | "bbb" => {
                let expected = match suffix {
                    "aml" => "AMLogic",
                    "cv" => "CVITek",
                    "xilinx" => "Xilinx",
                    _ => "BeagleBoneBlack",
                };
                if board != Some(expected) {
                    return None;
                }
                product = base;
            }
            _ => {}
        }
    }
    let product = miners_tools::model_key(product);
    let product = product
        .strip_suffix("hyd")
        .map(|base| format!("{base}hydro"))
        .unwrap_or(product);
    if product != model && !(product == "ks5pro" && model == "ks5" && name.starts_with("ks5&pro-"))
    {
        return None;
    }
    let (stamp, _) = stamp.split_once('_').unwrap_or((stamp, ""));
    if !matches!(stamp.len(), 8 | 12 | 14) || !stamp.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    Some((date_version(stamp)?, format!("{stamp:0<14}").parse().ok()?))
}

pub(super) async fn check(
    miner: &(impl MinerInterface + GetFirmwareVersion + GetControlBoardVersion + GetDeviceInfo),
    client: &dyn APIClient,
) -> Result<(FirmwareStats, Option<Artifact>)> {
    let data = DataCollector::new_with_client(miner, client)
        .collect(&[DataField::FirmwareVersion, DataField::ControlBoardVersion])
        .await;
    let current_version = miner
        .parse_firmware_version(&data)
        .as_deref()
        .and_then(installed_version);
    let board = miner.parse_control_board_version(&data);
    let model = miners_tools::model_key(&miner.get_device_info().model);
    let Some((_, releases)) = miners_tools::firmware_list("bitmain", &model).await? else {
        return Ok((
            FirmwareStats {
                current_version,
                ..FirmwareStats::default()
            },
            None,
        ));
    };
    let mut releases = releases
        .into_iter()
        .filter_map(|artifact| {
            release_build(
                &artifact.filename,
                &model,
                board.as_ref().map(|board| board.name.as_str()),
            )
            .map(|(version, stamp)| (stamp, version, artifact))
        })
        .collect::<Vec<_>>();
    releases.sort_unstable_by_key(|(stamp, _, _)| *stamp);
    let (latest_version, artifact) = match releases.pop() {
        Some((stamp, version, artifact)) => {
            ensure!(
                !releases
                    .last()
                    .is_some_and(|(other_stamp, _, other)| *other_stamp == stamp
                        && other.filename != artifact.filename),
                "Multiple Antminer firmware images match this build"
            );
            (Some(version), Some(artifact))
        }
        None => (None, None),
    };
    let firmware = artifact
        .as_ref()
        .map(|artifact| {
            artifact
                .url()
                .map(|url| FirmwareUpdate::Remote(url.to_string()))
        })
        .transpose()?;
    Ok((
        FirmwareStats {
            current_version,
            latest_version,
            firmware,
        },
        artifact,
    ))
}

pub(super) async fn download(artifact: Artifact) -> Result<FirmwareImage> {
    const MAX_BYTES: usize = 512 * 1024 * 1024;
    let url = artifact.url()?;
    let key = format!("{url}#size={:?}", artifact.size);
    FirmwareImage::cached_download(&key, async {
        let max_bytes = artifact.size.unwrap_or(MAX_BYTES).min(MAX_BYTES);
        let image = FirmwareImage::download_https(url, artifact.filename, max_bytes)
            .await
            .context("Could not download Antminer firmware from Miners Tools")?;
        ensure!(
            artifact.size.is_none_or(|size| size == image.bytes.len()),
            "Antminer firmware download does not match the catalog size"
        );
        let name = image.filename.to_ascii_lowercase();
        let valid = if name.ends_with(".tar.gz") {
            image.bytes.starts_with(&[0x1f, 0x8b, 0x08])
        } else if name.contains("-merge-release-") {
            image.bytes.starts_with(&[0xab; 4])
        } else {
            image.bytes.starts_with(&[0xab; 4]) || image.bytes.starts_with(&[0x26, 0x01])
        };
        ensure!(valid, "Unexpected Antminer firmware image format");
        Ok(image)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_build_date_and_control_board() {
        assert_eq!(
            installed_version("FR-1.12(251009-S21)"),
            Some(Version::new(2025, 10, 9))
        );
        let aml = "Antminer-S21-AML-release-202407111638.bmu";
        assert!(release_build(aml, "s21", Some("Xilinx")).is_none());
        assert!(release_build(aml, "s21", None).is_none());
        assert_eq!(
            release_build(aml, "s21", Some("AMLogic")).map(|(version, _)| version),
            Some(Version::new(2024, 7, 11))
        );
        assert!(
            release_build(
                "Antminer-S21-XP-Hyd.-release-202410111643.bmu",
                "s21xphydro",
                None
            )
            .is_some()
        );
        assert!(
            release_build(
                "Antminer-S19-Pro-merge-release-20221226124238.bmu",
                "s19pro",
                None
            )
            .is_some()
        );
        assert!(
            release_build(
                "Antminer-S9-xilinx-201907311618-autofreq-user-Update2UBI-NF-sig.tar.gz",
                "s9",
                Some("Xilinx")
            )
            .is_some()
        );
        assert!(
            release_build(
                "Antminer-S19-Pro-sd2nand-cvctrl-202303111402.tar.gz",
                "s19pro",
                None
            )
            .is_none()
        );
    }
}
