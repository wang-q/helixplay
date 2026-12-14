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

use helixlang::{Figure, P, Var, Vars};
use helixplay_core::codon::{Base, Codon, Group, codon_count, spans};

use crate::Opening;
use crate::copy;
use crate::layout::{Frame, Slot, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{Knob, Meta};
use crate::scene_figure;
use crate::scene_story::{Model, Pool, Story, runs};

/// Which of the two drawings is on screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    /// Skeletal formula, black on transparent. Needs the paper plate.
    #[default]
    Skeletal,
    /// Space-filling model, light on black. Reads on the glass as it is.
    Model,
}

/// The choice belongs to the scene that shows the drawing, so it lives on the
/// codon state rather than in a resource of its own: `--figure` and the bar's
/// button write the same field.
impl Style {
    /// The other drawing, for the bar's button.
    pub fn other(self) -> Style {
        match self {
            Style::Skeletal => Style::Model,
            Style::Model => Style::Skeletal,
        }
    }
}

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
pub static META: Meta = Meta::of(DIR, crate::scene::Category::GeneticCode, PAGE);

/// Bar knob: which structure drawing the card carries.
const FIGURE: Phrase = Phrase::asset(DIR, "figure");
/// The skeletal formula.
const SKELETAL: Phrase = Phrase::asset(DIR, "skeletal");
/// The space-filling model.
const MODEL: Phrase = Phrase::asset(DIR, "model");

/// The screen: its specimens are the sixty-four triplets, and its run is the
/// one it is reading.
///
/// There is no walk here — the wheel is a lookup table, and looking a triplet up
/// is not four steps — so this screen's `Trace` is a `Reading`: which codon is
/// under the cursor and which structure drawing the card carries. `Story` owns
/// the specimen index, the window and the rebuild; what is left here is the
/// wheel's geometry and the data the picture is painted from.
pub struct CodonWheel;

/// The open reading and its run.
pub type State = Story<CodonWheel>;

/// What the screen is reading, and how the card draws it.
///
/// The codon doubles as the run: `Model::trace` copies the specimen into this,
/// a click replaces it, and every tick's picture is a function of it. `style`
/// travels with it rather than with the plan because the plan is cut from the
/// window on every build — state that has to survive a rebuild cannot live
/// there.
#[derive(Clone, Copy, Debug)]
pub struct Reading {
    /// The triplet the wheel is reading.
    pub codon: Codon,
    /// Skeletal formula or space-filling model.
    pub style: Style,
}

/// The wheel, measured for one window.
///
/// `frame` is the page the figure reads its slots from; `wheel` is the geometry
/// a click is tested against. The four bands' edges are not computed here — the
/// figure owns them and [`Model::absorb`] takes them back out of the compiled
/// page, so the hit test and the wedges cannot disagree (`LESSONS.md` §184).
pub struct Plan {
    /// The page the wheel was measured against.
    pub frame: Frame,
    /// Centre, radius, and the bands once the figure has been compiled.
    pub wheel: Wheel,
}

impl Model for CodonWheel {
    type Trace = Reading;
    type Example = Codon;
    type Plan = Plan;

    const ID: &'static str = "codon";
    const FIGURE: Option<&'static str> = Some(DIR);
    /// One list of words for the whole timeline: the pool is read by position.
    const POOL: Pool = Pool::Same;

    runs!(
        |example| Reading {
            codon: *example,
            style: Style::Skeletal,
        },
        |_trace| 1
    );

    /// The wheel, measured from the page: the one plan on these nineteen
    /// screens that is not the page itself.
    fn plan(frame: &Frame, _example: &Codon, _trace: &Reading) -> Plan {
        Plan {
            frame: *frame,
            wheel: Wheel::compute(frame),
        }
    }

    /// Which of the three sentences the spoken line is.
    ///
    /// The line is one shape with three endings — a plain reading, a start, a
    /// stop — so the ending is the case and the sentence table is the script's
    /// (`nar.plain` / `nar.start` / `nar.stop`). All three are one phase: the
    /// reader is looking up a codon either way.
    fn stage(trace: &Reading, _tick: usize) -> Option<&'static str> {
        let acid = trace.codon.amino();
        Some(match (acid.is_stop(), acid.is_start()) {
            (true, _) => "read.stop",
            (false, true) => "read.start",
            (false, false) => "read.plain",
        })
    }

    fn facts(story: &Story<Self>, _tick: usize, lang: Lang, vars: &mut Vars) {
        let codon = story.trace.codon;
        let wheel = story.plan.wheel;
        fill(vars, codon, lang);

        scene_figure::num(vars, "cx", f64::from(wheel.center.x));
        scene_figure::num(vars, "cy", f64::from(wheel.center.y));
        scene_figure::num(vars, "radius", f64::from(wheel.radius));

        // How many slots each ring has. The number is one — `Wheel::slots`
        // answers `hit` with it, so a point on the wheel lands in a slot that
        // exists — and the file divides a turn by it instead of writing
        // `360 / 4` beside it. A ring that grew a slot would otherwise keep its
        // old angles and quietly put its labels between the blocks.
        for ring in 0..RINGS {
            scene_figure::num(vars, &format!("slot{ring}"), Wheel::slots(ring) as f64);
        }

        // One colour column and one letter column per ring, because the file
        // paints and letters each ring with its own statement. A block travels
        // as its own hue and as whether the reading has reached it: how far a
        // lit block is lifted towards white and an unread one sunk towards the
        // background is the drawing's business (`figure.hxs`'s two `mix`es),
        // not a colour this file picks.
        let mut owns: [Vec<String>; RINGS] = Default::default();
        let mut letters: [Vec<String>; RINGS] = Default::default();
        let mut lits: [Vec<f32>; RINGS] = Default::default();
        // The amino-acid band is the one ring whose hue has three steps: a
        // family sits on step `index % 3` of its group's colour, and the figure
        // mixes it (`mix( $own3, lift, $step3 * 0.12 )`). The base rings have
        // one hue each, so they carry no step at all.
        let mut steps = Vec::new();
        let mut span_start = Vec::new();
        let mut span_len = Vec::new();
        for (ring, slot, len) in wedges() {
            let lit = is_lit(ring, slot, len, codon);
            owns[ring].push(own_name(ring, slot).to_owned());
            letters[ring].push(label_text(ring, slot));
            lits[ring].push(if lit { 1.0 } else { 0.0 });
            if ring == RINGS - 1 {
                steps.push(own_step(ring, slot));
                span_start.push(slot as f32);
                span_len.push(len as f32);
            }
        }
        for ring in 0..RINGS {
            vars.insert(format!("own{ring}"), Var::Words(owns[ring].clone()));
            vars.insert(format!("label{ring}"), Var::Texts(letters[ring].clone()));
            vars.insert(format!("lit{ring}"), Var::Nums(lits[ring].clone()));
        }
        vars.insert("step3".to_owned(), Var::Nums(steps));
        vars.insert("span_start".to_owned(), Var::Nums(span_start));
        vars.insert("span_len".to_owned(), Var::Nums(span_len));

        // The key's five rows travel as one table: a row's hue, and the two
        // copy-file keys that name it. The classes and the order they are
        // listed in are the core's list; the words are the file's, and the
        // drawing reads them (`$lines[$key:name]`, `$key:mark`) — so this file
        // never spells a class name, and a sixth class would arrive as a sixth
        // row. The letter inside a swatch is the second channel, not decoration:
        // under deuteranopia the gold, acidic and stop swatches collapse into
        // one olive, the very pair the lighter shade was meant to separate.
        //
        // How far a swatch is mixed towards the background is the figure's
        // (`mix( $key:own, bg, 0.35 )`), lighter than an unread wedge so the two
        // reds stay apart; what travels is the class's own hue. The key's own
        // title is `$copy:family` in the figure.
        let key: Vec<helixlang::Record> = Group::ALL
            .into_iter()
            .map(|group| {
                helixlang::record([
                    (
                        "own",
                        Var::Word(crate::scene_figure::group_name(group).to_owned()),
                    ),
                    ("name", Var::Word(copy::key_of("family", group.key()))),
                    ("mark", Var::Word(copy::key_of("mark", group.key()))),
                ])
            })
            .collect();
        vars.insert("key".to_owned(), Var::Records(key));

        // A sentence inside a sentence: the three rings are read in one order,
        // so `rings` is filled first and handed in as a hole.
        let rings = copy::say(DIR, "rings", lang, vars);
        scene_figure::text(vars, "rings", &rings);
    }

    /// The specimen is named by a sentence, not a word: `AUG Met`.
    fn example_name(story: &Story<Self>, lang: Lang) -> String {
        let mut vars = Vars::new();
        fill(&mut vars, story.trace.codon, lang);
        copy::say(DIR, "example", lang, &vars)
    }

    fn page(plan: &Plan) -> Option<&Frame> {
        Some(&plan.frame)
    }

    fn knobs(story: &Story<Self>, lang: Lang) -> Vec<Knob> {
        let value = match story.trace.style {
            Style::Skeletal => SKELETAL.get(lang),
            Style::Model => MODEL.get(lang),
        };
        vec![Knob::new(FIGURE, value)]
    }

    fn turn(story: &mut Story<Self>, index: usize) {
        if index == 0 {
            story.trace.style = story.trace.style.other();
        }
    }

    /// A click changes one base of the reading, or takes the whole triplet off
    /// the amino-acid band; either way the specimen index follows, so the
    /// caption counts the codon the wheel now shows.
    fn click(story: &mut Story<Self>, point: P) -> bool {
        let Some(codon) = pick(&story.plan.wheel, story.trace.codon, point) else {
            return false;
        };
        story.trace.codon = codon;
        story.index = codon.index();
        true
    }

    /// The four bands' edges, back out of the page that was just compiled.
    fn absorb(plan: &mut Plan, _tick: usize, figure: &Figure) {
        plan.wheel.read(figure);
    }

    /// The wheel opens on the reading start, and on the drawing `--figure`
    /// names.
    ///
    /// `AUG` is not the first triplet in wheel order (that is `UUU`) — it is
    /// where translation begins, and it is the one the course opens on. A
    /// specimen given with `--example` is resolved after this, by `Story`, so
    /// only the default is set here.
    fn open(story: &mut Story<Self>, options: &Opening) {
        let opening = Codon::parse("AUG").expect("AUG is a codon");
        story.index = opening.index();
        story.trace = Self::trace(&Codon::ALL[story.index]);
        story.trace.style = match options.figure.as_deref() {
            Some("3d") => Style::Model,
            Some("2d") | None => Style::Skeletal,
            Some(other) => {
                eprintln!(
                    "warning: unknown figure '{other}'; drawing the skeletal formula"
                );
                Style::Skeletal
            }
        };
    }
}

/// Every word and number this screen's sentences fill in, for one codon.
///
/// One bag serves the card, the spoken line and the caption, so a number is
/// spelled once. A stop codon has no residue, so the seven measurements arrive
/// as the copy file's dash rather than as a shorter list: the panel keeps its
/// twelve rows and only the values change.
fn fill(vars: &mut Vars, codon: Codon, lang: Lang) {
    let acid = codon.amino();
    scene_figure::text(vars, "codon", &codon.rna());
    scene_figure::text(vars, "triplet", acid.triplet());
    scene_figure::text(
        vars,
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
        scene_figure::text(vars, name, &base.letter().to_string());
    }
    // The class's name is the copy file's, looked up by the class's own key:
    // the card and the colour key read the same line, and neither keeps a copy
    // of the five words.
    scene_figure::text(
        vars,
        "family",
        copy::case(DIR, "family", acid.group().key(), lang),
    );
    scene_figure::num(vars, "count", codon_count(acid) as f64);

    let dash = copy::lookup(DIR, "blank", lang).expect("the copy files carry a dash");
    // 五样测量值交数，印法（两位、去尾零、整数不带点）是句子洞的 `:plain`
    // 说的（LESSONS §181）。没有卡片时八格都是那个破折号——"这个氨基酸
    // 没有侧链数据"是一句话，不是一个零。
    match acid.details() {
        Some(card) => {
            scene_figure::text(
                vars,
                "side",
                copy::case(DIR, "side", card.side_chain.key(), lang),
            );
            scene_figure::text(vars, "formula", card.formula);
            scene_figure::num(vars, "weight", f64::from(card.weight));
            scene_figure::num(vars, "pi", f64::from(card.isoelectric));
            scene_figure::num(vars, "polarity", f64::from(card.polarity));
            scene_figure::num(vars, "volume", f64::from(card.volume));
            scene_figure::num(vars, "composition", f64::from(card.composition));
            scene_figure::text(
                vars,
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
                scene_figure::text(vars, name, dash);
            }
        }
    }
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

// How far a swatch, a lit wedge and an unread one are mixed towards the
// background is `assets/scenes/codon/figure.hxs`: three `mix`es beside the
// shapes they shade. The key is shaded lighter than an unread wedge (0.35
// against 0.70) because acidic and stop differ only in lightness, and shading
// a swatch as far down as an unread wedge would make the two reds one red.

/// Geometry of the wheel for the current window.
#[derive(Clone, Copy, Debug)]
pub struct Wheel {
    /// Centre of the rings.
    pub center: P,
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
        Self::compute(&Frame::of(P::new(1600.0, 900.0), PAGE))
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
    pub fn hit(&self, point: P) -> Option<Hit> {
        let dx = point.x - self.center.x;
        let dy = point.y - self.center.y;
        let distance = (dx * dx + dy * dy).sqrt();
        // Every point of a band answers with the slot it is nearest, gaps
        // included: a reader aiming at a codon should not have to find the
        // middle of the block. A wheel nobody has read yet has no bands.
        let ring = self.edges.iter().position(|(inner, outer)| {
            *outer > 0.0 && distance >= *inner && distance <= *outer
        })?;
        let bearing = dx.atan2(dy).rem_euclid(TAU);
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
        None => panic!("`{name}` is not in the bag {}", scene_figure::path(DIR)),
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
///
/// The same three steps the shell takes: lay the plan out for this window,
/// compile one tick against its slots, and take the bands' edges back out of
/// the page.
fn state_at(size: P) -> State {
    let mut state = State::new(&Opening::default());
    state.window = size;
    state.rebuild();
    let figure =
        crate::scene_figure::compile(DIR, &CodonWheel::vars(&state, 0, Lang::Zh));
    state.plan.wheel.read(&figure);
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
fn labels(state: &State, lang: Lang) -> Vec<(String, P, f32, f32)> {
    let figure = crate::scene_figure::compile(DIR, &CodonWheel::vars(state, 0, lang));
    figure
        .items
        .iter()
        .filter_map(|item| match item {
            helixlang::Item::Text {
                pos,
                text,
                size,
                rotate,
                face: helixlang::Face::Mono,
                ..
            } => Some((
                text.clone(),
                P::new(
                    pos.x,
                    pos.y + helixlang::Face::Mono.half(crate::font::face()) * size,
                ),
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
    let (inner, outer) = state.plan.wheel.ring(ring);
    let figure =
        crate::scene_figure::compile(DIR, &CodonWheel::vars(state, 0, Lang::Zh));
    figure
        .items
        .iter()
        .filter_map(|item| match item {
            helixlang::Item::Wedge {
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
        state_at(P::new(1600.0, 900.0)).plan.wheel
    }

    /// The key's table has one row per side-chain class, and each row names its
    /// two words by a key the copy file has: `family.<class>`, `mark.<class>`.
    ///
    /// This file no longer holds those words — the drawing reads them
    /// (`$lines[$key:name]`) — so what is checked here is the handover: the
    /// table arrives, one row a class, and every key in it points at a line.
    #[test]
    fn the_key_table_names_every_class_once() {
        let state = state_at(P::new(1600.0, 900.0));
        for lang in [Lang::Zh, Lang::En] {
            let vars = CodonWheel::vars(&state, 0, lang);
            let Some(Var::Records(rows)) = vars.get("key") else {
                panic!("`key` is not a table: {:?}", vars.get("key"));
            };
            assert_eq!(rows.len(), Group::ALL.len(), "one row per class");
            let lines = copy::lines(DIR, lang);
            for (row, group) in rows.iter().zip(Group::ALL) {
                match row.get("own") {
                    Some(Var::Word(hue)) => assert!(
                        helixlang::palette::get(hue).is_some(),
                        "{group:?}: `{hue}` is not a palette name"
                    ),
                    other => panic!("{group:?} has no hue: {other:?}"),
                }
                for field in ["name", "mark"] {
                    let Some(Var::Word(key)) = row.get(field) else {
                        panic!("{group:?} has no `{field}`: {:?}", row.get(field));
                    };
                    let text = lines
                        .iter()
                        .find(|(line, _)| line == key)
                        .map(|(_, text)| *text)
                        .unwrap_or_else(|| panic!("`{key}` is not a line in {DIR}"));
                    assert!(!text.trim().is_empty(), "`{key}` is blank");
                }
            }
        }
    }

    /// And the drawing reads them: the five names and the five letters are on
    /// the page, in each language, with nothing handed over pre-assembled.
    #[test]
    fn the_key_prints_the_words_the_copy_file_keeps() {
        let state = state_at(P::new(1600.0, 900.0));
        for lang in [Lang::Zh, Lang::En] {
            let figure =
                crate::scene_figure::compile(DIR, &CodonWheel::vars(&state, 0, lang));
            let printed: Vec<&str> = figure
                .items
                .iter()
                .filter_map(|item| match item {
                    helixlang::Item::Text { text, .. } => Some(text.as_str()),
                    _ => None,
                })
                .collect();
            for group in Group::ALL {
                let name = copy::case(DIR, "family", group.key(), lang);
                assert!(
                    printed.contains(&name),
                    "{lang:?}: `{name}` is not on the page"
                );
                let mark = copy::lookup(DIR, &format!("mark.{}", group.key()), lang)
                    .expect("every class has a mark");
                assert!(
                    printed.contains(&mark),
                    "{lang:?}: `{mark}` is not on the page"
                );
            }
        }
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
            (P::new(1600.0, 900.0), -462.0, 73.0),
            (P::new(1000.0, 620.0), -322.0, 73.0),
        ] {
            let state = state_at(size);
            let frame = Frame::of(size, PAGE);
            let wheel = state.plan.wheel;
            let figure = crate::scene_figure::compile(
                DIR,
                &CodonWheel::vars(&state, 0, Lang::Zh),
            );
            let heading = figure
                .items
                .iter()
                .find_map(|item| match item {
                    helixlang::Item::Text { pos, text, .. }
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
                    helixlang::Item::Rect {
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
                    helixlang::Item::Rect { min, .. } => Some(min.y),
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
        let top = P::new(wheel.center.x, wheel.center.y + outer * 0.95);
        let hit = wheel.hit(top).expect("top of the first ring");
        assert_eq!(hit.ring, 0);
        assert_eq!(hit.slot, 0, "U is the first quarter, clockwise from 12");
    }

    #[test]
    fn bearings_grow_clockwise() {
        let wheel = wheel();
        // A quarter turn clockwise from 12 o'clock is 3 o'clock.
        let point = P::new(wheel.center.x + wheel.radius * 0.15, wheel.center.y);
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
                let point = P::new(
                    wheel.center.x + bearing.sin() * middle,
                    wheel.center.y + bearing.cos() * middle,
                );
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
        let far = P::new(wheel.center.x, wheel.center.y + wheel.radius * 0.99);
        assert_eq!(wheel.hit(far), None);
    }

    /// Every slot of the second ring is its own block, the blocks run round in
    /// order, and each pair leaves the gap that makes a codon read alone.
    #[test]
    fn wedges_never_overlap_and_cover_the_ring() {
        let state = state_at(P::new(1600.0, 900.0));
        let mut blocks = ring_wedges(&state, 1);
        assert_eq!(blocks.len(), Wheel::slots(1), "one block per slot");
        blocks.sort_by(|a, b| a.0.partial_cmp(&b.0).expect("angles are numbers"));
        // Bearings grow clockwise, the IR's angles grow counter-clockwise: a
        // block is still `from < to`, and its neighbour's `from` sits above.
        let mut previous = None;
        for (from, to) in blocks {
            assert!(
                from < to,
                "a block runs the way the ring is read: {from}..{to}"
            );
            if let Some(end) = previous {
                assert!(
                    end < from,
                    "blocks leave a gap: {end} does not stop at {from}"
                );
            }
            previous = Some(to);
        }
    }

    #[test]
    fn a_smaller_window_shrinks_the_wheel_without_clamping_to_nothing() {
        let big = Wheel::compute(&Frame::of(P::new(1600.0, 900.0), PAGE));
        let small = Wheel::compute(&Frame::of(P::new(1280.0, 720.0), PAGE));
        assert!(small.radius < big.radius);
        assert!(small.radius >= 110.0);
    }

    /// The type on a ring is the smaller of two limits — the band's height and
    /// the arc one slot can spare — and both are the file's arithmetic now.
    #[test]
    fn labels_shrink_with_the_ring() {
        let state = state_at(P::new(1600.0, 900.0));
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
        let state = state_at(P::new(1600.0, 900.0));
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
        let state = state_at(P::new(1600.0, 900.0));
        let wheel = state.plan.wheel;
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
        let dx = middle.x - wheel.center.x;
        let dy = middle.y - wheel.center.y;
        let radius = (dx * dx + dy * dy).sqrt();
        assert!((radius - (inner + outer) * 0.5).abs() < 0.01);
        assert!((dx / radius - bearing.sin()).abs() < 1e-3);
        assert!((dy / radius - bearing.cos()).abs() < 1e-3);
    }
}
/// Ring count: first base, second base, third base, amino acid.
pub const RINGS: usize = 4;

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

/// Codon the wheel would read if the reader clicked at `point`.
///
/// Clicking a base ring changes only that base, so the other two stay where the
/// reader put them; clicking the amino-acid band takes the whole triplet.
pub fn pick(wheel: &Wheel, current: Codon, point: P) -> Option<Codon> {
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

/// A wedge's own hue, as the figure names it.
///
/// Every hue this wheel paints is a palette name. The four bases have one each,
/// in `BASE_COLORS` order (U, C, A, G); a side-chain class has one per group, and
/// the step of its three is a number the figure mixes in.
fn own_name(ring: usize, slot: usize) -> &'static str {
    const BASE_TONES: [&str; 4] = ["base_u", "base_c", "base_a", "base_g"];
    match ring {
        0..=2 => BASE_TONES[slot % 4],
        _ => crate::scene_figure::group_name(Codon::from_index(slot).amino().group()),
    }
}

/// Which of its class's three steps a family sits on: `group_color`'s step.
fn own_step(ring: usize, slot: usize) -> f32 {
    if ring != RINGS - 1 {
        return 0.0;
    }
    (Codon::from_index(slot).amino().index() % 3) as f32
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
        state_at(P::new(1600.0, 900.0)).plan.wheel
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
        // A stop codon's class hue is the shared `miss` red, at its own step.
        assert_eq!(own_name(3, codon.index()), "miss");
        assert_eq!(own_step(3, codon.index()), (acid.index() % 3) as f32);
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
        let state = state_at(P::new(1600.0, 900.0));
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
        let state = state_at(P::new(1600.0, 900.0));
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
        let point = P::new(
            wheel.center.x + bearing.sin() * (inner + outer) * 0.5,
            wheel.center.y + bearing.cos() * (inner + outer) * 0.5,
        );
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
            let hue = helixlang::palette::get(own_name(ring, slot))
                .expect("every block's hue is a palette name");
            let alpha = hue.a;
            assert!(alpha > 0.0, "ring {ring} slot {slot} has no hue");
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

    use crate::Opening;
    use crate::figure_check::{number_of, text_of};
    use crate::scene::Catalog;

    /// The shell's claims: every tick lands in a stage the file has a line
    /// for, and the drawing compiles.
    #[test]
    fn the_shell_holds() {
        crate::figure_check::audit::<CodonWheel>();
    }

    /// The file has to compile against what the screen measures, and it has to
    /// carry every block the wheel has — a missing run would draw a ring with a
    /// slice taken out of it and nothing would say so.
    #[test]
    fn the_whole_wheel_is_a_figure_the_scene_can_fill() {
        let demo = demo("AUG");
        let state = demo.driver::<State>().expect("codon is open");
        for lang in [Lang::Zh, Lang::En] {
            let figure =
                crate::scene_figure::compile("codon", &CodonWheel::vars(state, 0, lang));
            // One layer: the wheel and its key share the glass.
            assert!(figure.splits.is_empty());
            let blocks = figure
                .items
                .iter()
                .filter(|item| matches!(item, helixlang::Item::Wedge { .. }))
                .count();
            assert_eq!(blocks, wedges().len(), "one block per wedge");
            let swatches = figure
                .items
                .iter()
                .filter(|item| matches!(item, helixlang::Item::Rect { .. }))
                .count();
            assert_eq!(
                swatches,
                Group::ALL.len(),
                "one swatch per side-chain class"
            );
            let words = figure
                .items
                .iter()
                .filter(|item| matches!(item, helixlang::Item::Text { .. }))
                .count();
            assert_eq!(
                words,
                Group::ALL.len() * 2 + 1 + wedges().len(),
                "the key's heading, marks and names, then one label per block"
            );
        }
    }

    /// The picture follows the codon: which blocks are lit is the run on screen.
    /// A fingerprint that missed the codon would leave the first triplet's
    /// highlight on the wheel for ever, and a still shot would look right.
    #[test]
    fn another_codon_lights_another_wheel() {
        // One lit column per ring, so the wheel's highlight is the four columns
        // read in order.
        let lit = |codon: &str| {
            let demo = demo(codon);
            let state = demo.driver::<State>().expect("codon is open");
            let vars = CodonWheel::vars(state, 0, Lang::Zh);
            (0..RINGS)
                .flat_map(|ring| match vars.get(&format!("lit{ring}")) {
                    Some(Var::Nums(lits)) => lits.clone(),
                    other => panic!("`lit{ring}` is not a run of numbers: {other:?}"),
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(lit("AUG").len(), wedges().len());
        assert_ne!(lit("AUG"), lit("UUU"));
        // The key does not depend on the codon; the wheel does.
        assert_eq!(lit("AUG").len(), lit("UAA").len());
    }

    fn demo(example: &str) -> Catalog {
        Catalog::new(&Opening {
            scene: Some("codon".to_owned()),
            example: Some(example.to_owned()),
            ..Default::default()
        })
    }

    /// The panel is the whole card: twelve rows, and the five measured values
    /// plus the codon count reach it as numbers. What the copy file prints them
    /// as is the copy file's business.
    #[test]
    fn the_panel_shows_the_whole_amino_acid_card() {
        let demo = demo("AUG");
        let lines = demo.stats(0, Lang::Zh);
        assert_eq!(lines.len(), 12);
        let state = demo.driver::<State>().expect("codon is open");
        let vars = CodonWheel::vars(state, 0, Lang::Zh);
        assert_eq!(text_of(&vars, "codon"), "AUG");
        assert_eq!(number_of(&vars, "count"), 1.0);
        // The card's measurements are `f32` in the core table, so they arrive
        // as that width rather than as the printed decimal.
        for (name, want) in [
            ("weight", 149.21),
            ("pi", 5.74),
            ("polarity", 5.7),
            ("volume", 105.0),
            ("composition", 0.0),
        ] {
            let got = number_of(&vars, name);
            assert!((got - want).abs() < 1e-3, "{name}: {got}");
        }
    }

    /// A stop codon has no side chain, so the five measured rows carry no
    /// number: the dash the panel prints is the file's word for that.
    #[test]
    fn stop_codons_have_no_card_numbers() {
        let demo = demo("UAA");
        let lines = demo.stats(0, Lang::En);
        assert_eq!(lines.len(), 12);
        let state = demo.driver::<State>().expect("codon is open");
        let vars = CodonWheel::vars(state, 0, Lang::En);
        assert_eq!(number_of(&vars, "count"), 3.0);
        for name in ["weight", "pi", "polarity", "volume", "composition"] {
            assert!(
                !matches!(vars.get(name), Some(Var::Num(_))),
                "{name} is a number on a stop codon"
            );
        }
    }

    /// The spoken line names the three rings in the order the codon reads
    /// them, inner to outer. The words are the copy file's; what the screen
    /// owns is which base sits on which ring, and that AUG is spoken of as a
    /// start.
    #[test]
    fn the_line_names_the_rings_in_the_order_the_codon_reads_them() {
        let demo = demo("AUG");
        let state = demo.driver::<State>().expect("codon is open");
        for tick in [0, 3] {
            let vars = CodonWheel::vars(state, tick, Lang::Zh);
            let rings = text_of(&vars, "rings");
            let at: Vec<usize> = ["A", "U", "G"]
                .iter()
                .map(|base| rings.find(base).expect("the line names every ring"))
                .collect();
            assert!(
                at.windows(2).all(|pair| pair[0] < pair[1]),
                "{rings}: the rings are out of reading order"
            );
            assert_eq!(CodonWheel::stage(&state.trace, tick), Some("read.start"));
        }
    }

    /// The bar's one button flips the drawing, and its word is the drawing the
    /// press would switch *to* — the button says what it will do.
    #[test]
    fn the_bar_button_flips_the_card_drawing() {
        let mut demo = demo("AUG");
        let before = demo.knobs(Lang::Zh);
        assert_eq!(before.len(), 1);
        assert!(before[0].live);
        assert_eq!(before[0].value, SKELETAL.get(Lang::Zh));
        demo.turn(0);
        let after = demo.knobs(Lang::Zh);
        assert_eq!(after[0].value, MODEL.get(Lang::Zh));
        assert_eq!(
            demo.driver::<State>().expect("codon is open").trace.style,
            Style::Model
        );
        demo.turn(0);
        assert_eq!(
            demo.driver::<State>().expect("codon is open").trace.style,
            Style::Skeletal
        );
    }

    /// `--figure 3d` opens on the model; the flag and the button write the same
    /// field.
    #[test]
    fn the_figure_flag_opens_on_the_model() {
        let demo = Catalog::new(&Opening {
            scene: Some("codon".to_owned()),
            figure: Some("3d".to_owned()),
            ..Default::default()
        });
        let state = demo.driver::<State>().expect("codon is open");
        assert_eq!(state.trace.style, Style::Model);
    }

    /// A click on the band takes the whole triplet, and the caption steps with
    /// it — the specimen index is not the wheel's business to keep in step on
    /// its own, so `Model::click` moves both.
    #[test]
    fn a_click_takes_the_triplet_and_the_caption_with_it() {
        let mut state = state_at(P::new(1600.0, 900.0));
        let wheel = state.plan.wheel;
        let (inner, outer) = wheel.ring(RINGS - 1);
        let bearing = 17.5 / Wheel::slots(RINGS - 1) as f32 * TAU;
        let point = P::new(
            wheel.center.x + bearing.sin() * (inner + outer) * 0.5,
            wheel.center.y + bearing.cos() * (inner + outer) * 0.5,
        );
        assert!(CodonWheel::click(&mut state, point), "on the band");
        assert_eq!(state.trace.codon, Codon::from_index(17));
        assert_eq!(state.index, 17, "the caption counts the codon shown");
        // The caption is built from this codon's own data: its triplet and the
        // residue's name travel into the sentence as holes.
        let codon = Codon::from_index(17);
        let caption = CodonWheel::example_name(&state, Lang::Zh);
        assert!(caption.starts_with(&codon.rna()), "{caption}");
        assert!(caption.contains(codon.amino().name_zh()), "{caption}");
        let english = CodonWheel::example_name(&state, Lang::En);
        assert!(english.starts_with(&codon.rna()), "{english}");
        assert!(english.contains(codon.amino().name_en()), "{english}");
        // A click in the hub is nobody's business.
        assert!(!CodonWheel::click(&mut state, wheel.center));
        assert_eq!(state.trace.codon, Codon::from_index(17));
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
