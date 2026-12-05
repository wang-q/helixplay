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
use helixsvg::Anchor;

use crate::cli::Options;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{
    BuildCtx, Category, Demo, Driver, Knob, Meta, Phase, Scene, ViewMarker,
};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// A histogram that fills the canvas, with its closing sentence on the frame.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Spectrum,
    name: Phrase::new("k-mer 频谱", "k-mer spectrum"),
    subtitle: Phrase::new("两个拷贝 · 四段", "two copies · four stretches"),
    tagline: Phrase::new(
        "第二份拷贝让图上多出两段，可除的仍然只有一座峰",
        "A second copy adds two stretches; only one bell is still divisible",
    ),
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
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3, HANDOUT_4],
};

const HANDOUT_1: Phrase = Phrase::new(
    "上一节的细菌基因组只有一份拷贝。真核生物不同：两条同源染色体并不完全相同，约百分之一的位点存在差异，图上因此多出两段，读法也多一条。",
    "The bacterial genome on the previous screen was single-copy. A eukaryote differs: its two homologues are not identical, roughly one site in a hundred differs, and two more segments appear on the curve.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "同样的做法在真核生物上仍会出错：总出现次数除以平均覆盖度。测序错误使大量 k-mer 只出现一两次，把均值拉到 18，而峰位在 29，据此得到的基因组偏大六成六。",
    "The same method still goes wrong on a eukaryote: total counts over mean coverage. Errors leave many k-mers seen once or twice, pulling the mean to 18 while the peak sits at 29, which inflates the genome by about 66%.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "三个位置各说明一件事：次数减半处为杂合位点，该 k-mer 只覆盖一个拷贝；次数翻倍处为重复序列，同一个 k-mer 在两个拷贝中各计一次；只有全深峰对应的才是可用于估计的覆盖度。",
    "Three positions, three facts: half depth marks a heterozygous site covered on one copy only, double depth marks a repeat counted once per copy, and only the full-depth peak gives a coverage you can divide by.",
);
const HANDOUT_4: Phrase = Phrase::new(
    "控制条右端三个滑块为深度、错误率与重复。深度由 10 增至 45，峰右移，错误堆同时增高（与 e*l*k 成正比），估计值只在几个百分点内变动。",
    "The sliders are depth, error rate and repeat. Depth from 10 to 45 moves the peak right and raises the error heap in proportion to e*l*k, while the estimate moves by a few percent.",
);

/// Names for the four stretches of the plot.
const ERRORS: Phrase = Phrase::new("错误", "errors");
const HETERO: Phrase = Phrase::new("杂合", "heterozygous");
const HOMO: Phrase = Phrase::new("纯合", "homozygous");
const REPEATS: Phrase = Phrase::new("重复", "repeats");
/// With one copy there is no heterozygous band: whatever sits between the
/// trough and the tail is the genome itself.
const GENOME: Phrase = Phrase::new("基因组", "genome");

/// Mark labels on the count axis.
const HALF_MARK: Phrase = Phrase::new("半深", "half");
const FULL_MARK: Phrase = Phrase::new("全深", "full");
const DOUBLE_MARK: Phrase = Phrase::new("双深", "double");
/// Where the error pile runs out. The haploid reading marks this instead of
/// half depth: it is the one cut the reader has to make.
const TROUGH_MARK: Phrase = Phrase::new("谷", "trough");

/// Guess labels.
const MEAN: Phrase = Phrase::new("平均", "mean");
const TALLEST: Phrase = Phrase::new("最高柱", "tallest");
const PEAK: Phrase = Phrase::new("峰位", "peak");

/// Statistics panel labels.
const KINDS: Phrase = Phrase::new("种类", "distinct");
const INSTANCES: Phrase = Phrase::new("出现", "occurrences");
const PEAK_AT: Phrase = Phrase::new("峰位", "peak at");
const ESTIMATE: Phrase = Phrase::new("估计", "size");

/// Name of the vertical axis. The horizontal one is named by its numbers.
const AXIS_Y: Phrase = Phrase::new("种数（对数）", "distinct k-mers (log)");

/// Bar knob: the sequencing depth.
const DEPTH_LABEL: Phrase = Phrase::new("深度", "depth");

/// Bar knob: the per-base error rate.
const ERROR_LABEL: Phrase = Phrase::new("错误率", "error");

/// Bar knob: the fraction of the genome in repeats.
const REPEAT_LABEL: Phrase = Phrase::new("重复", "repeats");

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
    layout: SpectrumLayout,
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
            layout: SpectrumLayout::default(),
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

    fn stats(&self, _tick: usize, lang: Lang) -> Vec<String> {
        let trace = &self.trace;
        vec![
            format!("k {}", trace.params().k),
            format!("{} {}", KINDS.get(lang), compact(trace.kinds())),
            format!("{} {}", INSTANCES.get(lang), compact(trace.instances())),
            format!("{} {}", PEAK_AT.get(lang), trace.peak()),
            // The answer is on the glass from the first frame: nothing here is
            // being held back for a later tick, because there is no later tick.
            format!(
                "{} {:.1} Mb",
                ESTIMATE.get(lang),
                trace.genome(Guess::Peak) / 1e6
            ),
        ]
    }

    /// The plot in one line: which stretch is which, left to right.
    ///
    /// With no cursor to walk the columns, this line is where the stretches get
    /// their names — the old scan said "杂合" as it passed, and a static figure
    /// has to say it once for the whole screen. It is built from the run, so
    /// dragging repeats to zero drops the last name instead of pointing at an
    /// empty stretch.
    fn narration(&self, _tick: usize, lang: Lang) -> String {
        legend(&self.trace, self.reading, lang)
    }

    fn example_name(&self, lang: Lang) -> String {
        match self.reading {
            Reading::Haploid => match lang {
                Lang::Zh => "大肠杆菌 · 4.6 Mb".to_owned(),
                Lang::En => "E. coli · 4.6 Mb".to_owned(),
            },
            Reading::Diploid => match lang {
                Lang::Zh => self.example().zh.to_owned(),
                Lang::En => self.example().en.to_owned(),
            },
        }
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

    fn build(&mut self, ctx: &mut BuildCtx) {
        let columns = self.trace.columns();
        let tallest = self.trace.bins()[..columns]
            .iter()
            .copied()
            .max()
            .unwrap_or(1);
        self.layout =
            SpectrumLayout::compute(&Frame::of(ctx.window, PAGE), columns, tallest);
        render(ctx, &self.trace, self.layout);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// The whole plot in the order it is read: which stretch is which.
///
/// The scan used to say one zone at a time as the cursor passed; a still figure
/// says all of them once. The line is built from the run, so it stays true as
/// the dials move: the haploid reading has no heterozygous stretch to name, and
/// a genome with nothing at double depth has no repeats — the last name is
/// dropped instead of pointing at an empty run of columns.
fn legend(trace: &Spectrum, reading: Reading, lang: Lang) -> String {
    let mut parts = vec![ERRORS.get(lang).to_owned()];
    match reading {
        // One copy: no heterozygote, and the middle stretch is simply the
        // genome itself.
        Reading::Haploid => parts.push(stretch(GENOME, FULL_MARK, lang)),
        Reading::Diploid => {
            parts.push(stretch(HETERO, HALF_MARK, lang));
            parts.push(stretch(HOMO, FULL_MARK, lang));
        }
    }
    let repeats = trace.has_double_depth();
    if repeats {
        parts.push(stretch(REPEATS, DOUBLE_MARK, lang));
    }
    let count = match (parts.len(), lang) {
        (2, Lang::Zh) => "两段",
        (3, Lang::Zh) => "三段",
        (_, Lang::Zh) => "四段",
        (2, Lang::En) => "two stretches",
        (3, Lang::En) => "three stretches",
        (_, Lang::En) => "four stretches",
    };
    let tail = match (reading, repeats, lang) {
        (Reading::Haploid, _, Lang::Zh) => {
            format!("——谷在 {}，左边全扔", trace.valley())
        }
        (Reading::Haploid, _, Lang::En) => {
            format!(" — the trough is at {}, the left goes", trace.valley())
        }
        (_, false, Lang::Zh) => "——这份没有重复，双深位置空着".to_owned(),
        (_, false, Lang::En) => " — nothing at double depth, so no repeats".to_owned(),
        (_, true, Lang::Zh) => "——只有纯合那座能除".to_owned(),
        (_, true, Lang::En) => " — only the homozygous one divides".to_owned(),
    };
    let colon = match lang {
        Lang::Zh => "：",
        Lang::En => ": ",
    };
    format!("{count}{colon}{}{tail}", parts.join(" · "))
}

/// A stretch of the plot, named twice: what it is and where it sits.
///
/// "杂合（半深）" is the whole point of the plot in two words — the biology on
/// the left, the count on the right — and the parentheses keep the two levels
/// apart without a second row of labels.
fn stretch(zone: Phrase, depth: Phrase, lang: Lang) -> String {
    match lang {
        Lang::Zh => format!("{}（{}）", zone.get(lang), depth.get(lang)),
        Lang::En => format!("{} ({})", zone.get(lang), depth.get(lang)),
    }
}

fn closing_line(trace: &Spectrum, lang: Lang, reading: Reading) -> &'static str {
    if reading == Reading::Haploid {
        return match lang {
            Lang::Zh => "扔掉错误堆，总数除以全深峰",
            Lang::En => "error pile dropped, total divided by the full-depth bell",
        };
    }
    if trace.has_double_depth() {
        match lang {
            Lang::Zh => "扣掉错误、按全深峰除；双深那座说明有重复",
            Lang::En => {
                "errors cut, divided by the full-depth bell; the double bell means repeats"
            }
        }
    } else {
        match lang {
            Lang::Zh => "扣掉错误、按全深峰除；没有双深峰，也就没有重复",
            Lang::En => {
                "errors cut, divided by the full-depth bell; no double bell, no repeats"
            }
        }
    }
}

/// Counts written short enough for a statistics line.
fn compact(value: u64) -> String {
    if value >= 1_000_000 {
        format!("{:.1}M", value as f64 / 1e6)
    } else if value >= 1_000 {
        format!("{:.0}k", value as f64 / 1e3)
    } else {
        value.to_string()
    }
}

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

/// Room left of the plot for the count axis.
const AXIS_GUTTER: f32 = 96.0;

/// Room below the axis for the column numbers, before the closing sentence.
const FOOT_GUTTER: f32 = 62.0;

/// Room above the plot for the two rows of labels.
const HEAD_GUTTER: f32 = 52.0;

/// Extra room so the label rows clear the statistics panel in the top-right
/// corner. The panel is drawn over the scene, so a label that runs under it is
/// not dimmed but gone — and the labels are two lines high, right where the
/// panel ends.
const PANEL_CLEARANCE: f32 = 58.0;

/// Least horizontal room between two labels of the same row, in pixels. The
/// marks are two characters, the guesses carry a name and a figure in Mb.
const MARK_GAP: f32 = 36.0;
const GUESS_GAP: f32 = 82.0;

/// Size of a label over the plot.
const LABEL_SIZE: f32 = 12.5;
/// Size of the closing sentence.
const READOUT_SIZE: f32 = 15.0;

/// Depth of the bars. `Gizmos` are drawn *before* the sprites whatever their
/// z, so every line in this scene ends up behind the bell and shows only the
/// part above a column's bar. That is the look the marks want — see `sync`.
const BAR_Z: f32 = 0.4;

/// Geometry of the histogram.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpectrumLayout {
    /// Left edge of the first column.
    pub left: f32,
    /// Width of one column.
    pub column: f32,
    /// Width of a bar inside its column.
    pub bar: f32,
    /// Y of the axis.
    pub base: f32,
    /// Height of the plot area.
    pub height: f32,
    /// Highest power of ten drawn, as a grid line.
    pub top_power: u32,
    /// Y of the closing sentence.
    pub readout_y: f32,
}

impl Default for SpectrumLayout {
    fn default() -> Self {
        Self::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE), 60, 1_000_000)
    }
}

impl SpectrumLayout {
    /// Fits `columns` columns into the canvas, scaled so the tallest bar of
    /// `tallest` k-mers reaches the top grid line.
    ///
    /// The closing sentence is the frame's third footer line, so the axis —
    /// and the numbers under it — has to stop above it. That costs this screen
    /// about eighty pixels of plot height compared with the `-188` the base
    /// used to sit at, and it is what makes its last line line up with every
    /// other screen's.
    pub fn compute(frame: &Frame, columns: usize, tallest: u64) -> Self {
        let canvas = frame.main;
        let left = canvas.min.x + AXIS_GUTTER + 20.0;
        let right = canvas.max.x - 120.0;
        let width = (right - left).max(200.0);
        let base = frame.foot.closing + FOOT_GUTTER;
        // The two label rows are the topmost thing this scene draws, and the
        // statistics panel hangs over the same corner: without the clearance
        // the right-hand label is printed under the glass and disappears.
        let top = frame.head - HEAD_GUTTER - PANEL_CLEARANCE;
        let height = (top - base).max(160.0);
        let column = width / columns.max(1) as f32;
        let top_power = (tallest as f32 + 1.0).log10().ceil().max(2.0) as u32;
        Self {
            left,
            column,
            bar: (column * 0.74).max(2.5),
            base,
            height,
            top_power,
            readout_y: frame.foot.closing,
        }
    }

    /// Right edge of the last column.
    pub fn right(&self, columns: usize) -> f32 {
        self.left + self.column * columns as f32
    }

    /// Centre X of the column holding k-mers seen `count` times.
    pub fn column_x(&self, count: usize) -> f32 {
        self.left + self.column * (count as f32 - 0.5)
    }

    /// Fraction of the plot's height a bar of `kinds` reaches, on a log scale.
    pub fn bar_ratio(&self, kinds: u64) -> f32 {
        let top = self.top_power as f32 + 1.0;
        ((kinds as f32 + 1.0).log10() / top).clamp(0.0, 1.0)
    }

    /// Top Y of a bar of `kinds`.
    pub fn bar_top(&self, kinds: u64) -> f32 {
        self.base + self.height * self.bar_ratio(kinds)
    }

    /// Y of the grid line for `power` of ten.
    pub fn grid_y(&self, power: u32) -> f32 {
        let top = self.top_power as f32 + 1.0;
        self.base + self.height * (power as f32 / top).clamp(0.0, 1.0)
    }
}

// ---------------------------------------------------------------------------
// Entities
// ---------------------------------------------------------------------------

/// One column's bar.
#[derive(Component)]
pub struct Bar {
    /// Column index: k-mers seen `column + 1` times.
    pub column: usize,
}

/// Every piece of text the scene repaints.
#[derive(Component)]
pub enum Part {
    /// Label above one of the three marked counts.
    Mark {
        /// 0 half depth, 1 full depth, 2 double depth.
        which: usize,
    },
    /// Label above one of the three coverage guesses.
    Guess {
        /// 0 mean, 1 tallest column, 2 peak.
        which: usize,
    },
    /// The closing sentence.
    Readout,
}

/// Label rows above the plot: marks first, guesses above them.
#[derive(Clone, Copy, PartialEq)]
enum Row {
    /// The three depths, right over the axis.
    Mark,
    /// The three estimates, one line higher.
    Guess,
}

/// Spawns the bars, the axis labels and the three slots of each row.
fn render(ctx: &mut BuildCtx, trace: &Spectrum, layout: SpectrumLayout) {
    let columns = trace.columns();
    let tick_text = (layout.column * 0.62).clamp(9.0, 13.0);

    for column in 0..columns {
        ctx.commands.spawn((
            Sprite::from_color(theme::NEUTRAL, Vec2::new(layout.bar, 1.0)),
            Transform::from_xyz(layout.column_x(column + 1), layout.base + 1.0, BAR_Z),
            Bar { column },
            ViewMarker::Spectrum,
        ));
    }

    // Numbers under every tenth column, so the axis can be read without
    // counting bars.
    for column in (9..columns).step_by(10) {
        let tick = (column + 1).to_string();
        Run::new(&tick, Face::Mono, tick_text, theme::TEXT_SECONDARY).draw(
            ctx,
            Vec2::new(layout.column_x(column + 1), layout.base - 10.0),
            Anchor::Center,
            ViewMarker::Spectrum,
        );
    }

    // Both axes name themselves: the counts run down the side, the numbers
    // under the bars say what the other direction is.
    Run::new(AXIS_Y.get(ctx.lang), Face::Ui, 13.0, theme::TEXT_DIM).draw(
        ctx,
        Vec2::new(
            layout.left - AXIS_GUTTER * 0.9,
            layout.base + layout.height + 10.0,
        ),
        Anchor::West,
        ViewMarker::Spectrum,
    );

    // Powers of ten down the left edge.
    for power in 1..=layout.top_power {
        let mark = format!("1e{power}");
        Run::new(&mark, Face::Mono, 11.0, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(
                layout.left - 10.0,
                textgfx::baseline_of_middle(layout.grid_y(power), Face::Mono, 11.0),
            ),
            Anchor::East,
            ViewMarker::Spectrum,
        );
    }

    for (row, y) in [
        (Row::Mark, layout.base + layout.height + 12.0),
        (Row::Guess, layout.base + layout.height + 34.0),
    ] {
        for which in 0..3usize {
            let part = if row == Row::Mark {
                Part::Mark { which }
            } else {
                Part::Guess { which }
            };
            Run::new("", Face::Ui, LABEL_SIZE, theme::TEXT_SECONDARY).draw(
                ctx,
                Vec2::new(0.0, textgfx::baseline_of_middle(y, Face::Ui, LABEL_SIZE)),
                Anchor::Center,
                (part, ViewMarker::Spectrum),
            );
        }
    }

    Run::new("", Face::Ui, READOUT_SIZE, theme::ACCENT).draw(
        ctx,
        Vec2::new(layout.left, layout.readout_y),
        Anchor::West,
        (Part::Readout, ViewMarker::Spectrum),
    );
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Repaints the bars, the marked counts and the readout.
///
/// No tick in the signature, and nothing held back: the labels, the rules and
/// the closing sentence are on the glass from the first frame, because on this
/// screen the figure *is* the state. What changes underneath is the run — a
/// dragged dial, `E`, a language toggle — and every branch here reads whatever
/// trace is current.
pub fn sync(
    demo: Res<Demo>,
    loc: Res<crate::loc::Loc>,
    mut bars: Query<(&Bar, &mut Sprite, &mut Transform), Without<Part>>,
    mut parts: Query<(&Part, &mut Text2d, &mut TextColor, &mut Transform), Without<Bar>>,
    mut gizmos: Gizmos,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let trace = &state.trace;
    let layout = state.layout;
    let reading = state.reading;
    let lang = loc.lang;
    let columns = trace.columns();

    for (bar, mut sprite, mut transform) in &mut bars {
        let kinds = trace.bins().get(bar.column).copied().unwrap_or(0);
        let height = (layout.bar_top(kinds) - layout.base).max(0.6);
        transform.translation.y = layout.base + height * 0.5;
        sprite.custom_size = Some(Vec2::new(layout.bar, height));
        let colour = if in_bell(bar.column + 1, trace) {
            theme::ACCENT
        } else {
            theme::GAP
        };
        if sprite.color != colour {
            sprite.color = colour;
        }
    }

    // Axis, and a grid at every power of ten. The plot is unreadable without
    // it: the tallest column is a thousand times the bell.
    gizmos.line_2d(
        Vec2::new(layout.left - 14.0, layout.base),
        Vec2::new(layout.right(columns) + 14.0, layout.base),
        theme::GAP,
    );
    for power in 1..=layout.top_power {
        let y = layout.grid_y(power);
        gizmos.line_2d(
            Vec2::new(layout.left, y),
            Vec2::new(layout.right(columns), y),
            Color::srgba(0.40, 0.46, 0.58, 0.22),
        );
    }

    // The first mark is the one that differs between the two readings: a
    // heterozygous site needs two copies to halve anything, so the haploid
    // screen marks the trough — the cut the reader has to make — instead.
    let first_mark = match reading {
        Reading::Haploid => trace.valley() as f32,
        Reading::Diploid => trace.peak() as f32 * 0.5,
    };
    let marks_at = [first_mark, trace.peak() as f32, trace.double_depth() as f32];
    let guesses_at = [
        trace.mean() as f32,
        trace.tallest() as f32,
        trace.peak() as f32,
    ];
    // At tenfold the mean and the peak are one column apart, so the two labels
    // would print on top of each other; the marks can crowd the same way when
    // the bell is narrow. Both rows are spread out before anything moves.
    let right = layout.right(columns) - 52.0;
    let mark_x = spread(
        marks_at.map(|at| inside(layout, columns, at)),
        MARK_GAP,
        right,
    );
    let guess_x = spread(
        guesses_at.map(|at| inside(layout, columns, at)),
        GUESS_GAP,
        right,
    );

    for (part, mut text, mut color, mut transform) in &mut parts {
        match *part {
            Part::Mark { which } => {
                let name = match (reading, which) {
                    (Reading::Haploid, 0) => TROUGH_MARK,
                    (_, 0) => HALF_MARK,
                    (_, 1) => FULL_MARK,
                    _ => DOUBLE_MARK,
                };
                // Double depth is only a landmark when something stands there.
                // On a genome without repeats the mark would point at an empty
                // run of columns and contradict the line above the bar.
                let wanted = if which == 2 && !trace.has_double_depth() {
                    String::new()
                } else {
                    name.get(lang).to_owned()
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                let tone = mark_tone(which);
                if color.0 != tone {
                    color.0 = tone;
                }
                let y = layout.base + layout.height + 12.0;
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    Vec2::new(
                        mark_x[which],
                        textgfx::baseline_of_middle(y, Face::Ui, LABEL_SIZE),
                    ),
                    Anchor::Center,
                    LABEL_SIZE,
                );
            }
            Part::Guess { which } => {
                let (name, guess) = match which {
                    0 => (MEAN, Guess::Mean),
                    1 => (TALLEST, Guess::Tallest),
                    _ => (PEAK, Guess::Peak),
                };
                let wanted =
                    format!("{} {:.1} Mb", name.get(lang), trace.genome(guess) / 1e6);
                if text.0 != wanted {
                    text.0 = wanted;
                }
                let tone = if which == 2 {
                    theme::ACCENT
                } else {
                    theme::MISS
                };
                if color.0 != tone {
                    color.0 = tone;
                }
                let y = layout.base + layout.height + 34.0;
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    Vec2::new(
                        guess_x[which],
                        textgfx::baseline_of_middle(y, Face::Ui, LABEL_SIZE),
                    ),
                    Anchor::Center,
                    LABEL_SIZE,
                );
            }
            Part::Readout => {
                let wanted = format!(
                    "{} · {:.1} Mb",
                    closing_line(trace, lang, reading),
                    trace.genome(Guess::Peak) / 1e6
                );
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
        }
    }

    // Two families of vertical lines, both cut off below the label rows: the
    // marks stop at 0.72 of the height, the guesses at 0.9. Gizmos sit behind
    // the bars, so what a reader actually sees is the stub above each column's
    // bar — a flag on the column, not a rule across the bell. The tallest
    // column is the one case with no room for a stub: its label sits right on
    // its top edge.
    for (which, at) in marks_at.iter().enumerate() {
        if which == 2 && !trace.has_double_depth() {
            continue;
        }
        let x = layout.column_x(*at as usize);
        let tone = mark_tone(which);
        gizmos.line_2d(
            Vec2::new(x, layout.base),
            Vec2::new(x, layout.base + layout.height * 0.72),
            dim(tone),
        );
    }
    for (which, at) in guesses_at.iter().enumerate() {
        let x = layout.column_x(at.round() as usize);
        let tone = if which == 2 {
            theme::ACCENT
        } else {
            theme::MISS
        };
        dashed(
            &mut gizmos,
            Vec2::new(x, layout.base),
            Vec2::new(x, layout.base + layout.height * 0.9),
            tone,
        );
    }
}

/// Colour of the three marks: the cut is the odd one out, the bell is warm,
/// and the double bell takes the accent.
fn mark_tone(which: usize) -> Color {
    match which {
        1 => theme::WARM,
        2 => theme::ACCENT,
        _ => theme::MISS,
    }
}

/// The three label positions of one row, pushed apart so no two overlap.
///
/// The count a label names is what it means; where it is printed is negotiable.
/// Moving right is the only direction that cannot push the row off its left
/// edge, and the caller has already kept each label clear of both ends.
fn spread(mut xs: [f32; 3], gap: f32, right: f32) -> [f32; 3] {
    let mut order = [0usize, 1, 2];
    order.sort_by(|a, b| xs[*a].total_cmp(&xs[*b]));
    let mut last = f32::NEG_INFINITY;
    for which in order {
        let wanted = xs[which].max(last + gap).min(right);
        xs[which] = wanted;
        last = wanted;
    }
    xs
}

/// X for a label over `count`, kept far enough from both edges that the text
/// it carries does not hang off the axis.
fn inside(layout: SpectrumLayout, columns: usize, count: f32) -> f32 {
    let x = layout.column_x(count.round().max(1.0) as usize);
    x.clamp(layout.left + 52.0, layout.right(columns) - 52.0)
}

/// Whether `count` falls inside one of the genome's bells rather than the error
/// pile or the long tail.
fn in_bell(count: usize, trace: &Spectrum) -> bool {
    let peak = trace.peak() as f32;
    count as f32 >= peak * 0.55 && count as f32 <= peak * 2.4
}

/// A softer version of a colour, for the mark lines under the labels.
fn dim(color: Color) -> Color {
    let srgba = color.to_srgba();
    Color::srgba(srgba.red, srgba.green, srgba.blue, 0.78)
}

/// Draws a vertical dashed line.
fn dashed(gizmos: &mut Gizmos, from: Vec2, to: Vec2, color: Color) {
    const DASH: f32 = 9.0;
    const GAP: f32 = 7.0;
    if to.y <= from.y {
        return;
    }
    let mut y = from.y;
    while y < to.y {
        let end = (y + DASH).min(to.y);
        gizmos.line_2d(Vec2::new(from.x, y), Vec2::new(from.x, end), color);
        y = end + GAP;
    }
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

    #[test]
    fn the_plot_fits_inside_the_window() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let trace = Spectrum::build(EXAMPLES[0].params);
        let columns = trace.columns();
        let layout = SpectrumLayout::compute(&frame, columns, 1_650_000);
        assert!(layout.left > frame.main.min.x);
        assert!(layout.right(columns) < frame.main.max.x);
        assert!(layout.base > frame.foot.closing);
        assert!(layout.base + layout.height < frame.head);
        // The closing sentence is the frame's third footer line, and the axis
        // with its numbers stops above it.
        assert!((layout.readout_y - frame.foot.closing).abs() < 1e-4);
        assert!(layout.readout_y < layout.base - 40.0);
    }

    /// Two labels over neighbouring columns would print on top of each other;
    /// the row is spread to the right instead.
    #[test]
    fn labels_on_one_row_never_overlap() {
        let tight = spread([100.0, 110.0, 120.0], 82.0, 400.0);
        assert_eq!(tight, [100.0, 182.0, 264.0]);
        // The right edge still wins: a crowded row may end short of its gap.
        let edged = spread([100.0, 110.0, 120.0], 82.0, 200.0);
        assert!(edged[2] <= 200.0, "{edged:?}");
        // Already apart: nothing moves.
        assert_eq!(
            spread([100.0, 300.0, 600.0], 82.0, 700.0),
            [100.0, 300.0, 600.0]
        );
    }

    #[test]
    fn the_scale_is_logarithmic() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let layout = SpectrumLayout::compute(&frame, 66, 1_650_000);
        let small = layout.bar_ratio(10);
        let large = layout.bar_ratio(1_000_000);
        assert!(large > small * 3.0, "{small} and {large}");
        assert!(layout.bar_ratio(0) < 0.01);
    }

    #[test]
    fn the_bars_sit_on_the_axis() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let layout = SpectrumLayout::compute(&frame, 66, 1_650_000);
        assert!((layout.bar_top(0) - layout.base).abs() < 1.0);
        assert!(layout.bar_top(1_650_000) <= layout.base + layout.height);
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
}
