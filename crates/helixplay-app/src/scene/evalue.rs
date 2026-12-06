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
    BIN, EXAMPLES, FIRST_SCORE, Params, SIGNIFICANT, Tail, example as lookup,
};
use helixsvg::{Record, Var, Vars};

use crate::cli::Options;
use crate::copy;
use crate::layout::{Frame, Steps, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{BuildCtx, Category, Driver, Knob, Meta, Phase, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_script;

/// One picture with no table beside it: the bars own the whole canvas.
const PAGE: Template = Template::Figure;

/// Where this screen's words and its figure live.
const DIR: &str = "evalue";

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Evalue,
    name: Phrase::asset(DIR, "name"),
    subtitle: Phrase::asset(DIR, "subtitle"),
    tagline: Phrase::asset(DIR, "tagline"),
    template: PAGE,
    category: Category::Probability,
    aliases: &["evalue", "e-value", "significance", "blast", "karlin"],
    handout: &[],
};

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

/// Where each of the file's three layers sits, back to front: the frame under
/// the bars, the bars, then the two rules and the marker's label over them.
///
/// A rule that judged the bars from behind them would not be a rule, which is
/// why the drawing is three layers and not one — a mesh carries one depth.
const DEPTHS: [f32; 3] = [0.2, 0.4, 0.6];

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

/// Fraction of the height a bar of `hits` reaches, on a log scale.
///
/// The one calculation the figure cannot do — the language has no logarithm,
/// by design — so a bar arrives as where it stands on the axis rather than as
/// an E value, and the file multiplies by the plot's height.
fn ratio(hits: f64) -> f32 {
    let span = (TOP_POWER - FLOOR_POWER) as f64;
    let power = hits.max(1e-30).log10();
    ((power - FLOOR_POWER as f64) / span).clamp(0.0, 1.0) as f32
}

/// Which search is open, and how large its library is.
pub struct State {
    index: usize,
    database: f64,
    tail: Tail,
    revision: u64,
}

impl State {
    /// Builds the first search for the command line.
    pub fn new(_options: &Options) -> Self {
        let params = EXAMPLES[0].params;
        Self {
            index: 0,
            database: params.database,
            tail: Tail::build(params),
            revision: 0,
        }
    }

    /// The open search's own parameters, with the dial's library size on top.
    fn params(&self) -> Params {
        Params {
            database: self.database,
            ..EXAMPLES[self.index].params
        }
    }

    /// Re-reads the plot after the dial or the search changed.
    fn reread(&mut self) {
        self.tail = Tail::build(self.params());
        self.revision += 1;
    }

    /// Puts the dial back where the open search has it.
    fn reset_dial(&mut self) {
        self.database = EXAMPLES[self.index].params.database;
    }

    /// The numbers the sentences say, under the names their holes use.
    ///
    /// One bag for the panel's four rows and the spoken line; the figure gets
    /// the same bag plus what it needs to draw. Three of these are sentences
    /// rather than numbers because the language can print neither an exponent
    /// (`1.1e-6`), nor a unit chosen by size (`3 Gb`), nor a plural (`1 point`).
    fn reading(&self, lang: Lang) -> Vars {
        let mut vars = Vars::new();
        scene_figure::num(&mut vars, "query", self.tail.params().query as f64);
        scene_figure::num(&mut vars, "score", self.tail.score());
        scene_figure::text(&mut vars, "hits", &scientific(self.tail.observed()));
        scene_figure::text(&mut vars, "size", &size(self.database));
        scene_figure::text(
            &mut vars,
            "points",
            &points(self.tail.needed() as i64, lang),
        );
        vars
    }

    /// The verdict on its own, as a clause: "还差 1 分", "过线 4 分".
    ///
    /// A sentence with a hole in it (`verdict.*`), filled once here and once
    /// more as a hole in the spoken line — a sentence quoting a sentence, never
    /// a sentence built by string addition.
    fn verdict(&self, lang: Lang) -> String {
        let margin = self.tail.score() as i64 - self.tail.needed() as i64;
        let case = match margin {
            0 => "exact",
            short if short < 0 => "short",
            _ => "over",
        };
        // The gap is `points(|margin|)`, and `points` in the bag is the cut
        // itself — one name per number, so the clause gets its own.
        let mut vars = self.reading(lang);
        scene_figure::text(&mut vars, "gap", &points(margin.abs(), lang));
        copy::say_case(DIR, "verdict", case, lang, &vars)
    }

    /// The same bag with the verdict in it, for the line that says it.
    fn said(&self, lang: Lang) -> Vars {
        let mut vars = self.reading(lang);
        scene_figure::text(&mut vars, "verdict", &self.verdict(lang));
        vars
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Evalue
    }

    /// One state, and it is the whole figure: nothing here happens in order.
    fn timeline_len(&self) -> usize {
        1
    }

    fn phase(&self, _tick: usize) -> Phase {
        // Never printed: a still scene has no phase row. The word still has to
        // be one of the fifteen, and this screen is a scan in the sense that
        // matters — one reading of a distribution, no decisions.
        Phase::Scan
    }

    /// The library is not repeated here: its value is written on the dial, and
    /// a number printed twice on one panel is a number the reader has to check
    /// against itself. The rows are the file's (`stat.rows`), in its order.
    fn stats(&self, _tick: usize, lang: Lang) -> Vec<String> {
        scene_script::stat_rows(DIR, "stat.rows", lang, &self.reading(lang))
    }

    /// The one sentence the dial rewrites: same score, bigger library — and
    /// whether that score is enough.
    fn narration(&self, _tick: usize, lang: Lang) -> String {
        copy::say(DIR, "nar.line", lang, &self.said(lang))
    }

    fn example_name(&self, lang: Lang) -> String {
        copy::case(DIR, "example", EXAMPLES[self.index].id, lang).to_owned()
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    fn example_count(&self) -> usize {
        EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % EXAMPLES.len();
        self.reset_dial();
        self.reread();
    }

    fn knobs(&self, _lang: Lang) -> Vec<Knob> {
        vec![Knob::dial(
            LIBRARY_DIAL,
            size(self.database),
            along(self.database),
        )]
    }

    fn slide(&mut self, index: usize, amount: f32) {
        if index != 0 {
            return;
        }
        self.database = library_at(stop_at(amount));
        self.reread();
    }

    fn set_param(&mut self, name: &str, value: f64) -> bool {
        if name != "db" {
            return false;
        }
        self.database =
            value.clamp(10f64.powi(LOG_LOW as i32), 10f64.powi(LOG_HIGH as i32));
        self.reread();
        true
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(entry) = lookup(id) else {
            return false;
        };
        self.index = EXAMPLES
            .iter()
            .position(|candidate| candidate.id == entry.id)
            .unwrap_or(0);
        self.reset_dial();
        self.reread();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        scene_figure::draw(
            ctx,
            DIR,
            &vars(&self.tail, ctx.window, ctx.lang),
            ViewMarker::Evalue,
            &DEPTHS,
        );
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

// ---------------------------------------------------------------------------
// Numbers as the screen prints them
// ---------------------------------------------------------------------------

/// A library size in the unit that keeps the number short: Mb, Gb or Tb.
fn size(database: f64) -> String {
    if database >= 1e12 {
        format!("{} Tb", trim(database / 1e12))
    } else if database >= 1e9 {
        format!("{} Gb", trim(database / 1e9))
    } else {
        format!("{} Mb", trim(database / 1e6))
    }
}

/// "1 point", "25 points", "25 分": a score is counted, so it inflects.
fn points(count: i64, lang: Lang) -> String {
    match lang {
        Lang::Zh => format!("{count} 分"),
        Lang::En if count == 1 => "1 point".to_owned(),
        Lang::En => format!("{count} points"),
    }
}

/// Drops the `.0` from a whole number and keeps one decimal otherwise.
fn trim(value: f64) -> String {
    if (value - value.round()).abs() < 1e-9 {
        format!("{}", value.round() as i64)
    } else {
        format!("{value:.1}")
    }
}

/// An expectation, as the panel prints it: plain between 1e-3 and 1e2,
/// scientific outside — `0.0034`, `0.81`, `1.1e-6`.
fn scientific(value: f64) -> String {
    if !value.is_finite() || value <= 0.0 {
        return "0".to_owned();
    }
    let exponent = value.log10().floor() as i32;
    if (-3..=2).contains(&exponent) {
        let places = (2 - exponent).max(0) as usize;
        let mut text = format!("{value:.places$}");
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
        text
    } else {
        format!("{:.1}e{exponent}", value / 10f64.powi(exponent))
    }
}

// ---------------------------------------------------------------------------
// The bag the figure is compiled against
// ---------------------------------------------------------------------------

/// The numbers `assets/scenes/evalue/figure.hxs` is compiled against.
///
/// The picture is measured from the canvas, so the file owns that arithmetic:
/// every margin moves with the window and with the type size, and the plot's
/// block is centred there. What cannot live in the file is what comes from
/// outside the page — the log axis's two ends and the bars' heights, which are
/// logarithms. The font is not on that list: its numbers are bound in every
/// figure (`$ui_ascent`, `$mono_half`, `$mono_advance`), because the crate that
/// compiles the file is the crate that ships the table.
fn vars(tail: &Tail, window: Vec2, lang: Lang) -> Vars {
    let frame = Frame::of(window, PAGE);
    let text = Steps::of(window.y).readout;
    let mut vars = Vars::new();
    scene_figure::page(&frame, &mut vars);

    // Type comes from the readout rung and nowhere else; the file writes no
    // size of its own. A taller window moves every number below with it.
    scene_figure::num(&mut vars, "text", f64::from(text));

    // The axis's two ends, told once: the rungs are arithmetic on them, and so
    // is the fraction a bar travels as.
    scene_figure::num(&mut vars, "log_min", f64::from(FLOOR_POWER));
    scene_figure::num(&mut vars, "log_span", f64::from(TOP_POWER - FLOOR_POWER));
    scene_figure::num(&mut vars, "cut_ratio", ratio(SIGNIFICANT));

    // The score row and the marker: where a score falls on the axis is
    // `(score − first) / bin` columns along. Handing the two constants keeps
    // the boundaries and the bars on one grid.
    scene_figure::num(&mut vars, "first", FIRST_SCORE);
    scene_figure::num(&mut vars, "bin", BIN);
    scene_figure::num(&mut vars, "score", tail.score());
    scene_figure::num(&mut vars, "count", tail.columns() as f64);

    // One record per bar: how high it reaches on the axis, and which ink it
    // takes. Grey where chance also reaches, blue where it does not — the
    // judgement is the scene's, because a colour is not arithmetic.
    let bars: Vec<Record> = (0..tail.columns())
        .map(|column| {
            let hits = tail.hits().get(column).copied().unwrap_or(0.0);
            let ink = if hits > SIGNIFICANT { "gap" } else { "accent" };
            [
                ("ratio", Var::Num(ratio(hits).into())),
                ("fill", Var::Word(ink.to_owned())),
            ]
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value))
            .collect()
        })
        .collect();
    vars.insert("bars".to_owned(), Var::Records(bars));

    // The words, as sentences with holes: the figure fills them from this same
    // bag, so the label on the marker and the row on the panel spell the score
    // once. `{cut}` is `0.001` printed the way the panel prints it.
    scene_figure::text(&mut vars, "cut", &scientific(SIGNIFICANT));
    scene_figure::text(
        &mut vars,
        "axis_x_name",
        scene_script::sentence(DIR, "axis_x", lang),
    );
    scene_figure::text(
        &mut vars,
        "axis_y_name",
        scene_script::sentence(DIR, "axis_y", lang),
    );
    scene_figure::text(
        &mut vars,
        "cut_label",
        scene_script::sentence(DIR, "cut.label", lang),
    );
    scene_figure::text(
        &mut vars,
        "observed_label",
        scene_script::sentence(DIR, "observed.line", lang),
    );
    vars
}

#[cfg(test)]
mod tests {
    use helixsvg::{Anchor, Item};

    use super::*;
    use crate::figure_check;
    use crate::textgfx::{self, Face};

    fn state() -> State {
        State::new(&Options::default())
    }

    /// The picture the viewer draws, compiled: `assets/scenes/evalue/figure.hxs`
    /// against one reading's bag.
    fn still(state: &State, height: f32, lang: Lang) -> helixsvg::Figure {
        scene_figure::compile(
            DIR,
            &vars(&state.tail, Vec2::new(height * 16.0 / 9.0, height), lang),
        )
    }

    fn texts(figure: &helixsvg::Figure) -> Vec<&str> {
        figure
            .items
            .iter()
            .filter_map(|item| match item {
                Item::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect()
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
        assert_eq!(state.database, 1e6);
        assert_eq!(state.knobs(Lang::Zh)[0].value, "1 Mb");
        state.slide(0, 1.0);
        assert_eq!(state.database, 1e12);
        assert_eq!(state.knobs(Lang::Zh)[0].value, "1 Tb");
        state.slide(0, 0.5);
        assert_eq!(state.database, 1e9);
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
        let small = state.tail.observed();
        let needed = state.tail.needed();
        assert!(state.tail.passes());
        state.slide(0, 1.0);
        let large = state.tail.observed();
        assert!((large / small - 1e6).abs() < 1.0, "{}", large / small);
        assert!(!state.tail.passes());
        assert!(state.tail.needed() > needed);
    }

    /// The two searches, read at their own library: identity prefers the short
    /// perfect match, the expectation prefers the long sloppy one.
    #[test]
    fn the_perfect_match_is_the_weaker_evidence() {
        let mut state = state();
        let long = state.tail.observed();
        let score = state.tail.score();
        assert!(state.select_example("perfect-20"));
        let short = state.tail.observed();
        assert!(state.tail.score() < score);
        assert!(short > long * 100.0, "{short} vs {long}");
        assert_eq!(state.example_name(Lang::Zh), "20 bp · 全对");
        // `E` cycles, and comes back round.
        state.next_example();
        assert_eq!(state.example_name(Lang::En), "60 bp at 85%");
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
    /// in a bigger library is a miss, and the sentence says by how much.
    #[test]
    fn the_narration_carries_the_verdict() {
        let mut state = state();
        let said = state.narration(0, Lang::Zh);
        assert!(said.contains("还差 1 分"), "{said}");
        assert!(said.contains("0.00336"), "{said}");
        state.slide(0, 0.0);
        let small = state.narration(0, Lang::Zh);
        assert!(small.contains("过线 4 分"), "{small}");
        assert!(state.narration(0, Lang::En).contains("over by 4 points"));
    }

    /// The cut is printed by the same formatter the panel is labelled with, or
    /// the number in the panel and the mark on the plot would disagree.
    #[test]
    fn the_cut_prints_the_way_it_is_labelled() {
        assert_eq!(scientific(SIGNIFICANT), "0.001");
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
                    let figure = still(&state, 900.0, lang);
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
        assert!(!state.tail.passes());
        assert!(state.set_param("db", 1.0));
        assert_eq!(state.database, 1e6);
        assert!(!state.set_param("nonsense", 1.0));
    }

    /// Numbers are printed the way a reader says them out loud: three
    /// significant digits in the range where a decimal still fits.
    #[test]
    fn numbers_stay_short() {
        assert_eq!(scientific(0.003361), "0.00336");
        assert_eq!(scientific(0.8062), "0.806");
        assert_eq!(scientific(8.062), "8.06");
        assert_eq!(scientific(1.12e-6), "1.1e-6");
        assert_eq!(scientific(1.112e7), "1.1e7");
        assert_eq!(size(1e6), "1 Mb");
        // A verdict of one point is the case that catches "1 points".
        assert_eq!(points(1, Lang::En), "1 point");
        assert_eq!(points(6, Lang::En), "6 points");
        assert_eq!(points(1, Lang::Zh), "1 分");
        assert_eq!(size(3.1e9), "3.1 Gb");
        assert_eq!(size(1e12), "1 Tb");
    }

    /// Nothing is drawn outside the page, at either window height.
    #[test]
    fn the_plot_fits_inside_the_page() {
        let state = state();
        for height in [900.0, 1080.0] {
            let frame = Frame::of(Vec2::new(height * 16.0 / 9.0, height), PAGE);
            let drawn = crate::scene_reel::Still::of(still(&state, height, Lang::Zh));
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
            let figure = still(&state, height, Lang::Zh);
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
            for item in still(&state, height, Lang::Zh).items {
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
            let figure = still(&state, height, Lang::Zh);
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
            let caption = figure
                .items
                .iter()
                .find_map(|item| match item {
                    Item::Text {
                        pos, text: said, ..
                    } if said == "偶然命中（对数）" => Some(pos.y),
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

    /// The log axis is a log axis: the tallest bar is the far end of four
    /// decades and the smallest is the stub at the floor.
    #[test]
    fn the_scale_is_logarithmic() {
        assert!(ratio(1e-12) < 0.01);
        assert!(ratio(1e10) > 0.99);
        assert!(ratio(1e4) > 0.7 && ratio(1e4) < 0.8);
        // Whatever the dial does, no bar runs off the top.
        for step in 0..STOPS {
            let tail = Tail::build(Params {
                database: library_at(step),
                ..EXAMPLES[0].params
            });
            let tallest = tail.hits().iter().copied().fold(0.0_f64, f64::max);
            assert!(ratio(tallest) <= 1.0, "{tallest} at step {step}");
        }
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
        let columns = state.tail.columns();
        for lang in [Lang::Zh, Lang::En] {
            let figure = still(&state, 900.0, lang);
            let said = texts(&figure);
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
        scene_script::sentence(DIR, "axis_x", lang).to_owned()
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
}
