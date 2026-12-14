#!/usr/bin/env python3
"""Generate the static gallery data from the scene sources.

Reads the META order, each scene's category, the bilingual copy files, the
alias table and the stills timeline, then writes docs/gallery/data.js. Card
previews point straight at a mid-timeline SVG frame, so the portal tracks
whichever colourway (frames/ or frames-light/) the theme asks for instead of
shipping a second set of copied JPEGs. Run from anywhere.
"""
from __future__ import annotations

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCENES = ROOT / "crates/helixplay-scenes/src/scene"
LOC = ROOT / "crates/helixplay-app/src/loc.rs"
ASSETS = ROOT / "assets/scenes"
OUT = ROOT / "docs/gallery"
FRAMES = OUT / "frames"
# Phase boundaries per screen, written by
# `cargo run -p helixplay-stills --example phases`.
PHASES = OUT / "phases.json"

# Section order is the gallery's (META's first appearance), with the host's
# translations. These words belong to the shell, not the content crate.
SECTIONS = [
    ("GeneticCode", "遗传密码子", "Genetic code"),
    ("Basics", "基础", "Basics"),
    ("Pairwise", "双序列比对", "Pairwise alignment"),
    ("Mapping", "图谱与重排", "Graphs & rearrangement"),
    ("Phylogeny", "距离、树与聚类", "Distances, trees & clustering"),
    ("Multiple", "多序列与结构", "Multiple sequences & structure"),
    ("Survey", "基因组调查", "Genome survey"),
    ("Probability", "概率模型", "Probability models"),
    ("Variation", "变异与个体", "Variation & individuals"),
    ("Population", "进化与群体", "Evolution & populations"),
]

# The viewer opens here when nothing is asked for (scene/mod.rs::ENTRY).
ENTRY = "change"
SECTION_ORDER = [key for key, _, _ in SECTIONS]

# Browser deep links are replayed as gallery keystrokes: the wasm build has no
# argv and adding a JS binding would break the project's zero-new-dependency
# rule. The sequence must mirror gallery.rs::selectable/move_by/toggle exactly.
NAV_OUT = ROOT / "web" / "nav-data.js"
KEY_CODES = {
    "g": ("KeyG", "g", 71),
    "ArrowDown": ("ArrowDown", "ArrowDown", 40),
    "ArrowUp": ("ArrowUp", "ArrowUp", 38),
    "Enter": ("Enter", "Enter", 13),
}


def meta_order() -> list[str]:
    """Read the 51 directories in META order from scene/mod.rs."""
    src = (SCENES / "mod.rs").read_text(encoding="utf-8")
    block = src.split("pub static META:", 1)[1].split("];", 1)[0]
    return re.findall(r"&(\w+)::META", block)


def category_of(scene_id: str) -> str:
    """Read the one Category::* declaration the scene file carries."""
    src = (SCENES / f"{scene_id}.rs").read_text(encoding="utf-8")
    match = re.search(r"Category::(\w+)", src)
    if not match:
        raise ValueError(f"no category for {scene_id}")
    return match.group(1)


def copy_of(scene_id: str, lang: str) -> dict:
    """Parse the key/value copy file; continuation lines extend the last value."""
    path = ASSETS / scene_id / f"copy.{lang}.txt"
    fields: dict[str, str] = {}
    last: str | None = None
    for raw in path.read_text(encoding="utf-8").splitlines():
        line = raw.rstrip()
        if not line or line.lstrip().startswith("#"):
            continue
        if raw[:1].isspace():
            if last is not None:
                fields[last] += " " + line.strip()
            continue
        if ":" not in line:
            continue
        key, value = line.split(":", 1)
        last = key.strip()
        fields[last] = value.strip()
    handout = [
        fields[k]
        for k in sorted(
            (k for k in fields if re.fullmatch(r"handout\.\d+", k)),
            key=lambda k: int(k.split(".")[1]),
        )
    ]
    return {
        "name": fields.get("name", scene_id),
        "subtitle": fields.get("subtitle", ""),
        "tagline": fields.get("tagline", ""),
        "handout": handout,
    }


def aliases_of() -> dict[str, list[str]]:
    """Read --scene spellings; the directory itself is always one spelling."""
    result: dict[str, list[str]] = {}
    for raw in (ASSETS / "aliases.txt").read_text(encoding="utf-8").splitlines():
        line = raw.strip()
        if not line or line.startswith("#") or ":" not in line:
            continue
        left, right = line.split(":", 1)
        scene_id = left.strip()
        words = [w.strip() for w in right.split("|") if w.strip()]
        result[scene_id] = [scene_id, *words]
    return result


def thumb_tick(scene_id: str, frames: int) -> int | None:
    """Representative frame to show on a card.

    Cards point at the SVG timeline itself (middle frame) rather than a copied
    JPEG, so the same asset serves the light and dark colourways and stays
    sharp at any size. Scenes with a screenshot and no animation still get a
    frame; scenes with nothing get None.
    """
    if frames <= 0:
        return None
    return frames // 2


def phase_labels() -> dict[str, tuple[str, str]]:
    """`Fill -> ("填表", "Fill")`.

    The host lists every phase twice, Chinese first and English second, so the
    two readings stay side by side in one table.
    """
    texts: dict[str, list[str]] = {}
    for name, text in re.findall(
        r'Key::Phase(\w+) => "([^"]*)"', LOC.read_text(encoding="utf-8")
    ):
        texts.setdefault(name, []).append(text)
    return {n: (t[0], t[1] if len(t) > 1 else t[0]) for n, t in texts.items()}


def marks_of(scene_id: str, starts: dict, labels: dict) -> list[dict]:
    """Phase boundaries for the scrub bar, already translated."""
    result = []
    for at, name in starts.get(scene_id, []):
        zh, en = labels.get(name, (name, name))
        result.append({"at": at, "zh": zh, "en": en})
    return result


def frame_count(scene_id: str) -> int:
    """Number of timeline frames stills wrote for a scene (`<id>-NN.svg`)."""
    return len(list(FRAMES.glob(f"{scene_id}-*.svg")))


def selectable(scenes: list[dict], expanded: str | None) -> list[tuple[str, str]]:
    """Mirror gallery.rs::selectable: headings always, scenes only if open."""
    rows: list[tuple[str, str]] = []
    for category in SECTION_ORDER:
        rows.append(("h", category))
        if category == expanded:
            rows.extend(
                ("s", s["id"]) for s in scenes if s["category"] == category
            )
    return rows


def arrows(src: int, dst: int) -> list[str]:
    """Move the highlight from one row to another without wrapping."""
    if dst > src:
        return ["ArrowDown"] * (dst - src)
    return ["ArrowUp"] * (src - dst)


def nav_for(target_id: str, scenes: list[dict]) -> list[str]:
    """Keystrokes that take the gallery from ENTRY to `target_id`."""
    by_id = {s["id"]: s for s in scenes}
    entry_category = by_id[ENTRY]["category"]
    target_category = by_id[target_id]["category"]

    sequence = ["g"]
    listed = selectable(scenes, entry_category)
    at = listed.index(("s", ENTRY))

    if target_category == entry_category:
        sequence += arrows(at, listed.index(("s", target_id)))
    else:
        heading = listed.index(("h", target_category))
        sequence += arrows(at, heading)
        sequence.append("Enter")  # open the target section
        listed = selectable(scenes, target_category)
        sequence += arrows(
            listed.index(("h", target_category)),
            listed.index(("s", target_id)),
        )
    sequence.append("Enter")  # open the scene
    return sequence


def simulate(sequence: list[str], scenes: list[dict]) -> str:
    """Self-check: replay the keys against a model of GalleryState."""
    by_id = {s["id"]: s for s in scenes}
    opened = False
    expanded: str | None = None
    selected = ("s", ENTRY)
    current = ENTRY
    for key in sequence:
        if key == "g":
            opened = not opened
            if opened:
                selected = ("s", current)
                expanded = by_id[current]["category"]
            continue
        if not opened:
            continue
        listed = selectable(scenes, expanded)
        at = listed.index(selected)
        if key in ("ArrowDown", "ArrowUp"):
            step = 1 if key == "ArrowDown" else -1
            selected = listed[(at + step) % len(listed)]
        elif key == "Enter":
            if selected[0] == "h":
                expanded = None if expanded == selected[1] else selected[1]
            else:
                current = selected[1]
                opened = False
        else:
            raise ValueError(f"unknown key {key}")
    return current


def write_nav(scenes: list[dict]) -> int:
    """Write the id/alias -> keystroke map the wasm boot shell reads."""
    nav: dict[str, list[str]] = {}
    for scene in scenes:
        sequence = nav_for(scene["id"], scenes)
        assert simulate(sequence, scenes) == scene["id"], scene["id"]
        for spelling in scene["aliases"]:
            nav[spelling.lower()] = sequence

    body = json.dumps(nav, ensure_ascii=False, separators=(",", ":"))
    NAV_OUT.write_text(
        "// Generated by tools/gen_gallery.py — do not edit by hand.\n"
        "// Deep links are replayed as gallery keystrokes in the wasm boot shell.\n"
        f"window.HELIXPLAY_NAV = {body};\n",
        encoding="utf-8",
    )
    return len(nav)


def main() -> None:
    aliases = aliases_of()
    labels = phase_labels()
    starts = json.loads(PHASES.read_text(encoding="utf-8")) if PHASES.is_file() else {}
    scenes = []
    for scene_id in meta_order():
        zh, en = copy_of(scene_id, "zh"), copy_of(scene_id, "en")
        frames = frame_count(scene_id)
        scenes.append(
            {
                "id": scene_id,
                "category": category_of(scene_id),
                "aliases": aliases.get(scene_id, [scene_id]),
                "thumbTick": thumb_tick(scene_id, frames),
                "frames": frames,
                "marks": marks_of(scene_id, starts, labels),
                "zh": zh,
                "en": en,
            }
        )

    sections = [
        {"key": key, "zh": zh, "en": en} for key, zh, en in SECTIONS
    ]
    payload = {"sections": sections, "scenes": scenes}
    (OUT / "data.js").write_text(
        "window.GALLERY = " + json.dumps(payload, ensure_ascii=False, indent=1) + ";\n",
        encoding="utf-8",
    )
    spellings = write_nav(scenes)
    print(f"wrote {len(scenes)} scenes to {OUT / 'data.js'}")
    print(f"card thumbnails from timeline: {sum(1 for s in scenes if s['thumbTick'] is not None)}")
    print(f"timeline frames indexed: {sum(s['frames'] for s in scenes)}")
    print(f"wrote {spellings} deep-link spellings to {NAV_OUT}")


if __name__ == "__main__":
    main()
