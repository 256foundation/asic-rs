use std::{fmt::Display, net::IpAddr};

use asic_rs_core::{
    data::command::DiscoveryCommand,
    discovery::{HTTP_WEB_ROOT, RPC_VERSION},
    errors::ModelSelectionError,
    traits::{
        discovery::DiscoveryCommands,
        entry::FirmwareEntry,
        firmware::MinerFirmware,
        identification::{FirmwareIdentification, WebResponse},
        make::MinerMake,
        miner::{Miner, MinerAuth},
    },
    util,
};
use asic_rs_makes_avalon::make::AvalonMinerMake;
use async_trait::async_trait;

#[derive(Default, Debug)]
pub struct AvalonStockFirmware {}

impl Display for AvalonStockFirmware {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "AvalonMiner Stock")
    }
}
impl DiscoveryCommands for AvalonStockFirmware {
    fn get_discovery_commands(&self) -> Vec<DiscoveryCommand> {
        vec![RPC_VERSION, HTTP_WEB_ROOT]
    }
}

#[async_trait]
impl MinerFirmware for AvalonStockFirmware {
    type Model = asic_rs_makes_avalon::models::AvalonMinerModel;

    async fn get_model(ip: IpAddr) -> Result<Self::Model, ModelSelectionError> {
        Ok(version_identity(ip).await?.model)
    }

    async fn get_version(_ip: IpAddr) -> Option<semver::Version> {
        None
    }
}

impl FirmwareIdentification for AvalonStockFirmware {
    fn identify_rpc(&self, response: &str) -> bool {
        response.contains("AVALON")
    }

    fn identify_web(&self, response: &WebResponse<'_>) -> bool {
        response.body.contains("Avalon")
    }

    fn is_stock(&self) -> bool {
        true
    }
}

#[async_trait]
impl FirmwareEntry for AvalonStockFirmware {
    async fn build_miner(
        &self,
        ip: IpAddr,
        auth: Option<&MinerAuth>,
    ) -> Result<Box<dyn Miner>, ModelSelectionError> {
        let identity = version_identity(ip).await?;
        let _version = AvalonStockFirmware::get_version(ip).await;
        let mut miner = crate::backends::AvalonMiner::with_reported_model(
            ip,
            identity.model,
            identity.reported_model,
        );
        if let Some(auth) = auth {
            miner.set_auth(auth.clone());
        }
        Ok(miner)
    }
}

struct VersionIdentity {
    model: asic_rs_makes_avalon::models::AvalonMinerModel,
    reported_model: Option<String>,
}

/// Suffix after the family token, such as `1566HU-264`. A bare `Q` or `1566HU` is `None`.
fn reported_model_text(raw: &str) -> Option<String> {
    let raw = raw.trim();
    let family = raw.split('-').next().unwrap_or(raw);
    if family.len() == raw.len() {
        None
    } else {
        Some(raw.to_string())
    }
}

fn family_token(raw: &str) -> String {
    let raw = raw.trim();
    raw.split('-').next().unwrap_or(raw).to_uppercase()
}

async fn version_identity(ip: IpAddr) -> Result<VersionIdentity, ModelSelectionError> {
    let Some(json_data) = util::send_rpc_command(&ip, "version").await else {
        return Err(ModelSelectionError::NoModelResponse);
    };
    let Some(model) = json_data["VERSION"][0]["MODEL"].as_str() else {
        return Err(ModelSelectionError::UnexpectedModelResponse);
    };
    Ok(VersionIdentity {
        reported_model: reported_model_text(model),
        model: AvalonMinerMake::parse_model(family_token(model))?,
    })
}

#[cfg(test)]
mod tests {
    use std::net::{IpAddr, Ipv4Addr};
    use std::str::FromStr;

    use asic_rs_core::traits::miner::GetDeviceInfo;
    use asic_rs_makes_avalon::models::AvalonMinerModel;

    use super::{family_token, reported_model_text};
    use crate::backends::{AvalonAMiner, AvalonQMiner};

    #[test]
    fn hashrate_bin_stays_out_of_the_family_token() {
        assert_eq!(family_token("1566HU-264"), "1566HU");
        assert_eq!(
            AvalonMinerModel::from_str("1566HU").unwrap(),
            AvalonMinerModel::Avalon1566Hu
        );
        assert_eq!(
            reported_model_text("1566HU-264").as_deref(),
            Some("1566HU-264")
        );
        assert_eq!(reported_model_text("1566HU"), None);
        assert_eq!(reported_model_text("Q"), None);
        assert_eq!(
            reported_model_text(" 15Pro-218 ").as_deref(),
            Some("15Pro-218")
        );
    }

    #[test]
    fn reported_model_is_separate_from_the_family_name() {
        let ip = IpAddr::V4(Ipv4Addr::LOCALHOST);
        let hu = AvalonAMiner::with_reported_model(
            ip,
            AvalonMinerModel::Avalon1566Hu,
            Some("1566HU-264".to_string()),
        );
        assert_eq!(hu.get_device_info().model, "Avalon1566Hu");
        assert_eq!(hu.reported_model().as_deref(), Some("1566HU-264"));
        assert_eq!(
            AvalonAMiner::new(ip, AvalonMinerModel::Avalon1566Hu).reported_model(),
            None
        );

        let q = AvalonQMiner::with_reported_model(ip, AvalonMinerModel::AvalonHomeQ, None);
        assert_eq!(q.get_device_info().model, "AvalonHomeQ");
        assert_eq!(q.reported_model(), None);
    }
}
