//! Restriction mapping from a partial digest: the one search tree in here.
//!
//! Every other scene fills a table or merges a tree, and the answer is waiting
//! in a corner. This one walks a search. A site is proposed, and either every
//! distance it owes is still in the multiset (so it stays) or one is missing (so
//! the branch dies and the walk backs out). The screen is built to make those
//! two moves visible: each owed distance is a bracket over the number line, and
//! the fragment chips underneath lose the lengths a bracket just consumed.
//!
//! **The drawing and the words are files** (2026-12-07). `figure.hxs` owns the
//! two ends of the number line, the chip pitch, the three horizontal bands and
//! the four text sizes; the two `copy.*.txt` files own every sentence, which
//! stage says it, and the verdict under the picture. What is left here is one
//! tick's arithmetic: which sites are on the strand, which lengths the bracket
//! still owes, and which chips have been struck off.

use helixplay_core::digest::{self, DigestTrace, StepKind};
use helixsvg::{Record, Var, Vars};

use crate::copy;
use crate::ink;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Story};
use crate::theme;

/// The strand in the wide slot, the verdicts under it.
const PAGE: Template = Template::FigureCaption;

/// Where this screen's words and its drawing live.
const DIR: &str = "digest";

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Digest,
    name: Phrase::asset(DIR, "name"),
    subtitle: Phrase::asset(DIR, "subtitle"),
    tagline: Phrase::asset(DIR, "tagline"),
    template: PAGE,
    category: Category::Mapping,
    aliases: &["digest", "partial", "mapping", "restriction"],
    // Empty: `handout.1`.. in the copy file, read by `Scene::handout`.
    handout: &[],
};

/// What this screen offers and how it says it.
///
/// The walk — which specimen is open and the rebuild after a switch — belongs to
/// [`Story`]. This type holds only what `digest` is: the search's own states,
/// the four verdicts, and the shape of the number line.
pub struct Digest;

/// The open specimen and its run.
pub type State = Story<Digest>;

impl Model for Digest {
    type Trace = DigestTrace;
    type Example = digest::DigestExample;
    type Plan = Frame;

    const SCENE: Scene = Scene::Digest;
    const TEMPLATE: Template = PAGE;
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Digest));
    const ASSETS: Option<&'static str> = Some(DIR);

    fn trace(example: &'static Self::Example) -> DigestTrace {
        example.trace()
    }

    /// The page is the plan: the drawing places itself from the slots, so what
    /// this screen would otherwise compute — where the line sits, how far apart
    /// the chips are — is the file's `let`.
    fn plan(frame: &Frame, _example: &Self::Example, _trace: &DigestTrace) -> Frame {
        *frame
    }

    fn timeline_len(trace: &DigestTrace) -> usize {
        trace.timeline_len()
    }

    /// Four moves, four stages: the walk is one act, but what it says depends on
    /// which move it just made.
    fn stage(trace: &DigestTrace, tick: usize) -> Option<&'static str> {
        Some(match trace.step_at(tick) {
            None => "open",
            Some(step) => match step.kind {
                StepKind::Place => "place",
                StepKind::Prune => "prune",
                StepKind::Accept => "accept",
                StepKind::Undo => "undo",
            },
        })
    }

    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let tick = clamp(trace, tick);
        let last = trace.timeline_len().saturating_sub(1);
        let step = trace.step_at(tick);
        let points = trace.points_at(tick);
        let remaining = trace.remaining_at(tick);

        // The strand's length, the fragment count and the site count it implies
        // are three numbers the picture lays itself out with.
        scene_figure::num(vars, "strand", f64::from(trace.width));
        scene_figure::num(vars, "chip_count", trace.fragments.len() as f64);
        scene_figure::num(vars, "sites", trace.site_count() as f64);

        // The card's readings.
        scene_figure::num(vars, "sites_now", points.len() as f64);
        scene_figure::num(vars, "sites_all", trace.site_count() as f64);
        scene_figure::num(vars, "pool", remaining.len() as f64);
        scene_figure::num(vars, "pruned", trace.pruned_at(tick) as f64);
        scene_figure::num(vars, "found", trace.found_at(tick) as f64);
        scene_figure::num(vars, "found_all", trace.solutions().len() as f64);

        // What this move was about, and what it was short of. Every sentence
        // reads the bag, so the names have to be there on every tick even when
        // no sentence of this stage uses them.
        let at = step.and_then(|step| step.at).unwrap_or(0);
        let unpaid = step.and_then(|step| step.unpaid);
        scene_figure::num(vars, "at", f64::from(at));
        scene_figure::num(
            vars,
            "missing",
            f64::from(unpaid.map_or(0, |one| one.distance)),
        );
        let point = match (step, unpaid) {
            (Some(step), Some(one)) => step.points[one.point],
            _ => 0,
        };
        scene_figure::num(vars, "point", f64::from(point));
        scene_figure::num(
            vars,
            "next",
            f64::from(remaining.last().copied().unwrap_or(0)),
        );

        // A list of lengths becomes one line here: the copy file has the two
        // templates (first item, every item after it) and this walks them, so
        // the comma and the spaces are the file's business (`LESSONS §181`).
        let taken = joined(
            lang,
            "taken",
            step.map(|step| &step.taken[..]).unwrap_or(&[]),
            vars,
        );
        let listed = joined(lang, "points", points, vars);
        scene_figure::text(vars, "taken", &taken);
        scene_figure::text(vars, "points", &listed);

        // The clause the last tick adds. Empty on every other tick: a zero-wide
        // run, so the line ends where it ended before.
        let tail = if tick == last {
            format!("   {}", copy::say(DIR, "nar.done", lang, &*vars))
        } else {
            String::new()
        };
        scene_figure::text(vars, "tail", &tail);

        // The verdict under the picture, then the state of the pool.
        let caption = match step {
            None => String::new(),
            Some(step) => copy::say(
                DIR,
                match step.kind {
                    StepKind::Place => "caption.place",
                    StepKind::Prune => "caption.prune",
                    StepKind::Accept => "caption.accept",
                    StepKind::Undo => "caption.undo",
                },
                lang,
                &*vars,
            ),
        };
        scene_figure::text(vars, "caption0", &caption);
        let pool = if remaining.is_empty() {
            copy::say(DIR, "caption.empty", lang, &*vars)
        } else {
            copy::say(DIR, "caption.remaining", lang, &*vars)
        };
        scene_figure::text(vars, "caption1", &pool);

        // What the move cost, one bracket per site already on the strand. The
        // two ink-and-dash pairs are split into two tables because a dash is a
        // literal in the statement, not a value: within one prune the distances
        // already paid are solid and the rest are dashed.
        let mut solid: Vec<Record> = Vec::new();
        let mut dashed: Vec<Record> = Vec::new();
        let mut bars: Vec<Record> = Vec::new();
        let moving = step.filter(|step| {
            matches!(
                step.kind,
                StepKind::Place | StepKind::Prune | StepKind::Undo
            )
        });
        if let Some(step) = moving {
            let stop = step.unpaid.map(|one| one.point);
            for (site_index, site) in points.iter().enumerate() {
                let distance = at.abs_diff(*site);
                if distance == 0 {
                    continue;
                }
                let (colour, is_dashed) = match (step.kind, stop) {
                    (StepKind::Prune, Some(stop)) if site_index == stop => {
                        (theme::MISS, true)
                    }
                    (StepKind::Prune, Some(stop)) if site_index > stop => {
                        (theme::GAP, true)
                    }
                    (StepKind::Undo, _) => (theme::GAP, true),
                    _ => (theme::ACCENT, false),
                };
                let mut bar = Record::new();
                bar.insert("from".to_owned(), Var::Num(f64::from(at)));
                bar.insert("to".to_owned(), Var::Num(f64::from(*site)));
                // The stack is compacted: a bracket that was not drawn at all
                // (a site at the candidate's own position) takes no rung.
                bar.insert("row".to_owned(), Var::Num(bars.len() as f64));
                bar.insert("value".to_owned(), Var::Num(f64::from(distance)));
                bar.insert("ink".to_owned(), Var::Word(ink::hex(colour)));
                if is_dashed {
                    dashed.push(bar.clone());
                } else {
                    solid.push(bar.clone());
                }
                bars.push(bar);
            }
        }
        vars.insert("solid".to_owned(), Var::Records(solid));
        vars.insert("dashed".to_owned(), Var::Records(dashed));
        vars.insert("bars".to_owned(), Var::Records(bars));

        // The sites: a foot on the line, a disc, and the number above it. The
        // one this move placed is the accent; the rest are the settled colour.
        let mut ticks = Vec::new();
        for site in points {
            let newest = step.map(|step| step.kind) == Some(StepKind::Place)
                && step.and_then(|step| step.at) == Some(*site);
            let mut record = Record::new();
            record.insert("at".to_owned(), Var::Num(f64::from(*site)));
            record.insert("value".to_owned(), Var::Num(f64::from(*site)));
            // Two inks: the mark is the settled colour, the number above it is
            // prose and sits one shade back until this move is the one that put
            // the site there.
            record.insert(
                "ink".to_owned(),
                Var::Word(ink::hex(if newest { theme::ACCENT } else { theme::MATCH })),
            );
            record.insert(
                "label_ink".to_owned(),
                Var::Word(ink::hex(if newest {
                    theme::ACCENT
                } else {
                    theme::TEXT_SECONDARY
                })),
            );
            ticks.push(record);
        }
        vars.insert("ticks".to_owned(), Var::Records(ticks));

        // The candidate, while it is not on the strand: dashed, so it never
        // reads as a site that is already part of the answer.
        let mut cand = Vec::new();
        if let Some(at) = step
            .and_then(|step| step.at)
            .filter(|at| !points.contains(at))
        {
            let colour = match step.map(|step| step.kind) {
                Some(StepKind::Prune) => theme::MISS,
                _ => theme::GAP,
            };
            let mut record = Record::new();
            record.insert("at".to_owned(), Var::Num(f64::from(at)));
            record.insert("value".to_owned(), Var::Num(f64::from(at)));
            record.insert("ink".to_owned(), Var::Word(ink::hex(colour)));
            cand.push(record);
        }
        vars.insert("cand".to_owned(), Var::Records(cand));

        // The multiset, as a fixed row of chips: a length that has been paid for
        // keeps its slot and loses its box, so the row never slides under the
        // reader. Duplicates are matched by count, which is why the strike-off
        // walks the multiset rather than testing membership.
        let mut spent = vec![false; trace.fragments.len()];
        let mut pool = remaining.to_vec();
        for (index, value) in trace.fragments.iter().enumerate() {
            match pool.iter().position(|left| left == value) {
                Some(found) => {
                    pool.remove(found);
                }
                None => spent[index] = true,
            }
        }
        // Lengths this move handed back (an undo) light up again; a placement
        // has already struck its chips off, and lights the same way.
        let mut given_back: Vec<u32> =
            step.map(|step| step.taken.clone()).unwrap_or_default();
        let mut chips = Vec::new();
        let mut boxes = Vec::new();
        for (index, value) in trace.fragments.iter().enumerate() {
            let lit = match given_back.iter().position(|taken| taken == value) {
                Some(found) => {
                    given_back.remove(found);
                    true
                }
                None => false,
            };
            let colour = if lit {
                theme::ACCENT
            } else if spent[index] {
                theme::TEXT_DIM
            } else {
                theme::TEXT_SECONDARY
            };
            let mut record = Record::new();
            record.insert("index".to_owned(), Var::Num(index as f64));
            record.insert("value".to_owned(), Var::Num(f64::from(*value)));
            record.insert("ink".to_owned(), Var::Word(ink::hex(colour)));
            chips.push(record);
            if !spent[index] {
                let mut slot = Record::new();
                slot.insert("index".to_owned(), Var::Num(index as f64));
                boxes.push(slot);
            }
        }
        vars.insert("chips".to_owned(), Var::Records(chips));
        vars.insert("boxes".to_owned(), Var::Records(boxes));

        // The length the multiset cannot pay, in an empty slot past the last
        // chip: the slot is the shape, the sentence above it is the word.
        let mut miss = Vec::new();
        if unpaid.is_some() {
            let mut record = Record::new();
            record.insert("index".to_owned(), Var::Num(trace.fragments.len() as f64));
            record.insert(
                "text".to_owned(),
                Var::Text(copy::say(DIR, "gap", lang, &*vars)),
            );
            miss.push(record);
        }
        vars.insert("miss".to_owned(), Var::Records(miss));
    }
}

/// Tick clamped to the run, so a shorter example cannot leave the replay past
/// its end after `E`.
fn clamp(trace: &DigestTrace, tick: usize) -> usize {
    tick.min(trace.timeline_len().saturating_sub(1))
}

/// A list of lengths as one line of prose, out of two templates in the file.
///
/// `first` writes the leading item, `rest` writes every item after it — comma,
/// space and all. An empty list is an empty line, which is what a tick with
/// nothing to say about its distances gets.
fn joined(lang: Lang, stem: &str, values: &[u32], vars: &mut Vars) -> String {
    let mut line = String::new();
    for (index, value) in values.iter().enumerate() {
        scene_figure::num(vars, "item", f64::from(*value));
        let key = if index == 0 {
            format!("{stem}.first")
        } else {
            format!("{stem}.rest")
        };
        line.push_str(&copy::say(DIR, &key, lang, &*vars));
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    use bevy::prelude::Vec2;
    use helixsvg::Item;

    use crate::cli::Options;
    use crate::figure_check;
    use crate::scene::Demo;
    use crate::scene_reel::Still;

    fn state(index: usize) -> State {
        let mut state = State::new(&Options::default());
        state.index = index;
        state.rebuild();
        state
    }

    fn demo() -> Demo {
        Demo::new(&Options {
            scene: Some("digest".to_owned()),
            ..Default::default()
        })
    }

    fn vars_at(state: &State, tick: usize) -> Vars {
        Digest::vars(state, tick, Lang::Zh)
    }

    fn records(vars: &Vars, name: &str) -> Vec<Record> {
        match vars.get(name) {
            Some(Var::Records(rows)) => rows.clone(),
            _ => panic!("the bag has no `{name}`"),
        }
    }

    fn number(record: &Record, key: &str) -> f64 {
        match record.get(key) {
            Some(Var::Num(value)) => *value,
            _ => panic!("record has no `{key}`"),
        }
    }

    fn word(record: &Record, key: &str) -> String {
        match record.get(key) {
            Some(Var::Word(value)) => value.clone(),
            Some(Var::Text(value)) => value.clone(),
            _ => panic!("record has no `{key}`"),
        }
    }

    fn stills(state: &State) -> Vec<Still> {
        (0..state.trace.timeline_len())
            .map(|tick| Still::of(scene_figure::compile(DIR, &vars_at(state, tick))))
            .collect()
    }

    /// The chips are a fixed row, and the missing slot is one past the end: the
    /// row therefore has to be measured with that slot in it rather than found
    /// to overflow on the tick that shows it.
    #[test]
    fn every_slot_of_the_chip_row_stays_on_the_page() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        for index in 0..digest::EXAMPLES.len() {
            let state = state(index);
            figure_check::marks_on_the_page(&stills(&state), &frame, 1.0);
        }
    }

    /// The two lines under the picture are the page's own footer baselines, not
    /// two lines the scene worked out for itself.
    #[test]
    fn the_verdict_and_the_pool_are_the_page_s_footer() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let state = state(0);
        let figure = scene_figure::compile(DIR, &vars_at(&state, 1));
        let mut lines = Vec::new();
        for item in &figure.items {
            if let Item::Text { pos, .. } = item
                && pos.x < frame.main.min.x + 70.0
            {
                lines.push(pos.y);
            }
        }
        assert!(
            lines.iter().any(|y| (y - frame.foot.strip).abs() < 0.01),
            "no line on the arithmetic baseline: {lines:?}"
        );
        assert!(
            lines.iter().any(|y| (y - frame.foot.note).abs() < 0.01),
            "no line on the note baseline: {lines:?}"
        );
    }

    /// A prune cuts the branch at the first length it cannot pay: the brackets
    /// before it were paid in accent, this one is the miss, and the ones after it
    /// were never reached. That is three tables' worth of ink in one tick.
    #[test]
    fn a_prune_splits_the_brackets_into_paid_dashed_and_unreached() {
        let state = state(1);
        let mut cuts = 0;
        for tick in 1..state.trace.timeline_len() {
            let Some(step) = state.trace.step_at(tick) else {
                continue;
            };
            if step.kind != StepKind::Prune {
                continue;
            }
            cuts += 1;
            let vars = vars_at(&state, tick);
            let solid = records(&vars, "solid");
            let dashed = records(&vars, "dashed");
            assert!(
                !dashed.is_empty(),
                "tick {tick}: a prune draws at least one dashed bracket"
            );
            // The first dashed bracket is the one the branch died on.
            let first = dashed
                .iter()
                .min_by(|a, b| number(a, "row").total_cmp(&number(b, "row")))
                .expect("a dashed bracket");
            assert_eq!(
                number(first, "value"),
                f64::from(step.unpaid.expect("a prune blames a length").distance)
            );
            // Its label is in the same table as the paid ones: the number does
            // not care which stroke draws it.
            assert_eq!(records(&vars, "bars").len(), solid.len() + dashed.len());
        }
        assert!(cuts > 0, "the twin example should cut a branch");
    }

    /// Striking off is by count, not by membership: the twin example's multiset
    /// has `2` and `3` twice each, so a chip loses its box only as often as the
    /// pool lost that length.
    #[test]
    fn a_repeated_length_keeps_one_box_per_remaining_copy() {
        let state = state(1);
        let vars = vars_at(&state, 0);
        let fragments = state.trace.fragments.clone();
        let remaining = state.trace.remaining_at(0).to_vec();
        assert_eq!(records(&vars, "boxes").len(), remaining.len());
        assert_eq!(records(&vars, "chips").len(), fragments.len());
        for value in [2u32, 3] {
            let left = remaining.iter().filter(|one| **one == value).count();
            let boxes = records(&vars, "boxes")
                .iter()
                .filter(|row| fragments[number(row, "index") as usize] == value)
                .count();
            assert_eq!(boxes, left, "length {value} kept the wrong number of boxes");
        }
    }

    /// A length in the multiset twice lights one chip, not two: the strike-off
    /// walks the multiset, so it consumes one match per copy.
    #[test]
    fn a_claim_lights_one_chip_per_copy() {
        let state = state(1);
        let mut checked = 0;
        for tick in 1..state.trace.timeline_len() {
            let Some(step) = state.trace.step_at(tick) else {
                continue;
            };
            if step.kind != StepKind::Undo || step.taken.is_empty() {
                continue;
            }
            let vars = vars_at(&state, tick);
            let lit = records(&vars, "chips")
                .iter()
                .filter(|row| word(row, "ink") == ink::hex(theme::ACCENT))
                .count();
            assert_eq!(lit, step.taken.len(), "tick {tick} lit the wrong count");
            checked += 1;
        }
        assert!(checked > 0, "the twin example undoes at least one site");
    }

    #[test]
    fn the_narration_opens_with_the_question_and_ends_on_every_branch() {
        let demo = demo();
        assert!(demo.narration(0, Lang::Zh).contains('？'));
        assert!(demo.narration(0, Lang::En).contains('?'));
        let last = demo.narration(demo.timeline_len() - 1, Lang::Zh);
        assert!(last.contains('组'), "{last}");
        assert!(
            demo.narration(demo.timeline_len() - 1, Lang::En)
                .contains("mirror")
        );
        // The closing clause is the last tick's alone.
        assert!(!demo.narration(1, Lang::Zh).contains('镜') || demo.timeline_len() == 2);
    }

    #[test]
    fn a_prune_names_the_site_it_could_not_reach() {
        let demo = demo();
        let Some(story) = demo.driver::<State>() else {
            panic!("the digest scene is not loaded");
        };
        let mut prunes = 0;
        for tick in 1..demo.timeline_len() {
            let Some(step) = story.trace.step_at(tick) else {
                continue;
            };
            if step.kind != StepKind::Prune {
                continue;
            }
            prunes += 1;
            let unpaid = step.unpaid.expect("a prune always blames a site");
            for lang in [Lang::Zh, Lang::En] {
                let line = demo.narration(tick, lang);
                assert!(
                    line.contains(&unpaid.distance.to_string()),
                    "{lang:?} lost the missing length: {line}"
                );
                let caption =
                    copy::say(DIR, "caption.prune", lang, &vars_at(story, tick));
                assert!(
                    caption.contains(&unpaid.distance.to_string()),
                    "{lang:?} caption lost it: {caption}"
                );
            }
        }
        assert!(prunes > 0, "the first example should cut a branch");
    }

    #[test]
    fn the_stat_panel_holds_a_full_block() {
        let demo = demo();
        for tick in [0, demo.timeline_len() / 2, demo.timeline_len() - 1] {
            let stats = demo.stats(tick, Lang::Zh);
            assert!(!stats.is_empty());
            assert!(
                stats.len() <= crate::hud::STAT_LINES,
                "{} rows do not fit the panel",
                stats.len()
            );
            assert!(stats.iter().all(|row| !row.trim().is_empty()));
        }
    }

    #[test]
    fn the_search_opens_on_the_two_ends() {
        let state = state(0);
        let points = state.trace.points_at(0);
        assert_eq!(points.len(), 2, "tick 0 should be the strand's two ends");
        assert_eq!(points[0], 0);
        assert_eq!(*points.last().unwrap(), state.trace.width);
        // And the opening tick draws two ticks, no brackets and no candidate.
        let vars = vars_at(&state, 0);
        assert_eq!(records(&vars, "ticks").len(), 2);
        assert!(records(&vars, "solid").is_empty());
        assert!(records(&vars, "cand").is_empty());
    }

    /// Every tick of every specimen, in both languages, compiles: a `$copy:` or
    /// `$say:` name written wrong stops in the test rather than on the screen.
    #[test]
    fn every_tick_of_every_specimen_compiles() {
        for index in 0..digest::EXAMPLES.len() {
            let state = state(index);
            for tick in 0..state.trace.timeline_len() {
                for lang in [Lang::Zh, Lang::En] {
                    let vars = Digest::vars(&state, tick, lang);
                    let figure = scene_figure::compile(DIR, &vars);
                    assert!(!figure.items.is_empty(), "{index}/{tick}/{lang:?}");
                    let stats = Digest::stats(&state, tick, lang);
                    assert_eq!(stats.len(), 5, "{index}/{tick}/{lang:?}: {stats:?}");
                    assert!(!Digest::narration(&state, tick, lang).is_empty());
                }
            }
        }
    }
}
