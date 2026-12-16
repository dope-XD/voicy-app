"""Voicy brand generator: one geometry, every asset.

The mark is "V." -- a V drawn as a single rounded stroke, followed by a full
stop. Speech goes in, punctuated text comes out. The dot doubles as Voicy's
status light: monochrome at rest, ember while recording, dimmed while
transcribing, amber when something needs attention.

The wordmark "voicy" is built from the same monoline, round-capped stroke.

Run:  python branding/build.py
Writes SVGs to branding/out/ and the shared geometry to
src/components/brand/geometry.ts. Rasterize with `bun tauri icon` (see
branding/README.md).
"""

from __future__ import annotations

import math
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "branding" / "out"
TS_OUT = ROOT / "src" / "components" / "brand" / "geometry.ts"

# ---------------------------------------------------------------------------
# Palette
# ---------------------------------------------------------------------------
INK = "#1D1D1F"  # light-mode text, dark tray glyph
PAPER = "#F5F5F7"  # dark-mode text, light tray glyph
EMBER = "#FF5B2E"  # recording / brand accent
AMBER = "#FFB020"  # attention
ICON_TOP = "#2E2E33"
ICON_BOTTOM = "#0C0C0E"

# ---------------------------------------------------------------------------
# Mark geometry, in a 100 x 100 box
# ---------------------------------------------------------------------------
MARK_STROKE = 13.5
MARK_V = [(24.0, 28.5), (43.0, 71.5), (62.0, 28.5)]
_v_bottom = MARK_V[1][1] + MARK_STROKE / 2  # round join reaches this low
MARK_DOT_R = 7.2
MARK_DOT = (76.0, _v_bottom - MARK_DOT_R)  # sits on the V's baseline


def mark_v_path() -> str:
    (x0, y0), (x1, y1), (x2, y2) = MARK_V
    return f"M{x0:g} {y0:g}L{x1:g} {y1:g}L{x2:g} {y2:g}"


def mark_svg(glyph: str, dot: str, dot_opacity: float = 1.0) -> str:
    """The bare mark, for tray icons and small UI."""
    cx, cy = MARK_DOT
    return (
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">'
        f'<path d="{mark_v_path()}" fill="none" stroke="{glyph}" '
        f'stroke-width="{MARK_STROKE}" stroke-linecap="round" stroke-linejoin="round"/>'
        f'<circle cx="{cx:g}" cy="{cy:g}" r="{MARK_DOT_R:g}" fill="{dot}" '
        f'fill-opacity="{dot_opacity:g}"/>'
        "</svg>"
    )


def app_icon_svg(inset: float, radius: float) -> str:
    """Graphite squircle with the mark in paper and the dot in ember.

    `inset` / `radius` are in the 1024 canvas: macOS wants the Big Sur grid
    (100 / 186); Windows reads better nearly full-bleed.
    """
    size = 1024 - 2 * inset
    scale = size * 0.70 / 100  # mark box takes 70% of the tile
    offset = 512 - 50 * scale
    cx, cy = MARK_DOT
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024">
  <defs>
    <linearGradient id="tile" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="{ICON_TOP}"/>
      <stop offset="1" stop-color="{ICON_BOTTOM}"/>
    </linearGradient>
    <linearGradient id="rim" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#FFFFFF" stop-opacity="0.16"/>
      <stop offset="0.5" stop-color="#FFFFFF" stop-opacity="0.03"/>
      <stop offset="1" stop-color="#FFFFFF" stop-opacity="0.06"/>
    </linearGradient>
    <radialGradient id="glow" cx="0.5" cy="0" r="0.9">
      <stop offset="0" stop-color="#FFFFFF" stop-opacity="0.07"/>
      <stop offset="1" stop-color="#FFFFFF" stop-opacity="0"/>
    </radialGradient>
  </defs>
  <rect x="{inset:g}" y="{inset:g}" width="{size:g}" height="{size:g}" rx="{radius:g}" fill="url(#tile)"/>
  <rect x="{inset:g}" y="{inset:g}" width="{size:g}" height="{size:g}" rx="{radius:g}" fill="url(#glow)"/>
  <rect x="{inset + 1.5:g}" y="{inset + 1.5:g}" width="{size - 3:g}" height="{size - 3:g}" rx="{radius - 1.5:g}" fill="none" stroke="url(#rim)" stroke-width="3"/>
  <g transform="translate({offset:.2f} {offset:.2f}) scale({scale:.4f})">
    <path d="{mark_v_path()}" fill="none" stroke="{PAPER}" stroke-width="{MARK_STROKE}" stroke-linecap="round" stroke-linejoin="round"/>
    <circle cx="{cx:g}" cy="{cy:g}" r="{MARK_DOT_R:g}" fill="{EMBER}"/>
  </g>
</svg>
"""


# ---------------------------------------------------------------------------
# Wordmark "voicy": monoline, round caps, x-height 18 in a 40-high box
# ---------------------------------------------------------------------------
W_STROKE = 5.2
X_TOP = 13.0
BASE = 31.0
DESC = 39.5
R = (BASE - X_TOP) / 2  # bowl radius
MID = X_TOP + R


def _fmt(v: float) -> str:
    return f"{v:.2f}".rstrip("0").rstrip(".")


def letter_v(x: float) -> tuple[str, float]:
    w = 16.0
    d = f"M{_fmt(x)} {_fmt(X_TOP)}L{_fmt(x + w / 2)} {_fmt(BASE)}L{_fmt(x + w)} {_fmt(X_TOP)}"
    return d, w


def letter_o(x: float) -> tuple[str, float]:
    cx = x + R
    d = (
        f"M{_fmt(cx - R)} {_fmt(MID)}"
        f"A{_fmt(R)} {_fmt(R)} 0 1 0 {_fmt(cx + R)} {_fmt(MID)}"
        f"A{_fmt(R)} {_fmt(R)} 0 1 0 {_fmt(cx - R)} {_fmt(MID)}Z"
    )
    return d, 2 * R


def letter_i(x: float) -> tuple[str, float]:
    return f"M{_fmt(x)} {_fmt(X_TOP)}L{_fmt(x)} {_fmt(BASE)}", 0.0


def letter_c(x: float) -> tuple[str, float]:
    cx = x + R
    a = math.radians(50)
    sx, sy = cx + R * math.cos(a), MID - R * math.sin(a)
    ex, ey = cx + R * math.cos(a), MID + R * math.sin(a)
    d = f"M{_fmt(sx)} {_fmt(sy)}A{_fmt(R)} {_fmt(R)} 0 1 0 {_fmt(ex)} {_fmt(ey)}"
    return d, sx - x


def letter_y(x: float) -> tuple[str, float]:
    w = 16.0
    rx0, ry0 = x + w, X_TOP
    rx1, ry1 = x + 5.5, DESC
    t = (BASE - ry0) / (ry1 - ry0)
    jx = rx0 + (rx1 - rx0) * t
    d = (
        f"M{_fmt(rx0)} {_fmt(ry0)}L{_fmt(rx1)} {_fmt(ry1)}"
        f"M{_fmt(x)} {_fmt(X_TOP)}L{_fmt(jx)} {_fmt(BASE)}"
    )
    return d, w


# (builder, space after this letter). Optical spacing: diagonals and open
# counters sit closer, straight stems a little further apart.
WORD = [
    (letter_v, 3.8),
    (letter_o, 5.0),
    (letter_i, 5.0),
    (letter_c, 4.0),
    (letter_y, 0.0),
]


def wordmark() -> tuple[str, float, tuple[float, float, float]]:
    """Returns (stroke path, total width, i-dot (cx, cy, r))."""
    x = W_STROKE / 2
    parts = []
    dot = (0.0, 0.0, 0.0)
    for builder, gap in WORD:
        d, w = builder(x)
        parts.append(d)
        if builder is letter_i:
            dot = (x, X_TOP - 8.4, W_STROKE * 0.62)
        x += w + W_STROKE + gap
    width = x - W_STROKE - 0.0 + W_STROKE / 2
    return "".join(parts), width, dot


def wordmark_svg(color: str) -> str:
    d, width, (dx, dy, dr) = wordmark()
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -1 {_fmt(width)} 43">'
        f'<path d="{d}" fill="none" stroke="{color}" stroke-width="{W_STROKE}" '
        'stroke-linecap="round" stroke-linejoin="round"/>'
        f'<circle cx="{_fmt(dx)}" cy="{_fmt(dy)}" r="{_fmt(dr)}" fill="{color}"/></svg>'
    )


# ---------------------------------------------------------------------------


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    TS_OUT.parent.mkdir(parents=True, exist_ok=True)

    (OUT / "app-icon-macos.svg").write_text(app_icon_svg(inset=100, radius=186))
    (OUT / "app-icon-windows.svg").write_text(app_icon_svg(inset=24, radius=200))

    # Tray: plain = light glyph for dark taskbars, _dark = ink glyph for light.
    tray = {
        "tray_idle": (PAPER, PAPER, 1.0),
        "tray_recording": (PAPER, EMBER, 1.0),
        "tray_transcribing": (PAPER, PAPER, 0.38),
        "tray_idle_warning": (PAPER, AMBER, 1.0),
        "tray_idle_dark": (INK, INK, 1.0),
        "tray_recording_dark": (INK, EMBER, 1.0),
        "tray_transcribing_dark": (INK, INK, 0.38),
        "tray_idle_warning_dark": (INK, AMBER, 1.0),
        # "Colored" tray theme (Linux): ink glyph, brand dot.
        "handy": (INK, EMBER, 1.0),
        "recording": (INK, EMBER, 1.0),
        "transcribing": (INK, EMBER, 0.38),
        "handy_warning": (INK, AMBER, 1.0),
    }
    for name, (glyph, dot, op) in tray.items():
        (OUT / f"{name}.svg").write_text(mark_svg(glyph, dot, op))

    (OUT / "wordmark-ink.svg").write_text(wordmark_svg(INK))
    (OUT / "wordmark-paper.svg").write_text(wordmark_svg(PAPER))

    d, width, (dx, dy, dr) = wordmark()
    cx, cy = MARK_DOT
    TS_OUT.write_text(
        "// Generated by branding/build.py -- edit the generator, not this file.\n\n"
        "export const MARK = {\n"
        f'  vPath: "{mark_v_path()}",\n'
        f"  stroke: {MARK_STROKE},\n"
        f"  dot: {{ cx: {cx:g}, cy: {cy:g}, r: {MARK_DOT_R:g} }},\n"
        "} as const;\n\n"
        "export const WORDMARK = {\n"
        f'  path: "{d}",\n'
        f"  stroke: {W_STROKE},\n"
        f"  width: {_fmt(width)},\n"
        "  height: 42,\n"
        f"  dot: {{ cx: {_fmt(dx)}, cy: {_fmt(dy)}, r: {_fmt(dr)} }},\n"
        "} as const;\n",
        encoding="utf-8",
    )
    print(f"wrote {OUT} and {TS_OUT}")


if __name__ == "__main__":
    main()
