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
//! So neither screen is a mode of the other: each owns its story and compiles
//! the same figure. This module is the arithmetic they share, not a screen: the
//! three dials, the bag, and the run those dials describe.

use bevy::prelude::*;
use helixplay_core::spectrum::{Guess, Params, Spectrum};
use helixsvg::{Record, Var, Vars};

use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::Knob;
use crate::scene_figure;
use crate::scene_specimen::Specimen;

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
    /// The genomes this screen offers. One specimen is a genome with no `E` to
    /// cycle; the bacterial screen has one, the eukaryotic screen has five.
    type Example: Specimen;

    /// How many specimens `E` cycles; one means the screen keeps its genome.
    ///
    /// Only a test asks: the shell counts the list itself, and the two screens
    /// differ here only in which list they hand it.
    #[cfg(test)]
    fn example_count() -> usize {
        <Self::Example as Specimen>::all().len()
    }

    /// The shallowest depth this reading's dial allows.
    const DEPTH_MIN: f64;

    /// The genome, and the dial positions, a specimen opens on.
    fn params(example: &Self::Example) -> Params;

    /// The mark nearest the error pile: its column, and the word for it.
    fn first_mark(trace: &Spectrum) -> (f32, &'static str);

    /// Which sentence names the stretches. Two copies lose the last one when
    /// the repeats dial reaches zero; one copy has no heterozygote to name.
    fn plot_case(repeats: bool) -> &'static str {
        if repeats { "repeats" } else { "plain" }
    }
}

/// Which sentence names the stretches, for a run.
///
/// The stage a tick belongs to is the shape the dials left the curve in, so the
/// copy file's `say.repeats` / `say.plain` / `say.haploid` lines are picked by
/// this and nothing has to be decided twice.
pub(crate) fn plot_case<R: Reading>(trace: &Spectrum) -> &'static str {
    R::plot_case(trace.has_double_depth())
}

/// The run a specimen opens on.
///
/// A dial turn rebuilds this, which is why the screen's state *is* the run: the
/// dial positions are readable from `Params`, and nothing else has to be kept
/// beside them.
pub(crate) fn run<R: Reading>(example: &R::Example) -> Spectrum {
    Spectrum::build(R::params(example))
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

/// The depth this reading's dial spans.
fn depth_range<R: Reading>() -> (f64, f64) {
    (R::DEPTH_MIN, DEPTH_MAX)
}

/// The three dials, with the run's own positions on them.
pub(crate) fn dials<R: Reading>(trace: &Spectrum, lang: Lang) -> Vec<Knob> {
    // The three readings are sentences: the unit (`×`, `%`) and how many places
    // each one keeps are the copy's (`knob.depth` and friends), and the only
    // thing handed in is the number. A dip in the depth dial prints `28×`, not
    // `28` — the multiplication sign is not this file's punctuation to write.
    let params = trace.params();
    let mut one = Vars::new();
    bag::<R>(trace, lang, &mut one);
    let mut read = |key: &str, value: f64| {
        scene_figure::num(&mut one, "value", value);
        copy::say(DIR, key, lang, &one)
    };
    vec![
        Knob::dial(
            DEPTH_LABEL,
            read("knob.depth", params.coverage),
            along(params.coverage, depth_range::<R>()),
        ),
        Knob::dial(
            ERROR_LABEL,
            read("knob.error", params.error_rate * 100.0),
            along(params.error_rate, ERROR_RANGE),
        ),
        Knob::dial(
            REPEAT_LABEL,
            read("knob.repeats", params.repeats * 100.0),
            along(params.repeats, REPEAT_RANGE),
        ),
    ]
}

/// The run after dial `index` was dragged to `amount`; `None` for a dial this
/// screen does not have.
pub(crate) fn turned<R: Reading>(
    trace: &Spectrum,
    index: usize,
    amount: f32,
) -> Option<Spectrum> {
    let mut params = trace.params();
    match index {
        0 => params.coverage = snapped(amount, depth_range::<R>(), DEPTH_STEP),
        1 => params.error_rate = snapped(amount, ERROR_RANGE, ERROR_STEP),
        2 => params.repeats = snapped(amount, REPEAT_RANGE, REPEAT_STEP),
        _ => return None,
    }
    Some(Spectrum::build(params))
}

/// The run after a named dial was set from `--param`.
pub(crate) fn named<R: Reading>(
    trace: &Spectrum,
    name: &str,
    value: f64,
) -> Option<Spectrum> {
    let mut params = trace.params();
    match name {
        "depth" => {
            let (low, high) = depth_range::<R>();
            params.coverage = value.clamp(low, high);
        }
        "error" => params.error_rate = value.clamp(ERROR_RANGE.0, ERROR_RANGE.1),
        "repeats" => params.repeats = value.clamp(REPEAT_RANGE.0, REPEAT_RANGE.1),
        _ => return None,
    }
    Some(Spectrum::build(params))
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

/// The run's numbers and the lists its figure repeats over — the bag a sentence
/// and the picture share.
///
/// One bag for the whole screen: a `{peak_mb}` in the sentence under the plot
/// and the label on the peak's flag are one value, written once. The figure is
/// compiled against this same bag, so the file fills the sentence's holes with
/// the numbers it also places.
pub(crate) fn facts<R: Reading>(
    trace: &Spectrum,
    window: Vec2,
    lang: Lang,
    vars: &mut Vars,
) {
    let frame = Frame::of(window, PAGE);
    scene_figure::page(&frame, vars);
    // The closing line sits on the baseline every other screen's last line
    // sits on, so the whole set reads as one book. This template keeps no
    // footer band, so that baseline is not one of the page's slots.
    scene_figure::num(vars, "closing", frame.foot.closing);

    bag::<R>(trace, lang, vars);

    // 一列一根柱：交这一列的计数就是全部，柱高是它的对数（图算），在不在
    // 钟里是 `$i` 与峰位两个倍数比一下（也是图算，§182）。
    let columns = trace.columns();
    let hits: Vec<f32> = (0..columns)
        .map(|column| trace.bins().get(column).copied().unwrap_or(0) as f32)
        .collect();
    vars.insert("bar_hits".to_owned(), Var::Nums(hits));

    vars.insert("copy".to_owned(), Var::Record(copy::table(DIR, lang)));
}

/// The run's numbers alone: the bag a sentence reads, without the page, the
/// copy table or the bars.
fn bag<R: Reading>(trace: &Spectrum, lang: Lang, vars: &mut Vars) {
    let columns = trace.columns();
    let tallest = trace.bins()[..columns].iter().copied().max().unwrap_or(1);
    let case = R::plot_case(trace.has_double_depth());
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
    scene_figure::num(vars, "columns", columns as f64);
    scene_figure::num(vars, "tallest", tallest as f64);
    scene_figure::num(vars, "ticks", (columns / 10) as f64);
    flags::<R>(trace, lang, vars);
}
