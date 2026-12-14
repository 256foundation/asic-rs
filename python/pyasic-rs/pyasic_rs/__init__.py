"""Python bindings for the asic-rs miner management library.

The package exposes the same high-level concepts as the Rust crate:
`MinerFactory` discovers miners, `Miner` gathers telemetry and performs
supported controls, and `pyasic_rs.data` / `pyasic_rs.config` provide shared
Pydantic-compatible models.
"""

from .asic_rs import configure_firmware_cache
from .config import (
    FanConfig,
    FanMode,
    Pool,
    PoolGroup,
    PoolConfig,
    PoolGroupConfig,
    ScalingConfig,
    TimezoneConfig,
    TuningConfig,
)
from .factory import MinerFactory
from .listener import MinerListener
from .miner import Miner, MinerCommand
from .data import OperatingState, TuningTarget

__all__ = [
    "FanConfig",
    "FanMode",
    "Miner",
    "MinerCommand",
    "MinerFactory",
    "MinerListener",
    "Pool",
    "PoolGroup",
    "PoolConfig",
    "PoolGroupConfig",
    "ScalingConfig",
    "TimezoneConfig",
    "TuningConfig",
    "TuningTarget",
    "OperatingState",
    "configure_firmware_cache",
]
