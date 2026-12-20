use std::{
    fmt::{self, Display},
    net::IpAddr,
};

use asic_rs_core::{
    data::{
        command::DiscoveryCommand,
        device::{HashAlgorithm, MinerHardware},
    },
    errors::ModelSelectionError,
    traits::{
        discovery::DiscoveryCommands,
        entry::FirmwareEntry,
        firmware::MinerFirmware,
        identification::{FirmwareIdentification, WebResponse},
        make::MinerMake,
        miner::{Miner, MinerAuth},
        model::{MinerModel, MinerModelAlgorithm, UnknownMinerModel},
    },
    util,
};
use asic_rs_makes_antminer::{make::AntMinerMake, models::AntMinerModel};
use asic_rs_makes_bitaxe::{make::BitaxeMake, models::BitaxeModel};
use async_trait::async_trait;
use serde_json::Value;

/// Mujina's REST API port: ASCII "M" (77) and "U" (85).
pub const MUJINA_API_PORT: u16 = 7785;

/// The miner snapshot, which also identifies Mujina during discovery.
pub(crate) const MINER_PATH: &str = "/api/v0/miner";

const DISCOVERY_MINER: DiscoveryCommand = DiscoveryCommand::Web {
    command: MINER_PATH,
    port: MUJINA_API_PORT,
};

/// Hardware Mujina is running on. Mujina drives other makers' boards, so
/// the model comes from the board it reports.
#[derive(Clone, Debug)]
pub enum MujinaCompatibleModel {
    AntMiner(AntMinerModel),
    Bitaxe(BitaxeModel),
    Unknown(UnknownMinerModel),
}

impl Display for MujinaCompatibleModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AntMiner(m) => m.fmt(f),
            Self::Bitaxe(m) => m.fmt(f),
            Self::Unknown(m) => m.fmt(f),
        }
    }
}

impl From<MujinaCompatibleModel> for MinerHardware {
    fn from(model: MujinaCompatibleModel) -> Self {
        match model {
            MujinaCompatibleModel::AntMiner(m) => m.into(),
            MujinaCompatibleModel::Bitaxe(m) => m.into(),
            MujinaCompatibleModel::Unknown(m) => m.into(),
        }
    }
}

impl MinerModel for MujinaCompatibleModel {
    fn make_name(&self) -> String {
        match self {
            Self::AntMiner(m) => m.make_name(),
            Self::Bitaxe(m) => m.make_name(),
            Self::Unknown(m) => m.make_name(),
        }
    }
    fn is_known(&self) -> bool {
        match self {
            Self::AntMiner(m) => m.is_known(),
            Self::Bitaxe(m) => m.is_known(),
            Self::Unknown(m) => m.is_known(),
        }
    }
}

impl MinerModelAlgorithm for MujinaCompatibleModel {
    fn hash_algorithm(&self) -> HashAlgorithm {
        match self {
            Self::AntMiner(m) => m.hash_algorithm(),
            Self::Bitaxe(m) => m.hash_algorithm(),
            Self::Unknown(m) => m.hash_algorithm(),
        }
    }
}

/// Picks the model from the first board's model string, e.g.
/// "Antminer S9" or "Bitaxe Gamma".
pub(crate) fn model_from_board(name: &str) -> MujinaCompatibleModel {
    let upper = name.trim().to_uppercase();
    if upper.starts_with("ANTMINER ") {
        let model = AntMinerMake::parse_model(upper.clone())
            .ok()
            .filter(MinerModel::is_known);
        if let Some(model) = model {
            return MujinaCompatibleModel::AntMiner(model);
        }
    }
    if upper.starts_with("BITAXE ")
        && let Some(rest) = name.trim().get("Bitaxe ".len()..)
    {
        let model = BitaxeMake::parse_model(rest.to_string())
            .ok()
            .filter(MinerModel::is_known);
        if let Some(model) = model {
            return MujinaCompatibleModel::Bitaxe(model);
        }
    }
    MujinaCompatibleModel::Unknown(UnknownMinerModel {
        name: name.trim().to_string(),
    })
}

#[derive(Default, Debug)]
pub struct MujinaFirmware {}

impl Display for MujinaFirmware {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Mujina")
    }
}

impl DiscoveryCommands for MujinaFirmware {
    fn get_discovery_commands(&self) -> Vec<DiscoveryCommand> {
        vec![DISCOVERY_MINER]
    }
}

#[async_trait]
impl MinerFirmware for MujinaFirmware {
    type Model = MujinaCompatibleModel;

    async fn get_model(ip: IpAddr) -> Result<Self::Model, ModelSelectionError> {
        let (body, _, status) = util::send_web_command_on_port(&ip, MINER_PATH, MUJINA_API_PORT)
            .await
            .ok_or(ModelSelectionError::NoModelResponse)?;
        if !status.is_success() {
            return Err(ModelSelectionError::NoModelResponse);
        }
        let miner: Value = serde_json::from_str(&body)
            .map_err(|_| ModelSelectionError::UnexpectedModelResponse)?;
        // The model comes from the first board. A miner still bringing its
        // boards up has none yet, so it is not identified until it does.
        miner
            .get("boards")
            .and_then(Value::as_array)
            .and_then(|boards| boards.first())
            .and_then(|board| board.get("model"))
            .and_then(Value::as_str)
            .map(model_from_board)
            .ok_or(ModelSelectionError::NoModelResponse)
    }

    async fn get_version(_ip: IpAddr) -> Option<semver::Version> {
        // The API does not report Mujina's version.
        None
    }
}

impl FirmwareIdentification for MujinaFirmware {
    fn identify_web(&self, response: &WebResponse<'_>) -> bool {
        // Keys from Mujina's /api/v0/miner response.
        response.status == 200
            && response.body.contains("\"uptime_secs\"")
            && response.body.contains("\"shares_submitted\"")
            && response.body.contains("\"boards\"")
    }

    /// Mujina can run from RAM on a machine whose own firmware still
    /// serves a web page, such as Braiins OS on an S9.
    fn runs_on_other_firmware(&self) -> bool {
        true
    }
}

#[async_trait]
impl FirmwareEntry for MujinaFirmware {
    async fn build_miner(
        &self,
        ip: IpAddr,
        _auth: Option<&MinerAuth>,
    ) -> Result<Box<dyn Miner>, ModelSelectionError> {
        let model = MujinaFirmware::get_model(ip).await?;
        Ok(crate::backends::new_miner(ip, model, None))
    }
}

#[cfg(test)]
mod tests {
    use std::{str::FromStr, sync::Arc};

    use anyhow::Context;
    use asic_rs_core::test::util::get_miner;

    use super::*;

    async fn live_miner() -> anyhow::Result<Box<dyn Miner>> {
        let ip_str = std::env::var("MINER_IP").context("MINER_IP is not set")?;
        let ip =
            IpAddr::from_str(&ip_str).with_context(|| format!("invalid MINER_IP: {ip_str}"))?;
        get_miner(ip, Arc::new(MujinaFirmware::default()))
            .await?
            .context("no Mujina miner at MINER_IP")
    }

    #[tokio::test]
    #[ignore = "requires live miner with its API listening on the network; set MINER_IP"]
    async fn parse_data_live_test_auto_detect() -> anyhow::Result<()> {
        let miner = live_miner().await?;
        let miner_data = miner.get_data().await;
        println!("data {}", serde_json::to_string_pretty(&miner_data)?);

        assert!(miner_data.timestamp > 0);
        assert!(miner_data.hashrate.is_some());
        Ok(())
    }

    #[test]
    fn models_come_from_the_board() {
        assert!(matches!(
            model_from_board("Antminer S9"),
            MujinaCompatibleModel::AntMiner(AntMinerModel::S9)
        ));
        assert!(matches!(
            model_from_board("Bitaxe Gamma"),
            MujinaCompatibleModel::Bitaxe(BitaxeModel::Gamma)
        ));
        assert!(matches!(
            model_from_board("EmberOne00"),
            MujinaCompatibleModel::Unknown(_)
        ));
    }

    #[test]
    fn identifies_the_miner_snapshot() {
        let fw = MujinaFirmware::default();
        let body = r#"{"uptime_secs":5,"hashrate":0,"shares_submitted":0,"paused":false,"boards":[],"sources":[]}"#;
        let ok = WebResponse {
            body,
            auth_header: "",
            algo_header: "",
            redirect_header: "",
            status: 200,
        };
        assert!(fw.identify_web(&ok));
        let other = WebResponse {
            body: "<html>Braiins OS</html>",
            ..ok
        };
        assert!(!fw.identify_web(&other));
    }
}
