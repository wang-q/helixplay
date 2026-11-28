#!/usr/bin/env python3
"""Pixel statistics for screenshot acceptance.

Reading a whole screenshot costs context and answers one question at a time. These numbers
answer the layout questions instead, so an image is only opened when a number looks wrong.
Borrowed from starwhirl's `tools/shot_stats.py`, cut down to what a 2D UI needs.

Subcommands:

    ink    content bounding box, coverage and the four margins
    bands  ink share per horizontal band, to catch a block floating near the top
    sides  ink share per vertical band, to catch a lopsided composition
    diff   share of differing pixels between two shots, and where they differ

"Ink" is any pixel whose luminance rises above the frame's own background (the modal colour),
so dim gridlines count as content and the flat backdrop does not.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from PIL import Image

# Content below this luminance above the backdrop is considered part of the drawing.
INK_FLOOR = 8


def load(path: Path | str) -> Image.Image:
    """Open an image as RGB."""
    return Image.open(path).convert("RGB")


def luminance(image: Image.Image) -> list[int]:
    """Rec. 709 luminance of every pixel, row-major."""
    raw = image.tobytes()
    return [
        int(0.2126 * raw[i] + 0.7152 * raw[i + 1] + 0.0722 * raw[i + 2])
        for i in range(0, len(raw), 3)
    ]


def backdrop(image: Image.Image) -> int:
    """Luminance of the most common colour, taken as the frame's background."""
    colours = image.getcolors(maxcolors=1 << 24)
    if colours is None:
        return 0
    r, g, b = max(colours, key=lambda item: item[0])[1]
    return int(0.2126 * r + 0.7152 * g + 0.0722 * b)


def mask(image: Image.Image, floor: int = INK_FLOOR) -> tuple[list[bool], int]:
    """Per-pixel ink flags plus the backdrop luminance they were measured against."""
    base = backdrop(image)
    cut = base + floor
    return [value > cut for value in luminance(image)], base


def fmt(x: float) -> str:
    """Trim a float to one decimal, dropping a trailing `.0`."""
    text = f"{x:.1f}"
    return text[:-2] if text.endswith(".0") else text


def cmd_ink(path: Path, floor: int) -> None:
    """Content bounding box, coverage and margins."""
    image = load(path)
    width, height = image.size
    flags, base = mask(image, floor)
    xs = [i % width for i, on in enumerate(flags) if on]
    ys = [i // width for i, on in enumerate(flags) if on]
    if not xs:
        print(f"{path}: no content above backdrop {base}")
        return
    left, right = min(xs), max(xs)
    top, bottom = min(ys), max(ys)
    share = 100.0 * len(xs) / (width * height)
    print(f"{path}  {width}x{height}  backdrop {base}")
    print(f"  bbox      x {left}..{right}   y {top}..{bottom}")
    print(
        f"  margins   left {fmt(100 * left / width)}%  right "
        f"{fmt(100 * (width - 1 - right) / width)}%  top {fmt(100 * top / height)}%  "
        f"bottom {fmt(100 * (height - 1 - bottom) / height)}%"
    )
    print(f"  coverage  {fmt(share)}% of the frame")


def cmd_bands(path: Path, floor: int, count: int) -> None:
    """Ink share per horizontal band, top to bottom."""
    image = load(path)
    width, height = image.size
    flags, _ = mask(image, floor)
    print(f"{path}  {count} horizontal bands (top first), ink share per band")
    for band in range(count):
        start = height * band // count
        end = height * (band + 1) // count
        rows = range(start, end)
        hits = sum(1 for y in rows for x in range(width) if flags[y * width + x])
        share = 100.0 * hits / (width * (end - start))
        bar = "#" * int(share / 2)
        print(f"  {100 * start // height:3d}%..{100 * end // height:3d}%  {fmt(share):>5}%  {bar}")


def cmd_sides(path: Path, floor: int, count: int) -> None:
    """Ink share per vertical band, left to right."""
    image = load(path)
    width, height = image.size
    flags, _ = mask(image, floor)
    print(f"{path}  {count} vertical bands (left first), ink share per band")
    for band in range(count):
        start = width * band // count
        end = width * (band + 1) // count
        hits = sum(1 for y in range(height) for x in range(start, end) if flags[y * width + x])
        share = 100.0 * hits / (height * (end - start))
        bar = "#" * int(share / 2)
        print(f"  {100 * start // width:3d}%..{100 * end // width:3d}%  {fmt(share):>5}%  {bar}")


def cmd_diff(first: Path, second: Path, delta: int) -> None:
    """Share of differing pixels between two shots, and the box they differ in."""
    a = load(first)
    b = load(second)
    if a.size != b.size:
        print(f"size mismatch: {a.size} vs {b.size}")
        return
    width, height = a.size
    pa, pb = a.tobytes(), b.tobytes()
    xs, ys, changed = [], [], 0
    for i in range(0, len(pa), 3):
        if pa[i : i + 3] != pb[i : i + 3]:
            changed += 1
            if max(abs(pa[i + k] - pb[i + k]) for k in range(3)) > delta:
                pixel = i // 3
                xs.append(pixel % width)
                ys.append(pixel // width)
    share = 100.0 * changed / (width * height)
    print(f"{first}  vs  {second}  {width}x{height}")
    print(f"  changed   {fmt(share)}% of the frame")
    if xs:
        print(f"  bbox      x {min(xs)}..{max(xs)}   y {min(ys)}..{max(ys)}")


def main(argv: list[str]) -> int:
    """Dispatch one subcommand."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    subs = parser.add_subparsers(dest="command", required=True)

    ink = subs.add_parser("ink", help="content bounding box, coverage and margins")
    ink.add_argument("path", type=Path)

    for name, text in (("bands", "ink share per horizontal band"), ("sides", "per vertical band")):
        sub = subs.add_parser(name, help=text)
        sub.add_argument("path", type=Path)
        sub.add_argument("--count", type=int, default=8)

    diff = subs.add_parser("diff", help="differing pixels between two shots")
    diff.add_argument("first", type=Path)
    diff.add_argument("second", type=Path)
    diff.add_argument(
        "--delta", type=int, default=INK_FLOOR, help="per-channel change that counts as a difference"
    )

    for name in ("ink", "bands", "sides"):
        subs.choices[name].add_argument(
            "--floor", type=int, default=INK_FLOOR, help="ink threshold above the backdrop"
        )

    args = parser.parse_args(argv)
    if args.command == "ink":
        cmd_ink(args.path, args.floor)
    elif args.command == "bands":
        cmd_bands(args.path, args.floor, args.count)
    elif args.command == "sides":
        cmd_sides(args.path, args.floor, args.count)
    else:
        cmd_diff(args.first, args.second, args.delta)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
