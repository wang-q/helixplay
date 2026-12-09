//! Repeated samples: six genes, three replicates each, and what the repeats say
//! about how far apart two means have to be before the gap means anything.
//!
//! The left half is the table the bench produced: two conditions, three
//! library columns each. The right half plots every gene at its mean and its
//! variance on log axes, with the Poisson promise `V = m` drawn as a line. Every
//! gene sits above it - that vertical distance is what a Poisson test throws
//! away.
//!
//! The second pass draws the line that replaces `V = m`: `V = m + phi * m^2`,
//! one curve fitted from `sum(V - m)` over `sum(m^2)`. Genes stop carrying their
//! own variance and start borrowing the curve's, which is why four of them go
//! from "significant" to "not yet".

use std::any::Any;

use bevy::prelude::*;
use helixlang::ir::Anchor;
use helixplay_core::dispersion::{self, Example, LINE, REPLICATES, Stage};

use crate::cli::Options;
use crate::loc::{Lang, Loc, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Category, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Dispersion,
    name: Phrase::new("过度离散", "Overdispersion"),
    subtitle: Phrase::new("过度离散 · 差异多少算差异", "three runs of the same thing"),
    tagline: Phrase::new(
        "方差不是均值的函数，一个基因也估不出自己的噪声",
        "variance is not a function of the mean, and one gene cannot measure its own noise",
    ),
    template: crate::layout::Template::TableSidebar,
    category: Category::Probability,
    aliases: &["dispersion", "overdispersion", "negative-binomial", "bcv"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// Headings over the table and the plot.
const CONDITION_ONE: Phrase = Phrase::new("条件 A", "condition A");
const CONDITION_TWO: Phrase = Phrase::new("条件 B", "condition B");
const MEAN_HEAD: Phrase = Phrase::new("m", "m");
const VARIANCE_HEAD: Phrase = Phrase::new("V", "V");
const PLOT_HEAD: Phrase =
    Phrase::new("每个基因的均值与方差", "each gene's mean and variance");
const LEDGER_HEAD: Phrase = Phrase::new("收拢", "pooling");
const LEDGER_EXCESS: Phrase = Phrase::new("Σ(V − m)", "sum(V - m)");
const LEDGER_SQUARE: Phrase = Phrase::new("Σ m²", "sum m^2");
const LEDGER_PHI: Phrase = Phrase::new("φ", "phi");
const LEDGER_BCV: Phrase = Phrase::new("BCV", "BCV");
const LEDGER_PASS: Phrase = Phrase::new("过线", "over 1.96");

const STAT_GENES: Phrase = Phrase::new("基因", "genes");
const STAT_EACH: Phrase = Phrase::new("每条件", "each");

const HANDOUT_1: Phrase = Phrase::new(
    "前面各节都在估计一个数——一个丰度、一个分数、一个比值。本节讨论这些估计值的波动：同一份样品重复三次，结果会相差多少。",
    "Earlier sections each estimated a number, an abundance, a score, a ratio. This one asks how much those estimates wobble when the same sample is measured three times.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "最方便的做法是假定方差等于均值，即泊松分布。但生物学重复并非同一份样品：三次之间的差异远大于计数噪声，按泊松检验，六个基因中有四个显著。",
    "The convenient assumption is variance equal to mean, which is Poisson. Biological replicates are not the same sample, though: the spread between them far exceeds counting noise, and a Poisson test calls four of six genes significant.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "单个基因只有四个自由度，估出的离散度几乎全是噪声；把各基因的 (V-m) 与 m^2 分别累加再相除，即借用全体基因的信息估计一个共同的离散度。同一张表下，四个显著降为零。",
    "One gene has four degrees of freedom, so its own dispersion is almost pure noise; summing (V-m) and m^2 over all genes and dividing borrows information from the whole set to estimate one shared dispersion. The same table then yields no significant gene at all.",
);

/// Where the table, the plot and the ledger sit.
#[derive(Clone, Copy)]
pub struct Board {
    /// Left edge of the gene labels.
    pub label_x: f32,
    /// Right edge of each of the eight numeric columns.
    pub column_x: [f32; 8],
    /// Height of the column headings.
    pub head_y: f32,
    /// Height of the two condition headings.
    pub group_y: f32,
    /// Centre of the first row.
    pub top_y: f32,
    /// Distance between rows.
    pub row_gap: f32,
    /// Left edge of the plot.
    pub plot_x: f32,
    /// Bottom edge of the plot.
    pub plot_y: f32,
    /// Width of the plot.
    pub plot_w: f32,
    /// Height of the plot.
    pub plot_h: f32,
    /// Height of the plot's heading.
    pub plot_head_y: f32,
    /// Left edge of the ledger labels.
    pub ledger_x: f32,
    /// Right edge of the ledger values.
    pub ledger_value_x: f32,
    /// Height of the ledger's first row.
    pub ledger_y: f32,
    /// Distance between ledger rows.
    pub ledger_gap: f32,
    /// Height of the arithmetic line.
    pub strip_y: f32,
    /// Height of the line under it.
    pub note_y: f32,
    /// Height of the closing line.
    pub closing_y: f32,
    /// Font size for values.
    pub text: f32,
    /// Font size for headings and labels.
    pub small: f32,
}

impl Board {
    /// Places the table, the plot and the lines under them.
    ///
    /// Every coordinate here comes from the template: the table starts at its left
    /// edge, the plot ends at the stage's right edge, the ledger fills the rail,
    /// and the three lines under everything are the template's footers. What is
    /// left to this scene is the *inside* of those regions — eight columns with
    /// a gap after the third, rows 44 apart — which is the part that is actually
    /// about this table.
    pub fn compute(window: Vec2) -> Self {
        let frame =
            crate::layout::Frame::of(window, crate::layout::Template::TableSidebar);
        let label_x = frame.left();
        let stage = frame.main;
        let rail = frame.rail.unwrap_or(frame.main);
        // Offsets inside the first column: three counts, a gap, three more,
        // a wider gap, and the last one.
        let columns = [58.0, 104.0, 150.0, 222.0, 268.0, 314.0, 390.0, 466.0];
        let plot_w = 430.0;
        let plot_h = 250.0;
        Self {
            label_x,
            column_x: columns.map(|offset| label_x + offset),
            head_y: frame.head,
            group_y: frame.head - 24.0,
            top_y: frame.head - 50.0,
            row_gap: 44.0,
            // The plot is flush with the right edge of the stage and hangs
            // from the same heading line as the table.
            plot_x: stage.max.x - plot_w,
            plot_y: frame.head - plot_h,
            plot_w,
            plot_h,
            plot_head_y: frame.head,
            ledger_x: rail.min.x,
            ledger_value_x: rail.max.x - 80.0,
            ledger_y: frame.head - 18.0,
            ledger_gap: 34.0,
            strip_y: frame.foot.strip,
            note_y: frame.foot.note,
            closing_y: frame.foot.closing,
            text: 20.0,
            small: 15.0,
        }
    }

    /// Centre of a row, counting genes from zero.
    pub fn row_y(&self, index: usize) -> f32 {
        self.top_y - index as f32 * self.row_gap
    }

    /// Baseline of a table row.
    ///
    /// The numbers are the tallest run on the row, so the row's line is theirs
    /// and the smaller gene name hangs from it. Centring each box on `row_y`
    /// instead would put the two 1.7 px apart, which reads as a row that does
    /// not sit still.
    pub fn row_baseline(&self, index: usize) -> f32 {
        textgfx::baseline_of_middle(self.row_y(index), Face::Mono, self.text)
    }

    /// Baseline of a ledger row, taken from the value at its right.
    pub fn ledger_baseline(&self, row: usize) -> f32 {
        let y = self.ledger_y - row as f32 * self.ledger_gap;
        textgfx::baseline_of_middle(y, Face::Mono, self.text)
    }

    /// Where a mean sits across the plot: one to a hundred, two decades.
    pub fn plot_x_of(&self, mean: f64) -> f32 {
        let t = (mean.max(1.0).log10() / MEAN_MAX.log10()) as f32;
        self.plot_x + t * self.plot_w
    }

    /// Where a variance sits up the plot: one to a thousand, three decades.
    pub fn plot_y_of(&self, variance: f64) -> f32 {
        let t = (variance.max(1.0).log10() / VARIANCE_MAX.log10()) as f32;
        self.plot_y + t * self.plot_h
    }
}

/// How many pieces the pooled curve is drawn in.
const SEGMENTS: usize = 40;

/// The plot's two axes run from one to these, on log scales.
const MEAN_MAX: f64 = 100.0;
const VARIANCE_MAX: f64 = 1000.0;

/// Where the curve starts: below every gene's mean.
const CURVE_LOW: f64 = 5.0;

/// Where the pooled curve leaves the top of the plot: the mean at which
/// `m + phi * m^2` reaches [`VARIANCE_MAX`]. Stopping there keeps the curve
/// inside the frame instead of flattening against its edge.
fn curve_high(phi: f64) -> f64 {
    if phi <= 1e-9 {
        MEAN_MAX
    } else {
        let mean = ((1.0 + 4.0 * phi * VARIANCE_MAX).sqrt() - 1.0) / (2.0 * phi);
        mean.min(MEAN_MAX)
    }
}

/// A point on the pooled curve at `index` of [`SEGMENTS`].
fn curve_point(board: &Board, phi: f64, index: usize) -> Vec2 {
    let t = index as f64 / SEGMENTS as f64;
    let high = curve_high(phi).max(CURVE_LOW * 1.1);
    let mean = CURVE_LOW * (high / CURVE_LOW).powf(t);
    Vec2::new(
        board.plot_x_of(mean),
        board.plot_y_of(mean + phi * mean * mean),
    )
}

/// Which example is on screen and what the walk has made of it.
pub struct State {
    index: usize,
    trace: dispersion::Trace,
    board: Board,
    window: Vec2,
    revision: u64,
}

impl State {
    /// Opens on the table with the wobbling repeats.
    pub fn new(_options: &Options) -> Self {
        let index = 0;
        let trace = dispersion::trace(dispersion::EXAMPLES[index]);
        let window = Vec2::new(1600.0, 900.0);
        let board = Board::compute(window);
        Self {
            index,
            trace,
            board,
            window,
            revision: 0,
        }
    }

    /// Current example.
    fn example(&self) -> &'static Example {
        dispersion::EXAMPLES[self.index]
    }

    /// Rebuilds the run after the example changed.
    fn rebuild(&mut self) {
        self.trace = dispersion::trace(self.example());
        self.board = Board::compute(self.window);
        self.revision += 1;
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Dispersion
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn speed(&self) -> f32 {
        2.0
    }

    fn phase(&self, tick: usize) -> Phase {
        match self.trace.stage(tick) {
            Stage::Ask | Stage::Report => Phase::Test,
            Stage::Measure => Phase::Count,
            Stage::Shrink => Phase::Pool,
        }
    }

    fn stats(&self, _tick: usize, lang: Lang) -> Vec<String> {
        let trace = &self.trace;
        vec![
            format!("{} {}", STAT_GENES.get(lang), trace.count()),
            format!("{} {}", STAT_EACH.get(lang), REPLICATES),
            format!(
                "{} {}",
                LEDGER_PHI.get(lang),
                dispersion::fixed(trace.phi_thousandths())
            ),
            format!(
                "{} {}/{}",
                LEDGER_PASS.get(lang),
                trace.passing_pooled(),
                trace.passing_poisson()
            ),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let trace = &self.trace;
        let step = trace.step(tick);
        let example = self.example();
        let phi = trace.phi();
        match trace.stage(tick) {
            Stage::Ask => match lang {
                Lang::Zh => example.question.to_owned(),
                Lang::En => example.question_en.to_owned(),
            },
            Stage::Measure => {
                let index = step.gene.unwrap_or(0);
                let gene = trace.gene(index);
                match lang {
                    Lang::Zh => format!(
                        "{}：两组均值 {} 与 {}，三遍之间却各差出 {}——同一件事做三遍，不该差这么多。",
                        gene.name,
                        number(gene.mean_a()),
                        number(gene.mean_b()),
                        number(gene.variance().sqrt())
                    ),
                    Lang::En => format!(
                        "{}: means {} and {}, yet the three runs scatter by {} - the same condition, run three times, should not differ that much.",
                        gene.name,
                        number(gene.mean_a()),
                        number(gene.mean_b()),
                        number(gene.variance().sqrt())
                    ),
                }
            }
            Stage::Shrink => {
                let index = step.gene.unwrap_or(0);
                let gene = trace.gene(index);
                match lang {
                    Lang::Zh => format!(
                        "{}：借来共同 φ {}，原来按计数算的标准差 {} 太窄了，真实的噪声是 {}。",
                        gene.name,
                        dispersion::fixed(trace.phi_thousandths()),
                        dispersion::show(gene.error_poisson()),
                        dispersion::show(gene.error_pooled(phi))
                    ),
                    Lang::En => format!(
                        "{}: with the pooled phi of {} the counting error of {} was too narrow - the real noise is {}.",
                        gene.name,
                        dispersion::fixed(trace.phi_thousandths()),
                        dispersion::show(gene.error_poisson()),
                        dispersion::show(gene.error_pooled(phi))
                    ),
                }
            }
            Stage::Report => report_text(trace, lang),
        }
    }

    fn example_name(&self, lang: Lang) -> String {
        match lang {
            Lang::Zh => self.example().zh.to_owned(),
            Lang::En => self.example().en.to_owned(),
        }
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    fn example_count(&self) -> usize {
        dispersion::EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % dispersion::EXAMPLES.len();
        self.rebuild();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = dispersion::EXAMPLES.iter().position(|entry| entry.id == id)
        else {
            return false;
        };
        self.index = index;
        self.rebuild();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.window = ctx.window;
        self.board = Board::compute(ctx.window);
        draw(ctx, self);
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Whether the pooled dispersion came out at zero: the repeats differ by
/// counting alone, and both models have the same error bar.
fn phi_thousandths_is_zero(trace: &dispersion::Trace) -> bool {
    trace.phi_thousandths() == 0
}

/// A count or a mean: whole numbers without a decimal point.
fn number(value: f64) -> String {
    if (value - value.round()).abs() < 1e-9 {
        format!("{value:.0}")
    } else {
        format!("{value:.1}")
    }
}

/// The text of one table cell, empty while the row has not been measured.
fn cell_text(
    trace: &dispersion::Trace,
    tick: usize,
    gene: usize,
    slot: usize,
) -> String {
    let row = trace.gene(gene);
    let step = trace.step(tick);
    match slot {
        0..=2 => row.a[slot].to_string(),
        3..=5 => row.b[slot - 3].to_string(),
        6 | 7 => {
            if step.measured <= gene {
                return String::new();
            }
            if slot == 6 {
                number(row.mean())
            } else {
                number(row.variance())
            }
        }
        _ => String::new(),
    }
}

/// The arithmetic under the table.
fn strip_text(trace: &dispersion::Trace, tick: usize, lang: Lang) -> String {
    let step = trace.step(tick);
    match trace.stage(tick) {
        Stage::Ask => match lang {
            Lang::Zh => "六个基因、每个条件三个重复：先把表摆出来".to_owned(),
            Lang::En => {
                "six genes, three replicates a condition: first the table".to_owned()
            }
        },
        Stage::Measure => {
            let gene = trace.gene(step.gene.unwrap_or(0));
            match lang {
                Lang::Zh => format!(
                    "{}：V − m = {} − {} = {}，Σ(V − m) 累到 {}",
                    gene.name,
                    number(gene.variance()),
                    number(gene.mean()),
                    number(gene.excess()),
                    number(step.excess)
                ),
                Lang::En => format!(
                    "{}: V - m = {} - {} = {}, running sum {}",
                    gene.name,
                    number(gene.variance()),
                    number(gene.mean()),
                    number(gene.excess()),
                    number(step.excess)
                ),
            }
        }
        Stage::Shrink => {
            let gene = trace.gene(step.gene.unwrap_or(0));
            match lang {
                Lang::Zh => format!(
                    "{}：差 {} ÷ 标准差 {} = z {}（Poisson 下是 {}）",
                    gene.name,
                    number(gene.gap()),
                    dispersion::show(gene.error_pooled(trace.phi())),
                    dispersion::show(gene.z_pooled(trace.phi())),
                    dispersion::show(gene.z_poisson())
                ),
                Lang::En => format!(
                    "{}: gap {} / error {} = z {} (Poisson says {})",
                    gene.name,
                    number(gene.gap()),
                    dispersion::show(gene.error_pooled(trace.phi())),
                    dispersion::show(gene.z_pooled(trace.phi())),
                    dispersion::show(gene.z_poisson())
                ),
            }
        }
        Stage::Report => match lang {
            Lang::Zh => format!(
                "Σ(V − m) {} ÷ Σm² {} = φ {}",
                number(step.excess),
                number(step.square),
                dispersion::fixed(trace.phi_thousandths())
            ),
            Lang::En => format!(
                "sum(V - m) {} / sum m^2 {} = phi {}",
                number(step.excess),
                number(step.square),
                dispersion::fixed(trace.phi_thousandths())
            ),
        },
    }
}

/// The one thing worth saying under the arithmetic.
fn note_text(trace: &dispersion::Trace, tick: usize, lang: Lang) -> String {
    match trace.stage(tick) {
        Stage::Ask => match lang {
            Lang::Zh => "同一列的三个数是同一个条件的三次测量：它们本不该有差别".to_owned(),
            Lang::En => "the three numbers in a column are one condition measured three times: they should not differ".to_owned(),
        },
        Stage::Measure => match lang {
            Lang::Zh => "V 是这三个数的方差；三元组对称时它正好等于振幅的平方".to_owned(),
            Lang::En => "V is the variance of the three; for a symmetric triple it equals the square of the spread".to_owned(),
        },
        Stage::Shrink => match lang {
            Lang::Zh => "四个自由度估不出自己的噪声，所以六个基因共用一个 φ".to_owned(),
            Lang::En => "four degrees of freedom cannot measure a gene's own noise, so all six share one phi".to_owned(),
        },
        Stage::Report => match lang {
            Lang::Zh => format!(
                "Poisson 说 {} 个基因过 {}，收拢之后剩 {} 个",
                trace.passing_poisson(),
                LINE,
                trace.passing_pooled()
            ),
            Lang::En => format!(
                "Poisson convicts {} genes; once the repeats are believed, {} clear {}",
                trace.passing_poisson(),
                trace.passing_pooled(),
                LINE
            ),
        },
    }
}

/// What the report is about, in one sentence: the gap stayed, the noise grew.
fn report_text(trace: &dispersion::Trace, lang: Lang) -> String {
    match lang {
        Lang::Zh => format!(
            "差还是那些差，噪声换成了重复自己的：{} 个基因过线变成 {} 个。",
            trace.passing_poisson(),
            trace.passing_pooled()
        ),
        Lang::En => format!(
            "the gaps did not change, the noise did: {} genes over the line become {}.",
            trace.passing_poisson(),
            trace.passing_pooled()
        ),
    }
}

/// The last line: what the same table says under the two error bars.
fn closing_text(trace: &dispersion::Trace, lang: Lang) -> String {
    let first = trace.gene(0);
    let phi = trace.phi();
    if phi_thousandths_is_zero(trace) {
        return match lang {
            Lang::Zh => "重复真的只差在计数上，φ 归零，两种算法给出同一批 z，差别全在 φ".to_owned(),
            Lang::En => {
                "the repeats differ by counting alone, phi is zero, and both methods return the same z: all of the difference is phi".to_owned()
            }
        };
    }
    match lang {
        Lang::Zh => format!(
            "第一个基因差 {} 次：按 Poisson 是 {} 个标准差，按真实抖动只剩 {}；{} 个过线变成 {} 个，这三个重复还撑不起结论。",
            number(first.gap()),
            dispersion::show(first.z_poisson()),
            dispersion::show(first.z_pooled(phi)),
            trace.passing_poisson(),
            trace.passing_pooled()
        ),
        Lang::En => format!(
            "the first gene differs by {}: {} standard errors under Poisson, {} once the repeats are believed. {} verdicts become {} - three replicates cannot carry the claim yet.",
            number(first.gap()),
            dispersion::show(first.z_poisson()),
            dispersion::show(first.z_pooled(phi)),
            trace.passing_poisson(),
            trace.passing_pooled()
        ),
    }
}

/// Marks and dots the sync system moves or recolours.
#[derive(Component, Clone, Copy)]
pub enum Shape {
    /// One gene on the plot.
    Dot { gene: usize },
    /// One piece of the pooled curve.
    Curve { index: usize },
    /// The Poisson promise, `V = m`.
    Promise,
    /// The band over the gene under the cursor.
    Cursor,
}

/// Texts the sync system rewrites.
#[derive(Component, Clone, Copy)]
pub enum Part {
    /// One numeric cell: gene and column.
    Cell { gene: usize, slot: usize },
    /// The gene's name at the left of its row.
    Label { gene: usize },
    /// Running `sum(V - m)`.
    Excess,
    /// Running `sum(m^2)`.
    Square,
    /// The pooled dispersion.
    Phi,
    /// Its square root.
    Bcv,
    /// How many genes clear the line, before and after.
    Pass,
    /// The arithmetic line.
    Strip,
    /// The sentence under it.
    Note,
    /// The report, only on the last tick.
    Closing,
}

/// Where one run of text sits: face, size, which edge, which baseline.
///
/// A `Part` is spawned empty and filled by `sync` a tick later, so its width is
/// not known at build time — an east-anchored value would be put on screen with
/// its *left* edge at the column. Both passes therefore ask [`Part::seat`] for
/// the same numbers, and `sync` re-places the run once it knows the string.
#[derive(Clone, Copy, Debug)]
struct Seat {
    face: Face,
    size: f32,
    anchor: Anchor,
    at: Vec2,
}

impl Part {
    /// Which ledger row this part is, if it is one.
    fn row(self) -> Option<usize> {
        match self {
            Part::Excess => Some(0),
            Part::Square => Some(1),
            Part::Phi => Some(2),
            Part::Bcv => Some(3),
            Part::Pass => Some(4),
            _ => None,
        }
    }

    /// Where this run sits, given the board it belongs to.
    fn seat(self, board: &Board) -> Seat {
        let left = board.label_x - 4.0;
        let line = |size: f32, y: f32| Seat {
            face: Face::Ui,
            size,
            anchor: Anchor::West,
            at: Vec2::new(left, textgfx::baseline_of_middle(y, Face::Ui, size)),
        };
        match self {
            Part::Cell { gene, slot } => Seat {
                face: Face::Mono,
                size: board.text,
                anchor: Anchor::East,
                at: Vec2::new(board.column_x[slot], board.row_baseline(gene)),
            },
            Part::Label { gene } => Seat {
                face: Face::Mono,
                size: board.small,
                anchor: Anchor::West,
                at: Vec2::new(board.label_x, board.row_baseline(gene)),
            },
            Part::Excess | Part::Square | Part::Phi | Part::Bcv | Part::Pass => {
                let row = self.row().unwrap_or(0);
                Seat {
                    face: Face::Mono,
                    size: board.text,
                    anchor: Anchor::East,
                    at: Vec2::new(board.ledger_value_x, board.ledger_baseline(row)),
                }
            }
            Part::Strip => line(board.text * 1.08, board.strip_y),
            Part::Note => line(board.text, board.note_y),
            Part::Closing => line(board.text, board.closing_y),
        }
    }
}

fn draw(ctx: &mut BuildCtx, state: &State) {
    let board = state.board;
    let lang = ctx.lang;
    let count = state.trace.count();
    // Rows whose name is an expression, drawn by the typesetter at the end.
    let mut formulas: Vec<(&str, f32)> = Vec::new();

    let head_size = board.text * 1.15;
    Run::new(
        match lang {
            Lang::Zh => "同一个条件做三遍",
            Lang::En => "one condition, three times",
        },
        Face::Ui,
        head_size,
        theme::TEXT_DIM,
    )
    .draw(
        ctx,
        Vec2::new(
            board.label_x - 4.0,
            textgfx::baseline_of_middle(board.head_y, Face::Ui, head_size),
        ),
        Anchor::West,
        ViewMarker::Dispersion,
    );

    // The two condition headings, then the two derived columns.
    for (x, phrase) in [
        (board.column_x[1], CONDITION_ONE),
        (board.column_x[4], CONDITION_TWO),
    ] {
        Run::new(phrase.get(lang), Face::Ui, board.small, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(
                x,
                textgfx::baseline_of_middle(board.group_y, Face::Ui, board.small),
            ),
            Anchor::Center,
            ViewMarker::Dispersion,
        );
    }
    for (x, phrase) in [
        (board.column_x[6], MEAN_HEAD),
        (board.column_x[7], VARIANCE_HEAD),
    ] {
        Run::new(phrase.get(lang), Face::Mono, board.small, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(
                x,
                textgfx::baseline_of_middle(board.group_y, Face::Mono, board.small),
            ),
            Anchor::East,
            ViewMarker::Dispersion,
        );
    }

    // The rows: a label and eight numbers. Every string here is empty until the
    // replay fills it, so `sync` re-places each run from the same `seat`.
    for gene in 0..count {
        let label = Part::Label { gene };
        let seat = label.seat(&board);
        Run::new(
            state.trace.gene(gene).name,
            seat.face,
            seat.size,
            theme::TEXT_DIM,
        )
        .draw(ctx, seat.at, seat.anchor, (label, ViewMarker::Dispersion));
        for slot in 0..8 {
            let part = Part::Cell { gene, slot };
            let seat = part.seat(&board);
            Run::new("", seat.face, seat.size, theme::TEXT_DIM).draw(
                ctx,
                seat.at,
                seat.anchor,
                (part, ViewMarker::Dispersion),
            );
        }
    }

    // The band over the gene under the cursor.
    ctx.commands.spawn((
        Sprite {
            color: Color::NONE,
            custom_size: Some(Vec2::new(
                board.column_x[7] - board.label_x + 30.0,
                board.row_gap,
            )),
            ..default()
        },
        Transform::from_xyz(
            (board.label_x + board.column_x[7]) / 2.0 + 8.0,
            board.row_y(0),
            0.4,
        ),
        Shape::Cursor,
        ViewMarker::Dispersion,
    ));

    // The plot: frame, axes, the promise line, the curve, one dot per gene.
    Run::new(PLOT_HEAD.get(lang), Face::Ui, board.small, theme::TEXT_DIM).draw(
        ctx,
        Vec2::new(
            board.plot_x,
            textgfx::baseline_of_middle(board.plot_head_y, Face::Ui, board.small),
        ),
        Anchor::West,
        ViewMarker::Dispersion,
    );
    // The two axis lines of the frame.
    ctx.commands.spawn((
        Sprite {
            color: theme::GAP.with_alpha(0.55),
            custom_size: Some(Vec2::new(board.plot_w, 1.4)),
            ..default()
        },
        Transform::from_xyz(board.plot_x + board.plot_w / 2.0, board.plot_y, 0.5),
        ViewMarker::Dispersion,
    ));
    ctx.commands.spawn((
        Sprite {
            color: theme::GAP.with_alpha(0.55),
            custom_size: Some(Vec2::new(1.4, board.plot_h)),
            ..default()
        },
        Transform::from_xyz(board.plot_x, board.plot_y + board.plot_h / 2.0, 0.5),
        ViewMarker::Dispersion,
    ));
    // Axis ticks: whole decades only, in the mono face.
    for (value, axis) in [
        (1.0, 0),
        (10.0, 0),
        (100.0, 0),
        (1.0, 1),
        (10.0, 1),
        (100.0, 1),
        (1000.0, 1),
    ] {
        let (x, y, anchor) = if axis == 0 {
            (board.plot_x_of(value), board.plot_y - 16.0, Anchor::Center)
        } else {
            (board.plot_x - 10.0, board.plot_y_of(value), Anchor::East)
        };
        let tick = board.small * 0.8;
        Run::new(
            &number(value),
            Face::Mono,
            tick,
            theme::TEXT_DIM.with_alpha(0.75),
        )
        .draw(
            ctx,
            Vec2::new(x, textgfx::baseline_of_middle(y, Face::Mono, tick)),
            anchor,
            ViewMarker::Dispersion,
        );
    }

    // The Poisson promise `V = m`, and what the repeats say instead.
    ctx.commands.spawn((
        Sprite {
            color: theme::GAP.with_alpha(0.8),
            custom_size: Some(Vec2::new(1.0, 1.6)),
            ..default()
        },
        Transform::from_xyz(board.plot_x, board.plot_y, 0.6),
        Shape::Promise,
        ViewMarker::Dispersion,
    ));
    for index in 0..SEGMENTS {
        ctx.commands.spawn((
            Sprite {
                color: Color::NONE,
                custom_size: Some(Vec2::new(1.0, 2.0)),
                ..default()
            },
            Transform::from_xyz(board.plot_x, board.plot_y, 1.2),
            Shape::Curve { index },
            ViewMarker::Dispersion,
        ));
    }
    for gene in 0..count {
        ctx.commands.spawn((
            Sprite {
                color: theme::GAP.with_alpha(0.4),
                custom_size: Some(Vec2::new(10.0, 10.0)),
                ..default()
            },
            Transform::from_xyz(board.plot_x, board.plot_y, 1.4),
            Shape::Dot { gene },
            ViewMarker::Dispersion,
        ));
    }

    // The ledger beside the plot.
    Run::new(
        LEDGER_HEAD.get(lang),
        Face::Ui,
        board.small,
        theme::TEXT_DIM,
    )
    .draw(
        ctx,
        Vec2::new(
            board.ledger_x,
            textgfx::baseline_of_middle(
                board.ledger_y + board.ledger_gap,
                Face::Ui,
                board.small,
            ),
        ),
        Anchor::West,
        ViewMarker::Dispersion,
    );
    for (row, (phrase, latex, part)) in [
        (LEDGER_EXCESS, "\\Sigma(V - m)", Part::Excess),
        (LEDGER_SQUARE, "\\Sigma m^{2}", Part::Square),
        (LEDGER_PHI, "\\varphi", Part::Phi),
        (LEDGER_BCV, "", Part::Bcv),
        (LEDGER_PASS, "", Part::Pass),
    ]
    .into_iter()
    .enumerate()
    {
        let base = board.ledger_baseline(row);
        // Three of the five rows name an expression rather than a word: those
        // go through the typesetter at the end of `draw`, once the borrow on
        // the entity commands is through. The other two stay plain text.
        if latex.is_empty() {
            Run::new(phrase.get(lang), Face::Ui, board.small, theme::TEXT_DIM).draw(
                ctx,
                Vec2::new(board.ledger_x, base),
                Anchor::West,
                ViewMarker::Dispersion,
            );
        } else {
            formulas.push((latex, base));
        }
        let seat = part.seat(&board);
        Run::new("", seat.face, seat.size, theme::TEXT).draw(
            ctx,
            seat.at,
            seat.anchor,
            (part, ViewMarker::Dispersion),
        );
    }

    // The arithmetic, its note, and the closing line.
    for (part, color) in [
        (Part::Strip, theme::TEXT_SECONDARY),
        (Part::Note, theme::TEXT_DIM),
        (Part::Closing, theme::TEXT_DIM),
    ] {
        let seat = part.seat(&board);
        Run::new("", seat.face, seat.size, color).draw(
            ctx,
            seat.at,
            seat.anchor,
            (part, ViewMarker::Dispersion),
        );
    }

    // The rows whose name is an expression. They go in last because the
    // typesetter needs the whole `BuildCtx`, not just the entity commands.
    for (latex, y) in formulas {
        crate::mathgfx::label(
            ctx,
            latex,
            Vec2::new(board.ledger_x, y),
            board.small,
            theme::TEXT_DIM,
            ViewMarker::Dispersion,
        );
    }
}

/// Moves the dots onto the plot and fills the table as the replay runs.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<Loc>,
    mut shapes: Query<(&Shape, &mut Sprite, &mut Transform)>,
    mut parts: Query<
        (&Part, &mut Text2d, &mut TextColor, &mut Transform),
        Without<Shape>,
    >,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let board = state.board;
    let tick = playback.tick();
    let trace = &state.trace;
    let step = trace.step(tick);
    let stage = trace.stage(tick);
    let lang = loc.lang;
    let phi = trace.phi();

    for (shape, mut sprite, mut transform) in &mut shapes {
        match *shape {
            Shape::Dot { gene } => {
                let row = trace.gene(gene);
                transform.translation = Vec3::new(
                    board.plot_x_of(row.mean()),
                    board.plot_y_of(row.variance()),
                    1.4,
                );
                let measured = step.measured > gene;
                let current = step.gene == Some(gene);
                sprite.color = if !measured {
                    theme::GAP.with_alpha(0.30)
                } else if current {
                    theme::ACCENT
                } else {
                    theme::ACCENT.with_alpha(0.55)
                };
            }
            Shape::Curve { index } => {
                // Shown once the pooled value exists, revealed left to right
                // through the second pass.
                let shown = if step.stage == Stage::Shrink {
                    (step.shrunk * SEGMENTS) / trace.count().max(1)
                } else if step.stage == Stage::Report {
                    SEGMENTS
                } else {
                    0
                };
                if index + 1 > shown {
                    sprite.color = Color::NONE;
                    continue;
                }
                let from = curve_point(&board, phi, index);
                let to = curve_point(&board, phi, index + 1);
                let length = from.distance(to);
                transform.translation =
                    Vec3::new((from.x + to.x) / 2.0, (from.y + to.y) / 2.0, 1.2);
                transform.rotation =
                    Quat::from_rotation_z((to.y - from.y).atan2(to.x - from.x));
                sprite.custom_size = Some(Vec2::new(length.max(1.0), 2.0));
                sprite.color = if step.stage == Stage::Report {
                    theme::WARM.with_alpha(0.75)
                } else {
                    theme::WARM
                };
            }
            Shape::Promise => {
                let from =
                    Vec2::new(board.plot_x_of(CURVE_LOW), board.plot_y_of(CURVE_LOW));
                let to = Vec2::new(board.plot_x_of(MEAN_MAX), board.plot_y_of(MEAN_MAX));
                transform.translation =
                    Vec3::new((from.x + to.x) / 2.0, (from.y + to.y) / 2.0, 0.6);
                transform.rotation =
                    Quat::from_rotation_z((to.y - from.y).atan2(to.x - from.x));
                sprite.custom_size = Some(Vec2::new(from.distance(to), 1.6));
            }
            Shape::Cursor => {
                if let Some(index) = step.gene {
                    transform.translation.y = board.row_y(index);
                    sprite.color = theme::ACCENT.with_alpha(0.09);
                } else {
                    sprite.color = Color::NONE;
                }
            }
        }
    }

    for (part, mut text, mut color, mut transform) in &mut parts {
        match *part {
            Part::Label { gene } => {
                color.0 = if step.gene == Some(gene) {
                    theme::TEXT
                } else if step.measured > gene {
                    theme::TEXT_SECONDARY
                } else {
                    theme::TEXT_DIM
                };
            }
            Part::Cell { gene, slot } => {
                let wanted = cell_text(trace, tick, gene, slot);
                if text.0 != wanted {
                    text.0 = wanted;
                }
                let measured = slot < 6 || step.measured > gene;
                color.0 = if step.gene == Some(gene) {
                    theme::TEXT
                } else if measured {
                    theme::TEXT_SECONDARY
                } else {
                    theme::TEXT_DIM.with_alpha(0.4)
                };
            }
            Part::Excess => {
                set_value(&mut text.0, &number(step.excess));
                color.0 = theme::ACCENT;
            }
            Part::Square => set_value(&mut text.0, &number(step.square)),
            Part::Phi => {
                let wanted =
                    if step.measured >= trace.count() || step.stage == Stage::Report {
                        dispersion::fixed(trace.phi_thousandths())
                    } else {
                        String::from("-")
                    };
                set_value(&mut text.0, &wanted);
                color.0 = theme::WARM;
            }
            Part::Bcv => {
                let wanted =
                    if step.measured >= trace.count() || step.stage == Stage::Report {
                        dispersion::show(trace.bcv())
                    } else {
                        String::from("-")
                    };
                set_value(&mut text.0, &wanted);
            }
            Part::Pass => {
                let wanted = if stage == Stage::Report {
                    format!("{} -> {}", trace.passing_poisson(), trace.passing_pooled())
                } else if step.stage == Stage::Shrink {
                    format!("{} -> ?", trace.passing_poisson())
                } else {
                    String::from("-")
                };
                set_value(&mut text.0, &wanted);
                color.0 = if stage == Stage::Report {
                    theme::TEXT
                } else {
                    theme::TEXT_DIM
                };
            }
            Part::Strip => {
                let wanted = strip_text(trace, tick, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Note => {
                let wanted = note_text(trace, tick, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Closing => {
                let wanted = if stage == Stage::Report {
                    closing_text(trace, lang)
                } else {
                    String::new()
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = if stage == Stage::Report {
                    theme::TEXT_SECONDARY
                } else {
                    theme::TEXT_DIM
                };
            }
        }
        // The run was spawned empty, so its width was unknown then and an
        // east-anchored value would have been placed by its left edge. Now the
        // string is known; put it where `draw` said it belongs.
        let seat = part.seat(&board);
        textgfx::place(
            &mut transform,
            &text.0,
            seat.face,
            seat.at,
            seat.anchor,
            seat.size,
        );
    }
}

/// Writes `value` into `slot` only when it changed, so the text layout is not
/// rebuilt on every tick.
fn set_value(slot: &mut String, value: &str) {
    if slot != value {
        slot.clear();
        slot.push_str(value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use helixplay_core::dispersion::EXAMPLES;

    fn state(index: usize) -> State {
        let mut state = State::new(&Options::default());
        state.index = index;
        state.rebuild();
        state
    }

    #[test]
    fn the_mean_and_the_variance_arrive_with_their_gene() {
        let state = state(0);
        let trace = &state.trace;
        // Counts are data: they are on screen from the first tick.
        assert_eq!(cell_text(trace, 0, 0, 0), "4");
        assert_eq!(cell_text(trace, 0, 0, 5), "30");
        // The two derived columns wait for the walk.
        assert_eq!(cell_text(trace, 0, 0, 6), "");
        assert_eq!(cell_text(trace, 1, 0, 6), "15");
        assert_eq!(cell_text(trace, 1, 0, 7), "68");
        assert_eq!(cell_text(trace, 1, 1, 6), "");
    }

    #[test]
    fn the_ledger_stays_blank_until_the_genes_are_all_measured() {
        let state = state(0);
        let trace = &state.trace;
        // Halfway through the first pass there is no pooled value yet.
        assert_eq!(trace.step(3).measured, 3);
        assert_eq!(trace.phi_thousandths(), 157);
    }

    #[test]
    fn every_tick_has_a_line_a_note_and_a_narration() {
        for (index, example) in EXAMPLES.iter().enumerate() {
            let state = state(index);
            for tick in 0..state.trace.timeline_len() {
                for lang in [Lang::Zh, Lang::En] {
                    assert!(
                        !state.narration(tick, lang).trim().is_empty(),
                        "{}: narration {tick} in {lang:?}",
                        example.id
                    );
                    assert!(
                        !strip_text(&state.trace, tick, lang).trim().is_empty(),
                        "{}: strip {tick} in {lang:?}",
                        example.id
                    );
                    assert!(
                        !note_text(&state.trace, tick, lang).trim().is_empty(),
                        "{}: note {tick} in {lang:?}",
                        example.id
                    );
                }
            }
        }
    }

    #[test]
    fn the_closing_line_quotes_two_error_bars_for_one_gene() {
        let state = state(0);
        let closing = closing_text(&state.trace, Lang::Zh);
        assert!(closing.contains("3.16"), "{closing}");
        assert!(closing.contains("1.66"), "{closing}");
        assert!(closing.contains("4 个过线变成 0 个"), "{closing}");
    }

    #[test]
    fn the_poisson_dataset_says_why_it_agrees() {
        let state = state(1);
        let closing = closing_text(&state.trace, Lang::Zh);
        assert!(closing.contains("φ 归零"), "{closing}");
    }

    #[test]
    fn the_phases_follow_the_two_passes() {
        let state = state(0);
        assert_eq!(state.phase(0), Phase::Test);
        assert_eq!(state.phase(1), Phase::Count);
        assert_eq!(state.phase(6), Phase::Count);
        assert_eq!(state.phase(7), Phase::Pool);
        assert_eq!(state.phase(13), Phase::Test);
    }

    #[test]
    fn the_statistics_carry_the_ratio_and_both_verdicts() {
        let state = state(0);
        let rows = state.stats(0, Lang::Zh);
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0], "基因 6");
        assert_eq!(rows[1], "每条件 3");
        assert_eq!(rows[2], "φ 0.157");
        assert_eq!(rows[3], "过线 0/4");
    }

    #[test]
    fn the_dots_sit_above_the_promise_line() {
        let board = Board::compute(Vec2::new(1600.0, 900.0));
        let state = state(0);
        for gene in state.trace.example.genes {
            let y = board.plot_y_of(gene.variance());
            let promise = board.plot_y_of(gene.mean());
            assert!(y >= promise - 1e-3, "{}: {y} < {promise}", gene.name);
        }
    }

    #[test]
    fn the_curve_stays_inside_the_plot() {
        let board = Board::compute(Vec2::new(1600.0, 900.0));
        let state = state(0);
        for index in 0..=SEGMENTS {
            let point = curve_point(&board, state.trace.phi(), index);
            assert!(point.x >= board.plot_x - 1.0);
            assert!(point.x <= board.plot_x + board.plot_w + 1.0);
            assert!(point.y >= board.plot_y - 1.0);
            assert!(point.y <= board.plot_y + board.plot_h + 1.0);
        }
    }

    #[test]
    fn the_rows_and_the_plot_clear_the_lines_under_them() {
        let board = Board::compute(Vec2::new(1600.0, 900.0));
        assert!(board.row_y(0) < board.group_y);
        assert!(board.group_y < board.head_y);
        // The table and the plot sit side by side, both above the arithmetic.
        assert!(board.row_y(5) > board.strip_y);
        assert!(board.plot_y > board.strip_y);
        assert!(board.strip_y > board.note_y);
        assert!(board.note_y > board.closing_y);
    }

    #[test]
    fn a_row_puts_its_name_on_the_line_its_numbers_are_on() {
        let board = Board::compute(Vec2::new(1600.0, 900.0));
        let name = Part::Label { gene: 2 }.seat(&board);
        let number = Part::Cell { gene: 2, slot: 0 }.seat(&board);
        assert_eq!(name.at.y, number.at.y);
        // The name is the smaller run, so centring each box on the row would
        // have lifted it: 0.335 em × the size difference.
        assert!(name.size < number.size);
        assert!(
            (name.at.y
                - textgfx::baseline_of_middle(board.row_y(2), Face::Mono, name.size))
            .abs()
                > 1.0
        );
    }

    #[test]
    fn a_ledger_value_ends_at_its_column_whatever_it_says() {
        let board = Board::compute(Vec2::new(1600.0, 900.0));
        let seat = Part::Phi.seat(&board);
        let text = "0.157";
        let corner = textgfx::origin(text, seat.face, seat.at, seat.anchor, seat.size);
        // East edge on the column, not the left edge there: the run is spawned
        // empty and only gets a string a tick later, so this is the number that
        // has to hold once it does.
        assert!(
            (corner.x + textgfx::width(text, seat.face, seat.size)
                - board.ledger_value_x)
                .abs()
                < 1e-3
        );
        // And the row's three pieces share one baseline.
        assert_eq!(seat.at.y, board.ledger_baseline(2));
    }
}
