use std::{future::Future, time::Duration};

use anyhow::{Context, bail, ensure};
use asic_rs_core::{
    data::{
        command::MinerCommand,
        device::DeviceInfo,
        firmware::{FirmwareImage, FirmwareStats, FirmwareUpdate},
    },
    traits::miner::APIClient,
};
use asic_rs_makes_antminer::hardware::AntMinerControlBoard;
use asic_rs_makes_epic::hardware::EPicControlBoard;
use asic_rs_makes_volcminer::make::VolcMinerMake;
use semver::Version;
use serde_json::Value;
use tokio::{sync::Mutex, time::Instant};

use super::web::PowerPlayWebAPI;

const UMC: &str = "powerplay-antminer";
const STOCK: &str = "umcos-antminer";
const WHATSMINER: &str = "powerplay-whatsminer";
const BLOCKMINER: &str = "powerplay-blockminer";
const RELEASE_TTL: Duration = Duration::from_secs(5 * 60);
const FAILURE_TTL: Duration = Duration::from_secs(60);

struct CachedRelease {
    result: Result<Value, String>,
    expires_at: Instant,
}

#[derive(Default)]
struct ReleaseCache {
    umc: Mutex<Option<CachedRelease>>,
    stock: Mutex<Option<CachedRelease>>,
    whatsminer: Mutex<Option<CachedRelease>>,
    blockminer: Mutex<Option<CachedRelease>>,
}

static RELEASE_CACHE: ReleaseCache = ReleaseCache {
    umc: Mutex::const_new(None),
    stock: Mutex::const_new(None),
    whatsminer: Mutex::const_new(None),
    blockminer: Mutex::const_new(None),
};

impl ReleaseCache {
    async fn get<F, Fut>(&self, repository: &str, fetch: F) -> anyhow::Result<Value>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = anyhow::Result<Value>>,
    {
        let entry = match repository {
            UMC => &self.umc,
            STOCK => &self.stock,
            WHATSMINER => &self.whatsminer,
            BLOCKMINER => &self.blockminer,
            _ => bail!("Unknown ePIC release repository {repository:?}"),
        };
        // Hold only this repository's lock across the request. Concurrent callers
        // share its result; the other repository can refresh independently.
        let mut entry = entry.lock().await;
        if let Some(cached) = entry.as_ref()
            && Instant::now() < cached.expires_at
        {
            return cached.result.clone().map_err(anyhow::Error::msg);
        }

        let result = fetch().await.and_then(|release| {
            // Validate before caching, so malformed release data backs off too.
            stats(&release, None)?;
            Ok(release)
        });
        let ttl = if result.is_ok() {
            RELEASE_TTL
        } else {
            FAILURE_TTL
        };
        let result = result.map_err(|error| format!("{error:#}"));
        *entry = Some(CachedRelease {
            result: result.clone(),
            expires_at: Instant::now() + ttl,
        });
        result.map_err(anyhow::Error::msg)
    }
}

#[derive(Debug, PartialEq, Eq)]
enum ControlBoard {
    Umc,
    Stock(AntMinerControlBoard),
}

fn control_board(
    platform: Option<&str>,
    cpu: Option<&str>,
    make: &str,
) -> anyhow::Result<ControlBoard> {
    if let Some(platform) = platform.filter(|s| !s.trim().is_empty()) {
        if EPicControlBoard::parse(platform).is_some() {
            return Ok(ControlBoard::Umc);
        }
        return AntMinerControlBoard::parse(platform)
            .map(ControlBoard::Stock)
            .with_context(|| {
                format!("No ePIC release repository for control board platform {platform:?}")
            });
    }

    // Older firmware reports only cpuHardware. Do not use the telemetry
    // parser's default-to-UMC fallback when selecting a release family.
    let cpu = cpu.unwrap_or_default().to_ascii_uppercase();
    // Legacy VolcMiner firmware omits platform and shares the Xilinx CPU label
    // with AntMiner boards, but cannot use the AntMiner release family.
    if cpu.contains("XILINX") && make == VolcMinerMake::default().to_string() {
        bail!("No ePIC release repository for legacy VolcMiner Xilinx control boards");
    }
    if cpu.contains("STM32") {
        return Ok(ControlBoard::Umc);
    }
    let board = if cpu.contains("AMLOGIC") {
        AntMinerControlBoard::AMLogic
    } else if cpu.contains("XILINX") {
        AntMinerControlBoard::Xilinx
    } else if cpu.contains("GENERIC AM33XX") {
        AntMinerControlBoard::BeagleBoneBlack
    } else if cpu.contains("CVITEK") {
        AntMinerControlBoard::CVITek
    } else {
        bail!("Cannot identify control board for ePIC firmware update check");
    };
    Ok(ControlBoard::Stock(board))
}

fn parse_version(value: &str) -> Option<Version> {
    Version::parse(value.split_whitespace().last()?.trim_start_matches('v')).ok()
}

#[derive(Clone, Copy)]
enum MinerFamily {
    Antminer,
    LegacyS19,
    DualAntminer,
    Whatsminer,
    Blockminer,
}

fn miner_family(device: &DeviceInfo) -> Option<MinerFamily> {
    let model = device.model.to_ascii_lowercase().replace('+', "plus");
    let model: String = model.chars().filter(char::is_ascii_alphanumeric).collect();
    match model.as_str() {
        "s19jprodual" | "antminers19jprodual" => Some(MinerFamily::DualAntminer),
        "bm520i" if device.make == "ePIC" => Some(MinerFamily::Blockminer),
        model
            if device.make.eq_ignore_ascii_case("whatsminer")
                && (model.starts_with("m3") || model.starts_with("m5")) =>
        {
            Some(MinerFamily::Whatsminer)
        }
        _ if device.make.eq_ignore_ascii_case("antminer") || model.starts_with("antminer") => {
            match model.strip_prefix("antminer").unwrap_or(&model) {
                "s19" | "s19pro" => Some(MinerFamily::LegacyS19),
                "s19j" | "s19jpro" | "s19jproplus" | "s19jxp" | "s19kpro" | "s19xp"
                | "s19xpplus" | "s21" | "s21pro" | "s21proplus" | "s21xp" | "s21xpimm"
                | "s21plus" | "s21plusplus" | "t21" => Some(MinerFamily::Antminer),
                _ => None,
            }
        }
        _ => None,
    }
}

pub(in crate::backends) fn supports_auto_upgrade(device: &DeviceInfo) -> bool {
    miner_family(device).is_some()
}

fn release_target(
    device: &DeviceInfo,
    capabilities: &Value,
) -> anyhow::Result<(&'static str, Option<&'static str>)> {
    let board = &capabilities["Control Board Version"];
    let board = control_board(
        board["platform"].as_str(),
        board["cpuHardware"].as_str(),
        &device.make,
    )?;
    let family = miner_family(device);
    let ControlBoard::Stock(board) = board else {
        return Ok(match family {
            Some(MinerFamily::Antminer) => (UMC, Some("powerplay-antminer-update-")),
            Some(MinerFamily::LegacyS19)
                if capabilities["Chip Type"]
                    .as_str()
                    .is_some_and(|chip| chip.eq_ignore_ascii_case("BM1398")) =>
            {
                (UMC, Some("powerplay-antminer-legacy-s19-update-"))
            }
            Some(MinerFamily::DualAntminer) => (UMC, Some("powerplay-dual-antminer-update-")),
            Some(MinerFamily::Whatsminer) => (WHATSMINER, Some("powerplay-whatsminer-update-")),
            Some(MinerFamily::Blockminer) => {
                (BLOCKMINER, Some("powerplay-blockminer-epic-update-"))
            }
            _ => (UMC, None),
        });
    };
    let prefix = if matches!(family, Some(MinerFamily::Antminer | MinerFamily::LegacyS19)) {
        match board {
            AntMinerControlBoard::AMLogic => Some("powerplay-amlogic-epic-antminer-update-"),
            AntMinerControlBoard::BeagleBoneBlack => {
                Some("powerplay-beagleboard-epic-antminer-update-")
            }
            AntMinerControlBoard::Xilinx => Some("powerplay-xilinx-epic-antminer-update-"),
            AntMinerControlBoard::CVITek => None,
        }
    } else {
        None
    };
    Ok((STOCK, prefix))
}

pub(in crate::backends) async fn check(
    client: &dyn APIClient,
    device: &DeviceInfo,
) -> anyhow::Result<FirmwareStats> {
    let (_, stats, _) = check_release(client, device).await?;
    Ok(stats)
}

async fn check_release(
    client: &dyn APIClient,
    device: &DeviceInfo,
) -> anyhow::Result<(&'static str, FirmwareStats, Option<ReleaseAsset>)> {
    let capabilities = client
        .get_api_result(&MinerCommand::WebAPI {
            command: "capabilities",
            parameters: None,
        })
        .await?;
    let (repository, prefix) = release_target(device, &capabilities)?;
    let current_version = client
        .get_api_result(&MinerCommand::WebAPI {
            command: "summary",
            parameters: None,
        })
        .await
        .ok()
        .and_then(|summary| summary["Software"].as_str().and_then(parse_version));
    let release = RELEASE_CACHE
        .get(repository, || fetch_release(repository))
        .await?;
    let mut stats = stats(&release, current_version)?;
    let asset = prefix
        .map(|prefix| release_asset(&release, repository, prefix))
        .transpose()?
        .flatten();
    stats.firmware = asset
        .as_ref()
        .map(|asset| FirmwareUpdate::Remote(asset.url.to_string()));
    Ok((repository, stats, asset))
}

pub(in crate::backends) async fn auto_upgrade(
    client: &dyn APIClient,
    device: &DeviceInfo,
    web: &PowerPlayWebAPI,
) -> anyhow::Result<bool> {
    let (repository, stats, asset) = check_release(client, device).await?;
    let current = stats
        .current_version
        .as_ref()
        .context("Unknown installed ePIC firmware version")?;
    if !stats
        .latest_version
        .as_ref()
        .is_some_and(|latest| latest.cmp_precedence(current).is_gt())
    {
        return Ok(false);
    }
    ensure!(
        repository != UMC || current >= &Version::new(0, 100, 3),
        "Update the ePIC Antminer UMC to v0.100.3 before attempting this upgrade"
    );
    let image = asset
        .context("No compatible ePIC system-update ZIP was published")?
        .download()
        .await?;
    ensure!(
        web.upgrade_firmware(image).await?,
        "ePIC miner rejected the firmware update"
    );
    Ok(true)
}

async fn fetch_release(repository: &str) -> anyhow::Result<Value> {
    // Use a separate client: miner credentials must never be sent to GitHub.
    reqwest::Client::builder()
        .tcp_linger(std::time::Duration::ZERO)
        .user_agent(concat!("asic-rs/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(15))
        .build()?
        .get(format!(
            "https://api.github.com/repos/epicblockchain/{repository}/releases/latest"
        ))
        .header(reqwest::header::ACCEPT, "application/vnd.github+json")
        .send()
        .await
        .context("Failed to query ePIC GitHub releases")?
        .error_for_status()?
        .json::<Value>()
        .await
        .context("Failed to decode ePIC GitHub release")
}

struct ReleaseAsset {
    url: reqwest::Url,
    filename: String,
    size: usize,
    digest: Option<String>,
}

fn release_asset(
    release: &Value,
    repository: &str,
    prefix: &str,
) -> anyhow::Result<Option<ReleaseAsset>> {
    const MAX_BYTES: u64 = 128 * 1024 * 1024;
    let tag = release["tag_name"]
        .as_str()
        .context("Missing ePIC release tag")?;
    Version::parse(tag.strip_prefix('v').unwrap_or(tag)).context("Invalid ePIC release tag")?;
    // ePIC update ZIPs have an exact hardware prefix and a build hash after the tag.
    let prefix = format!("{prefix}{tag}-");
    let Some(assets) = release["assets"].as_array() else {
        return Ok(None);
    };
    let mut matching = assets.iter().filter_map(|asset| {
        let name = asset["name"].as_str()?;
        let build = name.strip_prefix(&prefix)?.strip_suffix(".zip")?;
        (!build.is_empty() && build.bytes().all(|byte| byte.is_ascii_hexdigit()))
            .then_some((asset, name))
    });
    let Some((asset, filename)) = matching.next() else {
        return Ok(None);
    };
    ensure!(
        matching.next().is_none(),
        "Multiple ePIC system-update ZIPs match the miner"
    );
    let size = asset["size"]
        .as_u64()
        .filter(|size| (1..=MAX_BYTES).contains(size))
        .context("Invalid ePIC release asset size")? as usize;
    let digest = match asset["digest"].as_str() {
        // Older WhatsMiner releases predate GitHub asset digests.
        None if repository == WHATSMINER && asset["digest"].is_null() => None,
        digest => Some(
            digest
                .and_then(|value| value.strip_prefix("sha256:"))
                .filter(|value| {
                    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
                })
                .context("ePIC system-update ZIP has no valid published SHA-256")?
                .to_ascii_lowercase(),
        ),
    };
    let url = reqwest::Url::parse(&format!(
        "https://github.com/epicblockchain/{repository}/releases/download/{tag}/{filename}"
    ))?;
    ensure!(
        asset["browser_download_url"].as_str() == Some(url.as_str()),
        "Unexpected ePIC release asset URL"
    );
    Ok(Some(ReleaseAsset {
        url,
        filename: filename.to_owned(),
        size,
        digest,
    }))
}

impl ReleaseAsset {
    async fn download(self) -> anyhow::Result<FirmwareImage> {
        let key = format!(
            "{}#sha256={}&size={}",
            self.url,
            self.digest.as_deref().unwrap_or_default(),
            self.size
        );
        FirmwareImage::cached_download(&key, async {
            let response = reqwest::Client::builder()
                .https_only(true)
                .redirect(reqwest::redirect::Policy::none())
                .timeout(Duration::from_secs(15))
                .build()?
                .get(self.url.clone())
                .send()
                .await?
                .error_for_status()?;
            ensure!(
                response.status().is_redirection(),
                "GitHub did not redirect to the ePIC release asset"
            );
            let location = response
                .headers()
                .get(reqwest::header::LOCATION)
                .context("GitHub did not provide an ePIC release asset location")?
                .to_str()?;
            let location = reqwest::Url::parse(location)?;
            ensure!(
                location.scheme() == "https"
                    && location.host_str() == Some("release-assets.githubusercontent.com")
                    && location.port().is_none(),
                "Unexpected GitHub firmware asset host"
            );
            let image = FirmwareImage::download_https(location, self.filename, self.size).await?;
            ensure!(
                image.bytes.len() == self.size && image.bytes.starts_with(b"PK\x03\x04"),
                "Invalid ePIC system-update ZIP or download size"
            );
            if let Some(digest) = self.digest {
                ensure!(
                    PowerPlayWebAPI::sha256_hex(&image.bytes).await == digest,
                    "ePIC system-update ZIP does not match its published SHA-256"
                );
            }
            Ok(image)
        })
        .await
    }
}

fn stats(release: &Value, current_version: Option<Version>) -> anyhow::Result<FirmwareStats> {
    let latest_version = release["tag_name"]
        .as_str()
        .and_then(parse_version)
        .context("ePIC GitHub release has no valid version tag")?;
    Ok(FirmwareStats {
        current_version,
        latest_version: Some(latest_version),
        firmware: None,
    })
}

#[cfg(test)]
mod tests {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    use super::*;
    use asic_rs_core::data::device::HashAlgorithm;
    use asic_rs_makes_antminer::models::AntMinerModel;
    use asic_rs_makes_epic::models::EPicModel;
    use asic_rs_makes_whatsminer::models::WhatsMinerModel;
    use serde_json::json;

    use crate::firmware::EPicFirmware;

    #[test]
    fn matches_system_update_assets_to_the_reported_hardware() -> anyhow::Result<()> {
        let firmware = EPicFirmware::default;
        let ant = |model| DeviceInfo::new(model, firmware(), HashAlgorithm::SHA256);
        let umc = json!({"Control Board Version": {"cpuHardware": "STM32 (Device Tree Support)"}});
        assert_eq!(
            release_target(&ant(AntMinerModel::S19XP), &umc)?,
            (UMC, Some("powerplay-antminer-update-"))
        );
        assert_eq!(
            release_target(&ant(AntMinerModel::S19Pro), &umc)?,
            (UMC, None)
        );
        let legacy = json!({
            "Control Board Version": {"platform": "ePIC UMC"},
            "Chip Type": "BM1398"
        });
        assert_eq!(
            release_target(&ant(AntMinerModel::S19Pro), &legacy)?,
            (UMC, Some("powerplay-antminer-legacy-s19-update-"))
        );
        let dual = DeviceInfo::new(EPicModel::S19JProDual, firmware(), HashAlgorithm::SHA256);
        assert_eq!(
            release_target(&dual, &umc)?,
            (UMC, Some("powerplay-dual-antminer-update-"))
        );
        let blockminer = DeviceInfo::new(EPicModel::BM520i, firmware(), HashAlgorithm::SHA256);
        assert_eq!(
            release_target(&blockminer, &umc)?,
            (BLOCKMINER, Some("powerplay-blockminer-epic-update-"))
        );
        let whatsminer =
            DeviceInfo::new(WhatsMinerModel::M30SV10, firmware(), HashAlgorithm::SHA256);
        assert_eq!(
            release_target(&whatsminer, &umc)?,
            (WHATSMINER, Some("powerplay-whatsminer-update-"))
        );
        let stock = json!({"Control Board Version": {"platform": "AMLogic"}});
        assert_eq!(
            release_target(&ant(AntMinerModel::S21), &stock)?,
            (STOCK, Some("powerplay-amlogic-epic-antminer-update-"))
        );
        let cvitek = json!({"Control Board Version": {"platform": "CVITek"}});
        assert_eq!(
            release_target(&ant(AntMinerModel::S21), &cvitek)?,
            (STOCK, None)
        );
        Ok(())
    }

    #[test]
    fn accepts_only_the_unique_system_update_with_matching_release_metadata() -> anyhow::Result<()>
    {
        let tag = "v1.28.4";
        let prefix = "powerplay-antminer-update-";
        let asset = |filename: &str| {
            json!({
                "name": filename,
                "size": 44444350,
                "digest": "sha256:d86bdd2371c324c694fd719e663f1339f6ae567ba9e81feea54952f56c85f003",
                "browser_download_url": format!("https://github.com/epicblockchain/{UMC}/releases/download/{tag}/{filename}")
            })
        };
        let filename = "powerplay-antminer-update-v1.28.4-68fe0042.zip";
        let mut release = json!({"tag_name": tag, "assets": [
            asset("powerplay-antminer-sdrecovery-v1.28.4-68fe0042.zip"),
            asset("powerplay-dual-antminer-update-v1.28.4-68fe0042.zip"),
            asset("powerplay-antminer-update-v1.28.3-68fe0042.zip"),
            asset(filename),
        ]});
        let resolved = release_asset(&release, UMC, prefix)?.context("Missing matching ZIP")?;
        assert_eq!(resolved.filename, filename);
        assert_eq!(resolved.size, 44444350);
        assert!(release_asset(&release, STOCK, prefix).is_err());
        release["assets"][3]["digest"] = Value::Null;
        assert!(release_asset(&release, UMC, prefix).is_err());
        release["assets"][0] = asset("powerplay-antminer-update-v1.28.4-f3666758.zip");
        assert!(release_asset(&release, UMC, prefix).is_err());
        Ok(())
    }

    #[tokio::test]
    async fn concurrent_devices_share_release_but_keep_installed_versions() -> anyhow::Result<()> {
        let cache = Arc::new(ReleaseCache::default());
        let calls = Arc::new(AtomicUsize::new(0));
        let mut tasks = tokio::task::JoinSet::new();
        for patch in 0..64 {
            let cache = Arc::clone(&cache);
            let calls = Arc::clone(&calls);
            tasks.spawn(async move {
                let release = cache
                    .get(UMC, || async {
                        calls.fetch_add(1, Ordering::SeqCst);
                        tokio::task::yield_now().await;
                        Ok(json!({"tag_name": "v1.26.3"}))
                    })
                    .await?;
                let current = Version::new(1, 0, patch);
                let result = stats(&release, Some(current.clone()))?;
                assert_eq!(result.current_version, Some(current));
                assert_eq!(result.latest_version, Some(Version::new(1, 26, 3)));
                anyhow::Ok(())
            });
        }
        while let Some(result) = tasks.join_next().await {
            result??;
        }
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        Ok(())
    }

    #[tokio::test]
    async fn repositories_refresh_independently_and_expired_entries_reload() -> anyhow::Result<()> {
        let cache = ReleaseCache::default();
        let barrier = tokio::sync::Barrier::new(2);
        let (umc, stock) = tokio::time::timeout(Duration::from_secs(2), async {
            tokio::join!(
                cache.get(UMC, || async {
                    barrier.wait().await;
                    Ok(json!({"tag_name": "v1.26.3"}))
                }),
                cache.get(STOCK, || async {
                    barrier.wait().await;
                    Ok(json!({"tag_name": "v1.27.0"}))
                })
            )
        })
        .await?;
        assert_eq!(umc?["tag_name"], "v1.26.3");
        assert_eq!(stock?["tag_name"], "v1.27.0");

        cache.umc.lock().await.as_mut().unwrap().expires_at = Instant::now();
        let refreshed = cache
            .get(UMC, || async { Ok(json!({"tag_name": "v1.28.0"})) })
            .await?;
        assert_eq!(refreshed["tag_name"], "v1.28.0");
        let stock = cache
            .get(STOCK, || async {
                panic!("Refreshing UMC must not invalidate the stock-board cache");
            })
            .await?;
        assert_eq!(stock["tag_name"], "v1.27.0");
        Ok(())
    }

    #[tokio::test]
    async fn failures_back_off_then_retry_instead_of_poisoning_the_cache() -> anyhow::Result<()> {
        let cache = ReleaseCache::default();
        let calls = AtomicUsize::new(0);
        for _ in 0..2 {
            let error = cache
                .get(UMC, || async {
                    calls.fetch_add(1, Ordering::SeqCst);
                    anyhow::bail!("GitHub unavailable")
                })
                .await
                .unwrap_err();
            assert!(error.to_string().contains("GitHub unavailable"));
        }
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        let cached = cache.umc.lock().await;
        assert!(cached.as_ref().unwrap().expires_at <= Instant::now() + FAILURE_TTL);
        drop(cached);
        cache.umc.lock().await.as_mut().unwrap().expires_at = Instant::now();
        let recovered = cache
            .get(UMC, || async {
                calls.fetch_add(1, Ordering::SeqCst);
                Ok(json!({"tag_name": "v1.26.3"}))
            })
            .await?;
        assert_eq!(recovered["tag_name"], "v1.26.3");
        assert_eq!(calls.load(Ordering::SeqCst), 2);

        assert!(
            cache
                .get(STOCK, || async { Ok(json!({"tag_name": "not-a-version"})) })
                .await
                .is_err()
        );
        assert!(
            cache
                .get(STOCK, || async {
                    panic!("Malformed release responses must back off too");
                })
                .await
                .is_err()
        );
        Ok(())
    }

    #[test]
    fn compares_installed_umc_labels_with_github_tags() -> anyhow::Result<()> {
        let release = json!({"tag_name": "v1.26.3"});
        for (installed, expected) in [
            ("PowerPlay-BMS v1.9.0", true),
            ("PowerPlay-BMS v1.26.3", false),
            ("PowerPlay-BMS v1.38.3", false),
            ("PowerPlay-BMS v1.26.3-rc.1", true),
            ("PowerPlay-BMS v1.26.3+build", false),
        ] {
            let current = parse_version(installed).unwrap();
            let result = stats(&release, Some(current))?;
            assert_eq!(result.update_available(), expected, "{installed}");
        }
        let result = stats(&release, parse_version("unknown"))?;
        assert!(!result.update_available());
        Ok(())
    }

    #[test]
    fn identifies_control_board_for_release_selection() -> anyhow::Result<()> {
        for platform in ["ePIC UMC", "UMC"] {
            assert_eq!(
                control_board(Some(platform), None, "AntMiner")?,
                ControlBoard::Umc
            );
        }
        for (platform, board) in [
            ("AMLogic", AntMinerControlBoard::AMLogic),
            ("Xilinx", AntMinerControlBoard::Xilinx),
            ("BeagleBoneBlack", AntMinerControlBoard::BeagleBoneBlack),
            ("CVITek", AntMinerControlBoard::CVITek),
        ] {
            assert_eq!(
                control_board(Some(platform), None, "AntMiner")?,
                ControlBoard::Stock(board)
            );
        }
        for (cpu, expected) in [
            ("STM32 (Device Tree Support)", ControlBoard::Umc),
            (
                "AMLOGIC",
                ControlBoard::Stock(AntMinerControlBoard::AMLogic),
            ),
            (
                "Xilinx Zynq",
                ControlBoard::Stock(AntMinerControlBoard::Xilinx),
            ),
            (
                "Generic AM33XX",
                ControlBoard::Stock(AntMinerControlBoard::BeagleBoneBlack),
            ),
        ] {
            assert_eq!(control_board(None, Some(cpu), "AntMiner")?, expected);
        }
        assert!(control_board(None, None, "AntMiner").is_err());
        assert!(control_board(None, Some("unknown"), "AntMiner").is_err());
        assert!(control_board(Some("TVXilinx"), Some("STM32"), "AntMiner").is_err());
        Ok(())
    }

    #[test]
    fn rejects_legacy_volcminer_xilinx_boards() {
        let make = VolcMinerMake::default().to_string();
        for platform in [None, Some(""), Some(" "), Some("TVXilinx")] {
            assert!(control_board(platform, Some("Xilinx Zynq"), &make).is_err());
        }
        assert_eq!(
            control_board(None, Some("Xilinx Zynq"), "AntMiner").unwrap(),
            ControlBoard::Stock(AntMinerControlBoard::Xilinx)
        );
    }

    #[test]
    fn parses_installed_and_release_versions() {
        assert_eq!(
            parse_version("PowerPlay-BMS v1.5.13"),
            Some(Version::new(1, 5, 13))
        );
        assert_eq!(parse_version("v1.26.3"), Some(Version::new(1, 26, 3)));
        assert!(parse_version("unknown").is_none());
    }

    #[test]
    fn reports_release_without_guessing_an_image() {
        let release = json!({"tag_name": "v1.26.3"});
        let newer = stats(&release, Some(Version::new(1, 5, 13))).unwrap();
        assert!(newer.update_available());
        assert!(newer.firmware.is_none());
        assert!(
            !stats(&release, Some(Version::new(1, 26, 3)))
                .unwrap()
                .update_available()
        );
        assert!(
            !stats(&release, Some(Version::new(1, 38, 3)))
                .unwrap()
                .update_available()
        );
        assert!(!stats(&release, None).unwrap().update_available());
        assert!(stats(&json!({}), None).is_err());
        assert!(stats(&json!({"tag_name": "bad"}), None).is_err());
    }
}
