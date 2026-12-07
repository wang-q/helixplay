//! A table per column: where the position starts to matter.
//!
//! The log-odds screen counts one table for a whole block, and the matrix
//! screen reads it as if a substitution cost the same wherever it landed. This
//! screen splits that table into eighteen: one per aligned column, each counted
//! from its own four residues.
//!
//! Two queries carry the lesson. Both change one letter, both keep seventeen of
//! the eighteen columns, and they come out 2.32 apart: one changes a letter in a
//! column where all four rows are the same, the other in a column that already
//! held the new letter. Counting matches scores them the same, which is the
//! wrong move this screen exists to refuse.
//!
//! **The drawing and the words are files** (2026-12-07). `figure.hxs` owns the
//! block's two pitches, the card measured from the right edge, the two bars and
//! the four text sizes; the two `copy.*.txt` files own every sentence, which
//! stage says it, and the price ladder under the card. What is left here is one
//! tick's arithmetic: which column the card is reading, what it holds, and where
//! the two queries have got to.

use bevy::color::Alpha;
use helixplay_core::profile::{self, Example, QUERIES, ROWS, Stage, Step, Trace};
use helixsvg::{Record, Var, Vars};

use crate::copy;
use crate::ink;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Story};
use crate::theme;

/// The block and the card share one wide column; neither is a side panel.
const PAGE: Template = Template::FigureCaption;

/// Where this screen's words and its drawing live.
const DIR: &str = "profile";

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Profile,
    name: Phrase::asset(DIR, "name"),
    subtitle: Phrase::asset(DIR, "subtitle"),
    tagline: Phrase::asset(DIR, "tagline"),
    template: PAGE,
    category: Category::Pairwise,
    aliases: &["profile", "profile-hmm", "pssm", "phmm"],
    // Empty: `handout.1`.. in the copy file, read by `Scene::handout`.
    handout: &[],
};

/// What this screen offers and how it says it.
///
/// The walk — which block is open and the rebuild after a switch — belongs to
/// [`Story`]. This type holds only what `profile` is: the two queries scored
/// side by side, and the card that follows the column being read.
pub struct Profile;

/// The open specimen and its run.
pub type State = Story<Profile>;

impl Model for Profile {
    type Trace = Trace;
    type Example = &'static Example;
    type Plan = Frame;

    const SCENE: Scene = Scene::Profile;
    const TEMPLATE: Template = PAGE;
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Profile));
    const ASSETS: Option<&'static str> = Some(DIR);
    /// Two states a second: a column at a time reads faster than a walk.
    const SPEED: f32 = 2.0;

    fn trace(example: &'static Self::Example) -> Trace {
        profile::trace(example)
    }

    /// The page is the plan: the drawing places itself from the slots, so what
    /// this screen would otherwise compute — the block's pitch, the card's
    /// width, where the ladder hangs — is the file's `let`.
    fn plan(frame: &Frame, _example: &Self::Example, _trace: &Trace) -> Frame {
        *frame
    }

    fn timeline_len(trace: &Trace) -> usize {
        trace.timeline_len()
    }

    /// Four parts of the story, one name each: the block is counted column by
    /// column, then the queries are scored against it.
    fn stage(trace: &Trace, tick: usize) -> Option<&'static str> {
        Some(match trace.step(tick).stage {
            Stage::Ask => "ask",
            Stage::Build => "build",
            Stage::Score => "score",
            Stage::Report => "report",
        })
    }

    /// One tick's facts: the block's letters, the card's rows, and where the two
    /// queries stand.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let example = story.example();
        let step = *trace.step(tick);
        let columns = example.columns();

        // The column the card is reading. Everything on the card — its title,
        // its rows, the arithmetic under the picture — is about this one column.
        let card = card_column(example, &step);

        scene_figure::num(vars, "columns", columns as f64);
        scene_figure::num(vars, "rows", ROWS as f64);
        scene_figure::num(vars, "built", step.built as f64);
        scene_figure::num(vars, "scored", step.scored as f64);
        scene_figure::num(vars, "unchanged", example.unchanged(0) as f64);
        // How long a bar can get: the best one column can pay, times the
        // columns. Handed over in bits so the figure divides two of the same
        // thing.
        let ceiling =
            f64::from(profile::price(profile::MAX_VOTES)) * columns as f64 / 100.0;
        scene_figure::num(vars, "ceiling", ceiling);

        // The specimen's own question, keyed by its id.
        let question = copy::case(DIR, "question", example.id, lang);
        scene_figure::text(vars, "question", question);

        // The card's title: which column it is, or that there is nothing to read
        // yet. `n` is the screen's own numbering, one-based.
        let n = card.map_or(0, |column| column + 1);
        scene_figure::num(vars, "n", n as f64);
        let title = match card {
            Some(_) => copy::say(DIR, "card.title", lang, &*vars),
            None => copy::say(DIR, "card.none", lang, &*vars),
        };
        scene_figure::text(vars, "title", &title);

        // The column's own four letters, and the one its four rows carry most:
        // what the arithmetic under the picture is about.
        let letters =
            card.map_or_else(String::new, |column| letters_of(example, column));
        let (top, votes) = card.map_or((' ', 0), |column| example.residues(column)[0]);
        scene_figure::num(vars, "top_votes", votes as f64);
        scene_figure::num(vars, "top_price", f64::from(profile::price(votes)) / 100.0);
        // What a letter the column never held pays: the negative the card shows
        // in the alert colour.
        scene_figure::num(vars, "miss_price", f64::from(profile::price(0)) / 100.0);
        scene_figure::text(vars, "letters", &letters);
        scene_figure::text(vars, "top", &top.to_string());

        // The block: four rows of every column. A counted column's letters are
        // lit; the ones still to come stay dim so the walk reads left to right.
        let mut block = Vec::with_capacity(ROWS * columns);
        for column in 0..columns {
            let lit = step.stage == Stage::Ask || column < step.built;
            let letter_ink = if lit {
                theme::TEXT_SECONDARY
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

        // The block's column numbers, one per column, above the letters.
        let heads: Vec<Record> = (0..columns)
            .map(|column| {
                let mut record = Record::new();
                record.insert("column".to_owned(), Var::Num(column as f64));
                record.insert("num".to_owned(), Var::Num((column + 1) as f64));
                record
            })
            .collect();
        vars.insert("heads".to_owned(), Var::Records(heads));

        // The block's row names, down the left edge.
        let names: Vec<Record> = example
            .names
            .iter()
            .enumerate()
            .map(|(row, name)| {
                let mut record = Record::new();
                record.insert("row".to_owned(), Var::Num(row as f64));
                record.insert("name".to_owned(), Var::Text((*name).to_owned()));
                record
            })
            .collect();
        vars.insert("names".to_owned(), Var::Records(names));

        // The band following the column being read: one row while the block is
        // being counted or scored, nothing at the question and at the report.
        let cursor: Vec<Record> = match step.stage {
            Stage::Build | Stage::Score => {
                let mut record = Record::new();
                record.insert("column".to_owned(), Var::Num((n - 1) as f64));
                vec![record]
            }
            Stage::Ask | Stage::Report => Vec::new(),
        };
        vars.insert("cursor".to_owned(), Var::Records(cursor));

        // The card's rows: the residues this column holds, plus the letter a
        // query asks about that it never saw. Two inks per row — the letter's,
        // which says which query lands on it, and the price's, which says
        // whether the column has that residue at all.
        let rows: Vec<(char, usize)> =
            card.map_or_else(Vec::new, |column| example.card_rows(column));
        let mut card_rows = Vec::with_capacity(rows.len());
        for (row, (letter, votes)) in rows.iter().enumerate() {
            let marker = card.and_then(|column| {
                (0..QUERIES).find(|query| {
                    row_of(&rows, example.query_letter(*query, column)) == Some(row)
                })
            });
            let mut record = Record::new();
            record.insert("row".to_owned(), Var::Num(row as f64));
            record.insert("letter".to_owned(), Var::Text(letter.to_string()));
            record.insert("votes".to_owned(), Var::Num(*votes as f64));
            record.insert(
                "price".to_owned(),
                Var::Num(f64::from(profile::price(*votes)) / 100.0),
            );
            record.insert(
                "ink".to_owned(),
                Var::Word(ink::hex(match marker {
                    Some(0) => theme::ACCENT,
                    Some(_) => theme::WARM,
                    None => theme::TEXT,
                })),
            );
            // A letter the column never held is the one that pays: it is the
            // only negative price on the card, so it gets the alert colour
            // rather than the ordinary text colour.
            record.insert(
                "price_ink".to_owned(),
                Var::Word(ink::hex(if *votes == 0 {
                    theme::MISS
                } else {
                    theme::TEXT
                })),
            );
            card_rows.push(record);
        }
        vars.insert("card".to_owned(), Var::Records(card_rows));

        // One mark per query, parked beside the row its letter lands on.
        let mut marks = Vec::new();
        if let Some(column) = card {
            for query in 0..QUERIES {
                let Some(row) = row_of(&rows, example.query_letter(query, column))
                else {
                    continue;
                };
                let mut record = Record::new();
                record.insert("query".to_owned(), Var::Num(query as f64));
                record.insert("row".to_owned(), Var::Num(row as f64));
                record.insert(
                    "tag".to_owned(),
                    Var::Text(example.queries[query].tag.to_owned()),
                );
                record.insert(
                    "ink".to_owned(),
                    Var::Word(ink::hex(if query == 0 {
                        theme::ACCENT
                    } else {
                        theme::WARM
                    })),
                );
                marks.push(record);
            }
        }
        vars.insert("marks".to_owned(), Var::Records(marks));

        // The two query rows: their tag, their running total and the bar under
        // it. The bar answers to the same ceiling on every tick, so the two
        // lengths stay comparable from the first frame to the last.
        let mut queries = Vec::with_capacity(QUERIES);
        for (query, total) in step.totals.iter().enumerate() {
            let mut record = Record::new();
            record.insert("row".to_owned(), Var::Num(query as f64));
            record.insert(
                "tag".to_owned(),
                Var::Text(example.queries[query].tag.to_owned()),
            );
            record.insert("total".to_owned(), Var::Num(f64::from(*total) / 100.0));
            record.insert(
                "ink".to_owned(),
                Var::Word(ink::hex(if query == 0 {
                    theme::ACCENT
                } else {
                    theme::WARM
                })),
            );
            queries.push(record);
        }
        vars.insert("queries".to_owned(), Var::Records(queries));

        // Every letter of every query, sitting under the column it changes. A
        // letter that has been scored is lit; one that has not stays dim, and a
        // changed letter carries its query's colour — the block above it says
        // what it used to be.
        let mut query_letters = Vec::with_capacity(QUERIES * columns);
        for query in 0..QUERIES {
            for column in 0..columns {
                let done = column < step.scored;
                let changed =
                    example.query_letter(query, column) != example.letter(0, column);
                let letter_ink = match (done, changed) {
                    (false, _) => theme::TEXT_DIM.with_alpha(0.45),
                    (true, true) => {
                        if query == 0 {
                            theme::ACCENT
                        } else {
                            theme::WARM
                        }
                    }
                    (true, false) => theme::TEXT_SECONDARY,
                };
                let mut record = Record::new();
                record.insert("query".to_owned(), Var::Num(query as f64));
                record.insert("column".to_owned(), Var::Num(column as f64));
                record.insert(
                    "letter".to_owned(),
                    Var::Text(example.query_letter(query, column).to_string()),
                );
                record.insert("ink".to_owned(), Var::Word(ink::hex(letter_ink)));
                query_letters.push(record);
            }
        }
        vars.insert("query_letters".to_owned(), Var::Records(query_letters));

        // What each query takes from the column on show, as one line: the copy
        // file has the two templates (leading item, every item after it) and
        // this walks them, so the separator is the file's business. Both marks
        // and both totals are written here whether or not this stage's sentence
        // reads them: one sentence, two lines below, prints them.
        let mut takes = String::new();
        for query in 0..QUERIES {
            let letter = card.map_or(' ', |column| example.query_letter(query, column));
            let votes = card.map_or(0, |column| example.votes(column, letter));
            let score = card.map_or(0, |column| example.column_score(query, column));
            scene_figure::text(vars, "tag", example.queries[query].tag);
            scene_figure::text(vars, &format!("tag{query}"), example.queries[query].tag);
            scene_figure::text(vars, "letter", &letter.to_string());
            scene_figure::num(vars, "votes", votes as f64);
            scene_figure::num(vars, "score", f64::from(score) / 100.0);
            scene_figure::num(
                vars,
                &format!("total{query}"),
                f64::from(step.totals[query]) / 100.0,
            );
            let key = if query == 0 {
                "takes.first"
            } else {
                "takes.rest"
            };
            takes.push_str(&copy::say(DIR, key, lang, &*vars));
        }
        scene_figure::text(vars, "takes", &takes);

        // How far apart the two totals are, in bits: the number the closing line
        // says and the one the screen exists for.
        let apart = step.totals[0].abs_diff(step.totals[1]);
        scene_figure::num(vars, "apart", f64::from(apart) / 100.0);

        // The closing line waits for the last column: printed from the first
        // frame it would answer the question before it is asked.
        let closing = match step.stage {
            Stage::Report => closing_line(example, lang, vars),
            _ => String::new(),
        };
        scene_figure::text(vars, "closing", &closing);
    }
}

/// The column the card is showing: the one just built, or the one just scored.
///
/// At the report it parks on the column that decides the bill, so the last frame
/// shows the same column the closing line names.
fn card_column(example: &Example, step: &Step) -> Option<usize> {
    match step.stage {
        Stage::Ask => None,
        Stage::Build => Some(step.built.saturating_sub(1)),
        Stage::Score => Some(step.scored.saturating_sub(1)),
        Stage::Report => Some(
            example
                .deciding_column()
                .unwrap_or_else(|| step.scored.saturating_sub(1)),
        ),
    }
}

/// Which row of the card a letter occupies.
fn row_of(rows: &[(char, usize)], letter: char) -> Option<usize> {
    rows.iter().position(|(seen, _)| *seen == letter)
}

/// The letters of one column, as the block and the card both print them.
fn letters_of(example: &Example, column: usize) -> String {
    (0..example.rows.len())
        .map(|row| example.letter(row, column))
        .collect()
}

/// The last line: the two bills, side by side, and why counting cannot see the
/// difference.
fn closing_line(example: &Example, lang: Lang, vars: &mut Vars) -> String {
    for query in 0..QUERIES {
        let key = if query == 0 { "bill0" } else { "bill1" };
        let bill = match worst_change(example, query) {
            Some(column) => bill_of(example, query, column, lang, vars),
            None => copy::say(DIR, "bill.none", lang, &*vars),
        };
        scene_figure::text(vars, key, &bill);
    }
    copy::say(DIR, "closing", lang, &*vars)
}

/// One change, said with its bill: `第 13 列 P→A 罚 2.32`.
///
/// Paying and not paying are two sentences: a bill of zero is not "0.00 paid",
/// it is "costs nothing", and the file says so in its own words. The numbers
/// live under `bill_…` names of their own — the column this bill is about is not
/// the column the card is showing, and the line under the picture says that one.
fn bill_of(
    example: &Example,
    query: usize,
    column: usize,
    lang: Lang,
    vars: &mut Vars,
) -> String {
    let from = example.letter(0, column);
    let to = example.query_letter(query, column);
    let cost = profile::price(example.votes(column, from))
        - example.column_score(query, column);
    scene_figure::num(vars, "bill_n", (column + 1) as f64);
    scene_figure::text(vars, "bill_from", &from.to_string());
    scene_figure::text(vars, "bill_to", &to.to_string());
    scene_figure::num(vars, "bill_cost", f64::from(cost) / 100.0);
    copy::say(
        DIR,
        if cost == 0 { "bill.free" } else { "bill.paid" },
        lang,
        &*vars,
    )
}

/// The one change in one query that costs the most.
fn worst_change(example: &Example, query: usize) -> Option<usize> {
    example.queries[query]
        .changes
        .iter()
        .map(|(column, _)| *column)
        .max_by_key(|column| {
            profile::price(example.votes(*column, example.letter(0, *column)))
                - example.column_score(query, *column)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    use bevy::prelude::Vec2;
    use helixplay_core::profile::EXAMPLES;

    use crate::cli::Options;
    use crate::figure_check;
    use crate::scene::Driver;
    use crate::scene_reel::Still;

    fn state(index: usize) -> State {
        let mut state = State::new(&Options::default());
        state.index = index;
        state.rebuild();
        state
    }

    fn vars_at(state: &State, tick: usize) -> Vars {
        Profile::vars(state, tick, Lang::Zh)
    }

    fn records(vars: &Vars, name: &str) -> Vec<Record> {
        match vars.get(name) {
            Some(Var::Records(rows)) => rows.clone(),
            _ => panic!("the bag has no `{name}`"),
        }
    }

    fn number(record: &Record, key: &str) -> f64 {
        match record.get(key) {
            Some(Var::Num(value)) => *value,
            _ => panic!("record has no `{key}`"),
        }
    }

    fn word(record: &Record, key: &str) -> String {
        match record.get(key) {
            Some(Var::Word(value)) | Some(Var::Text(value)) => value.clone(),
            _ => panic!("record has no `{key}`"),
        }
    }

    fn stills(state: &State) -> Vec<Still> {
        (0..state.trace.timeline_len())
            .map(|tick| Still::of(scene_figure::compile(DIR, &vars_at(state, tick))))
            .collect()
    }

    /// The card reads the column just built, then the one just scored, and at
    /// the report it parks on the column that decides the bill — so the last
    /// frame shows the column the closing line names.
    #[test]
    fn the_card_follows_the_column_being_built_then_scored() {
        let example = EXAMPLES[0];
        let trace = profile::trace(example);
        let card = |tick: usize| card_column(example, trace.step(tick));
        assert_eq!(card(0), None);
        assert_eq!(card(1), Some(0));
        assert_eq!(card(18), Some(17));
        assert_eq!(card(19), Some(0));
        assert_eq!(card(36), Some(17));
        assert_eq!(card(37), Some(12));
    }

    /// Every tick says a line in both languages: the four stages each have one,
    /// and the opening line is the specimen's own question.
    #[test]
    fn every_tick_has_a_line_in_both_languages() {
        for index in 0..EXAMPLES.len() {
            let state = state(index);
            for tick in 0..state.trace.timeline_len() {
                for lang in [Lang::Zh, Lang::En] {
                    let line = state.narration(tick, lang);
                    assert!(!line.trim().is_empty(), "{index} tick {tick} in {lang:?}");
                }
            }
        }
    }

    /// The closing line puts both bills side by side: one query pays 2.32 in the
    /// column that never saw anything else, the other pays nothing because the
    /// column already held its letter.
    #[test]
    fn the_closing_line_puts_both_bills_side_by_side() {
        for (index, pays) in [(0, "罚 2.32"), (1, "罚 2.32")] {
            let state = state(index);
            let last = state.trace.timeline_len() - 1;
            let vars = vars_at(&state, last);
            let closing = match vars.get("closing") {
                Some(Var::Text(text)) => text.clone(),
                _ => panic!("no closing line"),
            };
            assert!(closing.contains(pays), "{closing}");
            assert!(
                closing.contains("不罚") || closing.contains("罚 1.00"),
                "{closing}"
            );
        }
    }

    /// The marks sit on the card rows their letters land on. Column 13 is
    /// `PPPP`, so the query that keeps `P` marks the first row — and the one that
    /// changes it to `A` marks the row the column never held, which is the row
    /// the card adds for exactly that letter.
    #[test]
    fn the_marks_sit_on_the_rows_the_queries_land_on() {
        let state = state(0);
        let rows = |column: usize| EXAMPLES[0].card_rows(column);
        assert_eq!(row_of(&rows(12), 'P'), Some(0));
        assert_eq!(row_of(&rows(12), 'A'), Some(1));
        // Column 14 is `WTEA`: four residues with one vote each, so the card
        // prints them in letter order and `W` is the last row.
        assert_eq!(row_of(&rows(13), 'A'), Some(0));
        assert_eq!(row_of(&rows(13), 'W'), Some(3));
        // Tick 13 is column 13 being built.
        let vars = vars_at(&state, 13);
        let marks = records(&vars, "marks");
        assert_eq!(marks.len(), QUERIES);
        let at = |query: usize| {
            marks
                .iter()
                .find(|mark| number(mark, "query") == query as f64)
                .map_or(-1.0, |mark| number(mark, "row"))
        };
        // `P13→A` is the one that changed this column, so it marks the row the
        // column never held; `W14→A` still reads `P` here and marks the first.
        assert_eq!(at(0), 1.0);
        assert_eq!(at(1), 0.0);
    }

    /// A letter the column never held is the one that pays, and the card says so
    /// with its own ink: the price of a zero-vote row is the alert colour, every
    /// other price is ordinary text.
    #[test]
    fn the_letter_that_pays_is_the_one_the_column_never_held() {
        let state = state(0);
        // Column 13 (`PPPP`) never saw `A`, and both queries ask for it.
        let vars = vars_at(&state, 13);
        let card = records(&vars, "card");
        assert_eq!(
            word(&card[0], "price_ink"),
            ink::hex(theme::TEXT),
            "a held residue is ordinary text"
        );
        let pays = card
            .iter()
            .find(|record| number(record, "votes") == 0.0)
            .expect("a column of four identical residues has a row with no votes");
        assert_eq!(word(pays, "price_ink"), ink::hex(theme::MISS));
        assert!(number(pays, "price") < 0.0);
    }

    /// The cursor band rides the column being read, and is not drawn at the
    /// question or at the report.
    #[test]
    fn the_band_rides_the_column_being_read() {
        let state = state(0);
        assert!(records(&vars_at(&state, 0), "cursor").is_empty());
        let vars = vars_at(&state, 5);
        let cursor = records(&vars, "cursor");
        assert_eq!(cursor.len(), 1);
        assert_eq!(number(&cursor[0], "column"), 4.0);
        assert_eq!(number(&vars, "n"), 5.0);
        let last = state.trace.timeline_len() - 1;
        assert!(records(&vars_at(&state, last), "cursor").is_empty());
    }

    /// The statistics panel: how far the walk got, and where each query stands.
    #[test]
    fn the_statistics_carry_the_column_and_both_totals() {
        let state = state(0);
        let rows = state.stats(state.trace.timeline_len() - 1, Lang::Zh);
        assert_eq!(rows.len(), 4);
        assert!(rows[0].contains("18/18"), "{}", rows[0]);
        assert!(rows[2].contains("+19.86"), "{}", rows[2]);
        assert!(rows[3].contains("+22.18"), "{}", rows[3]);
    }

    /// The price ladder under the card is a sentence, but its five numbers are
    /// the model's: a ladder that drifted from `price()` would have the card
    /// paying out of a table the picture no longer agrees with.
    #[test]
    fn the_ladder_is_the_five_prices_the_model_computes() {
        for lang in [Lang::Zh, Lang::En] {
            let line = copy::lookup(DIR, "ladder", lang).expect("the ladder");
            for (votes, price) in profile::prices().iter().enumerate() {
                let step = format!(
                    "{votes} {}",
                    helixsvg::printed(f64::from(*price) / 100.0, "bits")
                );
                assert!(line.contains(&step), "{line} 里没有 {step}");
            }
        }
    }

    /// Every mark of every tick stays on the page: the block is measured from
    /// the left edge, the card from the right one, and neither may run into the
    /// footer band.
    #[test]
    fn every_mark_of_every_tick_stays_on_the_page() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        for index in 0..EXAMPLES.len() {
            let state = state(index);
            figure_check::marks_on_the_page(&stills(&state), &frame, 1.0);
        }
    }

    /// The three lines under the picture are the page's own footer baselines,
    /// not three lines the scene worked out for itself.
    #[test]
    fn the_three_footers_take_the_page_s_lines() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let state = state(0);
        let figure = scene_figure::compile(DIR, &vars_at(&state, 1));
        let mut lines = Vec::new();
        for item in &figure.items {
            if let helixsvg::Item::Text { pos, .. } = item
                && pos.x < frame.main.min.x + 8.0
            {
                lines.push(pos.y);
            }
        }
        for (name, baseline) in [
            ("arithmetic", frame.foot.strip),
            ("note", frame.foot.note),
            ("closing", frame.foot.closing),
        ] {
            assert!(
                lines.iter().any(|y| (y - baseline).abs() < 0.01),
                "no line on the {name} baseline: {lines:?}"
            );
        }
    }

    /// Every tick of every specimen compiles, in both languages: the file is the
    /// drawing, so a missing name is a panic rather than a gap on screen.
    #[test]
    fn every_tick_of_every_specimen_compiles() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        for index in 0..EXAMPLES.len() {
            let state = state(index);
            for tick in 0..state.trace.timeline_len() {
                for lang in [Lang::Zh, Lang::En] {
                    let vars = Profile::vars(&state, tick, lang);
                    let figure = scene_figure::compile(DIR, &vars);
                    assert!(!figure.items.is_empty(), "{index} tick {tick}");
                    let still = Still::of(figure);
                    figure_check::marks_on_the_page(
                        std::slice::from_ref(&still),
                        &frame,
                        1.0,
                    );
                }
            }
        }
    }
}
