"""Re-map stills SVG frames from the dark palette to a light palette.

The DSL uses semantic colour names, but `helixplay-stills` resolves them to
hex before writing SVG. This script recovers the semantics: every hex is
either an exact palette entry, or a linear interpolation between two of
them (measured: 99.9% of occurrences land within 1.5/255 of such a segment).
It then re-interpolates with the same t against a light palette.

Usage:
    python tools/retheme_svg.py --out docs/gallery/frames-light [--scene fst]
"""

from __future__ import annotations

import argparse
import itertools
import json
import math
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "docs/gallery/frames"

# Dark palette, straight from helixlang 0.2.0 `src/palette.rs` (0-255).
DARK = {
    "bg": (4, 6, 10),
    "accent": (115, 217, 255),
    "warm": (255, 184, 97),
    "text": (242, 247, 255),
    "text_secondary": (184, 196, 219),
    "text_dim": (128, 140, 166),
    "paper": (237, 242, 247),
    "match": (107, 242, 173),
    "miss": (255, 140, 115),
    "gap": (133, 148, 179),
    "neutral": (19, 24, 33),
    "unfilled": (11, 14, 18),
    "positive": (26, 128, 148),
    "negative": (133, 51, 64),
    "cold": (23, 33, 51),
    "hot": (242, 148, 77),
    "track": (115, 217, 255),
    "border": (178, 217, 255),
    "base_u": (158, 115, 235),
    "base_c": (89, 158, 242),
    "base_a": (242, 153, 77),
    "base_g": (89, 204, 133),
    "group_nonpolar": (230, 189, 92),
    "group_polar": (97, 194, 204),
    "group_acidic": (235, 122, 107),
    "group_basic": (143, 143, 245),
    "lift": (250, 252, 255),
}

# Light palette: same semantics, inverted roles (near-white paper, deep ink),
# with hue-appropriate darkening so every role stays legible on a light ground.
LIGHT = {
    "bg": (250, 251, 253),
    "accent": (13, 116, 164),
    "warm": (176, 100, 12),
    "text": (26, 32, 44),
    "text_secondary": (72, 84, 104),
    "text_dim": (96, 108, 128),
    "paper": (255, 255, 255),
    "match": (13, 138, 78),
    "miss": (196, 60, 40),
    "gap": (128, 140, 160),
    "neutral": (232, 236, 242),
    "unfilled": (242, 244, 248),
    "positive": (17, 118, 140),
    "negative": (206, 142, 150),
    "cold": (219, 226, 238),
    "hot": (198, 102, 20),
    "track": (13, 116, 164),
    "border": (60, 100, 140),
    # Category colours fill large wedges (codon wheel) and long sequence runs,
    # so they keep mid lightness and real chroma instead of fading to pastel.
    # Their hue still marks the category, and the lightness steps stay far
    # enough apart to read as separate groups on a near-white ground.
    "base_u": (124, 82, 200),
    "base_c": (50, 120, 210),
    "base_a": (210, 130, 50),
    "base_g": (40, 156, 96),
    "group_nonpolar": (204, 160, 40),
    "group_polar": (52, 148, 162),
    "group_acidic": (206, 92, 76),
    "group_basic": (120, 116, 206),
    "lift": (255, 255, 255),
}

HEX = re.compile(r"#([0-9a-fA-F]{6})([0-9a-fA-F]{2})?(?![0-9a-fA-F])")

# Roles that act as a ground rather than a colour in its own right.
GROUND = {"bg", "unfilled", "neutral", "cold", "paper"}

# A blend of ground and colour reads clearly against a near-black ground even
# at t=0.30 (a dark tint is obviously darker than black). Against a near-white
# ground the same blend all but disappears, because the eye is far less
# sensitive to small differences in the light end. Raising t to a power < 1
# pushes those ground-tinted fills away from the page without touching either
# endpoint (t=0 and t=1 stay exact).
GROUND_TINT_GAMMA = 0.6


def hex_of(rgb: tuple[int, int, int]) -> str:
    return "#%02x%02x%02x" % rgb


def seg_dist(pt, a, b) -> tuple[float, float]:
    ap = [pt[i] - a[i] for i in range(3)]
    ab = [b[i] - a[i] for i in range(3)]
    denom = sum(x * x for x in ab)
    if denom == 0:
        return math.dist(pt, a), 0.0
    t = max(0.0, min(1.0, sum(ap[i] * ab[i] for i in range(3)) / denom))
    proj = [a[i] + t * ab[i] for i in range(3)]
    return math.dist(pt, proj), t


def blend(a: str, b: str, t: float) -> tuple[int, int, int]:
    """Re-interpolate a dark-palette mix against the light palette.

    `t` is measured from `a` towards `b`. When one end is a ground role the mix
    is a tint laid over the page, so it gets the gamma push described above;
    ground-to-ground and colour-to-colour mixes keep their original ratio.
    """
    a_is_ground, b_is_ground = a in GROUND, b in GROUND
    if a_is_ground and not b_is_ground:
        t = t**GROUND_TINT_GAMMA
    elif b_is_ground and not a_is_ground:
        t = 1 - (1 - t) ** GROUND_TINT_GAMMA
    return tuple(round(LIGHT[a][i] + t * (LIGHT[b][i] - LIGHT[a][i])) for i in range(3))


def build_map() -> tuple[dict[str, str], list[dict]]:
    names = list(DARK)
    exact = {hex_of(DARK[n]).lower(): n for n in names}
    pairs = list(itertools.combinations(names, 2))
    mapping: dict[str, str] = {}
    report: list[dict] = []
    seen: set[str] = set()

    for path in sorted(SRC.glob("*.svg")):
        for six_digit, _alpha in HEX.findall(path.read_text(encoding="utf-8")):
            h = "#" + six_digit.lower()
            if h in seen:
                continue
            seen.add(h)
            if h in exact:
                mapping[h] = hex_of(LIGHT[exact[h]])
                report.append({"hex": h, "kind": "base", "role": exact[h]})
                continue
            pt = tuple(int(h[i : i + 2], 16) for i in (1, 3, 5))
            best = min(
                (seg_dist(pt, DARK[a], DARK[b]) + (a, b) for a, b in pairs),
                key=lambda x: x[0],
            )
            dist, t, a, b = best
            new = blend(a, b, t)
            mapping[h] = hex_of(new)
            report.append(
                {
                    "hex": h,
                    "kind": "lerp",
                    "between": [a, b],
                    "t": round(t, 4),
                    "t_light": round(t**GROUND_TINT_GAMMA, 4)
                    if (a in GROUND) != (b in GROUND)
                    else round(t, 4),
                    "error": round(dist, 2),
                }
            )
    return mapping, report


def rewrite(text: str, mapping: dict[str, str]) -> str:
    """Swap the RGB part of every hex colour, preserving any alpha suffix."""

    def sub(m: re.Match[str]) -> str:
        new = mapping.get("#" + m.group(1).lower())
        if new is None:
            return m.group(0)
        return new + (m.group(2) or "")

    return HEX.sub(sub, text)


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--out", type=Path, default=ROOT / "docs/gallery/frames-light")
    ap.add_argument("--scene", action="append", help="only these scene ids (repeatable)")
    ap.add_argument("--report", type=Path, default=None)
    args = ap.parse_args()

    mapping, report = build_map()
    args.out.mkdir(parents=True, exist_ok=True)

    files = sorted(SRC.glob("*.svg"))
    if args.scene:
        keep = set(args.scene)
        files = [f for f in files if f.stem.rsplit("-", 1)[0] in keep]
    for path in files:
        (args.out / path.name).write_text(
            rewrite(path.read_text(encoding="utf-8"), mapping), encoding="utf-8"
        )

    exact_n = sum(1 for r in report if r["kind"] == "base")
    worst = max((r for r in report if r["kind"] == "lerp"), key=lambda r: r["error"])
    print(f"colours mapped : {len(mapping)} ({exact_n} base, {len(mapping) - exact_n} interpolated)")
    print(f"worst residual : {worst['error']}/255 at {worst['hex']} ({worst['between']}, t={worst['t']})")
    print(f"frames written : {len(files)} -> {args.out}")
    if args.report:
        args.report.write_text(json.dumps(report, indent=1), encoding="utf-8")


if __name__ == "__main__":
    main()
