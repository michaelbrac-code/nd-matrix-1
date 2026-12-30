import arm_program_fields as apf
import arm_program_kb_zone as akz


def test_default_fields_cover_all_seven_layers_and_global_flags():
    names = [f.name for f in akz.DEFAULT_FIELDS]
    assert names == [
        "organ_a_kb_zone",
        "organ_b_kb_zone",
        "piano_a_kb_zone",
        "piano_b_kb_zone",
        "synth_a_kb_zone",
        "synth_b_kb_zone",
        "synth_c_kb_zone",
        "cmp_global",
        "dly_global",
        "rvb_global",
    ]
    kb = [f for f in akz.DEFAULT_FIELDS if f.name.endswith("_kb_zone")]
    assert len({f.value for f in kb}) == 7
    assert all(0 <= f.value <= 11 and f.value != 5 for f in kb)


def test_patch_program_writes_non_overlapping_bits():
    blank = bytes(apf.HEADER + 820)
    patched = akz.patch_program(blank)
    payload = patched[apf.HEADER :]
    for f in akz.DEFAULT_FIELDS:
        assert akz.read_bits(payload, f.payload_bit, f.width) == f.value, f.name
    # Header bytes are untouched.
    assert patched[: apf.HEADER] == blank[: apf.HEADER]


def test_check_results_requires_exact_single_match():
    got = {f.name: [f.value] for f in akz.DEFAULT_FIELDS}
    got["cmp_global"] = []
    got["dly_global"] = [0, 1]
    rows = {r["field"]: r for r in akz.check_results(got)}
    assert rows["organ_a_kb_zone"]["match"] == 1
    assert rows["synth_c_kb_zone"]["match"] == 1
    assert rows["rvb_global"]["match"] == 1
    assert rows["cmp_global"]["match"] == 0
    assert rows["cmp_global"]["recalled_values"] == ""
    assert rows["dly_global"]["match"] == 0
    assert rows["dly_global"]["recalled_values"] == "0;1"
