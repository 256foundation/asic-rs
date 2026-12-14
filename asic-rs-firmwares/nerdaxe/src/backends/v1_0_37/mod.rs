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
        hashrate::{HashRate, HashRateUnit},
        message::{MessageSeverity, MinerMessage},
        pool::{PoolData, PoolGroupData, PoolScheme, PoolURL},
        share::parse_share_difficulty,
    },
    traits::{miner::*, model::MinerModel},
    util::unix_timestamp_secs,
};
use asic_rs_makes_nerdaxe::hardware::NerdAxeControlBoard;
use async_trait::async_trait;
use macaddr::MacAddr;
use measurements::{AngularVelocity, Frequency, Power, Temperature, Voltage};
use reqwest::Method;
use semver::Version;
use serde_json::{Value, json};

use web::NerdAxeWebAPI;

use crate::firmware::NerdAxeFirmware;

pub mod web;

const MIN_VERSION: Version = Version::new(1, 0, 37);
const POOL_FIELDS: [(&str, &str); 2] = [
    ("stratum", "sv2AuthorityPubkey"),
    ("fallbackStratum", "fallbackSv2AuthorityPubkey"),
];

#[derive(Debug)]
pub struct NerdAxeV1037 {
    ip: IpAddr,
    web: NerdAxeWebAPI,
    device_info: DeviceInfo,
}

impl NerdAxeV1037 {
    pub fn new(ip: IpAddr, model: impl MinerModel) -> Self {
        Self {
            ip,
            web: NerdAxeWebAPI::new(ip, 80),
            device_info: DeviceInfo::new(model, NerdAxeFirmware::default(), HashAlgorithm::SHA256),
        }
    }
}

#[async_trait]
impl APIClient for NerdAxeV1037 {
    async fn get_api_result(&self, command: &MinerCommand<&'_ str>) -> anyhow::Result<Value> {
        match command {
            MinerCommand::WebAPI { .. } => self.web.get_api_result(command).await,
            _ => Err(anyhow::anyhow!(
                "Unsupported command type for {} API",
                NerdAxeFirmware::default()
            )),
        }
    }
}

impl GetConfigsLocations for NerdAxeV1037 {
    #[allow(unused_variables)]
    fn get_configs_locations(&self, data_field: ConfigField) -> Vec<ConfigLocation> {
        vec![]
    }
}

impl CollectConfigs for NerdAxeV1037 {
    fn get_config_collector(&self) -> ConfigCollector<'_> {
        ConfigCollector::new(self)
    }
}

#[async_trait]
impl GetDataLocations for NerdAxeV1037 {
    fn get_locations(&self, data_field: DataField) -> Vec<DataLocation> {
        const WEB_SYSTEM_INFO: MinerCommand = MinerCommand::WebAPI {
            command: "system/info",
            parameters: None,
        };

        match data_field {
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
            DataField::Hashboards => vec![(
                WEB_SYSTEM_INFO,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some(""),
                    tag: None,
                },
            )],
            DataField::Chips => vec![(
                WEB_SYSTEM_INFO,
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
            DataField::ExpectedHashrate => vec![(
                WEB_SYSTEM_INFO,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some(""),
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

impl GetIP for NerdAxeV1037 {
    fn get_ip(&self) -> IpAddr {
        self.ip
    }
}
impl GetDeviceInfo for NerdAxeV1037 {
    fn get_device_info(&self) -> DeviceInfo {
        self.device_info.clone()
    }
}

impl CollectData for NerdAxeV1037 {
    fn get_collector(&self) -> DataCollector<'_> {
        DataCollector::new(self)
    }
}

impl GetMAC for NerdAxeV1037 {
    fn parse_mac(&self, data: &HashMap<DataField, Value>) -> Option<MacAddr> {
        data.extract::<String>(DataField::Mac)
            .and_then(|s| MacAddr::from_str(&s).ok())
    }
}

impl GetSerialNumber for NerdAxeV1037 {}
impl SupportsTimezoneConfig for NerdAxeV1037 {}
impl GetHostname for NerdAxeV1037 {
    fn parse_hostname(&self, data: &HashMap<DataField, Value>) -> Option<String> {
        data.extract::<String>(DataField::Hostname)
    }
}
impl GetApiVersion for NerdAxeV1037 {
    fn parse_api_version(&self, data: &HashMap<DataField, Value>) -> Option<String> {
        data.extract::<String>(DataField::ApiVersion)
    }
}
impl GetFirmwareVersion for NerdAxeV1037 {
    fn parse_firmware_version(&self, data: &HashMap<DataField, Value>) -> Option<String> {
        data.extract::<String>(DataField::FirmwareVersion)
    }
}
impl GetControlBoardVersion for NerdAxeV1037 {
    fn parse_control_board_version(
        &self,
        data: &HashMap<DataField, Value>,
    ) -> Option<MinerControlBoard> {
        data.extract::<String>(DataField::ControlBoardVersion)
            .and_then(|s| NerdAxeControlBoard::parse(&s).map(|cb| cb.into()))
    }
}
impl GetHashboards for NerdAxeV1037 {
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
            .get("coreVoltageActual")
            .and_then(|v| v.as_f64())
            .map(Voltage::from_millivolts);
        board.frequency = api_data
            .get("frequency")
            .and_then(|v| v.as_f64())
            .map(Frequency::from_megahertz);
        board.expected_hashrate = api_data
            .get("smallCoreCount")
            .and_then(|v| v.as_u64())
            .zip(board.working_chips)
            .zip(board.frequency)
            .and_then(|((core_count, chips), freq)| {
                let value = core_count as f64 * chips as f64 * freq.as_gigahertz();
                if !value.is_finite() || value < 0.0 {
                    return None;
                }
                Some(
                    HashRate {
                        value,
                        unit: HashRateUnit::GigaHash,
                        algo: self.device_info.algo,
                    }
                    .as_default_unit(),
                )
            });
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
impl GetHashrate for NerdAxeV1037 {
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
impl GetExpectedHashrate for NerdAxeV1037 {
    fn parse_expected_hashrate(&self, data: &HashMap<DataField, Value>) -> Option<HashRate> {
        let total_chips =
            data.extract_nested_map::<u64, _>(DataField::ExpectedHashrate, "asicCount", |u| {
                u as u16
            });

        let core_count =
            data.extract_nested_or::<u64>(DataField::ExpectedHashrate, "smallCoreCount", 0u64);

        let board_frequency = data.extract_nested_map::<f64, _>(
            DataField::Hashboards,
            "frequency",
            Frequency::from_megahertz,
        );

        let value = core_count as f64
            * total_chips.unwrap_or(0) as f64
            * board_frequency
                .unwrap_or(Frequency::from_megahertz(0f64))
                .as_gigahertz();
        if !value.is_finite() || value < 0.0 {
            return None;
        }
        Some(
            HashRate {
                value,
                unit: HashRateUnit::GigaHash,
                algo: self.device_info.algo,
            }
            .as_default_unit(),
        )
    }
}
impl GetFans for NerdAxeV1037 {
    fn parse_fans(&self, data: &HashMap<DataField, Value>) -> Vec<FanData> {
        data.extract_map_or::<f64, _>(DataField::Fans, Vec::new(), |f| {
            vec![FanData {
                position: 0,
                rpm: Some(AngularVelocity::from_rpm(f)),
            }]
        })
    }
}
impl GetPsuFans for NerdAxeV1037 {
    // [unsupported(get_psu_fans)]: NerdAxe firmware reports onboard cooling fan speeds only.
}
impl GetPsus for NerdAxeV1037 {}
impl GetFluidTemperature for NerdAxeV1037 {
    // [unsupported(get_fluid_temperature)]: NerdAxe firmware has no coolant temperature telemetry.
}
impl GetWattage for NerdAxeV1037 {
    fn parse_wattage(&self, data: &HashMap<DataField, Value>) -> Option<Power> {
        data.extract_map::<f64, _>(DataField::Wattage, Power::from_watts)
    }
}
impl GetTuningTarget for NerdAxeV1037 {}
impl GetScaledTuningTarget for NerdAxeV1037 {}
impl GetTuningCapabilities for NerdAxeV1037 {}
impl GetLightFlashing for NerdAxeV1037 {}
impl GetMessages for NerdAxeV1037 {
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

impl GetUptime for NerdAxeV1037 {
    fn parse_uptime(&self, data: &HashMap<DataField, Value>) -> Option<Duration> {
        data.extract_map::<u64, _>(DataField::Uptime, Duration::from_secs)
    }
}

impl GetBestShare for NerdAxeV1037 {
    fn parse_best_share(&self, data: &HashMap<DataField, Value>) -> Option<f64> {
        data.get(&DataField::BestShare)
            .and_then(parse_share_difficulty)
    }
}

impl GetSessionBestShare for NerdAxeV1037 {
    fn parse_session_best_share(&self, data: &HashMap<DataField, Value>) -> Option<f64> {
        data.get(&DataField::SessionBestShare)
            .and_then(parse_share_difficulty)
    }
}
impl GetOperatingState for NerdAxeV1037 {}

impl GetDevFeeConnected for NerdAxeV1037 {
    // [unsupported(get_devfee_connected)]: NerdAxe firmware has no developer-fee pool.
}

impl GetIsMining for NerdAxeV1037 {}
impl GetPools for NerdAxeV1037 {
    fn parse_pools(&self, data: &HashMap<DataField, Value>) -> Vec<PoolGroupData> {
        let info = data.get(&DataField::Pools).unwrap_or(&Value::Null);
        let accepted_share = data.extract_nested::<u64>(DataField::Pools, "sharesAccepted");
        let rejected_share = data.extract_nested::<u64>(DataField::Pools, "sharesRejected");
        let is_using_fallback = info["stratum"]["usingFallback"]
            .as_bool()
            .or_else(|| info["isUsingFallbackStratum"].as_bool())
            .unwrap_or_default();
        let pools = POOL_FIELDS
            .into_iter()
            .enumerate()
            .filter_map(|(index, (prefix, key_field))| {
                let field = |suffix| &info[format!("{prefix}{suffix}")];
                let host = field("URL").as_str().filter(|host| !host.is_empty())?;
                let port = u16::try_from(field("Port").as_u64()?).ok()?;
                let scheme = match field("Protocol").as_u64() {
                    Some(1) => PoolScheme::StratumV2,
                    _ if field("TLS").as_bool() == Some(true) => PoolScheme::StratumV1SSL,
                    _ => PoolScheme::StratumV1,
                };
                let pubkey = info[key_field]
                    .as_str()
                    .filter(|key| scheme == PoolScheme::StratumV2 && !key.is_empty())
                    .map(str::to_owned);
                Some(PoolData {
                    position: Some(index as u16),
                    url: Some(PoolURL {
                        scheme,
                        host: host.to_owned(),
                        port,
                        pubkey,
                    }),
                    accepted_shares: accepted_share.filter(|_| index == 0),
                    rejected_shares: rejected_share.filter(|_| index == 0),
                    last_share_time: None,
                    active: Some((index == 1) == is_using_fallback),
                    alive: None,
                    user: field("User").as_str().map(str::to_owned),
                })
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
impl SetFaultLight for NerdAxeV1037 {
    fn supports_set_fault_light(&self) -> bool {
        false
    }
}

#[async_trait]
impl SetPowerLimit for NerdAxeV1037 {
    fn supports_set_power_limit(&self) -> bool {
        false
    }
}

#[async_trait]
impl SupportsPoolsConfig for NerdAxeV1037 {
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
                for pool in &mut config.pools {
                    pool.password.clear();
                }
                config
            })
            .collect())
    }

    async fn set_pools_config(&self, config: Vec<PoolGroupConfig>) -> anyhow::Result<bool> {
        let pool_count: usize = config.iter().map(|group| group.pools.len()).sum();
        ensure!(pool_count > 0, "NerdAxe expects at least one pool");

        let mut pools = config.iter().flat_map(|group| &group.pools);
        let mut settings = json!({});
        for (prefix, key_field) in POOL_FIELDS {
            let (host, port, user, password, sv2, tls, key) = if let Some(pool) = pools.next() {
                ensure!(
                    !pool.url.host.is_empty() && pool.url.port != 0 && !pool.username.is_empty(),
                    "NerdAxe pools need a host, port, and username"
                );
                let sv2 = pool.url.scheme == PoolScheme::StratumV2;
                let key = pool
                    .url
                    .pubkey
                    .as_deref()
                    .filter(|_| sv2)
                    .unwrap_or_default();
                const BASE58: &[u8] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
                ensure!(
                    key.is_empty()
                        || ((40..=52).contains(&key.len())
                            && key.bytes().all(|b| BASE58.contains(&b))),
                    "NerdAxe expects an SV2 authority public key in Base58"
                );
                let password = if pool.password.is_empty() {
                    "x"
                } else {
                    pool.password.as_str()
                };
                (
                    pool.url.host.as_str(),
                    pool.url.port,
                    pool.username.as_str(),
                    password,
                    sv2,
                    pool.url.scheme == PoolScheme::StratumV1SSL,
                    key,
                )
            } else {
                ("", 0, "", "", false, false, "")
            };
            settings[format!("{prefix}URL")] = json!(host);
            settings[format!("{prefix}Port")] = json!(port);
            settings[format!("{prefix}User")] = json!(user);
            settings[format!("{prefix}Password")] = json!(password);
            settings[format!("{prefix}Protocol")] = json!(u8::from(sv2));
            settings[format!("{prefix}TLS")] = json!(tls);
            settings[key_field] = json!(key);
        }
        if pool_count > POOL_FIELDS.len() {
            tracing::info!(
                miner_ip = %self.ip,
                pool_limit = POOL_FIELDS.len(),
                skipped_pools = pool_count - POOL_FIELDS.len(),
                "NerdAxe pool limit reached, skipping extra pools"
            );
        }
        self.web
            .send_command("system", false, Some(settings), Method::PATCH)
            .await?;
        // A key-only change does not trigger a reconnect on v1.0.37.
        self.web
            .send_command("system/restart", false, None, Method::POST)
            .await
            .context("NerdAxe pool settings were saved but the restart could not be confirmed")?;
        Ok(true)
    }

    fn supports_pools_config(&self) -> bool {
        true
    }
}

#[async_trait]
impl Restart for NerdAxeV1037 {
    fn supports_restart(&self) -> bool {
        false
    }
}

#[async_trait]
impl Pause for NerdAxeV1037 {
    fn supports_pause(&self) -> bool {
        false
    }
}

#[async_trait]
impl Resume for NerdAxeV1037 {
    fn supports_resume(&self) -> bool {
        false
    }
}

impl ChangePassword for NerdAxeV1037 {
    fn supports_change_password(&self) -> bool {
        false
    }
}

impl ReadLogs for NerdAxeV1037 {
    fn supports_read_logs(&self) -> bool {
        false
    }
}

impl FactoryReset for NerdAxeV1037 {
    fn supports_factory_reset(&self) -> bool {
        false
    }
}

impl RestartMining for NerdAxeV1037 {}
impl RestoreStockOs for NerdAxeV1037 {}

#[async_trait]
impl SupportsScalingConfig for NerdAxeV1037 {
    fn supports_scaling_config(&self) -> bool {
        false
    }
}

#[async_trait]
impl UpgradeFirmware for NerdAxeV1037 {
    fn supports_upgrade_firmware(&self) -> bool {
        false
    }
}

impl HasAuth for NerdAxeV1037 {}
impl HasDefaultAuth for NerdAxeV1037 {}

impl Validate for NerdAxeV1037 {
    type Firmware = NerdAxeFirmware;

    fn validate(version: Option<&Version>) -> bool {
        // shufps/ESP-Miner-NerdQAxePlus added SV2 in v1.0.37. BitMaker's
        // original ESP-Miner-NerdAxe has a separate 2.x release line.
        version.is_some_and(|v| v.major == 1 && v.cmp_precedence(&MIN_VERSION).is_ge())
    }
}

#[async_trait]
impl SupportsTuningConfig for NerdAxeV1037 {
    fn supports_tuning_config(&self) -> bool {
        false
    }
}

#[async_trait]
impl SupportsFanConfig for NerdAxeV1037 {
    fn supports_fan_config(&self) -> bool {
        false
    }
}

impl SupportsTemperatureConfig for NerdAxeV1037 {}
impl GetTuningPercent for NerdAxeV1037 {}
impl SetHashboardsEnabled for NerdAxeV1037 {}

impl SetTuningPercent for NerdAxeV1037 {}
impl SupportsPresets for NerdAxeV1037 {}

#[cfg(test)]
mod tests {
    use asic_rs_makes_nerdaxe::models::NerdAxeModel;
    use tokio::{
        io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
        net::TcpListener,
    };

    use super::*;

    #[tokio::test]
    async fn reads_sv2_and_replaces_the_pool_list() -> anyhow::Result<()> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let mut miner = NerdAxeV1037::new(addr.ip(), NerdAxeModel::NerdQAxe);
        miner.web = NerdAxeWebAPI::new(addr.ip(), addr.port());
        let key = "9awtMD5KQgvRUh2yFbjVeT7b6hjipWcAsQHd6wEhgtDT9soosna";
        let info = json!({
            "stratumURL": "pool.example.com",
            "stratumPort": 3333,
            "stratumProtocol": 1,
            "sv2AuthorityPubkey": key,
            "stratumUser": "worker",
            "fallbackStratumURL": "fallback.example.com",
            "fallbackStratumPort": 3333,
            "fallbackStratumTLS": true,
        });
        let firmware = async {
            for (expected, response) in [
                ("GET /api/system/info HTTP/1.1\r\n", info.to_string()),
                ("PATCH /api/system HTTP/1.1\r\n", String::new()),
                (
                    "POST /api/system/restart HTTP/1.1\r\n",
                    "System will restart shortly.".to_owned(),
                ),
            ] {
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
                            "stratumURL": "pool.example.com",
                            "stratumPort": 3333,
                            "stratumUser": "worker",
                            "stratumPassword": "x",
                            "stratumProtocol": 1,
                            "stratumTLS": false,
                            "sv2AuthorityPubkey": key,
                            "fallbackStratumURL": "",
                            "fallbackStratumPort": 0,
                            "fallbackStratumUser": "",
                            "fallbackStratumPassword": "",
                            "fallbackStratumProtocol": 0,
                            "fallbackStratumTLS": false,
                            "fallbackSv2AuthorityPubkey": "",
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
            let mut config = miner.get_pools_config().await?;
            let pools = &mut config[0].pools;
            assert_eq!(
                pools[0].url.to_string(),
                format!("stratum2+tcp://pool.example.com:3333/{key}")
            );
            assert!(pools[0].password.is_empty());
            assert_eq!(pools[1].url.scheme, PoolScheme::StratumV1SSL);
            pools.truncate(1);
            miner.set_pools_config(config).await
        };
        let ((), saved) = tokio::time::timeout(Duration::from_secs(5), async {
            tokio::try_join!(firmware, configure)
        })
        .await??;
        assert!(saved);
        Ok(())
    }
}
