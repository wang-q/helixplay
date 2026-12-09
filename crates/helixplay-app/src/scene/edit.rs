//! Edit distance: the alignment table read as a count of edits.
//!
//! Unit cost for substitution, insertion and deletion, so the number in each
//! cell is literally "how many edits turn this prefix into that one".
//!
//! The picture is `assets/scenes/edit/figure.hxs`, the words and the stage table
//! are the copy files beside it, and the grid's own numbers are
//! [`crate::scene_grid`]'s — two other screens read the same drawing. What is
//! left here is this screen's panel and which sentence a tick says.

use helixlang::Vars;
use helixplay_core::align::{AlignTrace, PairExample, StepFrom};
use helixplay_core::edit::{EXAMPLES, trace};

use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// This screen's copy and figure directory, `assets/scenes/edit/`.
///
/// The figure is the one the other two grid screens draw from, so it is named
/// here once and read as `edit`'s by `dp` and `align`.
pub(crate) const DIR: &str = "edit";

/// A full-width grid with a footer band under it.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
///
/// The words are in `assets/scenes/edit/copy.*.txt`, not here: the title, the
/// line under it, the panel's rows and the handout are what an author changes
/// most, and none of them should need a Rust edit.
pub static META: Meta = Meta::of(DIR, Scene::Edit, Category::Pairwise, PAGE);

/// What this screen offers and how it says it.
pub struct Edit;

/// The open specimen and its run.
pub type State = Story<Edit>;

impl Model for Edit {
    type Trace = AlignTrace;
    type Example = PairExample;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Edit;
    /// Every mark is `assets/scenes/edit/figure.hxs`.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Table));
    /// A label is indexed by position, so the list may not change length; the
    /// two specimens draw different lengths, so it is not pinned to one number.
    const POOL: Pool = Pool::Same;
    /// A cell is worth half a second: the table is read as a sweep, and the
    /// traceback that follows gets the same tempo.
    const SPEED: f32 = 2.0;

    /// The three table screens share one specimen type, so the list is this
    /// screen's own rather than the type's.
    fn examples() -> &'static [Self::Example] {
        EXAMPLES
    }

    runs!(|example| trace(example), |trace| trace.timeline_len());

    /// Which sentence this tick says: the opening question, a cell the fill is
    /// writing (a border cell or a computed one), a cell the traceback is
    /// walking (border, restart, or a move), and the closing line.
    ///
    /// The fill and the traceback are the two phases; these six are the cases
    /// inside them, named separately because each says its own sentence and
    /// each fills the panel's fourth row differently.
    fn stage(trace: &AlignTrace, tick: usize) -> Option<&'static str> {
        let fill = trace.fill_steps();
        if tick == 0 && fill > 0 {
            return Some("ask");
        }
        if tick + 1 >= trace.timeline_len() {
            return Some("done");
        }
        if tick < fill {
            let border = trace
                .steps
                .get(tick)
                .is_none_or(|step| step.candidates.is_none());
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

    /// The run's numbers, one record per cell, and the words its sentences
    /// quote.
    ///
    /// The grid — every cell, both headers, the two result rows, the cursor, the
    /// path and the three routes into a cell — is [`scene_grid`]'s, because two
    /// other screens read the same picture. What is this screen's is the panel:
    /// the number under the cursor, the identity of the finished alignment, and
    /// the three operations it took.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        crate::scene_grid::facts(trace, tick, lang, DIR, vars);

        let fill = trace.fill_steps();
        let last = trace.timeline_len().saturating_sub(1);
        let done = tick >= last;
        let current_step = trace.steps.get(tick.min(fill.saturating_sub(1)));
        // `cost` is the cell being written until the table is full, then the
        // whole distance.
        let cost = if done {
            trace.best_cost()
        } else {
            current_step.map_or(trace.best_cost(), |step| trace.cost(step.row, step.col))
        };
        let (subs, dels, ins) = trace.edit_ops();
        for (name, value) in [
            ("cost", cost as f64),
            ("identity", f64::from(trace.stats.identity()) * 100.0),
            ("columns", trace.stats.columns as f64),
            ("subs", subs as f64),
            ("dels", dels as f64),
            ("ins", ins as f64),
        ] {
            scene_figure::num(vars, name, value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::cli::Options;
    use crate::copy;
    use crate::figure_check::number_of;
    use crate::scene::{Driver, Phase};

    /// The shell's claims: every tick lands in a stage the file has a line
    /// for, and the drawing compiles.
    #[test]
    fn the_shell_holds() {
        crate::figure_check::audit::<Edit>();
    }

    fn state() -> State {
        State::new(&Options::default())
    }

    /// Four rows: the unit cost's name, the cost under the cursor, how alike
    /// the two words are, and what the alignment took. At the end the cost is
    /// the distance and the tally counts the three operations.
    #[test]
    fn the_panel_reports_the_cost_and_the_operations() {
        let state = state();
        let last_tick = state.timeline_len() - 1;
        let rows = state.stats(last_tick, Lang::Zh);
        assert_eq!(rows.len(), 4);
        let vars = Edit::vars(&state, last_tick, Lang::Zh);
        assert_eq!(number_of(&vars, "cost"), state.trace.best_cost() as f64);
        let (subs, dels, ins) = state.trace.edit_ops();
        assert_eq!(
            number_of(&vars, "subs")
                + number_of(&vars, "dels")
                + number_of(&vars, "ins"),
            (subs + dels + ins) as f64
        );
        assert!(subs + dels + ins > 0, "the tally has something to count");
        // The identity row is the percentage the traceback reached.
        assert!(
            (number_of(&vars, "identity")
                - f64::from(state.trace.stats.identity()) * 100.0)
                .abs()
                < 1e-9
        );
    }

    /// The build cannot check an asset key the way `Phrase::new` checks a
    /// literal pair — a typo is not a compile error, it is a panic the first
    /// time the screen prints. So this walks every key the scene asks for,
    /// in both languages, which is the closest thing to that compile error.
    #[test]
    fn every_string_this_scene_asks_for_is_in_its_files() {
        let words = ["up", "left", "diag", "back", "border", "restart"];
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
        // The paragraphs are the files' own `handout.N` keys, so they cannot
        // dangle; what is worth pinning is that the count is the text's.
        assert_eq!(META.scene.handout().len(), 4);
    }

    /// The line names the cell by its two indices and the number under it. The
    /// second border cell costs 2, and the sentence prints that cost.
    #[test]
    fn the_narration_reads_the_cell_as_a_cost() {
        let state = state();
        let line = state.narration(2, Lang::Zh);
        let vars = Edit::vars(&state, 2, Lang::Zh);
        assert_eq!(number_of(&vars, "row"), 0.0);
        assert_eq!(number_of(&vars, "col"), 2.0);
        assert!(line.contains("D[0][2]"), "{line}");
        let cost = number_of(&vars, "value");
        assert_eq!(cost, 2.0);
        assert!(line.contains(&format!("{cost:.0}")), "{line}");
    }

    /// The picture says the same thing as the numbers: one rectangle per cell,
    /// and the grid is `rows × cols`.
    #[test]
    fn the_grid_has_a_cell_per_position() {
        let state = state();
        let still = Edit::still(&state, 0, Lang::Zh);
        let rects = still
            .items
            .iter()
            .filter(|item| matches!(item, helixlang::Item::Rect { .. }))
            .count();
        // Every cell of the grid, plus the cursor frame on the cell being
        // written — tick 0 is already on one.
        assert_eq!(rects, state.trace.rows * state.trace.cols + 1);
    }

    /// Every tick has a line and four panel rows, in both languages. A stage
    /// with no sentence — or a template with a hole the scene never fills —
    /// panics in the same place, which is the check a golden dump cannot make.
    #[test]
    fn every_tick_says_four_rows() {
        let state = state();
        for tick in 0..state.timeline_len() {
            for lang in [Lang::Zh, Lang::En] {
                assert_eq!(state.stats(tick, lang).len(), 4, "stats at {tick}");
            }
        }
    }

    #[test]
    fn the_phases_are_filling_then_tracing() {
        let state = state();
        assert_eq!(state.phase(0), Phase::Fill);
        assert_eq!(state.phase(state.timeline_len() - 1), Phase::Trace);
    }
}
