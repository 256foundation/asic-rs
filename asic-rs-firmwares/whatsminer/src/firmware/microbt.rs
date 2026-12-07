//! Official MicroBT firmware catalog for WhatsMiner.

use anyhow::Result;
use reqwest::{Client, Url};
use serde_json::Value;

const OFFICIAL_CATALOG: &str =
    "https://www.whatsminer.com/renren-fast/app/supportfilesmenu/list?lang=en_US";
const OFFICIAL_DOWNLOAD_HOST: &str = "aws-microbt-com-bucket.s3.us-west-2.amazonaws.com";

pub(crate) struct Artifact {
    pub(crate) filename: String,
    pub(crate) url: Url,
}

pub(crate) async fn firmware_list(client: &Client, model: &str) -> Result<Vec<Artifact>> {
    let catalog: Vec<Value> = client
        .get(OFFICIAL_CATALOG)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    Ok(artifacts(&catalog, model))
}

fn artifacts(catalog: &[Value], model: &str) -> Vec<Artifact> {
    let families: Vec<_> = catalog
        .iter()
        .filter(|item| item["parentNameEn"] == "Firmware")
        .filter_map(|item| {
            let family = item["nameEn"].as_str()?;
            family
                .split(|ch: char| ch.is_ascii_whitespace() || ch == '&')
                .any(|token| {
                    let token = token.to_ascii_lowercase();
                    token == model
                        || token.strip_suffix('x').is_some_and(|prefix| {
                            prefix.starts_with('m') && model.starts_with(prefix)
                        })
                })
                .then(|| item["id"].as_u64())
                .flatten()
        })
        .collect();
    catalog
        .iter()
        .filter_map(|item| {
            let family = item["parentId"].as_u64()?;
            if !families.contains(&family) {
                return None;
            }
            let filename = item["nameEn"].as_str()?;
            let url = Url::parse(item["fileEnUrl"].as_str()?).ok()?;
            (url.scheme() == "https"
                && url.host_str() == Some(OFFICIAL_DOWNLOAD_HOST)
                && url.port().is_none()
                && url.username().is_empty()
                && url.password().is_none()
                && url.path().ends_with(".bin"))
            .then(|| Artifact {
                filename: filename.to_owned(),
                url,
            })
        })
        .collect()
}

// A single-part S3 object uses a quoted MD5 ETag.
pub(crate) fn s3_md5(etag: &str) -> Option<&str> {
    let hash = etag.strip_prefix('"')?.strip_suffix('"')?;
    (hash.len() == 32 && hash.bytes().all(|byte| byte.is_ascii_hexdigit())).then_some(hash)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn official_catalog_filters_by_model_family_and_download_host() {
        let catalog = json!([
            {"id": 36, "parentNameEn": "Firmware", "nameEn": "M3x & M5x & M6x & M7x series"},
            {"id": 50, "parentNameEn": "Firmware", "nameEn": "M2x series"},
            {"parentId": 36, "nameEn": "Whatsminer-all-20260908.12.bin",
                "fileEnUrl": "https://aws-microbt-com-bucket.s3.us-west-2.amazonaws.com/latest.bin"},
            {"parentId": 50, "nameEn": "Whatsminer-M2x-all-20220919.15.bin",
                "fileEnUrl": "https://aws-microbt-com-bucket.s3.us-west-2.amazonaws.com/legacy.bin"},
            {"parentId": 36, "nameEn": "Whatsminer-all-20260909.12.bin",
                "fileEnUrl": "https://example.com/latest.bin"}
        ]);
        let catalog = catalog.as_array().unwrap();
        let m50 = artifacts(catalog, "m50s");
        assert_eq!(m50.len(), 1);
        assert_eq!(m50[0].filename, "Whatsminer-all-20260908.12.bin");
        assert_eq!(
            artifacts(catalog, "m21s")[0].filename,
            "Whatsminer-M2x-all-20220919.15.bin"
        );
        assert!(artifacts(catalog, "m10").is_empty());
    }
}
