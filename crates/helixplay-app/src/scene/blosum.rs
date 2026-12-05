//! Log-odds scores: where a substitution table comes from.
//!
//! The matrix screen reads scores off a finished table and says the table was
//! counted. This screen does the counting: six rows, ten columns, the fifteen
//! pairs of every column landing in a 4x4 grid, and then the two steps that
//! turn counts into scores - divide by how often the pair would meet by
//! chance, then take the log.
//!
//! The point is that a score is not a count. `E-E` is counted one more time
//! than `L-E` and scores `+0.2` against `-2.1`, because a pair of equal letters
//! is only half as likely to meet by chance as a pair of different ones.
//! Counting is the obvious wrong move; the ratio is what makes the table say
//! something about the block rather than about how common the letters are.

use std::any::Any;

use bevy::prelude::*;
use helixplay_core::blosum::{self, Counts, Example, LETTERS, ROWS, SIDE, Stage, Trace};
use helixsvg::Anchor;

use crate::cli::Options;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Loc, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Category, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// The block and the table it feeds are one picture in two panels, side by
/// side and centred, so one template with nothing in a right column.
const PAGE: Template = Template::FigureCaption;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Blosum,
    name: Phrase::new("对数几率", "Log-odds"),
    subtitle: Phrase::new("对数几率 · 一格分数怎么算", "how one score is computed"),
    tagline: Phrase::new(
        "分数是对数几率：观测频率与随机期望之比取对数",
        "A score is a log-odds: the observed frequency over the random expectation",
    ),
    template: PAGE,
    category: Category::Pairwise,
    aliases: &["blosum", "log-odds", "logodds", "blosum62", "scoring"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// Heading over the block.
const BLOCK_HEAD: Phrase = Phrase::new("数这一块", "counting this block");
/// Heading over the score grid.
const TABLE_HEAD: Phrase = Phrase::new("一格一个分", "one score per cell");

/// Statistics panel labels.
const COLUMN: Phrase = Phrase::new("列", "columns");
const PAIRS: Phrase = Phrase::new("对", "pairs");
const HIGHEST: Phrase = Phrase::new("最高", "top");
const LOWEST: Phrase = Phrase::new("最低", "bottom");
const MOST: Phrase = Phrase::new("最多", "most");
const UNSEEN: Phrase = Phrase::new("没出现", "unseen");

const HANDOUT_1: Phrase = Phrase::new(
    "右边这张表不是规定的，是从比对数据中统计出来的。六条序列排成十列，每列六个残基配成十五对，共一百五十对，落入十六个格子；把频率与随机期望相比取对数，就是分数。",
    "The matrix is not prescribed, it is counted. Six sequences aligned into ten columns give fifteen pairs per column, a hundred and fifty in all, falling into sixteen cells; the score is the log of the observed frequency over the random expectation.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "把出现次数直接当作分数会出错。E-E 比 L-E 只多一对，分数却从 -2.1 变为 +0.2：差别不在计数，而在随机情况下该出现多少次。",
    "Using counts as scores goes wrong. E-E is only one pair more common than L-E, yet its score runs from -2.1 to +0.2: what separates them is not how often they were seen but how often they would be seen by chance.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "三步：数对、除以期望、取 2*log2。观测与期望相等记 0 分，两倍记 +2。实用的矩阵由几十万个保守块统计而来，块先按 62% 一致性聚类；不聚类，对角线会被近缘序列灌满（见第二个样例）。",
    "Three steps: count pairs, divide by the expectation, take 2*log2. Equal to expectation scores 0, twice as often +2. Working matrices count hundreds of thousands of conserved blocks, clustered at 62% identity first; unclustered, the diagonal floods with close relatives, as in the second example.",
);

/// Room left of the 4x4 grid for the letters naming its rows.
const LABEL_PAD: f32 = 56.0;
/// Gap between the two panels.
const PANEL_GAP: f32 = 120.0;
/// Distance between block columns: wide enough that ten of them read as ten
/// columns rather than one run of letters, narrow enough to stay a block.
const BLOCK_STEP: f32 = 76.0;

/// Geometry of the block and the grid.
#[derive(Clone, Copy)]
pub struct Board {
    /// Centre of the first block column.
    pub block_left: f32,
    /// Distance between block columns.
    pub block_step: f32,
    /// Centre of the first block row.
    pub block_top: f32,
    /// Distance between block rows.
    pub block_gap: f32,
    /// Centre of the first grid column.
    pub grid_left: f32,
    /// Distance between grid columns.
    pub grid_step: f32,
    /// Centre of the first grid row.
    pub grid_top: f32,
    /// Distance between grid rows.
    pub grid_gap: f32,
    /// Size of one grid cell.
    pub cell: Vec2,
    /// Left edge of every full-width line: the footers.
    pub label_x: f32,
    /// Baseline of the two panel headings.
    pub heading_line: f32,
    /// Baseline of the column numbers and the grid's column headings.
    pub header_line: f32,
    /// Baseline of the arithmetic line.
    pub strip_line: f32,
    /// Baseline of the line under it.
    pub note_line: f32,
    /// Baseline of the closing line.
    pub closing_line: f32,
    /// Font size for grid numbers.
    pub number: f32,
    /// Font size for labels and captions.
    pub text: f32,
    /// Font size for column numbers.
    pub small: f32,
}

impl Board {
    /// Centres the two panels in the stage and puts the three lines on the
    /// frame's footer.
    ///
    /// Neither panel grows to fill the width: the block is ten columns of
    /// letters and the grid is four of numbers, and both get harder to read
    /// when they are spread apart. So the pair is laid out at its own size and
    /// the whole of it centred, which leaves equal margins instead of one
    /// stranded band on the right.
    pub fn compute(frame: &Frame, columns: usize) -> Self {
        let stage = frame.main;
        let heading_line = frame.head;
        let header_line = heading_line - 30.0;
        let top = header_line - 38.0;
        let grid_step = 100.0;
        let cell = Vec2::new(96.0, 62.0);
        let block_w = (columns.max(2) as f32 - 1.0) * BLOCK_STEP + 34.0;
        let grid_w = LABEL_PAD + 3.0 * grid_step + cell.x;
        let total = block_w + PANEL_GAP + grid_w;
        let left = stage.min.x + (stage.width() - total).max(0.0) * 0.5;
        Self {
            block_left: left + 17.0,
            block_step: BLOCK_STEP,
            block_top: top,
            block_gap: 44.0,
            grid_left: left + block_w + PANEL_GAP + LABEL_PAD + cell.x * 0.5,
            grid_step,
            grid_top: top - 2.0,
            grid_gap: 70.0,
            cell,
            label_x: frame.left(),
            heading_line,
            header_line,
            strip_line: frame.foot.strip,
            note_line: frame.foot.note,
            closing_line: frame.foot.closing,
            number: 20.0,
            text: 15.0,
            small: 12.0,
        }
    }

    /// Centre of one block column.
    pub fn block_x(&self, column: usize) -> f32 {
        self.block_left + column as f32 * self.block_step
    }

    /// Centre of one block row.
    pub fn block_y(&self, row: usize) -> f32 {
        self.block_top - row as f32 * self.block_gap
    }

    /// Height of the band marking the column being counted: the six rows plus
    /// the letters' own height, not six whole gaps.
    pub fn band(&self) -> f32 {
        (ROWS as f32 - 1.0) * self.block_gap + 30.0
    }

    /// Middle of the block, where the band sits.
    pub fn band_y(&self) -> f32 {
        self.block_top - (ROWS as f32 - 1.0) * self.block_gap * 0.5
    }

    /// Centre of one grid column.
    pub fn grid_x(&self, x: usize) -> f32 {
        self.grid_left + x as f32 * self.grid_step
    }

    /// Centre of one grid row.
    pub fn grid_y(&self, y: usize) -> f32 {
        self.grid_top - y as f32 * self.grid_gap
    }
}

/// Which example is on screen and what its block counts to.
pub struct State {
    index: usize,
    trace: Trace,
    board: Board,
    window: Vec2,
    revision: u64,
}

impl State {
    /// Opens on the block with no pair counted yet.
    pub fn new(_options: &Options) -> Self {
        let index = 0;
        let trace = blosum::trace(blosum::EXAMPLES[index]);
        let window = Vec2::new(1600.0, 900.0);
        let board =
            Board::compute(&Frame::of(window, PAGE), blosum::EXAMPLES[index].columns());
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
        blosum::EXAMPLES[self.index]
    }

    /// Rebuilds the run after the example changed.
    fn rebuild(&mut self) {
        self.trace = blosum::trace(self.example());
        self.board =
            Board::compute(&Frame::of(self.window, PAGE), self.example().columns());
        self.revision += 1;
    }

    /// Indices of the pair the strip works through.
    fn focal(&self) -> (usize, usize) {
        let (a, b) = self.example().focal;
        (
            blosum::index_of(a).expect("focal letter"),
            blosum::index_of(b).expect("focal letter"),
        )
    }

    /// Indices of the pair the closing line compares against.
    fn rival(&self) -> (usize, usize) {
        let (a, b) = self.example().rival;
        (
            blosum::index_of(a).expect("rival letter"),
            blosum::index_of(b).expect("rival letter"),
        )
    }
}

/// `LE`, the two letters of a pair, in table order.
fn pair_label(x: usize, y: usize) -> String {
    format!("{}{}", LETTERS[x], LETTERS[y])
}

/// `L–E`, the same pair with the dash the copy uses.
fn pair_speech(x: usize, y: usize) -> String {
    format!("{}–{}", LETTERS[x], LETTERS[y])
}

/// What a grid cell holds at this stage.
fn cell_text(counts: &Counts, stage: Stage, x: usize, y: usize) -> String {
    match stage {
        Stage::Ask | Stage::Count => counts.cells[x][y].to_string(),
        Stage::Share => format!("{:.3}", counts.share(x, y)),
        Stage::Log | Stage::Report => match counts.score(x, y) {
            Some(score) => format!("{score:+.1}"),
            None => "-inf".to_owned(),
        },
    }
}

/// The pair a column added the most of, for the narration.
fn biggest(counts: &Counts) -> ((usize, usize), u32) {
    let mut best = ((0, 0), 0);
    for x in 0..SIDE {
        for y in x..SIDE {
            if counts.cells[x][y] > best.1 {
                best = ((x, y), counts.cells[x][y]);
            }
        }
    }
    best
}

/// The pair holding the highest or lowest score, with that score.
fn extreme(counts: &Counts, want_high: bool) -> Option<((usize, usize), f64)> {
    let mut best: Option<((usize, usize), f64)> = None;
    for x in 0..SIDE {
        for y in x..SIDE {
            let Some(score) = counts.score(x, y) else {
                continue;
            };
            let better = match best {
                Some((_, seen)) => {
                    if want_high {
                        score > seen
                    } else {
                        score < seen
                    }
                }
                None => true,
            };
            if better {
                best = Some(((x, y), score));
            }
        }
    }
    best
}

/// How the near-zero count is said out loud.
fn near_line(near: usize, lang: Lang) -> String {
    match (near, lang) {
        (0, Lang::Zh) => "没有一格停在 0 附近".to_owned(),
        (0, Lang::En) => "no cell sits near zero".to_owned(),
        (1, Lang::Zh) => "1 格停在 0 附近".to_owned(),
        (1, Lang::En) => "1 cell sits near zero".to_owned(),
        (count, Lang::Zh) => format!("{count} 格停在 0 附近"),
        (count, Lang::En) => format!("{count} cells sit near zero"),
    }
}

/// How many of the ten distinct pairs have not been counted at all.
fn unseen(counts: &Counts) -> usize {
    let mut missing = 0;
    for (x, row) in counts.cells.iter().enumerate() {
        for seen in row.iter().skip(x) {
            if *seen == 0 {
                missing += 1;
            }
        }
    }
    missing
}

/// How many of the sixteen cells score close to zero, i.e. no better than
/// chance. The band is half a point, which every table this small fills.
fn near_zero(counts: &Counts) -> usize {
    let mut near = 0;
    for x in 0..SIDE {
        for y in x..SIDE {
            if counts.score(x, y).is_some_and(|score| score.abs() < 0.5) {
                near += 1;
            }
        }
    }
    near
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Blosum
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn speed(&self) -> f32 {
        2.0
    }

    fn phase(&self, tick: usize) -> Phase {
        match self.trace.step(tick).stage {
            Stage::Ask | Stage::Count => Phase::Tally,
            Stage::Share | Stage::Log | Stage::Report => Phase::Score,
        }
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let step = self.trace.step(tick);
        let counts = step.counts;
        let mut rows = vec![
            format!(
                "{} {}/{}",
                COLUMN.get(lang),
                step.counted,
                self.example().columns()
            ),
            format!("{} {}", PAIRS.get(lang), counts.total),
        ];
        if step.stage == Stage::Log || step.stage == Stage::Report {
            for (label, want_high) in [(HIGHEST, true), (LOWEST, false)] {
                let label = label.get(lang);
                rows.push(match extreme(&counts, want_high) {
                    Some(((x, y), score)) => {
                        format!("{label} {} {score:+.1}", pair_label(x, y))
                    }
                    None => format!("{label} —"),
                });
            }
        } else {
            // Before the log there are no scores yet, and a score taken from a
            // half-counted table is noise: show what is actually on screen.
            let ((x, y), seen) = biggest(&counts);
            rows.push(format!("{} {} {seen}", MOST.get(lang), pair_label(x, y)));
            rows.push(format!("{} {}", UNSEEN.get(lang), unseen(&counts)));
        }
        rows
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let step = self.trace.step(tick);
        let example = self.example();
        let counts = step.counts;
        let (fx, fy) = self.focal();
        let (rx, ry) = self.rival();
        match step.stage {
            Stage::Ask => match lang {
                Lang::Zh => example.question.to_owned(),
                Lang::En => example.question_en.to_owned(),
            },
            Stage::Count => {
                let column = step.counted - 1;
                let letters: String =
                    (0..ROWS).map(|row| example.letter(row, column)).collect();
                let ((x, y), count) = biggest(&step.added.expect("a counted column"));
                match lang {
                    Lang::Zh => format!(
                        "第 {} 列 {letters}：{} 加 {count} 对",
                        column + 1,
                        pair_speech(x, y)
                    ),
                    Lang::En => format!(
                        "column {} {letters}: {} gains {count}",
                        column + 1,
                        pair_speech(x, y)
                    ),
                }
            }
            Stage::Share => {
                let q = counts.q();
                let list: Vec<String> = LETTERS
                    .iter()
                    .zip(q)
                    .map(|(letter, share)| format!("{letter} {share:.2}"))
                    .collect();
                match lang {
                    Lang::Zh => format!(
                        "字母频率 {}：每格除以「随机该出现多少次」",
                        list.join(" ")
                    ),
                    Lang::En => format!(
                        "letters at {}: divide each cell by how often chance gives it",
                        list.join(" ")
                    ),
                }
            }
            Stage::Log => {
                let focal = counts
                    .score(fx, fy)
                    .map_or("—".to_owned(), |s| format!("{s:+.1}"));
                let rival = counts
                    .score(rx, ry)
                    .map_or("—".to_owned(), |s| format!("{s:+.1}"));
                match lang {
                    Lang::Zh => format!(
                        "取对数：1 倍是 0 分、2 倍是 +2；{} {} 对是 {focal}，{} {} 对是 {rival}",
                        pair_speech(fx, fy),
                        counts.cells[fx][fy],
                        pair_speech(rx, ry),
                        counts.cells[rx][ry]
                    ),
                    Lang::En => format!(
                        "take the log: 1x is 0, 2x is +2; {} counted {} is {focal}, {} counted {} is {rival}",
                        pair_speech(fx, fy),
                        counts.cells[fx][fy],
                        pair_speech(rx, ry),
                        counts.cells[rx][ry]
                    ),
                }
            }
            Stage::Report => {
                let show = |pair: Option<((usize, usize), f64)>| match pair {
                    Some(((x, y), score)) => {
                        format!("{} {score:+.1}", pair_speech(x, y))
                    }
                    None => "—".to_owned(),
                };
                match lang {
                    Lang::Zh => format!(
                        "十列数完了：最高 {}，最低 {}；{}",
                        show(extreme(&counts, true)),
                        show(extreme(&counts, false)),
                        near_line(near_zero(&counts), lang)
                    ),
                    Lang::En => format!(
                        "ten columns done: top {}, bottom {}; {}",
                        show(extreme(&counts, true)),
                        show(extreme(&counts, false)),
                        near_line(near_zero(&counts), lang)
                    ),
                }
            }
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
        blosum::EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % blosum::EXAMPLES.len();
        self.rebuild();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = blosum::EXAMPLES.iter().position(|entry| entry.id == id)
        else {
            return false;
        };
        self.index = index;
        self.rebuild();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.window = ctx.window;
        self.board =
            Board::compute(&Frame::of(ctx.window, PAGE), self.example().columns());
        draw(ctx, self);
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// The last line: what the finished table says that counting alone would not.
fn closing_line(trace: &Trace, example: &Example, lang: Lang) -> String {
    let counts = trace.step(trace.timeline_len() - 1).counts;
    let mut missed = Vec::new();
    for x in 0..SIDE {
        for y in x..SIDE {
            if counts.cells[x][y] == 0 {
                missed.push(pair_speech(x, y));
            }
        }
    }
    if !missed.is_empty() {
        let list = missed.join("、");
        return match lang {
            Lang::Zh => format!(
                "{list} 一次也没数到（-inf）：同样的行进了两遍，对角被灌满。真实的表先按 62% 聚成簇再数。"
            ),
            Lang::En => format!(
                "{list} is never counted (-inf): the same rows twice overswell the diagonal. The real table clusters rows above 62% first."
            ),
        };
    }

    let (fx, fy) = (
        blosum::index_of(example.focal.0).expect("focal letter"),
        blosum::index_of(example.focal.1).expect("focal letter"),
    );
    let (rx, ry) = (
        blosum::index_of(example.rival.0).expect("rival letter"),
        blosum::index_of(example.rival.1).expect("rival letter"),
    );
    let score = |x: usize, y: usize| {
        counts
            .score(x, y)
            .map_or("—".to_owned(), |score| format!("{score:+.1}"))
    };
    match lang {
        Lang::Zh => format!(
            "{} 数了 {} 对是 {}，{} 数了 {} 对是 {}——分数看的是比随机多多少。",
            pair_speech(rx, ry),
            counts.cells[rx][ry],
            score(rx, ry),
            pair_speech(fx, fy),
            counts.cells[fx][fy],
            score(fx, fy)
        ),
        Lang::En => format!(
            "{} counted {} scores {}, {} counted {} scores {}: a score is how far past chance, not how often.",
            pair_speech(rx, ry),
            counts.cells[rx][ry],
            score(rx, ry),
            pair_speech(fx, fy),
            counts.cells[fx][fy],
            score(fx, fy)
        ),
    }
}

/// Backgrounds the sync system recolours.
#[derive(Component, Clone, Copy)]
pub enum Shape {
    /// One cell of the 4x4 grid.
    Cell { x: usize, y: usize },
    /// The band marking the column being counted.
    Cursor,
}

/// Texts the sync system rewrites.
#[derive(Component, Clone, Copy)]
pub enum Part {
    /// One letter of the block.
    Letter { column: usize },
    /// One number in the grid.
    Value { x: usize, y: usize },
    /// The heading over one grid column: the letter, then its frequency.
    ColumnHead { index: usize },
    /// A line of arithmetic or commentary.
    Strip,
    /// The hint under the strip.
    Note,
    /// The line that only appears once the table is finished.
    Closing,
}

fn draw(ctx: &mut BuildCtx, state: &State) {
    let board = state.board;
    let example = state.example();
    let lang = ctx.lang;
    let columns = example.columns();

    // Panel headings, each over the left edge of its own panel.
    for (x, phrase) in [
        (board.block_left - 17.0, BLOCK_HEAD),
        (board.grid_left - LABEL_PAD, TABLE_HEAD),
    ] {
        Run::new(phrase.get(lang), Face::Ui, board.text, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(x, board.heading_line),
            Anchor::West,
            ViewMarker::Blosum,
        );
    }

    // The band that follows the column being counted, drawn first so the
    // letters sit on top of it.
    ctx.commands.spawn((
        Sprite {
            color: Color::NONE,
            custom_size: Some(Vec2::new(44.0, board.band())),
            ..default()
        },
        Transform::from_xyz(board.block_x(0), board.band_y(), 0.4),
        Shape::Cursor,
        ViewMarker::Blosum,
    ));

    // Column numbers, then the block itself.
    let letter_size = board.number * 0.85;
    for column in 0..columns {
        Run::new(
            &(column + 1).to_string(),
            Face::Mono,
            board.small,
            theme::TEXT_DIM,
        )
        .draw(
            ctx,
            Vec2::new(
                board.block_x(column),
                textgfx::baseline_of_middle(board.header_line, Face::Mono, board.small),
            ),
            Anchor::Center,
            ViewMarker::Blosum,
        );
        for row in 0..ROWS {
            let y = board.block_y(row);
            Run::new(
                &example.letter(row, column).to_string(),
                Face::Mono,
                letter_size,
                theme::TEXT_SECONDARY,
            )
            .draw(
                ctx,
                Vec2::new(
                    board.block_x(column),
                    textgfx::baseline_of_middle(y, Face::Mono, letter_size),
                ),
                Anchor::Center,
                (Part::Letter { column }, ViewMarker::Blosum),
            );
        }
    }

    // The grid: four columns and four rows of pairs, header letters on the
    // top and the left, and the numbers in between.
    for (index, letter) in LETTERS.iter().enumerate() {
        Run::new(
            &letter.to_string(),
            Face::Mono,
            board.text,
            theme::TEXT_SECONDARY,
        )
        .draw(
            ctx,
            Vec2::new(
                board.grid_left - LABEL_PAD,
                textgfx::baseline_of_middle(board.grid_y(index), Face::Mono, board.text),
            ),
            Anchor::East,
            ViewMarker::Blosum,
        );
        for other in 0..SIDE {
            let at = Vec2::new(board.grid_x(other), board.grid_y(index));
            ctx.commands.spawn((
                Sprite {
                    color: theme::NEUTRAL,
                    custom_size: Some(board.cell),
                    ..default()
                },
                Transform::from_xyz(at.x, at.y, 0.5),
                Shape::Cell { x: other, y: index },
                ViewMarker::Blosum,
            ));
            Run::new("0", Face::Mono, board.number, theme::TEXT).draw(
                ctx,
                Vec2::new(
                    at.x,
                    textgfx::baseline_of_middle(at.y, Face::Mono, board.number),
                ),
                Anchor::Center,
                (Part::Value { x: other, y: index }, ViewMarker::Blosum),
            );
        }
    }
    // The four letters naming the grid's columns: one each, over the cells,
    // and they grow a frequency beside themselves at the division.
    for (index, letter) in LETTERS.iter().enumerate() {
        Run::new(
            &letter.to_string(),
            Face::Mono,
            board.text,
            theme::TEXT_SECONDARY,
        )
        .draw(
            ctx,
            Vec2::new(
                board.grid_x(index),
                textgfx::baseline_of_middle(board.header_line, Face::Mono, board.text),
            ),
            Anchor::Center,
            (Part::ColumnHead { index }, ViewMarker::Blosum),
        );
    }

    // The arithmetic line under the two panels, its hint, and the closing line.
    for (part, line, size, color) in [
        (
            Part::Strip,
            board.strip_line,
            board.text * 1.05,
            theme::TEXT_SECONDARY,
        ),
        (Part::Note, board.note_line, board.text, theme::TEXT_DIM),
        (
            Part::Closing,
            board.closing_line,
            board.text,
            theme::TEXT_DIM,
        ),
    ] {
        Run::new("", Face::Ui, size, color).draw(
            ctx,
            Vec2::new(board.label_x, line),
            Anchor::West,
            (part, ViewMarker::Blosum),
        );
    }
}

/// Recolours the cells and rewrites the numbers as the replay advances.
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
    let counts = step.counts;
    let example = state.example();
    let lang = loc.lang;
    let (fx, fy) = state.focal();

    // Cells: plain while counting, the pair's share at the division, and a
    // green or red fill once the log is taken. The cell that gained this tick
    // is lit so a reader can see where the column went.
    for (shape, mut sprite, mut transform) in &mut shapes {
        match *shape {
            Shape::Cell { x, y } => {
                let gained = step.added.is_some_and(|added| added.cells[x][y] > 0);
                sprite.color = match step.stage {
                    Stage::Ask | Stage::Count => {
                        if gained {
                            theme::mix(theme::NEUTRAL, theme::ACCENT, 0.22)
                        } else {
                            theme::NEUTRAL
                        }
                    }
                    Stage::Share => {
                        if (x, y) == (fx, fy) {
                            theme::mix(theme::NEUTRAL, theme::ACCENT, 0.14)
                        } else {
                            theme::NEUTRAL
                        }
                    }
                    Stage::Log | Stage::Report => match counts.score(x, y) {
                        Some(score) => {
                            theme::score_color((score * 10.0).round() as i32, 50)
                        }
                        None => theme::mix(theme::NEUTRAL, theme::MISS, 0.22),
                    },
                };
            }
            Shape::Cursor => {
                if step.stage == Stage::Count {
                    transform.translation.x = board.block_x(step.counted - 1);
                    transform.translation.y = board.band_y();
                    sprite.color = theme::ACCENT.with_alpha(0.09);
                    sprite.custom_size = Some(Vec2::new(44.0, board.band()));
                } else {
                    sprite.color = Color::NONE;
                }
            }
        }
    }

    for (part, mut text, mut color, mut transform) in &mut parts {
        match *part {
            Part::Letter { column } => {
                let counted = column < step.counted;
                color.0 = if counted {
                    theme::TEXT
                } else {
                    theme::TEXT_DIM.with_alpha(0.55)
                };
            }
            Part::Value { x, y } => {
                let wanted = cell_text(&counts, step.stage, x, y);
                if text.0 != wanted {
                    text.0 = wanted;
                }
                // Centred, and the numbers grow: `0` to `+0.9` to `-inf` moves
                // the run's middle, so it is put back on the cell every frame.
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(
                        board.grid_x(x),
                        textgfx::baseline_of_middle(
                            board.grid_y(y),
                            Face::Mono,
                            board.number,
                        ),
                    ),
                    Anchor::Center,
                    board.number,
                );
                color.0 = match step.stage {
                    Stage::Ask | Stage::Count => theme::TEXT,
                    Stage::Share => theme::TEXT_SECONDARY,
                    Stage::Log | Stage::Report => {
                        if counts.score(x, y).is_none() {
                            theme::MISS
                        } else if (x, y) == (fx, fy) {
                            theme::ACCENT
                        } else {
                            theme::TEXT
                        }
                    }
                };
            }
            Part::ColumnHead { index } => {
                let wanted = match step.stage {
                    Stage::Ask | Stage::Count => LETTERS[index].to_string(),
                    _ => format!("{} {:.2}", LETTERS[index], counts.q()[index]),
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                // Grows a frequency beside itself: same reason as the cells.
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(
                        board.grid_x(index),
                        textgfx::baseline_of_middle(
                            board.header_line,
                            Face::Mono,
                            board.text,
                        ),
                    ),
                    Anchor::Center,
                    board.text,
                );
            }
            Part::Strip => {
                let wanted = strip_text(&counts, step.stage, state, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Note => {
                let wanted = note_text(&counts, step.stage, state, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Closing => {
                // The punchline waits for the table: printed from the first
                // frame it would answer the question before it is asked.
                let wanted = if step.stage == Stage::Report {
                    closing_line(trace, example, lang)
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

/// The arithmetic for the pair the strip works through.
fn strip_text(counts: &Counts, stage: Stage, state: &State, lang: Lang) -> String {
    let (fx, fy) = state.focal();
    let label = pair_speech(fx, fy);
    let seen = counts.cells[fx][fy];
    let expected = counts.expected(fx, fy);
    match stage {
        Stage::Ask => match lang {
            Lang::Zh => "还没数：十六个格子都是 0".to_owned(),
            Lang::En => "nothing counted yet: all sixteen cells are zero".to_owned(),
        },
        Stage::Count => match lang {
            Lang::Zh => {
                format!("已经数出 {} 对，十六个格子里装的就是这些数", counts.total)
            }
            Lang::En => format!(
                "{} pairs counted, and the cells hold nothing but those counts",
                counts.total
            ),
        },
        Stage::Share => match lang {
            Lang::Zh => format!(
                "{label}：{seen} 对 ÷ 该有 {expected:.2} = {:.2} 倍",
                counts.ratio(fx, fy).unwrap_or(0.0)
            ),
            Lang::En => format!(
                "{label}: {seen} counted / {expected:.2} expected = {:.2} times chance",
                counts.ratio(fx, fy).unwrap_or(0.0)
            ),
        },
        Stage::Log | Stage::Report => match lang {
            Lang::Zh => format!(
                "{label}：2·log2({:.2}) = {} 分（1 倍是 0 分，2 倍是 +2）",
                counts.ratio(fx, fy).unwrap_or(0.0),
                counts
                    .score(fx, fy)
                    .map_or("—".to_owned(), |s| format!("{s:+.1}"))
            ),
            Lang::En => format!(
                "{label}: 2·log2({:.2}) = {} (1x is 0, 2x is +2)",
                counts.ratio(fx, fy).unwrap_or(0.0),
                counts
                    .score(fx, fy)
                    .map_or("—".to_owned(), |s| format!("{s:+.1}"))
            ),
        },
    }
}

/// The one thing worth saying about this stage, under the arithmetic.
fn note_text(counts: &Counts, stage: Stage, state: &State, lang: Lang) -> String {
    let (fx, fy) = state.focal();
    let (rx, ry) = state.rival();
    let cross = counts.expected(fx, fy);
    let same = counts.expected(fx, fx);
    let score = |x: usize, y: usize| {
        counts
            .score(x, y)
            .map_or("—".to_owned(), |value| format!("{value:+.1}"))
    };
    match stage {
        Stage::Ask => match lang {
            Lang::Zh => "十列数完，这一百五十对就够算表了".to_owned(),
            Lang::En => "ten columns give a hundred and fifty pairs, enough for a table".to_owned(),
        },
        Stage::Count => match lang {
            Lang::Zh => "一列六个字母配十五对，落进格子".to_owned(),
            Lang::En => "six letters per column make fifteen pairs, each landing in a cell".to_owned(),
        },
        Stage::Share => match lang {
            Lang::Zh => format!(
                "{} 该有 {cross:.2} 次，{} 这种同类对子只有 {same:.2} 次",
                pair_speech(fx, fy),
                pair_speech(fx, fx)
            ),
            Lang::En => format!(
                "{} is expected {cross:.2} times, a like pair such as {} only {same:.2}",
                pair_speech(fx, fy),
                pair_speech(fx, fx)
            ),
        },
        Stage::Log => match lang {
            Lang::Zh => format!(
                "{} 数了 {} 对是 {}，{} 数了 {} 对是 {}",
                pair_speech(rx, ry),
                counts.cells[rx][ry],
                score(rx, ry),
                pair_speech(fx, fy),
                counts.cells[fx][fy],
                score(fx, fy)
            ),
            Lang::En => format!(
                "{} counted {} scores {}, {} counted {} scores {}",
                pair_speech(rx, ry),
                counts.cells[rx][ry],
                score(rx, ry),
                pair_speech(fx, fy),
                counts.cells[fx][fy],
                score(fx, fy)
            ),
        },
        Stage::Report => match lang {
            Lang::Zh => "同样两个字母只该有一半的次数，所以对角不一定是最高分".to_owned(),
            Lang::En => "two equal letters are expected half as often, so the diagonal need not top the table"
                .to_owned(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use helixplay_core::blosum::EXAMPLES;

    fn state(index: usize) -> State {
        let mut state = State::new(&Options::default());
        state.index = index;
        state.rebuild();
        state
    }

    #[test]
    fn the_grid_holds_counts_then_shares_then_scores() {
        let state = state(0);
        let last = state.trace.step(state.trace.timeline_len() - 1).counts;
        let (fx, fy) = state.focal();
        let counted = cell_text(&last, Stage::Count, fx, fy);
        assert_eq!(counted, last.cells[fx][fy].to_string());
        let shared = cell_text(&last, Stage::Share, fx, fy);
        assert!(shared.starts_with("0."), "share prints as {shared}");
        let scored = cell_text(&last, Stage::Log, fx, fy);
        assert!(
            scored.starts_with('+') || scored.starts_with('-'),
            "{scored}"
        );
    }

    #[test]
    fn a_pair_nobody_counted_prints_as_minus_infinity() {
        let state = state(1);
        let last = state.trace.step(state.trace.timeline_len() - 1).counts;
        assert_eq!(cell_text(&last, Stage::Log, 1, 3), "-inf");
    }

    #[test]
    fn the_strip_works_the_focal_pair_out_loud() {
        let state = state(0);
        let last = state.trace.step(state.trace.timeline_len() - 1).counts;
        let zh = strip_text(&last, Stage::Report, &state, Lang::Zh);
        assert!(zh.contains("L–E"), "{zh}");
        assert!(zh.contains("-2.1"), "{zh}");
        let en = strip_text(&last, Stage::Report, &state, Lang::En);
        assert!(en.contains("2·log2"), "{en}");
    }

    #[test]
    fn every_tick_has_a_line_and_the_last_one_names_the_pairs() {
        for (index, _example) in EXAMPLES.iter().enumerate() {
            let state = state(index);
            for tick in 0..state.trace.timeline_len() {
                for lang in [Lang::Zh, Lang::En] {
                    let line = state.narration(tick, lang);
                    assert!(!line.trim().is_empty(), "{tick} in {lang:?} is empty");
                }
            }
        }
        // The clustered block has no missing pair to report, so its closing
        // line is the one that has to name both pairs it compares.
        let clustered = state(0);
        let closing = closing_line(&clustered.trace, EXAMPLES[0], Lang::Zh);
        assert!(
            closing.contains("L–E") && closing.contains("D–E"),
            "{closing}"
        );
        let last = clustered.narration(clustered.trace.timeline_len() - 1, Lang::Zh);
        assert!(last.contains("十列数完了"), "{last}");
    }

    #[test]
    fn the_closing_line_changes_with_the_block() {
        let first = closing_line(&state(0).trace, EXAMPLES[0], Lang::Zh);
        let second = closing_line(&state(1).trace, EXAMPLES[1], Lang::Zh);
        assert_ne!(first, second);
        assert!(second.contains("-inf"), "{second}");
    }

    #[test]
    fn the_phases_follow_the_stages() {
        let state = state(0);
        let columns = EXAMPLES[0].columns();
        assert_eq!(state.phase(0), Phase::Tally);
        assert_eq!(state.phase(columns), Phase::Tally);
        assert_eq!(state.phase(columns + 1), Phase::Score);
        assert_eq!(state.phase(columns + 3), Phase::Score);
    }

    /// The pair of panels is centred in the stage and the three lines are on
    /// the frame's footer, so the screen does not sit against one edge.
    #[test]
    fn the_two_panels_are_centred_and_the_lines_are_on_the_footer() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let board = Board::compute(&frame, 10);
        let left = board.block_x(0) - 24.0;
        let right = board.grid_x(SIDE - 1) + board.cell.x * 0.5;
        assert!(left > frame.main.min.x);
        assert!(right < frame.main.max.x);
        // Equal margins either side, to within a letter's width.
        let before = left - frame.main.min.x;
        let after = frame.main.max.x - right;
        assert!((before - after).abs() < 30.0, "{before} vs {after}");
        // The grid's last row stops above the arithmetic line, and the three
        // lines sit on the footer's own baselines.
        let bottom = board.grid_y(SIDE - 1) - board.cell.y * 0.5;
        assert!(bottom > frame.foot.strip, "{bottom}");
        assert!((board.strip_line - frame.foot.strip).abs() < 1e-4);
        assert!((board.note_line - frame.foot.note).abs() < 1e-4);
        assert!((board.closing_line - frame.foot.closing).abs() < 1e-4);
    }

    #[test]
    fn the_statistics_name_the_extremes() {
        let state = state(0);
        let rows = state.stats(state.trace.timeline_len() - 1, Lang::Zh);
        assert_eq!(rows.len(), 4);
        assert!(rows[0].contains("10/10"), "{}", rows[0]);
        assert!(rows[1].contains("150"), "{}", rows[1]);
        assert!(rows[2].contains("LI"), "{}", rows[2]);
        assert!(rows[3].contains("LE"), "{}", rows[3]);
    }
}
