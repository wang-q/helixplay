//! Lambda: where the constant in `E = K m n e^(-lambda S)` comes from.
//!
//! The significance screen treated lambda as a property of the scoring system
//! and stopped there. This one opens it: the constant is the positive root of
//! `sum p_i p_j exp(lambda s_ij) = 1`, and the table has one only if its
//! expected score is negative.
//!
//! The left half is the table itself, sixteen cells, and a running total that
//! turns out to be the slope of the curve at zero. The plot beside it is that
//! curve: it starts at `(0, 1)` because the sixteen probabilities add up to
//! one, dips while the slope is negative, and has to come back up through the
//! line - where it does is lambda.
//!
//! The search is a bisection, drawn as a bracket that halves under the plot.
//! The algebra on the right is the same answer without the loop: with four
//! equally common letters and a `+1/-1` table the sum is
//! `0.25e^l + 0.75e^-l`, so `u = e^l` turns it into `u^2 - 4u + 3 = 0`.
//!
//! The picture - the grid, the curve in ninety-six pieces, the bracket, the
//! probe, the diamond on the crossing, the algebra column and the three footer
//! lines - is `assets/scenes/lambda/figure.hxs`, whole. The file places its own
//! columns and rows out of the page's slots, so this scene hands over no
//! coordinate: what leaves here is the run (which cell is under the cursor, the
//! sum so far, where the bracket closed, the two ends of every curve segment)
//! and the words each tick says.
//!
//! The words are the same directory's `copy.*.txt`, and so is the script. The
//! stage a tick is in is not a counter: the search says one thing when its
//! probe came out high and another when it came out low, and the two endings
//! differ in every line and in the statistics panel's four rows, so the stage
//! name carries the case (`solve.high`, `report.none`) and `say.<stage>` decides
//! which sentence that case prints.

use bevy::prelude::*;
use helixplay_core::lambda::{self, CELLS, LETTERS, START, Stage, column_of, row_of};
use helixsvg::{Record, Var, Vars};

use crate::copy;
use crate::ink;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Story};
use crate::theme;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Lambda,
    name: Phrase::asset(DIR, "name"),
    subtitle: Phrase::asset(DIR, "subtitle"),
    tagline: Phrase::asset(DIR, "tagline"),
    template: PAGE,
    category: Category::Probability,
    aliases: &["lambda", "karlin", "scoring-system", "nats"],
    // Empty: the paragraphs are `handout.1`.. in the copy file, and
    // `Scene::handout` reads them from there.
    handout: &[],
};

/// This screen's copy and figure directory, `assets/scenes/lambda/`.
const DIR: &str = "lambda";

/// Three blocks across one stage: the grid, the curve it is a slope of, and the
/// algebra that skips the loop. None of them is a side panel, so the template is
/// a single wide column.
const PAGE: Template = Template::FigureCaption;

/// Pieces the curve is drawn in: ninety-six segments is one every other pixel
/// across the plot, which is finer than the line is wide.
const SEGMENTS: usize = 96;

/// Which of the four cells are matches: the diagonal.
fn is_match(cell: usize) -> bool {
    row_of(cell) == column_of(cell)
}

/// What this screen offers and how it says it.
///
/// The walk - which table is open, its run, the rebuild after a switch -
/// belongs to [`Story`]; this type holds what is `lambda`'s own: the case each
/// tick fell into, and the numbers the sentences and the drawing talk about.
pub struct Lambda;

/// The open specimen and its run.
pub type State = Story<Lambda>;

impl Model for Lambda {
    type Trace = lambda::Trace;
    type Example = &'static lambda::Example;
    type Plan = Frame;

    const SCENE: Scene = Scene::Lambda;
    const TEMPLATE: Template = PAGE;
    /// The whole screen is `assets/scenes/lambda/figure.hxs`, so nothing is
    /// painted here.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Lambda));
    /// The words are files too: the script, the algebra column per table shape,
    /// the statistics panel's four rows, the specimen's own question.
    const ASSETS: Option<&'static str> = Some(DIR);

    fn trace(example: &'static Self::Example) -> lambda::Trace {
        lambda::trace(example)
    }

    /// The figure places its own columns and rows; the page is all this screen
    /// asks the window for.
    fn plan(frame: &Frame, _example: &Self::Example, _trace: &lambda::Trace) -> Frame {
        *frame
    }

    fn timeline_len(trace: &lambda::Trace) -> usize {
        trace.timeline_len()
    }

    const SPEED: f32 = 2.0;

    /// Which case `tick` fell into, as the script's own `say.<stage>` key.
    ///
    /// The search asks a question with two answers - the probe came out above
    /// the line, or below it - and they are not the same sentence. The ending
    /// asks a bigger one: a bracket to point at, or no root at all, which
    /// changes the closing line and all four rows of the panel. Naming the case
    /// puts the choice in the file; `stage.phase` folds all six back into three
    /// phases.
    fn stage(trace: &lambda::Trace, tick: usize) -> Option<&'static str> {
        Some(match trace.stage(tick) {
            Stage::Ask => "ask",
            Stage::Score => "score",
            Stage::Solve => {
                if trace.step(tick).value > 1.0 {
                    "solve.high"
                } else {
                    "solve.low"
                }
            }
            Stage::Report => {
                if trace.found(tick) {
                    "report.found"
                } else {
                    "report.none"
                }
            }
        })
    }

    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        fill(story, tick, lang, vars);
    }
}

/// Every value this screen spells, in one bag.
///
/// Read by the sentences the shell says and by the figure, which is compiled
/// against this same bag: a `{sum}` in a line and a `$sum` beside the grid are
/// one number under two spellings. What the drawing gets is its *data* - one
/// record per cell, the ninety-six curve segments, the two ends of the bracket,
/// where the probe was taken, the four algebra lines - and no coordinate: where
/// they sit is the figure's.
fn fill(story: &Story<Lambda>, tick: usize, lang: Lang, vars: &mut Vars) {
    let example = story.example();
    let trace = &story.trace;
    let step = trace.step(tick);
    let cell = step.cell.unwrap_or(0);

    // The sentences' numbers. `decimals=4` keeps the sum a measured quantity
    // (trailing zeros dropped); `fixed=4` is the dial the readings share.
    scene_figure::num(vars, "scored", step.scored as f64);
    scene_figure::num(vars, "sum", step.running);
    scene_figure::num(vars, "expected", trace.expected());
    scene_figure::num(vars, "add", example.contribution(cell));
    scene_figure::text(vars, "row", LETTERS[row_of(cell)]);
    scene_figure::text(vars, "col", LETTERS[column_of(cell)]);
    scene_figure::num(vars, "score", f64::from(trace.score(cell)));
    scene_figure::num(vars, "point", step.point);
    scene_figure::num(vars, "value", step.value);
    scene_figure::num(vars, "low", step.low);
    scene_figure::num(vars, "high", step.high);
    scene_figure::num(vars, "width", trace.width(tick));
    scene_figure::num(vars, "probes", trace.probes() as f64);
    // The match score, which is what `u = e^(lambda s)` stands in for. Not the
    // tick: `step` is the table's own number, and the sentences say `{step:0}`.
    scene_figure::num(vars, "step", f64::from(example.step()));
    scene_figure::num(vars, "exact", trace.exact().unwrap_or(0.0));

    // The specimen's own question: a line of the copy file keyed by its id.
    let question = copy::say_case(DIR, "question", example.id, lang, vars);
    scene_figure::text(vars, "question", &question);

    // One record per cell: where it sits, what it says, and the two inks this
    // tick gives it. The three tints and the three inks are the run's - the
    // cell under the cursor, the cells already added, the rest - so they arrive
    // as eight bits a channel rather than as a palette name (a name cannot carry
    // the weight the fill needs).
    let cells: Vec<Record> = (0..CELLS)
        .map(|cell| {
            let now = step.cell == Some(cell);
            let done = step.scored > cell;
            let fill = if now {
                theme::ACCENT.with_alpha(0.30)
            } else if done {
                theme::WARM.with_alpha(0.14)
            } else {
                theme::GAP.with_alpha(0.16)
            };
            let ink = if now {
                theme::TEXT
            } else if is_match(cell) {
                theme::TEXT_SECONDARY
            } else {
                theme::TEXT_DIM
            };
            record([
                ("col", Var::Num(column_of(cell) as f64)),
                ("row", Var::Num(row_of(cell) as f64)),
                // 分数是一个计数之差，不是算出来的小数：点数由 `format=tally`
                // 说（整数、正号常在），场景只交数。
                ("score", Var::Num(f64::from(example.score(cell)))),
                ("fill", Var::Word(ink::hex(fill))),
                ("ink", Var::Word(ink::hex(ink))),
            ])
        })
        .collect();
    vars.insert("cells".to_owned(), Var::Records(cells));

    // The four letters, twice: over the columns and beside the rows.
    let letters = LETTERS.iter().map(|letter| letter.to_string()).collect();
    vars.insert("letters".to_owned(), Var::Texts(letters));

    // The running total, red while it is negative and warm once it is not.
    let sum_ink = if step.running < 0.0 {
        theme::ACCENT
    } else {
        theme::WARM
    };
    vars.insert("sum_ink".to_owned(), Var::Word(ink::hex(sum_ink)));

    // The curve: ninety-six segments, each with its two ends in lambda and f.
    // Nothing at all while the first act is still working out the slope.
    let curve: Vec<Record> = match trace.stage(tick) {
        Stage::Ask | Stage::Score => Vec::new(),
        _ => (0..SEGMENTS)
            .map(|index| {
                let from = START * index as f64 / SEGMENTS as f64;
                let to = START * (index + 1) as f64 / SEGMENTS as f64;
                record([
                    ("from", Var::Num(from)),
                    ("to", Var::Num(to)),
                    ("fa", Var::Num(example.curve(from))),
                    ("fb", Var::Num(example.curve(to))),
                ])
            })
            .collect(),
    };
    vars.insert("curve".to_owned(), Var::Records(curve));

    // The bracket the last probe left. Its two ends travel as lambda; whether
    // it is wide enough to draw is the figure's question, since the answer
    // depends on how wide the plot is.
    let bracket = trace.bracket(tick);
    let (low, high) = bracket.unwrap_or((0.0, 0.0));
    scene_figure::num(vars, "bracket_low", low);
    scene_figure::num(vars, "bracket_high", high);
    vars.insert(
        "bracket_has".to_owned(),
        Var::Num(if bracket.is_some() { 1.0 } else { 0.0 }),
    );

    // The probe: the point it was taken at and the value it found. The first
    // probe is grey, every one after it is accent. `point` and `value` are
    // already in the bag for the sentences; these two names are the ones the
    // drawing asks for, so a sentence and a mark cannot drift apart.
    vars.insert(
        "probe_has".to_owned(),
        Var::Num(if step.probe.is_some() { 1.0 } else { 0.0 }),
    );
    let probe_ink = if step.probe == Some(0) {
        theme::TEXT_SECONDARY
    } else {
        theme::ACCENT.with_alpha(0.7)
    };
    vars.insert("probe_ink".to_owned(), Var::Word(ink::hex(probe_ink)));

    // The diamond on the crossing: the hand solution, once the search has one.
    let root = trace.stage(tick) == Stage::Report && trace.exact().is_some();
    vars.insert(
        "root_has".to_owned(),
        Var::Num(if root { 1.0 } else { 0.0 }),
    );

    // The algebra column. Line 0 is the equation itself, on screen from the
    // first tick; lines 1-3 arrive with the report. The words are per table
    // shape (`algebra.<kind>.<line>`, keyed by `Example::key`), because
    // `e^lambda` and `e^2lambda` are different sentences rather than one
    // sentence with a different hole.
    let kind = example.key();
    let shown = trace.stage(tick) == Stage::Report;
    let mut lines = Vec::with_capacity(4);
    let mut inks = Vec::with_capacity(4);
    for line in 0..4 {
        let text = if line == 0 || shown {
            copy::say(DIR, &format!("algebra.{kind}.{line}"), lang, vars)
        } else {
            String::new()
        };
        lines.push(text);
        let ink = if line == 0 {
            theme::TEXT
        } else if line == 3 && trace.found(tick) {
            theme::ACCENT
        } else {
            theme::TEXT_SECONDARY
        };
        inks.push(ink::hex(ink));
    }
    vars.insert("algebra".to_owned(), Var::Texts(lines));
    vars.insert("algebra_ink".to_owned(), Var::Words(inks));

    // The two lines that only some ticks have. A stage's line leaves a slot out
    // when the tick has nothing to put in it, and the figure prints an empty
    // string - zero width, so the left edge is still where it was.
    scene_figure::text(vars, "bracket", &part(story, tick, "bracket", lang, vars));
    // The bisection's heading is a static word, but it belongs to the block, so
    // it is there when the block is and a blank line when it is not: a text run
    // has no opacity to fade (nothing behind it to blend with), and an empty
    // string is zero wide, so the column's left edge does not move either way.
    let head = if trace.bracket(tick).is_some() {
        copy::lookup(DIR, "bracket_head", lang).unwrap_or_default()
    } else {
        ""
    };
    scene_figure::text(vars, "bracket_head", head);
    scene_figure::text(vars, "closing", &part(story, tick, "closing", lang, vars));
}

/// One named part of this tick's line, or the empty string when the tick's slot
/// leaves it out.
///
/// The shell reads `read` / `strip` / `note` off the same `say.<stage>` row for
/// the figure (`$say:…`); these two are the ones a tick may not have, so they
/// travel as plain text and a missing slot is a blank line rather than a panic.
fn part(
    story: &Story<Lambda>,
    tick: usize,
    name: &str,
    lang: Lang,
    vars: &Vars,
) -> String {
    let Some(stage) = Lambda::stage(&story.trace, tick) else {
        return String::new();
    };
    copy::fields(DIR, &format!("say.{stage}"))
        .into_iter()
        .find(|(slot, _)| *slot == name)
        .map(|(_, key)| copy::say(DIR, key, lang, vars))
        .unwrap_or_default()
}

/// One record: a row of values that belong to the same thing.
fn record<const N: usize>(pairs: [(&str, Var); N]) -> Record {
    pairs
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::cli::Options;
    use crate::scene::Driver;
    use crate::scene_phase::Phase;
    use crate::scene_reel::Still;
    use helixplay_core::lambda::EXAMPLES;

    fn state(index: usize) -> State {
        let mut state = State::new(&Options::default());
        state.index = index;
        state.rebuild();
        state
    }

    /// One tick's numbers, without the page, the panels or the words: what
    /// `lambda` itself puts in the bag.
    fn bag(state: &State, tick: usize, lang: Lang) -> Vars {
        let mut vars = Vars::new();
        Lambda::facts(state, tick, lang, &mut vars);
        vars
    }

    /// The one entry of a run of texts, or the empty string when it is empty.
    fn first_text(vars: &Vars, name: &str) -> String {
        match vars.get(name) {
            Some(Var::Texts(items)) => items.first().cloned().unwrap_or_default(),
            other => panic!("`{name}` is {other:?}, not a run of lines"),
        }
    }

    /// A text the bag holds, as the figure would print it.
    fn text(vars: &Vars, name: &str) -> String {
        match vars.get(name) {
            Some(Var::Text(text)) | Some(Var::Word(text)) => text.clone(),
            other => panic!("`{name}` is {other:?}, not a line"),
        }
    }

    /// A still of one tick, exactly as the viewer's default paint makes it.
    fn still(state: &State, tick: usize, lang: Lang) -> Still {
        Still::of(scene_figure::compile(DIR, &Lambda::vars(state, tick, lang)))
    }

    #[test]
    fn the_grid_fills_one_cell_at_a_time() {
        let state = state(0);
        assert_eq!(state.trace.step(0).cell, None);
        assert_eq!(state.trace.step(1).cell, Some(0));
        assert_eq!(state.trace.step(16).cell, Some(15));
        // The first cell is a match: one sixteenth, positive.
        assert!((state.trace.step(1).running - 0.0625).abs() < 1e-12);
        // Sixteen cells later the sum is exactly minus a half.
        assert_eq!(state.trace.step(16).running, -0.5);
        assert_eq!(state.trace.step(17).cell, None);
    }

    #[test]
    fn every_tick_has_a_line_a_note_and_a_narration() {
        for (index, example) in EXAMPLES.iter().enumerate() {
            let state = state(index);
            for tick in 0..state.trace.timeline_len() {
                for lang in [Lang::Zh, Lang::En] {
                    let vars = Lambda::vars(&state, tick, lang);
                    assert!(
                        !state.narration(tick, lang).trim().is_empty(),
                        "{}: narration {tick} in {lang:?}",
                        example.id
                    );
                    for part in ["read", "strip", "note"] {
                        let line = match vars.get("say") {
                            Some(Var::Record(row)) => match row.get(part) {
                                Some(Var::Text(line)) => line.clone(),
                                other => panic!("say.{part} is {other:?}"),
                            },
                            other => panic!("no say record: {other:?}"),
                        };
                        assert!(
                            !line.trim().is_empty(),
                            "{}: {part} {tick} in {lang:?}",
                            example.id
                        );
                    }
                    assert!(
                        !text(&vars, "closing").trim().is_empty()
                            == (tick + 1 == state.timeline_len()),
                        "{}: closing {tick} in {lang:?}",
                        example.id
                    );
                }
            }
        }
    }

    #[test]
    fn the_algebra_arrives_with_the_report() {
        let state = state(0);
        // The equation itself is on screen from the first tick.
        assert_eq!(
            first_text(&bag(&state, 0, Lang::Zh), "algebra"),
            "f(λ) = 0.25e^λ + 0.75e^-λ"
        );
        // The second line waits for the report.
        let lines = match bag(&state, 20, Lang::Zh).get("algebra") {
            Some(Var::Texts(lines)) => lines.clone(),
            other => panic!("no algebra: {other:?}"),
        };
        assert_eq!(lines.len(), 4);
        assert_eq!(lines[1], "");
        let last = state.trace.timeline_len() - 1;
        let lines = match bag(&state, last, Lang::Zh).get("algebra") {
            Some(Var::Texts(lines)) => lines.clone(),
            other => panic!("no algebra: {other:?}"),
        };
        assert!(lines[2].contains("u = 1 或 3"), "{:?}", lines[2]);
        assert!(lines[3].contains("1.0986"), "{:?}", lines[3]);
    }

    #[test]
    fn the_closing_line_names_the_root() {
        let plain = state(0);
        let last = plain.timeline_len() - 1;
        let closing = text(&bag(&plain, last, Lang::Zh), "closing");
        assert!(closing.contains("ln 3 / 1 = 1.0986"), "{closing}");
        let doubled = state(1);
        let last = doubled.timeline_len() - 1;
        let closing = text(&bag(&doubled, last, Lang::Zh), "closing");
        assert!(closing.contains("ln 3 / 2 = 0.5493"), "{closing}");
    }

    #[test]
    fn the_shifted_table_says_there_is_no_root() {
        let state = state(2);
        let last = state.timeline_len() - 1;
        let vars = Lambda::vars(&state, last, Lang::Zh);
        let closing = text(&vars, "closing");
        assert!(closing.contains("0.5"), "{closing}");
        assert!(!closing.contains("ln 3"), "{closing}");
        // The reading under the plot has to say so as well, not print a stale
        // zero; and there is no bracket to read.
        let read = match vars.get("say") {
            Some(Var::Record(row)) => match row.get("read") {
                Some(Var::Text(line)) => line.clone(),
                other => panic!("say.read is {other:?}"),
            },
            other => panic!("no say record: {other:?}"),
        };
        assert_eq!(read, "没有正根");
        assert!(text(&vars, "bracket").is_empty());
    }

    #[test]
    fn the_phases_follow_the_acts() {
        let state = state(0);
        assert_eq!(state.phase(0), Phase::Test);
        assert_eq!(state.phase(1), Phase::Score);
        assert_eq!(state.phase(16), Phase::Score);
        assert_eq!(state.phase(17), Phase::Narrow);
        assert_eq!(state.phase(state.timeline_len() - 1), Phase::Test);
    }

    /// The search's two answers are two names, not one name and an `if` inside
    /// the sentence.
    #[test]
    fn the_search_names_which_way_its_probe_came_out() {
        let state = state(0);
        let mut high = 0;
        let mut low = 0;
        for tick in 0..state.timeline_len() {
            match Lambda::stage(&state.trace, tick) {
                Some("solve.high") => high += 1,
                Some("solve.low") => low += 1,
                _ => {}
            }
        }
        // The plain table's root sits above the midpoint of 0..2, so the first
        // probe comes out low and the bracket climbs: both cases happen.
        assert!(high > 0, "no probe ever came out high");
        assert!(low > 0, "no probe ever came out low");
    }

    #[test]
    fn the_statistics_carry_the_sum_the_root_and_the_width() {
        let state = state(0);
        let rows = state.stats(0, Lang::Zh);
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0], "格 0/16");
        // A whole number carries no place: `format=num`, not `decimals=4`.
        assert_eq!(rows[1], "期望分数 0");
        // The root is only announced once the walk has finished.
        assert_eq!(rows[2], "λ -");
        assert_eq!(rows[3], "区间宽 -");
        let last = state.timeline_len() - 1;
        let rows = state.stats(last, Lang::Zh);
        assert_eq!(rows[0], "格 16/16");
        assert_eq!(rows[1], "期望分数 -0.5");
        assert_eq!(rows[2], "λ 1.0986");
        assert!(rows[3].starts_with("区间宽"), "{:?}", rows[3]);
    }

    /// The curve is the search's, not the first act's: ninety-six segments
    /// appear with the first probe and are gone again in the report? No - they
    /// stay, because the report is about the crossing.
    #[test]
    fn the_curve_arrives_with_the_search_and_stays() {
        let state = state(0);
        let count = |tick: usize| match bag(&state, tick, Lang::Zh).get("curve") {
            Some(Var::Records(segments)) => segments.len(),
            other => panic!("no curve: {other:?}"),
        };
        assert_eq!(count(0), 0, "the question tick has no curve");
        assert_eq!(count(16), 0, "the first act is still working out its slope");
        assert_eq!(count(17), SEGMENTS);
        assert_eq!(count(state.timeline_len() - 1), SEGMENTS);
    }

    /// Every segment ends where the next one starts, and no segment is empty:
    /// a gap between two pieces would draw as a break in the curve.
    #[test]
    fn the_curve_is_one_run_of_segments() {
        let state = state(0);
        let segments = match bag(&state, 17, Lang::Zh).get("curve") {
            Some(Var::Records(segments)) => segments.clone(),
            other => panic!("no curve: {other:?}"),
        };
        let number = |record: &Record, field: &str| match record.get(field) {
            Some(Var::Num(value)) => *value,
            other => panic!("{field} is {other:?}"),
        };
        for pair in segments.windows(2) {
            assert!(
                (number(&pair[0], "to") - number(&pair[1], "from")).abs() < 1e-12,
                "a gap in the curve"
            );
        }
        for segment in &segments {
            assert!(number(segment, "to") > number(segment, "from"));
        }
        // The last piece ends at the right edge of the axis.
        let end = number(segments.last().expect("segments"), "to");
        assert!((end - START).abs() < 1e-12, "{end}");
    }

    /// At least one segment of the plain table leaves the top of the frame -
    /// that is why the figure fades the ones that do rather than clipping them.
    #[test]
    fn the_plain_curve_leaves_the_top_and_comes_back() {
        let state = state(0);
        let example = state.example();
        let high = example.curve(START);
        assert!(high > 1.9, "{high}");
    }

    #[test]
    fn the_bracket_narrows_inside_the_axis() {
        for index in [0, 1] {
            let trace = lambda::trace(EXAMPLES[index]);
            let (low, high) = trace.bracket(trace.timeline_len() - 1).unwrap();
            assert!(low >= 0.0);
            assert!(high <= START);
            assert!(low < high);
        }
    }

    #[test]
    fn the_grid_reads_matches_along_the_diagonal() {
        let state = state(0);
        let example = state.example();
        for cell in 0..CELLS {
            assert_eq!(example.score(cell) > 0, is_match(cell), "cell {cell}");
        }
    }

    /// The whole screen is one file: a tick compiles without a coordinate from
    /// this module, and the words are on it.
    #[test]
    fn the_picture_is_one_file() {
        let state = state(0);
        let still = still(&state, 0, Lang::Zh);
        assert!(!still.labels.is_empty(), "nothing to print");
        let words: Vec<&str> = still
            .labels
            .iter()
            .map(|label| label.text.as_str())
            .collect();
        assert!(words.contains(&"A"), "{words:?}");
        assert!(
            words.iter().any(|word| word.contains("4×4")),
            "the heading is not in the figure: {words:?}"
        );
    }
}
