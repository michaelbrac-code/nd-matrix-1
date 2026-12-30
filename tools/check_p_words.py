#!/usr/bin/env python3
"""Check the CSV-backed constants and comments of `synth/p_words.rs`.

Verifies the committed tables (`synth-p-words.csv`, `synth-wave-types.csv`,
`synth-osc-gain-oracle.csv`) against the source file
`crates/nord-core/src/synth/p_words.rs`:

* All 74 base types (`a = 0, b = 0`, types `0..73`) are present in `synth-p-words.csv`.
* All 45 ANALOG waves (`bank = 0`, category counts `[7, 3, 9, 5, 7, 6, 5, 3]`) in
  `synth-wave-types.csv` resolve to a type with non-empty base words.
* Each `ROWS` entry in `p_words.rs` maps to the expected `P[16]`, `osc1_weight`
  (`P[-16] + P[-13]`), `osc2_weight` (`P[-12] + P[-9]`), and `GAIN_PER_P16 * P[16] * osc1_weight`.
* Pure pulse types `3, 4, 5` and SYNC pulse types `30, 31, 32` carry exact float32 `P[16]`
  gains `0.175`, `0.2`, `0.25` (`0x3e333333`, `0x3e4ccccd`, `0x3e800000`).
* MULTI `(5, 0)` (type `16`) has `P[16] = 0.17677669`, `osc2_weight = 0.85`, `ratio2 = 1.008702`.
* SUPER types (those writing `P[-17]`) are exactly `[22, 23, 24, 25, 26]`, share the same
  8 lane-x unison ratios `P[-32 + 2*j]`, and carry `P[-16] = 1/sqrt(2)` and
  `P[16] = [0.08838835, 0.06614378, 0.125, 0.125, 0.125]`.
* `synth-osc-gain-oracle.csv` unison-0 `needed_row_gain` values match the figures cited in
  `p_words.rs` (`shapesq`, `other`, `fm`, `shape`, `multi`, `super`) and `ORACLE_SUPER_ROW`.

With `--firmware PATH` (or default `target/fw_unpacked/bank0_CODE.bin` if present), also checks
that the exact IEEE-754 float32 literal words appear in the local OS v1.66 ARM image. No firmware
bytes or disassembly are stored here (D20, D128).

Usage: uv run python tools/check_p_words.py [--firmware PATH]
"""

from __future__ import annotations

import argparse
import csv
import math
import re
import statistics
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
P_WORDS_RS = ROOT / "crates/nord-core/src/synth/p_words.rs"
WORDS_CSV = ROOT / "docs/research/data/synth-p-words.csv"
TYPES_CSV = ROOT / "docs/research/data/synth-wave-types.csv"
ORACLE_CSV = ROOT / "docs/research/data/synth-osc-gain-oracle.csv"
DEFAULT_FIRMWARE = ROOT / "target/fw_unpacked/bank0_CODE.bin"

EXPECTED_TYPE_COUNT = 74
ANALOG_CAT_COUNTS = (7, 3, 9, 5, 7, 6, 5, 3)
EXPECTED_SUPER_TYPES = [22, 23, 24, 25, 26]
EXPECTED_PULSE_WORDS = {3: 0x3E333333, 4: 0x3E4CCCCD, 5: 0x3E800000}
EXPECTED_SYNC_WORDS = {30: 0x3E333333, 31: 0x3E4CCCCD, 32: 0x3E800000}
EXPECTED_SUPER_GAINS = {
    22: 0.088388346,
    23: 0.066143781,
    24: 0.125,
    25: 0.125,
    26: 0.125,
}
EXPECTED_ORACLE_U0 = {
    "shapesq": [1.006, 1.006, 1.006],
    "other": [1.001],
    "fm": [0.956, 0.999, 1.003],
    "shape": [0.994, 1.0, 1.001],
    "multi": [3.914, 4.047, 4.249],
    "super": [4.591, 4.918],
}
# Exact IEEE-754 float32 words present in bank0_CODE.bin (v1.66); no bytes/disassembly stored.
FW_WORDS = {
    "saw_p16_0.25": 0x3E800000,
    "pulse_sync30_p16_0.175": 0x3E333333,
    "pulse_sync31_p16_0.2": 0x3E4CCCCD,
    "multi_p16_0.176777": 0x3E3504F3,
    "super0_p16_0.088388": 0x3DB504F3,
    "super1_p16_0.066144": 0x3D877664,
    "super24_p16_0.125": 0x3E000000,
    "multi_osc2_0.85": 0x3F59999A,
    "super_r0_0.997116": 0x3F7F42FF,
    "multi_super_r1_1.008702": 0x3F811D26,
    "inv_sqrt2_0.707107": 0x3F3504F3,
}


def word_to_f32(word: int) -> float:
    return struct.unpack("<f", struct.pack("<I", word & 0xFFFFFFFF))[0]


def load_base_words(path: Path) -> dict[int, dict[int, int]]:
    out: dict[int, dict[int, int]] = {}
    with path.open(encoding="utf-8") as fh:
        for row in csv.DictReader(fh):
            if row["a"] != "0" or row["b"] != "0":
                continue
            out.setdefault(int(row["type"]), {})[int(row["p_index"])] = int(row["word"], 16)
    return out


def load_analog_types(path: Path) -> dict[tuple[int, int], int]:
    out: dict[tuple[int, int], int] = {}
    with path.open(encoding="utf-8") as fh:
        for row in csv.DictReader(fh):
            if row["bank"] != "0":
                continue
            out[(int(row["cat"]), int(row["wave"]))] = int(row["type"])
    return out


def load_oracle_u0(path: Path) -> dict[str, list[float]]:
    out: dict[str, list[float]] = {}
    with path.open(encoding="utf-8") as fh:
        for row in csv.DictReader(fh):
            if int(row["unison"]) == 0:
                out.setdefault(row["p_wave"], []).append(float(row["needed_row_gain"]))
    return {k: sorted(v) for k, v in out.items()}


def parse_rust_consts(text: str) -> tuple[float, float, list[tuple[str, int, int]]]:
    m_gain = re.search(r"pub const GAIN_PER_P16:\s*f32\s*=\s*([0-9.]+);", text)
    m_super = re.search(r"pub const ORACLE_SUPER_ROW:\s*f32\s*=\s*([0-9.]+);", text)
    if not m_gain or not m_super:
        raise ValueError("missing GAIN_PER_P16 or ORACLE_SUPER_ROW in p_words.rs")
    m_rows = re.search(
        r"const ROWS:\s*\[\(PWave,\s*u8,\s*u8\);\s*\d+\]\s*=\s*\[(.*?)\];", text, re.S
    )
    if not m_rows:
        raise ValueError("missing ROWS table in p_words.rs")
    rows = [
        (name, int(cat), int(wave))
        for name, cat, wave in re.findall(r"\(PWave::(\w+),\s*(\d+),\s*(\d+)\)", m_rows.group(1))
    ]
    return float(m_gain.group(1)), float(m_super.group(1)), rows


def val(block: dict[int, int], idx: int) -> float:
    return word_to_f32(block[idx]) if idx in block else 0.0


def verify_tables(
    src_text: str,
    base_words: dict[int, dict[int, int]],
    type_of: dict[tuple[int, int], int],
    oracle_u0: dict[str, list[float]],
) -> list[str]:
    errors: list[str] = []
    gain_per_p16, oracle_super_row, rows = parse_rust_consts(src_text)

    if len(base_words) != EXPECTED_TYPE_COUNT:
        errors.append(f"type count: got {len(base_words)}, want {EXPECTED_TYPE_COUNT}")

    for cat, count in enumerate(ANALOG_CAT_COUNTS):
        for wave in range(count):
            t = type_of.get((cat, wave))
            if t is None or not base_words.get(t):
                errors.append(f"analog wave ({cat},{wave}) missing base words (type={t})")

    for name, cat, wave in rows:
        t = type_of.get((cat, wave))
        if t is None or t not in base_words:
            errors.append(f"ROWS {name} ({cat},{wave}) has no base words")
            continue
        b = base_words[t]
        osc1 = val(b, -16) + val(b, -13)
        osc2 = val(b, -12) + val(b, -9)
        if abs(osc1 - 1.0) > 1e-6 or abs(osc2) > 1e-6:
            errors.append(f"ROWS {name} ({cat},{wave}) osc1={osc1}, osc2={osc2}, want (1, 0)")
        expected_gain = gain_per_p16 * val(b, 16) * osc1
        if name == "PurePulse" and abs(expected_gain - 0.28) > 1e-6:
            errors.append(f"PurePulse engine_gain={expected_gain}, want 0.28")
        elif name != "PurePulse" and abs(expected_gain - 0.4) > 1e-6:
            errors.append(f"{name} engine_gain={expected_gain}, want 0.4")

    for label, expected in (("pulse", EXPECTED_PULSE_WORDS), ("sync", EXPECTED_SYNC_WORDS)):
        for t, word in expected.items():
            got = base_words.get(t, {}).get(16)
            if got != word:
                errors.append(f"{label} type {t} P[16]={got}, want {word:#010x}")

    multi = base_words.get(type_of.get((5, 0), -1), {})
    if not multi:
        errors.append("MULTI (5,0) missing")
    else:
        ratio2 = val(multi, -30) / val(multi, -32)
        osc2_w = val(multi, -12) + val(multi, -9)
        if abs(ratio2 - 1.008702) > 1e-6:
            errors.append(f"MULTI ratio2={ratio2}, want 1.008702")
        if abs(osc2_w - 0.85) > 1e-6:
            errors.append(f"MULTI osc2_weight={osc2_w}, want 0.85")
        if abs(val(multi, 16) - 0.1767767) > 1e-6:
            errors.append(f"MULTI P[16]={val(multi, 16)}, want 0.1767767")

    super_types = sorted(t for t, b in base_words.items() if -17 in b)
    if super_types != EXPECTED_SUPER_TYPES:
        errors.append(f"SUPER types with P[-17]={super_types}, want {EXPECTED_SUPER_TYPES}")
    ref_ratios: list[float] | None = None
    for t in super_types:
        b = base_words[t]
        ratios = [val(b, -32 + 2 * j) for j in range(8)]
        if ref_ratios is None:
            ref_ratios = ratios
        elif any(abs(a - c) > 1e-6 for a, c in zip(ratios, ref_ratios)):
            errors.append(f"SUPER type {t} unison_ratios_x differs from type {super_types[0]}")
        if abs(val(b, -16) - math.sqrt(0.5)) > 1e-6:
            errors.append(f"SUPER type {t} P[-16]={val(b, -16)}, want 1/sqrt(2)")
        want_g = EXPECTED_SUPER_GAINS.get(t)
        if want_g is not None and abs(val(b, 16) - want_g) > 1e-6:
            errors.append(f"SUPER type {t} P[16]={val(b, 16)}, want {want_g}")

    for wave, want in EXPECTED_ORACLE_U0.items():
        got = oracle_u0.get(wave, [])
        if len(got) != len(want) or any(abs(a - b) > 1e-6 for a, b in zip(got, want)):
            errors.append(f"oracle u0 {wave}={got}, want {want}")

    if "super" in oracle_u0:
        med = statistics.median(oracle_u0["super"])
        want_row = gain_per_p16 * 0.25 * med
        if abs(oracle_super_row - want_row) > 0.005:
            errors.append(f"ORACLE_SUPER_ROW={oracle_super_row}, 0.4*median={want_row:.6f}")

    return errors


def verify_firmware_words(code_bytes: bytes) -> list[str]:
    errors: list[str] = []
    for name, word in FW_WORDS.items():
        pat = struct.pack("<I", word)
        if pat not in code_bytes:
            errors.append(f"firmware missing float32 word {name} ({word:#010x})")
    return errors


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0])
    ap.add_argument("--firmware", type=Path, default=None, help="optional path to bank0_CODE.bin")
    args = ap.parse_args(argv)

    errors = verify_tables(
        P_WORDS_RS.read_text(encoding="utf-8"),
        load_base_words(WORDS_CSV),
        load_analog_types(TYPES_CSV),
        load_oracle_u0(ORACLE_CSV),
    )

    fw_status = "skipped"
    fw_path = args.firmware if args.firmware is not None else DEFAULT_FIRMWARE
    if fw_path.is_file():
        fw_errors = verify_firmware_words(fw_path.read_bytes())
        errors.extend(fw_errors)
        fw_status = f"checked {len(FW_WORDS)} words in {fw_path.name}"

    if errors:
        print("check_p_words FAILED:")
        for e in errors:
            print(f"  - {e}")
        return 1

    print(
        f"check_p_words OK: {EXPECTED_TYPE_COUNT} types, "
        f"{sum(ANALOG_CAT_COUNTS)} analog waves, "
        f"{len(EXPECTED_SYNC_WORDS)} sync pulse words, "
        f"{len(EXPECTED_ORACLE_U0)} oracle waves; firmware {fw_status}."
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
