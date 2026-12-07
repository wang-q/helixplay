//! The one histogram behind both k-mer spectrum screens.
//!
//! `microbe` and `spectrum` are two readings of the same picture: a bacterial
//! genome has one copy, so the plot has two stretches and the mark nearest the
//! error pile is a trough; a eukaryotic one has a second copy, a half-depth
//! shoulder and a two-depth bell. The picture itself is
//! `assets/scenes/spectrum/figure.hxs`, and every sentence both screens say is
//! in `assets/scenes/spectrum/copy.*.txt`. What differs between the screens is
//! data — which genome the run is, where the depth dial starts, which mark
//! stands nearest the pile, which sentence names the stretches — and each
//! screen states that by implementing [`Reading`] in its own file.
//!
//! So neither screen is a mode of the other: each owns its state and compiles
//! the same figure. This module is the arithmetic they share, not a screen.

use std::marker::PhantomData;

use bevy::prelude::*;
use helixplay_core::spectrum::{Guess, Params, Spectrum};
use helixsvg::{Record, Var, Vars};

use crate::cli::Options;
use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{BuildCtx, Driver, Knob, Phase, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_reel::{self, Still};

/// The asset directory both screens draw and speak from.
pub(crate) const DIR: &str = "spectrum";

/// A histogram that fills the canvas, with its closing sentence on the frame.
pub(crate) const PAGE: Template = Template::Figure;

/// Bar knob: the sequencing depth.
pub(crate) const DEPTH_LABEL: Phrase = Phrase::asset(DIR, "depth");

/// Bar knob: the per-base error rate.
pub(crate) const ERROR_LABEL: Phrase = Phrase::asset(DIR, "error");

/// Bar knob: the fraction of the genome in repeats.
pub(crate) const REPEAT_LABEL: Phrase = Phrase::asset(DIR, "repeat");

/// The deepest the depth dial goes: the double-depth bell sits at twice the
/// peak, and past 45 it is off the right edge of a 120-column plot.
const DEPTH_MAX: f64 = 45.0;

/// Errors go to 2% (a bad run) and repeats to half the genome; below 10-fold
/// the bell is too narrow to read at all.
const ERROR_RANGE: (f64, f64) = (0.0, 0.02);
const REPEAT_RANGE: (f64, f64) = (0.0, 0.5);

/// Steps the two fractional dials snap to, and the depth's whole folds.
const ERROR_STEP: f64 = 0.0005;
const REPEAT_STEP: f64 = 0.05;
const DEPTH_STEP: f64 = 1.0;

/// What one screen changes about the shared plot.
///
/// The engine reads the run and compiles the figure; a screen says which scene
/// it is, which genome its dials open on, how shallow its depth may go, which
/// mark stands nearest the error pile, and which sentence names the stretches.
/// Those are the only differences between a haploid and a diploid reading.
pub trait Reading: Send + Sync + Sized + 'static {
    /// Which scene this reading is.
    const SCENE: Scene;

    /// The shallowest depth this reading's dial allows.
    const DEPTH_MIN: f64;

    /// The genome, and the dial positions, this reading opens on.
    fn params(example: usize) -> Params;

    /// How many specimens `E` cycles; one means the screen keeps its genome.
    fn example_count() -> usize;

    /// The copy id of one specimen (`example.<id>`).
    fn example_id(example: usize) -> &'static str;

    /// The index of `id` in this reading's list, when it names one.
    fn example_index_of(id: &str) -> Option<usize>;

    /// The mark nearest the error pile: its column, and the word for it.
    fn first_mark(trace: &Spectrum) -> (f32, &'static str);

    /// Which sentence names the stretches. Two copies lose the last one when
    /// the repeats dial reaches zero; one copy has no heterozygote to name.
    fn plot_case(repeats: bool) -> &'static str {
        if repeats { "repeats" } else { "plain" }
    }
}

/// Which run is open, where its three dials stand, and the last revision.
///
/// One state per screen: the reading is the type, fixed when the screen is
/// built, so nothing has to re-point a box at another scene.
pub struct Plot<R: Reading> {
    index: usize,
    depth: f64,
    error_rate: f64,
    repeats: f64,
    revision: u64,
    /// The run the three dials describe.
    pub(crate) trace: Spectrum,
    reading: PhantomData<R>,
}

impl<R: Reading> Plot<R> {
    /// Builds this screen's opening run for the command line.
    pub fn new(_options: &Options) -> Self {
        let params = R::params(0);
        Self {
            index: 0,
            depth: params.coverage,
            error_rate: params.error_rate,
            repeats: params.repeats,
            revision: 0,
            trace: Spectrum::build(params),
            reading: PhantomData,
        }
    }

    /// The run the three dials describe.
    fn params(&self) -> Params {
        let mut params = R::params(self.index);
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
        let params = R::params(self.index);
        self.depth = params.coverage;
        self.error_rate = params.error_rate;
        self.repeats = params.repeats;
    }

    /// The depth the dial spans.
    fn depth_range(&self) -> (f64, f64) {
        (R::DEPTH_MIN, DEPTH_MAX)
    }

    /// The figure this run compiles to, at one window and language.
    pub(crate) fn figure(&self, frame: &Frame, lang: Lang) -> helixsvg::Figure {
        scene_figure::compile(DIR, &self.vars(frame, lang))
    }

    /// The bag the figure is compiled against: the run, the page's slots, the copy.
    fn vars(&self, frame: &Frame, lang: Lang) -> Vars {
        let mut vars = Vars::new();
        facts::<R>(self, lang, &mut vars);
        scene_figure::page(frame, &mut vars);
        // The closing line sits on the baseline every other screen's last line
        // sits on, so the whole set reads as one book. This template keeps no
        // footer band, so that baseline is not one of the page's slots.
        scene_figure::num(&mut vars, "closing", frame.foot.closing);
        vars.insert("copy".to_owned(), Var::Record(copy::table(DIR, lang)));
        vars
    }

    /// The same bag, for a reader that only wants to ask it a sentence.
    pub(crate) fn bag(&self, lang: Lang) -> Vars {
        let mut vars = Vars::new();
        facts::<R>(self, lang, &mut vars);
        vars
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

impl<R: Reading> Driver for Plot<R> {
    fn scene(&self) -> Scene {
        R::SCENE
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
        let vars = self.bag(lang);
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
    /// shape the dials left the curve in ([`Reading::plot_case`]), so dragging
    /// repeats to zero drops the last name instead of pointing at an empty
    /// stretch.
    fn narration(&self, _tick: usize, lang: Lang) -> String {
        let vars = self.bag(lang);
        let case = R::plot_case(self.trace.has_double_depth());
        copy::say_case(DIR, "legend", case, lang, &vars)
    }

    /// The specimen's name, from the copy file's `example.<id>`.
    ///
    /// The bacterial screen's genome is not in the example list — it has a
    /// screen of its own — so its name is keyed by the id its URL takes.
    fn example_name(&self, lang: Lang) -> String {
        copy::case(DIR, "example", R::example_id(self.index), lang).to_owned()
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    /// A reading with one genome has nothing to cycle: reporting the full list
    /// would make the caption promise specimens the screen cannot show.
    fn example_count(&self) -> usize {
        R::example_count()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        if R::example_count() <= 1 {
            return;
        }
        self.index = (self.index + 1) % R::example_count();
        self.reset_dials();
        self.reread();
    }

    fn knobs(&self, lang: Lang) -> Vec<Knob> {
        // The three dials' readings are sentences: the unit (`×`, `%`) and how
        // many places each one keeps are the copy's (`knob.depth` and friends),
        // and the only thing handed in is the number. A dip in the depth dial
        // prints `28×`, not `28` — the multiplication sign is not this file's
        // punctuation to write.
        let mut one = self.bag(lang);
        let mut read = |key: &str, value: f64| {
            scene_figure::num(&mut one, "value", value);
            copy::say(DIR, key, lang, &one)
        };
        vec![
            Knob::dial(
                DEPTH_LABEL,
                read("knob.depth", self.depth),
                along(self.depth, self.depth_range()),
            ),
            Knob::dial(
                ERROR_LABEL,
                read("knob.error", self.error_rate * 100.0),
                along(self.error_rate, ERROR_RANGE),
            ),
            Knob::dial(
                REPEAT_LABEL,
                read("knob.repeats", self.repeats * 100.0),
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
        let Some(index) = R::example_index_of(id) else {
            return false;
        };
        if R::example_count() <= 1 {
            return true;
        }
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
    ///
    /// The reel is one frame long, and that is the point: the same `mount` every
    /// scripted screen uses means `--stills` can write this screen out, and a
    /// test can look at the picture without a window.
    fn build(&mut self, ctx: &mut BuildCtx) {
        let figure = self.figure(&Frame::of(ctx.window, PAGE), ctx.lang);
        scene_reel::mount(ctx, vec![Still::of(figure)], ViewMarker::Spectrum);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// The six flags over the plot: three depths, three estimates.
///
/// Each is a count on the axis, the word that names it, the ink it is drawn in,
/// and whether it stands at all — `None` for the word means nothing marks that
/// count, which is the double-depth flag on a genome with no repeats. They are
/// handed as **two columns of records, in the order the table lists them**: the
/// figure sorts them by the column each one falls in (`sort( $marks, col )`) and
/// reads them back one at a time, because the labels push rightward and that
/// chain only moves forward. Sorting in the file is what lets the tallest column
/// and the peak change places as the dials turn — the figure sees the order, so
/// the scene no longer has to decide it (`LESSONS.md` §192).
fn flags<R: Reading>(trace: &Spectrum, lang: Lang, vars: &mut Vars) {
    // Halving needs a second copy to halve against: one copy marks the trough —
    // the cut the reader has to make — instead.
    let (first_at, first_key) = R::first_mark(trace);
    let double = if trace.has_double_depth() {
        Some("double")
    } else {
        None
    };
    // A mark that is not on this picture keeps its place in the table and is
    // drawn at no opacity: the language has no condition, so "not drawn" is a
    // number the data sends (`alpha`).
    let absent = if double.is_some() { 0.78 } else { 0.0 };
    let marks = [
        (first_at, Some(first_key), "miss", 0.78),
        (trace.peak() as f32, Some("full"), "warm", 0.78),
        (trace.double_depth() as f32, double, "accent", absent),
    ];
    let guesses = [
        (trace.mean() as f32, Some("mean"), "miss", 0.78),
        (trace.tallest() as f32, Some("tallest"), "miss", 0.78),
        (trace.peak() as f32, Some("peak"), "accent", 0.78),
    ];
    for (family, list) in [("marks", marks), ("guesses", guesses)] {
        let mut records = Vec::new();
        for (count, key, ink, alpha) in list {
            let mut record = Record::new();
            record.insert("at".to_owned(), Var::Num(f64::from(count)));
            // 排的是它落在第几列，不是那个小数：位置本来就由 `round` 算出来，
            // 并列的两条因此保持表里的次序（平均在前），与旧的排序一致。
            record.insert("col".to_owned(), Var::Num(f64::from(count.round())));
            record.insert(
                "label".to_owned(),
                Var::Text(match key {
                    Some(key) => copy::say(DIR, key, lang, vars),
                    None => String::new(),
                }),
            );
            record.insert("ink".to_owned(), Var::Word(ink.to_owned()));
            record.insert("alpha".to_owned(), Var::Num(alpha));
            records.push(record);
        }
        vars.insert(family.to_owned(), Var::Records(records));
    }
}

/// The run's numbers, the lists its figure repeats over, and the two sentences
/// only the run can pick.
///
/// One bag for the whole screen: a `{peak_mb}` in the sentence under the plot
/// and the label on the peak's flag are one value, written once. The figure is
/// compiled against this same bag, so the file fills the sentence's holes with
/// the numbers it also places.
fn facts<R: Reading>(plot: &Plot<R>, lang: Lang, vars: &mut Vars) {
    let trace = &plot.trace;
    let columns = trace.columns();
    let tallest = trace.bins()[..columns].iter().copied().max().unwrap_or(1);
    let case = R::plot_case(trace.has_double_depth());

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
    flags::<R>(trace, lang, vars);

    // 一列一根柱：交这一列的计数就是全部，柱高是它的对数（图算），在不在
    // 钟里是 `$i` 与峰位两个倍数比一下（也是图算，§182）。
    let hits: Vec<f32> = (0..columns)
        .map(|column| trace.bins().get(column).copied().unwrap_or(0) as f32)
        .collect();
    vars.insert("bar_hits".to_owned(), Var::Nums(hits));
}
