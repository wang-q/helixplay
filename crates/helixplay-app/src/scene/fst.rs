//! Population differentiation: one species split into two samples, twelve loci,
//! and the share of the diversity the split accounts for.
//!
//! `Gst` is `(Ht - Hs) / Ht`: the diversity the split explains over the diversity
//! there is — and its ceiling is not 1. Two samples at 0.8 and 0.4 differ by 0.4
//! and keep 0.40 of their 0.48 inside, so the ratio is 0.14, a third of the 0.43
//! the same `Hs` allows. Reading 0.14 on a fixed scale says "almost none";
//! reading it against its ceiling says "a third of the way up".
//!
//! The picture, the page's slots, the panels, the inks of each row state and
//! every word — down to the specimen's own question — are in
//! `assets/scenes/fst/`. The shell reads them (`Model::ASSETS`: the page's slots,
//! the panels the copy file names, the stage's line, the statistics panel), so
//! what is left here is the one thing only this screen knows: what its run came
//! to at a tick — which rows the walk has reached, the arithmetic, one record per
//! locus.

use bevy::prelude::*;
use helixplay_core::fst::{self, Stage};
use helixsvg::{Record, Var, Vars};

use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Story};

/// This screen's copy and figure directory, `assets/scenes/fst/`.
const DIR: &str = "fst";

/// Two bar columns on the left, the card and the ledger in the rail.
///
/// No footer band: the figure draws its own three lines and owns the page's
/// full height, so the stack can sit in the middle of the page
/// (`assets/scenes/fst/figure.hxs`).
const PAGE: Template = Template::FigureSidebar;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Fst,
    name: Phrase::asset(DIR, "name"),
    subtitle: Phrase::asset(DIR, "subtitle"),
    tagline: Phrase::asset(DIR, "tagline"),
    template: PAGE,
    category: Category::Population,
    aliases: &["fst", "gst", "differentiation", "population"],
    // Empty: `handout.1`.. in the copy file, read by `Scene::handout`.
    handout: &[],
};

/// What this screen offers and how it says it.
///
/// The walk itself — which example is open, its run, the rebuild after a switch —
/// belongs to [`Story`]; this type holds what is `fst`'s own: the specimens and
/// the numbers each tick's sentences, panels and marks talk about.
pub struct Fst;

/// The open specimen and its run.
pub type State = Story<Fst>;

impl Model for Fst {
    type Trace = fst::Trace;
    type Example = &'static fst::Example;
    type Plan = Frame;

    const SCENE: Scene = Scene::Fst;
    const TEMPLATE: Template = PAGE;
    /// The whole screen is `assets/scenes/fst/figure.hxs`, so nothing is painted
    /// here.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Fst));
    /// Every word, the panels' rows and the stage table are the copy files' —
    /// including which stage each tick is in (`stage.phase`).
    const ASSETS: Option<&'static str> = Some(DIR);
    /// Twelve short rows and a two-sentence footer read better at double rate.
    const SPEED: f32 = 2.0;

    fn trace(example: &'static Self::Example) -> fst::Trace {
        fst::trace(example)
    }

    /// The figure places its own columns and rows; the page is all this screen
    /// asks the window for.
    fn plan(frame: &Frame, _example: &Self::Example, _trace: &fst::Trace) -> Frame {
        *frame
    }

    fn timeline_len(trace: &fst::Trace) -> usize {
        trace.timeline_len()
    }

    /// The stage the script is in — `say.ask`, `say.walk`, `say.sum`,
    /// `say.report` — and with it the phase the counter shows and the sentences
    /// the panel says.
    fn stage(trace: &fst::Trace, tick: usize) -> Option<&'static str> {
        Some(trace.stage(tick).key())
    }

    /// The run's numbers and lists, and the three sentences its data picks.
    ///
    /// One bag for the whole screen, and the same bag the figure is compiled
    /// against: a `{between}` in a line of prose and a `$between` beside a bar
    /// are one value, written once. Two differences keep two names — `freq_gap`
    /// is p1 − p2, `between` is Ht − Hs — and a panel row reads the bag by name,
    /// so a name with no value is a blank row rather than a zero.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let step = trace.step(tick);
        let summary = trace.summary();

        // What the counter says, what the walk has counted, and what the
        // division came to.
        for (name, value) in [
            ("index", step.locus.map_or(0.0, |i| (i + 1) as f64)),
            ("count", trace.count() as f64),
            ("walked", step.walked as f64),
            ("sample", f64::from(fst::SAMPLE)),
            ("total_between", step.between),
            ("total_pooled", step.pooled),
            ("ratio", summary.fst()),
            ("mean", summary.gap),
            ("mean_hs", summary.within),
            ("ceiling", summary.ceiling()),
            ("share", 100.0 * summary.share()),
        ] {
            scene_figure::num(vars, name, value);
        }

        // One record per locus: the six numbers the row prints and the card
        // repeats, the row's ordinal, and the inks its state colours them in.
        // The statements in the file read fields (`$loci:p1`), so the columns
        // cannot drift apart.
        let loci: Vec<Record> = (1..=trace.count())
            .map(|row| {
                let walked = row <= step.walked;
                let ink = if step.locus == Some(row - 1) {
                    "ink.focus"
                } else if walked {
                    "ink.walked"
                } else {
                    "ink.pending"
                };
                locus_row(trace.locus(row - 1), row, walked, ink)
            })
            .collect();

        // The card describes the row the walk stopped at, so it prints that
        // row's numbers instead of a second copy of them — and its names are the
        // copy file's own list (`card.rows`), so a row added there needs no line
        // here. Before the first locus there is no row, and no value, which the
        // panel prints as a blank line.
        if let Some(index) = card_row(trace, tick) {
            for row in copy::rows(DIR, "card.rows") {
                let value = loci[index].get(row.key).unwrap_or_else(|| {
                    panic!(
                        "assets/scenes/{DIR}/copy.zh.txt: `card.rows` names `{}`, \
                         and a locus row has no field by that name",
                        row.key
                    )
                });
                vars.insert(row.key.to_owned(), value.clone());
            }
        }
        vars.insert("loci".to_owned(), Var::Records(loci));

        // Sentences the data picks rather than the stage: which band the share
        // fell in, what the specimen asked, and, at the report, which of the
        // closing line's two readings this run gets. The closing line is blank
        // until then, because the figure prints that slot on every tick.
        let verdict = summary.verdict().key();
        scene_figure::text(vars, "verdict", copy::case(DIR, "verdict", verdict, lang));
        let question = copy::case(DIR, "question", story.example().id, lang);
        scene_figure::text(vars, "question", question);
        let closing = match step.stage {
            Stage::Report => copy::case(DIR, "closing", closing_case(trace), lang),
            _ => "",
        };
        scene_figure::text(vars, "closing", closing);

        // No row under the cursor before the walk starts: an empty run is the
        // statement's absence, so the band needs no flag of its own.
        let band = match step.locus {
            Some(index) => vec![(index + 1) as f32],
            None => Vec::new(),
        };
        vars.insert("band_index".to_owned(), Var::Nums(band));
    }
}

/// The row the card describes: the one the walk counted last.
///
/// While the walk runs that is the row under the cursor, and once it is over it
/// is the last locus — the division and the report belong to no single row, and
/// the card keeps the last one rather than going blank in the reader's face.
/// Before the first locus nothing is counted, so there is no row at all.
fn card_row(trace: &fst::Trace, tick: usize) -> Option<usize> {
    let walked = trace.step(tick).walked;
    (walked > 0).then(|| (walked - 1).min(trace.count() - 1))
}

/// The closing line's case: which of its two readings this run gets.
///
/// Not a stage's question — the readings differ in what the data turned out to
/// be (nothing varies inside either sample, or something does) — while *whether*
/// the line appears at all is the report's.
fn closing_case(trace: &fst::Trace) -> &'static str {
    if trace.summary().within <= 0.0 {
        // Both samples fixed: the ceiling collapses onto 1 and the two
        // readings agree, which is the one case worth naming.
        "fixed"
    } else {
        "main"
    }
}

/// One locus's row: seven numbers and the inks its state gives them.
///
/// The file reads it by field — `$loci:p1`, `$loci:between` — so a row is built
/// whole and travels whole: a field added here is a field every statement can
/// ask for, and a misspelt one is reported at the `$`. The inks are the copy
/// file's `ink.<state>` line, each entry naming the field it colours, so a mark
/// added to the chart is a line there and a statement in the figure.
fn locus_row(locus: fst::Locus, row: usize, walked: bool, ink: &'static str) -> Record {
    // The share is blank until the walk reaches the locus: an empty run is zero
    // wide, so the right edge stays straight.
    let between = if walked {
        Var::Num(locus.between())
    } else {
        Var::Text(String::new())
    };
    let mut record: Record = [
        ("p1", Var::Num(locus.p1())),
        ("p2", Var::Num(locus.p2())),
        ("freq_gap", Var::Num(locus.gap())),
        ("hs", Var::Num(locus.within())),
        ("ht", Var::Num(locus.pooled())),
        ("between", between),
        ("name", Var::Num(row as f64)),
    ]
    .into_iter()
    .map(|(name, value)| (name.to_owned(), value))
    .collect();
    for (field, colour) in copy::fields(DIR, ink) {
        record.insert(field.to_owned(), Var::Word(colour.to_owned()));
    }
    record
}

#[cfg(test)]
mod tests {
    use super::*;
    use helixplay_core::fst::EXAMPLES;

    use crate::cli::Options;
    use crate::scene::{Driver, Phase};
    use crate::scene_reel::Still;
    use crate::scene_script;

    /// One tick's whole picture, exactly as the viewer's default paint makes it.
    fn still(story: &State, tick: usize, lang: Lang) -> Still {
        Still::of(scene_figure::compile("fst", &Fst::vars(story, tick, lang)))
    }

    fn state(index: usize) -> State {
        let mut state = State::new(&Options::default());
        state.index = index;
        state.rebuild();
        state
    }

    /// One part of a stage's line, the way the shell reads it.
    fn part(stage: Stage, name: &str) -> &'static str {
        scene_script::part(DIR, stage.key(), name)
    }

    /// One tick's numbers, without the page, the panels or the words: what
    /// `fst` itself puts in the bag.
    fn bag(state: &State, tick: usize, lang: Lang) -> Vars {
        let mut vars = Vars::new();
        Fst::facts(state, tick, lang, &mut vars);
        vars
    }

    /// A line of the page, printed: the sentence for `key` with the holes a
    /// tick's bag fills — the same pass the figure runs.
    fn painted(key: &str, state: &State, tick: usize, lang: Lang) -> String {
        copy::say(DIR, key, lang, &bag(state, tick, lang))
    }

    /// The closing line as the screen prints it: its case, then its sentence.
    fn closing(state: &State, lang: Lang) -> String {
        let key = format!("closing.{}", closing_case(&state.trace));
        painted(&key, state, state.trace.timeline_len() - 1, lang)
    }

    /// Every rectangle in a still, as `(left, bottom, right, top)`.
    fn rects(still: &Still) -> Vec<(f32, f32, f32, f32)> {
        still
            .items
            .iter()
            .filter_map(|item| match item {
                helixsvg::Item::Rect { min, max, .. } => {
                    Some((min.x, min.y, max.x, max.y))
                }
                _ => None,
            })
            .collect()
    }

    /// The two columns of bars: everything ten pixels tall. The cursor band is
    /// a row high, so it is not in here.
    fn bars(still: &Still) -> Vec<(f32, f32, f32, f32)> {
        rects(still)
            .into_iter()
            .filter(|r| (r.3 - r.1 - 10.0).abs() < 1e-3)
            .collect()
    }

    /// How far a bar reaches at frequency one — the longest thing in the stage.
    fn bar_width(still: &Still) -> f32 {
        bars(still).iter().map(|r| r.2 - r.0).fold(0.0, f32::max)
    }

    /// The full-length rails, one per row of both columns.
    fn tracks(still: &Still) -> Vec<(f32, f32, f32, f32)> {
        let width = bar_width(still);
        bars(still)
            .into_iter()
            .filter(|r| (r.2 - r.0 - width).abs() < 1e-2)
            .collect()
    }

    /// The centre of every row, in order down the page. The first column's
    /// rails sit on the row itself; the second column's are ten pixels lower.
    fn row_centres(still: &Still) -> Vec<f32> {
        let tracks = tracks(still);
        let left = tracks.iter().map(|r| r.0).fold(f32::INFINITY, f32::min);
        let mut centres: Vec<f32> = tracks
            .iter()
            .filter(|r| (r.0 - left).abs() < 1e-2)
            .map(|r| r.1)
            .collect();
        centres.sort_by(|a, b| b.partial_cmp(a).expect("a page has a top"));
        centres
    }

    /// Every mark this screen draws is inside the page it was given. Twelve
    /// rows of bars, a card and a ledger placed by the file's own arithmetic;
    /// one wrong `let` and something lands on the footer line.
    ///
    /// The check itself belongs to the template, not to this screen
    /// (`figure_check`): every figure owes its page the same thing, and a scene
    /// that converts inherits it rather than copying the forty lines.
    #[test]
    fn every_mark_stays_on_the_page() {
        for index in 0..EXAMPLES.len() {
            let state = state(index);
            let stills: Vec<Still> = (0..state.trace.timeline_len())
                .flat_map(|tick| {
                    [Lang::Zh, Lang::En].map(|lang| still(&state, tick, lang))
                })
                .collect();
            // The cursor band runs a little past the stage on both sides; a
            // mark that reached the footer would be a hundred pixels out.
            crate::figure_check::marks_on_the_page(&stills, &state.plan, 26.0);
        }
    }

    /// The rows fill what the stage has left, evenly, inside the pitch limits
    /// the file states: twelve loci use the height, five would not be thrown
    /// to the four corners.
    #[test]
    fn the_rows_are_evenly_spaced() {
        let state = state(0);
        let still = still(&state, 3, Lang::Zh);
        let centres = row_centres(&still);
        assert_eq!(centres.len(), 12);
        let pitches: Vec<f32> = centres.windows(2).map(|w| w[0] - w[1]).collect();
        for pitch in &pitches {
            assert!((pitch - pitches[0]).abs() < 1e-3, "{pitches:?}");
            assert!((16.0..=30.0).contains(pitch), "{pitch}");
        }
        // The last row clears the page, the first sits under the ruler.
        let page = state.plan.main;
        assert!(centres[11] - 5.0 > page.min.y, "{}", centres[11]);
        assert!(centres[0] < state.plan.head - 50.0, "{}", centres[0]);
    }

    /// The picture is the page's middle, not its top.
    ///
    /// This screen draws its own three sentences, so it takes the template
    /// without a footer band and the whole page is its to use. The stack —
    /// column headers, twelve rows, three sentences — is placed with the air
    /// above it equal to the air below it. Anchoring the rows under the heading
    /// instead is what left the copy this round started from: the picture in the
    /// top half, the card's first value under the frosted panel.
    #[test]
    fn the_stack_sits_in_the_middle_of_the_page() {
        for index in 0..EXAMPLES.len() {
            let state = state(index);
            let still = still(&state, 3, Lang::Zh);
            // The column headers stand 34 px above the first row, and the
            // lowest word on the page is the closing sentence.
            let top = row_centres(&still)[0] + 34.0;
            let bottom = still
                .labels
                .iter()
                .map(|label| label.at.y)
                .fold(f32::INFINITY, f32::min);
            let above = (state.plan.head - 8.0) - top;
            let below = bottom - state.plan.main.min.y;
            assert!(
                (above - below).abs() < 0.5,
                "example {index}: {above} above, {below} below"
            );
        }
    }

    /// A bar ends where its own frequency says, on every row of both columns —
    /// and a row that keeps nothing inside is still one pixel of bar, not a
    /// hole in the column.
    #[test]
    fn a_bar_ends_where_its_frequency_says() {
        let state = state(0);
        let still = still(&state, state.trace.timeline_len() - 1, Lang::Zh);
        let width = bar_width(&still);
        let tracks = tracks(&still);
        let lefts: Vec<f32> = {
            let mut seen: Vec<f32> = tracks.iter().map(|r| r.0).collect();
            seen.sort_by(|a, b| a.partial_cmp(b).expect("a page has a left"));
            seen.dedup_by(|a, b| (*a - *b).abs() < 1e-2);
            seen
        };
        assert_eq!(lefts.len(), 2, "two columns");
        let fills = bars(&still);
        for row in 0..state.trace.count() {
            let locus = state.trace.locus(row);
            for (sample, left) in lefts.iter().enumerate() {
                let frequency = if sample == 0 { locus.p1() } else { locus.p2() };
                let want = (width * frequency as f32).max(1.0);
                assert!(
                    fills
                        .iter()
                        .any(|r| (r.0 - left).abs() < 1e-2
                            && (r.2 - r.0 - want).abs() < 1e-2),
                    "row {row} column {sample}: no bar of {want} at {left}"
                );
            }
        }
        // A bar never reaches past its own rail.
        for fill in &fills {
            let rail = tracks
                .iter()
                .find(|t| (t.0 - fill.0).abs() < 1e-2 && (t.3 - fill.3).abs() < 1e-2);
            let rail = rail.expect("every bar sits on a rail");
            assert!(fill.2 <= rail.2 + 1e-2, "{fill:?} beyond {rail:?}");
        }
    }

    /// The band is the cursor, so it moves with it and is absent before the
    /// walk starts.
    #[test]
    fn the_band_sits_on_the_row_under_the_cursor() {
        let state = state(0);
        let page = state.plan.main;
        let band = |tick: usize| {
            let still = still(&state, tick, Lang::Zh);
            let width = page.width() + 26.0;
            rects(&still)
                .into_iter()
                .find(|r| (r.2 - r.0 - width).abs() < 1e-2)
        };
        assert_eq!(band(0), None);
        let centres = row_centres(&still(&state, 3, Lang::Zh));
        let (_, bottom, _, top) = band(3).expect("a band over the third locus");
        let centre = (bottom + top) / 2.0;
        assert!(
            (centre - centres[2]).abs() < 1e-2,
            "{centre} vs {:?}",
            centres[2]
        );
        assert!((top - bottom) > 15.0, "the band is a row, not a hairline");
    }

    /// The card's values end at the rail's right edge, and its labels start at
    /// its left one: the rail is the column, and the file reads it as one.
    #[test]
    fn the_card_and_the_ledger_end_at_the_rail() {
        let state = state(0);
        let rail = state.plan.rail.expect("this screen has a rail");
        let figure = scene_figure::compile("fst", &Fst::vars(&state, 3, Lang::Zh));
        let mut values = 0;
        let mut labels = 0;
        for item in &figure.items {
            let helixsvg::Item::Text {
                pos, anchor, size, ..
            } = item
            else {
                continue;
            };
            if (*size - 20.0).abs() < 1e-3 && pos.x > rail.min.x - 1.0 {
                assert!(
                    (pos.x - rail.max.x).abs() < 1e-2,
                    "a value at {} is not on the rail's edge {}",
                    pos.x,
                    rail.max.x
                );
                values += 1;
            }
            if (*size - 15.0).abs() < 1e-3 && (*anchor == helixsvg::Anchor::West) {
                labels += 1;
            }
        }
        assert_eq!(values, 8, "six card rows and two totals");
        assert!(labels >= 3, "the card's labels and the counts");
    }

    #[test]
    fn the_card_follows_the_cursor_and_keeps_the_last_locus() {
        let state = state(0);
        let trace = &state.trace;
        assert_eq!(card_row(trace, 0), None);
        assert_eq!(card_row(trace, 3), Some(2));
        assert_eq!(card_row(trace, 12), Some(11));
        // The division and the report belong to no row, so the card keeps the
        // last one instead of going blank under the reader's eyes.
        assert_eq!(card_row(trace, 13), Some(11));
        assert_eq!(card_row(trace, 14), Some(11));
        // The panel reads the same bag: a row's value is the number the walk
        // put there under that name — the card prints it, with the places its
        // own statement asks for — and a name this tick has no row for is a
        // blank line rather than a zero. The rows are the copy file's, in its
        // order — p1, p2, freq_gap, hs, ht, between.
        let card_at = |tick| -> Vec<Option<f64>> {
            let mut vars = bag(&state, tick, Lang::Zh);
            scene_figure::panel(&mut vars, DIR, "card", Lang::Zh);
            let Some(Var::Records(rows)) = vars.get("card") else {
                panic!("卡片没有进袋子");
            };
            rows.iter()
                .map(|row| match row.get("value") {
                    Some(Var::Num(value)) => Some(*value),
                    Some(Var::Text(blank)) if blank.is_empty() => None,
                    other => panic!("面板的一行没有值：{other:?}"),
                })
                .collect()
        };
        let card = card_at(3);
        assert_eq!(card[0], Some(0.7));
        assert_eq!(card[1], Some(0.4));
        assert!((card[3].expect("hs") - 0.45).abs() < 1e-9);
        assert_eq!(card_at(0)[0], None);
    }

    /// The card's heading comes from the stage's script line, and the four
    /// stages name three keys: nothing counted, one locus, the whole run.
    ///
    /// The keys themselves are the copy file's business; what this checks is
    /// that the script points at the right one.
    #[test]
    fn the_card_heading_says_where_the_walk_is() {
        let state = state(0);
        assert_eq!(part(Stage::Ask, "card"), "card.none");
        assert_eq!(part(Stage::Walk, "card"), "card.at");
        assert_eq!(part(Stage::Sum, "card"), "card.all");
        assert_eq!(part(Stage::Report, "card"), "card.all");
        assert_eq!(
            painted(part(Stage::Ask, "card"), &state, 0, Lang::Zh),
            "还没开始数"
        );
        assert_eq!(
            painted(part(Stage::Walk, "card"), &state, 1, Lang::Zh),
            "第 1 个位点，共 12"
        );
        assert_eq!(
            painted(part(Stage::Report, "card"), &state, 14, Lang::Zh),
            "12 个位点都数完了"
        );
    }

    #[test]
    fn every_tick_has_a_line_and_a_note() {
        for (index, example) in EXAMPLES.iter().enumerate() {
            let state = state(index);
            for tick in 0..state.trace.timeline_len() {
                for lang in [Lang::Zh, Lang::En] {
                    assert!(
                        !state.narration(tick, lang).trim().is_empty(),
                        "{}: narration {tick} in {lang:?}",
                        example.id
                    );
                    let stage = state.trace.stage(tick);
                    for (label, name) in
                        [("strip", "strip"), ("note", "note"), ("card head", "card")]
                    {
                        assert!(
                            !painted(part(stage, name), &state, tick, lang)
                                .trim()
                                .is_empty(),
                            "{}: {label} {tick} in {lang:?}",
                            example.id
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_closing_line_waits_for_the_report() {
        let state = state(0);
        let last = state.trace.timeline_len() - 1;
        for tick in 0..last {
            let stage = state.trace.stage(tick);
            assert_ne!(stage, Stage::Report);
        }
        let closing = closing(&state, Lang::Zh);
        assert!(closing.contains("0.14"), "{closing}");
        assert!(closing.contains("0.43"), "{closing}");
        assert!(closing.contains("34%"), "{closing}");
    }

    #[test]
    fn the_two_datasets_end_differently() {
        let first_state = state(0);
        let second_state = state(1);
        let first = closing(&first_state, Lang::Zh);
        let second = closing(&second_state, Lang::Zh);
        assert_ne!(first, second);
        assert!(second.contains("各自固定"), "{second}");
        assert!(second.contains("平均差 1.0"), "{second}");
    }

    /// Every sentence this screen can say, on every tick, in both languages.
    ///
    /// This is a coverage test, not a spelling test: a template with a hole the
    /// scene never fills panics in `copy::say`, and a stage with no key at all
    /// panics in the same place. Both are the failure a golden dump would only
    /// show as a blank line.
    #[test]
    fn every_sentence_renders_on_every_tick() {
        for (index, example) in EXAMPLES.iter().enumerate() {
            let state = state(index);
            for tick in 0..state.trace.timeline_len() {
                for lang in [Lang::Zh, Lang::En] {
                    assert!(!state.narration(tick, lang).trim().is_empty());
                    assert_eq!(state.stats(tick, lang).len(), 4);
                    let stage = state.trace.stage(tick);
                    let lines = [
                        painted(part(stage, "strip"), &state, tick, lang),
                        painted(part(stage, "note"), &state, tick, lang),
                        painted(part(stage, "card"), &state, tick, lang),
                    ];
                    assert!(
                        lines.iter().all(|line| !line.trim().is_empty()),
                        "{}: a blank line at {tick} in {lang:?}",
                        example.id
                    );
                    assert!(
                        !example.id.is_empty(),
                        "the specimen keeps its id at {tick}"
                    );
                }
            }
            for lang in [Lang::Zh, Lang::En] {
                assert!(!closing(&state, lang).trim().is_empty());
            }
        }
    }

    /// Every key a stage's script names is a line the copy file has, in both
    /// languages.
    ///
    /// A typo in `say.<stage>` is not a compile error and not a visible one
    /// either: only that stage's sentence goes missing, and only when a reader
    /// gets there. Walking the tables here is the cheap half of the check; the
    /// other half is `copy::problems`, which compares the two files' keys.
    #[test]
    fn every_part_a_stage_names_is_a_line_the_file_has() {
        for stage in [Stage::Ask, Stage::Walk, Stage::Sum, Stage::Report] {
            for name in ["card", "strip", "note", "nar"] {
                let key = part(stage, name);
                for lang in [Lang::Zh, Lang::En] {
                    assert!(
                        copy::lookup(DIR, key, lang).is_some(),
                        "say.{}: `{name}={key}` is not in {lang:?}",
                        stage.key()
                    );
                }
            }
            let rows = part(stage, "stat");
            assert!(
                !copy::items(DIR, rows).is_empty(),
                "{}: {rows}",
                stage.key()
            );
            // The phase table names this stage too, with a word the HUD knows
            // (`copy::phase` panics on a stage it cannot place).
            copy::phase(DIR, stage.key());
        }
    }

    /// Every specimen asks its question in both languages.
    ///
    /// The question moved out of the data and into the copy file, keyed by the
    /// specimen's id, so a new specimen without a line would only fail on the
    /// tick that says it — in one of the two languages, at that.
    #[test]
    fn every_specimen_asks_its_own_question() {
        for example in EXAMPLES {
            for lang in [Lang::Zh, Lang::En] {
                let question = copy::case(DIR, "question", example.id, lang);
                assert!(!question.trim().is_empty(), "{} in {lang:?}", example.id);
            }
        }
    }

    /// ...and is named by the same file, under the same rule.
    ///
    /// The name under the title is prose too, so it left the core type with the
    /// question: `example.<id>` is the one line that says it, and the specimen
    /// itself is now data and nothing else.
    #[test]
    fn every_specimen_is_named_by_the_copy_file() {
        assert_eq!(Fst::name(&EXAMPLES[0], Lang::Zh), "两个采样点，十二个位点");
        assert_eq!(
            Fst::name(&EXAMPLES[0], Lang::En),
            "two samples, twelve loci"
        );
        assert_eq!(Fst::name(&EXAMPLES[1], Lang::Zh), "两群各自固定");
        assert_eq!(Fst::name(&EXAMPLES[1], Lang::En), "each sample fixed");
    }

    /// Each row state names the same six fields, one ink apiece.
    ///
    /// The fields are the record's, so a state that forgot one would only show
    /// up as a row that state draws half inked. Comparing the three lists is the
    /// check the drawing would make once it reached a row in that state.
    #[test]
    fn every_state_names_the_same_inks() {
        let wanted: Vec<&str> = copy::fields(DIR, "ink.focus")
            .into_iter()
            .map(|(field, _)| field)
            .collect();
        assert_eq!(wanted.len(), 6, "{wanted:?}");
        for ink in ["ink.pending", "ink.walked"] {
            let names: Vec<&str> = copy::fields(DIR, ink)
                .into_iter()
                .map(|(field, _)| field)
                .collect();
            assert_eq!(names, wanted, "{ink}");
        }
    }

    #[test]
    fn the_phases_follow_the_stages() {
        let state = state(0);
        assert_eq!(state.phase(0), Phase::Test);
        assert_eq!(state.phase(1), Phase::Tally);
        assert_eq!(state.phase(12), Phase::Tally);
        assert_eq!(state.phase(13), Phase::Ratio);
        assert_eq!(state.phase(14), Phase::Test);
    }

    #[test]
    fn the_statistics_count_loci_and_the_ratio() {
        let state = state(0);
        let rows = state.stats(0, Lang::Zh);
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0], "位点 12");
        assert_eq!(rows[1], "每群 10");
        assert_eq!(rows[2], "平均差 0.35");
        assert_eq!(rows[3], "已数 0/12");
        let end = state.stats(14, Lang::Zh);
        assert_eq!(end[3], "Gst 0.14");
    }

    #[test]
    fn every_tick_compiles_to_the_same_run_of_words() {
        // The text pool is indexed by position: label n of one tick has to be
        // the same statement as label n of the next. A run whose length leaked
        // into the drawing (a list that grows) would shift every label after
        // it, silently, onto the wrong words. Like the page check above, this
        // is the template's rule, so `figure_check` owns it.
        for index in 0..EXAMPLES.len() {
            let state = state(index);
            let stills: Vec<Still> = (0..state.trace.timeline_len())
                .flat_map(|tick| {
                    [Lang::Zh, Lang::En].map(|lang| still(&state, tick, lang))
                })
                .collect();
            assert_eq!(
                crate::figure_check::slot_count(&stills),
                69,
                "the file's own count of text statements"
            );
        }
    }

    #[test]
    fn the_file_prints_the_numbers_the_scene_computes() {
        let state = state(0);
        let figure = scene_figure::compile("fst", &Fst::vars(&state, 3, Lang::Zh));
        let words: Vec<&str> = figure
            .items
            .iter()
            .filter_map(|item| match item {
                helixsvg::Item::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        // The card's six values, in the order the file asks for them.
        assert!(words.contains(&"0.7"), "{words:?}");
        assert!(words.contains(&"0.45"), "{words:?}");
        // The row that has been counted says what it added; the ones after it
        // are blank, and a blank run is what keeps the column's edge straight.
        assert!(words.contains(&"+0.08"), "{words:?}");
        assert!(words.iter().filter(|word| word.is_empty()).count() >= 8);
        // The closing line waits for the report, like every other screen.
        let last = state.trace.timeline_len() - 1;
        let report = scene_figure::compile("fst", &Fst::vars(&state, last, Lang::Zh));
        let closing = report
            .items
            .iter()
            .rev()
            .find_map(|item| match item {
                helixsvg::Item::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .expect("the closing line is the last label");
        assert!(closing.contains("Gst"), "{closing}");
    }

    /// Every tick is a whole picture: both columns, every row, and no mark
    /// borrowed from the tick before it.
    #[test]
    fn every_still_draws_both_columns_of_bars() {
        for (index, example) in EXAMPLES.iter().enumerate() {
            let state = state(index);
            let count = state.trace.count();
            for tick in 0..state.trace.timeline_len() {
                let still = still(&state, tick, Lang::Zh);
                let rects = still
                    .items
                    .iter()
                    .filter(|item| matches!(item, helixsvg::Item::Rect { .. }))
                    .count();
                let lines = still
                    .items
                    .iter()
                    .filter(|item| matches!(item, helixsvg::Item::Line { .. }))
                    .count();
                // A track and a bar for each of the two columns of each row,
                // plus the cursor band when there is a row under the cursor.
                let band = usize::from(state.trace.step(tick).locus.is_some());
                assert_eq!(rects, count * 4 + band, "{}: tick {tick}", example.id);
                assert_eq!(lines, count, "{}: tick {tick}", example.id);
            }
        }
    }
}
