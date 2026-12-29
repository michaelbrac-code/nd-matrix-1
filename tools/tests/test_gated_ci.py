"""`gated_ci.py`: the pinned download, the fresh unpack and a report that leaks no test output."""

from __future__ import annotations

import subprocess
import zipfile
from pathlib import Path

import gated_ci as g
import nord_os_urls
import pytest

ROOT = Path(__file__).resolve().parents[2]
EXE = nord_os_urls.file_name(g.VERSION, "exe")

OUTPUT = """running 3 tests
test a::passes ... ok
test a::fails ... FAILED

failures:

---- a::fails stdout ----
thread 'a::fails' (12) panicked at crates/x/src/a.rs:7:5:
assertion `left == right` failed
  left: [3735928559, 3405691582]
 right: []

failures:
    a::fails

test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out

error: test failed, to rerun pass `-p x --lib`
"""


def test_a_download_with_another_hash_is_deleted_and_refused(tmp_path):
    archive = tmp_path / "u.zip"
    archive.write_bytes(b"not the update")
    with pytest.raises(SystemExit, match="nothing was unpacked"):
        g.verify(archive)
    assert not archive.exists()


def test_unpack_takes_only_the_updater_into_a_new_directory(tmp_path):
    good, bad = tmp_path / "good.zip", tmp_path / "bad.zip"
    with zipfile.ZipFile(good, "w") as z:
        z.writestr(EXE, b"MZ")
    with zipfile.ZipFile(bad, "w") as z:
        z.writestr("../x.py", b"")
    assert g.unpack(good, tmp_path / "out").read_bytes() == b"MZ"
    with pytest.raises(FileExistsError):
        g.unpack(good, tmp_path / "out")
    with pytest.raises(SystemExit, match="exactly the expected"):
        g.unpack(bad, tmp_path / "out2")


def test_a_failed_vendor_step_tells_its_name_and_not_its_output(monkeypatch, capsys):
    done = subprocess.CompletedProcess([], 3, stdout=b"deadbeef", stderr=b"deadbeef")
    monkeypatch.setattr(g.subprocess, "run", lambda *a, **k: done)
    with pytest.raises(SystemExit) as e:
        g.quiet(["x"], "the step")
    assert "the step failed with exit code 3" in str(e.value)
    assert "deadbeef" not in str(e.value) + capsys.readouterr().out


def test_failures_are_names_and_source_lines_only():
    assert g.rust_failures(OUTPUT, 101) == ["a::fails (crates/x/src/a.rs:7)"]
    crash = "test result: ok. 1 passed; 0 failed\nerror: test failed, to rerun pass `-p x --lib`\n"
    assert g.rust_failures(crash, 101) == ["test binary failed: -p x --lib"]
    assert g.rust_failures("secret 0x1234", 101) == ["cargo test exit code 101 (output withheld)"]
    assert g.rust_failures("", 0) == ["cargo test ran no test"]


def test_the_report_keeps_needs_bank_failures_visible_and_apart():
    bank = "without_the_entry_the_voice_is_a_dc_level (crates/x.rs:1)"
    skips = {"reason with secret": {"t::a (crates/y.rs:4)", "t::b (crates/y.rs:4)"}}
    text = g.report(5, skips, [bank, "new_one (crates/z.rs:2)"], (9, 1, []))
    new, expected = text.split("### Failures of tests that need factory bank fixtures")
    assert "new_one" in new and bank not in new
    assert bank in expected and "- crates/y.rs:4: 2" in expected
    assert "| Rust | 5 | 2 | 2 |" in text and "secret" not in text


def test_the_job_fails_on_any_failure_even_an_expected_one(monkeypatch, tmp_path):
    exe = tmp_path / "exe"
    exe.write_bytes(b"")
    monkeypatch.setattr(g, "test_env", lambda _: {"NS4_OS_UPDATE_166": str(exe)})
    monkeypatch.setattr(g, "run_python", lambda *_: (1, 0, []))
    monkeypatch.delenv("GITHUB_STEP_SUMMARY", raising=False)
    name = next(iter(g.NEEDS_BANK))
    monkeypatch.setattr(g, "run_rust", lambda *_: (1, {}, [f"{name} (crates/x.rs:1)"]))
    assert g.run() == 1
    monkeypatch.setattr(g, "run_rust", lambda *_: (1, {}, []))
    assert g.run() == 0


def test_every_name_the_driver_lists_is_a_real_test():
    sources = "".join(p.read_text(errors="replace") for p in (ROOT / "crates").rglob("*.rs"))
    for name in g.NEEDS_BANK | {g.ALONE}:
        assert f"fn {name}(" in sources, name


def test_tests_get_the_data_variables_and_no_github_command_file():
    env = g.test_env({"GITHUB_STEP_SUMMARY": "/s", "GITHUB_ENV": "/e", "PATH": "/bin"})
    assert not [k for k in env if k.startswith("GITHUB_")]
    assert env["PATH"] == "/bin" and env["NS4_REQUIRE_IMAGES"] == "0"
    assert "NS4_FACTORY_BACKUP" not in env


def test_the_bridge_off_test_runs_without_the_wave_tables(monkeypatch, tmp_path):
    seen = []

    def cargo(args, env):
        seen.append((args, "NS4_WAVE_TABLES" in env))
        return 0, "test result: ok. 1 passed; 0 failed"

    monkeypatch.setattr(g, "cargo", cargo)
    passed, _, problems = g.run_rust({"NS4_WAVE_TABLES": "x"}, tmp_path)
    assert (passed, problems) == (2, [])
    assert seen[0][1] and seen[0][0][-2:] == ["--skip", g.ALONE]
    assert not seen[1][1] and seen[1][0][-2:] == ["--exact", g.ALONE]


def test_the_workflow_cannot_run_for_a_pull_request_and_keeps_nothing():
    text = (ROOT / ".github/workflows/firmware-gated.yml").read_text(encoding="utf-8")
    code = "\n".join(line.split("#", 1)[0] for line in text.splitlines())
    for banned in ("pull_request", "workflow_run", "secrets.", "rust-cache", "actions/cache"):
        assert banned not in code, banned
    assert "upload-artifact" not in code and "enable-cache: false" in code
    assert "github.ref == 'refs/heads/main'" in code
    assert "permissions:\n  contents: read\n" in code
