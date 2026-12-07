use std::net::IpAddr;

use asic_rs_core::traits::{
    miner::{Miner, MinerConstructor, Validate},
    model::MinerModel,
};
use v1::NerdAxeV1;
use v1_0_37::NerdAxeV1037;

pub mod v1;
pub mod v1_0_37;

pub struct NerdAxe;

impl MinerConstructor for NerdAxe {
    #[allow(clippy::new_ret_no_self)]
    fn new(ip: IpAddr, model: impl MinerModel, version: Option<semver::Version>) -> Box<dyn Miner> {
        if NerdAxeV1037::validate(version.as_ref()) {
            Box::new(NerdAxeV1037::new(ip, model))
        } else {
            Box::new(NerdAxeV1::new(ip, model))
        }
    }
}

#[cfg(test)]
mod tests {
    use asic_rs_makes_nerdaxe::models::NerdAxeModel;
    use semver::Version;

    use super::*;

    #[test]
    fn stratum_v2_support_follows_firmware_version() {
        let ip = IpAddr::from([127, 0, 0, 1]);
        for (version, expected) in [
            (None, false),
            (Some("1.0.36"), false),
            (Some("1.0.37"), true),
            (Some("1.0.37+5-LTS"), true),
            (Some("1.1.0"), true),
            (Some("2.1.5"), false),
        ] {
            let parsed = version.map(|v| Version::parse(v).unwrap());
            let miner = NerdAxe::new(ip, NerdAxeModel::NerdQAxe, parsed);
            assert_eq!(miner.supports_stratum_v2(), expected, "{version:?}");
            assert_eq!(miner.supports_pools_config(), expected, "{version:?}");
        }
    }
}
