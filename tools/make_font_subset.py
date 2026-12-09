#!/usr/bin/env python3
"""Build the two embedded Noto Sans SC subsets.

The app's HUD and scene labels only need the characters that appear in the Rust
sources, in the figure files and in the scene copy under `assets/scenes/`, so its
subset is derived from them: deterministic, and small enough to live in the
binary. Rerun after adding labels, figure text or a paragraph of scene copy.

`helixsvg` also ships a default face of its own, cut down to printable ASCII.
It is what a figure with no font of its own is measured in (the golden tests and
the command-line tool); a character that face does not cover falls back to the
ideograph rule of one em, which is correct for the CJK face the app draws with.

    python tools/make_font_subset.py             # both subsets
    python tools/make_font_subset.py --only ascii
"""

from __future__ import annotations

import argparse
import string
from pathlib import Path

from fontTools import subset

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_SOURCE = Path(r"C:\Windows\Fonts\NotoSansSC-VF.ttf")
DEFAULT_OUTPUT = ROOT / "assets" / "fonts" / "NotoSansSC-subset.ttf"
CRATE_FONT = ROOT / "crates" / "helixsvg" / "assets" / "fonts" / "NotoSansSC-ascii.ttf"
TEXT_DIRS = [
    ROOT / "crates" / "helixplay-app" / "src",
    ROOT / "crates" / "helixplay-core" / "src",
]
FIG_DIRS = [
    ROOT / "crates" / "helixsvg" / "figures",
]
# Scene resources moved out of the Rust files: `assets/scenes/<scene>/copy.*.txt`
# for the words, `assets/scenes/<scene>/figure.hxs` for a drawing's labels. Same
# reason as the figures above: a character the subset lacks is skipped silently
# on screen, so every file that prints something has to be read here too.
COPY_DIRS = [
    ROOT / "assets" / "scenes",
]

# The built-in face has to cover exactly what a font-less figure can print:
# printable ASCII. Everything else is an ideograph or full-width punctuation in
# the face the app draws with, and the fallback bounds it at one em.
ASCII = "".join(chr(code) for code in range(0x20, 0x7F))


def printable_lines(path: Path, prefix: str) -> str:
    """The file with its comment lines dropped.

    A comment never reaches a screen, so its characters should not reach the
    subset either: a paragraph of Chinese explaining a layout file was adding a
    hundred glyphs nobody draws. The prefix is `#` for the scene copy and `//`
    for the figure DSL.
    """
    lines = path.read_text(encoding="utf-8").splitlines()
    return "\n".join(line for line in lines if not line.lstrip().startswith(prefix))


def collect_text() -> str:
    """Every printable character used by the sources, the figures and the copy.

    Figure text is in here because `hxs` turns it into SVG for a browser that
    only has the system font: a character the subset does not cover is a
    character whose width cannot be promised. Scene copy is in here because it
    is no longer in the sources — a paragraph that moves to `assets/scenes/`
    would otherwise drop its rarer characters out of the subset while still
    being drawn.
    """
    chars = set(string.printable)
    for directory in TEXT_DIRS:
        for path in sorted(directory.rglob("*.rs")):
            chars.update(path.read_text(encoding="utf-8"))
    for directory in FIG_DIRS:
        for path in sorted(directory.rglob("*.hxs")):
            chars.update(printable_lines(path, "//"))
    for directory in COPY_DIRS:
        for pattern, prefix in (("*.txt", "#"), ("*.hxs", "//")):
            for path in sorted(directory.rglob(pattern)):
                chars.update(printable_lines(path, prefix))
    return "".join(sorted(ch for ch in chars if ch >= " " and ch != "\x7f"))


def make_subset(source: Path, text: str, output: Path, options: subset.Options) -> list[str]:
    """Cuts `source` down to `text` and writes it to `output`.

    Returns the characters the source face cannot draw. Those are boxes on
    screen later and nothing downstream notices: the subset has no glyph, so
    the text stack silently skips it. The caller fails the run instead.
    """
    font = subset.load_font(str(source), options)
    subsetter = subset.Subsetter(options=options)
    subsetter.populate(text=text)
    subsetter.subset(font)
    output.parent.mkdir(parents=True, exist_ok=True)
    subset.save_font(font, str(output), options)

    cmap = font.getBestCmap() or {}
    hmtx = font["hmtx"]
    return [
        ch
        for ch in dict.fromkeys(text)
        if cmap.get(ord(ch)) is None or cmap[ord(ch)] not in hmtx.metrics
    ]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, default=DEFAULT_SOURCE)
    parser.add_argument("--output", type=Path, default=DEFAULT_OUTPUT)
    parser.add_argument(
        "--only",
        choices=("all", "app", "ascii"),
        default="all",
        help="which subset to rebuild (default: both)",
    )
    args = parser.parse_args()

    if not args.source.exists():
        print(f"missing source font: {args.source}")
        return 1

    options = subset.Options()
    options.layout_features = ["*"]
    options.name_IDs = ["*"]
    options.name_languages = ["*"]
    options.notdef_outline = True
    options.recalc_bounds = True
    options.drop_tables += ["DSIG"]

    missing: list[str] = []
    if args.only in ("all", "app"):
        text = collect_text()
        missing += make_subset(args.source, text, args.output, options)
        size = args.output.stat().st_size
        print(f"{args.output} ({size:,} bytes, {len(set(text))} characters)")
    if args.only in ("all", "ascii"):
        missing += make_subset(args.source, ASCII, CRATE_FONT, options)
        size = CRATE_FONT.stat().st_size
        print(f"{CRATE_FONT} ({size:,} bytes, {len(ASCII)} characters)")

    if missing:
        print(
            f"{len(set(missing))} characters have no glyph in the source font: "
            f"{''.join(dict.fromkeys(missing))!r}"
        )
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
