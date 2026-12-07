//! Firmware catalog used by the stock Antminer and WhatsMiner backends.

use std::time::Duration;

use anyhow::{Result, ensure};
use reqwest::{Client, Url};
use serde::Deserialize;

pub const HOST: &str = "cdn.miners.tools";

#[derive(Deserialize)]
struct Models {
    models: Vec<Model>,
}

#[derive(Deserialize)]
struct Model {
    model: String,
}

#[derive(Deserialize)]
struct Releases {
    firmwares: Vec<Artifact>,
}

#[derive(Deserialize)]
pub struct Artifact {
    pub id: String,
    pub filename: String,
    pub size: Option<usize>,
    category: String,
    direct: String,
}

impl Artifact {
    pub fn url(&self) -> Result<Url> {
        let url = Url::parse(&self.direct)?;
        ensure!(
            url.scheme() == "https"
                && url.host_str() == Some(HOST)
                && url.port().is_none()
                && url.username().is_empty()
                && url.password().is_none()
                && url.path().starts_with("/downloads/"),
            "Unexpected Miners Tools firmware URL"
        );
        Ok(url)
    }
}

pub fn model_key(model: &str) -> String {
    model
        .to_ascii_lowercase()
        .replace('+', "plus")
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect()
}

pub async fn firmware_list(
    manufacturer: &str,
    model: &str,
) -> Result<Option<(String, Vec<Artifact>)>> {
    ensure!(
        matches!(manufacturer, "bitmain" | "whatsminer"),
        "Unknown firmware catalog"
    );
    let root = format!("https://{HOST}/api/v1/{manufacturer}");
    let client = Client::builder()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(20))
        .build()?;
    let models: Models = client
        .get(format!("{root}/models"))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let Some(entry) = models
        .models
        .into_iter()
        .find(|entry| model_key(&entry.model) == model)
    else {
        return Ok(None);
    };
    ensure!(
        entry
            .model
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-'),
        "Invalid Miners Tools model slug"
    );
    let releases: Releases = client
        .get(format!("{root}/{}/firmware/list", entry.model))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let artifacts = releases
        .firmwares
        .into_iter()
        .filter(|artifact| artifact.category == "FW")
        .collect();
    Ok(Some((entry.model, artifacts)))
}
