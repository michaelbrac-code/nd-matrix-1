#!/usr/bin/env python3
"""Verify closed-form laws and constants in crates/nord-core/src/fx/fw_map.rs.

Checks the Rust source formulas against the committed ARM captures:
- docs/research/data/fx-param-fits.csv (delay, compressor, amp drive, all-pass, 13-node tone)
- docs/research/data/fx-reverb-amt.csv (all 128 kRvbAmt dry/wet pairs)
- docs/research/data/fx-small-id-laws.csv (kCmpResponse q16 words)

Optionally cross-checks local firmware images/logs (never committed, D20/D128):
- --bank0 <bank0_CODE.bin>: offsets 0x12788, 0x1278C, 0x12790
- --boot-log <boot_log.jsonl>: ARM boot writes to DM(0xB0148..0xB014B)
- --core1 <core1_sram.bin>: static init words at DM(0xB0148..0xB014B)

Outputs only derived pass/fail statuses and measured errors (no raw bytes/disassembly).
"""

from __future__ import annotations

import argparse
import csv
import json
import math
import struct
import sys
from collections.abc import Callable
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DATA_DIR = ROOT / "docs" / "research" / "data"
PARAM_FITS_CSV = DATA_DIR / "fx-param-fits.csv"
REVERB_AMT_CSV = DATA_DIR / "fx-reverb-amt.csv"
SMALL_ID_CSV = DATA_DIR / "fx-small-id-laws.csv"

TOL_REL = 1.0e-5
TOL_REVERB = 1.5e-7
TOL_EQUAL_POWER = 2.5e-7

CMP_RESPONSE_ATTACK = (0x3DD10AC8, 0x3CBA9680)
CMP_RESPONSE_RELEASE = (0x39F18800, 0x3B16D300)
CMP_ATTACK_RIGHT = 0x3F800000
CMP_RELEASE_RIGHT = 0x3D23D70A

BANK0_CMP_OFFSETS = {
    0x12788: CMP_RESPONSE_ATTACK[0],
    0x1278C: CMP_RESPONSE_RELEASE[0],
    0x12790: CMP_RELEASE_RIGHT,
}

BOOT_CMP_DM = {
    "0xb0148": CMP_RESPONSE_ATTACK[0],
    "0xb0149": CMP_ATTACK_RIGHT,
    "0xb014a": CMP_RESPONSE_RELEASE[0],
    "0xb014b": CMP_RELEASE_RIGHT,
}

TONE_COUNTS = (-60, -59, -58, -45, -30, -15, -1, 0, 1, 15, 30, 45, 60)

TONE_SHELF_GAIN = (
    0xBF5279D0,
    0xBF512560,
    0xBF4FC700,
    0xBF39E570,
    0xBF140BB0,
    0xBEB38440,
    0xBCE90400,
    0x00000000,
    0x3CEAD800,
    0x3F0798E0,
    0x3FAB7EC8,
    0x40250B7C,
    0x408F2892,
)

TONE_SHELF_POLE_PIANO = (
    0xBF663DB6,
    0xBF658708,
    0xBF64CB98,
    0xBF5961D4,
    0xBF46DBC6,
    0xBF2D01DE,
    0xBF0D1328,
    0xBF0A7B80,
    0xBF0A7B80,
    0xBF0A7B80,
    0xBF0A7B80,
    0xBF0A7B80,
    0xBF0A7B80,
)

TONE_BASS_SMOOTHER_PIANO = (
    0x3DA03430,
    0x3D9BD470,
    0x3D979220,
    0x3D52F5C0,
    0x3D0A3E00,
    0x3CB49D00,
    0x3C725400,
    0x3C6B7C00,
    0x3C6B7C00,
    0x3C6B7C00,
    0x3C6B7C00,
    0x3C6B7C00,
    0x3C6B7C00,
)


def f32(word: int) -> float:
    return struct.unpack("<f", struct.pack("<I", word))[0]


def parse_samples(text: str) -> list[tuple[int, int]]:
    out: list[tuple[int, int]] = []
    for part in text.split(";"):
        v_str, _, w_str = part.partition(":")
        if v_str and w_str:
            out.append((int(v_str), int(w_str, 16)))
    return out


def worst_rel_error(samples: list[tuple[int, int]], form: Callable[[float], float]) -> float:
    vals = [f32(w) for _, w in samples]
    span = max(max(vals) - min(vals), 1.0e-9)
    return max(abs(form(float(v)) - w) / span for (v, _), w in zip(samples, vals, strict=True))


def delay_send(v: float) -> float:
    t = v / 64.0
    return min(1.0, t * t)


def delay_dry(v: float) -> float:
    d = 2.0 - v / 64.0
    return min(1.0, d * d)


def delay_feedback(v: float) -> float:
    return v / 127.0


def reverb_send(v: float) -> float:
    if v >= 127.0:
        return 1.0
    x = v / 128.0
    return x * x * (2.0 - x)


def reverb_dry(v: float) -> float:
    w = reverb_send(v)
    return math.sqrt(max(0.0, 1.0 - w * w))


def cmp_threshold(v: float) -> float:
    return -36.0 * v / 127.0


def cmp_makeup(v: float) -> float:
    u = v / 127.0
    return 1.0 + 5.72 * u * u


def amp_drive_target(v: float) -> float:
    return v / 127.0


def allpass_rate(v: int) -> int:
    return 12_800 + 16_384 * v


def allpass_wet(v: float) -> float:
    return v / 254.0


def allpass_dry(v: float) -> float:
    return 1.0 - v / 254.0


def find_series(
    rows: list[dict[str, str]],
    slot: str,
    typ: str,
    ident: str,
    lst: str,
    entry: str,
    ctx: str,
) -> list[tuple[int, int]]:
    full_id = f"Edt_Effects_{ident}"
    for r in rows:
        if (r["slot"], r["type"], r["id"], r["list"], r["entry"], r["ctx"]) == (
            slot,
            typ,
            full_id,
            lst,
            entry,
            ctx,
        ):
            return parse_samples(r["samples"])
    raise KeyError(f"missing series: {(slot, typ, full_id, lst, entry, ctx)}")


def check_param_fits(csv_path: Path = PARAM_FITS_CSV) -> list[str]:
    with csv_path.open(encoding="utf-8", newline="") as fh:
        rows = list(csv.DictReader(fh))

    failures: list[str] = []
    float_cases = [
        ("Dly", "0", "kDlyMix", "0xc0279098", "0", "-27", "delay_send", delay_send),
        ("Dly", "0", "kDlyMix", "0xc0279098", "0", "4", "delay_dry", delay_dry),
        ("Dly", "0", "kDlyFbkAmt", "0xc0279098", "0", "-26", "delay_feedback_L", delay_feedback),
        ("Dly", "0", "kDlyFbkAmt", "0xc0279098", "0", "-25", "delay_feedback_R", delay_feedback),
        ("Cmp", "", "kCmpAmt", "0xc0441558", "0", "-27", "cmp_threshold", cmp_threshold),
        ("Cmp", "", "kCmpAmt", "0xc0441558", "0", "-28", "cmp_makeup", cmp_makeup),
        ("Amp", "7", "kAmpDrive", "0xc04438d8", "0", "-32", "amp_drive_target", amp_drive_target),
        ("Fx1", "2", "kFx1Amt", "0xc02bb030", "1", "-26", "allpass_wet_t2", allpass_wet),
        ("Fx1", "2", "kFx1Amt", "0xc02bb030", "1", "-25", "allpass_dry_t2", allpass_dry),
        ("Fx1", "3", "kFx1Amt", "0xc02bb030", "1", "-22", "allpass_wet_t3", allpass_wet),
        ("Fx1", "3", "kFx1Amt", "0xc02bb030", "1", "-25", "allpass_dry_t3", allpass_dry),
    ]
    for slot, typ, ident, lst, entry, ctx, label, fn in float_cases:
        samples = find_series(rows, slot, typ, ident, lst, entry, ctx)
        err = worst_rel_error(samples, fn)
        ok = err < TOL_REL
        print(f"  [{'PASS' if ok else 'FAIL'}] {label}: n={len(samples)}, max_rel_err={err:.3e}")
        if not ok:
            failures.append(f"{label}: max_rel_err={err:.3e} >= {TOL_REL:.1e}")

    for typ in ("2", "3"):
        samples = find_series(rows, "Fx1", typ, "kFx1RateClkDiv", "0xc02bb030", "1", "-32")
        mismatches = [(v, w, allpass_rate(v)) for v, w in samples if w != allpass_rate(v)]
        ok = not mismatches
        print(f"  [{'PASS' if ok else 'FAIL'}] allpass_rate_t{typ}: n={len(samples)}, exact={ok}")
        if not ok:
            failures.append(f"allpass_rate_t{typ}: {len(mismatches)} mismatches")

    tone_cases = [
        ("Amp", "7", "kAmpTreble", "0xc04438d8", "2", "-27", "TONE_F", TONE_SHELF_GAIN),
        ("Amp", "7", "kAmpBass", "0xc04438d8", "2", "-32", "TONE_A", TONE_SHELF_GAIN),
        ("Amp", "7", "kAmpTreble", "0xc04438d8", "2", "-28", "TONE_E", TONE_SHELF_POLE_PIANO),
        ("Amp", "7", "kAmpBass", "0xc04438d8", "2", "-20", "TONE_BASS_A", TONE_BASS_SMOOTHER_PIANO),
    ]
    for slot, typ, ident, lst, entry, ctx, label, table in tone_cases:
        samples = find_series(rows, slot, typ, ident, lst, entry, ctx)
        want = list(zip(TONE_COUNTS, table, strict=True))
        ok = samples == want
        print(f"  [{'PASS' if ok else 'FAIL'}] {label}: n={len(samples)}, exact_bits={ok}")
        if not ok:
            failures.append(f"{label}: mismatch vs fw_map.rs 13-node table")

    return failures


def check_reverb_amt(csv_path: Path = REVERB_AMT_CSV) -> list[str]:
    max_wet_err = 0.0
    max_dry_err = 0.0
    max_pow_err = 0.0
    count = 0
    with csv_path.open(encoding="utf-8", newline="") as fh:
        for r in csv.DictReader(fh):
            v = int(r["value"])
            dw = f32(int(r["dry_word"]))
            ww = f32(int(r["wet_word"]))
            max_wet_err = max(max_wet_err, abs(reverb_send(float(v)) - ww))
            max_dry_err = max(max_dry_err, abs(reverb_dry(float(v)) - dw))
            max_pow_err = max(max_pow_err, abs(ww * ww + dw * dw - 1.0))
            count += 1

    failures: list[str] = []
    ok = (
        count == 128
        and max_wet_err < TOL_REVERB
        and max_dry_err < TOL_REVERB
        and max_pow_err < TOL_EQUAL_POWER
    )
    print(
        f"  [{'PASS' if ok else 'FAIL'}] reverb_amt: n={count}, "
        f"max_wet_err={max_wet_err:.3e}, max_dry_err={max_dry_err:.3e}, "
        f"max_pow_err={max_pow_err:.3e}"
    )
    if not ok:
        failures.append(
            f"reverb_amt: n={count}, wet={max_wet_err:.3e}, "
            f"dry={max_dry_err:.3e}, pow={max_pow_err:.3e}"
        )
    return failures


def check_small_id_laws(csv_path: Path = SMALL_ID_CSV) -> list[str]:
    found: dict[str, tuple[int, ...]] = {}
    with csv_path.open(encoding="utf-8", newline="") as fh:
        for r in csv.DictReader(fh):
            if r["name"] == "Edt_Effects_kCmpResponse" and r["mode"] == "q16":
                found[r["dm_word"]] = tuple(int(w, 16) for w in r["words"].split())

    expected = {
        "0xb0148": CMP_RESPONSE_ATTACK,
        "0xb0149": (CMP_ATTACK_RIGHT,),
        "0xb014a": CMP_RESPONSE_RELEASE,
        "0xb014b": (CMP_RELEASE_RIGHT,),
    }
    failures: list[str] = []
    for dm, want in expected.items():
        got = found.get(dm)
        ok = got == want
        print(f"  [{'PASS' if ok else 'FAIL'}] kCmpResponse {dm}: match={ok}")
        if not ok:
            failures.append(f"kCmpResponse {dm}: got {got}, want {want}")
    return failures


def check_bank0(path: Path) -> list[str]:
    data = path.read_bytes()
    failures: list[str] = []
    for off, want in BANK0_CMP_OFFSETS.items():
        got = struct.unpack_from("<I", data, off)[0]
        ok = got == want
        print(f"  [{'PASS' if ok else 'FAIL'}] bank0_CODE.bin[0x{off:X}]: match={ok}")
        if not ok:
            failures.append(f"bank0[0x{off:X}]: got 0x{got:08X}, want 0x{want:08X}")
    return failures


def check_boot_log(path: Path) -> list[str]:
    seen: dict[str, set[int]] = {dm: set() for dm in BOOT_CMP_DM}
    with path.open(encoding="utf-8", errors="replace") as fh:
        for line in fh:
            if not any(dm in line.lower() for dm in BOOT_CMP_DM):
                continue
            rec = json.loads(line)
            dm = str(rec.get("dm", "")).lower()
            if dm in seen and "w2" in rec:
                seen[dm].add(int(rec["w2"], 16))
    failures: list[str] = []
    for dm, want in BOOT_CMP_DM.items():
        vals = seen[dm]
        ok = vals == {want}
        print(f"  [{'PASS' if ok else 'FAIL'}] boot_log DM({dm}): matches_arm_word={ok}")
        if not ok:
            failures.append(f"boot_log DM({dm}): got {vals}, want {{0x{want:08X}}}")
    return failures


def check_core1(path: Path) -> list[str]:
    data = path.read_bytes()
    # Report exact float deltas between static SHARC init and ARM boot words (informational).
    for dm_hex, arm_word in BOOT_CMP_DM.items():
        addr = int(dm_hex, 16)
        init_word = struct.unpack_from("<I", data, 4 * addr)[0]
        delta = abs(f32(init_word) - f32(arm_word))
        print(f"  [INFO] core1 DM({dm_hex}) static_init_vs_arm_abs_err={delta:.3e}")
    return []


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bank0", type=Path, help="Path to local bank0_CODE.bin")
    parser.add_argument("--boot-log", type=Path, help="Path to local boot_log.jsonl")
    parser.add_argument("--core1", type=Path, help="Path to local FX/core1_sram.bin")
    args = parser.parse_args(argv)

    failures: list[str] = []
    print("check_fx_map_laws: fx-param-fits.csv")
    failures.extend(check_param_fits())
    print("check_fx_map_laws: fx-reverb-amt.csv")
    failures.extend(check_reverb_amt())
    print("check_fx_map_laws: fx-small-id-laws.csv")
    failures.extend(check_small_id_laws())

    if args.bank0 and args.bank0.is_file():
        print("check_fx_map_laws: bank0_CODE.bin")
        failures.extend(check_bank0(args.bank0))
    if args.boot_log and args.boot_log.is_file():
        print("check_fx_map_laws: boot_log.jsonl")
        failures.extend(check_boot_log(args.boot_log))
    if args.core1 and args.core1.is_file():
        print("check_fx_map_laws: FX/core1_sram.bin")
        failures.extend(check_core1(args.core1))

    if failures:
        print("FAILURES:")
        for msg in failures:
            print(f"  - {msg}")
        return 1
    print("OK: all checked fw_map.rs laws and constants match.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
