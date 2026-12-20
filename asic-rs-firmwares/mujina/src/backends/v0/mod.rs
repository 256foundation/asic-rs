//! Mujina API v0.
//!
//! Every reading comes from `GET /api/v0/miner`, which returns the whole
//! state of the miner in one response.

use std::{collections::HashMap, net::IpAddr, time::Duration};

use asic_rs_core::{
    config::collector::{ConfigCollector, ConfigField, ConfigLocation},
    data::{
        board::{BoardData, MinerControlBoard},
        collector::{
            DataCollector, DataExtensions, DataExtractor, DataField, DataLocation, get_by_pointer,
        },
        command::MinerCommand,
        device::{DeviceInfo, HashAlgorithm},
        fan::FanData,
        hashrate::{HashRate, HashRateUnit},
        message::MinerMessage,
        operating_state::OperatingState,
        pool::{PoolData, PoolGroupData, PoolURL},
    },
    traits::{miner::*, model::MinerModel},
};
use async_trait::async_trait;
use measurements::{AngularVelocity, Power, Temperature, Voltage};
use serde_json::Value;

pub use web::MujinaWebAPI;

use crate::firmware::{MUJINA_API_PORT, MujinaFirmware};

mod web;

#[derive(Debug)]
pub struct MujinaV0 {
    ip: IpAddr,
    web: MujinaWebAPI,
    device_info: DeviceInfo,
}

impl MujinaV0 {
    pub fn new(ip: IpAddr, model: impl MinerModel) -> Self {
        MujinaV0 {
            ip,
            web: MujinaWebAPI::new(ip, MUJINA_API_PORT),
            device_info: DeviceInfo::new(model, MujinaFirmware::default(), HashAlgorithm::SHA256),
        }
    }
}

#[async_trait]
impl APIClient for MujinaV0 {
    async fn get_api_result(&self, command: &MinerCommand<&'_ str>) -> anyhow::Result<Value> {
        match command {
            MinerCommand::WebAPI { .. } => self.web.get_api_result(command).await,
            _ => Err(anyhow::anyhow!(
                "Unsupported command type for {} API",
                MujinaFirmware::default()
            )),
        }
    }
}

impl GetConfigsLocations for MujinaV0 {
    fn get_configs_locations(&self, _data_field: ConfigField) -> Vec<ConfigLocation> {
        vec![]
    }
}

impl CollectConfigs for MujinaV0 {
    fn get_config_collector(&self) -> ConfigCollector<'_> {
        ConfigCollector::new(self)
    }
}

impl GetDataLocations for MujinaV0 {
    fn get_locations(&self, data_field: DataField) -> Vec<DataLocation> {
        const WEB_MINER: MinerCommand = MinerCommand::WebAPI {
            command: "miner",
            parameters: None,
        };

        let pointer = match data_field {
            DataField::Hashrate => "/hashrate",
            DataField::Uptime => "/uptime_secs",
            DataField::OperatingState | DataField::IsMining => "/paused",
            DataField::Pools => "/sources",
            // A board without hash threads of its own takes the miner's
            // total hashrate, so the hashboards need the whole response.
            DataField::Hashboards => "",
            DataField::Fans | DataField::Wattage => "/boards",
            _ => return vec![],
        };
        vec![(
            WEB_MINER,
            DataExtractor {
                func: get_by_pointer,
                key: Some(pointer),
                tag: None,
            },
        )]
    }
}

impl GetIP for MujinaV0 {
    fn get_ip(&self) -> IpAddr {
        self.ip
    }
}

impl GetDeviceInfo for MujinaV0 {
    fn get_device_info(&self) -> DeviceInfo {
        self.device_info.clone()
    }
}

impl CollectData for MujinaV0 {
    fn get_collector(&self) -> DataCollector<'_> {
        DataCollector::new(self)
    }
}

impl GetMAC for MujinaV0 {}

impl GetSerialNumber for MujinaV0 {}

impl GetHostname for MujinaV0 {}

impl GetApiVersion for MujinaV0 {
    fn parse_api_version(&self, _data: &HashMap<DataField, Value>) -> Option<String> {
        Some("v0".to_string())
    }
}

impl GetFirmwareVersion for MujinaV0 {}

impl GetControlBoardVersion for MujinaV0 {
    fn parse_control_board_version(
        &self,
        _data: &HashMap<DataField, Value>,
    ) -> Option<MinerControlBoard> {
        None
    }
}

impl GetHashboards for MujinaV0 {
    fn parse_hashboards(&self, data: &HashMap<DataField, Value>) -> Vec<BoardData> {
        let Some(miner) = data.get(&DataField::Hashboards) else {
            return vec![];
        };
        let Some(boards) = miner.get("boards").and_then(Value::as_array) else {
            return vec![];
        };
        let hardware = &self.device_info.hardware;

        let mut hashboards: Vec<BoardData> = Vec::new();
        for board in boards {
            // A board that reports hash threads, such as the chains of a
            // multi-board machine, gets one hashboard per thread. A sensor
            // named "<chain>-chip" or "<chain>-board", or a power rail named
            // "<chain>", belongs to the thread whose name ends in that chain
            // ("chain6-chip" goes with "S9 chain 6").
            if let Some(threads) = board
                .get("threads")
                .and_then(Value::as_array)
                .filter(|threads| !threads.is_empty())
            {
                let compact = |name: &str| -> String {
                    name.chars()
                        .filter(char::is_ascii_alphanumeric)
                        .map(|c| c.to_ascii_lowercase())
                        .collect()
                };
                for thread in threads {
                    let position = hashboards.len() as u8;
                    let mut hashboard =
                        BoardData::new(position, hardware.chips_for_board(position.into()));
                    hashboard.hashrate =
                        thread.get("hashrate").and_then(Value::as_f64).map(|value| {
                            HashRate {
                                value,
                                unit: HashRateUnit::Hash,
                                algo: HashAlgorithm::SHA256,
                            }
                            .as_default_unit()
                        });
                    hashboard.active = thread.get("is_active").and_then(Value::as_bool);

                    let thread_key =
                        compact(thread.get("name").and_then(Value::as_str).unwrap_or(""));
                    let owns = |name: &str| {
                        let key = compact(name);
                        !key.is_empty() && thread_key.ends_with(&key)
                    };
                    for sensor in board
                        .get("temperatures")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                    {
                        let Some(name) = sensor.get("name").and_then(Value::as_str) else {
                            continue;
                        };
                        let Some((chain, kind)) = name.rsplit_once('-') else {
                            continue;
                        };
                        if !owns(chain) {
                            continue;
                        }
                        let celsius = sensor
                            .get("temperature_c")
                            .and_then(Value::as_f64)
                            .map(Temperature::from_celsius);
                        match kind {
                            "chip" => hashboard.outlet_chip_temperature = celsius,
                            "board" => hashboard.board_temperature = celsius,
                            _ => {}
                        }
                    }
                    for rail in board
                        .get("powers")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                    {
                        if rail.get("name").and_then(Value::as_str).is_some_and(owns) {
                            hashboard.voltage = rail
                                .get("voltage_v")
                                .and_then(Value::as_f64)
                                .map(Voltage::from_volts);
                        }
                    }
                    hashboards.push(hashboard);
                }
                continue;
            }

            // Otherwise the board itself is one hashboard. A Bitaxe reports
            // "asic" and "vr" temperatures and a "core" power rail.
            let position = hashboards.len() as u8;
            let mut hashboard = BoardData::new(position, hardware.chips_for_board(position.into()));
            hashboard.serial_number = board
                .get("serial")
                .and_then(Value::as_str)
                .map(String::from);
            if boards.len() == 1 {
                hashboard.hashrate = miner.get("hashrate").and_then(Value::as_f64).map(|value| {
                    HashRate {
                        value,
                        unit: HashRateUnit::Hash,
                        algo: HashAlgorithm::SHA256,
                    }
                    .as_default_unit()
                });
            }

            let mut chip_temp: Option<f64> = None;
            let mut board_temp: Option<f64> = None;
            for sensor in board
                .get("temperatures")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let Some(name) = sensor.get("name").and_then(Value::as_str) else {
                    continue;
                };
                let Some(celsius) = sensor.get("temperature_c").and_then(Value::as_f64) else {
                    continue;
                };
                if name == "asic" || name.starts_with("chip") {
                    chip_temp = Some(chip_temp.map_or(celsius, |t| t.max(celsius)));
                } else if name == "vr" || name.starts_with("pcb") {
                    board_temp = Some(board_temp.map_or(celsius, |t| t.max(celsius)));
                }
            }
            hashboard.inlet_chip_temperature = chip_temp.map(Temperature::from_celsius);
            hashboard.outlet_chip_temperature = chip_temp.map(Temperature::from_celsius);
            hashboard.board_temperature = board_temp.map(Temperature::from_celsius);

            for rail in board
                .get("powers")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                if rail.get("name").and_then(Value::as_str) == Some("core") {
                    hashboard.voltage = rail
                        .get("voltage_v")
                        .and_then(Value::as_f64)
                        .map(Voltage::from_volts);
                }
            }
            hashboards.push(hashboard);
        }

        // Keep the model's board count, as other backends do, so a board
        // that did not come up still shows as missing.
        let expected = usize::from(hardware.board_count().unwrap_or(0));
        while hashboards.len() < expected {
            let position = hashboards.len() as u8;
            hashboards.push(BoardData::new(
                position,
                hardware.chips_for_board(position.into()),
            ));
        }

        hashboards
    }
}

impl GetHashrate for MujinaV0 {
    fn parse_hashrate(&self, data: &HashMap<DataField, Value>) -> Option<HashRate> {
        data.extract_map::<f64, _>(DataField::Hashrate, |value| {
            HashRate {
                value,
                unit: HashRateUnit::Hash,
                algo: HashAlgorithm::SHA256,
            }
            .as_default_unit()
        })
    }
}

impl GetExpectedHashrate for MujinaV0 {}

impl GetFans for MujinaV0 {
    fn parse_fans(&self, data: &HashMap<DataField, Value>) -> Vec<FanData> {
        let Some(boards) = data.get(&DataField::Fans).and_then(Value::as_array) else {
            return vec![];
        };

        let mut fans: Vec<FanData> = Vec::new();
        let mut position: i16 = 0;
        for board in boards {
            for fan in board
                .get("fans")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                if let Some(rpm) = fan.get("rpm").and_then(Value::as_f64)
                    && rpm > 0.0
                {
                    fans.push(FanData {
                        position,
                        rpm: Some(AngularVelocity::from_rpm(rpm)),
                    });
                }
                position += 1;
            }
        }

        fans
    }
}

impl GetPsuFans for MujinaV0 {}
impl GetPsus for MujinaV0 {}
impl GetFluidTemperature for MujinaV0 {}

impl GetWattage for MujinaV0 {
    fn parse_wattage(&self, data: &HashMap<DataField, Value>) -> Option<Power> {
        let boards = data.get(&DataField::Wattage)?.as_array()?;

        // Use a board's input rail when it is measured. Otherwise add up
        // the rails it does measure; on a Bitaxe that is the core rail,
        // which reads below the power drawn at the wall.
        let mut total: Option<f64> = None;
        for board in boards {
            let Some(rails) = board.get("powers").and_then(Value::as_array) else {
                continue;
            };
            let mut input: Option<f64> = None;
            let mut measured: Option<f64> = None;
            for rail in rails {
                let Some(watts) = rail.get("power_w").and_then(Value::as_f64) else {
                    continue;
                };
                if rail.get("name").and_then(Value::as_str) == Some("input") {
                    input = Some(watts);
                }
                measured = Some(measured.unwrap_or(0.0) + watts);
            }
            if let Some(watts) = input.or(measured) {
                total = Some(total.unwrap_or(0.0) + watts);
            }
        }

        total.map(Power::from_watts)
    }
}

impl GetTuningTarget for MujinaV0 {}
impl GetScaledTuningTarget for MujinaV0 {}
impl GetTuningCapabilities for MujinaV0 {}
impl GetLightFlashing for MujinaV0 {}

impl GetMessages for MujinaV0 {
    fn parse_messages(&self, _data: &HashMap<DataField, Value>) -> Vec<MinerMessage> {
        vec![]
    }
}

impl GetUptime for MujinaV0 {
    fn parse_uptime(&self, data: &HashMap<DataField, Value>) -> Option<Duration> {
        data.extract_map::<u64, _>(DataField::Uptime, Duration::from_secs)
    }
}

impl GetBestShare for MujinaV0 {}
impl GetSessionBestShare for MujinaV0 {}

impl GetOperatingState for MujinaV0 {
    fn parse_operating_state(&self, data: &HashMap<DataField, Value>) -> Option<OperatingState> {
        let paused = data.get(&DataField::OperatingState)?.as_bool()?;
        if paused {
            Some(OperatingState::Paused {})
        } else {
            Some(OperatingState::Mining {})
        }
    }
}

impl GetDevFeeConnected for MujinaV0 {
    // [unsupported(get_devfee_connected)]: Mujina has no developer fee.
}

impl GetIsMining for MujinaV0 {
    fn parse_is_mining(&self, data: &HashMap<DataField, Value>) -> bool {
        data.get(&DataField::IsMining)
            .and_then(Value::as_bool)
            .is_some_and(|paused| !paused)
    }
}

impl GetPools for MujinaV0 {
    fn parse_pools(&self, data: &HashMap<DataField, Value>) -> Vec<PoolGroupData> {
        let Some(sources) = data.get(&DataField::Pools).and_then(Value::as_array) else {
            return vec![];
        };

        let mut pools: Vec<PoolData> = Vec::new();
        for source in sources {
            // Mujina's built-in test source has no URL and is not a pool.
            let Some(url) = source.get("url").and_then(Value::as_str) else {
                continue;
            };
            pools.push(PoolData {
                position: Some(pools.len() as u16),
                url: Some(PoolURL::from(url.to_string())),
                accepted_shares: None,
                rejected_shares: None,
                last_share_time: None,
                active: None,
                alive: None,
                user: None,
            });
        }

        if pools.is_empty() {
            return vec![];
        }
        vec![PoolGroupData {
            name: String::new(),
            quota: 1,
            pools,
        }]
    }
}

#[async_trait]
impl SetFaultLight for MujinaV0 {
    fn supports_set_fault_light(&self) -> bool {
        false
    }
}

#[async_trait]
impl SetPowerLimit for MujinaV0 {
    fn supports_set_power_limit(&self) -> bool {
        false
    }
}

#[async_trait]
impl SupportsPoolsConfig for MujinaV0 {
    fn supports_pools_config(&self) -> bool {
        false
    }
}

#[async_trait]
impl Restart for MujinaV0 {
    fn supports_restart(&self) -> bool {
        false
    }
}

#[async_trait]
impl Pause for MujinaV0 {
    // PATCH /api/v0/miner accepts `paused` and reports it back, but Mujina
    // does not stop hashing on it yet.
    fn supports_pause(&self) -> bool {
        false
    }
}

#[async_trait]
impl Resume for MujinaV0 {
    fn supports_resume(&self) -> bool {
        false
    }
}

impl ChangePassword for MujinaV0 {
    // [unsupported(change_password)]: The API has no authentication.
    fn supports_change_password(&self) -> bool {
        false
    }
}

impl ReadLogs for MujinaV0 {
    fn supports_read_logs(&self) -> bool {
        false
    }
}

impl FactoryReset for MujinaV0 {
    fn supports_factory_reset(&self) -> bool {
        false
    }
}

impl RestartMining for MujinaV0 {}
impl RestoreStockOs for MujinaV0 {}

#[async_trait]
impl SupportsScalingConfig for MujinaV0 {
    fn supports_scaling_config(&self) -> bool {
        false
    }
}

#[async_trait]
impl UpgradeFirmware for MujinaV0 {}

impl HasAuth for MujinaV0 {}
impl SupportsTimezoneConfig for MujinaV0 {}
impl HasDefaultAuth for MujinaV0 {}

impl Validate for MujinaV0 {
    type Firmware = MujinaFirmware;

    fn validate(_version: Option<&semver::Version>) -> bool {
        true
    }
}

#[async_trait]
impl SupportsTuningConfig for MujinaV0 {
    fn supports_tuning_config(&self) -> bool {
        false
    }
}

#[async_trait]
impl SupportsFanConfig for MujinaV0 {
    fn supports_fan_config(&self) -> bool {
        false
    }
}

impl SupportsTemperatureConfig for MujinaV0 {}
impl GetTuningPercent for MujinaV0 {}
impl SetHashboardsEnabled for MujinaV0 {}
impl SetTuningPercent for MujinaV0 {}
impl SupportsPresets for MujinaV0 {}
