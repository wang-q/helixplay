#!/usr/bin/env python3
"""Writes the README hero, docs/readme/hero.svg: a vector image animated with CSS.

    py -3 tools/readme_hero.py

The right half is the real `dp` screen (ABBA -> ACA, edit distance 2), played in
miniature: the 20 cells fill row by row under a cursor, the traceback walks back from
the answer cell and lays down one alignment column per step, the distance appears, and
the frame fades back to the empty table so the loop has no seam.

Every element's own attributes describe the settled, final frame; the animation only
overrides them while it runs. A viewer that does not play SVG animation, or a reader who
asked for reduced motion, therefore sees the finished table rather than an empty one.
Edit this file, not the SVG: the keyframes are generated from the timeline below.
"""

from __future__ import annotations

import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "docs" / "readme" / "hero.svg"

W, H = 1200, 448
LOOP = 8.0  # seconds

# Timeline, in seconds.
FILL_START, CELL_DT, CELL_FADE = 0.5, 0.13, 0.25
TRACE_START, SEG_DT = 3.5, 0.36
TRACE_END = TRACE_START + 4 * SEG_DT
DIST_START, DIST_FADE = 5.0, 0.35
EXIT_START, EXIT_END = 7.3, 7.9
EXIT_MID = (EXIT_START + EXIT_END) / 2

# The dp screen's lecture example: ABBA (rows) against ACA (columns).
ROWS, COLS = "ABBA", "ACA"
D = [
    [0, 1, 2, 3],
    [1, 0, 1, 2],
    [2, 1, 1, 2],
    [3, 2, 2, 2],
    [4, 3, 3, 2],
]
PATH = [(4, 3), (3, 2), (2, 1), (1, 1), (0, 0)]  # traceback order, answer cell first
# Alignment columns, left to right: (top, bottom, kind). Traceback segment j lays down column 3 - j.
ALIGN = [("A", "A", "match"), ("B", "-", "gap"), ("B", "C", "miss"), ("A", "A", "match")]
STEPS = 25  # 20 cells + 5 traceback nodes, as the app's panel counts them

# Palette.
BG_A, BG_B = "#0a0f1e", "#101a38"
GLOW = "#3b82f6"
INK, INK_2, MUTED = "#f8fafc", "#e2e8f0", "#94a3b8"
SKY, CYAN, AMBER, GOLD = "#7dd3fc", "#67e8f9", "#fbbf24", "#fde68a"
CELL_EMPTY, CELL_EDGE = "#111a30", "#1c2742"
RAMP = ["#0f5163", "#1f4f86", "#3d4497", "#673f93", "#94407c"]  # cost 0..4
KIND = {"match": "#4ade80", "miss": "#fb7185", "gap": MUTED}
CHIP_FILL, CHIP_EDGE, CHIP_INK = "#111a33", "#27355a", "#cbd5e1"

SANS = "-apple-system, BlinkMacSystemFont, 'Segoe UI', 'PingFang SC', 'Microsoft YaHei', 'Noto Sans SC', sans-serif"
MONO = "ui-monospace, SFMono-Regular, Menlo, Consolas, 'Liberation Mono', monospace"

STEP, CELL = 62, 56
EPS = 0.002
EASE = "ease-out"
HOLD = "steps(1, end)"


def cx(c: int) -> int:
    """Centre x of grid column c."""
    return 758 + STEP * c


def cy(r: int) -> int:
    """Centre y of grid row r."""
    return 124 + STEP * r


def pct(t: float) -> str:
    text = f"{t / LOOP * 100:.3f}".rstrip("0").rstrip(".")
    return f"{text}%"


class Motion:
    """Collects one @keyframes block per animated element."""

    def __init__(self) -> None:
        self.blocks: list[str] = []

    def add(self, points: list[tuple[float, str, str]], cls: str = "m") -> str:
        """Points are (time, declarations, timing of the segment that starts there)."""
        name = f"k{len(self.blocks)}"
        frames = " ".join(
            f"{pct(t)}{{{css};animation-timing-function:{timing}}}" for t, css, timing in points
        )
        self.blocks.append(f"@keyframes {name}{{{frames}}}")
        return f' class="{cls}" style="animation-name:{name}"'

    def fade(self, t_in: float, length: float, t_out: float = EXIT_START, out: float = EXIT_END - EXIT_START) -> str:
        """Hidden, fades in at t_in, holds, fades out at t_out."""
        return self.add([
            (0, "opacity:0", HOLD),
            (t_in, "opacity:0", EASE),
            (t_in + length, "opacity:1", HOLD),
            (t_out, "opacity:1", EASE),
            (t_out + out, "opacity:0", HOLD),
            (LOOP, "opacity:0", HOLD),
        ])

    def shown(self, spans: list[tuple[float, float]]) -> str:
        """Visible exactly inside each [start, end) span, hidden elsewhere, no fades."""
        points = [(0.0, "opacity:0", HOLD)]
        for start, end in spans:
            points += [(start, "opacity:1", HOLD), (end, "opacity:0", HOLD)]
        points.append((LOOP, "opacity:0", HOLD))
        if spans and spans[0][0] == 0:
            points = points[1:]
        return self.add(points)


def cursor_track() -> list[tuple[float, tuple[int, int] | None]]:
    """Where the cursor sits from each time on: the cell being filled, then the traceback head."""
    track: list[tuple[float, tuple[int, int] | None]] = [(0.0, None)]
    track += [(FILL_START + i * CELL_DT, divmod(i, 4)) for i in range(20)]
    track += [(TRACE_START + k * SEG_DT, PATH[k]) for k in range(5)]
    track.append((TRACE_END + 0.3, None))
    return track


def spans_where(track, test) -> list[tuple[float, float]]:
    """The [start, end) spans of a step track during which test(value) holds."""
    spans = []
    for (t, value), (t_next, _) in zip(track, track[1:] + [(LOOP, None)]):
        if value is not None and test(value):
            if spans and math.isclose(spans[-1][1], t):
                spans[-1] = (spans[-1][0], t_next)
            else:
                spans.append((t, t_next))
    return spans


def hero() -> str:
    m = Motion()
    body: list[str] = []
    w = body.append

    # Ground.
    w(f'<rect width="{W}" height="{H}" rx="24" fill="url(#bg)"/>')
    w(f'<rect width="{W}" height="{H}" rx="24" fill="url(#glow)"/>')
    w(f'<rect x="0.5" y="0.5" width="{W - 1}" height="{H - 1}" rx="23.5" fill="none" stroke="#1e2a48"/>')

    # Title block (static).
    w(f'<g font-family="{SANS}">')
    w(f'<text x="64" y="94" font-size="20" fill="{SKY}" letter-spacing="2">生物信息学算法 · 动画讲解</text>')
    w(f'<text x="60" y="180" font-size="88" font-weight="700" fill="{INK}" letter-spacing="-1">HelixPlay</text>')
    w(f'<text x="64" y="238" font-size="32" font-weight="700" fill="{INK_2}">把生物信息学的经典算法</text>')
    w('<text x="64" y="282" font-size="32" font-weight="700" fill="url(#accent)">逐步演示</text>')
    w(f'<text x="192" y="282" font-size="32" font-weight="700" fill="{INK_2}">给你看</text>')
    w(f'<text x="64" y="328" font-size="20" fill="{MUTED}">每一步做了什么、为什么这样做，都在画面上演示出来。</text>')
    for x, width, label in [(64, 104, "51 个案例"), (178, 104, "10 个主题"), (292, 96, "中 / 英"), (398, 128, "桌面 + 网页")]:
        w(f'<rect x="{x}" y="362" width="{width}" height="34" rx="17" fill="{CHIP_FILL}" stroke="{CHIP_EDGE}"/>')
        w(f'<text x="{x + width / 2:g}" y="385" font-size="18" fill="{CHIP_INK}" text-anchor="middle">{label}</text>')
    w("</g>")

    # Headers: cyan underneath, an amber copy that shows while the cursor is in that row or column.
    track = cursor_track()
    w(f'<g font-family="{MONO}" font-size="24" font-weight="700" text-anchor="middle">')
    w(f'<text x="{cx(0)}" y="80" fill="#475569">-</text>')
    for c, ch in enumerate(COLS, start=1):
        w(f'<text x="{cx(c)}" y="80" fill="{SKY}">{ch}</text>')
        w(f'<text x="{cx(c)}" y="80" fill="{AMBER}" opacity="0"{m.shown(spans_where(track, lambda v, c=c: v[1] == c))}>{ch}</text>')
    for r, ch in enumerate(ROWS, start=1):
        w(f'<text x="702" y="{cy(r) + 8}" fill="{SKY}">{ch}</text>')
        w(f'<text x="702" y="{cy(r) + 8}" fill="{AMBER}" opacity="0"{m.shown(spans_where(track, lambda v, r=r: v[0] == r))}>{ch}</text>')
    w("</g>")

    # Empty table, then the cost colours fading in cell by cell.
    for r in range(5):
        for c in range(4):
            w(f'<rect x="{cx(c) - 28}" y="{cy(r) - 28}" width="{CELL}" height="{CELL}" rx="6" fill="{CELL_EMPTY}" stroke="{CELL_EDGE}"/>')
    cell_in = [FILL_START + i * CELL_DT for i in range(20)]
    for i in range(20):
        r, c = divmod(i, 4)
        w(f'<rect x="{cx(c) - 28}" y="{cy(r) - 28}" width="{CELL}" height="{CELL}" rx="6" fill="{RAMP[D[r][c]]}"{m.fade(cell_in[i], CELL_FADE)}/>')

    # Traceback path, drawn from the answer cell back to the origin one step at a time.
    pts = [(cx(c), cy(r)) for r, c in PATH]
    seg = [math.dist(a, b) for a, b in zip(pts, pts[1:])]
    total = sum(seg)
    walk = [(0, f"stroke-dashoffset:{total:.2f};opacity:1", HOLD), (TRACE_START, f"stroke-dashoffset:{total:.2f};opacity:1", "ease-in-out")]
    done = 0.0
    for k, length in enumerate(seg, start=1):
        done += length
        walk.append((TRACE_START + k * SEG_DT, f"stroke-dashoffset:{total - done:.2f};opacity:1", "ease-in-out" if k < 4 else HOLD))
    walk += [
        (EXIT_START, "stroke-dashoffset:0;opacity:1", EASE),
        (EXIT_END, "stroke-dashoffset:0;opacity:0", HOLD),
        (EXIT_END + 0.05, f"stroke-dashoffset:{total:.2f};opacity:0", HOLD),
        (LOOP, f"stroke-dashoffset:{total:.2f};opacity:1", HOLD),
    ]
    anim = m.add(walk)
    line = " ".join(f"{x},{y}" for x, y in pts)
    dash = f'stroke-dasharray="{total:.2f} {total + 40:.2f}" stroke-dashoffset="0"'
    # The dash lives on the group so the animated offset is inherited by both strokes.
    w(f'<g {dash}{anim}>')
    w(f'<polyline points="{line}" fill="none" stroke="{AMBER}" stroke-opacity="0.22" stroke-width="12" stroke-linejoin="round" stroke-linecap="round"/>')
    w(f'<polyline points="{line}" fill="none" stroke="{AMBER}" stroke-width="3.5" stroke-linejoin="round" stroke-linecap="round"/>')
    w("</g>")

    # Values above the path. A cell the traceback reaches swaps its white value for a gold one.
    reach = {cell: TRACE_START + k * SEG_DT for k, cell in enumerate(PATH)}
    w(f'<g font-family="{MONO}" font-size="22" text-anchor="middle">')
    for i in range(20):
        r, c = divmod(i, 4)
        x, y, v = cx(c), cy(r) + 8, D[r][c]
        if (r, c) in reach:
            w(f'<text x="{x}" y="{y}" fill="{INK}" opacity="0"{m.fade(cell_in[i], CELL_FADE, reach[(r, c)], 0.2)}>{v}</text>')
            w(f'<text x="{x}" y="{y}" fill="{GOLD}" font-weight="700"{m.fade(reach[(r, c)], 0.2)}>{v}</text>')
        else:
            w(f'<text x="{x}" y="{y}" fill="{INK}"{m.fade(cell_in[i], CELL_FADE)}>{v}</text>')
    w("</g>")

    # Answer ring.
    w(f'<circle cx="{cx(3)}" cy="{cy(4)}" r="21" fill="none" stroke="{AMBER}" stroke-width="2.5"{m.fade(DIST_START, DIST_FADE)}/>')

    # Cursor: hops cell to cell, hidden in the settled frame.
    hops = []
    for t, cell in track:
        if cell is None:
            hops.append((t, "opacity:0", HOLD))
        else:
            r, c = cell
            hops.append((t, f"opacity:1;transform:translate({STEP * c}px,{STEP * r}px)", HOLD))
    hops.append((LOOP, "opacity:0", HOLD))
    w(f'<rect x="{cx(0) - 29.5}" y="{cy(0) - 29.5}" width="59" height="59" rx="7" fill="none" stroke="{CYAN}" stroke-width="3" opacity="0"{m.add(hops)}/>')

    # Phase and step counter: one label per count, each shown while it is current.
    w(f'<g font-family="{SANS}" font-size="18">')
    fill_at = [0.0] + cell_in + [TRACE_START]
    w(f'<text x="1004" y="112" fill="{CYAN}" opacity="0"{m.add([(0, "opacity:1", HOLD), (FILL_START, "opacity:0", HOLD), (EXIT_MID, "opacity:0", EASE), (EXIT_END, "opacity:1", HOLD), (LOOP, "opacity:1", HOLD)])}>填表 · 0/{STEPS}</text>')
    for k in range(1, 21):
        w(f'<text x="1004" y="112" fill="{CYAN}" opacity="0"{m.shown([(fill_at[k], fill_at[k + 1])])}>填表 · {k}/{STEPS}</text>')
    trace_at = [TRACE_START + k * SEG_DT for k in range(5)]
    for k in range(4):
        w(f'<text x="1004" y="112" fill="{AMBER}" opacity="0"{m.shown([(trace_at[k], trace_at[k + 1])])}>回溯 · {21 + k}/{STEPS}</text>')
    last = m.add([(0, "opacity:0", HOLD), (TRACE_END, "opacity:1", HOLD), (EXIT_START, "opacity:1", EASE), (EXIT_MID, "opacity:0", HOLD), (LOOP, "opacity:0", HOLD)])
    w(f'<text x="1004" y="112" fill="{AMBER}"{last}>回溯 · {STEPS}/{STEPS}</text>')
    w("</g>")

    # Progress bar: cyan while filling, amber while tracing back, scaled from its left end.
    w('<rect x="1004" y="126" width="132" height="5" rx="2.5" fill="#1e293b"/>')
    grow = [(0, "opacity:1;transform:scaleX(0)", HOLD)]
    grow += [(t, f"opacity:1;transform:scaleX({k / STEPS:.2f})", HOLD) for k, t in enumerate(cell_in, start=1)]
    grow += [(TRACE_START, "opacity:0;transform:scaleX(0.8)", HOLD), (EXIT_END, "opacity:1;transform:scaleX(0)", HOLD), (LOOP, "opacity:1;transform:scaleX(0)", HOLD)]
    w(f'<rect x="1004" y="126" width="132" height="5" rx="2.5" fill="{CYAN}" opacity="0"{m.add(grow, "m bar")}/>')
    back = [(0, "opacity:0;transform:scaleX(0.84)", HOLD)]
    back += [(t, f"opacity:1;transform:scaleX({(21 + k) / STEPS:.2f})", HOLD) for k, t in enumerate(trace_at)]
    back += [(EXIT_START, "opacity:1;transform:scaleX(1)", EASE), (EXIT_MID, "opacity:0;transform:scaleX(1)", HOLD), (LOOP, "opacity:0;transform:scaleX(0.84)", HOLD)]
    w(f'<rect x="1004" y="126" width="132" height="5" rx="2.5" fill="{AMBER}"{m.add(back, "m bar")}/>')

    # Distance.
    w(f'<text x="1004" y="204" font-family="{SANS}" font-size="20" fill="{MUTED}">编辑距离</text>')
    w(f'<text x="1002" y="266" font-family="{MONO}" font-size="60" font-weight="700" fill="url(#big)"{m.fade(DIST_START, DIST_FADE)}>2</text>')

    # Alignment, one column per traceback step, right to left.
    xs = [1016, 1048, 1080, 1112]
    for j in range(4):
        k = 3 - j
        top, bottom, kind = ALIGN[k]
        color, x = KIND[kind], xs[k]
        tick = f'<line x1="{x}" y1="338" x2="{x}" y2="350" stroke="{color}" stroke-width="2"/>' if kind == "match" else ""
        w(f'<g font-family="{MONO}" font-size="24" font-weight="700" text-anchor="middle" fill="{color}"{m.fade(TRACE_START + (j + 1) * SEG_DT, 0.25)}>'
          f'<text x="{x}" y="330">{top}</text><text x="{x}" y="374">{bottom}</text>{tick}</g>')

    style = (
        f".m{{animation-duration:{LOOP:g}s;animation-iteration-count:infinite;animation-fill-mode:both}}"
        ".bar{transform-box:fill-box;transform-origin:0 50%}"
        "@media (prefers-reduced-motion:reduce){.m{animation:none}}"
        + "".join(m.blocks)
    )

    head = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" role="img" aria-labelledby="title desc">',
        '<title id="title">HelixPlay：把生物信息学的经典算法逐步演示给你看</title>',
        '<desc id="desc">左侧是项目名与一句话介绍；右侧是动态规划案例的动画：ABBA 与 ACA 的编辑距离表逐格填满，'
        "琥珀色路径从右下角回溯到左上角，一走一步拼出一列比对结果，最后得出编辑距离 2 与比对 ABBA / A-CA。</desc>",
        "<defs>",
        f'<linearGradient id="bg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="{BG_A}"/><stop offset="1" stop-color="{BG_B}"/></linearGradient>',
        f'<radialGradient id="glow" cx="850" cy="240" r="420" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="{GLOW}" stop-opacity="0.22"/><stop offset="1" stop-color="{GLOW}" stop-opacity="0"/></radialGradient>',
        '<linearGradient id="accent" x1="64" y1="0" x2="192" y2="0" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#5eead4"/><stop offset="0.5" stop-color="#60a5fa"/><stop offset="1" stop-color="#a78bfa"/></linearGradient>',
        f'<linearGradient id="big" x1="0" y1="216" x2="0" y2="268" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="{GOLD}"/><stop offset="1" stop-color="#f59e0b"/></linearGradient>',
        f"<style>{style}</style>",
        "</defs>",
    ]
    return "\n".join(head + body + ["</svg>"]) + "\n"


def main() -> int:
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(hero(), encoding="utf-8", newline="\n")
    print(f"{OUT.relative_to(ROOT).as_posix()}  {OUT.stat().st_size / 1024:.0f} KB")
    return 0


if __name__ == "__main__":
    sys.exit(main())
