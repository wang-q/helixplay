//! Edit distance: the alignment table read as a count of edits.
//!
//! Unit cost for substitution, insertion and deletion, so the number in each
//! cell is literally "how many edits turn this prefix into that one".
//!
//! The grid, the cursor, the traceback path and the two result rows are
//! `assets/scenes/edit/figure.hxs`; the words, the panel's four rows and the
//! stage table are the copy files beside it. What is left here is what a tick's
//! run came to: how far the fill has got, which cell the cursor is on, which
//! neighbour the chosen route came from, and the colours the grid mixes.

use bevy::prelude::*;
use helixplay_core::align::{AlignTrace, PairExample, StepFrom};
use helixplay_core::edit::{EXAMPLES, trace};
use helixsvg::{Record, Var, Vars};

use crate::copy;
use crate::ink;
use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene::table;
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Pool, Story};

/// This screen's copy and figure directory, `assets/scenes/edit/`.
const DIR: &str = "edit";

/// A full-width grid with a footer band under it.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
///
/// The words are in `assets/scenes/edit/copy.*.txt`, not here: the title, the
/// line under it, the panel's rows and the handout are what an author changes
/// most, and none of them should need a Rust edit.
pub static META: Meta = Meta::of(
    DIR,
    Scene::Edit,
    Category::Pairwise,
    PAGE,
    &["edit", "edit-distance", "levenshtein"],
);

/// What this screen offers and how it says it.
pub struct Edit;

/// The open specimen and its run.
pub type State = Story<Edit>;

impl Model for Edit {
    type Trace = AlignTrace;
    type Example = PairExample;
    type Plan = Frame;

    const SCENE: Scene = Scene::Edit;
    const TEMPLATE: Template = PAGE;
    /// Every mark is `assets/scenes/edit/figure.hxs`.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Table));
    /// Every word, the panel's rows and the stage table are the copy files'.
    const ASSETS: Option<&'static str> = Some(DIR);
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

    fn trace(example: &'static Self::Example) -> AlignTrace {
        trace(example)
    }

    /// The figure places the grid inside the page's main slot; the page is all
    /// this screen asks the window for.
    fn plan(frame: &Frame, _example: &Self::Example, _trace: &AlignTrace) -> Frame {
        *frame
    }

    fn timeline_len(trace: &AlignTrace) -> usize {
        trace.timeline_len()
    }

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
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let fill = trace.fill_steps();
        let last = trace.timeline_len().saturating_sub(1);
        let done = tick >= last;
        let revealed = trace.revealed_columns(tick);
        let current = if tick < fill {
            trace.cell_of(tick)
        } else {
            trace.path.get(tick - fill).copied()
        };

        // The panel: the number under the cursor, the identity of the finished
        // alignment, and the three operations it took. `cost` is the cell being
        // written until the table is full, then the whole distance.
        let current_step = trace.steps.get(tick.min(fill.saturating_sub(1)));
        let cost = if done {
            trace.best_cost()
        } else {
            current_step.map_or(trace.best_cost(), |step| trace.cost(step.row, step.col))
        };
        let (subs, dels, ins) = trace.edit_ops();
        for (name, value) in [
            ("cost", cost as f64),
            ("rows", trace.rows as f64),
            ("cols", trace.cols as f64),
            ("identity", f64::from(trace.stats.identity()) * 100.0),
            ("columns", trace.stats.columns as f64),
            ("subs", subs as f64),
            ("dels", dels as f64),
            ("ins", ins as f64),
        ] {
            scene_figure::num(vars, name, value);
        }

        // The cell this tick is about: how the sentences name it, the number
        // under it, and the words those sentences quote. The border cell and
        // the cell under the traceback share no direction, but they name the
        // same six words, so every stage finds its slots filled.
        if let Some((row, col)) = current {
            scene_figure::num(vars, "row", row as f64);
            scene_figure::num(vars, "col", col as f64);
            let cell = copy::say(DIR, "cell", lang, vars);
            scene_figure::text(vars, "cell", &cell);
            scene_figure::num(vars, "value", f64::from(trace.cost(row, col)));
            let from = if tick < fill {
                current_step.map(|step| step.from)
            } else {
                Some(trace.from_of(row, col))
            };
            if let Some(from) = from {
                word(vars, lang, "direction", direction_key(from));
                phrase(
                    vars,
                    lang,
                    "reason",
                    "reason",
                    reason_key(trace, from, row, col),
                );
            }
            for key in ["up", "left", "diag", "back", "border", "restart"] {
                word(vars, lang, key, key);
            }
        }

        // The three candidates of a computed cell, already the numbers the
        // reader sees (costs, not the stored negation). `u`/`l`/`d` are the
        // numbers; the words above are named `up`/`left`/`diag`.
        if let Some(step) = current_step.filter(|_| tick < fill)
            && let Some([diag, up, left]) = step.candidates
        {
            scene_figure::num(vars, "d", f64::from(-diag));
            scene_figure::num(vars, "u", f64::from(-up));
            scene_figure::num(vars, "l", f64::from(-left));
        }

        // One record per cell: the row and column the figure places it by, the
        // number it prints (blank until filled), that number's score, and
        // whether the cell is filled at all. The fill and the ink are the
        // figure's: a cell is neutral shaded towards positive or negative by
        // `score / span`, which is `mix` and a comparison (LESSONS §183), and
        // the two spans are the widest the table reaches either way.
        let (positive, negative) = table::spans(trace);
        let cells: Vec<Record> = (0..trace.rows)
            .flat_map(|row| (0..trace.cols).map(move |col| (row, col)))
            .map(|(row, col)| {
                let filled = trace.step_of(row, col) <= tick;
                record(&[
                    ("row", Var::Num(row as f64)),
                    ("col", Var::Num(col as f64)),
                    (
                        "value",
                        if filled {
                            Var::Num(f64::from(trace.cost(row, col)))
                        } else {
                            Var::Text(String::new())
                        },
                    ),
                    ("score", Var::Num(f64::from(trace.value(row, col)))),
                    ("filled", Var::Num(if filled { 1.0 } else { 0.0 })),
                ])
            })
            .collect();
        vars.insert("cells".to_owned(), Var::Records(cells));
        scene_figure::num(vars, "span_pos", f64::from(positive));
        scene_figure::num(vars, "span_neg", f64::from(negative));
        // 没填的那一格不是混出来的，是一张固定的底色：交名字，不交算式。
        vars.insert("empty".to_owned(), Var::Word(ink::hex(table::UNFILLED)));

        // Both headers, and the residue the cursor is on lit warm.
        let lit = current;
        let col_text: Vec<String> = (1..trace.cols)
            .map(|col| (trace.b.residue(col - 1) as char).to_string())
            .collect();
        let col_tone: Vec<String> = (1..trace.cols)
            .map(|col| tone(lit.is_some_and(|(_, at)| at == col)))
            .collect();
        let row_text: Vec<String> = (1..trace.rows)
            .map(|row| (trace.a.residue(row - 1) as char).to_string())
            .collect();
        let row_tone: Vec<String> = (1..trace.rows)
            .map(|row| tone(lit.is_some_and(|(at, _)| at == row)))
            .collect();
        vars.insert("col_text".to_owned(), Var::Texts(col_text));
        vars.insert("col_tone".to_owned(), Var::Words(col_tone));
        vars.insert("row_text".to_owned(), Var::Texts(row_text));
        vars.insert("row_tone".to_owned(), Var::Words(row_tone));

        // The two aligned rows: one glyph per alignment column, blank until the
        // traceback reaches it, and the `|` that marks a match between them.
        let total = trace.columns.len();
        let glyphs = |line: usize| -> Vec<String> {
            (0..total)
                .map(|index| {
                    if index >= revealed {
                        return String::new();
                    }
                    let column = trace.columns[index];
                    if line == 0 {
                        column.a_char().to_string()
                    } else {
                        column.b_char().to_string()
                    }
                })
                .collect()
        };
        let glyph_tone = |index: usize| -> String {
            if index >= revealed {
                return "text".to_owned();
            }
            let column = trace.columns[index];
            if column.is_gap() {
                "gap"
            } else if column.is_match() {
                "match"
            } else {
                "miss"
            }
            .to_owned()
        };
        for (name, line) in [("top", 0), ("bottom", 1)] {
            vars.insert(format!("{name}_text"), Var::Texts(glyphs(line)));
            vars.insert(
                format!("{name}_tone"),
                Var::Words((0..total).map(glyph_tone).collect()),
            );
        }
        let bars: Vec<String> = (0..total)
            .map(|index| {
                let matched = index < revealed && trace.columns[index].is_match();
                if matched {
                    copy::sentence(DIR, "bar", lang).to_owned()
                } else {
                    String::new()
                }
            })
            .collect();
        vars.insert("bars".to_owned(), Var::Texts(bars));
        // The only count left on this screen, and it is a width: the file
        // centres the block on `glyph_count * side`. How many glyphs there
        // are is the run itself — the `for` in the figure reads it (LESSONS
        // §178).
        scene_figure::num(vars, "glyph_count", total as f64);
        scene_figure::text(vars, "tag_top", if revealed > 0 { "A" } else { "" });
        scene_figure::text(vars, "tag_bottom", if revealed > 0 { "B" } else { "" });

        // The traceback path as segments between cell centres: the figure
        // places them, so the scene hands over row/column pairs, not pixels.
        let path = trace.revealed_path(tick);
        let segments: Vec<Record> = path
            .windows(2)
            .map(|pair| {
                let (from, to) = (pair[0], pair[1]);
                record(&[
                    ("r1", Var::Num(from.0 as f64)),
                    ("c1", Var::Num(from.1 as f64)),
                    ("r2", Var::Num(to.0 as f64)),
                    ("c2", Var::Num(to.1 as f64)),
                ])
            })
            .collect();
        vars.insert("segments".to_owned(), Var::Records(segments));

        // The cursor, and the ring the traceback draws around it. Both are
        // empty outside their phase, so a zero-length run is the absence of
        // the mark rather than a flag the file has to test.
        let (cur_row, cur_col) = match current {
            Some((row, col)) => (vec![row as f32], vec![col as f32]),
            None => (Vec::new(), Vec::new()),
        };
        vars.insert("cur_row".to_owned(), Var::Nums(cur_row));
        vars.insert("cur_col".to_owned(), Var::Nums(cur_col));
        let (ring_row, ring_col) = if tick >= fill {
            match current {
                Some((row, col)) => (vec![row as f32], vec![col as f32]),
                None => (Vec::new(), Vec::new()),
            }
        } else {
            (Vec::new(), Vec::new())
        };
        vars.insert("ring_row".to_owned(), Var::Nums(ring_row));
        vars.insert("ring_col".to_owned(), Var::Nums(ring_col));

        // The three routes into the cell being filled: the chosen one with an
        // arrowhead, the two that lost as faint lines. Only while the fill is
        // running, and only the routes that stay on the table.
        let mut win = Vec::new();
        let mut lose = Vec::new();
        if let Some(step) = current_step.filter(|_| tick < fill) {
            let center = (step.row, step.col);
            let routes = [
                (
                    StepFrom::Diag,
                    step.row.wrapping_sub(1),
                    step.col.wrapping_sub(1),
                ),
                (StepFrom::Up, step.row.wrapping_sub(1), step.col),
                (StepFrom::Left, step.row, step.col.wrapping_sub(1)),
            ];
            for (kind, row, col) in routes {
                if row >= trace.rows || col >= trace.cols {
                    continue;
                }
                let route = record(&[
                    ("r1", Var::Num(row as f64)),
                    ("c1", Var::Num(col as f64)),
                    ("r2", Var::Num(center.0 as f64)),
                    ("c2", Var::Num(center.1 as f64)),
                ]);
                if step.from == kind {
                    win.push(route);
                } else if step.candidates.is_some() {
                    lose.push(route);
                }
            }
        }
        vars.insert("win".to_owned(), Var::Records(win));
        vars.insert("lose".to_owned(), Var::Records(lose));
    }
}

/// One record from its fields.
fn record(fields: &[(&str, Var)]) -> Record {
    fields
        .iter()
        .map(|(name, value)| (name.to_string(), value.clone()))
        .collect()
}

/// `warm` for the row or column the cursor is on, `accent` otherwise.
fn tone(lit: bool) -> String {
    if lit { "warm" } else { "accent" }.to_owned()
}

/// The copy file's word for how a cell was reached.
fn direction_key(from: StepFrom) -> &'static str {
    match from {
        StepFrom::Diag | StepFrom::Zero | StepFrom::Border => "diag",
        StepFrom::Up => "up",
        StepFrom::Left => "left",
    }
}

/// The copy file's word for what the step cost or kept.
fn reason_key(
    trace: &AlignTrace,
    from: StepFrom,
    row: usize,
    col: usize,
) -> &'static str {
    match from {
        StepFrom::Diag => {
            if trace.a.residue(row - 1) == trace.b.residue(col - 1) {
                "same"
            } else {
                "sub"
            }
        }
        // From above: a residue of the first sequence paired with nothing.
        StepFrom::Up => "del",
        StepFrom::Left => "ins",
        StepFrom::Zero => "restart",
        StepFrom::Border => "border",
    }
}

/// A word of this screen's copy file, in `name`'s slot.
fn word(vars: &mut Vars, lang: Lang, name: &str, key: &str) {
    phrase(vars, lang, name, "word", key);
}

/// A sentence family's member, in `name`'s slot: `reason.same` and friends.
fn phrase(vars: &mut Vars, lang: Lang, name: &str, family: &str, key: &str) {
    scene_figure::text(vars, name, copy::case(DIR, family, key, lang));
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::cli::Options;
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
            .filter(|item| matches!(item, helixsvg::Item::Rect { .. }))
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
