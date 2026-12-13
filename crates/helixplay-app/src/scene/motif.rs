//! A shared motif: which window in each sequence lines up best.
//!
//! No recurrence and no pruning: the screen walks every combination of windows
//! in odometer order, scores the profile each one forms, and keeps the best.
//! The clock is that walk, one combination per step, because seeing the score
//! climb and then stop is the lesson — brute force works here only because the
//! numbers are tiny, and the number of combinations is what lecture 8 spends a
//! tree pruning.
//!
//! **The picture and the words are files.** `figure.hxs` owns the sequence
//! rows, the profile table, the bars under it and the score line; the two
//! `copy.*.txt` files own every sentence, which stage says it, and the handout.
//! What is left here is one tick's arithmetic: which window each sequence has
//! open, what the profile counts, and where the score stands.

use helixlang::{Record, Var, Vars, record};
use helixplay_core::motif::{BASES, MotifTrace};

use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// This screen's copy and figure directory, `assets/scenes/motif/`.
const DIR: &str = "motif";

/// Sequences over a table over a shelf of bars: one picture, no footer band.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Motif, Category::Multiple, PAGE);

/// The shared-motif search.
pub struct Motif;

/// The open specimen and its run.
pub type State = Story<Motif>;

impl Model for Motif {
    type Trace = MotifTrace;
    type Example = helixplay_core::motif::Example;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Motif;
    /// Every mark is `assets/scenes/motif/figure.hxs`.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Motif));
    /// The score line is one run that exists only once a combination is on
    /// screen: the opening tick has no score, so the list is the walk's.
    const POOL: Pool = Pool::Grows;
    /// Two states a second: one more combination scored is a scan, not a slide.
    const SPEED: f32 = 2.0;

    runs!(|example| example.trace(), |trace| trace.timeline_len());

    /// The stage the script is in: the question, one combination at a time, and
    /// the answer — which says whether the last column fell short.
    fn stage(trace: &MotifTrace, tick: usize) -> Option<&'static str> {
        if tick == 0 {
            return Some("ask");
        }
        if trace.is_final(tick) {
            let full = trace.rows().len() * trace.length();
            let score = trace.index_at(tick).map_or(0, |index| trace.score(index));
            return Some(if score < full {
                "answer.short"
            } else {
                "answer.full"
            });
        }
        Some("walk")
    }

    /// One tick's facts: the sequences and their window flags, the profile
    /// table, the bars' heights, and the numbers the sentences spell.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let tick = tick.min(trace.timeline_len() - 1);
        let index = trace.index_at(tick);
        let starts = index.map(|index| trace.starts(index)).unwrap_or_default();
        let profile = index.map(|index| trace.profile(index));
        let sequences = trace.rows().len();
        let width = trace.rows().first().map_or(0, Vec::len);
        let length = trace.length();
        let settled = trace.is_final(tick);
        let current = index.map_or(0, |index| trace.score(index));
        let best = trace.best_by(tick).map_or(0, |index| trace.score(index));

        // The shape of the screen: rows of letters, a window per row, a table
        // of four base rows over the motif's width.
        scene_figure::num(vars, "sequences", sequences as f64);
        scene_figure::num(vars, "width", width as f64);
        scene_figure::num(vars, "windows", trace.windows() as f64);
        scene_figure::num(vars, "motif_w", length as f64);
        scene_figure::num(vars, "n_bases", BASES.len() as f64);
        scene_figure::num(vars, "combos", trace.count() as f64);
        scene_figure::num(vars, "full", (sequences * length) as f64);
        scene_figure::num(vars, "current", current as f64);
        scene_figure::num(vars, "best", best as f64);
        // The score line's number, under the hole the copy file spells.
        scene_figure::num(vars, "score", current as f64);

        // The sequence cells: one window is open in each row, and on the last
        // tick those windows are the ones the search chose.
        let mut cells = Vec::with_capacity(sequences * width);
        for (row, sequence) in trace.rows().iter().enumerate() {
            let start = starts.get(row).copied();
            for (slot, base) in sequence.iter().enumerate() {
                let inside =
                    start.is_some_and(|start| slot >= start && slot < start + length);
                cells.push(record([
                    ("row", Var::Num(row as f64)),
                    ("slot", Var::Num(slot as f64)),
                    ("letter", Var::Text((*base as char).to_string())),
                    ("inside", scene_figure::flag(inside)),
                    ("champion", scene_figure::flag(settled && inside)),
                ]));
            }
        }
        vars.insert("cells".to_owned(), Var::Records(cells));

        // The row names and the profile's column numbers, both one-based.
        let seqrows: Vec<Record> = (0..sequences)
            .map(|row| {
                record([
                    ("row", Var::Num(row as f64)),
                    ("num", Var::Num((row + 1) as f64)),
                ])
            })
            .collect();
        vars.insert("seqrows".to_owned(), Var::Records(seqrows));

        let headers: Vec<Record> = (0..length)
            .map(|column| {
                record([
                    ("column", Var::Num(column as f64)),
                    ("num", Var::Num((column + 1) as f64)),
                ])
            })
            .collect();
        vars.insert("headers".to_owned(), Var::Records(headers));

        let bases: Vec<Record> = BASES
            .iter()
            .enumerate()
            .map(|(base, letter)| {
                record([
                    ("base", Var::Num(base as f64)),
                    ("letter", Var::Text((*letter as char).to_string())),
                ])
            })
            .collect();
        vars.insert("bases".to_owned(), Var::Records(bases));

        // The profile: a count per base per position, and whether it is that
        // column's largest — the count the score is the sum of.
        let mut table = Vec::with_capacity(BASES.len() * length);
        for base in 0..BASES.len() {
            for column in 0..length {
                let counts = profile.as_ref().and_then(|rows| rows.get(column));
                let count = counts.and_then(|row| row.get(base)).copied().unwrap_or(0);
                let top = counts.is_some_and(|row| {
                    count > 0 && row.iter().copied().max() == Some(count)
                });
                table.push(record([
                    ("column", Var::Num(column as f64)),
                    ("base", Var::Num(base as f64)),
                    ("count", Var::Num(count as f64)),
                    ("top", scene_figure::flag(top)),
                ]));
            }
        }
        vars.insert("profile".to_owned(), Var::Records(table));

        // One bar per column: the largest count in that column, which the
        // figure measures against the number of sequences.
        let bars: Vec<Record> = (0..length)
            .map(|column| {
                let tallest = profile
                    .as_ref()
                    .and_then(|rows| rows.get(column))
                    .map_or(0, |row| row.iter().copied().max().unwrap_or(0));
                record([
                    ("column", Var::Num(column as f64)),
                    ("tallest", Var::Num(tallest as f64)),
                ])
            })
            .collect();
        vars.insert("bars".to_owned(), Var::Records(bars));

        // The score line is one record, and the opening tick has none: a blank
        // line is a missing row, not an empty string.
        let scores: Vec<Record> = index
            .map(|index| {
                vec![record([
                    ("score", Var::Num(trace.score(index) as f64)),
                    (
                        "champion",
                        scene_figure::flag(settled && trace.best() == index),
                    ),
                ])]
            })
            .unwrap_or_default();
        vars.insert("scores".to_owned(), Var::Records(scores));

        // The starts as the narration says them: the list's two templates are
        // the copy file's, so the separator is not this file's.
        if index.is_some() {
            let list = copy::chain_of(
                DIR,
                "starts",
                "start",
                lang,
                starts.iter().map(|start| Var::Num(*start as f64)),
                vars,
            );
            scene_figure::text(vars, "starts", &list);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::cli::Options;
    use crate::figure_check::{audit, labels_of, number_of, rows_of, vars_at};
    use crate::scene::Driver;

    fn state() -> State {
        State::new(&Options::default())
    }

    /// The shell's claims: every tick lands in a stage the file has a line
    /// for, and the drawing compiles.
    #[test]
    fn the_shell_holds() {
        audit::<Motif>();
    }

    /// The bars are the per-column maxima, so they add up to the score the last
    /// tick prints.
    #[test]
    fn the_bars_add_up_to_the_score() {
        for id in ["motif-clean", "motif-noisy"] {
            let mut story = state();
            assert!(story.select_example(id));
            let last = story.timeline_len() - 1;
            let vars = vars_at(&story, last);
            let profile = rows_of(&vars, "profile");
            let mut sum = 0.0;
            for column in 0..story.trace.length() {
                let tallest = profile
                    .iter()
                    .filter(|row| number_of(row, "column") == column as f64)
                    .map(|row| number_of(row, "count"))
                    .fold(0.0_f64, f64::max);
                sum += tallest;
            }
            assert_eq!(sum, number_of(&vars, "score"), "{id}");
        }
    }

    /// The last tick marks exactly the windows the search chose: one run of `l`
    /// cells per sequence, starting where the trace says.
    #[test]
    fn the_last_tick_marks_the_best_windows() {
        let mut story = state();
        assert!(story.select_example("motif-clean"));
        let last = story.timeline_len() - 1;
        let vars = vars_at(&story, last);
        let cells = rows_of(&vars, "cells");
        let marked = cells
            .iter()
            .filter(|cell| number_of(cell, "champion") > 0.0)
            .count();
        assert_eq!(marked, story.trace.rows().len() * story.trace.length());
        for (row, _) in story.trace.rows().iter().enumerate() {
            let start = story.trace.starts(story.trace.best())[row];
            let mut slots: Vec<u32> = cells
                .iter()
                .filter(|cell| {
                    number_of(cell, "row") == row as f64
                        && number_of(cell, "champion") > 0.0
                })
                .map(|cell| number_of(cell, "slot") as u32)
                .collect();
            slots.sort_unstable();
            let want: Vec<u32> = (start..start + story.trace.length())
                .map(|slot| slot as u32)
                .collect();
            assert_eq!(slots, want, "row {row}");
        }
    }

    /// The opening tick asks, the walk ticks say one combination, and the answer
    /// splits on whether the best score filled the table.
    #[test]
    fn the_stages_follow_the_walk() {
        let clean = State::at(0);
        let last = clean.trace.timeline_len() - 1;
        assert_eq!(Motif::stage(&clean.trace, 0), Some("ask"));
        assert_eq!(Motif::stage(&clean.trace, last), Some("answer.full"));
        for tick in 1..last {
            assert_eq!(
                Motif::stage(&clean.trace, tick),
                Some("walk"),
                "tick {tick}"
            );
        }

        let noisy = State::at(1);
        assert_eq!(
            Motif::stage(&noisy.trace, noisy.trace.timeline_len() - 1),
            Some("answer.short")
        );
    }

    /// Four rows on every tick in both languages, and none of them blank.
    #[test]
    fn the_panel_reports_four_rows() {
        let story = state();
        for tick in 0..story.timeline_len() {
            for lang in [Lang::Zh, Lang::En] {
                let rows = story.stats(tick, lang);
                assert_eq!(rows.len(), 4, "tick {tick} in {lang:?}");
                assert!(rows.iter().all(|row| !row.trim().is_empty()), "{rows:?}");
            }
        }
    }

    /// The picture changes with the tick and with the specimen: another window
    /// marks another run of cells, and the noisy example's score line differs.
    #[test]
    fn the_picture_changes_with_the_tick_and_the_specimen() {
        let clean = State::at(0);
        let last = clean.trace.timeline_len() - 1;
        let first = Motif::still(&clean, 0, Lang::Zh);
        let walked = Motif::still(&clean, last, Lang::Zh);
        assert_ne!(labels_of(&first), labels_of(&walked));

        let noisy = State::at(1);
        let other = Motif::still(&noisy, noisy.trace.timeline_len() - 1, Lang::Zh);
        assert_ne!(labels_of(&walked), labels_of(&other));
    }

    /// Both specimens are the core's: their ids are the command line's, their
    /// runs are the search's, and `E` cycles through the two.
    #[test]
    fn both_specimens_are_selectable() {
        let mut story = state();
        assert_eq!(story.example().id, "motif-clean");
        assert!(story.select_example("motif-noisy"));
        assert_eq!(story.trace.best_score(), 11);
        assert!(!story.select_example("nope"));
        story.next_example();
        assert_eq!(story.example().id, "motif-clean");
    }
}
