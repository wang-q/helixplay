//! Netting: a comparison is a tree, not an answer.
//!
//! `chain` ends with one chain - an ordered set of blocks. A genome comparison
//! ends with thousands of them, all partly disagreeing about the same stretch,
//! and the question changes from "can these blocks be chained" to "who explains
//! this part of the reference". The answer is a tree: sort by score, let the
//! best chain take its span, and whatever it leaves free - either side of it,
//! or between its own blocks - becomes the space the next chain may land in.
//! Every landing is one level deeper than the space it used.
//!
//! So coverage is not a switch between aligned and unaligned; it is a depth.
//! The same stretch of reference can be explained by three different sources,
//! one nested in the next. And a chain that finds no space is turned away, which
//! is a normal outcome: a net records what could be placed, not what was offered.
//!
//! The picture, the page's slots, the axis and the three rows, the chips at the
//! bottom and every word — down to the specimen's own question — are in
//! `assets/scenes/net/`. What is left here is the one thing only this screen
//! knows: what one attempt came to — which chains are on the glass, at what
//! depth, and which were turned away.

use bevy::prelude::*;
use helixplay_core::net::{self, Block, Chain, NetTrace, Space, Step};
use helixsvg::{Record, Var, Vars, record};

use crate::copy;
use crate::ink;
use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};
use crate::theme;

/// This screen's copy and figure directory, `assets/scenes/net/`.
const DIR: &str = "net";

/// One picture: the axis, its fills and the queue it came from. The closing
/// line is the narration, which the HUD draws outside the frame.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(
    DIR,
    Scene::Net,
    Category::Pairwise,
    PAGE,
    &["net", "chainnet", "ucsc", "hierarchy", "intron"],
);

/// Narrowest a placed chain needs to be before its name is printed: a shorter
/// bar would push its own label into its neighbour's.
const LABEL_MIN_WIDTH: f32 = 54.0;

/// Fill of a chip nobody has tried yet.
const CHIP_IDLE: Color = Color::srgba(0.12, 0.15, 0.21, 1.0);

/// What this screen offers and how it says it.
///
/// The walk itself — which example is open, its run, the rebuild after a switch —
/// belongs to [`Story`]; this type holds what is `net`'s own: the specimens and
/// the numbers each tick's sentences, panels and marks talk about.
pub struct Net;

/// The open specimen and its run.
pub type State = Story<Net>;

impl Model for Net {
    type Trace = NetTrace;
    type Example = net::Example;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Net;
    /// The whole screen is `assets/scenes/net/figure.hxs`, so nothing is painted
    /// here.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Net));
    /// Fills, bars, names and chips all arrive with the walk, so the pool's
    /// length is the design: a tick before a chain landed has one label fewer.
    const POOL: Pool = Pool::Grows;

    runs!(|example| net::trace(example), |trace| trace.timeline_len());

    /// Which case this attempt is in: placed (whose space, and what room it
    /// left) or turned away (how much room was left). The paragraphs themselves
    /// are `nar.<stage>` in the copy file.
    fn stage(trace: &NetTrace, tick: usize) -> Option<&'static str> {
        let last = trace.timeline_len() - 1;
        if tick == 0 {
            return Some("ask");
        }
        if tick >= last {
            return Some("close");
        }
        let step = &trace.steps()[tick - 1];
        if step.fill.is_none() {
            return Some(
                match widest_room(trace, tick - 1, trace.chain(step.chain)) {
                    Some(_) => "reject.room",
                    None => "reject.none",
                },
            );
        }
        let opened = step
            .space
            .and_then(|space| opener(trace, tick, space))
            .is_some();
        let tail = if step.inner.is_empty() {
            if step.left.is_some() || step.right.is_some() {
                "sides"
            } else {
                "full"
            }
        } else {
            "inner"
        };
        Some(match (opened, tail) {
            (true, "inner") => "place.open.inner",
            (true, "sides") => "place.open.sides",
            (true, _) => "place.open.full",
            (false, "inner") => "place.own.inner",
            (false, "sides") => "place.own.sides",
            (false, _) => "place.own.full",
        })
    }

    /// The run's numbers and lists, and the words its data picks.
    ///
    /// One bag for the whole screen, and the same bag the figure is compiled
    /// against: a `{score}` in a line of prose and a `$chips:label` in the queue
    /// are one sentence, written once.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let last = trace.timeline_len() - 1;
        let tick = tick.min(last);

        // What the panel counts, and how long the reference is.
        scene_figure::num(vars, "ref", f64::from(net::REF));
        scene_figure::num(vars, "covered", f64::from(trace.covered_at(tick)));
        scene_figure::num(vars, "levels", trace.levels_at(tick) as f64);
        scene_figure::num(vars, "placed", trace.placed_at(tick) as f64);
        scene_figure::num(vars, "turned", trace.rejects_at(tick) as f64);

        // The axis's ticks: every ten bases, the figure prints them itself.
        let ticks: Vec<Record> = (0..=net::REF / 10)
            .map(|index| record([("base", Var::Num(f64::from(index * 10)))]))
            .collect();
        vars.insert("ticks".to_owned(), Var::Records(ticks));

        // The three rows, and which of their tags has been reached.
        let reached = trace.levels_at(tick);
        let nests: Vec<Record> = (1..=3)
            .map(|level| {
                let ink = if level <= reached {
                    "text_secondary"
                } else {
                    "text_dim"
                };
                record([
                    ("level", Var::Num(level as f64)),
                    ("ink", Var::Word(ink.to_owned())),
                ])
            })
            .collect();
        vars.insert("nests".to_owned(), Var::Records(nests));

        // One record per placed chain, and one per block inside it. The label
        // sits over the widest block rather than over the span: over the span it
        // would fall in the gap the fill leaves in itself and read as that gap's
        // own name.
        let unit = unit_of(&story.plan);
        let fills_at = trace.fills_at(tick);
        let mut fills = Vec::with_capacity(fills_at.len());
        let mut blocks = Vec::new();
        for fill in &fills_at {
            let spec = trace.chain(fill.chain);
            let group = group_name(spec.group);
            let widest = fill
                .blocks
                .iter()
                .max_by_key(|block| block.t1 - block.t0)
                .copied()
                .unwrap_or(Block {
                    t0: fill.t0,
                    t1: fill.t1,
                });
            let wide = unit * (widest.t1 - widest.t0) as f32 >= LABEL_MIN_WIDTH;
            let label = if wide {
                bar_label(spec, lang)
            } else {
                String::new()
            };
            fills.push(record([
                ("level", Var::Num(fill.level as f64)),
                ("t0", Var::Num(f64::from(fill.t0))),
                ("t1", Var::Num(f64::from(fill.t1))),
                ("group", Var::Word(group.to_owned())),
                ("label", Var::Text(label)),
                ("lt0", Var::Num(f64::from(widest.t0))),
                ("lt1", Var::Num(f64::from(widest.t1))),
            ]));
            for block in &fill.blocks {
                blocks.push(record([
                    ("level", Var::Num(fill.level as f64)),
                    ("t0", Var::Num(f64::from(block.t0))),
                    ("t1", Var::Num(f64::from(block.t1))),
                    ("group", Var::Word(group.to_owned())),
                ]));
            }
        }
        vars.insert("fills".to_owned(), Var::Records(fills));
        vars.insert("blocks".to_owned(), Var::Records(blocks));

        // The chains that found no space, in the order they were tried.
        let mut rejects = Vec::new();
        for step in trace.steps().iter().take(tick) {
            if step.placed() {
                continue;
            }
            let spec = trace.chain(step.chain);
            rejects.push(record([
                ("id", Var::Text(spec.id.to_owned())),
                ("t0", Var::Num(f64::from(spec.t0))),
                ("t1", Var::Num(f64::from(spec.t1))),
            ]));
        }
        vars.insert("rejects".to_owned(), Var::Records(rejects));

        // The queue: one chip per chain, its colour saying where it stands —
        // being tried, turned away, placed, or still waiting.
        let mut chips = Vec::with_capacity(trace.chains().len());
        for (index, spec) in trace.chains().iter().enumerate() {
            let current = chip_is_next(trace, tick, index);
            let rejected = shown_reject(trace, tick, index);
            let placed = fills_at.iter().any(|fill| fill.chain == index);
            let tone = if current {
                theme::mix(theme::BG, theme::ACCENT, 0.62)
            } else if rejected {
                theme::mix(theme::BG, theme::MISS, 0.32)
            } else if placed {
                theme::mix(theme::BG, group_colour(spec.group), 0.34)
            } else {
                CHIP_IDLE
            };
            let text_tone = if current {
                theme::TEXT
            } else if rejected {
                theme::MISS
            } else {
                theme::TEXT_SECONDARY
            };
            chips.push(record([
                ("index", Var::Num(index as f64)),
                ("label", Var::Text(bar_label(spec, lang))),
                ("ink", Var::Word(ink::hex(tone))),
                ("text_ink", Var::Word(ink::hex(text_tone))),
            ]));
        }
        vars.insert("chips".to_owned(), Var::Records(chips));

        // The free runs, as one list. The word before it is `spaces` in the copy
        // file: the figure reads it and starts the list where it ends.
        scene_figure::text(vars, "spaces_list", &spaces_list(trace, tick, lang));

        // What this attempt's line says, in the bag the sentence reads.
        if tick > 0 && tick < last {
            facts_of_attempt(trace, tick, lang, vars);
        }
    }
}

/// One attempt's own numbers: the chain, where it landed, what it left.
fn facts_of_attempt(trace: &NetTrace, tick: usize, lang: Lang, vars: &mut Vars) {
    let last = trace.timeline_len() - 1;
    let tick = tick.clamp(1, last - 1);
    let step = &trace.steps()[tick - 1];
    let spec = trace.chain(step.chain);
    scene_figure::num(vars, "tick", tick as f64);
    scene_figure::text(vars, "id", spec.id);
    scene_figure::text(vars, "group", &spec.group.to_string());
    scene_figure::num(vars, "score", f64::from(spec.score));

    let Some(fill) = &step.fill else {
        scene_figure::text(vars, "need", &span_line(spec.t0, spec.t1, lang));
        if let Some(width) = widest_room(trace, tick - 1, spec) {
            scene_figure::num(vars, "width", f64::from(width));
        }
        return;
    };

    scene_figure::num(vars, "level", fill.level as f64);
    // The row a fill's own gaps are one below it — a different number from the
    // row it landed on, so a different name (§198).
    scene_figure::num(vars, "next", (fill.level + 1) as f64);
    let space = step.space.expect("a placed step keeps its space");
    scene_figure::text(vars, "span", &span_line(space.t0, space.t1, lang));
    if let Some(at) = opener(trace, tick, space) {
        scene_figure::num(vars, "opener", at as f64);
    }
    if !step.inner.is_empty() {
        scene_figure::text(vars, "gaps", &gaps_line(&step.inner, lang));
    }
}

/// Which earlier attempt opened `space`, counted from 1.
fn opener(trace: &NetTrace, tick: usize, space: Space) -> Option<usize> {
    trace
        .steps()
        .iter()
        .take(tick.saturating_sub(1))
        .position(|step| {
            step.inner.contains(&space)
                || step.left == Some(space)
                || step.right == Some(space)
        })
        .map(|at| at + 1)
}

/// The widest free run that touches the span `chain` wanted.
fn widest_room(trace: &NetTrace, spaces_at: usize, chain: &Chain) -> Option<u32> {
    trace
        .spaces_at(spaces_at)
        .iter()
        .filter(|space| space.t0 < chain.t1 && chain.t0 < space.t1)
        .map(|space| space.width())
        .max()
}

/// True while `index` is the chip the replay is working on; before the queue
/// starts, that is the first one, so the opening frame says who goes first.
fn chip_is_next(trace: &NetTrace, tick: usize, index: usize) -> bool {
    match tick {
        0 => index == 0,
        _ => index + 1 == tick.min(trace.steps().len()),
    }
}

/// True once `chain` has been tried and turned away by `tick`.
fn shown_reject(trace: &NetTrace, tick: usize, chain: usize) -> bool {
    trace
        .steps()
        .iter()
        .take(tick.min(trace.steps().len()))
        .any(|step: &Step| step.chain == chain && !step.placed())
}

/// Pixels per reference base: the picture's own shape, read back so a name that
/// would not fit its bar can be left off. The shape is `figure.hxs`'s; this is
/// the one place the screen has to know how wide a base is.
fn unit_of(frame: &Frame) -> f32 {
    let left = frame.left() + 76.0;
    (frame.main.max.x - left).max(320.0) / net::REF as f32
}

/// The colour a chain from `group` is drawn in.
fn group_colour(group: char) -> Color {
    match group {
        'A' => theme::GROUP_NONPOLAR,
        'B' => theme::GROUP_POLAR,
        _ => theme::GROUP_BASIC,
    }
}

/// The same colour, as the figure language names it.
fn group_name(group: char) -> &'static str {
    match group {
        'A' => "group_nonpolar",
        'B' => "group_polar",
        _ => "group_basic",
    }
}

/// A bag holding one stretch's two ends, for the templates that print them.
fn span_bag(t0: u32, t1: u32) -> Vars {
    record([
        ("from", Var::Num(f64::from(t0))),
        ("to", Var::Num(f64::from(t1))),
    ])
}

/// `12..15`, the way the copy file writes a stretch.
fn span_line(t0: u32, t1: u32, lang: Lang) -> String {
    copy::say(DIR, "span.first", lang, &span_bag(t0, t1))
}

/// Several stretches in one sentence, separated the way the copy file says.
fn gaps_line(gaps: &[Space], lang: Lang) -> String {
    let mut line = String::new();
    for (index, gap) in gaps.iter().enumerate() {
        let key = if index == 0 {
            "span.first"
        } else {
            "span.next"
        };
        line.push_str(&copy::say(DIR, key, lang, &span_bag(gap.t0, gap.t1)));
    }
    line
}

/// The free runs still open, as the list that follows the word `spaces`.
fn spaces_list(trace: &NetTrace, tick: usize, lang: Lang) -> String {
    let spaces = trace.spaces_at(tick);
    if spaces.is_empty() {
        return copy::say(DIR, "spaces.none", lang, &Vars::new());
    }
    let mut list = String::new();
    for (index, space) in spaces.iter().enumerate() {
        let key = if index == 0 {
            "space.first"
        } else {
            "space.next"
        };
        list.push_str(&copy::say(DIR, key, lang, &span_bag(space.t0, space.t1)));
    }
    list
}

/// A placed chain's own line: `A1 860`, the same in both languages.
fn bar_label(chain: &Chain, lang: Lang) -> String {
    copy::say(
        DIR,
        "bar.label",
        lang,
        &record([
            ("id", Var::Text(chain.id.to_owned())),
            ("score", Var::Num(f64::from(chain.score))),
        ]),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::figure_check::{number_of, text_of};

    use helixplay_core::net::EXAMPLES;

    use crate::scene::{Driver, Phase};

    /// The shell's claims: every tick lands in a stage the file has a line for,
    /// and the drawing compiles.
    #[test]
    fn the_shell_holds() {
        crate::figure_check::audit::<Net>();
    }

    /// The screen opens before anything has been tried: every chip is idle, no
    /// bar is on the glass, and the whole reference is free.
    #[test]
    fn the_screen_opens_with_nothing_placed() {
        let state = State::at(0);
        let vars = Net::vars(&state, 0, Lang::En);
        assert_eq!(number_of(&vars, "placed"), 0.0);
        assert_eq!(number_of(&vars, "turned"), 0.0);
        assert_eq!(number_of(&vars, "covered"), 0.0);
        assert!(text_of(&vars, "spaces_list").contains(".."));
    }

    /// The first chain takes level one; a later one lands in the room it left
    /// and reaches a level of its own.
    #[test]
    fn the_later_chain_lands_in_the_space_the_first_left() {
        let state = State::at(0);
        let vars = Net::vars(&state, 3, Lang::Zh);
        let Some(Var::Records(fills)) = vars.get("fills") else {
            panic!("the fills did not reach the bag");
        };
        assert_eq!(fills.len(), 3, "{fills:?}");
        let levels: Vec<f64> = fills
            .iter()
            .map(|fill| match fill.get("level") {
                Some(Var::Num(level)) => *level,
                other => panic!("a fill without a level: {other:?}"),
            })
            .collect();
        // The first two take whole spaces of the root; the third lands in the
        // gap the second left inside itself, one level deeper.
        assert_eq!(levels, vec![1.0, 1.0, 2.0], "{levels:?}");
        assert_eq!(number_of(&vars, "levels"), 2.0);
    }

    /// The turned-away chain says what it wanted and that it did not fit.
    #[test]
    fn the_turned_away_chain_says_how_much_room_was_left() {
        let state = State::at(0);
        let last = state.trace.timeline_len() - 1;
        let vars = Net::vars(&state, last - 1, Lang::Zh);
        assert!(text_of(&vars, "need").contains(".."));
        assert_eq!(number_of(&vars, "turned"), 1.0);
        let stage = Net::stage(&state.trace, last - 1).expect("a stage");
        assert!(stage.starts_with("reject."), "{stage}");
    }

    /// The closing line tallies what got in, and the tally is the run's.
    #[test]
    fn the_closing_line_tallies_what_got_in() {
        let state = State::at(0);
        let last = state.trace.timeline_len() - 1;
        let vars = Net::vars(&state, last, Lang::Zh);
        assert_eq!(
            number_of(&vars, "placed"),
            state.trace.placed_at(last) as f64
        );
        assert_eq!(
            number_of(&vars, "turned"),
            state.trace.rejects_at(last) as f64
        );
        assert!(state.trace.placed_at(last) > 0);
    }

    /// The one-level example never goes deeper than its first row.
    #[test]
    fn the_flat_example_keeps_one_level() {
        let state = State::at(1);
        let last = state.trace.timeline_len() - 1;
        assert_eq!(number_of(&Net::vars(&state, last, Lang::Zh), "levels"), 1.0);
        assert!(EXAMPLES[1].chains.len() >= 3);
    }

    /// Every attempt is in a stage the copy file has a line for, and the phases
    /// are one: the whole screen is the net being built.
    #[test]
    fn every_attempt_is_nested() {
        let state = State::at(0);
        for tick in 0..state.trace.timeline_len() {
            assert_eq!(state.phase(tick), Phase::Nest);
            assert!(Net::stage(&state.trace, tick).is_some());
        }
    }
}
