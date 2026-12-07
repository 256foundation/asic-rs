use std::{fmt::Display, net::IpAddr};

use asic_rs_core::{
    data::command::DiscoveryCommand,
    discovery::HTTP_WEB_ROOT,
    errors::ModelSelectionError,
    traits::{
        discovery::DiscoveryCommands,
        entry::FirmwareEntry,
        firmware::MinerFirmware,
        identification::{FirmwareIdentification, WebResponse},
        make::MinerMake,
        miner::{Miner, MinerAuth, MinerConstructor},
    },
    util,
};
use asic_rs_makes_nerdaxe::make::NerdAxeMake;
use async_trait::async_trait;

#[derive(Default, Debug)]
pub struct NerdAxeFirmware {}

impl Display for NerdAxeFirmware {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Nerdaxe Stock")
    }
}

impl DiscoveryCommands for NerdAxeFirmware {
    fn get_discovery_commands(&self) -> Vec<DiscoveryCommand> {
        vec![HTTP_WEB_ROOT]
    }
}

#[async_trait]
impl MinerFirmware for NerdAxeFirmware {
    type Model = asic_rs_makes_nerdaxe::models::NerdAxeModel;

    async fn get_model(ip: IpAddr) -> Result<Self::Model, ModelSelectionError> {
        let (text, _, _) = util::send_web_command(&ip, "/api/system/info")
            .await
            .ok_or(ModelSelectionError::NoModelResponse)?;

        let json_data: serde_json::Value = serde_json::from_str(&text)
            .map_err(|_| ModelSelectionError::UnexpectedModelResponse)?;

        let model = json_data["deviceModel"]
            .as_str()
            .ok_or(ModelSelectionError::UnexpectedModelResponse)?
            .to_string();

        NerdAxeMake::parse_model(model)
    }

    async fn get_version(ip: IpAddr) -> Option<semver::Version> {
        let (text, _, _) = util::send_web_command(&ip, "/api/system/info").await?;
        let json_data: serde_json::Value = serde_json::from_str(&text).ok()?;
        let version = json_data["version"].as_str()?.trim_start_matches('v');
        semver::Version::parse(version).ok().or_else(|| {
            let (base, revision) = version.split('-').next()?.rsplit_once('.')?;
            if revision.is_empty() || !revision.bytes().all(|byte| byte.is_ascii_digit()) {
                return None;
            }
            semver::Version::parse(base)
                .ok()
                .filter(|version| version.build.is_empty())
        })
    }
}

impl FirmwareIdentification for NerdAxeFirmware {
    fn identify_web(&self, response: &WebResponse<'_>) -> bool {
        response.body.contains("Nerd")
    }

    fn is_stock(&self) -> bool {
        true
    }
}

#[async_trait]
impl FirmwareEntry for NerdAxeFirmware {
    async fn build_miner(
        &self,
        ip: IpAddr,
        auth: Option<&MinerAuth>,
    ) -> Result<Box<dyn Miner>, ModelSelectionError> {
        let model = NerdAxeFirmware::get_model(ip).await?;
        let version = NerdAxeFirmware::get_version(ip).await;
        let mut miner = crate::backends::NerdAxe::new(ip, model, version);
        if let Some(auth) = auth {
            miner.set_auth(auth.clone());
        }
        Ok(miner)
    }
}
