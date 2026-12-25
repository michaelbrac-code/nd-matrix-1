"""Red colours for the baked stage panel (``bake_panel_from_html.py --theme red``).

The red panel is the same original design as the blue one: the same shapes, fonts and wordmark.
Its style sheet is derived from ``prototypes/panel-mock/styles.css``: the large surfaces turn
crimson, the other blue greys turn neutral and the cyan accent turns ivory.
"""

from __future__ import annotations

import colorsys
import re

# Rules whose blue greys are the body of the instrument.
SURFACES = re.compile(
    r"\.(side-cheek|chassis-(center|top-lip|front-lip)|end-cheek|organ-body|piano-body|synth-body"
    r"|fx-slate-area|fx-wrapper|keybed-cheek|ns4-chassis)\b"
)
IVORY_HUE = 38 / 360
CRIMSON_HUE = 354 / 360

# Colours that panel.js writes into the page.
INLINE = """
[stroke="#7f97ba"] { stroke: #d9a9a4; }
[stroke="#17727a"] { stroke: #5a0d13; }
[stop-color="#121926"] { stop-color: #202020; }
[stop-color="#0c111a"] { stop-color: #131313; }
[style*="#2c3440"] { background: #2b2b2b !important; }
"""

COLOUR = re.compile(r"#[0-9a-fA-F]{6}\b|rgba?\(\s*\d+\s*,\s*\d+\s*,\s*\d+(?:\s*,\s*[\d.]+)?\s*\)")
RULE = re.compile(r"([^{}]+)\{([^{}]*)\}")


def _parse(text: str) -> tuple[int, int, int, str | None]:
    if text.startswith("#"):
        return int(text[1:3], 16), int(text[3:5], 16), int(text[5:7], 16), None
    parts = [p.strip() for p in text[text.index("(") + 1 : -1].split(",")]
    return int(parts[0]), int(parts[1]), int(parts[2]), parts[3] if len(parts) > 3 else None


def recolour(text: str, *, surface: bool) -> str:
    """Return the red panel's colour for the CSS colour *text* of a rule."""
    r, g, b, alpha = _parse(text)
    hue, light, sat = colorsys.rgb_to_hls(r / 255, g / 255, b / 255)
    if 165 / 360 <= hue < 197 / 360 and sat > 0.35:
        hue, light, sat = IVORY_HUE, min(0.95, light * 0.55 + 0.42 * (light > 0.3)), 0.72
    elif 197 / 360 <= hue <= 245 / 360 and sat > 0.08 and light < 0.9:
        if surface and alpha is None:
            hue, light, sat = CRIMSON_HUE, light * 1.25 + 0.05, 0.72
        else:
            sat = sat * 0.08
    else:
        return text
    rgb = [round(c * 255) for c in colorsys.hls_to_rgb(hue, light, sat)]
    if alpha is None:
        return "#{:02x}{:02x}{:02x}".format(*rgb)
    return f"rgba({rgb[0]}, {rgb[1]}, {rgb[2]}, {alpha})"


def red_css(css: str) -> str:
    """Return the red panel's version of the style sheet *css*."""

    def rule(m: re.Match[str]) -> str:
        surface = bool(SURFACES.search(m[1]))
        body = COLOUR.sub(lambda c: recolour(c[0], surface=surface), m[2])
        return f"{m[1]}{{{body}}}"

    return RULE.sub(rule, css) + INLINE
