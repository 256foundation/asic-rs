use std::time::Duration;

use anyhow::{Context, Result, ensure};
use asic_rs_core::{
    data::{
        command::MinerCommand,
        firmware::{FirmwareImage, FirmwareStats, FirmwareUpdate},
    },
    traits::miner::APIClient,
};
use once_cell::sync::OnceCell;
use reqwest::Client;
use semver::Version;
use serde_json::Value;
use sha2::{Digest, Sha256};

const REPOSITORY: &str = "bitaxeorg/ESP-Miner";
const APP_FILENAME: &str = "esp-miner.bin";
const OTA_PARTITION_SIZE: u64 = 4 * 1024 * 1024;

struct LatestFirmware {
    version: Version,
    url: String,
    size: usize,
    sha256: String,
}

fn github_client() -> Result<&'static Client> {
    static CLIENT: OnceCell<Client> = OnceCell::new();
    CLIENT.get_or_try_init(|| {
        Ok(Client::builder()
            .user_agent(concat!("asic-rs/", env!("CARGO_PKG_VERSION")))
            .https_only(true)
            .timeout(Duration::from_secs(60))
            .build()?)
    })
}

fn parse_version(tag: &str) -> Option<Version> {
    Version::parse(tag.trim_start_matches('v')).ok()
}

async fn installed_version(client: &dyn APIClient) -> Result<Option<Version>> {
    let info = client
        .get_api_result(&MinerCommand::WebAPI {
            command: "system/info",
            parameters: None,
        })
        .await?;
    Ok(info["version"].as_str().and_then(parse_version))
}

impl LatestFirmware {
    async fn fetch() -> Result<Self> {
        let release = github_client()?
            .get(format!(
                "https://api.github.com/repos/{REPOSITORY}/releases/latest"
            ))
            .header(reqwest::header::ACCEPT, "application/vnd.github+json")
            .send()
            .await
            .context("Could not query GitHub for the latest Bitaxe release")?
            .error_for_status()?
            .json::<Value>()
            .await
            .context("Could not decode the latest Bitaxe release")?;

        let tag = release["tag_name"]
            .as_str()
            .context("Missing Bitaxe release tag")?;
        let version = parse_version(tag).context("Invalid Bitaxe release version")?;
        ensure!(
            version >= Version::new(2, 15, 0) && version.pre.is_empty(),
            "Automatic updates require a stable unified Bitaxe release"
        );
        let asset = release["assets"]
            .as_array()
            .and_then(|assets| {
                assets
                    .iter()
                    .find(|asset| asset["name"].as_str() == Some(APP_FILENAME))
            })
            .context("The latest Bitaxe release has no OTA application image")?;
        let size = asset["size"]
            .as_u64()
            .filter(|size| (1..=OTA_PARTITION_SIZE).contains(size))
            .context("Bitaxe OTA image exceeds the partition size or has no valid size")?;
        let sha256 = asset["digest"]
            .as_str()
            .and_then(|digest| digest.strip_prefix("sha256:"))
            .filter(|digest| {
                digest.len() == 64 && digest.bytes().all(|byte| byte.is_ascii_hexdigit())
            })
            .context("Bitaxe OTA image has no valid SHA-256 digest")?
            .to_owned();

        Ok(Self {
            version,
            url: format!("https://github.com/{REPOSITORY}/releases/download/{tag}/{APP_FILENAME}"),
            size: size as usize,
            sha256,
        })
    }

    async fn download(self) -> Result<FirmwareImage> {
        let key = format!(
            "{}#sha256={}&size={}",
            self.url,
            self.sha256.to_ascii_lowercase(),
            self.size
        );
        FirmwareImage::cached_download(&key, self.download_image()).await
    }

    async fn download_image(self) -> Result<FirmwareImage> {
        let mut response = github_client()?
            .get(self.url)
            .send()
            .await
            .context("Could not download the Bitaxe OTA image")?
            .error_for_status()?;
        let mut bytes = Vec::with_capacity(self.size);
        while let Some(chunk) = response.chunk().await? {
            ensure!(
                chunk.len() <= self.size - bytes.len(),
                "Bitaxe OTA download exceeds its published size"
            );
            bytes.extend_from_slice(&chunk);
        }
        ensure!(
            bytes.len() == self.size,
            "Bitaxe OTA download is incomplete"
        );
        ensure!(
            self.sha256
                .eq_ignore_ascii_case(&format!("{:x}", Sha256::digest(&bytes))),
            "Bitaxe OTA download does not match its published SHA-256 digest"
        );
        Ok(FirmwareImage::new(APP_FILENAME.to_owned(), bytes))
    }
}

pub(super) async fn check(client: &dyn APIClient) -> Result<FirmwareStats> {
    let current_version = installed_version(client).await?;
    let latest = LatestFirmware::fetch().await?;
    Ok(FirmwareStats {
        current_version,
        latest_version: Some(latest.version),
        firmware: Some(FirmwareUpdate::Remote(latest.url)),
    })
}

pub(super) async fn download_update(client: &dyn APIClient) -> Result<Option<FirmwareImage>> {
    let installed = installed_version(client)
        .await?
        .context("Could not determine the installed Bitaxe firmware version")?;
    let latest = LatestFirmware::fetch().await?;
    if !latest.version.cmp_precedence(&installed).is_gt() {
        return Ok(None);
    }
    Ok(Some(latest.download().await?))
}
