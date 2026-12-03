// Generated from https://wm-config.miners.tools/assets/config-index.json
use super::WhatsMinerModel;

impl WhatsMinerModel {
    /// Returns the Normal-mode fan target in °C by firmware bin key, such as `bin1v1_K`.
    #[rustfmt::skip]
    pub fn fan_target_lookup(&self) -> Option<fn(&str) -> Option<u8>> {
        Some(match self {
            Self::M30V10 => |bin| match bin {
                "bin1v1_G" | "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin1v1_L" | "bin1v1_M" |
                    "bin1v1_N" | "bin2v1_G" | "bin2v1_H" | "bin2v1_J" | "bin2v1_K" | "bin2v1_L" |
                    "bin2v1_M" | "bin2v1_N" | "bin3v1_G" | "bin3v1_H" | "bin3v1_J" | "bin3v1_K" |
                    "bin3v1_L" | "bin3v1_M" | "bin3v1_N" | "bin4v1_G" | "bin4v1_H" | "bin4v1_J" |
                    "bin4v1_K" | "bin4v1_L" | "bin4v1_M" | "bin4v1_N" | "bin5v1_G" | "bin5v1_H" |
                    "bin5v1_J" | "bin5v1_K" | "bin5v1_L" | "bin5v1_M" | "bin5v1_N" | "bin6v1_G" |
                    "bin6v1_H" | "bin6v1_J" | "bin6v1_K" | "bin6v1_L" | "bin6v1_M" | "bin6v1_N" =>
                    Some(70),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin1v1_E" | "bin1v1_F" |
                    "bin2v1_A" | "bin2v1_B" | "bin2v1_C" | "bin2v1_D" | "bin2v1_E" | "bin2v1_F" |
                    "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" | "bin3v1_E" | "bin3v1_F" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin4v1_E" | "bin4v1_F" |
                    "bin5v1_A" | "bin5v1_B" | "bin5v1_C" | "bin5v1_D" | "bin5v1_E" | "bin5v1_F" |
                    "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" | "bin6v1_E" | "bin6v1_F" |
                    "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11"
                    | "bin12" | "bin13" | "bin13v1_A" | "bin13v1_B" | "bin13v1_C" | "bin14" |
                    "bin15" | "bin16" | "bin17" | "bin18" | "bin19" => Some(72),
                _ => None,
            },
            Self::M30V20 => |bin| match bin {
                "bin1v1_G" | "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin1v1_L" | "bin1v1_M" |
                    "bin1v1_N" | "bin2v1_G" | "bin2v1_H" | "bin2v1_J" | "bin2v1_K" | "bin2v1_L" |
                    "bin2v1_M" | "bin2v1_N" | "bin3v1_D" | "bin3v1_F" | "bin3v1_G" | "bin3v1_H" |
                    "bin3v1_J" | "bin3v1_K" | "bin3v1_L" | "bin3v1_M" | "bin3v1_N" | "bin4v1_G" |
                    "bin4v1_H" | "bin4v1_J" | "bin4v1_K" | "bin4v1_L" | "bin4v1_M" | "bin4v1_N" |
                    "bin5v1_C" | "bin5v1_G" | "bin5v1_H" | "bin5v1_J" | "bin5v1_K" | "bin5v1_L" |
                    "bin5v1_M" | "bin5v1_N" | "bin6v1_G" | "bin6v1_H" | "bin6v1_J" | "bin6v1_K" |
                    "bin6v1_L" | "bin6v1_M" | "bin6v1_N" | "bin9v1_G" | "bin9v1_H" | "bin10v1_G" |
                    "bin10v1_H" | "bin11v1_G" | "bin11v1_H" | "bin12v1_G" | "bin12v1_H" |
                    "bin13v1_G" | "bin13v1_H" | "bin14v1_G" | "bin14v1_H" | "bin15v1_G" |
                    "bin15v1_H" => Some(70),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin1v1_E" | "bin1v1_F" |
                    "bin2v1_A" | "bin2v1_B" | "bin2v1_C" | "bin2v1_D" | "bin2v1_E" | "bin2v1_F" |
                    "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_E" | "bin4v1_A" | "bin4v1_B" |
                    "bin4v1_C" | "bin4v1_D" | "bin4v1_E" | "bin4v1_F" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_D" | "bin5v1_E" | "bin5v1_F" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" |
                    "bin6v1_D" | "bin6v1_E" | "bin6v1_F" | "bin9v1_A" | "bin9v1_B" | "bin9v1_C" |
                    "bin9v1_D" | "bin9v1_E" | "bin9v1_F" | "bin10v1_A" | "bin10v1_B" | "bin10v1_C" |
                    "bin10v1_D" | "bin10v1_E" | "bin10v1_F" | "bin11v1_A" | "bin11v1_B" |
                    "bin11v1_C" | "bin11v1_D" | "bin11v1_E" | "bin11v1_F" | "bin12v1_A" |
                    "bin12v1_B" | "bin12v1_C" | "bin12v1_D" | "bin12v1_E" | "bin12v1_F" |
                    "bin13v1_A" | "bin13v1_B" | "bin13v1_C" | "bin13v1_D" | "bin13v1_E" |
                    "bin13v1_F" | "bin14v1_A" | "bin14v1_B" | "bin14v1_C" | "bin14v1_D" |
                    "bin14v1_E" | "bin14v1_F" | "bin15v1_A" | "bin15v1_B" | "bin15v1_C" |
                    "bin15v1_D" | "bin15v1_E" | "bin15v1_F" | "bin1" | "bin2" | "bin3" | "bin4" |
                    "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" |
                    "bin15" | "bin16" | "bin17" | "bin18" => Some(72),
                _ => None,
            },
            Self::M30KV10 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" => Some(75),
                _ => None,
            },
            Self::M30LV10 => |bin| match bin {
                "bin1v1_G" | "bin1v1_H" | "bin2v1_G" | "bin2v1_H" | "bin3v1_G" | "bin3v1_H" |
                    "bin4v1_G" | "bin4v1_H" | "bin5v1_G" | "bin5v1_H" | "bin6v1_G" | "bin6v1_H" =>
                    Some(70),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin1v1_E" | "bin1v1_F" |
                    "bin2v1_A" | "bin2v1_B" | "bin2v1_C" | "bin2v1_D" | "bin2v1_E" | "bin2v1_F" |
                    "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" | "bin3v1_E" | "bin3v1_F" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin4v1_E" | "bin4v1_F" |
                    "bin5v1_A" | "bin5v1_B" | "bin5v1_C" | "bin5v1_D" | "bin5v1_E" | "bin5v1_F" |
                    "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" | "bin6v1_E" | "bin6v1_F" |
                    "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" => Some(72),
                _ => None,
            },
            Self::M30SPlusPlusV10 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin1v2_B" | "bin2v2_B" =>
                    Some(80),
                _ => None,
            },
            Self::M30SPlusPlusV20 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin1v2_B" | "bin2v2_B" =>
                    Some(80),
                _ => None,
            },
            Self::M30SPlusPlusVE30 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" => Some(72),
                "bin1v1_D" | "bin2v1_D" | "bin3v1_D" => Some(78),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin2v1_A" | "bin2v1_B" | "bin2v1_C" |
                    "bin3v1_A" | "bin3v1_B" | "bin3v1_C" => Some(80),
                _ => None,
            },
            Self::M30SPlusPlusVE40 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" => Some(80),
                _ => None,
            },
            Self::M30SPlusPlusVE50 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" => Some(80),
                _ => None,
            },
            Self::M30SPlusPlusVF40 => |bin| match bin {
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin6v1_G" |
                    "bin9v1_G" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" => Some(70),
                "bin1v1_F" | "bin2v1_F" | "bin3v1_F" | "bin4v1_F" | "bin5v1_F" | "bin6v1_F" |
                    "bin9v1_F" => Some(76),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" => Some(80),
                _ => None,
            },
            Self::M30SPlusPlusVG30 => |bin| match bin {
                "bin1v1_H" | "bin1v1_K" | "bin2v1_H" | "bin3v1_H" | "bin4v1_H" | "bin5v1_H" |
                    "bin6v1_H" | "bin9v1_H" | "bin10v1_H" | "bin11v1_H" => Some(70),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" | "bin10v1_E" | "bin11v1_E" | "bin12" | "bin13" | "bin14" | "bin15" |
                    "bin16" | "bin17" | "bin18" => Some(72),
                "bin1v1_D" | "bin2v1_D" | "bin3v1_D" | "bin4v1_D" | "bin5v1_D" | "bin6v1_D" |
                    "bin9v1_D" | "bin10v1_D" | "bin11v1_D" => Some(74),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin1" | "bin2" | "bin3" | "bin4" |
                    "bin5" | "bin6" | "bin9" | "bin10" | "bin11" => Some(80),
                _ => None,
            },
            Self::M30SPlusPlusVG40 => |bin| match bin {
                "bin12v1_E" => Some(68),
                "bin1v1_E" | "bin1v1_H" | "bin2v1_E" | "bin2v1_G" | "bin3v1_E" | "bin3v1_F" |
                    "bin4v1_E" | "bin5v1_E" | "bin6v1_E" | "bin9v1_E" | "bin10v1_E" | "bin11v1_E" =>
                    Some(72),
                "bin1v1_D" | "bin2v1_D" | "bin3v1_D" | "bin4v1_D" | "bin5v1_D" | "bin6v1_C" |
                    "bin9v1_D" | "bin10v1_D" | "bin11v1_D" | "bin12v1_D" => Some(74),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin1" | "bin2" | "bin3"
                    | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" |
                    "bin14" | "bin15" | "bin16" | "bin17" | "bin18" => Some(80),
                _ => None,
            },
            Self::M30SPlusPlusVG50 => |bin| match bin {
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" | "bin10v1_E" | "bin11v1_E" | "bin12v1_E" => Some(72),
                "bin1v1_D" | "bin2v1_D" | "bin3v1_D" | "bin4v1_D" | "bin5v1_D" | "bin6v1_D" |
                    "bin9v1_D" | "bin10v1_D" | "bin11v1_D" | "bin12v1_D" => Some(74),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin1" | "bin2" | "bin3"
                    | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" |
                    "bin14" | "bin15" | "bin16" | "bin17" | "bin18" => Some(80),
                _ => None,
            },
            Self::M30SPlusPlusVH10 => |bin| match bin {
                "bin6v1_F" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10"
                    | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18"
                    | "bin19" | "bin20" => Some(70),
                "bin1v1_C" | "bin1v1_E" | "bin1v1_G" | "bin2v1_C" | "bin2v1_E" | "bin2v1_G" |
                    "bin3v1_C" | "bin3v1_E" | "bin3v1_G" | "bin4v1_C" | "bin4v1_E" | "bin4v1_G" |
                    "bin5v1_C" | "bin5v1_E" | "bin5v1_G" | "bin6v1_C" | "bin6v1_E" | "bin9v1_J" |
                    "bin10v1_J" | "bin11v1_J" | "bin12v1_J" | "bin13v1_C" | "bin13v1_E" |
                    "bin13v1_G" => Some(72),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_G" | "bin10v1_G" | "bin11v1_G" | "bin12v1_G" | "bin13v1_A" => Some(74),
                "bin9v1_E" => Some(76),
                "bin9v1_C" | "bin10v1_E" | "bin11v1_E" | "bin12v1_E" => Some(78),
                "bin9v1_A" | "bin10v1_A" | "bin10v1_C" | "bin11v1_A" | "bin11v1_C" | "bin12v1_A" |
                    "bin12v1_C" => Some(80),
                _ => None,
            },
            Self::M30SPlusPlusVH20 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_C" | "bin1v1_E" | "bin1v1_G" | "bin2v1_C" | "bin2v1_E" | "bin2v1_G" |
                    "bin3v1_C" | "bin3v1_E" | "bin3v1_G" | "bin4v1_C" | "bin4v1_E" | "bin4v1_G" |
                    "bin5v1_C" | "bin5v1_E" | "bin5v1_G" => Some(72),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" => Some(74),
                _ => None,
            },
            Self::M30SPlusPlusVH30 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" | "bin10v1_C" | "bin11v1_C" | "bin12v1_C" | "bin13v1_C" | "bin14v1_C"
                    | "bin15v1_C" | "bin16v1_C" | "bin17v1_C" => Some(72),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin14v1_A"
                    | "bin15v1_A" | "bin16v1_A" | "bin17v1_A" => Some(74),
                _ => None,
            },
            Self::M30SPlusPlusVH40 => |bin| match bin {
                "bin1v1_J" | "bin1v1_L" | "bin2v1_H" | "bin3v1_G" | "bin4v1_J" | "bin5v1_J" |
                    "bin6v1_J" | "bin9v1_J" | "bin10v1_J" | "bin1" | "bin2" | "bin3" | "bin4" |
                    "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" |
                    "bin15" | "bin16" | "bin17" | "bin18" | "bin19" | "bin20" => Some(70),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_F" | "bin5v1_E" | "bin6v1_D" |
                    "bin9v1_E" | "bin10v1_E" => Some(72),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" | "bin10v1_C" => Some(74),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" => Some(80),
                _ => None,
            },
            Self::M30SPlusPlusVH50 => |bin| match bin {
                "bin1v1_J" | "bin2v1_J" | "bin3v1_J" | "bin4v1_J" | "bin5v1_J" | "bin6v1_J" | "bin1"
                    | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_C" | "bin1v1_E" | "bin2v1_C" | "bin2v1_E" | "bin3v1_C" | "bin3v1_E" |
                    "bin4v1_C" | "bin4v1_E" | "bin5v1_C" | "bin5v1_E" | "bin6v1_C" | "bin6v1_E" =>
                    Some(72),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" =>
                    Some(74),
                _ => None,
            },
            Self::M30SPlusPlusVH60 => |bin| match bin {
                "bin1v1_J" | "bin1v1_P" | "bin2v1_J" | "bin2v1_L" | "bin3v1_J" | "bin3v1_L" |
                    "bin4v1_J" | "bin5v1_J" | "bin6v1_J" | "bin9v1_J" | "bin10v1_J" | "bin11v1_J" |
                    "bin12v1_J" | "bin13v1_J" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6"
                    | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" |
                    "bin17" | "bin18" | "bin19" | "bin20" => Some(70),
                "bin1v1_C" | "bin1v1_E" | "bin2v1_C" | "bin2v1_E" | "bin3v1_C" | "bin3v1_E" |
                    "bin4v1_C" | "bin4v1_E" | "bin5v1_C" | "bin5v1_E" | "bin6v1_C" | "bin6v1_E" |
                    "bin9v1_C" | "bin10v1_C" | "bin11v1_C" | "bin12v1_C" | "bin13v1_C" | "bin14v1_B"
                    | "bin15v1_C" | "bin16v1_C" | "bin17v1_C" => Some(72),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin14v1_A"
                    | "bin15v1_A" | "bin16v1_A" | "bin17v1_A" => Some(74),
                _ => None,
            },
            Self::M30SPlusPlusVH70 => |bin| match bin {
                "bin1v1_J" | "bin2v1_J" | "bin3v1_J" | "bin4v1_J" | "bin5v1_J" | "bin6v1_J" | "bin1"
                    | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" =>
                    Some(72),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" =>
                    Some(74),
                _ => None,
            },
            Self::M30SPlusPlusVH80 => |bin| match bin {
                "bin1v1_J" | "bin1v1_L" | "bin1v1_N" | "bin2v1_J" | "bin3v1_H" | "bin4v1_G" |
                    "bin5v1_J" | "bin6v1_J" | "bin9v1_J" | "bin10v1_J" | "bin11v1_J" | "bin1" |
                    "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" | "bin10v1_E" | "bin11v1_E" => Some(72),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_D" | "bin10v1_C" | "bin11v1_C" => Some(74),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" => Some(80),
                _ => None,
            },
            Self::M30SPlusPlusVH90 => |bin| match bin {
                "bin1v1_J" | "bin1v1_L" | "bin2v1_H" | "bin2v1_K" | "bin3v1_G" | "bin4v1_G" |
                    "bin4v1_H" | "bin5v1_G" | "bin5v1_H" | "bin6v1_G" | "bin9v1_D" | "bin1" | "bin2"
                    | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" |
                    "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" | "bin20" =>
                    Some(70),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin10v1_D" | "bin11v1_D" | "bin12v1_C" | "bin12v1_E" | "bin13v1_E" |
                    "bin14v1_E" | "bin15v1_E" | "bin16v1_E" | "bin17v1_E" => Some(72),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" | "bin10v1_C" | "bin11v1_C" | "bin13v1_C" | "bin14v1_C" | "bin15v1_C"
                    | "bin16v1_C" | "bin17v1_C" => Some(74),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin14v1_B"
                    | "bin15v1_A" | "bin16v1_A" | "bin17v1_A" => Some(76),
                "bin14v1_A" => Some(80),
                _ => None,
            },
            Self::M30SPlusPlusVHA0 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_C" | "bin1v1_E" | "bin1v1_G" | "bin2v1_C" | "bin2v1_E" | "bin2v1_G" |
                    "bin3v1_C" | "bin3v1_E" | "bin3v1_G" | "bin4v1_C" | "bin4v1_E" | "bin4v1_G" |
                    "bin5v1_C" | "bin5v1_E" | "bin5v1_G" | "bin6v1_C" | "bin6v1_F" | "bin6v1_G" |
                    "bin9v1_E" | "bin9v1_F" | "bin10v1_J" | "bin11v1_J" | "bin12v1_J" | "bin13v1_C"
                    | "bin13v1_E" | "bin13v1_G" => Some(72),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_C" | "bin9v1_D" | "bin10v1_G" | "bin11v1_G" | "bin12v1_G" | "bin13v1_A"
                    => Some(74),
                "bin10v1_D" => Some(76),
                "bin10v1_C" | "bin11v1_E" | "bin12v1_E" => Some(78),
                "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin11v1_C" | "bin12v1_A" | "bin12v1_C" =>
                    Some(80),
                _ => None,
            },
            Self::M30SPlusPlusVHB0 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" | "bin6v1_G" | "bin9v1_C" |
                    "bin9v1_G" | "bin10v1_C" | "bin11v1_C" | "bin12v1_C" | "bin13v1_C" | "bin14v1_C"
                    | "bin15v1_C" | "bin16v1_C" | "bin17v1_C" => Some(72),
                "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" | "bin9v1_A" | "bin10v1_A" |
                    "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin14v1_A" | "bin15v1_A" |
                    "bin16v1_A" | "bin17v1_A" => Some(74),
                _ => None,
            },
            Self::M30SPlusPlusVI30 => |bin| match bin {
                "bin1v1_H" | "bin1v1_K" | "bin2v1_H" | "bin3v1_H" | "bin4v1_H" | "bin5v1_H" |
                    "bin6v1_H" | "bin9v1_H" | "bin10v1_H" | "bin11v1_H" => Some(70),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" | "bin10v1_E" | "bin11v1_E" | "bin12" | "bin13" | "bin14" | "bin15" |
                    "bin16" | "bin17" | "bin18" => Some(72),
                "bin1v1_D" | "bin2v1_D" | "bin3v1_D" | "bin4v1_D" | "bin5v1_D" | "bin6v1_D" |
                    "bin9v1_D" | "bin10v1_D" | "bin11v1_D" => Some(74),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin1" | "bin2" | "bin3" | "bin4" |
                    "bin5" | "bin6" | "bin9" | "bin10" | "bin11" => Some(80),
                _ => None,
            },
            Self::M30SPlusPlusVJ20 => |bin| match bin {
                "bin1v1_J" | "bin2v1_J" | "bin3v1_J" | "bin4v1_J" | "bin5v1_J" | "bin6v1_J" | "bin1"
                    | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(74),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" =>
                    Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" =>
                    Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" =>
                    Some(80),
                _ => None,
            },
            Self::M30SPlusPlusVJ30 => |bin| match bin {
                "bin1v1_J" | "bin2v1_J" | "bin3v1_J" | "bin4v1_J" | "bin5v1_J" | "bin6v1_J" | "bin1"
                    | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(74),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" =>
                    Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" =>
                    Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" =>
                    Some(80),
                _ => None,
            },
            Self::M30SPlusPlusVJ50 => |bin| match bin {
                "bin1v1_J" | "bin2v1_J" | "bin3v1_J" | "bin4v1_J" | "bin5v1_J" | "bin6v1_J" |
                    "bin9v1_J" | "bin10v1_J" | "bin11v1_J" | "bin12v1_J" | "bin13v1_J" | "bin14v1_J"
                    | "bin15v1_J" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" |
                    "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" |
                    "bin18" | "bin19" | "bin20" => Some(74),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" | "bin10v1_E" | "bin11v1_E" | "bin12v1_E" | "bin13v1_E" | "bin14v1_E"
                    | "bin15v1_E" => Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" | "bin10v1_C" | "bin11v1_C" | "bin12v1_C" | "bin13v1_C" | "bin14v1_C"
                    | "bin15v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin14v1_A"
                    | "bin15v1_A" => Some(80),
                _ => None,
            },
            Self::M30SPlusPlusVJ60 => |bin| match bin {
                "bin1v1_P" => Some(70),
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin6v1_G" |
                    "bin9v1_G" | "bin10v1_G" | "bin11v1_G" | "bin12v1_G" | "bin13v1_G" | "bin14v1_G"
                    | "bin15v1_G" | "bin16v1_G" | "bin17v1_G" | "bin1" | "bin2" | "bin3" | "bin4" |
                    "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" |
                    "bin15" | "bin16" | "bin17" | "bin18" | "bin19" | "bin20" => Some(74),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" | "bin10v1_E" | "bin11v1_E" | "bin12v1_E" | "bin13v1_E" | "bin14v1_E"
                    | "bin15v1_E" | "bin16v1_E" | "bin17v1_E" => Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" | "bin10v1_C" | "bin11v1_C" | "bin12v1_C" | "bin13v1_C" | "bin14v1_C"
                    | "bin15v1_C" | "bin16v1_C" | "bin17v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin14v1_A"
                    | "bin15v1_A" | "bin16v1_A" | "bin17v1_A" => Some(80),
                _ => None,
            },
            Self::M30SPlusPlusVJ70 => |bin| match bin {
                "bin11v1_E" | "bin11v1_G" => Some(72),
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin6v1_G" |
                    "bin9v1_G" | "bin10v1_G" | "bin12v1_G" | "bin13v1_G" | "bin14v1_G" | "bin15v1_G"
                    | "bin16v1_G" | "bin17v1_G" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" |
                    "bin6" | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" |
                    "bin16" | "bin17" | "bin18" | "bin19" | "bin20" => Some(74),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" | "bin10v1_E" | "bin12v1_E" | "bin13v1_E" | "bin14v1_E" | "bin15v1_E"
                    | "bin16v1_E" | "bin17v1_E" => Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" | "bin10v1_C" | "bin11v1_C" | "bin12v1_C" | "bin13v1_C" | "bin14v1_C"
                    | "bin15v1_C" | "bin16v1_C" | "bin17v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin14v1_A"
                    | "bin15v1_A" | "bin16v1_A" | "bin17v1_A" => Some(80),
                _ => None,
            },
            Self::M30SPlusPlusVK40 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" => Some(74),
                _ => None,
            },
            Self::M30SPlusV10 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" => Some(72),
                "bin1v1_D" | "bin2v1_D" | "bin3v1_D" => Some(78),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin2v1_A" | "bin2v1_B" | "bin2v1_C" |
                    "bin3v1_A" | "bin3v1_B" | "bin3v1_C" => Some(80),
                _ => None,
            },
            Self::M30SPlusV20 => |bin| match bin {
                "bin1v1_D" => Some(78),
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin1v1_A" | "bin1v1_B" |
                    "bin1v1_C" => Some(80),
                _ => None,
            },
            Self::M30SPlusV40 => |bin| match bin {
                "bin1v1_D" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" => Some(80),
                _ => None,
            },
            Self::M30SPlusV50 => |bin| match bin {
                "bin1v1_D" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" => Some(80),
                _ => None,
            },
            Self::M30SPlusV60 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" => Some(80),
                _ => None,
            },
            Self::M30SPlusV70 => |bin| match bin {
                "bin1v1_D" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" => Some(80),
                _ => None,
            },
            Self::M30SPlusV80 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" => Some(80),
                _ => None,
            },
            Self::M30SPlusV90 => |bin| match bin {
                "bin1v1_D" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" => Some(80),
                _ => None,
            },
            Self::M30SPlusVA0 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" => Some(72),
                "bin1v1_D" | "bin2v1_D" | "bin3v1_D" => Some(78),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin2v1_A" | "bin2v1_B" | "bin2v1_C" |
                    "bin3v1_A" | "bin3v1_B" | "bin3v1_C" => Some(80),
                _ => None,
            },
            Self::M30SPlusVE30 => |bin| match bin {
                "bin2v1_H" | "bin2v1_J" | "bin2v1_K" | "bin2v1_L" | "bin2v1_M" | "bin2v1_N" |
                    "bin3v1_H" | "bin3v1_J" | "bin3v1_K" | "bin3v1_L" | "bin3v1_M" | "bin3v1_N" |
                    "bin4v1_H" | "bin4v1_J" | "bin4v1_K" | "bin4v1_L" | "bin4v1_M" | "bin4v1_N" |
                    "bin5v1_H" | "bin5v1_J" | "bin5v1_K" | "bin5v1_L" | "bin5v1_M" | "bin5v1_N" |
                    "bin6v1_H" | "bin6v1_J" | "bin6v1_K" | "bin6v1_L" | "bin6v1_M" | "bin6v1_N" |
                    "bin9v1_H" | "bin9v1_J" | "bin9v1_K" | "bin9v1_L" | "bin9v1_M" | "bin9v1_N" =>
                    Some(72),
                "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin1v1_L" | "bin1v1_M" | "bin1v1_N" |
                    "bin1v1_P" | "bin1v1_Q" | "bin1v1_R" | "bin1v1_S" | "bin1v1_T" | "bin1v1_U" |
                    "bin1v1_V" | "bin1v1_W" => Some(74),
                "bin1v1_G" | "bin2v1_G" | "bin3v1_F" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" |
                    "bin6v1_G" | "bin9v1_G" => Some(76),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin4v1_E" |
                    "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" | "bin6v1_F" | "bin9v1_E" |
                    "bin9v1_F" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" |
                    "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" =>
                    Some(78),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" => Some(80),
                _ => None,
            },
            Self::M30SPlusVE40 => |bin| match bin {
                "bin1v1_H" | "bin2v1_H" | "bin3v1_H" | "bin4v1_H" | "bin5v1_H" | "bin6v1_H" |
                    "bin9v1_H" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" => Some(72),
                "bin1v1_F" | "bin1v1_G" | "bin2v1_F" | "bin2v1_G" | "bin3v1_F" | "bin3v1_G" |
                    "bin4v1_F" | "bin4v1_G" | "bin5v1_F" | "bin5v1_G" | "bin6v1_F" | "bin6v1_G" |
                    "bin9v1_F" | "bin9v1_G" => Some(76),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" => Some(78),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" => Some(80),
                _ => None,
            },
            Self::M30SPlusVE50 => |bin| match bin {
                "bin1v1_H" | "bin2v1_H" | "bin3v1_H" | "bin4v1_H" | "bin5v1_H" | "bin6v1_H" |
                    "bin9v1_H" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" |
                    "bin10" | "bin11" | "bin12" | "bin13" => Some(72),
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin6v1_G" |
                    "bin9v1_G" => Some(74),
                "bin1v1_D" | "bin1v1_E" | "bin1v1_F" | "bin2v1_D" | "bin2v1_E" | "bin2v1_F" |
                    "bin3v1_D" | "bin3v1_E" | "bin3v1_F" | "bin4v1_D" | "bin4v1_E" | "bin4v1_F" |
                    "bin5v1_D" | "bin5v1_E" | "bin5v1_F" | "bin6v1_D" | "bin6v1_E" | "bin6v1_F" |
                    "bin9v1_D" | "bin9v1_E" | "bin9v1_F" => Some(78),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin2v1_A" | "bin2v1_B" | "bin2v1_C" |
                    "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin4v1_A" | "bin4v1_B" | "bin4v1_C" |
                    "bin5v1_A" | "bin5v1_B" | "bin5v1_C" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" => Some(80),
                _ => None,
            },
            Self::M30SPlusVE60 => |bin| match bin {
                "bin1v1_H" | "bin2v1_H" | "bin3v1_H" | "bin4v1_H" | "bin5v1_H" | "bin6v1_H" |
                    "bin9v1_H" | "bin10v1_H" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" |
                    "bin9" | "bin10" | "bin11" | "bin12" | "bin13" => Some(72),
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin6v1_G" |
                    "bin9v1_G" | "bin10v1_G" => Some(76),
                "bin1v1_D" | "bin1v1_E" | "bin1v1_F" | "bin2v1_D" | "bin2v1_E" | "bin2v1_F" |
                    "bin3v1_D" | "bin3v1_E" | "bin3v1_F" | "bin4v1_D" | "bin4v1_E" | "bin4v1_F" |
                    "bin5v1_D" | "bin5v1_E" | "bin5v1_F" | "bin6v1_D" | "bin6v1_E" | "bin6v1_F" |
                    "bin9v1_D" | "bin9v1_E" | "bin9v1_F" | "bin10v1_D" | "bin10v1_E" | "bin10v1_F"
                    => Some(78),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin2v1_A" | "bin2v1_B" | "bin2v1_C" |
                    "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin4v1_A" | "bin4v1_B" | "bin4v1_C" |
                    "bin5v1_A" | "bin5v1_B" | "bin5v1_C" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin10v1_A" | "bin10v1_B" | "bin10v1_C"
                    => Some(80),
                _ => None,
            },
            Self::M30SPlusVF20 => |bin| match bin {
                "bin1v3_J" | "bin2v3_J" | "bin3v3_J" | "bin4v3_J" | "bin5v3_J" | "bin6v3_J" |
                    "bin9v3_J" | "bin10v3_J" => Some(70),
                "bin1v1_J" | "bin2v1_J" | "bin3v1_J" | "bin4v1_J" => Some(72),
                "bin1v3_F" | "bin2v3_F" | "bin3v3_F" | "bin4v3_F" | "bin5v3_F" | "bin6v3_F" |
                    "bin9v3_F" | "bin10v3_F" | "bin1v1_D" => Some(74),
                "bin1v1_C" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin6v1_G" =>
                    Some(76),
                "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" | "bin1" | "bin2" |
                    "bin3" | "bin4" | "bin5" => Some(78),
                "bin1v3_A" | "bin2v3_A" | "bin3v3_A" | "bin4v3_A" | "bin5v3_A" | "bin6v3_A" |
                    "bin9v3_A" | "bin10v3_A" | "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" |
                    "bin5v1_A" | "bin6v1_A" => Some(80),
                _ => None,
            },
            Self::M30SPlusVF30 => |bin| match bin {
                "bin1v1_J" | "bin1v1_K" | "bin1v1_L" | "bin1v1_M" | "bin1v1_N" | "bin2v1_J" |
                    "bin2v1_K" | "bin2v1_L" | "bin2v1_M" | "bin2v1_N" | "bin3v1_J" | "bin3v1_K" |
                    "bin3v1_L" | "bin3v1_M" | "bin3v1_N" | "bin4v1_J" | "bin4v1_K" | "bin4v1_L" |
                    "bin4v1_M" | "bin4v1_N" => Some(72),
                "bin1v1_D" | "bin1v1_E" | "bin1v1_F" | "bin1v1_G" | "bin1v1_H" => Some(74),
                "bin1v1_C" | "bin2v1_G" | "bin2v1_H" | "bin3v1_G" | "bin3v1_H" | "bin4v1_G" |
                    "bin4v1_H" | "bin5v1_G" | "bin5v1_H" | "bin6v1_G" | "bin6v1_H" | "bin9v1_G" |
                    "bin9v1_H" | "bin10v1_G" | "bin10v1_H" | "bin11v1_G" | "bin11v1_H" | "bin12v1_G"
                    | "bin12v1_H" | "bin13v1_G" | "bin13v1_H" => Some(76),
                "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin3v1_F" | "bin4v1_E" | "bin4v1_F" |
                    "bin5v1_E" | "bin5v1_F" | "bin6v1_E" | "bin6v1_F" | "bin9v1_E" | "bin9v1_F" |
                    "bin10v1_E" | "bin10v1_F" | "bin11v1_E" | "bin11v1_F" | "bin12v1_E" |
                    "bin12v1_F" | "bin13v1_E" | "bin13v1_F" | "bin1" | "bin2" | "bin3" | "bin4" |
                    "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" |
                    "bin15" | "bin16" | "bin17" => Some(78),
                "bin1v1_A" | "bin1v1_B" | "bin2v1_A" | "bin2v1_B" | "bin2v1_C" | "bin2v1_D" |
                    "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" | "bin4v1_A" | "bin4v1_B" |
                    "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" | "bin5v1_C" | "bin5v1_D" |
                    "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" | "bin9v1_A" | "bin9v1_B" |
                    "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" | "bin10v1_C" | "bin10v1_D"
                    | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" | "bin11v1_D" | "bin12v1_A" |
                    "bin12v1_B" | "bin12v1_C" | "bin12v1_D" | "bin13v1_A" | "bin13v1_B" |
                    "bin13v1_C" | "bin13v1_D" => Some(80),
                _ => None,
            },
            Self::M30SPlusVG20 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" => Some(80),
                _ => None,
            },
            Self::M30SPlusVG30 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" | "bin10v1_E" | "bin11v1_E" | "bin12v1_E" | "bin13v1_E" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" => Some(80),
                _ => None,
            },
            Self::M30SPlusVG40 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin9v1_E" | "bin10v1_E" | "bin11v1_E" | "bin12v1_E" | "bin13v1_E" | "bin14v1_E" |
                    "bin15v1_E" | "bin16v1_E" | "bin17v1_E" | "bin18v1_E" => Some(74),
                "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin14v1_A" |
                    "bin15v1_A" | "bin16v1_A" | "bin17v1_A" | "bin18v1_A" => Some(78),
                _ => None,
            },
            Self::M30SPlusVG50 => |bin| match bin {
                "bin3v1_G" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10"
                    | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18"
                    | "bin19" | "bin20" => Some(70),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" | "bin10v1_E" | "bin11v1_E" | "bin12v1_E" | "bin13v1_E" | "bin14v1_E"
                    | "bin15v1_E" | "bin16v1_E" | "bin17v1_E" | "bin18v1_E" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin14v1_A"
                    | "bin15v1_A" | "bin16v1_A" | "bin17v1_A" | "bin18v1_A" => Some(80),
                _ => None,
            },
            Self::M30SPlusVG60 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_E" | "bin1v1_K" | "bin2v1_E" | "bin2v1_G" | "bin3v1_E" | "bin3v1_G" |
                    "bin4v1_E" | "bin5v1_D" | "bin6v1_E" => Some(74),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" => Some(76),
                "bin6v1_A" => Some(80),
                _ => None,
            },
            Self::M30SPlusVH10 => |bin| match bin {
                "bin5v1_C" | "bin5v1_E" | "bin5v1_G" | "bin6v1_C" | "bin6v1_E" | "bin6v1_G" |
                    "bin9v1_C" | "bin9v1_E" | "bin9v1_G" | "bin10v1_C" | "bin10v1_E" | "bin10v1_G" |
                    "bin11v1_G" | "bin12v1_G" | "bin13v1_G" | "bin14v1_G" | "bin15v1_G" |
                    "bin16v1_G" | "bin17v1_G" | "bin18v1_G" | "bin19v1_G" | "bin20v1_G" | "bin1" |
                    "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin5v1_A" | "bin6v1_A" | "bin9v1_A" | "bin10v1_A" | "bin11v1_C" | "bin11v1_E" |
                    "bin12v1_C" | "bin12v1_E" | "bin13v1_E" | "bin14v1_E" | "bin15v1_E" |
                    "bin16v1_E" | "bin17v1_E" | "bin18v1_E" | "bin19v1_E" | "bin20v1_E" => Some(72),
                "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin13v1_C" | "bin14v1_A" | "bin14v1_C" |
                    "bin15v1_A" | "bin15v1_C" | "bin16v1_A" | "bin16v1_C" | "bin17v1_A" |
                    "bin17v1_C" | "bin18v1_A" | "bin18v1_C" | "bin19v1_A" | "bin19v1_C" |
                    "bin20v1_A" | "bin20v1_C" => Some(74),
                _ => None,
            },
            Self::M30SPlusVH20 => |bin| match bin {
                "bin1v1_E" | "bin1v1_G" | "bin1v1_R" | "bin2v1_E" | "bin2v1_G" | "bin2v1_R" |
                    "bin3v1_E" | "bin3v1_G" | "bin3v1_P" | "bin4v1_E" | "bin4v1_G" | "bin4v1_P" |
                    "bin5v1_E" | "bin5v1_G" | "bin5v1_M" | "bin6v1_C" | "bin6v1_E" | "bin6v1_G" |
                    "bin6v1_M" | "bin9v1_C" | "bin9v1_E" | "bin9v1_G" | "bin9v1_M" | "bin10v1_C" |
                    "bin10v1_E" | "bin10v1_G" | "bin10v1_M" | "bin11v1_E" | "bin11v1_G" |
                    "bin11v1_M" | "bin12v1_E" | "bin12v1_G" | "bin12v1_H" | "bin13v1_E" |
                    "bin13v1_G" | "bin13v1_H" | "bin14v1_E" | "bin14v1_G" | "bin14v1_H" |
                    "bin15v1_E" | "bin15v1_G" | "bin15v1_H" | "bin16v1_E" | "bin16v1_G" |
                    "bin16v1_H" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" |
                    "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" |
                    "bin18" | "bin19" | "bin20" => Some(70),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin11v1_C" |
                    "bin12v1_C" | "bin13v1_C" | "bin14v1_C" | "bin15v1_C" | "bin16v1_C" => Some(72),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin14v1_A"
                    | "bin15v1_A" | "bin16v1_A" => Some(74),
                _ => None,
            },
            Self::M30SPlusVH30 => |bin| match bin {
                "bin1v1_G" | "bin1v1_P" | "bin1v1_U" | "bin2v1_G" | "bin2v1_P" | "bin2v1_U" |
                    "bin3v1_G" | "bin3v1_L" | "bin3v1_P" | "bin3v1_R" | "bin4v1_G" | "bin4v1_K" |
                    "bin4v1_P" | "bin4v1_R" | "bin5v1_G" | "bin5v1_K" | "bin5v1_P" | "bin5v1_U" |
                    "bin6v1_G" | "bin6v1_H" | "bin6v1_P" | "bin6v1_U" | "bin9v1_G" | "bin9v1_P" |
                    "bin9v1_U" | "bin10v1_G" | "bin10v1_P" | "bin10v1_U" | "bin11v1_E" | "bin11v1_G"
                    | "bin11v1_L" | "bin12v1_E" | "bin12v1_G" | "bin13v1_E" | "bin13v1_G" |
                    "bin14v1_E" | "bin14v1_G" | "bin15v1_E" | "bin15v1_G" | "bin16v1_E" |
                    "bin16v1_G" | "bin17v1_E" | "bin17v1_G" | "bin18v1_E" | "bin18v1_G" |
                    "bin19v1_E" | "bin19v1_G" | "bin20v1_E" | "bin20v1_G" | "bin20v1_M" |
                    "bin21v1_E" | "bin21v1_G" | "bin21v1_M" | "bin22v1_E" | "bin22v1_G" |
                    "bin22v1_M" | "bin23v1_E" | "bin23v1_G" | "bin23v1_M" | "bin24v1_E" |
                    "bin24v1_G" | "bin24v1_M" | "bin25v1_A" | "bin25v1_C" | "bin25v1_E" |
                    "bin25v1_F" | "bin26v1_A" | "bin26v1_C" | "bin26v1_E" | "bin26v1_F" |
                    "bin27v1_A" | "bin27v1_C" | "bin27v1_E" | "bin27v1_F" | "bin28v1_A" |
                    "bin28v1_C" | "bin28v1_E" | "bin28v1_F" | "bin29v1_A" | "bin29v1_C" |
                    "bin29v1_E" | "bin29v1_F" | "bin30v1_A" | "bin30v1_C" | "bin30v1_E" |
                    "bin30v1_F" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" |
                    "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" |
                    "bin18" | "bin19" | "bin20" => Some(70),
                "bin1v1_C" | "bin1v1_E" | "bin2v1_C" | "bin2v1_E" | "bin3v1_C" | "bin3v1_E" |
                    "bin4v1_C" | "bin4v1_E" | "bin5v1_C" | "bin5v1_E" | "bin6v1_C" | "bin6v1_E" |
                    "bin9v1_C" | "bin9v1_E" | "bin10v1_C" | "bin10v1_E" | "bin11v1_C" | "bin12v1_C"
                    | "bin13v1_C" | "bin14v1_C" | "bin15v1_C" | "bin16v1_C" | "bin17v1_C" |
                    "bin18v1_C" | "bin19v1_C" | "bin20v1_C" | "bin21v1_C" | "bin22v1_C" |
                    "bin23v1_C" | "bin24v1_C" => Some(72),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin14v1_A"
                    | "bin15v1_A" | "bin16v1_A" | "bin17v1_A" | "bin18v1_A" | "bin19v1_A" |
                    "bin20v1_A" | "bin21v1_A" | "bin22v1_A" | "bin23v1_A" | "bin24v1_A" => Some(74),
                _ => None,
            },
            Self::M30SPlusVH40 => |bin| match bin {
                "bin1v1_J" | "bin2v1_J" | "bin3v1_J" | "bin4v1_J" | "bin5v1_J" | "bin1" | "bin2" |
                    "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" |
                    "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" | "bin20" =>
                    Some(70),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" => Some(72),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" => Some(74),
                _ => None,
            },
            Self::M30SPlusVH50 => |bin| match bin {
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin6v1_G" |
                    "bin9v1_G" | "bin10v1_G" | "bin11v1_G" | "bin12v1_G" | "bin13v1_G" | "bin14v1_G"
                    | "bin15v1_G" | "bin16v1_G" | "bin17v1_G" | "bin18v1_G" | "bin19v1_G" |
                    "bin20v1_G" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" |
                    "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" |
                    "bin18" | "bin19" | "bin20" => Some(70),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" | "bin10v1_E" | "bin11v1_E" | "bin12v1_E" | "bin13v1_E" | "bin14v1_E"
                    | "bin15v1_E" | "bin16v1_E" | "bin17v1_E" | "bin18v1_E" | "bin19v1_E" |
                    "bin20v1_E" => Some(72),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" | "bin10v1_C" | "bin11v1_C" | "bin12v1_C" | "bin13v1_C" | "bin14v1_C"
                    | "bin15v1_C" | "bin16v1_C" | "bin17v1_C" | "bin18v1_C" | "bin19v1_C" |
                    "bin20v1_C" => Some(74),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin14v1_A"
                    | "bin15v1_A" | "bin16v1_A" | "bin17v1_A" | "bin18v1_A" | "bin19v1_A" |
                    "bin20v1_A" => Some(80),
                _ => None,
            },
            Self::M30SPlusVH60 => |bin| match bin {
                "bin1v1_G" | "bin1v1_N" | "bin1v1_P" | "bin2v1_G" | "bin2v1_J" | "bin2v1_M" |
                    "bin2v1_P" | "bin3v1_G" | "bin3v1_J" | "bin3v1_N" | "bin3v1_P" | "bin4v1_G" |
                    "bin4v1_J" | "bin4v1_M" | "bin4v1_P" | "bin4v1_W" | "bin5v1_F" | "bin5v1_J" |
                    "bin5v1_P" | "bin5v1_W" | "bin6v1_G" | "bin6v1_J" | "bin6v1_P" | "bin6v1_W" |
                    "bin9v1_G" | "bin9v1_L" | "bin10v1_F" | "bin10v1_G" | "bin11v1_E" | "bin11v1_G"
                    | "bin12v1_D" | "bin12v1_G" | "bin13v1_D" | "bin13v1_G" | "bin14v1_D" |
                    "bin14v1_G" | "bin15v1_G" | "bin16v1_G" | "bin17v1_G" | "bin1" | "bin2" | "bin3"
                    | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" |
                    "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" | "bin20" => Some(70),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_D" |
                    "bin9v1_D" | "bin10v1_D" | "bin11v1_D" | "bin15v1_E" | "bin16v1_E" | "bin17v1_E"
                    => Some(72),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" | "bin10v1_C" | "bin11v1_C" | "bin12v1_C" | "bin13v1_C" | "bin14v1_C"
                    | "bin15v1_C" | "bin16v1_C" | "bin17v1_C" => Some(74),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin14v1_A"
                    | "bin15v1_A" | "bin16v1_A" | "bin17v1_A" => Some(80),
                _ => None,
            },
            Self::M30SPlusVI30 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_A" | "bin1v1_E" | "bin2v1_A" | "bin2v1_E" | "bin3v1_A" | "bin3v1_E" |
                    "bin4v1_A" | "bin4v1_E" | "bin5v1_A" | "bin5v1_E" | "bin6v1_A" | "bin6v1_E" =>
                    Some(76),
                _ => None,
            },
            Self::M30SPlusVJ30 => |bin| match bin {
                "bin1v1_R" | "bin2v1_R" | "bin3v1_R" | "bin4v1_R" => Some(66),
                "bin1v1_M" | "bin2v1_M" | "bin3v1_M" | "bin4v1_M" | "bin11v1_J" | "bin12v1_J" |
                    "bin13v1_J" | "bin14v1_J" => Some(70),
                "bin10v1_L" | "bin11v1_G" | "bin12v1_G" | "bin13v1_G" | "bin14v1_E" | "bin14v1_G" =>
                    Some(72),
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin6v1_G" |
                    "bin9v1_G" | "bin10v1_G" | "bin15v1_G" | "bin16v1_G" | "bin17v1_G" | "bin1" |
                    "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(74),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" | "bin10v1_E" | "bin11v1_E" | "bin12v1_E" | "bin13v1_E" | "bin15v1_E"
                    | "bin16v1_E" | "bin17v1_E" => Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" | "bin10v1_C" | "bin11v1_C" | "bin12v1_C" | "bin13v1_C" | "bin14v1_C"
                    | "bin15v1_C" | "bin16v1_C" | "bin17v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin14v1_A"
                    | "bin15v1_A" | "bin16v1_A" | "bin17v1_A" => Some(80),
                _ => None,
            },
            Self::M30SPlusVJ40 => |bin| match bin {
                "bin15v1_H" | "bin15v1_P" => Some(70),
                "bin14v1_G" | "bin14v1_H" | "bin14v1_P" | "bin15v1_G" | "bin16v1_G" | "bin16v1_H" |
                    "bin16v1_P" | "bin17v1_G" | "bin17v1_H" | "bin18v1_G" | "bin18v1_H" |
                    "bin19v1_G" | "bin19v1_H" | "bin20v1_G" | "bin20v1_H" => Some(72),
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin6v1_G" |
                    "bin9v1_G" | "bin10v1_G" | "bin11v1_G" | "bin11v1_L" | "bin12v1_G" | "bin12v1_J"
                    | "bin13v1_G" | "bin13v1_J" | "bin15v1_E" | "bin16v1_E" | "bin17v1_E" |
                    "bin18v1_D" | "bin19v1_D" | "bin20v1_E" | "bin1" | "bin2" | "bin3" | "bin4" |
                    "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" |
                    "bin15" | "bin16" | "bin17" | "bin18" | "bin19" | "bin20" => Some(74),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" | "bin10v1_E" | "bin11v1_E" | "bin12v1_E" | "bin13v1_E" | "bin14v1_E"
                    => Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" | "bin10v1_C" | "bin11v1_C" | "bin12v1_C" | "bin13v1_C" | "bin14v1_C"
                    | "bin15v1_C" | "bin16v1_C" | "bin17v1_C" | "bin18v1_C" | "bin19v1_C" |
                    "bin20v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin14v1_A"
                    | "bin15v1_A" | "bin16v1_A" | "bin17v1_A" | "bin18v1_A" | "bin19v1_A" |
                    "bin20v1_A" => Some(80),
                _ => None,
            },
            Self::M30SV10 => |bin| match bin {
                "bin1v1_H" | "bin2v1_H" | "bin3v1_H" | "bin4v1_H" | "bin5v1_H" | "bin6v1_H" |
                    "bin9v1_H" | "bin10v1_H" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin1v1_G" | "bin2v1_E" | "bin2v1_F" | "bin2v1_G" |
                    "bin3v1_E" | "bin3v1_F" | "bin3v1_G" | "bin4v1_E" | "bin4v1_F" | "bin4v1_G" |
                    "bin5v1_E" | "bin5v1_F" | "bin5v1_G" | "bin6v1_E" | "bin6v1_F" | "bin6v1_G" |
                    "bin9v1_E" | "bin9v1_F" | "bin9v1_G" | "bin10v1_E" | "bin10v1_F" | "bin10v1_G" |
                    "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" =>
                    Some(72),
                "bin1v1_D" | "bin2v1_D" | "bin3v1_D" | "bin4v1_D" | "bin5v1_D" | "bin6v1_D" |
                    "bin9v1_D" | "bin10v1_D" => Some(78),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin2v1_A" | "bin2v1_B" | "bin2v1_C" |
                    "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin4v1_A" | "bin4v1_B" | "bin4v1_C" |
                    "bin5v1_A" | "bin5v1_B" | "bin5v1_C" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin10v1_A" | "bin10v1_B" | "bin10v1_C"
                    => Some(80),
                _ => None,
            },
            Self::M30SV20 => |bin| match bin {
                "bin1v1_G" | "bin1v1_H" | "bin2v1_G" | "bin2v1_H" | "bin3v1_G" | "bin3v1_H" |
                    "bin4v1_G" | "bin4v1_H" | "bin5v1_G" | "bin5v1_H" | "bin6v1_G" | "bin6v1_H" |
                    "bin9v1_G" | "bin9v1_H" | "bin9v1_J" | "bin9v1_K" | "bin9v1_L" | "bin9v1_M" |
                    "bin9v1_N" | "bin10v1_G" | "bin10v1_H" | "bin10v1_J" | "bin10v1_K" | "bin10v1_L"
                    | "bin10v1_M" | "bin10v1_N" | "bin11v1_G" | "bin11v1_H" | "bin11v1_J" |
                    "bin11v1_K" | "bin11v1_L" | "bin11v1_M" | "bin11v1_N" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin3v1_F" |
                    "bin4v1_E" | "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" | "bin6v1_F" |
                    "bin9v1_E" | "bin9v1_F" | "bin10v1_E" | "bin10v1_F" | "bin11v1_E" | "bin11v1_F"
                    | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" => Some(72),
                "bin1v1_D" | "bin2v1_D" | "bin3v1_D" | "bin4v1_D" | "bin5v1_D" | "bin6v1_D" |
                    "bin9v1_D" | "bin10v1_D" | "bin11v1_D" => Some(74),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin2v1_A" | "bin2v1_B" | "bin2v1_C" |
                    "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin4v1_A" | "bin4v1_B" | "bin4v1_C" |
                    "bin5v1_A" | "bin5v1_B" | "bin5v1_C" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin10v1_A" | "bin10v1_B" | "bin10v1_C" |
                    "bin11v1_A" | "bin11v1_B" | "bin11v1_C" => Some(80),
                _ => None,
            },
            Self::M30SV30 => |bin| match bin {
                "bin1v1_H" | "bin2v1_H" | "bin3v1_H" | "bin4v1_H" | "bin5v1_H" | "bin6v1_H" |
                    "bin9v1_H" | "bin10v1_H" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin1v1_G" | "bin2v1_E" | "bin2v1_F" | "bin2v1_G" |
                    "bin3v1_E" | "bin3v1_F" | "bin3v1_G" | "bin4v1_E" | "bin4v1_F" | "bin4v1_G" |
                    "bin5v1_E" | "bin5v1_F" | "bin5v1_G" | "bin6v1_E" | "bin6v1_F" | "bin6v1_G" |
                    "bin9v1_E" | "bin9v1_F" | "bin9v1_G" | "bin10v1_E" | "bin10v1_F" | "bin10v1_G" |
                    "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11"
                    | "bin12" | "bin13" => Some(72),
                "bin1v1_D" | "bin2v1_D" | "bin3v1_D" | "bin4v1_D" | "bin5v1_D" | "bin6v1_D" |
                    "bin9v1_D" | "bin10v1_D" => Some(78),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin2v1_A" | "bin2v1_B" | "bin2v1_C" |
                    "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin4v1_A" | "bin4v1_B" | "bin4v1_C" |
                    "bin5v1_A" | "bin5v1_B" | "bin5v1_C" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin10v1_A" | "bin10v1_B" | "bin10v1_C"
                    => Some(80),
                _ => None,
            },
            Self::M30SV40 => |bin| match bin {
                "bin1v1_H" | "bin2v1_H" | "bin3v1_H" | "bin4v1_H" | "bin5v1_H" | "bin6v1_H" |
                    "bin9v1_H" | "bin10v1_H" | "bin11v1_H" | "bin12v1_H" | "bin13v1_H" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin1v1_G" | "bin2v1_E" | "bin2v1_F" | "bin2v1_G" |
                    "bin3v1_E" | "bin3v1_F" | "bin3v1_G" | "bin4v1_E" | "bin4v1_F" | "bin4v1_G" |
                    "bin5v1_E" | "bin5v1_F" | "bin5v1_G" | "bin6v1_E" | "bin6v1_F" | "bin6v1_G" |
                    "bin9v1_E" | "bin9v1_F" | "bin9v1_G" | "bin10v1_E" | "bin10v1_F" | "bin10v1_G" |
                    "bin11v1_E" | "bin11v1_F" | "bin11v1_G" | "bin12v1_E" | "bin12v1_F" |
                    "bin12v1_G" | "bin13v1_E" | "bin13v1_F" | "bin13v1_G" | "bin1" | "bin2" | "bin3"
                    | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" =>
                    Some(72),
                "bin1v1_D" | "bin2v1_D" | "bin3v1_D" | "bin4v1_D" | "bin5v1_D" | "bin6v1_D" |
                    "bin9v1_D" | "bin10v1_D" | "bin11v1_D" | "bin12v1_D" | "bin13v1_D" => Some(78),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin2v1_A" | "bin2v1_B" | "bin2v1_C" |
                    "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin4v1_A" | "bin4v1_B" | "bin4v1_C" |
                    "bin5v1_A" | "bin5v1_B" | "bin5v1_C" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin10v1_A" | "bin10v1_B" | "bin10v1_C" |
                    "bin11v1_A" | "bin11v1_B" | "bin11v1_C" | "bin12v1_A" | "bin12v1_B" |
                    "bin12v1_C" | "bin13v1_A" | "bin13v1_B" | "bin13v1_C" => Some(80),
                _ => None,
            },
            Self::M30SV50 => |bin| match bin {
                "bin1v1_G" | "bin1v1_H" | "bin2v1_G" | "bin2v1_H" | "bin3v1_G" | "bin3v1_H" |
                    "bin4v1_G" | "bin4v1_H" | "bin5v1_G" | "bin5v1_H" | "bin6v1_G" | "bin6v1_H" |
                    "bin9v1_G" | "bin9v1_H" | "bin9v1_J" | "bin9v1_K" | "bin9v1_L" | "bin9v1_M" |
                    "bin9v1_N" | "bin10v1_G" | "bin10v1_H" | "bin10v1_J" | "bin10v1_K" | "bin10v1_L"
                    | "bin10v1_M" | "bin10v1_N" | "bin11v1_G" | "bin11v1_H" | "bin11v1_J" |
                    "bin11v1_K" | "bin11v1_L" | "bin11v1_M" | "bin11v1_N" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin3v1_F" |
                    "bin4v1_E" | "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" | "bin6v1_F" |
                    "bin9v1_E" | "bin9v1_F" | "bin10v1_E" | "bin10v1_F" | "bin11v1_E" | "bin11v1_F"
                    | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" => Some(72),
                "bin1v1_D" | "bin2v1_D" | "bin3v1_D" | "bin4v1_D" | "bin5v1_D" | "bin6v1_D" |
                    "bin9v1_D" | "bin10v1_D" | "bin11v1_D" => Some(74),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin2v1_A" | "bin2v1_B" | "bin2v1_C" |
                    "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin4v1_A" | "bin4v1_B" | "bin4v1_C" |
                    "bin5v1_A" | "bin5v1_B" | "bin5v1_C" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin10v1_A" | "bin10v1_B" | "bin10v1_C" |
                    "bin11v1_A" | "bin11v1_B" | "bin11v1_C" => Some(80),
                _ => None,
            },
            Self::M30SV60 => |bin| match bin {
                "bin1v1_H" | "bin2v1_H" | "bin3v1_H" | "bin4v1_H" | "bin5v1_H" | "bin6v1_H" |
                    "bin9v1_H" | "bin10v1_H" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin1v1_G" | "bin2v1_E" | "bin2v1_F" | "bin2v1_G" |
                    "bin3v1_E" | "bin3v1_F" | "bin3v1_G" | "bin4v1_E" | "bin4v1_F" | "bin4v1_G" |
                    "bin5v1_E" | "bin5v1_F" | "bin5v1_G" | "bin6v1_E" | "bin6v1_F" | "bin6v1_G" |
                    "bin9v1_E" | "bin9v1_F" | "bin9v1_G" | "bin10v1_E" | "bin10v1_F" | "bin10v1_G" |
                    "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11"
                    | "bin12" | "bin13" => Some(72),
                "bin1v1_D" | "bin2v1_D" | "bin3v1_D" | "bin4v1_D" | "bin5v1_D" | "bin6v1_D" |
                    "bin9v1_D" | "bin10v1_D" => Some(78),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin2v1_A" | "bin2v1_B" | "bin2v1_C" |
                    "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin4v1_A" | "bin4v1_B" | "bin4v1_C" |
                    "bin5v1_A" | "bin5v1_B" | "bin5v1_C" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin10v1_A" | "bin10v1_B" | "bin10v1_C"
                    => Some(80),
                _ => None,
            },
            Self::M30SV80 => |bin| match bin {
                "bin1v1_G" | "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin1v1_L" | "bin1v1_M" |
                    "bin1v1_N" | "bin2v1_G" | "bin2v1_H" | "bin2v1_J" | "bin2v1_K" | "bin2v1_L" |
                    "bin2v1_M" | "bin2v1_N" | "bin3v1_G" | "bin3v1_H" | "bin3v1_J" | "bin3v1_K" |
                    "bin3v1_L" | "bin3v1_M" | "bin3v1_N" | "bin4v1_G" | "bin4v1_H" | "bin4v1_J" |
                    "bin4v1_K" | "bin4v1_L" | "bin4v1_M" | "bin4v1_N" | "bin5v1_G" | "bin5v1_H" |
                    "bin5v1_J" | "bin5v1_K" | "bin5v1_L" | "bin5v1_M" | "bin5v1_N" | "bin6v1_G" |
                    "bin6v1_H" | "bin6v1_J" | "bin6v1_K" | "bin6v1_L" | "bin6v1_M" | "bin6v1_N" =>
                    Some(74),
                "bin1v1_D" | "bin1v1_E" | "bin1v1_F" | "bin2v1_D" | "bin2v1_E" | "bin2v1_F" |
                    "bin3v1_D" | "bin3v1_E" | "bin3v1_F" | "bin4v1_D" | "bin4v1_E" | "bin4v1_F" |
                    "bin5v1_D" | "bin5v1_E" | "bin5v1_F" | "bin6v1_D" | "bin6v1_E" | "bin6v1_F" |
                    "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" => Some(76),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin2v1_A" | "bin2v1_B" | "bin2v1_C" |
                    "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin4v1_A" | "bin4v1_B" | "bin4v1_C" |
                    "bin5v1_A" | "bin5v1_B" | "bin5v1_C" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" =>
                    Some(78),
                _ => None,
            },
            Self::M30SVE10 => |bin| match bin {
                "bin4v1_K" | "bin4v1_L" | "bin5v1_K" | "bin5v1_L" | "bin6v1_K" | "bin6v1_L" |
                    "bin9v1_J" | "bin9v1_K" | "bin9v1_L" => Some(72),
                "bin4v1_H" | "bin4v1_J" | "bin5v1_H" | "bin5v1_J" | "bin6v1_H" | "bin6v1_J" =>
                    Some(74),
                "bin4v1_F" | "bin4v1_G" | "bin5v1_F" | "bin5v1_G" | "bin6v1_F" | "bin6v1_G" |
                    "bin9v1_G" | "bin9v1_H" => Some(76),
                "bin4v1_D" | "bin4v1_E" | "bin5v1_D" | "bin5v1_E" | "bin6v1_D" | "bin6v1_E" |
                    "bin9v1_E" | "bin9v1_F" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" |
                    "bin9" => Some(78),
                "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin5v1_A" | "bin5v1_B" | "bin5v1_C" |
                    "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin9v1_A" | "bin9v1_B" | "bin9v1_C" |
                    "bin9v1_D" | "bin10v1_A" | "bin10v1_B" | "bin10v1_C" | "bin10v1_D" => Some(80),
                _ => None,
            },
            Self::M30SVE20 => |bin| match bin {
                "bin1v1_K" | "bin1v1_L" | "bin2v1_K" | "bin2v1_L" | "bin3v1_K" | "bin3v1_L" |
                    "bin4v1_K" | "bin4v1_L" | "bin5v1_K" | "bin5v1_L" | "bin6v1_K" | "bin6v1_L" |
                    "bin9v1_J" | "bin9v1_K" | "bin9v1_L" | "bin10v1_J" | "bin10v1_K" | "bin10v1_L"
                    => Some(72),
                "bin1v1_H" | "bin1v1_J" | "bin2v1_H" | "bin2v1_J" | "bin3v1_J" | "bin4v1_H" |
                    "bin4v1_J" | "bin5v1_H" | "bin5v1_J" | "bin6v1_H" | "bin6v1_J" => Some(74),
                "bin1v1_F" | "bin1v1_G" | "bin2v1_F" | "bin2v1_G" | "bin3v1_G" | "bin3v1_H" |
                    "bin4v1_F" | "bin4v1_G" | "bin5v1_F" | "bin5v1_G" | "bin6v1_F" | "bin6v1_G" |
                    "bin9v1_G" | "bin9v1_H" | "bin10v1_G" | "bin10v1_H" | "bin11v1_G" | "bin11v1_H"
                    | "bin12v1_G" | "bin12v1_H" => Some(76),
                "bin1v1_D" | "bin1v1_E" | "bin2v1_D" | "bin2v1_E" | "bin3v1_E" | "bin3v1_F" |
                    "bin4v1_D" | "bin4v1_E" | "bin5v1_D" | "bin5v1_E" | "bin6v1_D" | "bin6v1_E" |
                    "bin9v1_E" | "bin9v1_F" | "bin10v1_E" | "bin10v1_F" | "bin11v1_E" | "bin11v1_F"
                    | "bin12v1_E" | "bin12v1_F" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" |
                    "bin6" | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" |
                    "bin16" | "bin17" => Some(78),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin2v1_A" | "bin2v1_B" | "bin2v1_C" |
                    "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" | "bin4v1_A" | "bin4v1_B" |
                    "bin4v1_C" | "bin5v1_A" | "bin5v1_B" | "bin5v1_C" | "bin6v1_A" | "bin6v1_B" |
                    "bin6v1_C" | "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" |
                    "bin10v1_B" | "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" |
                    "bin11v1_C" | "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" |
                    "bin12v1_D" => Some(80),
                _ => None,
            },
            Self::M30SVE30 => |bin| match bin {
                "bin1v1_J" | "bin1v1_K" | "bin1v1_L" | "bin1v1_M" | "bin1v1_N" | "bin2v1_J" |
                    "bin2v1_K" | "bin2v1_L" | "bin2v1_M" | "bin2v1_N" | "bin3v1_J" | "bin3v1_K" |
                    "bin3v1_L" | "bin3v1_M" | "bin3v1_N" | "bin4v1_J" | "bin4v1_K" | "bin4v1_L" |
                    "bin4v1_M" | "bin4v1_N" => Some(72),
                "bin1v1_G" | "bin1v1_H" | "bin2v1_G" | "bin2v1_H" | "bin3v1_G" | "bin3v1_H" |
                    "bin4v1_G" | "bin4v1_H" | "bin5v1_G" | "bin5v1_H" | "bin6v1_G" | "bin6v1_H" |
                    "bin9v1_G" | "bin9v1_H" | "bin10v1_G" | "bin10v1_H" | "bin11v1_G" | "bin11v1_H"
                    | "bin12v1_G" | "bin12v1_H" | "bin13v1_G" | "bin13v1_H" => Some(76),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin3v1_F" |
                    "bin4v1_E" | "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" | "bin6v1_F" |
                    "bin9v1_E" | "bin9v1_F" | "bin10v1_E" | "bin10v1_F" | "bin11v1_E" | "bin11v1_F"
                    | "bin12v1_E" | "bin12v1_F" | "bin13v1_E" | "bin13v1_F" | "bin1" | "bin2" |
                    "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" |
                    "bin13" | "bin14" | "bin15" | "bin16" | "bin17" => Some(78),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" |
                    "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" |
                    "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" |
                    "bin13v1_A" | "bin13v1_B" | "bin13v1_C" | "bin13v1_D" => Some(80),
                _ => None,
            },
            Self::M30SVE40 => |bin| match bin {
                "bin1v1_G" | "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin1v1_L" | "bin1v1_M" |
                    "bin1v1_N" | "bin2v1_G" | "bin2v1_H" | "bin2v1_J" | "bin2v1_K" | "bin2v1_L" |
                    "bin2v1_M" | "bin2v1_N" | "bin3v1_F" | "bin3v1_G" | "bin3v1_H" | "bin3v1_J" |
                    "bin3v1_K" | "bin3v1_L" | "bin3v1_M" | "bin3v1_N" | "bin4v1_G" | "bin4v1_H" |
                    "bin4v1_J" | "bin4v1_K" | "bin4v1_L" | "bin4v1_M" | "bin4v1_N" | "bin5v1_G" |
                    "bin5v1_H" | "bin5v1_J" | "bin5v1_K" | "bin5v1_L" | "bin5v1_M" | "bin5v1_N" |
                    "bin6v1_G" | "bin6v1_H" | "bin6v1_J" | "bin6v1_K" | "bin6v1_L" | "bin6v1_M" |
                    "bin6v1_N" | "bin9v1_G" | "bin9v1_H" | "bin10v1_G" | "bin10v1_H" => Some(76),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin4v1_E" |
                    "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" | "bin6v1_F" | "bin9v1_E" |
                    "bin9v1_F" | "bin10v1_E" | "bin10v1_F" | "bin11v1_E" | "bin11v1_F" | "bin1" |
                    "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" => Some(78),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" |
                    "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" |
                    "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" |
                    "bin13v1_A" | "bin13v1_B" => Some(80),
                _ => None,
            },
            Self::M30SVE50 => |bin| match bin {
                "bin1v1_G" | "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin1v1_L" | "bin1v1_M" |
                    "bin1v1_N" | "bin2v1_G" | "bin2v1_H" | "bin2v1_J" | "bin2v1_K" | "bin2v1_L" |
                    "bin2v1_M" | "bin2v1_N" | "bin3v1_F" | "bin3v1_G" | "bin3v1_H" | "bin3v1_J" |
                    "bin3v1_K" | "bin3v1_L" | "bin3v1_M" | "bin3v1_N" | "bin4v1_G" | "bin4v1_H" |
                    "bin4v1_J" | "bin4v1_K" | "bin4v1_L" | "bin4v1_M" | "bin4v1_N" | "bin5v1_G" |
                    "bin5v1_H" | "bin5v1_J" | "bin5v1_K" | "bin5v1_L" | "bin5v1_M" | "bin5v1_N" |
                    "bin6v1_G" | "bin6v1_H" | "bin6v1_J" | "bin6v1_K" | "bin6v1_L" | "bin6v1_M" |
                    "bin6v1_N" | "bin9v1_G" | "bin9v1_H" | "bin10v1_G" | "bin10v1_H" | "bin11v1_G" |
                    "bin11v1_H" => Some(76),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin4v1_E" |
                    "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" | "bin6v1_F" | "bin9v1_E" |
                    "bin9v1_F" | "bin10v1_E" | "bin10v1_F" | "bin11v1_E" | "bin11v1_F" | "bin1" |
                    "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" => Some(78),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" |
                    "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" |
                    "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" |
                    "bin13v1_A" | "bin13v1_B" | "bin13v1_C" => Some(80),
                _ => None,
            },
            Self::M30SVF10 => |bin| match bin {
                "bin1v1_G" | "bin1v1_H" | "bin2v1_G" | "bin2v1_H" | "bin3v1_H" | "bin4v1_G" |
                    "bin4v1_H" | "bin5v1_G" | "bin5v1_H" | "bin6v1_G" | "bin6v1_H" | "bin9v1_G" |
                    "bin9v1_H" | "bin10v1_G" | "bin10v1_H" | "bin11v1_G" | "bin11v1_H" | "bin12v1_G"
                    | "bin12v1_H" | "bin13v1_G" | "bin13v1_H" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin3v1_F" |
                    "bin3v1_G" | "bin4v1_E" | "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" |
                    "bin6v1_F" | "bin9v1_E" | "bin9v1_F" | "bin10v1_E" | "bin10v1_F" | "bin11v1_E" |
                    "bin11v1_F" | "bin12v1_E" | "bin12v1_F" | "bin13v1_E" | "bin13v1_F" | "bin1" |
                    "bin2" | "bin3" | "bin4" | "bin5" | "bin6" => Some(72),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" |
                    "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" |
                    "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" |
                    "bin13v1_A" | "bin13v1_B" | "bin13v1_C" | "bin13v1_D" => Some(74),
                _ => None,
            },
            Self::M30SVF20 => |bin| match bin {
                "bin1v3_J" | "bin2v3_J" | "bin3v3_J" | "bin4v3_J" | "bin5v3_J" | "bin6v3_J" |
                    "bin9v3_J" | "bin10v3_J" | "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" |
                    "bin5v1_G" | "bin6v1_G" | "bin9v1_G" | "bin10v1_G" | "bin11v1_G" | "bin12v1_G" |
                    "bin13v1_G" | "bin14v1_G" | "bin15v1_G" => Some(70),
                "bin1v3_H" | "bin2v3_H" | "bin3v3_H" | "bin4v3_H" | "bin5v3_H" | "bin6v3_H" |
                    "bin9v3_H" | "bin10v3_H" | "bin1v1_D" | "bin2v1_D" | "bin3v1_D" | "bin4v1_D" |
                    "bin5v1_D" | "bin6v1_D" | "bin9v1_D" | "bin10v1_D" | "bin11v1_D" | "bin12v1_D" |
                    "bin13v1_D" | "bin14v1_D" | "bin15v1_D" | "bin1" | "bin2" | "bin3" | "bin4" |
                    "bin5" | "bin6" => Some(72),
                "bin1v3_F" | "bin2v3_F" | "bin3v3_F" | "bin4v3_F" | "bin5v3_F" | "bin6v3_F" |
                    "bin9v3_F" | "bin10v3_F" | "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" |
                    "bin5v1_A" | "bin6v1_A" | "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" |
                    "bin13v1_A" | "bin14v1_A" | "bin15v1_A" => Some(74),
                "bin1v3_D" | "bin2v3_D" | "bin3v3_D" | "bin4v3_D" | "bin5v3_D" | "bin6v3_D" |
                    "bin9v3_D" | "bin10v3_D" => Some(76),
                "bin1v3_C" | "bin2v3_C" | "bin3v3_C" | "bin4v3_C" | "bin5v3_C" | "bin6v3_C" |
                    "bin9v3_C" | "bin10v3_C" => Some(78),
                "bin1v3_A" | "bin2v3_A" | "bin3v3_A" | "bin4v3_A" | "bin5v3_A" | "bin6v3_A" |
                    "bin9v3_A" | "bin10v3_A" => Some(80),
                _ => None,
            },
            Self::M30SVF30 => |bin| match bin {
                "bin1v1_G" | "bin1v1_H" | "bin2v1_G" | "bin2v1_H" | "bin3v1_H" | "bin4v1_G" |
                    "bin4v1_H" | "bin5v1_G" | "bin5v1_H" | "bin6v1_G" | "bin6v1_H" | "bin9v1_G" |
                    "bin9v1_H" | "bin10v1_G" | "bin10v1_H" | "bin11v1_G" | "bin11v1_H" | "bin12v1_G"
                    | "bin12v1_H" | "bin13v1_G" | "bin13v1_H" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin3v1_F" |
                    "bin3v1_G" | "bin4v1_E" | "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" |
                    "bin6v1_F" | "bin9v1_E" | "bin9v1_F" | "bin10v1_E" | "bin10v1_F" | "bin11v1_E" |
                    "bin11v1_F" | "bin12v1_E" | "bin12v1_F" | "bin13v1_E" | "bin13v1_F" | "bin1" |
                    "bin2" | "bin3" | "bin4" | "bin5" | "bin6" => Some(72),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" |
                    "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" |
                    "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" |
                    "bin13v1_A" | "bin13v1_B" | "bin13v1_C" | "bin13v1_D" => Some(74),
                _ => None,
            },
            Self::M30SVG10 => |bin| match bin {
                "bin3v1_E" => Some(70),
                "bin3v1_A" | "bin3v1_D" | "bin4v1_A" | "bin4v1_D" | "bin4v1_E" | "bin5v1_A" |
                    "bin5v1_D" | "bin5v1_E" | "bin6v1_A" | "bin6v1_D" | "bin6v1_E" | "bin9v1_A" |
                    "bin9v1_D" | "bin9v1_E" | "bin10v1_A" | "bin10v1_D" | "bin10v1_E" | "bin11v1_A"
                    | "bin11v1_D" | "bin11v1_E" | "bin12v1_A" | "bin12v1_D" | "bin12v1_E" |
                    "bin13v1_A" | "bin13v1_D" | "bin13v1_E" | "bin14v1_A" | "bin14v1_D" |
                    "bin14v1_E" | "bin15v1_A" | "bin15v1_D" | "bin15v1_E" | "bin16v1_A" |
                    "bin16v1_D" | "bin16v1_E" | "bin17v1_A" | "bin17v1_D" | "bin17v1_E" |
                    "bin18v1_A" | "bin18v1_D" | "bin18v1_E" | "bin19v1_A" | "bin19v1_D" |
                    "bin19v1_E" | "bin20v1_A" | "bin20v1_D" | "bin20v1_E" | "bin21v1_A" |
                    "bin21v1_D" | "bin21v1_E" | "bin22v1_A" | "bin22v1_D" | "bin22v1_E" | "bin1" |
                    "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(72),
                _ => None,
            },
            Self::M30SVG20 => |bin| match bin {
                "bin1v1_A" | "bin1v1_D" | "bin1v1_E" | "bin1v1_H" | "bin2v1_A" | "bin2v1_D" |
                    "bin2v1_E" | "bin2v1_H" | "bin3v1_A" | "bin3v1_D" | "bin3v1_E" | "bin3v1_H" |
                    "bin4v1_A" | "bin4v1_D" | "bin4v1_E" | "bin5v1_A" | "bin5v1_D" | "bin5v1_E" |
                    "bin6v1_A" | "bin6v1_D" | "bin6v1_E" | "bin9v1_A" | "bin9v1_D" | "bin9v1_E" |
                    "bin10v1_A" | "bin10v1_D" | "bin10v1_E" | "bin11v1_A" | "bin11v1_D" |
                    "bin11v1_E" | "bin12v1_A" | "bin12v1_D" | "bin12v1_E" | "bin13v1_A" |
                    "bin13v1_D" | "bin13v1_E" | "bin14v1_A" | "bin14v1_D" | "bin14v1_E" |
                    "bin15v1_A" | "bin15v1_D" | "bin15v1_E" | "bin16v1_A" | "bin16v1_D" |
                    "bin16v1_E" | "bin17v1_A" | "bin17v1_D" | "bin17v1_E" | "bin18v1_A" |
                    "bin18v1_D" | "bin18v1_E" | "bin19v1_A" | "bin19v1_D" | "bin19v1_E" |
                    "bin20v1_A" | "bin20v1_D" | "bin20v1_E" | "bin21v1_A" | "bin21v1_D" |
                    "bin21v1_E" | "bin22v1_A" | "bin22v1_D" | "bin22v1_E" | "bin1" | "bin2" | "bin3"
                    | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" |
                    "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" | "bin20" => Some(72),
                _ => None,
            },
            Self::M30SVG30 => |bin| match bin {
                "bin1v1_H" | "bin2v1_H" | "bin3v1_H" | "bin4v1_H" | "bin5v1_H" | "bin6v1_H" |
                    "bin9v1_H" | "bin10v1_H" | "bin11v1_H" | "bin12v1_H" | "bin13v1_H" | "bin14v1_H"
                    | "bin15v1_H" | "bin16v1_H" | "bin17v1_H" | "bin18v1_H" | "bin1" | "bin2" |
                    "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" |
                    "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" | "bin20" =>
                    Some(70),
                "bin1v1_A" | "bin1v1_D" | "bin2v1_A" | "bin2v1_D" | "bin3v1_A" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_D" | "bin5v1_A" | "bin5v1_D" | "bin6v1_A" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_D" | "bin10v1_A" | "bin10v1_D" | "bin11v1_A" | "bin11v1_D"
                    | "bin12v1_A" | "bin12v1_D" | "bin13v1_A" | "bin13v1_D" | "bin14v1_A" |
                    "bin14v1_D" | "bin15v1_A" | "bin15v1_D" | "bin16v1_A" | "bin16v1_D" |
                    "bin17v1_A" | "bin17v1_D" | "bin18v1_A" | "bin18v1_D" => Some(72),
                _ => None,
            },
            Self::M30SVG40 => |bin| match bin {
                "bin1v1_H" | "bin2v1_H" | "bin3v1_H" | "bin4v1_H" | "bin5v1_H" | "bin6v1_H" |
                    "bin9v1_H" | "bin10v1_H" | "bin11v1_H" | "bin12v1_H" | "bin13v1_H" | "bin14v1_H"
                    | "bin15v1_H" | "bin16v1_H" | "bin17v1_H" | "bin18v1_H" | "bin1" | "bin2" |
                    "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" |
                    "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" | "bin20" =>
                    Some(70),
                "bin1v1_D" | "bin2v1_D" | "bin3v1_D" | "bin4v1_D" | "bin5v1_D" | "bin6v1_D" |
                    "bin9v1_D" | "bin10v1_D" | "bin11v1_D" | "bin12v1_D" | "bin13v1_D" | "bin14v1_D"
                    | "bin15v1_D" | "bin16v1_D" | "bin17v1_D" | "bin18v1_D" => Some(72),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin14v1_A"
                    | "bin15v1_A" | "bin16v1_A" | "bin17v1_A" | "bin18v1_A" => Some(74),
                _ => None,
            },
            Self::M30SVH10 => |bin| match bin {
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin6v1_G" |
                    "bin9v1_G" | "bin10v1_G" | "bin11v1_G" | "bin12v1_G" | "bin13v1_G" | "bin14v1_G"
                    | "bin15v1_G" | "bin16v1_G" | "bin17v1_G" | "bin18v1_G" | "bin19v1_G" |
                    "bin20v1_G" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" |
                    "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" |
                    "bin18" | "bin19" | "bin20" => Some(70),
                "bin1v1_A" | "bin1v1_D" | "bin1v1_E" | "bin2v1_A" | "bin2v1_D" | "bin2v1_E" |
                    "bin3v1_A" | "bin3v1_D" | "bin3v1_E" | "bin4v1_A" | "bin4v1_D" | "bin4v1_E" |
                    "bin5v1_A" | "bin5v1_D" | "bin5v1_E" | "bin6v1_A" | "bin6v1_D" | "bin6v1_E" |
                    "bin9v1_A" | "bin9v1_D" | "bin9v1_E" | "bin10v1_A" | "bin10v1_D" | "bin10v1_E" |
                    "bin11v1_A" | "bin11v1_D" | "bin11v1_E" | "bin12v1_A" | "bin12v1_D" |
                    "bin12v1_E" | "bin13v1_A" | "bin13v1_D" | "bin13v1_E" | "bin14v1_A" |
                    "bin14v1_D" | "bin14v1_E" | "bin15v1_A" | "bin15v1_D" | "bin15v1_E" |
                    "bin16v1_A" | "bin16v1_D" | "bin16v1_E" | "bin17v1_A" | "bin17v1_D" |
                    "bin17v1_E" | "bin18v1_A" | "bin18v1_D" | "bin18v1_E" | "bin19v1_A" |
                    "bin19v1_D" | "bin19v1_E" | "bin20v1_A" | "bin20v1_D" | "bin20v1_E" => Some(72),
                _ => None,
            },
            Self::M30SVH20 => |bin| match bin {
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin6v1_G" |
                    "bin9v1_G" | "bin10v1_G" | "bin11v1_G" | "bin12v1_G" | "bin13v1_G" | "bin13v1_M"
                    | "bin14v1_G" | "bin14v1_M" | "bin15v1_G" | "bin15v1_H" | "bin16v1_G" |
                    "bin16v1_M" | "bin17v1_G" | "bin17v1_M" | "bin18v1_G" | "bin18v1_M" |
                    "bin19v1_G" | "bin19v1_M" | "bin20v1_G" | "bin21v1_G" | "bin22v1_G" | "bin1" |
                    "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_A" | "bin1v1_D" | "bin1v1_E" | "bin2v1_A" | "bin2v1_D" | "bin2v1_E" |
                    "bin3v1_A" | "bin3v1_D" | "bin3v1_E" | "bin4v1_A" | "bin4v1_D" | "bin4v1_E" |
                    "bin5v1_A" | "bin5v1_D" | "bin5v1_E" | "bin6v1_A" | "bin6v1_D" | "bin6v1_E" |
                    "bin9v1_A" | "bin9v1_D" | "bin9v1_E" | "bin10v1_A" | "bin10v1_D" | "bin10v1_E" |
                    "bin11v1_A" | "bin11v1_D" | "bin11v1_E" | "bin12v1_A" | "bin12v1_D" |
                    "bin12v1_E" | "bin13v1_A" | "bin13v1_D" | "bin13v1_E" | "bin14v1_A" |
                    "bin14v1_D" | "bin14v1_E" | "bin15v1_A" | "bin15v1_D" | "bin15v1_E" |
                    "bin16v1_A" | "bin16v1_D" | "bin16v1_E" | "bin17v1_A" | "bin17v1_D" |
                    "bin17v1_E" | "bin18v1_A" | "bin18v1_D" | "bin18v1_E" | "bin19v1_A" |
                    "bin19v1_D" | "bin19v1_E" | "bin20v1_A" | "bin20v1_D" | "bin20v1_E" |
                    "bin21v1_A" | "bin21v1_D" | "bin21v1_E" | "bin22v1_A" | "bin22v1_D" |
                    "bin22v1_E" => Some(72),
                _ => None,
            },
            Self::M30SVH40 => |bin| match bin {
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin6v1_G" |
                    "bin9v1_G" | "bin10v1_G" | "bin11v1_G" | "bin12v1_G" | "bin13v1_G" | "bin14v1_G"
                    | "bin15v1_G" | "bin16v1_G" | "bin17v1_G" | "bin18v1_G" | "bin19v1_G" |
                    "bin20v1_G" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" |
                    "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" |
                    "bin18" | "bin19" | "bin20" => Some(70),
                "bin1v1_D" | "bin1v1_E" | "bin2v1_D" | "bin2v1_E" | "bin3v1_D" | "bin3v1_E" |
                    "bin4v1_D" | "bin4v1_E" | "bin5v1_D" | "bin5v1_E" | "bin6v1_D" | "bin6v1_E" |
                    "bin9v1_D" | "bin9v1_E" | "bin10v1_D" | "bin10v1_E" | "bin11v1_D" | "bin11v1_E"
                    | "bin12v1_D" | "bin12v1_E" | "bin13v1_D" | "bin13v1_E" | "bin14v1_D" |
                    "bin14v1_E" | "bin15v1_D" | "bin15v1_E" | "bin16v1_D" | "bin16v1_E" |
                    "bin17v1_D" | "bin17v1_E" | "bin18v1_D" | "bin18v1_E" | "bin19v1_D" |
                    "bin19v1_E" | "bin20v1_D" | "bin20v1_E" => Some(72),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin14v1_A"
                    | "bin15v1_A" | "bin16v1_A" | "bin17v1_A" | "bin18v1_A" | "bin19v1_A" |
                    "bin20v1_A" => Some(74),
                _ => None,
            },
            Self::M30SVH50 => |bin| match bin {
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin6v1_G" |
                    "bin9v1_G" | "bin10v1_G" | "bin11v1_G" | "bin12v1_G" | "bin13v1_G" | "bin14v1_G"
                    | "bin15v1_G" | "bin16v1_G" | "bin17v1_G" | "bin18v1_G" | "bin19v1_G" |
                    "bin20v1_G" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" |
                    "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" |
                    "bin18" | "bin19" | "bin20" => Some(70),
                "bin1v1_D" | "bin1v1_E" | "bin2v1_D" | "bin2v1_E" | "bin3v1_D" | "bin3v1_E" |
                    "bin4v1_D" | "bin4v1_E" | "bin5v1_D" | "bin5v1_E" | "bin6v1_D" | "bin6v1_E" |
                    "bin9v1_D" | "bin9v1_E" | "bin10v1_D" | "bin10v1_E" | "bin11v1_D" | "bin11v1_E"
                    | "bin12v1_D" | "bin12v1_E" | "bin13v1_D" | "bin13v1_E" | "bin14v1_D" |
                    "bin14v1_E" | "bin15v1_D" | "bin15v1_E" | "bin16v1_D" | "bin16v1_E" |
                    "bin17v1_D" | "bin17v1_E" | "bin18v1_D" | "bin18v1_E" | "bin19v1_D" |
                    "bin19v1_E" | "bin20v1_D" | "bin20v1_E" => Some(72),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin14v1_A"
                    | "bin15v1_A" | "bin16v1_A" | "bin17v1_A" | "bin18v1_A" | "bin19v1_A" |
                    "bin20v1_A" => Some(74),
                _ => None,
            },
            Self::M30SVI20 => |bin| match bin {
                "bin1v1_A" | "bin1v1_D" | "bin1v1_E" | "bin1v1_H" | "bin2v1_A" | "bin2v1_D" |
                    "bin2v1_E" | "bin2v1_H" | "bin3v1_A" | "bin3v1_D" | "bin3v1_E" | "bin3v1_H" |
                    "bin4v1_A" | "bin4v1_D" | "bin4v1_E" | "bin5v1_A" | "bin5v1_D" | "bin5v1_E" |
                    "bin6v1_A" | "bin6v1_D" | "bin6v1_E" | "bin9v1_A" | "bin9v1_D" | "bin9v1_E" |
                    "bin10v1_A" | "bin10v1_D" | "bin10v1_E" | "bin11v1_A" | "bin11v1_D" |
                    "bin11v1_E" | "bin12v1_A" | "bin12v1_D" | "bin12v1_E" | "bin13v1_A" |
                    "bin13v1_D" | "bin13v1_E" | "bin14v1_A" | "bin14v1_D" | "bin14v1_E" |
                    "bin15v1_A" | "bin15v1_D" | "bin15v1_E" | "bin16v1_A" | "bin16v1_D" |
                    "bin16v1_E" | "bin17v1_A" | "bin17v1_D" | "bin17v1_E" | "bin18v1_A" |
                    "bin18v1_D" | "bin18v1_E" | "bin19v1_A" | "bin19v1_D" | "bin19v1_E" |
                    "bin20v1_A" | "bin20v1_D" | "bin20v1_E" | "bin21v1_A" | "bin21v1_D" |
                    "bin21v1_E" | "bin22v1_A" | "bin22v1_D" | "bin22v1_E" | "bin1" | "bin2" | "bin3"
                    | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" |
                    "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" | "bin20" => Some(72),
                _ => None,
            },
            Self::M31V10 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" => Some(72),
                _ => None,
            },
            Self::M31V20 => |bin| match bin {
                "bin1v1_P" | "bin1v1_Q" | "bin1v1_R" | "bin1v1_S" | "bin1v1_T" | "bin2v1_P" |
                    "bin2v1_Q" | "bin2v1_R" | "bin2v1_S" | "bin2v1_T" => Some(66),
                "bin1v1_L" | "bin1v1_N" | "bin1v1_M" | "bin2v1_L" | "bin2v1_N" | "bin2v1_M" =>
                    Some(68),
                "bin1v1_G" | "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin2v1_G" | "bin2v1_H" |
                    "bin2v1_J" | "bin2v1_K" => Some(70),
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin1v1_E" | "bin1v1_F" |
                    "bin2v1_A" | "bin2v1_B" | "bin2v1_C" | "bin2v1_D" | "bin2v1_E" | "bin2v1_F" |
                    "bin6v1_A" | "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" |
                    "bin10v1_B" | "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" |
                    "bin11v1_C" | "bin11v1_D" | "bin11v1_E" | "bin11v1_F" | "bin11v1_G" |
                    "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" | "bin12v1_E" |
                    "bin12v1_F" | "bin12v1_G" | "bin13v1_A" | "bin13v1_B" | "bin13v1_C" |
                    "bin13v1_D" | "bin13v1_E" | "bin13v1_F" | "bin13v1_G" => Some(72),
                _ => None,
            },
            Self::M31LV10 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" => Some(50),
                _ => None,
            },
            Self::M31SPlusV10 => |bin| match bin {
                "bin1v1_G" | "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin1v1_L" | "bin1v1_M" |
                    "bin1v1_N" | "bin2v1_G" | "bin2v1_H" | "bin2v1_J" | "bin2v1_K" | "bin2v1_L" |
                    "bin2v1_M" | "bin2v1_N" | "bin3v1_F" | "bin3v1_G" | "bin3v1_H" | "bin3v1_J" |
                    "bin3v1_K" | "bin3v1_L" | "bin3v1_M" | "bin3v1_N" | "bin4v1_G" | "bin4v1_H" |
                    "bin4v1_J" | "bin4v1_K" | "bin4v1_L" | "bin4v1_M" | "bin4v1_N" | "bin5v1_G" |
                    "bin5v1_H" | "bin5v1_J" | "bin5v1_K" | "bin5v1_L" | "bin5v1_M" | "bin5v1_N" |
                    "bin6v1_G" | "bin6v1_H" | "bin6v1_J" | "bin6v1_K" | "bin6v1_L" | "bin6v1_M" |
                    "bin6v1_N" | "bin9v1_G" | "bin9v1_H" | "bin10v1_G" | "bin10v1_H" | "bin11v1_G" |
                    "bin11v1_H" | "bin12v1_G" | "bin12v1_H" | "bin13v1_G" | "bin13v1_H" |
                    "bin14v1_G" | "bin14v1_H" | "bin15v1_G" | "bin15v1_H" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin4v1_E" |
                    "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" | "bin6v1_F" | "bin9v1_E" |
                    "bin9v1_F" | "bin10v1_E" | "bin10v1_F" | "bin11v1_E" | "bin11v1_F" | "bin12v1_E"
                    | "bin12v1_F" | "bin13v1_E" | "bin13v1_F" | "bin14v1_E" | "bin14v1_F" |
                    "bin15v1_E" | "bin15v1_F" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6"
                    | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" |
                    "bin17" => Some(72),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" |
                    "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" |
                    "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" |
                    "bin13v1_A" | "bin13v1_B" | "bin13v1_C" | "bin13v1_D" | "bin14v1_A" |
                    "bin14v1_B" | "bin14v1_C" | "bin14v1_D" | "bin15v1_A" | "bin15v1_B" |
                    "bin15v1_C" | "bin15v1_D" => Some(74),
                _ => None,
            },
            Self::M31SPlusV20 => |bin| match bin {
                "bin1v1_G" | "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin1v1_L" | "bin1v1_M" |
                    "bin1v1_N" | "bin2v1_G" | "bin2v1_H" | "bin2v1_J" | "bin2v1_K" | "bin2v1_L" |
                    "bin2v1_M" | "bin2v1_N" | "bin3v1_F" | "bin3v1_G" | "bin3v1_H" | "bin3v1_J" |
                    "bin3v1_K" | "bin3v1_L" | "bin3v1_M" | "bin3v1_N" | "bin4v1_G" | "bin4v1_H" |
                    "bin4v1_J" | "bin4v1_K" | "bin4v1_L" | "bin4v1_M" | "bin4v1_N" | "bin5v1_G" |
                    "bin5v1_H" | "bin5v1_J" | "bin5v1_K" | "bin5v1_L" | "bin5v1_M" | "bin5v1_N" |
                    "bin6v1_G" | "bin6v1_H" | "bin6v1_J" | "bin6v1_K" | "bin6v1_L" | "bin6v1_M" |
                    "bin6v1_N" | "bin9v1_G" | "bin9v1_H" | "bin10v1_G" | "bin10v1_H" | "bin11v1_G" |
                    "bin11v1_H" | "bin12v1_G" | "bin12v1_H" | "bin13v1_G" | "bin13v1_H" |
                    "bin14v1_G" | "bin14v1_H" | "bin15v1_G" | "bin15v1_H" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin4v1_E" |
                    "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" | "bin6v1_F" | "bin9v1_E" |
                    "bin9v1_F" | "bin10v1_E" | "bin10v1_F" | "bin11v1_E" | "bin11v1_F" | "bin12v1_E"
                    | "bin12v1_F" | "bin13v1_E" | "bin13v1_F" | "bin14v1_E" | "bin14v1_F" |
                    "bin15v1_E" | "bin15v1_F" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6"
                    | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" |
                    "bin17" => Some(72),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" |
                    "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" |
                    "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" |
                    "bin13v1_A" | "bin13v1_B" | "bin13v1_C" | "bin13v1_D" | "bin14v1_A" |
                    "bin14v1_B" | "bin14v1_C" | "bin14v1_D" | "bin15v1_A" | "bin15v1_B" |
                    "bin15v1_C" | "bin15v1_D" => Some(74),
                _ => None,
            },
            Self::M31SPlusV30 => |bin| match bin {
                "bin1v1_G" | "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin1v1_L" | "bin1v1_M" |
                    "bin1v1_N" | "bin2v1_G" | "bin2v1_H" | "bin2v1_J" | "bin2v1_K" | "bin2v1_L" |
                    "bin2v1_M" | "bin2v1_N" | "bin3v1_F" | "bin3v1_G" | "bin3v1_H" | "bin3v1_J" |
                    "bin3v1_K" | "bin3v1_L" | "bin3v1_M" | "bin3v1_N" | "bin4v1_G" | "bin4v1_H" |
                    "bin4v1_J" | "bin4v1_K" | "bin4v1_L" | "bin4v1_M" | "bin4v1_N" | "bin5v1_G" |
                    "bin5v1_H" | "bin5v1_J" | "bin5v1_K" | "bin5v1_L" | "bin5v1_M" | "bin5v1_N" |
                    "bin6v1_G" | "bin6v1_H" | "bin6v1_J" | "bin6v1_K" | "bin6v1_L" | "bin6v1_M" |
                    "bin6v1_N" | "bin9v1_G" | "bin9v1_H" | "bin10v1_G" | "bin10v1_H" | "bin11v1_G" |
                    "bin11v1_H" | "bin12v1_G" | "bin12v1_H" | "bin13v1_G" | "bin13v1_H" |
                    "bin14v1_G" | "bin14v1_H" | "bin15v1_G" | "bin15v1_H" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin4v1_E" |
                    "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" | "bin6v1_F" | "bin9v1_E" |
                    "bin9v1_F" | "bin10v1_E" | "bin10v1_F" | "bin11v1_E" | "bin11v1_F" | "bin12v1_E"
                    | "bin12v1_F" | "bin13v1_E" | "bin13v1_F" | "bin14v1_E" | "bin14v1_F" |
                    "bin15v1_E" | "bin15v1_F" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6"
                    | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" |
                    "bin17" => Some(72),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" |
                    "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" |
                    "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" |
                    "bin13v1_A" | "bin13v1_B" | "bin13v1_C" | "bin13v1_D" | "bin14v1_A" |
                    "bin14v1_B" | "bin14v1_C" | "bin14v1_D" | "bin15v1_A" | "bin15v1_B" |
                    "bin15v1_C" | "bin15v1_D" => Some(74),
                _ => None,
            },
            Self::M31SPlusV40 => |bin| match bin {
                "bin1v1_G" | "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin1v1_L" | "bin1v1_M" |
                    "bin1v1_N" | "bin2v1_G" | "bin2v1_H" | "bin2v1_J" | "bin2v1_K" | "bin2v1_L" |
                    "bin2v1_M" | "bin2v1_N" | "bin3v1_F" | "bin3v1_G" | "bin3v1_H" | "bin3v1_J" |
                    "bin3v1_K" | "bin3v1_L" | "bin3v1_M" | "bin3v1_N" | "bin4v1_G" | "bin4v1_H" |
                    "bin4v1_J" | "bin4v1_K" | "bin4v1_L" | "bin4v1_M" | "bin4v1_N" | "bin5v1_G" |
                    "bin5v1_H" | "bin5v1_J" | "bin5v1_K" | "bin5v1_L" | "bin5v1_M" | "bin5v1_N" |
                    "bin6v1_G" | "bin6v1_H" | "bin6v1_J" | "bin6v1_K" | "bin6v1_L" | "bin6v1_M" |
                    "bin6v1_N" | "bin9v1_G" | "bin9v1_H" | "bin10v1_G" | "bin10v1_H" | "bin11v1_G" |
                    "bin11v1_H" | "bin12v1_G" | "bin12v1_H" | "bin13v1_G" | "bin13v1_H" |
                    "bin14v1_G" | "bin14v1_H" | "bin15v1_G" | "bin15v1_H" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin4v1_E" |
                    "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" | "bin6v1_F" | "bin9v1_E" |
                    "bin9v1_F" | "bin10v1_E" | "bin10v1_F" | "bin11v1_E" | "bin11v1_F" | "bin12v1_E"
                    | "bin12v1_F" | "bin13v1_E" | "bin13v1_F" | "bin14v1_E" | "bin14v1_F" |
                    "bin15v1_E" | "bin15v1_F" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6"
                    | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" |
                    "bin17" => Some(72),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" |
                    "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" |
                    "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" |
                    "bin13v1_A" | "bin13v1_B" | "bin13v1_C" | "bin13v1_D" | "bin14v1_A" |
                    "bin14v1_B" | "bin14v1_C" | "bin14v1_D" | "bin15v1_A" | "bin15v1_B" |
                    "bin15v1_C" | "bin15v1_D" => Some(74),
                _ => None,
            },
            Self::M31SPlusV50 => |bin| match bin {
                "bin1v1_H" | "bin1v1_G" | "bin2v1_G" | "bin2v1_H" | "bin3v1_G" | "bin3v1_H" |
                    "bin4v1_G" | "bin4v1_H" | "bin5v1_G" | "bin5v1_H" | "bin6v1_G" | "bin6v1_H" |
                    "bin9v1_G" | "bin9v1_H" | "bin10v1_G" | "bin10v1_H" | "bin11v1_G" | "bin11v1_H"
                    | "bin12v1_G" | "bin12v1_H" | "bin13v1_G" | "bin13v1_H" | "bin14v1_G" |
                    "bin14v1_H" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin3v1_F" |
                    "bin4v1_E" | "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" | "bin6v1_F" |
                    "bin9v1_E" | "bin9v1_F" | "bin10v1_E" | "bin10v1_F" | "bin11v1_E" | "bin11v1_F"
                    | "bin12v1_E" | "bin12v1_F" | "bin13v1_E" | "bin13v1_F" | "bin14v1_E" |
                    "bin14v1_F" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" => Some(72),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" |
                    "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" |
                    "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" |
                    "bin13v1_A" | "bin13v1_B" | "bin13v1_C" | "bin13v1_D" | "bin14v1_A" |
                    "bin14v1_B" | "bin14v1_C" | "bin14v1_D" => Some(74),
                _ => None,
            },
            Self::M31SPlusV60 => |bin| match bin {
                "bin1v1_G" | "bin1v1_H" | "bin2v1_G" | "bin2v1_H" | "bin3v1_G" | "bin3v1_H" |
                    "bin4v1_G" | "bin4v1_H" | "bin5v1_G" | "bin5v1_H" | "bin5v1_J" | "bin5v1_K" |
                    "bin5v1_L" | "bin5v1_M" | "bin5v1_N" | "bin6v1_H" | "bin6v1_J" | "bin6v1_K" |
                    "bin6v1_L" | "bin6v1_M" | "bin6v1_N" | "bin9v1_G" | "bin9v1_H" | "bin9v1_J" |
                    "bin9v1_K" | "bin9v1_L" | "bin9v1_M" | "bin9v1_N" | "bin10v1_G" | "bin10v1_H" |
                    "bin10v1_J" | "bin10v1_K" | "bin10v1_L" | "bin10v1_M" | "bin10v1_N" |
                    "bin11v1_G" | "bin11v1_H" | "bin11v1_J" | "bin11v1_K" | "bin11v1_L" |
                    "bin11v1_M" | "bin11v1_N" | "bin12v1_G" | "bin12v1_H" | "bin12v1_J" |
                    "bin12v1_K" | "bin12v1_L" | "bin12v1_M" | "bin12v1_N" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin3v1_F" |
                    "bin4v1_E" | "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" | "bin6v1_F" |
                    "bin6v1_G" | "bin9v1_E" | "bin9v1_F" | "bin10v1_E" | "bin10v1_F" | "bin11v1_E" |
                    "bin11v1_F" | "bin12v1_E" | "bin12v1_F" | "bin1" | "bin2" | "bin3" | "bin4" |
                    "bin5" | "bin6" => Some(72),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" |
                    "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" |
                    "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" => Some(74),
                _ => None,
            },
            Self::M31SPlusV80 => |bin| match bin {
                "bin1v1_G" | "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin1v1_L" | "bin1v1_M" |
                    "bin1v1_N" | "bin2v1_G" | "bin2v1_H" | "bin2v1_J" | "bin2v1_K" | "bin2v1_L" |
                    "bin2v1_M" | "bin2v1_N" | "bin3v1_F" | "bin3v1_G" | "bin3v1_H" | "bin3v1_J" |
                    "bin3v1_K" | "bin3v1_L" | "bin3v1_M" | "bin3v1_N" | "bin4v1_G" | "bin4v1_H" |
                    "bin4v1_J" | "bin4v1_K" | "bin4v1_L" | "bin4v1_M" | "bin4v1_N" | "bin5v1_G" |
                    "bin5v1_H" | "bin5v1_J" | "bin5v1_K" | "bin5v1_L" | "bin5v1_M" | "bin5v1_N" |
                    "bin6v1_G" | "bin6v1_H" | "bin6v1_J" | "bin6v1_K" | "bin6v1_L" | "bin6v1_M" |
                    "bin6v1_N" | "bin9v1_G" | "bin9v1_H" | "bin10v1_G" | "bin10v1_H" | "bin11v1_G" |
                    "bin11v1_H" | "bin12v1_G" | "bin12v1_H" | "bin13v1_G" | "bin13v1_H" |
                    "bin14v1_G" | "bin14v1_H" | "bin15v1_G" | "bin15v1_H" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin4v1_E" |
                    "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" | "bin6v1_F" | "bin9v1_E" |
                    "bin9v1_F" | "bin10v1_E" | "bin10v1_F" | "bin11v1_E" | "bin11v1_F" | "bin12v1_E"
                    | "bin12v1_F" | "bin13v1_E" | "bin13v1_F" | "bin14v1_E" | "bin14v1_F" |
                    "bin15v1_E" | "bin15v1_F" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6"
                    | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" |
                    "bin17" => Some(72),
                "bin1v1_D" | "bin2v1_D" | "bin3v1_D" | "bin4v1_D" | "bin5v1_D" | "bin6v1_D" |
                    "bin9v1_D" | "bin10v1_D" | "bin11v1_D" => Some(74),
                "bin12v1_C" | "bin12v1_D" | "bin13v1_C" | "bin13v1_D" | "bin14v1_C" | "bin14v1_D" |
                    "bin15v1_C" | "bin15v1_D" => Some(76),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin2v1_A" | "bin2v1_B" | "bin2v1_C" |
                    "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin4v1_A" | "bin4v1_B" | "bin4v1_C" |
                    "bin5v1_A" | "bin5v1_B" | "bin5v1_C" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin10v1_A" | "bin10v1_B" | "bin10v1_C" |
                    "bin11v1_A" | "bin11v1_B" | "bin11v1_C" => Some(78),
                "bin12v1_A" | "bin12v1_B" | "bin13v1_A" | "bin13v1_B" | "bin14v1_A" | "bin14v1_B" |
                    "bin15v1_A" | "bin15v1_B" => Some(80),
                _ => None,
            },
            Self::M31SPlusV90 => |bin| match bin {
                "bin1v1_G" | "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin1v1_L" | "bin1v1_M" |
                    "bin1v1_N" | "bin1v1_P" | "bin1v1_Q" | "bin1v1_U" | "bin1v1_V" | "bin1v1_W" |
                    "bin2v1_G" | "bin2v1_H" | "bin2v1_J" | "bin2v1_K" | "bin2v1_L" | "bin2v1_M" |
                    "bin2v1_N" | "bin2v1_P" | "bin2v1_Q" | "bin2v1_U" | "bin2v1_V" | "bin2v1_W" |
                    "bin3v1_H" | "bin3v1_J" | "bin3v1_K" | "bin3v1_L" | "bin3v1_M" | "bin3v1_N" |
                    "bin3v1_P" | "bin3v1_Q" | "bin3v1_U" | "bin3v1_V" | "bin3v1_W" | "bin4v1_G" |
                    "bin4v1_H" | "bin4v1_J" | "bin4v1_K" | "bin4v1_L" | "bin4v1_M" | "bin4v1_N" |
                    "bin4v1_P" | "bin4v1_Q" | "bin4v1_U" | "bin4v1_V" | "bin4v1_W" | "bin5v1_G" |
                    "bin5v1_H" | "bin5v1_J" | "bin5v1_K" | "bin5v1_L" | "bin5v1_M" | "bin5v1_N" |
                    "bin5v1_P" | "bin5v1_Q" | "bin5v1_U" | "bin5v1_V" | "bin5v1_W" | "bin6v1_G" |
                    "bin6v1_H" | "bin6v1_J" | "bin6v1_K" | "bin6v1_L" | "bin6v1_M" | "bin6v1_N" |
                    "bin6v1_P" | "bin6v1_Q" | "bin6v1_U" | "bin6v1_V" | "bin6v1_W" | "bin9v1_G" |
                    "bin9v1_H" | "bin9v1_J" | "bin9v1_K" | "bin9v1_L" | "bin9v1_M" | "bin9v1_N" |
                    "bin9v1_P" | "bin9v1_Q" | "bin9v1_U" | "bin9v1_V" | "bin9v1_W" | "bin10v1_G" |
                    "bin10v1_H" | "bin10v1_J" | "bin10v1_K" | "bin10v1_L" | "bin10v1_M" |
                    "bin10v1_N" | "bin10v1_P" | "bin10v1_Q" | "bin10v1_U" | "bin10v1_V" |
                    "bin10v1_W" | "bin11v1_G" | "bin11v1_H" | "bin11v1_J" | "bin11v1_K" |
                    "bin11v1_L" | "bin11v1_M" | "bin11v1_N" | "bin12v1_G" | "bin12v1_H" |
                    "bin12v1_J" | "bin12v1_K" | "bin12v1_L" | "bin12v1_M" | "bin12v1_N" |
                    "bin13v1_G" | "bin13v1_H" | "bin13v1_J" | "bin13v1_K" | "bin13v1_L" |
                    "bin13v1_M" | "bin13v1_N" | "bin14v1_G" | "bin14v1_H" | "bin14v1_J" |
                    "bin14v1_K" | "bin14v1_L" | "bin14v1_M" | "bin14v1_N" | "bin15v1_G" |
                    "bin15v1_H" | "bin15v1_J" | "bin15v1_K" | "bin15v1_L" | "bin15v1_M" |
                    "bin15v1_N" | "bin16v1_G" | "bin16v1_H" | "bin16v1_J" | "bin16v1_K" |
                    "bin16v1_L" | "bin16v1_M" | "bin16v1_N" | "bin17v1_G" | "bin17v1_H" |
                    "bin17v1_J" | "bin17v1_K" | "bin17v1_L" | "bin17v1_M" | "bin17v1_N" |
                    "bin18v1_G" | "bin18v1_H" | "bin18v1_J" | "bin18v1_K" | "bin18v1_L" |
                    "bin18v1_M" | "bin18v1_N" | "bin19v1_G" | "bin19v1_H" | "bin19v1_J" |
                    "bin19v1_K" | "bin19v1_L" | "bin19v1_M" | "bin19v1_N" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin3v1_F" |
                    "bin3v1_G" | "bin4v1_E" | "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" |
                    "bin6v1_F" | "bin9v1_E" | "bin9v1_F" | "bin10v1_E" | "bin10v1_F" | "bin11v1_E" |
                    "bin11v1_F" | "bin12v1_E" | "bin12v1_F" | "bin13v1_E" | "bin13v1_F" |
                    "bin14v1_E" | "bin14v1_F" | "bin15v1_E" | "bin15v1_F" | "bin16v1_E" |
                    "bin16v1_F" | "bin17v1_E" | "bin17v1_F" | "bin18v1_E" | "bin18v1_F" |
                    "bin19v1_E" | "bin19v1_F" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6"
                    | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" |
                    "bin17" => Some(72),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" |
                    "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" |
                    "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" |
                    "bin13v1_A" | "bin13v1_B" | "bin13v1_C" | "bin13v1_D" | "bin14v1_A" |
                    "bin14v1_B" | "bin14v1_C" | "bin14v1_D" | "bin15v1_A" | "bin15v1_B" |
                    "bin15v1_C" | "bin15v1_D" | "bin16v1_A" | "bin16v1_B" | "bin16v1_C" |
                    "bin16v1_D" | "bin17v1_A" | "bin17v1_B" | "bin17v1_C" | "bin17v1_D" |
                    "bin18v1_A" | "bin18v1_B" | "bin18v1_C" | "bin18v1_D" | "bin19v1_A" |
                    "bin19v1_B" | "bin19v1_C" | "bin19v1_D" => Some(74),
                _ => None,
            },
            Self::M31SPlusVA0 => |bin| match bin {
                "bin1v1_G" | "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin1v1_L" | "bin1v1_M" |
                    "bin1v1_N" | "bin2v1_G" | "bin2v1_H" | "bin2v1_J" | "bin2v1_K" | "bin2v1_L" |
                    "bin2v1_M" | "bin2v1_N" | "bin3v1_F" | "bin3v1_G" | "bin3v1_H" | "bin3v1_J" |
                    "bin3v1_K" | "bin3v1_L" | "bin3v1_M" | "bin3v1_N" | "bin4v1_G" | "bin4v1_H" |
                    "bin4v1_J" | "bin4v1_K" | "bin4v1_L" | "bin4v1_M" | "bin4v1_N" | "bin5v1_G" |
                    "bin5v1_H" | "bin5v1_J" | "bin5v1_K" | "bin5v1_L" | "bin5v1_M" | "bin5v1_N" |
                    "bin6v1_G" | "bin6v1_H" | "bin6v1_J" | "bin6v1_K" | "bin6v1_L" | "bin6v1_M" |
                    "bin6v1_N" | "bin9v1_G" | "bin9v1_H" | "bin10v1_G" | "bin10v1_H" | "bin11v1_G" |
                    "bin11v1_H" | "bin12v1_G" | "bin12v1_H" | "bin13v1_G" | "bin13v1_H" |
                    "bin14v1_G" | "bin14v1_H" | "bin15v1_G" | "bin15v1_H" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin4v1_E" |
                    "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" | "bin6v1_F" | "bin9v1_E" |
                    "bin9v1_F" | "bin10v1_E" | "bin10v1_F" | "bin11v1_E" | "bin11v1_F" | "bin12v1_E"
                    | "bin12v1_F" | "bin13v1_E" | "bin13v1_F" | "bin14v1_E" | "bin14v1_F" |
                    "bin15v1_E" | "bin15v1_F" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6"
                    | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" |
                    "bin17" => Some(72),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" |
                    "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" |
                    "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" |
                    "bin13v1_A" | "bin13v1_B" | "bin13v1_C" | "bin13v1_D" | "bin14v1_A" |
                    "bin14v1_B" | "bin14v1_C" | "bin14v1_D" | "bin15v1_A" | "bin15v1_B" |
                    "bin15v1_C" | "bin15v1_D" => Some(74),
                _ => None,
            },
            Self::M31SPlusVE10 => |bin| match bin {
                "bin1v1_D" | "bin1v1_E" | "bin1v1_F" | "bin1v1_G" | "bin1v1_H" | "bin1v1_J" |
                    "bin1v1_K" | "bin1v1_L" | "bin1v1_M" | "bin1v1_N" | "bin1v1_P" | "bin1v1_Q" |
                    "bin1v1_R" | "bin1v1_S" | "bin1v1_T" | "bin1v1_U" | "bin1v1_V" | "bin1v1_W" |
                    "bin2v1_D" | "bin2v1_E" | "bin2v1_F" | "bin2v1_G" | "bin2v1_H" | "bin2v1_J" |
                    "bin2v1_K" | "bin2v1_L" | "bin2v1_M" | "bin2v1_N" | "bin2v1_P" | "bin2v1_Q" |
                    "bin2v1_R" | "bin2v1_S" | "bin2v1_T" | "bin2v1_U" | "bin2v1_V" | "bin2v1_W" |
                    "bin3v1_D" | "bin3v1_E" | "bin3v1_F" | "bin3v1_G" | "bin3v1_H" | "bin3v1_J" |
                    "bin3v1_K" | "bin3v1_L" | "bin3v1_M" | "bin3v1_N" | "bin3v1_P" | "bin3v1_Q" |
                    "bin3v1_R" | "bin3v1_S" | "bin3v1_T" | "bin3v1_U" | "bin3v1_V" | "bin3v1_W" |
                    "bin4v1_D" | "bin4v1_E" | "bin4v1_F" | "bin4v1_G" | "bin4v1_H" | "bin4v1_J" |
                    "bin4v1_K" | "bin4v1_L" | "bin4v1_M" | "bin4v1_N" | "bin4v1_P" | "bin4v1_Q" |
                    "bin4v1_R" | "bin4v1_S" | "bin4v1_T" | "bin4v1_U" | "bin4v1_V" | "bin4v1_W" |
                    "bin5v1_D" | "bin5v1_E" | "bin5v1_F" | "bin5v1_G" | "bin5v1_H" | "bin5v1_J" |
                    "bin5v1_K" | "bin5v1_L" | "bin5v1_M" | "bin5v1_N" | "bin5v1_P" | "bin5v1_Q" |
                    "bin5v1_R" | "bin5v1_S" | "bin5v1_T" | "bin5v1_U" | "bin5v1_V" | "bin5v1_W" |
                    "bin6v1_D" | "bin6v1_E" | "bin6v1_F" | "bin6v1_G" | "bin6v1_H" | "bin6v1_J" |
                    "bin6v1_K" | "bin6v1_L" | "bin6v1_M" | "bin6v1_N" | "bin6v1_P" | "bin6v1_Q" |
                    "bin6v1_R" | "bin6v1_S" | "bin6v1_T" | "bin6v1_U" | "bin6v1_V" | "bin6v1_W" |
                    "bin9v1_D" | "bin9v1_E" | "bin9v1_F" | "bin9v1_G" | "bin9v1_H" | "bin9v1_J" |
                    "bin9v1_K" | "bin9v1_L" | "bin9v1_M" | "bin9v1_N" | "bin10v1_D" | "bin10v1_E" |
                    "bin10v1_F" | "bin10v1_G" | "bin10v1_H" | "bin10v1_J" | "bin10v1_K" |
                    "bin10v1_L" | "bin10v1_M" | "bin10v1_N" | "bin11v1_D" | "bin11v1_E" |
                    "bin11v1_F" | "bin11v1_G" | "bin11v1_H" | "bin11v1_J" | "bin11v1_K" |
                    "bin11v1_L" | "bin11v1_M" | "bin11v1_N" | "bin12v1_D" | "bin12v1_E" |
                    "bin12v1_F" | "bin12v1_G" | "bin12v1_H" | "bin12v1_J" | "bin12v1_K" |
                    "bin12v1_L" | "bin12v1_M" | "bin12v1_N" | "bin13v1_D" | "bin13v1_E" |
                    "bin13v1_F" | "bin13v1_G" | "bin13v1_H" | "bin13v1_J" | "bin13v1_K" |
                    "bin13v1_L" | "bin13v1_M" | "bin13v1_N" | "bin14v1_D" | "bin14v1_E" |
                    "bin14v1_F" | "bin14v1_G" | "bin14v1_H" | "bin14v1_J" | "bin14v1_K" |
                    "bin14v1_L" | "bin14v1_M" | "bin14v1_N" | "bin15v1_D" | "bin15v1_E" |
                    "bin15v1_F" | "bin15v1_G" | "bin15v1_H" | "bin15v1_J" | "bin15v1_K" |
                    "bin15v1_L" | "bin15v1_M" | "bin15v1_N" | "bin1" | "bin2" | "bin3" | "bin4" |
                    "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" |
                    "bin15" | "bin16" | "bin17" => Some(72),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin2v1_A" | "bin2v1_B" | "bin2v1_C" |
                    "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin4v1_A" | "bin4v1_B" | "bin4v1_C" |
                    "bin5v1_A" | "bin5v1_B" | "bin5v1_C" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin10v1_A" | "bin10v1_B" | "bin10v1_C" |
                    "bin11v1_A" | "bin11v1_B" | "bin11v1_C" | "bin12v1_A" | "bin12v1_B" |
                    "bin12v1_C" | "bin13v1_A" | "bin13v1_B" | "bin13v1_C" | "bin14v1_A" |
                    "bin14v1_B" | "bin14v1_C" | "bin15v1_A" | "bin15v1_B" | "bin15v1_C" => Some(74),
                _ => None,
            },
            Self::M31SPlusVE20 => |bin| match bin {
                "bin1v1_E" | "bin1v1_F" | "bin1v1_G" | "bin1v1_H" | "bin1v1_J" | "bin1v1_K" |
                    "bin1v1_L" | "bin1v1_M" | "bin1v1_N" | "bin1v1_P" | "bin1v1_Q" | "bin1v1_R" |
                    "bin1v1_S" | "bin1v1_T" | "bin1v1_U" | "bin1v1_V" | "bin1v1_W" | "bin2v1_E" |
                    "bin2v1_F" | "bin2v1_G" | "bin2v1_H" | "bin2v1_J" | "bin2v1_K" | "bin2v1_L" |
                    "bin2v1_M" | "bin2v1_N" | "bin2v1_P" | "bin2v1_Q" | "bin2v1_R" | "bin2v1_S" |
                    "bin2v1_T" | "bin2v1_U" | "bin2v1_V" | "bin2v1_W" | "bin3v1_E" | "bin3v1_F" |
                    "bin3v1_G" | "bin3v1_H" | "bin3v1_J" | "bin3v1_K" | "bin3v1_L" | "bin3v1_M" |
                    "bin3v1_N" | "bin3v1_P" | "bin3v1_Q" | "bin3v1_R" | "bin3v1_S" | "bin3v1_T" |
                    "bin3v1_U" | "bin3v1_V" | "bin3v1_W" | "bin4v1_E" | "bin4v1_F" | "bin4v1_G" |
                    "bin4v1_H" | "bin4v1_J" | "bin4v1_K" | "bin4v1_L" | "bin4v1_M" | "bin4v1_N" |
                    "bin4v1_P" | "bin4v1_Q" | "bin4v1_R" | "bin4v1_S" | "bin4v1_T" | "bin4v1_U" |
                    "bin4v1_V" | "bin4v1_W" | "bin5v1_E" | "bin5v1_F" | "bin5v1_G" | "bin5v1_H" |
                    "bin5v1_J" | "bin5v1_K" | "bin5v1_L" | "bin5v1_M" | "bin5v1_N" | "bin5v1_P" |
                    "bin5v1_Q" | "bin5v1_R" | "bin5v1_S" | "bin5v1_T" | "bin5v1_U" | "bin5v1_V" |
                    "bin5v1_W" | "bin6v1_E" | "bin6v1_F" | "bin6v1_G" | "bin6v1_H" | "bin6v1_J" |
                    "bin6v1_K" | "bin6v1_L" | "bin6v1_M" | "bin6v1_N" | "bin6v1_P" | "bin6v1_Q" |
                    "bin6v1_R" | "bin6v1_S" | "bin6v1_T" | "bin6v1_U" | "bin6v1_V" | "bin6v1_W" |
                    "bin9v1_E" | "bin9v1_F" | "bin9v1_G" | "bin9v1_H" | "bin9v1_J" | "bin9v1_K" |
                    "bin9v1_L" | "bin9v1_M" | "bin9v1_N" | "bin10v1_E" | "bin10v1_F" | "bin10v1_G" |
                    "bin10v1_H" | "bin10v1_J" | "bin10v1_K" | "bin10v1_L" | "bin10v1_M" |
                    "bin10v1_N" | "bin11v1_E" | "bin11v1_F" | "bin11v1_G" | "bin11v1_H" |
                    "bin11v1_J" | "bin11v1_K" | "bin11v1_L" | "bin11v1_M" | "bin11v1_N" |
                    "bin12v1_E" | "bin12v1_F" | "bin12v1_G" | "bin12v1_H" | "bin12v1_J" |
                    "bin12v1_K" | "bin12v1_L" | "bin12v1_M" | "bin12v1_N" | "bin13v1_E" |
                    "bin13v1_F" | "bin13v1_G" | "bin13v1_H" | "bin13v1_J" | "bin13v1_K" |
                    "bin13v1_L" | "bin13v1_M" | "bin13v1_N" | "bin14v1_E" | "bin14v1_F" |
                    "bin14v1_G" | "bin14v1_H" | "bin14v1_J" | "bin14v1_K" | "bin14v1_L" |
                    "bin14v1_M" | "bin14v1_N" | "bin15v1_E" | "bin15v1_F" | "bin15v1_G" |
                    "bin15v1_H" | "bin15v1_J" | "bin15v1_K" | "bin15v1_L" | "bin15v1_M" |
                    "bin15v1_N" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" |
                    "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" =>
                    Some(72),
                "bin1v1_D" | "bin2v1_D" | "bin3v1_D" | "bin4v1_D" | "bin5v1_D" | "bin6v1_D" |
                    "bin9v1_D" | "bin10v1_D" | "bin11v1_D" | "bin12v1_D" | "bin13v1_D" | "bin14v1_D"
                    | "bin15v1_D" => Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" | "bin10v1_C" | "bin11v1_C" | "bin12v1_C" | "bin13v1_C" | "bin14v1_C"
                    | "bin15v1_C" => Some(78),
                "bin1v1_A" | "bin1v1_B" | "bin2v1_A" | "bin2v1_B" | "bin3v1_A" | "bin3v1_B" |
                    "bin4v1_A" | "bin4v1_B" | "bin5v1_A" | "bin5v1_B" | "bin6v1_A" | "bin6v1_B" |
                    "bin9v1_A" | "bin9v1_B" | "bin10v1_A" | "bin10v1_B" | "bin11v1_A" | "bin11v1_B"
                    | "bin12v1_A" | "bin12v1_B" | "bin13v1_A" | "bin13v1_B" | "bin14v1_A" |
                    "bin14v1_B" | "bin15v1_A" | "bin15v1_B" => Some(80),
                _ => None,
            },
            Self::M31SPlusVE30 => |bin| match bin {
                "bin1v1_L" | "bin1v1_M" | "bin1v1_N" | "bin1v1_P" | "bin1v1_Q" | "bin1v1_R" |
                    "bin1v1_S" | "bin1v1_T" | "bin1v1_U" | "bin1v1_V" | "bin1v1_W" | "bin2v1_L" |
                    "bin2v1_M" | "bin2v1_N" | "bin2v1_P" | "bin2v1_Q" | "bin2v1_R" | "bin2v1_S" |
                    "bin2v1_T" | "bin2v1_U" | "bin2v1_V" | "bin2v1_W" | "bin3v1_L" | "bin3v1_M" |
                    "bin3v1_N" | "bin3v1_P" | "bin3v1_Q" | "bin3v1_R" | "bin3v1_S" | "bin3v1_T" |
                    "bin3v1_U" | "bin3v1_V" | "bin3v1_W" | "bin4v1_L" | "bin4v1_M" | "bin4v1_N" |
                    "bin4v1_P" | "bin4v1_Q" | "bin4v1_R" | "bin4v1_S" | "bin4v1_T" | "bin4v1_U" |
                    "bin4v1_V" | "bin4v1_W" | "bin5v1_L" | "bin5v1_M" | "bin5v1_N" | "bin5v1_P" |
                    "bin5v1_Q" | "bin5v1_R" | "bin5v1_S" | "bin5v1_T" | "bin5v1_U" | "bin5v1_V" |
                    "bin5v1_W" | "bin6v1_L" | "bin6v1_M" | "bin6v1_N" | "bin6v1_P" | "bin6v1_Q" |
                    "bin6v1_R" | "bin6v1_S" | "bin6v1_T" | "bin6v1_U" | "bin6v1_V" | "bin6v1_W" |
                    "bin9v1_L" | "bin9v1_M" | "bin9v1_N" | "bin10v1_L" | "bin10v1_M" | "bin10v1_N" |
                    "bin11v1_L" | "bin11v1_M" | "bin11v1_N" | "bin12v1_L" | "bin12v1_M" |
                    "bin12v1_N" | "bin13v1_L" | "bin13v1_M" | "bin13v1_N" | "bin14v1_L" |
                    "bin14v1_M" | "bin14v1_N" | "bin15v1_L" | "bin15v1_M" | "bin15v1_N" => Some(72),
                "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin2v1_H" | "bin2v1_J" | "bin2v1_K" |
                    "bin3v1_H" | "bin3v1_J" | "bin3v1_K" | "bin4v1_H" | "bin4v1_J" | "bin4v1_K" |
                    "bin5v1_H" | "bin5v1_J" | "bin5v1_K" | "bin6v1_H" | "bin6v1_J" | "bin6v1_K" |
                    "bin9v1_H" | "bin9v1_J" | "bin9v1_K" | "bin10v1_H" | "bin10v1_J" | "bin10v1_K" |
                    "bin11v1_H" | "bin11v1_J" | "bin11v1_K" | "bin12v1_H" | "bin12v1_J" |
                    "bin12v1_K" | "bin13v1_H" | "bin13v1_J" | "bin13v1_K" | "bin14v1_H" |
                    "bin14v1_J" | "bin14v1_K" | "bin15v1_H" | "bin15v1_J" | "bin15v1_K" => Some(74),
                "bin1v1_E" | "bin1v1_F" | "bin1v1_G" | "bin2v1_E" | "bin2v1_F" | "bin2v1_G" |
                    "bin3v1_E" | "bin3v1_F" | "bin3v1_G" | "bin4v1_E" | "bin4v1_F" | "bin4v1_G" |
                    "bin5v1_E" | "bin5v1_F" | "bin5v1_G" | "bin6v1_E" | "bin6v1_F" | "bin6v1_G" |
                    "bin9v1_E" | "bin9v1_F" | "bin9v1_G" | "bin10v1_E" | "bin10v1_F" | "bin10v1_G" |
                    "bin11v1_E" | "bin11v1_F" | "bin11v1_G" | "bin12v1_E" | "bin12v1_F" |
                    "bin12v1_G" | "bin13v1_E" | "bin13v1_F" | "bin13v1_G" | "bin14v1_E" |
                    "bin14v1_F" | "bin14v1_G" | "bin15v1_E" | "bin15v1_F" | "bin15v1_G" | "bin1" |
                    "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" => Some(76),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" |
                    "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" |
                    "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" |
                    "bin13v1_A" | "bin13v1_B" | "bin13v1_C" | "bin13v1_D" | "bin14v1_A" |
                    "bin14v1_B" | "bin14v1_C" | "bin14v1_D" | "bin15v1_A" | "bin15v1_B" |
                    "bin15v1_C" | "bin15v1_D" => Some(80),
                _ => None,
            },
            Self::M31SPlusVE40 => |bin| match bin {
                "bin1v1_L" | "bin1v1_M" | "bin1v1_N" | "bin1v1_P" | "bin1v1_Q" | "bin1v1_R" |
                    "bin1v1_S" | "bin1v1_T" | "bin1v1_U" | "bin1v1_V" | "bin1v1_W" | "bin2v1_L" |
                    "bin2v1_M" | "bin2v1_N" | "bin3v1_L" | "bin3v1_M" | "bin3v1_N" | "bin4v1_L" |
                    "bin4v1_M" | "bin4v1_N" | "bin5v1_L" | "bin5v1_M" | "bin5v1_N" | "bin6v1_L" |
                    "bin6v1_M" | "bin6v1_N" | "bin9v1_L" | "bin9v1_M" | "bin9v1_N" | "bin10v1_L" |
                    "bin10v1_M" | "bin10v1_N" => Some(72),
                "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin2v1_H" | "bin2v1_J" | "bin2v1_K" |
                    "bin3v1_H" | "bin3v1_J" | "bin3v1_K" | "bin4v1_H" | "bin4v1_J" | "bin4v1_K" |
                    "bin5v1_H" | "bin5v1_J" | "bin5v1_K" | "bin6v1_H" | "bin6v1_J" | "bin6v1_K" |
                    "bin9v1_H" | "bin9v1_J" | "bin9v1_K" | "bin10v1_H" | "bin10v1_J" | "bin10v1_K" |
                    "bin11v1_H" | "bin12v1_H" | "bin13v1_H" | "bin14v1_H" | "bin15v1_H" | "bin1" |
                    "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" => Some(74),
                "bin1v1_E" | "bin1v1_F" | "bin1v1_G" | "bin2v1_E" | "bin2v1_F" | "bin2v1_G" |
                    "bin3v1_E" | "bin3v1_F" | "bin3v1_G" | "bin4v1_E" | "bin4v1_F" | "bin4v1_G" |
                    "bin5v1_E" | "bin5v1_F" | "bin5v1_G" | "bin6v1_E" | "bin6v1_F" | "bin6v1_G" |
                    "bin9v1_E" | "bin9v1_F" | "bin9v1_G" | "bin10v1_E" | "bin10v1_F" | "bin10v1_G" |
                    "bin11v1_E" | "bin11v1_F" | "bin11v1_G" | "bin12v1_E" | "bin12v1_F" |
                    "bin12v1_G" | "bin13v1_E" | "bin13v1_F" | "bin13v1_G" | "bin14v1_E" |
                    "bin14v1_F" | "bin14v1_G" | "bin15v1_E" | "bin15v1_F" | "bin15v1_G" => Some(76),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" |
                    "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" |
                    "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" |
                    "bin13v1_A" | "bin13v1_B" | "bin13v1_C" | "bin13v1_D" | "bin14v1_A" |
                    "bin14v1_B" | "bin14v1_C" | "bin14v1_D" | "bin15v1_A" | "bin15v1_B" |
                    "bin15v1_C" | "bin15v1_D" => Some(80),
                _ => None,
            },
            Self::M31SPlusVE50 => |bin| match bin {
                "bin1v1_L" | "bin1v1_M" | "bin1v1_N" | "bin1v1_P" | "bin1v1_Q" | "bin1v1_U" |
                    "bin1v1_V" | "bin1v1_W" | "bin2v1_L" | "bin2v1_M" | "bin2v1_N" | "bin2v1_P" |
                    "bin2v1_Q" | "bin2v1_U" | "bin2v1_V" | "bin2v1_W" | "bin3v1_L" | "bin3v1_M" |
                    "bin3v1_N" | "bin3v1_P" | "bin3v1_Q" | "bin3v1_U" | "bin3v1_V" | "bin3v1_W" |
                    "bin4v1_L" | "bin4v1_M" | "bin4v1_N" | "bin4v1_P" | "bin4v1_Q" | "bin4v1_U" |
                    "bin4v1_V" | "bin4v1_W" | "bin5v1_L" | "bin5v1_M" | "bin5v1_N" | "bin5v1_P" |
                    "bin5v1_Q" | "bin5v1_U" | "bin5v1_V" | "bin5v1_W" | "bin6v1_L" | "bin6v1_M" |
                    "bin6v1_N" | "bin6v1_P" | "bin6v1_Q" | "bin6v1_U" | "bin6v1_V" | "bin6v1_W" |
                    "bin9v1_L" | "bin9v1_M" | "bin9v1_N" | "bin9v1_P" | "bin9v1_Q" | "bin9v1_U" |
                    "bin9v1_V" | "bin9v1_W" | "bin10v1_L" | "bin10v1_M" | "bin10v1_N" | "bin10v1_P"
                    | "bin10v1_Q" | "bin10v1_U" | "bin10v1_V" | "bin10v1_W" | "bin11v1_L" |
                    "bin11v1_M" | "bin11v1_N" | "bin12v1_L" | "bin12v1_M" | "bin12v1_N" |
                    "bin13v1_L" | "bin13v1_M" | "bin13v1_N" | "bin14v1_L" | "bin14v1_M" |
                    "bin14v1_N" | "bin15v1_L" | "bin15v1_M" | "bin15v1_N" | "bin16v1_L" |
                    "bin16v1_M" | "bin16v1_N" | "bin17v1_L" | "bin17v1_M" | "bin17v1_N" |
                    "bin18v1_L" | "bin18v1_M" | "bin18v1_N" | "bin19v1_L" | "bin19v1_M" |
                    "bin19v1_N" => Some(72),
                "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin2v1_H" | "bin2v1_J" | "bin2v1_K" |
                    "bin3v1_H" | "bin3v1_J" | "bin3v1_K" | "bin4v1_H" | "bin4v1_J" | "bin4v1_K" |
                    "bin5v1_H" | "bin5v1_J" | "bin5v1_K" | "bin6v1_H" | "bin6v1_J" | "bin6v1_K" |
                    "bin9v1_H" | "bin9v1_J" | "bin9v1_K" | "bin10v1_H" | "bin10v1_J" | "bin10v1_K" |
                    "bin11v1_H" | "bin11v1_J" | "bin11v1_K" | "bin12v1_H" | "bin12v1_J" |
                    "bin12v1_K" | "bin13v1_H" | "bin13v1_J" | "bin13v1_K" | "bin14v1_H" |
                    "bin14v1_J" | "bin14v1_K" | "bin15v1_H" | "bin15v1_J" | "bin15v1_K" |
                    "bin16v1_H" | "bin16v1_J" | "bin16v1_K" | "bin17v1_H" | "bin17v1_J" |
                    "bin17v1_K" | "bin18v1_H" | "bin18v1_J" | "bin18v1_K" | "bin19v1_H" |
                    "bin19v1_J" | "bin19v1_K" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6"
                    | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" |
                    "bin17" => Some(74),
                "bin1v1_E" | "bin1v1_F" | "bin1v1_G" | "bin2v1_E" | "bin2v1_F" | "bin2v1_G" |
                    "bin3v1_E" | "bin3v1_F" | "bin3v1_G" | "bin4v1_E" | "bin4v1_F" | "bin4v1_G" |
                    "bin5v1_E" | "bin5v1_F" | "bin5v1_G" | "bin6v1_E" | "bin6v1_F" | "bin6v1_G" |
                    "bin9v1_E" | "bin9v1_F" | "bin9v1_G" | "bin10v1_E" | "bin10v1_F" | "bin10v1_G" |
                    "bin11v1_E" | "bin11v1_F" | "bin11v1_G" | "bin12v1_E" | "bin12v1_F" |
                    "bin12v1_G" | "bin13v1_E" | "bin13v1_F" | "bin13v1_G" | "bin14v1_E" |
                    "bin14v1_F" | "bin14v1_G" | "bin15v1_E" | "bin15v1_F" | "bin15v1_G" |
                    "bin16v1_E" | "bin16v1_F" | "bin16v1_G" | "bin17v1_E" | "bin17v1_F" |
                    "bin17v1_G" | "bin18v1_E" | "bin18v1_F" | "bin18v1_G" | "bin19v1_E" |
                    "bin19v1_F" | "bin19v1_G" => Some(76),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" |
                    "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" |
                    "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" |
                    "bin13v1_A" | "bin13v1_B" | "bin13v1_C" | "bin13v1_D" | "bin14v1_A" |
                    "bin14v1_B" | "bin14v1_C" | "bin14v1_D" | "bin15v1_A" | "bin15v1_B" |
                    "bin15v1_C" | "bin15v1_D" | "bin16v1_A" | "bin16v1_B" | "bin16v1_C" |
                    "bin16v1_D" | "bin17v1_A" | "bin17v1_B" | "bin17v1_C" | "bin17v1_D" |
                    "bin18v1_A" | "bin18v1_B" | "bin18v1_C" | "bin18v1_D" | "bin19v1_A" |
                    "bin19v1_B" | "bin19v1_C" | "bin19v1_D" => Some(80),
                _ => None,
            },
            Self::M31SPlusVF20 => |bin| match bin {
                "bin1v3_J" | "bin2v3_J" | "bin3v3_J" | "bin4v3_J" | "bin5v3_J" | "bin6v3_J" |
                    "bin9v3_J" | "bin10v3_J" | "bin11v3_J" | "bin12v3_J" | "bin13v3_J" | "bin14v3_J"
                    | "bin15v3_J" | "bin16v3_J" | "bin17v3_J" | "bin18v3_J" | "bin19v3_J" |
                    "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin6v1_G" |
                    "bin9v1_G" | "bin10v1_G" | "bin11v1_G" | "bin12v1_G" | "bin13v1_G" | "bin14v1_G"
                    | "bin15v1_G" | "bin16v1_G" | "bin17v1_G" | "bin18v1_G" | "bin19v1_G" |
                    "bin27v1_J" => Some(70),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" | "bin10v1_E" | "bin11v1_E" | "bin12v1_E" | "bin13v1_E" | "bin14v1_E"
                    | "bin15v1_E" | "bin16v1_E" | "bin17v1_E" | "bin18v1_E" | "bin19v1_E" |
                    "bin27v1_F" => Some(72),
                "bin1v3_H" | "bin2v3_H" | "bin3v3_H" | "bin4v3_H" | "bin5v3_H" | "bin6v3_H" |
                    "bin9v3_H" | "bin10v3_H" | "bin11v3_H" | "bin12v3_H" | "bin13v3_H" | "bin14v3_H"
                    | "bin15v3_H" | "bin16v3_H" | "bin17v3_H" | "bin18v3_H" | "bin19v3_H" |
                    "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin14v1_A"
                    | "bin15v1_A" | "bin16v1_A" | "bin17v1_A" | "bin18v1_A" | "bin19v1_A" |
                    "bin20v1_A" | "bin20v1_J" | "bin21v1_A" | "bin21v1_J" | "bin22v1_A" |
                    "bin22v1_J" | "bin23v1_A" | "bin23v1_J" | "bin24v1_A" | "bin24v1_J" |
                    "bin25v1_A" | "bin25v1_J" | "bin26v1_A" | "bin26v1_J" | "bin27v1_A" |
                    "bin28v1_A" | "bin28v1_J" | "bin29v1_A" | "bin29v1_J" | "bin30v1_A" |
                    "bin30v1_J" | "bin31v1_A" | "bin31v1_J" | "bin32v1_A" | "bin32v1_J" |
                    "bin33v1_A" | "bin33v1_J" | "bin34v1_A" | "bin34v1_J" => Some(74),
                "bin1v3_E" | "bin2v3_E" | "bin3v3_E" | "bin4v3_E" | "bin5v3_E" | "bin6v3_E" |
                    "bin9v3_E" | "bin10v3_E" | "bin11v3_E" | "bin12v3_E" | "bin13v3_E" | "bin14v3_E"
                    | "bin15v3_E" | "bin16v3_E" | "bin17v3_E" | "bin18v3_E" | "bin19v3_E" =>
                    Some(76),
                "bin1v3_A" | "bin2v3_A" | "bin3v3_A" | "bin4v3_A" | "bin5v3_A" | "bin6v3_A" |
                    "bin9v3_A" | "bin10v3_A" | "bin11v3_A" | "bin12v3_A" | "bin13v3_A" | "bin14v3_A"
                    | "bin15v3_A" | "bin16v3_A" | "bin17v3_A" | "bin18v3_A" | "bin19v3_A" =>
                    Some(80),
                _ => None,
            },
            Self::M31SPlusVG20 => |bin| match bin {
                "bin18v1_A" | "bin18v1_D" | "bin18v1_E" | "bin19v1_A" | "bin19v1_D" | "bin19v1_E" |
                    "bin20v1_A" | "bin20v1_D" | "bin20v1_E" | "bin21v1_A" | "bin21v1_D" |
                    "bin21v1_E" | "bin22v1_A" | "bin22v1_D" | "bin22v1_E" => Some(70),
                "bin1v1_A" | "bin1v1_D" | "bin1v1_E" | "bin2v1_A" | "bin2v1_D" | "bin2v1_E" |
                    "bin3v1_A" | "bin3v1_D" | "bin3v1_E" | "bin4v1_A" | "bin4v1_D" | "bin4v1_E" |
                    "bin5v1_A" | "bin5v1_D" | "bin5v1_E" | "bin6v1_A" | "bin6v1_D" | "bin6v1_E" |
                    "bin9v1_A" | "bin9v1_D" | "bin9v1_E" | "bin10v1_A" | "bin10v1_D" | "bin10v1_E" |
                    "bin11v1_A" | "bin11v1_D" | "bin11v1_E" | "bin12v1_A" | "bin12v1_D" |
                    "bin12v1_E" | "bin13v1_A" | "bin13v1_D" | "bin13v1_E" | "bin14v1_A" |
                    "bin14v1_D" | "bin14v1_E" | "bin15v1_A" | "bin15v1_D" | "bin15v1_E" |
                    "bin16v1_A" | "bin16v1_D" | "bin16v1_E" | "bin17v1_A" | "bin17v1_D" |
                    "bin17v1_E" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" |
                    "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" |
                    "bin18" | "bin19" | "bin20" => Some(72),
                _ => None,
            },
            Self::M31SPlusVG30 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" | "bin10v1_E" | "bin11v1_E" | "bin12v1_E" | "bin13v1_E" | "bin14v1_E"
                    | "bin15v1_E" | "bin16v1_E" | "bin17v1_E" | "bin18v1_E" | "bin19v1_E" |
                    "bin20v1_E" | "bin21v1_E" | "bin22v1_E" => Some(72),
                "bin1v1_D" | "bin2v1_D" | "bin3v1_D" | "bin4v1_D" | "bin5v1_D" | "bin6v1_D" |
                    "bin9v1_D" | "bin10v1_D" | "bin11v1_D" | "bin12v1_D" | "bin13v1_D" | "bin14v1_D"
                    | "bin15v1_D" | "bin16v1_D" | "bin17v1_D" | "bin18v1_D" | "bin19v1_D" |
                    "bin20v1_D" | "bin21v1_D" | "bin22v1_D" => Some(76),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin14v1_A"
                    | "bin15v1_A" | "bin16v1_A" | "bin17v1_A" | "bin18v1_A" | "bin19v1_A" |
                    "bin20v1_A" | "bin21v1_A" | "bin22v1_A" => Some(80),
                _ => None,
            },
            Self::M31SV10 => |bin| match bin {
                "bin1v1_G" | "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin1v1_L" | "bin1v1_M" |
                    "bin1v1_N" | "bin1v1_P" | "bin1v1_Q" | "bin1v1_R" | "bin1v1_S" | "bin1v1_T" |
                    "bin1v1_U" | "bin1v1_V" | "bin1v1_W" | "bin2v1_G" | "bin2v1_H" | "bin2v1_J" |
                    "bin2v1_K" | "bin2v1_L" | "bin2v1_M" | "bin2v1_N" | "bin2v1_P" | "bin2v1_Q" |
                    "bin2v1_R" | "bin2v1_S" | "bin2v1_T" | "bin2v1_U" | "bin2v1_V" | "bin2v1_W" |
                    "bin3v1_F" | "bin3v1_G" | "bin3v1_H" | "bin3v1_J" | "bin3v1_K" | "bin3v1_L" |
                    "bin3v1_M" | "bin3v1_N" | "bin3v1_P" | "bin3v1_Q" | "bin3v1_R" | "bin3v1_S" |
                    "bin3v1_T" | "bin3v1_U" | "bin3v1_V" | "bin3v1_W" | "bin4v1_G" | "bin4v1_H" |
                    "bin4v1_J" | "bin4v1_K" | "bin4v1_L" | "bin4v1_M" | "bin4v1_N" | "bin4v1_P" |
                    "bin4v1_Q" | "bin4v1_R" | "bin4v1_S" | "bin4v1_T" | "bin4v1_U" | "bin4v1_V" |
                    "bin4v1_W" | "bin5v1_G" | "bin5v1_H" | "bin5v1_J" | "bin5v1_K" | "bin5v1_L" |
                    "bin5v1_M" | "bin5v1_N" | "bin5v1_P" | "bin5v1_Q" | "bin5v1_R" | "bin5v1_S" |
                    "bin5v1_T" | "bin5v1_U" | "bin5v1_V" | "bin5v1_W" | "bin6v1_G" | "bin6v1_H" |
                    "bin6v1_J" | "bin6v1_K" | "bin6v1_L" | "bin6v1_M" | "bin6v1_N" | "bin6v1_P" |
                    "bin6v1_Q" | "bin6v1_R" | "bin6v1_S" | "bin6v1_T" | "bin6v1_U" | "bin6v1_V" |
                    "bin6v1_W" | "bin9v1_G" | "bin9v1_H" | "bin9v1_J" | "bin9v1_K" | "bin9v1_L" |
                    "bin9v1_M" | "bin9v1_N" | "bin10v1_G" | "bin10v1_H" | "bin10v1_J" | "bin10v1_K"
                    | "bin10v1_L" | "bin10v1_M" | "bin10v1_N" | "bin11v1_G" | "bin11v1_H" |
                    "bin11v1_J" | "bin11v1_K" | "bin11v1_L" | "bin11v1_M" | "bin11v1_N" |
                    "bin12v1_G" | "bin12v1_H" | "bin12v1_J" | "bin12v1_K" | "bin12v1_L" |
                    "bin12v1_M" | "bin12v1_N" | "bin13v1_G" | "bin13v1_H" | "bin13v1_J" |
                    "bin13v1_K" | "bin13v1_L" | "bin13v1_M" | "bin13v1_N" | "bin14v1_G" |
                    "bin14v1_H" | "bin14v1_J" | "bin14v1_K" | "bin14v1_L" | "bin14v1_M" |
                    "bin14v1_N" | "bin15v1_G" | "bin15v1_H" | "bin15v1_J" | "bin15v1_K" |
                    "bin15v1_L" | "bin15v1_M" | "bin15v1_N" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin4v1_E" |
                    "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" | "bin6v1_F" | "bin9v1_E" |
                    "bin9v1_F" | "bin10v1_E" | "bin10v1_F" | "bin11v1_E" | "bin11v1_F" | "bin12v1_E"
                    | "bin12v1_F" | "bin13v1_E" | "bin13v1_F" | "bin14v1_E" | "bin14v1_F" |
                    "bin15v1_E" | "bin15v1_F" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6"
                    | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" |
                    "bin17" => Some(72),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" |
                    "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" |
                    "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" |
                    "bin13v1_A" | "bin13v1_B" | "bin13v1_C" | "bin13v1_D" | "bin14v1_A" |
                    "bin14v1_B" | "bin14v1_C" | "bin14v1_D" | "bin15v1_A" | "bin15v1_B" |
                    "bin15v1_C" | "bin15v1_D" => Some(74),
                _ => None,
            },
            Self::M31SV20 => |bin| match bin {
                "bin1v1_G" | "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin1v1_L" | "bin1v1_M" |
                    "bin1v1_N" | "bin1v1_P" | "bin1v1_Q" | "bin1v1_R" | "bin1v1_S" | "bin1v1_T" |
                    "bin1v1_U" | "bin1v1_V" | "bin1v1_W" | "bin2v1_G" | "bin2v1_H" | "bin2v1_J" |
                    "bin2v1_K" | "bin2v1_L" | "bin2v1_M" | "bin2v1_N" | "bin3v1_F" | "bin3v1_G" |
                    "bin3v1_H" | "bin3v1_J" | "bin3v1_K" | "bin3v1_L" | "bin3v1_M" | "bin3v1_N" |
                    "bin4v1_G" | "bin4v1_H" | "bin4v1_J" | "bin4v1_K" | "bin4v1_L" | "bin4v1_M" |
                    "bin4v1_N" | "bin5v1_G" | "bin5v1_H" | "bin5v1_J" | "bin5v1_K" | "bin5v1_L" |
                    "bin5v1_M" | "bin5v1_N" | "bin6v1_G" | "bin6v1_H" | "bin6v1_J" | "bin6v1_K" |
                    "bin6v1_L" | "bin6v1_M" | "bin6v1_N" | "bin9v1_G" | "bin9v1_H" | "bin9v1_J" |
                    "bin9v1_K" | "bin9v1_L" | "bin9v1_M" | "bin9v1_N" | "bin10v1_G" | "bin10v1_H" |
                    "bin10v1_J" | "bin10v1_K" | "bin10v1_L" | "bin10v1_M" | "bin10v1_N" |
                    "bin11v1_G" | "bin11v1_H" | "bin12v1_G" | "bin12v1_H" | "bin13v1_G" |
                    "bin13v1_H" | "bin14v1_G" | "bin14v1_H" | "bin15v1_G" | "bin15v1_H" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin4v1_E" |
                    "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" | "bin6v1_F" | "bin9v1_E" |
                    "bin9v1_F" | "bin10v1_E" | "bin10v1_F" | "bin11v1_E" | "bin11v1_F" | "bin12v1_E"
                    | "bin12v1_F" | "bin13v1_E" | "bin13v1_F" | "bin14v1_E" | "bin14v1_F" |
                    "bin15v1_E" | "bin15v1_F" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6"
                    | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" |
                    "bin17" | "bin18" => Some(72),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" |
                    "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" |
                    "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" |
                    "bin13v1_A" | "bin13v1_B" | "bin13v1_C" | "bin13v1_D" | "bin14v1_A" |
                    "bin14v1_B" | "bin14v1_C" | "bin14v1_D" | "bin15v1_A" | "bin15v1_B" |
                    "bin15v1_C" | "bin15v1_D" => Some(74),
                _ => None,
            },
            Self::M31SV30 => |bin| match bin {
                "bin1v1_G" | "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin1v1_L" | "bin1v1_M" |
                    "bin1v1_N" | "bin1v1_P" | "bin1v1_Q" | "bin1v1_U" | "bin1v1_V" | "bin1v1_W" |
                    "bin2v1_G" | "bin2v1_H" | "bin2v1_J" | "bin2v1_K" | "bin2v1_L" | "bin2v1_M" |
                    "bin2v1_N" | "bin2v1_P" | "bin2v1_Q" | "bin2v1_U" | "bin2v1_V" | "bin2v1_W" |
                    "bin3v1_H" | "bin3v1_J" | "bin3v1_K" | "bin3v1_L" | "bin3v1_M" | "bin3v1_N" |
                    "bin3v1_P" | "bin3v1_Q" | "bin3v1_U" | "bin3v1_V" | "bin3v1_W" | "bin4v1_G" |
                    "bin4v1_H" | "bin4v1_J" | "bin4v1_K" | "bin4v1_L" | "bin4v1_M" | "bin4v1_N" |
                    "bin4v1_P" | "bin4v1_Q" | "bin4v1_U" | "bin4v1_V" | "bin4v1_W" | "bin5v1_G" |
                    "bin5v1_H" | "bin5v1_J" | "bin5v1_K" | "bin5v1_L" | "bin5v1_M" | "bin5v1_N" |
                    "bin5v1_P" | "bin5v1_Q" | "bin5v1_U" | "bin5v1_V" | "bin5v1_W" | "bin6v1_G" |
                    "bin6v1_H" | "bin6v1_J" | "bin6v1_K" | "bin6v1_L" | "bin6v1_M" | "bin6v1_N" |
                    "bin6v1_P" | "bin6v1_Q" | "bin6v1_U" | "bin6v1_V" | "bin6v1_W" | "bin9v1_G" |
                    "bin9v1_H" | "bin9v1_J" | "bin9v1_K" | "bin9v1_L" | "bin9v1_M" | "bin9v1_N" |
                    "bin9v1_P" | "bin9v1_Q" | "bin9v1_U" | "bin9v1_V" | "bin9v1_W" | "bin10v1_G" |
                    "bin10v1_H" | "bin10v1_J" | "bin10v1_K" | "bin10v1_L" | "bin10v1_M" |
                    "bin10v1_N" | "bin10v1_P" | "bin10v1_Q" | "bin10v1_U" | "bin10v1_V" |
                    "bin10v1_W" | "bin11v1_G" | "bin11v1_H" | "bin11v1_J" | "bin11v1_K" |
                    "bin11v1_L" | "bin11v1_M" | "bin11v1_N" | "bin12v1_G" | "bin12v1_H" |
                    "bin12v1_J" | "bin12v1_K" | "bin12v1_L" | "bin12v1_M" | "bin12v1_N" |
                    "bin13v1_G" | "bin13v1_H" | "bin13v1_J" | "bin13v1_K" | "bin13v1_L" |
                    "bin13v1_M" | "bin13v1_N" | "bin14v1_G" | "bin14v1_H" | "bin14v1_J" |
                    "bin14v1_K" | "bin14v1_L" | "bin14v1_M" | "bin14v1_N" | "bin15v1_G" |
                    "bin15v1_H" | "bin15v1_J" | "bin15v1_K" | "bin15v1_L" | "bin15v1_M" |
                    "bin15v1_N" | "bin16v1_G" | "bin16v1_H" | "bin16v1_J" | "bin16v1_K" |
                    "bin16v1_L" | "bin16v1_M" | "bin16v1_N" | "bin17v1_G" | "bin17v1_H" |
                    "bin17v1_J" | "bin17v1_K" | "bin17v1_L" | "bin17v1_M" | "bin17v1_N" |
                    "bin18v1_G" | "bin18v1_H" | "bin18v1_J" | "bin18v1_K" | "bin18v1_L" |
                    "bin18v1_M" | "bin18v1_N" | "bin19v1_G" | "bin19v1_H" | "bin19v1_J" |
                    "bin19v1_K" | "bin19v1_L" | "bin19v1_M" | "bin19v1_N" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin3v1_F" |
                    "bin3v1_G" | "bin4v1_E" | "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" |
                    "bin6v1_F" | "bin9v1_E" | "bin9v1_F" | "bin10v1_E" | "bin10v1_F" | "bin11v1_E" |
                    "bin11v1_F" | "bin12v1_E" | "bin12v1_F" | "bin13v1_E" | "bin13v1_F" |
                    "bin14v1_E" | "bin14v1_F" | "bin15v1_E" | "bin15v1_F" | "bin16v1_E" |
                    "bin16v1_F" | "bin17v1_E" | "bin17v1_F" | "bin18v1_E" | "bin18v1_F" |
                    "bin19v1_E" | "bin19v1_F" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6"
                    | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" |
                    "bin17" => Some(72),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" |
                    "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" |
                    "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" |
                    "bin13v1_A" | "bin13v1_B" | "bin13v1_C" | "bin13v1_D" | "bin14v1_A" |
                    "bin14v1_B" | "bin14v1_C" | "bin14v1_D" | "bin15v1_A" | "bin15v1_B" |
                    "bin15v1_C" | "bin15v1_D" | "bin16v1_A" | "bin16v1_B" | "bin16v1_C" |
                    "bin16v1_D" | "bin17v1_A" | "bin17v1_B" | "bin17v1_C" | "bin17v1_D" |
                    "bin18v1_A" | "bin18v1_B" | "bin18v1_C" | "bin18v1_D" | "bin19v1_A" |
                    "bin19v1_B" | "bin19v1_C" | "bin19v1_D" => Some(74),
                _ => None,
            },
            Self::M31SV40 => |bin| match bin {
                "bin1v1_G" | "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin1v1_L" | "bin1v1_M" |
                    "bin1v1_N" | "bin2v1_G" | "bin2v1_H" | "bin2v1_J" | "bin2v1_K" | "bin2v1_L" |
                    "bin2v1_M" | "bin2v1_N" | "bin3v1_F" | "bin3v1_G" | "bin3v1_H" | "bin3v1_J" |
                    "bin3v1_K" | "bin3v1_L" | "bin3v1_M" | "bin3v1_N" | "bin4v1_G" | "bin4v1_H" |
                    "bin4v1_J" | "bin4v1_K" | "bin4v1_L" | "bin4v1_M" | "bin4v1_N" | "bin5v1_G" |
                    "bin5v1_H" | "bin5v1_J" | "bin5v1_K" | "bin5v1_L" | "bin5v1_M" | "bin5v1_N" |
                    "bin6v1_G" | "bin6v1_H" | "bin6v1_J" | "bin6v1_K" | "bin6v1_L" | "bin6v1_M" |
                    "bin6v1_N" | "bin9v1_G" | "bin9v1_H" | "bin10v1_G" | "bin10v1_H" | "bin11v1_G" |
                    "bin11v1_H" | "bin12v1_G" | "bin12v1_H" | "bin13v1_G" | "bin13v1_H" |
                    "bin14v1_G" | "bin14v1_H" | "bin15v1_G" | "bin15v1_H" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin4v1_E" |
                    "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" | "bin6v1_F" | "bin9v1_E" |
                    "bin9v1_F" | "bin10v1_E" | "bin10v1_F" | "bin11v1_E" | "bin11v1_F" | "bin12v1_E"
                    | "bin12v1_F" | "bin13v1_E" | "bin13v1_F" | "bin14v1_E" | "bin14v1_F" |
                    "bin15v1_E" | "bin15v1_F" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6"
                    | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" |
                    "bin17" => Some(72),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" |
                    "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" |
                    "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" |
                    "bin13v1_A" | "bin13v1_B" | "bin13v1_C" | "bin13v1_D" | "bin14v1_A" |
                    "bin14v1_B" | "bin14v1_C" | "bin14v1_D" | "bin15v1_A" | "bin15v1_B" |
                    "bin15v1_C" | "bin15v1_D" => Some(74),
                _ => None,
            },
            Self::M31SV50 => |bin| match bin {
                "bin1v1_S" | "bin1v1_T" | "bin1v1_U" | "bin1v1_V" | "bin1v1_W" | "bin2v1_S" |
                    "bin2v1_T" | "bin2v1_U" | "bin2v1_V" | "bin2v1_W" | "bin3v1_S" | "bin3v1_T" |
                    "bin3v1_U" | "bin3v1_V" | "bin3v1_W" | "bin4v1_S" | "bin4v1_T" | "bin4v1_U" |
                    "bin4v1_V" | "bin4v1_W" | "bin5v1_S" | "bin5v1_T" | "bin5v1_U" | "bin5v1_V" |
                    "bin5v1_W" | "bin6v1_S" | "bin6v1_T" | "bin6v1_U" | "bin6v1_V" | "bin6v1_W" |
                    "bin9v1_S" | "bin9v1_T" | "bin9v1_U" | "bin9v1_V" | "bin9v1_W" | "bin10v1_S" |
                    "bin10v1_T" | "bin10v1_U" | "bin10v1_V" | "bin10v1_W" | "bin11v1_S" |
                    "bin11v1_T" | "bin11v1_U" | "bin11v1_V" | "bin11v1_W" | "bin12v1_S" |
                    "bin12v1_T" | "bin12v1_U" | "bin12v1_V" | "bin12v1_W" | "bin13v1_S" |
                    "bin13v1_T" | "bin13v1_U" | "bin13v1_V" | "bin13v1_W" | "bin14v1_S" |
                    "bin14v1_T" | "bin14v1_U" | "bin14v1_V" | "bin14v1_W" | "bin15v1_S" |
                    "bin15v1_T" | "bin15v1_U" | "bin15v1_V" | "bin15v1_W" | "bin16v1_S" |
                    "bin16v1_T" | "bin16v1_U" | "bin16v1_V" | "bin16v1_W" | "bin17v1_S" |
                    "bin17v1_T" | "bin17v1_U" | "bin17v1_V" | "bin17v1_W" | "bin18v1_S" |
                    "bin18v1_T" | "bin18v1_U" | "bin18v1_V" | "bin18v1_W" | "bin19v1_S" |
                    "bin19v1_T" | "bin19v1_U" | "bin19v1_V" | "bin19v1_W" => Some(66),
                "bin1v1_P" | "bin1v1_Q" | "bin1v1_R" | "bin2v1_P" | "bin2v1_Q" | "bin2v1_R" |
                    "bin3v1_P" | "bin3v1_Q" | "bin3v1_R" | "bin4v1_P" | "bin4v1_Q" | "bin4v1_R" |
                    "bin5v1_P" | "bin5v1_Q" | "bin5v1_R" | "bin6v1_P" | "bin6v1_Q" | "bin6v1_R" |
                    "bin9v1_P" | "bin9v1_Q" | "bin9v1_R" | "bin10v1_P" | "bin10v1_Q" | "bin10v1_R" |
                    "bin11v1_P" | "bin11v1_Q" | "bin11v1_R" | "bin12v1_P" | "bin12v1_Q" |
                    "bin12v1_R" | "bin13v1_P" | "bin13v1_Q" | "bin13v1_R" | "bin14v1_P" |
                    "bin14v1_Q" | "bin14v1_R" | "bin15v1_P" | "bin15v1_Q" | "bin15v1_R" |
                    "bin16v1_P" | "bin16v1_Q" | "bin16v1_R" | "bin17v1_P" | "bin17v1_Q" |
                    "bin17v1_R" | "bin18v1_P" | "bin18v1_Q" | "bin18v1_R" | "bin19v1_P" |
                    "bin19v1_Q" | "bin19v1_R" => Some(68),
                "bin1v1_G" | "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin1v1_L" | "bin1v1_M" |
                    "bin1v1_N" | "bin2v1_G" | "bin2v1_H" | "bin2v1_J" | "bin2v1_K" | "bin2v1_L" |
                    "bin2v1_M" | "bin2v1_N" | "bin3v1_H" | "bin3v1_J" | "bin3v1_K" | "bin3v1_L" |
                    "bin3v1_M" | "bin3v1_N" | "bin4v1_G" | "bin4v1_H" | "bin4v1_J" | "bin4v1_K" |
                    "bin4v1_L" | "bin4v1_M" | "bin4v1_N" | "bin5v1_G" | "bin5v1_H" | "bin5v1_J" |
                    "bin5v1_K" | "bin5v1_L" | "bin5v1_M" | "bin5v1_N" | "bin6v1_G" | "bin6v1_H" |
                    "bin6v1_J" | "bin6v1_K" | "bin6v1_L" | "bin6v1_M" | "bin6v1_N" | "bin9v1_G" |
                    "bin9v1_H" | "bin9v1_J" | "bin9v1_K" | "bin9v1_L" | "bin9v1_M" | "bin9v1_N" |
                    "bin10v1_G" | "bin10v1_H" | "bin10v1_J" | "bin10v1_K" | "bin10v1_L" |
                    "bin10v1_M" | "bin10v1_N" | "bin11v1_G" | "bin11v1_H" | "bin11v1_J" |
                    "bin11v1_K" | "bin11v1_L" | "bin11v1_M" | "bin11v1_N" | "bin12v1_G" |
                    "bin12v1_H" | "bin12v1_J" | "bin12v1_K" | "bin12v1_L" | "bin12v1_M" |
                    "bin12v1_N" | "bin13v1_G" | "bin13v1_H" | "bin13v1_J" | "bin13v1_K" |
                    "bin13v1_L" | "bin13v1_M" | "bin13v1_N" | "bin14v1_G" | "bin14v1_H" |
                    "bin14v1_J" | "bin14v1_K" | "bin14v1_L" | "bin14v1_M" | "bin14v1_N" |
                    "bin15v1_G" | "bin15v1_H" | "bin15v1_J" | "bin15v1_K" | "bin15v1_L" |
                    "bin15v1_M" | "bin15v1_N" | "bin16v1_G" | "bin16v1_H" | "bin16v1_J" |
                    "bin16v1_K" | "bin16v1_L" | "bin16v1_M" | "bin16v1_N" | "bin17v1_G" |
                    "bin17v1_H" | "bin17v1_J" | "bin17v1_K" | "bin17v1_L" | "bin17v1_M" |
                    "bin17v1_N" | "bin18v1_G" | "bin18v1_H" | "bin18v1_J" | "bin18v1_K" |
                    "bin18v1_L" | "bin18v1_M" | "bin18v1_N" | "bin19v1_G" | "bin19v1_H" |
                    "bin19v1_J" | "bin19v1_K" | "bin19v1_L" | "bin19v1_M" | "bin19v1_N" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin3v1_F" |
                    "bin3v1_G" | "bin4v1_E" | "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" |
                    "bin6v1_F" | "bin9v1_E" | "bin9v1_F" | "bin10v1_E" | "bin10v1_F" | "bin11v1_E" |
                    "bin11v1_F" | "bin12v1_E" | "bin12v1_F" | "bin13v1_E" | "bin13v1_F" |
                    "bin14v1_E" | "bin14v1_F" | "bin15v1_E" | "bin15v1_F" | "bin16v1_E" |
                    "bin16v1_F" | "bin17v1_E" | "bin17v1_F" | "bin18v1_E" | "bin18v1_F" |
                    "bin19v1_E" | "bin19v1_F" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6"
                    | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" |
                    "bin17" => Some(72),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" |
                    "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" |
                    "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" |
                    "bin13v1_A" | "bin13v1_B" | "bin13v1_C" | "bin13v1_D" | "bin14v1_A" |
                    "bin14v1_B" | "bin14v1_C" | "bin14v1_D" | "bin15v1_A" | "bin15v1_B" |
                    "bin15v1_C" | "bin15v1_D" | "bin16v1_A" | "bin16v1_B" | "bin16v1_C" |
                    "bin16v1_D" | "bin17v1_A" | "bin17v1_B" | "bin17v1_C" | "bin17v1_D" |
                    "bin18v1_A" | "bin18v1_B" | "bin18v1_C" | "bin18v1_D" | "bin19v1_A" |
                    "bin19v1_B" | "bin19v1_C" | "bin19v1_D" => Some(74),
                _ => None,
            },
            Self::M31SV60 => |bin| match bin {
                "bin1v1_G" | "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin1v1_L" | "bin1v1_M" |
                    "bin1v1_N" | "bin1v1_P" | "bin1v1_Q" | "bin1v1_R" | "bin1v1_S" | "bin1v1_T" |
                    "bin1v1_U" | "bin1v1_V" | "bin1v1_W" | "bin2v1_G" | "bin2v1_H" | "bin2v1_J" |
                    "bin2v1_K" | "bin2v1_L" | "bin2v1_M" | "bin2v1_N" | "bin2v1_P" | "bin2v1_Q" |
                    "bin2v1_R" | "bin2v1_S" | "bin2v1_T" | "bin2v1_U" | "bin2v1_V" | "bin2v1_W" |
                    "bin3v1_F" | "bin3v1_G" | "bin3v1_H" | "bin3v1_J" | "bin3v1_K" | "bin3v1_L" |
                    "bin3v1_M" | "bin3v1_N" | "bin3v1_P" | "bin3v1_Q" | "bin3v1_R" | "bin3v1_S" |
                    "bin3v1_T" | "bin3v1_U" | "bin3v1_V" | "bin3v1_W" | "bin4v1_G" | "bin4v1_H" |
                    "bin4v1_J" | "bin4v1_K" | "bin4v1_L" | "bin4v1_M" | "bin4v1_N" | "bin4v1_P" |
                    "bin4v1_Q" | "bin4v1_R" | "bin4v1_S" | "bin4v1_T" | "bin4v1_U" | "bin4v1_V" |
                    "bin4v1_W" | "bin5v1_G" | "bin5v1_H" | "bin5v1_J" | "bin5v1_K" | "bin5v1_L" |
                    "bin5v1_M" | "bin5v1_N" | "bin5v1_P" | "bin5v1_Q" | "bin5v1_R" | "bin5v1_S" |
                    "bin5v1_T" | "bin5v1_U" | "bin5v1_V" | "bin5v1_W" | "bin6v1_G" | "bin6v1_H" |
                    "bin6v1_J" | "bin6v1_K" | "bin6v1_L" | "bin6v1_M" | "bin6v1_N" | "bin6v1_P" |
                    "bin6v1_Q" | "bin6v1_R" | "bin6v1_S" | "bin6v1_T" | "bin6v1_U" | "bin6v1_V" |
                    "bin6v1_W" | "bin9v1_G" | "bin9v1_H" | "bin9v1_J" | "bin9v1_K" | "bin9v1_L" |
                    "bin9v1_M" | "bin9v1_N" | "bin10v1_G" | "bin10v1_H" | "bin10v1_J" | "bin10v1_K"
                    | "bin10v1_L" | "bin10v1_M" | "bin10v1_N" | "bin11v1_G" | "bin11v1_H" |
                    "bin11v1_J" | "bin11v1_K" | "bin11v1_L" | "bin11v1_M" | "bin11v1_N" |
                    "bin12v1_G" | "bin12v1_H" | "bin12v1_J" | "bin12v1_K" | "bin12v1_L" |
                    "bin12v1_M" | "bin12v1_N" | "bin13v1_G" | "bin13v1_H" | "bin13v1_J" |
                    "bin13v1_K" | "bin13v1_L" | "bin13v1_M" | "bin13v1_N" | "bin14v1_G" |
                    "bin14v1_H" | "bin14v1_J" | "bin14v1_K" | "bin14v1_L" | "bin14v1_M" |
                    "bin14v1_N" | "bin15v1_G" | "bin15v1_H" | "bin15v1_J" | "bin15v1_K" |
                    "bin15v1_L" | "bin15v1_M" | "bin15v1_N" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin4v1_E" |
                    "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" | "bin6v1_F" | "bin9v1_E" |
                    "bin9v1_F" | "bin10v1_E" | "bin10v1_F" | "bin11v1_E" | "bin11v1_F" | "bin12v1_E"
                    | "bin12v1_F" | "bin13v1_E" | "bin13v1_F" | "bin14v1_E" | "bin14v1_F" |
                    "bin15v1_E" | "bin15v1_F" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6"
                    | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" |
                    "bin17" => Some(72),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" |
                    "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" |
                    "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" |
                    "bin13v1_A" | "bin13v1_B" | "bin13v1_C" | "bin13v1_D" | "bin14v1_A" |
                    "bin14v1_B" | "bin14v1_C" | "bin14v1_D" | "bin15v1_A" | "bin15v1_B" |
                    "bin15v1_C" | "bin15v1_D" => Some(74),
                _ => None,
            },
            Self::M31SV70 => |bin| match bin {
                "bin1v1_G" | "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin1v1_L" | "bin1v1_M" |
                    "bin1v1_N" | "bin1v1_P" | "bin1v1_Q" | "bin1v1_R" | "bin1v1_S" | "bin1v1_T" |
                    "bin1v1_U" | "bin1v1_V" | "bin1v1_W" | "bin2v1_G" | "bin2v1_H" | "bin2v1_J" |
                    "bin2v1_K" | "bin2v1_L" | "bin2v1_M" | "bin2v1_N" | "bin3v1_F" | "bin3v1_G" |
                    "bin3v1_H" | "bin3v1_J" | "bin3v1_K" | "bin3v1_L" | "bin3v1_M" | "bin3v1_N" |
                    "bin4v1_G" | "bin4v1_H" | "bin4v1_J" | "bin4v1_K" | "bin4v1_L" | "bin4v1_M" |
                    "bin4v1_N" | "bin5v1_G" | "bin5v1_H" | "bin5v1_J" | "bin5v1_K" | "bin5v1_L" |
                    "bin5v1_M" | "bin5v1_N" | "bin6v1_G" | "bin6v1_H" | "bin6v1_J" | "bin6v1_K" |
                    "bin6v1_L" | "bin6v1_M" | "bin6v1_N" | "bin9v1_G" | "bin9v1_H" | "bin9v1_J" |
                    "bin9v1_K" | "bin9v1_L" | "bin9v1_M" | "bin9v1_N" | "bin10v1_G" | "bin10v1_H" |
                    "bin10v1_J" | "bin10v1_K" | "bin10v1_L" | "bin10v1_M" | "bin10v1_N" |
                    "bin11v1_G" | "bin11v1_H" | "bin12v1_G" | "bin12v1_H" | "bin13v1_G" |
                    "bin13v1_H" | "bin14v1_G" | "bin14v1_H" | "bin15v1_G" | "bin15v1_H" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin4v1_E" |
                    "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" | "bin6v1_F" | "bin9v1_E" |
                    "bin9v1_F" | "bin10v1_E" | "bin10v1_F" | "bin11v1_E" | "bin11v1_F" | "bin12v1_E"
                    | "bin12v1_F" | "bin13v1_E" | "bin13v1_F" | "bin14v1_E" | "bin14v1_F" |
                    "bin15v1_E" | "bin15v1_F" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6"
                    | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" |
                    "bin17" | "bin18" => Some(72),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" |
                    "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" |
                    "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" |
                    "bin13v1_A" | "bin13v1_B" | "bin13v1_C" | "bin13v1_D" | "bin14v1_A" |
                    "bin14v1_B" | "bin14v1_C" | "bin14v1_D" | "bin15v1_A" | "bin15v1_B" |
                    "bin15v1_C" | "bin15v1_D" => Some(74),
                _ => None,
            },
            Self::M31SV90 => |bin| match bin {
                "bin1v1_G" | "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin1v1_L" | "bin1v1_M" |
                    "bin1v1_N" | "bin1v1_P" | "bin1v1_Q" | "bin1v1_U" | "bin1v1_V" | "bin1v1_W" |
                    "bin2v1_G" | "bin2v1_H" | "bin2v1_J" | "bin2v1_K" | "bin2v1_L" | "bin2v1_M" |
                    "bin2v1_N" | "bin2v1_P" | "bin2v1_Q" | "bin2v1_U" | "bin2v1_V" | "bin2v1_W" |
                    "bin3v1_H" | "bin3v1_J" | "bin3v1_K" | "bin3v1_L" | "bin3v1_M" | "bin3v1_N" |
                    "bin3v1_P" | "bin3v1_Q" | "bin3v1_U" | "bin3v1_V" | "bin3v1_W" | "bin4v1_G" |
                    "bin4v1_H" | "bin4v1_J" | "bin4v1_K" | "bin4v1_L" | "bin4v1_M" | "bin4v1_N" |
                    "bin4v1_P" | "bin4v1_Q" | "bin4v1_U" | "bin4v1_V" | "bin4v1_W" | "bin5v1_G" |
                    "bin5v1_H" | "bin5v1_J" | "bin5v1_K" | "bin5v1_L" | "bin5v1_M" | "bin5v1_N" |
                    "bin5v1_P" | "bin5v1_Q" | "bin5v1_U" | "bin5v1_V" | "bin5v1_W" | "bin6v1_G" |
                    "bin6v1_H" | "bin6v1_J" | "bin6v1_K" | "bin6v1_L" | "bin6v1_M" | "bin6v1_N" |
                    "bin6v1_P" | "bin6v1_Q" | "bin6v1_U" | "bin6v1_V" | "bin6v1_W" | "bin9v1_G" |
                    "bin9v1_H" | "bin9v1_J" | "bin9v1_K" | "bin9v1_L" | "bin9v1_M" | "bin9v1_N" |
                    "bin9v1_P" | "bin9v1_Q" | "bin9v1_U" | "bin9v1_V" | "bin9v1_W" | "bin10v1_G" |
                    "bin10v1_H" | "bin10v1_J" | "bin10v1_K" | "bin10v1_L" | "bin10v1_M" |
                    "bin10v1_N" | "bin10v1_P" | "bin10v1_Q" | "bin10v1_U" | "bin10v1_V" |
                    "bin10v1_W" | "bin11v1_G" | "bin11v1_H" | "bin11v1_J" | "bin11v1_K" |
                    "bin11v1_L" | "bin11v1_M" | "bin11v1_N" | "bin12v1_G" | "bin12v1_H" |
                    "bin12v1_J" | "bin12v1_K" | "bin12v1_L" | "bin12v1_M" | "bin12v1_N" |
                    "bin13v1_G" | "bin13v1_H" | "bin13v1_J" | "bin13v1_K" | "bin13v1_L" |
                    "bin13v1_M" | "bin13v1_N" | "bin14v1_G" | "bin14v1_H" | "bin14v1_J" |
                    "bin14v1_K" | "bin14v1_L" | "bin14v1_M" | "bin14v1_N" | "bin15v1_G" |
                    "bin15v1_H" | "bin15v1_J" | "bin15v1_K" | "bin15v1_L" | "bin15v1_M" |
                    "bin15v1_N" | "bin16v1_G" | "bin16v1_H" | "bin16v1_J" | "bin16v1_K" |
                    "bin16v1_L" | "bin16v1_M" | "bin16v1_N" | "bin17v1_G" | "bin17v1_H" |
                    "bin17v1_J" | "bin17v1_K" | "bin17v1_L" | "bin17v1_M" | "bin17v1_N" |
                    "bin18v1_G" | "bin18v1_H" | "bin18v1_J" | "bin18v1_K" | "bin18v1_L" |
                    "bin18v1_M" | "bin18v1_N" | "bin19v1_G" | "bin19v1_H" | "bin19v1_J" |
                    "bin19v1_K" | "bin19v1_L" | "bin19v1_M" | "bin19v1_N" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin3v1_F" |
                    "bin3v1_G" | "bin4v1_E" | "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" |
                    "bin6v1_F" | "bin9v1_E" | "bin9v1_F" | "bin10v1_E" | "bin10v1_F" | "bin11v1_E" |
                    "bin11v1_F" | "bin12v1_E" | "bin12v1_F" | "bin13v1_E" | "bin13v1_F" |
                    "bin14v1_E" | "bin14v1_F" | "bin15v1_E" | "bin15v1_F" | "bin16v1_E" |
                    "bin16v1_F" | "bin17v1_E" | "bin17v1_F" | "bin18v1_E" | "bin18v1_F" |
                    "bin19v1_E" | "bin19v1_F" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6"
                    | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" |
                    "bin17" => Some(72),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" |
                    "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" |
                    "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" |
                    "bin13v1_A" | "bin13v1_B" | "bin13v1_C" | "bin13v1_D" | "bin14v1_A" |
                    "bin14v1_B" | "bin14v1_C" | "bin14v1_D" | "bin15v1_A" | "bin15v1_B" |
                    "bin15v1_C" | "bin15v1_D" | "bin16v1_A" | "bin16v1_B" | "bin16v1_C" |
                    "bin16v1_D" | "bin17v1_A" | "bin17v1_B" | "bin17v1_C" | "bin17v1_D" |
                    "bin18v1_A" | "bin18v1_B" | "bin18v1_C" | "bin18v1_D" | "bin19v1_A" |
                    "bin19v1_B" | "bin19v1_C" | "bin19v1_D" => Some(74),
                _ => None,
            },
            Self::M31SVE10 => |bin| match bin {
                "bin1v1_Z" | "bin2v1_Z" | "bin3v1_Z" | "bin4v1_Z" | "bin5v1_Z" | "bin6v1_Z" |
                    "bin9v1_Z" | "bin10v1_Z" | "bin11v1_Z" | "bin12v1_Z" | "bin13v1_Z" | "bin14v1_Z"
                    | "bin15v1_Z" | "bin16v1_Z" | "bin17v1_Z" | "bin18v1_Z" | "bin19v1_Z" |
                    "bin21v1_H" => Some(70),
                "bin1v1_H" | "bin2v1_H" | "bin3v1_H" | "bin4v1_H" | "bin5v1_H" | "bin6v1_H" |
                    "bin9v1_H" | "bin10v1_H" | "bin11v1_H" | "bin12v1_H" | "bin13v1_H" | "bin14v1_H"
                    | "bin15v1_H" | "bin16v1_H" | "bin17v1_H" | "bin18v1_H" | "bin19v1_H" |
                    "bin20v1_H" => Some(72),
                "bin1v1_A" | "bin1v1_D" | "bin2v1_A" | "bin2v1_D" | "bin3v1_A" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_D" | "bin5v1_A" | "bin5v1_D" | "bin6v1_A" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_D" | "bin10v1_A" | "bin10v1_D" | "bin11v1_A" | "bin11v1_D"
                    | "bin12v1_A" | "bin12v1_D" | "bin13v1_A" | "bin13v1_D" | "bin14v1_A" |
                    "bin14v1_D" | "bin15v1_A" | "bin15v1_D" | "bin16v1_A" | "bin16v1_D" |
                    "bin17v1_A" | "bin17v1_D" | "bin18v1_A" | "bin18v1_D" | "bin19v1_A" |
                    "bin19v1_F" | "bin20v1_A" | "bin20v1_F" | "bin21v1_A" | "bin21v1_F" | "bin1" |
                    "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" | "bin21" | "bin22" | "bin23" | "bin24" | "bin25" | "bin26" | "bin27" |
                    "bin28" => Some(74),
                _ => None,
            },
            Self::M31SVE20 => |bin| match bin {
                "bin19v1_R" | "bin21v1_H" | "bin22v1_H" | "bin23v1_H" | "bin24v1_H" | "bin25v1_H" =>
                    Some(70),
                "bin1v1_D" | "bin2v1_A" | "bin2v1_D" | "bin3v1_D" | "bin4v1_D" | "bin5v1_D" |
                    "bin6v1_D" | "bin9v1_D" | "bin10v1_D" | "bin11v1_D" | "bin12v1_D" | "bin13v1_D"
                    | "bin14v1_D" | "bin15v1_D" | "bin16v1_D" | "bin17v1_D" | "bin18v1_D" |
                    "bin19v1_H" | "bin20v1_H" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6"
                    | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" |
                    "bin17" | "bin18" | "bin19" => Some(72),
                "bin1v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" | "bin9v1_A" |
                    "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin14v1_A" |
                    "bin15v1_A" | "bin16v1_A" | "bin17v1_A" | "bin18v1_A" => Some(74),
                "bin19v1_A" | "bin19v1_F" | "bin20v1_A" | "bin20v1_F" | "bin21v1_A" | "bin21v1_F" |
                    "bin22v1_A" | "bin22v1_F" | "bin23v1_A" | "bin23v1_F" | "bin24v1_A" |
                    "bin24v1_F" | "bin25v1_A" | "bin25v1_F" => Some(76),
                _ => None,
            },
            Self::M31SEV10 => |bin| match bin {
                "bin1v1_G" | "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin1v1_L" | "bin1v1_M" |
                    "bin1v1_N" | "bin1v1_P" | "bin1v1_Q" | "bin1v1_R" | "bin1v1_S" | "bin1v1_T" |
                    "bin1v1_U" | "bin1v1_V" | "bin1v1_W" | "bin2v1_G" | "bin2v1_H" | "bin2v1_J" |
                    "bin2v1_K" | "bin2v1_L" | "bin2v1_M" | "bin2v1_N" | "bin3v1_F" | "bin3v1_G" |
                    "bin3v1_H" | "bin3v1_J" | "bin3v1_K" | "bin3v1_L" | "bin3v1_M" | "bin3v1_N" |
                    "bin4v1_G" | "bin4v1_H" | "bin4v1_J" | "bin4v1_K" | "bin4v1_L" | "bin4v1_M" |
                    "bin4v1_N" | "bin5v1_G" | "bin5v1_H" | "bin5v1_J" | "bin5v1_K" | "bin5v1_L" |
                    "bin5v1_M" | "bin5v1_N" | "bin6v1_G" | "bin6v1_H" | "bin6v1_J" | "bin6v1_K" |
                    "bin6v1_L" | "bin6v1_M" | "bin6v1_N" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin4v1_E" |
                    "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" | "bin6v1_F" | "bin1" | "bin2"
                    | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" |
                    "bin13" | "bin14" | "bin15" | "bin16" | "bin17" => Some(72),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" =>
                    Some(74),
                _ => None,
            },
            Self::M31SEV20 => |bin| match bin {
                "bin1v1_G" | "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin1v1_L" | "bin1v1_M" |
                    "bin1v1_N" | "bin1v1_P" | "bin1v1_Q" | "bin1v1_R" | "bin1v1_S" | "bin1v1_T" |
                    "bin1v1_U" | "bin1v1_V" | "bin1v1_W" | "bin2v1_G" | "bin2v1_H" | "bin2v1_J" |
                    "bin2v1_K" | "bin2v1_L" | "bin2v1_M" | "bin2v1_N" | "bin2v1_P" | "bin2v1_Q" |
                    "bin2v1_R" | "bin2v1_S" | "bin2v1_T" | "bin2v1_U" | "bin2v1_V" | "bin2v1_W" |
                    "bin3v1_H" | "bin3v1_J" | "bin3v1_K" | "bin3v1_L" | "bin3v1_M" | "bin3v1_N" |
                    "bin3v1_P" | "bin3v1_Q" | "bin3v1_R" | "bin3v1_S" | "bin3v1_T" | "bin3v1_U" |
                    "bin3v1_V" | "bin3v1_W" | "bin4v1_G" | "bin4v1_H" | "bin4v1_J" | "bin4v1_K" |
                    "bin4v1_L" | "bin4v1_M" | "bin4v1_N" | "bin4v1_P" | "bin4v1_Q" | "bin4v1_R" |
                    "bin4v1_S" | "bin4v1_T" | "bin4v1_U" | "bin4v1_V" | "bin4v1_W" | "bin5v1_G" |
                    "bin5v1_H" | "bin5v1_J" | "bin5v1_K" | "bin5v1_L" | "bin5v1_M" | "bin5v1_N" |
                    "bin5v1_P" | "bin5v1_Q" | "bin5v1_R" | "bin5v1_S" | "bin5v1_T" | "bin5v1_U" |
                    "bin5v1_V" | "bin5v1_W" | "bin6v1_G" | "bin6v1_H" | "bin6v1_J" | "bin6v1_K" |
                    "bin6v1_L" | "bin6v1_M" | "bin6v1_N" | "bin6v1_P" | "bin6v1_Q" | "bin6v1_R" |
                    "bin6v1_S" | "bin6v1_T" | "bin6v1_U" | "bin6v1_V" | "bin6v1_W" | "bin9v1_G" |
                    "bin9v1_H" | "bin9v1_J" | "bin9v1_K" | "bin9v1_L" | "bin9v1_M" | "bin9v1_N" |
                    "bin9v1_P" | "bin9v1_Q" | "bin9v1_R" | "bin9v1_S" | "bin9v1_T" | "bin9v1_U" |
                    "bin9v1_V" | "bin9v1_W" | "bin10v1_G" | "bin10v1_H" | "bin10v1_J" | "bin10v1_K"
                    | "bin10v1_L" | "bin10v1_M" | "bin10v1_N" | "bin10v1_P" | "bin10v1_Q" |
                    "bin10v1_R" | "bin10v1_S" | "bin10v1_T" | "bin10v1_U" | "bin10v1_V" |
                    "bin10v1_W" | "bin11v1_G" | "bin11v1_H" | "bin11v1_J" | "bin11v1_K" |
                    "bin11v1_L" | "bin11v1_M" | "bin11v1_N" | "bin12v1_G" | "bin12v1_H" |
                    "bin12v1_J" | "bin12v1_K" | "bin12v1_L" | "bin12v1_M" | "bin12v1_N" |
                    "bin13v1_G" | "bin13v1_H" | "bin13v1_J" | "bin13v1_K" | "bin13v1_L" |
                    "bin13v1_M" | "bin13v1_N" | "bin14v1_G" | "bin14v1_H" | "bin14v1_J" |
                    "bin14v1_K" | "bin14v1_L" | "bin14v1_M" | "bin14v1_N" | "bin15v1_G" |
                    "bin15v1_H" | "bin15v1_J" | "bin15v1_K" | "bin15v1_L" | "bin15v1_M" |
                    "bin15v1_N" | "bin16v1_G" | "bin16v1_H" | "bin16v1_J" | "bin16v1_K" |
                    "bin16v1_L" | "bin16v1_M" | "bin16v1_N" | "bin17v1_G" | "bin17v1_H" |
                    "bin17v1_J" | "bin17v1_K" | "bin17v1_L" | "bin17v1_M" | "bin17v1_N" |
                    "bin18v1_G" | "bin18v1_H" | "bin18v1_J" | "bin18v1_K" | "bin18v1_L" |
                    "bin18v1_M" | "bin18v1_N" | "bin19v1_G" | "bin19v1_H" | "bin19v1_J" |
                    "bin19v1_K" | "bin19v1_L" | "bin19v1_M" | "bin19v1_N" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin3v1_F" |
                    "bin3v1_G" | "bin4v1_E" | "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" |
                    "bin6v1_F" | "bin9v1_E" | "bin9v1_F" | "bin10v1_E" | "bin10v1_F" | "bin11v1_E" |
                    "bin11v1_F" | "bin12v1_E" | "bin12v1_F" | "bin13v1_E" | "bin13v1_F" |
                    "bin14v1_E" | "bin14v1_F" | "bin15v1_E" | "bin15v1_F" | "bin16v1_E" |
                    "bin16v1_F" | "bin17v1_E" | "bin17v1_F" | "bin18v1_E" | "bin18v1_F" |
                    "bin19v1_E" | "bin19v1_F" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6"
                    | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" |
                    "bin17" => Some(72),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" |
                    "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" |
                    "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" |
                    "bin13v1_A" | "bin13v1_B" | "bin13v1_C" | "bin13v1_D" | "bin14v1_A" |
                    "bin14v1_B" | "bin14v1_C" | "bin14v1_D" | "bin15v1_A" | "bin15v1_B" |
                    "bin15v1_C" | "bin15v1_D" | "bin16v1_A" | "bin16v1_B" | "bin16v1_C" |
                    "bin16v1_D" | "bin17v1_A" | "bin17v1_B" | "bin17v1_C" | "bin17v1_D" |
                    "bin18v1_A" | "bin18v1_B" | "bin18v1_C" | "bin18v1_D" | "bin19v1_A" |
                    "bin19v1_B" | "bin19v1_C" | "bin19v1_D" => Some(74),
                _ => None,
            },
            Self::M31SEV30 => |bin| match bin {
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin1v1_E" | "bin1v1_F" |
                    "bin1v1_G" | "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin1v1_L" | "bin1v1_M" |
                    "bin1v1_N" | "bin1v1_P" | "bin1v1_Q" | "bin1v1_R" | "bin1v1_S" | "bin1v1_T" |
                    "bin1v1_U" | "bin1v1_V" | "bin1v1_W" | "bin2v1_A" | "bin2v1_B" | "bin2v1_C" |
                    "bin2v1_D" | "bin2v1_E" | "bin2v1_F" | "bin2v1_G" | "bin2v1_H" | "bin2v1_J" |
                    "bin2v1_K" | "bin2v1_L" | "bin2v1_M" | "bin2v1_N" | "bin2v1_P" | "bin2v1_Q" |
                    "bin2v1_R" | "bin2v1_S" | "bin2v1_T" | "bin2v1_U" | "bin2v1_V" | "bin2v1_W" |
                    "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" | "bin3v1_E" | "bin3v1_F" |
                    "bin3v1_G" | "bin3v1_H" | "bin3v1_J" | "bin3v1_K" | "bin3v1_L" | "bin3v1_M" |
                    "bin3v1_N" | "bin3v1_P" | "bin3v1_Q" | "bin3v1_R" | "bin3v1_S" | "bin3v1_T" |
                    "bin3v1_U" | "bin3v1_V" | "bin3v1_W" | "bin4v1_A" | "bin4v1_B" | "bin4v1_C" |
                    "bin4v1_D" | "bin4v1_E" | "bin4v1_F" | "bin4v1_G" | "bin4v1_H" | "bin4v1_J" |
                    "bin4v1_K" | "bin4v1_L" | "bin4v1_M" | "bin4v1_N" | "bin4v1_P" | "bin4v1_Q" |
                    "bin4v1_R" | "bin4v1_S" | "bin4v1_T" | "bin4v1_U" | "bin4v1_V" | "bin4v1_W" |
                    "bin5v1_A" | "bin5v1_B" | "bin5v1_C" | "bin5v1_D" | "bin5v1_E" | "bin5v1_F" |
                    "bin5v1_G" | "bin5v1_H" | "bin5v1_J" | "bin5v1_K" | "bin5v1_L" | "bin5v1_M" |
                    "bin5v1_N" | "bin5v1_P" | "bin5v1_Q" | "bin5v1_R" | "bin5v1_S" | "bin5v1_T" |
                    "bin5v1_U" | "bin5v1_V" | "bin5v1_W" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" |
                    "bin6v1_D" | "bin6v1_E" | "bin6v1_F" | "bin6v1_G" | "bin6v1_H" | "bin6v1_J" |
                    "bin6v1_K" | "bin6v1_L" | "bin6v1_M" | "bin6v1_N" | "bin6v1_P" | "bin6v1_Q" |
                    "bin6v1_R" | "bin6v1_S" | "bin6v1_T" | "bin6v1_U" | "bin6v1_V" | "bin6v1_W" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin9v1_E" | "bin9v1_F" |
                    "bin9v1_G" | "bin9v1_H" | "bin9v1_J" | "bin9v1_K" | "bin9v1_L" | "bin9v1_M" |
                    "bin9v1_N" | "bin9v1_P" | "bin9v1_Q" | "bin9v1_R" | "bin9v1_S" | "bin9v1_T" |
                    "bin9v1_U" | "bin9v1_V" | "bin9v1_W" | "bin10v1_A" | "bin10v1_B" | "bin10v1_C" |
                    "bin10v1_D" | "bin10v1_E" | "bin10v1_F" | "bin10v1_G" | "bin10v1_H" |
                    "bin10v1_J" | "bin10v1_K" | "bin10v1_L" | "bin10v1_M" | "bin10v1_N" |
                    "bin10v1_P" | "bin10v1_Q" | "bin10v1_R" | "bin10v1_S" | "bin10v1_T" |
                    "bin10v1_U" | "bin10v1_V" | "bin10v1_W" | "bin11v1_A" | "bin11v1_B" |
                    "bin11v1_C" | "bin11v1_D" | "bin11v1_E" | "bin11v1_F" | "bin11v1_G" |
                    "bin11v1_H" | "bin11v1_J" | "bin11v1_K" | "bin11v1_L" | "bin11v1_M" |
                    "bin11v1_N" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" |
                    "bin12v1_E" | "bin12v1_F" | "bin12v1_G" | "bin12v1_H" | "bin12v1_J" |
                    "bin12v1_K" | "bin12v1_L" | "bin12v1_M" | "bin12v1_N" | "bin13v1_A" |
                    "bin13v1_B" | "bin13v1_C" | "bin13v1_D" | "bin13v1_E" | "bin13v1_F" |
                    "bin13v1_G" | "bin13v1_H" | "bin13v1_J" | "bin13v1_K" | "bin13v1_L" |
                    "bin13v1_M" | "bin13v1_N" | "bin14v1_A" | "bin14v1_B" | "bin14v1_C" |
                    "bin14v1_D" | "bin14v1_E" | "bin14v1_F" | "bin14v1_G" | "bin14v1_H" |
                    "bin14v1_J" | "bin14v1_K" | "bin14v1_L" | "bin14v1_M" | "bin14v1_N" |
                    "bin15v1_A" | "bin15v1_B" | "bin15v1_C" | "bin15v1_D" | "bin15v1_E" |
                    "bin15v1_F" | "bin15v1_G" | "bin15v1_H" | "bin15v1_J" | "bin15v1_K" |
                    "bin15v1_L" | "bin15v1_M" | "bin15v1_N" | "bin16v1_A" | "bin16v1_B" |
                    "bin16v1_C" | "bin16v1_D" | "bin16v1_E" | "bin16v1_F" | "bin16v1_G" |
                    "bin16v1_H" | "bin16v1_J" | "bin16v1_K" | "bin16v1_L" | "bin16v1_M" |
                    "bin16v1_N" | "bin17v1_A" | "bin17v1_B" | "bin17v1_C" | "bin17v1_D" |
                    "bin17v1_E" | "bin17v1_F" | "bin17v1_G" | "bin17v1_H" | "bin17v1_J" |
                    "bin17v1_K" | "bin17v1_L" | "bin17v1_M" | "bin17v1_N" | "bin18v1_A" |
                    "bin18v1_B" | "bin18v1_C" | "bin18v1_D" | "bin18v1_E" | "bin18v1_F" |
                    "bin18v1_G" | "bin18v1_H" | "bin18v1_J" | "bin18v1_K" | "bin18v1_L" |
                    "bin18v1_M" | "bin18v1_N" | "bin19v1_A" | "bin19v1_B" | "bin19v1_C" |
                    "bin19v1_D" | "bin19v1_E" | "bin19v1_F" | "bin19v1_G" | "bin19v1_H" |
                    "bin19v1_J" | "bin19v1_K" | "bin19v1_L" | "bin19v1_M" | "bin19v1_N" | "bin1" |
                    "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" => Some(70),
                _ => None,
            },
            Self::M32V10 => |bin| match bin {
                "bin1v1_S" | "bin1v1_T" | "bin1v1_U" | "bin1v1_V" | "bin1v1_W" | "bin2v1_S" |
                    "bin2v1_T" | "bin2v1_U" | "bin2v1_V" | "bin2v1_W" | "bin3v1_S" | "bin3v1_T" |
                    "bin3v1_U" | "bin3v1_V" | "bin3v1_W" | "bin4v1_S" | "bin4v1_T" | "bin4v1_U" |
                    "bin4v1_V" | "bin4v1_W" | "bin5v1_S" | "bin5v1_T" | "bin5v1_U" | "bin5v1_V" |
                    "bin5v1_W" | "bin6v1_S" | "bin6v1_T" | "bin6v1_U" | "bin6v1_V" | "bin6v1_W" |
                    "bin9v1_S" | "bin9v1_T" | "bin9v1_U" | "bin9v1_V" | "bin9v1_W" | "bin10v1_S" |
                    "bin10v1_T" | "bin10v1_U" | "bin10v1_V" | "bin10v1_W" | "bin11v1_S" |
                    "bin11v1_T" | "bin11v1_U" | "bin11v1_V" | "bin11v1_W" | "bin12v1_S" |
                    "bin12v1_T" | "bin12v1_U" | "bin12v1_V" | "bin12v1_W" | "bin13v1_S" |
                    "bin13v1_T" | "bin13v1_U" | "bin13v1_V" | "bin13v1_W" | "bin14v1_S" |
                    "bin14v1_T" | "bin14v1_U" | "bin14v1_V" | "bin14v1_W" | "bin15v1_S" |
                    "bin15v1_T" | "bin15v1_U" | "bin15v1_V" | "bin15v1_W" | "bin16v1_S" |
                    "bin16v1_T" | "bin16v1_U" | "bin16v1_V" | "bin16v1_W" | "bin17v1_S" |
                    "bin17v1_T" | "bin17v1_U" | "bin17v1_V" | "bin17v1_W" | "bin18v1_S" |
                    "bin18v1_T" | "bin18v1_U" | "bin18v1_V" | "bin18v1_W" | "bin19v1_S" |
                    "bin19v1_T" | "bin19v1_U" | "bin19v1_V" | "bin19v1_W" => Some(66),
                "bin1v1_P" | "bin1v1_Q" | "bin1v1_R" | "bin2v1_P" | "bin2v1_Q" | "bin2v1_R" |
                    "bin3v1_P" | "bin3v1_Q" | "bin3v1_R" | "bin4v1_P" | "bin4v1_Q" | "bin4v1_R" |
                    "bin5v1_P" | "bin5v1_Q" | "bin5v1_R" | "bin6v1_P" | "bin6v1_Q" | "bin6v1_R" |
                    "bin9v1_P" | "bin9v1_Q" | "bin9v1_R" | "bin10v1_P" | "bin10v1_Q" | "bin10v1_R" |
                    "bin11v1_P" | "bin11v1_Q" | "bin11v1_R" | "bin12v1_P" | "bin12v1_Q" |
                    "bin12v1_R" | "bin13v1_P" | "bin13v1_Q" | "bin13v1_R" | "bin14v1_P" |
                    "bin14v1_Q" | "bin14v1_R" | "bin15v1_P" | "bin15v1_Q" | "bin15v1_R" |
                    "bin16v1_P" | "bin16v1_Q" | "bin16v1_R" | "bin17v1_P" | "bin17v1_Q" |
                    "bin17v1_R" | "bin18v1_P" | "bin18v1_Q" | "bin18v1_R" | "bin19v1_P" |
                    "bin19v1_Q" | "bin19v1_R" => Some(68),
                "bin1v1_G" | "bin1v1_H" | "bin1v1_J" | "bin1v1_K" | "bin1v1_L" | "bin1v1_M" |
                    "bin1v1_N" | "bin2v1_G" | "bin2v1_H" | "bin2v1_J" | "bin2v1_K" | "bin2v1_L" |
                    "bin2v1_M" | "bin2v1_N" | "bin3v1_H" | "bin3v1_J" | "bin3v1_K" | "bin3v1_L" |
                    "bin3v1_M" | "bin3v1_N" | "bin4v1_G" | "bin4v1_H" | "bin4v1_J" | "bin4v1_K" |
                    "bin4v1_L" | "bin4v1_M" | "bin4v1_N" | "bin5v1_G" | "bin5v1_H" | "bin5v1_J" |
                    "bin5v1_K" | "bin5v1_L" | "bin5v1_M" | "bin5v1_N" | "bin6v1_G" | "bin6v1_H" |
                    "bin6v1_J" | "bin6v1_K" | "bin6v1_L" | "bin6v1_M" | "bin6v1_N" | "bin9v1_G" |
                    "bin9v1_H" | "bin9v1_J" | "bin9v1_K" | "bin9v1_L" | "bin9v1_M" | "bin9v1_N" |
                    "bin10v1_G" | "bin10v1_H" | "bin10v1_J" | "bin10v1_K" | "bin10v1_L" |
                    "bin10v1_M" | "bin10v1_N" | "bin11v1_G" | "bin11v1_H" | "bin11v1_J" |
                    "bin11v1_K" | "bin11v1_L" | "bin11v1_M" | "bin11v1_N" | "bin12v1_G" |
                    "bin12v1_H" | "bin12v1_J" | "bin12v1_K" | "bin12v1_L" | "bin12v1_M" |
                    "bin12v1_N" | "bin13v1_G" | "bin13v1_H" | "bin13v1_J" | "bin13v1_K" |
                    "bin13v1_L" | "bin13v1_M" | "bin13v1_N" | "bin14v1_G" | "bin14v1_H" |
                    "bin14v1_J" | "bin14v1_K" | "bin14v1_L" | "bin14v1_M" | "bin14v1_N" |
                    "bin15v1_G" | "bin15v1_H" | "bin15v1_J" | "bin15v1_K" | "bin15v1_L" |
                    "bin15v1_M" | "bin15v1_N" | "bin16v1_G" | "bin16v1_H" | "bin16v1_J" |
                    "bin16v1_K" | "bin16v1_L" | "bin16v1_M" | "bin16v1_N" | "bin17v1_G" |
                    "bin17v1_H" | "bin17v1_J" | "bin17v1_K" | "bin17v1_L" | "bin17v1_M" |
                    "bin17v1_N" | "bin18v1_G" | "bin18v1_H" | "bin18v1_J" | "bin18v1_K" |
                    "bin18v1_L" | "bin18v1_M" | "bin18v1_N" | "bin19v1_G" | "bin19v1_H" |
                    "bin19v1_J" | "bin19v1_K" | "bin19v1_L" | "bin19v1_M" | "bin19v1_N" => Some(70),
                "bin1v1_E" | "bin1v1_F" | "bin2v1_E" | "bin2v1_F" | "bin3v1_E" | "bin3v1_F" |
                    "bin3v1_G" | "bin4v1_E" | "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" |
                    "bin6v1_F" | "bin9v1_E" | "bin9v1_F" | "bin10v1_E" | "bin10v1_F" | "bin11v1_E" |
                    "bin11v1_F" | "bin12v1_E" | "bin12v1_F" | "bin13v1_E" | "bin13v1_F" |
                    "bin14v1_E" | "bin14v1_F" | "bin15v1_E" | "bin15v1_F" | "bin16v1_E" |
                    "bin16v1_F" | "bin17v1_E" | "bin17v1_F" | "bin18v1_E" | "bin18v1_F" |
                    "bin19v1_E" | "bin19v1_F" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6"
                    | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" |
                    "bin17" => Some(72),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" |
                    "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" |
                    "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" |
                    "bin13v1_A" | "bin13v1_B" | "bin13v1_C" | "bin13v1_D" | "bin14v1_A" |
                    "bin14v1_B" | "bin14v1_C" | "bin14v1_D" | "bin15v1_A" | "bin15v1_B" |
                    "bin15v1_C" | "bin15v1_D" | "bin16v1_A" | "bin16v1_B" | "bin16v1_C" |
                    "bin16v1_D" | "bin17v1_A" | "bin17v1_B" | "bin17v1_C" | "bin17v1_D" |
                    "bin18v1_A" | "bin18v1_B" | "bin18v1_C" | "bin18v1_D" | "bin19v1_A" |
                    "bin19v1_B" | "bin19v1_C" | "bin19v1_D" => Some(74),
                _ => None,
            },
            Self::M32V20 => |bin| match bin {
                "bin1v1_M" | "bin1v1_N" | "bin1v1_P" | "bin1v1_Q" | "bin1v1_R" | "bin1v1_S" |
                    "bin1v1_T" | "bin1v1_U" | "bin1v1_V" | "bin1v1_W" | "bin2v1_M" | "bin2v1_N" |
                    "bin2v1_P" | "bin2v1_Q" | "bin2v1_R" | "bin2v1_S" | "bin2v1_T" | "bin2v1_U" |
                    "bin2v1_V" | "bin2v1_W" | "bin3v1_M" | "bin3v1_N" | "bin3v1_P" | "bin3v1_Q" |
                    "bin3v1_R" | "bin3v1_S" | "bin3v1_T" | "bin3v1_U" | "bin3v1_V" | "bin3v1_W" |
                    "bin4v1_M" | "bin4v1_N" | "bin4v1_P" | "bin4v1_Q" | "bin4v1_R" | "bin4v1_S" |
                    "bin4v1_T" | "bin4v1_U" | "bin4v1_V" | "bin4v1_W" | "bin5v1_G" | "bin5v1_H" |
                    "bin5v1_J" | "bin5v1_K" | "bin5v1_L" | "bin5v1_M" | "bin5v1_N" | "bin5v1_P" |
                    "bin5v1_Q" | "bin5v1_R" | "bin5v1_S" | "bin5v1_T" | "bin5v1_U" | "bin5v1_V" |
                    "bin5v1_W" | "bin6v1_G" | "bin6v1_H" | "bin6v1_J" | "bin6v1_K" | "bin6v1_L" |
                    "bin6v1_M" | "bin6v1_N" | "bin6v1_P" | "bin6v1_Q" | "bin6v1_R" | "bin6v1_S" |
                    "bin6v1_T" | "bin6v1_U" | "bin6v1_V" | "bin6v1_W" | "bin9v1_G" | "bin9v1_H" |
                    "bin9v1_J" | "bin9v1_K" | "bin9v1_L" | "bin9v1_M" | "bin9v1_N" | "bin9v1_P" |
                    "bin9v1_Q" | "bin9v1_R" | "bin9v1_S" | "bin9v1_T" | "bin9v1_U" | "bin9v1_V" |
                    "bin9v1_W" | "bin10v1_G" | "bin10v1_H" | "bin10v1_J" | "bin10v1_K" | "bin10v1_L"
                    | "bin10v1_M" | "bin10v1_N" | "bin10v1_P" | "bin10v1_Q" | "bin10v1_R" |
                    "bin10v1_S" | "bin10v1_T" | "bin10v1_U" | "bin10v1_V" | "bin10v1_W" |
                    "bin11v1_G" | "bin11v1_H" | "bin11v1_J" | "bin11v1_K" | "bin11v1_L" |
                    "bin11v1_M" | "bin11v1_N" | "bin11v1_P" | "bin11v1_Q" | "bin11v1_R" |
                    "bin11v1_S" | "bin11v1_T" | "bin11v1_U" | "bin11v1_V" | "bin11v1_W" |
                    "bin12v1_G" | "bin12v1_H" | "bin12v1_J" | "bin12v1_K" | "bin12v1_L" |
                    "bin12v1_M" | "bin12v1_N" | "bin12v1_P" | "bin12v1_Q" | "bin12v1_R" |
                    "bin12v1_S" | "bin12v1_T" | "bin12v1_U" | "bin12v1_V" | "bin12v1_W" |
                    "bin13v1_G" | "bin13v1_H" | "bin13v1_J" | "bin13v1_K" | "bin13v1_L" |
                    "bin13v1_M" | "bin13v1_N" | "bin13v1_P" | "bin13v1_Q" | "bin13v1_R" |
                    "bin13v1_S" | "bin13v1_T" | "bin13v1_U" | "bin13v1_V" | "bin13v1_W" |
                    "bin14v1_G" | "bin14v1_H" | "bin14v1_J" | "bin14v1_K" | "bin14v1_L" |
                    "bin14v1_M" | "bin14v1_N" | "bin14v1_P" | "bin14v1_Q" | "bin14v1_R" |
                    "bin14v1_S" | "bin14v1_T" | "bin14v1_U" | "bin14v1_V" | "bin14v1_W" |
                    "bin15v1_G" | "bin15v1_H" | "bin15v1_J" | "bin15v1_K" | "bin15v1_L" |
                    "bin15v1_M" | "bin15v1_N" | "bin15v1_P" | "bin15v1_Q" | "bin15v1_R" |
                    "bin15v1_S" | "bin15v1_T" | "bin15v1_U" | "bin15v1_V" | "bin15v1_W" |
                    "bin16v1_G" | "bin16v1_H" | "bin16v1_J" | "bin16v1_K" | "bin16v1_L" |
                    "bin16v1_M" | "bin16v1_N" | "bin16v1_P" | "bin16v1_Q" | "bin16v1_R" |
                    "bin16v1_S" | "bin16v1_T" | "bin16v1_U" | "bin16v1_V" | "bin16v1_W" |
                    "bin17v1_G" | "bin17v1_H" | "bin17v1_J" | "bin17v1_K" | "bin17v1_L" |
                    "bin17v1_M" | "bin17v1_N" | "bin17v1_P" | "bin17v1_Q" | "bin17v1_R" |
                    "bin17v1_S" | "bin17v1_T" | "bin17v1_U" | "bin17v1_V" | "bin17v1_W" |
                    "bin18v1_G" | "bin18v1_H" | "bin18v1_J" | "bin18v1_K" | "bin18v1_L" |
                    "bin18v1_M" | "bin18v1_N" | "bin18v1_P" | "bin18v1_Q" | "bin18v1_R" |
                    "bin18v1_S" | "bin18v1_T" | "bin18v1_U" | "bin18v1_V" | "bin18v1_W" |
                    "bin19v1_G" | "bin19v1_H" | "bin19v1_J" | "bin19v1_K" | "bin19v1_L" |
                    "bin19v1_M" | "bin19v1_N" | "bin19v1_P" | "bin19v1_Q" | "bin19v1_R" |
                    "bin19v1_S" | "bin19v1_T" | "bin19v1_U" | "bin19v1_V" | "bin19v1_W" |
                    "bin20v1_P" | "bin21v1_P" => Some(66),
                "bin1v1_E" | "bin1v1_F" | "bin1v1_G" | "bin1v1_H" | "bin1v1_J" | "bin1v1_K" |
                    "bin1v1_L" | "bin2v1_E" | "bin2v1_F" | "bin2v1_G" | "bin2v1_H" | "bin2v1_J" |
                    "bin2v1_K" | "bin2v1_L" | "bin3v1_E" | "bin3v1_F" | "bin3v1_G" | "bin3v1_H" |
                    "bin3v1_J" | "bin3v1_K" | "bin3v1_L" | "bin4v1_E" | "bin4v1_F" | "bin4v1_G" |
                    "bin4v1_H" | "bin4v1_J" | "bin4v1_K" | "bin4v1_L" | "bin5v1_E" | "bin5v1_F" |
                    "bin6v1_E" | "bin6v1_F" | "bin9v1_E" | "bin9v1_F" | "bin10v1_E" | "bin10v1_F" |
                    "bin11v1_E" | "bin11v1_F" | "bin12v1_E" | "bin12v1_F" | "bin13v1_E" |
                    "bin13v1_F" | "bin14v1_E" | "bin14v1_F" | "bin15v1_E" | "bin15v1_F" |
                    "bin16v1_E" | "bin16v1_F" | "bin17v1_E" | "bin17v1_F" | "bin18v1_E" |
                    "bin18v1_F" | "bin19v1_E" | "bin19v1_F" | "bin20v1_A" | "bin20v1_B" |
                    "bin20v1_C" | "bin20v1_D" | "bin20v1_E" | "bin20v1_F" | "bin20v1_G" |
                    "bin20v1_H" | "bin20v1_J" | "bin20v1_K" | "bin20v1_L" | "bin20v1_M" |
                    "bin21v1_A" | "bin21v1_B" | "bin21v1_C" | "bin21v1_D" | "bin21v1_E" |
                    "bin21v1_F" | "bin21v1_G" | "bin21v1_H" | "bin21v1_J" | "bin21v1_K" |
                    "bin21v1_L" | "bin21v1_M" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6"
                    | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" |
                    "bin17" | "bin18" | "bin19" | "bin20" | "bin21" => Some(72),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin1v1_D" | "bin2v1_A" | "bin2v1_B" |
                    "bin2v1_C" | "bin2v1_D" | "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin3v1_D" |
                    "bin4v1_A" | "bin4v1_B" | "bin4v1_C" | "bin4v1_D" | "bin5v1_A" | "bin5v1_B" |
                    "bin5v1_C" | "bin5v1_D" | "bin6v1_A" | "bin6v1_B" | "bin6v1_C" | "bin6v1_D" |
                    "bin9v1_A" | "bin9v1_B" | "bin9v1_C" | "bin9v1_D" | "bin10v1_A" | "bin10v1_B" |
                    "bin10v1_C" | "bin10v1_D" | "bin11v1_A" | "bin11v1_B" | "bin11v1_C" |
                    "bin11v1_D" | "bin12v1_A" | "bin12v1_B" | "bin12v1_C" | "bin12v1_D" |
                    "bin13v1_A" | "bin13v1_B" | "bin13v1_C" | "bin13v1_D" | "bin14v1_A" |
                    "bin14v1_B" | "bin14v1_C" | "bin14v1_D" | "bin15v1_A" | "bin15v1_B" |
                    "bin15v1_C" | "bin15v1_D" | "bin16v1_A" | "bin16v1_B" | "bin16v1_C" |
                    "bin16v1_D" | "bin17v1_A" | "bin17v1_B" | "bin17v1_C" | "bin17v1_D" |
                    "bin18v1_A" | "bin18v1_B" | "bin18v1_C" | "bin18v1_D" | "bin19v1_A" |
                    "bin19v1_B" | "bin19v1_C" | "bin19v1_D" => Some(74),
                _ => None,
            },
            Self::M50VE30 => |bin| match bin {
                "bin1v1_D" | "bin2v1_D" | "bin3v1_D" => Some(78),
                "bin1v1_A" | "bin1v1_B" | "bin1v1_C" | "bin2v1_A" | "bin2v1_B" | "bin2v1_C" |
                    "bin3v1_A" | "bin3v1_B" | "bin3v1_C" | "bin1" | "bin2" | "bin3" | "bin4" |
                    "bin5" | "bin6" => Some(80),
                _ => None,
            },
            Self::M50VG30 => |bin| match bin {
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin6v1_G" |
                    "bin9v1_G" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" => Some(70),
                "bin1v1_A" | "bin1v1_E" | "bin1v1_F" | "bin2v1_A" | "bin2v1_E" | "bin2v1_F" |
                    "bin3v1_A" | "bin3v1_E" | "bin3v1_F" | "bin4v1_A" | "bin4v1_E" | "bin4v1_F" |
                    "bin5v1_A" | "bin5v1_E" | "bin5v1_F" | "bin6v1_A" | "bin6v1_E" | "bin6v1_F" |
                    "bin9v1_F" => Some(76),
                "bin9v1_E" => Some(78),
                "bin9v1_A" => Some(80),
                _ => None,
            },
            Self::M50VH10 => |bin| match bin {
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin1" | "bin2" |
                    "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" |
                    "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" | "bin20" =>
                    Some(70),
                "bin1v1_C" | "bin1v1_E" | "bin2v1_C" | "bin2v1_E" | "bin3v1_C" | "bin3v1_E" |
                    "bin4v1_C" | "bin4v1_E" | "bin5v1_C" | "bin5v1_E" => Some(72),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" => Some(74),
                _ => None,
            },
            Self::M50VH20 => |bin| match bin {
                "bin1v1_E" | "bin1v1_G" | "bin1v1_H" | "bin1v1_L" | "bin2v1_E" | "bin2v1_G" |
                    "bin2v1_L" | "bin3v1_E" | "bin3v1_J" | "bin4v1_E" | "bin4v1_H" | "bin5v1_E" |
                    "bin6v1_E" | "bin9v1_E" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" |
                    "bin9" | "bin10" => Some(70),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" => Some(72),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" => Some(74),
                _ => None,
            },
            Self::M50VH30 => |bin| match bin {
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin1" | "bin2" |
                    "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" |
                    "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" | "bin20" =>
                    Some(70),
                "bin1v1_C" | "bin1v1_E" | "bin2v1_C" | "bin2v1_E" | "bin3v1_C" | "bin3v1_E" |
                    "bin4v1_C" | "bin4v1_E" | "bin5v1_C" | "bin5v1_E" => Some(72),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" => Some(74),
                _ => None,
            },
            Self::M50VH40 => |bin| match bin {
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin1" | "bin2" |
                    "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" |
                    "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" | "bin20" =>
                    Some(70),
                "bin1v1_C" | "bin1v1_E" | "bin2v1_C" | "bin2v1_E" | "bin3v1_C" | "bin3v1_E" |
                    "bin4v1_C" | "bin4v1_E" | "bin5v1_C" | "bin5v1_E" => Some(72),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" => Some(74),
                _ => None,
            },
            Self::M50VH50 => |bin| match bin {
                "bin5v1_G" | "bin6v1_G" | "bin9v1_G" | "bin10v1_G" | "bin11v1_G" | "bin12v1_G" |
                    "bin13v1_G" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" |
                    "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" |
                    "bin18" | "bin19" | "bin20" => Some(70),
                "bin5v1_C" | "bin5v1_E" | "bin6v1_C" | "bin6v1_E" | "bin9v1_C" | "bin9v1_E" |
                    "bin10v1_C" | "bin10v1_E" | "bin11v1_C" | "bin11v1_E" | "bin12v1_C" |
                    "bin12v1_E" | "bin13v1_C" | "bin13v1_E" => Some(72),
                "bin5v1_A" | "bin6v1_A" | "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" |
                    "bin13v1_A" => Some(74),
                _ => None,
            },
            Self::M50VH60 => |bin| match bin {
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin1" | "bin2" |
                    "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" |
                    "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" | "bin20" =>
                    Some(70),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" => Some(72),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" => Some(74),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" => Some(80),
                _ => None,
            },
            Self::M50VH70 => |bin| match bin {
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin6v1_G" |
                    "bin9v1_G" | "bin10v1_G" | "bin11v1_G" | "bin12v1_G" | "bin13v1_G" | "bin1" |
                    "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_C" | "bin1v1_E" | "bin2v1_C" | "bin2v1_E" | "bin3v1_C" | "bin3v1_E" |
                    "bin4v1_C" | "bin4v1_E" | "bin5v1_C" | "bin5v1_E" | "bin6v1_C" | "bin6v1_E" |
                    "bin9v1_C" | "bin9v1_E" | "bin10v1_C" | "bin10v1_E" | "bin11v1_C" | "bin11v1_E"
                    | "bin12v1_C" | "bin12v1_E" | "bin13v1_C" | "bin13v1_E" => Some(72),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" => Some(74),
                _ => None,
            },
            Self::M50VH80 => |bin| match bin {
                "bin1v1_E" | "bin1v1_G" | "bin2v1_E" | "bin2v1_G" | "bin2v1_H" | "bin3v1_E" |
                    "bin3v1_F" | "bin4v1_E" | "bin4v1_F" | "bin5v1_E" | "bin5v1_F" | "bin6v1_E" |
                    "bin9v1_E" | "bin10v1_E" | "bin11v1_E" | "bin12v1_E" | "bin13v1_E" | "bin1" |
                    "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" => Some(70),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" | "bin10v1_C" | "bin11v1_C" | "bin12v1_C" | "bin13v1_C" => Some(72),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" => Some(74),
                _ => None,
            },
            Self::M50VH90 => |bin| match bin {
                "bin1v1_G" | "bin2v1_G" | "bin2v1_H" | "bin3v1_F" | "bin4v1_E" | "bin4v1_G" |
                    "bin5v1_E" | "bin5v1_G" | "bin6v1_G" | "bin1" | "bin2" | "bin3" | "bin4" |
                    "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" |
                    "bin15" | "bin16" | "bin17" | "bin18" | "bin19" | "bin20" => Some(70),
                "bin1v1_C" | "bin1v1_E" | "bin2v1_C" | "bin2v1_E" | "bin3v1_C" | "bin3v1_E" |
                    "bin4v1_C" | "bin5v1_C" | "bin6v1_C" | "bin6v1_E" => Some(72),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" =>
                    Some(74),
                _ => None,
            },
            Self::M50VJ10 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_I" => Some(72),
                "bin1v1_G" | "bin1v1_H" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" =>
                    Some(74),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_D" | "bin5v1_E" => Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin5v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin4v1_C" | "bin5v1_A" =>
                    Some(80),
                _ => None,
            },
            Self::M50VJ20 => |bin| match bin {
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin5v1_K" |
                    "bin6v1_G" | "bin9v1_G" | "bin10v1_D" | "bin11v1_E" | "bin12v1_E" | "bin13v1_E"
                    | "bin14v1_E" | "bin15v1_E" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" |
                    "bin6" | "bin9" | "bin10" => Some(74),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_D" => Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin6v1_D" | "bin9v1_C" | "bin10v1_B" | "bin11v1_C" | "bin12v1_C" | "bin13v1_C"
                    | "bin14v1_C" | "bin15v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin11v1_B" | "bin12v1_A" | "bin13v1_A"
                    | "bin14v1_A" | "bin15v1_A" => Some(80),
                _ => None,
            },
            Self::M50VJ30 => |bin| match bin {
                "bin4v1_J" | "bin4v1_M" | "bin5v1_J" | "bin6v1_J" => Some(70),
                "bin9v1_E" | "bin9v1_G" => Some(72),
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin3v1_K" | "bin4v1_G" | "bin5v1_F" |
                    "bin6v1_F" | "bin10v1_G" | "bin11v1_B" | "bin11v1_C" | "bin11v1_E" | "bin11v1_G"
                    | "bin12v1_G" | "bin13v1_G" | "bin14v1_G" | "bin15v1_G" | "bin16v1_G" |
                    "bin17v1_G" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" |
                    "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" |
                    "bin18" | "bin19" | "bin20" => Some(74),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin10v1_C" | "bin10v1_D" | "bin12v1_E" | "bin13v1_E" | "bin14v1_E" |
                    "bin15v1_E" | "bin16v1_E" | "bin17v1_E" => Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" | "bin12v1_B" | "bin13v1_C" | "bin14v1_C" | "bin15v1_C" | "bin16v1_C"
                    | "bin17v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin14v1_A"
                    | "bin15v1_A" | "bin16v1_A" | "bin17v1_A" => Some(80),
                _ => None,
            },
            Self::M50VJ60 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_F" => Some(72),
                "bin1v1_E" => Some(74),
                "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" | "bin9v1_E" =>
                    Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" => Some(80),
                _ => None,
            },
            Self::M50VK40 => |bin| match bin {
                "bin13v1_G" | "bin13v1_M" | "bin14v1_G" | "bin15v1_C" | "bin15v1_E" | "bin15v1_G" =>
                    Some(70),
                "bin9v1_G" | "bin10v1_G" | "bin11v1_E" | "bin11v1_G" | "bin12v1_G" | "bin16v1_G" |
                    "bin17v1_G" | "bin18v1_G" => Some(72),
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin6v1_G" |
                    "bin13v1_E" | "bin16v1_C" | "bin16v1_E" | "bin17v1_C" | "bin17v1_E" | "bin1" |
                    "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" => Some(74),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" | "bin10v1_E" | "bin12v1_E" | "bin14v1_E" | "bin15v1_A" | "bin16v1_A"
                    | "bin17v1_A" | "bin18v1_E" => Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" | "bin10v1_C" | "bin11v1_C" | "bin12v1_C" | "bin13v1_C" | "bin14v1_C"
                    | "bin18v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin14v1_A"
                    | "bin18v1_A" => Some(80),
                _ => None,
            },
            Self::M50VK50 => |bin| match bin {
                "bin11v1_G" => Some(70),
                "bin5v1_G" | "bin6v1_G" | "bin9v1_G" | "bin10v1_G" | "bin11v1_E" | "bin12v1_E" |
                    "bin12v1_G" | "bin13v1_D" | "bin13v1_G" | "bin14v1_C" | "bin14v1_D" |
                    "bin14v1_G" | "bin14v1_M" | "bin15v1_C" | "bin15v1_D" | "bin15v1_G" |
                    "bin16v1_C" | "bin16v1_D" | "bin16v1_G" | "bin17v1_C" | "bin17v1_D" |
                    "bin17v1_G" | "bin18v1_C" | "bin18v1_D" | "bin18v1_G" | "bin19v1_C" |
                    "bin19v1_D" | "bin19v1_G" | "bin20v1_C" | "bin20v1_D" | "bin20v1_G" |
                    "bin21v1_C" | "bin21v1_D" | "bin21v1_G" | "bin22v1_C" | "bin22v1_D" |
                    "bin22v1_G" | "bin23v1_C" | "bin23v1_D" | "bin23v1_G" => Some(72),
                "bin5v1_E" | "bin6v1_E" | "bin9v1_E" | "bin10v1_E" | "bin13v1_C" | "bin1" | "bin2" |
                    "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" |
                    "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" | "bin20" =>
                    Some(74),
                "bin14v1_A" | "bin15v1_A" | "bin16v1_A" | "bin17v1_A" | "bin18v1_A" | "bin19v1_A" |
                    "bin20v1_A" | "bin21v1_A" | "bin22v1_A" | "bin23v1_A" => Some(76),
                "bin5v1_C" | "bin6v1_C" | "bin9v1_C" | "bin10v1_C" | "bin11v1_C" | "bin12v1_C" =>
                    Some(78),
                "bin5v1_A" | "bin6v1_A" | "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" |
                    "bin13v1_A" => Some(80),
                _ => None,
            },
            Self::M50SPlusVH30 => |bin| match bin {
                "bin1v1_A" | "bin1v1_C" | "bin1v1_E" | "bin2v1_A" | "bin2v1_C" | "bin2v1_E" |
                    "bin3v1_A" | "bin3v1_C" | "bin3v1_E" | "bin4v1_A" | "bin4v1_C" | "bin4v1_E" |
                    "bin5v1_A" | "bin5v1_C" | "bin5v1_E" | "bin1" | "bin2" | "bin3" | "bin4" |
                    "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" |
                    "bin15" | "bin16" | "bin17" | "bin18" | "bin19" | "bin20" => Some(72),
                _ => None,
            },
            Self::M50SPlusVH40 => |bin| match bin {
                "bin1v1_A" | "bin1v1_C" | "bin1v1_E" | "bin2v1_A" | "bin2v1_C" | "bin2v1_E" | "bin1"
                    | "bin2" | "bin3" | "bin4" => Some(72),
                _ => None,
            },
            Self::M50SPlusVJ30 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_F" => Some(72),
                "bin1v1_E" => Some(74),
                "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" | "bin9v1_E" =>
                    Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" => Some(80),
                _ => None,
            },
            Self::M50SPlusVJ40 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_F" => Some(72),
                "bin1v1_E" => Some(74),
                "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" | "bin9v1_E" =>
                    Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" => Some(80),
                _ => None,
            },
            Self::M50SPlusVJ60 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_F" => Some(72),
                "bin1v1_E" => Some(74),
                "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" | "bin9v1_E" =>
                    Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" => Some(80),
                _ => None,
            },
            Self::M50SPlusVK10 => |bin| match bin {
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin6v1_G" |
                    "bin9v1_G" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" |
                    "bin10" => Some(74),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" | "bin10v1_E" | "bin11v1_E" | "bin12v1_E" | "bin13v1_E" | "bin14v1_E"
                    | "bin15v1_E" => Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" | "bin10v1_C" | "bin11v1_C" | "bin12v1_C" | "bin13v1_C" | "bin14v1_C"
                    | "bin15v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin14v1_A"
                    | "bin15v1_A" => Some(80),
                _ => None,
            },
            Self::M50SPlusVK20 => |bin| match bin {
                "bin6v1_G" | "bin7v1_G" | "bin8v1_G" | "bin9v1_G" | "bin10v1_G" | "bin11v1_G" |
                    "bin12v1_G" | "bin13v1_G" | "bin14v1_G" | "bin15v1_G" | "bin1" | "bin2" | "bin3"
                    | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" |
                    "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" | "bin20" => Some(74),
                "bin14v1_E" | "bin15v1_E" => Some(76),
                "bin6v1_E" | "bin7v1_E" | "bin8v1_E" | "bin9v1_E" | "bin10v1_E" | "bin11v1_E" |
                    "bin12v1_E" | "bin13v1_E" | "bin14v1_C" | "bin15v1_C" => Some(78),
                "bin6v1_A" | "bin6v1_C" | "bin7v1_A" | "bin7v1_C" | "bin8v1_A" | "bin8v1_C" |
                    "bin9v1_A" | "bin9v1_C" | "bin10v1_A" | "bin10v1_C" | "bin11v1_A" | "bin11v1_C"
                    | "bin12v1_A" | "bin12v1_C" | "bin13v1_A" | "bin13v1_C" | "bin14v1_A" |
                    "bin15v1_A" => Some(80),
                _ => None,
            },
            Self::M50SPlusVK30 => |bin| match bin {
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin6v1_G" |
                    "bin9v1_G" | "bin10v1_G" | "bin11v1_G" | "bin12v1_G" | "bin13v1_G" | "bin14v1_G"
                    | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" |
                    "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" |
                    "bin19" | "bin20" => Some(74),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" | "bin10v1_E" | "bin11v1_E" | "bin12v1_E" | "bin13v1_E" | "bin14v1_E"
                    => Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" | "bin10v1_C" | "bin11v1_C" | "bin12v1_C" | "bin13v1_C" | "bin14v1_C"
                    => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin14v1_A"
                    => Some(80),
                _ => None,
            },
            Self::M50SVH20 => |bin| match bin {
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin1" | "bin2" |
                    "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" |
                    "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" | "bin20" =>
                    Some(70),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" => Some(72),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" => Some(74),
                _ => None,
            },
            Self::M50SVH30 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" => Some(72),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" => Some(74),
                _ => None,
            },
            Self::M50SVH40 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_A" | "bin1v1_C" | "bin2v1_A" | "bin2v1_C" | "bin3v1_A" | "bin3v1_C" |
                    "bin4v1_A" | "bin4v1_C" | "bin5v1_A" | "bin5v1_B" | "bin6v1_A" | "bin6v1_C" |
                    "bin9v1_A" | "bin9v1_C" | "bin10v1_A" | "bin10v1_C" | "bin11v1_A" | "bin11v1_C"
                    => Some(72),
                _ => None,
            },
            Self::M50SVH50 => |bin| match bin {
                "bin1v1_E" | "bin1v1_F" | "bin2v1_D" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin1"
                    | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" => Some(72),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin5v1_A" => Some(74),
                "bin4v1_A" => Some(78),
                _ => None,
            },
            Self::M50SVJ10 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" => Some(70),
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" => Some(74),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" => Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" => Some(80),
                _ => None,
            },
            Self::M50SVJ20 => |bin| match bin {
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin1" | "bin2" |
                    "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" |
                    "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" | "bin20" =>
                    Some(74),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" => Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" => Some(80),
                _ => None,
            },
            Self::M50SVJ30 => |bin| match bin {
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin6v1_G" |
                    "bin9v1_G" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" |
                    "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" |
                    "bin18" | "bin19" | "bin20" => Some(74),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" => Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" => Some(80),
                _ => None,
            },
            Self::M50SVJ40 => |bin| match bin {
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin6v1_G" |
                    "bin9v1_G" | "bin10v1_G" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" |
                    "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" |
                    "bin17" | "bin18" | "bin19" | "bin20" => Some(74),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" | "bin10v1_E" => Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" | "bin10v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" => Some(80),
                _ => None,
            },
            Self::M50SVK10 => |bin| match bin {
                "bin1v1_E" | "bin1v1_G" | "bin2v1_E" | "bin2v1_G" | "bin3v1_E" | "bin3v1_G" |
                    "bin4v1_E" | "bin4v1_G" | "bin5v1_E" | "bin5v1_G" | "bin1" | "bin2" | "bin3" |
                    "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" | "bin12" | "bin13" |
                    "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" | "bin20" => Some(74),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" => Some(80),
                _ => None,
            },
            Self::M50SVK20 => |bin| match bin {
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin6v1_G" |
                    "bin9v1_G" | "bin10v1_G" | "bin11v1_G" | "bin12v1_G" | "bin13v1_G" | "bin14v1_G"
                    | "bin15v1_G" | "bin16v1_G" | "bin17v1_G" | "bin18v1_G" | "bin19v1_G" |
                    "bin20v1_G" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" |
                    "bin10" => Some(72),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" | "bin10v1_E" | "bin11v1_E" | "bin12v1_E" | "bin13v1_E" | "bin14v1_E"
                    | "bin15v1_E" | "bin16v1_E" | "bin17v1_E" | "bin18v1_E" | "bin19v1_E" |
                    "bin20v1_E" => Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" | "bin10v1_C" | "bin11v1_C" | "bin12v1_C" | "bin13v1_C" | "bin14v1_C"
                    | "bin15v1_C" | "bin16v1_C" | "bin17v1_C" | "bin18v1_C" | "bin19v1_C" |
                    "bin20v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin14v1_A"
                    | "bin15v1_A" | "bin16v1_A" | "bin17v1_A" | "bin18v1_A" | "bin19v1_A" |
                    "bin20v1_A" => Some(80),
                _ => None,
            },
            Self::M50SVK30 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(74),
                _ => None,
            },
            Self::M50SVK50 => |bin| match bin {
                "bin10v1_E" | "bin11v1_E" | "bin12v1_E" | "bin13v1_E" | "bin14v1_E" | "bin15v1_E" =>
                    Some(72),
                "bin1v1_E" | "bin1v1_G" | "bin2v1_E" | "bin2v1_G" | "bin3v1_E" | "bin3v1_G" |
                    "bin4v1_E" | "bin4v1_G" | "bin5v1_E" | "bin5v1_G" | "bin6v1_E" | "bin6v1_G" |
                    "bin9v1_E" | "bin9v1_G" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" |
                    "bin9" | "bin10" => Some(74),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" | "bin10v1_C" | "bin11v1_C" | "bin12v1_C" | "bin13v1_C" | "bin14v1_C"
                    | "bin15v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" | "bin14v1_A"
                    | "bin15v1_A" => Some(80),
                _ => None,
            },
            Self::M50SVK60 => |bin| match bin {
                "bin10v1_E" | "bin11v1_E" | "bin12v1_E" | "bin13v1_E" | "bin14v1_E" | "bin15v1_E" =>
                    Some(72),
                "bin6v1_E" | "bin6v1_G" | "bin9v1_E" | "bin9v1_G" | "bin1" | "bin2" | "bin3" |
                    "bin4" | "bin5" | "bin6" | "bin9" | "bin10" => Some(74),
                "bin6v1_C" | "bin9v1_C" | "bin10v1_C" | "bin11v1_C" | "bin12v1_C" | "bin13v1_C" |
                    "bin14v1_C" | "bin15v1_C" => Some(78),
                "bin6v1_A" | "bin9v1_A" | "bin10v1_A" | "bin11v1_A" | "bin12v1_A" | "bin13v1_A" |
                    "bin14v1_A" | "bin15v1_A" => Some(80),
                _ => None,
            },
            Self::M52SVK30 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" => Some(74),
                _ => None,
            },
            Self::M60VK10 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" | "bin10v1_E" => Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" | "bin10v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" => Some(80),
                _ => None,
            },
            Self::M60VK20 => |bin| match bin {
                "bin4v1_G" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10"
                    | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18"
                    | "bin19" | "bin20" => Some(70),
                "bin1v1_G" | "bin2v1_E" | "bin2v1_G" | "bin3v1_D" | "bin3v1_G" | "bin4v1_E" |
                    "bin5v1_G" | "bin6v1_G" => Some(72),
                "bin1v1_E" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" | "bin10v1_E" => Some(74),
                "bin1v1_C" | "bin5v1_C" | "bin6v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin9v1_C" | "bin10v1_A" | "bin10v1_C" => Some(80),
                _ => None,
            },
            Self::M60VK30 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" | "bin10v1_E" => Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" | "bin10v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" => Some(80),
                _ => None,
            },
            Self::M60VK40 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin5v1_E" => Some(72),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin6v1_E" | "bin9v1_E" |
                    "bin10v1_E" => Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" | "bin10v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" => Some(80),
                _ => None,
            },
            Self::Unknown(name) if name.replace(['_', '.', ' '], "").eq_ignore_ascii_case("m60vk60") => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_G" | "bin1v1_H" | "bin2v1_F" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" |
                    "bin6v1_G" => Some(72),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_D" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" | "bin10v1_E" => Some(74),
                "bin5v1_B" => Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin6v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin9v1_C" | "bin10v1_A" | "bin10v1_C" => Some(80),
                _ => None,
            },
            Self::M60VL30 => |bin| match bin {
                "bin4v1_H" => Some(68),
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_G" | "bin6v1_G" |
                    "bin9v1_G" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" |
                    "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" |
                    "bin18" | "bin19" | "bin20" => Some(72),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" => Some(74),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" => Some(76),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" => Some(78),
                _ => None,
            },
            Self::M60SPlusVL30 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" | "bin9v1_E" | "bin10v1_E" =>
                    Some(72),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" |
                    "bin9v1_C" | "bin10v1_C" => Some(74),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" => Some(76),
                "bin1v1_A" | "bin2v1_A" => Some(78),
                _ => None,
            },
            Self::M60SVK10 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" =>
                    Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" =>
                    Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin3v1_B" | "bin4v1_A" | "bin4v1_B" |
                    "bin5v1_A" | "bin6v1_A" => Some(80),
                _ => None,
            },
            Self::M60SVK20 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_D" => Some(72),
                "bin1v1_C" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" =>
                    Some(76),
                "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" =>
                    Some(80),
                _ => None,
            },
            Self::M60SVK30 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" | "bin5v1_E" | "bin6v1_E" =>
                    Some(76),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" =>
                    Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" =>
                    Some(80),
                _ => None,
            },
            Self::M60SVK40 => |bin| match bin {
                "bin1v1_D" | "bin2v1_D" | "bin3v1_D" | "bin4v1_D" | "bin5v1_D" | "bin6v1_D" | "bin1"
                    | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(72),
                "bin3v1_C" => Some(74),
                "bin1v1_C" | "bin2v1_C" | "bin4v1_C" | "bin5v1_C" | "bin6v1_C" => Some(78),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin5v1_B" |
                    "bin6v1_A" => Some(80),
                _ => None,
            },
            Self::M60SVL30 => |bin| match bin {
                "bin5v1_B" | "bin5v1_E" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" |
                    "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" |
                    "bin17" | "bin18" | "bin19" | "bin20" => Some(70),
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin6v1_E" | "bin9v1_E" |
                    "bin10v1_E" => Some(72),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" => Some(74),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin6v1_C" | "bin9v1_C" |
                    "bin10v1_C" => Some(76),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin6v1_A" |
                    "bin9v1_A" | "bin10v1_A" => Some(78),
                _ => None,
            },
            Self::M60SVL40 => |bin| match bin {
                "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" | "bin9" | "bin10" | "bin11" |
                    "bin12" | "bin13" | "bin14" | "bin15" | "bin16" | "bin17" | "bin18" | "bin19" |
                    "bin20" => Some(70),
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin5v1_E" | "bin6v1_E" |
                    "bin9v1_E" | "bin10v1_E" => Some(72),
                "bin1v1_A" | "bin1v1_C" | "bin1v1_E" | "bin2v1_A" | "bin2v1_C" | "bin2v1_E" |
                    "bin3v1_A" | "bin3v1_C" | "bin3v1_E" | "bin4v1_A" | "bin4v1_C" | "bin4v1_E" |
                    "bin5v1_A" | "bin5v1_B" | "bin6v1_A" | "bin6v1_C" | "bin9v1_A" | "bin9v1_C" |
                    "bin10v1_A" | "bin10v1_C" => Some(74),
                _ => None,
            },
            Self::M60SVL50 => |bin| match bin {
                "bin5v1_B" | "bin5v1_E" | "bin1" | "bin2" | "bin3" | "bin4" | "bin5" | "bin6" |
                    "bin9" | "bin10" | "bin11" | "bin12" | "bin13" | "bin14" | "bin15" | "bin16" |
                    "bin17" | "bin18" | "bin19" | "bin20" => Some(70),
                "bin1v1_G" | "bin2v1_G" | "bin3v1_G" | "bin4v1_G" | "bin6v1_A" | "bin6v1_C" |
                    "bin6v1_E" | "bin9v1_E" | "bin10v1_E" | "bin11v1_E" | "bin12v1_E" => Some(72),
                "bin1v1_E" | "bin2v1_E" | "bin3v1_E" | "bin4v1_E" => Some(74),
                "bin1v1_C" | "bin2v1_C" | "bin3v1_C" | "bin4v1_C" | "bin9v1_C" | "bin10v1_C" |
                    "bin11v1_C" | "bin12v1_C" => Some(76),
                "bin1v1_A" | "bin2v1_A" | "bin3v1_A" | "bin4v1_A" | "bin5v1_A" | "bin9v1_A" |
                    "bin10v1_A" | "bin11v1_A" | "bin12v1_A" => Some(78),
                _ => None,
            },
            _ => return None,
        })
    }
}
