#!/usr/bin/env python3
"""Crops the README showcase tiles out of the full-frame shots in docs/img/.

    py -3 tools/readme_shots.py

A full shot is mostly backdrop: the figure sits in the middle, the HUD in the top-right
corner and along the bottom. At README width the figure would shrink to a third of the
tile, so each tile keeps only the figure, padded to one shared aspect ratio. Run it after
`tools/shoot.ps1 -Set docs` refreshes the sources.
"""

from __future__ import annotations

import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "docs" / "img"
TARGET = ROOT / "docs" / "readme" / "shots"

# Source shot -> tile name. Keep in step with the showcase table in README.md.
TILES = {
    "codon-wheel.png": "codon.jpg",
    "tour.jpg": "tour.jpg",
    "align-done.jpg": "align.jpg",
    "dotplot.jpg": "dotplot.jpg",
    "sbh.jpg": "sbh.jpg",
    "fitch.jpg": "fitch.jpg",
    "msa.jpg": "msa.jpg",
    "spectrum.jpg": "spectrum.jpg",
    "hmm.jpg": "hmm.jpg",
    "evalue.jpg": "evalue.jpg",
    "phred.jpg": "phred.jpg",
    "fst.jpg": "fst.jpg",
    "gallery.jpg": "gallery.jpg",
    "handout.jpg": "handout.jpg",
}

# HUD zones, as fractions of the frame: the stats panel column on the right and the
# narration, transport bar and key hints along the bottom. They are blanked before
# the figure's bounding box is measured.
PANEL_LEFT = 0.79
FOOTER_TOP = 0.865
INK_FLOOR = 8
PAD = 0.05
ASPECT = 16 / 10
WIDTH = 1200


def figure_box(image: Image.Image) -> tuple[int, int, int, int]:
    """Bounding box of the figure, with the HUD zones ignored."""
    width, height = image.size
    gray = image.convert("L")
    base = max(gray.getcolors(maxcolors=1 << 16))[1]
    ink = gray.point(lambda v: 255 if v > base + INK_FLOOR else 0)
    ink.paste(0, (int(width * PANEL_LEFT), 0, width, height))
    ink.paste(0, (0, int(height * FOOTER_TOP), width, height))
    box = ink.getbbox()
    if box is None:
        raise ValueError("no figure above the backdrop")
    return box


def tile(path: Path) -> Image.Image:
    """The figure cut out of one shot, padded with backdrop to the shared aspect."""
    image = Image.open(path).convert("RGB")
    left, top, right, bottom = figure_box(image)
    w, h = right - left, bottom - top
    pad = int(max(w, h) * PAD)
    w, h = w + 2 * pad, h + 2 * pad
    if w / h < ASPECT:
        w = int(h * ASPECT)
    else:
        h = int(w / ASPECT)
    backdrop = max(image.getcolors(maxcolors=1 << 24))[1]
    canvas = Image.new("RGB", (w, h), backdrop)
    figure = image.crop((left, top, right, bottom))
    canvas.paste(figure, ((w - figure.width) // 2, (h - figure.height) // 2))
    return canvas.resize((WIDTH, int(WIDTH / ASPECT)), Image.LANCZOS)


def main() -> int:
    """Write every tile and report its size."""
    TARGET.mkdir(parents=True, exist_ok=True)
    for source, name in TILES.items():
        out = TARGET / name
        tile(SOURCE / source).save(out, quality=86, optimize=True)
        print(f"{source:18} -> {out.relative_to(ROOT).as_posix()}  {out.stat().st_size // 1024} KB")
    return 0


if __name__ == "__main__":
    sys.exit(main())
