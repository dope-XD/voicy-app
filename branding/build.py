"""Voicy brand generator: one geometry, every asset.

The mark is a V made of two halves. Three thin lines come down on the left:
speech, with everything a voice carries. One solid line goes up on the right:
the finished sentence. The stripes come from the printing on 1970s and 80s
tape decks; the solid stroke is also Voicy's status light (ink at rest, orange
while recording, dimmed while transcribing, amber when something needs you).

At 24 px and below the three lines blur, so a small cut with two heavier lines
is used there.

The other two ideas that were drawn and set aside are in branding/concepts/.

Run:  python branding/build.py      (needs: pip install fonttools brotli)
Writes SVGs to branding/out/ and the shared geometry to
src/components/brand/geometry.ts. `node branding/rasterize.mjs` then makes the
tray images and the app icon source for `bun tauri icon`.
"""

from __future__ import annotations

from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "branding" / "out"
TS_OUT = ROOT / "src" / "components" / "brand" / "geometry.ts"
FONT = ROOT / "src" / "assets" / "fonts" / "hanken-grotesk-latin.woff2"

INK = "#22211F"  # graphite: light-mode text, dark tray glyph
PAPER = "#EFECE4"  # casing: dark-mode text, light tray glyph
ORANGE = "#F04E12"  # recording, the main action
AMBER = "#F2A71B"  # attention
DECK_TOP = "#2B2A27"
DECK_BOTTOM = "#171614"

# ---------------------------------------------------------------------------
# The mark, in a 100 x 100 box. Both halves lean at the same angle, and every
# gap is the same width.
# ---------------------------------------------------------------------------
TOP, BASE, LEAN = 18.0, 82.0, 0.5
SOLID_LEFT = 40.0  # where the solid stroke stands on the baseline


def _n(v: float) -> str:
    return f"{v:.2f}".rstrip("0").rstrip(".")


def _shape(points: list[tuple[float, float]]) -> str:
    return "M" + "L".join(f"{_n(x)} {_n(y)}" for x, y in points) + "Z"


def mark(lines: int, line: float, gap: float, solid: float) -> tuple[str, str]:
    """(path of the lines, path of the solid stroke), balanced around x = 50."""
    foot = 50 - solid / 2
    top_right = foot + LEAN * (BASE - TOP)
    solid_path = _shape(
        [(foot, BASE), (foot + solid, BASE), (top_right + solid, TOP), (top_right, TOP)]
    )
    span = lines * line + (lines - 1) * gap
    left = 100 - (top_right + solid)  # mirror the solid stroke's outer edge
    paths = []

    def meets(x_top: float) -> float:
        """Height where a line starting at x_top reaches the gap before the solid."""
        return (foot - gap + LEAN * BASE - x_top + LEAN * TOP) / (2 * LEAN)

    for i in range(lines):
        a = left + i * (line + gap)
        b = a + line
        ya, yb = min(BASE, meets(a)), min(BASE, meets(b))
        paths.append(
            _shape(
                [(a, TOP), (b, TOP), (b + LEAN * (yb - TOP), yb), (a + LEAN * (ya - TOP), ya)]
            )
        )
    assert span > 0
    return "".join(paths), solid_path


REGULAR = mark(lines=3, line=5.4, gap=4.0, solid=20.0)
SMALL = mark(lines=2, line=8.6, gap=5.2, solid=20.0)


def mark_svg(ink: str, solid: str, opacity: float = 1.0, cut=REGULAR) -> str:
    """The bare mark, cropped to its height: tray icons and small UI."""
    lines, bar = cut
    return (
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="4 4 92 92">'
        f'<path d="{lines}" fill="{ink}"/>'
        f'<path d="{bar}" fill="{solid}" fill-opacity="{opacity:g}"/></svg>'
    )


def app_icon_svg(inset: float, radius: float, cut=REGULAR) -> str:
    """The mark on a tape deck's black faceplate.

    `inset` / `radius` are in the 1024 canvas: macOS wants the Big Sur grid
    (100 / 186); Windows reads better nearly full-bleed.
    """
    size = 1024 - 2 * inset
    scale = size * 0.80 / 100
    offset = 512 - 50 * scale
    lines, bar = cut
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024">
  <defs>
    <linearGradient id="deck" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="{DECK_TOP}"/>
      <stop offset="1" stop-color="{DECK_BOTTOM}"/>
    </linearGradient>
  </defs>
  <rect x="{inset:g}" y="{inset:g}" width="{size:g}" height="{size:g}" rx="{radius:g}" fill="url(#deck)"/>
  <rect x="{inset + 2:g}" y="{inset + 2:g}" width="{size - 4:g}" height="{size - 4:g}" rx="{radius - 2:g}" fill="none" stroke="#FFFFFF" stroke-opacity="0.08" stroke-width="4"/>
  <g transform="translate({offset:.2f} {offset:.2f}) scale({scale:.4f})">
    <path d="{lines}" fill="{PAPER}"/>
    <path d="{bar}" fill="{ORANGE}"/>
  </g>
</svg>
"""


# ---------------------------------------------------------------------------
# The wordmark: "voicy" in the app's own typeface, bold and set tight, as
# outlines so it never waits for a font.
# ---------------------------------------------------------------------------
def wordmark() -> tuple[str, float, float]:
    """(path, width, height) with the ascender at 0."""
    from fontTools.pens.svgPathPen import SVGPathPen
    from fontTools.pens.transformPen import TransformPen
    from fontTools.ttLib import TTFont
    from fontTools.varLib.instancer import instantiateVariableFont

    font = instantiateVariableFont(TTFont(FONT), {"wght": 720})
    glyphs, cmap = font.getGlyphSet(), font.getBestCmap()
    scale = 40 / font["head"].unitsPerEm
    glyf = font["glyf"]
    top = max(glyf[cmap[ord(c)]].yMax for c in "voicy")
    low = min(glyf[cmap[ord(c)]].yMin for c in "voicy")
    pen = SVGPathPen(glyphs, ntos=_n)
    x = -glyf[cmap[ord("v")]].xMin
    for c in "voicy":
        name = cmap[ord(c)]
        glyphs[name].draw(TransformPen(pen, (scale, 0, 0, -scale, x * scale, top * scale)))
        x += font["hmtx"][name][0] - 0.022 * font["head"].unitsPerEm
        last = glyf[name].xMax - font["hmtx"][name][0]
    width = (x + 0.022 * font["head"].unitsPerEm + last) * scale
    return pen.getCommands(), width, (top - low) * scale


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    TS_OUT.parent.mkdir(parents=True, exist_ok=True)

    def write(name: str, svg: str) -> None:
        (OUT / f"{name}.svg").write_text(svg, encoding="utf-8")

    write("app-icon-macos", app_icon_svg(inset=100, radius=186))
    write("app-icon-windows", app_icon_svg(inset=24, radius=190))
    write("app-icon-small", app_icon_svg(inset=0, radius=190, cut=SMALL))

    # Tray: plain = light glyph for dark taskbars, _dark = ink glyph for light.
    tray = {
        "tray_idle": (PAPER, PAPER, 1.0),
        "tray_recording": (PAPER, ORANGE, 1.0),
        "tray_transcribing": (PAPER, PAPER, 0.38),
        "tray_idle_warning": (PAPER, AMBER, 1.0),
        "tray_idle_dark": (INK, INK, 1.0),
        "tray_recording_dark": (INK, ORANGE, 1.0),
        "tray_transcribing_dark": (INK, INK, 0.38),
        "tray_idle_warning_dark": (INK, AMBER, 1.0),
        # "Colored" tray theme (Linux).
        "voicy": (INK, ORANGE, 1.0),
        "recording": (INK, ORANGE, 1.0),
        "transcribing": (INK, ORANGE, 0.38),
        "voicy_warning": (INK, AMBER, 1.0),
    }
    for name, (ink, solid, opacity) in tray.items():
        write(name, mark_svg(ink, solid, opacity, SMALL))
    write("mark-ink", mark_svg(INK, ORANGE))
    write("mark-paper", mark_svg(PAPER, ORANGE))

    path, width, height = wordmark()
    for name, color in (("ink", INK), ("paper", PAPER)):
        write(
            f"wordmark-{name}",
            f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {_n(width)} {_n(height)}">'
            f'<path d="{path}" fill="{color}"/></svg>',
        )

    TS_OUT.write_text(
        "// Generated by branding/build.py -- edit the generator, not this file.\n\n"
        "/** The V: thin lines (speech) and one solid stroke (the sentence). */\n"
        "export const MARK = {\n"
        f'  lines:\n    "{REGULAR[0]}",\n  solid: "{REGULAR[1]}",\n'
        "} as const;\n\n"
        "/** The cut for 24 px and below. */\n"
        "export const MARK_SMALL = {\n"
        f'  lines:\n    "{SMALL[0]}",\n  solid: "{SMALL[1]}",\n'
        "} as const;\n\n"
        "export const WORDMARK = {\n"
        f'  path: "{path}",\n  width: {_n(width)},\n  height: {_n(height)},\n'
        "} as const;\n",
        encoding="utf-8",
    )
    print(f"wrote {OUT} and {TS_OUT}")


if __name__ == "__main__":
    main()
