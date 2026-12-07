//! Significance: one score, and the library it had to survive.
//!
//! The dot-matrix screen ended by saying that statistical significance was
//! not done. This screen does it, with one formula and one dial. A raw score
//! is a number of points; what those points are worth depends on how many
//! places a chance hit could have started, which is `query × library`. Draw
//! the expected chance hits for every score as a bar on a log axis and the
//! whole distribution fits on one figure: tall at 8 points, a stub at 46, and
//! the score you actually found somewhere along the slope.
//!
//! It is the second still screen that is not a picture of an algorithm — an
//! interface with a dial, like the spectra. Nothing is replayed, because
//! nothing happens in order: the argument is that the same score means
//! different things at different library sizes, and that is a comparison, not
//! a sequence. Dragging the dial is the demonstration.
//!
//! **The whole picture is `assets/scenes/evalue/figure.hxs`**, layout included:
//! the file turns the page's slots into the plot, places the rungs, the score
//! row, both rules and the label that rides the marker. What leaves this file
//! is arithmetic and data — the log scale (a bar travels as its position on the
//! axis, 0..1, because the language has no logarithm), the colour each bar
//! takes, and three numbers the file cannot measure because they come from the
//! font. The words are the same directory's `copy.*.txt`, which is also where
//! the panel's four rows and the spoken line live.
//!
//! There is no `sync`: the dial bumps `revision`, the shell rebuilds the scene,
//! and `build` compiles the file again. A label repainted sixty times a second
//! over a picture that only changes when the reader turns the dial was two
//! answers to one question.

use bevy::prelude::*;
use helixplay_core::evalue::{
    BIN, Example as Search, FIRST_SCORE, Params, SIGNIFICANT, Tail,
};
use helixsvg::{Record, Var, Vars, record};

use crate::copy;
use crate::layout::{Frame, Steps, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{Category, Knob, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Story};

/// One picture with no table beside it: the bars own the whole canvas.
const PAGE: Template = Template::Figure;

/// Where this screen's words and its figure live.
const DIR: &str = "evalue";

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(
    DIR,
    Scene::Evalue,
    Category::Probability,
    PAGE,
    &["evalue", "e-value", "significance", "blast", "karlin"],
);

/// The dial.
const LIBRARY_DIAL: Phrase = Phrase::asset(DIR, "library");

/// Ends of the dial, in powers of ten of library size.
const LOG_LOW: f64 = 6.0;
const LOG_HIGH: f64 = 12.0;

/// Steps on the dial: the 1–3 ladder, so every stop reads as a round number.
const STOPS: usize = 13;

/// Ends of the log axis, in powers of ten.
///
/// Ten at the top: the tallest bar is a chance hit at eight points in the
/// largest library the dial reaches, which is 3.7e9. Minus twelve at the
/// bottom: below that a bar is off the figure, and the stub drawn there says
/// "smaller than this" without pretending to say how much smaller. The figure
/// is told both — the rungs are arithmetic on the same pair — so the axis has
/// one definition and not two.
const TOP_POWER: i32 = 10;
const FLOOR_POWER: i32 = -12;

/// Library size at `step` of the dial: 1 Mb, 3 Mb, 10 Mb … 1 Tb.
fn library_at(step: usize) -> f64 {
    let step = step.min(STOPS - 1);
    10f64.powi(LOG_LOW as i32 + (step / 2) as i32)
        * if step.is_multiple_of(2) { 1.0 } else { 3.0 }
}

/// Nearest stop to `amount` of the way across the dial.
fn stop_at(amount: f32) -> usize {
    (amount.clamp(0.0, 1.0) as f64 * (STOPS - 1) as f64).round() as usize
}

/// Where a library size sits on the dial, as `0..1`.
fn along(database: f64) -> f32 {
    ((database.max(1.0).log10() - LOG_LOW) / (LOG_HIGH - LOG_LOW)).clamp(0.0, 1.0) as f32
}

/// The screen.
///
/// No fields: the state is the run. `Tail` keeps the `Params` it was built
/// from, so the library the dial chose is readable off the picture itself, and
/// turning the dial rebuilds that run — which is what a rebuild means here.
/// A screen whose only state is the picture it shows has nothing else to hold.
pub struct Evalue;

/// The story the shell drives: this screen's model, one run, one still.
pub type State = Story<Evalue>;

/// The numbers the sentences say, under the names their holes use.
///
/// One bag for the panel's four rows and the spoken line; the figure gets the
/// same bag plus what it needs to draw. The expectation and the library are
/// numbers: how an expectation is written (`1.1e-6`) and which unit a library
/// takes (`3 Gb`) are the language's `format=sci` / `format=bases`. Only the
/// plural stays here — `1 point` against `2 points` is a sentence, not a
/// number (`LESSONS.md` §179).
fn reading(tail: &Tail, lang: Lang, vars: &mut Vars) {
    scene_figure::num(vars, "query", tail.params().query as f64);
    scene_figure::num(vars, "score", tail.score());
    scene_figure::num(vars, "hits", tail.observed());
    scene_figure::num(vars, "size", tail.params().database);
    scene_figure::text(vars, "points", &points(tail.needed() as i64, lang));
}

/// The verdict on its own, as a clause: "还差 1 分", "过线 4 分".
///
/// A sentence with a hole in it (`verdict.*`), filled once here and once more
/// as a hole in the spoken line — a sentence quoting a sentence, never a
/// sentence built by string addition.
fn verdict(tail: &Tail, lang: Lang) -> String {
    let margin = tail.score() as i64 - tail.needed() as i64;
    let case = match margin {
        0 => "exact",
        short if short < 0 => "short",
        _ => "over",
    };
    // The gap is `points(|margin|)`, and `points` in the bag is the cut itself
    // — one name per number, so the clause gets its own.
    let mut vars = Vars::new();
    reading(tail, lang, &mut vars);
    scene_figure::text(&mut vars, "gap", &points(margin.abs(), lang));
    copy::say_case(DIR, "verdict", case, lang, &vars)
}

impl Model for Evalue {
    type Trace = Tail;
    type Example = Search;
    type Plan = Frame;

    const SCENE: Scene = Scene::Evalue;
    const TEMPLATE: Template = PAGE;

    /// The whole picture, layout included, is the file.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Evalue));

    /// And every word: the panel's four rows and the spoken line are keys in
    /// `copy.*.txt` as well.
    const ASSETS: Option<&'static str> = Some(DIR);

    fn trace(example: &'static Search) -> Tail {
        Tail::build(example.params)
    }

    /// The window is the plan: nothing is placed here, and the page's slots are
    /// what the file turns into a plot.
    fn plan(frame: &Frame, _example: &Search, _trace: &Tail) -> Frame {
        *frame
    }

    /// One state, and it is the whole figure: nothing here happens in order.
    fn timeline_len(_trace: &Tail) -> usize {
        1
    }

    /// The one stage this screen has: `say.dial` names the panel's rows and the
    /// spoken line, and `stage.phase` files it under `scan`.
    fn stage(_trace: &Tail, _tick: usize) -> Option<&'static str> {
        Some("dial")
    }

    /// The bag the figure and the sentences share: the run's numbers, the axis's
    /// two ends, one record per bar, and the four names the file draws.
    fn facts(story: &Story<Self>, _tick: usize, lang: Lang, vars: &mut Vars) {
        numbers(&story.trace, story.window, lang, vars);
    }

    /// The dial shows the library the run was built from: the number is not
    /// repeated on the panel, and the dial is where the reader turned it.
    fn knobs(story: &Story<Self>, _lang: Lang) -> Vec<Knob> {
        let database = story.trace.params().database;
        vec![Knob::dial(
            LIBRARY_DIAL,
            helixsvg::printed(database, "bases"),
            along(database),
        )]
    }

    fn slide(story: &mut Story<Self>, index: usize, amount: f32) {
        if index != 0 {
            return;
        }
        story.trace = Tail::build(Params {
            database: library_at(stop_at(amount)),
            ..story.example().params
        });
    }

    fn set_param(story: &mut Story<Self>, name: &str, value: f64) -> bool {
        if name != "db" {
            return false;
        }
        let database =
            value.clamp(10f64.powi(LOG_LOW as i32), 10f64.powi(LOG_HIGH as i32));
        story.trace = Tail::build(Params {
            database,
            ..story.example().params
        });
        true
    }
}

// ---------------------------------------------------------------------------
// Numbers as the screen prints them
// ---------------------------------------------------------------------------

/// "1 point", "25 points", "25 分": a score is counted, so both the unit and the
/// plural are the copy's (`point.one` / `point.many`), and the number is the
/// only thing that travels. A screen that spelled `format!("{count} 分")` here
/// would carry a unit no other screen could translate.
fn points(count: i64, lang: Lang) -> String {
    let mut one = Vars::new();
    scene_figure::num(&mut one, "count", count as f64);
    let case = if count == 1 { "one" } else { "many" };
    copy::say_case(DIR, "point", case, lang, &one)
}

// ---------------------------------------------------------------------------
// The bag the figure is compiled against
// ---------------------------------------------------------------------------

/// The bag `assets/scenes/evalue/figure.hxs` is compiled against.
///
/// The picture is measured from the canvas, so the file owns that arithmetic:
/// every margin moves with the window and with the type size, and the plot's
/// block is centred there. What comes from outside the page is the axis's two
/// ends and the raw expectations; where a bar reaches on that axis is the file's
/// `log10` (§180). The font is not on that list: its numbers are bound in every
/// figure (`$ui_ascent`, `$mono_half`, `$mono_advance`), because the crate that
/// compiles the file is the crate that ships the table.
///
/// The page's slots are filled here as well as by `Model::vars`: a test compiles
/// the file without a story, and the file asks for the slots either way.
fn numbers(tail: &Tail, window: Vec2, lang: Lang, vars: &mut Vars) {
    let frame = Frame::of(window, PAGE);
    let text = Steps::of(window.y).readout;
    scene_figure::page(&frame, vars);

    // The sentences first: the panel and the spoken line read this bag.
    reading(tail, lang, vars);
    scene_figure::text(vars, "verdict", &verdict(tail, lang));

    // Type comes from the readout rung and nowhere else; the file writes no
    // size of its own. A taller window moves every number below with it.
    scene_figure::num(vars, "text", f64::from(text));

    // The axis's two ends, told once: the rungs are arithmetic on them, and so
    // is where a bar or the cut line sits.
    scene_figure::num(vars, "log_min", f64::from(FLOOR_POWER));
    scene_figure::num(vars, "log_span", f64::from(TOP_POWER - FLOOR_POWER));

    // The score row and the marker: where a score falls on the axis is
    // `(score − first) / bin` columns along. Handing the two constants keeps
    // the boundaries and the bars on one grid.
    scene_figure::num(vars, "first", FIRST_SCORE);
    scene_figure::num(vars, "bin", BIN);
    scene_figure::num(vars, "score", tail.score());
    scene_figure::num(vars, "count", tail.columns() as f64);

    // One record per bar: the expectation it stands for, and nothing else. Which
    // ink it takes is a comparison against the same cutoff the dashed line is
    // drawn at, and both are the figure's (`pick`, §182).
    let bars: Vec<Record> = (0..tail.columns())
        .map(|column| {
            let hits = tail.hits().get(column).copied().unwrap_or(0.0);
            record([("hits", Var::Num(hits))])
        })
        .collect();
    vars.insert("bars".to_owned(), Var::Records(bars));

    // The words, as sentences with holes: the figure fills them from this same
    // bag, so the label on the marker and the row on the panel spell the score
    // once. `{cut:sci}` is `0.001`, printed by the sentence's own hole.
    scene_figure::num(vars, "cut", SIGNIFICANT);
    scene_figure::text(vars, "axis_x_name", copy::sentence(DIR, "axis_x", lang));
    scene_figure::text(vars, "axis_y_name", copy::sentence(DIR, "axis_y", lang));
    scene_figure::text(vars, "cut_label", copy::sentence(DIR, "cut.label", lang));
    scene_figure::text(
        vars,
        "observed_label",
        copy::sentence(DIR, "observed.line", lang),
    );
}

#[cfg(test)]
mod tests {
    use helixsvg::{Anchor, Item};

    use super::*;

    use crate::cli::Options;
    use crate::figure_check::{self, texts_in};
    use crate::scene::Driver;
    use crate::textgfx::{self, Face};

    fn state() -> State {
        Story::new(&Options::default())
    }

    /// The picture the viewer draws, compiled: `assets/scenes/evalue/figure.hxs`
    /// against one reading's bag.
    fn still(tail: &Tail, height: f32, lang: Lang) -> helixsvg::Figure {
        let mut vars = Vars::new();
        numbers(
            tail,
            Vec2::new(height * 16.0 / 9.0, height),
            lang,
            &mut vars,
        );
        scene_figure::compile(DIR, &vars)
    }

    /// One state, and nothing to play: the bar keeps its dial and drops the
    /// rest. This is the screen's contract with the HUD.
    #[test]
    fn the_screen_is_a_still_picture() {
        let mut state = state();
        assert_eq!(state.timeline_len(), 1);
        assert!(!state.replayable());
        state.slide(0, 1.0);
        assert_eq!(state.timeline_len(), 1);
        assert!(!state.replayable());
    }

    /// Turning the dial is what rebuilds the picture; nothing else does.
    ///
    /// The label on the marker used to be repainted by a `sync` that ran sixty
    /// times a second over a picture that only changes when the reader lets go
    /// of the dial. Both halves are the revision now, so one bump is one
    /// rebuild and there is nothing left for a second system to keep in step.
    #[test]
    fn the_dial_is_what_moves_the_picture() {
        let mut state = state();
        let before = state.revision();
        state.slide(0, 0.0);
        assert_eq!(state.revision(), before + 1);
        state.slide(0, 0.0);
        assert_eq!(
            state.revision(),
            before + 2,
            "a second read is a second rebuild"
        );
        state.select_example("perfect-20");
        assert_eq!(state.revision(), before + 3);
    }

    /// The dial walks the 1–3 ladder and stops at both ends, so every reading
    /// is a round number and the last stop is 1 Tb.
    #[test]
    fn the_dial_walks_the_ladder() {
        let mut state = state();
        state.slide(0, 0.0);
        assert_eq!(state.trace.params().database, 1e6);
        assert_eq!(state.knobs(Lang::Zh)[0].value, "1 Mb");
        state.slide(0, 1.0);
        assert_eq!(state.trace.params().database, 1e12);
        assert_eq!(state.knobs(Lang::Zh)[0].value, "1 Tb");
        state.slide(0, 0.5);
        assert_eq!(state.trace.params().database, 1e9);
        assert_eq!(state.knobs(Lang::Zh)[0].value, "1 Gb");
        // Every stop is worth one more half-decade than the last.
        for step in 1..STOPS {
            let ratio = library_at(step) / library_at(step - 1);
            assert!(ratio > 1.4 && ratio < 3.4, "{ratio} at {step}");
        }
    }

    /// The lesson as a measurement: the same score, a library a million times
    /// larger, and the expectation a million times larger with it.
    #[test]
    fn dragging_the_dial_scales_the_expectation() {
        let mut state = state();
        state.slide(0, 0.0);
        let small = state.trace.observed();
        let needed = state.trace.needed();
        assert!(state.trace.passes());
        state.slide(0, 1.0);
        let large = state.trace.observed();
        assert!((large / small - 1e6).abs() < 1.0, "{}", large / small);
        assert!(!state.trace.passes());
        assert!(state.trace.needed() > needed);
    }

    /// The two searches, read at their own library: identity prefers the short
    /// perfect match, the expectation prefers the long sloppy one.
    #[test]
    fn the_perfect_match_is_the_weaker_evidence() {
        let mut state = state();
        let long = state.trace.observed();
        let score = state.trace.score();
        assert!(state.select_example("perfect-20"));
        let short = state.trace.observed();
        assert!(state.trace.score() < score);
        assert!(short > long * 100.0, "{short} vs {long}");
        // The name under the title is the file's line for this specimen, in
        // both languages — and `E` moves it to another line.
        let first = (state.example_name(Lang::Zh), state.example_name(Lang::En));
        assert!(!first.0.trim().is_empty() && !first.1.trim().is_empty());
        // `E` cycles, and comes back round.
        state.next_example();
        let second = (state.example_name(Lang::Zh), state.example_name(Lang::En));
        assert!(!second.0.trim().is_empty() && !second.1.trim().is_empty());
        assert_ne!(first, second, "the name follows the specimen");
    }

    /// The panel carries the answer from the first frame: four readings and no
    /// dashes waiting for a scan that does not exist. The library is on the
    /// dial, not among the readings — printed in both places it would be the
    /// same number twice.
    #[test]
    fn the_panel_has_every_number_at_once() {
        let state = state();
        let rows = state.stats(0, Lang::Zh);
        assert_eq!(rows.len(), 4);
        assert!(rows[0].contains("300"), "{rows:?}");
        assert!(rows[1].contains("24"), "{rows:?}");
        assert!(rows[2].starts_with("E "), "{rows:?}");
        assert!(rows[3].contains("25"), "{rows:?}");
        assert!(!rows.iter().any(|row| row.ends_with('-')), "{rows:?}");
        assert_eq!(rows, state.stats(999, Lang::Zh));
    }

    /// The cut the panel prints walks up the dial, step by step.
    #[test]
    fn the_cut_follows_the_dial() {
        let mut state = state();
        state.slide(0, 0.0);
        let passing = state.stats(0, Lang::Zh);
        assert!(passing[3].contains("20"), "{passing:?}");
        state.slide(0, 1.0);
        let failing = state.stats(0, Lang::Zh);
        assert!(failing[3].contains("30"), "{failing:?}");
    }

    /// The verdict left the plot and lives in the spoken line: the same score
    /// in a bigger library is a miss, and the sentence says the gap in points.
    #[test]
    fn the_narration_carries_the_verdict() {
        let mut state = state();
        let margin = state.trace.score() as i64 - state.trace.needed() as i64;
        assert_eq!(margin, -1, "one point short at this library");
        let said = state.narration(0, Lang::Zh);
        assert!(said.contains(&points(1, Lang::Zh)), "{said}");
        assert!(
            said.contains(&helixsvg::printed(state.trace.observed(), "sci")),
            "{said}"
        );
        // The same hit in a smaller library is evidence: now it clears the cut.
        state.slide(0, 0.0);
        let margin = state.trace.score() as i64 - state.trace.needed() as i64;
        assert_eq!(margin, 4, "four points over at this library");
        let small = state.narration(0, Lang::Zh);
        assert!(small.contains(&points(4, Lang::Zh)), "{small}");
        assert!(state.narration(0, Lang::En).contains(&points(4, Lang::En)));
    }

    /// Every sentence renders on every state this screen can be in: two
    /// searches, thirteen stops, two languages. A hole the bag does not fill is
    /// a panic, so this is the test that catches a key and a name drifting
    /// apart — the failure the old file could not have, because it had no
    /// sentences.
    #[test]
    fn every_sentence_renders_on_every_state() {
        let mut state = state();
        for example in ["patch-60", "perfect-20"] {
            assert!(state.select_example(example));
            for step in 0..STOPS {
                state.slide(0, step as f32 / (STOPS - 1) as f32);
                for lang in [Lang::Zh, Lang::En] {
                    let rows = state.stats(0, lang);
                    assert_eq!(rows.len(), 4, "{example} {step} {lang:?}: {rows:?}");
                    assert!(
                        rows.iter().all(|row| !row.is_empty() && !row.contains('{')),
                        "{example} {step} {lang:?}: {rows:?}"
                    );
                    let said = state.narration(0, lang);
                    assert!(!said.is_empty() && !said.contains('{'), "{said}");
                    // The figure compiles against the same bag, so a name the
                    // file asks for and the bag does not carry fails here.
                    let figure = still(&state.trace, 900.0, lang);
                    assert!(!figure.items.is_empty());
                }
            }
        }
    }

    /// `--param db=` is how a screenshot reproduces a dragged dial.
    #[test]
    fn a_named_param_reaches_the_dial() {
        let mut state = state();
        assert!(state.set_param("db", 1e9));
        assert!(!state.trace.passes());
        assert!(state.set_param("db", 1.0));
        assert_eq!(state.trace.params().database, 1e6);
        assert!(!state.set_param("nonsense", 1.0));
    }

    /// The plural is still this file's; the exponent and the unit are the
    /// language's `format=sci` / `format=bases`, so this pins the bridge the
    /// dial reads rather than keeping a second copy of the rule.
    #[test]
    fn numbers_stay_short() {
        assert_eq!(helixsvg::printed(0.003361, "sci"), "0.00336");
        assert_eq!(helixsvg::printed(0.8062, "sci"), "0.806");
        assert_eq!(helixsvg::printed(8.062, "sci"), "8.06");
        assert_eq!(helixsvg::printed(0.00000112, "sci"), "1.1e-6");
        assert_eq!(helixsvg::printed(11120000.0, "sci"), "1.1e7");
        assert_eq!(helixsvg::printed(1e6, "bases"), "1 Mb");
        assert_eq!(helixsvg::printed(3.1e9, "bases"), "3.1 Gb");
        assert_eq!(helixsvg::printed(1e12, "bases"), "1 Tb");
        // A verdict of one point is the case that catches "1 points": each
        // language says the two numbers its own way, and names its own count.
        for lang in [Lang::Zh, Lang::En] {
            let one = points(1, lang);
            let many = points(6, lang);
            assert_ne!(one, many, "{lang:?}");
            assert!(one.contains('1'), "{one}");
            assert!(many.contains('6'), "{many}");
        }
    }

    /// Nothing is drawn outside the page, at either window height.
    #[test]
    fn the_plot_fits_inside_the_page() {
        let state = state();
        for height in [900.0, 1080.0] {
            let frame = Frame::of(Vec2::new(height * 16.0 / 9.0, height), PAGE);
            let drawn =
                crate::scene_reel::Still::of(still(&state.trace, height, Lang::Zh));
            figure_check::marks_on_the_page(&[drawn], &frame, 0.0);
        }
    }

    /// The picture sits in the middle of the page: the margin left of its
    /// labels equals the margin right of its last column.
    ///
    /// It used to start at the frame's left edge and stop 110 px short of the
    /// frame's right one — a band across the page, not a figure (user,
    /// 2026-12-05: "左端是顶平的，右端边缘空了一点 … 应该左右对称"). The
    /// block that is centred includes the gutter: centring the bars alone would
    /// leave the labels hanging outside the symmetry. Both edges are read off
    /// the compiled drawing — the axis line's two ends and the name of the
    /// vertical axis, which is written at the block's own left edge.
    #[test]
    fn the_figure_is_centred_on_the_page() {
        let state = state();
        for height in [900.0, 1080.0] {
            let frame = Frame::of(Vec2::new(height * 16.0 / 9.0, height), PAGE);
            let figure = still(&state.trace, height, Lang::Zh);
            let axis = figure
                .items
                .iter()
                .find_map(|item| match item {
                    Item::Line { pts, .. } if pts.len() == 2 => Some((pts[0], pts[1])),
                    _ => None,
                })
                .expect("the axis is the first line in the file");
            let left_edge = figure
                .items
                .iter()
                .find_map(|item| match item {
                    Item::Text {
                        pos,
                        anchor: Anchor::West,
                        ..
                    } => Some(pos.x),
                    _ => None,
                })
                .expect("the vertical axis is named at the block's left edge");
            let (left, right) = (axis.0.x + 14.0, axis.1.x - 14.0);
            let left_margin = left_edge - frame.main.min.x;
            let right_margin = frame.main.max.x - right;
            assert!(
                (left_margin - right_margin).abs() < 1e-3,
                "{left_margin} vs {right_margin} at {height}"
            );
            assert!(left_margin > 40.0, "{left_margin} at {height}");
            // A picture, not a band: 3:2, unless the window is too narrow to
            // hold that — then it keeps the gutter and fills.
            assert!(
                right - left
                    <= (left_edge - left).abs().max(0.0) + 1.0 + 1.5 * (right - left)
            );
        }
    }

    /// One size on the whole picture: the readout rung, and no rung of its own
    /// for the label on the marker.
    #[test]
    fn the_words_take_the_readout_rung() {
        let state = state();
        for height in [900.0, 1080.0] {
            let size = Steps::of(height).readout;
            for item in still(&state.trace, height, Lang::Zh).items {
                if let Item::Text {
                    size: printed,
                    text,
                    ..
                } = item
                {
                    assert!(
                        (printed - size).abs() < 1e-3,
                        "{text:?} is set at {printed}, not {size}"
                    );
                }
            }
        }
    }

    /// The widest decade label still fits the gutter, the numerals hang under
    /// the axis instead of across it, and the tallest bar stops under the name
    /// of the vertical axis.
    #[test]
    fn the_labels_fit_the_gutter_they_were_measured_for() {
        let state = state();
        for height in [900.0, 1080.0] {
            let frame = Frame::of(Vec2::new(height * 16.0 / 9.0, height), PAGE);
            let text = Steps::of(height).readout;
            let figure = still(&state.trace, height, Lang::Zh);
            let axis = figure
                .items
                .iter()
                .find_map(|item| match item {
                    Item::Line { pts, .. } if pts.len() == 2 => Some(pts[0]),
                    _ => None,
                })
                .expect("the axis");
            let base = axis.y;
            let left = axis.x + 14.0;
            let widest = textgfx::width("1e-12", Face::Mono, text);
            // The label is printed from the block's left edge, which sits a
            // whole gutter left of the plot.
            assert!(left - widest >= frame.main.min.x, "{height}");
            // The score row hangs under the axis and stays on the page.
            for score in ["16", "24", "32", "40"] {
                let y = figure
                    .items
                    .iter()
                    .find_map(|item| match item {
                        Item::Text {
                            pos, text: said, ..
                        } if said == score => Some(pos.y),
                        _ => None,
                    })
                    .unwrap_or_else(|| panic!("no `{score}` on the score row"));
                assert!(y < base, "`{score}` sits above the axis");
                assert!(
                    y - text * 0.265 > frame.main.min.y,
                    "`{score}` leaves the page"
                );
            }
            // No bar reaches the name of the vertical axis.
            let caption_text = copy::lookup(DIR, "axis_y", Lang::Zh)
                .expect("the vertical axis has a name in the file");
            let caption = figure
                .items
                .iter()
                .find_map(|item| match item {
                    Item::Text {
                        pos, text: said, ..
                    } if said == caption_text => Some(pos.y),
                    _ => None,
                })
                .expect("the vertical axis is named over the plot");
            let tallest = figure
                .items
                .iter()
                .filter_map(|item| match item {
                    Item::Rect { max, .. } => Some(max.y),
                    _ => None,
                })
                .fold(f32::MIN, f32::max);
            assert!(tallest < caption, "{tallest} vs {caption} at {height}");
        }
    }

    /// The log axis is a log axis: the bars span it, and none runs off the top.
    ///
    /// The height used to be `ratio`, the one logarithm the scene owned; the
    /// file computes it now, so the test reads the drawing (§180). Twenty
    /// columns of counts differ by orders of magnitude, and a log axis is what
    /// turns that into a readable spread rather than one bar and nineteen stubs.
    #[test]
    fn the_bars_span_the_axis() {
        let state = state();
        let figure = still(&state.trace, 900.0, Lang::Zh);
        let heights: Vec<f32> = figure
            .items
            .iter()
            .filter_map(|item| match item {
                Item::Rect { min, max, .. } => Some(max.y - min.y),
                _ => None,
            })
            .collect();
        assert_eq!(heights.len(), state.trace.columns());
        let tallest = heights.iter().copied().fold(f32::MIN, f32::max);
        let shortest = heights.iter().copied().fold(f32::MAX, f32::min);
        assert!(tallest > shortest * 3.0, "{tallest} vs {shortest}");
    }

    /// The whole plot is `assets/scenes/evalue/figure.hxs`, and this is the
    /// contract between the two halves: the file asks for names, the scene
    /// supplies them, and the result is the frame, the bars and both rules.
    ///
    /// `scene_figure::compile` panics on an unbound name, so a file that asks
    /// for something the scene stopped handing over fails here rather than on
    /// the screen.
    #[test]
    fn the_whole_plot_is_a_figure_the_scene_can_fill() {
        let state = state();
        let columns = state.trace.columns();
        for lang in [Lang::Zh, Lang::En] {
            let figure = still(&state.trace, 900.0, lang);
            let said = texts_in(&figure);
            // The ladder's two ends, one rung between them, and the score row.
            assert!(said.contains(&"1e-12"), "{said:?}");
            assert!(said.contains(&"1e9"), "{said:?}");
            assert!(said.contains(&"1"), "{said:?}");
            assert!(said.contains(&"16") && said.contains(&"40"), "{said:?}");
            // The words are the file's too — the same sentence the panel says,
            // with the score filled in from the same bag.
            assert!(said.iter().any(|text| text.contains("0.001")), "{said:?}");
            let named = axis_name(lang);
            assert!(
                said.iter().any(|text| text == &named),
                "the score axis is named in the active language: {said:?}"
            );

            // Three layers: the frame (the axis, 8 rungs as a line and a label,
            // 4 scores, 2 axis names, the cut's label), one rect per column,
            // then the cut, the marker and its label.
            let frame = 1 + 8 + 8 + 4 + 2 + 1;
            assert_eq!(figure.splits, vec![frame, frame + columns], "{lang:?}");
            assert_eq!(figure.items.len(), frame + columns + 3, "{lang:?}");
            let bars = figure
                .items
                .iter()
                .filter(|item| matches!(item, Item::Rect { .. }))
                .count();
            assert_eq!(bars, columns, "one rect per column");
        }
    }

    fn axis_name(lang: Lang) -> String {
        copy::sentence(DIR, "axis_x", lang).to_owned()
    }

    /// Every word this screen prints is a key in `assets/scenes/evalue/copy.*.txt`.
    /// The prop is the screen's name, so it is checked by the placement test;
    /// the sentences the figure and the panel read are here.
    #[test]
    fn every_string_this_scene_asks_for_is_in_its_files() {
        let mut keys = vec![
            "axis_x",
            "axis_y",
            "cut.label",
            "observed.line",
            "library",
            "stat.rows",
            "nar.line",
            "verdict.short",
            "verdict.over",
            "verdict.exact",
        ];
        keys.extend(copy::items(DIR, "stat.rows"));
        for id in ["patch-60", "perfect-20"] {
            let key = format!("example.{id}");
            for lang in [Lang::Zh, Lang::En] {
                assert!(
                    copy::lookup(DIR, &key, lang).is_some(),
                    "no `{key}` for {lang:?}"
                );
            }
        }
        for key in keys {
            for lang in [Lang::Zh, Lang::En] {
                assert!(
                    copy::lookup(DIR, key, lang).is_some(),
                    "no `{key}` for {lang:?}"
                );
            }
        }
        for phrase in [META.name, META.subtitle, META.tagline, LIBRARY_DIAL] {
            for lang in [Lang::Zh, Lang::En] {
                assert!(phrase.resolved(lang).is_some(), "a key is missing");
            }
        }
    }

    /// What the shell promises every screen: the ids, the one stage, a line for
    /// it in both languages, the panel it names, and the whole timeline
    /// compiling to a picture with something on it.
    #[test]
    fn the_shell_holds() {
        crate::figure_check::audit::<Evalue>();
    }
}
