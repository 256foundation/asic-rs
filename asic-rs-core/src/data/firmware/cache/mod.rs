use std::{
    collections::VecDeque,
    env,
    future::Future,
    path::PathBuf,
    sync::{Arc, Mutex},
};

use anyhow::{Context, Result, ensure};
use tokio::sync::OnceCell;

use super::FirmwareImage;

mod disk;
use disk::DiskCache;

const MAX_IMAGES: usize = 16;
const DEFAULT_MAX_BYTES: u64 = 512 * 1024 * 1024;

static DOWNLOADS: OnceCell<FirmwareCache> = OnceCell::const_new();

type Download = Arc<OnceCell<FirmwareImage>>;

/// Settings for the process-wide automatic firmware download cache.
#[derive(Debug, Clone)]
pub struct FirmwareCacheConfig {
    /// Parent directory for persistent cache files. `None` uses memory.
    pub directory: Option<PathBuf>,
    /// Maximum retained bytes. Zero disables retention between calls.
    pub max_bytes: u64,
}

impl Default for FirmwareCacheConfig {
    fn default() -> Self {
        Self {
            directory: None,
            max_bytes: DEFAULT_MAX_BYTES,
        }
    }
}

impl FirmwareCacheConfig {
    fn from_env() -> Result<Self> {
        let max_bytes = match env::var("ASIC_RS_FIRMWARE_CACHE_MAX") {
            Ok(value) => parse_max_bytes(&value).context("Invalid ASIC_RS_FIRMWARE_CACHE_MAX")?,
            Err(env::VarError::NotPresent) => DEFAULT_MAX_BYTES,
            Err(error) => return Err(error).context("Invalid ASIC_RS_FIRMWARE_CACHE_MAX"),
        };
        Ok(Self {
            directory: env::var_os("ASIC_RS_FIRMWARE_CACHE_DIR").map(PathBuf::from),
            max_bytes,
        })
    }
}

fn parse_max_bytes(value: &str) -> Result<u64> {
    let value = value.trim();
    let digits = value.bytes().take_while(u8::is_ascii_digit).count();
    let (number, unit) = value.split_at(digits);
    let scale = match unit.trim().to_ascii_uppercase().as_str() {
        "" | "B" => 1,
        "K" | "KIB" => 1024,
        "M" | "MIB" => 1024 * 1024,
        "G" | "GIB" => 1024 * 1024 * 1024,
        _ => anyhow::bail!("Expected bytes or a size such as 512M or 1G"),
    };
    number
        .parse::<u64>()
        .context("Expected a nonnegative integer cache size")?
        .checked_mul(scale)
        .context("Firmware cache size is too large")
}

/// Configure the shared firmware cache before the first cached download.
/// Explicit settings replace the environment settings. Reconfiguration returns
/// an error after the cache has been configured or initialized.
pub fn configure_firmware_cache(config: FirmwareCacheConfig) -> Result<()> {
    ensure!(
        !DOWNLOADS.initialized(),
        "Firmware cache is already initialized"
    );
    DOWNLOADS
        .set(FirmwareCache::new(config)?)
        .map_err(|_| anyhow::anyhow!("Firmware cache is already initialized"))
}

pub(super) async fn downloads() -> Result<&'static FirmwareCache> {
    DOWNLOADS
        .get_or_try_init(|| async {
            tokio::task::spawn_blocking(|| FirmwareCache::new(FirmwareCacheConfig::from_env()?))
                .await?
        })
        .await
}

pub(super) struct FirmwareCache {
    entries: Mutex<VecDeque<(String, Download)>>,
    disk: Option<DiskCache>,
    max_bytes: u64,
}

impl FirmwareCache {
    fn new(config: FirmwareCacheConfig) -> Result<Self> {
        let disk = config
            .directory
            .map(|directory| DiskCache::new(&directory, config.max_bytes))
            .transpose()?;
        Ok(Self {
            entries: Mutex::default(),
            disk,
            max_bytes: config.max_bytes,
        })
    }

    fn entries(&self) -> std::sync::MutexGuard<'_, VecDeque<(String, Download)>> {
        self.entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub(super) async fn get_or_download(
        &self,
        key: &str,
        download: impl Future<Output = anyhow::Result<FirmwareImage>>,
    ) -> anyhow::Result<FirmwareImage> {
        let entry = {
            let mut entries = self.entries();
            entries.retain(|(_, entry)| entry.initialized() || Arc::strong_count(entry) > 1);
            let (key, entry) = entries
                .iter()
                .position(|(cached_key, _)| cached_key == key)
                .and_then(|index| entries.remove(index))
                .unwrap_or_else(|| (key.to_owned(), Arc::new(OnceCell::new())));
            entries.push_front((key, Arc::clone(&entry)));
            entry
        };

        let image = entry
            .get_or_try_init(|| async {
                if let Some(disk) = &self.disk
                    && let Some(image) = disk.load(key).await?
                {
                    return Ok(image);
                }
                let image = download.await?;
                if let Some(disk) = &self.disk {
                    return disk.store(key, image).await;
                }
                Ok(image)
            })
            .await?;
        if self.disk.is_some() || self.max_bytes == 0 {
            self.entries()
                .retain(|(_, cached)| !Arc::ptr_eq(cached, &entry));
            return Ok(image.clone());
        }
        let mut count = 0;
        let mut remaining = self.max_bytes;
        self.entries().retain(|(_, entry)| {
            let Some(image) = entry.get() else {
                return true;
            };
            let size = image.bytes.len() as u64;
            if count == MAX_IMAGES || size > remaining {
                return false;
            }
            count += 1;
            remaining -= size;
            true
        });
        Ok(image.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn download() -> anyhow::Result<FirmwareImage> {
        Ok(FirmwareImage::new("test.bin".into(), vec![1, 2, 3]))
    }

    async fn unexpected_download() -> anyhow::Result<FirmwareImage> {
        anyhow::bail!("unexpected download");
    }

    #[test]
    fn parses_binary_cache_sizes() -> Result<()> {
        assert_eq!(parse_max_bytes("512M")?, DEFAULT_MAX_BYTES);
        assert_eq!(parse_max_bytes("1G")?, 1024 * 1024 * 1024);
        assert_eq!(parse_max_bytes(" 2 KiB ")?, 2048);
        assert_eq!(parse_max_bytes("12")?, 12);
        assert_eq!(parse_max_bytes("0")?, 0);
        for input in ["", "-1", "1.5G", "five", "18446744073709551615G"] {
            assert!(parse_max_bytes(input).is_err(), "{input}");
        }
        Ok(())
    }

    #[tokio::test]
    async fn memory_cache_evicts_at_the_configured_byte_limit() -> Result<()> {
        let cache = FirmwareCache::new(FirmwareCacheConfig {
            max_bytes: 3,
            ..FirmwareCacheConfig::default()
        })?;
        cache.get_or_download("first", download()).await?;
        cache.get_or_download("second", download()).await?;
        cache
            .get_or_download("second", unexpected_download())
            .await?;
        assert!(
            cache
                .get_or_download("first", unexpected_download())
                .await
                .is_err()
        );
        Ok(())
    }

    #[tokio::test]
    async fn disk_cache_reopens_evicts_and_recovers_corrupt_images() -> Result<()> {
        let directory = tempfile::tempdir()?;
        let config = FirmwareCacheConfig {
            directory: Some(directory.path().into()),
            max_bytes: 60,
        };
        std::fs::write(directory.path().join("unrelated"), "keep")?;
        let cache = FirmwareCache::new(config.clone())?;
        cache.get_or_download("first", download()).await?;
        drop(cache);

        let cache = FirmwareCache::new(config)?;
        assert_eq!(
            cache
                .get_or_download("first", unexpected_download())
                .await?,
            download().await?
        );
        cache.get_or_download("second", download()).await?;
        assert!(
            cache
                .get_or_download("first", unexpected_download())
                .await
                .is_err()
        );

        let root = directory.path().join("asic-rs-firmware-v1");
        let entry = std::fs::read_dir(root)?
            .filter_map(std::result::Result::ok)
            .find(|entry| {
                entry
                    .path()
                    .extension()
                    .is_some_and(|suffix| suffix == "image")
            })
            .context("Expected a cached image")?;
        let mut bytes = std::fs::read(entry.path())?;
        *bytes
            .last_mut()
            .context("Expected a nonempty cached image")? ^= 1;
        std::fs::write(entry.path(), bytes)?;
        assert!(
            cache
                .get_or_download("second", unexpected_download())
                .await
                .is_err()
        );
        assert_eq!(
            cache.get_or_download("second", download()).await?,
            download().await?
        );
        assert_eq!(
            std::fs::read_to_string(directory.path().join("unrelated"))?,
            "keep"
        );
        Ok(())
    }

    #[tokio::test]
    async fn shares_concurrent_and_later_downloads() -> anyhow::Result<()> {
        let cache = FirmwareCache::new(FirmwareCacheConfig::default())?;
        let (first, concurrent) = tokio::join!(
            cache.get_or_download("release", async {
                tokio::task::yield_now().await;
                download().await
            }),
            cache.get_or_download("release", unexpected_download()),
        );
        assert_eq!(first?, concurrent?);
        assert_eq!(
            cache
                .get_or_download("release", unexpected_download())
                .await?,
            download().await?
        );
        Ok(())
    }

    #[tokio::test]
    async fn retries_failures_and_evicts_the_least_recently_used() -> anyhow::Result<()> {
        let cache = FirmwareCache::new(FirmwareCacheConfig::default())?;
        assert!(
            cache
                .get_or_download("0", unexpected_download())
                .await
                .is_err()
        );
        for index in 0..MAX_IMAGES {
            cache
                .get_or_download(&index.to_string(), download())
                .await?;
        }
        cache.get_or_download("0", unexpected_download()).await?;
        cache.get_or_download("new", download()).await?;
        cache.get_or_download("0", unexpected_download()).await?;
        assert!(
            cache
                .get_or_download("1", unexpected_download())
                .await
                .is_err()
        );
        Ok(())
    }
}
