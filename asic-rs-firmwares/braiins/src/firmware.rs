use std::{fmt, fmt::Display, net::IpAddr};

use asic_rs_core::traits::model::MinerModelAlgorithm;
use asic_rs_core::{
    data::{
        command::DiscoveryCommand,
        device::{HashAlgorithm, MinerHardware},
    },
    discovery::{HTTP_WEB_ROOT, RPC_VERSION},
    errors::ModelSelectionError,
    traits::{
        discovery::DiscoveryCommands,
        entry::FirmwareEntry,
        firmware::MinerFirmware,
        identification::{FirmwareIdentification, WebResponse},
        make::MinerMake,
        miner::{Miner, MinerAuth, MinerConstructor},
        model::{MinerModel, UnknownMinerModel},
    },
    util,
};
use asic_rs_makes_antminer::{make::AntMinerMake, models::AntMinerModel};
use asic_rs_makes_braiins::{make::BraiinsMake, models::BraiinsModel};
use async_trait::async_trait;
use reqwest::StatusCode;
use serde_json::json;

use crate::backends::legacy::BraiinsLegacy;

const MODEL_QUERY: &str = "{ bosminer { info { modelName } } }";

#[derive(Clone)]
pub enum BraiinsCompatibleModel {
    AntMiner(AntMinerModel),
    Braiins(BraiinsModel),
    Unknown(UnknownMinerModel),
}

impl Display for BraiinsCompatibleModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AntMiner(m) => m.fmt(f),
            Self::Braiins(m) => m.fmt(f),
            Self::Unknown(m) => m.fmt(f),
        }
    }
}

impl From<BraiinsCompatibleModel> for MinerHardware {
    fn from(model: BraiinsCompatibleModel) -> Self {
        match model {
            BraiinsCompatibleModel::AntMiner(m) => m.into(),
            BraiinsCompatibleModel::Braiins(m) => m.into(),
            BraiinsCompatibleModel::Unknown(m) => m.into(),
        }
    }
}

impl MinerModel for BraiinsCompatibleModel {
    fn make_name(&self) -> String {
        match self {
            Self::AntMiner(m) => m.make_name(),
            Self::Braiins(m) => m.make_name(),
            Self::Unknown(m) => m.make_name(),
        }
    }
    fn is_known(&self) -> bool {
        match self {
            Self::AntMiner(m) => m.is_known(),
            Self::Braiins(m) => m.is_known(),
            Self::Unknown(m) => m.is_known(),
        }
    }
}

impl MinerModelAlgorithm for BraiinsCompatibleModel {
    fn hash_algorithm(&self) -> HashAlgorithm {
        match self {
            Self::AntMiner(m) => m.hash_algorithm(),
            Self::Braiins(m) => m.hash_algorithm(),
            Self::Unknown(m) => m.hash_algorithm(),
        }
    }
}

#[derive(Default, Debug)]
pub struct BraiinsFirmware {}

impl BraiinsFirmware {
    fn parse_model(model: &str) -> BraiinsCompatibleModel {
        let model = model
            .to_uppercase()
            .replace("BITMAIN ", "")
            .replace("S19XP", "S19 XP");

        let antminer = AntMinerMake::parse_model(model.clone())
            .ok()
            .filter(MinerModel::is_known)
            .map(BraiinsCompatibleModel::AntMiner);

        let braiins = BraiinsMake::parse_model(model.clone())
            .ok()
            .filter(MinerModel::is_known)
            .map(BraiinsCompatibleModel::Braiins);

        antminer
            .or(braiins)
            .unwrap_or(BraiinsCompatibleModel::Unknown(UnknownMinerModel {
                name: model,
            }))
    }

    /// Find the model of a Braiins OS+ release without the GraphQL API, such
    /// as 21.04. These releases answer the model query with 404, and bosminer
    /// reports the model through its cgminer-compatible RPC API instead.
    pub(crate) async fn get_legacy_model(ip: IpAddr) -> Option<BraiinsCompatibleModel> {
        Self::get_legacy_model_on_ports(ip, 80, 4028).await
    }

    async fn get_legacy_model_on_ports(
        ip: IpAddr,
        web_port: u16,
        rpc_port: u16,
    ) -> Option<BraiinsCompatibleModel> {
        if !Self::lacks_graphql(ip, web_port).await {
            return None;
        }
        // Releases built on BOSer answer as "BOSer" instead.
        let version = util::send_rpc_command_on_port(&ip, "version", rpc_port).await?;
        version.pointer("/VERSION/0/BOSminer")?;

        let details = util::send_rpc_command_on_port(&ip, "devdetails", rpc_port).await?;
        let model = details
            .get("DEVDETAILS")?
            .as_array()?
            .iter()
            .find_map(|chain| {
                chain
                    .get("Model")?
                    .as_str()
                    .filter(|model| !model.is_empty())
            })?;
        Some(Self::parse_model(model))
    }

    /// Return whether the web server answers the model query with 404. No
    /// answer, or any other, leaves the miner to the GraphQL backends.
    async fn lacks_graphql(ip: IpAddr, port: u16) -> bool {
        let Ok(client) = util::build_discovery_client() else {
            return false;
        };
        client
            .post(format!("http://{ip}:{port}/graphql"))
            .json(&json!({ "query": MODEL_QUERY }))
            .send()
            .await
            .is_ok_and(|response| response.status() == StatusCode::NOT_FOUND)
    }
}

impl Display for BraiinsFirmware {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Braiins")
    }
}

impl DiscoveryCommands for BraiinsFirmware {
    fn get_discovery_commands(&self) -> Vec<DiscoveryCommand> {
        vec![RPC_VERSION, HTTP_WEB_ROOT]
    }
}

#[async_trait]
impl MinerFirmware for BraiinsFirmware {
    type Model = BraiinsCompatibleModel;

    async fn get_model(ip: IpAddr) -> Result<Self::Model, ModelSelectionError> {
        if let Some(json_data) = util::send_graphql_command(&ip, MODEL_QUERY).await
            && let Some(model_str) = json_data["data"]["bosminer"]["info"]["modelName"].as_str()
        {
            return Ok(Self::parse_model(model_str));
        }

        Err(ModelSelectionError::NoModelResponse)
    }

    async fn get_version(ip: IpAddr) -> Option<semver::Version> {
        let response =
            util::send_graphql_command(&ip, "{ bos { info { version { full } } } }").await?;

        let full = response["data"]["bos"]["info"]["version"]["full"].as_str()?;

        crate::backends::util::parse_bos_version(full)
    }
}

impl FirmwareIdentification for BraiinsFirmware {
    fn identify_rpc(&self, response: &str) -> bool {
        response.contains("BOSMINER") || response.contains("BOSER")
    }

    fn identify_web(&self, response: &WebResponse<'_>) -> bool {
        response.body.contains("Braiins OS")
    }
}

#[async_trait]
impl FirmwareEntry for BraiinsFirmware {
    async fn build_miner(
        &self,
        ip: IpAddr,
        auth: Option<&MinerAuth>,
    ) -> Result<Box<dyn Miner>, ModelSelectionError> {
        let mut miner: Box<dyn Miner> = match BraiinsFirmware::get_model(ip).await {
            Ok(model) => {
                let version = BraiinsFirmware::get_version(ip).await;
                crate::backends::Braiins::new(ip, model, version)
            }
            Err(err) => {
                let model = BraiinsFirmware::get_legacy_model(ip).await.ok_or(err)?;
                Box::new(BraiinsLegacy::new(ip, model))
            }
        };
        if let Some(auth) = auth {
            miner.set_auth(auth.clone());
        }
        Ok(miner)
    }
}

#[cfg(test)]
mod tests {
    use std::{str::FromStr, sync::Arc, time::Duration};

    use anyhow::Context;
    use asic_rs_core::test::util::get_miner;
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
        task::JoinHandle,
    };

    use super::*;
    use crate::test::{
        http::{MockResponse, MockSequenceServer, mock_sequence_server},
        json::{v21_04, v21_09},
    };

    const LOCALHOST: IpAddr = IpAddr::V4(std::net::Ipv4Addr::LOCALHOST);

    /// Answer one RPC connection per reply with the reply for the command it
    /// sends, and return the commands in the order they arrived.
    async fn mock_rpc_server(
        replies: Vec<(&'static str, &'static str)>,
    ) -> anyhow::Result<(u16, JoinHandle<anyhow::Result<Vec<String>>>)> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let port = listener.local_addr()?.port();
        let task = tokio::spawn(async move {
            let mut commands = Vec::with_capacity(replies.len());
            for _ in 0..replies.len() {
                let (mut socket, _) =
                    tokio::time::timeout(Duration::from_secs(2), listener.accept())
                        .await
                        .context("timed out waiting for an RPC command")??;
                let mut request = Vec::new();
                let command = loop {
                    let mut chunk = [0_u8; 256];
                    let read = socket.read(&mut chunk).await?;
                    anyhow::ensure!(read > 0, "connection closed before a command arrived");
                    request.extend_from_slice(&chunk[..read]);
                    if let Ok(request) = serde_json::from_slice::<serde_json::Value>(&request) {
                        break request["command"].as_str().unwrap_or_default().to_owned();
                    }
                };
                let (_, reply) = replies
                    .iter()
                    .find(|(name, _)| *name == command)
                    .with_context(|| format!("unexpected RPC command {command}"))?;
                socket.write_all(reply.as_bytes()).await?;
                commands.push(command);
            }
            Ok(commands)
        });
        Ok((port, task))
    }

    fn not_found() -> MockResponse {
        MockResponse {
            status: "404 Not Found",
            headers: &[],
            body: "",
        }
    }

    #[tokio::test]
    async fn legacy_model_comes_from_rpc_when_graphql_is_missing() -> anyhow::Result<()> {
        let MockSequenceServer {
            port: web_port,
            task: web,
        } = mock_sequence_server(vec![not_found()]).await?;
        let (rpc_port, rpc) = mock_rpc_server(vec![
            ("version", v21_04::VERSION_COMMAND),
            ("devdetails", v21_04::DEVDETAILS_COMMAND),
        ])
        .await?;

        let model = BraiinsFirmware::get_legacy_model_on_ports(LOCALHOST, web_port, rpc_port).await;

        assert!(matches!(
            model,
            Some(BraiinsCompatibleModel::AntMiner(AntMinerModel::S9))
        ));
        let requests = web.await??;
        assert!(requests[0].starts_with("POST /graphql HTTP/1.1\r\n"));
        assert_eq!(rpc.await??, ["version", "devdetails"]);
        Ok(())
    }

    #[tokio::test]
    async fn miner_that_answers_graphql_is_not_legacy() -> anyhow::Result<()> {
        let MockSequenceServer {
            port: web_port,
            task: web,
        } = mock_sequence_server(vec![MockResponse::ok(
            r#"{"data":{"bosminer":{"info":{"modelName":"Antminer S9"}}}}"#,
        )])
        .await?;
        let rpc = TcpListener::bind("127.0.0.1:0").await?;
        let rpc_port = rpc.local_addr()?.port();

        let model = BraiinsFirmware::get_legacy_model_on_ports(LOCALHOST, web_port, rpc_port).await;

        assert!(model.is_none());
        web.await??;
        assert!(
            tokio::time::timeout(Duration::from_millis(100), rpc.accept())
                .await
                .is_err(),
            "the RPC API was queried"
        );
        Ok(())
    }

    #[tokio::test]
    async fn boser_is_not_legacy() -> anyhow::Result<()> {
        let MockSequenceServer {
            port: web_port,
            task: web,
        } = mock_sequence_server(vec![not_found()]).await?;
        let (rpc_port, rpc) = mock_rpc_server(vec![("version", v21_09::VERSION_COMMAND)]).await?;

        let model = BraiinsFirmware::get_legacy_model_on_ports(LOCALHOST, web_port, rpc_port).await;

        assert!(model.is_none());
        web.await??;
        assert_eq!(rpc.await??, ["version"]);
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires live miner; set MINER_IP"]
    async fn parse_data_live_test_auto_detect() -> anyhow::Result<()> {
        let ip_str = std::env::var("MINER_IP").context("MINER_IP is not set")?;
        let ip =
            IpAddr::from_str(&ip_str).with_context(|| format!("invalid MINER_IP: {ip_str}"))?;

        let miner = get_miner(ip, Arc::new(BraiinsFirmware::default()))
            .await?
            .context("no miner detected at MINER_IP")?;
        let miner_data = miner.get_data().await;
        let mut miner_data_print = miner_data.clone();
        for hashboard in &mut miner_data_print.hashboards {
            hashboard.chips.clear();
        }
        println!("data {}", serde_json::to_string_pretty(&miner_data_print)?);

        println!(
            "pools {}",
            serde_json::to_string_pretty(&miner.get_pools_config().await?)?
        );

        assert_eq!(miner_data.ip, ip);
        assert!(miner_data.timestamp > 0);
        assert!(!miner_data.schema_version.is_empty());

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires live miner; set MINER_IP"]
    async fn restore_stock_os_support_live_test_auto_detect() -> anyhow::Result<()> {
        let ip_str = std::env::var("MINER_IP").context("MINER_IP is not set")?;
        let ip =
            IpAddr::from_str(&ip_str).with_context(|| format!("invalid MINER_IP: {ip_str}"))?;

        let miner = get_miner(ip, Arc::new(BraiinsFirmware::default()))
            .await?
            .context("no miner detected at MINER_IP")?;

        anyhow::ensure!(
            miner.supports_restore_stock_os(),
            "miner does not advertise restore stock OS support"
        );
        println!("supports_restore_stock_os true");

        Ok(())
    }

    #[tokio::test]
    #[ignore = "DESTRUCTIVE: restores stock OS; set MINER_IP"]
    async fn restore_stock_os_live_test_auto_detect() -> anyhow::Result<()> {
        let ip_str = std::env::var("MINER_IP").context("MINER_IP is not set")?;
        let ip =
            IpAddr::from_str(&ip_str).with_context(|| format!("invalid MINER_IP: {ip_str}"))?;

        let miner = get_miner(ip, Arc::new(BraiinsFirmware::default()))
            .await?
            .context("no miner detected at MINER_IP")?;

        anyhow::ensure!(
            miner.supports_restore_stock_os(),
            "miner does not advertise restore stock OS support"
        );
        let result = miner.restore_stock_os().await?;

        println!("restore stock OS result: {result:?}");
        assert!(result.accepted);

        Ok(())
    }
}
