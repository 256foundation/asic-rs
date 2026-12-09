use std::{fmt, fmt::Display, net::IpAddr};

use asic_rs_core::data::device::{HashAlgorithm, MinerHardware};
use asic_rs_core::traits::model::{MinerModelAlgorithm, UnknownMinerModel};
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
        miner::{HasDefaultAuth, Miner, MinerAuth, MinerConstructor},
        model::MinerModel,
    },
    util::{build_discovery_client, send_rpc_command},
};
use asic_rs_makes_antminer::make::AntMinerMake;
use asic_rs_makes_antminer::models::AntMinerModel;
use async_trait::async_trait;
use diqwest::WithDigestAuth;
use jiff::civil::DateTime;
use reqwest::{Response, StatusCode};
use serde_json::Value;

#[derive(Clone)]
pub enum AntMinerCompatibleModel {
    AntMiner(AntMinerModel),
    Unknown(UnknownMinerModel),
}

impl Display for AntMinerCompatibleModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AntMiner(m) => m.fmt(f),
            Self::Unknown(m) => m.fmt(f),
        }
    }
}

impl From<AntMinerCompatibleModel> for MinerHardware {
    fn from(model: AntMinerCompatibleModel) -> Self {
        match model {
            AntMinerCompatibleModel::AntMiner(m) => m.into(),
            AntMinerCompatibleModel::Unknown(m) => m.into(),
        }
    }
}

impl MinerModel for AntMinerCompatibleModel {
    fn make_name(&self) -> String {
        match self {
            Self::AntMiner(m) => m.make_name(),
            Self::Unknown(m) => m.make_name(),
        }
    }
    fn is_known(&self) -> bool {
        match self {
            Self::AntMiner(m) => m.is_known(),
            Self::Unknown(m) => m.is_known(),
        }
    }
}

impl MinerModelAlgorithm for AntMinerCompatibleModel {
    fn hash_algorithm(&self) -> HashAlgorithm {
        match self {
            Self::AntMiner(m) => m.hash_algorithm(),
            Self::Unknown(m) => m.hash_algorithm(),
        }
    }
}

#[derive(Default, Debug)]
pub struct AntMinerStockFirmware {}

impl Display for AntMinerStockFirmware {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "AntMiner Stock")
    }
}

impl DiscoveryCommands for AntMinerStockFirmware {
    fn get_discovery_commands(&self) -> Vec<DiscoveryCommand> {
        vec![RPC_VERSION, HTTP_WEB_ROOT]
    }
}

fn parse_model_response(
    json_data: Value,
    model_key: &str,
) -> Result<AntMinerCompatibleModel, ModelSelectionError> {
    let model = json_data[model_key].as_str().unwrap_or("").to_uppercase();

    // When stock firmware cannot name the product it reports the hashboard
    // part name as the model (for example "Antminer BHB68701"). Some builds
    // still carry the real product in `product_type`, so prefer it only when
    // the model field itself is not a known model.
    if !AntMinerMake::parse_model(model.clone()).is_ok_and(|m| m.is_known())
        && let Some(product) = json_data["product_type"].as_str()
        && let Ok(product_model) = AntMinerMake::parse_model(product.to_uppercase())
        && product_model.is_known()
    {
        return Ok(AntMinerCompatibleModel::AntMiner(product_model));
    }

    if model == "ANTMINER BHB42XXX" {
        Ok(AntMinerCompatibleModel::Unknown(UnknownMinerModel {
            name: model,
        }))
    } else {
        AntMinerMake::parse_model(model).map(AntMinerCompatibleModel::AntMiner)
    }
}

fn parse_rpc_model(data: &Value) -> Result<AntMinerCompatibleModel, ModelSelectionError> {
    let info = data["VERSION"]
        .as_array()
        .and_then(|rows| rows.first())
        .ok_or(ModelSelectionError::UnexpectedModelResponse)?;
    let model = info["Type"]
        .as_str()
        .filter(|name| !name.trim().is_empty())
        .ok_or(ModelSelectionError::UnexpectedModelResponse)?;
    parse_model_response(serde_json::json!({"miner_type": model}), "miner_type")
}

/// Fetch the model using unauthenticated RPC when web access fails.
async fn get_model_with_rpc(ip: IpAddr) -> Result<AntMinerCompatibleModel, ModelSelectionError> {
    let data = send_rpc_command(&ip, "version")
        .await
        .ok_or(ModelSelectionError::NoModelResponse)?;
    parse_rpc_model(&data)
}

fn parse_rpc_version(data: &Value) -> Option<semver::Version> {
    data["VERSION"][0]["CompileTime"]
        .as_str()
        .and_then(parse_version_date)
}

/// Fetch the firmware version using unauthenticated RPC when web access fails.
async fn get_version_with_rpc(ip: IpAddr) -> Option<semver::Version> {
    let data = send_rpc_command(&ip, "version").await?;
    parse_rpc_version(&data)
}

/// Fetch the model from a miner using digest auth.
async fn get_model_with_auth(
    ip: IpAddr,
    auth: &MinerAuth,
) -> Result<AntMinerCompatibleModel, ModelSelectionError> {
    let client = build_discovery_client()?;
    let response: Option<Response> = client
        .get(format!("http://{ip}/cgi-bin/miner_type.cgi"))
        .send_digest_auth((auth.username(), auth.password()))
        .await
        .ok();

    let Some(response) = response else {
        return Err(ModelSelectionError::NoModelResponse);
    };

    let (response, model_key) = if response.status() == StatusCode::NOT_FOUND {
        let fallback_response: Option<Response> = client
            .get(format!("http://{ip}/cgi-bin/get_system_info.cgi"))
            .send_digest_auth((auth.username(), auth.password()))
            .await
            .ok();

        let Some(response) = fallback_response else {
            return Err(ModelSelectionError::NoModelResponse);
        };

        (response, "minertype")
    } else {
        (response, "miner_type")
    };

    if let Ok(json_data) = response.json::<Value>().await {
        parse_model_response(json_data, model_key)
    } else {
        Err(ModelSelectionError::UnexpectedModelResponse)
    }
}

pub(crate) fn parse_version_date(fw_version: &str) -> Option<semver::Version> {
    let cleaned: String = {
        let mut parts: Vec<&str> = fw_version.split_whitespace().collect();
        if parts.len() > 4 {
            parts.remove(4); // remove time zone
        }
        // Some S21 XP Hydro stock firmware reports its 2026 build year as 20266, see #469.
        if let Some(year) = parts.last_mut()
            && *year == "20266"
        {
            *year = "2026";
        }
        parts.join(" ")
    };

    let dt = DateTime::strptime("%a %b %e %H:%M:%S %Y", &cleaned).ok()?;

    Some(semver::Version::new(
        dt.year() as u64,
        dt.month() as u64,
        dt.day() as u64,
    ))
}

/// Fetch the firmware version from a miner using digest auth.
async fn get_version_with_auth(ip: IpAddr, auth: &MinerAuth) -> Option<semver::Version> {
    let client = build_discovery_client().ok()?;
    if let Ok(response) = client
        .get(format!("http://{ip}/cgi-bin/summary.cgi"))
        .send_digest_auth((auth.username(), auth.password()))
        .await
        && let Ok(data) = response.json::<Value>().await
        && let Some(version) = data["INFO"]["CompileTime"]
            .as_str()
            .and_then(parse_version_date)
    {
        return Some(version);
    }

    // Older stock firmware (including Z15) has no summary.cgi, but reports
    // the build date through get_system_info.cgi.
    let response: Response = client
        .get(format!("http://{ip}/cgi-bin/get_system_info.cgi"))
        .send_digest_auth((auth.username(), auth.password()))
        .await
        .ok()?;
    let data = response.json::<Value>().await.ok()?;
    data["system_filesystem_version"]
        .as_str()
        .and_then(parse_version_date)
}

#[async_trait]
impl MinerFirmware for AntMinerStockFirmware {
    type Model = AntMinerCompatibleModel;

    /// Uses default web credentials, falling back to unauthenticated RPC.
    /// For custom web credentials, use `build_miner`.
    async fn get_model(ip: IpAddr) -> Result<Self::Model, ModelSelectionError> {
        let default = crate::backends::v2020::AntMinerV2020::default_auth();
        match get_model_with_auth(ip, &default).await {
            Ok(model) => Ok(model),
            Err(_) => get_model_with_rpc(ip).await,
        }
    }

    async fn get_version(ip: IpAddr) -> Option<semver::Version> {
        let default = crate::backends::v2020::AntMinerV2020::default_auth();
        match get_version_with_auth(ip, &default).await {
            Some(version) => Some(version),
            None => get_version_with_rpc(ip).await,
        }
    }
}

impl FirmwareIdentification for AntMinerStockFirmware {
    fn identify_rpc(&self, response: &str) -> bool {
        response.contains("ANTMINER")
    }

    fn identify_web(&self, response: &WebResponse<'_>) -> bool {
        response.status == 401 && response.auth_header.contains("realm=\"antMiner")
    }

    fn is_stock(&self) -> bool {
        true
    }
}

#[async_trait]
impl FirmwareEntry for AntMinerStockFirmware {
    async fn build_miner(
        &self,
        ip: IpAddr,
        auth: Option<&MinerAuth>,
    ) -> Result<Box<dyn Miner>, ModelSelectionError> {
        let default = crate::backends::v2020::AntMinerV2020::default_auth();
        let resolved = auth.unwrap_or(&default);
        // Prefer web identity: some models need its product_type override.
        let model = match get_model_with_auth(ip, resolved).await {
            Ok(model) => model,
            Err(_) => get_model_with_rpc(ip).await?,
        };
        let version = match get_version_with_auth(ip, resolved).await {
            Some(version) => Some(version),
            None => get_version_with_rpc(ip).await,
        };
        let mut miner = crate::backends::AntMiner::new(ip, model, version);
        if let Some(auth) = auth {
            miner.set_auth(auth.clone());
        }
        Ok(miner)
    }
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, net::IpAddr, str::FromStr, sync::Arc, time::Duration};

    use anyhow::Context;
    use asic_rs_core::data::command::MinerCommand;
    use asic_rs_core::data::{
        collector::{DataCollector, DataField},
        hashrate::HashRateUnit,
    };
    use asic_rs_core::test::api::MockAPIClient;
    use asic_rs_core::test::util::get_miner;
    use asic_rs_core::traits::miner::Validate;
    use asic_rs_makes_antminer::models::AntMinerModel;

    use super::*;

    #[test]
    fn legacy_system_info_date_selects_v2018_backend() {
        let version = parse_version_date("Fri Jul 3 11:39:06 CST 2020").unwrap();
        assert_eq!(version, semver::Version::new(2020, 7, 3));
        assert!(crate::backends::v2018::AntMinerV2018::validate(Some(
            &version
        )));

        assert!(parse_version_date("FR-1.12(251009-S21)").is_none());
    }

    #[test]
    fn overlong_compile_time_year_selects_current_backend() {
        let version = parse_version_date("Thu Jan 8 15:44:15 CST 20266").unwrap();
        assert_eq!(version, semver::Version::new(2026, 1, 8));
        assert!(crate::backends::v2023_07::AntMinerV202307::validate(Some(
            &version
        )));
        assert!(parse_version_date("Thu Jan 8 15:44:15 CST 20267").is_none());
    }

    #[tokio::test]
    async fn stock_hydro_rpc_labels_preserve_five_second_sha256_rate() -> anyhow::Result<()> {
        for (label, expected_model, build_date, current_ghs) in [
            (
                "Antminer S19 XP+ Hyd.",
                "ANTMINER S19 XP+ HYD.",
                "Sat Oct 26 19:25:18 CST 2024",
                301_250.0,
            ),
            (
                "Antminer U3S21EXPH",
                "ANTMINER U3S21EXPH",
                "Wed Nov 19 16:00:35 CST 2025",
                431_250.0,
            ),
            (
                "Antminer S23e U2H",
                "ANTMINER S23E-U2H",
                "Mon Sep 21 19:25:05 CST 2026",
                875_500.0,
            ),
            (
                "ANTMINER S23E-U2H",
                "ANTMINER S23E-U2H",
                "Mon Sep 21 19:25:05 CST 2026",
                0.0,
            ),
        ] {
            // Reduced stock `version` and `summary` responses with synthetic values.
            let identification = serde_json::json!({"VERSION": [{
                "Type": label, "CompileTime": build_date
            }]});
            let model = parse_rpc_model(&identification)?;
            let version = parse_rpc_version(&identification).context("stock build date")?;
            let miner = crate::backends::AntMiner::new([127, 0, 0, 1].into(), model, Some(version));
            let mock_api = MockAPIClient::new(HashMap::from([(
                MinerCommand::RPC {
                    command: "summary",
                    parameters: None,
                },
                serde_json::json!({"SUMMARY": [{"GHS 5s": current_ghs, "GHS av": current_ghs + 10_000.0}]}),
            )]));
            let mut collector = DataCollector::new_with_client(miner.as_ref(), &mock_api);
            let report = collector.collect_report(&[DataField::Hashrate]).await;
            assert_eq!(report.diagnostics.failed_commands, 0, "{label}");
            let data = miner.parse_data(report.values);

            assert_eq!(data.device_info.model, expected_model);
            assert_eq!(data.device_info.algo, HashAlgorithm::SHA256);
            let rate = data.hashrate.context("five-second stock rate")?;
            assert_eq!(rate.algo, HashAlgorithm::SHA256);
            assert_eq!(rate.unit, HashRateUnit::TeraHash);
            assert!((rate.value - current_ghs / 1_000.0).abs() < 1e-9, "{label}");
        }
        Ok(())
    }

    #[tokio::test]
    async fn stock_rpc_exposes_expected_and_reported_hashboard_counts() -> anyhow::Result<()> {
        use serde_json::json;

        for (label, build, chips, chain_rate, display_rate, display_unit, expected_rate) in [
            (
                "Antminer KS7",
                "Wed Feb 25 16:01:33 CST 2026",
                108,
                13_700.0,
                "41000.0 GH/s",
                HashRateUnit::TeraHash,
                13.7,
            ),
            (
                "Antminer S19x88 Hiveon",
                "Wed Feb 4 20:37:14 UTC 2026",
                88,
                21_000.0,
                "65000.0 GH/s",
                HashRateUnit::TeraHash,
                21.0,
            ),
            (
                "Antminer S19 XP+ Hyd.",
                "Sat Oct 26 19:25:18 CST 2024",
                180,
                100_000.0,
                "300000.0 GH/s",
                HashRateUnit::TeraHash,
                100.0,
            ),
            (
                "Antminer U3S21EXPH",
                "Wed Nov 19 16:00:35 CST 2025",
                160,
                145_000.0,
                "435000.0 GH/s",
                HashRateUnit::TeraHash,
                145.0,
            ),
            (
                "Antminer Z15k",
                "Wed Sep 16 15:50:03 CST 2026",
                6,
                0.000_200_05,
                "615.39 Ksol/s",
                HashRateUnit::KiloSol,
                200.05,
            ),
        ] {
            let identity = json!({"VERSION": [{"Type": label, "CompileTime": build}]});
            let miner = crate::backends::AntMiner::new(
                [127, 0, 0, 1].into(),
                parse_rpc_model(&identity)?,
                parse_rpc_version(&identity),
            );
            // Synthetic values use the numeric chain fields observed on the devices.
            let mock_api = MockAPIClient::new(HashMap::from([
                (
                    MinerCommand::RPC {
                        command: "stats",
                        parameters: None,
                    },
                    json!({"STATS": [{}, {
                        "chain_acn1": chips - 1, "chain_rate1": chain_rate,
                        "chain_acn2": 0, "chain_rate2": 0.0,
                    }]}),
                ),
                (
                    MinerCommand::RPC {
                        command: "summary",
                        parameters: None,
                    },
                    json!({"SUMMARY": [{"AV HASHRATE": display_rate}]}),
                ),
            ]));
            let mut collector = DataCollector::new_with_client(miner.as_ref(), &mock_api);
            let data = miner.parse_data(collector.collect(&[DataField::Hashboards]).await);
            let boards = data.hashboards;
            assert_eq!(boards.len(), 3, "{label}");
            assert_eq!(
                boards
                    .iter()
                    .map(|board| board.expected_chips)
                    .collect::<Vec<_>>(),
                vec![Some(chips); 3],
                "{label}"
            );
            assert_eq!(boards[0].working_chips, Some(chips - 1));
            assert_eq!(boards[1].working_chips, Some(0));
            assert_eq!(boards[2].working_chips, None);
            let rate = boards[0].hashrate.as_ref().context("first chain rate")?;
            assert_eq!(rate.unit, display_unit, "{label}");
            assert!((rate.value - expected_rate).abs() < 1e-9, "{label}");
        }
        Ok(())
    }

    #[tokio::test]
    async fn antminer_rpc_model_labels_collect_current_rates_in_algorithm_units()
    -> anyhow::Result<()> {
        use serde_json::json;

        // Reduced firmware responses with synthetic rate values.
        for (label, build, summary, expected_model, expected_hashrate) in [
            (
                "Antminer KS7",
                "Wed Feb 25 16:01:33 CST 2026",
                json!({"GHS 5s": 40250.0, "GHS av": 41000.0, "RT HASHRATE": "40250.00 GH/s"}),
                "ANTMINER KS7",
                json!({"value": 40.25, "unit": "TeraHash", "algo": "KHeavyHash"}),
            ),
            (
                "Antminer S19x88 Hiveon",
                "Wed Feb 4 20:37:14 UTC 2026",
                json!({"GHS 5s": 65250.0, "GHS av": 64000.0}),
                "ANTMINER S19X88 HIVEON",
                json!({"value": 65.25, "unit": "TeraHash", "algo": "SHA256"}),
            ),
            (
                "Antminer Z15k",
                "Wed Sep 16 15:50:03 CST 2026",
                json!({"GHS 5s": 580.25, "GHS av": 610.0, "RT HASHRATE": "580.26 Ksol/s", "AV HASHRATE": "610.00 Ksol/s"}),
                "ANTMINER Z15K",
                json!({"value": 580.25, "unit": "KiloSol", "algo": "Equihash"}),
            ),
        ] {
            let identity = json!({"VERSION": [{"Type": label, "CompileTime": build}]});
            assert!(
                AntMinerStockFirmware::default().identify_rpc(&identity.to_string().to_uppercase())
            );
            let miner = crate::backends::AntMiner::new(
                [127, 0, 0, 1].into(),
                parse_rpc_model(&identity)?,
                parse_rpc_version(&identity),
            );
            let mock_api = MockAPIClient::new(HashMap::from([(
                MinerCommand::RPC {
                    command: "summary",
                    parameters: None,
                },
                json!({"SUMMARY": [summary]}),
            )]));
            let mut collector = DataCollector::new_with_client(miner.as_ref(), &mock_api);
            let report = collector.collect_report(&[DataField::Hashrate]).await;
            assert_eq!(report.diagnostics.failed_commands, 0, "{label}");
            let data = miner.parse_data(report.values);

            assert_eq!(data.device_info.model, expected_model);
            assert_eq!(
                serde_json::to_value(data.device_info.algo)?,
                expected_hashrate["algo"]
            );
            assert_eq!(
                serde_json::to_value(data.hashrate)?,
                expected_hashrate,
                "{label}"
            );
        }

        Ok(())
    }

    #[tokio::test]
    async fn z15e_2021_build_collects_legacy_telemetry() -> anyhow::Result<()> {
        // Read-only responses from an authorized Z15e. System info retains
        // only model, kernel, and build date; no network or pool identity.
        let system_info: Value = serde_json::from_str(include_str!(
            "test/json/v2018/z15e_2021_01_12/get_system_info.json"
        ))?;
        let stats: Value = serde_json::from_str(include_str!(
            "test/json/v2018/z15e_2021_01_12/miner_stats.json"
        ))?;
        let summary: Value =
            serde_json::from_str(include_str!("test/json/v2018/z15e_2021_01_12/summary.json"))?;
        // TCP stats omits a comma between the two STATS objects. Collection
        // must use the valid HTTP response rather than attempting this JSON.
        assert!(
            serde_json::from_str::<Value>(include_str!(
                "test/json/v2018/z15e_2021_01_12/tcp_stats.txt"
            ))
            .is_err()
        );

        let model = parse_model_response(system_info.clone(), "minertype")?;
        assert_eq!(model.to_string(), "Z15e");
        assert_eq!(model.hash_algorithm(), HashAlgorithm::Equihash);
        let version = parse_version_date(
            system_info["system_filesystem_version"]
                .as_str()
                .context("build date")?,
        )
        .context("parsed build date")?;
        assert_eq!(version, semver::Version::new(2021, 1, 12));
        let miner = crate::backends::AntMiner::new([127, 0, 0, 1].into(), model, Some(version));
        let mock_api = MockAPIClient::new(HashMap::from([
            (
                MinerCommand::WebAPI {
                    command: "get_system_info",
                    parameters: None,
                },
                system_info,
            ),
            (
                MinerCommand::WebAPI {
                    command: "miner_stats",
                    parameters: None,
                },
                stats,
            ),
            (
                MinerCommand::RPC {
                    command: "summary",
                    parameters: None,
                },
                summary,
            ),
        ]));
        let mut collector = DataCollector::new_with_client(miner.as_ref(), &mock_api);
        let report = collector
            .collect_report(&[
                DataField::FirmwareVersion,
                DataField::ControlBoardVersion,
                DataField::Hashrate,
                DataField::ExpectedHashrate,
                DataField::Hashboards,
                DataField::Fans,
                DataField::Uptime,
                DataField::Wattage,
            ])
            .await;
        assert_eq!(report.diagnostics.failed_commands, 0);
        let data = miner.parse_data(report.values);

        assert_eq!(data.device_info.model, "Z15e");
        assert_eq!(data.device_info.algo, HashAlgorithm::Equihash);
        assert_eq!(
            data.firmware_version.as_deref(),
            Some("Tue Jan 12 16:16:20 CST 2021")
        );
        assert_eq!(
            data.control_board_version.context("control board")?.name,
            "Xilinx"
        );
        let hashrate = data.hashrate.context("hashrate")?;
        assert_eq!(hashrate.unit, HashRateUnit::KiloSol);
        assert!((hashrate.value - 305.38109).abs() < 0.00001);
        assert_eq!(
            data.expected_hashrate.context("expected hashrate")?.value,
            200.0
        );
        assert_eq!(data.expected_hashboards, Some(3));
        assert_eq!(data.hashboards.len(), 3);
        assert_eq!(data.hashboards[0].active, Some(true));
        assert_eq!(data.hashboards[1].active, Some(false));
        assert_eq!(data.hashboards[2].active, Some(true));
        assert_eq!(data.total_chips, Some(6));
        assert_eq!(
            data.average_temperature
                .context("temperature")?
                .as_celsius(),
            48.5
        );
        assert_eq!(data.hashboards[1].board_temperature, None);
        assert_eq!(
            data.hashboards[0]
                .outlet_chip_temperature
                .context("chip temperature")?
                .as_celsius(),
            70.0
        );
        let board_rate = data.hashboards[0]
            .hashrate
            .as_ref()
            .context("board hashrate")?;
        assert_eq!(board_rate.unit, HashRateUnit::KiloSol);
        assert!((board_rate.value - 146.79).abs() < 0.00001);
        assert_eq!(data.fans.len(), 4);
        assert_eq!(data.uptime, Some(Duration::from_secs(2656)));
        assert_eq!(data.wattage, None);
        assert!(!miner.supports_fan_config());

        Ok(())
    }

    /// Live model detection always yields an [`AntMinerCompatibleModel`], never
    /// a bare [`AntMinerModel`]. When this wrapper failed to forward
    /// `hash_algorithm` every miner reported SHA-256 on real hardware while the
    /// make-level tests passed, so the forwarding is asserted here directly.
    #[test]
    fn wrapper_forwards_hash_algorithm() {
        assert_eq!(
            AntMinerCompatibleModel::AntMiner(AntMinerModel::L9).hash_algorithm(),
            HashAlgorithm::Scrypt
        );
        assert_eq!(
            AntMinerCompatibleModel::AntMiner(AntMinerModel::L11).hash_algorithm(),
            HashAlgorithm::Scrypt
        );
        assert_eq!(
            AntMinerCompatibleModel::AntMiner(AntMinerModel::S21).hash_algorithm(),
            HashAlgorithm::SHA256
        );
        assert_eq!(
            AntMinerCompatibleModel::Unknown(UnknownMinerModel {
                name: "ANTMINER S99".to_string(),
            })
            .hash_algorithm(),
            HashAlgorithm::Unknown
        );
    }

    /// Response captured from a T21 on factory firmware: the model field holds
    /// the hashboard part name and only `product_type` names the product.
    #[test]
    fn board_name_model_falls_back_to_product_type() {
        let response = serde_json::json!({
            "miner_type": "Antminer BHB68701",
            "subtype": "AMLCtrl_BHB6870X",
            "fw_version": "Thu Mar 28 17:39:26 CST 2024",
            "product_type": "Antminer T21"
        });

        let model = parse_model_response(response, "miner_type").unwrap();

        assert!(matches!(
            model,
            AntMinerCompatibleModel::AntMiner(AntMinerModel::T21)
        ));
        let hardware = MinerHardware::from(model);
        assert_eq!(hardware.fans, Some(4));
        assert_eq!(hardware.boards, Some(vec![Some(108); 3]));
    }

    #[test]
    fn known_model_ignores_product_type() {
        let response = serde_json::json!({
            "miner_type": "Antminer S21",
            "product_type": "Antminer T21"
        });

        let model = parse_model_response(response, "miner_type").unwrap();

        assert!(matches!(
            model,
            AntMinerCompatibleModel::AntMiner(AntMinerModel::S21)
        ));
    }

    /// Without a usable `product_type` a board name stays unrecognised.
    #[test]
    fn board_name_model_without_product_type_stays_unknown() {
        for response in [
            serde_json::json!({
                "miner_type": "Antminer H6HB70701",
                "subtype": "zynq7007_H6HB70701",
                "fw_version": "Mon Jan  6 15:35:28 CST 2025"
            }),
            serde_json::json!({
                "miner_type": "Antminer HHB68XXX",
                "subtype": "zynq7007_HHB68XXX",
                "product_type": "Antminer HHB68XXX"
            }),
            serde_json::json!({
                "miner_type": "Antminer BHB42XXX",
                "subtype": "AMLCtrl_BHB42XXX"
            }),
        ] {
            let model = parse_model_response(response, "miner_type").unwrap();

            assert!(!model.is_known(), "{model}");
            assert_eq!(MinerHardware::from(model).boards, None);
        }
    }

    #[tokio::test]
    #[ignore = "requires live miner; requests sleep mode and leaves it paused on success; set MINER_IP"]
    async fn pause_live_test_auto_detect() -> anyhow::Result<()> {
        let ip_str = std::env::var("MINER_IP").context("MINER_IP is not set")?;
        let ip =
            IpAddr::from_str(&ip_str).with_context(|| format!("invalid MINER_IP: {ip_str}"))?;

        let miner = get_miner(ip, Arc::new(AntMinerStockFirmware::default()))
            .await?
            .context("no miner detected at MINER_IP")?;

        let pause_result = miner.pause(None).await;
        println!("pause_success={}", matches!(&pause_result, Ok(true)));

        let miner_data = miner.get_data().await;
        println!(
            "hashrate_after_pause_request={}",
            serde_json::to_string(&miner_data.hashrate)?
        );
        let summary_command = MinerCommand::RPC {
            command: "summary",
            parameters: None,
        };
        match miner.get_api_result(&summary_command).await {
            Ok(summary) => {
                let rate = summary
                    .get("SUMMARY")
                    .and_then(|rows| rows.get(0))
                    .map(|row| {
                        let mut rate_fields = serde_json::Map::new();
                        for key in [
                            "rate_5s",
                            "rate_avg",
                            "rate_unit",
                            "MHS 5s",
                            "MHS av",
                            "GHS 5s",
                            "GHS av",
                        ] {
                            if let Some(value) = row.get(key) {
                                rate_fields.insert(key.to_string(), value.clone());
                            }
                        }
                        serde_json::Value::Object(rate_fields)
                    })
                    .unwrap_or(serde_json::Value::Null);
                println!(
                    "raw_summary_hashrate_after_pause_request={}",
                    serde_json::to_string(&rate)?
                );
            }
            Err(error) => println!("raw_summary_error={error:#}"),
        }
        println!("is_mining_after_pause={}", miner_data.is_mining);
        println!(
            "operating_state_after_pause={:?}",
            miner_data.operating_state
        );

        let paused = pause_result?;
        anyhow::ensure!(paused, "miner did not confirm pause/sleep");

        Ok(())
    }
}
