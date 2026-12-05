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

use std::any::Any;

use bevy::prelude::*;
use helixplay_core::lambda::{
    self, CELLS, Example, LETTERS, START, Stage, column_of, row_of,
};
use helixsvg::Anchor;

use crate::cli::Options;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Loc, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Category, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Lambda,
    name: Phrase::new("λ 从哪来", "Where lambda comes from"),
    subtitle: Phrase::new("一张表能不能用", "whether a table is usable"),
    tagline: Phrase::new(
        "整表同乘一个正数，λ 同比缩放；每格加常数则 λ 不存在",
        "Scaling the table scales lambda; adding a constant leaves no lambda at all",
    ),
    template: PAGE,
    category: Category::Probability,
    aliases: &["lambda", "karlin", "scoring-system", "nats"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

const HANDOUT_1: Phrase = Phrase::new(
    "显著性一节把 lambda 当作打分系统的常数直接使用。它其实由打分表解出：十六格按各自的出现概率加权求和，和函数等于 1 的那个正根即 lambda。这个尺度下，随机比对的平均得分恰为零。",
    "The significance screen uses lambda as a constant of the scoring system. It is solved from the matrix: weight the sixteen cells by their probabilities, and the positive root where the sum function equals 1 is lambda. At that scale a random alignment averages zero.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "两种看似无害的改动结果相反。整张表乘以一个正数只改变单位，lambda 随之除以该数；每格加上一个常数会使期望分数由负变正，和函数不再回到 1，lambda 不存在。",
    "Two harmless-looking edits give opposite results. Multiplying the matrix by a positive number changes units only, and lambda divides by it; adding a constant to every cell turns the expected score positive, the sum function never returns to 1, and no lambda exists.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "和函数自 (0, 1) 出发，因为十六格概率之和为 1；在 0 处的斜率为期望分数。斜率为负时函数先下降再回升，回升处即 lambda；此处该值为 ln 3。",
    "The sum function starts at (0, 1) because the sixteen probabilities sum to 1, and its slope at 0 is the expected score. With a negative slope it dips and rises, and where it returns to 1 is lambda; here that value is ln 3.",
);

/// Column letters sit above the grid, row letters beside it.
const AXIS_X: Phrase = Phrase::new("λ", "lambda");
const SUM_HEAD: Phrase = Phrase::new("期望分数", "expected score");
const ALG_HEAD: Phrase = Phrase::new("纸上也能算", "the same by hand");
const BRACKET_HEAD: Phrase = Phrase::new("二分", "bisection");

const HAND: Phrase = Phrase::new(
    "f(λ) 在 0 处等于 1，斜率就是左边那个和",
    "f at zero is one, and its slope there is the sum on the left",
);
const NO_ROOT: Phrase = Phrase::new("没有正根", "no positive root");
const STAT_CELLS: Phrase = Phrase::new("格", "cells");
const STAT_WIDTH: Phrase = Phrase::new("区间宽", "width");

/// Which of the four cells are matches: the diagonal.
fn is_match(cell: usize) -> bool {
    row_of(cell) == column_of(cell)
}

/// Three blocks across one stage: the grid, the curve it is a slope of, and the
/// algebra that skips the loop. None of them is a side panel, so the template is
/// a single wide column.
const PAGE: Template = Template::FigureCaption;

/// Where the table, the curve, the algebra and the three lines sit.
#[derive(Clone, Copy)]
pub struct Board {
    /// Left edge of the heading and the bottom lines.
    pub label_x: f32,
    /// Height of the heading.
    pub head_y: f32,
    /// Left edge of the grid.
    pub grid_left: f32,
    /// Top edge of the grid.
    pub grid_top: f32,
    /// Side of one cell.
    pub cell: f32,
    /// Height of the column letters.
    pub letter_y: f32,
    /// Right edge of the row letters.
    pub row_letter_x: f32,
    /// Height of the running total.
    pub sum_y: f32,
    /// Left edge of the plot.
    pub plot_x: f32,
    /// Bottom edge of the plot.
    pub plot_y: f32,
    /// Width of the plot.
    pub plot_w: f32,
    /// Height of the plot.
    pub plot_h: f32,
    /// Height of the axis numbers.
    pub tick_y: f32,
    /// Height of the reading line under the plot.
    pub read_y: f32,
    /// Left edge of the algebra column.
    pub alg_x: f32,
    /// Height of its heading.
    pub alg_head_y: f32,
    /// Height of its first line.
    pub alg_top: f32,
    /// Distance between its lines.
    pub alg_gap: f32,
    /// Height of the line about the bracket.
    pub bracket_y: f32,
    /// Height of the commentary.
    pub strip_y: f32,
    /// Height of the line under it.
    pub note_y: f32,
    /// Height of the closing line.
    pub closing_y: f32,
    /// Font size for values.
    pub text: f32,
    /// Font size for labels.
    pub small: f32,
}

impl Board {
    /// Places the table, the plot and the algebra across the stage.
    ///
    /// The block hangs from the frame's heading line, and its three parts are
    /// measured off the stage's edges: the grid from the left, the algebra
    /// column from the right, the plot in what is left between them. The three
    /// lines at the bottom are the template's footers, not another set of numbers.
    pub fn compute(frame: &Frame) -> Self {
        let stage = frame.main;
        let head_y = frame.head;
        let label_x = stage.min.x;
        let grid_left = label_x + 40.0;
        let grid_top = head_y - 48.0;
        let plot_x = label_x + 330.0;
        let alg_x = stage.max.x - 540.0;
        Self {
            label_x,
            head_y,
            grid_left,
            grid_top,
            cell: 52.0,
            letter_y: head_y - 34.0,
            row_letter_x: label_x + 18.0,
            sum_y: head_y - 304.0,
            plot_x,
            plot_y: head_y - 252.0,
            plot_w: alg_x - plot_x - 60.0,
            plot_h: 250.0,
            tick_y: head_y - 280.0,
            read_y: head_y - 304.0,
            alg_x,
            alg_head_y: head_y - 14.0,
            alg_top: head_y - 52.0,
            alg_gap: 40.0,
            bracket_y: head_y - 242.0,
            strip_y: frame.foot.strip,
            note_y: frame.foot.note,
            closing_y: frame.foot.closing,
            text: 19.0,
            small: 15.0,
        }
    }

    /// Baseline of the template's heading.
    pub fn head_line(&self) -> f32 {
        textgfx::baseline_of_middle(self.head_y, Face::Ui, self.text * 1.15)
    }

    /// Baseline of a cell's score.
    pub fn value_line(&self, cell: usize) -> f32 {
        textgfx::baseline_of_middle(self.cell_y(cell), Face::Mono, self.text * 1.1)
    }

    /// Baseline of the column letters over the grid.
    pub fn letter_line(&self) -> f32 {
        textgfx::baseline_of_middle(self.letter_y, Face::Mono, self.small)
    }

    /// Baseline of the row letter beside row `row`.
    pub fn row_letter_line(&self, row: usize) -> f32 {
        textgfx::baseline_of_middle(
            self.grid_top - self.cell * (row as f32 + 0.5),
            Face::Mono,
            self.small,
        )
    }

    /// Baseline of the "expected score" label, and of the number under it.
    pub fn sum_head_line(&self) -> f32 {
        textgfx::baseline_of_middle(self.sum_y + 30.0, Face::Ui, self.small)
    }

    /// Baseline of the running total.
    pub fn sum_line(&self) -> f32 {
        textgfx::baseline_of_middle(self.sum_y, Face::Mono, self.text * 1.3)
    }

    /// Baseline of the "1" beside the line at one.
    pub fn plot_one_line(&self) -> f32 {
        textgfx::baseline_of_middle(self.plot_y_of(1.0), Face::Mono, self.small)
    }

    /// Baseline of the two numbers under the axis.
    pub fn tick_line(&self) -> f32 {
        textgfx::baseline_of_middle(self.tick_y, Face::Mono, self.small)
    }

    /// Baseline of the algebra heading.
    pub fn alg_head_line(&self) -> f32 {
        textgfx::baseline_of_middle(self.alg_head_y, Face::Ui, self.small)
    }

    /// Baseline of algebra line `line`.
    pub fn alg_line(&self, line: usize) -> f32 {
        textgfx::baseline_of_middle(self.alg_y(line), Face::Ui, self.text)
    }

    /// Baseline of the line about the bracket.
    pub fn bracket_line(&self) -> f32 {
        textgfx::baseline_of_middle(self.bracket_y, Face::Mono, self.text)
    }

    /// Baseline of its heading.
    pub fn bracket_head_line(&self) -> f32 {
        textgfx::baseline_of_middle(self.bracket_y + 30.0, Face::Ui, self.small)
    }

    /// Baseline of the reading line under the plot.
    pub fn read_line(&self) -> f32 {
        textgfx::baseline_of_middle(self.read_y, Face::Ui, self.small * 1.05)
    }

    /// Centre of one cell.
    pub fn cell_x(&self, cell: usize) -> f32 {
        self.grid_left + self.cell * (column_of(cell) as f32 + 0.5)
    }

    /// Centre of one cell, across.
    pub fn cell_y(&self, cell: usize) -> f32 {
        self.grid_top - self.cell * (row_of(cell) as f32 + 0.5)
    }

    /// Where a lambda sits along the plot.
    pub fn plot_x_of(&self, value: f64) -> f32 {
        let t = (value / START).clamp(0.0, 1.0) as f32;
        self.plot_x + t * self.plot_w
    }

    /// Where a value of `f` sits up the plot, clamped to the frame.
    pub fn plot_y_of(&self, value: f64) -> f32 {
        let t = ((value - F_LOW) / (F_HIGH - F_LOW)).clamp(0.0, 1.0) as f32;
        self.plot_y + t * self.plot_h
    }

    /// Height of one algebra line.
    pub fn alg_y(&self, line: usize) -> f32 {
        self.alg_top - line as f32 * self.alg_gap
    }
}

/// Bottom of the plot, in units of `f`.
const F_LOW: f64 = 0.80;

/// Top of the plot. The dip reaches 0.87 and the plain table's curve comes back
/// up to 1.95 at the right edge, so this range holds both while keeping the dip
/// visible.
const F_HIGH: f64 = 2.05;

/// Pieces the curve is drawn in.
const SEGMENTS: usize = 96;

/// A point on the curve at `index` of [`SEGMENTS`].
fn curve_point(board: &Board, example: &Example, index: usize) -> Vec2 {
    let value = START * index as f64 / SEGMENTS as f64;
    Vec2::new(
        board.plot_x_of(value),
        board.plot_y_of(example.curve(value)),
    )
}

/// Which table is on screen and how far the walk has got.
pub struct State {
    index: usize,
    trace: lambda::Trace,
    board: Board,
    window: Vec2,
    revision: u64,
}

impl State {
    /// Opens on the table every paper starts from.
    pub fn new(_options: &Options) -> Self {
        let index = 0;
        let trace = lambda::trace(lambda::EXAMPLES[index]);
        let window = Vec2::new(1600.0, 900.0);
        let board = Board::compute(&Frame::of(window, PAGE));
        Self {
            index,
            trace,
            board,
            window,
            revision: 0,
        }
    }

    /// Current table.
    fn example(&self) -> &'static Example {
        lambda::EXAMPLES[self.index]
    }

    /// Rebuilds the walk after the table changed.
    fn rebuild(&mut self) {
        self.trace = lambda::trace(self.example());
        self.board = Board::compute(&Frame::of(self.window, PAGE));
        self.revision += 1;
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Lambda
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
            Stage::Score => Phase::Score,
            Stage::Solve => Phase::Narrow,
        }
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let step = self.trace.step(tick);
        let finished = self.trace.stage(tick) == Stage::Report;
        vec![
            format!(
                "{} {}/{}",
                STAT_CELLS.get(lang),
                step.scored.min(CELLS),
                CELLS
            ),
            format!("{} {}", SUM_HEAD.get(lang), lambda::show(step.running)),
            format!(
                "λ {}",
                match (finished, self.trace.exact()) {
                    (true, Some(value)) => lambda::fixed(value),
                    _ => "-".to_owned(),
                }
            ),
            format!(
                "{} {}",
                STAT_WIDTH.get(lang),
                if self.trace.found(tick) {
                    lambda::precise(self.trace.width(tick))
                } else {
                    "-".to_owned()
                }
            ),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let trace = &self.trace;
        let step = trace.step(tick);
        match trace.stage(tick) {
            Stage::Ask => match lang {
                Lang::Zh => self.example().question.to_owned(),
                Lang::En => self.example().question_en.to_owned(),
            },
            Stage::Score => {
                let cell = step.cell.unwrap_or(0);
                let contribution = self.example().contribution(cell);
                match lang {
                    Lang::Zh => format!(
                        "{} 行 {} 列得 {}，乘 1/16 是 {}，Σ 到 {}。",
                        LETTERS[row_of(cell)],
                        LETTERS[column_of(cell)],
                        trace.score(cell),
                        lambda::show(contribution),
                        lambda::show(step.running)
                    ),
                    Lang::En => format!(
                        "{} by {} scores {}, a sixteenth of which is {}, taking the sum to {}.",
                        LETTERS[row_of(cell)],
                        LETTERS[column_of(cell)],
                        trace.score(cell),
                        lambda::show(contribution),
                        lambda::show(step.running)
                    ),
                }
            }
            Stage::Solve => match lang {
                Lang::Zh => format!(
                    "λ = {}，f = {}，{}",
                    lambda::fixed(step.point),
                    lambda::fixed(step.value),
                    if step.value > 1.0 {
                        format!("还高，上界收到 {}", lambda::fixed(step.high))
                    } else {
                        format!("低了，下界抬到 {}", lambda::fixed(step.low))
                    }
                ),
                Lang::En => format!(
                    "lambda {}, f is {}, {}",
                    lambda::fixed(step.point),
                    lambda::fixed(step.value),
                    if step.value > 1.0 {
                        format!(
                            "still high: the top comes down to {}",
                            lambda::fixed(step.high)
                        )
                    } else {
                        format!("low: the bottom goes up to {}", lambda::fixed(step.low))
                    }
                ),
            },
            Stage::Report => report_text(trace, tick, lang),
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
        lambda::EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % lambda::EXAMPLES.len();
        self.rebuild();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = lambda::EXAMPLES.iter().position(|entry| entry.id == id)
        else {
            return false;
        };
        self.index = index;
        self.rebuild();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.window = ctx.window;
        self.board = Board::compute(&Frame::of(ctx.window, PAGE));
        draw(ctx, self);
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// One term of `f`: the coefficient and the score it multiplies.
fn term(share: &str, score: i32) -> String {
    match score {
        0 => share.to_owned(),
        1 => format!("{share}e^λ"),
        -1 => format!("{share}e^-λ"),
        other => format!("{share}e^{other}λ"),
    }
}

/// The curve written out: `f(λ) = 0.25e^λ + 0.75e^-λ`.
fn curve_text(example: &Example) -> String {
    let (high, low) = example.pair();
    format!("f(λ) = {} + {}", term("0.25", high), term("0.75", low))
}

/// The reading line under the plot: what the library is doing right now.
fn read_text(trace: &lambda::Trace, tick: usize, lang: Lang) -> String {
    let step = trace.step(tick);
    match trace.stage(tick) {
        Stage::Ask => HAND.get(lang).to_owned(),
        Stage::Score => {
            let cell = step.cell.unwrap_or(0);
            match lang {
                Lang::Zh => format!(
                    "这一格加 {}，Σ 到 {}",
                    lambda::show(trace.example.contribution(cell)),
                    lambda::show(step.running)
                ),
                Lang::En => format!(
                    "this cell adds {}, sum now {}",
                    lambda::show(trace.example.contribution(cell)),
                    lambda::show(step.running)
                ),
            }
        }
        Stage::Solve => match lang {
            Lang::Zh => format!(
                "λ = {} → f = {}",
                lambda::fixed(step.point),
                lambda::fixed(step.value)
            ),
            Lang::En => format!(
                "lambda {} -> f {}",
                lambda::fixed(step.point),
                lambda::fixed(step.value)
            ),
        },
        Stage::Report => {
            if trace.found(tick) {
                match lang {
                    Lang::Zh => "区间已经窄到画不出来了：菱形就落在它中间".to_owned(),
                    Lang::En => {
                        "the bracket is too narrow to draw: the diamond sits inside it"
                            .to_owned()
                    }
                }
            } else {
                NO_ROOT.get(lang).to_owned()
            }
        }
    }
}

/// The algebra lines: the equation always, the solution once the walk is done.
fn algebra_text(trace: &lambda::Trace, tick: usize, line: usize, lang: Lang) -> String {
    let example = trace.example;
    if line == 0 {
        return curve_text(example);
    }
    if trace.stage(tick) != Stage::Report {
        return String::new();
    }
    // `u` stands in for the exponential the match score carries: `e^λ` for the
    // standard table, `e^2λ` for the scaled one.
    let (high, _) = example.pair();
    let u = term("", high);
    let symmetric = example.symmetric();
    match (line, symmetric, lang) {
        (1, true, Lang::Zh) => format!("令 u = {u}：0.25u + 0.75/u = 1"),
        (1, true, Lang::En) => format!("u = {u}, so 0.25u + 0.75/u = 1"),
        (1, false, Lang::Zh) => format!("u = {u}：0.25u + 0.75 = 1"),
        (1, false, Lang::En) => format!("u = {u}, so 0.25u + 0.75 = 1"),
        (2, true, Lang::Zh) => "u² − 4u + 3 = 0，u = 1 或 3".to_owned(),
        (2, true, Lang::En) => "u² - 4u + 3 = 0, u = 1 or 3".to_owned(),
        (2, false, Lang::Zh) => "u = 1：只有 λ = 0 这一根".to_owned(),
        (2, false, Lang::En) => "u = 1, so the only root is λ = 0".to_owned(),
        (3, true, Lang::Zh) => format!(
            "u = 3，λ = ln 3 / {} = {}",
            high,
            lambda::fixed(trace.exact().unwrap_or(0.0))
        ),
        (3, true, Lang::En) => format!(
            "u = 3, lambda = ln 3 / {} = {}",
            high,
            lambda::fixed(trace.exact().unwrap_or(0.0))
        ),
        (3, false, Lang::Zh) => "往上再没有根".to_owned(),
        (3, false, Lang::En) => "no root above zero".to_owned(),
        _ => String::new(),
    }
}

/// The commentary under everything.
fn strip_text(trace: &lambda::Trace, tick: usize, lang: Lang) -> String {
    match trace.stage(tick) {
        Stage::Ask => match lang {
            Lang::Zh => "十六格各自乘上出现概率，加起来等于 1 的那个正 λ 就是它".to_owned(),
            Lang::En => "weight sixteen cells by their probability: the positive lambda where the sum is one".to_owned(),
        },
        Stage::Score => match lang {
            Lang::Zh => "四个字母一样常见，所以每格的权重都是 1/16，只有分数在变".to_owned(),
            Lang::En => "four equally common letters, so every cell weighs a sixteenth and only the score changes".to_owned(),
        },
        Stage::Solve => match lang {
            Lang::Zh => "f 大于 1 说明试探值偏高，取上界；小于 1 则取下界".to_owned(),
            Lang::En => "f above one means lambda was too big, so the top comes down; below one the bottom goes up".to_owned(),
        },
        Stage::Report => {
            if trace.found(tick) {
                match lang {
                    Lang::Zh => "二分把区间收到千分之一以内，纸上那个解正落在里面".to_owned(),
                    Lang::En => "the bisection narrows to under a thousandth, and the hand solution sits inside".to_owned(),
                }
            } else {
                match lang {
                    Lang::Zh => "和不为负，曲线在 0 右边一直高于 1，回不来".to_owned(),
                    Lang::En => "the sum is not negative, so the curve stays above one and never comes back".to_owned(),
                }
            }
        }
    }
}

/// The one thing worth saying under the commentary.
fn note_text(trace: &lambda::Trace, tick: usize, lang: Lang) -> String {
    match trace.stage(tick) {
        Stage::Ask => match lang {
            Lang::Zh => "表不是随便写的数字：它得让 λ 存在，E 值才有个出处".to_owned(),
            Lang::En => {
                "a table is not free numbers: it has to make lambda exist".to_owned()
            }
        },
        Stage::Score => match lang {
            Lang::Zh => format!(
                "16 格全加完是 {}，这就是曲线在 0 处的斜率",
                lambda::show(trace.expected())
            ),
            Lang::En => format!(
                "all sixteen cells make {}, the slope of the curve at zero",
                lambda::show(trace.expected())
            ),
        },
        Stage::Solve => match lang {
            Lang::Zh => "每次对折：区间长度减半，精度多一位".to_owned(),
            Lang::En => {
                "every probe halves the bracket: one more decimal each time".to_owned()
            }
        },
        Stage::Report => {
            if trace.found(tick) {
                match lang {
                    Lang::Zh => "λ 的单位是 nat；换成 bit 只要除以 ln 2".to_owned(),
                    Lang::En => {
                        "lambda is in nats; in bits it is the same number over ln 2"
                            .to_owned()
                    }
                }
            } else {
                match lang {
                    Lang::Zh => "每格加一个常数，等于把整条曲线抬高一点点".to_owned(),
                    Lang::En => "adding a constant to every cell lifts the whole curve"
                        .to_owned(),
                }
            }
        }
    }
}

/// What the report is about: the number, or its absence.
fn report_text(trace: &lambda::Trace, tick: usize, lang: Lang) -> String {
    let (high, _) = trace.example.pair();
    match (trace.found(tick), trace.bracket(tick), lang) {
        (true, Some((low, end)), Lang::Zh) => format!(
            "二分 {} 次，区间收到 {} 到 {}，宽 {}；纸上给的是 ln 3 / {} = {}。",
            trace.probes(),
            lambda::fixed(low),
            lambda::fixed(end),
            lambda::precise(trace.width(tick)),
            high,
            lambda::fixed(trace.exact().unwrap_or(0.0))
        ),
        (true, Some((low, end)), Lang::En) => format!(
            "{} probes leave the bracket at {} to {}, {} wide, and the hand solution is ln 3 / {} = {}.",
            trace.probes(),
            lambda::fixed(low),
            lambda::fixed(end),
            lambda::precise(trace.width(tick)),
            high,
            lambda::fixed(trace.exact().unwrap_or(0.0))
        ),
        (_, _, Lang::Zh) => format!(
            "十六格全加完是 {}：不是负数，曲线在 0 右边一直在 1 以上，正根不存在。",
            lambda::show(trace.expected())
        ),
        (_, _, Lang::En) => format!(
            "the sixteen cells make {}, which is not negative: the curve stays above one, so no positive root exists.",
            lambda::show(trace.expected())
        ),
    }
}

/// The last line.
fn closing_text(trace: &lambda::Trace, tick: usize, lang: Lang) -> String {
    let (high, _) = trace.example.pair();
    if trace.found(tick) {
        match lang {
            Lang::Zh => format!(
                "λ = ln 3 / {} = {}；整张表乘 c，λ 就除 c——换单位可以，抬高度不行。",
                high,
                lambda::fixed(trace.exact().unwrap_or(0.0))
            ),
            Lang::En => format!(
                "lambda = ln 3 / {} = {}; scale the table by c and lambda divides by c - units are safe, shifts are not.",
                high,
                lambda::fixed(trace.exact().unwrap_or(0.0))
            ),
        }
    } else {
        match lang {
            Lang::Zh => format!(
                "每格 +1 之后期望分数是 {}，f(λ) 在 λ > 0 上没下过 1：这张表算出的 E 值没有意义。",
                lambda::show(trace.expected())
            ),
            Lang::En => format!(
                "with one added to every cell the expected score is {}, and f never drops to one above zero: E values from this table mean nothing.",
                lambda::show(trace.expected())
            ),
        }
    }
}

/// Sprites the sync system moves or recolours.
#[derive(Component, Clone, Copy)]
pub enum Shape {
    /// The box behind one cell.
    Cell { cell: usize },
    /// One piece of the curve.
    Curve { index: usize },
    /// The bracket the bisection has left.
    Bracket,
    /// The stick standing at the probe.
    Probe,
    /// The mark where the curve crosses one.
    Root,
}

/// Texts the sync system rewrites.
#[derive(Component, Clone, Copy)]
pub enum Part {
    /// The score written in a cell.
    Value { cell: usize },
    /// The running total.
    Sum,
    /// One line of the algebra.
    Algebra { line: usize },
    /// The line about the bracket.
    Bracket,
    /// Its heading, which stays out of the way until the search starts.
    BracketHead,
    /// The reading line under the plot.
    Read,
    /// The commentary.
    Strip,
    /// The sentence under it.
    Note,
    /// The closing line.
    Closing,
}

fn draw(ctx: &mut BuildCtx, state: &State) {
    let board = state.board;
    let lang = ctx.lang;
    let example = state.example();

    Run::new(
        match lang {
            Lang::Zh => "一张 4×4 的得分表",
            Lang::En => "one 4x4 scoring table",
        },
        Face::Ui,
        board.text * 1.15,
        theme::TEXT_DIM,
    )
    .draw(
        ctx,
        Vec2::new(board.label_x - 4.0, board.head_line()),
        Anchor::West,
        ViewMarker::Lambda,
    );

    // The sixteen cells and their scores.
    for cell in 0..CELLS {
        let center = Vec2::new(board.cell_x(cell), board.cell_y(cell));
        ctx.commands.spawn((
            Sprite {
                color: theme::GAP.with_alpha(0.16),
                custom_size: Some(Vec2::splat(board.cell - 4.0)),
                ..default()
            },
            Transform::from_xyz(center.x, center.y, 0.4),
            Shape::Cell { cell },
            ViewMarker::Lambda,
        ));
        Run::new(
            &format!("{:+}", example.score(cell)),
            Face::Mono,
            board.text * 1.1,
            theme::TEXT_SECONDARY,
        )
        .draw(
            ctx,
            Vec2::new(center.x, board.value_line(cell)),
            Anchor::Center,
            (Part::Value { cell }, ViewMarker::Lambda),
        );
    }
    for (index, letter) in LETTERS.iter().enumerate() {
        let offset = board.cell * (index as f32 + 0.5);
        Run::new(letter, Face::Mono, board.small, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(board.grid_left + offset, board.letter_line()),
            Anchor::Center,
            ViewMarker::Lambda,
        );
        Run::new(letter, Face::Mono, board.small, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(board.row_letter_x, board.row_letter_line(index)),
            Anchor::East,
            ViewMarker::Lambda,
        );
    }

    // The running total under the grid.
    Run::new(SUM_HEAD.get(lang), Face::Ui, board.small, theme::TEXT_DIM).draw(
        ctx,
        Vec2::new(board.grid_left, board.sum_head_line()),
        Anchor::West,
        ViewMarker::Lambda,
    );
    Run::new("", Face::Mono, board.text * 1.3, theme::TEXT).draw(
        ctx,
        Vec2::new(board.grid_left, board.sum_line()),
        Anchor::West,
        (Part::Sum, ViewMarker::Lambda),
    );

    // The plot: its floor, the line at one, the curve, the bracket and the
    // probe.
    ctx.commands.spawn((
        Sprite {
            color: theme::GAP.with_alpha(0.35),
            custom_size: Some(Vec2::new(board.plot_w, 1.4)),
            ..default()
        },
        Transform::from_xyz(board.plot_x + board.plot_w / 2.0, board.plot_y, 0.4),
        ViewMarker::Lambda,
    ));
    let one = board.plot_y_of(1.0);
    ctx.commands.spawn((
        Sprite {
            color: theme::GAP.with_alpha(0.8),
            custom_size: Some(Vec2::new(board.plot_w, 1.6)),
            ..default()
        },
        Transform::from_xyz(board.plot_x + board.plot_w / 2.0, one, 0.6),
        ViewMarker::Lambda,
    ));
    Run::new("1", Face::Mono, board.small, theme::TEXT_DIM).draw(
        ctx,
        Vec2::new(board.plot_x - 10.0, board.plot_one_line()),
        Anchor::East,
        ViewMarker::Lambda,
    );
    for (value, label) in [(0.0, "0"), (START, "2")] {
        Run::new(label, Face::Mono, board.small, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(board.plot_x_of(value), board.tick_line()),
            Anchor::Center,
            ViewMarker::Lambda,
        );
    }
    Run::new(AXIS_X.get(lang), Face::Ui, board.small, theme::TEXT_DIM).draw(
        ctx,
        Vec2::new(board.plot_x + board.plot_w + 26.0, board.tick_line()),
        Anchor::West,
        ViewMarker::Lambda,
    );
    for index in 0..SEGMENTS {
        ctx.commands.spawn((
            Sprite {
                color: Color::NONE,
                custom_size: Some(Vec2::new(1.0, 2.0)),
                ..default()
            },
            Transform::from_xyz(board.plot_x, board.plot_y, 1.2),
            Shape::Curve { index },
            ViewMarker::Lambda,
        ));
    }
    ctx.commands.spawn((
        Sprite {
            color: Color::NONE,
            custom_size: Some(Vec2::new(1.0, 2.0)),
            ..default()
        },
        Transform::from_xyz(board.plot_x, board.plot_y - 10.0, 0.8),
        Shape::Bracket,
        ViewMarker::Lambda,
    ));
    ctx.commands.spawn((
        Sprite {
            color: Color::NONE,
            custom_size: Some(Vec2::new(2.0, 1.0)),
            ..default()
        },
        Transform::from_xyz(board.plot_x, board.plot_y, 1.4),
        Shape::Probe,
        ViewMarker::Lambda,
    ));
    ctx.commands.spawn((
        Sprite {
            color: Color::NONE,
            custom_size: Some(Vec2::splat(11.0)),
            ..default()
        },
        Transform::from_xyz(board.plot_x, one, 1.6)
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)),
        Shape::Root,
        ViewMarker::Lambda,
    ));

    // The algebra column and the line about the bracket.
    Run::new(ALG_HEAD.get(lang), Face::Ui, board.small, theme::TEXT_DIM).draw(
        ctx,
        Vec2::new(board.alg_x, board.alg_head_line()),
        Anchor::West,
        ViewMarker::Lambda,
    );
    for line in 0..4 {
        Run::new("", Face::Ui, board.text, theme::TEXT_SECONDARY).draw(
            ctx,
            Vec2::new(board.alg_x, board.alg_line(line)),
            Anchor::West,
            (Part::Algebra { line }, ViewMarker::Lambda),
        );
    }
    Run::new("", Face::Ui, board.small, theme::TEXT_DIM).draw(
        ctx,
        Vec2::new(board.alg_x, board.bracket_head_line()),
        Anchor::West,
        (Part::BracketHead, ViewMarker::Lambda),
    );
    Run::new("", Face::Mono, board.text, theme::TEXT_SECONDARY).draw(
        ctx,
        Vec2::new(board.alg_x, board.bracket_line()),
        Anchor::West,
        (Part::Bracket, ViewMarker::Lambda),
    );

    // The reading line under the plot, and the three lines at the bottom.
    Run::new("", Face::Ui, board.small * 1.05, theme::TEXT_SECONDARY).draw(
        ctx,
        Vec2::new(board.plot_x, board.read_line()),
        Anchor::West,
        (Part::Read, ViewMarker::Lambda),
    );
    for (part, y, size, color) in [
        (
            Part::Strip,
            board.strip_y,
            board.text * 1.08,
            theme::TEXT_SECONDARY,
        ),
        (Part::Note, board.note_y, board.text, theme::TEXT_DIM),
        (Part::Closing, board.closing_y, board.text, theme::TEXT_DIM),
    ] {
        Run::new("", Face::Ui, size, color).draw(
            ctx,
            Vec2::new(board.label_x - 4.0, y),
            Anchor::West,
            (part, ViewMarker::Lambda),
        );
    }
}

/// Fills the grid, the curve and the algebra as the replay runs.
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
    let example = state.example();

    for (shape, mut sprite, mut transform) in &mut shapes {
        match *shape {
            Shape::Cell { cell } => {
                sprite.color = if step.cell == Some(cell) {
                    theme::ACCENT.with_alpha(0.30)
                } else if step.scored > cell {
                    theme::WARM.with_alpha(0.14)
                } else {
                    theme::GAP.with_alpha(0.16)
                };
                let lift = if step.cell == Some(cell) { 2.0 } else { 0.4 };
                transform.translation.z = lift;
            }
            Shape::Curve { index } => {
                // The curve appears with the search: act one is still working
                // out its slope.
                if stage == Stage::Ask || stage == Stage::Score {
                    sprite.color = Color::NONE;
                    continue;
                }
                let from = curve_point(&board, example, index);
                let to = curve_point(&board, example, index + 1);
                // Leave the frame rather than flatten against its edge.
                let inside = example.curve(START * index as f64 / SEGMENTS as f64)
                    <= F_HIGH
                    && example.curve(START * (index + 1) as f64 / SEGMENTS as f64)
                        <= F_HIGH;
                if !inside {
                    sprite.color = Color::NONE;
                    continue;
                }
                let length = from.distance(to);
                transform.translation =
                    Vec3::new((from.x + to.x) / 2.0, (from.y + to.y) / 2.0, 1.2);
                transform.rotation =
                    Quat::from_rotation_z((to.y - from.y).atan2(to.x - from.x));
                sprite.custom_size = Some(Vec2::new(length.max(1.0), 2.6));
                sprite.color = theme::WARM;
            }
            Shape::Bracket => {
                let Some((low, high)) = trace.bracket(tick) else {
                    sprite.color = Color::NONE;
                    continue;
                };
                let from = board.plot_x_of(low);
                let to = board.plot_x_of(high);
                // Once the bracket is a few pixels wide it stops being a bar
                // and starts being noise: the diamond says the same thing.
                if to - from < 4.0 {
                    sprite.color = Color::NONE;
                    continue;
                }
                transform.translation =
                    Vec3::new((from + to) / 2.0, board.plot_y - 10.0, 0.8);
                sprite.custom_size = Some(Vec2::new(to - from, 5.0));
                sprite.color = theme::ACCENT.with_alpha(0.85);
            }
            Shape::Probe => {
                let Some(probe) = step.probe else {
                    sprite.color = Color::NONE;
                    continue;
                };
                let point = trace.step(tick).point;
                let top = board.plot_y_of(step.value);
                transform.translation =
                    Vec3::new(board.plot_x_of(point), (board.plot_y + top) / 2.0, 1.4);
                sprite.custom_size = Some(Vec2::new(1.6, (top - board.plot_y).max(4.0)));
                sprite.color = if probe == 0 {
                    theme::TEXT_SECONDARY
                } else {
                    theme::ACCENT.with_alpha(0.7)
                };
            }
            Shape::Root => {
                let shown = stage == Stage::Report && trace.exact().is_some();
                if !shown {
                    sprite.color = Color::NONE;
                    continue;
                }
                let value = trace.exact().unwrap_or(0.0);
                transform.translation =
                    Vec3::new(board.plot_x_of(value), board.plot_y_of(1.0), 1.6);
                sprite.color = theme::TEXT;
            }
        }
    }

    for (part, mut text, mut color, mut transform) in &mut parts {
        match *part {
            Part::Value { cell } => {
                color.0 = if step.cell == Some(cell) {
                    theme::TEXT
                } else if is_match(cell) {
                    theme::TEXT_SECONDARY
                } else {
                    theme::TEXT_DIM
                };
            }
            Part::Sum => {
                let wanted = lambda::show(step.running);
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = if step.running < 0.0 {
                    theme::ACCENT
                } else {
                    theme::WARM
                };
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(board.grid_left, board.sum_line()),
                    Anchor::West,
                    board.text * 1.3,
                );
            }
            Part::Algebra { line } => {
                let wanted = algebra_text(trace, tick, line, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = if line == 3 && trace.found(tick) {
                    theme::ACCENT
                } else if line == 0 {
                    theme::TEXT
                } else {
                    theme::TEXT_SECONDARY
                };
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    Vec2::new(board.alg_x, board.alg_line(line)),
                    Anchor::West,
                    board.text,
                );
            }
            Part::Bracket => {
                // Mono font, so this line can only ever hold ASCII. When no
                // root exists the whole block stays out of the way and the
                // reading line says why in words.
                let wanted = match trace.bracket(tick) {
                    Some((low, high)) => format!(
                        "{} .. {}  ({})",
                        lambda::fixed(low),
                        lambda::fixed(high),
                        lambda::precise(trace.width(tick))
                    ),
                    None => String::new(),
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = theme::TEXT;
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(board.alg_x, board.bracket_line()),
                    Anchor::West,
                    board.text,
                );
            }
            Part::BracketHead => {
                let wanted = if trace.bracket(tick).is_some() {
                    BRACKET_HEAD.get(lang).to_owned()
                } else {
                    String::new()
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    Vec2::new(board.alg_x, board.bracket_head_line()),
                    Anchor::West,
                    board.small,
                );
            }
            Part::Read => {
                let wanted = read_text(trace, tick, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    Vec2::new(board.plot_x, board.read_line()),
                    Anchor::West,
                    board.small * 1.05,
                );
            }
            Part::Strip => {
                let wanted = strip_text(trace, tick, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    Vec2::new(board.label_x - 4.0, board.strip_y),
                    Anchor::West,
                    board.text * 1.08,
                );
            }
            Part::Note => {
                let wanted = note_text(trace, tick, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    Vec2::new(board.label_x - 4.0, board.note_y),
                    Anchor::West,
                    board.text,
                );
            }
            Part::Closing => {
                let wanted = if stage == Stage::Report {
                    closing_text(trace, tick, lang)
                } else {
                    String::new()
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use helixplay_core::lambda::EXAMPLES;

    fn state(index: usize) -> State {
        let mut state = State::new(&Options::default());
        state.index = index;
        state.rebuild();
        state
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
                    assert!(
                        !read_text(&state.trace, tick, lang).trim().is_empty(),
                        "{}: read {tick} in {lang:?}",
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
            algebra_text(&state.trace, 0, 0, Lang::Zh),
            "f(λ) = 0.25e^λ + 0.75e^-λ"
        );
        assert_eq!(algebra_text(&state.trace, 20, 1, Lang::Zh), "");
        let last = state.trace.timeline_len() - 1;
        assert!(algebra_text(&state.trace, last, 2, Lang::Zh).contains("u = 1 或 3"));
        assert!(algebra_text(&state.trace, last, 3, Lang::Zh).contains("1.0986"));
    }

    #[test]
    fn the_closing_line_names_the_root() {
        let plain = state(0);
        let closing = closing_text(&plain.trace, plain.timeline_len() - 1, Lang::Zh);
        assert!(closing.contains("ln 3 / 1 = 1.0986"), "{closing}");
        let doubled_trace = state(1).trace;
        let doubled =
            closing_text(&doubled_trace, doubled_trace.timeline_len() - 1, Lang::Zh);
        assert!(doubled.contains("ln 3 / 2 = 0.5493"), "{doubled}");
    }

    #[test]
    fn the_shifted_table_says_there_is_no_root() {
        let state = state(2);
        let last = state.trace.timeline_len() - 1;
        let closing = closing_text(&state.trace, state.timeline_len() - 1, Lang::Zh);
        assert!(closing.contains("0.5"), "{closing}");
        assert!(!closing.contains("ln 3"), "{closing}");
        assert!(report_text(&state.trace, last, Lang::Zh).contains("不存在"));
        // The bracket readout has to say so as well, not print a stale zero.
        assert_eq!(read_text(&state.trace, last, Lang::Zh), "没有正根");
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

    #[test]
    fn the_statistics_carry_the_sum_the_root_and_the_width() {
        let state = state(0);
        let rows = state.stats(0, Lang::Zh);
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0], "格 0/16");
        assert_eq!(rows[1], "期望分数 0");
        // The root is only announced once the walk has finished.
        assert_eq!(rows[2], "λ -");
        let last = state.timeline_len() - 1;
        let rows = state.stats(last, Lang::Zh);
        assert_eq!(rows[0], "格 16/16");
        assert_eq!(rows[1], "期望分数 -0.5");
        assert_eq!(rows[2], "λ 1.0986");
        assert!(rows[3].starts_with("区间宽"));
    }

    #[test]
    fn the_plain_curve_fits_and_the_dip_shows() {
        let board = Board::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE));
        let plain = EXAMPLES[0];
        // Every sampled point of every table has to land inside the frame,
        // even the ones the clamp is not needed for.
        for example in EXAMPLES {
            for index in 0..=SEGMENTS {
                let point = curve_point(&board, example, index);
                assert!(
                    point.x >= board.plot_x - 0.01
                        && point.x <= board.plot_x + board.plot_w + 0.01,
                    "{}: x {}",
                    example.id,
                    point.x
                );
                assert!(
                    point.y >= board.plot_y - 0.01
                        && point.y <= board.plot_y + board.plot_h + 0.01,
                    "{}: y {}",
                    example.id,
                    point.y
                );
            }
        }
        // The standard table's curve has to come back up inside the frame, not
        // flatten against the top edge.
        let top = board.plot_y_of(plain.curve(START));
        assert!(top < board.plot_y + board.plot_h - 10.0, "{top}");
        // And the dip has to be deep enough to see, not one pixel under the
        // line it is supposed to cross again.
        let mut lowest = f64::MAX;
        for index in 0..=SEGMENTS {
            lowest = lowest.min(plain.curve(START * index as f64 / SEGMENTS as f64));
        }
        let dip = board.plot_y_of(1.0) - board.plot_y_of(lowest);
        assert!(dip > 12.0, "{dip}");
    }

    #[test]
    fn the_bracket_narrows_inside_the_axis() {
        let board = Board::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE));
        for index in [0, 1] {
            let trace = lambda::trace(EXAMPLES[index]);
            let (low, high) = trace.bracket(trace.timeline_len() - 1).unwrap();
            assert!(board.plot_x_of(low) >= board.plot_x - 0.01);
            assert!(board.plot_x_of(high) <= board.plot_x + board.plot_w + 0.01);
            assert!(board.plot_x_of(low) < board.plot_x_of(high));
        }
    }

    #[test]
    fn the_columns_clear_the_lines_under_them() {
        let board = Board::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE));
        // The grid sits between the heading and the running total.
        assert!(board.grid_top < board.head_y);
        assert!(board.cell_y(15) > board.sum_y);
        // The plot's floor clears the bracket bar, the axis numbers and the
        // reading line, in that order.
        assert!(board.plot_y - 10.0 > board.tick_y);
        assert!(board.tick_y > board.read_y);
        assert!(board.read_y > board.strip_y);
        // The three lines at the bottom keep their order.
        assert!(board.strip_y > board.note_y);
        assert!(board.note_y > board.closing_y);
        // The plot does not run into the algebra column.
        assert!(board.plot_x + board.plot_w < board.alg_x);
        // The bracket block sits under the last algebra line.
        assert!(board.alg_y(3) > board.bracket_y + 30.0);
    }

    #[test]
    fn the_grid_reads_matches_along_the_diagonal() {
        let state = state(0);
        let example = state.example();
        for cell in 0..CELLS {
            assert_eq!(example.score(cell) > 0, is_match(cell), "cell {cell}");
        }
    }
}
