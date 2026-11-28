#!/usr/bin/env python3
"""Build the embedded UI font subset from Noto Sans SC.

The HUD and scene labels only need the characters that appear in the Rust
sources, so the subset is derived from them: deterministic, and small enough to
live in the binary. Rerun after adding labels.

    python tools/make_font_subset.py
"""

from __future__ import annotations

import argparse
import string
from pathlib import Path

from fontTools import subset

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_SOURCE = Path(r"C:\Windows\Fonts\NotoSansSC-VF.ttf")
DEFAULT_OUTPUT = ROOT / "assets" / "fonts" / "NotoSansSC-subset.ttf"
TEXT_DIRS = [
    ROOT / "crates" / "helixplay-app" / "src",
    ROOT / "crates" / "helixplay-core" / "src",
]


def collect_text() -> str:
    """Every printable character used by the Rust sources."""
    chars = set(string.printable)
    for directory in TEXT_DIRS:
        for path in sorted(directory.rglob("*.rs")):
            chars.update(path.read_text(encoding="utf-8"))
    return "".join(sorted(ch for ch in chars if ch >= " " and ch != "\x7f"))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, default=DEFAULT_SOURCE)
    parser.add_argument("--output", type=Path, default=DEFAULT_OUTPUT)
    args = parser.parse_args()

    if not args.source.exists():
        print(f"missing source font: {args.source}")
        return 1

    text = collect_text()
    args.output.parent.mkdir(parents=True, exist_ok=True)

    options = subset.Options()
    options.layout_features = ["*"]
    options.name_IDs = ["*"]
    options.name_languages = ["*"]
    options.notdef_outline = True
    options.recalc_bounds = True
    options.drop_tables += ["DSIG"]

    font = subset.load_font(str(args.source), options)
    subsetter = subset.Subsetter(options=options)
    subsetter.populate(text=text)
    subsetter.subset(font)
    subset.save_font(font, str(args.output), options)

    size = args.output.stat().st_size
    print(f"{args.output} ({size:,} bytes, {len(set(text))} characters)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
