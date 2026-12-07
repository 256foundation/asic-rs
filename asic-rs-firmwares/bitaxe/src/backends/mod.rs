use std::net::IpAddr;

use asic_rs_core::traits::{
    miner::{Miner, MinerConstructor, Validate},
    model::MinerModel,
};
pub use v2_0_0::Bitaxe200;
pub use v2_9_0::Bitaxe290;
pub use v2_14_0::Bitaxe2140;
pub use v2_15_0::Bitaxe2150;

mod releases;
pub mod v2_0_0;
pub mod v2_14_0;
pub mod v2_15_0;
pub mod v2_9_0;

pub struct Bitaxe;

impl MinerConstructor for Bitaxe {
    #[allow(clippy::new_ret_no_self)]
    #[allow(clippy::if_same_then_else)]
    fn new(ip: IpAddr, model: impl MinerModel, version: Option<semver::Version>) -> Box<dyn Miner> {
        if Bitaxe200::validate(version.as_ref()) {
            Box::new(Bitaxe200::new(ip, model))
        } else if Bitaxe290::validate(version.as_ref()) {
            Box::new(Bitaxe290::new(ip, model))
        } else if Bitaxe2140::validate(version.as_ref()) {
            Box::new(Bitaxe2140::new(ip, model))
        } else if Bitaxe2150::validate(version.as_ref()) {
            Box::new(Bitaxe2150::new(ip, model))
        } else {
            Box::new(Bitaxe290::new(ip, model))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use asic_rs_makes_bitaxe::models::BitaxeModel;
    use semver::Version;

    #[test]
    fn stratum_v2_support_follows_firmware_version() {
        let ip = IpAddr::from([127, 0, 0, 1]);
        for (version, expected) in [
            (None, false),
            (Some("v2.0.0"), false),
            (Some("v2.13.0"), false),
            (Some("v2.14.0-b3"), false),
            (Some("v2.14.0"), true),
            (Some("v2.14.2"), true),
            (Some("v2.15.0-beta.1"), true),
            (Some("v2.15.0"), true),
        ] {
            let parsed = version.map(|v| Version::parse(v.trim_start_matches('v')).unwrap());
            let miner = Bitaxe::new(ip, BitaxeModel::Supra, parsed);
            assert_eq!(miner.supports_stratum_v2(), expected, "{version:?}");
            assert_eq!(miner.supports_pools_config(), expected, "{version:?}");
        }
    }
}
