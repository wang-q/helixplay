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
use helixplay_core::amino::SideChain;
use helixplay_core::codon::{Base, Codon, Group, codon_count, spans};
use helixsvg::{Var, Vars};

use crate::cli::Options;
use crate::figure::Style;
use crate::ink;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{BuildCtx, Demo, Driver, Knob, Meta, Phase, Scene, ViewMarker};
use crate::scene_figure;
use crate::textgfx::{self, Face};
use crate::theme;

/// A wheel and the key beside it, sized against the frame's canvas.
/// One picture, with the key to its colour code read in the band the wheel
/// leaves on its left. The wheel is the whole answer; the key annotates it.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Codon,
    name: Phrase::new("遗传密码", "Genetic code"),
    subtitle: Phrase::new(
        "遗传密码 · 四个圈一个码",
        "Genetic code · one codon, four rings",
    ),
    tagline: Phrase::new(
        "三个碱基决定一个氨基酸：从内圈读到外圈",
        "Three bases pick one amino acid: read inwards out",
    ),
    template: PAGE,
    category: crate::scene::Category::GeneticCode,
    aliases: &["codon", "genetic-code", "code"],
    handout: &[HANDOUT_1, HANDOUT_2],
};

/// Bar knob: which structure drawing the card carries.
const FIGURE: Phrase = Phrase::new("结构图", "drawing");
/// The skeletal formula.
const SKELETAL: Phrase = Phrase::new("平面", "skeletal");
/// The space-filling model.
const MODEL: Phrase = Phrase::new("三维", "3D");

/// Innermost ring.
const RING_INNER: Phrase = Phrase::new("内圈", "inner ring");
/// Middle ring.
const RING_MIDDLE: Phrase = Phrase::new("中圈", "middle ring");
/// Outer base ring.
const RING_OUTER: Phrase = Phrase::new("外圈", "outer ring");
/// Label for the triplet.
const CODON_OF: Phrase = Phrase::new("密码子", "codon");
/// Label for the residue.
const AMINO_ACID: Phrase = Phrase::new("氨基酸", "amino acid");
/// Label for the chemical family.
const FAMILY: Phrase = Phrase::new("性质", "family");
/// Nonpolar family.
const FAMILY_NONPOLAR: Phrase = Phrase::new("非极性", "nonpolar");
/// Polar family.
const FAMILY_POLAR: Phrase = Phrase::new("极性", "polar");
/// Acidic family.
const FAMILY_ACIDIC: Phrase = Phrase::new("酸性", "acidic");
/// Basic family.
const FAMILY_BASIC: Phrase = Phrase::new("碱性", "basic");
/// Stop family.
const FAMILY_STOP: Phrase = Phrase::new("终止", "stop");
/// How many codons the family has.
const CODONS_IN_FAMILY: Phrase = Phrase::new("密码子数", "codons");
/// Side-chain label.
const SIDE_CHAIN: Phrase = Phrase::new("侧链", "side chain");
/// Aliphatic side chain.
const SIDE_ALIPHATIC: Phrase = Phrase::new("脂肪族", "aliphatic");
/// Aromatic side chain.
const SIDE_AROMATIC: Phrase = Phrase::new("芳香族", "aromatic");
/// Imino side chain.
const SIDE_IMINO: Phrase = Phrase::new("亚氨基", "imino");
/// Acidic side chain.
const SIDE_ACIDIC: Phrase = Phrase::new("酸性", "acidic");
/// Basic side chain.
const SIDE_BASIC: Phrase = Phrase::new("碱性", "basic");
/// Neutral side chain.
const SIDE_NEUTRAL: Phrase = Phrase::new("中性", "neutral");
/// Chemical formula.
const FORMULA: Phrase = Phrase::new("分子式", "formula");
/// Molecular weight.
const MOLECULAR_WEIGHT: Phrase = Phrase::new("分子量", "molecular weight");
/// Isoelectric point.
const ISOELECTRIC_POINT: Phrase = Phrase::new("等电点", "isoelectric point");
/// Polarity index (Grantham 1974); the word alone collided with the family line.
const POLARITY: Phrase = Phrase::new("极性指数", "polarity index");
/// Residue volume.
const VOLUME: Phrase = Phrase::new("体积", "volume");
/// Composition ratio (Grantham 1974): non-carbon atoms against side-chain carbons.
const COMPOSITION: Phrase = Phrase::new("组成比", "composition ratio");
/// The label is a flag, so it needs its subject to read as one.
const ESSENTIAL: Phrase = Phrase::new("必需氨基酸", "essential");
/// Yes.
const YES: Phrase = Phrase::new("是", "yes");
/// No.
const NO: Phrase = Phrase::new("否", "no");
/// Start-codon note.
const START_NOTE: Phrase = Phrase::new("同时是起始密码子", "also the start codon");
/// Stop-codon note.
const STOP_NOTE: Phrase = Phrase::new("翻译在这里结束", "translation ends here");

const HANDOUT_1: Phrase = Phrase::new(
    "本节不计算，只查表：三个碱基有 64 种组合，其中 61 个编码氨基酸、3 个为终止；两个碱基只有 16 种，不足以编码 20 种氨基酸。颜色按侧链性质划分，左侧色标即图例。",
    "This screen computes nothing, it looks things up: three bases give 64 triplets, 61 of them coding and 3 stop; two bases give only 16, too few for 20 amino acids. Colours follow side-chain class, and the strip on the left is the legend.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "暖色扇区为当前密码子。同一氨基酸常由多个密码子编码，第三位改变往往仍编码同一氨基酸：AUU 与 AUC 均为 Ile；AUG 为 Met，换成 AUA 则为 Ile。",
    "The warm sector is the current codon. One amino acid is often encoded by several codons, and a change in the third base frequently keeps it: AUU and AUC are both Ile, while AUG is Met and AUA is Ile.",
);

/// Codon-wheel state: the triplet being read and the wheel geometry.
pub struct State {
    codon: Codon,
    wheel: Wheel,
    /// Where the colour key sits, for the same reason the wheel is kept: the
    /// figure is recompiled against these numbers when the codon changes.
    key: Key,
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
            key: Key::compute(&frame, &wheel),
            wheel,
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

    fn stats(&self, _tick: usize, lang: Lang) -> Vec<String> {
        let codon = self.codon;
        let acid = codon.amino();
        let name = match lang {
            Lang::Zh => acid.name_zh(),
            Lang::En => acid.name_en(),
        };
        let family = match acid.group() {
            Group::Nonpolar => FAMILY_NONPOLAR,
            Group::Polar => FAMILY_POLAR,
            Group::Acidic => FAMILY_ACIDIC,
            Group::Basic => FAMILY_BASIC,
            Group::Stop => FAMILY_STOP,
        };
        let mut lines = vec![
            format!("{} {}", CODON_OF.get(lang), codon.rna()),
            format!("{} {} · {}", AMINO_ACID.get(lang), acid.triplet(), name),
            format!("{} {}", FAMILY.get(lang), family.get(lang)),
        ];
        match acid.details() {
            Some(card) => {
                let side = match card.side_chain {
                    SideChain::Aliphatic => SIDE_ALIPHATIC,
                    SideChain::Aromatic => SIDE_AROMATIC,
                    SideChain::Imino => SIDE_IMINO,
                    SideChain::Acidic => SIDE_ACIDIC,
                    SideChain::Basic => SIDE_BASIC,
                    SideChain::Neutral => SIDE_NEUTRAL,
                };
                let flag = if card.essential { YES } else { NO };
                lines.extend([
                    format!("{} {}", SIDE_CHAIN.get(lang), side.get(lang)),
                    format!("{} {}", CODONS_IN_FAMILY.get(lang), codon_count(acid)),
                    format!("{} {}", FORMULA.get(lang), card.formula),
                    format!("{} {}", MOLECULAR_WEIGHT.get(lang), trimmed(card.weight)),
                    format!(
                        "{} {}",
                        ISOELECTRIC_POINT.get(lang),
                        trimmed(card.isoelectric)
                    ),
                    format!("{} {}", POLARITY.get(lang), trimmed(card.polarity)),
                    format!("{} {}", VOLUME.get(lang), trimmed(card.volume)),
                    format!("{} {}", COMPOSITION.get(lang), trimmed(card.composition)),
                    format!("{} {}", ESSENTIAL.get(lang), flag.get(lang)),
                ]);
            }
            // Stop codons have no residue, so every card field reads as a dash.
            None => {
                lines.push(format!("{} —", SIDE_CHAIN.get(lang)));
                lines.push(format!(
                    "{} {}",
                    CODONS_IN_FAMILY.get(lang),
                    codon_count(acid)
                ));
                for phrase in [
                    FORMULA,
                    MOLECULAR_WEIGHT,
                    ISOELECTRIC_POINT,
                    POLARITY,
                    VOLUME,
                    COMPOSITION,
                    ESSENTIAL,
                ] {
                    lines.push(format!("{} —", phrase.get(lang)));
                }
            }
        }
        lines
    }

    /// The whole reading in one line: which base sits on which ring, and the
    /// amino acid they name. The order still matters — the inner ring is read
    /// first — so the line says it instead of lighting one ring at a time.
    fn narration(&self, _tick: usize, lang: Lang) -> String {
        let codon = self.codon;
        let acid = codon.amino();
        let name = match lang {
            Lang::Zh => acid.name_zh(),
            Lang::En => acid.name_en(),
        };
        let rings = format!(
            "{} {} · {} {} · {} {}",
            RING_INNER.get(lang),
            codon.first.letter(),
            RING_MIDDLE.get(lang),
            codon.second.letter(),
            RING_OUTER.get(lang),
            codon.third.letter()
        );
        let head = format!(
            "{} {} → {} · {}   {rings}",
            CODON_OF.get(lang),
            codon.rna(),
            acid.triplet(),
            name
        );
        let note = if acid.is_stop() {
            Some(STOP_NOTE)
        } else if acid.is_start() {
            Some(START_NOTE)
        } else {
            None
        };
        match note {
            Some(phrase) => format!("{head}  {}", phrase.get(lang)),
            None => head,
        }
    }

    fn example_name(&self, lang: Lang) -> String {
        let acid = self.codon.amino();
        let name = match lang {
            Lang::Zh => acid.name_zh(),
            Lang::En => acid.name_en(),
        };
        format!("{} {name}", self.codon.rna())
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
        self.key = Key::compute(&frame, &self.wheel);
        // The wheel and the key are one figure, compiled from the numbers this
        // screen just measured. The labels are not in it: a lit wedge turns its
        // label dark, and the text of a figure is placed once.
        scene_figure::draw(
            ctx,
            "codon",
            &vars(self, ctx.lang),
            ViewMarker::Codon,
            &DEPTHS,
        );
        render_labels(ctx.commands, self.wheel, ctx.mono);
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

/// Drops the trailing zeros of a two-decimal number: `6.00` reads `6`,
/// `32.50` reads `32.5`, `0.20` reads `0.2`, exactly as the source card does.
fn trimmed(value: f32) -> String {
    let text = format!("{value:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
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

/// Inner and outer radius of each ring, as a fraction of [`Wheel::radius`].
/// Order: first base, second base, third base, amino acid. The amino-acid band
/// is the widest because it carries three-letter codes.
pub const RING_BOUNDS: [(f32, f32); 4] = [
    (0.100, 0.245),
    (0.245, 0.390),
    (0.390, 0.535),
    (0.535, 0.970),
];

/// Share of a wedge's angle left empty so neighbouring wedges read apart.
const WEDGE_GAP: f32 = 0.10;

/// Side-chain classes, in the order the colour key lists them. The labels are
/// the ones the amino-acid card uses, so a swatch can be read off the figure.
const LEGEND: [(Group, Phrase); 5] = [
    (Group::Nonpolar, FAMILY_NONPOLAR),
    (Group::Polar, FAMILY_POLAR),
    (Group::Acidic, FAMILY_ACIDIC),
    (Group::Basic, FAMILY_BASIC),
    (Group::Stop, FAMILY_STOP),
];

/// Edge of one key swatch, in world units. Big enough to hold the class mark.
const KEY_SWATCH: f32 = 16.0;
/// Distance from one key row to the next, heading included.
const KEY_ROW: f32 = 27.0;
/// Gap between a swatch and its label.
const KEY_GAP: f32 = 10.0;
/// Width the key reserves, used to keep it clear of the wheel. Wide enough for
/// the longest English label at 15 px, so the key hugs the wheel instead of
/// drifting to the window edge.
const KEY_WIDTH: f32 = 110.0;
/// Clearance between the key and the wheel's left edge.
const KEY_CLEAR: f32 = 30.0;
/// Sizes the key sets its three kinds of word at.
///
/// The key is part of the drawing, so it reads at the drawing's scale rather
/// than on the text ladder. They are handed to the file as numbers rather than
/// written into it: the glyph's baseline is computed from the same size here,
/// and two copies of `10` would drift apart without anything failing.
const KEY_TITLE_SIZE: f32 = 13.0;
const KEY_MARK_SIZE: f32 = 10.0;
const KEY_LABEL_SIZE: f32 = 15.0;

/// How far a swatch is mixed towards the background.
///
/// Lighter than [`UNLIT`]: acidic and stop differ only in lightness, so shading
/// a swatch as far down as an unread wedge would make the two reds one red. The
/// key has to stay readable as a key; the wheel keeps its darker fill.
const KEY_SHADE: f32 = 0.35;

/// Geometry of the wheel for the current window.
#[derive(Clone, Copy, Debug)]
pub struct Wheel {
    /// Centre of the rings.
    pub center: Vec2,
    /// Radius of the outermost ring edge.
    pub radius: f32,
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
        }
    }

    /// Number of slots on ring `ring` (0 = first base ... 3 = amino acids).
    pub fn slots(ring: usize) -> usize {
        match ring {
            0 => FIRST_SLOTS,
            1 => SECOND_SLOTS,
            _ => THIRD_SLOTS,
        }
    }

    /// Inner and outer radius of ring `ring`, in world units.
    pub fn ring_radii(&self, ring: usize) -> (f32, f32) {
        let (inner, outer) = RING_BOUNDS[ring.min(RING_BOUNDS.len() - 1)];
        (self.radius * inner, self.radius * outer)
    }

    /// Font size that still fits a one-glyph label inside ring `ring`.
    pub fn label_size(&self, ring: usize) -> f32 {
        let (inner, outer) = self.ring_radii(ring);
        let arc = (outer - inner) * 0.62;
        let chord = TAU * (inner + outer) * 0.5 / Self::slots(ring) as f32;
        // 0.72 keeps the 64 three-letter codes on the outer band from touching.
        arc.min(chord * 0.72).clamp(9.0, 34.0)
    }

    /// Bearing of the centre of a run of `len` slots starting at `start`.
    pub fn span_bearing(&self, ring: usize, start: usize, len: usize) -> f32 {
        (start as f32 + len as f32 * 0.5) / Self::slots(ring) as f32 * TAU
    }

    /// Point at `bearing` and `radius` from the centre.
    pub fn polar(&self, bearing: f32, radius: f32) -> Vec2 {
        self.center + Vec2::new(bearing.sin(), bearing.cos()) * self.radius * radius
    }

    /// Centre of a run of `len` slots on `ring`, in world units.
    pub fn span_center(&self, ring: usize, start: usize, len: usize) -> Vec2 {
        let (inner, outer) = self.ring_radii(ring);
        self.polar(
            self.span_bearing(ring, start, len),
            (inner + outer) * 0.5 / self.radius,
        )
    }

    /// Rotation that makes a label read along its radius.
    ///
    /// Past 9 o'clock the radius points left and the plain formula leaves the
    /// glyphs standing on their heads. Half a turn there makes the left half
    /// read inward instead, which is what the printed wheel does and the only
    /// way the label stays legible all the way round.
    pub fn span_rotation(&self, ring: usize, start: usize, len: usize) -> Quat {
        let mut angle =
            std::f32::consts::FRAC_PI_2 - self.span_bearing(ring, start, len);
        if angle < -std::f32::consts::FRAC_PI_2 {
            angle += std::f32::consts::PI;
        }
        Quat::from_rotation_z(angle)
    }

    /// One wedge spanning `len` slots, so a run of codons reads as one block.
    ///
    /// Bearings run clockwise from twelve o'clock; the IR runs counter-clockwise
    /// from three, so both ends turn by `90 − bearing` and swap.
    pub fn wedge_range(&self, ring: usize, start: usize, len: usize) -> Wedge {
        let (inner, outer) = self.ring_radii(ring);
        let step = TAU / Self::slots(ring) as f32;
        let half_gap = step * WEDGE_GAP * 0.5;
        // The gap belongs to the block's outer edges, not to every slot in it:
        // that is what lets adjacent codons of one family share a single piece.
        let from = start as f32 * step + half_gap;
        let to = (start + len) as f32 * step - half_gap;
        Wedge {
            inner,
            outer,
            from: 90.0 - to.to_degrees(),
            to: 90.0 - from.to_degrees(),
        }
    }

    /// Ring and slot under a world point, if any.
    pub fn hit(&self, point: Vec2) -> Option<Hit> {
        let offset = point - self.center;
        let distance = offset.length() / self.radius;
        let ring = RING_BOUNDS
            .iter()
            .position(|(inner, outer)| distance >= *inner && distance <= *outer)?;
        let bearing = offset.x.atan2(offset.y).rem_euclid(TAU);
        let slots = Self::slots(ring);
        let slot = ((bearing / TAU * slots as f32) as usize).min(slots - 1);
        Some(Hit { ring, slot })
    }
}

/// Where the side-chain colour key sits.
///
/// The key fills the narrow left column: its own slot, not a band the wheel
/// was made to leave free. The heading sits above the swatches, the rows run
/// down from it, and the whole block is centred on the wheel's waist.
#[derive(Clone, Copy, Debug)]
pub struct Key {
    /// Left edge of the swatch column.
    pub left: f32,
    /// Centre line of the heading row.
    pub top: f32,
}

impl Key {
    /// Places the key left of the wheel, inside the picture.
    pub fn compute(frame: &Frame, wheel: &Wheel) -> Self {
        let edge = wheel.center.x - wheel.radius - KEY_CLEAR;
        let left = (edge - KEY_WIDTH).max(frame.main.min.x + 16.0);
        let rows = (LEGEND.len() + 1) as f32;
        Self {
            left,
            top: wheel.center.y + KEY_ROW * rows * 0.5,
        }
    }

    /// Centre of the swatch for entry `index`.
    pub fn swatch(&self, index: usize) -> Vec2 {
        Vec2::new(self.left + KEY_SWATCH * 0.5, self.row(index))
    }

    /// Left end of the label for entry `index`.
    pub fn label(&self, index: usize) -> Vec2 {
        Vec2::new(self.left + KEY_SWATCH + KEY_GAP, self.row(index))
    }

    /// Centre line of the heading above the entries.
    pub fn heading(&self) -> Vec2 {
        Vec2::new(self.left, self.top)
    }

    /// Centre line of the swatch and label of entry `index`.
    fn row(&self, index: usize) -> f32 {
        self.top - KEY_ROW * (index as f32 + 1.0)
    }
}

/// One block of the wheel: an annular sector, in the figure layer's terms.
///
/// The wheel is drawn through `helixsvg`'s IR, so a block is what the language
/// calls a `wedge`: two radii and a pair of angles, not a list of sampled
/// points. The renderer does the sampling, once, in `ink`.
#[derive(Clone, Copy, Debug)]
pub struct Wedge {
    /// Inner radius, in world units.
    pub inner: f32,
    /// Outer radius.
    pub outer: f32,
    /// Start angle in degrees, counter-clockwise (the IR's convention).
    pub from: f32,
    /// End angle in degrees, counter-clockwise.
    pub to: f32,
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
mod wheel_tests {
    use super::*;

    fn wheel() -> Wheel {
        Wheel::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE))
    }

    #[test]
    fn the_key_names_every_side_chain_class_once() {
        for group in [
            Group::Nonpolar,
            Group::Polar,
            Group::Acidic,
            Group::Basic,
            Group::Stop,
        ] {
            let listed = LEGEND.iter().filter(|(row, _)| *row == group).count();
            assert_eq!(listed, 1, "{group:?}");
        }
        assert_eq!(LEGEND.len(), 5, "one row per class, no extras");
    }

    #[test]
    fn every_swatch_carries_a_distinct_ascii_mark() {
        let marks: Vec<char> =
            LEGEND.iter().map(|(group, _)| class_mark(*group)).collect();
        for (index, mark) in marks.iter().enumerate() {
            assert!(mark.is_ascii_alphabetic(), "{mark} is not ASCII");
            assert!(!marks[index + 1..].contains(mark), "{mark} is used twice");
        }
        // The mono face has no other glyphs, and the mark is the only channel
        // left once the two reds collapse under deuteranopia.
        assert_eq!(marks.len(), Group::ALL.len());
    }

    #[test]
    fn the_key_sits_left_of_the_wheel_inside_the_picture() {
        for size in [Vec2::new(1600.0, 900.0), Vec2::new(1000.0, 620.0)] {
            let frame = Frame::of(size, PAGE);
            let wheel = Wheel::compute(&frame);
            let key = Key::compute(&frame, &wheel);
            assert!(key.left >= frame.main.min.x, "{size:?}: off the left edge");
            assert!(
                key.left + KEY_WIDTH <= wheel.center.x - wheel.radius,
                "{size:?}: reaches into the wheel"
            );
            let last = key.swatch(LEGEND.len() - 1);
            assert!(
                key.heading().y < wheel.center.y + wheel.radius
                    && last.y > wheel.center.y - wheel.radius,
                "{size:?}: runs past the wheel's height"
            );
        }
    }

    #[test]
    fn the_top_of_the_wheel_is_the_first_uracil_slot() {
        let wheel = wheel();
        let (_, outer) = wheel.ring_radii(0);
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
            // The assertions below are the coverage check: every slot's centre
            // has to map back to that same slot.
            for slot in 0..Wheel::slots(ring) {
                let point = wheel.span_center(ring, slot, 1);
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

    #[test]
    fn wedges_never_overlap_and_cover_the_ring() {
        let wheel = wheel();
        let (inner, outer) = wheel.ring_radii(1);
        let mut previous_from = None;
        for slot in 0..Wheel::slots(1) {
            let wedge = wheel.wedge_range(1, slot, 1);
            assert!((wedge.inner - inner).abs() < 0.01);
            assert!((wedge.outer - outer).abs() < 0.01);
            // Bearings grow clockwise, the IR's angles grow counter-clockwise:
            // a block is still `from < to`, and the next slot sits *below* it.
            // The gap between neighbours is what makes each codon read alone.
            assert!(wedge.from < wedge.to, "角度要顺着环走：{wedge:?}");
            if let Some(end) = previous_from {
                assert!(
                    wedge.to < end - 1e-3,
                    "两块之间要留缝：{} 不比 {end} 低",
                    wedge.to
                );
            }
            previous_from = Some(wedge.from);
        }
    }

    #[test]
    fn a_smaller_window_shrinks_the_wheel_without_clamping_to_nothing() {
        let big = Wheel::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE));
        let small = Wheel::compute(&Frame::of(Vec2::new(1280.0, 720.0), PAGE));
        assert!(small.radius < big.radius);
        assert!(small.radius >= 110.0);
    }

    #[test]
    fn labels_shrink_with_the_ring() {
        let wheel = wheel();
        // 64 slots on the third ring must get smaller type than 4 on the first.
        assert!(wheel.label_size(2) < wheel.label_size(0));
        assert!(wheel.label_size(0) <= 34.0);
    }

    #[test]
    fn labels_never_stand_on_their_head() {
        let wheel = wheel();
        // Rings 1..3 read along their radius; without the half-turn past nine
        // o'clock the left half is printed upside down.
        for ring in 1..4 {
            for slot in 0..Wheel::slots(ring) {
                let up = wheel.span_rotation(ring, slot, 1) * Vec3::Y;
                assert!(
                    up.y >= -1e-4,
                    "ring {ring} slot {slot} would read upside down"
                );
            }
        }
    }

    #[test]
    fn a_run_reads_from_its_own_angle_not_from_its_first_slot() {
        let wheel = wheel();
        let step = TAU / Wheel::slots(3) as f32;
        // A four-slot run centred four slots after its start.
        let bearing = wheel.span_bearing(3, 16, 4);
        assert!((bearing - 18.0 * step).abs() < 1e-4);
        // And the label sits on that bearing, halfway across the band.
        let center = wheel.span_center(3, 16, 4);
        let (inner, outer) = wheel.ring_radii(3);
        let radius = (center - wheel.center).length();
        assert!((radius - (inner + outer) * 0.5).abs() < 0.01);
        let direction = (center - wheel.center).normalize();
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

/// The label sitting on a wedge.
#[derive(Component)]
pub struct WedgeLabel {
    /// Ring index, `0` = first base.
    pub ring: usize,
    /// First slot of the wedge.
    pub slot: usize,
    /// Slots covered by the wedge.
    pub len: usize,
}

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

/// One ASCII letter per class, printed inside its swatch.
///
/// Colour alone is not enough: under deuteranopia the gold, acidic and stop
/// swatches all collapse into one olive, which is exactly the pair the lighter
/// [`KEY_SHADE`] was meant to separate. The letter is the second channel, and
/// it has to be ASCII — the mono face has nothing else.
fn class_mark(group: Group) -> char {
    match group {
        Group::Nonpolar => 'N',
        Group::Polar => 'P',
        Group::Acidic => 'A',
        Group::Basic => 'B',
        Group::Stop => 'X',
    }
}

/// Spawns one label per wedge.
///
/// The labels stay here rather than going into the file with the blocks,
/// because a lit wedge darkens its own label: the colour follows the codon, and
/// a figure's text is placed once and never rewritten. The rotations do too —
/// every ring but the innermost reads along its radius.
fn render_labels(commands: &mut Commands, wheel: Wheel, mono: &Handle<Font>) {
    for (ring, slot, len) in wedges() {
        let center = wheel.span_center(ring, slot, len);
        // Only the four first-base letters stay upright; every finer ring reads
        // along its radius, the way the printed wheel does.
        let rotation = if ring >= 1 {
            wheel.span_rotation(ring, slot, len)
        } else {
            Quat::IDENTITY
        };
        commands.spawn((
            Text2d::new(label_text(ring, slot)),
            TextFont {
                font: mono.clone().into(),
                font_size: wheel.label_size(ring).into(),
                ..default()
            },
            TextColor(theme::TEXT),
            Transform::from_xyz(center.x, center.y, 10.0 + ring as f32)
                .with_rotation(rotation),
            WedgeLabel { ring, slot, len },
            ViewMarker::Codon,
        ));
    }
}

/// The depth the figure's one mesh sits at.
///
/// Below the labels (10 and up) and below the text pipeline's own plane (1),
/// because a block is behind the letter printed on it.
const DEPTHS: [f32; 1] = [0.0];

/// The numbers `assets/scenes/codon/figure.hxs` is compiled against.
///
/// A block is a sector between two radii and two bearings, so it takes six
/// runs: where its centre is, the radii, the bearings, and its tint. The tint
/// is the codon — a lit block is its base hue brightened towards white, an
/// unlit one pulled towards the background — which is why this is measured
/// again every time the codon moves instead of once at build.
fn vars(state: &State, lang: Lang) -> Vars {
    let wheel = state.wheel;
    let codon = state.codon;
    let mut centre = Vec::new();
    let mut r_in = Vec::new();
    let mut r_out = Vec::new();
    let mut a_from = Vec::new();
    let mut a_to = Vec::new();
    let mut tints = Vec::new();
    for (ring, slot, len) in wedges() {
        let wedge = wheel.wedge_range(ring, slot, len);
        centre.push((wheel.center.x, wheel.center.y));
        r_in.push(wedge.inner);
        r_out.push(wedge.outer);
        a_from.push(wedge.from);
        a_to.push(wedge.to);
        tints.push(ink::hex(fill(ring, slot, is_lit(ring, slot, len, codon))));
    }

    // The key, five rows of swatch and name. Its colours are constant, but its
    // words are the language's, and its position is the wheel's — so it is
    // measured here with everything else rather than compiled once.
    let key = state.key;
    let mut corner_a = Vec::new();
    let mut corner_b = Vec::new();
    let mut swatches = Vec::new();
    let mut key_tints = Vec::new();
    let mut marks = Vec::new();
    let mut names = Vec::new();
    let mut name_at = Vec::new();
    for (index, (group, label)) in LEGEND.iter().enumerate() {
        let swatch = key.swatch(index);
        let half = KEY_SWATCH * 0.5;
        corner_a.push((swatch.x - half, swatch.y - half));
        corner_b.push((swatch.x + half, swatch.y + half));
        // A figure's text hangs from its baseline, so a letter that has to sit
        // in the middle of a swatch is given the baseline, not the middle.
        swatches.push((
            swatch.x,
            textgfx::baseline_of_middle(swatch.y, Face::Ui, KEY_MARK_SIZE),
        ));
        key_tints.push(ink::hex(theme::mix(
            theme::group_color(*group, 0),
            theme::BG,
            KEY_SHADE,
        )));
        marks.push(class_mark(*group).to_string());
        names.push(label.get(lang).to_owned());
        let at = key.label(index);
        name_at.push((
            at.x,
            textgfx::baseline_of_middle(at.y, Face::Ui, KEY_LABEL_SIZE),
        ));
    }

    let mut vars = Vars::new();
    vars.insert("centre".to_string(), Var::Points(centre));
    vars.insert("r_in".to_string(), Var::Nums(r_in));
    vars.insert("r_out".to_string(), Var::Nums(r_out));
    vars.insert("a_from".to_string(), Var::Nums(a_from));
    vars.insert("a_to".to_string(), Var::Nums(a_to));
    vars.insert("tint".to_string(), Var::Words(tints));
    vars.insert("key_corner_a".to_string(), Var::Points(corner_a));
    vars.insert("key_corner_b".to_string(), Var::Points(corner_b));
    vars.insert("key_swatch".to_string(), Var::Points(swatches));
    vars.insert("key_tint".to_string(), Var::Words(key_tints));
    vars.insert("key_mark".to_string(), Var::Texts(marks));
    vars.insert("key_label".to_string(), Var::Texts(names));
    vars.insert("key_label_at".to_string(), Var::Points(name_at));
    vars.insert(
        "key_title".to_string(),
        Var::Text(FAMILY.get(lang).to_owned()),
    );
    vars.insert(
        "key_title_size".to_string(),
        Var::Num(f64::from(KEY_TITLE_SIZE)),
    );
    vars.insert(
        "key_mark_size".to_string(),
        Var::Num(f64::from(KEY_MARK_SIZE)),
    );
    vars.insert(
        "key_label_size".to_string(),
        Var::Num(f64::from(KEY_LABEL_SIZE)),
    );
    let heading = key.heading();
    vars.insert(
        "key_heading".to_string(),
        Var::Point(
            heading.x,
            textgfx::baseline_of_middle(heading.y, Face::Ui, KEY_TITLE_SIZE),
        ),
    );
    vars
}

/// Repaints the wheel when the codon or the build changes.
pub fn sync(
    demo: Res<Demo>,
    loc: Res<crate::loc::Loc>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut figures: Query<(&scene_figure::FigurePart, &mut Mesh2d)>,
    mut labels: Query<(&WedgeLabel, &mut TextColor)>,
    mut painted: Local<Option<u64>>,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let codon = state.codon;
    let lang = loc.lang;

    // `sync` runs sixty times a second; the codon does not. What the file is
    // compiled against goes in here — the codon, the build, the wheel and key
    // the window gave, the language of the key's words — because a number that
    // reaches `vars` and not the fingerprint is a picture that never moves.
    let stamp = scene_figure::fingerprint([
        codon.index() as u64,
        state.revision,
        state.wheel.radius.to_bits() as u64,
        state.key.left.to_bits() as u64,
        lang as u64,
    ]);
    if *painted != Some(stamp) {
        *painted = Some(stamp);
        scene_figure::rebind(&mut meshes, &mut figures, "codon", &vars(state, lang));
    }

    for (label, mut color) in &mut labels {
        let lit = is_lit(label.ring, label.slot, label.len, codon);
        *color = TextColor(if lit { INK } else { theme::TEXT });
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

    fn wheel() -> Wheel {
        Wheel::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE))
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
    #[test]
    fn a_wedge_keeps_its_ring_and_turns_the_right_way() {
        let wheel = wheel();
        let wedge = wheel.wedge_range(2, 0, 1);
        let (inner, outer) = wheel.ring_radii(2);
        assert!((wedge.inner - inner).abs() < 0.01);
        assert!((wedge.outer - outer).abs() < 0.01);
        // Bearing grows clockwise from twelve; the IR's angle grows
        // counter-clockwise from three. Slot 0 sits just after twelve o'clock,
        // so its IR span is a sliver under 90°.
        let step = 360.0 / Wheel::slots(2) as f32;
        let gap = step * WEDGE_GAP * 0.5;
        assert!((wedge.to - (90.0 - gap)).abs() < 1e-3, "{wedge:?}");
        assert!((wedge.from - (90.0 - step + gap)).abs() < 1e-3, "{wedge:?}");
    }

    #[test]
    fn a_merged_block_sweeps_its_whole_run() {
        let wheel = wheel();
        let wide = wheel.wedge_range(RINGS - 1, 16, 4);
        let one = wheel.wedge_range(RINGS - 1, 16, 1);
        let sweep = |wedge: &Wedge| (wedge.to - wedge.from).to_radians();
        let one_sweep = sweep(&one);
        let step = std::f32::consts::TAU / Wheel::slots(RINGS - 1) as f32;
        // Four slots in one block: the inter-slot gap shows up only at the two
        // outer edges, so the block is three plain slots plus one gapped slot.
        let expected = 3.0 * step + one_sweep;
        assert!(
            (sweep(&wide) - expected).abs() < 0.02,
            "block sweeps {} rad, expected {expected}",
            sweep(&wide)
        );
        let (inner, outer) = wheel.ring_radii(RINGS - 1);
        assert!((wide.inner - inner).abs() < 0.01);
        assert!((wide.outer - outer).abs() < 0.01);
    }

    #[test]
    fn a_click_inside_a_merged_block_keeps_the_codon_under_the_cursor() {
        let wheel = wheel();
        let point = wheel.span_center(RINGS - 1, 17, 1);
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
            assert_eq!(swatches, LEGEND.len(), "one swatch per side-chain class");
            let words = figure
                .items
                .iter()
                .filter(|item| matches!(item, helixsvg::Item::Text { .. }))
                .count();
            assert_eq!(words, LEGEND.len() * 2 + 1, "heading, marks and names");
        }
    }

    /// The picture follows the codon: the tint of a block is the run on screen.
    /// A fingerprint that missed the codon would leave the first triplet's
    /// highlight on the wheel for ever, and a still shot would look right.
    #[test]
    fn another_codon_paints_another_wheel() {
        let tints = |codon: &str| {
            let demo = demo(codon);
            let state = demo.driver::<State>().expect("codon is open");
            match vars(state, Lang::Zh).get("tint") {
                Some(Var::Words(tints)) => tints.clone(),
                other => panic!("`tint` is not a run of colours: {other:?}"),
            }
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

    #[test]
    fn numbers_drop_trailing_zeros() {
        assert_eq!(trimmed(6.0), "6");
        assert_eq!(trimmed(32.5), "32.5");
        assert_eq!(trimmed(0.2), "0.2");
        assert_eq!(trimmed(174.2), "174.2");
        assert_eq!(trimmed(0.0), "0");
        assert_eq!(trimmed(100.0), "100");
    }
}
