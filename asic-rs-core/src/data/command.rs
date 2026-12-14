use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::errors::RPCError;

/// Command sent during miner discovery. Carries an explicit port so non-standard
/// deployments can probe on remapped ports without changing global defaults.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DiscoveryCommand {
    RPC { command: &'static str, port: u16 },
    Web { command: &'static str, port: u16 },
}

/// Command routed through a miner's firmware API.
///
/// Telemetry commands use static names by default. On-demand callers can borrow
/// a runtime string instead, while caches can own the command name.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MinerCommand<S = &'static str> {
    RPC {
        command: S,
        parameters: Option<Value>,
    },
    GRPC {
        command: S,
    },
    WebAPI {
        command: S,
        parameters: Option<Value>,
    },
    GraphQL {
        command: S,
    },
    SSH {
        command: S,
    },
}

impl MinerCommand<&str> {
    pub(crate) fn into_owned(self) -> MinerCommand<String> {
        match self {
            Self::RPC {
                command,
                parameters,
            } => MinerCommand::RPC {
                command: command.to_owned(),
                parameters,
            },
            Self::GRPC { command } => MinerCommand::GRPC {
                command: command.to_owned(),
            },
            Self::WebAPI {
                command,
                parameters,
            } => MinerCommand::WebAPI {
                command: command.to_owned(),
                parameters,
            },
            Self::GraphQL { command } => MinerCommand::GraphQL {
                command: command.to_owned(),
            },
            Self::SSH { command } => MinerCommand::SSH {
                command: command.to_owned(),
            },
        }
    }
}

#[derive(Debug)]
pub enum RPCCommandStatus {
    Success,
    Information,
    Error(String),
    Unknown,
}

impl RPCCommandStatus {
    pub fn into_result(self) -> Result<(), RPCError> {
        match self {
            RPCCommandStatus::Success => Ok(()),
            RPCCommandStatus::Information => Ok(()),
            RPCCommandStatus::Error(msg) => Err(RPCError::StatusCheckFailed(msg)),
            RPCCommandStatus::Unknown => {
                Err(RPCError::StatusCheckFailed(String::from("Unknown status")))
            }
        }
    }

    pub fn from_str(response: &str, message: Option<&str>) -> Self {
        match response {
            "S" => RPCCommandStatus::Success,
            "I" => RPCCommandStatus::Information,
            "E" => RPCCommandStatus::Error(message.unwrap_or("Unknown error").to_string()),
            _ => RPCCommandStatus::Unknown,
        }
    }
}
