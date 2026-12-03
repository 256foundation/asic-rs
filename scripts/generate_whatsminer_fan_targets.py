"""Run with a local copy of WM Config Browser's config-index.json as the sole argument."""

import configparser
import json
import re
import sys
import textwrap
from collections import defaultdict
from pathlib import Path


SOURCE = "https://wm-config.miners.tools/assets/config-index.json"
MODELS = Path(__file__).resolve().parents[1] / "asic-rs-makes/whatsminer/src/models.rs"
OUTPUT = MODELS.parent / "models/fan_profiles.rs"


def profiles(files):
    configs = {file["path"]: file["content"] for file in files}
    for name, power_config in sorted(configs.items()):
        if not name.startswith("powers.default."):
            continue
        model = name.removeprefix("powers.default.")
        miner_config = configs.get(f"btminer.default.{model}", "")
        if (
            not re.search(r"(?m)^\s*option\s+fan_size_cm\b", miner_config)
            or re.search(r"(?m)^\s*option\s+cool_mode\b", miner_config)
        ):
            continue

        power = configparser.ConfigParser(interpolation=None, strict=False)
        power.optionxform = str
        power.read_string(power_config)
        version = power.getint("common", "version", fallback=1)
        target_column = {1: 4, 2: 2, 3: 2}[version]
        # A model-and-bin lookup is valid only when the PSU groups share a table.
        psu_tables = {
            power[section].get("config")
            for section in power.sections()
            if section.startswith("power_")
        }
        if psu_tables != {'"config"'}:
            continue
        targets = {}
        for key, value in power["config"].items():
            if re.fullmatch(r"bin\d+(?:v\d+_[A-Z])?", key):
                target = int(value.strip('"').split()[target_column])
                if target > 0:
                    targets[key] = target
        if targets:
            yield model.replace(".", ""), targets


def rust_match(rows):
    variants = {
        variant.replace("Plus", "+").lower(): variant
        for variant in re.findall(r"^    ([A-Z]\w+),$", MODELS.read_text(encoding="utf-8"), re.M)
    }
    yield "use super::WhatsMinerModel;"
    yield ""
    yield "impl WhatsMinerModel {"
    yield "    /// Returns the Normal-mode fan target in °C by firmware bin key, such as `bin1v1_K`."
    yield "    #[rustfmt::skip]"
    yield "    pub fn fan_target_lookup(&self) -> Option<fn(&str) -> Option<u8>> {"
    yield "        Some(match self {"
    for model, targets in rows:
        keys_by_target = defaultdict(list)
        for key, target in targets.items():
            keys_by_target[target].append(json.dumps(key))
        variant = variants.get(model)
        pattern = f"Self::{variant}" if variant else (
            f'Self::Unknown(name) if name.replace([\'_\', \'.\', \' \'], "").eq_ignore_ascii_case("{model}")'
        )
        yield f"            {pattern} => |bin| match bin {{"
        for target, keys in sorted(keys_by_target.items()):
            yield from textwrap.wrap(
                f'{" | ".join(keys)} => Some({target}),',
                width=100,
                initial_indent="                ",
                subsequent_indent="                    ",
            )
        yield "                _ => None,"
        yield "            },"
    yield "            _ => return None,"
    yield "        })"
    yield "    }"
    yield "}"


if __name__ == "__main__":
    index = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
    rows = list(profiles(index["files"]))
    assert rows and len({row[0] for row in rows}) == len(rows)
    OUTPUT.parent.mkdir(exist_ok=True)
    OUTPUT.write_text(
        f"// Generated from {SOURCE}\n"
        + "\n".join(rust_match(rows))
        + "\n",
        encoding="utf-8",
    )
