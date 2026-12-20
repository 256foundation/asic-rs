use std::net::IpAddr;

use asic_rs_core::traits::miner::Miner;

use crate::firmware::MujinaCompatibleModel;

pub mod v0;

pub use v0::MujinaV0;

/// Builds the backend for a Mujina miner. Mujina serves only API v0 for
/// now, so the version does not pick a backend yet.
pub(crate) fn new_miner(
    ip: IpAddr,
    model: MujinaCompatibleModel,
    _version: Option<semver::Version>,
) -> Box<dyn Miner> {
    Box::new(MujinaV0::new(ip, model))
}
