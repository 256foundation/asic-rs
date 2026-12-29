use std::{
    collections::HashMap,
    net::{IpAddr, SocketAddr},
    str::FromStr,
    time::Duration,
};

use anyhow::{Context, bail};
use asic_rs_core::{
    config::{
        collector::{ConfigCollector, ConfigExtractor, ConfigField, ConfigLocation},
        fan::FanConfig,
        pools::{PoolConfig, PoolGroupConfig},
        preset::PresetInfo,
        temperature::TemperatureConfig,
        tuning::TuningConfig,
    },
    data::{
        board::{BoardData, ChipData, MinerControlBoard},
        capabilities::{PowerTuningCapabilities, PresetTuningCapabilities, TuningCapabilities},
        collector::{
            DataCollector, DataExtensions, DataExtractor, DataField, DataLocation, get_by_pointer,
        },
        command::MinerCommand,
        device::{DeviceInfo, HashAlgorithm},
        fan::FanData,
        firmware::{FirmwareStats, RestoreStockOsResult},
        hashrate::{HashRate, HashRateUnit},
        message::{MessageSeverity, MinerComponent, MinerMessage},
        miner::TuningTarget,
        operating_state::OperatingState,
        pool::{PoolData, PoolGroupData, PoolURL},
        psu::PsuData,
        share::parse_share_difficulty,
    },
    traits::{miner::*, model::MinerModel},
    util::DEFAULT_RPC_TIMEOUT,
};
use asic_rs_makes_antminer::hardware::AntMinerControlBoard;
use async_trait::async_trait;
use macaddr::MacAddr;
use measurements::{AngularVelocity, Current, Frequency, Power, Temperature, Voltage};
use serde_json::Value;

use crate::{backends::v1::rpc::LUXMinerRPCAPI, firmware::LuxMinerFirmware};

mod rpc;

#[derive(Debug)]
pub struct LuxMinerV1 {
    pub ip: IpAddr,
    pub rpc: LUXMinerRPCAPI,
    pub device_info: DeviceInfo,
}

impl LuxMinerV1 {
    pub fn new(ip: IpAddr, model: impl MinerModel) -> Self {
        let algorithm = model.hash_algorithm();
        LuxMinerV1 {
            ip,
            rpc: LUXMinerRPCAPI::new(ip),
            device_info: DeviceInfo::new(model, LuxMinerFirmware::default(), algorithm),
        }
    }

    fn parse_temp_string(temp_str: &str) -> Option<Temperature> {
        let temps: Vec<f64> = temp_str
            .split('-')
            .filter_map(|s| s.parse().ok())
            .filter(|&temp| temp > 0.0)
            .collect();

        if !temps.is_empty() {
            let avg = temps.iter().sum::<f64>() / temps.len() as f64;
            Some(Temperature::from_celsius(avg))
        } else {
            None
        }
    }

    fn parse_f64(value: &Value) -> Option<f64> {
        value
            .as_f64()
            .or_else(|| value.as_str().and_then(|s| s.trim().parse().ok()))
            .filter(|value| value.is_finite())
    }

    fn parse_quota(value: Option<&Value>) -> u32 {
        value
            .and_then(Value::as_u64)
            .and_then(|quota| u32::try_from(quota).ok())
            .or_else(|| {
                value.and_then(Value::as_f64).and_then(|quota| {
                    if quota.is_finite() && quota >= 0.0 {
                        Some(quota.round() as u32)
                    } else {
                        None
                    }
                })
            })
            .unwrap_or_default()
    }

    fn parse_pool_config(config: &Value) -> Vec<PoolGroupConfig> {
        let groups = config
            .pointer("/groups/0/GROUPS")
            .or_else(|| config.pointer("/groups"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let pools = config
            .pointer("/pools/0/POOLS")
            .or_else(|| config.pointer("/pools"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        let mut ordered_groups: Vec<(u64, PoolGroupConfig)> = groups
            .iter()
            .filter_map(|group| {
                let group_id = group.get("GROUP").and_then(Value::as_u64)?;
                Some((
                    group_id,
                    PoolGroupConfig {
                        name: group
                            .get("Name")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_string(),
                        quota: Self::parse_quota(group.get("Quota")),
                        pools: vec![],
                    },
                ))
            })
            .collect();

        for pool in pools {
            let Some(url) = pool.get("URL").and_then(Value::as_str) else {
                continue;
            };
            if url.is_empty() {
                continue;
            }

            let group_id = pool
                .get("GROUP")
                .and_then(Value::as_u64)
                .unwrap_or_default();
            let pool_config = PoolConfig {
                url: PoolURL::from(url.to_string()),
                username: pool
                    .get("User")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                password: pool
                    .get("Password")
                    .or_else(|| pool.get("Pass"))
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
            };

            if let Some((_, group)) = ordered_groups
                .iter_mut()
                .find(|(existing_id, _)| *existing_id == group_id)
            {
                group.pools.push(pool_config);
            } else {
                ordered_groups.push((
                    group_id,
                    PoolGroupConfig {
                        name: String::new(),
                        quota: Self::parse_quota(pool.get("Quota")),
                        pools: vec![pool_config],
                    },
                ));
            }
        }

        ordered_groups.sort_by_key(|(group_id, _)| *group_id);
        ordered_groups.into_iter().map(|(_, group)| group).collect()
    }
}

#[async_trait]
impl APIClient for LuxMinerV1 {
    async fn get_api_result(&self, command: &MinerCommand<&'_ str>) -> anyhow::Result<Value> {
        match command {
            MinerCommand::RPC { .. } => self.rpc.get_api_result(command).await,
            _ => Err(anyhow::anyhow!(
                "Unsupported command type for {} API",
                LuxMinerFirmware::default()
            )),
        }
    }
}

impl GetConfigsLocations for LuxMinerV1 {
    fn get_configs_locations(&self, data_field: ConfigField) -> Vec<ConfigLocation> {
        const RPC_GROUPS: MinerCommand = MinerCommand::RPC {
            command: "groups",
            parameters: None,
        };

        const RPC_POOLS: MinerCommand = MinerCommand::RPC {
            command: "pools",
            parameters: None,
        };

        const RPC_TEMPCTRL: MinerCommand = MinerCommand::RPC {
            command: "tempctrl",
            parameters: None,
        };

        match data_field {
            ConfigField::Fan => vec![
                (
                    RPC_TEMPCTRL,
                    ConfigExtractor {
                        func: get_by_pointer,
                        key: Some("/TEMPCTRL/0"),
                        tag: Some("temperature"),
                    },
                ),
                (
                    MinerCommand::RPC {
                        command: "fans",
                        parameters: None,
                    },
                    ConfigExtractor {
                        func: get_by_pointer,
                        key: Some(""),
                        tag: Some("fans"),
                    },
                ),
            ],
            ConfigField::Temperature => vec![
                (
                    RPC_TEMPCTRL,
                    ConfigExtractor {
                        func: get_by_pointer,
                        key: Some("/TEMPCTRL/0"),
                        tag: Some("thresholds"),
                    },
                ),
                (
                    MinerCommand::RPC {
                        command: "config",
                        parameters: None,
                    },
                    ConfigExtractor {
                        func: get_by_pointer,
                        key: Some("/CONFIG/0/Cooling"),
                        tag: Some("cooling"),
                    },
                ),
            ],
            ConfigField::Tuning => vec![(
                MinerCommand::RPC {
                    command: "config",
                    parameters: None,
                },
                ConfigExtractor {
                    func: get_by_pointer,
                    key: Some("/CONFIG/0"),
                    tag: None,
                },
            )],
            ConfigField::Pools => vec![
                (
                    RPC_GROUPS,
                    ConfigExtractor {
                        func: get_by_pointer,
                        key: Some("/GROUPS"),
                        tag: Some("groups"),
                    },
                ),
                (
                    RPC_POOLS,
                    ConfigExtractor {
                        func: get_by_pointer,
                        key: Some("/POOLS"),
                        tag: Some("pools"),
                    },
                ),
            ],
            _ => vec![],
        }
    }
}

impl CollectConfigs for LuxMinerV1 {
    fn get_config_collector(&self) -> ConfigCollector<'_> {
        ConfigCollector::new(self)
    }
}

impl GetDataLocations for LuxMinerV1 {
    fn get_locations(&self, data_field: DataField) -> Vec<DataLocation> {
        const RPC_VERSION: MinerCommand = MinerCommand::RPC {
            command: "version",
            parameters: None,
        };

        const RPC_STATS: MinerCommand = MinerCommand::RPC {
            command: "stats",
            parameters: None,
        };

        const RPC_EVENTS: MinerCommand = MinerCommand::RPC {
            command: "events",
            parameters: None,
        };

        const RPC_POOLS: MinerCommand = MinerCommand::RPC {
            command: "pools",
            parameters: None,
        };

        const RPC_CONFIG: MinerCommand = MinerCommand::RPC {
            command: "config",
            parameters: None,
        };

        const RPC_FANS: MinerCommand = MinerCommand::RPC {
            command: "fans",
            parameters: None,
        };

        const RPC_POWER: MinerCommand = MinerCommand::RPC {
            command: "power",
            parameters: None,
        };

        const RPC_PROFILES: MinerCommand = MinerCommand::RPC {
            command: "profiles",
            parameters: None,
        };

        const RPC_TEMPS: MinerCommand = MinerCommand::RPC {
            command: "temps",
            parameters: None,
        };

        const RPC_DEVS: MinerCommand = MinerCommand::RPC {
            command: "devs",
            parameters: None,
        };

        const RPC_SUMMARY: MinerCommand = MinerCommand::RPC {
            command: "summary",
            parameters: None,
        };

        const RPC_PSUGET: MinerCommand = MinerCommand::RPC {
            command: "psuget",
            parameters: None,
        };

        match data_field {
            DataField::BestShare => vec![(
                RPC_SUMMARY,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/SUMMARY/0/Best Share"),
                    tag: None,
                },
            )],
            DataField::SessionBestShare => vec![(
                RPC_SUMMARY,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/SUMMARY/0"),
                    tag: None,
                },
            )],
            DataField::Psus => vec![
                (
                    RPC_PSUGET,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some(""),
                        tag: None,
                    },
                ),
                (
                    RPC_CONFIG,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/CONFIG/0/PSULabel"),
                        tag: Some("label"),
                    },
                ),
            ],
            DataField::PsuFans => vec![(
                RPC_PSUGET,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some(""),
                    tag: None,
                },
            )],
            DataField::Mac => vec![(
                RPC_CONFIG,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/CONFIG/0/MACAddr"),
                    tag: None,
                },
            )],
            DataField::Fans => vec![(
                RPC_FANS,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/FANS"),
                    tag: None,
                },
            )],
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
                    key: Some("/VERSION/0/Miner"),
                    tag: None,
                },
            )],
            DataField::Hostname => vec![(
                RPC_CONFIG,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/CONFIG/0/Hostname"),
                    tag: None,
                },
            )],
            DataField::Hashboards => vec![
                (
                    RPC_STATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/1"),
                        tag: Some("STATS"),
                    },
                ),
                (
                    RPC_TEMPS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some(""),
                        tag: None,
                    },
                ),
                (
                    MinerCommand::RPC {
                        command: "voltageget",
                        parameters: Some(Value::String("0".to_string())),
                    },
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/VOLTAGE"),
                        tag: Some("VOLTAGE_0"),
                    },
                ),
                (
                    MinerCommand::RPC {
                        command: "voltageget",
                        parameters: Some(Value::String("1".to_string())),
                    },
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/VOLTAGE"),
                        tag: Some("VOLTAGE_1"),
                    },
                ),
                (
                    MinerCommand::RPC {
                        command: "voltageget",
                        parameters: Some(Value::String("2".to_string())),
                    },
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/VOLTAGE"),
                        tag: Some("VOLTAGE_2"),
                    },
                ),
                (
                    MinerCommand::RPC {
                        command: "voltageget",
                        parameters: Some(Value::String("0".to_string())),
                    },
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/VOLTAGE"),
                        tag: Some("VOLTAGE_PSU"),
                    },
                ),
                (
                    RPC_TEMPS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some(""),
                        tag: Some("TEMPS"),
                    },
                ),
                (
                    RPC_DEVS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/DEVS"),
                        tag: Some("DEVS"),
                    },
                ),
            ],
            DataField::Chips => vec![
                (
                    MinerCommand::RPC {
                        command: "healthchipget",
                        parameters: Some(Value::String("0".to_string())),
                    },
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/CHIPS"),
                        tag: Some("CHIPS_0"),
                    },
                ),
                (
                    MinerCommand::RPC {
                        command: "healthchipget",
                        parameters: Some(Value::String("1".to_string())),
                    },
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/CHIPS"),
                        tag: Some("CHIPS_1"),
                    },
                ),
                (
                    MinerCommand::RPC {
                        command: "healthchipget",
                        parameters: Some(Value::String("2".to_string())),
                    },
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/CHIPS"),
                        tag: Some("CHIPS_2"),
                    },
                ),
            ],
            DataField::LightFlashing => vec![(
                RPC_CONFIG,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/CONFIG/0/RedLed"),
                    tag: None,
                },
            )],
            DataField::Uptime => vec![(
                RPC_STATS,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/STATS/1/Elapsed"),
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
            DataField::IsMining => vec![(
                RPC_CONFIG,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/CONFIG/0/CurtailMode"),
                    tag: None,
                },
            )],
            DataField::OperatingState => vec![
                (
                    RPC_CONFIG,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/CONFIG/0"),
                        tag: Some("config"),
                    },
                ),
                (
                    RPC_STATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/1/GHS 5s"),
                        tag: Some("hashrate"),
                    },
                ),
                (
                    RPC_EVENTS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/EVENTS"),
                        tag: Some("events"),
                    },
                ),
            ],
            DataField::DevFeeConnected => vec![(
                RPC_CONFIG,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/CONFIG/0/FeeStatus"),
                    tag: None,
                },
            )],
            DataField::Wattage => vec![(
                RPC_POWER,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/POWER/0/Watts"),
                    tag: None,
                },
            )],
            DataField::TuningTarget => vec![(
                RPC_CONFIG,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/CONFIG/0"),
                    tag: None,
                },
            )],
            DataField::TuningCapabilities => vec![
                (
                    RPC_CONFIG,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/CONFIG/0/IsPowerTargetSupported"),
                        tag: Some("power_supported"),
                    },
                ),
                (
                    RPC_PROFILES,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/PROFILES"),
                        tag: Some("profiles"),
                    },
                ),
                (
                    MinerCommand::RPC {
                        command: "limits",
                        parameters: None,
                    },
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/LIMITS/0"),
                        tag: Some("limits"),
                    },
                ),
            ],
            DataField::SerialNumber => vec![(
                RPC_CONFIG,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/CONFIG/0/SerialNumber"),
                    tag: None,
                },
            )],
            DataField::Messages => vec![(
                RPC_EVENTS,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/EVENTS"),
                    tag: None,
                },
            )],
            DataField::ControlBoardVersion => vec![(
                RPC_CONFIG,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/CONFIG/0/ControlBoardType"),
                    tag: None,
                },
            )],
            DataField::Hashrate => vec![(
                RPC_STATS,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/STATS/1/GHS 5s"),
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
            DataField::FluidTemperature => vec![(
                RPC_TEMPS,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some(""),
                    tag: None,
                },
            )],
            DataField::OutletFluidTemperature => vec![(
                RPC_TEMPS,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some(""),
                    tag: None,
                },
            )],
            _ => vec![],
        }
    }
}

impl GetIP for LuxMinerV1 {
    fn get_ip(&self) -> IpAddr {
        self.ip
    }
}

impl GetDeviceInfo for LuxMinerV1 {
    fn get_device_info(&self) -> DeviceInfo {
        self.device_info.clone()
    }
}

impl CollectData for LuxMinerV1 {
    fn get_collector(&self) -> DataCollector<'_> {
        DataCollector::new(self)
    }
}

impl GetMAC for LuxMinerV1 {
    fn parse_mac(&self, data: &HashMap<DataField, Value>) -> Option<MacAddr> {
        data.extract::<String>(DataField::Mac)
            .and_then(|s| MacAddr::from_str(&s.to_uppercase()).ok())
    }
}

impl GetHostname for LuxMinerV1 {
    fn parse_hostname(&self, data: &HashMap<DataField, Value>) -> Option<String> {
        data.extract::<String>(DataField::Hostname)
    }
}

impl GetApiVersion for LuxMinerV1 {
    fn parse_api_version(&self, data: &HashMap<DataField, Value>) -> Option<String> {
        data.extract::<String>(DataField::ApiVersion)
    }
}

impl GetFluidTemperature for LuxMinerV1 {
    fn parse_fluid_temperature(&self, data: &HashMap<DataField, Value>) -> Option<Temperature> {
        let temps = data.get(&DataField::FluidTemperature)?;
        let sensor = temps
            .pointer("/METADATA/0")
            .and_then(Value::as_object)
            .and_then(|metadata| {
                metadata.iter().find_map(|(key, entry)| {
                    (entry.get("Label").and_then(Value::as_str) == Some("Water Inlet"))
                        .then_some(key.as_str())
                })
            })
            .unwrap_or("WaterInlet");

        let mut sum = 0.0;
        let mut count = 0;
        for row in temps.get("TEMPS")?.as_array()? {
            if let Some(value) = row.get(sensor).and_then(Self::parse_f64)
                && value > 0.0
            {
                sum += value;
                count += 1;
            }
        }
        (count > 0).then(|| Temperature::from_celsius(sum / f64::from(count)))
    }

    fn parse_outlet_fluid_temperature(
        &self,
        data: &HashMap<DataField, Value>,
    ) -> Option<Temperature> {
        let temps = data.get(&DataField::OutletFluidTemperature)?;
        let sensor = temps
            .pointer("/METADATA/0")
            .and_then(Value::as_object)
            .and_then(|metadata| {
                metadata.iter().find_map(|(key, entry)| {
                    (entry.get("Label").and_then(Value::as_str) == Some("Water Outlet"))
                        .then_some(key.as_str())
                })
            })
            .unwrap_or("WaterOutlet");

        let mut sum = 0.0;
        let mut count = 0;
        for row in temps.get("TEMPS")?.as_array()? {
            if let Some(value) = row.get(sensor).and_then(Self::parse_f64)
                && value > 0.0
            {
                sum += value;
                count += 1;
            }
        }
        (count > 0).then(|| Temperature::from_celsius(sum / f64::from(count)))
    }
}

impl GetFirmwareVersion for LuxMinerV1 {
    fn parse_firmware_version(&self, data: &HashMap<DataField, Value>) -> Option<String> {
        data.extract::<String>(DataField::FirmwareVersion)
    }
}

impl GetHashboards for LuxMinerV1 {
    fn parse_hashboards(&self, data: &HashMap<DataField, Value>) -> Vec<BoardData> {
        let mut boards: Vec<BoardData> = (0..self.device_info.hardware.board_count().unwrap_or(0))
            .map(|idx| BoardData::new(idx, self.device_info.hardware.chips_for_board(idx as usize)))
            .collect();

        let Some(api_data) = data.get(&DataField::Hashboards) else {
            return boards;
        };
        let chip_data = data.get(&DataField::Chips);

        let devs_array = api_data.get("DEVS").and_then(|v| v.as_array());
        let stats_data = api_data.get("STATS");
        let temps_array = api_data.pointer("/TEMPS/TEMPS").and_then(|v| v.as_array());
        let algo = self.device_info.algo;
        let (stats_unit, nominal_unit) = match algo {
            HashAlgorithm::Equihash => (HashRateUnit::KiloSol, HashRateUnit::Sol),
            _ => (HashRateUnit::GigaHash, HashRateUnit::MegaHash),
        };
        let hashrate = |value: f64, unit| {
            if !value.is_finite() || value < 0.0 {
                return None;
            }
            Some(HashRate { value, unit, algo }.as_default_unit())
        };

        for board in boards.iter_mut() {
            let idx = board.position as usize;
            let b_id = board.position + 1; // STATS keys are 1-indexed

            if let Some(dev) = devs_array
                .and_then(|arr| arr.get(idx))
                .and_then(|v| v.as_object())
            {
                board.expected_hashrate = dev
                    .get("Nominal MHS")
                    .and_then(Self::parse_f64)
                    .and_then(|value| hashrate(value, nominal_unit));
                board.serial_number = dev
                    .get("SerialNumber")
                    .and_then(|v| v.as_str())
                    .map(str::to_string);
            }

            if let Some(stats) = stats_data {
                board.hashrate = stats
                    .get(format!("chain_rate{b_id}"))
                    .and_then(Self::parse_f64)
                    .and_then(|value| hashrate(value, stats_unit));
                board.board_temperature = stats
                    .get(format!("temp_pcb{b_id}"))
                    .and_then(|v| v.as_str())
                    .and_then(Self::parse_temp_string);
                board.inlet_chip_temperature = stats
                    .get(format!("temp_chip{b_id}"))
                    .and_then(|v| v.as_str())
                    .and_then(Self::parse_temp_string);
                board.working_chips = stats
                    .get(format!("chain_acn{b_id}"))
                    .and_then(|v| v.as_u64())
                    .map(|u| u as u16);
                board.frequency = stats
                    .get(format!("freq{b_id}"))
                    .and_then(|v| v.as_u64())
                    .map(|f| Frequency::from_megahertz(f as f64));
            }

            if let Some(temp_entry) = temps_array.and_then(|arr| {
                arr.iter()
                    .find(|e| e.get("ID").and_then(|v| v.as_u64()) == Some(idx as u64))
            }) {
                let exhaust_temps: Vec<f64> = [
                    temp_entry.get("TopLeft").and_then(|v| v.as_f64()),
                    temp_entry.get("BottomLeft").and_then(|v| v.as_f64()),
                ]
                .into_iter()
                .flatten()
                .filter(|&t| t > 0.0)
                .collect();
                if !exhaust_temps.is_empty() {
                    board.outlet_chip_temperature = Some(Temperature::from_celsius(
                        exhaust_temps.iter().sum::<f64>() / exhaust_temps.len() as f64,
                    ));
                }

                let intake_temps: Vec<f64> = [
                    temp_entry.get("TopRight").and_then(|v| v.as_f64()),
                    temp_entry.get("BottomRight").and_then(|v| v.as_f64()),
                ]
                .into_iter()
                .flatten()
                .filter(|&t| t > 0.0)
                .collect();
                if !intake_temps.is_empty() {
                    board.inlet_chip_temperature = Some(Temperature::from_celsius(
                        intake_temps.iter().sum::<f64>() / intake_temps.len() as f64,
                    ));
                }
            }

            if let Some(chip_data) = chip_data {
                board.chips = chip_data
                    .get(format!("CHIPS_{idx}"))
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_object())
                            .map(|o| ChipData {
                                position: o.get("Chip").and_then(|v| v.as_u64()).unwrap_or(0)
                                    as u16,
                                temperature: o
                                    .get("ChipTemp")
                                    .and_then(Self::parse_f64)
                                    .map(Temperature::from_celsius),
                                hashrate: o
                                    .get("GHS 1m")
                                    .and_then(Self::parse_f64)
                                    .and_then(|value| hashrate(value, stats_unit)),
                                frequency: o
                                    .get("Frequency")
                                    .and_then(|v| v.as_f64())
                                    .map(Frequency::from_megahertz),
                                tuned: o.get("Healthy").and_then(|v| v.as_str()).map(|s| s == "Y"),
                                working: o
                                    .get("Healthy")
                                    .and_then(|v| v.as_str())
                                    .map(|s| s == "Y" || s == "Unknown"),
                                voltage: None,
                            })
                            .collect()
                    })
                    .unwrap_or_default();
            }

            board.voltage = api_data
                .pointer(&format!("/VOLTAGE_{idx}/0/Voltage"))
                .and_then(|v| v.as_f64())
                .and_then(|v| {
                    if v == 0.0 {
                        // If we can't read from each board, try the PSU
                        api_data
                            .pointer("/VOLTAGE_PSU/0/Voltage")
                            .and_then(|v| v.as_f64())
                            .map(Voltage::from_volts)
                    } else {
                        Some(Voltage::from_volts(v))
                    }
                });

            let active = board.working_chips.unwrap_or(0) > 0
                || board
                    .hashrate
                    .as_ref()
                    .map(|h| h.value > 0.0)
                    .unwrap_or(false);
            board.active = Some(active);
            board.tuned = Some(active);
        }

        boards
    }
}

impl GetHashrate for LuxMinerV1 {
    fn parse_hashrate(&self, data: &HashMap<DataField, Value>) -> Option<HashRate> {
        let value = data.get(&DataField::Hashrate).and_then(Self::parse_f64)?;
        let algo = self.device_info.algo;
        let unit = match algo {
            HashAlgorithm::Equihash => HashRateUnit::KiloSol,
            _ => HashRateUnit::GigaHash,
        };
        if !value.is_finite() || value < 0.0 {
            return None;
        }
        Some(HashRate { value, unit, algo }.as_default_unit())
    }
}

impl GetExpectedHashrate for LuxMinerV1 {
    fn parse_expected_hashrate(&self, data: &HashMap<DataField, Value>) -> Option<HashRate> {
        let boards = data.get(&DataField::ExpectedHashrate)?.as_array()?;
        let mut rates = boards
            .iter()
            .filter_map(|board| board.get("Nominal MHS").and_then(Self::parse_f64));
        let value = rates.next()? + rates.sum::<f64>();
        let algo = self.device_info.algo;
        let unit = match algo {
            HashAlgorithm::Equihash => HashRateUnit::Sol,
            _ => HashRateUnit::MegaHash,
        };
        if !value.is_finite() || value < 0.0 {
            return None;
        }
        Some(HashRate { value, unit, algo }.as_default_unit())
    }
}

impl GetFans for LuxMinerV1 {
    fn parse_fans(&self, data: &HashMap<DataField, Value>) -> Vec<FanData> {
        data.get(&DataField::Fans)
            .and_then(|v| v.as_array())
            .into_iter()
            .flatten()
            .enumerate()
            .filter_map(|(idx, fan_info)| {
                let rpm = fan_info.get("RPM")?.as_f64()?;
                Some(FanData {
                    position: idx as i16,
                    rpm: Some(AngularVelocity::from_rpm(rpm)),
                })
            })
            .collect()
    }
}

impl GetLightFlashing for LuxMinerV1 {
    fn parse_light_flashing(&self, data: &HashMap<DataField, Value>) -> Option<bool> {
        data.extract::<String>(DataField::LightFlashing)
            .map(|s| s.to_lowercase() != "auto")
    }
}

impl GetUptime for LuxMinerV1 {
    fn parse_uptime(&self, data: &HashMap<DataField, Value>) -> Option<Duration> {
        data.extract_map::<u64, _>(DataField::Uptime, Duration::from_secs)
    }
}

impl GetBestShare for LuxMinerV1 {
    fn parse_best_share(&self, data: &HashMap<DataField, Value>) -> Option<f64> {
        data.get(&DataField::BestShare)
            .and_then(parse_share_difficulty)
    }
}

impl GetSessionBestShare for LuxMinerV1 {
    fn parse_session_best_share(&self, data: &HashMap<DataField, Value>) -> Option<f64> {
        let summary = data.get(&DataField::SessionBestShare)?;
        // Older LuxOS versions only report Best Share.
        summary
            .get("Best Session Share")
            .or_else(|| summary.get("Best Share"))
            .and_then(parse_share_difficulty)
    }
}

impl GetOperatingState for LuxMinerV1 {
    fn parse_operating_state(&self, data: &HashMap<DataField, Value>) -> Option<OperatingState> {
        let state = data.get(&DataField::OperatingState)?;
        let config = state.get("config");

        match config
            .and_then(|config| config.get("CurtailMode"))
            .and_then(Value::as_str)
        {
            Some("Sleep") => return Some(OperatingState::Paused {}),
            Some("WakeUp") => return Some(OperatingState::Starting {}),
            Some(mode) if !mode.trim().is_empty() && mode != "None" => {
                return Some(OperatingState::Unknown { raw: mode.into() });
            }
            _ => {}
        }

        let status = config
            .and_then(|config| config.get("SystemStatus"))
            .and_then(Value::as_str);
        if let Some(status) = status
            && !status.trim().is_empty()
            && status != "Normal"
        {
            return OperatingState::from_label(status);
        }

        // IsTuning can stay true between tuning runs on earlier LuxOS builds.
        if state
            .get("events")
            .and_then(Value::as_array)
            .is_some_and(|events| {
                events
                    .iter()
                    .any(|event| event.get("Code").and_then(Value::as_str) == Some("MINER_TUNING"))
            })
        {
            return Some(OperatingState::Tuning {});
        }

        // LuxOS also reports Normal before hashing starts after a wakeup.
        if status == Some("Normal")
            && state
                .get("hashrate")
                .and_then(Value::as_f64)
                .is_some_and(|rate| rate > 0.0)
        {
            Some(OperatingState::Mining {})
        } else {
            status.and_then(OperatingState::from_label)
        }
    }
}

impl GetDevFeeConnected for LuxMinerV1 {
    fn parse_devfee_connected(&self, data: &HashMap<DataField, Value>) -> Option<bool> {
        let status = data.extract::<String>(DataField::DevFeeConnected)?;
        let status = status.trim();
        (!status.is_empty()).then(|| status.eq_ignore_ascii_case("ok"))
    }
}

impl GetIsMining for LuxMinerV1 {
    fn parse_is_mining(&self, data: &HashMap<DataField, Value>) -> bool {
        // Only explicit sleep indicates a software pause, even during startup or ramp-up.
        data.get(&DataField::IsMining).and_then(Value::as_str) != Some("Sleep")
    }
}

impl GetPools for LuxMinerV1 {
    fn parse_pools(&self, data: &HashMap<DataField, Value>) -> Vec<PoolGroupData> {
        let mut groups: Vec<(u64, PoolGroupData)> = Vec::new();

        if let Some(pools_data) = data.get(&DataField::Pools).and_then(Value::as_array) {
            for pool in pools_data {
                let group_id = pool
                    .get("GROUP")
                    .and_then(Value::as_u64)
                    .unwrap_or_default();
                let accepted_shares = pool.get("Accepted").and_then(Value::as_u64);
                let rejected_shares = pool.get("Rejected").and_then(Value::as_u64);
                let last_share_time = accepted_shares
                    .filter(|shares| *shares > 0)
                    .and_then(|_| pool.get("Last Share Time"))
                    .and_then(asic_rs_core::util::parse_last_share_time);
                let pool_data = PoolData {
                    position: pool.get("POOL").and_then(Value::as_u64).map(|id| id as u16),
                    url: pool
                        .get("URL")
                        .and_then(|v| v.as_str())
                        .map(|s| PoolURL::from(s.to_string())),
                    user: pool.get("User").and_then(|v| v.as_str()).map(String::from),
                    alive: pool
                        .get("Status")
                        .and_then(|v| v.as_str())
                        .map(|s| s == "Alive"),
                    active: pool.get("Stratum Active").and_then(|v| v.as_bool()),
                    accepted_shares,
                    rejected_shares,
                    last_share_time,
                };

                if let Some((_, group)) = groups.iter_mut().find(|(id, _)| *id == group_id) {
                    group.pools.push(pool_data);
                } else {
                    groups.push((
                        group_id,
                        PoolGroupData {
                            name: String::new(),
                            quota: Self::parse_quota(pool.get("Quota")),
                            pools: vec![pool_data],
                        },
                    ));
                }
            }
        }

        groups.sort_by_key(|(group_id, _)| *group_id);
        groups.into_iter().map(|(_, group)| group).collect()
    }
}

impl GetSerialNumber for LuxMinerV1 {
    fn parse_serial_number(&self, data: &HashMap<DataField, Value>) -> Option<String> {
        match data.extract::<String>(DataField::SerialNumber) {
            Some(s) if !s.is_empty() => Some(s),
            _ => None,
        }
    }
}

impl GetControlBoardVersion for LuxMinerV1 {
    fn parse_control_board_version(
        &self,
        data: &HashMap<DataField, Value>,
    ) -> Option<MinerControlBoard> {
        data.extract::<String>(DataField::ControlBoardVersion)
            .and_then(|s| AntMinerControlBoard::parse(&s).map(|cb| cb.into()))
    }
}

impl GetWattage for LuxMinerV1 {
    fn parse_wattage(&self, data: &HashMap<DataField, Value>) -> Option<Power> {
        data.extract_map::<f64, _>(DataField::Wattage, Power::from_watts)
    }
}

impl GetTuningTarget for LuxMinerV1 {
    fn parse_tuning_target(&self, data: &HashMap<DataField, Value>) -> Option<TuningTarget> {
        let config = data.get(&DataField::TuningTarget)?;
        if config.get("IsPowerTargetEnabled").and_then(Value::as_bool) == Some(true) {
            let watts = config.get("IdealPowerTarget").and_then(Self::parse_f64)?;
            return (watts > 0.0).then(|| TuningTarget::from_watts(watts));
        }
        let profile = config.get("Profile")?.as_str()?;
        (!profile.trim().is_empty()).then(|| TuningTarget::Preset(profile.to_owned()))
    }
}

impl GetScaledTuningTarget for LuxMinerV1 {
    fn parse_scaled_tuning_target(&self, data: &HashMap<DataField, Value>) -> Option<TuningTarget> {
        let config = data.get(&DataField::TuningTarget)?;
        let watts = config.get("ActualPowerTarget").and_then(Self::parse_f64)?;
        (config.get("IsPowerTargetEnabled")?.as_bool()? && watts > 0.0)
            .then(|| TuningTarget::from_watts(watts))
    }
}

impl GetTuningCapabilities for LuxMinerV1 {
    fn parse_tuning_capabilities(
        &self,
        data: &HashMap<DataField, Value>,
    ) -> Option<TuningCapabilities> {
        let state = data.get(&DataField::TuningCapabilities)?;
        let power =
            (state.get("power_supported").and_then(Value::as_bool) == Some(true)).then(|| {
                let limit = |key: &str| {
                    state
                        .get("limits")?
                        .get(key)
                        .and_then(Self::parse_f64)
                        .filter(|watts| *watts > 0.0)
                        .map(TuningTarget::from_watts)
                };
                PowerTuningCapabilities {
                    default: None,
                    minimum: limit("PowerTargetMin"),
                    maximum: limit("PowerTargetMax"),
                }
            });
        let names: Vec<_> = state
            .get("profiles")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|profile| profile.get("Profile Name")?.as_str())
            .filter(|name| !name.trim().is_empty())
            .collect();
        let presets = (!names.is_empty()).then(|| PresetTuningCapabilities {
            default: names
                .contains(&"default")
                .then(|| TuningTarget::Preset("default".into())),
            presets: names
                .into_iter()
                .map(|name| TuningTarget::Preset(name.into()))
                .collect(),
        });

        (power.is_some() || presets.is_some()).then_some(TuningCapabilities {
            power,
            presets,
            ..Default::default()
        })
    }
}

impl SupportsTimezoneConfig for LuxMinerV1 {
    // [unsupported(supports_timezone_config)]: The LuxOS API documents no miner timezone settings.
}

impl GetPsuFans for LuxMinerV1 {
    fn parse_psu_fans(&self, data: &HashMap<DataField, Value>) -> Vec<FanData> {
        let Some(psu) = data.get(&DataField::PsuFans) else {
            return Vec::new();
        };
        psu.pointer("/PSUMONITORING/0/FanRPM")
            .and_then(Self::parse_f64)
            .or_else(|| psu.pointer("/PSUFAN/0/SpeedRPM").and_then(Self::parse_f64))
            .filter(|rpm| *rpm >= 0.0)
            .map(|rpm| FanData {
                position: 0,
                rpm: Some(AngularVelocity::from_rpm(rpm)),
            })
            .into_iter()
            .collect()
    }
}

impl GetPsus for LuxMinerV1 {
    fn parse_psus(&self, data: &HashMap<DataField, Value>) -> Option<Vec<PsuData>> {
        let psu = data.get(&DataField::Psus)?;
        let information = psu.pointer("/PSUINFORMATION/0");
        let monitoring = psu.pointer("/PSUMONITORING/0");
        let clean_text = |value: &Value| {
            let text = value.as_str()?.trim();
            (!text.is_empty() && !text.eq_ignore_ascii_case("N/A")).then(|| text.to_owned())
        };
        let text = |key: &str| clean_text(information?.get(key)?);
        let number = |key: &str| monitoring?.get(key).and_then(Self::parse_f64);
        let input_power = number("InputPower");
        let output_power = number("OutputPower");
        let efficiency = input_power
            .zip(output_power)
            .filter(|&(input, output)| input > 0.0 && (0.0..=input).contains(&output))
            .map(|(input, output)| output / input);
        let temperature = ["Temperature0", "Temperature1", "Temperature2"]
            .into_iter()
            .filter_map(number)
            .reduce(f64::max);

        let telemetry = PsuData {
            position: 0,
            model: text("Model").or_else(|| psu.get("label").and_then(clean_text)),
            serial_number: text("SerialNumber"),
            firmware_version: match (text("SWVersion1"), text("SWVersion2")) {
                (Some(primary), Some(secondary)) => Some(format!("{primary}.{secondary}")),
                (primary, secondary) => primary.or(secondary),
            },
            input_voltage: number("InputVoltage").map(Voltage::from_volts),
            output_voltage: number("OutputVoltage").map(Voltage::from_volts),
            output_current: number("OutputCurrent").map(Current::from_amperes),
            input_power: input_power.map(Power::from_watts),
            output_power: output_power.map(Power::from_watts),
            efficiency,
            temperature: temperature.map(Temperature::from_celsius),
        };

        (telemetry != PsuData::default()).then(|| vec![telemetry])
    }
}

impl GetMessages for LuxMinerV1 {
    fn parse_messages(&self, data: &HashMap<DataField, Value>) -> Vec<MinerMessage> {
        data.get(&DataField::Messages)
            .and_then(|v| v.as_array())
            .into_iter()
            .flatten()
            .filter_map(|event| {
                let code = event.get("Code")?.as_str()?;
                let description = event
                    .get("Description")
                    .and_then(|v| v.as_str())
                    .unwrap_or(code);

                let severity = match event.get("Severity").and_then(Value::as_str) {
                    Some("Info") => MessageSeverity::Info,
                    Some("Warning") => MessageSeverity::Warning,
                    Some("Critical") => MessageSeverity::Error,
                    _ => {
                        if code.contains("FAILURE")
                            || code.contains("PANIC")
                            || (code.contains("SHUTDOWN") && !code.ends_with("USER"))
                        {
                            MessageSeverity::Error
                        } else if matches!(
                            code,
                            "MINER_TUNED"
                                | "MINER_TUNING"
                                | "IDLE"
                                | "SLEEP"
                                | "REBOOT_USER"
                                | "SHUTDOWN_USER"
                                | "REBOOT_SYSINIT"
                                | "HASH_ON_DISCONNECT"
                        ) {
                            MessageSeverity::Info
                        } else {
                            MessageSeverity::Warning
                        }
                    }
                };

                let target = event.get("Target").and_then(|v| v.as_str());
                let id = event.get("ID").and_then(|v| v.as_u64());
                let component =
                    id.and_then(|id| u16::try_from(id).ok())
                        .and_then(|idx| match target {
                            Some("BOARD") => Some(MinerComponent::hashboard(idx)),
                            Some("FAN") => Some(MinerComponent::fan(idx)),
                            _ => None,
                        });

                Some(MinerMessage::with_component(
                    0,
                    0,
                    description.to_string(),
                    severity,
                    component,
                ))
            })
            .collect()
    }
}

#[async_trait]
impl SetFaultLight for LuxMinerV1 {
    async fn set_fault_light(&self, fault: bool) -> anyhow::Result<bool> {
        let mode = match fault {
            true => "blink",
            false => "auto",
        };
        self.rpc.ledset("red", mode).await?;
        Ok(true)
    }
    fn supports_set_fault_light(&self) -> bool {
        true
    }
}

#[async_trait]
impl SetPowerLimit for LuxMinerV1 {
    fn supports_set_power_limit(&self) -> bool {
        false
    }
}

#[async_trait]
impl SupportsPoolsConfig for LuxMinerV1 {
    // [unsupported(supports_stratum_v2)]: The LuxOS API documents no native Stratum V2 pool connections.

    fn parse_pools_config(
        &self,
        data: &HashMap<ConfigField, Value>,
    ) -> anyhow::Result<Vec<PoolGroupConfig>> {
        let Some(pools_data) = data.get(&ConfigField::Pools) else {
            return Ok(vec![]);
        };

        Ok(Self::parse_pool_config(pools_data))
    }

    async fn set_pools_config(&self, config: Vec<PoolGroupConfig>) -> anyhow::Result<bool> {
        let mut collector = self.get_config_collector();
        let current_pool_config_data = collector.collect(&[ConfigField::Pools]).await;
        let current_groups = current_pool_config_data
            .get(&ConfigField::Pools)
            .and_then(|config| {
                config
                    .pointer("/groups/0/GROUPS")
                    .or_else(|| config.pointer("/groups"))
                    .and_then(Value::as_array)
                    .cloned()
            })
            .unwrap_or_default();
        let mut group_ids: Vec<u32> = current_groups
            .iter()
            .filter_map(|group| group.get("GROUP").and_then(Value::as_u64))
            .map(|id| id as u32)
            .collect();
        group_ids.sort_unstable_by(|a, b| b.cmp(a));

        for group_id in group_ids {
            self.rpc.removegroup(group_id).await?;
        }

        for group in &config {
            self.rpc.addgroup(&group.name, group.quota).await?;
        }

        for (group_id, group) in config.iter().enumerate() {
            for pool in &group.pools {
                self.rpc
                    .addpool(
                        &pool.url.to_string(),
                        &pool.username,
                        &pool.password,
                        Some(&group_id.to_string()),
                    )
                    .await?;
            }
        }

        Ok(true)
    }

    fn supports_pools_config(&self) -> bool {
        true
    }
}

#[async_trait]
impl Restart for LuxMinerV1 {
    async fn restart(&self) -> anyhow::Result<bool> {
        // Miners often reboot before responding — any error (timeout,
        // connection reset, broken pipe) likely means the miner is rebooting.
        let _ = self.rpc.reboot_device().await;
        Ok(true)
    }
    fn supports_restart(&self) -> bool {
        true
    }
}

#[async_trait]
impl Pause for LuxMinerV1 {
    async fn pause(&self, _at_time: Option<Duration>) -> anyhow::Result<bool> {
        self.rpc.sleep().await?;
        Ok(true)
    }
    fn supports_pause(&self) -> bool {
        true
    }
}

#[async_trait]
impl Resume for LuxMinerV1 {
    async fn resume(&self, _at_time: Option<Duration>) -> anyhow::Result<bool> {
        self.rpc.wakeup().await?;
        Ok(true)
    }
    fn supports_resume(&self) -> bool {
        true
    }
}

impl ChangePassword for LuxMinerV1 {
    // [unsupported(change_password)]: The LuxOS API documents no device password management.
    fn supports_change_password(&self) -> bool {
        false
    }
}

#[async_trait]
impl ReadLogs for LuxMinerV1 {
    async fn read_logs(&self) -> anyhow::Result<String> {
        let address = SocketAddr::new(self.ip, 8080);
        // The live log ring retains at most 1000 entries.
        let url = format!("http://{address}/log/live?page=0&page_size=1000");
        let response: Value = reqwest::Client::builder()
            .no_proxy()
            .timeout(DEFAULT_RPC_TIMEOUT)
            .build()?
            .get(url)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        let entries = response
            .get("data")
            .and_then(Value::as_array)
            .context("LuxOS log response is missing its data array")?;

        Ok(entries
            .iter()
            .map(|entry| {
                let field = |key: &str| entry.get(key).and_then(Value::as_str).unwrap_or_default();
                let fields = &entry["fields"];
                let message = fields
                    .get("message")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .unwrap_or_else(|| fields.to_string());
                format!(
                    "{} {} {} {}",
                    field("timestamp"),
                    field("level"),
                    field("target"),
                    message
                )
            })
            .collect::<Vec<_>>()
            .join("\n"))
    }

    fn supports_read_logs(&self) -> bool {
        true
    }
}

impl FactoryReset for LuxMinerV1 {
    fn supports_factory_reset(&self) -> bool {
        false
    }
}

#[async_trait]
impl RestartMining for LuxMinerV1 {
    async fn restart_mining(&self) -> anyhow::Result<bool> {
        self.rpc.reset_miner().await?;
        Ok(true)
    }

    fn supports_restart_mining(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod restart_mining_tests;

#[async_trait]
impl RestoreStockOs for LuxMinerV1 {
    async fn restore_stock_os(&self) -> anyhow::Result<RestoreStockOsResult> {
        self.rpc.uninstall_luxos().await?;
        Ok(RestoreStockOsResult::accepted(None))
    }

    fn supports_restore_stock_os(&self) -> bool {
        true
    }
}

#[async_trait]
impl SupportsScalingConfig for LuxMinerV1 {
    // [unsupported(reset_scaling)]: The LuxOS API documents no independent reset of active thermal scaling state.
    // [unsupported(supports_scaling_config)]: LuxOS exposes thermal scaling bounds but documents no configurable thermal scaling step size.
    fn supports_scaling_config(&self) -> bool {
        false
    }
}

#[async_trait]
impl UpgradeFirmware for LuxMinerV1 {
    // [unsupported(upgrade_firmware)]: LuxOS documents branch-based updates without a caller-supplied firmware image.
    fn supports_upgrade_firmware(&self) -> bool {
        false
    }

    fn supports_check_firmware_update(&self) -> bool {
        true
    }

    fn supports_check_firmware_update_with_client(&self) -> bool {
        true
    }

    async fn check_firmware_update(&self) -> anyhow::Result<FirmwareStats> {
        self.check_firmware_update_with_client(self).await
    }

    async fn check_firmware_update_with_client(
        &self,
        client: &dyn APIClient,
    ) -> anyhow::Result<FirmwareStats> {
        let response = client
            .get_api_result(&MinerCommand::RPC {
                command: "updatecheck",
                parameters: None,
            })
            .await?;
        let packages = response["UPDATES"]
            .as_array()
            .context("LuxOS did not return update packages")?;
        let package = packages
            .iter()
            .find(|package| package["Package"].as_str() == Some("luxminer"))
            .context("LuxOS did not return the luxminer package")?;
        let version = |field: &str| -> anyhow::Result<Option<semver::Version>> {
            let value = package[field]
                .as_str()
                .context("Missing LuxOS package version")?;
            if value.is_empty() {
                return Ok(None);
            }
            Ok(Some(
                semver::Version::parse(value).context("Invalid LuxOS package version")?,
            ))
        };
        Ok(FirmwareStats {
            current_version: version("Installed")?,
            latest_version: version("Available")?,
            firmware: None,
        })
    }

    fn supports_auto_upgrade_firmware(&self) -> bool {
        true
    }

    /// Trigger the miner's configured manual update action, which defaults to
    /// downloading and applying the update. Success confirms the trigger.
    async fn auto_upgrade_firmware(&self) -> anyhow::Result<bool> {
        let stats = self.check_firmware_update().await?;
        stats
            .current_version
            .as_ref()
            .context("LuxOS did not report an installed luxminer version")?;
        if !stats.update_available() {
            return Ok(false);
        }
        self.rpc.send_command("updaterun", true, None).await?;
        Ok(true)
    }
}

impl HasAuth for LuxMinerV1 {}
impl HasDefaultAuth for LuxMinerV1 {}

impl Validate for LuxMinerV1 {
    type Firmware = LuxMinerFirmware;
}

#[async_trait]
impl SupportsTuningConfig for LuxMinerV1 {
    fn parse_tuning_config(
        &self,
        data: &HashMap<ConfigField, Value>,
    ) -> anyhow::Result<TuningConfig> {
        let config = data
            .get(&ConfigField::Tuning)
            .context("LuxOS did not report a tuning setpoint")?;
        let target = if config.get("IsPowerTargetEnabled").and_then(Value::as_bool) == Some(true) {
            config
                .get("IdealPowerTarget")
                .and_then(Self::parse_f64)
                .filter(|watts| *watts > 0.0)
                .map(TuningTarget::from_watts)
        } else {
            config
                .get("Profile")
                .and_then(Value::as_str)
                .filter(|profile| !profile.trim().is_empty())
                .map(|profile| TuningTarget::Preset(profile.to_owned()))
        };
        target
            .map(TuningConfig::new)
            .context("LuxOS did not report a tuning setpoint")
    }

    fn supports_tuning_config(&self) -> bool {
        false
    }
}

#[async_trait]
impl SupportsFanConfig for LuxMinerV1 {
    fn parse_fan_config(&self, data: &HashMap<ConfigField, Value>) -> anyhow::Result<FanConfig> {
        let config = data
            .get(&ConfigField::Fan)
            .context("LuxOS did not report fan configuration")?;
        match config.pointer("/temperature/Mode").and_then(Value::as_str) {
            Some("Automatic") => {
                let target = config
                    .pointer("/temperature/ChipTarget")
                    .and_then(Self::parse_f64)
                    .filter(|target| *target > 0.0)
                    .or_else(|| {
                        config
                            .pointer("/temperature/Target")
                            .and_then(Self::parse_f64)
                    })
                    .context("LuxOS did not report an automatic fan temperature target")?;
                let idle = config
                    .pointer("/fans/FANCTRL/0/PowerOffSpeed")
                    .and_then(Value::as_u64);
                Ok(FanConfig::auto(target, idle))
            }
            Some("Manual") => {
                let speed = config
                    .pointer("/fans/FANS")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(|fan| fan.get("Speed").and_then(Value::as_u64))
                    .max()
                    .context("LuxOS did not report a manual fan speed")?;
                Ok(FanConfig::manual(speed))
            }
            _ => bail!("LuxOS did not report a recognized fan control mode"),
        }
    }

    fn supports_fan_config(&self) -> bool {
        false
    }
}

impl SupportsTemperatureConfig for LuxMinerV1 {
    fn parse_temperature_config(
        &self,
        data: &HashMap<ConfigField, Value>,
    ) -> anyhow::Result<TemperatureConfig> {
        let control = data
            .get(&ConfigField::Temperature)
            .context("LuxOS did not report temperature configuration")?;
        let thresholds = control
            .get("thresholds")
            .context("LuxOS did not report thermal thresholds")?;
        let number = |key: &str| thresholds.get(key).and_then(Self::parse_f64);
        let minimum = if control.get("cooling").and_then(Value::as_str) == Some("Hydro") {
            number("WaterInletStartup")
        } else {
            None
        };
        Ok(TemperatureConfig {
            hot: number("Hot"),
            danger: number("Dangerous"),
            minimum,
        })
    }

    fn supports_temperature_config(&self) -> bool {
        true
    }
}
impl GetTuningPercent for LuxMinerV1 {
    // [unsupported(get_tuning_percent)]: The LuxOS API reports profiles and wattage targets without a manual tuning percentage.
}
impl SetHashboardsEnabled for LuxMinerV1 {}

impl SetTuningPercent for LuxMinerV1 {
    // [unsupported(set_tuning_percent)]: The LuxOS API accepts profiles and wattage targets without a manual percentage target.
}

#[async_trait]
impl SupportsPresets for LuxMinerV1 {
    async fn get_presets(&self) -> Vec<PresetInfo> {
        let Ok(response) = self.rpc.profiles().await else {
            return Vec::new();
        };
        response
            .get("PROFILES")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|profile| {
                let name = profile.get("Profile Name")?.as_str()?;
                if name.trim().is_empty() {
                    return None;
                }
                let watts = profile
                    .get("Watts")
                    .and_then(Self::parse_f64)
                    .filter(|value| *value > 0.0);
                let hashrate = profile
                    .get("Hashrate")
                    .and_then(Self::parse_f64)
                    .filter(|value| *value > 0.0);
                let unit = match self.device_info.algo {
                    HashAlgorithm::Equihash => HashRateUnit::KiloSol,
                    _ => HashRateUnit::TeraHash,
                };
                let pretty = match (watts, hashrate) {
                    (Some(watts), Some(hashrate)) => format!("{watts} W ~ {hashrate} {unit}"),
                    (Some(watts), None) => format!("{watts} W"),
                    (None, Some(hashrate)) => format!("{hashrate} {unit}"),
                    (None, None) => name.to_owned(),
                };
                Some(PresetInfo {
                    name: name.to_owned(),
                    pretty: Some(pretty),
                    status: profile
                        .get("IsTuned")
                        .and_then(Value::as_bool)
                        .map(|tuned| if tuned { "tuned" } else { "untuned" }.to_owned()),
                })
            })
            .collect()
    }

    fn supports_presets(&self) -> bool {
        true
    }
}
#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use serde_json::json;
    use tokio::{
        io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
        net::TcpListener,
    };

    use asic_rs_core::test::api::MockAPIClient;
    use asic_rs_makes_antminer::models::AntMinerModel;

    use super::*;
    use crate::test::json::v1::{
        CONFIG, DEVS, EVENTS, FANS, HEALTHCHIPGET_0, HEALTHCHIPGET_1, HEALTHCHIPGET_2, POOLS,
        POWER, PROFILES, STATS, SUMMARY, TEMPS, VERSION, VOLTAGEGET_0, VOLTAGEGET_1, VOLTAGEGET_2,
    };

    struct MockRestoreServer {
        port: u16,
        requests: Arc<Mutex<Vec<Value>>>,
        task: tokio::task::JoinHandle<anyhow::Result<()>>,
    }

    async fn mock_restore_server(
        uninstall_status: &'static str,
        uninstall_message: &'static str,
    ) -> anyhow::Result<MockRestoreServer> {
        mock_privileged_server("uninstallluxos", uninstall_status, uninstall_message).await
    }

    /// Answers `session`, then the one privileged `command` with the given
    /// status and message.
    async fn mock_privileged_server(
        privileged_command: &'static str,
        uninstall_status: &'static str,
        uninstall_message: &'static str,
    ) -> anyhow::Result<MockRestoreServer> {
        let requests = Arc::new(Mutex::new(Vec::new()));
        let server_requests = Arc::clone(&requests);
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let port = listener.local_addr()?.port();

        let task = tokio::spawn(async move {
            for request_idx in 0..2 {
                let (socket, _) =
                    tokio::time::timeout(std::time::Duration::from_secs(2), listener.accept())
                        .await
                        .map_err(|_| {
                            anyhow::anyhow!("timed out waiting for request {}", request_idx + 1)
                        })??;
                let (reader, mut writer) = socket.into_split();
                let mut reader = BufReader::new(reader);
                let mut line = String::new();
                reader.read_line(&mut line).await?;

                let request: Value = serde_json::from_str(line.trim_end())?;
                let command = request
                    .get("command")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                server_requests.lock().unwrap().push(request.clone());

                let response = match command {
                    "session" => json!({
                        "SESSION": [{ "SessionID": "test-session-id" }],
                        "STATUS": [{ "STATUS": "S", "Msg": "Session found" }]
                    }),
                    command if command == privileged_command => json!({
                        "STATUS": [{
                            "STATUS": uninstall_status,
                            "Msg": uninstall_message
                        }]
                    }),
                    other => anyhow::bail!("unexpected command: {other}"),
                };

                writer.write_all(format!("{response}\n").as_bytes()).await?;
            }

            Ok(())
        });

        Ok(MockRestoreServer {
            port,
            requests,
            task,
        })
    }

    #[tokio::test]

    async fn test_luxminer_v1() -> anyhow::Result<()> {
        let miner = LuxMinerV1::new(IpAddr::from([127, 0, 0, 1]), AntMinerModel::S19KPro);

        let mut results = HashMap::new();
        let version_cmd = MinerCommand::RPC {
            command: "version",
            parameters: None,
        };

        let stats_cmd = MinerCommand::RPC {
            command: "stats",
            parameters: None,
        };

        let summary_cmd = MinerCommand::RPC {
            command: "summary",
            parameters: None,
        };

        let pools_cmd = MinerCommand::RPC {
            command: "pools",
            parameters: None,
        };

        let config_cmd = MinerCommand::RPC {
            command: "config",
            parameters: None,
        };

        let fans_cmd = MinerCommand::RPC {
            command: "fans",
            parameters: None,
        };

        let power_cmd = MinerCommand::RPC {
            command: "power",
            parameters: None,
        };

        let profiles_cmd = MinerCommand::RPC {
            command: "profiles",
            parameters: None,
        };

        let temps_cmd = MinerCommand::RPC {
            command: "temps",
            parameters: None,
        };

        let devs_cmd = MinerCommand::RPC {
            command: "devs",
            parameters: None,
        };

        results.insert(version_cmd, Value::from_str(VERSION)?);
        results.insert(stats_cmd, Value::from_str(STATS)?);
        results.insert(summary_cmd, Value::from_str(SUMMARY)?);
        results.insert(pools_cmd, Value::from_str(POOLS)?);
        results.insert(config_cmd, Value::from_str(CONFIG)?);
        results.insert(fans_cmd, Value::from_str(FANS)?);
        results.insert(power_cmd, Value::from_str(POWER)?);
        results.insert(profiles_cmd, Value::from_str(PROFILES)?);
        results.insert(temps_cmd, Value::from_str(TEMPS)?);
        results.insert(devs_cmd, Value::from_str(DEVS)?);
        results.insert(
            MinerCommand::RPC {
                command: "events",
                parameters: None,
            },
            Value::from_str(EVENTS)?,
        );

        results.insert(
            MinerCommand::RPC {
                command: "voltageget",
                parameters: Some(Value::String("0".to_string())),
            },
            Value::from_str(VOLTAGEGET_0)?,
        );
        results.insert(
            MinerCommand::RPC {
                command: "voltageget",
                parameters: Some(Value::String("1".to_string())),
            },
            Value::from_str(VOLTAGEGET_1)?,
        );
        results.insert(
            MinerCommand::RPC {
                command: "voltageget",
                parameters: Some(Value::String("2".to_string())),
            },
            Value::from_str(VOLTAGEGET_2)?,
        );
        results.insert(
            MinerCommand::RPC {
                command: "healthchipget",
                parameters: Some(Value::String("0".to_string())),
            },
            Value::from_str(HEALTHCHIPGET_0)?,
        );
        results.insert(
            MinerCommand::RPC {
                command: "healthchipget",
                parameters: Some(Value::String("1".to_string())),
            },
            Value::from_str(HEALTHCHIPGET_1)?,
        );
        results.insert(
            MinerCommand::RPC {
                command: "healthchipget",
                parameters: Some(Value::String("2".to_string())),
            },
            Value::from_str(HEALTHCHIPGET_2)?,
        );

        let mock_api = MockAPIClient::new(results);

        let mut collector = DataCollector::new_with_client(&miner, &mock_api);
        let data = collector.collect(&[DataField::Hashboards]).await;
        assert!(!data.contains_key(&DataField::Chips));
        let hashboards_without_chips = miner.parse_hashboards(&data);
        assert!(hashboards_without_chips[0].chips.is_empty());
        assert!(hashboards_without_chips[0].hashrate.is_some());
        assert!(hashboards_without_chips[0].working_chips.is_some());

        let mut collector = DataCollector::new_with_client(&miner, &mock_api);
        let data = collector
            .collect(&[DataField::Hashboards, DataField::Chips])
            .await;
        let hashboards_with_chips = miner.parse_hashboards(&data);
        assert_eq!(hashboards_with_chips[0].chips.len(), 77);
        assert_eq!(
            hashboards_without_chips[0].hashrate,
            hashboards_with_chips[0].hashrate
        );
        assert_eq!(
            hashboards_without_chips[0].frequency,
            hashboards_with_chips[0].frequency
        );
        assert_eq!(
            hashboards_without_chips[0].working_chips,
            hashboards_with_chips[0].working_chips
        );

        let mut collector = DataCollector::new_with_client(&miner, &mock_api);
        let data = collector.collect_all().await;

        let miner_data = miner.parse_data(data);

        assert_eq!(
            miner_data.mac,
            Some(MacAddr::from_str("62:f7:5e:b7:10:46")?)
        );
        assert_eq!(
            miner_data.serial_number,
            Some("JYZZB0UBDJABF06RB".to_string())
        );
        assert_eq!(miner_data.hostname, Some("UrlacherS19k".to_string()));
        assert_eq!(miner_data.api_version, Some("3.7".to_string()));
        assert_eq!(miner_data.devfee_connected, Some(true));
        assert_eq!(miner_data.best_share, Some(32768.0));
        assert_eq!(miner_data.session_best_share, Some(32768.0));
        assert_eq!(
            miner_data.firmware_version,
            Some("2025.4.8.220305".to_string())
        );
        assert_eq!(
            miner_data.control_board_version,
            Some(AntMinerControlBoard::CVITek.into())
        );
        assert_eq!(miner_data.wattage, Some(Power::from_watts(1051f64)));
        assert_eq!(
            miner_data.tuning_target,
            Some(TuningTarget::Preset("290MHz".into()))
        );
        assert_eq!(miner_data.fans.len(), 4);
        assert_eq!(miner_data.hashboards[0].chips.len(), 77);
        assert_eq!(miner_data.pools.len(), 2);
        assert_eq!(miner_data.pools[0].len(), 2);
        assert_eq!(miner_data.pools[1].len(), 2);
        assert!(miner_data.pools[0].pools[0].last_share_time.is_some());
        assert_eq!(miner_data.pools[0].pools[1].last_share_time, None);
        assert!(miner_data.pools[1].pools[0].last_share_time.is_some());
        assert_eq!(miner_data.pools[1].pools[1].last_share_time, None);

        assert_eq!(miner_data.messages.len(), 9);
        assert_eq!(miner_data.messages[0].severity, MessageSeverity::Warning);
        assert_eq!(miner_data.messages[0].component, None);
        assert_eq!(
            miner_data.messages[0].message,
            "Miner shutdown due to NOPIC protection."
        );
        assert_eq!(miner_data.messages[8].severity, MessageSeverity::Info);
        assert_eq!(
            miner_data.messages[8].component,
            Some(MinerComponent::hashboard(2))
        );
        assert_eq!(
            miner_data.messages[8].message,
            "Board shutdown due to user request."
        );
        assert_eq!(miner_data.messages[1].severity, MessageSeverity::Warning);
        assert_eq!(
            miner_data.messages[1].component,
            Some(MinerComponent::hashboard(0))
        );
        assert_eq!(
            miner_data.messages[1].message,
            "Board reboot due to it not hashing."
        );

        Ok(())
    }

    #[test]
    fn devfee_connection_uses_fee_status() {
        let miner = LuxMinerV1::new(IpAddr::from([127, 0, 0, 1]), AntMinerModel::S19KPro);

        for (status, expected) in [
            (Some(json!("Ok")), Some(true)),
            (Some(json!("Connection failed")), Some(false)),
            (Some(json!("  ")), None),
            (None, None),
        ] {
            let mut data = HashMap::new();
            if let Some(status) = status {
                data.insert(DataField::DevFeeConnected, status);
            }
            assert_eq!(miner.parse_devfee_connected(&data), expected);
        }
    }

    #[test]
    fn test_parse_lux_pools_config_with_empty_group() {
        let config = json!({
            "groups": [
                { "GROUP": 0, "Name": "default", "Quota": 80.0 },
                { "GROUP": 1, "Name": "testTWO", "Quota": 1.0 },
                { "GROUP": 2, "Name": "empty-group", "Quota": 5.0 }
            ],
            "pools": [
                {
                    "POOL": 0,
                    "GROUP": 0,
                    "Quota": 80.0,
                    "URL": "stratum+tcp://fuzz-7a3.invalid:17000",
                    "User": "rand-worker-a9"
                },
                {
                    "POOL": 1,
                    "GROUP": 1,
                    "Quota": 1.0,
                    "URL": "stratum+tcp://fuzz-c42.invalid:27001",
                    "User": "rand-worker-b4"
                }
            ]
        });

        let groups = LuxMinerV1::parse_pool_config(&config);

        assert_eq!(groups.len(), 3);
        assert_eq!(groups[0].name, "default");
        assert_eq!(groups[0].quota, 80);
        assert_eq!(groups[0].pools.len(), 1);
        assert_eq!(groups[1].name, "testTWO");
        assert_eq!(groups[1].quota, 1);
        assert_eq!(groups[1].pools.len(), 1);
        assert_eq!(groups[2].name, "empty-group");
        assert_eq!(groups[2].quota, 5);
        assert!(groups[2].pools.is_empty());
    }

    #[test]
    fn test_parse_lux_pools_config_nested_response_with_password() {
        let config = json!({
            "groups": [
                {
                    "GROUPS": [
                        { "GROUP": 0, "Name": "default", "Quota": 80.0 },
                        { "GROUP": 1, "Name": "testTWO", "Quota": 20.0 }
                    ]
                }
            ],
            "pools": [
                {
                    "POOLS": [
                        {
                            "POOL": 0,
                            "GROUP": 0,
                            "Quota": 80.0,
                            "URL": "stratum+tcp://mock-alpha.invalid:31000",
                            "User": "synthetic-user-0",
                            "Password": "secret0"
                        },
                        {
                            "POOL": 1,
                            "GROUP": 1,
                            "Quota": 20.0,
                            "URL": "stratum+tcp://mock-beta.invalid:31001",
                            "User": "synthetic-user-1",
                            "Pass": "secret1"
                        }
                    ]
                }
            ],
            "poolopts": []
        });

        let groups = LuxMinerV1::parse_pool_config(&config);

        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].pools[0].password, "secret0");
        assert_eq!(groups[1].pools[0].password, "secret1");
    }

    #[tokio::test]
    async fn test_set_lux_pools_config_allows_empty_groups() -> anyhow::Result<()> {
        let requests = Arc::new(Mutex::new(Vec::<(String, Option<String>)>::new()));
        let server_requests = Arc::clone(&requests);
        let listener = TcpListener::bind("127.0.0.1:4028").await?;

        let server = tokio::spawn(async move {
            for request_idx in 0..4 {
                let (socket, _) =
                    tokio::time::timeout(std::time::Duration::from_secs(2), listener.accept())
                        .await
                        .map_err(|_| {
                            anyhow::anyhow!("timed out waiting for request {}", request_idx + 1)
                        })??;
                let (reader, mut writer) = socket.into_split();
                let mut reader = BufReader::new(reader);
                let mut line = String::new();
                reader.read_line(&mut line).await?;

                let request: Value = serde_json::from_str(line.trim_end())?;
                let command = request
                    .get("command")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                let parameter = request
                    .get("parameter")
                    .and_then(Value::as_str)
                    .map(str::to_string);

                server_requests
                    .lock()
                    .unwrap()
                    .push((command.clone(), parameter));

                let response = match command.as_str() {
                    "groups" => json!({
                        "GROUPS": [
                            { "GROUP": 0, "Name": "default", "Quota": 1.0 },
                            { "GROUP": 1, "Name": "backup", "Quota": 1.0 }
                        ],
                        "STATUS": [{ "STATUS": "S", "Msg": "ok" }]
                    }),
                    "pools" => json!({
                        "POOLS": [],
                        "STATUS": [{ "STATUS": "S", "Msg": "ok" }]
                    }),
                    "removegroup" => json!({
                        "STATUS": [{ "STATUS": "S", "Msg": "ok" }]
                    }),
                    other => anyhow::bail!("unexpected command: {other}"),
                };

                writer
                    .write_all(format!("{}\n", response).as_bytes())
                    .await?;
            }

            anyhow::Ok(())
        });

        let miner = LuxMinerV1::new(IpAddr::from([127, 0, 0, 1]), AntMinerModel::S19KPro);
        assert!(miner.set_pools_config(vec![]).await?);

        let server_result = tokio::time::timeout(std::time::Duration::from_secs(5), server)
            .await
            .map_err(|_| anyhow::anyhow!("mock rpc server did not finish in time"))?;
        server_result??;

        let requests = requests.lock().unwrap();
        assert_eq!(requests.len(), 4);

        let mut initial_requests = requests[..2].to_vec();
        initial_requests.sort();
        assert_eq!(
            initial_requests,
            vec![("groups".to_string(), None), ("pools".to_string(), None),]
        );
        assert_eq!(
            requests[2],
            ("removegroup".to_string(), Some("1".to_string()))
        );
        assert_eq!(
            requests[3],
            ("removegroup".to_string(), Some("0".to_string()))
        );

        Ok(())
    }

    #[tokio::test]
    async fn checks_luxminer_package_through_supplied_client() -> anyhow::Result<()> {
        let miner = LuxMinerV1::new(IpAddr::from([127, 0, 0, 1]), AntMinerModel::S19KPro);
        let api = MockAPIClient::new(HashMap::from([(
            MinerCommand::RPC {
                command: "updatecheck",
                parameters: None,
            },
            json!({"UPDATES": [
                {"Package": "luxupdate", "Installed": "20240926.41622.35", "Available": ""},
                {"Package": "luxminer", "Installed": "20240926.41622.35", "Available": "20240927.41622.35"}
            ]}),
        )]));
        let stats = miner.check_firmware_update_with_client(&api).await?;
        assert!(stats.update_available());
        assert_eq!(
            stats.latest_version,
            Some(semver::Version::new(20240927, 41622, 35))
        );
        Ok(())
    }

    #[tokio::test]
    async fn restore_stock_os_sends_authenticated_uninstall_command() -> anyhow::Result<()> {
        let MockRestoreServer {
            port,
            requests,
            task,
        } = mock_restore_server("S", "Uninstalling LuxOS").await?;
        let mut miner = LuxMinerV1::new(IpAddr::from([127, 0, 0, 1]), AntMinerModel::S19KPro);
        miner.rpc = LUXMinerRPCAPI::new_with_port(miner.ip, port);

        assert!(!miner.supports_factory_reset());
        assert!(miner.supports_restore_stock_os());
        assert_eq!(
            miner.restore_stock_os().await?,
            RestoreStockOsResult::accepted(None)
        );

        task.await??;
        assert_eq!(
            *requests.lock().unwrap(),
            vec![
                json!({ "command": "session" }),
                json!({
                    "command": "uninstallluxos",
                    "parameter": "test-session-id"
                })
            ]
        );

        Ok(())
    }

    #[tokio::test]
    async fn presets_display_available_profile_estimates() -> anyhow::Result<()> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let port = listener.local_addr()?.port();
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await?;
            let mut request = String::new();
            BufReader::new(&mut stream).read_line(&mut request).await?;
            assert_eq!(
                serde_json::from_str::<Value>(&request)?,
                json!({"command": "profiles"})
            );
            let response = json!({
                "STATUS": [{"STATUS": "S"}],
                "PROFILES": [
                    {"Profile Name": "default", "Watts": 1188, "Hashrate": 59.8, "IsTuned": true},
                    {"Profile Name": "custom", "Watts": "N/A", "Hashrate": 0}
                ]
            });
            stream.write_all(format!("{response}\n").as_bytes()).await?;
            Ok::<_, anyhow::Error>(())
        });
        let mut miner = LuxMinerV1::new(IpAddr::from([127, 0, 0, 1]), AntMinerModel::Z15Pro);
        miner.rpc = LUXMinerRPCAPI::new_with_port(miner.ip, port);
        let presets = miner.get_presets().await;
        server.await??;

        assert_eq!(presets[0].name, "default");
        assert_eq!(presets[0].pretty.as_deref(), Some("1188 W ~ 59.8 KSol/s"));
        assert_eq!(presets[0].status.as_deref(), Some("tuned"));
        assert_eq!(presets[1].pretty.as_deref(), Some("custom"));
        Ok(())
    }

    #[tokio::test]
    async fn reads_optional_psu_and_session_share() -> anyhow::Result<()> {
        let miner = LuxMinerV1::new(IpAddr::from([127, 0, 0, 1]), AntMinerModel::S19KPro);
        let rpc = |command| MinerCommand::RPC {
            command,
            parameters: None,
        };
        let api = MockAPIClient::new(HashMap::from([
            (
                rpc("config"),
                json!({"CONFIG": [{"PSULabel": "Example PSU"}]}),
            ),
            (
                rpc("psuget"),
                json!({
                    "PSUINFORMATION": [{"Model": "N/A", "SerialNumber": "N/A"}],
                    "PSUMONITORING": [{
                        "InputVoltage": "240.5", "OutputVoltage": 13.5,
                        "InputPower": "1200", "OutputPower": 1080, "FanRPM": "N/A",
                        "Temperature0": "N/A", "Temperature1": "29.5", "Temperature2": 41
                    }],
                    "PSUFAN": [{"SpeedRPM": "6400"}]
                }),
            ),
            (
                rpc("summary"),
                json!({"SUMMARY": [{"Best Share": 200000, "Best Session Share": 32768}]}),
            ),
        ]));
        let data = DataCollector::new_with_client(&miner, &api)
            .collect(&[
                DataField::Psus,
                DataField::PsuFans,
                DataField::BestShare,
                DataField::SessionBestShare,
            ])
            .await;
        let data = miner.parse_data(data);
        let psus = data.psus.context("missing PSU")?;
        assert_eq!(psus[0].model.as_deref(), Some("Example PSU"));
        assert_eq!(psus[0].serial_number, None);
        assert_eq!(psus[0].input_voltage, Some(Voltage::from_volts(240.5)));
        assert_eq!(psus[0].efficiency, Some(0.9));
        assert_eq!(psus[0].temperature, Some(Temperature::from_celsius(41.0)));
        assert_eq!(
            data.psu_fans[0].rpm,
            Some(AngularVelocity::from_rpm(6400.0))
        );
        assert_eq!(data.best_share, Some(200000.0));
        assert_eq!(data.session_best_share, Some(32768.0));
        Ok(())
    }

    #[test]
    fn reads_equihash_units_and_separate_coolant_temperatures() -> anyhow::Result<()> {
        let miner = LuxMinerV1::new(IpAddr::from([127, 0, 0, 1]), AntMinerModel::Z15Pro);
        let temps = json!({
            "METADATA": [{"In": {"Label": "Water Inlet"}, "Out": {"Label": "Water Outlet"}}],
            "TEMPS": [{"In": 21, "Out": 31}, {"In": 23, "Out": 33}, {"In": 0}]
        });
        let data = miner.parse_data(HashMap::from([
            (DataField::Hashrate, json!(800.0)),
            (
                DataField::ExpectedHashrate,
                json!([{"Nominal MHS": 830000}]),
            ),
            (DataField::FluidTemperature, temps.clone()),
            (DataField::OutletFluidTemperature, temps),
        ]));
        let hashrate = data.hashrate.context("missing hashrate")?;
        assert_eq!(hashrate.algo, HashAlgorithm::Equihash);
        assert_eq!(hashrate.unit, HashRateUnit::KiloSol);
        assert_eq!(hashrate.value, 800.0);
        assert_eq!(
            data.expected_hashrate
                .context("missing nominal hashrate")?
                .value,
            830.0
        );
        assert_eq!(
            data.fluid_temperature,
            Some(Temperature::from_celsius(22.0))
        );
        assert_eq!(
            data.outlet_fluid_temperature,
            Some(Temperature::from_celsius(32.0))
        );
        Ok(())
    }

    #[test]
    fn distinguishes_power_target_from_scaled_target() {
        let miner = LuxMinerV1::new(IpAddr::from([127, 0, 0, 1]), AntMinerModel::S19KPro);
        let data = HashMap::from([(
            DataField::TuningTarget,
            json!({
                "IsPowerTargetEnabled": true, "Profile": "default",
                "IdealPowerTarget": 3300, "ActualPowerTarget": 2800
            }),
        )]);
        assert_eq!(
            miner.parse_tuning_target(&data),
            Some(TuningTarget::from_watts(3300.0))
        );
        assert_eq!(
            miner.parse_scaled_tuning_target(&data),
            Some(TuningTarget::from_watts(2800.0))
        );
    }

    #[tokio::test]
    async fn is_mining_follows_curtail_mode() -> anyhow::Result<()> {
        let miner = LuxMinerV1::new(IpAddr::from([127, 0, 0, 1]), AntMinerModel::S19KPro);
        let config_command = MinerCommand::RPC {
            command: "config",
            parameters: None,
        };

        for (mode, expected) in [
            (Some("None"), true),
            (Some("Sleep"), false),
            (Some("WakeUp"), true),
            (None, true),
        ] {
            let mut response: Value = serde_json::from_str(CONFIG)?;
            let config = response["CONFIG"][0].as_object_mut().unwrap();
            if let Some(mode) = mode {
                config.insert("CurtailMode".to_string(), json!(mode));
            } else {
                config.remove("CurtailMode");
            }

            let api = MockAPIClient::new(HashMap::from([(config_command.clone(), response)]));
            let mut collector = DataCollector::new_with_client(&miner, &api);
            let data = collector.collect(&[DataField::IsMining]).await;
            assert_eq!(miner.parse_is_mining(&data), expected, "{mode:?}");
            assert_eq!(miner.parse_data(data).is_mining, expected, "{mode:?}");
        }

        Ok(())
    }

    #[tokio::test]
    async fn operating_state_uses_active_tuning_event() {
        let miner = LuxMinerV1::new(IpAddr::from([127, 0, 0, 1]), AntMinerModel::S19KPro);
        let rpc = |command| MinerCommand::RPC {
            command,
            parameters: None,
        };
        for (mode, status, event, expected) in [
            ("None", "Normal", "MINER_TUNING", OperatingState::Tuning {}),
            ("None", "Normal", "MINER_TUNED", OperatingState::Mining {}),
            ("Sleep", "Normal", "MINER_TUNING", OperatingState::Paused {}),
            (
                "WakeUp",
                "Normal",
                "MINER_TUNING",
                OperatingState::Starting {},
            ),
            (
                "None",
                "Initializing",
                "MINER_TUNING",
                OperatingState::Initializing {},
            ),
        ] {
            let api = MockAPIClient::new(HashMap::from([
                (
                    rpc("config"),
                    json!({"CONFIG": [{
                        "CurtailMode": mode, "SystemStatus": status, "IsTuning": true
                    }]}),
                ),
                (
                    rpc("events"),
                    json!({"EVENTS": [{"Code": event, "Target": "MINER"}]}),
                ),
                (rpc("stats"), json!({"STATS": [{}, {"GHS 5s": 58000.0}]})),
            ]));
            let data = DataCollector::new_with_client(&miner, &api)
                .collect(&[DataField::OperatingState])
                .await;
            assert_eq!(
                miner.parse_data(data).operating_state,
                Some(expected),
                "{mode}/{status}/{event}"
            );
        }
    }

    #[tokio::test]
    async fn operating_state_uses_luxos_status_and_hashrate() -> anyhow::Result<()> {
        let miner = LuxMinerV1::new(IpAddr::from([127, 0, 0, 1]), AntMinerModel::S19KPro);
        let config_command = MinerCommand::RPC {
            command: "config",
            parameters: None,
        };
        let stats_command = MinerCommand::RPC {
            command: "stats",
            parameters: None,
        };

        for (mode, status, hashrate, expected) in [
            (
                "Sleep",
                "Normal",
                Some(30.0),
                Some(OperatingState::Paused {}),
            ),
            (
                "WakeUp",
                "Normal",
                Some(0.0),
                Some(OperatingState::Starting {}),
            ),
            (
                "None",
                "Initializing",
                Some(0.0),
                Some(OperatingState::Initializing {}),
            ),
            (
                "None",
                "Normal",
                Some(30.0),
                Some(OperatingState::Mining {}),
            ),
            (
                "None",
                "Normal",
                Some(0.0),
                Some(OperatingState::Unknown {
                    raw: "Normal".into(),
                }),
            ),
            (
                "None",
                "Normal",
                None,
                Some(OperatingState::Unknown {
                    raw: "Normal".into(),
                }),
            ),
            (
                "FutureMode",
                "Normal",
                Some(30.0),
                Some(OperatingState::Unknown {
                    raw: "FutureMode".into(),
                }),
            ),
            ("", "", Some(30.0), None),
        ] {
            let api = MockAPIClient::new(HashMap::from([
                (
                    config_command.clone(),
                    json!({ "CONFIG": [{ "CurtailMode": mode, "SystemStatus": status }] }),
                ),
                (
                    stats_command.clone(),
                    json!({ "STATS": [{}, { "GHS 5s": hashrate }] }),
                ),
            ]));
            let mut collector = DataCollector::new_with_client(&miner, &api);
            let data = collector.collect(&[DataField::OperatingState]).await;
            assert_eq!(
                miner.parse_data(data).operating_state,
                expected,
                "{mode}/{status}"
            );
        }

        Ok(())
    }

    #[tokio::test]
    async fn restore_stock_os_returns_rpc_rejection() -> anyhow::Result<()> {
        let MockRestoreServer {
            port,
            requests,
            task,
        } = mock_restore_server("E", "Uninstall denied").await?;
        let mut miner = LuxMinerV1::new(IpAddr::from([127, 0, 0, 1]), AntMinerModel::S19KPro);
        miner.rpc = LUXMinerRPCAPI::new_with_port(miner.ip, port);

        let error = miner.restore_stock_os().await.unwrap_err();

        task.await??;
        assert!(error.to_string().contains("Uninstall denied"));
        assert_eq!(
            *requests.lock().unwrap(),
            vec![
                json!({ "command": "session" }),
                json!({
                    "command": "uninstallluxos",
                    "parameter": "test-session-id"
                })
            ]
        );

        Ok(())
    }

    fn miner_with_mock_rpc(port: u16) -> LuxMinerV1 {
        let mut miner = LuxMinerV1::new(IpAddr::from([127, 0, 0, 1]), AntMinerModel::S19KPro);
        miner.rpc = LUXMinerRPCAPI::new_with_port(miner.ip, port);
        miner
    }

    #[tokio::test]
    async fn pause_and_resume_report_why_the_miner_refused() -> anyhow::Result<()> {
        let MockRestoreServer { port, task, .. } =
            mock_privileged_server("curtail", "E", "Miner is already in sleep mode").await?;
        let error = miner_with_mock_rpc(port).pause(None).await.unwrap_err();
        task.await??;
        assert!(
            error.to_string().contains("Miner is already in sleep mode"),
            "{error}"
        );

        let MockRestoreServer {
            port,
            requests,
            task,
        } = mock_privileged_server("curtail", "E", "Miner is already active").await?;
        let error = miner_with_mock_rpc(port).resume(None).await.unwrap_err();
        task.await??;
        assert!(
            error.to_string().contains("Miner is already active"),
            "{error}"
        );
        assert_eq!(
            requests.lock().unwrap()[1],
            json!({ "command": "curtail", "parameter": "test-session-id,wakeup" })
        );

        Ok(())
    }

    #[tokio::test]
    async fn set_fault_light_reports_why_the_miner_refused() -> anyhow::Result<()> {
        let MockRestoreServer {
            port,
            requests,
            task,
        } = mock_privileged_server("ledset", "E", "Invalid LED state").await?;

        let error = miner_with_mock_rpc(port)
            .set_fault_light(true)
            .await
            .unwrap_err();

        task.await??;
        assert!(error.to_string().contains("Invalid LED state"), "{error}");
        assert_eq!(
            requests.lock().unwrap()[1],
            json!({ "command": "ledset", "parameter": "test-session-id,red,blink" })
        );

        Ok(())
    }

    #[tokio::test]
    async fn accepted_pause_still_returns_true() -> anyhow::Result<()> {
        let MockRestoreServer { port, task, .. } =
            mock_privileged_server("curtail", "S", "Curtail sleep").await?;

        assert!(miner_with_mock_rpc(port).pause(None).await?);
        task.await??;

        Ok(())
    }
}
