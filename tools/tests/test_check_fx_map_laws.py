"""Unit tests for tools/check_fx_map_laws.py."""

from __future__ import annotations

import json
import struct
from pathlib import Path

import check_fx_map_laws as mod


def test_committed_csv_checks_pass() -> None:
    assert mod.check_param_fits() == []
    assert mod.check_reverb_amt() == []
    assert mod.check_small_id_laws() == []


def test_main_returns_zero_without_local_images() -> None:
    assert mod.main([]) == 0


def test_reverb_and_delay_endpoints() -> None:
    assert mod.delay_send(0.0) == 0.0
    assert mod.delay_send(64.0) == 1.0
    assert mod.delay_dry(0.0) == 1.0
    assert mod.delay_dry(64.0) == 1.0
    assert mod.reverb_send(0.0) == 0.0
    assert mod.reverb_send(127.0) == 1.0
    assert mod.reverb_dry(127.0) == 0.0


def test_optional_bank0_boot_log_and_core1_checks(tmp_path: Path) -> None:
    bank0 = tmp_path / "bank0.bin"
    buf = bytearray(0x12798)
    for off, word in mod.BANK0_CMP_OFFSETS.items():
        struct.pack_into("<I", buf, off, word)
    bank0.write_bytes(buf)
    assert mod.check_bank0(bank0) == []

    boot_log = tmp_path / "boot_log.jsonl"
    lines = [json.dumps({"dm": dm, "w2": f"0x{word:08x}"}) for dm, word in mod.BOOT_CMP_DM.items()]
    boot_log.write_text("\n".join(lines), encoding="utf-8")
    assert mod.check_boot_log(boot_log) == []

    core1 = tmp_path / "core1.bin"
    c1 = bytearray(4 * 0xB0150)
    for dm_hex, word in mod.BOOT_CMP_DM.items():
        struct.pack_into("<I", c1, 4 * int(dm_hex, 16), word)
    core1.write_bytes(c1)
    assert mod.check_core1(core1) == []
