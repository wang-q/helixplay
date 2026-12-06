//! The k-mer spectrum: one histogram, and the coverage read off its bells.
//!
//! Two screens share this file, because they are the same picture read at two
//! levels. The bacterial one is a haploid genome: one copy, so the plot holds
//! an error pile and a single bell, and the only thing to learn is that the
//! bell — not the average — is the coverage. The eukaryotic one adds the two
//! stretches a second copy brings: a half-depth shoulder where k-mers straddle
//! a heterozygous site, and a double-depth bell over repeats.
//!
//! This is the one screen with no replay. A table fills and a tree merges, but
//! a histogram is a thing you read, not a thing you watch: the whole figure is
//! on the glass from the first frame, and the three dials are the only moving
//! part. `timeline_len` therefore reports a single state, the transport bar
//! drops its counter, its progress and its speed, and the reader is left with
//! the dials and the plot — which is the experiment the screen is about.
//!
//! Nothing is counted at run time. What the screen reads is the shape a real
//! sequencing run leaves behind: the bin heights are the probability mass of a
//! negative-binomial mixture, scaled by how many k-mer positions each component
//! owns. The error pile is the one component that is *derived* from a physical
//! number: a per-base error rate ε puts `ε·λ·k` distinct bad k-mers on every
//! k-mer position of the genome, which is why the left column grows with depth.

use bevy::prelude::*;
use helixplay_core::spectrum::{EXAMPLES, Guess, HAPLOID, Spectrum};
use helixsvg::{Var, Vars};

use crate::cli::Options;
use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{BuildCtx, Category, Driver, Knob, Meta, Phase, Scene, ViewMarker};
use crate::scene_figure;

/// A histogram that fills the canvas, with its closing sentence on the frame.
const PAGE: Template = Template::Figure;

/// This screen's copy and its figure, both under `assets/scenes/spectrum/`.
///
/// One directory serves two screens: `spectrum` (two copies) and `microbe` (one)
/// are the same picture read at two levels, so they share the words and the
/// drawing and differ in the reading (`Reading`) the scene is pointed at.
const DIR: &str = "spectrum";

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Spectrum,
    name: Phrase::asset(DIR, "name"),
    subtitle: Phrase::asset(DIR, "subtitle"),
    tagline: Phrase::asset(DIR, "tagline"),
    template: PAGE,
    category: Category::Survey,
    aliases: &[
        "spectrum",
        "hist",
        "histogram",
        "genomescope",
        "coverage",
        "depth",
    ],
    handout: &[],
};

/// Bar knob: the sequencing depth.
const DEPTH_LABEL: Phrase = Phrase::asset(DIR, "depth");

/// Bar knob: the per-base error rate.
const ERROR_LABEL: Phrase = Phrase::asset(DIR, "error");

/// Bar knob: the fraction of the genome in repeats.
const REPEAT_LABEL: Phrase = Phrase::asset(DIR, "repeat");

/// The two depths of the drawing: the frame under the bars, the bars over it.
///
/// A mesh carries one depth, which is why the file names two layers: a grid line
/// that sat over a bar would be a line drawn on the reading instead of under it.
const CHASSIS_Z: f32 = 0.2;
const BAR_Z: f32 = 0.4;

/// The three dials the reader can drag, as `(low, high)` pairs.
///
/// Depth stops at 45 because the double-depth bell sits at twice the peak: past
/// that it is off the right edge of a 120-column plot. Errors go to 2% (a bad
/// run) and repeats to half the genome; below 10-fold the bell is too narrow to
/// read at all.
const DEPTH_RANGE: (f64, f64) = (10.0, 45.0);
const ERROR_RANGE: (f64, f64) = (0.0, 0.02);
const REPEAT_RANGE: (f64, f64) = (0.0, 0.5);

/// Steps the two fractional dials snap to, and the depth's whole folds.
const ERROR_STEP: f64 = 0.0005;
const REPEAT_STEP: f64 = 0.05;
const DEPTH_STEP: f64 = 1.0;

/// Which copy count the plot is being read for.
///
/// A haploid genome (a bacterium) has one copy, so there is no half-depth
/// shoulder and the mark closest to the error pile is the trough, not the
/// heterozygote. A diploid one has a second copy, and the shoulder appears.
/// The two readings differ in three sentences and one mark position, not in
/// the drawing: the same bars serve both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading {
    /// One copy: the bacterial screen.
    Haploid,
    /// Two copies: the screen with the heterozygous shoulder.
    Diploid,
}

/// Which run is open, and where its three dials stand.
pub struct State {
    reading: Reading,
    index: usize,
    depth: f64,
    error_rate: f64,
    repeats: f64,
    trace: Spectrum,
    revision: u64,
}

impl State {
    /// Builds the first run for the command line.
    ///
    /// Which reading is open is not decided here: the state is pointed at its
    /// screen right after construction ([`State::follow`]), because the drawer
    /// can open either spectrum from a run started on the other one.
    pub fn new(_options: &Options) -> Self {
        let params = EXAMPLES[0].params;
        Self {
            reading: Reading::Diploid,
            index: 0,
            depth: params.coverage,
            error_rate: params.error_rate,
            repeats: params.repeats,
            trace: Spectrum::build(params),
            revision: 0,
        }
    }

    /// Re-points the state at `scene`'s reading, and resets the three dials to
    /// that reading's own defaults.
    ///
    /// The haploid reading keeps its genome fixed and only lets the dials move,
    /// so it must not inherit the eukaryotic example the other reading was on.
    pub fn follow(&mut self, scene: Scene) {
        let reading = match scene {
            Scene::Microbe => Reading::Haploid,
            _ => Reading::Diploid,
        };
        self.reading = reading;
        self.index = 0;
        let params = match reading {
            Reading::Haploid => HAPLOID,
            Reading::Diploid => EXAMPLES[0].params,
        };
        self.depth = params.coverage;
        self.error_rate = params.error_rate;
        self.repeats = params.repeats;
        self.trace = Spectrum::build(self.params());
        self.revision += 1;
    }

    /// Current run's name.
    fn example(&self) -> &'static helixplay_core::spectrum::SpectrumExample {
        &EXAMPLES[self.index]
    }

    /// The run the three dials describe.
    ///
    /// The haploid reading always starts from [`HAPLOID`]: its genome is fixed
    /// (*E. coli*, 4.6 Mb) and only the three dials move. Letting `E` cycle the
    /// eukaryotic examples here would hand the reader the shoulder before the
    /// screen has taught what the bell is.
    fn params(&self) -> helixplay_core::spectrum::Params {
        let mut params = match self.reading {
            Reading::Haploid => HAPLOID,
            Reading::Diploid => self.example().params,
        };
        params.coverage = self.depth;
        params.error_rate = self.error_rate;
        params.repeats = self.repeats;
        params
    }

    /// Re-reads the plot after a dial or the run changed.
    fn reread(&mut self) {
        self.trace = Spectrum::build(self.params());
        self.revision += 1;
    }

    /// Puts all three dials back where the run's own example has them.
    fn reset_dials(&mut self) {
        let params = match self.reading {
            Reading::Haploid => HAPLOID,
            Reading::Diploid => self.example().params,
        };
        self.depth = params.coverage;
        self.error_rate = params.error_rate;
        self.repeats = params.repeats;
    }

    /// The depth the dial spans.
    ///
    /// The haploid reading starts at twenty-five. Shallower than that the
    /// error pile and the left flank of the genome's bell join into one smooth
    /// U — at twenty the trough is a 3,000-count dip beside 4,000-count flanks,
    /// which on a log axis is nothing. At twenty-five the dip is three orders
    /// of magnitude under the pile at count one, and the cut reads. The diploid
    /// screen can go to ten because its shoulder gives the left half something
    /// else to look at.
    fn depth_range(&self) -> (f64, f64) {
        match self.reading {
            Reading::Haploid => (25.0, 45.0),
            Reading::Diploid => DEPTH_RANGE,
        }
    }
}

/// Where `value` sits in `range`, as `0..1` for the bar's hairline.
fn along(value: f64, (low, high): (f64, f64)) -> f32 {
    (((value - low) / (high - low)).clamp(0.0, 1.0)) as f32
}

/// The value at `amount` of the way across `range`, snapped to `step`.
fn snapped(amount: f32, (low, high): (f64, f64), step: f64) -> f64 {
    let raw = low + amount.clamp(0.0, 1.0) as f64 * (high - low);
    let steps = (raw / step).round();
    // Four decimals: both dials are read to a tenth of a percent, and a float
    // sum like 0.05 × 7 should not reach the panel as 0.35000000000000003.
    ((steps * step).clamp(low, high) * 1e4).round() / 1e4
}

impl Driver for State {
    fn scene(&self) -> Scene {
        match self.reading {
            Reading::Haploid => Scene::Microbe,
            Reading::Diploid => Scene::Spectrum,
        }
    }

    /// The two spectra share this state; the open screen picks the reading.
    fn enter(&mut self, scene: Scene) {
        self.follow(scene);
    }

    /// One state, and it is the whole picture.
    ///
    /// The other screens are processes: a table fills, a tree merges, and the
    /// replay is what shows the order. A histogram has no order to show — the
    /// bars are simultaneous, and a cursor walking them would be a reveal the
    /// plot does not have. Reporting a single state is how this file tells the
    /// transport bar to drop its counter, its progress and its speed.
    fn timeline_len(&self) -> usize {
        1
    }

    fn phase(&self, _tick: usize) -> Phase {
        // Never printed: a still scene has no phase row. The word still has to
        // be one of the fifteen, and this screen is a scan in the sense that
        // matters — left to right, one pass, no decisions.
        Phase::Scan
    }

    /// The panel's five rows, read from the file's own list.
    ///
    /// The answer is on the glass from the first frame: nothing here is being
    /// held back for a later tick, because there is no later tick.
    fn stats(&self, _tick: usize, lang: Lang) -> Vec<String> {
        let vars = bag(self, lang);
        copy::items(DIR, "stat.rows")
            .into_iter()
            .map(|row| copy::say(DIR, row, lang, &vars))
            .collect()
    }

    /// The plot in one line: which stretch is which, left to right.
    ///
    /// With no cursor to walk the columns, this line is where the stretches get
    /// their names — the old scan said "杂合" as it passed, and a static figure
    /// has to say it once for the whole screen. Which line it is depends on the
    /// shape the dials left the curve in ([`plot_case`]), so dragging repeats to
    /// zero drops the last name instead of pointing at an empty stretch.
    fn narration(&self, _tick: usize, lang: Lang) -> String {
        let vars = bag(self, lang);
        let case = plot_case(self.reading, self.trace.has_double_depth());
        copy::say_case(DIR, "legend", case, lang, &vars)
    }

    /// The specimen's name, from the copy file's `example.<id>`.
    ///
    /// The bacterial screen's genome is not in the example list — it has a
    /// screen of its own — so its name is keyed by the id its URL takes.
    fn example_name(&self, lang: Lang) -> String {
        let id = match self.reading {
            Reading::Haploid => "bacterium",
            Reading::Diploid => self.example().id,
        };
        copy::case(DIR, "example", id, lang).to_owned()
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    /// The bacterial screen has one genome, so `E` has nothing to cycle.
    /// The haploid screen never steps: `next_example` returns early there, so
    /// reporting the full list would make the caption promise five specimens
    /// on a screen that can show one.
    fn example_count(&self) -> usize {
        match self.reading {
            Reading::Haploid => 1,
            Reading::Diploid => EXAMPLES.len(),
        }
    }

    fn example_index(&self) -> usize {
        match self.reading {
            Reading::Haploid => 0,
            Reading::Diploid => self.index,
        }
    }

    fn next_example(&mut self) {
        if self.reading == Reading::Haploid {
            return;
        }
        self.index = (self.index + 1) % EXAMPLES.len();
        self.reset_dials();
        self.reread();
    }

    fn knobs(&self, lang: Lang) -> Vec<Knob> {
        let _ = lang;
        vec![
            Knob::dial(
                DEPTH_LABEL,
                format!("{:.0}×", self.depth),
                along(self.depth, self.depth_range()),
            ),
            Knob::dial(
                ERROR_LABEL,
                format!("{:.2}%", self.error_rate * 100.0),
                along(self.error_rate, ERROR_RANGE),
            ),
            Knob::dial(
                REPEAT_LABEL,
                format!("{:.0}%", self.repeats * 100.0),
                along(self.repeats, REPEAT_RANGE),
            ),
        ]
    }

    fn slide(&mut self, index: usize, amount: f32) {
        match index {
            0 => self.depth = snapped(amount, self.depth_range(), DEPTH_STEP),
            1 => self.error_rate = snapped(amount, ERROR_RANGE, ERROR_STEP),
            2 => self.repeats = snapped(amount, REPEAT_RANGE, REPEAT_STEP),
            _ => return,
        }
        self.reread();
    }

    fn set_param(&mut self, name: &str, value: f64) -> bool {
        match name {
            "depth" => {
                let (low, high) = self.depth_range();
                self.depth = value.clamp(low, high);
            }
            "error" => self.error_rate = value.clamp(ERROR_RANGE.0, ERROR_RANGE.1),
            "repeats" => self.repeats = value.clamp(REPEAT_RANGE.0, REPEAT_RANGE.1),
            _ => return false,
        }
        self.reread();
        true
    }

    fn select_example(&mut self, id: &str) -> bool {
        if self.reading == Reading::Haploid {
            return id == "bacterium";
        }
        let Some(index) = EXAMPLES.iter().position(|entry| entry.id == id) else {
            return false;
        };
        self.index = index;
        self.reset_dials();
        self.reread();
        true
    }

    /// Compiles the whole picture once, for this run and this window.
    ///
    /// Nothing here is placed: the figure turns the page's slots into columns
    /// and rows itself, so what this hands over is the run's numbers. Nothing
    /// is spawned per frame either — a dial turn bumps `revision`, the shell
    /// rebuilds, and this runs again from scratch (the screen has no replay, so
    /// there is no `sync`: tick `t` cannot inherit anything from `t - 1`).
    fn build(&mut self, ctx: &mut BuildCtx) {
        // The frame and every word on it are `assets/scenes/spectrum/figure.hxs`.
        scene_figure::draw(
            ctx,
            DIR,
            &vars(self, &Frame::of(ctx.window, PAGE), ctx.lang),
            ViewMarker::Spectrum,
            &[CHASSIS_Z, BAR_Z],
        );
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Which shape the curve is in: one copy, two with repeats, two without.
///
/// Not a stage — this screen has no replay — but the same kind of judgement: one
/// name per reading, and the copy file writes both sentences of it (`legend.*`
/// under the plot, `readout.*` on the frame). A state, not a branch.
fn plot_case(reading: Reading, repeats: bool) -> &'static str {
    match (reading, repeats) {
        (Reading::Haploid, _) => "haploid",
        (_, true) => "repeats",
        (_, false) => "plain",
    }
}

/// The six flags over the plot: three depths, three estimates.
///
/// Each is a count on the axis, the word that names it, and the ink it is drawn
/// in — and `None` for the word means nothing stands at that count, which is the
/// double-depth mark on a genome with no repeats. They are handed **sorted by
/// count**, because the figure pushes a row rightward one label at a time (two
/// neighbours can sit closer than a word is wide) and that chain only moves
/// forward: the labels have to arrive in the order the reader meets them.
/// Sorting is also what lets the tallest column and the peak change places as
/// the dials turn.
fn flags(trace: &Spectrum, reading: Reading, lang: Lang, vars: &mut Vars) {
    let first = match reading {
        // Halving needs a second copy to halve against: one copy marks the
        // trough — the cut the reader has to make — instead.
        Reading::Haploid => (trace.valley() as f32, Some("trough"), "miss"),
        Reading::Diploid => (trace.peak() as f32 * 0.5, Some("half"), "miss"),
    };
    let double = if trace.has_double_depth() {
        Some("double")
    } else {
        None
    };
    let marks = [
        first,
        (trace.peak() as f32, Some("full"), "warm"),
        (trace.double_depth() as f32, double, "accent"),
    ];
    let guesses = [
        (trace.mean() as f32, Some("mean"), "miss"),
        (trace.tallest() as f32, Some("tallest"), "miss"),
        (trace.peak() as f32, Some("peak"), "accent"),
    ];
    for (family, list) in [("mark", marks), ("guess", guesses)] {
        let mut list = list.to_vec();
        // 按它落在第几列排，不是按那个小数：位置是 `round(count)` 算出来的，
        // 四条 read 各说一个碱基时平均与峰位会落进同一列，那时保持表里的次序
        // （平均在前），两条标签于是按原来的次序先左后右推。
        list.sort_by(|a, b| a.0.round().total_cmp(&b.0.round()));
        for (index, (count, key, ink)) in list.iter().enumerate() {
            let slot = index + 1;
            scene_figure::num(vars, &format!("{family}_{slot}"), f64::from(*count));
            let label = match key {
                Some(key) => copy::say(DIR, key, lang, vars),
                // The word is left out and the mark is drawn at zero opacity,
                // because the language has no "do not draw this one".
                None => String::new(),
            };
            scene_figure::text(vars, &format!("{family}_{slot}_label"), &label);
            vars.insert(format!("{family}_{slot}_ink"), Var::Word((*ink).to_owned()));
        }
    }
}

/// The run's numbers, the lists its figure repeats over, and the two sentences
/// only the run can pick.
///
/// One bag for the whole screen: a `{peak_mb}` in the sentence under the plot
/// and the label on the peak's flag are one value, written once. The figure is
/// compiled against this same bag, so the file fills the sentence's holes with
/// the numbers it also places.
fn facts(state: &State, lang: Lang, vars: &mut Vars) {
    let trace = &state.trace;
    let columns = trace.columns();
    let tallest = trace.bins()[..columns].iter().copied().max().unwrap_or(1);
    let repeats = trace.has_double_depth();
    let case = plot_case(state.reading, repeats);

    // 句子要的数：两句话（`legend.*`、`readout.*`）与右列五行都读这一袋。
    scene_figure::num(vars, "k", trace.params().k as f64);
    scene_figure::num(vars, "kinds", trace.kinds() as f64);
    scene_figure::num(vars, "instances", trace.instances() as f64);
    scene_figure::num(vars, "peak", trace.peak() as f64);
    scene_figure::num(vars, "valley", trace.valley() as f64);
    scene_figure::num(vars, "mean_mb", trace.genome(Guess::Mean) / 1e6);
    scene_figure::num(vars, "tallest_mb", trace.genome(Guess::Tallest) / 1e6);
    scene_figure::num(vars, "peak_mb", trace.genome(Guess::Peak) / 1e6);
    let readout = copy::say_case(DIR, "readout", case, lang, vars);
    scene_figure::text(vars, "readout", &readout);

    // 图要的数：几列、最高那根多高（它定顶到哪一级）、每十列一个编号、
    // 两条标记的六个位置。顶到哪一级是对数，由图算（LESSONS §180）。
    scene_figure::num(vars, "columns", columns as f64);
    scene_figure::num(vars, "tallest", tallest as f64);
    scene_figure::num(vars, "ticks", (columns / 10) as f64);
    flags(trace, state.reading, lang, vars);
    scene_figure::num(vars, "mark_3_alpha", if repeats { 0.78 } else { 0.0 });

    // 一列一根柱：这一列的计数（柱高是它的对数），以及它在不在钟里。
    let mut hits = Vec::with_capacity(columns);
    let mut fills = Vec::with_capacity(columns);
    for column in 0..columns {
        hits.push(trace.bins().get(column).copied().unwrap_or(0) as f32);
        fills.push(if in_bell(column + 1, trace) {
            "accent"
        } else {
            "gap"
        });
    }
    vars.insert("bar_hits".to_owned(), Var::Nums(hits));
    vars.insert(
        "bar_fill".to_owned(),
        Var::Words(fills.into_iter().map(str::to_owned).collect()),
    );
}

/// The bag the figure is compiled against: the run, the page's slots, the copy.
fn vars(state: &State, frame: &Frame, lang: Lang) -> Vars {
    let mut vars = Vars::new();
    facts(state, lang, &mut vars);
    scene_figure::page(frame, &mut vars);
    // The closing line sits on the baseline every other screen's last line
    // sits on, so the whole set reads as one book. This template keeps no
    // footer band, so that baseline is not one of the page's slots.
    scene_figure::num(&mut vars, "closing", frame.foot.closing);
    vars.insert("copy".to_owned(), Var::Record(copy::table(DIR, lang)));
    vars
}

/// The same bag, for a reader that only wants to ask it a sentence.
fn bag(state: &State, lang: Lang) -> Vars {
    let mut vars = Vars::new();
    facts(state, lang, &mut vars);
    vars
}

/// Whether `count` falls inside one of the genome's bells rather than the error
/// pile or the long tail.
fn in_bell(count: usize, trace: &Spectrum) -> bool {
    let peak = trace.peak() as f32;
    count as f32 >= peak * 0.55 && count as f32 <= peak * 2.4
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> State {
        State::new(&Options::default())
    }

    /// The same machine, told to read one copy.
    fn haploid() -> State {
        let mut state = State::new(&Options::default());
        state.follow(Scene::Microbe);
        state
    }

    /// The figure this run compiles to, at the window the reviews use.
    fn figure_of(state: &State, lang: Lang) -> helixsvg::Figure {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        crate::scene_figure::compile(DIR, &vars(state, &frame, lang))
    }

    /// Every word this scene prints is a key in
    /// `assets/scenes/spectrum/copy.*.txt`: a typo is not a compile error, it is
    /// a panic the first time the screen prints, so this walks every key in both
    /// languages — the ones the scene names, and the ones its lists point at.
    #[test]
    fn every_string_this_scene_asks_for_is_in_its_files() {
        let mut keys = vec![
            "half",
            "full",
            "double",
            "trough",
            "mean",
            "tallest",
            "peak",
            "axis_y",
            "stat.rows",
            "legend.haploid",
            "legend.repeats",
            "legend.plain",
            "readout.haploid",
            "readout.repeats",
            "readout.plain",
            "example.reads",
            "example.single-copy",
            "example.bacterium",
        ];
        // The two lists name keys of their own; a row renamed here without its
        // sentence is a panic on the first frame.
        keys.extend(copy::items(DIR, "stat.rows"));
        for key in keys {
            for lang in [Lang::Zh, Lang::En] {
                assert!(
                    copy::lookup(DIR, key, lang).is_some(),
                    "`{key}` is missing in {lang:?}"
                );
            }
        }
        // The five the gallery and the control bar ask for by `Phrase`.
        for phrase in [
            META.name,
            META.subtitle,
            META.tagline,
            DEPTH_LABEL,
            ERROR_LABEL,
            REPEAT_LABEL,
        ] {
            assert!(
                phrase.is_asset(),
                "spectrum's copy lives in assets/scenes/spectrum"
            );
            for lang in [Lang::Zh, Lang::En] {
                assert!(
                    phrase.resolved(lang).is_some(),
                    "a key in copy.{} is missing",
                    match lang {
                        Lang::Zh => "zh.txt",
                        Lang::En => "en.txt",
                    }
                );
            }
        }
        // The paragraphs are the files' own `handout.N` keys; what is worth
        // pinning is that the count is the text's.
        assert_eq!(META.scene.handout().len(), 4);
    }

    #[test]
    fn the_bacterial_screen_reads_one_copy() {
        let state = haploid();
        assert_eq!(state.scene(), Scene::Microbe);
        assert_eq!(state.reading, Reading::Haploid);
        // One copy means two stretches, and the mark nearest the pile is the
        // trough: halving needs a second copy to halve against.
        let line = state.narration(0, Lang::Zh);
        assert!(line.contains("两段"), "{line}");
        assert!(line.contains("谷"), "{line}");
        assert!(!line.contains("半深"), "{line}");
        assert!(!line.contains("杂合"), "{line}");
    }

    /// Twenty-five is the floor here, and the floor is the point: below it the
    /// pile and the bell's left flank merge into one U, so the trough — the one
    /// cut this screen teaches — cannot be shown.
    #[test]
    fn the_bacterial_depth_starts_at_twenty_five() {
        let mut state = haploid();
        state.slide(0, 0.0);
        assert_eq!(state.knobs(Lang::Zh)[0].value, "25×");
        assert!(state.set_param("depth", 5.0));
        assert_eq!(state.knobs(Lang::Zh)[0].value, "25×");
        assert!(state.trace.genome(Guess::Peak) > 4.4e6);
        // The trough has to stay well under the pile at count one, or the
        // "cut here" mark would be pointing at nothing.
        let trace = &state.trace;
        let trough = trace.bins()[trace.valley() - 1];
        let pile = trace.bins()[0];
        assert!(trough * 100 < pile, "{trough} vs {pile}");
    }

    /// One genome, so `E` has nothing to cycle and a stray `--example` is not
    /// a way into the two-copy examples.
    #[test]
    fn the_bacterial_screen_keeps_its_one_example() {
        let mut state = haploid();
        state.next_example();
        assert_eq!(state.scene(), Scene::Microbe);
        assert!(state.select_example("bacterium"));
        assert!(!state.select_example("reads"));
    }

    /// The file turns the page's slots into columns and rows, so what it draws
    /// has to stay on the page: inside the margins, under the heading, and above
    /// the closing line — which is the frame's own third footer baseline, the
    /// one every screen's last line sits on.
    #[test]
    fn the_plot_fits_inside_the_window() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        for state in [state(), haploid()] {
            let figure = figure_of(&state, Lang::Zh);
            let bounds = figure.bounds;
            assert!(bounds.min.x > frame.main.min.x, "{bounds:?}");
            assert!(bounds.max.x < frame.main.max.x, "{bounds:?}");
            assert!(bounds.min.y > frame.main.min.y, "{bounds:?}");
            assert!(bounds.max.y < frame.head, "{bounds:?}");

            let mut lowest = f32::INFINITY;
            let mut readout = 0;
            for item in &figure.items {
                match item {
                    helixsvg::Item::Line { pts, .. } => {
                        for point in pts {
                            lowest = lowest.min(point.y);
                        }
                    }
                    helixsvg::Item::Rect { min, .. } => lowest = lowest.min(min.y),
                    helixsvg::Item::Text { pos, size, .. }
                        if (size - 15.0).abs() < 1e-3 =>
                    {
                        readout += 1;
                        assert!(
                            (pos.y - frame.foot.closing).abs() < 0.5,
                            "the closing line belongs on the footer's baseline"
                        );
                    }
                    _ => {}
                }
            }
            assert_eq!(readout, 1, "one closing line");
            // The axis, its numbers and the bars all stop well above it.
            assert!(lowest > frame.foot.closing + 40.0, "{lowest}");
        }
    }

    /// Two labels over neighbouring columns would print on top of each other.
    /// The file pushes a row rightward one label at a time, which only works if
    /// the labels arrive in the order the reader meets them — so this pins the
    /// order, and that no two land on one spot. Tenfold is the crowded case: the
    /// average and the peak are two columns apart.
    #[test]
    fn labels_on_one_row_never_overlap() {
        let mut crowded = state();
        crowded.slide(0, 0.0);
        for state in [state(), crowded] {
            let figure = figure_of(&state, Lang::Zh);
            let mut rows: Vec<(i32, Vec<(f32, String)>)> = Vec::new();
            for item in &figure.items {
                let helixsvg::Item::Text {
                    pos, size, text, ..
                } = item
                else {
                    continue;
                };
                if (size - 12.5).abs() > 1e-3 {
                    continue;
                }
                let key = pos.y.round() as i32;
                match rows.iter_mut().find(|(at, _)| *at == key) {
                    Some((_, row)) => row.push((pos.x, text.clone())),
                    None => rows.push((key, vec![(pos.x, text.clone())])),
                }
            }
            assert_eq!(rows.len(), 2, "two rows of flags");
            for (_, mut row) in rows {
                row.sort_by(|a, b| a.0.total_cmp(&b.0));
                assert_eq!(row.len(), 3, "{row:?}");
                for pair in row.windows(2) {
                    // The right edge can shorten the last gap (the file says
                    // so); what it cannot do is put two words on one spot.
                    assert!(
                        pair[1].0 - pair[0].0 >= 30.0,
                        "{} and {} are {} apart",
                        pair[0].1,
                        pair[1].1,
                        pair[1].0 - pair[0].0
                    );
                }
            }
        }
    }

    /// The scale is logarithmic: a bar's height is a straight line in
    /// `log10(count + 1)`, and the whole plot shares one slope.
    ///
    /// That is the definition, not a re-statement of the file's constants: any
    /// two bars fix the line, and every other bar has to fall on it. The heights
    /// used to be `ratio`, computed here; the file's `log10` does it now, so the
    /// test asks the drawing (§180).
    #[test]
    fn the_scale_is_logarithmic() {
        let state = state();
        let figure = figure_of(&state, Lang::Zh);
        let heights: Vec<f32> = figure
            .items
            .iter()
            .filter_map(|item| match item {
                helixsvg::Item::Rect { min, max, .. } => Some(max.y - min.y),
                _ => None,
            })
            .collect();
        let counts = state.trace.bins();
        // The 0.6-pixel stubs are the clamped ones; a bar above them is the
        // logarithm itself.
        let points: Vec<(f32, f32)> = heights
            .iter()
            .enumerate()
            .filter(|(_, height)| **height > 1.0)
            .map(|(i, height)| (*height, (counts[i] as f32 + 1.0).log10()))
            .collect();
        assert!(points.len() >= 3, "{points:?}");
        // Two points fix the pitch; the rest have to sit on it.
        let (h0, l0) = points[0];
        let (h1, l1) = points[1];
        assert!((l1 - l0).abs() > 0.05, "two bars in one decade: {points:?}");
        let pitch = (h1 - h0) / (l1 - l0);
        for (height, log) in &points {
            let want = h0 + pitch * (log - l0);
            assert!(
                (height - want).abs() < pitch.abs() * 0.02 + 0.5,
                "{height} is off the line ({want}) at {log}"
            );
        }
    }

    #[test]
    fn the_bars_sit_on_the_axis() {
        let state = state();
        let figure = figure_of(&state, Lang::Zh);
        let bars: Vec<(f32, f32)> = figure
            .items
            .iter()
            .filter_map(|item| match item {
                helixsvg::Item::Rect { min, max, .. } => Some((min.y, max.y)),
                _ => None,
            })
            .collect();
        assert_eq!(bars.len(), state.trace.columns());
        // Every bar stands on the one base line, and none is thinner than the
        // stub the file gives a column with nothing in it.
        let base = bars[0].0;
        for (low, high) in &bars {
            assert!((low - base).abs() < 0.01, "a bar floats off the axis");
            assert!(high - low >= 0.599, "a bar thinner than a stub");
        }
    }

    /// One state, and nothing to play: the bar keeps its dials and drops the
    /// rest. This is the screen's contract with the HUD.
    #[test]
    fn the_screen_is_a_still_picture() {
        for mut state in [state(), haploid()] {
            assert_eq!(state.timeline_len(), 1);
            assert!(!state.replayable(), "a still screen claims a replay");
            // A dial must not turn it into one.
            state.slide(0, 1.0);
            assert_eq!(state.timeline_len(), 1);
        }
    }

    /// The stretches are named in the order they are read, all four at once.
    #[test]
    fn the_line_names_every_stretch_at_once() {
        let state = state();
        let line = state.narration(0, Lang::Zh);
        assert!(line.contains("四段"), "{line}");
        for name in ["错误", "杂合", "纯合", "重复"] {
            assert!(line.contains(name), "{name} missing from {line}");
        }
        // The same line at every tick: there is only one tick.
        assert_eq!(line, state.narration(999, Lang::Zh));
    }

    /// Dragging repeats to zero takes the last name with it, rather than
    /// leaving a label pointing at an empty stretch.
    #[test]
    fn the_line_follows_the_dials() {
        let mut state = state();
        state.slide(2, 0.0);
        let line = state.narration(0, Lang::Zh);
        assert!(line.contains("三段"), "{line}");
        assert!(!line.contains("重复（双深）"), "{line}");
        assert!(line.contains("没有重复"), "{line}");
    }

    /// The panel carries the answer from the first frame: no dashes waiting for
    /// a scan that does not exist.
    #[test]
    fn the_panel_has_every_number_at_once() {
        let state = state();
        let rows = state.stats(0, Lang::Zh);
        assert_eq!(rows.len(), 5);
        assert!(
            rows[3].contains(&state.trace.peak().to_string()),
            "{rows:?}"
        );
        assert!(rows[4].contains("Mb"), "{rows:?}");
        assert!(!rows.iter().any(|row| row.ends_with('-')), "{rows:?}");
        assert_eq!(rows, state.stats(999, Lang::Zh));
    }

    /// The three guesses are far apart, which is the point of the screen: the
    /// average is not the peak, and the tallest column is not either.
    #[test]
    fn the_three_guesses_are_far_apart() {
        let state = state();
        let trace = &state.trace;
        let mean = trace.genome(Guess::Mean);
        let tallest = trace.genome(Guess::Tallest);
        let peak = trace.genome(Guess::Peak);
        assert!(tallest > mean * 5.0);
        assert!(mean > peak * 1.2);
    }

    #[test]
    fn the_depth_dial_moves_the_bell() {
        let mut state = state();
        let before = state.trace.peak();
        state.slide(0, 1.0);
        let after = state.trace.peak();
        assert!(after as f32 > before as f32 * 1.5, "{before} then {after}");
    }

    /// The left column is `ε·λ·k` bad k-mers: turning the error rate up fills it.
    #[test]
    fn the_error_dial_fills_the_left_column() {
        let mut state = state();
        let before = state.trace.bins()[0];
        state.slide(1, 1.0);
        let after = state.trace.bins()[0];
        assert!(after > before * 3, "{before} then {after}");
        assert!(state.knobs(Lang::Zh)[1].value.contains('%'));
    }

    /// Nothing at double depth until repeats are dialled in.
    #[test]
    fn the_repeat_dial_puts_a_bell_at_twice_the_depth() {
        let mut state = state();
        state.slide(2, 0.0);
        let clean = state.trace.bins()[state.trace.double_depth() - 1];
        state.slide(2, 1.0);
        let repeated = state.trace.bins()[state.trace.double_depth() - 1];
        assert!(repeated > clean * 5, "{clean} then {repeated}");
    }

    #[test]
    fn the_dials_report_where_they_stand() {
        let mut state = state();
        let values: Vec<String> = state
            .knobs(Lang::Zh)
            .into_iter()
            .map(|knob| knob.value)
            .collect();
        assert_eq!(values, ["30×", "0.10%", "30%"]);
        state.slide(0, 0.0);
        state.slide(1, 0.0);
        assert_eq!(state.knobs(Lang::Zh)[0].value, "10×");
        assert_eq!(state.knobs(Lang::Zh)[1].value, "0.00%");
    }

    /// The whole plot is `assets/scenes/spectrum/figure.hxs`, and this is the
    /// contract between the two halves: every name the file asks for is one the
    /// scene hands over, in both readings and both languages.
    ///
    /// `scene_figure::compile` panics on an unbound name, so a file that asks
    /// for something the scene stopped handing over fails here, not on screen.
    #[test]
    fn the_whole_plot_is_a_figure_the_scene_can_fill() {
        let mut state = state();
        for reading in [Reading::Diploid, Reading::Haploid] {
            state.reading = reading;
            state.trace = Spectrum::build(match reading {
                Reading::Haploid => HAPLOID,
                Reading::Diploid => EXAMPLES[0].params,
            });
            for lang in [Lang::Zh, Lang::En] {
                let figure = figure_of(&state, lang);
                // Two layers: the frame with its flags, then one bar per column.
                assert_eq!(figure.splits.len(), 1, "{reading:?} {lang:?}");
                let bars = figure
                    .items
                    .iter()
                    .filter(|item| matches!(item, helixsvg::Item::Rect { .. }))
                    .count();
                assert_eq!(bars, state.trace.columns(), "one rect per column");
                // No bar of a spectrum is at zero: every column is a stub.
                assert!(figure.items.len() > bars + 1, "the frame is drawn too");
            }
        }
    }

    /// A flag stands only where its label does: a genome with no repeats has no
    /// double-depth mark, so the file must not draw one. The language has no
    /// conditions, so "do not draw it" is an opacity of zero and an empty word.
    #[test]
    fn a_mark_with_nothing_under_it_is_not_drawn() {
        let mut state = state();
        state.slide(2, 0.0);
        assert!(!state.trace.has_double_depth());
        let quiet = bag(&state, Lang::Zh);
        assert_eq!(alpha(&quiet), 0.0);
        assert!(label(&quiet, "mark_3_label").is_empty());
        // Dialled in: the same third flag is drawn and named.
        state.slide(2, 1.0);
        assert!(state.trace.has_double_depth());
        let loud = bag(&state, Lang::Zh);
        assert!(alpha(&loud) > 0.5, "{}", alpha(&loud));
        assert_eq!(label(&loud, "mark_3_label"), "双深");
    }

    /// `--param` is how a screenshot reproduces a dragged dial.
    #[test]
    fn a_named_param_reaches_its_dial() {
        let mut state = state();
        assert!(state.set_param("depth", 45.0));
        assert_eq!(state.trace.peak(), 44);
        assert!(state.set_param("repeats", 0.0));
        assert!(!state.trace.has_double_depth());
        assert!(!state.set_param("nonsense", 1.0));
    }

    /// The third flag's opacity, as the file reads it.
    fn alpha(vars: &Vars) -> f64 {
        match vars.get("mark_3_alpha") {
            Some(Var::Num(value)) => *value,
            other => panic!("mark_3_alpha should be a number, got {other:?}"),
        }
    }

    /// One label in the bag, as the file reads it.
    fn label(vars: &Vars, name: &str) -> String {
        match vars.get(name) {
            Some(Var::Text(text)) => text.clone(),
            other => panic!("{name} should be a line, got {other:?}"),
        }
    }
}
