use std::{
    collections::HashMap,
    net::IpAddr,
    str::FromStr,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use anyhow;
use asic_rs_core::{
    config::{
        collector::{ConfigCollector, ConfigField, ConfigLocation},
        pools::PoolGroupConfig,
    },
    data::{
        board::{BoardData, ChipData, MinerControlBoard},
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
};
use asic_rs_makes_avalon::hardware::AvalonMinerControlBoard;
use async_trait::async_trait;
use macaddr::MacAddr;
use measurements::{AngularVelocity, Frequency, Power, Temperature, Voltage};
use rpc::AvalonMinerRPCAPI;
use serde_json::{Value, json};

use crate::firmware::AvalonStockFirmware;

mod rpc;

#[derive(Debug)]
pub struct AvalonAMiner {
    ip: IpAddr,
    rpc: AvalonMinerRPCAPI,
    device_info: DeviceInfo,
    auth: MinerAuth,
}

impl AvalonAMiner {
    pub fn new(ip: IpAddr, model: impl MinerModel) -> Self {
        let model_name = model.to_string();
        Self {
            ip,
            rpc: AvalonMinerRPCAPI::new(ip),
            device_info: DeviceInfo::new(
                model,
                AvalonStockFirmware::default(),
                HashAlgorithm::SHA256,
            ),
            auth: Self::factory_auth(&model_name),
        }
    }

    fn factory_auth(model_name: &str) -> MinerAuth {
        // Nano3 and Nano3s publish the same web login as Avalon Q.
        // 1566HU-258 and 1566HA-488 both accepted root/root. `admin` is
        // `Auth Failed! username invalid!` on 1566HU-258.
        if model_name == "AvalonNano3" || model_name == "AvalonNano3s" {
            MinerAuth::new("admin", "admin")
        } else {
            MinerAuth::new("root", "root")
        }
    }

    /// 1566HA-488 (`Unknown option: setpool` on ascset) and the Nano3/Nano3s
    /// reference use top-level `setpool`. 1566HU-258 on `25462b2` returns
    /// `Invalid command` for that command.
    fn setpool_is_top_level(&self) -> bool {
        matches!(
            self.device_info.model.as_str(),
            "Avalon1566Ha" | "AvalonNano3" | "AvalonNano3s"
        )
    }

    /// 1566HA drops a blank final field and then rejects the command as 5
    /// arguments. 1566HU-258 accepts a blank worker password.
    fn setpool_rejects_blank_worker_password(&self) -> bool {
        self.device_info.model == "Avalon1566Ha"
    }

    /// Nano3s publishes `ledset`. 1566HU, 1566HA, and 15Pro accepted `led,1-1` / `led,1-0`.
    fn fault_light_uses_ledset(&self) -> bool {
        matches!(
            self.device_info.model.as_str(),
            "AvalonNano3" | "AvalonNano3s"
        )
    }
}

#[async_trait]
impl APIClient for AvalonAMiner {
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
impl Restart for AvalonAMiner {
    // A10, the FMS sheet, Avalon Q, Mini 3, and Nano3s all reboot with `ascset|0,reboot,0`.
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
#[async_trait]
impl Pause for AvalonAMiner {
    // Avalon Q and Mini 3 document `softoff,1:<unix>` / `softon,1:<unix>`.
    // 1566HU and 15Pro accepted the same form.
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
impl Resume for AvalonAMiner {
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

impl ChangePassword for AvalonAMiner {
    // [unsupported(supports_change_password)]: No web-password command was verified on 1566HU, 1566HA, or 15Pro.
    fn supports_change_password(&self) -> bool {
        false
    }
}

impl ReadLogs for AvalonAMiner {
    // [unsupported(supports_read_logs)]: No log-read command was verified on 1566HU, 1566HA, or 15Pro.
    fn supports_read_logs(&self) -> bool {
        false
    }
}

impl FactoryReset for AvalonAMiner {
    // [unsupported(supports_factory_reset)]: Older FMS sheets list `ascset|0,restore`, which was not verified on 1566HU, 1566HA, or 15Pro.
    fn supports_factory_reset(&self) -> bool {
        false
    }
}

impl RestartMining for AvalonAMiner {
    // [unsupported(restart_mining)]: cgminer `restart` was not verified on 1566HU, 1566HA, or 15Pro. Device reboot is `ascset 0,reboot,0`.
}
impl RestoreStockOs for AvalonAMiner {}

#[async_trait]
impl SetFaultLight for AvalonAMiner {
    async fn set_fault_light(&self, fault: bool) -> anyhow::Result<bool> {
        // Farm `led,1-1` / `led,1-0` returns `ASC 0 set OK`.
        // Nano `ledset` effect 0 is off and 1 is on. The published on value is
        // `1-100-100-255-50-50`, and the reply is `led set ok`.
        let (option, value) = if self.fault_light_uses_ledset() {
            (
                "ledset",
                if fault {
                    "1-100-100-255-50-50"
                } else {
                    "0-100-100-255-50-50"
                },
            )
        } else {
            ("led", if fault { "1-1" } else { "1-0" })
        };

        let data = self
            .rpc
            .send_command("ascset", false, Some(json!(["0", option, value])))
            .await?;

        if let Some(status) = data.get("STATUS").and_then(|s| s.as_array())
            && let Some(msg) = status
                .first()
                .and_then(|s| s.get("Msg"))
                .and_then(|m| m.as_str())
        {
            return Ok(msg == "ASC 0 set OK" || msg.contains("led set ok"));
        }

        Err(anyhow::anyhow!(
            "Failed to set fault light to {option},{value}"
        ))
    }
    fn supports_set_fault_light(&self) -> bool {
        true
    }
}

#[async_trait]
impl SetPowerLimit for AvalonAMiner {
    async fn set_power_limit(&self, limit: Power) -> anyhow::Result<bool> {
        if !self.supports_set_power_limit() {
            anyhow::bail!("Setting power limit is not supported on this Avalon model");
        }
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
        // 1566HA-488 lists worklevel and `worklevel,get` returns a level.
        // 1566HU-288 and 15Pro-218 return `Unknown option: worklevel`.
        self.device_info.model == "Avalon1566Ha"
    }
}

#[async_trait]
impl SupportsPoolsConfig for AvalonAMiner {
    // [unsupported(supports_stratum_v2)]: Avalon stock firmware documents Stratum V1 pool URLs.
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
                anyhow::bail!("Avalon pool fields cannot contain commas");
            }
        }
        // Web login comes from set_auth. A changed password has to be passed by the caller.
        // The write does not reboot.
        //
        // MM4v2 firmware `25462b2` (live 1566HU-258 `25011501`, live 15Pro and 15XP
        // `25050701`, and the A1566I/HU/HS/A15xI package `25050901`) uses
        // `ascset|0,setpool,<web user>,<web pass>,<idx>,<url>,<worker>,<pass>`.
        // A blank worker password is valid. Success is STATUS I, Code 118.
        // Older MM manuals (A10, FMS) use the same `ascset` setpool command.
        //
        // 1566HA KM1v1_X4_HY firmware `25102201` and the Nano3/Nano3s reference use
        // top-level `setpool|<web user>,<web pass>,<idx>,<url>,<worker>,<pass>`.
        // 1566HA drops a blank worker password and reports 5 arguments instead of 6.
        // Its success is STATUS S, Code 133. Nano3/Nano3s follow the Q reference,
        // whose success text also contains "success set to".
        if self.setpool_rejects_blank_worker_password()
            && pools.iter().any(|pool| pool.password.is_empty())
        {
            anyhow::bail!("1566HA pool worker password cannot be empty");
        }
        if self.auth.token().is_some() || self.auth.username().is_empty() {
            anyhow::bail!("Avalon pool changes need a web username and password; call set_auth");
        }
        if self.auth.username().contains(',') || self.auth.password().contains(',') {
            anyhow::bail!("Avalon web login cannot contain commas");
        }

        for (idx, pool) in pools.iter().enumerate() {
            let url = pool.url.to_string();
            let parameter = format!(
                "{},{},{idx},{url},{},{}",
                self.auth.username(),
                self.auth.password(),
                pool.username,
                pool.password
            );
            let data = if self.setpool_is_top_level() {
                self.rpc
                    .send_command("setpool", false, Some(json!([parameter])))
                    .await?
            } else {
                self.rpc
                    .send_command(
                        "ascset",
                        false,
                        Some(json!(["0", format!("setpool,{parameter}")])),
                    )
                    .await?
            };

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

impl GetConfigsLocations for AvalonAMiner {
    #[allow(unused_variables)]
    fn get_configs_locations(&self, data_field: ConfigField) -> Vec<ConfigLocation> {
        vec![]
    }
}

impl CollectConfigs for AvalonAMiner {
    fn get_config_collector(&self) -> ConfigCollector<'_> {
        ConfigCollector::new(self)
    }
}

impl GetDataLocations for AvalonAMiner {
    fn get_locations(&self, data_field: DataField) -> Vec<DataLocation> {
        const RPC_VERSION: MinerCommand = MinerCommand::RPC {
            command: "version",
            parameters: None,
        };
        const RPC_STATS: MinerCommand = MinerCommand::RPC {
            command: "stats",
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
            DataField::ControlBoardVersion => vec![(
                RPC_VERSION,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/VERSION/0/HWTYPE"),
                    tag: None,
                },
            )],
            DataField::SerialNumber => vec![(
                RPC_VERSION,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/VERSION/0/DNA"),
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
                    key: Some("/VERSION/0/VERSION"),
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
                        key: Some("/STATS/0/MM ID0/GHSmm"),
                        tag: None,
                    },
                ),
                (
                    RPC_STATS,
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
                        key: Some("/STATS/0/MM ID0"),
                        tag: None,
                    },
                ),
                (
                    RPC_STATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS"),
                        tag: Some("summary"),
                    },
                ),
            ],
            DataField::Chips => vec![
                (
                    RPC_STATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0"),
                        tag: None,
                    },
                ),
                (
                    RPC_STATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/HBinfo"),
                        tag: None,
                    },
                ),
            ],
            DataField::Wattage => vec![
                (
                    RPC_STATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0/PS"),
                        tag: None,
                    },
                ),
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
                    RPC_STATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0/WALLPOWER"),
                        tag: None,
                    },
                ),
            ],
            DataField::TuningTarget => vec![
                (
                    RPC_STATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0/PS"),
                        tag: None,
                    },
                ),
                (
                    RPC_STATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS/MPO"),
                        tag: None,
                    },
                ),
                (
                    RPC_STATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0/MPO"),
                        tag: None,
                    },
                ),
            ],
            DataField::Fans => vec![
                (
                    RPC_STATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0"),
                        tag: None,
                    },
                ),
                (
                    RPC_STATS,
                    DataExtractor {
                        func: get_by_pointer,
                        key: Some("/STATS/0/MM ID0:Summary/STATS"),
                        tag: None,
                    },
                ),
            ],
            DataField::FluidTemperature => vec![(
                RPC_STATS,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/STATS/0/MM ID0:Summary/STATS/ITemp"),
                    tag: None,
                },
            )],
            DataField::OutletFluidTemperature => vec![(
                RPC_STATS,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/STATS/0/MM ID0:Summary/STATS/HBOTemp"),
                    tag: None,
                },
            )],
            DataField::LightFlashing => vec![(
                RPC_STATS,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/STATS/0/MM ID0/Led"),
                    tag: None,
                },
            )],
            DataField::SessionBestShare => vec![(
                MinerCommand::RPC {
                    command: "summary",
                    parameters: None,
                },
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/SUMMARY/0/Best Share"),
                    tag: None,
                },
            )],
            DataField::Uptime => vec![(
                RPC_STATS,
                DataExtractor {
                    func: get_by_pointer,
                    key: Some("/STATS/0/Elapsed"),
                    tag: None,
                },
            )],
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

impl GetIP for AvalonAMiner {
    fn get_ip(&self) -> IpAddr {
        self.ip
    }
}

impl GetDeviceInfo for AvalonAMiner {
    fn get_device_info(&self) -> DeviceInfo {
        self.device_info.clone()
    }
}

impl CollectData for AvalonAMiner {
    fn get_collector(&self) -> DataCollector<'_> {
        DataCollector::new(self)
    }
}

impl GetMAC for AvalonAMiner {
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

impl GetSerialNumber for AvalonAMiner {
    fn parse_serial_number(&self, data: &HashMap<DataField, Value>) -> Option<String> {
        data.extract::<String>(DataField::SerialNumber)
    }
}

impl GetControlBoardVersion for AvalonAMiner {
    fn parse_control_board_version(
        &self,
        data: &HashMap<DataField, Value>,
    ) -> Option<MinerControlBoard> {
        data.extract::<String>(DataField::ControlBoardVersion)
            .map(|s| {
                AvalonMinerControlBoard::parse(&s)
                    .map(|cb| cb.into())
                    .unwrap_or_else(|| MinerControlBoard::unknown(s))
            })
    }
}

impl GetHostname for AvalonAMiner {}
impl SupportsTimezoneConfig for AvalonAMiner {}

impl GetApiVersion for AvalonAMiner {
    fn parse_api_version(&self, data: &HashMap<DataField, Value>) -> Option<String> {
        data.extract::<String>(DataField::ApiVersion)
    }
}

impl GetFirmwareVersion for AvalonAMiner {
    fn parse_firmware_version(&self, data: &HashMap<DataField, Value>) -> Option<String> {
        data.extract::<String>(DataField::FirmwareVersion)
    }
}

impl GetHashboards for AvalonAMiner {
    fn parse_hashboards(&self, data: &HashMap<DataField, Value>) -> Vec<BoardData> {
        let mut hashboards: Vec<BoardData> =
            (0..self.device_info.hardware.board_count().unwrap_or(0))
                .map(|idx| {
                    BoardData::new(idx, self.device_info.hardware.chips_for_board(idx as usize))
                })
                .collect();

        let Some(stats) = data.get(&DataField::Hashboards) else {
            return hashboards;
        };
        let summary = stats.get("summary");
        let rate_stats = summary.unwrap_or(stats);
        let distribution = (|| {
            let ghs = rate_stats
                .get("GHSmm")?
                .as_f64()
                .filter(|rate| rate.is_finite() && *rate > 0.0)?;
            let weights = hashboards
                .iter()
                .map(|board| {
                    let idx = board.position;
                    let cores = rate_stats.get(format!("PLL{idx}"))?.as_array()?;
                    let clocks = rate_stats.get(format!("SF{idx}"))?.as_array()?;
                    if cores.is_empty() || cores.len() != clocks.len() {
                        return None;
                    }

                    cores
                        .iter()
                        .zip(clocks)
                        .try_fold(0.0, |sum, (cores, clock)| {
                            let cores = cores.as_u64()?;
                            let clock = clock.as_u64()?;
                            (cores == 0 || clock > 0).then_some(sum + cores as f64 * clock as f64)
                        })
                })
                .collect::<Option<Vec<_>>>()?;
            let total = weights.iter().sum::<f64>();
            (total > 0.0).then_some((ghs, weights, total))
        })();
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

        if let Some(summary) = summary {
            let hb_info = data.get(&DataField::Chips).and_then(|v| v.as_object());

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

                board.hashrate = summary_f64(summary, "MGHS", idx)
                    .filter(|value| value.is_finite() && *value >= 0.0)
                    .map(|rate| {
                        HashRate {
                            value: rate,
                            unit: HashRateUnit::GigaHash,
                            algo: self.device_info.algo,
                        }
                        .as_default_unit()
                    });

                board.board_temperature =
                    summary_f64(summary, "HBITemp", idx).map(Temperature::from_celsius);

                board.inlet_chip_temperature =
                    summary_f64(summary, "ITemp", idx).map(Temperature::from_celsius);

                board.outlet_chip_temperature =
                    summary_f64(summary, "HBOTemp", idx).map(Temperature::from_celsius);

                board.active = board.hashrate.as_ref().map(|h| h.value > 0.0);
                if hb_info.is_none() {
                    board.working_chips = match (board.active, board.expected_chips) {
                        (Some(true), Some(expected_chips)) => Some(expected_chips),
                        (Some(false), _) => Some(0),
                        _ => None,
                    };
                }

                let Some(hb_info) = hb_info else {
                    continue;
                };

                let key = format!("HB{idx}");
                let Some(board_info) = hb_info.get(&key) else {
                    continue;
                };

                let temps: Vec<f64> = board_info
                    .get("PVT_T0")
                    .and_then(Value::as_array)
                    .map(|array| array.iter().filter_map(Value::as_f64).collect())
                    .unwrap_or_default();

                let volts: Vec<f64> = board_info
                    .get("PVT_V0")
                    .and_then(Value::as_array)
                    .map(|array| array.iter().filter_map(Value::as_f64).collect())
                    .unwrap_or_default();

                let works: Vec<f64> = board_info
                    .get("MW0")
                    .and_then(Value::as_array)
                    .map(|array| array.iter().filter_map(Value::as_f64).collect())
                    .unwrap_or_default();

                board.chips = temps
                    .iter()
                    .zip(volts.iter())
                    .zip(works.iter())
                    .enumerate()
                    .map(|(pos, ((&temp, &volt), &work))| ChipData {
                        position: pos as u16,
                        temperature: Some(Temperature::from_celsius(temp)),
                        voltage: Some(Voltage::from_millivolts(volt)),
                        working: Some(work > 0.0),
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
            return hashboards;
        }

        let Some(hb_info) = stats.as_object() else {
            return hashboards;
        };
        let chip_info = data.get(&DataField::Chips).and_then(|v| v.as_object());

        fn array_f64(stats: &serde_json::Map<String, Value>, key: &str, idx: usize) -> Option<f64> {
            stats
                .get(key)
                .and_then(|v| v.as_array())
                .and_then(|arr| arr.get(idx))
                .and_then(|v| v.as_f64())
        }

        fn average_array_f64(stats: &serde_json::Map<String, Value>, key: &str) -> Option<f64> {
            let values = stats
                .get(key)
                .and_then(|v| v.as_array())?
                .iter()
                .filter_map(|v| v.as_f64())
                .collect::<Vec<_>>();

            if values.is_empty() {
                None
            } else {
                Some(values.iter().sum::<f64>() / values.len() as f64)
            }
        }

        for board in hashboards.iter_mut() {
            let idx = board.position as usize;

            board.hashrate = array_f64(hb_info, "MGHS", idx)
                .filter(|value| value.is_finite() && *value >= 0.0)
                .map(|r| {
                    HashRate {
                        value: r,
                        unit: HashRateUnit::GigaHash,
                        algo: self.device_info.algo,
                    }
                    .as_default_unit()
                });

            board.board_temperature =
                array_f64(hb_info, "MTavg", idx).map(Temperature::from_celsius);

            board.outlet_chip_temperature =
                array_f64(hb_info, "MTmax", idx).map(Temperature::from_celsius);

            board.inlet_chip_temperature =
                array_f64(hb_info, "ITemp", idx).map(Temperature::from_celsius);

            board.voltage = array_f64(hb_info, "MVavg", idx).map(Voltage::from_millivolts);

            board.frequency = average_array_f64(hb_info, &format!("SF{idx}"))
                .or_else(|| average_array_f64(hb_info, &format!("ATABD{idx}")))
                .or_else(|| hb_info.get("Freq").and_then(|v| v.as_f64()))
                .map(Frequency::from_megahertz);

            board.active = board.hashrate.as_ref().map(|h| h.value > 0.0);
            if chip_info.is_none() {
                board.working_chips = match (board.active, board.expected_chips) {
                    (Some(true), Some(expected_chips)) => Some(expected_chips),
                    (Some(false), _) => Some(0),
                    _ => None,
                };
            }

            if let Some(chip_info) = chip_info {
                let chip_temps: Vec<f64> = chip_info
                    .get(&format!("PVT_T{idx}"))
                    .and_then(|v| v.as_array())
                    .map(|arr| arr.iter().filter_map(|v| v.as_f64()).collect())
                    .unwrap_or_default();

                let chip_volts: Vec<f64> = chip_info
                    .get(&format!("PVT_V{idx}"))
                    .and_then(|v| v.as_array())
                    .map(|arr| arr.iter().filter_map(|v| v.as_f64()).collect())
                    .unwrap_or_default();

                let chip_works: Vec<f64> = chip_info
                    .get(&format!("MW{idx}"))
                    .and_then(|v| v.as_array())
                    .map(|arr| arr.iter().filter_map(|v| v.as_f64()).collect())
                    .unwrap_or_default();

                let max_len = chip_temps.len().max(chip_volts.len()).max(chip_works.len());

                for pos in 0..max_len {
                    let temp = chip_temps.get(pos).copied().unwrap_or(0.0);
                    let volt = chip_volts.get(pos).copied().unwrap_or(0.0);
                    let work = chip_works.get(pos).copied().unwrap_or(0.0);

                    if temp == 0.0 {
                        continue;
                    }

                    board.chips.push(ChipData {
                        position: pos as u16,
                        temperature: Some(Temperature::from_celsius(temp)),
                        voltage: Some(Voltage::from_millivolts(volt)),
                        working: Some(work > 0.0),
                        ..Default::default()
                    });
                }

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

impl GetHashrate for AvalonAMiner {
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

impl GetExpectedHashrate for AvalonAMiner {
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

impl GetFans for AvalonAMiner {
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

impl GetPsuFans for AvalonAMiner {}
impl GetPsus for AvalonAMiner {}

impl GetWattage for AvalonAMiner {
    fn parse_wattage(&self, data: &HashMap<DataField, Value>) -> Option<Power> {
        let wattage = data.get(&DataField::Wattage)?;
        if let Some(watts) = wattage.as_f64() {
            return Some(Power::from_watts(watts));
        }
        if let Some(watts) = wattage.get("WALLPOWER").and_then(Value::as_f64) {
            return Some(Power::from_watts(watts));
        }
        if let Some(ps) = wattage
            .get("ps")
            .or_else(|| wattage.get("PS"))
            .and_then(Value::as_array)
            .or_else(|| wattage.as_array())
        {
            for idx in [4_usize, 5] {
                if let Some(watts) = ps.get(idx).and_then(Value::as_f64)
                    && watts > 0.0
                {
                    return Some(Power::from_watts(watts));
                }
            }
        }
        wattage
            .as_array()
            .and_then(|ps| ps.get(4))
            .and_then(Value::as_f64)
            .map(Power::from_watts)
    }
}

impl GetTuningTarget for AvalonAMiner {
    fn parse_tuning_target(&self, data: &HashMap<DataField, Value>) -> Option<TuningTarget> {
        let target = data.get(&DataField::TuningTarget)?;
        if let Some(watts) = target.as_f64().map(Power::from_watts) {
            return Some(TuningTarget::Power(watts));
        }
        target
            .as_array()
            .and_then(|ps| ps.get(6))
            .and_then(Value::as_f64)
            .map(Power::from_watts)
            .map(TuningTarget::Power)
    }
}

impl GetScaledTuningTarget for AvalonAMiner {}
impl GetTuningCapabilities for AvalonAMiner {}
impl GetLightFlashing for AvalonAMiner {
    fn parse_light_flashing(&self, data: &HashMap<DataField, Value>) -> Option<bool> {
        data.extract::<bool>(DataField::LightFlashing)
    }
}

impl GetMessages for AvalonAMiner {}

impl GetUptime for AvalonAMiner {
    fn parse_uptime(&self, data: &HashMap<DataField, Value>) -> Option<Duration> {
        data.extract_map::<u64, _>(DataField::Uptime, Duration::from_secs)
    }
}

impl GetBestShare for AvalonAMiner {}
impl GetSessionBestShare for AvalonAMiner {
    fn parse_session_best_share(&self, data: &HashMap<DataField, Value>) -> Option<f64> {
        data.extract::<f64>(DataField::SessionBestShare)
    }
}

impl GetFluidTemperature for AvalonAMiner {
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
impl GetOperatingState for AvalonAMiner {}

impl GetDevFeeConnected for AvalonAMiner {
    // [unsupported(get_devfee_connected)]: Stock firmware has no developer-fee pool.
}

impl GetIsMining for AvalonAMiner {}

impl GetPools for AvalonAMiner {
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
impl SupportsScalingConfig for AvalonAMiner {
    // [unsupported(supports_scaling_config)]: No scaling command was verified on 1566HU, 1566HA, or 15Pro.
    fn supports_scaling_config(&self) -> bool {
        false
    }
}

#[async_trait]
impl UpgradeFirmware for AvalonAMiner {
    // [unsupported(supports_upgrade_firmware)]: Port 4028 has no firmware upload command.
    fn supports_upgrade_firmware(&self) -> bool {
        false
    }
}

impl HasDefaultAuth for AvalonAMiner {
    fn default_auth() -> MinerAuth {
        // Factory web login for the MM4v2 and 1566HA series. Nano3/Nano3s set
        // admin/admin in `new`, matching the Q command reference.
        MinerAuth::new("root", "root")
    }
}

impl HasAuth for AvalonAMiner {
    fn set_auth(&mut self, auth: MinerAuth) {
        self.auth = auth;
    }
}

impl Validate for AvalonAMiner {
    type Firmware = AvalonStockFirmware;
}

#[async_trait]
impl SupportsTuningConfig for AvalonAMiner {
    // [unsupported(supports_tuning_config)]: Q's workmode 0/1/2 was not verified on 1566HU, 1566HA, or 15Pro.
    fn supports_tuning_config(&self) -> bool {
        false
    }
}

#[async_trait]
impl SupportsFanConfig for AvalonAMiner {
    // [unsupported(supports_fan_config)]: No readable fan setpoint was verified on 1566HU, 1566HA, or 15Pro.
    fn supports_fan_config(&self) -> bool {
        false
    }
}

impl SupportsTemperatureConfig for AvalonAMiner {
    // [unsupported(supports_temperature_config)]: These firmwares report temperatures without a verified thermal-limit command.
}
impl GetTuningPercent for AvalonAMiner {}
impl SetHashboardsEnabled for AvalonAMiner {}

impl SetTuningPercent for AvalonAMiner {}

impl SupportsPresets for AvalonAMiner {}

#[cfg(test)]
mod tests {
    use asic_rs_core::data::board::MinerControlBoard;
    use asic_rs_core::test::api::MockAPIClient;
    use asic_rs_makes_avalon::models::AvalonMinerModel;
    use serde_json::json;

    use super::*;
    use crate::test::json::{AVALON_A_STATS_PARSED, PARSED_STATS_COMMAND, POOLS_COMMAND};

    #[tokio::test]
    async fn pools_include_session_relative_last_share_time() -> anyhow::Result<()> {
        let miner = AvalonAMiner::new(IpAddr::from([127, 0, 0, 1]), AvalonMinerModel::Avalon1566Ha);
        let results = HashMap::from([
            (
                MinerCommand::RPC {
                    command: "stats",
                    parameters: None,
                },
                Value::from_str(PARSED_STATS_COMMAND)?,
            ),
            (
                MinerCommand::RPC {
                    command: "pools",
                    parameters: None,
                },
                Value::from_str(POOLS_COMMAND)?,
            ),
        ]);
        let mock_api = MockAPIClient::new(results);
        let mut collector = DataCollector::new_with_client(&miner, &mock_api);
        let data = collector.collect(&[DataField::Pools]).await;
        let collected_at = asic_rs_core::util::unix_timestamp_secs();

        let pools = miner.parse_pools(&data);
        let last_share_time = pools[0].pools[0]
            .last_share_time
            .ok_or_else(|| anyhow::anyhow!("missing last share time"))?;

        assert!(last_share_time.abs_diff(collected_at - (37_819 - 31_279)) <= 1);
        Ok(())
    }

    #[tokio::test]
    async fn set_pools_rejects_empty() -> anyhow::Result<()> {
        let miner = AvalonAMiner::new(IpAddr::from([127, 0, 0, 1]), AvalonMinerModel::Avalon1566Hu);

        let Err(empty) = miner.set_pools_config(vec![]).await else {
            anyhow::bail!("expected an error for an empty pool config");
        };
        assert!(empty.to_string().contains("pool"));

        Ok(())
    }

    #[test]
    fn set_auth_replaces_factory_web_login() {
        let mut miner =
            AvalonAMiner::new(IpAddr::from([127, 0, 0, 1]), AvalonMinerModel::Avalon1566Hu);
        assert_eq!(miner.auth.username(), "root");
        assert_eq!(miner.auth.password(), "root");

        miner.set_auth(MinerAuth::new("root", "changed-secret"));
        assert_eq!(miner.auth.username(), "root");
        assert_eq!(miner.auth.password(), "changed-secret");
    }

    #[test]
    fn pool_write_follows_firmware_series() {
        let miner = |model| AvalonAMiner::new(IpAddr::from([127, 0, 0, 1]), model);
        let mm4 = [
            AvalonMinerModel::Avalon15,
            AvalonMinerModel::Avalon15Xp,
            AvalonMinerModel::Avalon1566,
            AvalonMinerModel::Avalon1566Hu,
            AvalonMinerModel::Avalon1566I,
            AvalonMinerModel::Avalon1566Hs,
            AvalonMinerModel::Avalon15xI,
        ];
        for model in mm4 {
            let miner = miner(model);
            assert!(!miner.setpool_is_top_level());
            assert!(!miner.setpool_rejects_blank_worker_password());
            assert_eq!(miner.auth.username(), "root");
        }

        let ha = miner(AvalonMinerModel::Avalon1566Ha);
        assert!(ha.setpool_is_top_level());
        assert!(ha.setpool_rejects_blank_worker_password());
        assert_eq!(ha.auth.username(), "root");

        for model in [
            AvalonMinerModel::AvalonNano3,
            AvalonMinerModel::AvalonNano3s,
        ] {
            let miner = miner(model);
            assert!(miner.setpool_is_top_level());
            assert!(!miner.setpool_rejects_blank_worker_password());
            assert_eq!(miner.auth.username(), "admin");
            assert_eq!(miner.auth.password(), "admin");
        }
    }

    #[test]
    fn live_a_model_reads_the_version_name() {
        assert_eq!(
            live_a_model("1566HU").unwrap(),
            AvalonMinerModel::Avalon1566Hu
        );
        assert_eq!(
            live_a_model("1566HA").unwrap(),
            AvalonMinerModel::Avalon1566Ha
        );
        assert_eq!(
            live_a_model("NANO3S").unwrap(),
            AvalonMinerModel::AvalonNano3s
        );
        assert!(live_a_model("Q").is_err());
        assert!(live_a_model("9999").is_err());
    }

    #[test]
    fn fault_light_follows_firmware_series() {
        let miner = |model| AvalonAMiner::new(IpAddr::from([127, 0, 0, 1]), model);
        for model in [
            AvalonMinerModel::Avalon15,
            AvalonMinerModel::Avalon15Xp,
            AvalonMinerModel::Avalon1566,
            AvalonMinerModel::Avalon1566Hu,
            AvalonMinerModel::Avalon1566Ha,
            AvalonMinerModel::Avalon1566I,
            AvalonMinerModel::Avalon1566Hs,
            AvalonMinerModel::Avalon15xI,
        ] {
            let miner = miner(model);
            assert!(miner.supports_set_fault_light());
            assert!(!miner.fault_light_uses_ledset());
        }

        for model in [
            AvalonMinerModel::AvalonNano3,
            AvalonMinerModel::AvalonNano3s,
        ] {
            let miner = miner(model);
            assert!(miner.supports_set_fault_light());
            assert!(miner.fault_light_uses_ledset());
        }
    }

    #[tokio::test]
    async fn set_pools_requires_web_login() -> anyhow::Result<()> {
        use asic_rs_core::config::pools::PoolConfig;

        let mut miner =
            AvalonAMiner::new(IpAddr::from([127, 0, 0, 1]), AvalonMinerModel::Avalon1566Hu);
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

    #[tokio::test]
    async fn set_pools_ha_rejects_empty_worker_password() -> anyhow::Result<()> {
        use asic_rs_core::config::pools::PoolConfig;

        let miner = AvalonAMiner::new(IpAddr::from([127, 0, 0, 1]), AvalonMinerModel::Avalon1566Ha);
        let Err(error) = miner
            .set_pools_config(vec![PoolGroupConfig {
                name: "default".to_string(),
                quota: 1,
                pools: vec![PoolConfig {
                    url: "stratum+tcp://192.0.2.1:3333".to_string().into(),
                    username: "worker".to_string(),
                    password: String::new(),
                }],
            }])
            .await
        else {
            anyhow::bail!("expected an empty 1566HA worker password to fail before connecting");
        };
        assert!(error.to_string().contains("empty"));
        Ok(())
    }

    #[tokio::test]
    async fn test_avalon_a_summary_format_hashboards() -> anyhow::Result<()> {
        let miner = AvalonAMiner::new(IpAddr::from([127, 0, 0, 1]), AvalonMinerModel::Avalon1566Ha);
        let mut results = HashMap::new();
        let stats_cmd = MinerCommand::RPC {
            command: "stats",
            parameters: None,
        };

        results.insert(stats_cmd, Value::from_str(PARSED_STATS_COMMAND)?);

        let mock_api = MockAPIClient::new(results);
        let mut collector = DataCollector::new_with_client(&miner, &mock_api);
        let data = collector
            .collect(&[DataField::Hashboards, DataField::Chips])
            .await;
        let hashboards = miner.parse_hashboards(&data);

        assert_eq!(hashboards.len(), 4);
        assert!(hashboards[0].hashrate.is_some());
        assert!(!hashboards[0].chips.is_empty());

        Ok(())
    }

    #[tokio::test]
    async fn test_avalon_a_summary_wattage_without_hashboards_field() -> anyhow::Result<()> {
        let miner = AvalonAMiner::new(IpAddr::from([127, 0, 0, 1]), AvalonMinerModel::Avalon1566Ha);
        let mut results = HashMap::new();
        let stats_cmd = MinerCommand::RPC {
            command: "stats",
            parameters: None,
        };

        results.insert(stats_cmd, Value::from_str(PARSED_STATS_COMMAND)?);

        let mock_api = MockAPIClient::new(results);
        let mut collector = DataCollector::new_with_client(&miner, &mock_api);
        let data = collector.collect(&[DataField::Wattage]).await;

        assert_eq!(miner.parse_wattage(&data), Some(Power::from_watts(2245.0)));

        Ok(())
    }

    #[tokio::test]
    async fn test_avalon_a_board_expected_hashrates() -> anyhow::Result<()> {
        let miner = AvalonAMiner::new(IpAddr::from([127, 0, 0, 1]), AvalonMinerModel::Avalon1566Hu);
        // Clock and core counts from the 1566HU-258 capture in PR #482.
        let stats = json!({
            "STATS": [{"MM ID0": {
                "GHSmm": 223769.25,
                "PLL0": [14596, 5189, 4820, 3363],
                "PLL1": [10247, 3960, 4835, 8926],
                "PLL2": [11765, 3086, 3634, 9483],
                "SF0": [309, 327, 348, 369],
                "SF1": [309, 327, 348, 369],
                "SF2": [309, 327, 348, 369]
            }}]
        });
        let mock_api = MockAPIClient::new(HashMap::from([(
            MinerCommand::RPC {
                command: "stats",
                parameters: None,
            },
            stats,
        )]));
        let mut collector = DataCollector::new_with_client(&miner, &mock_api);
        let mut data = collector.collect(&[DataField::Hashboards]).await;

        let boards = miner.parse_hashboards(&data);
        assert_eq!(boards.len(), 3);
        for (board, expected) in boards.iter().zip([73.00219004, 75.50013398, 75.26692598]) {
            let rate = board.expected_hashrate.as_ref().unwrap();
            assert_eq!(rate.unit, HashRateUnit::TeraHash);
            assert!((rate.value - expected).abs() < 1e-8);
        }

        data.get_mut(&DataField::Hashboards).unwrap()["SF0"] = json!([309, 327, 348]);
        let boards = miner.parse_hashboards(&data);
        assert!(boards.iter().all(|board| board.expected_hashrate.is_none()));
        Ok(())
    }

    #[tokio::test]
    async fn test_avalon_a() -> anyhow::Result<()> {
        let miner = AvalonAMiner::new(IpAddr::from([127, 0, 0, 1]), AvalonMinerModel::Avalon1246);
        let mut results = HashMap::new();
        let stats_cmd: MinerCommand = MinerCommand::RPC {
            command: "stats",
            parameters: None,
        };
        let version_cmd: MinerCommand = MinerCommand::RPC {
            command: "version",
            parameters: None,
        };

        results.insert(stats_cmd, Value::from_str(AVALON_A_STATS_PARSED)?);
        results.insert(
            version_cmd,
            json!({
                "STATUS": [{"STATUS": "S", "Msg": "CGMiner versions"}],
                "VERSION": [{
                    "API": "3.7",
                    "DNA": "02010000cbd2fd6d",
                    "HWTYPE": "MM4v2_X3",
                    "VERSION": "24102401_25462b2_9ddf522"
                }]
            }),
        );

        let mock_api = MockAPIClient::new(results);

        let mut collector = DataCollector::new_with_client(&miner, &mock_api);
        let data = collector.collect(&[DataField::Hashboards]).await;
        assert!(!data.contains_key(&DataField::Chips));
        let hashboards_without_chips = miner.parse_hashboards(&data);
        assert!(hashboards_without_chips[0].chips.is_empty());
        assert!(hashboards_without_chips[0].hashrate.is_some());
        let rate = hashboards_without_chips[0]
            .expected_hashrate
            .as_ref()
            .unwrap();
        assert_eq!(rate.unit, HashRateUnit::TeraHash);
        assert!((rate.value - 28.27607020).abs() < 1e-8);
        assert_eq!(hashboards_without_chips[0].working_chips, Some(120));

        let mut collector = DataCollector::new_with_client(&miner, &mock_api);
        let data = collector
            .collect(&[DataField::Hashboards, DataField::Chips])
            .await;
        let hashboards_with_chips = miner.parse_hashboards(&data);
        assert_eq!(hashboards_with_chips[0].chips.len(), 120);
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

        assert_eq!(miner_data.uptime, Some(Duration::from_secs(24684)));
        assert_eq!(
            miner_data.serial_number,
            Some("02010000cbd2fd6d".to_string())
        );
        assert_eq!(
            miner_data.control_board_version,
            Some(MinerControlBoard::known("MM4v2X3".to_string()))
        );
        assert_eq!(
            miner_data.expected_hashrate,
            Some(HashRate {
                value: 83.92304,
                unit: HashRateUnit::TeraHash,
                algo: HashAlgorithm::SHA256
            })
        );
        assert_eq!(miner_data.wattage, Some(Power::from_watts(3189.0)));
        assert_eq!(miner_data.fans.len(), 4);
        assert_eq!(miner_data.hashboards[0].chips.len(), 120);
        assert_eq!(
            miner_data.hashboards[0].outlet_chip_temperature,
            Some(Temperature::from_celsius(77.0))
        );
        assert_eq!(
            miner_data.hashboards[0].frequency,
            Some(Frequency::from_megahertz(502.0))
        );
        assert_eq!(
            miner_data.average_temperature,
            Some(Temperature::from_celsius(65.0))
        );

        Ok(())
    }

    #[test]
    fn power_limit_and_mining_restart_follow_live_firmware() {
        let ha = AvalonAMiner::new(IpAddr::from([127, 0, 0, 1]), AvalonMinerModel::Avalon1566Ha);
        let hu = AvalonAMiner::new(IpAddr::from([127, 0, 0, 1]), AvalonMinerModel::Avalon1566Hu);
        let pro = AvalonAMiner::new(IpAddr::from([127, 0, 0, 1]), AvalonMinerModel::Avalon15);

        assert!(ha.supports_set_power_limit());
        assert!(!hu.supports_set_power_limit());
        assert!(!pro.supports_set_power_limit());
        assert!(!ha.supports_restart_mining());
    }

    fn live_a_model(raw: &str) -> anyhow::Result<AvalonMinerModel> {
        let model = AvalonMinerModel::from_str(raw.trim())
            .unwrap_or_else(|_| AvalonMinerModel::Unknown(raw.to_string()));
        anyhow::ensure!(
            model.is_known() && !matches!(model, AvalonMinerModel::AvalonHomeQ),
            "AVALON_MODEL '{raw}' is not an A-series model. Use the name from version, such as 1566HU, 1566HA, 15PRO, or NANO3S. Q belongs to the avalon_q tests"
        );
        Ok(model)
    }

    fn live_miner(ack: &str) -> anyhow::Result<AvalonAMiner> {
        anyhow::ensure!(
            std::env::var(ack).as_deref() == Ok("1"),
            "Set {ack}=1 to acknowledge this live Avalon write"
        );
        let ip = std::env::var("MINER_IP")?;
        let raw = std::env::var("AVALON_MODEL")?;
        let mut miner = AvalonAMiner::new(ip.parse()?, live_a_model(&raw)?);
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
    #[ignore = "LIVE WRITE: turns the fault light on, then off; requires MINER_IP and AVALON_LIVE_LIGHT_ACK=1"]
    async fn set_fault_light_live_turns_on_then_off() -> anyhow::Result<()> {
        let miner = live_miner("AVALON_LIVE_LIGHT_ACK")?;
        assert!(miner.supports_set_fault_light());
        assert!(miner.set_fault_light(true).await?);
        assert!(miner.set_fault_light(false).await?);
        Ok(())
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
