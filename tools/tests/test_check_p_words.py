from __future__ import annotations

import struct

import check_p_words as cpw
import pytest


def test_real_repo_csvs_and_p_words_pass():
    errors = cpw.verify_tables(
        cpw.P_WORDS_RS.read_text(encoding="utf-8"),
        cpw.load_base_words(cpw.WORDS_CSV),
        cpw.load_analog_types(cpw.TYPES_CSV),
        cpw.load_oracle_u0(cpw.ORACLE_CSV),
    )
    assert errors == []


def test_parse_rust_consts_errors_when_missing():
    with pytest.raises(ValueError, match="GAIN_PER_P16"):
        cpw.parse_rust_consts("const FOO: f32 = 1.0;")
    with pytest.raises(ValueError, match="ROWS"):
        cpw.parse_rust_consts(
            "pub const GAIN_PER_P16: f32 = 1.6;\npub const ORACLE_SUPER_ROW: f32 = 1.9;"
        )


def test_verify_tables_detects_sync_and_super_mismatch():
    src = cpw.P_WORDS_RS.read_text(encoding="utf-8")
    base = cpw.load_base_words(cpw.WORDS_CSV)
    types = cpw.load_analog_types(cpw.TYPES_CSV)
    oracle = cpw.load_oracle_u0(cpw.ORACLE_CSV)

    base[30][16] = 0x3E800000
    base[22].pop(-17)
    errors = cpw.verify_tables(src, base, types, oracle)
    assert any("sync type 30" in e for e in errors)
    assert any("SUPER types with P[-17]" in e for e in errors)


def test_verify_firmware_words_checks_presence():
    blob = b"".join(struct.pack("<I", w) for w in cpw.FW_WORDS.values())
    assert cpw.verify_firmware_words(blob) == []
    assert len(cpw.verify_firmware_words(b"")) == len(cpw.FW_WORDS)


def test_main_runs_with_missing_firmware(tmp_path, capsys):
    rc = cpw.main(["--firmware", str(tmp_path / "missing.bin")])
    assert rc == 0
    out = capsys.readouterr().out
    assert "check_p_words OK" in out
    assert "firmware skipped" in out
