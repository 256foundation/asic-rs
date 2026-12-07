use std::{
    collections::VecDeque,
    future::Future,
    sync::{Arc, Mutex},
};

use tokio::sync::OnceCell;

use super::FirmwareImage;

const MAX_IMAGES: usize = 16;
const MAX_BYTES: usize = 512 * 1024 * 1024;

pub(super) static DOWNLOADS: FirmwareCache = FirmwareCache(Mutex::new(VecDeque::new()));

type Download = Arc<OnceCell<FirmwareImage>>;

#[derive(Default)]
pub(super) struct FirmwareCache(Mutex<VecDeque<(String, Download)>>);

impl FirmwareCache {
    fn entries(&self) -> std::sync::MutexGuard<'_, VecDeque<(String, Download)>> {
        self.0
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

        let image = entry.get_or_try_init(|| download).await?;
        let mut count = 0;
        let mut remaining = MAX_BYTES;
        self.entries().retain(|(_, entry)| {
            let Some(image) = entry.get() else {
                return true;
            };
            if count == MAX_IMAGES || image.bytes.len() > remaining {
                return false;
            }
            count += 1;
            remaining -= image.bytes.len();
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

    #[tokio::test]
    async fn shares_concurrent_and_later_downloads() -> anyhow::Result<()> {
        let cache = FirmwareCache::default();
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
        let cache = FirmwareCache::default();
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
