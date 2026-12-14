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
use serde_json::{Value, json};
use web::{Bitaxe2150WebAPI, BitaxeWebAPI};

use super::v2_0_0::web::Bitaxe200WebAPI;
use crate::firmware::BitaxeFirmware;

mod web;

const POOL_PREFIXES: [&str; 2] = ["stratum", "fallbackStratum"];
const MAX_POOLS: usize = 8;

fn pool_slots(info: &Value, pools: &[Value]) -> [u64; MAX_POOLS] {
    let primary = info["primaryPoolIndex"].as_u64().unwrap_or(0);
    let secondary = info["secondaryPoolIndex"].as_u64().unwrap_or(1);
    let mut slots = std::array::from_fn(|index| index as u64);
    slots.sort_by_key(|&id| {
        let configured = pools.iter().any(|pool| pool["id"].as_u64() == Some(id));
        (id != primary, id != secondary, !configured, id)
    });
    slots
}

#[derive(Debug)]
pub struct Bitaxe2150 {
    ip: IpAddr,
    web: BitaxeWebAPI,
    device_info: DeviceInfo,
}

impl Bitaxe2150 {
    pub fn new(ip: IpAddr, model: impl MinerModel) -> Self {
        Self {
            ip,
            web: BitaxeWebAPI::new(ip, 80),
            device_info: DeviceInfo::new(model, BitaxeFirmware::default(), HashAlgorithm::SHA256),
        }
    }
}

#[async_trait]
impl APIClient for Bitaxe2150 {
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

impl GetConfigsLocations for Bitaxe2150 {
    #[allow(unused_variables)]
    fn get_configs_locations(&self, data_field: ConfigField) -> Vec<ConfigLocation> {
        vec![]
    }
}

impl CollectConfigs for Bitaxe2150 {
    fn get_config_collector(&self) -> ConfigCollector<'_> {
        ConfigCollector::new(self)
    }
}

#[async_trait]
impl GetDataLocations for Bitaxe2150 {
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

impl GetIP for Bitaxe2150 {
    fn get_ip(&self) -> IpAddr {
        self.ip
    }
}
impl GetDeviceInfo for Bitaxe2150 {
    fn get_device_info(&self) -> DeviceInfo {
        self.device_info.clone()
    }
}

impl CollectData for Bitaxe2150 {
    fn get_collector(&self) -> DataCollector<'_> {
        DataCollector::new(self)
    }
}

impl GetMAC for Bitaxe2150 {
    fn parse_mac(&self, data: &HashMap<DataField, Value>) -> Option<MacAddr> {
        data.extract::<String>(DataField::Mac)
            .and_then(|s| MacAddr::from_str(&s).ok())
    }
}

impl GetSerialNumber for Bitaxe2150 {
    // N/A
}
impl GetHostname for Bitaxe2150 {
    fn parse_hostname(&self, data: &HashMap<DataField, Value>) -> Option<String> {
        data.extract::<String>(DataField::Hostname)
    }
}
impl GetApiVersion for Bitaxe2150 {
    fn parse_api_version(&self, data: &HashMap<DataField, Value>) -> Option<String> {
        data.extract::<String>(DataField::ApiVersion)
    }
}
impl GetFirmwareVersion for Bitaxe2150 {
    fn parse_firmware_version(&self, data: &HashMap<DataField, Value>) -> Option<String> {
        data.extract::<String>(DataField::FirmwareVersion)
    }
}
impl GetControlBoardVersion for Bitaxe2150 {
    fn parse_control_board_version(
        &self,
        data: &HashMap<DataField, Value>,
    ) -> Option<MinerControlBoard> {
        data.extract::<String>(DataField::ControlBoardVersion)
            .and_then(|s| BitaxeControlBoard::parse(&s).map(|cb| cb.into()))
    }
}
impl GetHashboards for Bitaxe2150 {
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
impl GetHashrate for Bitaxe2150 {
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

impl GetExpectedHashrate for Bitaxe2150 {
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
impl GetFans for Bitaxe2150 {
    fn parse_fans(&self, data: &HashMap<DataField, Value>) -> Vec<FanData> {
        data.extract_map_or::<f64, _>(DataField::Fans, Vec::new(), |f| {
            vec![FanData {
                position: 0,
                rpm: Some(AngularVelocity::from_rpm(f)),
            }]
        })
    }
}
impl GetPsuFans for Bitaxe2150 {
    // N/A
}
impl GetPsus for Bitaxe2150 {}
impl GetFluidTemperature for Bitaxe2150 {
    // N/A
}
impl GetWattage for Bitaxe2150 {
    fn parse_wattage(&self, data: &HashMap<DataField, Value>) -> Option<Power> {
        data.extract_map::<f64, _>(DataField::Wattage, Power::from_watts)
    }
}
impl GetTuningTarget for Bitaxe2150 {
    // N/A
}
impl GetScaledTuningTarget for Bitaxe2150 {
    // N/A
}
impl GetTuningCapabilities for Bitaxe2150 {}
impl GetLightFlashing for Bitaxe2150 {
    // N/A
}
impl GetMessages for Bitaxe2150 {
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
impl GetUptime for Bitaxe2150 {
    fn parse_uptime(&self, data: &HashMap<DataField, Value>) -> Option<Duration> {
        data.extract_map::<u64, _>(DataField::Uptime, Duration::from_secs)
    }
}

impl GetBestShare for Bitaxe2150 {
    fn parse_best_share(&self, data: &HashMap<DataField, Value>) -> Option<f64> {
        data.get(&DataField::BestShare)
            .and_then(parse_share_difficulty)
    }
}

impl GetSessionBestShare for Bitaxe2150 {
    fn parse_session_best_share(&self, data: &HashMap<DataField, Value>) -> Option<f64> {
        data.get(&DataField::SessionBestShare)
            .and_then(parse_share_difficulty)
    }
}
impl GetOperatingState for Bitaxe2150 {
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

impl GetDevFeeConnected for Bitaxe2150 {}

impl GetIsMining for Bitaxe2150 {}
impl GetPools for Bitaxe2150 {
    fn parse_pools(&self, data: &HashMap<DataField, Value>) -> Vec<PoolGroupData> {
        let accepted_share = data.extract_nested::<u64>(DataField::Pools, "sharesAccepted");
        let rejected_share = data.extract_nested::<u64>(DataField::Pools, "sharesRejected");
        let info = data.get(&DataField::Pools).unwrap_or(&Value::Null);
        let is_using_fallback = info["isUsingFallbackStratum"]
            .as_bool()
            .unwrap_or_else(|| info["isUsingFallbackStratum"].as_u64() == Some(1));

        let parse_pool = |id, active: bool, entry: &Value, prefix: &str| -> PoolData {
            let field = |suffix| entry.get(format!("{prefix}{suffix}"));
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
                position: Some(id),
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
                accepted_shares: active.then_some(accepted_share).flatten(),
                rejected_shares: active.then_some(rejected_share).flatten(),
                last_share_time: None,
                active: Some(active),
                alive: None,
                user: field("User").and_then(Value::as_str).map(str::to_owned),
            }
        };

        let pools = if let Some(pools) = info["pools"].as_array() {
            let slots = pool_slots(info, pools);
            let active_id = if is_using_fallback {
                info["secondaryPoolIndex"].as_u64().unwrap_or(1)
            } else {
                slots[0]
            };
            slots
                .into_iter()
                .filter_map(|id| {
                    let pool = pools.iter().find(|pool| pool["id"].as_u64() == Some(id))?;
                    Some(parse_pool(id as u16, id == active_id, pool, "stratum"))
                })
                .collect()
        } else {
            POOL_PREFIXES
                .into_iter()
                .enumerate()
                .map(|(index, prefix)| {
                    parse_pool(
                        index as u16,
                        (index == 1) == is_using_fallback,
                        info,
                        prefix,
                    )
                })
                .collect()
        };

        vec![PoolGroupData {
            name: String::new(),
            quota: 1,
            pools,
        }]
    }
}

#[async_trait]
impl SetFaultLight for Bitaxe2150 {
    fn supports_set_fault_light(&self) -> bool {
        false
    }
}

#[async_trait]
impl SetPowerLimit for Bitaxe2150 {
    fn supports_set_power_limit(&self) -> bool {
        false
    }
}

#[async_trait]
impl SupportsPoolsConfig for Bitaxe2150 {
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
                config.pools.retain(|pool| !pool.url.host.is_empty());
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

        let mut pools = Vec::new();
        for (id, pool) in config
            .into_iter()
            .flat_map(|group| group.pools)
            .take(MAX_POOLS)
            .enumerate()
        {
            ensure!(
                !pool.url.host.is_empty() && pool.url.port != 0 && !pool.username.is_empty(),
                "Bitaxe pools need a host, port, and username"
            );
            ensure!(
                pool.password != "*****",
                "Bitaxe reserves ***** for preserving the existing pool password"
            );
            let (protocol, tls) = match pool.url.scheme {
                PoolScheme::StratumV2 => ("SV2", 0),
                PoolScheme::StratumV1 => ("SV1", 0),
                PoolScheme::StratumV1SSL => ("SV1", 2),
            };
            let password = if pool.password.is_empty() {
                "x"
            } else {
                pool.password.as_str()
            };
            let mut settings = json!({
                "id": id,
                "stratumProtocol": protocol,
                "stratumURL": pool.url.host,
                "stratumPort": pool.url.port,
                "stratumUser": pool.username,
                "stratumPassword": password,
                "stratumTLS": tls,
            });
            if pool.url.scheme == PoolScheme::StratumV2 {
                const BASE58: &[u8] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
                let key = pool.url.pubkey.as_deref().unwrap_or_default();
                ensure!(
                    key.is_empty()
                        || ((40..=52).contains(&key.len())
                            && key.bytes().all(|b| BASE58.contains(&b))),
                    "Bitaxe expects an SV2 authority public key in Base58"
                );
                settings["stratumV2AuthorityPubkey"] = json!(key);
                settings["stratumV2RequireAuth"] = json!(!key.is_empty());
            }
            pools.push(settings);
        }
        if pool_count > MAX_POOLS {
            tracing::info!(
                miner_ip = %self.ip,
                pool_limit = MAX_POOLS,
                skipped_pools = pool_count - MAX_POOLS,
                "Bitaxe pool limit reached, skipping extra pools"
            );
        }
        let written = pools.len();
        // AxeOS refuses to clear either selected slot, so a single pool fills both roles.
        let secondary = usize::from(written > 1);
        self.web
            .update_settings(json!({
                "pools": pools,
                "primaryPoolIndex": 0,
                "secondaryPoolIndex": secondary,
            }))
            .await?;
        for id in written..MAX_POOLS {
            self.web.clear_pool(id).await.with_context(|| {
                format!("Bitaxe saved the new pools but could not clear old pool slot {id}")
            })?;
        }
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
impl Restart for Bitaxe2150 {
    fn supports_restart(&self) -> bool {
        false
    }
}

#[async_trait]
impl Pause for Bitaxe2150 {
    async fn pause(&self, _at_time: Option<Duration>) -> anyhow::Result<bool> {
        self.web.pause().await?;
        Ok(true)
    }

    fn supports_pause(&self) -> bool {
        true
    }
}

#[async_trait]
impl Resume for Bitaxe2150 {
    async fn resume(&self, _at_time: Option<Duration>) -> anyhow::Result<bool> {
        self.web.resume().await?;
        Ok(true)
    }

    fn supports_resume(&self) -> bool {
        true
    }
}

impl ChangePassword for Bitaxe2150 {
    fn supports_change_password(&self) -> bool {
        false
    }
}

impl ReadLogs for Bitaxe2150 {
    fn supports_read_logs(&self) -> bool {
        false
    }
}

impl FactoryReset for Bitaxe2150 {
    fn supports_factory_reset(&self) -> bool {
        false
    }
}

impl RestartMining for Bitaxe2150 {}
impl RestoreStockOs for Bitaxe2150 {}

#[async_trait]
impl SupportsScalingConfig for Bitaxe2150 {
    fn supports_scaling_config(&self) -> bool {
        false
    }
}

#[async_trait]
impl UpgradeFirmware for Bitaxe2150 {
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

impl HasAuth for Bitaxe2150 {}
impl SupportsTimezoneConfig for Bitaxe2150 {}
impl HasDefaultAuth for Bitaxe2150 {}

impl Validate for Bitaxe2150 {
    type Firmware = BitaxeFirmware;

    fn validate(version: Option<&Version>) -> bool {
        version.is_some_and(|v| (v.major, v.minor) >= (2, 15))
    }
}

#[async_trait]
impl SupportsTuningConfig for Bitaxe2150 {
    fn supports_tuning_config(&self) -> bool {
        false
    }
}

#[async_trait]
impl SupportsFanConfig for Bitaxe2150 {
    fn supports_fan_config(&self) -> bool {
        false
    }
}

impl SupportsTemperatureConfig for Bitaxe2150 {}
impl GetTuningPercent for Bitaxe2150 {}
impl SetHashboardsEnabled for Bitaxe2150 {}

impl SetTuningPercent for Bitaxe2150 {}
impl SupportsPresets for Bitaxe2150 {}

#[cfg(test)]
mod tests {
    use asic_rs_core::config::pools::PoolConfig;
    use asic_rs_makes_bitaxe::models::BitaxeModel;
    use tokio::{
        io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
        net::TcpListener,
    };

    use super::*;

    #[tokio::test]
    async fn replaces_all_pools_without_reading_current_settings() -> anyhow::Result<()> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let mut miner = Bitaxe2150::new(addr.ip(), BitaxeModel::Supra);
        miner.web = BitaxeWebAPI::new(addr.ip(), addr.port());
        let config = vec![PoolGroupConfig {
            name: "default".to_owned(),
            quota: 1,
            pools: vec![PoolConfig {
                url: PoolURL::from("stratum+tcp://pool.example.com:3333".to_owned()),
                username: "worker".to_owned(),
                password: String::new(),
            }],
        }];

        let firmware = async {
            let requests = [("PATCH /api/system HTTP/1.1\r\n".to_owned(), "")]
                .into_iter()
                .chain(
                    (1..MAX_POOLS)
                        .map(|id| (format!("DELETE /api/system/pools/{id} HTTP/1.1\r\n"), "{}")),
                )
                .chain([("POST /api/system/restart HTTP/1.1\r\n".to_owned(), "{}")]);
            for (expected, response) in requests {
                let (stream, _) = listener.accept().await?;
                let mut stream = BufReader::new(stream);
                let mut line = String::new();
                stream.read_line(&mut line).await?;
                assert_eq!(line, expected);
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
                if expected.starts_with("PATCH") {
                    let mut body = vec![0; content_length];
                    stream.read_exact(&mut body).await?;
                    assert_eq!(
                        serde_json::from_slice::<Value>(&body)?,
                        json!({
                            "primaryPoolIndex": 0,
                            "secondaryPoolIndex": 0,
                            "pools": [{
                                "id": 0,
                                "stratumURL": "pool.example.com",
                                "stratumPort": 3333,
                                "stratumUser": "worker",
                                "stratumPassword": "x",
                                "stratumProtocol": "SV1",
                                "stratumTLS": 0,
                            }],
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
        let ((), saved) = tokio::time::timeout(Duration::from_secs(5), async {
            tokio::try_join!(firmware, miner.set_pools_config(config))
        })
        .await??;
        assert!(saved);
        Ok(())
    }
}
