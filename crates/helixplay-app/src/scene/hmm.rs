//! Hidden Markov model: the state you cannot see, guessed from the letters.
//!
//! Two states, one observation per column, and a table only two rows tall. The
//! scene is the smallest honest HMM: the reader watches evidence arrive one
//! symbol at a time, sees both hypotheses priced in the same column, and then
//! walks the arrows back to read the decoding.
//!
//! The timeline is columns, not cells. The two states in one column do not
//! depend on each other — each looks only at the column before it — so scoring
//! them on separate ticks would invent an order that is not in the algorithm.
//!
//! This file owns the arithmetic and the one judgement no file can make: which
//! stage a tick belongs to. The grid, the letters, the four routes into every
//! column, the verdict strip and the legend are `assets/scenes/hmm/figure.hxs`;
//! the sentences and the script are the `copy.*.txt` beside it.

use helixlang::{Record, Var, Vars, record};
use helixplay_core::hmm::{Example, STATES, Stage, Trace, trace};

use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_figure::flag;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// One band of columns, one row per state: a picture with a caption band under
/// it, so the template keeps the strip and the closing line.
const PAGE: Template = Template::FigureCaption;

/// This screen's copy directory, `assets/scenes/hmm/`.
const DIR: &str = "hmm";

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Hmm, Category::Probability, PAGE);

/// What this screen offers and how it says it.
///
/// The walk — which example is open, its run, the rebuild after a switch —
/// belongs to [`Story`]. This type holds only what `hmm` is: the two examples,
/// this tick's numbers, and the stage that names which line the file says.
pub struct Hmm;

/// The open specimen and its run.
pub type State = Story<Hmm>;

impl Model for Hmm {
    type Trace = Trace;
    type Example = Example;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Hmm;
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Hmm));
    const POOL: Pool = Pool::Grows;
    // Two numbers a column, so a walk is a little slower than a grid cell.
    const SPEED: f32 = 2.0;

    runs!(|example| trace(example), |trace| trace.timeline_len());

    /// Which line this tick says: the question before anything is priced, a
    /// column being scored, a step of the walk back, and the closing sentence
    /// once the walk reaches the first column.
    fn stage(trace: &Trace, tick: usize) -> Option<&'static str> {
        let tick = tick.min(trace.timeline_len() - 1);
        Some(match trace.stage_at(tick) {
            Stage::Ask => "ask",
            Stage::Fill(_) => "fill",
            Stage::Back(0) | Stage::Done => "back.last",
            Stage::Back(_) => "back",
        })
    }

    /// Every number this tick has: the scored cells, the observation letters,
    /// the four routes into each column, the verdict squares, the panel's
    /// readings and the words the spoken line quotes.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let example = story.example();
        let trace = &story.trace;
        let tick = tick.min(trace.timeline_len() - 1);
        let stage = trace.stage_at(tick);
        let columns = trace.columns();
        let filled = trace.filled(tick);
        let current = match stage {
            Stage::Fill(column) => Some(column),
            _ => None,
        };
        let reached = match stage {
            Stage::Back(column) => Some(column),
            Stage::Done => Some(0),
            _ => None,
        };
        let final_tick = trace.is_final(tick);
        let path = trace.path();

        // The state names, in the reader's language, keyed by the example's own
        // words: `state.fair`, `state.island`.
        let names = [
            copy::case(DIR, "state", example.names[0], lang),
            copy::case(DIR, "state", example.names[1], lang),
        ];
        scene_figure::text(vars, "state0", names[0]);
        scene_figure::text(vars, "state1", names[1]);
        // The opening question is the specimen's own line; the core question is
        // the one sentence the dump always prints, kept verbatim.
        scene_figure::text(
            vars,
            "opening",
            copy::case(DIR, "opening", example.id, lang),
        );

        scene_figure::num(vars, "columns", columns as f64);
        scene_figure::num(vars, "filled", filled as f64);
        let (d0, d1) = match filled.checked_sub(1) {
            Some(column) => (
                trace.delta(column, 0).unwrap_or(0.0),
                trace.delta(column, 1).unwrap_or(0.0),
            ),
            None => (0.0, 0.0),
        };
        scene_figure::num(vars, "d0", d0);
        scene_figure::num(vars, "d1", d1);
        scene_figure::num(vars, "score", trace.score());

        // The two row labels: their names are the data's, their ink is the
        // page's, so the figure only has to read a word.
        let states: Vec<Record> = (0..STATES)
            .map(|state| {
                record([
                    ("name", Var::Text(names[state].to_owned())),
                    ("ink", Var::Word(state_ink(state).to_owned())),
                    ("row", Var::Num(state as f64)),
                ])
            })
            .collect();
        vars.insert("states".to_owned(), Var::Records(states));

        // One letter per column; `done` and `now` say how it is inked.
        let letters: Vec<Record> = (0..columns)
            .map(|column| {
                let symbol = trace.symbols()[column];
                record([
                    ("column", Var::Num(column as f64)),
                    ("letter", Var::Text((symbol as char).to_string())),
                    ("ink", Var::Word(symbol_ink(symbol).to_owned())),
                    ("done", flag(column < filled)),
                    ("now", flag(current == Some(column))),
                ])
            })
            .collect();
        vars.insert("letters".to_owned(), Var::Records(letters));

        // A cell is in the bag only once it has been priced: an unpriced cell
        // is not a zero, it is nothing, and the test pool grows with the fill.
        let mut cells: Vec<Record> = Vec::with_capacity(filled * STATES);
        for column in 0..filled {
            for state in 0..STATES {
                cells.push(record([
                    ("column", Var::Num(column as f64)),
                    ("state", Var::Num(state as f64)),
                    ("value", Var::Num(trace.delta(column, state).unwrap_or(0.0))),
                    ("now", flag(current == Some(column))),
                    (
                        "onpath",
                        flag(final_tick && path.get(column) == Some(&state)),
                    ),
                ]));
            }
        }
        vars.insert("cells".to_owned(), Var::Records(cells));

        // One square per column: always a faint frame, and the verdict's ink
        // only for the columns the walk has already assigned.
        let spots: Vec<Record> = (0..columns)
            .map(|column| {
                let decided = reached.is_some_and(|from| column >= from);
                let state = if decided { path[column] } else { 0 };
                record([
                    ("column", Var::Num(column as f64)),
                    ("state", Var::Num(state as f64)),
                    ("decided", flag(decided)),
                ])
            })
            .collect();
        vars.insert("spots".to_owned(), Var::Records(spots));

        // The four routes into every column. A route is inked while its column
        // is being priced (the winner) or once the walk has assigned it (the
        // path); everything else is transparent, so it draws no mark at all.
        let mut arrows: Vec<Record> = Vec::new();
        for column in 1..columns {
            for from in 0..STATES {
                for to in 0..STATES {
                    let on_path = path.get(column) == Some(&to)
                        && path.get(column - 1) == Some(&from);
                    let walked = reached.is_some_and(|first| column >= first) && on_path;
                    let chosen =
                        current == Some(column) && trace.from(column, to) == from;
                    arrows.push(record([
                        ("column", Var::Num(column as f64)),
                        ("from", Var::Num(from as f64)),
                        ("to", Var::Num(to as f64)),
                        ("walked", flag(walked)),
                        ("chosen", flag(chosen)),
                    ]));
                }
            }
        }
        vars.insert("arrows".to_owned(), Var::Records(arrows));

        // The spoken line: a column's two hypotheses, a step of the walk, or
        // the whole path. The words are the copy file's; this only names which
        // numbers and which two state names it quotes.
        match stage {
            Stage::Fill(column) => {
                let best = trace.best(column);
                let other = 1 - best;
                scene_figure::num(vars, "column", (column + 1) as f64);
                scene_figure::text(
                    vars,
                    "symbol",
                    &(trace.symbols()[column] as char).to_string(),
                );
                scene_figure::text(vars, "best_state", names[best]);
                scene_figure::text(vars, "other_state", names[other]);
                scene_figure::num(
                    vars,
                    "best_score",
                    trace.delta(column, best).unwrap_or(0.0),
                );
                scene_figure::num(
                    vars,
                    "other_score",
                    trace.delta(column, other).unwrap_or(0.0),
                );
                scene_figure::text(
                    vars,
                    "best_from",
                    &origin(trace, column, best, lang),
                );
                scene_figure::text(
                    vars,
                    "other_from",
                    &origin(trace, column, other, lang),
                );
            }
            Stage::Back(column) if column > 0 => {
                scene_figure::num(vars, "column", (column + 1) as f64);
                scene_figure::text(vars, "state", names[path[column]]);
                scene_figure::text(vars, "source", names[path[column - 1]]);
            }
            _ => {}
        }

        if final_tick {
            let pieces = segments(trace);
            let run_line = copy::chain(
                DIR,
                "run",
                lang,
                pieces.len(),
                |index, vars| {
                    let (state, start, length) = pieces[index];
                    scene_figure::text(vars, "name", names[state]);
                    scene_figure::num(vars, "start", (start + 1) as f64);
                    scene_figure::num(vars, "end", (start + length) as f64);
                },
                vars,
            );
            scene_figure::text(vars, "runs", &run_line);
        }
        // The closing sentence is the last stage's own words, printed under the
        // picture as well as spoken; on every other tick the line is empty.
        let closing = if final_tick {
            copy::say(DIR, "nar.summary", lang, vars)
        } else {
            String::new()
        };
        scene_figure::text(vars, "closing", &closing);
    }
}

/// How the predecessor of `state` in `column` is said: the initial words on the
/// first column, otherwise "from <name>".
fn origin(trace: &Trace, column: usize, state: usize, lang: Lang) -> String {
    if column == 0 {
        copy::sentence(DIR, "origin", lang).to_owned()
    } else {
        let mut one = Vars::new();
        scene_figure::text(
            &mut one,
            "state",
            copy::case(
                DIR,
                "state",
                trace.example().names[trace.from(column, state)],
                lang,
            ),
        );
        copy::say(DIR, "from.state", lang, &one)
    }
}

/// One run of a state in the decoding: `fair 1-5`.
fn segments(trace: &Trace) -> Vec<(usize, usize, usize)> {
    let mut out: Vec<(usize, usize, usize)> = Vec::new();
    for (column, state) in trace.path().iter().enumerate() {
        match out.last_mut() {
            Some((held, _, length)) if *held == *state => *length += 1,
            _ => out.push((*state, column, 1)),
        }
    }
    out
}

/// Ink of a hidden state: the first is the accent, the second the warm hue.
fn state_ink(state: usize) -> &'static str {
    if state == 0 { "accent" } else { "warm" }
}

/// Ink of one observation: bases keep the wheel's palette, faces stay grey.
fn symbol_ink(symbol: u8) -> &'static str {
    match symbol {
        b'T' | b'U' => "base_u",
        b'C' => "base_c",
        b'A' => "base_a",
        b'G' => "base_g",
        _ => "text_secondary",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::figure_check::{labels_of, number_of, rows_of, text_of, word_of};
    use crate::scene::Driver;

    /// The shell's claims: every tick lands in a stage the file has a line for,
    /// and the drawing compiles.
    #[test]
    fn the_shell_holds() {
        crate::figure_check::audit::<Hmm>();
    }

    /// The walk scores columns and then reads them back; the last tick is the
    /// first column again, so the closing sentence and the finished strip are
    /// the same picture.
    #[test]
    fn the_timeline_fills_then_walks_back() {
        let story = State::at(0);
        let columns = story.trace.columns();
        assert_eq!(story.timeline_len(), 2 * columns + 1);
        assert_eq!(Hmm::stage(&story.trace, 0), Some("ask"));
        assert_eq!(Hmm::stage(&story.trace, 1), Some("fill"));
        assert_eq!(Hmm::stage(&story.trace, columns), Some("fill"));
        assert_eq!(Hmm::stage(&story.trace, columns + 1), Some("back"));
        assert_eq!(Hmm::stage(&story.trace, 2 * columns), Some("back.last"));
        assert_eq!(story.phase(0), crate::scene_phase::Phase::Fill);
        assert_eq!(story.phase(columns), crate::scene_phase::Phase::Fill);
        assert_eq!(story.phase(columns + 1), crate::scene_phase::Phase::Trace);
        assert_eq!(
            story.phase(story.timeline_len() - 1),
            crate::scene_phase::Phase::Trace
        );
    }

    /// A cell appears only once its column has been priced, and its number is
    /// the trace's own delta — not a value the screen recomputed.
    #[test]
    fn the_grid_fills_one_column_at_a_time() {
        let story = State::at(0);
        let columns = story.trace.columns();
        let vars = Hmm::vars(&story, 0, Lang::En);
        assert_eq!(rows_of(&vars, "cells").len(), 0);
        let one = Hmm::vars(&story, 1, Lang::En);
        let cells = rows_of(&one, "cells");
        assert_eq!(cells.len(), 2);
        for (state, cell) in cells.iter().enumerate() {
            assert_eq!(
                number_of(cell, "value"),
                story.trace.delta(0, state).unwrap()
            );
        }
        let filled = Hmm::vars(&story, columns, Lang::En);
        assert_eq!(rows_of(&filled, "cells").len(), 2 * columns);
    }

    /// Before the walk no square is decided; on the last tick every one is.
    #[test]
    fn the_verdict_strip_waits_for_the_walk_back() {
        let story = State::at(0);
        let columns = story.trace.columns();
        let spots = Hmm::vars(&story, columns, Lang::En);
        assert!(
            rows_of(&spots, "spots")
                .iter()
                .all(|row| number_of(row, "decided") == 0.0)
        );
        let last = Hmm::vars(&story, 2 * columns, Lang::En);
        assert!(
            rows_of(&last, "spots")
                .iter()
                .all(|row| number_of(row, "decided") == 1.0)
        );
    }

    /// While a column is priced, exactly the two winning routes into it carry
    /// ink; the other two are transparent.
    #[test]
    fn only_the_winners_routes_are_inked() {
        let story = State::at(0);
        let columns = story.trace.columns();
        let vars = Hmm::vars(&story, 2, Lang::En);
        let arrows = rows_of(&vars, "arrows");
        assert_eq!(arrows.len(), 4 * (columns - 1));
        let chosen: Vec<_> = arrows
            .iter()
            .filter(|row| number_of(row, "chosen") > 0.0)
            .collect();
        assert_eq!(chosen.len(), 2);
        for row in chosen {
            assert_eq!(number_of(row, "column"), 1.0);
        }
    }

    /// Four rows every tick, and the score row is the dash until the walk ends.
    #[test]
    fn the_panel_counts_columns_and_shows_the_score_only_at_the_end() {
        let story = State::at(0);
        let columns = story.trace.columns();
        let opening = Hmm::vars(&story, 0, Lang::En);
        let first = story.stats(0, Lang::En);
        assert_eq!(first.len(), 4);
        assert_eq!(
            first[1],
            copy::say(DIR, "stat.read.line", Lang::En, &opening)
        );
        assert_eq!(
            first[3],
            copy::say(DIR, "stat.score.blank", Lang::En, &opening)
        );
        let last = 2 * columns;
        let ending = Hmm::vars(&story, last, Lang::En);
        let rows = story.stats(last, Lang::En);
        assert_eq!(rows.len(), 4);
        assert_eq!(
            rows[3],
            copy::say(DIR, "stat.score.line", Lang::En, &ending)
        );
        assert_eq!(rows[1], copy::say(DIR, "stat.read.line", Lang::En, &ending));
    }

    /// The first tick asks the specimen's question; the last says the path and
    /// prints the same sentence under the picture.
    #[test]
    fn the_first_and_last_ticks_say_the_files_lines() {
        let story = State::at(0);
        let opening = Hmm::vars(&story, 0, Lang::Zh);
        assert_eq!(
            story.narration(0, Lang::Zh),
            copy::say(DIR, "nar.ask", Lang::Zh, &opening)
        );
        assert!(!story.narration(0, Lang::Zh).trim().is_empty());

        let last = story.timeline_len() - 1;
        let vars = Hmm::vars(&story, last, Lang::Zh);
        assert_eq!(
            story.narration(last, Lang::Zh),
            copy::say(DIR, "nar.summary", Lang::Zh, &vars)
        );
        assert_eq!(text_of(&vars, "closing"), story.narration(last, Lang::Zh));
    }

    /// The two state names are the file's, reached through the example's own
    /// words rather than a list this screen keeps.
    #[test]
    fn the_state_names_are_the_files() {
        let story = State::at(1);
        let vars = Hmm::vars(&story, 0, Lang::Zh);
        let states = rows_of(&vars, "states");
        assert_eq!(states.len(), 2);
        for (state, entry) in states.iter().enumerate() {
            assert_eq!(
                word_of(entry, "name"),
                copy::case(DIR, "state", story.example().names[state], Lang::Zh)
            );
        }
    }

    /// Two ticks in a row are two pictures; a still that ignored its tick would
    /// draw the same one all the way through.
    #[test]
    fn the_picture_moves_with_the_tick() {
        let story = State::at(0);
        let last = story.timeline_len() - 1;
        let first = labels_of(&Hmm::still(&story, 0, Lang::Zh));
        let end = labels_of(&Hmm::still(&story, last, Lang::Zh));
        assert_ne!(first, end);
        assert_eq!(first, labels_of(&Hmm::still(&story, 0, Lang::Zh)));
    }

    /// The island is the longer run, and its own two names reach the picture.
    #[test]
    fn the_second_specimen_is_a_different_run() {
        let casino = State::at(0);
        let island = State::at(1);
        assert_eq!(casino.trace.columns(), 12);
        assert_eq!(island.trace.columns(), 23);
        assert_ne!(
            labels_of(&Hmm::still(&casino, 0, Lang::Zh)),
            labels_of(&Hmm::still(&island, 0, Lang::Zh))
        );
    }

    /// The last tick names the runs one-based, and the closing sentence carries
    /// the same numbers as the panel.
    #[test]
    fn the_closing_sentence_names_the_runs() {
        let story = State::at(0);
        let last = story.timeline_len() - 1;
        let vars = Hmm::vars(&story, last, Lang::Zh);
        let runs = text_of(&vars, "runs");
        assert!(!runs.is_empty(), "the path has at least one run");
        assert_eq!(segments(&story.trace).len(), 2, "fair then loaded");
        assert!(runs.contains("1-5"), "{runs}");
        assert!(runs.contains("6-12"), "{runs}");
    }
}
