//! The alignment grid: one picture, read by three screens.
//!
//! `edit` counts edits, `dp` names the recurrence, `align` reads a cell as a
//! score. The drawing is one file — `assets/scenes/edit/figure.hxs` — and the
//! numbers it reads are one bag, so they are worked out once, here. What is
//! particular to a screen is its panel and what its stages are called; that
//! stays in each screen's own `facts`, which calls this first.
//!
//! The grid's arithmetic is the picture's: which cell the walk is on, how the
//! cells are shaded, where the result rows sit, and the words a sentence quotes
//! about a cell. Nothing here decides *which* sentence is said — that is the
//! stage, and the stage is the screen's.

use helixlang::{Record, Var, Vars, record};
use helixplay_core::align::{AlignTrace, StepFrom};

use crate::copy;
use crate::loc::Lang;
use crate::scene_figure;

/// The number a cell prints: a cost under the unit-cost scheme, a score
/// otherwise. The core stores cost scenes negated, so this is also the sign the
/// reader sees.
pub fn shown(trace: &AlignTrace, value: i32) -> i32 {
    if trace.is_edit() { -value } else { value }
}

/// Largest positive and largest negative magnitude in the table, used to
/// normalise a cell's ink in each direction separately.
pub fn spans(trace: &AlignTrace) -> (i32, i32) {
    let mut positive = 1;
    let mut negative = 1;
    for step in &trace.steps {
        positive = positive.max(step.value);
        negative = negative.max(-step.value);
    }
    (positive, negative)
}

/// Every number and word the grid's drawing reads for one tick.
///
/// `dir` is the screen's own copy directory: the words a sentence quotes about a
/// cell (`上`, `替换`, …) and the rule under a matched column are words, and the
/// two screens reading this grid say them in their own file.
pub fn facts(trace: &AlignTrace, tick: usize, lang: Lang, dir: &str, vars: &mut Vars) {
    let fill = trace.fill_steps();
    let revealed = trace.revealed_columns(tick);

    // How many cells the grid has: the file sizes a cell from the count, so
    // these two are the picture's before they are anything else's.
    scene_figure::num(vars, "rows", trace.rows as f64);
    scene_figure::num(vars, "cols", trace.cols as f64);
    let current = if tick < fill {
        trace.cell_of(tick)
    } else {
        trace.path.get(tick - fill).copied()
    };

    // The cell this tick is about: how the sentences name it, the number under
    // it, and the words those sentences quote. The border cell and the cell
    // under the traceback share no direction, but they name the same six
    // words, so every stage finds its slots filled.
    let current_step = trace.steps.get(tick.min(fill.saturating_sub(1)));
    if let Some((row, col)) = current {
        scene_figure::num(vars, "row", row as f64);
        scene_figure::num(vars, "col", col as f64);
        let cell = copy::say(dir, "cell", lang, vars);
        scene_figure::text(vars, "cell", &cell);
        scene_figure::num(
            vars,
            "value",
            f64::from(shown(trace, trace.value(row, col))),
        );
        let from = if tick < fill {
            current_step.map(|step| step.from)
        } else {
            Some(trace.from_of(row, col))
        };
        if let Some(from) = from {
            word(vars, dir, lang, "direction", direction_key(from));
            phrase(
                vars,
                dir,
                lang,
                "reason",
                "reason",
                reason_key(trace, from, row, col),
            );
        }
        for key in ["up", "left", "diag", "back", "border", "restart"] {
            word(vars, dir, lang, key, key);
        }
    }

    // The three candidates of a computed cell, already the numbers the reader
    // sees (costs, not the stored negation). `u`/`l`/`d` are the numbers; the
    // words above are named `up`/`left`/`diag`.
    if let Some(step) = current_step.filter(|_| tick < fill)
        && let Some([diag, up, left]) = step.candidates
    {
        scene_figure::num(vars, "d", f64::from(shown(trace, diag)));
        scene_figure::num(vars, "u", f64::from(shown(trace, up)));
        scene_figure::num(vars, "l", f64::from(shown(trace, left)));
    }

    // One record per cell: the row and column the figure places it by, the
    // number it prints (blank until filled), that number's score, and whether
    // the cell is filled at all. The fill and the ink are the figure's: a cell
    // is neutral shaded towards positive or negative by `score / span`, which is
    // `mix` and a comparison (LESSONS §183), and the two spans are the widest
    // the table reaches either way.
    let (positive, negative) = spans(trace);
    let cells: Vec<Record> = (0..trace.rows)
        .flat_map(|row| (0..trace.cols).map(move |col| (row, col)))
        .map(|(row, col)| {
            let filled = trace.step_of(row, col) <= tick;
            record([
                ("row", Var::Num(row as f64)),
                ("col", Var::Num(col as f64)),
                (
                    "value",
                    if filled {
                        Var::Num(f64::from(shown(trace, trace.value(row, col))))
                    } else {
                        Var::Text(String::new())
                    },
                ),
                ("score", Var::Num(f64::from(trace.value(row, col)))),
                ("filled", scene_figure::flag(filled)),
            ])
        })
        .collect();
    vars.insert("cells".to_owned(), Var::Records(cells));
    scene_figure::num(vars, "span_pos", f64::from(positive));
    scene_figure::num(vars, "span_neg", f64::from(negative));

    // Both headers, one record per name: the residue letter and whether the
    // cursor is on that line of the grid. One record rather than a column of
    // letters beside a column of inks, because the two are one row of a table
    // and the figure walks it once (LESSONS §151).
    let lit = current;
    let head_cols: Vec<Record> = (1..trace.cols)
        .map(|col| {
            record([
                (
                    "letter",
                    Var::Text((trace.b.residue(col - 1) as char).to_string()),
                ),
                (
                    "cursor",
                    scene_figure::flag(lit.is_some_and(|(_, at)| at == col)),
                ),
            ])
        })
        .collect();
    let head_rows: Vec<Record> = (1..trace.rows)
        .map(|row| {
            record([
                (
                    "letter",
                    Var::Text((trace.a.residue(row - 1) as char).to_string()),
                ),
                (
                    "cursor",
                    scene_figure::flag(lit.is_some_and(|(at, _)| at == row)),
                ),
            ])
        })
        .collect();
    vars.insert("head_cols".to_owned(), Var::Records(head_cols));
    vars.insert("head_rows".to_owned(), Var::Records(head_rows));

    // The two aligned rows and the rule between them, one record per column of
    // the alignment: a glyph from each sequence, the `|` that marks a match, and
    // three facts about the column — has the traceback reached it, is it a gap,
    // is it a match. The inks are the figure's `pick`: all three statements walk
    // this one table, which is why the three columns that used to sit side by
    // side are one record instead (LESSONS §151).
    let total = trace.columns.len();
    let aligned: Vec<Record> = (0..total)
        .map(|index| {
            let column = trace.columns[index];
            let reached = index < revealed;
            let glyph = |line: usize| {
                if !reached {
                    return Var::Text(String::new());
                }
                Var::Text(if line == 0 {
                    column.a_char().to_string()
                } else {
                    column.b_char().to_string()
                })
            };
            record([
                ("top", glyph(0)),
                ("bottom", glyph(1)),
                (
                    "bar",
                    Var::Text(if reached && column.is_match() {
                        copy::sentence(dir, "bar", lang).to_owned()
                    } else {
                        String::new()
                    }),
                ),
                ("revealed", scene_figure::flag(reached)),
                ("gap", scene_figure::flag(reached && column.is_gap())),
                ("match", scene_figure::flag(reached && column.is_match())),
            ])
        })
        .collect();
    vars.insert("aligned".to_owned(), Var::Records(aligned));
    // The only count left on this screen, and it is a width: the file centres
    // the block on `glyph_count * side`. How many glyphs there are is the run
    // itself — the `for` in the figure reads it (LESSONS §178).
    scene_figure::num(vars, "glyph_count", total as f64);
    scene_figure::text(vars, "tag_top", if revealed > 0 { "A" } else { "" });
    scene_figure::text(vars, "tag_bottom", if revealed > 0 { "B" } else { "" });

    // The traceback path as segments between cell centres: the figure places
    // them, so the scene hands over row/column pairs, not pixels.
    let path = trace.revealed_path(tick);
    let segments: Vec<Record> = path
        .windows(2)
        .map(|pair| {
            let (from, to) = (pair[0], pair[1]);
            record([
                ("r1", Var::Num(from.0 as f64)),
                ("c1", Var::Num(from.1 as f64)),
                ("r2", Var::Num(to.0 as f64)),
                ("c2", Var::Num(to.1 as f64)),
            ])
        })
        .collect();
    vars.insert("segments".to_owned(), Var::Records(segments));

    // The cursor, and the ring the traceback draws around it. Both are empty
    // outside their phase, so a zero-length run is the absence of the mark
    // rather than a flag the file has to test.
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
            let route = record([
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

/// The copy file's word for how a cell was reached.
pub fn direction_key(from: StepFrom) -> &'static str {
    match from {
        StepFrom::Diag | StepFrom::Zero | StepFrom::Border => "diag",
        StepFrom::Up => "up",
        StepFrom::Left => "left",
    }
}

/// The copy file's word for what the step cost or kept.
pub fn reason_key(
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

/// A word of a screen's copy file, in `name`'s slot.
pub fn word(vars: &mut Vars, dir: &str, lang: Lang, name: &str, key: &str) {
    phrase(vars, dir, lang, name, "word", key);
}

/// A sentence family's member, in `name`'s slot: `reason.same` and friends.
pub fn phrase(
    vars: &mut Vars,
    dir: &str,
    lang: Lang,
    name: &str,
    family: &str,
    key: &str,
) {
    scene_figure::text(vars, name, copy::case(dir, family, key, lang));
}
