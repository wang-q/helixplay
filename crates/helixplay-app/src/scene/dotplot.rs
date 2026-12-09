//! Seed and extend: the dot matrix behind a database search.
//!
//! The screen never fills a table. One sequence runs down, the other across,
//! and a dot marks every place a short exact match starts. The dots that share
//! a diagonal are one similar stretch; the diagonals long enough to bother with
//! are extended past a couple of mismatches, and that is the answer a full
//! alignment would have taken far longer to reach.
//!
//! The drawing is `assets/scenes/dotplot/figure.hxs`: the grid's pitch, the two
//! axes, the line under the matrix, and the six inks a cell can take. What is
//! here is what a tick knows — which of the six each cell is, the bases on the
//! axes, and which of the five stages the tick falls in. The seed length is a
//! reading rather than a sample, so it survives `E` ([`Model::retrace`]).

use helixlang::{Var, Vars};
use helixplay_core::dotplot::{DotTrace, EXAMPLES, Example, MIN_SPAN, Params, Stage};

use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{Category, Knob, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// This screen's copy directory, `assets/scenes/dotplot/`.
const DIR: &str = "dotplot";

/// One matrix with its two axes, and one line under it: a stage.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::DotPlot, Category::Pairwise, PAGE);

/// Bar knob: the seed length.
const SEED_LABEL: Phrase = Phrase::asset(DIR, "knob.seed");

/// What this screen offers and how it says it.
pub struct DotPlot;

/// The open specimen and its run.
pub type State = Story<DotPlot>;

/// What one cell is showing at one tick.
///
/// Six cases, and they are not a lattice: a dot that survived the filter and a
/// dot that did not are the same seed two stages apart, while the pair colours
/// are about agreement rather than length. The figure gets the cases as flags.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Look {
    /// Nothing has landed here.
    Empty,
    /// A seed, before the filter ran.
    Dot,
    /// A seed on a run long enough to extend.
    Kept,
    /// A seed on a run the filter dropped.
    Dropped,
    /// A base of a high-scoring pair, and whether the two agree.
    Pair { agree: bool, best: bool },
}

impl Model for DotPlot {
    type Trace = DotTrace;
    type Example = Example;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::DotPlot;
    /// This screen's own picture: a matrix, not a table with headers.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::DotPlot));

    /// A label is indexed by position, so the list may not change length: every
    /// tick carries one cell record per cell of the matrix.
    const POOL: Pool = Pool::Same;

    /// One stage is one diagonal being swept: half a second each is a scan.
    const SPEED: f32 = 2.0;

    /// The dot plot has two specimens of its own.
    fn examples() -> &'static [Self::Example] {
        &EXAMPLES
    }

    runs!(|example| example.trace(Params::default()), |trace| trace
        .timeline_len());

    /// The seed length is a reading, not a sample: a reader who raised it keeps
    /// it when `E` brings the next pair up.
    fn retrace(example: &'static Self::Example, previous: &Self::Trace) -> Self::Trace {
        example.trace(Params { k: previous.k() })
    }

    /// Which of the five steps this tick is in. The script's own words, so the
    /// file says what each one prints.
    fn stage(trace: &DotTrace, tick: usize) -> Option<&'static str> {
        Some(match trace.stage_at(tick) {
            Stage::Ask => "ask",
            Stage::Scan(_) => "scan",
            Stage::Filter => "filter",
            Stage::Extend(_) => "extend",
            Stage::Verdict => "verdict",
        })
    }

    /// The panel's five rows and the one cell matrix, plus the words the scan
    /// sentence quotes.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let last = DotPlot::timeline_len(trace).saturating_sub(1);
        let tick = tick.min(last);

        let rows = trace.query().len();
        let cols = trace.target().len();
        // Rows that can start a seed: the last `k - 1` cannot.
        let scan_rows = rows.saturating_sub(trace.k()) + 1;

        scene_figure::num(vars, "rows", rows as f64);
        scene_figure::num(vars, "cols", cols as f64);
        scene_figure::num(vars, "cells", trace.cells() as f64);
        scene_figure::num(vars, "k", trace.k() as f64);
        scene_figure::num(vars, "seeds", trace.seeds().len() as f64);
        scene_figure::num(vars, "runs", trace.runs().len() as f64);
        scene_figure::num(vars, "kept", trace.kept().len() as f64);
        scene_figure::num(
            vars,
            "dropped",
            (trace.runs().len() - trace.kept().len()) as f64,
        );
        scene_figure::num(vars, "pairs", trace.hsps().len() as f64);
        scene_figure::num(vars, "shown_pairs", trace.hsps_shown(tick) as f64);
        scene_figure::num(vars, "best_score", f64::from(trace.best_score()));
        scene_figure::num(vars, "rows_shown", trace.rows_shown(tick) as f64);
        scene_figure::num(vars, "scan_rows", scan_rows as f64);
        scene_figure::num(vars, "min_span", MIN_SPAN as f64);
        scene_figure::num(vars, "final", trace.is_final(tick) as u8 as f64);

        // The matrix: one record per cell, in reading order, each with the six
        // flags the figure's `pick` chain reads.
        let mut cells = Vec::with_capacity(rows * cols);
        for row in 0..rows {
            for column in 0..cols {
                let look = look(trace, row, column, tick);
                let (pair, agree, best) = match look {
                    Look::Pair { agree, best } => (1, u8::from(agree), u8::from(best)),
                    _ => (0, 0, 0),
                };
                // The seed flag is the run's, not the look's: a cell a pair
                // covers is still a seed, so the count says 80 rather than 80
                // minus the bases under the pairs. A row not swept yet shows
                // nothing, which is why the tick is asked too.
                let seeded =
                    u8::from(row < trace.rows_shown(tick) && trace.is_seed(row, column));
                let kept = u8::from(look == Look::Kept);
                let dropped = u8::from(look == Look::Dropped);
                cells.push(helixlang::record([
                    ("row", Var::Num(row as f64)),
                    ("col", Var::Num(column as f64)),
                    ("seeded", Var::Num(f64::from(seeded))),
                    ("kept", Var::Num(f64::from(kept))),
                    ("dropped", Var::Num(f64::from(dropped))),
                    ("pair", Var::Num(f64::from(pair))),
                    ("agree", Var::Num(f64::from(agree))),
                    ("best", Var::Num(f64::from(best))),
                ]));
            }
        }
        vars.insert("matrix".to_owned(), Var::Records(cells));

        // The two axes: the specimen's own bases, data rather than words.
        let query: Vec<helixlang::Record> = trace
            .query()
            .iter()
            .enumerate()
            .map(|(row, base)| {
                helixlang::record([
                    ("row", Var::Num(row as f64)),
                    ("letter", Var::Text(char::from(*base).to_string())),
                ])
            })
            .collect();
        vars.insert("query_letters".to_owned(), Var::Records(query));
        let target: Vec<helixlang::Record> = trace
            .target()
            .iter()
            .enumerate()
            .map(|(column, base)| {
                helixlang::record([
                    ("col", Var::Num(column as f64)),
                    ("letter", Var::Text(char::from(*base).to_string())),
                ])
            })
            .collect();
        vars.insert("target_letters".to_owned(), Var::Records(target));

        // The scan stage quotes the row it just swept and the columns it landed
        // in; a long row reports the first five (the old screen's number).
        if let Stage::Scan(row) = trace.stage_at(tick) {
            scene_figure::num(vars, "row_no", (row + 1) as f64);
            scene_figure::num(vars, "hits", trace.seeds_in(row).len() as f64);
            let items: Vec<Var> = trace
                .seeds_in(row)
                .iter()
                .take(5)
                .map(|column| Var::Num((column + 1) as f64))
                .collect();
            let listed = copy::chain_of(DIR, "chain.column", "item", lang, items, vars);
            scene_figure::text(vars, "columns", &listed);
        }

        // The extension stage quotes the pair it just built; the verdict quotes
        // the one that won. Two names for the two lengths, because the numbers
        // belong to different pairs.
        if let Stage::Extend(index) = trace.stage_at(tick)
            && let Some(hsp) = trace.hsps().get(index)
        {
            scene_figure::num(vars, "hsp_no", (index + 1) as f64);
            scene_figure::num(vars, "matches", hsp.matches as f64);
            scene_figure::num(vars, "hsp_len", hsp.len() as f64);
            scene_figure::num(vars, "mismatches", hsp.mismatches as f64);
            scene_figure::num(vars, "hsp_score", f64::from(hsp.score()));
        }
        if let Some(hsp) = trace.hsps().get(trace.best()) {
            scene_figure::num(vars, "best_matches", hsp.matches as f64);
            scene_figure::num(vars, "best_len", hsp.len() as f64);
        }
    }

    /// One button, and it walks the seed length 1 → 2 → 3 → 1.
    fn knobs(story: &Story<Self>, lang: Lang) -> Vec<Knob> {
        let mut one = Vars::new();
        scene_figure::num(&mut one, "k", story.trace.k() as f64);
        vec![Knob::new(
            SEED_LABEL,
            copy::say(DIR, "knob.seed.value", lang, &one),
        )]
    }

    /// Longer seeds: fewer dots, and only the long diagonals survive.
    fn turn(story: &mut Story<Self>, index: usize) {
        if index != 0 {
            return;
        }
        let params = Params { k: story.trace.k() }.next();
        story.trace = story.example().trace(params);
    }
}

/// How `(row, column)` should be painted at `tick`.
///
/// Read off the trace rather than kept as state: the last `hsps_shown` pairs own
/// their bases, the rows already swept own their seeds, and a seed survives the
/// filter only if a kept run covers it. Pairs can overlap, so the answer has to
/// win the cell outright rather than lose it to whichever pair was drawn first.
fn look(trace: &DotTrace, row: usize, column: usize, tick: usize) -> Look {
    let shown = trace.hsps_shown(tick);
    let mut hit: Option<(bool, bool)> = None;
    for (index, hsp) in trace.hsps().iter().enumerate().take(shown) {
        let Some((at, agree)) = trace.hsp_cell(hsp, row) else {
            continue;
        };
        if at != column {
            continue;
        }
        let best = trace.is_final(tick) && index == trace.best();
        if best {
            hit = Some((agree, true));
            break;
        }
        if hit.is_none() {
            hit = Some((agree, false));
        }
    }
    if let Some((agree, best)) = hit {
        return Look::Pair { agree, best };
    }
    if row >= trace.rows_shown(tick) || !trace.is_seed(row, column) {
        return Look::Empty;
    }
    if !trace.runs_shown(tick) {
        return Look::Dot;
    }
    let kept = trace.kept().iter().any(|index| {
        let run = trace.runs()[*index];
        run.rows(trace.k()).contains(&row) && run.column(row) == column as isize
    });
    if kept { Look::Kept } else { Look::Dropped }
}

/// The screen the number in the bar is read off, for a test that wants the run
/// without building a frame.
#[cfg(test)]
fn trace_of(example: &'static Example, k: usize) -> DotTrace {
    example.trace(Params { k })
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::cli::Options;
    use crate::figure_check::{number_of, rows_of, word_of};
    use crate::scene::Driver;

    /// The shell's claims: every tick lands in a stage the file has a line for,
    /// the drawing compiles, and the pool keeps its length.
    #[test]
    fn the_shell_holds() {
        crate::figure_check::audit::<DotPlot>();
    }

    fn state() -> State {
        State::new(&Options::default())
    }

    /// Five rows, all five stages, and every row reads in both languages.
    #[test]
    fn five_rows_of_panel_on_every_tick() {
        let state = state();
        for tick in 0..state.timeline_len() {
            let zh = state.stats(tick, Lang::Zh);
            assert_eq!(zh.len(), 5, "tick {tick}: {zh:?}");
            assert!(zh.iter().all(|row| !row.trim().is_empty()), "tick {tick}");
            assert!(!state.narration(tick, Lang::Zh).is_empty(), "tick {tick}");
            assert!(!state.narration(tick, Lang::En).is_empty(), "tick {tick}");
        }
    }

    /// The stages are the core's five, in the core's order: the question, one
    /// row per sweep, the filter, one extension per pair, the verdict.
    #[test]
    fn the_timeline_walks_ask_scan_filter_extend_verdict() {
        let state = state();
        let trace = &state.trace;
        let rows = trace.query().len() - trace.k() + 1;
        assert_eq!(DotPlot::timeline_len(trace), rows + trace.hsps().len() + 3);
        assert_eq!(DotPlot::stage(trace, 0), Some("ask"));
        assert_eq!(DotPlot::stage(trace, 1), Some("scan"));
        assert_eq!(DotPlot::stage(trace, rows), Some("scan"));
        assert_eq!(DotPlot::stage(trace, rows + 1), Some("filter"));
        assert_eq!(DotPlot::stage(trace, rows + 2), Some("extend"));
        assert_eq!(
            DotPlot::stage(trace, DotPlot::timeline_len(trace) - 1),
            Some("verdict")
        );
        // The empty stretches between pairs are stages too, in order.
        let stages: Vec<&str> = (0..DotPlot::timeline_len(trace))
            .map(|tick| DotPlot::stage(trace, tick).unwrap())
            .collect();
        assert_eq!(stages.first(), Some(&"ask"));
        assert_eq!(stages.last(), Some(&"verdict"));
    }

    /// The matrix is one record per cell at every tick, and the seeds it marks
    /// are exactly the run's seeds.
    #[test]
    fn the_matrix_carries_every_cell_and_its_seeds() {
        let state = state();
        let trace = &state.trace;
        let vars = DotPlot::bag(&state, state.timeline_len() - 1, Lang::Zh);
        let cells = rows_of(&vars, "matrix");
        assert_eq!(
            cells.len(),
            trace.query().len() * trace.target().len(),
            "one record per cell"
        );
        // Seeds are visible from the tick their row was swept, so the verdict
        // shows all of them.
        let seeded = cells
            .iter()
            .filter(|cell| number_of(cell, "seeded") > 0.0)
            .count();
        assert_eq!(seeded, trace.seeds().len());
        assert_eq!(number_of(&vars, "seeds"), trace.seeds().len() as f64);
    }

    /// The two axes are the specimen's own strings, in order.
    #[test]
    fn the_axes_are_the_two_sequences() {
        let state = state();
        let vars = DotPlot::bag(&state, 0, Lang::Zh);
        let query = rows_of(&vars, "query_letters");
        let target = rows_of(&vars, "target_letters");
        assert_eq!(query.len(), state.trace.query().len());
        assert_eq!(target.len(), state.trace.target().len());
        let letters: String = query.iter().map(|row| word_of(row, "letter")).collect();
        let expected: String = state
            .trace
            .query()
            .iter()
            .map(|base| char::from(*base))
            .collect();
        assert_eq!(letters, expected);
    }

    /// The seed button walks 1 → 2 → 3 → 1, and the answer does not move: a
    /// longer seed searches less and finds the same stretch.
    #[test]
    fn the_seed_button_walks_three_lengths() {
        let mut state = state();
        assert_eq!(state.trace.k(), 1);
        assert_eq!(state.trace.seeds().len(), 80);
        state.turn(0);
        assert_eq!(state.trace.k(), 2);
        assert_eq!(state.trace.best_score(), 9);
        state.turn(0);
        assert_eq!(state.trace.k(), 3);
        // The number in the bar is the trace's, and the panel agrees with it.
        assert_eq!(state.knobs(Lang::Zh)[0].value, "3");
        assert!(state.stats(0, Lang::Zh)[1].contains("k3"));
        state.turn(0);
        assert_eq!(state.trace.k(), 1);
    }

    /// One reading, two specimens: the seed length is not part of the pair, so
    /// it survives `E` — and the next specimen is read at that length.
    #[test]
    fn the_reading_survives_the_next_specimen() {
        let mut state = state();
        state.turn(0);
        state.turn(0);
        assert_eq!(state.trace.k(), 3);
        state.next_example();
        assert_eq!(state.example().id, "seed-repeat");
        assert_eq!(state.trace.k(), 3);
        assert_eq!(state.trace.query().len(), 18);
        assert_eq!(state.knobs(Lang::Zh)[0].value, "3");
    }

    /// A scan tick says which row and which columns; the caption under the
    /// matrix is the file's own line for that stage.
    #[test]
    fn the_scan_names_the_row_and_the_columns_it_hit() {
        let state = state();
        let trace = &state.trace;
        let row = (0..trace.query().len() - trace.k() + 1)
            .find(|row| !trace.seeds_in(*row).is_empty())
            .expect("the first specimen has a seeded row");
        let tick = row + 1;
        let line = state.narration(tick, Lang::Zh);
        assert!(line.contains(&format!("行 {}", row + 1)), "{line}");
        assert!(
            line.contains(&format!("点 {}", trace.seeds_in(row).len())),
            "{line}"
        );
        assert!(line.contains("列"), "{line}");
        // The caption is a hole-filled line of the same file: the figure reads
        // `$says[$stage]:cap`, and the stage is the scene's judgement.
        let cap = crate::copy::lookup(DIR, "cap.scan", Lang::Zh)
            .expect("cap.scan in the file");
        assert!(
            cap.contains("{row_no:0}") && cap.contains("{hits:0}"),
            "{cap}"
        );
        assert!(crate::copy::lookup(DIR, "cap.verdict", Lang::Zh).is_some());
    }

    /// The verdict's line is the one that stays lit: the best pair's cell.
    #[test]
    fn the_best_pair_is_the_one_that_stays_lit() {
        let state = state();
        let trace = &state.trace;
        let last = state.timeline_len() - 1;
        let best = &trace.hsps()[trace.best()];
        let (column, agree) = trace.hsp_cell(best, best.from).unwrap();
        assert_eq!(
            look(trace, best.from, column, last),
            Look::Pair { agree, best: true }
        );
        let line = state.narration(last, Lang::Zh);
        assert!(line.contains(&format!("{} 分", best.score())), "{line}");
        // The two counts are in the caption under the matrix, not in the
        // sentence: one place per fact.
        let cap =
            crate::copy::lookup(DIR, "cap.verdict", Lang::Zh).expect("cap.verdict");
        assert!(cap.contains("{best_matches:0}/{best_len:0}"), "{cap}");
    }

    /// Both specimens answer to `--example`, and a stranger is refused.
    #[test]
    fn both_specimens_are_selectable() {
        let mut state = state();
        assert_eq!(state.example().id, "seed-hsp");
        assert!(state.select_example("seed-repeat"));
        assert_eq!(state.trace.hsps().len(), 4);
        assert!(!state.select_example("nope"));
        state.next_example();
        assert_eq!(state.example().id, "seed-hsp");
    }

    /// The seed length reaches the run, not just the button: the trace for one
    /// specimen at two lengths differs in how many seeds it found.
    #[test]
    fn a_longer_seed_finds_fewer_seeds() {
        let example = &EXAMPLES[0];
        let one = trace_of(example, 1);
        let three = trace_of(example, 3);
        assert!(three.seeds().len() < one.seeds().len());
        assert_eq!(three.best_score(), one.best_score());
        assert_eq!(MIN_SPAN, 4);
    }
}
