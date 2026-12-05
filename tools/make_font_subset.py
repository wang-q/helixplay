#!/usr/bin/env python3
"""Build the embedded UI font subset from Noto Sans SC, and its metric table.

The HUD and scene labels only need the characters that appear in the Rust
sources, in the figure files and in the scene copy under `assets/scenes/`, so
the subset is derived from them: deterministic, and small enough to live in the
binary. Rerun after adding labels, figure text or a paragraph of scene copy.

The same pass writes `assets/fonts/metrics.tsv`: the font's vertical metrics, one
`default` advance for the ideographs that all share a width, and a row for each
character that differs from it. `helixsvg` reads it to measure text, so the
drawing side stops guessing how wide a string is. A character the face cannot
draw at all fails the run, because that is a box on screen later.

    python tools/make_font_subset.py
"""

from __future__ import annotations

import argparse
import string
from collections import Counter
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_SOURCE = Path(r"C:\Windows\Fonts\NotoSansSC-VF.ttf")
DEFAULT_OUTPUT = ROOT / "assets" / "fonts" / "NotoSansSC-subset.ttf"
DEFAULT_METRICS = ROOT / "assets" / "fonts" / "metrics.tsv"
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
    character whose width the table cannot promise. Scene copy is in here
    because it is no longer in the sources — a paragraph that moves to
    `assets/scenes/` would otherwise drop its rarer characters out of the
    subset while still being drawn.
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


def write_metrics(font: TTFont, path: Path, text: str) -> tuple[int, int]:
    """Writes the vertical metrics, a default advance, and the exceptions.

    Advances come from the subsetted font, and are the same numbers the source
    font has: subsetting drops glyphs, it does not rescale them. That is what
    makes one table correct for both sides -- the app loads this exact file, and
    the browser resolves `Noto Sans SC` to the face this was cut from.

    Every ideograph in a CJK face is one em wide, so listing 900 rows to say the
    same number 900 times is noise. The table records the most common advance
    once and then only the characters that differ; the default is *counted*
    from the covered characters rather than assumed, so swapping the source font
    moves it along with the exceptions.

    Vertical metrics are `hhea`, not `OS/2` typo, because that is the pair the
    text stack picks when `USE_TYPO_METRICS` is clear (it is, for Noto Sans SC).
    """
    upm = font["head"].unitsPerEm
    hhea = font["hhea"]
    cmap = font.getBestCmap() or {}
    hmtx = font["hmtx"]

    missing = []
    rows = []
    for ch in text:
        glyph = cmap.get(ord(ch))
        if glyph is None or glyph not in hmtx.metrics:
            missing.append(ch)
            continue
        rows.append((ord(ch), hmtx.metrics[glyph][0]))
    default = Counter(advance for _, advance in rows).most_common(1)
    default = default[0][0] if default else upm
    exceptions = [(code, advance) for code, advance in rows if advance != default]

    lines = [
        "# Noto Sans SC subset: vertical metrics and advance widths, in font units.",
        "# Generated by tools/make_font_subset.py -- do not edit.",
        f"upm\t{upm}",
        f"ascent\t{hhea.ascender}",
        f"descent\t{-hhea.descender}",
        f"leading\t{hhea.lineGap}",
        f"default\t{default}",
        "#",
        f"# `default` is the advance of the other {len(rows) - len(exceptions)}",
        "# covered characters -- the ideographs and full-width punctuation, which",
        "# all share one width. A character the subset has no glyph for is not",
        "# listed either, so the reader of this table treats both as `default`.",
        "#",
        "# One row per exception: code point, advance.",
    ]
    for code, advance in exceptions:
        lines.append(f"{code:04X}\t{advance}")

    # `newline="\n"`: the repository pins `eol=lf` (.gitattributes), and a
    # table with CRLF line endings makes git warn on every regeneration.
    with path.open("w", encoding="utf-8", newline="\n") as handle:
        handle.write("\n".join(lines) + "\n")
    return len(rows), len(exceptions), missing


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, default=DEFAULT_SOURCE)
    parser.add_argument("--output", type=Path, default=DEFAULT_OUTPUT)
    parser.add_argument("--metrics", type=Path, default=DEFAULT_METRICS)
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

    covered, exceptions, missing = write_metrics(font, args.metrics, text)

    size = args.output.stat().st_size
    print(f"{args.output} ({size:,} bytes, {len(set(text))} characters)")
    print(f"{args.metrics} ({covered:,} covered, {exceptions:,} rows)")

    if missing:
        # A character the sources use but the face cannot draw is a box on
        # screen, and nothing later in the pipeline notices -- the subset has no
        # glyph, so the text stack silently skips it. Fail here instead.
        print(
            f"{len(missing)} characters have no glyph in the source font: "
            f"{''.join(missing)!r}"
        )
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
