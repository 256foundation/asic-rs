use std::{collections::HashMap, net::IpAddr, str::FromStr, time::Duration};

use anyhow::{self, Context, ensure};
use asic_rs_core::{
    config::{
        collector::{ConfigCollector, ConfigField, ConfigLocation},
        pools::PoolGroupConfig,
    },
    data::{
        board::{BoardData, ChipData, MinerControlBoard},
        collector::{
            DataCollector, DataExtensions, DataExtractor, DataField, DataLocation, get_by_key,
            get_by_pointer,
        },
        command::MinerCommand,
        device::{DeviceInfo, HashAlgorithm},
        fan::FanData,
        firmware::{FirmwareImage, FirmwareStats},
        hashrate::{HashRate, HashRateUnit},
        message::{MessageSeverity, MinerMessage},
        operating_state::OperatingState,
        pool::{PoolData, PoolGroupData, PoolScheme, PoolURL},
        share::parse_share_difficulty,
    },
    traits::{miner::*, model::MinerModel},
    util::unix_timestamp_secs,
};
use asic_rs_makes_bitaxe::hardware::BitaxeControlBoard;
use async_trait::async_trait;
use macaddr::MacAddr;
use measurements::{AngularVelocity, Frequency, Power, Temperature, Voltage};
use semver::Version;
use serde_json::{Map, Value, json};
use web::{Bitaxe2140WebAPI, BitaxeWebAPI};

use super::v2_0_0::web::Bitaxe200WebAPI;
use crate::firmware::BitaxeFirmware;

mod web;

pub(crate) const MIN_VERSION: Version = Version::new(2, 14, 0);

const POOL_PREFIXES: [&str; 2] = ["stratum", "fallbackStratum"];

#[derive(Debug)]
pub struct Bitaxe2140 {
    ip: IpAddr,
    web: BitaxeWebAPI,
    device_info: DeviceInfo,
}

impl Bitaxe2140 {
    pub fn new(ip: IpAddr, model: impl MinerModel) -> Self {
        Self {
            ip,
            web: BitaxeWebAPI::new(ip, 80),
            device_info: DeviceInfo::new(model, BitaxeFirmware::default(), HashAlgorithm::SHA256),
        }
    }
}

#[async_trait]
impl APIClient for Bitaxe2140 {
    async fn get_api_result(&self, command: &MinerCommand<&'_ str>) -> anyhow::Result<Value> {
        match command {
            MinerCommand::WebAPI { .. } => self.web.get_api_result(command).await,
            _ => Err(anyhow::anyhow!(
                "Unsupported command type for {} API",
                BitaxeFirmware::default()
            )),
        }
    }
}

impl GetConfigsLocations for Bitaxe2140 {
    #[allow(unused_variables)]
    fn get_configs_locations(&self, data_field: ConfigField) -> Vec<ConfigLocation> {
        vec![]
    }
}

impl CollectConfigs for Bitaxe2140 {
    fn get_config_collector(&self) -> ConfigCollector<'_> {
        ConfigCollector::new(self)
    }
}

#[async_trait]
impl GetDataLocations for Bitaxe2140 {
    fn get_locations(&self, data_field: DataField) -> Vec<DataLocation> {
        const WEB_SYSTEM_INFO: MinerCommand = MinerCommand::WebAPI {
            command: "system/info",
            parameters: None,
        };
        const WEB_ASIC_INFO: MinerCommand = MinerCommand::WebAPI {
            command: "system/asic",
            parameters: None,
        };

        match data_field {
            DataField::OperatingState => vec![(
                WEB_SYSTEM_INFO,
                DataExtractor {
                    func: get_by_key,
                    key: Some("miningPaused"),
                    tag: None,
                },
            )],
            DataField::Mac => vec![(
                WEB_SYSTEM_INFO,
                DataExtractor {
                    func: get_by_key,
                    key: Some("macAddr"),
                    tag: None,
                },
            )],
            DataField::Hostname => vec![(
                WEB_SYSTEM_INFO,
                DataExtractor {
                    func: get_by_key,
                    key: Some("hostname"),
                    tag: None,
                },
            )],
            DataField::FirmwareVersion => vec![(
                WEB_SYSTEM_INFO,
                DataExtractor {
                    func: get_by_key,
                    key: Some("version"),
                    tag: None,
                },
            )],
            DataField::ApiVersion => vec![(
                WEB_SYSTEM_INFO,
                DataExtractor {
                    func: get_by_key,
                    key: Some("version"),
                    tag: None,
                },
            )],
            DataField::ControlBoardVersion => vec![(
                WEB_SYSTEM_INFO,
                DataExtractor {
                    func: get_by_key,
                    key: Some("boardVersion"),
                    tag: None,
                },
            )],
            DataField::ExpectedHashrate => vec![(
                WEB_SYSTEM_INFO,
                DataExtractor {
                    func: get_by_key,
                    key: Some("expectedHashrate"),
                    tag: None,
                },
            )],
            DataField::Hashboards => vec![
                (
                    WEB_SYSTEM_INFO,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some(""),
                        tag: None,
                    },
                ),
                (
                    WEB_ASIC_INFO,
                    DataExtractor {
                        func: get_by_key,
                        key: Some("asicCount"),
                        tag: Some("asicCount"),
                    },
                ),
            ],
            DataField::Chips => vec![(
                WEB_ASIC_INFO,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some(""),
                    tag: None,
                },
            )],
            DataField::Hashrate => vec![(
                WEB_SYSTEM_INFO,
                DataExtractor {
                    func: get_by_key,
                    key: Some("hashRate"),
                    tag: None,
                },
            )],
            DataField::Fans => vec![(
                WEB_SYSTEM_INFO,
                DataExtractor {
                    func: get_by_key,
                    key: Some("fanrpm"),
                    tag: None,
                },
            )],
            DataField::AverageTemperature => vec![(
                WEB_SYSTEM_INFO,
                DataExtractor {
                    func: get_by_key,
                    key: Some("temp"),
                    tag: None,
                },
            )],
            DataField::Wattage => vec![(
                WEB_SYSTEM_INFO,
                DataExtractor {
                    func: get_by_key,
                    key: Some("power"),
                    tag: None,
                },
            )],
            DataField::Uptime => vec![(
                WEB_SYSTEM_INFO,
                DataExtractor {
                    func: get_by_key,
                    key: Some("uptimeSeconds"),
                    tag: None,
                },
            )],
            DataField::Pools => vec![(
                WEB_SYSTEM_INFO,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some(""),
                    tag: None,
                },
            )],
            DataField::BestShare => vec![(
                WEB_SYSTEM_INFO,
                DataExtractor {
                    func: get_by_key,
                    key: Some("bestDiff"),
                    tag: None,
                },
            )],
            DataField::SessionBestShare => vec![(
                WEB_SYSTEM_INFO,
                DataExtractor {
                    func: get_by_key,
                    key: Some("bestSessionDiff"),
                    tag: None,
                },
            )],
            _ => vec![],
        }
    }
}

impl GetIP for Bitaxe2140 {
    fn get_ip(&self) -> IpAddr {
        self.ip
    }
}
impl GetDeviceInfo for Bitaxe2140 {
    fn get_device_info(&self) -> DeviceInfo {
        self.device_info.clone()
    }
}

impl CollectData for Bitaxe2140 {
    fn get_collector(&self) -> DataCollector<'_> {
        DataCollector::new(self)
    }
}

impl GetMAC for Bitaxe2140 {
    fn parse_mac(&self, data: &HashMap<DataField, Value>) -> Option<MacAddr> {
        data.extract::<String>(DataField::Mac)
            .and_then(|s| MacAddr::from_str(&s).ok())
    }
}

impl GetSerialNumber for Bitaxe2140 {
    // N/A
}
impl GetHostname for Bitaxe2140 {
    fn parse_hostname(&self, data: &HashMap<DataField, Value>) -> Option<String> {
        data.extract::<String>(DataField::Hostname)
    }
}
impl GetApiVersion for Bitaxe2140 {
    fn parse_api_version(&self, data: &HashMap<DataField, Value>) -> Option<String> {
        data.extract::<String>(DataField::ApiVersion)
    }
}
impl GetFirmwareVersion for Bitaxe2140 {
    fn parse_firmware_version(&self, data: &HashMap<DataField, Value>) -> Option<String> {
        data.extract::<String>(DataField::FirmwareVersion)
    }
}
impl GetControlBoardVersion for Bitaxe2140 {
    fn parse_control_board_version(
        &self,
        data: &HashMap<DataField, Value>,
    ) -> Option<MinerControlBoard> {
        data.extract::<String>(DataField::ControlBoardVersion)
            .and_then(|s| BitaxeControlBoard::parse(&s).map(|cb| cb.into()))
    }
}
impl GetHashboards for Bitaxe2140 {
    fn parse_hashboards(&self, data: &HashMap<DataField, Value>) -> Vec<BoardData> {
        let mut board = BoardData::new(0, self.device_info.hardware.chips_for_board(0));

        let Some(api_data) = data.get(&DataField::Hashboards) else {
            return vec![board];
        };
        let chip_data = data.get(&DataField::Chips);

        board.hashrate = api_data
            .get("hashRate")
            .and_then(|v| v.as_f64())
            .filter(|value| value.is_finite() && *value >= 0.0)
            .map(|f| {
                HashRate {
                    value: f,
                    unit: HashRateUnit::GigaHash,
                    algo: self.device_info.algo,
                }
                .as_default_unit()
            });
        board.expected_hashrate = api_data
            .get("expectedHashrate")
            .and_then(|v| v.as_f64())
            .filter(|value| value.is_finite() && *value >= 0.0)
            .map(|f| {
                HashRate {
                    value: f,
                    unit: HashRateUnit::GigaHash,
                    algo: self.device_info.algo,
                }
                .as_default_unit()
            });
        // `vrTemp` is the VR/board sensor; `temp` is the ASIC chip sensor.
        let chip_temp = api_data
            .get("temp")
            .and_then(|v| v.as_f64())
            .filter(|t| *t > -50.0)
            .or_else(|| {
                chip_data
                    .and_then(|c| c.get("temp"))
                    .and_then(|v| v.as_f64())
                    .filter(|t| *t > -50.0)
            })
            .map(Temperature::from_celsius);
        board.board_temperature = api_data
            .get("vrTemp")
            .and_then(|v| v.as_f64())
            .map(Temperature::from_celsius);
        board.inlet_chip_temperature = chip_temp;
        board.outlet_chip_temperature = chip_temp;
        board.working_chips = api_data
            .get("asicCount")
            .and_then(|v| v.as_u64())
            .map(|u| u as u16);
        board.voltage = api_data
            .get("voltage")
            .and_then(|v| v.as_f64())
            .map(Voltage::from_millivolts);
        board.frequency = api_data
            .get("frequency")
            .and_then(|v| v.as_f64())
            .map(Frequency::from_megahertz);
        if chip_data.is_some() {
            board.chips = vec![ChipData {
                position: 0,
                temperature: chip_temp,
                voltage: board.voltage,
                frequency: board.frequency,
                tuned: Some(true),
                working: Some(true),
                hashrate: board.hashrate.clone(),
            }];
        }
        board.active = Some(true);

        vec![board]
    }
}
impl GetHashrate for Bitaxe2140 {
    fn parse_hashrate(&self, data: &HashMap<DataField, Value>) -> Option<HashRate> {
        data.extract::<f64>(DataField::Hashrate)
            .filter(|value| value.is_finite() && *value >= 0.0)
            .map(|f| {
                HashRate {
                    value: f,
                    unit: HashRateUnit::GigaHash,
                    algo: self.device_info.algo,
                }
                .as_default_unit()
            })
    }
}

impl GetExpectedHashrate for Bitaxe2140 {
    fn parse_expected_hashrate(&self, data: &HashMap<DataField, Value>) -> Option<HashRate> {
        data.extract::<f64>(DataField::ExpectedHashrate)
            .filter(|value| value.is_finite() && *value >= 0.0)
            .map(|f| {
                HashRate {
                    value: f,
                    unit: HashRateUnit::GigaHash,
                    algo: self.device_info.algo,
                }
                .as_default_unit()
            })
    }
}
impl GetFans for Bitaxe2140 {
    fn parse_fans(&self, data: &HashMap<DataField, Value>) -> Vec<FanData> {
        data.extract_map_or::<f64, _>(DataField::Fans, Vec::new(), |f| {
            vec![FanData {
                position: 0,
                rpm: Some(AngularVelocity::from_rpm(f)),
            }]
        })
    }
}
impl GetPsuFans for Bitaxe2140 {
    // [unsupported(get_psu_fans)]: AxeOS reports miner cooling fan speeds only.
}
impl GetPsus for Bitaxe2140 {}
impl GetFluidTemperature for Bitaxe2140 {
    // [unsupported(get_fluid_temperature)]: AxeOS has no coolant temperature telemetry.
}
impl GetWattage for Bitaxe2140 {
    fn parse_wattage(&self, data: &HashMap<DataField, Value>) -> Option<Power> {
        data.extract_map::<f64, _>(DataField::Wattage, Power::from_watts)
    }
}
impl GetTuningTarget for Bitaxe2140 {
    // N/A
}
impl GetScaledTuningTarget for Bitaxe2140 {
    // N/A
}
impl GetTuningCapabilities for Bitaxe2140 {}
impl GetLightFlashing for Bitaxe2140 {
    // N/A
}
impl GetMessages for Bitaxe2140 {
    fn parse_messages(&self, data: &HashMap<DataField, Value>) -> Vec<MinerMessage> {
        let mut messages = Vec::new();
        let timestamp = unix_timestamp_secs();

        let is_overheating = data.extract_nested::<bool>(DataField::Hashboards, "overheat_mode");

        if let Some(true) = is_overheating {
            messages.push(MinerMessage {
                timestamp: timestamp as u32,
                code: 0u64,
                message: "Overheat Mode is Enabled!".to_string(),
                severity: MessageSeverity::Warning,
                component: None,
            });
        };
        messages
    }
}
impl GetUptime for Bitaxe2140 {
    fn parse_uptime(&self, data: &HashMap<DataField, Value>) -> Option<Duration> {
        data.extract_map::<u64, _>(DataField::Uptime, Duration::from_secs)
    }
}

impl GetBestShare for Bitaxe2140 {
    fn parse_best_share(&self, data: &HashMap<DataField, Value>) -> Option<f64> {
        data.get(&DataField::BestShare)
            .and_then(parse_share_difficulty)
    }
}

impl GetSessionBestShare for Bitaxe2140 {
    fn parse_session_best_share(&self, data: &HashMap<DataField, Value>) -> Option<f64> {
        data.get(&DataField::SessionBestShare)
            .and_then(parse_share_difficulty)
    }
}
impl GetOperatingState for Bitaxe2140 {
    fn parse_operating_state(&self, data: &HashMap<DataField, Value>) -> Option<OperatingState> {
        data.get(&DataField::OperatingState)
            .and_then(Value::as_bool)
            .map(|paused| {
                if paused {
                    OperatingState::Paused {}
                } else {
                    OperatingState::Mining {}
                }
            })
    }
}

impl GetDevFeeConnected for Bitaxe2140 {
    // [unsupported(get_devfee_connected)]: ESP-Miner has no developer-fee pool.
}

impl GetIsMining for Bitaxe2140 {}
impl GetPools for Bitaxe2140 {
    fn parse_pools(&self, data: &HashMap<DataField, Value>) -> Vec<PoolGroupData> {
        let accepted_share = data.extract_nested::<u64>(DataField::Pools, "sharesAccepted");
        let rejected_share = data.extract_nested::<u64>(DataField::Pools, "sharesRejected");
        let is_using_fallback =
            data.extract_nested_or::<bool>(DataField::Pools, "isUsingFallbackStratum", false);

        let pools = POOL_PREFIXES
            .into_iter()
            .enumerate()
            .map(|(index, prefix)| {
                let field = |suffix: &str| {
                    data.get(&DataField::Pools)?
                        .get(format!("{prefix}{suffix}"))
                };
                let protocol = field("Protocol").and_then(Value::as_str);
                let scheme = match protocol {
                    Some("SV2") => PoolScheme::StratumV2,
                    _ if field("TLS").is_some_and(|tls| {
                        tls.as_bool() == Some(true) || tls.as_u64().is_some_and(|mode| mode > 0)
                    }) =>
                    {
                        PoolScheme::StratumV1SSL
                    }
                    _ => PoolScheme::StratumV1,
                };
                let pubkey = field("V2AuthorityPubkey")
                    .and_then(Value::as_str)
                    .filter(|key| scheme == PoolScheme::StratumV2 && !key.is_empty())
                    .map(str::to_owned);

                PoolData {
                    position: Some(index as u16),
                    url: Some(PoolURL {
                        scheme,
                        host: field("URL")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_owned(),
                        port: field("Port")
                            .and_then(Value::as_u64)
                            .and_then(|port| u16::try_from(port).ok())
                            .unwrap_or_default(),
                        pubkey,
                    }),
                    accepted_shares: accepted_share,
                    rejected_shares: rejected_share,
                    last_share_time: None,
                    active: Some((index == 1) == is_using_fallback),
                    alive: None,
                    user: field("User").and_then(Value::as_str).map(str::to_owned),
                }
            })
            .collect();

        vec![PoolGroupData {
            name: String::new(),
            quota: 1,
            pools,
        }]
    }
}

#[async_trait]
impl SetFaultLight for Bitaxe2140 {
    fn supports_set_fault_light(&self) -> bool {
        false
    }
}

#[async_trait]
impl SetPowerLimit for Bitaxe2140 {
    // [unsupported(set_power_limit)]: AxeOS exposes frequency and core voltage settings with no wattage limit.
    fn supports_set_power_limit(&self) -> bool {
        false
    }
}

#[async_trait]
impl SupportsPoolsConfig for Bitaxe2140 {
    fn supports_stratum_v2(&self) -> bool {
        true
    }

    async fn get_pools_config(&self) -> anyhow::Result<Vec<PoolGroupConfig>> {
        Ok(self
            .get_pools()
            .await
            .into_iter()
            .map(|group| {
                let mut config = PoolGroupConfig::from(group);
                if config
                    .pools
                    .last()
                    .is_some_and(|pool| pool.url.host.is_empty())
                {
                    config.pools.pop();
                }
                for pool in &mut config.pools {
                    pool.password.clear();
                }
                config
            })
            .collect())
    }

    async fn set_pools_config(&self, config: Vec<PoolGroupConfig>) -> anyhow::Result<bool> {
        let pool_count: usize = config.iter().map(|group| group.pools.len()).sum();
        ensure!(pool_count > 0, "Bitaxe expects at least one pool");
        let pools = config.iter().flat_map(|group| &group.pools);
        let mut settings = Map::new();
        for (prefix, pool) in POOL_PREFIXES.into_iter().zip(pools) {
            ensure!(
                !pool.url.host.is_empty() && pool.url.port != 0,
                "Bitaxe pools need a host and port"
            );
            let protocol = match pool.url.scheme {
                PoolScheme::StratumV2 => "SV2",
                PoolScheme::StratumV1 | PoolScheme::StratumV1SSL => "SV1",
            };
            settings.insert(format!("{prefix}Protocol"), json!(protocol));
            settings.insert(format!("{prefix}URL"), json!(pool.url.host));
            settings.insert(format!("{prefix}Port"), json!(pool.url.port));
            settings.insert(format!("{prefix}User"), json!(pool.username));
            let password = if pool.password.is_empty() {
                "x"
            } else {
                pool.password.as_str()
            };
            settings.insert(format!("{prefix}Password"), json!(password));
            if pool.url.scheme == PoolScheme::StratumV2 {
                const BASE58: &[u8] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
                let key = pool.url.pubkey.as_deref().unwrap_or_default();
                ensure!(
                    key.is_empty()
                        || ((40..=52).contains(&key.len())
                            && key.bytes().all(|b| BASE58.contains(&b))),
                    "Bitaxe expects an SV2 authority public key in Base58"
                );
                settings.insert(format!("{prefix}V2AuthorityPubkey"), json!(key));
            } else {
                let tls = if pool.url.scheme == PoolScheme::StratumV1SSL {
                    2
                } else {
                    0
                };
                settings.insert(format!("{prefix}TLS"), json!(tls));
            }
        }
        if pool_count > POOL_PREFIXES.len() {
            tracing::info!(
                miner_ip = %self.ip,
                pool_limit = POOL_PREFIXES.len(),
                skipped_pools = pool_count - POOL_PREFIXES.len(),
                "Bitaxe pool limit reached, skipping extra pools"
            );
        }
        self.web.update_settings(Value::Object(settings)).await?;
        self.web
            .restart()
            .await
            .context("Bitaxe pool settings were saved but the restart could not be confirmed")?;
        Ok(true)
    }

    fn supports_pools_config(&self) -> bool {
        true
    }
}

#[async_trait]
impl Restart for Bitaxe2140 {
    fn supports_restart(&self) -> bool {
        false
    }
}

#[async_trait]
impl Pause for Bitaxe2140 {
    async fn pause(&self, _at_time: Option<Duration>) -> anyhow::Result<bool> {
        self.web.pause().await?;
        Ok(true)
    }

    fn supports_pause(&self) -> bool {
        true
    }
}

#[async_trait]
impl Resume for Bitaxe2140 {
    async fn resume(&self, _at_time: Option<Duration>) -> anyhow::Result<bool> {
        self.web.resume().await?;
        Ok(true)
    }

    fn supports_resume(&self) -> bool {
        true
    }
}

impl ChangePassword for Bitaxe2140 {
    fn supports_change_password(&self) -> bool {
        false
    }
}

impl ReadLogs for Bitaxe2140 {
    fn supports_read_logs(&self) -> bool {
        false
    }
}

impl FactoryReset for Bitaxe2140 {
    fn supports_factory_reset(&self) -> bool {
        false
    }
}

impl RestartMining for Bitaxe2140 {}
impl RestoreStockOs for Bitaxe2140 {}

#[async_trait]
impl SupportsScalingConfig for Bitaxe2140 {
    fn supports_scaling_config(&self) -> bool {
        false
    }
}

#[async_trait]
impl UpgradeFirmware for Bitaxe2140 {
    async fn upgrade_firmware(&self, image: FirmwareImage) -> anyhow::Result<bool> {
        self.web.upgrade_firmware(image).await
    }

    fn supports_upgrade_firmware(&self) -> bool {
        true
    }

    async fn auto_upgrade_firmware(&self) -> anyhow::Result<bool> {
        self.web.auto_upgrade_firmware().await
    }

    fn supports_auto_upgrade_firmware(&self) -> bool {
        true
    }

    async fn check_firmware_update(&self) -> anyhow::Result<FirmwareStats> {
        self.check_firmware_update_with_client(self).await
    }

    async fn check_firmware_update_with_client(
        &self,
        client: &dyn APIClient,
    ) -> anyhow::Result<FirmwareStats> {
        super::releases::check(client).await
    }

    fn supports_check_firmware_update_with_client(&self) -> bool {
        true
    }

    fn supports_check_firmware_update(&self) -> bool {
        true
    }
}

impl HasAuth for Bitaxe2140 {}
impl SupportsTimezoneConfig for Bitaxe2140 {}
impl HasDefaultAuth for Bitaxe2140 {}

impl Validate for Bitaxe2140 {
    type Firmware = BitaxeFirmware;

    fn validate(version: Option<&semver::Version>) -> bool {
        version.is_some_and(|v| v >= &MIN_VERSION && (v.major, v.minor) == (2, 14))
    }
}

#[async_trait]
impl SupportsTuningConfig for Bitaxe2140 {
    fn supports_tuning_config(&self) -> bool {
        false
    }
}

#[async_trait]
impl SupportsFanConfig for Bitaxe2140 {
    fn supports_fan_config(&self) -> bool {
        false
    }
}

impl SupportsTemperatureConfig for Bitaxe2140 {}
impl GetTuningPercent for Bitaxe2140 {}
impl SetHashboardsEnabled for Bitaxe2140 {}

impl SetTuningPercent for Bitaxe2140 {}
impl SupportsPresets for Bitaxe2140 {}

#[cfg(test)]
mod tests {
    use asic_rs_makes_bitaxe::models::BitaxeModel;
    use tokio::{
        io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
        net::TcpListener,
    };

    use super::*;

    #[tokio::test]
    async fn updates_first_two_pools_and_restarts_after_empty_acknowledgment() -> anyhow::Result<()>
    {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let mut miner = Bitaxe2140::new(addr.ip(), BitaxeModel::Supra);
        miner.web = BitaxeWebAPI::new(addr.ip(), addr.port());
        let key = "9awtMD5KQgvRUh2yFbjVeT7b6hjipWcAsQHd6wEhgtDT9soosna";
        let url = format!("stratum2+tcp://stratum.braiins.com:3333/{key}");
        let pool_info = json!({
            "stratumProtocol": "SV1",
            "stratumURL": "old.example.com",
            "stratumPort": 3333,
            "stratumUser": "account.worker",
            "fallbackStratumProtocol": "SV2",
            "fallbackStratumURL": "stratum.braiins.com",
            "fallbackStratumPort": 3333,
            "fallbackStratumV2AuthorityPubkey": key,
        });
        let firmware = async {
            for (expected_request, response) in [
                ("GET /api/system/info HTTP/1.1\r\n", pool_info.to_string()),
                ("PATCH /api/system HTTP/1.1\r\n", String::new()),
                ("POST /api/system/restart HTTP/1.1\r\n", "{}".to_owned()),
            ] {
                let (stream, _) = listener.accept().await?;
                let mut stream = BufReader::new(stream);
                let mut line = String::new();
                stream.read_line(&mut line).await?;
                assert_eq!(line, expected_request);
                let mut content_length = 0;
                loop {
                    line.clear();
                    assert!(stream.read_line(&mut line).await? > 0);
                    if line == "\r\n" {
                        break;
                    }
                    if let Some(length) = line.strip_prefix("content-length:") {
                        content_length = length.trim().parse()?;
                    }
                }
                if expected_request.starts_with("PATCH") {
                    let mut body = vec![0; content_length];
                    stream.read_exact(&mut body).await?;
                    assert_eq!(
                        serde_json::from_slice::<Value>(&body)?,
                        json!({
                            "stratumProtocol": "SV2",
                            "stratumURL": "stratum.braiins.com",
                            "stratumPort": 3333,
                            "stratumV2AuthorityPubkey": key,
                            "stratumUser": "account.worker",
                            "stratumPassword": "x",
                            "fallbackStratumProtocol": "SV2",
                            "fallbackStratumURL": "stratum.braiins.com",
                            "fallbackStratumPort": 3333,
                            "fallbackStratumV2AuthorityPubkey": key,
                            "fallbackStratumUser": "",
                            "fallbackStratumPassword": "custom",
                        })
                    );
                }
                let reply = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{response}",
                    response.len()
                );
                stream.get_mut().write_all(reply.as_bytes()).await?;
            }
            Ok::<_, anyhow::Error>(())
        };
        let configure = async {
            assert!(miner.supports_pools_config());
            let mut config = miner.get_pools_config().await?;
            let pools = &mut config[0].pools;
            assert_eq!(pools[1].url.to_string(), url);
            assert!(pools[0].password.is_empty());
            pools[0].url = PoolURL::from(url);
            pools[1].password = "custom".to_owned();
            let mut skipped_pool = pools[0].clone();
            skipped_pool.url.host.clear();
            config.push(PoolGroupConfig {
                name: "extra".to_owned(),
                quota: 1,
                pools: vec![skipped_pool],
            });
            assert!(miner.set_pools_config(config).await?);
            Ok::<_, anyhow::Error>(())
        };
        tokio::time::timeout(Duration::from_secs(5), async {
            tokio::try_join!(firmware, configure)
        })
        .await??;
        Ok(())
    }
}
