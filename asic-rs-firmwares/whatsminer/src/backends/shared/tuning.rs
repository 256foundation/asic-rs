use asic_rs_core::data::miner::{MiningMode, TuningTarget};
use measurements::Power;

/// The firmware reports a power limit of 0 or i32::MAX when none is set, which
/// leaves the miner in Normal mode.
pub(in crate::backends) fn power_limit_target(watts: f64) -> TuningTarget {
    if watts > 0.0 && watts < f64::from(i32::MAX) {
        TuningTarget::Power(Power::from_watts(watts))
    } else {
        TuningTarget::MiningMode(MiningMode::Normal)
    }
}
