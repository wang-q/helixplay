//! Dynamic programming: the smallest alignment table, read cell by cell.
//!
//! Same recurrence as the alignment scene with unit costs, on a table small
//! enough to read at a glance. This is where the three ideas behind the
//! recurrence are named: the state, the move, and the order — the first three
//! cells the fill writes each carry one, and the cell that completes the table
//! carries the answer.
//!
//! The picture is `edit`'s (`assets/scenes/edit/figure.hxs`): one grid, read for
//! two teaching points. The grid's numbers are [`crate::scene_grid`]'s; what is
//! here is the panel (the cell under the pen, the distance, how far the fill has
//! got) and which of the four ideas a tick says.

use helixlang::Vars;
use helixplay_core::align::{AlignTrace, PairExample, StepFrom};
use helixplay_core::dp::{EXAMPLES, trace};

use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene::edit::DIR as FIGURE;
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_grid;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// This screen's copy directory, `assets/scenes/dp/`.
const DIR: &str = "dp";

/// A full-width grid with a footer band under it.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Dp, Category::Pairwise, PAGE);

/// What this screen offers and how it says it.
pub struct Dp;

/// The open specimen and its run.
pub type State = Story<Dp>;

impl Model for Dp {
    type Trace = AlignTrace;
    type Example = PairExample;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Dp;
    /// `edit`'s drawing: the same grid, read as a recurrence instead of a count.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((FIGURE, ViewMarker::Table));

    /// Its own words, though: the stage table, the panel's rows and the ideas
    /// are `assets/scenes/dp/copy.*.txt`, not the file beside the drawing.
    const ASSETS: Option<&'static str> = Some(DIR);
    /// A label is indexed by position, so the list may not change length; the
    /// two specimens draw different lengths, so it is not pinned to one number.
    const POOL: Pool = Pool::Same;
    /// A cell is worth half a second: twelve cells read as a table filling
    /// rather than a table appearing.
    const SPEED: f32 = 2.0;

    /// The table screens share one specimen type, so the list is this screen's
    /// own rather than the type's.
    fn examples() -> &'static [Self::Example] {
        EXAMPLES
    }

    /// The line under the title, from this screen's file.
    ///
    /// `PairExample` is three screens' specimen, and its own `Specimen` impl
    /// reads `edit`'s file — the one that moved first. A screen whose words are
    /// its own reads its own `example.<id>` keys instead.
    fn name(example: &Self::Example, lang: Lang) -> &'static str {
        copy::case(DIR, "example", Self::id(example), lang)
    }

    runs!(|example| trace(example), |trace| trace.timeline_len());

    /// Which sentence this tick says.
    ///
    /// The first three cells carry the three ideas, the cell that completes the
    /// table carries the answer, and the rest are the kinds of cell a fill or a
    /// traceback can be on. The ideas are checked against the cell being a
    /// border cell: a specimen whose first cells were computed would fall
    /// through to the plain `fill.*` line rather than misname the recurrence.
    fn stage(trace: &AlignTrace, tick: usize) -> Option<&'static str> {
        let fill = trace.fill_steps();
        let border = trace
            .steps
            .get(tick)
            .is_none_or(|step| step.candidates.is_none());
        if tick == 0 && border {
            return Some("ask.state");
        }
        if tick == 1 && border {
            return Some("ask.move");
        }
        if tick == 2 && border {
            return Some("ask.order");
        }
        if tick + 1 >= trace.timeline_len() {
            return Some("done");
        }
        if tick + 1 == fill && !border {
            return Some("ask.answer");
        }
        if tick < fill {
            return Some(if border { "fill.border" } else { "fill.cell" });
        }
        let from = trace
            .path
            .get(tick - fill)
            .map(|&(row, col)| trace.from_of(row, col));
        Some(match from {
            Some(StepFrom::Border) => "back.border",
            Some(StepFrom::Zero) => "back.zero",
            _ => "back.walk",
        })
    }

    /// The panel's numbers, on top of the grid's.
    ///
    /// The panel names the cell the pen is on and, once the table is full, the
    /// corner that holds the answer — which is the same cell for the rest of the
    /// replay, so the two rows agree by construction. `cost` is that cell's
    /// number: the cost being written until the table is full, then the
    /// distance.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        scene_grid::facts(trace, tick, lang, DIR, vars);

        let fill = trace.fill_steps();
        let written = trace.steps.get(tick);
        let (panel_row, panel_col) = match written {
            Some(step) => (step.row, step.col),
            None => (trace.rows - 1, trace.cols - 1),
        };
        let cost = match written {
            Some(step) => trace.cost(step.row, step.col),
            None => trace.best_cost(),
        };
        scene_figure::num(vars, "panel_row", panel_row as f64);
        scene_figure::num(vars, "panel_col", panel_col as f64);
        scene_figure::num(vars, "cost", f64::from(cost));
        scene_figure::num(vars, "filled", (tick + 1).min(fill) as f64);
        scene_figure::num(vars, "fill_total", fill as f64);
        scene_grid::word(vars, DIR, lang, "cost_word", "cost");
        // The four ideas, as sentences a narration template quotes. All four are
        // carried every tick: which one a tick says is the stage's business, and
        // a stage that stayed silent would be a hole the template cannot fill.
        for case in ["state", "move", "order", "answer"] {
            scene_figure::text(
                vars,
                &format!("idea_{case}"),
                copy::case(DIR, "idea", case, lang),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::cli::Options;
    use crate::figure_check::number_of;
    use crate::scene::{Driver, Phase};

    /// The shell's claims: every tick lands in a stage the file has a line for,
    /// and the drawing compiles.
    #[test]
    fn the_shell_holds() {
        crate::figure_check::audit::<Dp>();
    }

    fn state() -> State {
        State::new(&Options::default())
    }

    /// Four rows: the state, the cell under the pen, the distance and the
    /// counter. The distance is a dash until the table is full, and the counter
    /// stops at the number of cells.
    #[test]
    fn the_panel_counts_the_filled_cells() {
        let state = state();
        let fill = state.trace.fill_steps();
        let first = Dp::vars(&state, 0, Lang::Zh);
        assert_eq!(number_of(&first, "filled"), 1.0);
        assert_eq!(number_of(&first, "fill_total"), fill as f64);
        // The first cell is the corner: row 0, column 0, and its own cost.
        assert_eq!(number_of(&first, "panel_row"), 0.0);
        assert_eq!(number_of(&first, "panel_col"), 0.0);
        assert_eq!(number_of(&first, "cost"), 0.0);
        let rows = state.stats(0, Lang::Zh);
        assert_eq!(rows.len(), 4);
        assert!(!rows[2].contains(char::is_numeric), "{rows:?}");

        // The last tick is the corner again, now holding the answer.
        let last = state.timeline_len() - 1;
        let vars = Dp::vars(&state, last, Lang::Zh);
        assert_eq!(number_of(&vars, "cost"), state.trace.best_cost() as f64);
        assert_eq!(number_of(&vars, "panel_row"), (state.trace.rows - 1) as f64);
        assert_eq!(number_of(&vars, "panel_col"), (state.trace.cols - 1) as f64);
        assert_eq!(number_of(&vars, "filled"), fill as f64);
    }

    /// The four ideas land on the first three cells and on the last one filled,
    /// and nowhere else: a screen that said them twice would be teaching by
    /// repetition.
    #[test]
    fn the_ideas_are_said_on_the_first_three_cells_and_the_last() {
        let state = state();
        let fill = state.trace.fill_steps();
        let stages: Vec<&str> = (0..=fill)
            .map(|tick| Dp::stage(&state.trace, tick).unwrap())
            .collect();
        assert_eq!(&stages[..3], &["ask.state", "ask.move", "ask.order"]);
        assert_eq!(stages[fill - 1], "ask.answer");
        assert!(
            stages[3..fill - 1]
                .iter()
                .all(|stage| matches!(*stage, "fill.border" | "fill.cell")),
            "{stages:?}"
        );
        // The tick after the fill is the first traceback cell, and the last tick
        // closes the walk.
        assert!(stages[fill].starts_with("back."), "{stages:?}");
        assert_eq!(
            Dp::stage(&state.trace, state.timeline_len() - 1),
            Some("done")
        );
    }

    /// Every sentence this screen says is in its file, in both languages: a key
    /// the build cannot check is a panic the first time the screen prints.
    #[test]
    fn every_string_this_scene_asks_for_is_in_its_files() {
        let words = ["up", "left", "diag", "back", "border", "restart", "cost"];
        let reasons = ["same", "sub", "del", "ins", "restart", "border"];
        for lang in [Lang::Zh, Lang::En] {
            for key in words {
                assert!(
                    !copy::case(DIR, "word", key, lang).trim().is_empty(),
                    "word.{key} in {lang:?}"
                );
            }
            for key in reasons {
                assert!(
                    !copy::case(DIR, "reason", key, lang).trim().is_empty(),
                    "reason.{key} in {lang:?}"
                );
            }
        }
        assert_eq!(META.scene.handout().len(), 3);
    }

    /// The line names the cell by its two indices and the number under it. The
    /// second border cell of the lecture table costs 2.
    #[test]
    fn the_narration_reads_the_cell_as_a_cost() {
        let state = state();
        let line = state.narration(2, Lang::Zh);
        let vars = Dp::vars(&state, 2, Lang::Zh);
        assert_eq!(number_of(&vars, "row"), 0.0);
        assert_eq!(number_of(&vars, "col"), 2.0);
        assert!(line.contains("D[0][2]"), "{line}");
        let cost = number_of(&vars, "value");
        assert_eq!(cost, 2.0);
        assert!(line.contains(&format!("{cost:.0}")), "{line}");
        // The third tick names the third idea, so its line carries it.
        let third = Dp::vars(&state, 2, Lang::Zh);
        let idea = copy::case(DIR, "idea", "order", Lang::Zh);
        assert!(!idea.is_empty());
        assert_eq!(
            third.get("idea_order"),
            Some(&helixlang::Var::Text(idea.to_owned()))
        );
    }

    /// The picture says the same thing as the numbers: one rectangle per cell,
    /// and the grid is `rows × cols`.
    #[test]
    fn the_grid_has_a_cell_per_position() {
        let state = state();
        let still = Dp::still(&state, 0, Lang::Zh);
        let rects = still
            .items
            .iter()
            .filter(|item| matches!(item, helixlang::Item::Rect { .. }))
            .count();
        // Every cell of the grid, plus the cursor frame on the cell being
        // written — tick 0 is already on one.
        assert_eq!(rects, state.trace.rows * state.trace.cols + 1);
    }

    /// The two phases split the timeline where the fill ends.
    #[test]
    fn the_phases_are_filling_then_tracing() {
        let state = state();
        assert_eq!(state.phase(0), Phase::Fill);
        assert_eq!(state.phase(state.timeline_len() - 1), Phase::Trace);
    }
}
