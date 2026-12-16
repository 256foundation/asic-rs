use std::{
    collections::HashMap,
    net::IpAddr,
    str::FromStr,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use anyhow;
use asic_rs_core::{
    config::{
        collector::{ConfigCollector, ConfigExtractor, ConfigField, ConfigLocation},
        pools::PoolGroupConfig,
        scaling::ScalingConfig,
        tuning::TuningConfig,
    },
    data::{
        board::{BoardData, ChipData},
        capabilities::{PresetTuningCapabilities, TuningCapabilities},
        collector::{
            DataCollector, DataExtensions, DataExtractor, DataField, DataLocation, get_by_pointer,
        },
        command::MinerCommand,
        device::{DeviceInfo, HashAlgorithm},
        fan::FanData,
        hashrate::{HashRate, HashRateUnit},
        miner::{MiningMode, TuningTarget},
        operating_state::OperatingState,
        pool::{PoolData, PoolGroupData, PoolURL},
    },
    traits::{miner::*, model::MinerModel},
};
use async_trait::async_trait;
use macaddr::MacAddr;
use measurements::{AngularVelocity, Power, Temperature, Voltage};
use rpc::AvalonMinerRPCAPI;
use serde_json::{Value, json};

use crate::firmware::AvalonStockFirmware;

mod rpc;

#[derive(Debug)]
pub struct AvalonQMiner {
    ip: IpAddr,
    rpc: AvalonMinerRPCAPI,
    device_info: DeviceInfo,
    auth: MinerAuth,
}

impl AvalonQMiner {
    pub fn new(ip: IpAddr, model: impl MinerModel) -> Self {
        Self {
            ip,
            rpc: AvalonMinerRPCAPI::new(ip),
            device_info: DeviceInfo::new(
                model,
                AvalonStockFirmware::default(),
                HashAlgorithm::SHA256,
            ),
            auth: Self::default_auth(),
        }
    }
}

#[async_trait]
impl APIClient for AvalonQMiner {
    async fn get_api_result(&self, command: &MinerCommand<&'_ str>) -> anyhow::Result<Value> {
        match command {
            MinerCommand::RPC { .. } => self.rpc.get_api_result(command).await,
            _ => Err(anyhow::anyhow!(
                "Unsupported command type for {} API",
                AvalonStockFirmware::default()
            )),
        }
    }
}

#[async_trait]
impl Pause for AvalonQMiner {
    async fn pause(&self, after: Option<Duration>) -> anyhow::Result<bool> {
        let offset = after.unwrap_or(Duration::from_secs(5));
        let shutdown_time = SystemTime::now() + offset;

        let timestamp = shutdown_time
            .duration_since(UNIX_EPOCH)
            .map_err(|_| anyhow::anyhow!("shutdown time is before UNIX epoch"))?
            .as_secs();

        let data = self
            .rpc
            .send_command(
                "ascset",
                false,
                Some(json!(["0", format!("softoff,1:{}", timestamp)])),
            )
            .await?;

        if let Some(status) = data.get("STATUS").and_then(|s| s.as_array())
            && !status.is_empty()
            && let Some(msg) = status[0].get("Msg").and_then(|m| m.as_str())
        {
            return Ok(msg == "ASC 0 set OK" || msg.contains("success softoff"));
        }

        Ok(false)
    }
    fn supports_pause(&self) -> bool {
        true
    }
}
#[async_trait]
impl Resume for AvalonQMiner {
    async fn resume(&self, after: Option<Duration>) -> anyhow::Result<bool> {
        let offset = after.unwrap_or(Duration::from_secs(5));
        let shutdown_time = SystemTime::now() + offset;

        let timestamp = shutdown_time
            .duration_since(UNIX_EPOCH)
            .map_err(|_| anyhow::anyhow!("shutdown time is before UNIX epoch"))?
            .as_secs();

        let result = self
            .rpc
            .send_command(
                "ascset",
                false,
                Some(json!(["0", format!("softon,1:{}", timestamp)])),
            )
            .await;

        match result {
            Ok(data) => {
                if let Some(status) = data.get("STATUS").and_then(|s| s.as_array())
                    && !status.is_empty()
                    && let Some(msg) = status[0].get("Msg").and_then(|m| m.as_str())
                {
                    return Ok(msg == "ASC 0 set OK" || msg.contains("success softon"));
                }
                Ok(false)
            }
            // softon closes the connection without responding — treat as success
            Err(e)
                if e.to_string().contains("No data received")
                    || e.to_string().contains("timed out") =>
            {
                Ok(true)
            }
            Err(e) => Err(e),
        }
    }
    fn supports_resume(&self) -> bool {
        true
    }
}

impl ChangePassword for AvalonQMiner {
    // [unsupported(supports_change_password)]: The Avalon Q command list has no web-password command.
    fn supports_change_password(&self) -> bool {
        false
    }
}

impl ReadLogs for AvalonQMiner {
    // [unsupported(supports_read_logs)]: The Avalon Q command list has no log-read command.
    fn supports_read_logs(&self) -> bool {
        false
    }
}

impl FactoryReset for AvalonQMiner {
    // [unsupported(supports_factory_reset)]: The Avalon Q command list has no factory-restore command.
    fn supports_factory_reset(&self) -> bool {
        false
    }
}

impl RestartMining for AvalonQMiner {
    // [unsupported(restart_mining)]: The Avalon Q command reference lists a device reboot without a cgminer-only restart.
}
impl RestoreStockOs for AvalonQMiner {}

impl SetFaultLight for AvalonQMiner {
    // [unsupported(supports_set_fault_light)]: The Avalon Q command list has no light command. Firmware 25052801_14a19a2 returns `Unknown option: led`. `ledset` is the Nano3s command, not Q's.
    fn supports_set_fault_light(&self) -> bool {
        false
    }
}

#[async_trait]
impl SetPowerLimit for AvalonQMiner {
    async fn set_power_limit(&self, limit: Power) -> anyhow::Result<bool> {
        let data = self
            .rpc
            .send_command(
                "ascset",
                false,
                Some(json!(["0", "worklevel,set", limit.to_string()])),
            )
            .await?;

        if let Some(status) = data.get("STATUS").and_then(|s| s.as_array())
            && !status.is_empty()
            && let Some(msg) = status[0].get("Msg").and_then(|m| m.as_str())
        {
            return Ok(msg == "ASC 0 set OK");
        }

        Err(anyhow::anyhow!("Failed to set power limit"))
    }
    fn supports_set_power_limit(&self) -> bool {
        true
    }
}

#[async_trait]
impl SupportsPoolsConfig for AvalonQMiner {
    // [unsupported(supports_stratum_v2)]: The Avalon Q reference documents Stratum V1, matching the cgminer pool transport.
    async fn get_pools_config(&self) -> anyhow::Result<Vec<PoolGroupConfig>> {
        Ok(self
            .get_pools()
            .await
            .iter()
            .map(|g| g.clone().into())
            .collect())
    }

    async fn set_pools_config(&self, config: Vec<PoolGroupConfig>) -> anyhow::Result<bool> {
        let mut pools = config
            .into_iter()
            .flat_map(|group| group.pools)
            .collect::<Vec<_>>();
        if pools.is_empty() {
            anyhow::bail!("No pools provided");
        }
        pools.truncate(3);
        for pool in &pools {
            let url = pool.url.to_string();
            if url.contains(',') || pool.username.contains(',') || pool.password.contains(',') {
                anyhow::bail!("Avalon Q pool fields cannot contain commas");
            }
        }
        // Web login comes from set_auth. The factory default is admin/admin.
        // Nano3 and Nano3s publish this same top-level `setpool` command; they send
        // it from the A backend because their telemetry path is not the Q parser.
        // A changed password has to be passed by the caller.
        if self.auth.token().is_some() || self.auth.username().is_empty() {
            anyhow::bail!("Avalon Q pool changes need a web username and password; call set_auth");
        }
        if self.auth.username().contains(',') || self.auth.password().contains(',') {
            anyhow::bail!("Avalon Q web login cannot contain commas");
        }

        for (idx, pool) in pools.iter().enumerate() {
            let url = pool.url.to_string();
            let data = self
                .rpc
                .send_command(
                    "setpool",
                    false,
                    Some(json!([format!(
                        "{},{},{idx},{url},{},{}",
                        self.auth.username(),
                        self.auth.password(),
                        pool.username,
                        pool.password
                    )])),
                )
                .await?;

            let ok = if let Some(status) = data.get("STATUS").and_then(|s| s.as_array())
                && !status.is_empty()
                && let Some(msg) = status[0].get("Msg").and_then(|m| m.as_str())
            {
                msg == "ASC 0 set OK" || msg.contains("success set to")
            } else {
                false
            };
            if !ok {
                return Ok(false);
            }
        }

        Ok(true)
    }

    fn supports_pools_config(&self) -> bool {
        true
    }
}

#[async_trait]
impl Restart for AvalonQMiner {
    async fn restart(&self) -> anyhow::Result<bool> {
        let result = self
            .rpc
            .send_command("ascset", false, Some(json!(["0", "reboot,0"])))
            .await;
        match result {
            Ok(data) => {
                if let Some(status) = data.get("STATUS").and_then(|s| s.as_array())
                    && let Some(msg) = status
                        .first()
                        .and_then(|s| s.get("Msg"))
                        .and_then(|m| m.as_str())
                    && msg == "ASC 0 set OK"
                {
                    return Ok(true);
                }
                Ok(false)
            }
            // Reboot often drops the RPC connection after the firmware accepts it.
            Err(e)
                if e.to_string().contains("No data received")
                    || e.to_string().contains("timed out") =>
            {
                Ok(true)
            }
            Err(e) => Err(e),
        }
    }

    fn supports_restart(&self) -> bool {
        true
    }
}

impl GetConfigsLocations for AvalonQMiner {
    fn get_configs_locations(&self, data_field: ConfigField) -> Vec<ConfigLocation> {
        const RPC_STATS: MinerCommand = MinerCommand::RPC {
            command: "stats",
            parameters: None,
        };
        const RPC_LITESTATS: MinerCommand = MinerCommand::RPC {
            command: "litestats",
            parameters: None,
        };

        match data_field {
            ConfigField::Tuning => vec![
                (
                    RPC_STATS,
                    ConfigExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS/WORKMODE"),
                        tag: None,
                    },
                ),
                (
                    RPC_LITESTATS,
                    ConfigExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS/WORKMODE"),
                        tag: None,
                    },
                ),
            ],
            _ => vec![],
        }
    }
}

impl CollectConfigs for AvalonQMiner {
    fn get_config_collector(&self) -> ConfigCollector<'_> {
        ConfigCollector::new(self)
    }
}

impl GetDataLocations for AvalonQMiner {
    fn get_locations(&self, data_field: DataField) -> Vec<DataLocation> {
        const RPC_VERSION: MinerCommand = MinerCommand::RPC {
            command: "version",
            parameters: None,
        };
        const RPC_STATS: MinerCommand = MinerCommand::RPC {
            command: "stats",
            parameters: None,
        };
        const RPC_LITESTATS: MinerCommand = MinerCommand::RPC {
            command: "litestats",
            parameters: None,
        };
        const RPC_DEVS: MinerCommand = MinerCommand::RPC {
            command: "devs",
            parameters: None,
        };
        const RPC_POOLS: MinerCommand = MinerCommand::RPC {
            command: "pools",
            parameters: None,
        };

        match data_field {
            DataField::Mac => vec![(
                RPC_VERSION,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/VERSION/0/MAC"),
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
                    key: Some("/VERSION/0/CGMiner"),
                    tag: None,
                },
            )],
            DataField::Hashrate => vec![(
                RPC_DEVS,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/DEVS/0/MHS 1m"),
                    tag: None,
                },
            )],
            DataField::ExpectedHashrate => vec![
                (
                    RPC_STATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS/GHSmm"),
                        tag: None,
                    },
                ),
                (
                    RPC_LITESTATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS/GHSmm"),
                        tag: None,
                    },
                ),
            ],
            DataField::Hashboards => vec![
                (
                    RPC_STATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS"),
                        tag: Some("summary"),
                    },
                ),
                (
                    RPC_LITESTATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS"),
                        tag: Some("lite_summary"),
                    },
                ),
            ],
            DataField::Chips => vec![(
                RPC_STATS,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/STATS/0/HBinfo"),
                    tag: None,
                },
            )],
            DataField::AverageTemperature => vec![
                (
                    RPC_STATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS/ITemp"),
                        tag: None,
                    },
                ),
                (
                    RPC_LITESTATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS/ITemp"),
                        tag: None,
                    },
                ),
            ],
            DataField::FluidTemperature => vec![
                (
                    RPC_STATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS/ITemp"),
                        tag: None,
                    },
                ),
                (
                    RPC_LITESTATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS/ITemp"),
                        tag: None,
                    },
                ),
            ],
            DataField::OutletFluidTemperature => vec![
                (
                    RPC_STATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS/HBOTemp"),
                        tag: None,
                    },
                ),
                (
                    RPC_LITESTATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS/HBOTemp"),
                        tag: None,
                    },
                ),
            ],
            DataField::TuningTarget => vec![
                (
                    RPC_STATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS/WORKMODE"),
                        tag: None,
                    },
                ),
                (
                    RPC_LITESTATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS/WORKMODE"),
                        tag: None,
                    },
                ),
            ],
            DataField::Wattage => vec![
                (
                    RPC_STATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS/WALLPOWER"),
                        tag: None,
                    },
                ),
                (
                    RPC_STATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS/PS"),
                        tag: Some("ps"),
                    },
                ),
                (
                    RPC_LITESTATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS/WALLPOWER"),
                        tag: None,
                    },
                ),
                (
                    RPC_LITESTATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS/PS"),
                        tag: Some("ps"),
                    },
                ),
            ],
            DataField::Fans => vec![
                (
                    RPC_STATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS"),
                        tag: None,
                    },
                ),
                (
                    RPC_LITESTATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS"),
                        tag: None,
                    },
                ),
            ],
            DataField::LightFlashing => vec![
                (
                    RPC_STATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS/Led"),
                        tag: None,
                    },
                ),
                (
                    RPC_LITESTATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS/Led"),
                        tag: None,
                    },
                ),
            ],
            DataField::Uptime => vec![(
                RPC_STATS,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/STATS/0/Elapsed"),
                    tag: None,
                },
            )],
            DataField::IsMining => vec![
                (
                    RPC_STATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS/SYSTEMSTATU"),
                        tag: None,
                    },
                ),
                (
                    RPC_LITESTATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS/SYSTEMSTATU"),
                        tag: None,
                    },
                ),
            ],
            DataField::OperatingState => vec![
                (
                    RPC_STATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS/SYSTEMSTATU"),
                        tag: None,
                    },
                ),
                (
                    RPC_LITESTATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS/SYSTEMSTATU"),
                        tag: None,
                    },
                ),
            ],
            DataField::Pools => vec![
                (
                    RPC_POOLS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/POOLS"),
                        tag: Some("pools"),
                    },
                ),
                (
                    RPC_STATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/Elapsed"),
                        tag: Some("elapsed"),
                    },
                ),
            ],
            _ => vec![],
        }
    }
}

impl GetIP for AvalonQMiner {
    fn get_ip(&self) -> IpAddr {
        self.ip
    }
}

impl GetDeviceInfo for AvalonQMiner {
    fn get_device_info(&self) -> DeviceInfo {
        self.device_info.clone()
    }
}

impl CollectData for AvalonQMiner {
    fn get_collector(&self) -> DataCollector<'_> {
        DataCollector::new(self)
    }
}

impl GetMAC for AvalonQMiner {
    fn parse_mac(&self, data: &HashMap<DataField, Value>) -> Option<MacAddr> {
        data.extract::<String>(DataField::Mac).and_then(|raw| {
            let mut mac = raw.trim().to_lowercase();
            // compact 12-digit → colon-separated
            if mac.len() == 12 && !mac.contains(':') {
                let mut colon = String::with_capacity(17);
                for (i, byte) in mac.chars().enumerate() {
                    if i > 0 && i % 2 == 0 {
                        colon.push(':');
                    }
                    colon.push(byte);
                }
                mac = colon;
            }
            MacAddr::from_str(&mac).ok()
        })
    }
}

impl GetSerialNumber for AvalonQMiner {}
impl SupportsTimezoneConfig for AvalonQMiner {}

impl GetHostname for AvalonQMiner {}

impl GetApiVersion for AvalonQMiner {
    fn parse_api_version(&self, data: &HashMap<DataField, Value>) -> Option<String> {
        data.extract::<String>(DataField::ApiVersion)
    }
}

impl GetFirmwareVersion for AvalonQMiner {
    fn parse_firmware_version(&self, data: &HashMap<DataField, Value>) -> Option<String> {
        data.extract::<String>(DataField::FirmwareVersion)
    }
}

impl GetControlBoardVersion for AvalonQMiner {}

impl GetHashboards for AvalonQMiner {
    fn parse_hashboards(&self, data: &HashMap<DataField, Value>) -> Vec<BoardData> {
        let mut hashboards: Vec<BoardData> =
            (0..self.device_info.hardware.board_count().unwrap_or(0))
                .map(|idx| {
                    BoardData::new(idx, self.device_info.hardware.chips_for_board(idx as usize))
                })
                .collect();

        let hb_info = data.get(&DataField::Chips).and_then(|v| v.as_object());
        let board_stats = data.get(&DataField::Hashboards);
        let summary = board_stats.and_then(|v| v.get("summary"));
        let lite_summary = board_stats.and_then(|v| v.get("lite_summary"));

        // Use the total and every board's weights from one response.
        let distribution = [summary, lite_summary]
            .into_iter()
            .flatten()
            .find_map(|stats| {
                let ghs = stats
                    .get("GHSmm")?
                    .as_f64()
                    .filter(|rate| rate.is_finite() && *rate > 0.0)?;
                let weights = hashboards
                    .iter()
                    .map(|board| {
                        let idx = board.position;
                        let cores = stats.get(format!("PLL{idx}"))?.as_array()?;
                        let clocks = stats.get(format!("SF{idx}"))?.as_array()?;
                        if cores.is_empty() || cores.len() != clocks.len() {
                            return None;
                        }

                        cores
                            .iter()
                            .zip(clocks)
                            .try_fold(0.0, |sum, (cores, clock)| {
                                let cores = cores.as_u64()?;
                                let clock = clock.as_u64()?;
                                (cores == 0 || clock > 0)
                                    .then_some(sum + cores as f64 * clock as f64)
                            })
                    })
                    .collect::<Option<Vec<_>>>()?;
                let total = weights.iter().sum::<f64>();
                (total > 0.0).then_some((ghs, weights, total))
            });
        if let Some((ghs, weights, total)) = distribution {
            // The per-core hashing multiplier cancels when allocating the miner's theoretical total.
            for (board, weight) in hashboards.iter_mut().zip(weights) {
                board.expected_hashrate = (weight > 0.0)
                    .then(|| {
                        HashRate {
                            value: ghs * (weight / total),
                            unit: HashRateUnit::GigaHash,
                            algo: self.device_info.algo,
                        }
                        .as_default_unit()
                    })
                    .filter(|rate| rate.value.is_finite());
            }
        }

        fn summary_f64(summary: &Value, key: &str, idx: usize) -> Option<f64> {
            let value = summary.get(key)?;
            value
                .as_array()
                .and_then(|arr| arr.get(idx))
                .unwrap_or(value)
                .as_f64()
        }

        for board in hashboards.iter_mut() {
            let idx = board.position as usize;

            let summary_value = |key| {
                summary
                    .and_then(|stats| summary_f64(stats, key, idx))
                    .or_else(|| lite_summary.and_then(|stats| summary_f64(stats, key, idx)))
            };
            board.hashrate = summary_value("MGHS")
                .filter(|value| value.is_finite() && *value >= 0.0)
                .map(|r| {
                    HashRate {
                        value: r,
                        unit: HashRateUnit::GigaHash,
                        algo: self.device_info.algo,
                    }
                    .as_default_unit()
                });
            board.board_temperature = summary_value("HBITemp").map(Temperature::from_celsius);
            board.inlet_chip_temperature = summary_value("ITemp").map(Temperature::from_celsius);
            board.outlet_chip_temperature = summary_value("HBOTemp").map(Temperature::from_celsius);

            board.active = board.hashrate.as_ref().map(|h| h.value > 0.0);
            if hb_info.is_none() {
                board.working_chips = match (board.active, board.expected_chips) {
                    (Some(true), Some(expected_chips)) => Some(expected_chips),
                    (Some(false), _) => Some(0),
                    _ => None,
                };
            }

            if let Some(hb_info) = hb_info {
                let key = format!("HB{idx}");
                let Some(board_info) = hb_info.get(&key) else {
                    continue;
                };

                let temps: Vec<f64> = board_info
                    .get("PVT_T0")
                    .and_then(|v| v.as_array())
                    .map(|a| a.iter().filter_map(|v| v.as_f64()).collect())
                    .unwrap_or_default();

                let volts: Vec<f64> = board_info
                    .get("PVT_V0")
                    .and_then(|v| v.as_array())
                    .map(|a| a.iter().filter_map(|v| v.as_f64()).collect())
                    .unwrap_or_default();

                let works: Vec<f64> = board_info
                    .get("MW0")
                    .and_then(|v| v.as_array())
                    .map(|a| a.iter().filter_map(|v| v.as_f64()).collect())
                    .unwrap_or_default();

                board.chips = temps
                    .iter()
                    .zip(volts.iter())
                    .zip(works.iter())
                    .enumerate()
                    .map(|(pos, ((&t, &v), &w))| ChipData {
                        position: pos as u16,
                        temperature: Some(Temperature::from_celsius(t)),
                        voltage: Some(Voltage::from_millivolts(v)),
                        working: Some(w > 0.0),
                        ..Default::default()
                    })
                    .collect();

                board.working_chips = Some(
                    board
                        .chips
                        .iter()
                        .filter(|chip| chip.working.unwrap_or(false))
                        .count() as u16,
                );
            }
        }

        hashboards
    }
}

impl GetHashrate for AvalonQMiner {
    fn parse_hashrate(&self, data: &HashMap<DataField, Value>) -> Option<HashRate> {
        data.extract::<f64>(DataField::Hashrate)
            .filter(|value| value.is_finite() && *value >= 0.0)
            .map(|f| {
                HashRate {
                    value: f,
                    unit: HashRateUnit::MegaHash,
                    algo: self.device_info.algo,
                }
                .as_default_unit()
            })
    }
}

impl GetExpectedHashrate for AvalonQMiner {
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

impl GetFans for AvalonQMiner {
    fn parse_fans(&self, data: &HashMap<DataField, Value>) -> Vec<FanData> {
        let stats = match data.get(&DataField::Fans) {
            Some(v) => v,
            _ => return Vec::new(),
        };

        let expected_fans = self.device_info.hardware.fans.unwrap_or(0) as usize;
        if expected_fans == 0 {
            return Vec::new();
        }

        let fan_stats = stats.get("summary").unwrap_or(stats);

        (1..=expected_fans)
            .filter_map(|idx| {
                let key = format!("Fan{idx}");
                fan_stats
                    .get(&key)
                    .and_then(|val| val.as_f64())
                    .map(|rpm| FanData {
                        position: idx as i16,
                        rpm: Some(AngularVelocity::from_rpm(rpm)),
                    })
            })
            .collect()
    }
}

impl GetPsuFans for AvalonQMiner {
    // [unsupported(get_psu_fans)]: Avalon Q estats reports four chassis fans and separate PSU data without a PSU fan speed.
}
impl GetPsus for AvalonQMiner {}

impl GetWattage for AvalonQMiner {
    fn parse_wattage(&self, data: &HashMap<DataField, Value>) -> Option<Power> {
        let value = data.get(&DataField::Wattage)?;
        if let Some(watts) = value.as_f64() {
            return Some(Power::from_watts(watts));
        }
        if let Some(watts) = value.get("WALLPOWER").and_then(Value::as_f64) {
            return Some(Power::from_watts(watts));
        }
        if let Some(ps) = value
            .get("ps")
            .or_else(|| value.get("PS"))
            .and_then(Value::as_array)
            .or_else(|| value.as_array())
        {
            for idx in [4_usize, 5] {
                if let Some(watts) = ps.get(idx).and_then(Value::as_f64)
                    && watts > 0.0
                {
                    return Some(Power::from_watts(watts));
                }
            }
        }
        None
    }
}

impl GetTuningTarget for AvalonQMiner {
    fn parse_tuning_target(&self, data: &HashMap<DataField, Value>) -> Option<TuningTarget> {
        // Avalon Q WORKMODE: 0 eco, 1 standard, 2 super.
        let mode = data.get(&DataField::TuningTarget).and_then(|value| {
            if let Some(mode) = value.as_i64() {
                return Some(mode);
            }
            if let Some(mode) = value.as_f64() {
                return Some(mode as i64);
            }
            let text = value.as_str()?.trim();
            if let Ok(mode) = text.parse::<i64>() {
                return Some(mode);
            }
            match text.to_ascii_lowercase().as_str() {
                "eco" | "economic" | "low" => Some(0),
                "standard" | "normal" => Some(1),
                "super" | "high" => Some(2),
                _ => None,
            }
        })?;
        match mode {
            0 => Some(TuningTarget::MiningMode(MiningMode::Low)),
            1 => Some(TuningTarget::MiningMode(MiningMode::Normal)),
            2 => Some(TuningTarget::MiningMode(MiningMode::High)),
            _ => None,
        }
    }
}

impl GetScaledTuningTarget for AvalonQMiner {
    // [unsupported(get_scaled_tuning_target)]: Avalon Q estats reports a work mode and level without a scaled target.
}

impl GetTuningCapabilities for AvalonQMiner {
    fn parse_tuning_capabilities(
        &self,
        _data: &HashMap<DataField, Value>,
    ) -> Option<TuningCapabilities> {
        Some(TuningCapabilities {
            presets: Some(PresetTuningCapabilities {
                default: None,
                presets: vec![
                    TuningTarget::MiningMode(MiningMode::Low),
                    TuningTarget::MiningMode(MiningMode::Normal),
                    TuningTarget::MiningMode(MiningMode::High),
                ],
            }),
            ..Default::default()
        })
    }
}
impl GetLightFlashing for AvalonQMiner {
    fn parse_light_flashing(&self, data: &HashMap<DataField, Value>) -> Option<bool> {
        data.extract::<bool>(DataField::LightFlashing)
    }
}

impl GetMessages for AvalonQMiner {}

impl GetUptime for AvalonQMiner {
    fn parse_uptime(&self, data: &HashMap<DataField, Value>) -> Option<Duration> {
        data.extract_map::<u64, _>(DataField::Uptime, Duration::from_secs)
    }
}

impl GetBestShare for AvalonQMiner {}
impl GetSessionBestShare for AvalonQMiner {}

impl GetFluidTemperature for AvalonQMiner {
    fn parse_fluid_temperature(&self, data: &HashMap<DataField, Value>) -> Option<Temperature> {
        data.extract_map::<f64, _>(DataField::FluidTemperature, Temperature::from_celsius)
    }

    fn parse_outlet_fluid_temperature(
        &self,
        data: &HashMap<DataField, Value>,
    ) -> Option<Temperature> {
        data.extract_map::<f64, _>(DataField::OutletFluidTemperature, Temperature::from_celsius)
    }
}
impl GetOperatingState for AvalonQMiner {
    fn parse_operating_state(&self, data: &HashMap<DataField, Value>) -> Option<OperatingState> {
        let status = data
            .get(&DataField::OperatingState)
            .and_then(Value::as_str)?;
        if status.contains("In Work") {
            Some(OperatingState::Mining {})
        } else if status.contains("In Idle") {
            // Official app calls this 待机, not a pause inferred from missing data.
            Some(OperatingState::Idling {})
        } else {
            Some(OperatingState::Unknown {
                raw: status.to_string(),
            })
        }
    }
}

impl GetDevFeeConnected for AvalonQMiner {
    // [unsupported(get_devfee_connected)]: Stock firmware has no developer-fee pool.
}

impl GetIsMining for AvalonQMiner {
    fn parse_is_mining(&self, data: &HashMap<DataField, Value>) -> bool {
        data.get(&DataField::IsMining)
            .and_then(Value::as_str)
            .is_some_and(|status| status.contains("In Work"))
    }
}

impl GetPools for AvalonQMiner {
    fn parse_pools(&self, data: &HashMap<DataField, Value>) -> Vec<PoolGroupData> {
        let pools_data = data.get(&DataField::Pools);
        let elapsed = pools_data
            .and_then(|value| value.get("elapsed"))
            .and_then(Value::as_u64);
        let pools = pools_data
            .and_then(|value| value.get("pools").unwrap_or(value).as_array())
            .map(|slice| slice.to_vec())
            .unwrap_or_default()
            .into_iter()
            .enumerate()
            .map(|(idx, pool)| PoolData {
                url: pool
                    .get("URL")
                    .and_then(|v| v.as_str())
                    .map(|x| PoolURL::from(x.to_owned())),
                user: pool.get("User").and_then(|v| v.as_str()).map(|s| s.into()),
                position: Some(idx as u16),
                alive: pool
                    .get("Status")
                    .and_then(|v| v.as_str())
                    .map(|s| s == "Alive"),
                active: pool.get("Stratum Active").and_then(|v| v.as_bool()),
                accepted_shares: pool.get("Accepted").and_then(|v| v.as_u64()),
                rejected_shares: pool.get("Rejected").and_then(|v| v.as_u64()),
                last_share_time: super::parse_last_share_time(&pool, elapsed),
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
impl SupportsScalingConfig for AvalonQMiner {
    // [unsupported(supports_scaling_config)]: The Avalon Q reference has no configurable scaling step or minimum.
    // [unsupported(reset_scaling)]: The Avalon Q reference has no command to reset performance scaling.
    fn supports_scaling_config(&self) -> bool {
        false
    }
}

#[async_trait]
impl UpgradeFirmware for AvalonQMiner {
    // [unsupported(supports_upgrade_firmware)]: Port 4028 has no firmware upload command.
    fn supports_upgrade_firmware(&self) -> bool {
        false
    }
}

impl HasDefaultAuth for AvalonQMiner {
    fn default_auth() -> MinerAuth {
        // Factory web login in the Avalon Q command reference.
        MinerAuth::new("admin", "admin")
    }
}

impl HasAuth for AvalonQMiner {
    fn set_auth(&mut self, auth: MinerAuth) {
        self.auth = auth;
    }
}

impl Validate for AvalonQMiner {
    type Firmware = AvalonStockFirmware;
}

#[async_trait]
impl SupportsTuningConfig for AvalonQMiner {
    async fn set_tuning_config(
        &self,
        config: TuningConfig,
        _scaling_config: Option<ScalingConfig>,
    ) -> anyhow::Result<bool> {
        match config.target {
            TuningTarget::MiningMode(mode) => {
                let code = match mode {
                    MiningMode::Low => "0",
                    MiningMode::Normal => "1",
                    MiningMode::High => "2",
                };
                let data = self
                    .rpc
                    .send_command("ascset", false, Some(json!(["0", "workmode,set", code])))
                    .await?;

                if let Some(status) = data.get("STATUS").and_then(|s| s.as_array())
                    && !status.is_empty()
                    && let Some(msg) = status[0].get("Msg").and_then(|m| m.as_str())
                {
                    return Ok(
                        msg == "ASC 0 set OK" || msg.to_ascii_lowercase().contains("success")
                    );
                }

                Err(anyhow::anyhow!("Failed to set Avalon Q work mode"))
            }
            TuningTarget::Power(limit) => self.set_power_limit(limit).await,
            TuningTarget::HashRate(_) => {
                anyhow::bail!("Hashrate tuning is not supported on Avalon Q")
            }
            TuningTarget::Manual { .. } => {
                anyhow::bail!("Manual tuning is not supported on Avalon Q")
            }
            TuningTarget::Preset(_) => {
                anyhow::bail!("Preset tuning is not supported on Avalon Q")
            }
        }
    }

    fn parse_tuning_config(
        &self,
        data: &HashMap<ConfigField, Value>,
    ) -> anyhow::Result<TuningConfig> {
        let value = data
            .get(&ConfigField::Tuning)
            .ok_or_else(|| anyhow::anyhow!("No Avalon Q work mode in stats"))?;
        let mode = if let Some(mode) = value.as_i64() {
            Some(mode)
        } else if let Some(mode) = value.as_f64() {
            Some(mode as i64)
        } else if let Some(text) = value.as_str() {
            let text = text.trim();
            if let Ok(mode) = text.parse::<i64>() {
                Some(mode)
            } else {
                match text.to_ascii_lowercase().as_str() {
                    "eco" | "economic" | "low" => Some(0),
                    "standard" | "normal" => Some(1),
                    "super" | "high" => Some(2),
                    _ => None,
                }
            }
        } else {
            None
        };
        let target = match mode {
            Some(0) => TuningTarget::MiningMode(MiningMode::Low),
            Some(1) => TuningTarget::MiningMode(MiningMode::Normal),
            Some(2) => TuningTarget::MiningMode(MiningMode::High),
            _ => anyhow::bail!("Unsupported Avalon Q work mode: {value}"),
        };
        Ok(TuningConfig::new(target))
    }

    fn supports_tuning_config(&self) -> bool {
        true
    }
}

#[async_trait]
impl SupportsFanConfig for AvalonQMiner {
    // [unsupported(supports_fan_config)]: `ascset 0,fan-spd` can set a ratio, but stats only report live RPM, not the manual or automatic setpoint.
    fn supports_fan_config(&self) -> bool {
        false
    }
}

impl SupportsTemperatureConfig for AvalonQMiner {
    // [unsupported(supports_temperature_config)]: The Avalon Q reference reports temperatures and allows fan speed control without thermal limit settings.
}
impl GetTuningPercent for AvalonQMiner {
    // [unsupported(get_tuning_percent)]: Avalon Q estats reports a work mode and level without a manual throttle percentage.
}
impl SetHashboardsEnabled for AvalonQMiner {
    // [unsupported(set_hashboards_enabled)]: The Avalon Q has one hashboard and its standby command controls the entire miner.
}

impl SetTuningPercent for AvalonQMiner {
    // [unsupported(set_tuning_percent)]: The Avalon Q exposes discrete work modes and levels without percentage throttling.
}

impl SupportsPresets for AvalonQMiner {
    // [unsupported(supports_presets)]: The Avalon Q reference documents fixed work modes without separate named tuning profiles.
}

#[cfg(test)]
mod tests {
    use asic_rs_core::test::api::MockAPIClient;
    use asic_rs_makes_avalon::models::AvalonMinerModel;

    use super::*;
    use crate::test::json::{
        DEVS_COMMAND, PARSED_LITESTATS, PARSED_STATS_COMMAND, PARSED_STATS_EMPTY, POOLS_COMMAND,
        SETPOOL_COMMAND, VERSION_COMMAND,
    };

    #[test]
    fn parse_hashboards_derives_expected_hashrate_for_multiple_boards() {
        let miner = AvalonQMiner::new(IpAddr::from([127, 0, 0, 1]), AvalonMinerModel::Avalon1566Hu);
        let data = HashMap::from([(
            DataField::Hashboards,
            json!({"summary": {
                "GHSmm": 223769.25,
                "PLL0": [14596, 5189, 4820, 3363],
                "PLL1": [10247, 3960, 4835, 8926],
                "SF0": [309, 327, 348, 369],
                "SF1": [309, 327, 348, 369],
                "PLL2": [11765, 3086, 3634, 9483],
                "SF2": [309, 327, 348, 369]
            }}),
        )]);

        let boards = miner.parse_hashboards(&data);
        assert_eq!(boards.len(), 3);
        for (board, expected) in boards.iter().zip([73.00219004, 75.50013398, 75.26692598]) {
            let rate = board.expected_hashrate.as_ref().unwrap();
            assert_eq!(rate.unit, HashRateUnit::TeraHash);
            assert!((rate.value - expected).abs() < 1e-8);
        }
    }

    #[test]
    fn parse_hashboards_missing_hbinfo_entries_do_not_panic() {
        let miner = AvalonQMiner::new(IpAddr::from([127, 0, 0, 1]), AvalonMinerModel::AvalonHomeQ);
        let summary = json!({
            "summary": {
                "MGHS": [100.0],
                "HBITemp": [50.0],
                "ITemp": [40.0],
            }
        });

        let mut data = HashMap::new();
        data.insert(DataField::Hashboards, summary.clone());
        data.insert(DataField::Chips, json!({}));
        let hashboards = miner.parse_hashboards(&data);
        assert!(hashboards[0].hashrate.is_some());
        assert!(hashboards[0].chips.is_empty());

        let mut data = HashMap::new();
        data.insert(DataField::Hashboards, summary);
        data.insert(DataField::Chips, json!({"HB0": {}}));
        let hashboards = miner.parse_hashboards(&data);
        assert!(hashboards[0].hashrate.is_some());
        assert!(hashboards[0].chips.is_empty());
        assert_eq!(hashboards[0].working_chips, Some(0));
    }

    #[tokio::test]

    async fn test_avalon_home_q() -> anyhow::Result<()> {
        let miner = AvalonQMiner::new(IpAddr::from([127, 0, 0, 1]), AvalonMinerModel::AvalonHomeQ);

        let mut results = HashMap::new();
        let version_cmd: MinerCommand = MinerCommand::RPC {
            command: "version",
            parameters: None,
        };
        let stats_cmd: MinerCommand = MinerCommand::RPC {
            command: "stats",
            parameters: None,
        };
        let litestats_cmd: MinerCommand = MinerCommand::RPC {
            command: "litestats",
            parameters: None,
        };
        let devs_cmd: MinerCommand = MinerCommand::RPC {
            command: "devs",
            parameters: None,
        };
        let pools_cmd: MinerCommand = MinerCommand::RPC {
            command: "pools",
            parameters: None,
        };

        results.insert(stats_cmd, Value::from_str(PARSED_STATS_COMMAND)?);
        results.insert(litestats_cmd, Value::from_str(PARSED_STATS_COMMAND)?);
        results.insert(devs_cmd, Value::from_str(DEVS_COMMAND)?);
        results.insert(pools_cmd, Value::from_str(POOLS_COMMAND)?);
        results.insert(version_cmd, Value::from_str(VERSION_COMMAND)?);

        let mock_api = MockAPIClient::new(results);

        let mut collector = DataCollector::new_with_client(&miner, &mock_api);
        let data = collector.collect(&[DataField::Hashboards]).await;
        assert!(!data.contains_key(&DataField::Chips));
        let hashboards_without_chips = miner.parse_hashboards(&data);
        assert!(hashboards_without_chips[0].chips.is_empty());
        assert!(hashboards_without_chips[0].hashrate.is_some());
        assert_eq!(
            hashboards_without_chips[0].expected_hashrate,
            Some(HashRate {
                value: 55.03279,
                unit: HashRateUnit::TeraHash,
                algo: HashAlgorithm::SHA256,
            })
        );
        assert_eq!(hashboards_without_chips[0].working_chips, Some(160));

        let mut collector = DataCollector::new_with_client(&miner, &mock_api);
        let data = collector
            .collect(&[DataField::Hashboards, DataField::Chips])
            .await;
        let hashboards_with_chips = miner.parse_hashboards(&data);
        assert_eq!(hashboards_with_chips[0].chips.len(), 160);
        assert_eq!(
            hashboards_without_chips[0].hashrate,
            hashboards_with_chips[0].hashrate
        );
        assert_eq!(
            hashboards_without_chips[0].working_chips,
            hashboards_with_chips[0].working_chips
        );

        let mut collector = DataCollector::new_with_client(&miner, &mock_api);
        let data = collector.collect_all().await;

        let miner_data = miner.parse_data(data);

        assert_eq!(miner_data.uptime, Some(Duration::from_secs(37819)));
        assert_eq!(
            miner_data.tuning_target,
            Some(TuningTarget::MiningMode(MiningMode::Low))
        );
        assert!(!miner_data.is_mining);
        assert_eq!(miner_data.operating_state, Some(OperatingState::Idling {}));
        assert_eq!(miner_data.fans.len(), 4);
        assert_eq!(miner_data.hashboards[0].chips.len(), 160);
        let last_share_time = miner_data.pools[0].pools[0]
            .last_share_time
            .ok_or_else(|| anyhow::anyhow!("missing last share time"))?;
        assert!(last_share_time.abs_diff(miner_data.timestamp - (37_819 - 31_279)) <= 1);

        Ok(())
    }

    #[tokio::test]
    async fn test_avalon_q_uses_litestats_when_stats_summary_empty() -> anyhow::Result<()> {
        let miner = AvalonQMiner::new(IpAddr::from([127, 0, 0, 1]), AvalonMinerModel::AvalonHomeQ);

        let mut results = HashMap::new();
        let stats_cmd = MinerCommand::RPC {
            command: "stats",
            parameters: None,
        };
        let litestats_cmd = MinerCommand::RPC {
            command: "litestats",
            parameters: None,
        };
        let devs_cmd = MinerCommand::RPC {
            command: "devs",
            parameters: None,
        };

        results.insert(stats_cmd, Value::from_str(PARSED_STATS_EMPTY)?);
        results.insert(litestats_cmd, Value::from_str(PARSED_LITESTATS)?);
        results.insert(devs_cmd, Value::from_str(DEVS_COMMAND)?);

        let mock_api = MockAPIClient::new(results);
        let mut collector = DataCollector::new_with_client(&miner, &mock_api);
        let data = collector
            .collect(&[
                DataField::Hashboards,
                DataField::Fans,
                DataField::Wattage,
                DataField::FluidTemperature,
                DataField::OutletFluidTemperature,
            ])
            .await;

        let hashboards = miner.parse_hashboards(&data);
        assert_eq!(hashboards.len(), 1);
        assert!(hashboards[0].expected_hashrate.is_none());
        assert_eq!(
            hashboards[0].board_temperature,
            Some(Temperature::from_celsius(75.0))
        );
        assert_eq!(miner.parse_fans(&data).len(), 4);
        assert_eq!(miner.parse_wattage(&data), Some(Power::from_watts(1598.0)));
        assert_eq!(
            miner.parse_fluid_temperature(&data),
            Some(Temperature::from_celsius(37.0))
        );
        assert_eq!(
            miner.parse_outlet_fluid_temperature(&data),
            Some(Temperature::from_celsius(77.0))
        );

        let mut collector = DataCollector::new_with_client(&miner, &mock_api);
        let data = collector.collect(&[DataField::TuningTarget]).await;
        assert_eq!(
            miner.parse_tuning_target(&data),
            Some(TuningTarget::MiningMode(MiningMode::High))
        );

        Ok(())
    }

    #[tokio::test]
    async fn test_avalon_q_tuning_config_reads_workmode() -> anyhow::Result<()> {
        let miner = AvalonQMiner::new(IpAddr::from([127, 0, 0, 1]), AvalonMinerModel::AvalonHomeQ);
        let stats_cmd = MinerCommand::RPC {
            command: "stats",
            parameters: None,
        };
        let results = HashMap::from([(
            stats_cmd,
            json!({
                "STATS": [{
                    "MM ID0:Summary": {
                        "STATS": { "WORKMODE": 1 }
                    }
                }]
            }),
        )]);
        let mock_api = MockAPIClient::new(results);
        let mut collector = ConfigCollector::new_with_client(&miner, &mock_api);
        let data = collector.collect(&[ConfigField::Tuning]).await;

        assert_eq!(
            miner.parse_tuning_config(&data)?.target,
            TuningTarget::MiningMode(MiningMode::Normal)
        );
        assert!(
            miner
                .parse_tuning_config(&HashMap::from([(ConfigField::Tuning, json!(9))]))
                .is_err()
        );

        let capabilities = miner
            .parse_tuning_capabilities(&HashMap::new())
            .ok_or_else(|| anyhow::anyhow!("missing tuning capabilities"))?;
        assert_eq!(
            capabilities.presets.map(|presets| presets.presets),
            Some(vec![
                TuningTarget::MiningMode(MiningMode::Low),
                TuningTarget::MiningMode(MiningMode::Normal),
                TuningTarget::MiningMode(MiningMode::High),
            ])
        );
        Ok(())
    }

    #[test]
    fn work_status_is_mining() {
        let miner = AvalonQMiner::new(IpAddr::from([127, 0, 0, 1]), AvalonMinerModel::AvalonHomeQ);
        let status = json!("Work: In Work, Hash Board: 1");
        let data = HashMap::from([
            (DataField::IsMining, status.clone()),
            (DataField::OperatingState, status),
        ]);

        assert!(miner.parse_is_mining(&data));
        assert_eq!(
            miner.parse_operating_state(&data),
            Some(OperatingState::Mining {})
        );

        let idle = json!("Work: In Idle, Hash Board: 1");
        let idle_data = HashMap::from([
            (DataField::IsMining, idle.clone()),
            (DataField::OperatingState, idle),
        ]);
        assert!(!miner.parse_is_mining(&idle_data));
        assert_eq!(
            miner.parse_operating_state(&idle_data),
            Some(OperatingState::Idling {})
        );

        let missing = HashMap::new();
        assert!(!miner.parse_is_mining(&missing));
        assert_eq!(miner.parse_operating_state(&missing), None);
    }

    #[tokio::test]
    async fn set_pools_rejects_empty() -> anyhow::Result<()> {
        let miner = AvalonQMiner::new(IpAddr::from([127, 0, 0, 1]), AvalonMinerModel::AvalonHomeQ);

        let Err(empty) = miner.set_pools_config(vec![]).await else {
            anyhow::bail!("expected an error for an empty pool config");
        };
        assert!(empty.to_string().contains("pool"));

        Ok(())
    }

    #[test]
    fn set_auth_replaces_factory_web_login() {
        let mut miner =
            AvalonQMiner::new(IpAddr::from([127, 0, 0, 1]), AvalonMinerModel::AvalonHomeQ);
        assert_eq!(miner.auth.username(), "admin");
        assert_eq!(miner.auth.password(), "admin");

        miner.set_auth(MinerAuth::new("admin", "changed-secret"));
        assert_eq!(miner.auth.username(), "admin");
        assert_eq!(miner.auth.password(), "changed-secret");
    }

    #[tokio::test]
    async fn set_pools_requires_web_login() -> anyhow::Result<()> {
        use asic_rs_core::config::pools::PoolConfig;

        let mut miner =
            AvalonQMiner::new(IpAddr::from([127, 0, 0, 1]), AvalonMinerModel::AvalonHomeQ);
        miner.set_auth(MinerAuth::new("", ""));
        let Err(error) = miner
            .set_pools_config(vec![PoolGroupConfig {
                name: "default".to_string(),
                quota: 1,
                pools: vec![PoolConfig {
                    url: "stratum+tcp://192.0.2.1:3333".to_string().into(),
                    username: "worker".to_string(),
                    password: "x".to_string(),
                }],
            }])
            .await
        else {
            anyhow::bail!("expected missing web login to fail before connecting");
        };
        assert!(error.to_string().contains("set_auth"));
        Ok(())
    }

    #[test]
    fn setpool_success_response_is_accepted() -> anyhow::Result<()> {
        let data: Value = serde_json::from_str(SETPOOL_COMMAND)?;
        let msg = data
            .get("STATUS")
            .and_then(|status| status.as_array())
            .and_then(|status| status.first())
            .and_then(|status| status.get("Msg"))
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow::anyhow!("missing setpool message"))?;
        assert!(msg.contains("pool 0 success set to stratum+tcp://10.100.106.101:4444"));
        assert!(msg.contains("Please reboot miner to make config work."));
        assert!(msg == "ASC 0 set OK" || msg.contains("success set to"));
        Ok(())
    }

    #[test]
    fn fault_light_is_unsupported() {
        let miner = AvalonQMiner::new(IpAddr::from([127, 0, 0, 1]), AvalonMinerModel::AvalonHomeQ);
        assert!(!miner.supports_set_fault_light());
        assert!(!miner.supports_restart_mining());
    }

    fn live_miner(ack: &str) -> anyhow::Result<AvalonQMiner> {
        anyhow::ensure!(
            std::env::var(ack).as_deref() == Ok("1"),
            "Set {ack}=1 to acknowledge this live Avalon write"
        );
        let ip = std::env::var("MINER_IP")?;
        let raw = std::env::var("AVALON_MODEL")?;
        let model = AvalonMinerModel::from_str(raw.trim())
            .unwrap_or_else(|_| AvalonMinerModel::Unknown(raw.clone()));
        anyhow::ensure!(
            matches!(model, AvalonMinerModel::AvalonHomeQ),
            "AVALON_MODEL '{raw}' is not Q. A-series miners use the avalon_a live tests"
        );
        let mut miner = AvalonQMiner::new(ip.parse()?, model);
        match (
            std::env::var("AVALON_WEB_USER"),
            std::env::var("AVALON_WEB_PASS"),
        ) {
            (Ok(user), Ok(pass)) => miner.set_auth(MinerAuth::new(user, pass)),
            (Err(_), Err(_)) => {}
            _ => anyhow::bail!("Set both AVALON_WEB_USER and AVALON_WEB_PASS, or neither"),
        }
        Ok(miner)
    }

    #[tokio::test]
    #[ignore = "LIVE WRITE: pauses mining, waits, then resumes; requires MINER_IP and AVALON_LIVE_STANDBY_ACK=1"]
    async fn pause_resume_live_sleeps_then_wakes() -> anyhow::Result<()> {
        let miner = live_miner("AVALON_LIVE_STANDBY_ACK")?;
        assert!(miner.pause(None).await?);
        tokio::time::sleep(Duration::from_secs(12)).await;
        assert!(miner.resume(None).await?);
        Ok(())
    }

    #[tokio::test]
    #[ignore = "LIVE WRITE: overwrites pool 0 and does not reboot; requires MINER_IP, AVALON_LIVE_POOL_ACK=1, AVALON_POOL_URL, AVALON_POOL_USER, and AVALON_POOL_PASS"]
    async fn set_pools_config_live_writes_pool_zero() -> anyhow::Result<()> {
        use asic_rs_core::config::pools::PoolConfig;

        let miner = live_miner("AVALON_LIVE_POOL_ACK")?;
        let pool = PoolConfig {
            url: std::env::var("AVALON_POOL_URL")?.into(),
            username: std::env::var("AVALON_POOL_USER")?,
            password: std::env::var("AVALON_POOL_PASS")?,
        };
        assert!(
            miner
                .set_pools_config(vec![PoolGroupConfig {
                    name: "default".to_string(),
                    quota: 1,
                    pools: vec![pool],
                }])
                .await?
        );
        Ok(())
    }

    #[tokio::test]
    #[ignore = "LIVE WRITE: reboots the miner and drops RPC; requires MINER_IP and AVALON_LIVE_REBOOT_ACK=1"]
    async fn restart_live_reboots_miner() -> anyhow::Result<()> {
        let miner = live_miner("AVALON_LIVE_REBOOT_ACK")?;
        assert!(miner.supports_restart());
        assert!(miner.restart().await?);
        Ok(())
    }
}
