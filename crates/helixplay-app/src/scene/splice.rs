//! Spliced alignment: the cDNA read back onto the genome it came from.
//!
//! The same table as the other alignment screens, with a fourth move: between a
//! `GT` and an `AG` the path may jump, and that jump pays one fixed fee however
//! many letters it skips. The bar's button walks two models over one pair of
//! sequences — plain (gaps priced per column, which answers with a single exon)
//! and splice (the jump, which finds both). `GT` and `AG` are coloured in the
//! header at all times: without them this is just a second alignment table.
//!
//! The picture is `assets/scenes/splice/figure.hxs`, the words and the stage
//! table are the copy files beside it; what is left here is this screen's panel,
//! its one button and the sentence each tick says.

use helixlang::{Record, Var, Vars, record};
use helixplay_core::splice::{self, Move, SpliceTrace};

use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{Category, Knob, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// This screen's copy and figure directory, `assets/scenes/splice/`.
const DIR: &str = "splice";

/// A full-width grid with a footer band under it.
const PAGE: Template = Template::Figure;

/// Bar knob: which moves the table offers.
const MODEL_LABEL: Phrase = Phrase::asset(DIR, "knob.model");

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Splice, Category::Pairwise, PAGE);

/// What this screen offers and how it says it.
pub struct Splice;

/// The open specimen and its run.
pub type State = Story<Splice>;

impl Model for Splice {
    type Trace = SpliceTrace;
    type Example = splice::Example;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Splice;
    /// Every mark is `assets/scenes/splice/figure.hxs`.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Splice));
    /// A cell may print a blank, but a tick carries the same marks as the next:
    /// every list is the table's or the result's, and both are fixed per run.
    const POOL: Pool = Pool::Same;
    /// One cell is one number in a grid already on screen.
    const SPEED: f32 = 4.0;

    runs!(
        |example| splice::trace(example, splice::Model::Plain),
        |trace| trace.timeline_len()
    );

    /// A chosen model outlives `E`: the next specimen is read under the model
    /// the old trace carried.
    fn retrace(example: &'static Self::Example, previous: &Self::Trace) -> Self::Trace {
        splice::trace(example, previous.model)
    }

    /// Which sentence this tick says: the opening question, a border or an
    /// inside cell the fill is writing (with or without a splice candidate), a
    /// cell the traceback walks (a splice or an ordinary move), and the closing
    /// line for each model.
    ///
    /// The traceback's two cases that differ only in the panel's last row are
    /// named apart — `back` and `back.some` — because a row that names the
    /// splices read so far must appear as soon as one has been revealed.
    fn stage(trace: &SpliceTrace, tick: usize) -> Option<&'static str> {
        let fill = trace.fill_steps();
        if tick == 0 && fill > 0 {
            return Some("ask");
        }
        if tick + 1 >= trace.timeline_len() {
            return Some(if trace.is_plain() {
                "done.plain"
            } else {
                "done.splice"
            });
        }
        if tick < fill {
            let step = trace.steps.get(tick);
            if step.is_some_and(|step| step.from == Move::Border) {
                return Some("fill.border");
            }
            return Some(if step.is_some_and(|step| step.jump.is_some()) {
                "fill.cell.try"
            } else {
                "fill.cell"
            });
        }
        let from = trace
            .path
            .get(tick - fill)
            .map(|&(row, col)| trace.from_of(row, col));
        if matches!(from, Some(Move::Jump(_))) {
            return Some("back.jump");
        }
        let (_, jumps, _) = revealed(trace, tick);
        Some(if jumps > 0 { "back.some" } else { "back" })
    }

    /// The walk's numbers, one record per cell, and the words its sentences
    /// quote.
    ///
    /// The grid — every cell, both headers, the two result rows, the cursor, the
    /// path, the splice line under a row and the three ordinary routes into a
    /// cell — is `figure.hxs`'s; what is this screen's is the panel (the best
    /// score, the letters covered, the splices taken) and the numbers the
    /// sentences name. No colour leaves this function.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let fill = trace.fill_steps();
        let current = if tick < fill {
            trace.cell_of(tick)
        } else {
            trace.revealed_path(tick).last().copied()
        };
        let step = trace.steps.get(tick.min(fill.saturating_sub(1)));

        scene_figure::num(vars, "rows", trace.rows as f64);
        scene_figure::num(vars, "cols", trace.cols as f64);
        scene_figure::text(
            vars,
            "model",
            copy::case(DIR, "model", model_key(trace.model), lang),
        );

        // The words a sentence quotes, whether this tick says them or not: a
        // template that names one is a key the file resolved.
        for key in [
            "diag", "up", "left", "jump", "back", "site", "skip", "letters", "start",
        ] {
            scene_figure::text(vars, key, copy::case(DIR, "word", key, lang));
        }

        if let Some((row, col)) = current {
            scene_figure::num(vars, "row", row as f64);
            scene_figure::num(vars, "col", col as f64);
            let cell = copy::say(DIR, "cell", lang, vars);
            scene_figure::text(vars, "cell", &cell);
            scene_figure::num(vars, "value", f64::from(trace.value(row, col)));
            let from = if tick < fill {
                step.map(|step| step.from)
            } else {
                Some(trace.from_of(row, col))
            };
            if let Some(from) = from {
                let direction = direction_key(from, tick < fill);
                scene_figure::text(
                    vars,
                    "direction",
                    copy::case(DIR, "word", direction, lang),
                );
                let reason = reason_text(trace, from, row, col, lang, vars);
                scene_figure::text(vars, "reason", &reason);
            }
        }

        if tick < fill
            && let Some(step) = step
        {
            scene_figure::num(vars, "d", f64::from(step.diag));
            scene_figure::num(vars, "u", f64::from(step.up));
            scene_figure::num(vars, "l", f64::from(step.left));
            if let Some((_, value)) = step.jump {
                scene_figure::num(vars, "jv", f64::from(value));
            }
        }

        let (covered, jumps, skipped) = revealed(trace, tick);
        let score = if tick < fill {
            trace.running_best(tick)
        } else {
            trace.best_score
        };
        for (name, value) in [
            ("score", f64::from(score)),
            ("covered", covered as f64),
            ("total", trace.cdna.len() as f64),
            ("jumps", jumps as f64),
            ("skipped", skipped as f64),
        ] {
            scene_figure::num(vars, name, value);
        }

        let (positive, negative) = spans(trace);
        scene_figure::num(vars, "span_pos", f64::from(positive));
        scene_figure::num(vars, "span_neg", f64::from(negative));
        scene_figure::num(vars, "glyph_count", trace.columns.len() as f64);

        let cells: Vec<Record> = (0..trace.rows)
            .flat_map(|row| (0..trace.cols).map(move |col| (row, col)))
            .map(|(row, col)| {
                let filled = trace.step_of(row, col) <= tick;
                let score = trace.value(row, col);
                record([
                    ("row", Var::Num(row as f64)),
                    ("col", Var::Num(col as f64)),
                    (
                        "value",
                        if filled {
                            Var::Num(f64::from(score))
                        } else {
                            Var::Text(String::new())
                        },
                    ),
                    ("score", Var::Num(f64::from(score))),
                    ("filled", scene_figure::flag(filled)),
                ])
            })
            .collect();
        vars.insert("cells".to_owned(), Var::Records(cells));

        let head_cols: Vec<Record> = (1..trace.cols)
            .map(|col| {
                let (site, intron) = header_flags(trace, col);
                record([
                    (
                        "letter",
                        Var::Text((trace.genome.residue(col - 1) as char).to_string()),
                    ),
                    ("site", scene_figure::flag(site)),
                    ("intron", scene_figure::flag(intron)),
                ])
            })
            .collect();
        vars.insert("head_cols".to_owned(), Var::Records(head_cols));

        let head_rows: Vec<Record> = (1..trace.rows)
            .map(|row| {
                record([(
                    "letter",
                    Var::Text((trace.cdna.residue(row - 1) as char).to_string()),
                )])
            })
            .collect();
        vars.insert("head_rows".to_owned(), Var::Records(head_rows));

        let reached = trace.revealed_columns(tick);
        let aligned: Vec<Record> = (0..trace.columns.len())
            .map(|index| {
                let column = trace.columns[index];
                let revealed = index < reached;
                let glyph = |line: usize| {
                    if !revealed {
                        Var::Text(String::new())
                    } else if column.is_jump() {
                        Var::Text("..".to_owned())
                    } else if line == 0 {
                        Var::Text(column.cdna_char().to_string())
                    } else {
                        Var::Text(column.genome_char().to_string())
                    }
                };
                record([
                    ("top", glyph(0)),
                    ("bottom", glyph(1)),
                    ("revealed", scene_figure::flag(revealed)),
                    ("jump", scene_figure::flag(revealed && column.is_jump())),
                    ("gap", scene_figure::flag(revealed && column.is_gap())),
                    ("match", scene_figure::flag(revealed && column.is_match())),
                ])
            })
            .collect();
        vars.insert("aligned".to_owned(), Var::Records(aligned));
        scene_figure::text(vars, "tag_top", if reached > 0 { "c" } else { "" });
        scene_figure::text(vars, "tag_bottom", if reached > 0 { "g" } else { "" });

        let (mut segments, mut path_jumps) = (Vec::new(), Vec::new());
        for pair in trace.revealed_path(tick).windows(2) {
            let (from, to) = (pair[0], pair[1]);
            match trace.from_of(to.0, to.1) {
                Move::Jump(start) => path_jumps.push(record([
                    ("row", Var::Num(to.0 as f64)),
                    ("c1", Var::Num(start as f64)),
                    ("c2", Var::Num(to.1 as f64)),
                ])),
                _ => segments.push(record([
                    ("r1", Var::Num(from.0 as f64)),
                    ("c1", Var::Num(from.1 as f64)),
                    ("r2", Var::Num(to.0 as f64)),
                    ("c2", Var::Num(to.1 as f64)),
                ])),
            }
        }
        vars.insert("segments".to_owned(), Var::Records(segments));
        vars.insert("path_jumps".to_owned(), Var::Records(path_jumps));

        let (mut win, mut lose, mut jump_try) = (Vec::new(), Vec::new(), Vec::new());
        if tick < fill
            && let Some(step) = step
            && step.from != Move::Border
        {
            let routes = [
                (
                    Move::Diag,
                    step.row.wrapping_sub(1),
                    step.col.wrapping_sub(1),
                ),
                (Move::Up, step.row.wrapping_sub(1), step.col),
                (Move::Left, step.row, step.col.wrapping_sub(1)),
            ];
            for (kind, row, col) in routes {
                if row >= trace.rows || col >= trace.cols {
                    continue;
                }
                let route = record([
                    ("r1", Var::Num(row as f64)),
                    ("c1", Var::Num(col as f64)),
                    ("r2", Var::Num(step.row as f64)),
                    ("c2", Var::Num(step.col as f64)),
                ]);
                if step.from == kind {
                    win.push(route);
                } else {
                    lose.push(route);
                }
            }
            if let Some((start, _)) = step.jump {
                jump_try.push(record([
                    ("row", Var::Num(step.row as f64)),
                    ("c1", Var::Num(start as f64)),
                    ("c2", Var::Num(step.col as f64)),
                    (
                        "won",
                        scene_figure::flag(matches!(step.from, Move::Jump(_))),
                    ),
                ]));
            }
        }
        vars.insert("win".to_owned(), Var::Records(win));
        vars.insert("lose".to_owned(), Var::Records(lose));
        vars.insert("jump_try".to_owned(), Var::Records(jump_try));

        let sites: Vec<Record> = trace
            .sites
            .iter()
            .map(|site| {
                record([
                    ("c1", Var::Num(site.start as f64)),
                    ("c2", Var::Num((site.end + 2) as f64)),
                ])
            })
            .collect();
        vars.insert("sites".to_owned(), Var::Records(sites));

        let cursor = |cell: Option<(usize, usize)>| match cell {
            Some((row, col)) => (vec![row as f32], vec![col as f32]),
            None => (Vec::new(), Vec::new()),
        };
        let (cur_row, cur_col) = cursor(current);
        vars.insert("cur_row".to_owned(), Var::Nums(cur_row));
        vars.insert("cur_col".to_owned(), Var::Nums(cur_col));
        let (ring_row, ring_col) = if tick >= fill {
            cursor(current)
        } else {
            cursor(None)
        };
        vars.insert("ring_row".to_owned(), Var::Nums(ring_row));
        vars.insert("ring_col".to_owned(), Var::Nums(ring_col));
    }

    /// The one button: which moves the table offers.
    fn knobs(story: &Story<Self>, lang: Lang) -> Vec<Knob> {
        let value = copy::case(DIR, "model", model_key(story.trace.model), lang);
        vec![Knob::new(MODEL_LABEL, value)]
    }

    /// The other model, and the run recomputed under it.
    fn turn(story: &mut Story<Self>, index: usize) {
        if index != 0 {
            return;
        }
        let model = story.trace.model.next();
        let example = story.example();
        story.trace = splice::trace(example, model);
    }
}

/// The copy file's word for a model.
fn model_key(model: splice::Model) -> &'static str {
    match model {
        splice::Model::Plain => "plain",
        splice::Model::Splice => "splice",
    }
}

/// cDNA letters, splices and skipped letters the revealed path accounts for.
fn revealed(trace: &SpliceTrace, tick: usize) -> (usize, usize, usize) {
    let columns = &trace.columns[..trace.revealed_columns(tick)];
    let covered = columns
        .iter()
        .filter(|column| column.cdna.is_some())
        .count();
    let jumps = columns.iter().filter(|column| column.is_jump()).count();
    let skipped = columns
        .iter()
        .filter(|column| column.is_jump())
        .map(|column| column.jump - 4)
        .sum();
    (covered, jumps, skipped)
}

/// Largest positive and negative magnitude, used to colour cells by sign.
fn spans(trace: &SpliceTrace) -> (i32, i32) {
    let mut positive = 1;
    let mut negative = 1;
    for step in &trace.steps {
        positive = positive.max(step.value);
        negative = negative.max(-step.value);
    }
    (positive, negative)
}

/// Header flags for genome column `col` (1-based): the two site pairs are warm,
/// the intron between them dim, exons accent.
fn header_flags(trace: &SpliceTrace, col: usize) -> (bool, bool) {
    let index = col - 1;
    for site in &trace.sites {
        if index == site.start
            || index == site.start + 1
            || index == site.end
            || index == site.end + 1
        {
            return (true, false);
        }
        if index > site.start && index < site.end + 2 {
            return (false, true);
        }
    }
    (false, false)
}

/// The word a sentence calls the move that reached a cell.
///
/// The fill and the traceback say the same move differently at the start: while
/// filling, a zero cell is still the table's start; walking back, it is the
/// diagonal the path takes.
fn direction_key(from: Move, filling: bool) -> &'static str {
    match (from, filling) {
        (Move::Zero, true) | (Move::Border, true) => "start",
        (Move::Diag, _) | (Move::Zero, false) | (Move::Border, false) => "diag",
        (Move::Jump(_), _) => "jump",
        (Move::Up, _) => "up",
        (Move::Left, _) => "left",
    }
}

/// What the move into a cell did, as a sentence.
fn reason_text(
    trace: &SpliceTrace,
    from: Move,
    row: usize,
    col: usize,
    lang: Lang,
    vars: &mut Vars,
) -> String {
    match from {
        Move::Diag => {
            let key = if trace.cdna.residue(row - 1) == trace.genome.residue(col - 1) {
                "same"
            } else {
                "sub"
            };
            copy::case(DIR, "reason", key, lang).to_owned()
        }
        Move::Jump(start) => {
            scene_figure::num(vars, "jump_skipped", (col - start - 4) as f64);
            copy::say(DIR, "reason.skip", lang, vars)
        }
        Move::Up | Move::Left => copy::case(DIR, "reason", "gap", lang).to_owned(),
        Move::Zero => copy::case(DIR, "reason", "restart", lang).to_owned(),
        Move::Border => copy::case(DIR, "word", "start", lang).to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::cli::Options;
    use crate::figure_check::{labels_of, number_of};
    use crate::scene::Driver;

    fn state() -> State {
        State::new(&Options::default())
    }

    #[test]
    fn the_shell_holds() {
        crate::figure_check::audit::<Splice>();
    }

    #[test]
    fn the_panel_counts_the_path_and_the_splice() {
        let plain = state();
        let last = plain.timeline_len() - 1;
        let vars = Splice::vars(&plain, last, Lang::Zh);
        assert_eq!(number_of(&vars, "covered"), 9.0);
        assert_eq!(number_of(&vars, "total"), 16.0);
        assert_eq!(number_of(&vars, "jumps"), 0.0);

        let mut state = state();
        state.turn(0);
        let last = state.timeline_len() - 1;
        let vars = Splice::vars(&state, last, Lang::Zh);
        assert_eq!(number_of(&vars, "covered"), 16.0);
        assert_eq!(number_of(&vars, "jumps"), 1.0);
        assert_eq!(number_of(&vars, "skipped"), 12.0);
        assert_eq!(state.stats(last, Lang::Zh).len(), 4);
    }

    #[test]
    fn the_picture_changes_with_the_tick() {
        let state = state();
        let first = Splice::still(&state, 0, Lang::Zh);
        let last = Splice::still(&state, state.timeline_len() - 1, Lang::Zh);
        assert_ne!(labels_of(&first), labels_of(&last));
    }
}
