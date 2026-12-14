use pyo3::prelude::*;

mod command;
mod factory;
mod listener;
mod miner;
mod typing;

#[pymodule(module = "pyasic_rs.asic_rs")]
mod asic_rs {
    use asic_rs_core::data::firmware::FirmwareCacheConfig;
    use pyo3::exceptions::PyRuntimeError;
    use pyo3::prelude::*;

    use super::miner::FirmwarePath;

    #[pymodule_init]
    fn init(_m: &Bound<'_, PyModule>) -> PyResult<()> {
        pyo3_log::init();
        Ok(())
    }

    /// Set the process-wide firmware cache settings before the first download.
    /// Use `None` for an in-memory cache or the default size of 512 MiB.
    #[pyfunction]
    #[pyo3(signature = (directory=None, max_bytes=None))]
    fn configure_firmware_cache(
        directory: Option<FirmwarePath>,
        max_bytes: Option<u64>,
    ) -> PyResult<()> {
        let mut config = FirmwareCacheConfig {
            directory: directory.map(|path| path.0),
            ..FirmwareCacheConfig::default()
        };
        if let Some(max_bytes) = max_bytes {
            config.max_bytes = max_bytes;
        }
        asic_rs_core::data::firmware::configure_firmware_cache(config)
            .map_err(|error| PyRuntimeError::new_err(error.to_string()))
    }

    #[pymodule_export]
    use asic_rs_core::data::collector::{DataField, FieldCollectionStatus};
    #[pymodule_export]
    use asic_rs_core::data::device::HashAlgorithm;
    #[pymodule_export]
    use asic_rs_core::data::hashrate::{HashRate, HashRateUnit};
    #[pymodule_export]
    use asic_rs_core::data::miner::MiningMode;

    #[pymodule_export]
    use super::command::PyMinerCommand as MinerCommand;
    #[pymodule_export]
    use super::factory::MinerFactory;
    #[pymodule_export]
    use super::listener::MinerListener;
    #[pymodule_export]
    use super::miner::Miner;
    #[pymodule_export]
    use asic_rs_core::config::{
        fan::{FanConfig, FanMode},
        pools::{PoolConfig as Pool, PoolGroupConfig as PoolGroup},
        preset::PresetInfo,
        scaling::ScalingConfig,
        temperature::TemperatureConfig,
        timezone::TimezoneConfig,
        tuning::TuningConfig,
    };
    #[pymodule_export]
    use asic_rs_core::data::{
        board::{BoardData, ChipData, MinerControlBoard},
        capabilities::{
            HashRateTuningCapabilities, PowerTuningCapabilities, PresetTuningCapabilities,
            TuningCapabilities,
        },
        device::{DeviceInfo, MinerHardware},
        fan::FanData,
        firmware::{
            FirmwareImage, FirmwareStats, PyFirmwareUpdate as FirmwareUpdate, RestoreStockOsResult,
        },
        message::{MessageSeverity, MinerComponent, MinerMessage},
        miner::{CheckedMinerData, MinerData, PyTuningTarget as TuningTarget},
        operating_state::OperatingState,
        pool::{PoolData, PoolGroupData, PoolScheme, PoolURL},
        psu::PsuData,
    };
}
