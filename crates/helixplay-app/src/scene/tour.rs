//! Manhattan tourist: the richest path across a weighted grid.
//!
//! A tourist walks from the top-left corner to the bottom-right one, moving
//! only east and south, and collects the weight of every street segment used.
//! The trace comes from `helixplay_core::tour`; the picture is
//! `assets/scenes/tour/figure.hxs` and the words are the copy files beside it,
//! so what is left here is this screen's arithmetic and the one judgement no
//! file can make: which stage a tick belongs to.

use helixlang::{Record, Var, Vars, record};
use helixplay_core::tour::{TourExample, TourFrom, TourTrace};

use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure::{self, flag};
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// The grid is the picture: it takes the whole canvas.
const PAGE: Template = Template::Figure;

/// This screen's copy and figure directory, `assets/scenes/tour/`.
const DIR: &str = "tour";

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Tour, Category::Basics, PAGE);

/// What this screen offers and how it says it.
///
/// The walk — which example is open, its run, the rebuild after a switch —
/// belongs to [`Story`]. This type holds only what `tour` is: the grids, the
/// numbers a tick produced, and the stage that names which line the file says.
pub struct Tour;

/// The open specimen and its run.
pub type State = Story<Tour>;

/// One street between two vertices, as the figure reads it.
fn segment(from: (usize, usize), to: (usize, usize)) -> Record {
    record([
        ("r1", Var::Num(from.0 as f64)),
        ("c1", Var::Num(from.1 as f64)),
        ("r2", Var::Num(to.0 as f64)),
        ("c2", Var::Num(to.1 as f64)),
    ])
}

impl Model for Tour {
    type Trace = TourTrace;
    type Example = TourExample;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Tour;
    /// Every mark is `assets/scenes/tour/figure.hxs`.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Tour));
    /// One run per street weight and one per vertex, on every tick; an
    /// unreached vertex prints a blank run rather than dropping a slot.
    const POOL: Pool = Pool::Same;

    runs!(|example| example.trace(), |trace| trace.timeline_len());

    /// Which sentence this tick says: the opening question, a vertex being
    /// scored, a step of the traceback, and the closing line.
    fn stage(trace: &TourTrace, tick: usize) -> Option<&'static str> {
        let fill = trace.fill_steps();
        Some(if tick == 0 {
            "fill.open"
        } else if tick < fill {
            "fill.step"
        } else if tick + 1 >= trace.timeline_len() {
            "trace.done"
        } else {
            "trace.step"
        })
    }

    /// Every number this tick has: the grid's size, one record per vertex and
    /// per street, the candidates of the vertex under the cursor, both routes,
    /// and the readings the panel quotes.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let fill = trace.fill_steps();
        let span = trace.best_score.max(1);
        let active = if tick < fill {
            trace.steps.get(tick)
        } else {
            None
        };
        let revealed = trace.revealed_path(tick);
        // The vertex the picture marks: the one being scored while filling, then
        // the one the traceback has just reached.
        let current = if tick < fill {
            trace.cell_of(tick)
        } else {
            revealed.last().copied()
        };

        scene_figure::num(vars, "rows", trace.rows as f64);
        scene_figure::num(vars, "cols", trace.cols as f64);
        scene_figure::num(vars, "span", span);
        scene_figure::num(vars, "fill_n", fill as f64);
        scene_figure::num(vars, "tick", tick as f64);
        scene_figure::num(vars, "best", trace.best_score);
        scene_figure::num(vars, "greedy", trace.greedy_score);
        scene_figure::num(vars, "filled", (tick + 1).min(fill) as f64);

        // The vertex the panel is about: the one being filled, then the sink.
        let (row, col) = if tick < fill {
            trace.cell_of(tick).unwrap_or((0, 0))
        } else {
            (trace.rows - 1, trace.cols - 1)
        };
        scene_figure::num(vars, "row", row as f64);
        scene_figure::num(vars, "col", col as f64);
        scene_figure::num(vars, "value", trace.value(row, col));

        // One record per vertex: the score it holds, whether the fill has
        // reached it, and whether it is the one under the cursor. The value is
        // a blank run before the fill arrives so the pool keeps its length.
        let mut cells = Vec::with_capacity(trace.rows * trace.cols);
        for cell_row in 0..trace.rows {
            for cell_col in 0..trace.cols {
                let filled = trace.step_of(cell_row, cell_col) <= tick;
                let score = trace.value(cell_row, cell_col);
                cells.push(record([
                    ("row", Var::Num(cell_row as f64)),
                    ("col", Var::Num(cell_col as f64)),
                    ("score", Var::Num(f64::from(score))),
                    ("filled", flag(filled)),
                    ("cursor", flag(current == Some((cell_row, cell_col)))),
                    (
                        "value",
                        if filled {
                            Var::Num(f64::from(score))
                        } else {
                            Var::Text(String::new())
                        },
                    ),
                ]));
            }
        }
        vars.insert("cells".to_owned(), Var::Records(cells));

        // One record per eastbound street: its weight, and whether the vertex
        // being scored chose it. Which colour that means is the figure's.
        let mut east = Vec::with_capacity(trace.rows * trace.cols.saturating_sub(1));
        for edge_row in 0..trace.rows {
            for edge_col in 0..trace.cols.saturating_sub(1) {
                let chosen = active.is_some_and(|step| {
                    step.from == TourFrom::Left
                        && step.row == edge_row
                        && step.col == edge_col + 1
                });
                east.push(record([
                    ("row", Var::Num(edge_row as f64)),
                    ("col", Var::Num(edge_col as f64)),
                    (
                        "weight",
                        Var::Num(f64::from(
                            trace.east[edge_row * (trace.cols - 1) + edge_col],
                        )),
                    ),
                    ("chosen", flag(chosen)),
                ]));
            }
        }
        vars.insert("east".to_owned(), Var::Records(east));

        // The same for the southbound streets, one row shorter.
        let mut south = Vec::with_capacity(trace.rows.saturating_sub(1) * trace.cols);
        for edge_row in 0..trace.rows.saturating_sub(1) {
            for edge_col in 0..trace.cols {
                let chosen = active.is_some_and(|step| {
                    step.from == TourFrom::Up
                        && step.row == edge_row + 1
                        && step.col == edge_col
                });
                south.push(record([
                    ("row", Var::Num(edge_row as f64)),
                    ("col", Var::Num(edge_col as f64)),
                    (
                        "weight",
                        Var::Num(f64::from(
                            trace.south[edge_row * trace.cols + edge_col],
                        )),
                    ),
                    ("chosen", flag(chosen)),
                ]));
            }
        }
        vars.insert("south".to_owned(), Var::Records(south));

        // Both routes are segments between vertices, so each pair is one
        // record and the figure draws it between the two centres.
        let mut path = Vec::new();
        if tick >= fill {
            for pair in revealed.windows(2) {
                path.push(segment(pair[0], pair[1]));
            }
        }
        vars.insert("path".to_owned(), Var::Records(path));

        let mut greedy = Vec::new();
        if tick >= fill {
            for pair in trace.greedy.windows(2) {
                greedy.push(segment(pair[0], pair[1]));
            }
        }
        vars.insert("greedy_segs".to_owned(), Var::Records(greedy));

        // The two candidates of the vertex being scored: the winner carries the
        // arrowhead, the loser stays faint.
        let mut arrows = Vec::new();
        let mut losers = Vec::new();
        if let Some(step) = active {
            let (r, c) = (step.row, step.col);
            if step.up.is_some() {
                let row = segment((r - 1, c), (r, c));
                if step.from == TourFrom::Up {
                    arrows.push(row);
                } else {
                    losers.push(row);
                }
            }
            if step.left.is_some() {
                let row = segment((r, c - 1), (r, c));
                if step.from == TourFrom::Left {
                    arrows.push(row);
                } else {
                    losers.push(row);
                }
            }
        }
        vars.insert("arrows".to_owned(), Var::Records(arrows));
        vars.insert("losers".to_owned(), Var::Records(losers));

        // The ring around the vertex the picture is reading.
        let ring: Vec<Record> = current
            .map(|(r, c)| {
                record([("row", Var::Num(r as f64)), ("col", Var::Num(c as f64))])
            })
            .into_iter()
            .collect();
        vars.insert("ring".to_owned(), Var::Records(ring));

        // The candidates of the vertex under the cursor, as one clause:
        // `上 8+0=8 · 左 5+0=5`. Two numbers per item, so the bag is filled
        // here; the punctuation is the copy file's.
        let mut candidates: Vec<(&'static str, i32, i32, i32)> = Vec::new();
        if let Some(step) = active {
            if let Some(up) = step.up {
                let edge = trace.south[(step.row - 1) * trace.cols + step.col];
                candidates.push(("up", up - edge, edge, up));
            }
            if let Some(left) = step.left {
                let edge = trace.east[step.row * (trace.cols - 1) + step.col - 1];
                candidates.push(("left", left - edge, edge, left));
            }
        }
        let options = copy::chain(
            DIR,
            "options",
            lang,
            candidates.len(),
            |index, vars| {
                let (word, base, edge, score) = candidates[index];
                vars.insert(
                    "from".to_owned(),
                    Var::Word(copy::case(DIR, "word", word, lang).to_owned()),
                );
                scene_figure::num(vars, "base", base);
                scene_figure::num(vars, "edge", edge);
                scene_figure::num(vars, "score", score);
            },
            vars,
        );
        scene_figure::text(vars, "options", &options);

        // Which neighbour won the vertex under the cursor.
        let chosen = match active.map(|step| step.from) {
            Some(TourFrom::Up) => "up",
            Some(TourFrom::Left) => "left",
            _ => "start",
        };
        vars.insert(
            "chosen".to_owned(),
            Var::Word(copy::case(DIR, "word", chosen, lang).to_owned()),
        );

        // The traceback's newest step: the vertex it reached, the neighbour it
        // came from and the street it collected on the way. Two names for the
        // position, because the panel stays on the sink once the fill is done.
        let (back_row, back_col, from) = match revealed.last() {
            Some(&(r, c)) => (r, c, trace.from_of(r, c)),
            None => (0, 0, TourFrom::Start),
        };
        let delta = match from {
            TourFrom::Up => {
                trace.value(back_row, back_col) - trace.value(back_row - 1, back_col)
            }
            TourFrom::Left => {
                trace.value(back_row, back_col) - trace.value(back_row, back_col - 1)
            }
            TourFrom::Start => 0,
        };
        let from_word = match from {
            TourFrom::Up => "up",
            TourFrom::Left => "left",
            TourFrom::Start => "start",
        };
        vars.insert(
            "from".to_owned(),
            Var::Word(copy::case(DIR, "word", from_word, lang).to_owned()),
        );
        scene_figure::num(vars, "back_row", back_row as f64);
        scene_figure::num(vars, "back_col", back_col as f64);
        scene_figure::num(vars, "delta", delta);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::cli::Options;
    use crate::figure_check::{number_of, text_of};
    use crate::scene::{Demo, Driver};

    /// The shell's claims: every tick lands in a stage the file has a line
    /// for, and the drawing compiles.
    #[test]
    fn the_shell_holds() {
        crate::figure_check::audit::<Tour>();
    }

    fn demo(example: Option<&str>) -> Demo {
        Demo::new(&Options {
            scene: Some("tour".to_owned()),
            example: example.map(str::to_owned),
            ..Default::default()
        })
    }

    /// Five rows, and the two counts the screen exists to compare: the optimum
    /// is worth more than the greedy walk.
    #[test]
    fn the_panel_compares_the_optimum_with_greedy() {
        let demo = demo(None);
        let last = demo.timeline_len() - 1;
        let lines = demo.stats(last, Lang::En);
        assert_eq!(lines.len(), 5);
        let state = demo.driver::<State>().expect("tour is open");
        let vars = Tour::bag(state, last, Lang::En);
        assert_eq!(number_of(&vars, "best"), 10.0);
        assert_eq!(number_of(&vars, "greedy"), 8.0);
        assert!(
            number_of(&vars, "best") > number_of(&vars, "greedy"),
            "the optimum beats the greedy walk"
        );
        assert_eq!(number_of(&vars, "row"), 2.0);
        assert_eq!(number_of(&vars, "col"), 2.0);
        assert_eq!(number_of(&vars, "value"), 10.0);
    }

    /// The opening tick asks the question; a later fill tick names the vertex
    /// and both candidates; the closing tick compares the two routes.
    #[test]
    fn the_line_reads_the_vertex_and_both_routes() {
        let demo = demo(None);
        let opening = copy::lookup(DIR, "question", Lang::Zh).expect("the question");
        assert_eq!(demo.narration(0, Lang::Zh), opening);
        let state = demo.driver::<State>().expect("tour is open");
        // Vertex (1,1): from above 8-6=2, from the left 0+5=5.
        let vars = Tour::bag(state, 4, Lang::Zh);
        assert_eq!(number_of(&vars, "row"), 1.0);
        assert_eq!(number_of(&vars, "col"), 1.0);
        assert_eq!(number_of(&vars, "value"), 5.0);
        let clause = text_of(&vars, "options");
        assert!(clause.contains('5'), "{clause}");
        assert!(clause.contains('2'), "{clause}");
        let last = demo.timeline_len() - 1;
        let done = Tour::bag(state, last, Lang::Zh);
        assert_eq!(number_of(&done, "best"), 10.0);
        assert_eq!(number_of(&done, "greedy"), 8.0);
        let line = demo.narration(last, Lang::Zh);
        assert!(line.contains("10"), "{line}");
        assert!(line.contains('8'), "{line}");
    }

    /// Every still draws every vertex and every street weight, so no tick can
    /// borrow a slot from the one before it.
    #[test]
    fn every_still_draws_the_whole_grid() {
        let state = State::at(0);
        let trace = &state.trace;
        let runs = trace.rows * trace.cols
            + trace.rows * (trace.cols - 1)
            + (trace.rows - 1) * trace.cols;
        for tick in 0..state.timeline_len() {
            let vars = Tour::bag(&state, tick, Lang::Zh);
            assert_eq!(
                crate::figure_check::rows_of(&vars, "cells").len(),
                trace.rows * trace.cols,
                "tick {tick}"
            );
            assert_eq!(
                crate::figure_check::labels_of(&Tour::still(&state, tick, Lang::Zh))
                    .len(),
                runs,
                "tick {tick}"
            );
        }
    }

    /// Two ticks in a row are two pictures: a still that ignored its tick would
    /// draw the same one all the way through.
    #[test]
    fn the_picture_moves_with_the_tick() {
        let state = State::at(0);
        let last = state.timeline_len() - 1;
        let words = |tick: usize| -> Vec<String> {
            crate::figure_check::labels_of(&Tour::still(&state, tick, Lang::Zh))
        };
        assert_ne!(words(1), words(2));
        assert_ne!(words(0), words(last));
    }
}
