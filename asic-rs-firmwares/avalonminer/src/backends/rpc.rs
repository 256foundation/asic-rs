use std::{collections::HashMap, net::IpAddr, sync::LazyLock};

use anyhow;
use asic_rs_core::{
    data::command::{MinerCommand, RPCCommandStatus},
    errors::RPCError,
    traits::miner::{APIClient, RPCAPIClient},
    util::{DEFAULT_RPC_TIMEOUT, connect_tcp_stream, read_stream_response, write_all_with_timeout},
};
use async_trait::async_trait;
use regex::Regex;
use serde_json::{Value, json};

static STATS_RE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(\w+)\[([^]]+)]").ok());
static NESTED_STATS_RE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"'([^']+)':\{([^}]*)}").ok());

/// Escape raw control characters that appear inside JSON strings.
/// Characters outside strings are left alone, except a trailing NUL from cgminer.
fn escape_controls_inside_json_strings(response: &str) -> String {
    let mut escaped = String::with_capacity(response.len());
    let mut chars = response.chars().peekable();
    let mut in_string = false;
    while let Some(ch) = chars.next() {
        if !in_string {
            if ch == '"' {
                in_string = true;
            }
            if ch != '\0' {
                escaped.push(ch);
            }
            continue;
        }

        match ch {
            '\\' => {
                escaped.push('\\');
                if let Some(next) = chars.next() {
                    escaped.push(next);
                }
            }
            '"' => {
                in_string = false;
                escaped.push('"');
            }
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            control if (control as u32) < 0x20 => {
                escaped.push_str(&format!("\\u{:04x}", control as u32));
            }
            other => escaped.push(other),
        }
    }
    escaped
}

#[derive(Debug)]
pub struct AvalonMinerRPCAPI {
    ip: IpAddr,
    port: u16,
}

impl AvalonMinerRPCAPI {
    pub fn new(ip: IpAddr) -> Self {
        Self { ip, port: 4028 }
    }

    fn parse_rpc_result(&self, response: &str) -> anyhow::Result<Value> {
        // setpool's Msg is a multi-line note. The miner puts raw newlines inside
        // the JSON string, which serde_json rejects before we can read the result.
        let response = escape_controls_inside_json_strings(response);
        let mut val: Value = serde_json::from_str(&response)?;

        let status_array = val
            .get("STATUS")
            .and_then(|v| v.as_array())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid STATUS array"))?;

        if status_array.is_empty() {
            anyhow::bail!("Empty STATUS array");
        }

        let status_str = status_array[0]
            .get("STATUS")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing STATUS field"))?;

        let message = status_array[0].get("Msg").and_then(|v| v.as_str());
        let status = RPCCommandStatus::from_str(status_str, message);

        status.into_result().map_err(|e| anyhow::anyhow!(e))?;

        if let Some(stats_arr) = val["STATS"].as_array_mut() {
            for item in stats_arr {
                // MM ID0:Summary
                if let Some(s) = item["MM ID0:Summary"].as_str() {
                    let parsed = self.parse_nested_stats(s);
                    item["MM ID0:Summary"] = json!(parsed);
                }

                // HBinfo
                if let Some(s) = item["HBinfo"].as_str() {
                    let parsed = self.parse_nested_stats(s);
                    item["HBinfo"] = json!(parsed);
                }

                if let Some(s) = item["MM ID0"].as_str() {
                    let parsed = self.parse_stats(s);
                    item["MM ID0"] = json!(parsed);
                }
            }
        }

        Ok(val)
    }

    fn convert_value(&self, val: &str, key: &str) -> Value {
        let val = val.trim();

        if key == "SYSTEMSTATU" {
            return Value::String(val.to_string());
        }

        if val.contains(' ') {
            let parts = val.split_whitespace();
            let mut result = Vec::new();
            for part in parts {
                if part.chars().all(|c| c.is_ascii_digit()) {
                    // all digits → int
                    if let Ok(i) = part.parse::<i64>() {
                        result.push(Value::Number(i.into()));
                        continue;
                    }
                }
                // else try float
                if let Ok(f) = part.parse::<f64>() {
                    result.push(json!(f));
                } else {
                    result.push(Value::String(part.to_string()));
                }
            }
            Value::Array(result)
        } else if val.chars().all(|c| c.is_ascii_digit()) {
            if let Ok(i) = val.parse::<i64>() {
                Value::Number(i.into())
            } else {
                Value::String(val.to_string())
            }
        } else if let Ok(f) = val.parse::<f64>() {
            json!(f)
        } else {
            Value::String(val.to_string())
        }
    }

    fn parse_stats(&self, stats: &str) -> HashMap<String, Value> {
        let mut stats_dict = HashMap::new();
        let Some(re) = STATS_RE.as_ref() else {
            return stats_dict;
        };

        for cap in re.captures_iter(stats) {
            let key = cap[1].to_string();
            let value_str = &cap[2];

            let parsed_value = self.convert_value(value_str, &key);
            stats_dict.insert(key, parsed_value);
        }

        stats_dict
    }

    fn parse_nested_stats(&self, stats: &str) -> HashMap<String, HashMap<String, Value>> {
        let mut outer = HashMap::new();
        let Some(re) = NESTED_STATS_RE.as_ref() else {
            return outer;
        };

        for cap in re.captures_iter(stats) {
            let section = cap[1].to_string();
            let inner_str = &cap[2];
            let inner_map = self.parse_stats(inner_str);
            outer.insert(section, inner_map);
        }
        outer
    }
}

#[async_trait]
impl RPCAPIClient for AvalonMinerRPCAPI {
    async fn send_command(
        &self,
        command: &str,
        _privileged: bool,
        param: Option<Value>,
    ) -> anyhow::Result<Value> {
        let cmd = match param {
            Some(params) => {
                let parameter = if let Some(arr) = params.as_array() {
                    Value::String(
                        arr.iter()
                            .filter_map(|v| v.as_str())
                            .collect::<Vec<_>>()
                            .join(","),
                    )
                } else {
                    params
                };
                json!({
                    "command": command,
                    "parameter": parameter
                })
            }
            None => json!({
                "command": command
            }),
        };

        let mut stream = connect_tcp_stream((self.ip, self.port), DEFAULT_RPC_TIMEOUT)
            .await
            .map_err(|_| RPCError::ConnectionFailed)?;

        let json_str = cmd.to_string();
        write_all_with_timeout(&mut stream, json_str.as_bytes(), DEFAULT_RPC_TIMEOUT).await?;

        let response = read_stream_response(&mut stream, DEFAULT_RPC_TIMEOUT).await?;

        if response.is_empty() {
            anyhow::bail!("No data received from miner");
        }

        if response == "Socket connect failed: Connection refused" {
            anyhow::bail!("Miner connection refused");
        }

        self.parse_rpc_result(&response)
    }
}

#[async_trait]
impl APIClient for AvalonMinerRPCAPI {
    async fn get_api_result(&self, command: &MinerCommand<&'_ str>) -> anyhow::Result<Value> {
        match command {
            MinerCommand::RPC {
                command,
                parameters,
            } => self
                .send_command(command, false, parameters.clone())
                .await
                .map_err(|e| anyhow::anyhow!(e.to_string())),
            _ => Err(anyhow::anyhow!("Cannot send non RPC command to RPC API")),
        }
    }
}

#[cfg(test)]
mod parse_rpc_result_nested_tests {
    use std::net::{IpAddr, Ipv4Addr};

    use super::*;
    use crate::test::json::{STATS_COMMAND, VERSION_COMMAND};

    fn test_rpc() -> AvalonMinerRPCAPI {
        AvalonMinerRPCAPI::new(IpAddr::V4(Ipv4Addr::LOCALHOST))
    }

    #[test]
    fn setpool_message_with_raw_newlines_parses() {
        let raw = "{\"STATUS\":[{\"Code\":133,\"Msg\":\"Pool set info:\npool 0 success set to stratum+tcp://10.100.106.101:4444\nworker is avalonaging\nPlease reboot miner to make config work.\n\",\"STATUS\":\"S\",\"When\":1}],\"id\":1}\0";
        let value = test_rpc().parse_rpc_result(raw).unwrap();
        let message = value["STATUS"][0]["Msg"].as_str().unwrap();
        assert!(message.contains("success set to"));
        assert!(message.contains('\n'));
    }

    #[test]
    fn ascset_setpool_info_status_with_raw_newlines_parses() {
        // 1566HU-258 returns STATUS I / Code 118, including a blank worker password.
        let raw = "{\"STATUS\":[{\"Code\":118,\"Msg\":\"ASC 0 set info:\npool 0 success set to stratum+tcp://192.0.2.1:3333\nworker is worker.001\nworkerpassword is\nPlease reboot miner to make config work.\n\",\"STATUS\":\"I\",\"When\":1,\"Description\":\"cgminer 4.11.1\"}],\"id\":1}\0";
        let value = test_rpc().parse_rpc_result(raw).unwrap();
        let message = value["STATUS"][0]["Msg"].as_str().unwrap();
        assert!(message.contains("success set to"));
        assert!(message.contains("Please reboot miner to make config work."));
        assert!(message.contains('\n'));
    }

    #[tokio::test]
    async fn avalon_15xp_hardware_and_telemetry() -> anyhow::Result<()> {
        use crate::backends::avalon_a::AvalonAMiner;
        use asic_rs_core::{
            data::{
                collector::{DataCollector, DataField},
                miner::TuningTarget,
            },
            test::api::MockAPIClient,
            traits::miner::*,
        };
        use asic_rs_makes_avalon::models::AvalonMinerModel;
        use measurements::Power;

        let stats =
            test_rpc().parse_rpc_result(include_str!("../test/json/avalon_15xp_stats.json"))?;
        let expected_watts = stats["STATS"][0]["MM ID0"]["WALLPOWER"].as_f64().unwrap();
        let expected_target = stats["STATS"][0]["MM ID0"]["MPO"].as_f64().unwrap();
        let miner = AvalonAMiner::new(
            IpAddr::V4(Ipv4Addr::LOCALHOST),
            AvalonMinerModel::Avalon15Xp,
        );
        let mock = MockAPIClient::new(HashMap::from([
            (
                MinerCommand::RPC {
                    command: "stats",
                    parameters: None,
                },
                stats,
            ),
            (
                MinerCommand::RPC {
                    command: "summary",
                    parameters: None,
                },
                json!({"SUMMARY": [{"Best Share": 11075107045_u64}]}),
            ),
        ]));
        let mut collector = DataCollector::new_with_client(&miner, &mock);
        let data = collector
            .collect(&[
                DataField::Hashboards,
                DataField::Chips,
                DataField::Fans,
                DataField::Wattage,
                DataField::TuningTarget,
                DataField::SessionBestShare,
            ])
            .await;
        let boards = miner.parse_hashboards(&data);
        assert_eq!(boards.len(), 3);
        for board in &boards {
            assert_eq!(board.expected_chips, Some(160));
            assert_eq!(board.working_chips, Some(160));
            assert_eq!(board.chips.len(), 160);
            assert_eq!(board.active, Some(true));
            assert!(board.hashrate.is_some());
            assert!(board.voltage.is_some());
            assert!(board.frequency.is_some());
            assert!(
                board
                    .chips
                    .iter()
                    .all(|chip| chip.temperature.is_some() && chip.voltage.is_some())
            );
        }
        assert_eq!(miner.parse_fans(&data).len(), 2);
        assert_eq!(
            miner.parse_wattage(&data),
            Some(Power::from_watts(expected_watts))
        );
        assert_eq!(
            miner.parse_tuning_target(&data),
            Some(TuningTarget::Power(Power::from_watts(expected_target)))
        );
        assert_eq!(miner.parse_session_best_share(&data), Some(11075107045.0));
        Ok(())
    }

    #[test]
    fn parses_full_cgminer_response() {
        let val = test_rpc().parse_rpc_result(STATS_COMMAND).unwrap();
        assert_eq!(val.pointer("/STATUS/0/STATUS"), Some(&json!("S")));

        assert_eq!(
            val.pointer("/STATS/0/MM ID0:Summary/STATS/GHSmm"),
            Some(&json!(55032.79))
        );
        assert_eq!(
            val.pointer("/STATS/0/MM ID0:Summary/STATS/Freq"),
            Some(&json!(282.86))
        );

        assert_eq!(
            val.pointer("/STATS/0/HBinfo/HB0/PVT_T0/0"),
            Some(&json!(58))
        );
        assert_eq!(val.pointer("/STATS/0/HBinfo/HB0/MW0/1"), Some(&json!(664)));

        assert_eq!(val.pointer("/STATS/1/ID"), Some(&json!("POOL0")));

        assert_eq!(
            val.pointer("/STATS/0/MM ID0:Summary/STATS/BVer"),
            Some(&json!("25052801_14a19a2"))
        );
    }

    #[test]
    fn hbinfo_realistic_long_string() {
        let long = "'HB0':{PVT_T0[58 59 60] MW0[100 200]} 'HB1':{PVT_T0[99 98] MW0[300 400]}";
        let resp = format!(
            r#"
            {{
              "STATUS":[{{"STATUS":"S","Msg":"ok"}}],
              "STATS":[{{"HBinfo":"{long}"}}]
            }}"#
        );
        let val = test_rpc().parse_rpc_result(&resp).unwrap();
        assert_eq!(
            val.pointer("/STATS/0/HBinfo/HB0/PVT_T0/2"),
            Some(&json!(60))
        );
        assert_eq!(val.pointer("/STATS/0/HBinfo/HB0/MW0/1"), Some(&json!(200)));
    }

    #[test]
    fn hbinfo_empty_block_is_ok() {
        let resp = r#"
        {
          "STATUS":[{"STATUS":"S","Msg":"ok"}],
          "STATS":[{
            "HBinfo":"'HB0':{}"
          }]
        }"#;
        let val = test_rpc().parse_rpc_result(resp).unwrap();
        assert_eq!(val.pointer("/STATS/0/HBinfo/HB0"), Some(&json!({})));
    }

    #[test]
    fn version_command_returns_version() {
        let val = test_rpc().parse_rpc_result(VERSION_COMMAND).unwrap();

        assert_eq!(val.pointer("/VERSION/0/API"), Some(&json!("3.7")));
    }
}
