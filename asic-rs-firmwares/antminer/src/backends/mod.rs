mod releases;
pub mod v2018;
pub mod v2020;
pub mod v2023_07;

use std::net::IpAddr;

use asic_rs_core::traits::{
    miner::{Miner, MinerConstructor, Validate},
    model::MinerModel,
};
use serde_json::Value;
use v2018::AntMinerV2018;
use v2020::AntMinerV2020;
use v2023_07::AntMinerV202307;

pub struct AntMiner;

fn blink_response_matches(response: &Value, fault: bool) -> bool {
    matches!(
        (fault, response.get("code").and_then(Value::as_str)),
        (true, Some("B000")) | (false, Some("B100"))
    )
}

fn use_legacy_backend(model: &impl MinerModel, version: Option<&semver::Version>) -> bool {
    AntMinerV2018::validate(version)
        && matches!(model.to_string().as_str(), "Z11j" | "Z15" | "Z15j" | "Z15e")
}

impl MinerConstructor for AntMiner {
    #[allow(clippy::new_ret_no_self)]
    #[allow(clippy::if_same_then_else)]
    fn new(ip: IpAddr, model: impl MinerModel, version: Option<semver::Version>) -> Box<dyn Miner> {
        if use_legacy_backend(&model, version.as_ref()) {
            Box::new(AntMinerV2018::new(ip, model))
        } else if AntMinerV2020::validate(version.as_ref()) {
            Box::new(AntMinerV2020::new(ip, model))
        } else if AntMinerV202307::validate(version.as_ref()) {
            Box::new(AntMinerV202307::new(ip, model))
        } else {
            Box::new(AntMinerV202307::new(ip, model))
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use asic_rs_core::{
        data::{collector::DataField, command::MinerCommand},
        traits::miner::{GetMinerData, GetSessionBestShare, MinerConstructor, Validate},
    };
    use semver::Version;

    use asic_rs_makes_antminer::models::AntMinerModel;

    use super::{
        AntMiner, AntMinerV2018, AntMinerV2020, AntMinerV202307, blink_response_matches,
        use_legacy_backend,
    };
    use serde_json::json;

    #[test]
    fn legacy_backend_accepts_build_dates_through_january_12_2021() {
        for version in [
            Version::new(2017, 12, 31),
            Version::new(2018, 1, 1),
            Version::new(2019, 8, 26),
            Version::new(2020, 7, 3),
            Version::new(2020, 12, 14),
            Version::new(2020, 12, 31),
            Version::new(2021, 1, 1),
            Version::new(2021, 1, 11),
            Version::new(2021, 1, 12),
        ] {
            assert!(AntMinerV2018::validate(Some(&version)));
        }

        assert!(!AntMinerV2018::validate(Some(&Version::new(2021, 1, 13))));
        assert!(!AntMinerV2018::validate(None));
    }

    #[test]
    fn json_backend_accepts_all_routed_build_dates_through_june_2023() {
        assert!(AntMinerV2020::validate(Some(&Version::new(2020, 7, 3))));
        assert!(AntMinerV2020::validate(Some(&Version::new(2020, 12, 31))));
        assert!(AntMinerV2020::validate(Some(&Version::new(2021, 1, 1))));
        assert!(AntMinerV2020::validate(Some(&Version::new(2023, 6, 30))));
        assert!(!AntMinerV2020::validate(Some(&Version::new(2023, 7, 1))));
        assert!(!AntMinerV2020::validate(None));
    }

    #[test]
    fn only_legacy_models_use_form_backend_on_2020_builds() {
        let version = Version::new(2020, 7, 3);
        for model in [
            AntMinerModel::Z11j,
            AntMinerModel::Z15,
            AntMinerModel::Z15j,
            AntMinerModel::Z15e,
        ] {
            assert!(use_legacy_backend(&model, Some(&version)), "{model}");
            let miner = AntMiner::new([127, 0, 0, 1].into(), model, Some(version.clone()));
            assert!(matches!(
                miner.get_locations(DataField::Uptime)[0].0,
                MinerCommand::WebAPI { .. }
            ));
        }
        for model in [AntMinerModel::S19, AntMinerModel::S19Pro] {
            assert!(!use_legacy_backend(&model, Some(&version)), "{model}");
            let miner = AntMiner::new([127, 0, 0, 1].into(), model, Some(version.clone()));
            assert!(matches!(
                miner.get_locations(DataField::Uptime)[0].0,
                MinerCommand::RPC { .. }
            ));
        }
    }

    #[test]
    fn legacy_routing_and_validation_share_the_january_12_inclusive_cutoff() {
        for model in [
            AntMinerModel::Z11j,
            AntMinerModel::Z15,
            AntMinerModel::Z15j,
            AntMinerModel::Z15e,
        ] {
            for version in [
                Version::new(2021, 1, 1),
                Version::new(2021, 1, 11),
                Version::new(2021, 1, 12),
            ] {
                assert!(use_legacy_backend(&model, Some(&version)), "{model}");
                assert!(AntMinerV2018::validate(Some(&version)));
                let miner = AntMiner::new([127, 0, 0, 1].into(), model.clone(), Some(version));
                assert!(matches!(
                    miner.get_locations(DataField::Uptime)[0].0,
                    MinerCommand::WebAPI {
                        command: "miner_stats",
                        ..
                    }
                ));
            }
            for version in [
                None,
                Some(Version::new(2021, 1, 13)),
                Some(Version::new(2026, 4, 27)),
            ] {
                assert!(!use_legacy_backend(&model, version.as_ref()), "{model}");
                assert!(!AntMinerV2018::validate(version.as_ref()));
                let miner = AntMiner::new([127, 0, 0, 1].into(), model.clone(), version);
                assert!(matches!(
                    miner.get_locations(DataField::Uptime)[0].0,
                    MinerCommand::RPC { .. }
                ));
            }
        }
        let version = Version::new(2021, 1, 12);
        for model in [AntMinerModel::Z15Pro, AntMinerModel::S19] {
            assert!(!use_legacy_backend(&model, Some(&version)), "{model}");
        }
    }

    #[test]
    fn blink_response_must_match_requested_state() {
        assert!(blink_response_matches(&json!({"code": "B000"}), true));
        assert!(blink_response_matches(&json!({"code": "B100"}), false));
        assert!(!blink_response_matches(&json!({"code": "B100"}), true));
        assert!(!blink_response_matches(&json!({"code": "B000"}), false));
        assert!(!blink_response_matches(&json!({}), true));
    }

    #[test]
    fn stock_backends_collect_cgminer_session_best_share() {
        let response = json!({"SUMMARY": [{"Best Share": 12_904_207_043_u64}]});
        let miners: Vec<Box<dyn GetSessionBestShare>> = vec![
            Box::new(AntMinerV2018::new(
                [127, 0, 0, 1].into(),
                AntMinerModel::S19,
            )),
            Box::new(AntMinerV2020::new(
                [127, 0, 0, 1].into(),
                AntMinerModel::S19,
            )),
            Box::new(AntMinerV202307::new(
                [127, 0, 0, 1].into(),
                AntMinerModel::S19,
            )),
        ];

        for miner in miners {
            let locations = miner.get_locations(DataField::SessionBestShare);
            let (command, extractor) = &locations[0];
            assert!(matches!(
                command,
                MinerCommand::RPC {
                    command: "summary",
                    parameters: None
                }
            ));
            let value = (extractor.func)(&response, extractor.key)
                .cloned()
                .expect("fixture exposes Best Share");
            assert_eq!(
                miner.parse_session_best_share(&HashMap::from([(
                    DataField::SessionBestShare,
                    value,
                )])),
                Some(12_904_207_043.0)
            );
        }
    }

    #[test]
    fn stock_parsers_discard_non_finite_hashrates() {
        let ip = [127, 0, 0, 1].into();
        let miners: [Box<dyn GetMinerData>; 3] = [
            Box::new(AntMinerV2018::new(ip, AntMinerModel::S19)),
            Box::new(AntMinerV2020::new(ip, AntMinerModel::S19)),
            Box::new(AntMinerV202307::new(ip, AntMinerModel::S19)),
        ];

        for miner in miners {
            for invalid in ["NaN", "inf", "-inf", "-1"] {
                let data = HashMap::from([
                    (DataField::Hashrate, json!({"GHS 5s": invalid})),
                    (
                        DataField::ExpectedHashrate,
                        json!({"hashrate": invalid, "unit": "GH/s"}),
                    ),
                    (
                        DataField::Hashboards,
                        json!({
                            "rate_unit": "GH/s",
                            "chain_rate1": invalid,
                            "chain_rate2": "0",
                            "chain_rate3": 12500.0,
                        }),
                    ),
                ]);
                assert!(miner.parse_hashrate(&data).is_none(), "{invalid}");
                assert!(miner.parse_expected_hashrate(&data).is_none(), "{invalid}");
                let boards = miner.parse_hashboards(&data);
                assert!(boards[0].hashrate.is_none(), "{invalid}");
                assert_eq!(boards[0].active, Some(false));
                assert_eq!(boards[1].hashrate.as_ref().unwrap().value, 0.0);
                assert_eq!(boards[2].hashrate.as_ref().unwrap().value, 12.5);
            }
        }
    }
}
