use asic_rs_core::{data::command::MinerCommand, traits::miner::Miner};
use pyo3::{
    exceptions::{PyRuntimeError, PyValueError},
    prelude::*,
};
use serde_json::Value;

#[derive(Clone, PartialEq)]
pub(crate) struct JsonValue(Value);

impl<'a, 'py> FromPyObject<'a, 'py> for JsonValue {
    type Error = PyErr;

    const INPUT_TYPE: pyo3::inspect::PyStaticExpr = pyo3::type_hint_identifier!("typing", "Any");

    fn extract(obj: Borrowed<'a, 'py, PyAny>) -> PyResult<Self> {
        let json: String = obj
            .py()
            .import("json")?
            .call_method1("dumps", (obj,))?
            .extract()?;
        serde_json::from_str(&json)
            .map(Self)
            .map_err(|error| PyValueError::new_err(error.to_string()))
    }
}

impl<'py> IntoPyObject<'py> for JsonValue {
    type Target = PyAny;
    type Output = Bound<'py, PyAny>;
    type Error = PyErr;

    const OUTPUT_TYPE: pyo3::inspect::PyStaticExpr = pyo3::type_hint_identifier!("typing", "Any");

    fn into_pyobject(self, py: Python<'py>) -> PyResult<Self::Output> {
        py.import("json")?
            .call_method1("loads", (self.0.to_string(),))
    }
}

/// A firmware-specific command to pass to `Miner.send_command`.
#[pyclass(
    name = "MinerCommand",
    module = "asic_rs",
    frozen,
    eq,
    skip_from_py_object
)]
#[derive(Clone, PartialEq)]
pub(crate) enum PyMinerCommand {
    #[pyo3(name = "RPC", constructor = (command, parameters=None))]
    Rpc {
        command: String,
        parameters: Option<JsonValue>,
    },
    #[pyo3(name = "GRPC")]
    Grpc {
        command: String,
    },
    #[pyo3(constructor = (command, parameters=None))]
    WebAPI {
        command: String,
        parameters: Option<JsonValue>,
    },
    GraphQL {
        command: String,
    },
    #[pyo3(name = "SSH")]
    Ssh {
        command: String,
    },
}

impl PyMinerCommand {
    pub(crate) async fn send(mut self, miner: &dyn Miner) -> PyResult<JsonValue> {
        let command = match &mut self {
            Self::Rpc {
                command,
                parameters,
            } => MinerCommand::RPC {
                command: command.as_str(),
                parameters: parameters.take().map(|value| value.0),
            },
            Self::WebAPI {
                command,
                parameters,
            } => MinerCommand::WebAPI {
                command: command.as_str(),
                parameters: parameters.take().map(|value| value.0),
            },
            Self::GraphQL { command } => MinerCommand::GraphQL {
                command: command.as_str(),
            },
            Self::Grpc { command } => MinerCommand::GRPC {
                command: command.as_str(),
            },
            Self::Ssh { command } => MinerCommand::SSH {
                command: command.as_str(),
            },
        };
        miner
            .get_api_result(&command)
            .await
            .map(JsonValue)
            .map_err(|error| PyRuntimeError::new_err(error.to_string()))
    }
}
