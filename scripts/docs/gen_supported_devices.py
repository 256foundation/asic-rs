#!/usr/bin/env python3
"""Generate public device support and developer backend gap reports from Rust source."""

from __future__ import annotations

import argparse
import re
import sys
from dataclasses import dataclass
from pathlib import Path
from textwrap import indent

REPO_ROOT = Path(__file__).resolve().parent.parent.parent
DEFAULT_OUTPUT = REPO_ROOT / "docs" / "supported-devices.md"
BACKEND_OUTPUT = REPO_ROOT / "docs" / "development" / "firmware-backend-gaps.md"

SUPPORT_COLUMNS = [
    ("SupportsPoolsConfig", "supports_pools_config", "Pools Config"),
    ("SupportsScalingConfig", "supports_scaling_config", "Scaling Config"),
    ("SupportsTuningConfig", "supports_tuning_config", "Tuning Config"),
    ("SupportsFanConfig", "supports_fan_config", "Fan Config"),
    ("SetFaultLight", "supports_set_fault_light", "Light"),
    ("SetPowerLimit", "supports_set_power_limit", "Power Limit"),
    ("Restart", "supports_restart", "Restart"),
    ("RestartMining", "supports_restart_mining", "Restart Mining"),
    ("Resume", "supports_resume", "Pause/Resume"),
    ("UpgradeFirmware", "supports_upgrade_firmware", "Upgrade FW"),
    ("ChangePassword", "supports_change_password", "Change PWD"),
    ("FactoryReset", "supports_factory_reset", "Factory Reset Settings"),
    ("RestoreStockOs", "supports_restore_stock_os", "Restore Stock OS"),
    ("ReadLogs", "supports_read_logs", "Read Logs"),
]

CAPABILITY_TRAITS = {
    "Controls": (
        "SetFaultLight", "SetPowerLimit", "SetHashboardsEnabled", "SetTuningPercent",
        "Restart", "RestartMining", "Pause", "Resume", "ChangePassword", "FactoryReset",
        "ReadLogs",
    ),
    "Configuration": (
        "SupportsPoolsConfig", "SupportsScalingConfig", "SupportsTemperatureConfig",
        "SupportsTimezoneConfig", "SupportsTuningConfig", "SupportsFanConfig", "SupportsPresets",
    ),
    "Firmware": ("UpgradeFirmware", "RestoreStockOs"),
}
CORE_MINER_TRAITS = REPO_ROOT / "asic-rs-core" / "src" / "traits" / "miner.rs"


@dataclass(frozen=True)
class SupportRow:
    make: str
    firmware: str
    backend: str
    support: dict[str, str]


@dataclass(frozen=True)
class FirmwareSupportRow:
    firmware: str
    support: dict[str, str]


@dataclass(frozen=True)
class ModelEntry:
    variant: str
    names: tuple[str, ...]


@dataclass(frozen=True)
class MakeModels:
    make: str
    models: tuple[ModelEntry, ...]


@dataclass(frozen=True)
class ModelFamily:
    name: str
    models: tuple[ModelEntry, ...]


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def find_matching_brace(text: str, open_brace: int) -> int:
    depth = 0
    in_string = False
    escape = False
    line_comment = False
    block_comment = False

    for idx in range(open_brace, len(text)):
        char = text[idx]
        next_char = text[idx + 1] if idx + 1 < len(text) else ""

        if line_comment:
            if char == "\n":
                line_comment = False
            continue

        if block_comment:
            if char == "*" and next_char == "/":
                block_comment = False
            continue

        if in_string:
            if escape:
                escape = False
            elif char == "\\":
                escape = True
            elif char == '"':
                in_string = False
            continue

        if char == "/" and next_char == "/":
            line_comment = True
            continue
        if char == "/" and next_char == "*":
            block_comment = True
            continue
        if char == '"':
            in_string = True
            continue
        if char == "{":
            depth += 1
            continue
        if char == "}":
            depth -= 1
            if depth == 0:
                return idx

    raise ValueError("unmatched brace")


def strip_rust_comments(text: str) -> str:
    text = re.sub(r"//.*", "", text)
    return re.sub(r"/\*.*?\*/", "", text, flags=re.S)


def normalized_bool_body(body: str) -> str:
    body = strip_rust_comments(body).strip()
    body = body.removesuffix(";").strip()
    return " ".join(body.split())


def classify_support_body(body: str) -> str:
    normalized = normalized_bool_body(body)
    if normalized in {"true", "return true"}:
        return "Yes"
    if normalized in {"false", "return false"}:
        return "No"
    return "Conditional"


def extract_fn_body(block: str, method: str) -> str | None:
    match = re.search(
        rf"\bfn\s+{re.escape(method)}\s*\([^)]*\)\s*->\s*bool\s*\{{",
        block,
        flags=re.S,
    )
    if not match:
        return None

    open_brace = match.end() - 1
    close_brace = find_matching_brace(block, open_brace)
    return block[open_brace + 1: close_brace]


def iter_impl_blocks(text: str) -> tuple[tuple[str, str, str], ...]:
    blocks: list[tuple[str, str, str]] = []
    pattern = re.compile(
        r"\bimpl\s+(?P<trait>[A-Za-z_][A-Za-z0-9_]*)\s+for\s+"
        r"(?P<target>[A-Za-z_][A-Za-z0-9_]*)\s*\{"
    )

    for match in pattern.finditer(text):
        open_brace = match.end() - 1
        close_brace = find_matching_brace(text, open_brace)
        blocks.append(
            (
                match.group("trait"),
                match.group("target"),
                text[open_brace + 1: close_brace],
            )
        )

    return tuple(blocks)


def impl_device_limitations(
    block: str, support: dict[str, str], telemetry_functions: dict[str, str]
) -> dict[str, str]:
    limitations = {}
    for name, reason in re.findall(r"^[ \t]*//[ \t]*\[unsupported\((\w+)\)\]:[ \t]*(.*)$", block, re.M):
        key = telemetry_functions.get(name, name)
        if key not in support:
            key = f"supports_{name}"
        if key not in support:
            raise ValueError(f"{name!r} is not tracked for this trait impl")
        if support[key] != "No":
            raise ValueError(f"{name} already has unconditional or conditional support")
        if key in limitations:
            raise ValueError(f"Duplicate unsupported marker for {key}")
        limitations[key] = reason.strip()
    return limitations


def collect_backend_supports(
    methods_by_trait: dict[str, list[str]], telemetry_traits: dict[str, list[str]]
) -> tuple[dict[str, dict[str, str]], dict[str, dict[str, str]]]:
    supports: dict[str, dict[str, str]] = {}
    device_limitations: dict[str, dict[str, str]] = {}
    firmwares_dir = REPO_ROOT / "asic-rs-firmwares"
    for path in firmwares_dir.rglob("*.rs"):
        text = read_text(path)
        for trait, target, block in iter_impl_blocks(text):
            support = {}
            for method in methods_by_trait.get(trait, ()):
                body = extract_fn_body(block, method)
                support[method] = "No" if body is None else classify_support_body(body)
            if trait in telemetry_traits:
                support[trait] = "Yes" if re.search(r"^\s*(?:async\s+)?fn\s+", block, re.M) else "No"
            if support:
                supports.setdefault(target, {}).update(support)
            try:
                limitations = impl_device_limitations(
                    block, support, dict.fromkeys(telemetry_traits.get(trait, ()), trait)
                )
            except ValueError as error:
                raise SystemExit(f"{path.relative_to(REPO_ROOT)} ({trait} for {target}): {error}") from None
            if limitations:
                device_limitations.setdefault(target, {}).update(limitations)

    return supports, device_limitations


def parse_display_string(path: Path) -> str | None:
    if not path.exists():
        return None

    match = re.search(r'write!\(\s*f\s*,\s*"([^"]+)"\s*\)', read_text(path))
    return match.group(1) if match else None


def parse_make_crate_names(firmware_rs: Path) -> tuple[str, ...]:
    text = read_text(firmware_rs)
    names = re.findall(r"asic_rs_makes_([A-Za-z0-9_]+)::make::", text)
    names.extend(
        re.findall(r"asic_rs_makes_([A-Za-z0-9_]+)::\{[^}]*\bmake::", text, flags=re.S)
    )
    return tuple(dict.fromkeys(names))


def make_display_name(make_crate: str) -> str:
    path = REPO_ROOT / "asic-rs-makes" / make_crate / "src" / "make.rs"
    return parse_display_string(path) or make_crate.replace("_", " ").title()


def make_display_names(make_crates: tuple[str, ...]) -> str:
    if not make_crates:
        return "Unknown"

    return ", ".join(make_display_name(make_crate) for make_crate in make_crates)


def concrete_backend_structs(
        firmware_crate: Path, supports: dict[str, dict[str, str]]
) -> list[str]:
    backend_dir = firmware_crate / "src" / "backends"
    if not backend_dir.exists():
        return []

    structs: list[str] = []
    for path in sorted(backend_dir.rglob("*.rs")):
        if path == backend_dir / "mod.rs":
            continue

        text = read_text(path)
        for match in re.finditer(
                r"\bpub(?:\(crate\))?\s+struct\s+([A-Za-z_][A-Za-z0-9_]*)\s*\{",
                text,
        ):
            name = match.group(1)
            if name in supports:
                structs.append(name)

    return sorted(set(structs), key=str.casefold)


def collect_support_rows(supports: dict[str, dict[str, str]]) -> tuple[SupportRow, ...]:
    rows: list[SupportRow] = []

    for crate in sorted((REPO_ROOT / "asic-rs-firmwares").iterdir()):
        firmware_rs = crate / "src" / "firmware.rs"
        if not firmware_rs.exists():
            continue

        make = make_display_names(parse_make_crate_names(firmware_rs))
        firmware = parse_display_string(firmware_rs) or crate.name

        for backend in concrete_backend_structs(crate, supports):
            rows.append(
                SupportRow(make=make, firmware=firmware, backend=backend, support=supports[backend])
            )

    return tuple(
        sorted(rows, key=lambda r: (r.make.casefold(), r.firmware.casefold(), r.backend))
    )


def support_icon(values: tuple[str, ...]) -> str:
    if all(value == "Yes" for value in values):
        return ":lucide-check-check:"
    if all(value == "No" for value in values):
        return ":lucide-x:"
    return ":lucide-list-todo:"


def collect_firmware_support_rows(rows: tuple[SupportRow, ...]) -> tuple[FirmwareSupportRow, ...]:
    grouped: dict[str, list[SupportRow]] = {}

    for row in rows:
        grouped.setdefault(row.firmware, []).append(row)

    rows: list[FirmwareSupportRow] = []
    for firmware, support_rows in grouped.items():
        rows.append(
            FirmwareSupportRow(
                firmware=firmware,
                support={
                    trait: support_icon(
                        tuple(row.support.get(method, "No") for row in support_rows)
                    )
                    for trait, method, _ in SUPPORT_COLUMNS
                },
            )
        )

    return tuple(sorted(rows, key=lambda r: r.firmware.casefold()))


def enum_body(text: str) -> str | None:
    match = re.search(r"\bpub\s+enum\s+[A-Za-z_][A-Za-z0-9_]*\s*\{", text)
    if not match:
        return None

    open_brace = match.end() - 1
    close_brace = find_matching_brace(text, open_brace)
    return text[open_brace + 1: close_brace]


def parse_models(models_rs: Path) -> tuple[ModelEntry, ...]:
    body = enum_body(read_text(models_rs))
    if body is None:
        return ()

    models: list[ModelEntry] = []
    pending_attrs: list[str] = []

    for raw_line in body.splitlines():
        line = raw_line.strip()
        if not line or line.startswith("//"):
            continue

        if line.startswith("#["):
            pending_attrs.append(line)
            continue

        match = re.match(r"([A-Za-z_][A-Za-z0-9_]*)(?:\([^)]*\))?\s*,", line)
        if not match:
            continue

        variant = match.group(1)
        attrs = "\n".join(pending_attrs)
        pending_attrs.clear()

        if variant == "Unknown":
            continue

        names = tuple(
            dict.fromkeys(
                re.findall(r'(?:alias|rename)\s*=\s*"([^"]+)"', attrs) or [variant]
            )
        )
        models.append(ModelEntry(variant=variant, names=names))

    return tuple(models)


def collect_make_models() -> tuple[MakeModels, ...]:
    makes: list[MakeModels] = []

    for crate in sorted((REPO_ROOT / "asic-rs-makes").iterdir()):
        models_rs = crate / "src" / "models.rs"
        if not models_rs.exists():
            continue

        make = parse_display_string(crate / "src" / "make.rs") or crate.name.replace(
            "_", " "
        ).title()
        models = parse_models(models_rs)
        if models:
            makes.append(MakeModels(make=make, models=models))

    return tuple(sorted(makes, key=lambda item: item.make.casefold()))


def table_escape(value: str) -> str:
    return value.replace("|", r"\|")


def natural_sort_key(value: str) -> tuple[object, ...]:
    parts = re.split(r"(\d+)", value.casefold())
    return tuple(int(part) if part.isdigit() else part for part in parts)


def slugify(value: str) -> str:
    slug = re.sub(r"[^a-z0-9]+", "-", value.casefold()).strip("-")
    return slug or "models"


def support_matrix_markdown(rows: tuple[FirmwareSupportRow, ...]) -> str:
    headers = ["Firmware type"]
    for column in SUPPORT_COLUMNS:
        _trait, _prop, label = column
        headers.append(label)

    lines = [
        "| " + " | ".join(table_escape(header) for header in headers) + " |",
        "| " + " | ".join("---" for _ in headers) + " |",
    ]
    for row in rows:
        values = [row.firmware]
        for trait, _, _ in SUPPORT_COLUMNS:
            values.append(row.support[trait])
        lines.append("| " + " | ".join(table_escape(value) for value in values) + " |")

    return "\n".join(lines)


def backend_gaps_markdown(
    rows: tuple[SupportRow, ...],
    groups: dict[str, list[str]],
    device_limitations: dict[str, dict[str, str]],
) -> str:
    headers = ["Firmware family", "Rust backend", *groups, "Device limitations"]
    table = [
        "| " + " | ".join(headers) + " |",
        "| " + " | ".join("---" for _ in headers) + " |",
    ]
    details = []
    for row in sorted(rows, key=lambda row: (row.firmware.casefold(), natural_sort_key(row.backend))):
        cells = [table_escape(row.firmware), f"`{row.backend}`"]
        gaps = []
        limitation_sections = []
        already_stock = row.firmware.endswith(" Stock")
        limitations = device_limitations.get(row.backend, {}).copy()
        if already_stock:
            limitations.pop("supports_restore_stock_os", None)
        for group, keys in groups.items():
            if already_stock:
                keys = [key for key in keys if key != "supports_restore_stock_os"]
            missing = [key for key in keys if row.support.get(key, "No") == "No" and key not in limitations]
            conditional = [key for key in keys if row.support.get(key) == "Conditional"]
            cells.append(f"{len(missing)} + {len(conditional)}" if conditional else str(len(missing)))
            for heading, items in ((group, missing), (f"{group} (conditional)", conditional)):
                if items:
                    gaps.append(f"**{heading}**\n\n" + "\n".join(f"- `{key}`" for key in items))
            limitation_items = []
            for key in keys:
                if key in limitations:
                    reason = limitations[key]
                    suffix = f" — {reason}" if reason else ""
                    limitation_items.append(f"- `{key}`{suffix}")
            if limitation_items:
                limitation_sections.append(f"**{group}**\n\n" + "\n".join(limitation_items))
        cells.append(str(len(limitations)))
        table.append("| " + " | ".join(cells) + " |")
        if gaps or limitations:
            details.append("\n".join([
                '<details markdown="1">', f"<summary>{row.backend}</summary>", "",
                '=== "Missing capabilities"', "",
                indent("\n\n".join(gaps) or "No missing capabilities.", "    "), "",
                '=== "Device limitations"', "",
                indent("\n\n".join(limitation_sections) or "No recorded device limitations.", "    "),
                "", "</details>",
            ]))

    return "\n\n".join([
        "# Firmware Backend Gaps",
        "<!-- Generated by scripts/docs/gen_supported_devices.py; do not edit manually. -->",
        "The table counts gaps per backend. `N + M` means N gaps and M conditional capabilities. "
        "Expand a backend to see the Rust method and trait names.",
        "- **Controls, configuration, and Firmware** count `supports_...` methods that return "
        "`false` or inherit the unsupported default. A runtime expression counts as conditional.\n"
        "- **Telemetry** counts `CollectData` traits that use defaults for every method. "
        "An override can still depend on the model or firmware response.\n"
        "- **Device limitations** counts confirmed hardware or firmware API limitations across "
        "the entire backend. The gap columns exclude these entries.",
        "\n".join(table),
        "## Record a device limitation",
        "Add `// [unsupported(function_name)]: reason` inside the relevant Rust trait `impl` block. "
        "The tracker matches controls to their `supports_...` flags. You can use the flag name "
        "directly when it differs from the function name. Telemetry is tracked by trait. A marker "
        "on a getter or parser applies to the telemetry entry when the entire trait uses defaults. "
        "Use markers for verified limitations across all models and firmware versions handled by the backend.",
        "```rust\n"
        "// [unsupported(set_power_limit)]: The firmware API has no power-limit control.\n"
        "// [unsupported(get_psu_fans)]: The PSU has no fan.\n"
        "```",
        "Run `python scripts/docs/gen_supported_devices.py` from the repository root to update the report.",
        "## Gaps by backend",
        *details,
    ]) + "\n"


def model_family_name(model: ModelEntry) -> str:
    text = model.names[0].replace("_", " ").upper()
    tokens = re.findall(r"[A-Z]*\d[A-Z0-9+.-]*|[A-Z]+", text)
    digit_index = next(
        (idx for idx, token in enumerate(tokens) if any(ch.isdigit() for ch in token)),
        None,
    )
    token = tokens[digit_index] if digit_index is not None else ""
    if not token:
        return tokens[0] if tokens else model.variant

    token = token.strip(".-")
    if match := re.match(r"^([A-Z]+)(\d+)", token):
        return f"{match.group(1)}{match.group(2)}"
    if match := re.match(r"^(\d+)", token):
        if digit_index and (previous := tokens[digit_index - 1]).isalpha():
            if len(previous) <= 5:
                return previous
        digits = match.group(1)
        if len(digits) >= 3:
            return f"{digits[:-2]}xx"
        return digits

    return token


def group_model_families(models: tuple[ModelEntry, ...]) -> tuple[ModelFamily, ...]:
    grouped: dict[str, list[ModelEntry]] = {}

    for model in models:
        grouped.setdefault(model_family_name(model), []).append(model)

    return tuple(
        ModelFamily(
            name=name,
            models=tuple(sorted(items, key=lambda item: natural_sort_key(item.names[0]))),
        )
        for name, items in sorted(grouped.items(), key=lambda item: natural_sort_key(item[0]))
    )


def family_summary_text(families: tuple[ModelFamily, ...]) -> str:
    family_label = "family" if len(families) == 1 else "families"
    visible = ", ".join(f"`{family.name}`" for family in families[:8])
    if len(families) > 8:
        visible = f"{visible}, ..."
    return f"{len(families)} {family_label}: {visible}"

def model_display(model: ModelEntry) -> str:
    primary, *aliases = model.names
    if aliases:
        alias_text = ", ".join(f"`{alias}`" for alias in aliases)
        return f"`{primary}` (also: {alias_text})"
    return f"`{primary}`"


def wrapped_inline_models(models: tuple[ModelEntry, ...], line_width: int = 120) -> str:
    lines: list[str] = []
    for model in models:
        lines.append(f"\t\t - [x] {model_display(model)}")
    return "\n".join(lines)


def exact_models_markdown(makes: tuple[MakeModels, ...]) -> str:
    lines: list[str] = []

    for make in makes:
        families = group_model_families(make.models)
        count = len(make.models)
        model_label = "model" if count == 1 else "models"
        family_label = "family" if len(families) == 1 else "families"
        lines.extend(
            [
                (
                    f"??? quote \"{make.make} ({count} {model_label} across "
                    f"{len(families)} {family_label})\""
                ),
                "",
            ]
        )

        for family in families:
            family_count = len(family.models)
            family_model_label = "model" if family_count == 1 else "models"
            lines.extend(
                [
                    (
                        f"\t??? note \"{family.name} family "
                        f"({family_count} {family_model_label})\""
                    ),
                    wrapped_inline_models(family.models),
                ]
            )

    return "\n".join(lines).rstrip()


def build_markdown(backend_rows: tuple[SupportRow, ...]) -> str:
    rows = collect_firmware_support_rows(backend_rows)
    makes = collect_make_models()

    return (
            "\n\n".join(
                [
                    "# Supported Devices",
                    (
                        "<!-- Generated by scripts/generate_supported_devices.py; "
                        "do not edit manually. -->"
                    ),
                    (
                        "This page is generated from the Rust source. The support matrix is "
                        "derived from each backend's `supports_...` methods; model lists are "
                        "derived from the make model enums."
                    ),
                    (
                        "Legend:\n\n"
                        " - :lucide-check-check: means every backend subtype for that firmware type supports the function\n"
                        " - :lucide-list-todo: means support is mixed or conditional\n"
                        " - :lucide-x: means no backend subtype supports it\n"
                    ),
                    "## Support Matrix\n\n" + support_matrix_markdown(rows),
                    "## Exact Supported Models\n\n" + exact_models_markdown(makes),
                    ]
            )
            + "\n"
    )


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--output",
        type=Path,
        default=DEFAULT_OUTPUT,
        help=(
            "Markdown file to write. Defaults to "
            f"{DEFAULT_OUTPUT.relative_to(REPO_ROOT)}."
        ),
    )
    parser.add_argument(
        "--check",
        action="store_true",
        help="Fail if a generated report is out of date.",
    )
    return parser.parse_args()


def main() -> int:
    args = parse_args()
    output = REPO_ROOT / args.output
    core = read_text(CORE_MINER_TRAITS)
    methods_by_trait = {}
    for trait in (trait for traits in CAPABILITY_TRAITS.values() for trait in traits):
        declaration = re.search(rf"^pub trait {trait}\b[^{{]*\{{", core, re.M)
        if declaration is None:
            raise ValueError(f"Missing core trait {trait}")
        start = declaration.end()
        block = core[start:find_matching_brace(core, start - 1)]
        methods_by_trait[trait] = re.findall(r"^\s*fn (supports_\w+)\(", block, re.M)
    telemetry_traits = {}
    for declaration in re.finditer(r"^pub trait (\w+): CollectData\s*\{", core, re.M):
        start = declaration.end()
        block = core[start:find_matching_brace(core, start - 1)]
        telemetry_traits[declaration[1]] = re.findall(r"^\s*(?:async\s+)?fn (\w+)\(", block, re.M)
    supports, device_limitations = collect_backend_supports(methods_by_trait, telemetry_traits)
    rows = collect_support_rows(supports)
    outputs = {output: build_markdown(rows)}
    if output == DEFAULT_OUTPUT:
        groups = {
            group: [method for trait in traits for method in methods_by_trait[trait]]
            for group, traits in CAPABILITY_TRAITS.items()
        }
        groups["Telemetry"] = list(telemetry_traits)
        outputs[BACKEND_OUTPUT] = backend_gaps_markdown(rows, groups, device_limitations)

    status = 0
    for path, content in outputs.items():
        name = path.relative_to(REPO_ROOT) if path.is_relative_to(REPO_ROOT) else path
        if args.check:
            if not path.exists() or read_text(path) != content:
                print(f"{name} is not up to date", file=sys.stderr)
                status = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content, encoding="utf-8", newline="\n")
            print(f"Wrote {name}")
    return status


if __name__ == "__main__":
    sys.exit(main())
