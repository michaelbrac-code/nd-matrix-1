"""Tests for the red colours of the stage panel."""

import red_panel_theme as t


def _rgb(text: str) -> tuple[int, int, int]:
    return t._parse(text)[:3]


def test_surfaces_turn_red_and_other_blue_greys_turn_neutral() -> None:
    r, g, b = _rgb(t.recolour("#243249", surface=True))
    assert r > 2 * max(g, b)
    r, g, b = _rgb(t.recolour("#243249", surface=False))
    assert max(r, g, b) - min(r, g, b) < 12


def test_cyan_turns_ivory_and_other_colours_stay() -> None:
    r, _, b = _rgb(t.recolour("#35e0e8", surface=False))
    assert r > b and r > 200
    assert t.recolour("#ffbc24", surface=True) == "#ffbc24"
    assert t.recolour("rgba(0, 0, 0, 0.5)", surface=True) == "rgba(0, 0, 0, 0.5)"


def test_only_the_rules_of_the_body_are_red() -> None:
    css = ".synth-body { color: #243249; }\n.btn { color: rgba(36, 50, 73, 0.5); }"
    out = t.red_css(css)
    assert "#243249" not in out and ".synth-body {" in out
    assert "0.5)" in out and "rgba(36, 50, 73" not in out
