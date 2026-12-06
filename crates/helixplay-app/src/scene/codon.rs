//! The genetic code wheel: what a triplet codes for.
//!
//! No recurrence here — the wheel is a lookup table drawn as four rings, and
//! nothing about it moves. The three bases and the amino acid they name are lit
//! on the first frame; the reading order (inner ring, middle, outer, then the
//! band) is said in the line under the wheel rather than performed, because a
//! lookup revealed in four steps is still one lookup. This file owns the wheel
//! geometry, the amino-acid card, the commentary and the labels; the wheel and
//! the key are `assets/scenes/codon/figure.hxs`, eighty-four blocks handed over
//! as six runs of numbers. What stays is the arithmetic and the labels.

use std::f32::consts::TAU;

use bevy::mesh::Mesh2d;
use bevy::prelude::*;
use helixplay_core::codon::{Base, Codon, Group, codon_count, spans};
use helixsvg::{Figure, Var, Vars};

use crate::cli::Options;
use crate::copy;
use crate::figure::Style;
use crate::ink;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{BuildCtx, Demo, Driver, Knob, Meta, Phase, Scene, ViewMarker};
use crate::scene_figure;
use crate::theme;

/// A wheel and the key beside it, sized against the frame's canvas.
/// One picture, with the key to its colour code read in the band the wheel
/// leaves on its left. The wheel is the whole answer; the key annotates it.
const PAGE: Template = Template::Figure;

/// This scene's copy lives in `assets/scenes/codon/`.
///
/// Every word the screen prints is a key in those two files: the title, the
/// card's rows, the names of the three rings, the five colour-key families and
/// the two notes the spoken line can end on. A row is a sentence with a hole,
/// so the number is filled by whoever has it — the file never learns which
/// codon is on screen.
const DIR: &str = "codon";

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Codon,
    name: Phrase::asset(DIR, "name"),
    subtitle: Phrase::asset(DIR, "subtitle"),
    tagline: Phrase::asset(DIR, "tagline"),
    template: PAGE,
    category: crate::scene::Category::GeneticCode,
    aliases: &["codon", "genetic-code", "code"],
    // Empty: the paragraphs are `handout.1`.. in the copy file, and
    // `Scene::handout` reads them from there.
    handout: &[],
};

/// Bar knob: which structure drawing the card carries.
const FIGURE: Phrase = Phrase::asset(DIR, "figure");
/// The skeletal formula.
const SKELETAL: Phrase = Phrase::asset(DIR, "skeletal");
/// The space-filling model.
const MODEL: Phrase = Phrase::asset(DIR, "model");

/// Codon-wheel state: the triplet being read and the wheel geometry.
pub struct State {
    codon: Codon,
    wheel: Wheel,
    /// The page the wheel was measured against. Kept because the figure reads
    /// the page's own slots (the key hugs the picture's left edge) and `sync`
    /// has no window to ask.
    frame: Frame,
    /// Which structure drawing the card carries. `--figure` sets the first one
    /// and the bar's button flips it; the HUD reads the value here rather than
    /// keeping a copy of its own.
    style: Style,
    revision: u64,
}

impl State {
    /// Starts on AUG, or on the triplet given with `--example`.
    pub fn new(options: &Options) -> Self {
        let style = match options.figure.as_deref() {
            Some("3d") => Style::Model,
            Some("2d") | None => Style::Skeletal,
            Some(other) => {
                warn!("unknown figure '{other}'; drawing the skeletal formula");
                Style::Skeletal
            }
        };
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let wheel = Wheel::compute(&frame);
        Self {
            codon: Codon::parse("AUG").expect("AUG is a codon"),
            wheel,
            frame,
            style,
            revision: 0,
        }
    }

    /// Points the wheel at another triplet.
    fn set_codon(&mut self, codon: Codon) {
        if self.codon == codon {
            return;
        }
        self.codon = codon;
        self.revision += 1;
    }

    /// The triplet the wheel is reading.
    pub fn codon(&self) -> Codon {
        self.codon
    }

    /// Which structure drawing the card carries.
    pub fn style(&self) -> Style {
        self.style
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Codon
    }

    fn timeline_len(&self) -> usize {
        1
    }

    fn phase(&self, _tick: usize) -> Phase {
        Phase::Read
    }

    /// The card's twelve rows, read out of the copy file.
    ///
    /// The panel is a shape, not a list the data picks: a stop codon fills nine
    /// of the twelve with a dash and the row count does not move. Which rows
    /// there are and in what order is `stat.rows`; what each of them says is
    /// `stat.<row>`, with the value arriving in the bag.
    fn stats(&self, _tick: usize, lang: Lang) -> Vec<String> {
        let vars = bag(self.codon, lang);
        copy::items(DIR, "stat.rows")
            .into_iter()
            .map(|row| copy::say(DIR, row, lang, &vars))
            .collect()
    }

    /// The whole reading in one line: which base sits on which ring, and the
    /// amino acid they name. The order still matters — the inner ring is read
    /// first — so the line says it instead of lighting one ring at a time.
    fn narration(&self, _tick: usize, lang: Lang) -> String {
        let acid = self.codon.amino();
        let mut vars = bag(self.codon, lang);
        // A sentence inside a sentence: `rings` is filled first and handed in
        // as a hole, the same way `evalue` hands its verdict in.
        let rings = copy::say(DIR, "rings", lang, &vars);
        scene_figure::text(&mut vars, "rings", &rings);
        // Three sentences share one shape; which of them is said is the data's
        // call, and the sentence itself carries no condition.
        let case = match (acid.is_stop(), acid.is_start()) {
            (true, _) => "stop",
            (false, true) => "start",
            (false, false) => "plain",
        };
        copy::say_case(DIR, "nar", case, lang, &vars)
    }

    fn example_name(&self, lang: Lang) -> String {
        copy::say(DIR, "example", lang, &bag(self.codon, lang))
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    /// `E` walks the code wheel one triplet at a time, so the counter counts
    /// triplets — 64 of them, in the wheel's own order.
    fn example_count(&self) -> usize {
        Codon::ALL.len()
    }

    fn example_index(&self) -> usize {
        self.codon.index()
    }

    fn next_example(&mut self) {
        let next = self.codon.stepped(1);
        self.set_codon(next);
    }

    fn knobs(&self, lang: Lang) -> Vec<Knob> {
        let value = match self.style {
            Style::Skeletal => SKELETAL.get(lang),
            Style::Model => MODEL.get(lang),
        };
        vec![Knob::new(FIGURE, value)]
    }

    fn turn(&mut self, index: usize) {
        if index == 0 {
            self.style = self.style.other();
        }
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(codon) = Codon::parse(id) else {
            return false;
        };
        self.set_codon(codon);
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        let frame = Frame::of(ctx.window, PAGE);
        self.wheel = Wheel::compute(&frame);
        self.frame = frame;
        // The wheel, its labels and the key are one figure, compiled against
        // the centre and radius this screen just measured. The labels are in it
        // because the letters are the core's data and the rest — where a label
        // sits, how big it is, how far it turns — is the page's arithmetic; a
        // lit wedge darkens its own letter because the ink is handed in with
        // the tint, and both change together when the codon does.
        let figure = scene_figure::draw(
            ctx,
            "codon",
            &vars(self, ctx.lang),
            ViewMarker::Codon,
            &DEPTHS,
        );
        // The four bands are the page's, and so is every click on them: read
        // the edges back rather than measure the wheel twice.
        self.wheel.read(&figure);
        // The paint system caches on this revision, and a rebuild replaces the
        // entities it would otherwise skip.
        self.revision += 1;
    }

    fn click(&mut self, point: Vec2) -> bool {
        let Some(codon) = pick(&self.wheel, self.codon, point) else {
            return false;
        };
        self.set_codon(codon);
        true
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Every word and number this screen's sentences fill in, for one codon.
///
/// One bag serves the card and the spoken line, so a number is spelled once.
/// A stop codon has no residue, so the seven measurements arrive as the copy
/// file's dash rather than as a shorter list: the panel keeps its twelve rows
/// and only the values change.
fn bag(codon: Codon, lang: Lang) -> Vars {
    let acid = codon.amino();
    let mut vars = Vars::new();
    scene_figure::text(&mut vars, "codon", &codon.rna());
    scene_figure::text(&mut vars, "triplet", acid.triplet());
    scene_figure::text(
        &mut vars,
        "name",
        match lang {
            Lang::Zh => acid.name_zh(),
            Lang::En => acid.name_en(),
        },
    );
    for (name, base) in [
        ("first", codon.first),
        ("second", codon.second),
        ("third", codon.third),
    ] {
        scene_figure::text(&mut vars, name, &base.letter().to_string());
    }
    // The class's name is the copy file's, looked up by the class's own key:
    // the card and the colour key read the same line, and neither keeps a copy
    // of the five words.
    scene_figure::text(
        &mut vars,
        "family",
        copy::case(DIR, "family", acid.group().key(), lang),
    );
    scene_figure::num(&mut vars, "count", codon_count(acid) as f64);

    let dash = copy::lookup(DIR, "blank", lang).expect("the copy files carry a dash");
    // 五样测量值交数，印法（两位、去尾零、整数不带点）是句子洞的 `:plain`
    // 说的（LESSONS §181）。没有卡片时八格都是那个破折号——"这个氨基酸
    // 没有侧链数据"是一句话，不是一个零。
    match acid.details() {
        Some(card) => {
            scene_figure::text(
                &mut vars,
                "side",
                copy::case(DIR, "side", card.side_chain.key(), lang),
            );
            scene_figure::text(&mut vars, "formula", card.formula);
            scene_figure::num(&mut vars, "weight", f64::from(card.weight));
            scene_figure::num(&mut vars, "pi", f64::from(card.isoelectric));
            scene_figure::num(&mut vars, "polarity", f64::from(card.polarity));
            scene_figure::num(&mut vars, "volume", f64::from(card.volume));
            scene_figure::num(&mut vars, "composition", f64::from(card.composition));
            scene_figure::text(
                &mut vars,
                "essential",
                copy::lookup(DIR, if card.essential { "yes" } else { "no" }, lang)
                    .expect("the copy files say yes and no"),
            );
        }
        None => {
            for name in [
                "side",
                "formula",
                "weight",
                "pi",
                "polarity",
                "volume",
                "composition",
                "essential",
            ] {
                scene_figure::text(&mut vars, name, dash);
            }
        }
    }
    vars
}

// ---------------------------------------------------------------------------
// Wheel geometry
// ---------------------------------------------------------------------------

/// How many slots each ring is cut into.
pub const FIRST_SLOTS: usize = 4;
/// Second-base ring: one slot per (first, second) pair.
pub const SECOND_SLOTS: usize = 16;
/// Third-base ring: one slot per codon.
pub const THIRD_SLOTS: usize = 64;

// The four bands' edges are not here: `figure.hxs` computes them from the
// radius, and [`Wheel::read`] takes them back out of the compiled page. A click
// has to land on the ring the reader sees, so the picture is the only copy.

// The colour key lists `Group::ALL` in its own order, and each row's name is
// the same `family.<key>` line the card reads. There is no legend table here:
// the classes are the core's list, the words are the copy file's.

/// How far a swatch is mixed towards the background.
///
/// Lighter than [`UNLIT`]: acidic and stop differ only in lightness, so shading
/// a swatch as far down as an unread wedge would make the two reds one red. The
/// key has to stay readable as a key; the wheel keeps its darker fill. The key's
/// corner, its row spacing and its width are `assets/scenes/codon/figure.hxs`.
const KEY_SHADE: f32 = 0.35;

/// Geometry of the wheel for the current window.
#[derive(Clone, Copy, Debug)]
pub struct Wheel {
    /// Centre of the rings.
    pub center: Vec2,
    /// Radius of the outermost ring edge.
    pub radius: f32,
    /// Inner and outer radius of each band in world units, by ring index.
    ///
    /// Not a number this file computes: [`Wheel::read`] copies them out of the
    /// compiled page, so the hit test and the wedges cannot disagree. All zero
    /// until then, which is "no band at all" — nothing is hit.
    edges: [(f32, f32); RINGS],
}

impl Default for Wheel {
    fn default() -> Self {
        Self::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE))
    }
}

impl Wheel {
    /// Fits the largest wheel that clears the title block and the transport
    /// bar — that is, the largest circle the frame's picture slot holds.
    pub fn compute(frame: &Frame) -> Self {
        let slot = frame.main;
        let radius = (slot.width() * 0.5)
            .min(slot.height() * 0.5)
            .clamp(110.0, 400.0);
        Self {
            center: slot.center(),
            radius,
            edges: [(0.0, 0.0); RINGS],
        }
    }

    /// Takes the four bands' edges back out of the page that was just drawn.
    ///
    /// The file owns them — `let r0_in = $( 0.100 * $radius );` and its three
    /// neighbours — because they are the drawing's shape, and the signs are all
    /// that separates "clicked the second ring" from "clicked the band". This
    /// is the only copy of those numbers, not a check on another one.
    ///
    /// A name the file does not define is a build bug, both files shipping
    /// inside the binary, so it panics with the path the way a figure that
    /// fails to compile does.
    fn read(&mut self, figure: &Figure) {
        for ring in 0..RINGS {
            self.edges[ring] =
                (edge_of(figure, ring, "in"), edge_of(figure, ring, "out"));
        }
    }

    /// Inner and outer radius of ring `ring`, in world units.
    ///
    /// The hit test scans `edges` itself; this is for the tests that have to
    /// know where a click lands and where a block sits.
    #[cfg(test)]
    pub fn ring(&self, ring: usize) -> (f32, f32) {
        self.edges[ring]
    }

    /// Number of slots on ring `ring` (0 = first base ... 3 = amino acids).
    pub fn slots(ring: usize) -> usize {
        match ring {
            0 => FIRST_SLOTS,
            1 => SECOND_SLOTS,
            _ => THIRD_SLOTS,
        }
    }

    /// Ring and slot under a world point, if any.
    pub fn hit(&self, point: Vec2) -> Option<Hit> {
        let offset = point - self.center;
        let distance = offset.length();
        // Every point of a band answers with the slot it is nearest, gaps
        // included: a reader aiming at a codon should not have to find the
        // middle of the block. A wheel nobody has read yet has no bands.
        let ring = self.edges.iter().position(|(inner, outer)| {
            *outer > 0.0 && distance >= *inner && distance <= *outer
        })?;
        let bearing = offset.x.atan2(offset.y).rem_euclid(TAU);
        let slots = Self::slots(ring);
        let slot = ((bearing / TAU * slots as f32) as usize).min(slots - 1);
        Some(Hit { ring, slot })
    }
}

/// One ring edge the page computed, as world units.
fn edge_of(figure: &Figure, ring: usize, side: &str) -> f32 {
    let name = format!("r{ring}_{side}");
    match figure.number(&name) {
        Some(n) => n as f32,
        None => panic!("{} 里没有 `{name}` 这个数", scene_figure::path(DIR)),
    }
}

/// Which ring and slot a point landed on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    /// Ring index, `0` = first base.
    pub ring: usize,
    /// Slot on that ring.
    pub slot: usize,
}

#[cfg(test)]
/// One state at a frame, with the wheel measured for it — the picture the
/// reader gets, without a window.
fn state_at(size: Vec2) -> State {
    let frame = Frame::of(size, PAGE);
    let mut state = State::new(&Options::default());
    state.wheel = Wheel::compute(&frame);
    state.frame = frame;
    let figure = crate::scene_figure::compile(DIR, &vars(&state, Lang::Zh));
    state.wheel.read(&figure);
    state
}

#[cfg(test)]
/// The labels the file draws, as `(letter, middle, size, turn)`, in source
/// order.
///
/// The words are in the picture now, so a test that used to ask the wheel where
/// a label sits asks the compiled figure instead — the same move §177 made for
/// the colour key. `anchor=c valign=middle` writes the box's middle on the
/// point, so the baseline the IR keeps is half a line below it.
fn labels(state: &State, lang: Lang) -> Vec<(String, Vec2, f32, f32)> {
    let figure = crate::scene_figure::compile(DIR, &vars(state, lang));
    figure
        .items
        .iter()
        .filter_map(|item| match item {
            helixsvg::Item::Text {
                pos,
                text,
                size,
                rotate,
                face: helixsvg::Face::Mono,
                ..
            } => Some((
                text.clone(),
                Vec2::new(pos.x, pos.y + helixsvg::Face::Mono.half() * size),
                *size,
                *rotate,
            )),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
/// The blocks of one ring in the order the file paints them, as `(from, to)`.
///
/// The radii are what says which ring a block belongs to: each ring is a
/// separate statement in the file, so a block's own two radii are the only
/// thing that ties it back to the ring it came from.
fn ring_wedges(state: &State, ring: usize) -> Vec<(f32, f32)> {
    let (inner, outer) = state.wheel.ring(ring);
    let figure = crate::scene_figure::compile(DIR, &vars(state, Lang::Zh));
    figure
        .items
        .iter()
        .filter_map(|item| match item {
            helixsvg::Item::Wedge {
                inner: i,
                outer: o,
                from,
                to,
                ..
            } if (i - inner).abs() < 0.01 && (o - outer).abs() < 0.01 => {
                Some((*from, *to))
            }
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod wheel_tests {
    use super::*;

    /// A wheel at the default window, its bands read from the page — the same
    /// two steps `build` takes.
    fn wheel() -> Wheel {
        state_at(Vec2::new(1600.0, 900.0)).wheel
    }

    /// The key's five rows are the core's five classes, and each row's word is
    /// the copy file's: `family.<key>` in both files, one line per class.
    #[test]
    fn the_key_names_every_side_chain_class_once() {
        for group in Group::ALL {
            for lang in [Lang::Zh, Lang::En] {
                let listed = copy::case(DIR, "family", group.key(), lang);
                assert!(!listed.trim().is_empty(), "{group:?} in {lang:?}");
            }
        }
        // And no class is left out of the key: one swatch a row.
        let names = 5;
        assert_eq!(Group::ALL.len(), names, "one row per class, no extras");
    }

    #[test]
    fn every_swatch_carries_a_distinct_ascii_mark() {
        let marks: Vec<String> = Group::ALL
            .iter()
            .map(|group| {
                copy::lookup(DIR, &format!("mark.{}", group.key()), Lang::En)
                    .unwrap_or_else(|| panic!("{group:?} has no mark"))
                    .to_owned()
            })
            .collect();
        for (index, mark) in marks.iter().enumerate() {
            assert_eq!(mark.chars().count(), 1, "`{mark}` is not one letter");
            let letter = mark.chars().next().expect("one letter");
            assert!(letter.is_ascii_alphabetic(), "{mark} is not ASCII");
            assert!(!marks[index + 1..].contains(mark), "`{mark}` is used twice");
        }
        // The mono face has no other glyphs, and the mark is the only channel
        // left once the two reds collapse under deuteranopia.
        assert_eq!(marks.len(), Group::ALL.len());
    }

    /// The key sits left of the wheel, inside the picture, and its rows stay
    /// within the wheel's height at both sizes.
    ///
    /// The corner is the file's arithmetic (`figure.hxs` derives it from the
    /// centre, the radius and the page's left edge), so this reads the compiled
    /// figure: the heading's baseline and the swatch column's left edge. The two
    /// numbers are the ones the scene used to hand in, at both sizes — a move
    /// that does not move anything.
    #[test]
    fn the_key_sits_left_of_the_wheel_inside_the_picture() {
        for (size, left, top) in [
            (Vec2::new(1600.0, 900.0), -462.0, 73.0),
            (Vec2::new(1000.0, 620.0), -322.0, 73.0),
        ] {
            let state = state_at(size);
            let frame = Frame::of(size, PAGE);
            let wheel = state.wheel;
            let figure = crate::scene_figure::compile(DIR, &vars(&state, Lang::Zh));
            let heading = figure
                .items
                .iter()
                .find_map(|item| match item {
                    helixsvg::Item::Text { pos, text, .. }
                        if text
                            == copy::lookup(DIR, "family", Lang::Zh)
                                .expect("a title") =>
                    {
                        Some(*pos)
                    }
                    _ => None,
                })
                .expect("the key is titled");
            assert!((heading.x - left).abs() < 1e-3, "{size:?}: {heading:?}");
            assert!(
                heading.y < top && heading.y > top - 20.0,
                "{size:?}: the heading sits just above the block"
            );
            assert!(heading.x >= frame.main.min.x, "{size:?}: off the left edge");

            // Five swatches in one column, clear of the wheel and inside its
            // height: the block is centred on the wheel's waist.
            let swatches: Vec<(f32, f32)> = figure
                .items
                .iter()
                .filter_map(|item| match item {
                    helixsvg::Item::Rect {
                        min, max, style, ..
                    } => {
                        assert!(style.fill.is_some(), "a swatch is filled");
                        Some((min.x, max.x))
                    }
                    _ => None,
                })
                .collect();
            assert_eq!(
                swatches.len(),
                Group::ALL.len(),
                "{size:?}: one swatch a row"
            );
            for (min, max) in &swatches {
                assert!(
                    (min - left).abs() < 1e-3,
                    "{size:?}: {min} not on the column"
                );
                assert!(
                    *max <= wheel.center.x - wheel.radius,
                    "{size:?}: reaches into the wheel"
                );
            }
            let rows: Vec<f32> = figure
                .items
                .iter()
                .filter_map(|item| match item {
                    helixsvg::Item::Rect { min, .. } => Some(min.y),
                    _ => None,
                })
                .collect();
            let last = rows.iter().copied().fold(f32::INFINITY, f32::min);
            assert!(top < wheel.center.y + wheel.radius, "{size:?}: heading");
            assert!(last > wheel.center.y - wheel.radius, "{size:?}: last row");
        }
    }

    #[test]
    fn the_top_of_the_wheel_is_the_first_uracil_slot() {
        let wheel = wheel();
        let (_, outer) = wheel.ring(0);
        let top = wheel.center + Vec2::Y * outer * 0.95;
        let hit = wheel.hit(top).expect("top of the first ring");
        assert_eq!(hit.ring, 0);
        assert_eq!(hit.slot, 0, "U is the first quarter, clockwise from 12");
    }

    #[test]
    fn bearings_grow_clockwise() {
        let wheel = wheel();
        // A quarter turn clockwise from 12 o'clock is 3 o'clock.
        let point = wheel.center + Vec2::X * wheel.radius * 0.15;
        let hit = wheel.hit(point).expect("right side of the first ring");
        assert_eq!(hit.ring, 0);
        assert_eq!(hit.slot, 1, "C sits a quarter turn clockwise from U");
    }

    #[test]
    fn each_ring_reports_its_own_slot_count() {
        let wheel = wheel();
        for ring in 0..4 {
            let (inner, outer) = wheel.ring(ring);
            let middle = (inner + outer) * 0.5;
            // The assertions below are the coverage check: every slot's centre
            // has to map back to that same slot.
            for slot in 0..Wheel::slots(ring) {
                // The middle of a slot, from twelve o'clock clockwise.
                let bearing = (slot as f32 + 0.5) / Wheel::slots(ring) as f32 * TAU;
                let point =
                    wheel.center + Vec2::new(bearing.sin(), bearing.cos()) * middle;
                let hit = wheel.hit(point).expect("slot centre maps back");
                assert_eq!(hit.ring, ring, "ring {ring} slot {slot}");
                assert_eq!(hit.slot, slot, "ring {ring} slot {slot}");
            }
        }
    }

    #[test]
    fn the_hole_and_the_margin_are_not_part_of_any_ring() {
        let wheel = wheel();
        assert_eq!(wheel.hit(wheel.center), None);
        // Just outside the outermost ring edge (0.97 of the radius).
        let far = wheel.center + Vec2::Y * wheel.radius * 0.99;
        assert_eq!(wheel.hit(far), None);
    }

    /// Every slot of the second ring is its own block, the blocks run round in
    /// order, and each pair leaves the gap that makes a codon read alone.
    #[test]
    fn wedges_never_overlap_and_cover_the_ring() {
        let state = state_at(Vec2::new(1600.0, 900.0));
        let mut blocks = ring_wedges(&state, 1);
        assert_eq!(blocks.len(), Wheel::slots(1), "one block per slot");
        blocks.sort_by(|a, b| a.0.partial_cmp(&b.0).expect("angles are numbers"));
        // Bearings grow clockwise, the IR's angles grow counter-clockwise: a
        // block is still `from < to`, and its neighbour's `from` sits above.
        let mut previous = None;
        for (from, to) in blocks {
            assert!(from < to, "角度要顺着环走：{from}..{to}");
            if let Some(end) = previous {
                assert!(end < from, "两块之间要留缝：{end} 不比 {from} 低");
            }
            previous = Some(to);
        }
    }

    #[test]
    fn a_smaller_window_shrinks_the_wheel_without_clamping_to_nothing() {
        let big = Wheel::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE));
        let small = Wheel::compute(&Frame::of(Vec2::new(1280.0, 720.0), PAGE));
        assert!(small.radius < big.radius);
        assert!(small.radius >= 110.0);
    }

    /// The type on a ring is the smaller of two limits — the band's height and
    /// the arc one slot can spare — and both are the file's arithmetic now.
    #[test]
    fn labels_shrink_with_the_ring() {
        let state = state_at(Vec2::new(1600.0, 900.0));
        let marks = labels(&state, Lang::Zh);
        let blocks = wedges();
        assert_eq!(marks.len(), blocks.len(), "one label per block");
        let size_on = |ring: usize| {
            let at = blocks
                .iter()
                .position(|(r, _, _)| *r == ring)
                .expect("ring");
            marks[at].2
        };
        // 64 slots on the third ring must get smaller type than 4 on the first.
        assert!(size_on(2) < size_on(0), "{} vs {}", size_on(2), size_on(0));
        assert!(size_on(0) <= 34.0, "{}", size_on(0));
        assert!(size_on(2) >= 9.0, "{}", size_on(2));
    }

    /// Rings 1..3 read along their radius; without the half-turn past nine
    /// o'clock the left half is printed upside down. The first ring stays
    /// upright — four letters, read straight.
    #[test]
    fn labels_never_stand_on_their_head() {
        let state = state_at(Vec2::new(1600.0, 900.0));
        let marks = labels(&state, Lang::Zh);
        let mut turned = 0;
        for ((ring, start, len), (_, _, _, turn)) in wedges().iter().zip(&marks) {
            if *ring == 0 {
                assert_eq!(*turn, 0.0, "the first ring is upright");
                continue;
            }
            turned += 1;
            let bearing =
                (*start as f32 + *len as f32 * 0.5) / Wheel::slots(*ring) as f32 * 360.0;
            let want = 90.0 - bearing + 180.0 * (bearing / 180.0).floor();
            assert!(
                (turn - want).abs() < 1e-3,
                "ring {ring} slot {start}: {turn} vs {want}"
            );
            // Which is the same statement as "the glyphs' up stays up": after a
            // turn of t the up vector is (-sin t, cos t), so it reads upright
            // exactly when cos t is not negative.
            assert!(
                turn.to_radians().cos() >= -1e-4,
                "ring {ring} slot {start} reads upside down"
            );
        }
        assert!(turned > 0, "some ring has to turn");
    }

    #[test]
    fn a_run_reads_from_its_own_angle_not_from_its_first_slot() {
        let state = state_at(Vec2::new(1600.0, 900.0));
        let wheel = state.wheel;
        let step = TAU / Wheel::slots(3) as f32;
        // A four-slot run starting at the seventeenth slot: its label belongs on
        // the run's own middle, eighteen slots round — not on its first slot.
        let bearing = 18.0 * step;
        let at = wedges()
            .iter()
            .position(|(ring, start, len)| *ring == 3 && *start == 16 && *len == 4)
            .expect("Leu is a run of four");
        let (_, middle, _, _) = labels(&state, Lang::Zh)[at].clone();
        let (inner, outer) = wheel.ring(3);
        let radius = (middle - wheel.center).length();
        assert!((radius - (inner + outer) * 0.5).abs() < 0.01);
        let direction = (middle - wheel.center).normalize();
        assert!((direction.x - bearing.sin()).abs() < 1e-3);
        assert!((direction.y - bearing.cos()).abs() < 1e-3);
    }
}
/// Ring count: first base, second base, third base, amino acid.
pub const RINGS: usize = 4;

/// Text on a lit wedge: the fills are bright, so the glyphs go dark.
const INK: Color = Color::srgb(0.03, 0.04, 0.06);
/// How far an unlit wedge is pulled towards the background.
const UNLIT: f32 = 0.70;

/// Every wedge the wheel draws, as `(ring, first slot, slot count)`.
///
/// The three base rings get one wedge per slot; the amino-acid band gets one
/// per run, which is how the printed wheel merges `Leu` into two blocks instead
/// of six identical slices.
pub fn wedges() -> Vec<(usize, usize, usize)> {
    let mut out = Vec::new();
    for ring in 0..RINGS {
        if ring == RINGS - 1 {
            out.extend(spans().into_iter().map(|span| (ring, span.start, span.len)));
        } else {
            out.extend((0..Wheel::slots(ring)).map(|slot| (ring, slot, 1)));
        }
    }
    out
}

/// The depth the figure's one mesh sits at.
///
/// Below the labels (10 and up) and below the text pipeline's own plane (1),
/// because a block is behind the letter printed on it.
const DEPTHS: [f32; 1] = [0.0];

/// The numbers `assets/scenes/codon/figure.hxs` is compiled against.
///
/// Two of them are positions the wheel owns: where its centre is, and how big
/// it is. Everything the picture does with them — the radii, every slot's two
/// angles, where a label sits on its wedge and how far it turns — is the file's
/// arithmetic. What stays here is the data: a block's tint *is* which codon is
/// on screen, and the letters on it are the core's names for bases and amino
/// acids. The band's runs are the core's spans.
fn vars(state: &State, lang: Lang) -> Vars {
    let wheel = state.wheel;
    let codon = state.codon;
    let mut vars = Vars::new();
    scene_figure::page(&state.frame, &mut vars);
    scene_figure::num(&mut vars, "cx", f64::from(wheel.center.x));
    scene_figure::num(&mut vars, "cy", f64::from(wheel.center.y));
    scene_figure::num(&mut vars, "radius", f64::from(wheel.radius));

    // How many slots each ring has. The number is one — `Wheel::slots` answers
    // `hit` with it, so a point on the wheel lands in a slot that exists — and
    // the file divides a turn by it instead of writing `360 / 4` beside it. A
    // ring that grew a slot would otherwise keep its old angles and quietly put
    // its labels between the blocks.
    for ring in 0..RINGS {
        scene_figure::num(&mut vars, &format!("slot{ring}"), Wheel::slots(ring) as f64);
    }

    // One colour column and one letter column per ring, because the file paints
    // and letters each ring with its own statement. Both are measured again
    // every time the codon moves: a lit wedge turns its own label dark, and the
    // glyphs go dark with the fill.
    let mut tints: [Vec<String>; RINGS] = Default::default();
    let mut letters: [Vec<String>; RINGS] = Default::default();
    let mut inks: [Vec<String>; RINGS] = Default::default();
    let mut span_start = Vec::new();
    let mut span_len = Vec::new();
    for (ring, slot, len) in wedges() {
        let lit = is_lit(ring, slot, len, codon);
        tints[ring].push(ink::hex(fill(ring, slot, lit)));
        letters[ring].push(label_text(ring, slot));
        inks[ring].push(ink::hex(if lit { INK } else { theme::TEXT }));
        if ring == RINGS - 1 {
            span_start.push(slot as f32);
            span_len.push(len as f32);
        }
    }
    for ring in 0..RINGS {
        vars.insert(format!("tint{ring}"), Var::Words(tints[ring].clone()));
        vars.insert(format!("label{ring}"), Var::Texts(letters[ring].clone()));
        vars.insert(format!("ink{ring}"), Var::Words(inks[ring].clone()));
    }
    vars.insert("span_start".to_owned(), Var::Nums(span_start));
    vars.insert("span_len".to_owned(), Var::Nums(span_len));

    // The key's five rows: a swatch reads as its class mixed down towards the
    // background, lighter than an unread wedge so the two reds stay apart. The
    // names and the letters are the copy file's (`family.<key>`, `mark.<key>`),
    // and the key's own title is `$copy:family` in the figure.
    let mut key_tints = Vec::new();
    let mut marks = Vec::new();
    let mut names = Vec::new();
    for group in Group::ALL {
        key_tints.push(ink::hex(theme::mix(
            theme::group_color(group, 0),
            theme::BG,
            KEY_SHADE,
        )));
        // One ASCII letter per class, printed inside its swatch. Colour alone
        // is not enough: under deuteranopia the gold, acidic and stop swatches
        // collapse into one olive, the very pair the lighter `KEY_SHADE` was
        // meant to separate, so the letter is the second channel.
        marks.push(
            copy::lookup(DIR, &format!("mark.{}", group.key()), lang)
                .expect("every side-chain class has a mark")
                .to_owned(),
        );
        names.push(copy::case(DIR, "family", group.key(), lang).to_owned());
    }
    vars.insert("key_tint".to_owned(), Var::Words(key_tints));
    vars.insert("key_mark".to_owned(), Var::Texts(marks));
    vars.insert("key_label".to_owned(), Var::Texts(names));

    // The figure's own words, as every other figure reads them.
    vars.insert("copy".to_owned(), Var::Record(copy::table(DIR, lang)));
    vars
}

/// Repaints the wheel when the codon or the build changes.
///
/// The words come with the picture now, so this only touches meshes: a codon
/// change bumps the revision and the screen is rebuilt, which is where the
/// letters and their ink are compiled.
pub fn sync(
    demo: Res<Demo>,
    loc: Res<crate::loc::Loc>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut figures: Query<(&scene_figure::FigurePart, &mut Mesh2d)>,
    mut painted: Local<Option<u64>>,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let codon = state.codon;
    let lang = loc.lang;

    // `sync` runs sixty times a second; the codon does not. What the file is
    // compiled against goes in here — the codon, the build, the wheel the window
    // gave (its radius moves with the window, and the key follows it), the
    // language of the key's words — because a number that reaches `vars` and not
    // the fingerprint is a picture that never moves.
    let stamp = scene_figure::fingerprint([
        codon.index() as u64,
        state.revision,
        state.wheel.radius.to_bits() as u64,
        lang as u64,
    ]);
    if *painted != Some(stamp) {
        *painted = Some(stamp);
        scene_figure::rebind(&mut meshes, &mut figures, "codon", &vars(state, lang));
    }
}

/// Codon the wheel would read if the reader clicked at `point`.
///
/// Clicking a base ring changes only that base, so the other two stay where the
/// reader put them; clicking the amino-acid band takes the whole triplet.
pub fn pick(wheel: &Wheel, current: Codon, point: Vec2) -> Option<Codon> {
    let hit = wheel.hit(point)?;
    Some(match hit.ring {
        0 => Codon::new(Base::ALL[hit.slot % 4], current.second, current.third),
        1 => Codon::new(
            Base::ALL[hit.slot / 4 % 4],
            Base::ALL[hit.slot % 4],
            current.third,
        ),
        _ => Codon::from_index(hit.slot),
    })
}

/// True when this wedge is part of the codon on screen.
///
/// `slot` is the wedge's first slot and `len` how many it covers, so a merged
/// block of the amino-acid band lights as a whole — that is the point of
/// merging: one family, one highlight. Every ring is lit at once: the wheel is
/// a lookup, and the reader does not need the animation to see where the three
/// bases land.
fn is_lit(ring: usize, slot: usize, len: usize, codon: Codon) -> bool {
    match ring {
        0 => slot == codon.first.index(),
        1 => slot == codon.first.index() * 4 + codon.second.index(),
        2 => slot == codon.index(),
        _ => (slot..slot + len).contains(&codon.index()),
    }
}

/// Fill colour of a wedge, brightened when the reading step has reached it.
fn fill(ring: usize, slot: usize, lit: bool) -> Color {
    let own = own_color(ring, slot);
    if lit {
        theme::mix(own, Color::srgb(1.0, 1.0, 1.0), 0.14)
    } else {
        theme::mix(own, theme::BG, UNLIT)
    }
}

/// The unpainted colour of a wedge: base hues on the rings, family hues outside.
fn own_color(ring: usize, slot: usize) -> Color {
    match ring {
        0 => theme::BASE_COLORS[slot % 4],
        1 | 2 => theme::BASE_COLORS[slot % 4],
        _ => {
            let acid = Codon::from_index(slot).amino();
            theme::group_color(acid.group(), acid.index())
        }
    }
}

/// Glyph on a wedge: a base letter, or the amino acid's three-letter code.
fn label_text(ring: usize, slot: usize) -> String {
    match ring {
        0 => Base::ALL[slot % 4].letter().to_string(),
        1 | 2 => Base::ALL[slot % 4].letter().to_string(),
        _ => Codon::from_index(slot).amino().triplet().to_string(),
    }
}

#[cfg(test)]
mod draw_tests {
    use super::*;
    use helixplay_core::codon::AminoAcid;

    /// A wheel at the default window, its bands read from the page — the same
    /// two steps `build` takes.
    fn wheel() -> Wheel {
        state_at(Vec2::new(1600.0, 900.0)).wheel
    }

    /// Blocks of the amino-acid band for one family, as `(first slot, len)`.
    fn blocks(acid: AminoAcid) -> Vec<(usize, usize)> {
        wedges()
            .into_iter()
            .filter(|(ring, slot, _)| {
                *ring == RINGS - 1 && Codon::from_index(*slot).amino() == acid
            })
            .map(|(_, slot, len)| (slot, len))
            .collect()
    }

    #[test]
    fn the_band_merges_adjacent_codons_of_one_family() {
        // 4 + 16 + 64 slots on the base rings, but only 25 runs on the band:
        // the printed wheel labels a block once, not once per codon.
        assert_eq!(wedges().len(), 4 + 16 + 64 + 25);
        assert_eq!(blocks(AminoAcid::Leu), vec![(2, 2), (16, 4)]);
        assert_eq!(blocks(AminoAcid::Ser), vec![(4, 4), (44, 2)]);
        // Six codons, two blocks — not six slices reading "Leu" six times.
        assert_eq!(blocks(AminoAcid::Leu).len(), 2);
        // A family with one codon stays a block of one.
        assert_eq!(blocks(AminoAcid::Met), vec![(35, 1)]);
    }

    #[test]
    fn only_the_band_is_merged() {
        for (ring, _, len) in wedges() {
            if ring < RINGS - 1 {
                assert_eq!(len, 1, "ring {ring} must keep one wedge per slot");
            }
        }
    }

    #[test]
    fn every_ring_lights_one_block_at_once() {
        let codon = Codon::parse("AUG").unwrap();
        let lit: Vec<(usize, usize, usize)> = wedges()
            .into_iter()
            .filter(|(ring, slot, len)| is_lit(*ring, *slot, *len, codon))
            .collect();
        // One block per ring, the amino-acid band included: four lights, and
        // no ring left dark while another is lit.
        assert_eq!(lit.len(), RINGS);
        for ring in 0..RINGS {
            let count = lit.iter().filter(|(own, _, _)| *own == ring).count();
            assert_eq!(count, 1, "ring {ring} lit {count} blocks");
        }
    }

    #[test]
    fn a_merged_block_lights_as_a_whole_and_only_for_its_family() {
        let leu = Codon::parse("CUC").unwrap();
        let (start, len) = blocks(AminoAcid::Leu)[1];
        assert!(is_lit(RINGS - 1, start, len, leu), "CUC sits in this block");
        // Every codon of the run lights the same block...
        for slot in start..start + len {
            let codon = Codon::from_index(slot);
            assert!(
                is_lit(RINGS - 1, start, len, codon),
                "{codon} misses its block"
            );
        }
        // ...and a neighbour from another family does not.
        let ser = Codon::parse("UCU").unwrap();
        assert!(!is_lit(RINGS - 1, start, len, ser));
    }

    #[test]
    fn the_lit_blocks_spell_the_codon() {
        let codon = Codon::parse("AUG").unwrap();
        let first = (0..Wheel::slots(0))
            .find(|slot| is_lit(0, *slot, 1, codon))
            .expect("one first-base slot");
        let second = (0..Wheel::slots(1))
            .find(|slot| is_lit(1, *slot, 1, codon))
            .expect("one second-base slot");
        let third = (0..Wheel::slots(2))
            .find(|slot| is_lit(2, *slot, 1, codon))
            .expect("one third-base slot");
        assert_eq!(Base::ALL[first], Base::A);
        assert_eq!(Base::ALL[second % 4], Base::U);
        assert_eq!(Base::ALL[third % 4], Base::G);
        assert_eq!(second / 4, first, "the second ring nests under the first");
    }

    #[test]
    fn the_outer_band_names_the_amino_acid() {
        let codon = Codon::parse("AUG").unwrap();
        let (slot, len) = wedges()
            .into_iter()
            .filter(|(ring, _, _)| *ring == RINGS - 1)
            .find(|(ring, slot, len)| is_lit(*ring, *slot, *len, codon))
            .map(|(_, slot, len)| (slot, len))
            .expect("one amino-acid block");
        assert_eq!((slot, len), (35, 1));
        assert_eq!(label_text(3, slot), "Met");
    }

    #[test]
    fn stop_codons_are_labelled_and_coloured_as_stop() {
        let codon = Codon::parse("UAA").unwrap();
        let acid = codon.amino();
        assert_eq!(acid, AminoAcid::Stop);
        assert_eq!(label_text(3, codon.index()), "Stop");
        assert_eq!(
            own_color(3, codon.index()),
            theme::group_color(acid.group(), acid.index())
        );
        // Two blocks: UAA/UAG together, UGA apart.
        assert_eq!(blocks(AminoAcid::Stop), vec![(10, 2), (14, 1)]);
    }

    /// A block's angles are what the figure layer draws from, so the geometry
    /// test lives on them: the strip's own vertices are `ink`'s business, and
    /// `ink` tests that separately (`a_wedge_is_a_strip_with_no_vertex_at_its_centre`).
    /// Slot 0 sits just after twelve o'clock; the IR's angles grow
    /// counter-clockwise from three, so its span is a sliver just under 90°.
    #[test]
    fn a_wedge_keeps_its_ring_and_turns_the_right_way() {
        let state = state_at(Vec2::new(1600.0, 900.0));
        let blocks = ring_wedges(&state, 2);
        assert_eq!(blocks.len(), Wheel::slots(2), "one block per slot");
        // The largest `from` is the slot whose bearing is zero.
        let (from, to) = blocks
            .into_iter()
            .max_by(|a, b| a.0.partial_cmp(&b.0).expect("angles are numbers"))
            .expect("ring 2 has blocks");
        let step = 360.0 / Wheel::slots(2) as f32;
        let gap = step * 0.05;
        assert!((to - (90.0 - gap)).abs() < 0.01, "{from}..{to}");
        assert!((from - (90.0 - step + gap)).abs() < 0.01, "{from}..{to}");
    }

    /// A merged block sweeps its whole run: the inter-slot gap shows up only at
    /// the block's two outer edges, so a run of four is three plain slots plus
    /// one gapped slot.
    #[test]
    fn a_merged_block_sweeps_its_whole_run() {
        let state = state_at(Vec2::new(1600.0, 900.0));
        let band: Vec<_> = wedges()
            .into_iter()
            .filter(|(ring, _, _)| *ring == RINGS - 1)
            .collect();
        let wide_at = band
            .iter()
            .position(|(_, s, l)| *s == 16 && *l == 4)
            .expect("Leu is a run of four");
        let blocks = ring_wedges(&state, RINGS - 1);
        assert_eq!(blocks.len(), band.len(), "one block per family run");
        let sweep = |block: (f32, f32)| (block.1 - block.0).to_radians();
        let step = std::f32::consts::TAU / Wheel::slots(RINGS - 1) as f32;
        // Four slots with the gap only at the two outer edges.
        let expected = 4.0 * step - 2.0 * step * 0.05;
        let wide = sweep(blocks[wide_at]);
        assert!(
            (wide - expected).abs() < 0.02,
            "block sweeps {wide} rad, expected {expected}"
        );
    }

    #[test]
    fn a_click_inside_a_merged_block_keeps_the_codon_under_the_cursor() {
        let wheel = wheel();
        // The middle of slot 17 on the band: twelve o'clock round, half way out.
        let (inner, outer) = wheel.ring(RINGS - 1);
        let bearing = 17.5 / Wheel::slots(RINGS - 1) as f32 * TAU;
        let point = wheel.center
            + Vec2::new(bearing.sin(), bearing.cos()) * (inner + outer) * 0.5;
        let picked =
            pick(&wheel, Codon::parse("AUG").unwrap(), point).expect("hit the band");
        assert_eq!(picked, Codon::from_index(17));
        assert_eq!(picked.amino(), AminoAcid::Leu);
        assert_ne!(
            picked,
            Codon::from_index(16),
            "not the first slot of the block"
        );
    }

    /// Every block must have a label and a visible colour, and the labels must
    /// agree with the codons they cover — otherwise the wheel can look finished
    /// while pointing at the wrong base. Same spirit as starwhirl's
    /// `every_star_has_a_billboard_colour_and_size`.
    #[test]
    fn every_block_is_drawable_and_labelled() {
        for (ring, slot, len) in wedges() {
            let text = label_text(ring, slot);
            assert!(!text.is_empty(), "ring {ring} slot {slot} has no label");
            for lit in [false, true] {
                let alpha = fill(ring, slot, lit).to_srgba().alpha;
                assert!(
                    alpha > 0.0,
                    "ring {ring} slot {slot} lit={lit} is invisible"
                );
            }
            if ring == RINGS - 1 {
                let acid = Codon::from_index(slot).amino();
                assert_eq!(text, acid.triplet(), "block {slot} names the wrong family");
                for inside in slot..slot + len {
                    assert_eq!(
                        Codon::from_index(inside).amino(),
                        acid,
                        "block {slot} swallows {inside}"
                    );
                }
            }
            if ring == 2 {
                let codon = Codon::from_index(slot).rna();
                let third = codon.chars().nth(2).expect("three bases").to_string();
                assert_eq!(text, third, "slot {slot} labels the wrong base");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Options;

    /// The file has to compile against what the screen measures, and it has to
    /// carry every block the wheel has — a missing run would draw a ring with a
    /// slice taken out of it and nothing would say so.
    #[test]
    fn the_whole_wheel_is_a_figure_the_scene_can_fill() {
        let demo = demo("AUG");
        let state = demo.driver::<State>().expect("codon is open");
        for lang in [Lang::Zh, Lang::En] {
            let figure = crate::scene_figure::compile("codon", &vars(state, lang));
            // One layer: the wheel and its key share the glass.
            assert!(figure.splits.is_empty());
            let blocks = figure
                .items
                .iter()
                .filter(|item| matches!(item, helixsvg::Item::Wedge { .. }))
                .count();
            assert_eq!(blocks, wedges().len(), "one block per wedge");
            let swatches = figure
                .items
                .iter()
                .filter(|item| matches!(item, helixsvg::Item::Rect { .. }))
                .count();
            assert_eq!(
                swatches,
                Group::ALL.len(),
                "one swatch per side-chain class"
            );
            let words = figure
                .items
                .iter()
                .filter(|item| matches!(item, helixsvg::Item::Text { .. }))
                .count();
            assert_eq!(
                words,
                Group::ALL.len() * 2 + 1 + wedges().len(),
                "the key's heading, marks and names, then one label per block"
            );
        }
    }

    /// The picture follows the codon: the tint of a block is the run on screen.
    /// A fingerprint that missed the codon would leave the first triplet's
    /// highlight on the wheel for ever, and a still shot would look right.
    #[test]
    fn another_codon_paints_another_wheel() {
        // One colour column per ring, so the wheel's colours are the four
        // columns read in order.
        let tints = |codon: &str| {
            let demo = demo(codon);
            let state = demo.driver::<State>().expect("codon is open");
            let vars = vars(state, Lang::Zh);
            (0..RINGS)
                .flat_map(|ring| match vars.get(&format!("tint{ring}")) {
                    Some(Var::Words(tints)) => tints.clone(),
                    other => panic!("`tint{ring}` is not a run of colours: {other:?}"),
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(tints("AUG").len(), wedges().len());
        assert_ne!(tints("AUG"), tints("UUU"));
        // The key does not depend on the codon; the wheel does.
        assert_eq!(tints("AUG").len(), tints("UAA").len());
    }

    fn demo(example: &str) -> Demo {
        Demo::new(&Options {
            scene: Some("codon".to_owned()),
            example: Some(example.to_owned()),
            ..Default::default()
        })
    }

    #[test]
    fn the_panel_shows_the_whole_amino_acid_card() {
        let demo = demo("AUG");
        let lines = demo.stats(0, Lang::Zh);
        assert_eq!(lines.len(), 12);
        assert_eq!(lines[0], "密码子 AUG");
        assert_eq!(lines[3], "侧链 中性");
        assert_eq!(lines[4], "密码子数 1");
        assert_eq!(lines[5], "分子式 C5H11NO2S");
        assert_eq!(lines[6], "分子量 149.21");
        assert_eq!(lines[7], "等电点 5.74");
        assert_eq!(lines[8], "极性指数 5.7");
        assert_eq!(lines[9], "体积 105");
        assert_eq!(lines[10], "组成比 0");
        assert_eq!(lines[11], "必需氨基酸 是");
    }

    #[test]
    fn stop_codons_have_no_card_numbers() {
        let demo = demo("UAA");
        let lines = demo.stats(0, Lang::En);
        assert_eq!(lines.len(), 12);
        assert_eq!(lines[4], "codons 3");
        for line in &lines[5..] {
            assert!(line.ends_with('—'), "{line}");
        }
    }

    #[test]
    fn the_line_names_every_ring_at_once() {
        let demo = demo("AUG");
        for tick in [0, 3] {
            let line = demo.narration(tick, Lang::Zh);
            assert!(line.contains("内圈 A"), "{line}");
            assert!(line.contains("中圈 U"), "{line}");
            assert!(line.contains("外圈 G"), "{line}");
            assert!(line.contains("起始密码子"), "{line}");
        }
        let en = demo.narration(0, Lang::En);
        assert!(en.contains("inner ring A"), "{en}");
        assert!(en.contains("outer ring G"), "{en}");
    }

    #[test]
    fn e_walks_to_the_next_triplet() {
        let mut demo = demo("AUG");
        let before = demo.subtitle(Lang::Zh);
        demo.next_example();
        assert_ne!(demo.subtitle(Lang::Zh), before);
        assert_eq!(demo.timeline_len(), 1, "the wheel has no clock");
    }

    /// 卡片的五样测量值是数，印法由文案的 `:plain` 说：`6` 不是 `6.0`。
    /// 那五条规则由 `dsl.rs` 看着，这里看这一屏确实用了它。
    #[test]
    fn the_card_prints_its_measures_the_way_the_source_card_does() {
        let demo = demo("AUG");
        let rows = demo.stats(0, Lang::Zh);
        assert_eq!(rows.len(), 12, "{rows:?}");
        for row in &rows {
            assert!(!row.contains(".0"), "a trailing zero in `{row}`");
        }
    }
}
