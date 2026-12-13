//! A permutation test: twelve numbers, two groups, and the question of whether
//! the gap between them is a finding or an artefact of how they were split.
//!
//! The top left is the data exactly as it came off the bench. Below it, a strip:
//! each mark is one re-dealing of the twelve labels and the gap it produced,
//! with a bar under it counting the draws that landed on the same gap. The real
//! split sits off to the right as a line. How many marks reach it is `k`, and
//! the whole screen is about what goes under `k`.
//!
//! **The drawing and the words are files** (2026-12-14). `figure.hxs` owns the
//! table's columns, the strip's axis and the ledger's row pitch; the two
//! `copy.*.txt` files own every sentence and which stage says it. What is left
//! here is one tick's arithmetic: the two rows, one record per draw, one per
//! histogram bin, and the numbers the sentences read. The denominator is
//! `B + 1`, not `B`: the split you started with is one of the outcomes too.

use std::collections::BTreeMap;

use helixlang::{Record, Var, Vars, record};
use helixplay_core::permutation::{self, DRAWS, GROUP, Stage, TOTAL};

use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// The value table and its strip are one column; the ledger is the other one.
const PAGE: Template = Template::TableSidebar;

/// Where this screen's words and its drawing live.
const DIR: &str = "permutation";

/// How wide the strip's axis runs, either side of zero.
const GAP_MAX: i32 = 48;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Permutation, Category::Probability, PAGE);

/// What this screen offers and how it says it.
///
/// The walk — which dataset is open, its run, its plan, the rebuild after a
/// switch — belongs to [`Story`]. This type holds only what is `permutation`'s
/// own: the two rows, the draws, and the stage each tick belongs to.
pub struct Permutation;

/// The open specimen and its run.
pub type State = Story<Permutation>;

impl Model for Permutation {
    type Trace = permutation::Trace;
    type Example = &'static permutation::Example;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Permutation;
    const FIGURE: Option<(&'static str, ViewMarker)> =
        Some((DIR, ViewMarker::Permutation));
    /// Four ticks a second: a screen whose table only gains a mark.
    const SPEED: f32 = 4.0;
    /// Every text run is on the page from the first frame: the ledger's three
    /// p values are blanked by size, not by leaving a slot out.
    const POOL: Pool = Pool::Same;

    runs!(|example| permutation::trace(example), |trace| trace
        .timeline_len());

    /// The four acts, and the case the draw falls in: a re-dealing either
    /// reaches the observed gap or it does not, and the narration says which.
    /// Both cases are the same phase — the reader is still watching draws.
    fn stage(trace: &permutation::Trace, tick: usize) -> Option<&'static str> {
        Some(match trace.stage(tick) {
            Stage::Ask => "ask",
            Stage::Shuffle => {
                let value = trace.step(tick).value.abs();
                if value >= trace.example.observed().abs() {
                    "shuffle.reach"
                } else {
                    "shuffle.miss"
                }
            }
            Stage::Count => "count",
            Stage::Report => "report",
        })
    }

    /// One tick's facts: the two rows of the table, one record per draw, one
    /// per gap a draw has landed on, and the numbers the sentences read.
    fn facts(story: &Story<Self>, tick: usize, _lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let example = trace.example;
        let step = trace.step(tick);
        let stage = trace.stage(tick);
        let counted = matches!(stage, Stage::Count | Stage::Report);
        let report = matches!(stage, Stage::Report);
        let target = example.observed().abs();

        // The value table: one record per group, six values and the running
        // sum. The two rows are the data, not two parallel columns.
        let mut values = Vec::with_capacity(2);
        for slice in example.values.chunks(GROUP) {
            let mut row = Record::new();
            for (slot, value) in slice.iter().enumerate() {
                row.insert(format!("v{}", slot + 1), Var::Num(f64::from(*value)));
            }
            row.insert("sum".to_owned(), Var::Num(slice.iter().sum::<i32>() as f64));
            values.push(row);
        }
        vars.insert("values".to_owned(), Var::Records(values));

        // One record per re-dealing. `level` counts the earlier draws on the
        // same gap, so the figure can stack them; the cap is the figure's.
        let mut seen: BTreeMap<i32, usize> = BTreeMap::new();
        let mut draws = Vec::with_capacity(DRAWS);
        for (index, &value) in trace.drawn().iter().enumerate() {
            let level = *seen.get(&value).unwrap_or(&0);
            seen.insert(value, level + 1);
            draws.push(record([
                ("value", Var::Num(f64::from(value))),
                ("level", Var::Num(level as f64)),
                ("shown", scene_figure::flag(index < step.taken)),
                ("current", scene_figure::flag(step.draw == Some(index))),
                ("reached", scene_figure::flag(value.abs() >= target)),
            ]));
        }
        vars.insert("draws".to_owned(), Var::Records(draws));

        // The histogram: one record per gap a draw has actually landed on, so
        // a bar grows as its gap is drawn again. The gaps not yet seen are not
        // rows with zero height — they are not rows.
        let mut bins: BTreeMap<i32, (usize, usize)> = BTreeMap::new();
        for (index, &value) in trace.drawn().iter().enumerate() {
            if index >= step.taken {
                continue;
            }
            let entry = bins.entry(value).or_insert((0, 0));
            entry.0 += 1;
            if value.abs() >= target {
                entry.1 += 1;
            }
        }
        let current = step.draw.map(|draw| trace.value_of(draw));
        let bins: Vec<Record> = bins
            .iter()
            .map(|(&value, &(lit, reached))| {
                record([
                    ("value", Var::Num(f64::from(value))),
                    ("lit", Var::Num(lit as f64)),
                    ("reached", Var::Num(reached as f64)),
                    ("current", scene_figure::flag(current == Some(value))),
                ])
            })
            .collect();
        vars.insert("bins".to_owned(), Var::Records(bins));

        // The numbers. A p value is thousandths in the core; the bag carries
        // the value itself and the statement that prints it says how many
        // places.
        scene_figure::num(vars, "total", TOTAL as f64);
        scene_figure::num(vars, "rounds", DRAWS as f64);
        scene_figure::num(vars, "taken", step.taken as f64);
        scene_figure::num(vars, "reaching", step.reaching as f64);
        scene_figure::num(vars, "first", f64::from(example.sum_first()));
        scene_figure::num(vars, "second", f64::from(example.sum_second()));
        scene_figure::num(vars, "observed", f64::from(example.observed()));
        scene_figure::num(vars, "gap", f64::from(step.value));
        scene_figure::num(
            vars,
            "index",
            f64::from(step.draw.map_or(0, |draw| draw as u32 + 1)),
        );
        scene_figure::num(vars, "axis_min", -f64::from(GAP_MAX));
        scene_figure::num(vars, "axis_max", f64::from(GAP_MAX));
        scene_figure::num(vars, "naive", trace.naive(tick) as f64 / 1000.0);
        scene_figure::num(vars, "exact", trace.exact(tick) as f64 / 1000.0);
        scene_figure::num(vars, "enough", trace.enumerated() as f64 / 1000.0);
        scene_figure::num(vars, "floor", trace.floor() as f64 / 1000.0);
        let (splits, split_reach) = trace.splits();
        scene_figure::num(vars, "splits", f64::from(splits));
        scene_figure::num(vars, "split_reach", f64::from(split_reach));

        // Which of two sentences the footer says; the drawing prints the one
        // this word names, and the flags decide whether it is shown yet.
        scene_figure::word(
            vars,
            "note_key",
            if step.reaching == 0 {
                "note.none"
            } else {
                "note.some"
            },
        );
        scene_figure::word(
            vars,
            "closing_key",
            if step.reaching == 0 {
                "closing.none"
            } else {
                "closing.many"
            },
        );
        vars.insert(
            "started".to_owned(),
            scene_figure::flag(!matches!(stage, Stage::Ask)),
        );
        vars.insert("counted".to_owned(), scene_figure::flag(counted));
        vars.insert("report".to_owned(), scene_figure::flag(report));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::figure_check::{labels_of, number_of, rects_of, rows_of, vars_at};
    use crate::scene::{Driver, Phase};

    fn number(vars: &Vars, name: &str) -> f64 {
        match vars.get(name) {
            Some(Var::Num(value)) => *value,
            other => panic!("`{name}` is {other:?}, not a number"),
        }
    }

    #[test]
    fn the_table_is_two_rows_of_six_with_their_sums() {
        let story = Story::<Permutation>::at(0);
        let vars = vars_at(&story, 0);
        let rows = rows_of(&vars, "values");
        assert_eq!(rows.len(), 2);
        for (index, row) in rows.iter().enumerate() {
            for slot in 1..=GROUP {
                assert!(row.contains_key(&format!("v{slot}")), "row {index}");
            }
        }
        assert_eq!(number_of(&rows[0], "v1"), 12.0);
        assert_eq!(number_of(&rows[0], "v6"), 18.0);
        assert_eq!(number_of(&rows[0], "sum"), 92.0);
        assert_eq!(number_of(&rows[1], "v1"), 19.0);
        assert_eq!(number_of(&rows[1], "v6"), 27.0);
        assert_eq!(number_of(&rows[1], "sum"), 137.0);
    }

    #[test]
    fn the_observed_gap_is_the_difference_of_the_sums() {
        let story = Story::<Permutation>::at(0);
        let vars = vars_at(&story, 0);
        assert_eq!(number(&vars, "observed"), 45.0);
    }

    #[test]
    fn one_mark_per_draw_lands_only_when_its_tick_comes() {
        let story = Story::<Permutation>::at(0);
        let first = vars_at(&story, 0);
        assert!(
            rows_of(&first, "draws")
                .iter()
                .all(|draw| number_of(draw, "shown") == 0.0)
        );
        assert!(rows_of(&first, "bins").is_empty());

        let last = story.timeline_len() - 1;
        let vars = vars_at(&story, last);
        let draws = rows_of(&vars, "draws");
        assert_eq!(draws.len(), DRAWS);
        assert!(draws.iter().all(|draw| number_of(draw, "shown") == 1.0));
        let lit: f64 = rows_of(&vars, "bins")
            .iter()
            .map(|bin| number_of(bin, "lit"))
            .sum();
        assert_eq!(lit, DRAWS as f64);
    }

    #[test]
    fn the_plus_one_is_the_whole_answer_when_nothing_was_drawn() {
        let story = Story::<Permutation>::at(0);
        let last = story.timeline_len() - 1;
        let vars = vars_at(&story, last);
        assert_eq!(number(&vars, "naive"), 0.0);
        assert!((number(&vars, "exact") - 0.04).abs() < 1e-12);
        assert!((number(&vars, "enough") - 0.002).abs() < 1e-12);
        assert_eq!(number(&vars, "rounds"), DRAWS as f64);
    }

    #[test]
    fn the_exact_p_is_the_plus_one_over_the_plus_one() {
        let story = Story::<Permutation>::at(1);
        let last = story.timeline_len() - 1;
        let vars = vars_at(&story, last);
        let reaching = number(&vars, "reaching");
        let naive = (reaching * 1000.0 / DRAWS as f64).round() / 1000.0;
        let exact = ((reaching + 1.0) * 1000.0 / (DRAWS as f64 + 1.0)).round() / 1000.0;
        assert_eq!(number(&vars, "naive"), naive);
        assert_eq!(number(&vars, "exact"), exact);
    }

    #[test]
    fn no_p_value_is_shown_before_the_count() {
        let story = Story::<Permutation>::at(0);
        for tick in 0..=DRAWS {
            let vars = vars_at(&story, tick);
            assert_eq!(number(&vars, "counted"), 0.0, "tick {tick}");
        }
        let counted = vars_at(&story, DRAWS + 1);
        assert_eq!(number(&counted, "counted"), 1.0);
    }

    #[test]
    fn the_stages_follow_the_acts_and_fold_into_the_old_phases() {
        let story = Story::<Permutation>::at(0);
        let trace = &story.trace;
        assert_eq!(Permutation::stage(trace, 0), Some("ask"));
        assert_eq!(Permutation::stage(trace, 1), Some("shuffle.miss"));
        assert_eq!(Permutation::stage(trace, DRAWS + 1), Some("count"));
        assert_eq!(Permutation::stage(trace, DRAWS + 2), Some("report"));
        assert_eq!(story.phase(0), Phase::Test);
        assert_eq!(story.phase(1), Phase::Draw);
        assert_eq!(story.phase(DRAWS + 1), Phase::Seen);
        assert_eq!(story.phase(DRAWS + 2), Phase::Test);
    }

    #[test]
    fn every_tick_says_four_statistics_rows() {
        let story = Story::<Permutation>::at(0);
        for tick in 0..story.timeline_len() {
            let rows = Permutation::stats(&story, tick, Lang::Zh);
            assert_eq!(rows.len(), 4, "tick {tick}");
            assert!(rows.iter().all(|row| !row.trim().is_empty()), "tick {tick}");
        }
    }

    #[test]
    fn the_distribution_grows_one_bar_at_a_time() {
        let story = Story::<Permutation>::at(0);
        let empty = Permutation::still(&story, 0, Lang::Zh);
        let first = Permutation::still(&story, 1, Lang::Zh);
        assert!(rects_of(&empty).is_empty());
        assert_eq!(rects_of(&first).len(), 1);
    }

    #[test]
    fn the_picture_changes_with_the_tick_and_the_specimen() {
        let story = Story::<Permutation>::at(1);
        let first = labels_of(&Permutation::still(&story, 0, Lang::Zh));
        let last = labels_of(&Permutation::still(
            &story,
            story.timeline_len() - 1,
            Lang::Zh,
        ));
        assert_ne!(first, last);

        let other = Story::<Permutation>::at(0);
        let other_first = labels_of(&Permutation::still(&other, 0, Lang::Zh));
        assert_ne!(first, other_first);
    }

    #[test]
    fn the_shell_checks_the_page_and_its_words() {
        crate::figure_check::audit::<Permutation>();
    }
}
