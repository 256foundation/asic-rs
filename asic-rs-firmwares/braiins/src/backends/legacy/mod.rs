use std::{collections::HashMap, net::IpAddr, time::Duration};

use asic_rs_core::{
    config::collector::{ConfigCollector, ConfigField, ConfigLocation},
    data::{
        board::BoardData,
        collector::{
            DataCollector, DataExtensions, DataExtractor, DataField, DataLocation, get_by_pointer,
        },
        command::MinerCommand,
        device::{DeviceInfo, HashAlgorithm},
        fan::FanData,
        hashrate::{HashRate, HashRateUnit},
        miner::TuningTarget,
        pool::{PoolData, PoolGroupData, PoolURL},
    },
    traits::{miner::*, model::MinerModel},
    util::parse_last_share_time,
};
use async_trait::async_trait;
use measurements::{AngularVelocity, Frequency, Power, Temperature, Voltage};
use serde_json::Value;

use crate::{backends::v21_09::rpc::BraiinsRPCAPI, firmware::BraiinsFirmware};

/// bosminer reports the hash chains of an Antminer S9 as IDs 6 to 8, the
/// numbers of their connectors (J6 to J8) on the control board.
const S9_CHAIN_IDS: [u64; 3] = [6, 7, 8];

/// A Braiins OS+ release without the GraphQL API, such as 21.04 on an
/// Antminer S9.
///
/// bosminer's cgminer-compatible RPC API reports the miner's status without a
/// login. This backend reads telemetry from it and has no controls.
#[derive(Debug)]
pub struct BraiinsLegacy {
    pub ip: IpAddr,
    pub rpc: BraiinsRPCAPI,
    pub device_info: DeviceInfo,
}

impl BraiinsLegacy {
    pub fn new(ip: IpAddr, model: impl MinerModel) -> Self {
        BraiinsLegacy {
            ip,
            rpc: BraiinsRPCAPI::new(ip),
            device_info: DeviceInfo::new(model, BraiinsFirmware::default(), HashAlgorithm::SHA256),
        }
    }

    /// Order the hash chains in the RPC replies by board position.
    fn chain_ids(&self, reported: impl IntoIterator<Item = u64>) -> Vec<u64> {
        let mut chain_ids: Vec<u64> = reported.into_iter().collect();
        chain_ids.sort_unstable();
        chain_ids.dedup();

        let s9 = matches!(self.device_info.model.as_str(), "S9" | "S9i" | "S9j");
        if s9 && chain_ids.iter().all(|id| S9_CHAIN_IDS.contains(id)) {
            // A chain that stops reporting leaves its board empty instead of
            // moving the boards after it.
            return S9_CHAIN_IDS.to_vec();
        }
        chain_ids
    }

    fn hashrate(&self, mhs: Option<f64>) -> Option<HashRate> {
        mhs.filter(|value| value.is_finite() && *value >= 0.0)
            .map(|value| {
                HashRate {
                    value,
                    unit: HashRateUnit::MegaHash,
                    algo: self.device_info.algo,
                }
                .as_default_unit()
            })
    }
}

/// Index the rows of an RPC reply by the hash chain they describe.
fn rows_by_chain<'a>(data: Option<&'a Value>, tag: &str) -> HashMap<u64, &'a Value> {
    data.and_then(|data| data.get(tag))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|row| Some((row.get("ID")?.as_u64()?, row)))
        .collect()
}

#[async_trait]
impl APIClient for BraiinsLegacy {
    async fn get_api_result(&self, command: &MinerCommand) -> anyhow::Result<Value> {
        match command {
            MinerCommand::RPC { .. } => self.rpc.get_api_result(command).await,
            _ => Err(anyhow::anyhow!(
                "Unsupported command type for {} API",
                BraiinsFirmware::default()
            )),
        }
    }
}

impl GetConfigsLocations for BraiinsLegacy {
    fn get_configs_locations(&self, _: ConfigField) -> Vec<ConfigLocation> {
        vec![]
    }
}

impl CollectConfigs for BraiinsLegacy {
    fn get_config_collector(&self) -> ConfigCollector<'_> {
        ConfigCollector::new(self)
    }
}

impl GetDataLocations for BraiinsLegacy {
    fn get_locations(&self, data_field: DataField) -> Vec<DataLocation> {
        const RPC_VERSION: MinerCommand = MinerCommand::RPC {
            command: "version",
            parameters: None,
        };
        const RPC_SUMMARY: MinerCommand = MinerCommand::RPC {
            command: "summary",
            parameters: None,
        };
        const RPC_DEVS: MinerCommand = MinerCommand::RPC {
            command: "devs",
            parameters: None,
        };
        const RPC_DEVDETAILS: MinerCommand = MinerCommand::RPC {
            command: "devdetails",
            parameters: None,
        };
        const RPC_TEMPS: MinerCommand = MinerCommand::RPC {
            command: "temps",
            parameters: None,
        };
        const RPC_FANS: MinerCommand = MinerCommand::RPC {
            command: "fans",
            parameters: None,
        };
        const RPC_POOLS: MinerCommand = MinerCommand::RPC {
            command: "pools",
            parameters: None,
        };
        const RPC_TUNERSTATUS: MinerCommand = MinerCommand::RPC {
            command: "tunerstatus",
            parameters: None,
        };

        match data_field {
            DataField::ApiVersion => vec![(
                RPC_VERSION,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/VERSION/0/API"),
                    tag: None,
                },
            )],
            DataField::FirmwareVersion => vec![(
                RPC_VERSION,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/VERSION/0/BOSminer"),
                    tag: None,
                },
            )],
            DataField::Uptime => vec![(
                RPC_SUMMARY,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/SUMMARY/0/Elapsed"),
                    tag: None,
                },
            )],
            DataField::Hashrate => vec![(
                RPC_SUMMARY,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/SUMMARY/0/MHS 5s"),
                    tag: None,
                },
            )],
            DataField::ExpectedHashrate => vec![(
                RPC_DEVS,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/DEVS"),
                    tag: None,
                },
            )],
            DataField::Hashboards => vec![
                (
                    RPC_DEVS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/DEVS"),
                        tag: Some("devs"),
                    },
                ),
                (
                    RPC_DEVDETAILS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/DEVDETAILS"),
                        tag: Some("devdetails"),
                    },
                ),
                (
                    RPC_TEMPS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/TEMPS"),
                        tag: Some("temps"),
                    },
                ),
            ],
            DataField::Fans => vec![(
                RPC_FANS,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/FANS"),
                    tag: None,
                },
            )],
            DataField::Pools => vec![(
                RPC_POOLS,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/POOLS"),
                    tag: None,
                },
            )],
            DataField::Wattage => vec![(
                RPC_TUNERSTATUS,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/TUNERSTATUS/0/ApproximateMinerPowerConsumption"),
                    tag: None,
                },
            )],
            DataField::TuningTarget => vec![(
                RPC_TUNERSTATUS,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/TUNERSTATUS/0"),
                    tag: None,
                },
            )],
            DataField::IsMining => vec![(
                RPC_SUMMARY,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/SUMMARY/0"),
                    tag: None,
                },
            )],
            DataField::SessionBestShare => vec![(
                RPC_SUMMARY,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/SUMMARY/0/Best Share"),
                    tag: None,
                },
            )],
            _ => vec![],
        }
    }
}

impl GetIP for BraiinsLegacy {
    fn get_ip(&self) -> IpAddr {
        self.ip
    }
}

impl GetDeviceInfo for BraiinsLegacy {
    fn get_device_info(&self) -> DeviceInfo {
        self.device_info.clone()
    }
}

impl CollectData for BraiinsLegacy {
    fn get_collector(&self) -> DataCollector<'_> {
        DataCollector::new(self)
    }
}

impl GetMAC for BraiinsLegacy {}
impl GetHostname for BraiinsLegacy {}

impl GetApiVersion for BraiinsLegacy {
    fn parse_api_version(&self, data: &HashMap<DataField, Value>) -> Option<String> {
        data.extract::<String>(DataField::ApiVersion)
    }
}

impl GetFirmwareVersion for BraiinsLegacy {
    fn parse_firmware_version(&self, data: &HashMap<DataField, Value>) -> Option<String> {
        data.extract::<String>(DataField::FirmwareVersion)
    }
}

impl GetControlBoardVersion for BraiinsLegacy {}
impl GetTuningCapabilities for BraiinsLegacy {}
impl SupportsTimezoneConfig for BraiinsLegacy {}

impl GetHashboards for BraiinsLegacy {
    fn parse_hashboards(&self, data: &HashMap<DataField, Value>) -> Vec<BoardData> {
        let chains = data.get(&DataField::Hashboards);
        let devs = rows_by_chain(chains, "devs");
        let details = rows_by_chain(chains, "devdetails");
        let temps = rows_by_chain(chains, "temps");
        let chain_ids = self.chain_ids(
            devs.keys()
                .chain(details.keys())
                .chain(temps.keys())
                .copied(),
        );

        let hardware = &self.device_info.hardware;
        let board_count = hardware
            .board_count()
            .unwrap_or(0)
            .max(u8::try_from(chain_ids.len()).unwrap_or(u8::MAX));
        let mut hashboards: Vec<BoardData> = (0..board_count)
            .map(|idx| BoardData::new(idx, hardware.chips_for_board(idx as usize)))
            .collect();

        for (board, chain_id) in hashboards.iter_mut().zip(chain_ids) {
            if let Some(dev) = devs.get(&chain_id) {
                board.hashrate = self.hashrate(dev.get("MHS 5s").and_then(Value::as_f64));
                board.expected_hashrate =
                    self.hashrate(dev.get("Nominal MHS").and_then(Value::as_f64));
            }
            if let Some(temp) = temps.get(&chain_id) {
                board.board_temperature = temp
                    .get("Board")
                    .and_then(Value::as_f64)
                    .map(Temperature::from_celsius);
                // bosminer reports one chip temperature per chain.
                let chip = temp
                    .get("Chip")
                    .and_then(Value::as_f64)
                    .map(Temperature::from_celsius);
                board.inlet_chip_temperature = chip;
                board.outlet_chip_temperature = chip;
            }
            if let Some(detail) = details.get(&chain_id) {
                board.working_chips = detail
                    .get("Chips")
                    .and_then(Value::as_u64)
                    .and_then(|chips| u16::try_from(chips).ok());
                board.voltage = detail
                    .get("Voltage")
                    .and_then(Value::as_f64)
                    .map(Voltage::from_volts);
                board.frequency = detail
                    .get("Frequency")
                    .and_then(Value::as_f64)
                    .map(Frequency::from_hertz);
                board.active = board
                    .frequency
                    .as_ref()
                    .map(|frequency| frequency.as_hertz() > 0.0);
            }
        }

        hashboards
    }
}

impl GetHashrate for BraiinsLegacy {
    fn parse_hashrate(&self, data: &HashMap<DataField, Value>) -> Option<HashRate> {
        self.hashrate(data.extract::<f64>(DataField::Hashrate))
    }
}

impl GetExpectedHashrate for BraiinsLegacy {
    fn parse_expected_hashrate(&self, data: &HashMap<DataField, Value>) -> Option<HashRate> {
        let nominal: Vec<f64> = data
            .get(&DataField::ExpectedHashrate)?
            .as_array()?
            .iter()
            .filter_map(|dev| dev.get("Nominal MHS")?.as_f64())
            .collect();
        if nominal.is_empty() {
            return None;
        }
        self.hashrate(Some(nominal.iter().sum()))
    }
}

impl GetFans for BraiinsLegacy {
    fn parse_fans(&self, data: &HashMap<DataField, Value>) -> Vec<FanData> {
        let Some(fans) = data.get(&DataField::Fans).and_then(Value::as_array) else {
            return vec![];
        };

        // bosminer lists four fan slots on an S9, which has two fans.
        let count = self
            .device_info
            .hardware
            .fans
            .map_or(fans.len(), usize::from);
        fans.iter()
            .take(count)
            .enumerate()
            .filter_map(|(idx, fan)| {
                Some(FanData {
                    position: i16::try_from(idx).ok()?,
                    rpm: Some(AngularVelocity::from_rpm(fan.get("RPM")?.as_f64()?)),
                })
            })
            .collect()
    }
}

impl GetPsuFans for BraiinsLegacy {}
impl GetPsus for BraiinsLegacy {}
impl GetFluidTemperature for BraiinsLegacy {}

impl GetWattage for BraiinsLegacy {
    fn parse_wattage(&self, data: &HashMap<DataField, Value>) -> Option<Power> {
        data.extract_map::<f64, _>(DataField::Wattage, Power::from_watts)
    }
}

impl GetTuningTarget for BraiinsLegacy {
    fn parse_tuning_target(&self, data: &HashMap<DataField, Value>) -> Option<TuningTarget> {
        let tuner = data.get(&DataField::TuningTarget)?;
        tuner
            .get("PowerLimit")?
            .as_f64()
            .map(TuningTarget::from_watts)
    }
}

impl GetScaledTuningTarget for BraiinsLegacy {
    fn parse_scaled_tuning_target(&self, data: &HashMap<DataField, Value>) -> Option<TuningTarget> {
        let tuner = data.get(&DataField::TuningTarget)?;
        // Dynamic power scaling lowers the limit that the tuner works to.
        tuner
            .pointer("/DynamicPowerScaling/ScaledPowerLimit")
            .or_else(|| tuner.get("PowerLimit"))?
            .as_f64()
            .map(TuningTarget::from_watts)
    }
}

impl GetLightFlashing for BraiinsLegacy {}
impl GetMessages for BraiinsLegacy {}

impl GetUptime for BraiinsLegacy {
    fn parse_uptime(&self, data: &HashMap<DataField, Value>) -> Option<Duration> {
        data.extract_map::<u64, _>(DataField::Uptime, Duration::from_secs)
    }
}

impl GetBestShare for BraiinsLegacy {}

impl GetSessionBestShare for BraiinsLegacy {
    fn parse_session_best_share(&self, data: &HashMap<DataField, Value>) -> Option<f64> {
        data.extract::<f64>(DataField::SessionBestShare)
    }
}

impl GetOperatingState for BraiinsLegacy {}
impl GetDevFeeConnected for BraiinsLegacy {}

impl GetIsMining for BraiinsLegacy {
    fn parse_is_mining(&self, data: &HashMap<DataField, Value>) -> bool {
        data.get(&DataField::IsMining).is_some_and(|summary| {
            ["MHS 1m", "MHS 5s"].iter().any(|key| {
                summary
                    .get(*key)
                    .and_then(Value::as_f64)
                    .is_some_and(|mhs| mhs > 0.0)
            })
        })
    }
}

impl GetPools for BraiinsLegacy {
    fn parse_pools(&self, data: &HashMap<DataField, Value>) -> Vec<PoolGroupData> {
        let Some(rows) = data.get(&DataField::Pools).and_then(Value::as_array) else {
            return vec![];
        };

        let pools = rows
            .iter()
            .map(|pool| PoolData {
                position: pool
                    .get("POOL")
                    .and_then(Value::as_u64)
                    .and_then(|position| u16::try_from(position).ok()),
                url: pool
                    .get("URL")
                    .and_then(Value::as_str)
                    .filter(|url| !url.is_empty())
                    .map(|url| PoolURL::from(url.to_string())),
                accepted_shares: pool.get("Accepted").and_then(Value::as_u64),
                rejected_shares: pool.get("Rejected").and_then(Value::as_u64),
                last_share_time: pool.get("Last Share Time").and_then(parse_last_share_time),
                active: pool.get("Stratum Active").and_then(Value::as_bool),
                alive: pool
                    .get("Status")
                    .and_then(Value::as_str)
                    .map(|status| status.eq_ignore_ascii_case("alive")),
                user: pool
                    .get("User")
                    .and_then(Value::as_str)
                    .filter(|user| !user.is_empty())
                    .map(String::from),
            })
            .collect();

        vec![PoolGroupData {
            name: String::new(),
            quota: 1,
            pools,
        }]
    }
}

impl GetSerialNumber for BraiinsLegacy {}

impl SetFaultLight for BraiinsLegacy {
    fn supports_set_fault_light(&self) -> bool {
        false
    }
}

#[async_trait]
impl SetPowerLimit for BraiinsLegacy {
    fn supports_set_power_limit(&self) -> bool {
        false
    }
}

#[async_trait]
impl SupportsPoolsConfig for BraiinsLegacy {
    fn supports_pools_config(&self) -> bool {
        false
    }
}

#[async_trait]
impl Restart for BraiinsLegacy {
    fn supports_restart(&self) -> bool {
        false
    }
}

#[async_trait]
impl Pause for BraiinsLegacy {
    fn supports_pause(&self) -> bool {
        false
    }
}

#[async_trait]
impl Resume for BraiinsLegacy {
    fn supports_resume(&self) -> bool {
        false
    }
}

#[async_trait]
impl ChangePassword for BraiinsLegacy {
    fn supports_change_password(&self) -> bool {
        false
    }
}

impl ReadLogs for BraiinsLegacy {
    fn supports_read_logs(&self) -> bool {
        false
    }
}

impl FactoryReset for BraiinsLegacy {
    fn supports_factory_reset(&self) -> bool {
        false
    }
}

impl RestartMining for BraiinsLegacy {}
impl RestoreStockOs for BraiinsLegacy {}

#[async_trait]
impl SupportsScalingConfig for BraiinsLegacy {
    fn supports_scaling_config(&self) -> bool {
        false
    }
}

impl UpgradeFirmware for BraiinsLegacy {}
impl HasDefaultAuth for BraiinsLegacy {}
impl HasAuth for BraiinsLegacy {}

#[async_trait]
impl Validate for BraiinsLegacy {
    type Firmware = BraiinsFirmware;

    async fn revalidate(&self) -> anyhow::Result<bool> {
        let Some(model) = BraiinsFirmware::get_legacy_model(self.ip).await else {
            return Ok(false);
        };
        Ok(model.make_name() == self.device_info.make
            && model.to_string() == self.device_info.model)
    }
}

#[async_trait]
impl SupportsTuningConfig for BraiinsLegacy {}

#[async_trait]
impl SupportsFanConfig for BraiinsLegacy {}

impl SupportsTemperatureConfig for BraiinsLegacy {}
impl SupportsPresets for BraiinsLegacy {}
impl GetTuningPercent for BraiinsLegacy {}
impl SetTuningPercent for BraiinsLegacy {}
impl SetHashboardsEnabled for BraiinsLegacy {}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use asic_rs_core::{data::miner::MinerData, test::api::MockAPIClient};
    use asic_rs_makes_antminer::models::AntMinerModel;

    use super::*;
    use crate::test::json::v21_04::{
        DEVDETAILS_COMMAND, DEVS_COMMAND, FANS_COMMAND, POOLS_COMMAND, SUMMARY_COMMAND,
        TEMPS_COMMAND, TUNERSTATUS_COMMAND, VERSION_COMMAND,
    };

    fn replies() -> HashMap<MinerCommand, Value> {
        [
            ("version", VERSION_COMMAND),
            ("summary", SUMMARY_COMMAND),
            ("devs", DEVS_COMMAND),
            ("devdetails", DEVDETAILS_COMMAND),
            ("temps", TEMPS_COMMAND),
            ("fans", FANS_COMMAND),
            ("pools", POOLS_COMMAND),
            ("tunerstatus", TUNERSTATUS_COMMAND),
        ]
        .into_iter()
        .map(|(command, reply)| {
            (
                MinerCommand::RPC {
                    command,
                    parameters: None,
                },
                Value::from_str(reply).unwrap(),
            )
        })
        .collect()
    }

    async fn collect(replies: HashMap<MinerCommand, Value>) -> MinerData {
        let miner = BraiinsLegacy::new(IpAddr::from([127, 0, 0, 1]), AntMinerModel::S9);
        let mock_api = MockAPIClient::new(replies);
        let mut collector = DataCollector::new_with_client(&miner, &mock_api);
        let data = collector.collect_all().await;
        miner.parse_data(data)
    }

    fn assert_terahash(hashrate: Option<&HashRate>, expected: f64) {
        let hashrate = hashrate.expect("hashrate is missing");
        assert_eq!(hashrate.unit, HashRateUnit::TeraHash);
        assert!(
            (hashrate.value - expected).abs() < 1e-9,
            "{} != {expected}",
            hashrate.value
        );
    }

    /// Remove the rows for hash chain 7 from a reply.
    fn without_chain_7(reply: &mut Value, rows: &str) {
        reply[rows]
            .as_array_mut()
            .unwrap()
            .retain(|row| row["ID"] != 7);
    }

    #[tokio::test]
    async fn braiins_os_plus_21_04_s9() {
        let miner_data = collect(replies()).await;

        assert_eq!(miner_data.ip.to_string(), "127.0.0.1");
        assert_eq!(miner_data.mac, None);
        assert_eq!(miner_data.api_version, Some("3.7".to_owned()));
        assert_eq!(
            miner_data.firmware_version,
            Some("bosminer-plus-am1-s9 0.7.0-52331c5f".to_owned())
        );
        assert_eq!(miner_data.uptime, Some(Duration::from_secs(4006)));
        assert!(miner_data.is_mining);
        assert_terahash(miner_data.hashrate.as_ref(), 10.497123209772257);
        assert_terahash(miner_data.expected_hashrate.as_ref(), 10.408241472288);
        assert_eq!(miner_data.wattage, Some(Power::from_watts(798.0)));
        assert_eq!(
            miner_data.tuning_target,
            Some(TuningTarget::from_watts(900.0))
        );
        assert_eq!(
            miner_data.scaled_tuning_target,
            Some(TuningTarget::from_watts(800.0))
        );
        assert_eq!(miner_data.session_best_share, Some(131072.0));

        assert_eq!(miner_data.hashboards.len(), 3);
        assert_eq!(miner_data.total_chips, Some(189));
        let board = &miner_data.hashboards[0];
        assert_eq!(board.position, 0);
        assert_terahash(board.hashrate.as_ref(), 3.586522556368767);
        assert_terahash(board.expected_hashrate.as_ref(), 3.470477824704);
        assert_eq!(
            board.board_temperature,
            Some(Temperature::from_celsius(74.0))
        );
        assert_eq!(
            board.inlet_chip_temperature,
            Some(Temperature::from_celsius(89.0))
        );
        assert_eq!(board.expected_chips, Some(63));
        assert_eq!(board.working_chips, Some(63));
        let volts = board.voltage.expect("voltage is missing").as_volts();
        assert!((volts - 7.9415130615234375).abs() < 1e-9, "{volts}");
        assert_eq!(board.frequency, Some(Frequency::from_hertz(483218856.0)));
        assert_eq!(board.active, Some(true));
        assert_eq!(
            miner_data.hashboards[2].frequency,
            Some(Frequency::from_hertz(482774411.0))
        );

        assert_eq!(miner_data.fans.len(), 2);
        assert_eq!(miner_data.fans[1].position, 1);
        assert_eq!(
            miner_data.fans[1].rpm,
            Some(AngularVelocity::from_rpm(1920.0))
        );

        assert_eq!(miner_data.pools.len(), 1);
        let pools = &miner_data.pools[0].pools;
        assert_eq!(pools.len(), 3);
        assert_eq!(
            pools[0].url,
            Some(PoolURL::from(
                "stratum+tcp://pool.example.com:3333".to_string()
            ))
        );
        assert_eq!(pools[0].user, Some("worker.s9-0".to_owned()));
        assert_eq!(pools[0].active, Some(true));
        assert_eq!(pools[0].alive, Some(true));
        assert_eq!(pools[0].accepted_shares, Some(77));
        assert_eq!(pools[0].last_share_time, Some(1797091426));
        assert_eq!(pools[2].position, Some(2));
        assert_eq!(pools[2].active, Some(false));
        assert_eq!(pools[2].last_share_time, None);
    }

    #[tokio::test]
    async fn s9_board_keeps_its_position_when_a_chain_is_missing() {
        let mut replies = replies();
        for (command, rows) in [
            ("devs", "DEVS"),
            ("devdetails", "DEVDETAILS"),
            ("temps", "TEMPS"),
        ] {
            let command = MinerCommand::RPC {
                command,
                parameters: None,
            };
            without_chain_7(replies.get_mut(&command).unwrap(), rows);
        }

        let miner_data = collect(replies).await;

        assert_eq!(miner_data.hashboards.len(), 3);
        assert_eq!(miner_data.hashboards[1].hashrate, None);
        assert_eq!(miner_data.hashboards[1].working_chips, None);
        assert_terahash(
            miner_data.hashboards[2].hashrate.as_ref(),
            3.5653533619207675,
        );
        assert_eq!(miner_data.total_chips, Some(126));
    }

    #[tokio::test]
    async fn scaled_tuning_target_is_the_power_limit_without_dynamic_power_scaling() {
        let mut replies = replies();
        let tunerstatus = MinerCommand::RPC {
            command: "tunerstatus",
            parameters: None,
        };
        replies.get_mut(&tunerstatus).unwrap()["TUNERSTATUS"][0]
            .as_object_mut()
            .unwrap()
            .remove("DynamicPowerScaling");

        let miner_data = collect(replies).await;

        assert_eq!(
            miner_data.scaled_tuning_target,
            Some(TuningTarget::from_watts(900.0))
        );
    }

    #[test]
    fn has_no_controls() {
        let miner = BraiinsLegacy::new(IpAddr::from([127, 0, 0, 1]), AntMinerModel::S9);

        assert!(!miner.supports_set_fault_light());
        assert!(!miner.supports_set_power_limit());
        assert!(!miner.supports_restart());
        assert!(!miner.supports_pause());
        assert!(!miner.supports_resume());
        assert!(!miner.supports_pools_config());
    }
}
