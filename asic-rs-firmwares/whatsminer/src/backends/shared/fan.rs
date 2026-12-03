use anyhow::{Context, Result, ensure};
use asic_rs_core::config::fan::FanConfig;
use asic_rs_makes_whatsminer::models::WhatsMinerModel;

pub(in crate::backends) fn fan_target_lookup(model: &str) -> Option<fn(&str) -> Option<u8>> {
    model.parse::<WhatsMinerModel>().ok()?.fan_target_lookup()
}

fn board_bin(chip_data: &str) -> Option<(u8, u8, char)> {
    let (_, data) = chip_data
        .split_ascii_whitespace()
        .last()?
        .rsplit_once("BINV")?;
    let (version, board) = data.split_once('-')?;
    if version.len() != 2 || !version.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let (chip_id, bin) = board.split_at_checked(4)?;
    if !chip_id.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let (number, suffix) = bin.split_at_checked(2)?;
    let [suffix @ b'A'..=b'Z'] = suffix.as_bytes() else {
        return None;
    };
    if !number.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let version = version.parse::<u8>().ok()?;
    let number = number.parse::<u8>().ok()?;
    Some((number, version, char::from(*suffix)))
}

pub(in crate::backends) fn fan_config_from_bins(model: &str, chips: &[&str]) -> Result<FanConfig> {
    let lookup =
        fan_target_lookup(model).with_context(|| format!("No fan target profile for {model}"))?;
    // shortcut: require agreeing targets until firmware selection for mixed boards is verified.
    let mut target = None;
    for chip_data in chips {
        let (number, version, suffix) =
            board_bin(chip_data).context("Unknown WhatsMiner chip bin format")?;
        let key = format!("bin{number}v{version}_{suffix}");
        let board_target = lookup(&key)
            .or_else(|| lookup(&format!("bin{number}")))
            .with_context(|| format!("No fan target profile for {model} bin {key}"))?;
        ensure!(
            target.is_none_or(|value| value == board_target),
            "WhatsMiner boards have different fan targets"
        );
        target = Some(board_target);
    }
    let target = target.context("No WhatsMiner hashboard bins reported")?;
    Ok(FanConfig::auto(f64::from(target), None))
}
