//! Linkage disequilibrium: four haplotype cells, the residual independence
//! leaves behind, and the ceiling that residual is measured against.
//!
//! The table on the left is one population cut by two loci, counted in four
//! cells. `D` is what the product of the two allele frequencies does not
//! explain; `r^2` scales it so it reads as a squared correlation. The curve on
//! the right is the largest `r^2` those two frequencies could ever carry, and
//! the dot sits where this table lands on it. The third dataset lands on the
//! ceiling at 0.643: one cell is empty, `D` is maxed out, and 0.643 is all the
//! room there is.

use std::any::Any;

use bevy::prelude::*;
use helixplay_core::ld::{self, Example, HAPLOTYPES, Stage};
use helixsvg::Anchor;

use crate::cli::Options;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Loc, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Category, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// The table, the subtraction it feeds, the ratio and the curve that ratio is
/// plotted on: one chain read left to right, not a table with a panel beside
/// it. A stage.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Ld,
    name: Phrase::new("连锁不平衡", "Linkage disequilibrium"),
    subtitle: Phrase::new(
        "连锁不平衡 · r² 的上限",
        "r2 measures association, not linkage",
    ),
    tagline: Phrase::new(
        "上限由频率定，不由连锁定",
        "the ceiling comes from the frequencies",
    ),
    template: PAGE,
    category: Category::Population,
    aliases: &[
        "ld",
        "linkage-disequilibrium",
        "disequilibrium",
        "haplotype",
    ],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

const HANDOUT_1: Phrase = Phrase::new(
    "连锁不平衡这一名称两端都容易误解：检出它既不说明两个位点在一条染色体上，也不说明群体不处于平衡。它只说明四种单倍型的频率不按各自频率之积分布。",
    "Linkage disequilibrium is misread at both ends of its name: it shows neither that two loci share a chromosome nor that the population is out of equilibrium. It shows only that the four haplotype frequencies do not equal the products of allele frequencies.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "偏离量记为 D。D 随等位频率变化，故再除以两个位点频率的方差并开方，得 r，即两列 0/1 数据的相关系数。",
    "The deviation is D. D moves with allele frequency, so divide by the variance at the two loci and take the square root: r, the correlation coefficient of two columns of zeros and ones.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "r² 到不了 1，除非两个位点频率相等或互补；否则四格会在相关系数到顶前就不够分。第三个样例 AB 格为空，D 已到上限，r² 仍只有 0.643——那是该频率下的满分。",
    "r² cannot reach 1 unless the two loci have equal or complementary frequencies; otherwise the four cells run out of room first. In the third example AB is empty, D is at its ceiling, and r² is still 0.643 - a full score at those frequencies.",
);

const TABLE_NOTE: Phrase =
    Phrase::new("行 位点一 · 列 位点二", "rows locus 1, columns locus 2");
const FORMULA_HEAD: Phrase = Phrase::new("差出来的那一点", "what is left over");
const RATIO_HEAD: Phrase = Phrase::new("r²", "r2");
const CEILING_HEAD: Phrase = Phrase::new("上限", "ceiling");
const POINT_NOTE: Phrase = Phrase::new("四格落在哪", "where this table lands");
const STAT_FREQ: Phrase = Phrase::new("p_A / p_B", "p_A / p_B");
const STAT_RESIDUAL: Phrase = Phrase::new("D", "D");
const STAT_RATIO: Phrase = Phrase::new("r²", "r2");
const STAT_CEILING: Phrase = Phrase::new("上限", "ceiling");

/// Where everything sits on the default 1600x900 canvas.
#[derive(Clone, Copy)]
pub struct Board {
    /// Left edge of the row labels.
    pub row_label_x: f32,
    /// Centre of each of the two columns.
    pub cell_x: [f32; 2],
    /// Height of the column headings.
    pub head_y: f32,
    /// Small line above them.
    pub note_y: f32,
    /// Centre of the first row.
    pub top_y: f32,
    /// Distance between rows.
    pub row_gap: f32,
    /// Right edge of the row-variance label (`p_A`).
    pub row_edge_x: f32,
    /// Centre of the column-variance label (`p_B`), under the table.
    pub col_edge_y: f32,
    /// Left edge of the formula column.
    pub formula_x: f32,
    /// Height of its heading.
    pub formula_y: f32,
    /// Height of the `D = f_AB - p_A p_B` line.
    pub formula_line_y: f32,
    /// Height of the worked line `= 0.500 - 0.250`.
    pub worked_y: f32,
    /// Height of the `D = ...` line.
    pub residual_y: f32,
    /// Left edge of the ratio column.
    pub ratio_x: f32,
    /// Height of the `r^2` heading and its value.
    pub ratio_y: f32,
    /// Left edge of the ceiling readout.
    pub ceiling_x: f32,
    /// Left edge of the plot's vertical axis.
    pub plot_x: f32,
    /// Width of the plot.
    pub plot_w: f32,
    /// Bottom of the plot (`r^2 = 0`).
    pub plot_y: f32,
    /// Height of the plot (`r^2 = 1` at the top).
    pub plot_h: f32,
    /// Height of the line under the plot.
    pub point_note_y: f32,
    /// Height of the arithmetic line.
    pub strip_y: f32,
    /// Height of the sentence under it.
    pub note_line_y: f32,
    /// Height of the closing sentence.
    pub closing_y: f32,
    /// Font size for values.
    pub text: f32,
    /// Font size for headings and labels.
    pub small: f32,
}

impl Board {
    /// Places the table, the formula, the ceiling plot and the lines below.
    ///
    /// The four stations are read in order — cells, subtraction, ratio, curve —
    /// so they are spread across the stage at fixed steps from its left edge
    /// instead of being pinned to numbers of their own. The plot takes whatever
    /// is left at the right, which is why it is the last thing measured: a
    /// wider window lengthens the curve, it does not move the table.
    pub fn compute(frame: &Frame) -> Self {
        let head = frame.head;
        let plot_y = frame.foot.strip + 32.0;
        let plot_x = 400.0;
        Self {
            row_label_x: frame.left(),
            cell_x: [frame.left() + 120.0, frame.left() + 270.0],
            head_y: head - 58.0,
            note_y: head - 26.0,
            top_y: head - 106.0,
            row_gap: 52.0,
            row_edge_x: frame.left() + 380.0,
            col_edge_y: head - 198.0,
            formula_x: -240.0,
            formula_y: head,
            formula_line_y: head - 36.0,
            worked_y: head - 74.0,
            residual_y: head - 118.0,
            ratio_x: 100.0,
            ratio_y: head,
            ceiling_x: 260.0,
            plot_x,
            plot_w: (frame.safe.max.x - plot_x - 6.0).max(120.0),
            plot_y,
            plot_h: (head - 94.0 - plot_y).max(80.0),
            point_note_y: frame.foot.strip - 32.0,
            strip_y: frame.foot.strip,
            note_line_y: frame.foot.note,
            closing_y: frame.foot.closing,
            text: 20.0,
            small: 15.0,
        }
    }

    /// Centre of one table row.
    pub fn row_y(&self, row: usize) -> f32 {
        self.top_y - row as f32 * self.row_gap
    }

    /// Horizontal position of a second-locus frequency on the plot.
    pub fn x_of(&self, second: f64) -> f32 {
        self.plot_x + self.plot_w * second as f32
    }

    /// Vertical position of an `r^2` on the plot.
    pub fn y_of(&self, ratio: f64) -> f32 {
        self.plot_y + self.plot_h * ratio.clamp(0.0, 1.0) as f32
    }
}

/// Which example is on screen and what the walk has made of it.
pub struct State {
    index: usize,
    trace: ld::Trace,
    board: Board,
    window: Vec2,
    revision: u64,
}

impl State {
    /// Opens on a block that is a block.
    pub fn new(_options: &Options) -> Self {
        let index = 0;
        let trace = ld::trace(ld::EXAMPLES[index]);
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

    /// Current example.
    fn example(&self) -> &'static Example {
        ld::EXAMPLES[self.index]
    }

    /// Rebuilds the run after the example changed.
    fn rebuild(&mut self) {
        self.trace = ld::trace(self.example());
        self.board = Board::compute(&Frame::of(self.window, PAGE));
        self.revision += 1;
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Ld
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
            Stage::Table => Phase::Count,
            Stage::Edges | Stage::Residual => Phase::Ratio,
            Stage::Ratio | Stage::Ceiling => Phase::Classify,
        }
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let example = self.trace.example;
        let frequencies = format!(
            "{} / {}",
            ld::fixed(ld::milli(example.first())),
            ld::fixed(ld::milli(example.second()))
        );
        vec![
            format!("{} {frequencies}", STAT_FREQ.get(lang)),
            format!(
                "{} {}",
                STAT_RESIDUAL.get(lang),
                if self.trace.residual_shown(tick) {
                    ld::signed(ld::milli(example.residual()))
                } else {
                    "-".to_owned()
                }
            ),
            format!(
                "{} {}",
                STAT_RATIO.get(lang),
                match (self.trace.ratio_shown(tick), example.r2()) {
                    (true, Some(value)) => ld::fixed(ld::milli(value)),
                    _ => "-".to_owned(),
                }
            ),
            format!(
                "{} {}",
                STAT_CEILING.get(lang),
                match (self.trace.ceiling_shown(tick), example.ceiling()) {
                    (true, Some(value)) => ld::fixed(ld::milli(value)),
                    _ => "-".to_owned(),
                }
            ),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let example = self.trace.example;
        match self.trace.stage(tick) {
            Stage::Ask => match lang {
                Lang::Zh => example.question.to_owned(),
                Lang::En => example.question_en.to_owned(),
            },
            Stage::Table => {
                let cells = (0..HAPLOTYPES)
                    .map(|cell| ld::fixed(ld::milli(example.frequency(cell))))
                    .collect::<Vec<_>>()
                    .join(" / ");
                match lang {
                    Lang::Zh => format!(
                        "100 条单倍型落进四格：AB {cells}。一格一个数，这就是全部输入。",
                    ),
                    Lang::En => format!(
                        "a hundred haplotypes fall into four cells: AB {cells}. That is the whole input."
                    ),
                }
            }
            Stage::Edges => match lang {
                Lang::Zh => format!(
                    "边缘频率：位点一 {}，位点二 {}。两个数各自只用到两格。",
                    ld::fixed(ld::milli(example.first())),
                    ld::fixed(ld::milli(example.second()))
                ),
                Lang::En => format!(
                    "the edges: locus 1 at {}, locus 2 at {}. Each number uses two cells and ignores the other two.",
                    ld::fixed(ld::milli(example.first())),
                    ld::fixed(ld::milli(example.second()))
                ),
            },
            Stage::Residual => match lang {
                Lang::Zh => format!(
                    "如果两个位点互不相干，AB 该有 {}；实际 {}，差 {}。",
                    ld::fixed(ld::milli(example.expected())),
                    ld::fixed(ld::milli(example.frequency(ld::BOTH))),
                    ld::signed(ld::milli(example.residual()))
                ),
                Lang::En => format!(
                    "if the loci were unrelated AB would sit at {}; it sits at {}, a gap of {}.",
                    ld::fixed(ld::milli(example.expected())),
                    ld::fixed(ld::milli(example.frequency(ld::BOTH))),
                    ld::signed(ld::milli(example.residual()))
                ),
            },
            Stage::Ratio => match lang {
                Lang::Zh => format!(
                    "D 随频率变，除以两个位点各自的方差，r² = {}——它是两列 0/1 数据的相关系数平方。",
                    match example.r2() {
                        Some(value) => ld::fixed(ld::milli(value)),
                        None => "-".to_owned(),
                    }
                ),
                Lang::En => format!(
                    "D moves with the frequencies, so divide by both variances: r2 = {}, the squared correlation of two 0/1 columns.",
                    match example.r2() {
                        Some(value) => ld::fixed(ld::milli(value)),
                        None => "-".to_owned(),
                    }
                ),
            },
            Stage::Ceiling => match lang {
                Lang::Zh => format!(
                    "但这个频率组合能到多高？四格不能为负，顶就是 {}。{}",
                    match example.ceiling() {
                        Some(value) => ld::fixed(ld::milli(value)),
                        None => "-".to_owned(),
                    },
                    if example.at_ceiling() {
                        "这张表已经顶到它了。"
                    } else {
                        "这张表只走到一半路。"
                    }
                ),
                Lang::En => format!(
                    "but how high could this pair of frequencies go? No cell may be negative, so the ceiling is {}. {}",
                    match example.ceiling() {
                        Some(value) => ld::fixed(ld::milli(value)),
                        None => "-".to_owned(),
                    },
                    if example.at_ceiling() {
                        "This table is sitting on it."
                    } else {
                        "This table is only part of the way up."
                    }
                ),
            },
            Stage::Report => report_text(&self.trace, lang),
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
        ld::EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % ld::EXAMPLES.len();
        self.rebuild();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = ld::EXAMPLES.iter().position(|entry| entry.id == id) else {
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

/// The closing sentence for the example on screen.
fn report_text(trace: &ld::Trace, lang: Lang) -> String {
    if trace.example.at_ceiling() {
        match lang {
            Lang::Zh => {
                "D 到顶不代表 r² 到顶：频率一错开，满格就落在 1 下面。".to_owned()
            }
            Lang::En => {
                "a maximal D is not a maximal r2: once the two frequencies part, a full score sits below one."
                    .to_owned()
            }
        }
    } else {
        match lang {
            Lang::Zh => "r² 小不代表没关系：先看这个频率组合能到多高，再谈强弱。".to_owned(),
            Lang::En => {
                "a small r2 is not a missing association: ask how high those frequencies could go first."
                    .to_owned()
            }
        }
    }
}

/// One cell's text: the count, then its share.
fn cell_text(trace: &ld::Trace, tick: usize, cell: usize) -> String {
    if !trace.cells_shown(tick) {
        return String::new();
    }
    format!(
        "{}   {}",
        trace.example.counts[cell],
        ld::fixed(ld::milli(trace.example.frequency(cell)))
    )
}

/// A row or column edge frequency.
fn edge_text(trace: &ld::Trace, tick: usize, which: usize) -> String {
    if !trace.edges_shown(tick) {
        return String::new();
    }
    let value = if which == 0 {
        trace.example.first()
    } else {
        trace.example.second()
    };
    ld::fixed(ld::milli(value))
}

/// The worked line under the formula: `0.500 - 0.250`.
fn worked_text(trace: &ld::Trace, tick: usize) -> String {
    if !trace.residual_shown(tick) {
        return String::new();
    }
    format!(
        "= {} - {}",
        ld::fixed(ld::milli(trace.example.frequency(ld::BOTH))),
        ld::fixed(ld::milli(trace.example.expected()))
    )
}

/// `D = +0.250`.
fn residual_text(trace: &ld::Trace, tick: usize) -> String {
    if !trace.residual_shown(tick) {
        return String::new();
    }
    format!("D = {}", ld::signed(ld::milli(trace.example.residual())))
}

/// `r^2` itself.
fn ratio_text(trace: &ld::Trace, tick: usize) -> String {
    if !trace.ratio_shown(tick) {
        return String::new();
    }
    match trace.example.r2() {
        Some(value) => ld::fixed(ld::milli(value)),
        None => "-".to_owned(),
    }
}

/// The largest `r^2` these frequencies allow.
fn ceiling_text(trace: &ld::Trace, tick: usize) -> String {
    if !trace.ceiling_shown(tick) {
        return String::new();
    }
    match trace.example.ceiling() {
        Some(value) => ld::fixed(ld::milli(value)),
        None => "-".to_owned(),
    }
}

/// The arithmetic line: the division the ratio is.
fn strip_text(trace: &ld::Trace, tick: usize) -> String {
    if !trace.ratio_shown(tick) {
        return String::new();
    }
    let example = trace.example;
    let Some(ratio) = example.r2() else {
        return String::new();
    };
    let residual = example.residual();
    let denominator = example.first()
        * (1.0 - example.first())
        * example.second()
        * (1.0 - example.second());
    // Four decimals here: the first example divides 0.0625 by 0.0625, and
    // rounding both to 0.063 would look like the division was skipped.
    format!(
        "r^2 = D^2 / (p_A q_A p_B q_B) = {:.4} / {:.4} = {}",
        residual * residual,
        denominator,
        ld::fixed(ld::milli(ratio))
    )
}

/// The sentence under the arithmetic: what the ceiling means here.
///
/// The empty-cell count is read off the table, not assumed: one dataset here
/// empties two cells and another only one, and the first version of this line
/// said "one cell is empty" for both (LESSONS §53).
fn note_text(trace: &ld::Trace, tick: usize, lang: Lang) -> String {
    if !trace.ceiling_shown(tick) {
        return String::new();
    }
    let example = trace.example;
    let ceiling = example.ceiling().unwrap_or(1.0);
    let ratio = example.r2().unwrap_or(0.0);
    if example.at_ceiling() {
        let empty = example.counts.iter().filter(|count| **count == 0).count();
        let room = match (lang, empty) {
            (Lang::Zh, 0) => "没有一格是空的".to_owned(),
            (Lang::Zh, 1) => "AB 一格是空的".to_owned(),
            (Lang::Zh, many) => format!("{many} 格是空的"),
            (Lang::En, 0) => "no cell is empty".to_owned(),
            (Lang::En, 1) => "AB is empty".to_owned(),
            (Lang::En, many) => format!("{many} cells are empty"),
        };
        match lang {
            Lang::Zh => format!(
                "{room}，D 只能到 {}，r² 也只能到 {}——{} 已经是满格。",
                ld::signed(ld::milli(bound(example))),
                ld::fixed(ld::milli(ceiling)),
                ld::fixed(ld::milli(ratio))
            ),
            Lang::En => format!(
                "{room}, so D stops at {} and r2 at {} - {} is the whole score.",
                ld::signed(ld::milli(bound(example))),
                ld::fixed(ld::milli(ceiling)),
                ld::fixed(ld::milli(ratio))
            ),
        }
    } else {
        match lang {
            Lang::Zh => format!(
                "这个频率组合的顶是 {}，这一页只走到 {}。",
                ld::fixed(ld::milli(ceiling)),
                ld::fixed(ld::milli(ratio))
            ),
            Lang::En => format!(
                "the ceiling at these frequencies is {}, and this table reaches {}.",
                ld::fixed(ld::milli(ceiling)),
                ld::fixed(ld::milli(ratio))
            ),
        }
    }
}

/// The extreme `D` this table's frequencies permit, signed like the residual.
fn bound(example: &Example) -> f64 {
    let first = example.first();
    let second = example.second();
    let above = (first * (1.0 - second)).min((1.0 - first) * second);
    let below = (first * second).min((1.0 - first) * (1.0 - second));
    if example.residual() < 0.0 {
        -below
    } else {
        above
    }
}

/// The closing sentence under the table: the lesson that outlives this table.
fn closing_text(trace: &ld::Trace, tick: usize, lang: Lang) -> String {
    if trace.stage(tick) != Stage::Report {
        return String::new();
    }
    if trace.example.at_ceiling() {
        match lang {
            Lang::Zh => "所以别拿它跟别的频率组合直接比：先换算到各自的上限。".to_owned(),
            Lang::En => {
                "so do not compare it with a pair at other frequencies: convert to each one's ceiling first."
                    .to_owned()
            }
        }
    } else {
        match lang {
            Lang::Zh => "这个小数只回答一半问题，另一半是：那个位置的上限是多少。".to_owned(),
            Lang::En => {
                "the number answers half the question; the other half is what that spot could reach."
                    .to_owned()
            }
        }
    }
}

/// Marks the sync system moves and recolours.
#[derive(Component, Clone, Copy)]
pub enum Shape {
    /// The dot at `(p_B, r^2)` for the current table.
    Dot,
    /// The tick at `(p_B, ceiling)`.
    Top,
}

/// Texts the sync system rewrites.
#[derive(Component, Clone, Copy)]
pub enum Part {
    /// One of the four cells: count and share.
    Cell { cell: usize },
    /// The row edge (`p_A`) when `which` is 0, the column edge when 1.
    Edge { which: usize },
    /// The worked line `= 0.500 - 0.250`.
    Worked,
    /// The `D = ...` line.
    Residual,
    /// The `r^2` value.
    Ratio,
    /// The ceiling value.
    Ceiling,
    /// The arithmetic line under the plot.
    Strip,
    /// The sentence under it.
    Note,
    /// The closing sentence, only on the last tick.
    Closing,
}

/// Which face a label is set in.
fn face(mono: bool) -> Face {
    if mono { Face::Mono } else { Face::Ui }
}

/// The baseline of a line given by its vertical middle.
fn line(at: Vec2, mono: bool, size: f32) -> Vec2 {
    Vec2::new(at.x, textgfx::baseline_of_middle(at.y, face(mono), size))
}

/// Spawns one line the sync system fills in later.
#[allow(clippy::too_many_arguments)]
fn spawn_text(
    ctx: &mut BuildCtx,
    mono: bool,
    size: f32,
    color: Color,
    anchor: Anchor,
    at: Vec2,
    part: Part,
) {
    Run::new("", face(mono), size, color).draw(
        ctx,
        line(at, mono, size),
        anchor,
        (part, ViewMarker::Ld),
    );
}

/// Spawns a label the sync system never touches.
#[allow(clippy::too_many_arguments)]
fn spawn_label(
    ctx: &mut BuildCtx,
    body: &str,
    mono: bool,
    size: f32,
    color: Color,
    anchor: Anchor,
    at: Vec2,
) {
    Run::new(body, face(mono), size, color).draw(
        ctx,
        line(at, mono, size),
        anchor,
        ViewMarker::Ld,
    );
}

fn draw(ctx: &mut BuildCtx, state: &State) {
    let board = state.board;
    let lang = ctx.lang;
    let text = board.text;
    let small = board.small;

    // What the rows and the columns are.
    spawn_label(
        ctx,
        TABLE_NOTE.get(lang),
        false,
        small * 1.15,
        theme::TEXT_DIM,
        Anchor::West,
        Vec2::new(board.row_label_x, board.note_y),
    );

    // Column headings: the second locus.
    for (column, body) in ["B", "b"].into_iter().enumerate() {
        spawn_label(
            ctx,
            body,
            false,
            text,
            theme::TEXT_SECONDARY,
            Anchor::Center,
            Vec2::new(board.cell_x[column], board.head_y),
        );
    }
    // Row headings: the first locus, on the same baseline as their cells.
    for (row, body) in ["A", "a"].into_iter().enumerate() {
        spawn_label(
            ctx,
            body,
            false,
            text,
            theme::TEXT_SECONDARY,
            Anchor::Center,
            Vec2::new(board.row_label_x, board.row_y(row)),
        );
    }

    // The four cells.
    for cell in 0..HAPLOTYPES {
        let (row, column) = (cell / 2, cell % 2);
        spawn_text(
            ctx,
            true,
            text,
            theme::TEXT,
            Anchor::Center,
            Vec2::new(board.cell_x[column], board.row_y(row)),
            Part::Cell { cell },
        );
    }

    // The row edge, at the end of the first row, and the column edge centred
    // under the two columns.
    spawn_text(
        ctx,
        true,
        small,
        theme::TEXT_DIM,
        Anchor::West,
        Vec2::new(board.row_edge_x, board.row_y(0)),
        Part::Edge { which: 0 },
    );
    spawn_text(
        ctx,
        true,
        small,
        theme::TEXT_DIM,
        Anchor::Center,
        Vec2::new((board.cell_x[0] + board.cell_x[1]) / 2.0, board.col_edge_y),
        Part::Edge { which: 1 },
    );

    // The formula column.
    spawn_label(
        ctx,
        FORMULA_HEAD.get(lang),
        false,
        small,
        theme::TEXT_DIM,
        Anchor::West,
        Vec2::new(board.formula_x, board.formula_y),
    );
    spawn_label(
        ctx,
        "D = f_AB - p_A p_B",
        true,
        text,
        theme::TEXT_SECONDARY,
        Anchor::West,
        Vec2::new(board.formula_x, board.formula_line_y),
    );
    spawn_text(
        ctx,
        true,
        text,
        theme::TEXT_SECONDARY,
        Anchor::West,
        Vec2::new(board.formula_x, board.worked_y),
        Part::Worked,
    );
    spawn_text(
        ctx,
        true,
        text * 1.3,
        theme::WARM,
        Anchor::West,
        Vec2::new(board.formula_x, board.residual_y),
        Part::Residual,
    );

    // The ratio column, with its ceiling beside it.
    spawn_label(
        ctx,
        RATIO_HEAD.get(lang),
        false,
        small,
        theme::TEXT_DIM,
        Anchor::West,
        Vec2::new(board.ratio_x, board.ratio_y),
    );
    spawn_text(
        ctx,
        true,
        text * 1.5,
        theme::ACCENT,
        Anchor::West,
        Vec2::new(board.ratio_x, board.ratio_y - 40.0),
        Part::Ratio,
    );
    spawn_label(
        ctx,
        CEILING_HEAD.get(lang),
        false,
        small,
        theme::TEXT_DIM,
        Anchor::West,
        Vec2::new(board.ceiling_x, board.ratio_y),
    );
    spawn_text(
        ctx,
        true,
        text * 1.2,
        theme::TEXT_SECONDARY,
        Anchor::West,
        Vec2::new(board.ceiling_x, board.ratio_y - 38.0),
        Part::Ceiling,
    );

    // The dot and the tick on the ceiling curve.
    ctx.commands.spawn((
        Sprite {
            color: theme::ACCENT,
            custom_size: Some(Vec2::splat(12.0)),
            ..default()
        },
        Transform::from_xyz(board.plot_x, board.plot_y, 2.0),
        Shape::Dot,
        ViewMarker::Ld,
    ));
    ctx.commands.spawn((
        Sprite {
            color: theme::WARM.with_alpha(0.6),
            custom_size: Some(Vec2::new(30.0, 2.0)),
            ..default()
        },
        Transform::from_xyz(board.plot_x, board.plot_y, 1.8),
        Shape::Top,
        ViewMarker::Ld,
    ));

    for (body, y) in [("0", board.plot_y), ("1", board.y_of(1.0))] {
        spawn_label(
            ctx,
            body,
            true,
            small,
            theme::TEXT_DIM,
            Anchor::East,
            Vec2::new(board.plot_x - 10.0, y),
        );
    }
    spawn_label(
        ctx,
        "p_B",
        true,
        small,
        theme::TEXT_DIM,
        Anchor::East,
        Vec2::new(board.plot_x + board.plot_w, board.plot_y - 20.0),
    );
    spawn_label(
        ctx,
        POINT_NOTE.get(lang),
        false,
        small,
        theme::TEXT_DIM,
        Anchor::West,
        Vec2::new(board.plot_x, board.point_note_y),
    );

    // The three lines under everything.
    spawn_text(
        ctx,
        true,
        small,
        theme::TEXT,
        Anchor::West,
        Vec2::new(board.row_label_x, board.strip_y),
        Part::Strip,
    );
    spawn_text(
        ctx,
        false,
        small,
        theme::TEXT_SECONDARY,
        Anchor::West,
        Vec2::new(board.row_label_x, board.note_line_y),
        Part::Note,
    );
    spawn_text(
        ctx,
        false,
        small,
        theme::ACCENT,
        Anchor::West,
        Vec2::new(board.row_label_x, board.closing_y),
        Part::Closing,
    );
}

/// Fills the table, the formula and the ceiling plot as the replay runs.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<Loc>,
    mut shapes: Query<(&Shape, &mut Sprite, &mut Transform)>,
    mut parts: Query<
        (&Part, &mut Text2d, &mut TextColor, &mut Transform),
        Without<Shape>,
    >,
    mut gizmos: Gizmos,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let board = state.board;
    let tick = playback.tick();
    let trace = &state.trace;
    let example = trace.example;
    let lang = loc.lang;

    for (shape, mut sprite, mut transform) in &mut shapes {
        match *shape {
            Shape::Dot => {
                let shown = trace.ratio_shown(tick);
                let ratio = example.r2().unwrap_or(0.0);
                transform.translation.x = board.x_of(example.second());
                transform.translation.y = board.y_of(ratio);
                sprite.color = if shown { theme::ACCENT } else { Color::NONE };
            }
            Shape::Top => {
                let shown = trace.ceiling_shown(tick);
                let top = example.ceiling().unwrap_or(1.0);
                transform.translation.x = board.x_of(example.second());
                transform.translation.y = board.y_of(top);
                sprite.color = if shown {
                    theme::WARM.with_alpha(0.8)
                } else {
                    Color::NONE
                };
            }
        }
    }

    // Axes, the curve, and the two marks that say where this table sits.
    let axis = theme::GAP;
    gizmos.line_2d(
        Vec2::new(board.plot_x, board.plot_y),
        Vec2::new(board.plot_x + board.plot_w, board.plot_y),
        axis,
    );
    gizmos.line_2d(
        Vec2::new(board.plot_x, board.plot_y),
        Vec2::new(board.plot_x, board.y_of(1.0) + 16.0),
        axis,
    );
    // The curve is the ceiling's own product, so it stays a faint backdrop
    // until the act that explains it (LESSONS §52).
    let curve = if trace.ceiling_shown(tick) {
        theme::ACCENT.with_alpha(0.55)
    } else {
        theme::ACCENT.with_alpha(0.16)
    };
    let first = example.first();
    let mut previous: Option<Vec2> = None;
    for step in 0..=120 {
        let second = f64::from(step) / 120.0;
        let Some(top) = ld::ceiling(first, second) else {
            previous = None;
            continue;
        };
        let point = Vec2::new(board.x_of(second), board.y_of(top));
        if let Some(last) = previous {
            gizmos.line_2d(last, point, curve);
        }
        previous = Some(point);
    }
    // The column this table sits in, so the dot reads against its own ceiling.
    if trace.ceiling_shown(tick) {
        let x = board.x_of(example.second());
        gizmos.line_2d(
            Vec2::new(x, board.plot_y),
            Vec2::new(x, board.y_of(example.ceiling().unwrap_or(1.0))),
            theme::WARM.with_alpha(0.35),
        );
    }

    for (part, mut text, mut color, mut transform) in &mut parts {
        match *part {
            Part::Cell { cell } => {
                set_value(&mut text.0, &cell_text(trace, tick, cell));
                // Born empty, so its width decides its left edge: the cell is
                // centred under its heading every frame.
                let (row, column) = (cell / 2, cell % 2);
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    line(
                        Vec2::new(board.cell_x[column], board.row_y(row)),
                        true,
                        board.text,
                    ),
                    Anchor::Center,
                    board.text,
                );
            }
            Part::Edge { which } => {
                let wanted = edge_text(trace, tick, which);
                let label = if which == 0 { "p_A " } else { "p_B " };
                let body = if wanted.is_empty() {
                    String::new()
                } else {
                    format!("{label}{wanted}")
                };
                set_value(&mut text.0, &body);
                if which == 1 {
                    let at = Vec2::new(
                        (board.cell_x[0] + board.cell_x[1]) / 2.0,
                        board.col_edge_y,
                    );
                    textgfx::place(
                        &mut transform,
                        &text.0,
                        Face::Mono,
                        line(at, true, board.small),
                        Anchor::Center,
                        board.small,
                    );
                }
                color.0 = theme::TEXT_SECONDARY;
            }
            Part::Worked => {
                set_value(&mut text.0, &worked_text(trace, tick));
            }
            Part::Residual => {
                set_value(&mut text.0, &residual_text(trace, tick));
            }
            Part::Ratio => {
                set_value(&mut text.0, &ratio_text(trace, tick));
            }
            Part::Ceiling => {
                set_value(&mut text.0, &ceiling_text(trace, tick));
                color.0 = if trace.ceiling_shown(tick) && example.at_ceiling() {
                    theme::WARM
                } else {
                    theme::TEXT_SECONDARY
                };
            }
            Part::Strip => {
                set_value(&mut text.0, &strip_text(trace, tick));
                color.0 = theme::TEXT;
            }
            Part::Note => {
                set_value(&mut text.0, &note_text(trace, tick, lang));
                color.0 = theme::TEXT_SECONDARY;
            }
            Part::Closing => {
                set_value(&mut text.0, &closing_text(trace, tick, lang));
                color.0 = theme::ACCENT;
            }
        }
    }
}

/// Writes `value` into `slot` only when it changed.
fn set_value(slot: &mut String, value: &str) {
    if slot != value {
        slot.clear();
        slot.push_str(value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(index: usize) -> State {
        let mut state = State::new(&Options::default());
        state.index = index;
        state.rebuild();
        state
    }

    #[test]
    fn the_cells_wait_for_the_table() {
        let trace = state(0).trace;
        assert_eq!(cell_text(&trace, 0, 0), "");
        assert_eq!(cell_text(&trace, 1, 0), "50   0.500");
        assert_eq!(cell_text(&trace, 1, 2), "0   0.000");
    }

    #[test]
    fn the_edges_wait_for_their_own_act() {
        let trace = state(2).trace;
        assert_eq!(edge_text(&trace, 1, 0), "");
        assert_eq!(edge_text(&trace, 2, 0), "0.600");
        assert_eq!(edge_text(&trace, 2, 1), "0.300");
    }

    #[test]
    fn the_residual_waits_for_the_subtraction() {
        let trace = state(2).trace;
        assert_eq!(worked_text(&trace, 2), "");
        assert_eq!(residual_text(&trace, 2), "");
        assert_eq!(worked_text(&trace, 3), "= 0.000 - 0.180");
        assert_eq!(residual_text(&trace, 3), "D = -0.180");
    }

    #[test]
    fn the_ratio_waits_for_the_division() {
        let trace = state(2).trace;
        assert_eq!(ratio_text(&trace, 3), "");
        assert_eq!(ratio_text(&trace, 4), "0.643");
    }

    /// §51/§52: nothing computed later may be on screen earlier.
    #[test]
    fn no_share_is_shown_before_its_act() {
        for index in 0..ld::EXAMPLES.len() {
            let trace = state(index).trace;
            for tick in 0..trace.timeline_len() {
                if !trace.ratio_shown(tick) {
                    assert_eq!(
                        ratio_text(&trace, tick),
                        "",
                        "example {index} tick {tick}"
                    );
                    assert_eq!(strip_text(&trace, tick), "");
                }
                if !trace.ceiling_shown(tick) {
                    assert_eq!(
                        ceiling_text(&trace, tick),
                        "",
                        "example {index} tick {tick}"
                    );
                    assert_eq!(note_text(&trace, tick, Lang::Zh), "");
                }
            }
        }
    }

    #[test]
    fn the_third_table_says_it_is_full_not_average() {
        let trace = state(2).trace;
        let note = note_text(&trace, 5, Lang::Zh);
        assert!(note.contains("满格"), "{note}");
        let report = report_text(&trace, Lang::Zh);
        assert!(report.contains("满格"), "{report}");
    }

    /// The empty-cell count is part of the claim, so it has to match the table.
    #[test]
    fn the_note_counts_the_empty_cells_it_has() {
        let block = note_text(&state(0).trace, 5, Lang::Zh);
        assert!(block.contains("2 格是空的"), "{block}");
        let capped = note_text(&state(2).trace, 5, Lang::Zh);
        assert!(capped.contains("AB 一格是空的"), "{capped}");
        for example in ld::EXAMPLES {
            let empty = example.counts.iter().filter(|count| **count == 0).count();
            if example.at_ceiling() {
                assert!(
                    empty > 0,
                    "{} is at its ceiling with no empty cell",
                    example.id
                );
            }
        }
    }

    #[test]
    fn the_block_lands_on_the_ceiling_too() {
        let trace = state(0).trace;
        assert_eq!(ratio_text(&trace, 4), "1.000");
        assert_eq!(ceiling_text(&trace, 5), "1.000");
        assert!(trace.example.at_ceiling());
    }

    #[test]
    fn the_independent_table_is_not_at_its_ceiling() {
        let trace = state(1).trace;
        assert_eq!(ratio_text(&trace, 4), "0.000");
        assert_eq!(ceiling_text(&trace, 5), "1.000");
        assert!(!trace.example.at_ceiling());
    }

    #[test]
    fn the_arithmetic_line_reproduces_the_ratio() {
        for index in 0..ld::EXAMPLES.len() {
            let trace = state(index).trace;
            let line = strip_text(&trace, 4);
            let example = trace.example;
            let ratio = ld::fixed(ld::milli(example.r2().expect("ratio")));
            assert!(line.ends_with(&ratio), "example {index}: {line}");
        }
    }

    #[test]
    fn every_line_is_empty_until_its_stage() {
        let trace = state(0).trace;
        assert_eq!(note_text(&trace, 0, Lang::Zh), "");
        assert_eq!(closing_text(&trace, 5, Lang::Zh), "");
        assert!(!closing_text(&trace, 6, Lang::Zh).is_empty());
    }

    #[test]
    fn the_layout_keeps_the_lines_clear_of_the_table() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let board = Board::compute(&frame);
        // The plot sits under the ratio it belongs to and above the line that
        // names it.
        assert!(board.plot_y + board.plot_h < board.ratio_y);
        assert!(board.plot_y > board.strip_y);
        // The three lines under everything are the frame's.
        assert!((board.strip_y - frame.foot.strip).abs() < 1e-4);
        assert!((board.note_line_y - frame.foot.note).abs() < 1e-4);
        assert!((board.closing_y - frame.foot.closing).abs() < 1e-4);
        // The table starts at the frame's left edge; the plot stops inside the
        // right one.
        assert!((board.row_label_x - frame.left()).abs() < 1e-4);
        assert!(board.plot_x + board.plot_w <= frame.safe.max.x);
        assert!(board.plot_x > board.formula_x);
    }

    #[test]
    fn the_dot_sits_on_the_curve_it_belongs_to() {
        for index in 0..ld::EXAMPLES.len() {
            let example = ld::EXAMPLES[index];
            let board = Board::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE));
            let x = board.x_of(example.second());
            let dot = board.y_of(example.r2().expect("ratio"));
            let top = board.y_of(example.ceiling().expect("ceiling"));
            assert!(dot <= top + 1e-3, "example {index} sits above its ceiling");
            assert!(x >= board.plot_x - 1e-3 && x <= board.plot_x + board.plot_w + 1e-3);
        }
    }
}
