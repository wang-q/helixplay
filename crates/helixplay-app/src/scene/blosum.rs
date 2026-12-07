//! Log-odds scores: where a substitution table comes from.
//!
//! The matrix screen reads scores off a finished table and says the table was
//! counted. This screen does the counting: six rows, ten columns, the fifteen
//! pairs of every column landing in a 4x4 grid, and then the two steps that
//! turn counts into scores - divide by how often the pair would meet by
//! chance, then take the log.
//!
//! The point is that a score is not a count. `E-E` is counted one more time
//! than `L-E` and scores `+0.2` against `-2.1`, because a pair of equal letters
//! is only half as likely to meet by chance as a pair of different ones.
//! Counting is the obvious wrong move; the ratio is what makes the table say
//! something about the block rather than about how common the letters are.
//!
//! **The drawing and the words are files** (2026-12-07). `figure.hxs` owns
//! where the block's columns, the grid's rows and the three footer baselines
//! go; the two `copy.*.txt` files own every sentence and which one a stage
//! says. What is left here is one tick's arithmetic: the sixteen cells' fill
//! and their numbers, which column the band sits on, and the two pairs the
//! sentences keep pointing at.

use bevy::color::Alpha;
use helixplay_core::blosum::{self, Counts, Example, LETTERS, ROWS, SIDE, Stage, Trace};
use helixsvg::{Record, Var, Vars};

use crate::copy;
use crate::ink;
use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Story};
use crate::theme;

/// The block and the table it feeds are one picture in two panels, side by
/// side and centred, so one template with nothing in a right column.
const PAGE: Template = Template::FigureCaption;

/// Where this screen's words and its drawing live.
const DIR: &str = "blosum";

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(
    DIR,
    Scene::Blosum,
    Category::Pairwise,
    PAGE,
    &["blosum", "log-odds", "logodds", "blosum62", "scoring"],
);

/// What this screen offers and how it says it.
///
/// The walk — which block is open, its run, its board, the rebuild after a
/// switch — belongs to [`Story`]. This type holds only what is `blosum`'s own:
/// the two pairs it keeps pointing at, and the sixteen cells' look.
pub struct Blosum;

/// The open specimen and its run.
pub type State = Story<Blosum>;

impl Model for Blosum {
    type Trace = Trace;
    type Example = &'static blosum::Example;
    type Plan = Frame;

    const SCENE: Scene = Scene::Blosum;
    const TEMPLATE: Template = PAGE;
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Blosum));
    const ASSETS: Option<&'static str> = Some(DIR);
    /// Two states a second: a column at a time reads faster than a walk.
    const SPEED: f32 = 2.0;

    fn trace(example: &'static Self::Example) -> Trace {
        blosum::trace(example)
    }

    /// The page itself is the plan: both panels are placed by the file's own
    /// `let`s, from the column count this specimen brings.
    fn plan(frame: &Frame, _example: &Self::Example, _trace: &Trace) -> Frame {
        *frame
    }

    fn timeline_len(trace: &Trace) -> usize {
        trace.timeline_len()
    }

    /// Five parts of the story, one name each. The stage is the walk's
    /// vocabulary rather than a counter: the copy file says which sentences
    /// each one says.
    fn stage(trace: &Trace, tick: usize) -> Option<&'static str> {
        Some(match trace.step(tick).stage {
            Stage::Ask => "ask",
            Stage::Count => "count",
            Stage::Share => "share",
            Stage::Log => "log",
            Stage::Report => "report",
        })
    }

    /// One tick's facts: the block's letters, the sixteen cells, and the
    /// numbers the sentences read.
    ///
    /// The cells arrive as one table of fills plus three tables of numbers —
    /// the count while counting, the share after the division, the score after
    /// the log. Only one of the three has rows on a given tick, so the other
    /// two statements vanish instead of a condition deciding whether to draw.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let step = *story.trace.step(tick);
        let counts = step.counts;
        let example = story.example();
        let columns = example.columns();
        let (fx, fy) = focal(example);
        let (rx, ry) = rival(example);

        // The two panels' sizes: how many columns the block has, how many
        // letters each grid side has. The figure derives its own pitches here.
        scene_figure::num(vars, "columns", columns as f64);
        scene_figure::num(vars, "rows", ROWS as f64);
        scene_figure::num(vars, "side", SIDE as f64);

        // The word a cell shows when its pair was never counted. A word and not
        // a number, so it is the copy's; a file without the line is a typo, not
        // a screen that prints `-inf` from here.
        let absent = copy::sentence(DIR, "cell.missing", lang);
        scene_figure::text(vars, "absent", absent);

        // The block: six rows of every column. A counted column's letters are
        // lit; the ones still to come stay dim so the walk reads left to right.
        let mut block = Vec::with_capacity(ROWS * columns);
        for column in 0..columns {
            let letter_ink = if column < step.counted {
                theme::TEXT
            } else {
                theme::TEXT_DIM.with_alpha(0.55)
            };
            for row in 0..ROWS {
                let mut record = Record::new();
                record.insert("column".to_owned(), Var::Num(column as f64));
                record.insert("row".to_owned(), Var::Num(row as f64));
                record.insert(
                    "letter".to_owned(),
                    Var::Text(example.letter(row, column).to_string()),
                );
                record.insert("ink".to_owned(), Var::Word(ink::hex(letter_ink)));
                block.push(record);
            }
        }
        vars.insert("block".to_owned(), Var::Records(block));

        // The block's column numbers: one per column, above the letters.
        let heads: Vec<Record> = (0..columns)
            .map(|column| {
                let mut record = Record::new();
                record.insert("column".to_owned(), Var::Num(column as f64));
                record.insert("num".to_owned(), Var::Num((column + 1) as f64));
                record
            })
            .collect();
        vars.insert("heads".to_owned(), Var::Records(heads));

        // The sixteen cells: one table of fills, three of numbers.
        let mut fills = Vec::with_capacity(SIDE * SIDE);
        let mut counted = Vec::new();
        let mut shares = Vec::new();
        let mut scored = Vec::new();
        let mut missing = Vec::new();
        for x in 0..SIDE {
            for y in 0..SIDE {
                let score = counts.score(x, y);

                let mut cell = Record::new();
                cell.insert("x".to_owned(), Var::Num(x as f64));
                cell.insert("y".to_owned(), Var::Num(y as f64));
                cell.insert(
                    "fill".to_owned(),
                    Var::Word(ink::hex(cell_fill(&counts, &step, x, y, (fx, fy)))),
                );
                fills.push(cell);

                let mut record = Record::new();
                record.insert("x".to_owned(), Var::Num(x as f64));
                record.insert("y".to_owned(), Var::Num(y as f64));
                match step.stage {
                    Stage::Ask | Stage::Count => {
                        record.insert(
                            "value".to_owned(),
                            Var::Num(f64::from(counts.cells[x][y])),
                        );
                        counted.push(record);
                    }
                    Stage::Share => {
                        record.insert("value".to_owned(), Var::Num(counts.share(x, y)));
                        shares.push(record);
                    }
                    Stage::Log | Stage::Report => match score {
                        // A counted pair gets its half-bit score, one place and
                        // its sign — `format=score` in the figure.
                        Some(score) => {
                            record.insert("value".to_owned(), Var::Num(score));
                            record.insert(
                                "ink".to_owned(),
                                Var::Word(ink::hex(if (x, y) == (fx, fy) {
                                    theme::ACCENT
                                } else {
                                    theme::TEXT
                                })),
                            );
                            scored.push(record);
                        }
                        // A pair nobody counted has no score to print: `-inf`
                        // is a word, not a number (`number()` would say `0`,
                        // which reads as "meets chance").
                        None => {
                            record.insert(
                                "ink".to_owned(),
                                Var::Word(ink::hex(theme::MISS)),
                            );
                            missing.push(record);
                        }
                    },
                }
            }
        }
        vars.insert("cells".to_owned(), Var::Records(fills));
        vars.insert("values_count".to_owned(), Var::Records(counted));
        vars.insert("values_share".to_owned(), Var::Records(shares));
        vars.insert("values_score".to_owned(), Var::Records(scored));
        vars.insert("values_missing".to_owned(), Var::Records(missing));

        // The grid's four column letters, and — once the division has happened
        // — the frequency each of them carries beside itself.
        // Before the division a column head is the letter alone, centred over
        // its cells; from the division on it is `L 0.28`, whose left edge is
        // three characters left of the middle. Two tables, one sentence each,
        // and only one of them has rows on a given tick.
        let head_row = || -> Vec<Record> {
            LETTERS
                .iter()
                .enumerate()
                .map(|(x, letter)| {
                    let mut record = Record::new();
                    record.insert("x".to_owned(), Var::Num(x as f64));
                    record.insert("letter".to_owned(), Var::Text(letter.to_string()));
                    record
                })
                .collect()
        };
        let plain = matches!(step.stage, Stage::Ask | Stage::Count);
        vars.insert(
            "col_letters".to_owned(),
            Var::Records(if plain { head_row() } else { Vec::new() }),
        );
        vars.insert(
            "col_heads".to_owned(),
            Var::Records(if plain { Vec::new() } else { head_row() }),
        );

        let q = counts.q();
        for (slot, value) in q.iter().enumerate() {
            scene_figure::num(vars, &format!("q{slot}"), *value);
        }
        let freqs: Vec<Record> = match step.stage {
            Stage::Ask | Stage::Count => Vec::new(),
            _ => (0..SIDE)
                .map(|x| {
                    let mut record = Record::new();
                    record.insert("x".to_owned(), Var::Num(x as f64));
                    record.insert("q".to_owned(), Var::Num(q[x]));
                    record
                })
                .collect(),
        };
        vars.insert("col_freq".to_owned(), Var::Records(freqs));

        // The four letters naming the grid's rows.
        let rows: Vec<Record> = LETTERS
            .iter()
            .enumerate()
            .map(|(y, letter)| {
                let mut record = Record::new();
                record.insert("y".to_owned(), Var::Num(y as f64));
                record.insert("letter".to_owned(), Var::Text(letter.to_string()));
                record
            })
            .collect();
        vars.insert("row_letters".to_owned(), Var::Records(rows));

        // The band marking the column being counted: one row while counting,
        // nothing otherwise.
        let cursor: Vec<Record> = match step.stage {
            Stage::Count => {
                let mut record = Record::new();
                record.insert("column".to_owned(), Var::Num((step.counted - 1) as f64));
                record.insert(
                    "fill".to_owned(),
                    Var::Word(ink::hex(theme::ACCENT.with_alpha(0.09))),
                );
                vec![record]
            }
            _ => Vec::new(),
        };
        vars.insert("cursor".to_owned(), Var::Records(cursor));

        // The statistics panel: the two rows that are always there...
        scene_figure::num(vars, "counted", step.counted as f64);
        scene_figure::num(vars, "pairs", f64::from(counts.total));
        scene_figure::num(vars, "unseen", unseen(&counts) as f64);
        let near = near_zero(&counts);
        scene_figure::num(vars, "near", near as f64);

        // ...and the pair the table holds most of so far.
        let ((px, py), most) = biggest(&counts);
        scene_figure::num(vars, "most", f64::from(most));
        scene_figure::text(vars, "most_pair", &pair_label(px, py));

        // What the column just finished added, for the line said out loud.
        if let Some(added) = step.added {
            let ((ax, ay), count) = biggest(&added);
            scene_figure::num(vars, "column", step.counted as f64);
            scene_figure::num(vars, "added", f64::from(count));
            scene_figure::text(vars, "pa", &LETTERS[ax].to_string());
            scene_figure::text(vars, "pb", &LETTERS[ay].to_string());
            let letters: String = (0..ROWS)
                .map(|row| example.letter(row, step.counted - 1))
                .collect();
            scene_figure::text(vars, "letters", &letters);
        }

        // The pair the arithmetic walks through, and the one the closing line
        // compares it against.
        let seen = counts.cells[fx][fy];
        let ratio = counts.ratio(fx, fy).unwrap_or(0.0);
        let score = counts.score(fx, fy).unwrap_or(f64::NEG_INFINITY);
        scene_figure::num(vars, "seen", f64::from(seen));
        scene_figure::num(vars, "expected", counts.expected(fx, fy));
        scene_figure::num(vars, "ratio", ratio);
        scene_figure::num(vars, "score", score);
        scene_figure::num(vars, "fseen", f64::from(seen));
        scene_figure::num(vars, "fscore", score);
        scene_figure::text(vars, "fa", &LETTERS[fx].to_string());
        scene_figure::text(vars, "fb", &LETTERS[fy].to_string());
        scene_figure::num(vars, "cross", counts.expected(fx, fy));
        scene_figure::num(vars, "same", counts.expected(fx, fx));

        let rseen = counts.cells[rx][ry];
        let rscore = counts.score(rx, ry).unwrap_or(f64::NEG_INFINITY);
        scene_figure::num(vars, "rseen", f64::from(rseen));
        scene_figure::num(vars, "rscore", rscore);
        scene_figure::text(vars, "ra", &LETTERS[rx].to_string());
        scene_figure::text(vars, "rb", &LETTERS[ry].to_string());

        // The two extremes of the finished table.
        let (((hx, hy), top), ((lx, ly), bottom)) = (
            extreme(&counts, true).unwrap_or(((0, 0), f64::NEG_INFINITY)),
            extreme(&counts, false).unwrap_or(((0, 0), f64::NEG_INFINITY)),
        );
        scene_figure::text(vars, "high_pair", &pair_label(hx, hy));
        scene_figure::text(vars, "low_pair", &pair_label(lx, ly));
        scene_figure::text(vars, "top_speech", &pair_speech(hx, hy));
        scene_figure::text(vars, "low_speech", &pair_speech(lx, ly));
        scene_figure::num(vars, "top", top);
        scene_figure::num(vars, "bottom", bottom);

        // How many cells sit near zero — zero, one or more, one sentence each.
        let near_said = match near {
            0 => copy::say(DIR, "near.none", lang, &*vars),
            1 => copy::say(DIR, "near.one", lang, &*vars),
            _ => copy::say(DIR, "near.many", lang, &*vars),
        };
        scene_figure::text(vars, "near_said", &near_said);

        // The closing line waits for the table: printed from the first frame it
        // would answer the question before it is asked.
        let closing = match step.stage {
            Stage::Report => closing_line(&story.trace, example, lang, vars),
            _ => String::new(),
        };
        scene_figure::text(vars, "closing", &closing);
    }
}

/// The focal pair's indices: the two letters this screen works through.
fn focal(example: &Example) -> (usize, usize) {
    pair_of(example.focal, "focal letter")
}

/// The rival pair's indices: what the closing line compares against.
fn rival(example: &Example) -> (usize, usize) {
    pair_of(example.rival, "rival letter")
}

fn pair_of((a, b): (char, char), what: &str) -> (usize, usize) {
    (
        blosum::index_of(a).expect(what),
        blosum::index_of(b).expect(what),
    )
}

/// `LE`, the two letters of a pair, in table order.
fn pair_label(x: usize, y: usize) -> String {
    format!("{}{}", LETTERS[x], LETTERS[y])
}

/// `L–E`, the same pair with the dash the copy uses.
fn pair_speech(x: usize, y: usize) -> String {
    format!("{}–{}", LETTERS[x], LETTERS[y])
}

/// The colour behind one cell at this stage.
///
/// Mixed here rather than in the figure: the mix is sRGB arithmetic and the
/// figure's mesh blends in linear space, so the same numbers would not give the
/// same pixel (`LESSONS.md` §193).
fn cell_fill(
    counts: &Counts,
    step: &blosum::Step,
    x: usize,
    y: usize,
    focal: (usize, usize),
) -> bevy::prelude::Color {
    match step.stage {
        // Plain while counting, and the pair this column added lit, so a reader
        // can see where the column went.
        Stage::Ask | Stage::Count => {
            if step.added.is_some_and(|added| added.cells[x][y] > 0) {
                theme::mix(theme::NEUTRAL, theme::ACCENT, 0.22)
            } else {
                theme::NEUTRAL
            }
        }
        // The division lights the pair the arithmetic is about.
        Stage::Share => {
            if (x, y) == focal {
                theme::mix(theme::NEUTRAL, theme::ACCENT, 0.14)
            } else {
                theme::NEUTRAL
            }
        }
        // Green for better than chance, red for worse, and a distinct fill for
        // a pair never counted at all.
        Stage::Log | Stage::Report => match counts.score(x, y) {
            Some(score) => theme::score_color((score * 10.0).round() as i32, 50),
            None => theme::mix(theme::NEUTRAL, theme::MISS, 0.22),
        },
    }
}

/// The pair a column added the most of, for the narration.
fn biggest(counts: &Counts) -> ((usize, usize), u32) {
    let mut best = ((0, 0), 0);
    for x in 0..SIDE {
        for y in x..SIDE {
            if counts.cells[x][y] > best.1 {
                best = ((x, y), counts.cells[x][y]);
            }
        }
    }
    best
}

/// The pair holding the highest or lowest score, with that score.
fn extreme(counts: &Counts, want_high: bool) -> Option<((usize, usize), f64)> {
    let mut best: Option<((usize, usize), f64)> = None;
    for x in 0..SIDE {
        for y in x..SIDE {
            let Some(score) = counts.score(x, y) else {
                continue;
            };
            let better = match best {
                Some((_, seen)) => {
                    if want_high {
                        score > seen
                    } else {
                        score < seen
                    }
                }
                None => true,
            };
            if better {
                best = Some(((x, y), score));
            }
        }
    }
    best
}

/// How many of the ten distinct pairs have not been counted at all.
fn unseen(counts: &Counts) -> usize {
    let mut missing = 0;
    for (x, row) in counts.cells.iter().enumerate() {
        for seen in row.iter().skip(x) {
            if *seen == 0 {
                missing += 1;
            }
        }
    }
    missing
}

/// How many of the sixteen cells score close to zero, i.e. no better than
/// chance. The band is half a point, which every table this small fills.
fn near_zero(counts: &Counts) -> usize {
    let mut near = 0;
    for x in 0..SIDE {
        for y in x..SIDE {
            if counts.score(x, y).is_some_and(|score| score.abs() < 0.5) {
                near += 1;
            }
        }
    }
    near
}

/// The last line: what the finished table says that counting alone would not.
///
/// The sentence is the copy file's; what this adds is the pair the block never
/// counted, joined into one phrase and handed to the same bag the sentence
/// reads its numbers from.
fn closing_line(
    trace: &Trace,
    _example: &Example,
    lang: Lang,
    vars: &mut Vars,
) -> String {
    let counts = trace.step(trace.timeline_len() - 1).counts;
    let mut missed = Vec::new();
    for x in 0..SIDE {
        for y in x..SIDE {
            if counts.cells[x][y] == 0 {
                missed.push(pair_speech(x, y));
            }
        }
    }
    if !missed.is_empty() {
        // The list is glued from the file's two templates — the separator is a
        // `、` in one language and `, ` in the other, and that is the copy's.
        let pairs = missed.iter().map(|pair| Var::Text(pair.clone()));
        let listed = copy::chain_of(DIR, "missed", "pair", lang, pairs, vars);
        scene_figure::text(vars, "missed", &listed);
        return copy::say(DIR, "closing.missed", lang, &*vars);
    }
    copy::say(DIR, "closing.filled", lang, &*vars)
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::figure_check::{number_of, rows_of, vars_at};

    use bevy::prelude::Vec2;
    use helixplay_core::blosum::EXAMPLES;

    use crate::scene::{Driver, Phase};

    /// The shell's claims: every tick lands in a stage the file has a line
    /// for, and the drawing compiles.
    #[test]
    fn the_shell_holds() {
        crate::figure_check::audit::<Blosum>();
    }

    /// The grid holds counts, then shares, then scores — one table at a time,
    /// so the two statements that are not this stage's are empty rather than
    /// hidden.
    #[test]
    fn the_grid_holds_counts_then_shares_then_scores() {
        let state = State::at(0);
        let columns = state.example().columns();

        let counting = vars_at(&state, 1);
        assert_eq!(rows_of(&counting, "values_count").len(), SIDE * SIDE);
        assert!(rows_of(&counting, "values_share").is_empty());
        assert!(rows_of(&counting, "values_score").is_empty());

        let sharing = vars_at(&state, columns + 1);
        assert_eq!(rows_of(&sharing, "values_share").len(), SIDE * SIDE);
        assert!(rows_of(&sharing, "values_count").is_empty());
        for row in rows_of(&sharing, "values_share") {
            let share = number_of(&row, "value");
            assert!((0.0..=1.0).contains(&share), "{share}");
        }

        let scoring = vars_at(&state, columns + 2);
        assert_eq!(rows_of(&scoring, "values_score").len(), SIDE * SIDE);
        assert!(rows_of(&scoring, "values_share").is_empty());
    }

    /// A pair nobody counted gets a word, not a zero: `+0.0` would read as
    /// "meets chance", which is the one thing the off-diagonal absences are not.
    #[test]
    fn a_pair_nobody_counted_shows_a_word_not_a_zero() {
        let state = State::at(1);
        let last = vars_at(&state, state.trace.timeline_len() - 1);
        let missing = rows_of(&last, "values_missing");
        assert!(!missing.is_empty(), "the copies block never counts I-E");
        // Sixteen cells, each either scored or marked: never neither.
        let scored = rows_of(&last, "values_score").len();
        assert_eq!(scored + missing.len(), SIDE * SIDE);
        match last.get("absent") {
            Some(Var::Text(word)) => assert_eq!(word, "-inf"),
            other => panic!("no `absent` word: {other:?}"),
        }
    }

    /// The strip works the focal pair out loud, and its numbers come from the
    /// same bag the figure draws with.
    #[test]
    fn the_strip_works_the_focal_pair_out_loud() {
        let state = State::at(0);
        let last = vars_at(&state, state.trace.timeline_len() - 1);
        let zh = copy::say(DIR, "strip.score", Lang::Zh, &last);
        assert!(zh.contains("L–E"), "{zh}");
        assert!(zh.contains("-2.1"), "{zh}");
        let en = copy::say(DIR, "strip.score", Lang::En, &last);
        assert!(en.contains("2·log2"), "{en}");
    }

    #[test]
    fn every_tick_has_a_line_and_the_last_one_names_the_pairs() {
        for (index, _example) in EXAMPLES.iter().enumerate() {
            let state = State::at(index);
            for tick in 0..state.trace.timeline_len() {
                for lang in [Lang::Zh, Lang::En] {
                    let line = state.narration(tick, lang);
                    assert!(!line.trim().is_empty(), "{tick} in {lang:?} is empty");
                }
            }
        }
        // The clustered block has no missing pair to report, so its closing
        // line is the one that has to name both pairs it compares.
        let clustered = State::at(0);
        let mut vars = vars_at(&clustered, clustered.trace.timeline_len() - 1);
        let closing = closing_line(&clustered.trace, EXAMPLES[0], Lang::Zh, &mut vars);
        assert!(
            closing.contains("L–E") && closing.contains("D–E"),
            "{closing}"
        );
        // The last line says how many columns the block has and what the two
        // extremes scored, so its holes were filled from this run.
        let last_vars = vars_at(&clustered, clustered.trace.timeline_len() - 1);
        let last = clustered.narration(clustered.trace.timeline_len() - 1, Lang::Zh);
        for name in ["top", "bottom"] {
            let score = helixsvg::printed(number_of(&last_vars, name), "score");
            assert!(last.contains(&score), "{last}: {name} is {score}");
        }
    }

    #[test]
    fn the_closing_line_changes_with_the_block() {
        let first = State::at(0);
        let second = State::at(1);
        let mut a = vars_at(&first, first.trace.timeline_len() - 1);
        let mut b = vars_at(&second, second.trace.timeline_len() - 1);
        let one = closing_line(&first.trace, EXAMPLES[0], Lang::Zh, &mut a);
        let two = closing_line(&second.trace, EXAMPLES[1], Lang::Zh, &mut b);
        assert_ne!(one, two);
        assert!(two.contains("-inf"), "{two}");

        // The pairs nobody counted are a list, so its separator is the copy's:
        // a `、` in one language and `, ` in the other (the join itself is
        // `copy::chain`'s, tested there). A single missing pair is a list of
        // one, which is why this block names the pair rather than a comma.
        assert!(two.starts_with("I–E"), "{two}");
        let mut c = vars_at(&second, second.trace.timeline_len() - 1);
        let english = closing_line(&second.trace, EXAMPLES[1], Lang::En, &mut c);
        assert!(english.starts_with("I–E"), "{english}");
    }

    #[test]
    fn the_phases_follow_the_stages() {
        let state = State::at(0);
        let columns = EXAMPLES[0].columns();
        assert_eq!(state.phase(0), Phase::Tally);
        assert_eq!(state.phase(columns), Phase::Tally);
        assert_eq!(state.phase(columns + 1), Phase::Score);
        assert_eq!(state.phase(columns + 3), Phase::Score);
    }

    /// The pair of panels is centred in the stage and the three lines are on
    /// the frame's footer, so the screen does not sit against one edge.
    #[test]
    fn the_two_panels_are_centred_and_the_lines_are_on_the_footer() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let figure = scene_figure::compile(DIR, &vars_at(&State::at(0), 0));

        let mut lefts = Vec::new();
        let mut rights = Vec::new();
        let mut lines = Vec::new();
        for item in &figure.items {
            match item {
                helixsvg::Item::Rect { min, max, .. } => {
                    lefts.push(min.x);
                    rights.push(max.x);
                }
                helixsvg::Item::Text { pos, .. } => lines.push(*pos),
                _ => {}
            }
        }

        // Sixteen cells, and no two of them on the same spot.
        assert_eq!(lefts.len(), SIDE * SIDE, "{lefts:?}");
        let left = lefts.iter().copied().fold(f32::INFINITY, f32::min);
        let right = rights.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        assert!(left > frame.main.min.x - 60.0, "{left}");
        assert!(right < frame.main.max.x, "{right}");

        // The three footer lines sit on the frame's own baselines.
        for baseline in [frame.foot.strip, frame.foot.note, frame.foot.closing] {
            assert!(
                lines.iter().any(|pos| (pos.y - baseline).abs() < 0.01),
                "no line on {baseline}"
            );
        }
    }

    #[test]
    fn the_statistics_name_the_extremes() {
        let state = State::at(0);
        let rows = state.stats(state.trace.timeline_len() - 1, Lang::Zh);
        assert_eq!(rows.len(), 4);
        assert!(rows[0].contains("10/10"), "{}", rows[0]);
        assert!(rows[1].contains("150"), "{}", rows[1]);
        assert!(rows[2].contains("LI"), "{}", rows[2]);
        assert!(rows[3].contains("LE"), "{}", rows[3]);
    }
}
