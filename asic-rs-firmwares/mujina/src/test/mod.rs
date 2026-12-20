use std::{collections::HashMap, net::IpAddr};

use asic_rs_core::{
    data::{
        collector::{DataCollector, DataField},
        command::MinerCommand,
        hashrate::HashRateUnit,
        miner::MinerData,
        operating_state::OperatingState,
    },
    test::api::MockAPIClient,
    traits::miner::GetMinerData,
};
use asic_rs_makes_antminer::models::AntMinerModel;
use asic_rs_makes_bitaxe::models::BitaxeModel;
use serde_json::{Value, json};

use crate::{backends::MujinaV0, firmware::MujinaCompatibleModel};

/// `GET /api/v0/miner` from Mujina on a Bitaxe Gamma.
const BITAXE_GAMMA: &str = include_str!("bitaxe_gamma.json");
/// `GET /api/v0/miner` from a Mujina build with Antminer S9 support (not
/// yet upstream), on an S9 with one of its three hashboards fitted, a few
/// minutes after start-up. Fields from that build that upstream Mujina
/// does not have are left out.
const S9_ONE_HASHBOARD: &str = include_str!("s9_one_hashboard.json");

fn bitaxe() -> MujinaV0 {
    MujinaV0::new(
        IpAddr::from([127, 0, 0, 1]),
        MujinaCompatibleModel::Bitaxe(BitaxeModel::Gamma),
    )
}

fn s9() -> MujinaV0 {
    MujinaV0::new(
        IpAddr::from([127, 0, 0, 1]),
        MujinaCompatibleModel::AntMiner(AntMinerModel::S9),
    )
}

async fn read(miner: &MujinaV0, response: Value, fields: Option<&[DataField]>) -> MinerData {
    let client = MockAPIClient::new(HashMap::from([(
        MinerCommand::WebAPI {
            command: "miner",
            parameters: None,
        },
        response,
    )]));
    let mut collector = DataCollector::new_with_client(miner, &client);
    let data = match fields {
        Some(fields) => collector.collect(fields).await,
        None => collector.collect_all().await,
    };
    miner.parse_data(data)
}

fn terahash(data: &MinerData) -> f64 {
    data.hashrate
        .clone()
        .unwrap()
        .as_unit(HashRateUnit::TeraHash)
        .value
}

#[tokio::test]
async fn parse_data_bitaxe() {
    let miner = bitaxe();
    let data = read(&miner, serde_json::from_str(BITAXE_GAMMA).unwrap(), None).await;

    assert_eq!(data.uptime.map(|u| u.as_secs()), Some(60));
    assert!(data.is_mining);
    assert_eq!(data.operating_state, Some(OperatingState::Mining {}));
    assert!((terahash(&data) - 1.1).abs() < 0.001);
    assert_eq!(data.hashrate.as_ref().unwrap().unit, HashRateUnit::TeraHash);

    assert_eq!(data.hashboards.len(), 1);
    let board = &data.hashboards[0];
    assert!((board.outlet_chip_temperature.unwrap().as_celsius() - 58.0).abs() < 0.01);
    assert!((board.board_temperature.unwrap().as_celsius() - 47.0).abs() < 0.01);
    assert!((board.voltage.unwrap().as_volts() - 1.15).abs() < 0.001);
    assert!(board.hashrate.is_some());
    assert_eq!(board.serial_number.as_deref(), Some("e2f56f9b"));

    assert_eq!(data.fans.len(), 1);
    // Only the core rail is measured.
    assert!((data.wattage.unwrap().as_watts() - 15.2).abs() < 0.01);

    let pools = &data.pools[0].pools;
    assert_eq!(pools.len(), 1);
    assert_eq!(
        pools[0].url.as_ref().unwrap().to_string(),
        "stratum+tcp://192.0.2.10:3333"
    );
}

#[tokio::test]
async fn parse_data_s9_with_one_hashboard() {
    let miner = s9();
    let data = read(
        &miner,
        serde_json::from_str(S9_ONE_HASHBOARD).unwrap(),
        None,
    )
    .await;

    assert!((terahash(&data) - 4.743).abs() < 0.001);

    // One chain is hashing; the model's other two boards show as missing.
    assert_eq!(data.hashboards.len(), 3);
    let chain = &data.hashboards[0];
    assert_eq!(chain.active, Some(true));
    assert_eq!(chain.expected_chips, Some(63));
    assert!(chain.hashrate.is_some());
    // "chain6-chip", "chain6-board" and the "chain6" rail belong to the
    // thread "S9 chain 6".
    assert!((chain.outlet_chip_temperature.unwrap().as_celsius() - 78.0).abs() < 0.01);
    assert!((chain.board_temperature.unwrap().as_celsius() - 63.0).abs() < 0.01);
    assert!((chain.voltage.unwrap().as_volts() - 8.798).abs() < 0.001);
    assert_eq!(data.hashboards[1].active, None);
    assert_eq!(data.hashboards[2].hashrate, None);

    // The control board reads four tachometers; two fans are turning.
    assert_eq!(data.fans.len(), 2);
    // The S9 has no power meter.
    assert!(data.wattage.is_none());
}

#[tokio::test]
async fn paused_miner_is_not_mining() {
    let miner = s9();
    let mut response: Value = serde_json::from_str(S9_ONE_HASHBOARD).unwrap();
    response["paused"] = json!(true);
    let data = read(
        &miner,
        response,
        Some(&[DataField::IsMining, DataField::OperatingState]),
    )
    .await;

    assert!(!data.is_mining);
    assert_eq!(data.operating_state, Some(OperatingState::Paused {}));
}

#[tokio::test]
async fn unreachable_miner_is_not_mining() {
    let miner = s9();
    let data = read(&miner, Value::Null, None).await;

    assert!(!data.is_mining);
    assert_eq!(data.operating_state, None);
    assert!(data.hashrate.is_none());
}

#[tokio::test]
async fn measured_input_power_is_preferred() {
    let miner = bitaxe();
    let mut response: Value = serde_json::from_str(BITAXE_GAMMA).unwrap();
    response["boards"][0]["powers"][0]["power_w"] = json!(19.5);
    let data = read(&miner, response, Some(&[DataField::Wattage])).await;

    assert!((data.wattage.unwrap().as_watts() - 19.5).abs() < 0.01);
}

#[tokio::test]
async fn a_source_without_a_url_is_not_a_pool() {
    let miner = bitaxe();
    let mut response: Value = serde_json::from_str(BITAXE_GAMMA).unwrap();
    response["sources"] = json!([{ "name": "dummy" }]);
    let data = read(&miner, response, Some(&[DataField::Pools])).await;

    assert!(data.pools.is_empty());
}
