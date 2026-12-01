//! Hardy-Weinberg: three genotype tables at the same allele frequency, one
//! shared expected row, and a deficit that has two explanations.
//!
//! The table on the left is three populations, each measured against what
//! `p^2 : 2pq : q^2` predicts for its own allele frequency, and the last column
//! is how far short the heterozygotes fall. The panel on the right opens the
//! third row: two subpopulations, each in perfect equilibrium on its own, whose
//! merge is short by exactly what the merge of their frequencies predicts. The
//! second dataset runs the same table the other way, with heterozygotes in
//! surplus.

use std::any::Any;

use bevy::prelude::*;
use bevy::sprite::Anchor;
use helixplay_core::hwe::{self, Example, GENOTYPES, HETERO, Stage};

use crate::cli::Options;
use crate::loc::{Lang, Loc, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Category, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::theme;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Hwe,
    name: Phrase::new("杂合子为什么少了", "Why the heterozygotes went"),
    subtitle: Phrase::new(
        "近交与分层，同一张表上分不开",
        "inbreeding and pooling look alike",
    ),
    tagline: Phrase::new(
        "F_IS 说的是少了多少，不是为什么少",
        "F_IS says how much is missing, not why",
    ),
    sheet: crate::layout::Sheet::Board,
    category: Category::Variation,
    aliases: &["hwe", "hardy-weinberg", "wahlund", "inbreeding"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

const COLUMNS: [Phrase; 5] = [
    Phrase::new("群体", "population"),
    Phrase::new("AA", "AA"),
    Phrase::new("Aa", "Aa"),
    Phrase::new("aa", "aa"),
    Phrase::new("期望 Aa", "expected Aa"),
];
const DEFICIT_HEAD: Phrase = Phrase::new("少掉", "short by");
const SPLIT_HEAD: Phrase = Phrase::new("把最后一行拆开", "open the last row up");
const SPLIT_NOTE: Phrase = Phrase::new(
    "两个亚群各自都在平衡上",
    "each subpopulation is in equilibrium",
);
const STAT_ROWS: Phrase = Phrase::new("群体", "populations");
const STAT_WANT: Phrase = Phrase::new("期望 Aa", "expected Aa");
const STAT_OFF: Phrase = Phrase::new("偏离", "off by");
const STAT_BETWEEN: Phrase = Phrase::new("F_ST", "F_ST");

const HANDOUT_1: Phrase = Phrase::new(
    "等位频率定了，三种基因型的比例就跟着定了：随机交配只是一步乘法。所以一个位点的基因型表只剩一个自由度——杂合子多了还是少了。",
    "Fix the allele frequency and the three genotype shares follow: random mating is one multiplication. So a genotype table has a single degree of freedom left - too few heterozygotes, or too many.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "看到杂合子偏少就归因于近交，是最常见的错。有一类群体一个近交的都没有：两个频率不同的亚群一合并，杂合子就少了。",
    "Seeing too few heterozygotes and blaming inbreeding is the usual mistake. One such population is not inbred at all: pool two subpopulations at different frequencies and the heterozygotes go missing.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "少掉的比例与亚群之间的 F_ST 相等——分层能解释的那一份，恰好就是它。所以 F_IS 只说少了多少，为什么少要看亚群。",
    "The proportion lost equals the F_ST between the subpopulations - what pooling can explain is exactly that. F_IS says how much is missing; only the subpopulations say why.",
);

/// How far the split panel's counts sit below their heading.
const COUNT_DROP: f32 = 28.0;

/// Where the table, the split panel and the lines sit.
#[derive(Clone, Copy)]
pub struct Board {
    /// Left edge of the population labels.
    pub label_x: f32,
    /// Right edge of each of the three genotype counts.
    pub count_x: [f32; 3],
    /// Right edge of the expected heterozygote column.
    pub expect_x: f32,
    /// Right edge of the deficit column.
    pub deficit_x: f32,
    /// Height of the column headings.
    pub head_y: f32,
    /// Centre of the first row.
    pub top_y: f32,
    /// Distance between rows.
    pub row_gap: f32,
    /// Height of the line under the table.
    pub shared_y: f32,
    /// Left edge of the split panel.
    pub split_x: f32,
    /// Right edge of the split panel's numbers.
    pub split_value_x: f32,
    /// Height of the split panel's heading.
    pub split_head_y: f32,
    /// Centre of the split panel's first row.
    pub split_top_y: f32,
    /// Distance between the split rows.
    pub split_gap: f32,
    /// Height of the line under the split panel.
    pub split_note_y: f32,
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
    /// Places the table, the split panel and the lines under them.
    pub fn compute(_window: Vec2) -> Self {
        Self {
            label_x: -770.0,
            count_x: [-520.0, -452.0, -384.0],
            expect_x: -250.0,
            deficit_x: -110.0,
            head_y: 300.0,
            top_y: 258.0,
            row_gap: 46.0,
            shared_y: 122.0,
            split_x: 366.0,
            split_value_x: 686.0,
            split_head_y: 300.0,
            split_top_y: 258.0,
            split_gap: 62.0,
            split_note_y: 122.0,
            strip_y: -60.0,
            note_y: -126.0,
            closing_y: -194.0,
            text: 20.0,
            small: 15.0,
        }
    }

    /// Centre of a table row.
    pub fn row_y(&self, row: usize) -> f32 {
        self.top_y - row as f32 * self.row_gap
    }

    /// Centre of a split row.
    pub fn split_y(&self, part: usize) -> f32 {
        self.split_top_y - part as f32 * self.split_gap
    }
}

/// Which example is on screen and what the walk has made of it.
pub struct State {
    index: usize,
    trace: hwe::Trace,
    board: Board,
    window: Vec2,
    revision: u64,
}

impl State {
    /// Opens on the three histories.
    pub fn new(_options: &Options) -> Self {
        let index = 0;
        let trace = hwe::trace(&hwe::EXAMPLES[index]);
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
        &hwe::EXAMPLES[self.index]
    }

    /// Rebuilds the run after the example changed.
    fn rebuild(&mut self) {
        self.trace = hwe::trace(self.example());
        self.board = Board::compute(self.window);
        self.revision += 1;
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Hwe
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
            Stage::Expect => Phase::Count,
            Stage::Deviate => Phase::Ratio,
            Stage::Split => Phase::Classify,
        }
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let trace = &self.trace;
        let rows = &trace.example.rows;
        // The row read last, signed: short is positive, over is negative. The
        // panel is a readout of one row, not a count of rows.
        let read = trace.rows_read(tick);
        let deviating = if read == 0 {
            None
        } else {
            Some(rows[read - 1].deficit())
        };
        vec![
            format!("{} {}", STAT_ROWS.get(lang), rows.len()),
            format!(
                "{} {}",
                STAT_WANT.get(lang),
                hwe::count(trace.reference().expected_hetero())
            ),
            format!(
                "{} {}",
                STAT_OFF.get(lang),
                match deviating {
                    Some(value) => hwe::fixed(value),
                    None => "-".to_owned(),
                }
            ),
            format!(
                "{} {}",
                STAT_BETWEEN.get(lang),
                match trace.merged().and_then(|row| row.between()) {
                    Some(value) => hwe::fixed(value as i32),
                    None => "-".to_owned(),
                }
            ),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let trace = &self.trace;
        let step = trace.step(tick);
        let rows = &trace.example.rows;
        match trace.stage(tick) {
            Stage::Ask => match lang {
                Lang::Zh => trace.example.question.to_owned(),
                Lang::En => trace.example.question_en.to_owned(),
            },
            Stage::Expect => {
                let want = trace.reference().expected_hetero();
                let frequency = hwe::fixed(trace.reference().frequency() as i32);
                let people = trace.reference().individuals();
                match lang {
                    Lang::Zh => format!(
                        "先算出该有多少：频率 {frequency}，`p² : 2pq : q²` 乘 {people} 人，杂合子应当是 {want} 个。"
                    ),
                    Lang::En => format!(
                        "first, what it should be: at {frequency} the shares `p^2 : 2pq : q^2` times {people} people put {want} heterozygotes on the table."
                    ),
                }
            }
            Stage::Deviate => {
                let row = &rows[step.row.unwrap_or(0)];
                let seen = row.counts[HETERO];
                let want = row.expected_hetero();
                match lang {
                    Lang::Zh => format!(
                        "{}：杂合子 {} 个，期望 {} 个，{}。",
                        row.zh,
                        seen,
                        want,
                        if row.deficit() > 0 {
                            format!("少了 {:.0}%", f64::from(row.deficit()) / 10.0)
                        } else if row.deficit() < 0 {
                            format!("多了 {:.0}%", f64::from(-row.deficit()) / 10.0)
                        } else {
                            "一个不多一个不少".to_owned()
                        }
                    ),
                    Lang::En => format!(
                        "{}: {} heterozygotes against {} expected, {}.",
                        row.en,
                        seen,
                        want,
                        if row.deficit() > 0 {
                            format!("{:.0}% short", f64::from(row.deficit()) / 10.0)
                        } else if row.deficit() < 0 {
                            format!("{:.0}% over", f64::from(-row.deficit()) / 10.0)
                        } else {
                            "exactly on the line".to_owned()
                        }
                    ),
                }
            }
            Stage::Split => {
                let merged = trace.merged();
                let part = step.part.unwrap_or(0);
                let counts = merged
                    .and_then(|row| row.parts)
                    .map_or([0; GENOTYPES], |parts| parts[part]);
                match lang {
                    Lang::Zh => format!(
                        "亚群{}：AA {} / Aa {} / aa {}——它自己一个杂合子都不缺，合并之前是完美的平衡。",
                        part + 1,
                        counts[0],
                        counts[1],
                        counts[2]
                    ),
                    Lang::En => format!(
                        "subpopulation {}: AA {} / Aa {} / aa {} - on its own it is missing nothing at all.",
                        part + 1,
                        counts[0],
                        counts[1],
                        counts[2]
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

    fn next_example(&mut self) {
        self.index = (self.index + 1) % hwe::EXAMPLES.len();
        self.rebuild();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = hwe::EXAMPLES.iter().position(|entry| entry.id == id) else {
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

/// A genotype count, printed once the row has been read.
fn cell_text(trace: &hwe::Trace, tick: usize, row: usize, slot: usize) -> String {
    if row >= trace.rows_read(tick) {
        return String::new();
    }
    hwe::count(trace.example.rows[row].counts[slot] as usize)
}

/// The expected heterozygotes: the same number for every row, since the
/// frequency is the same.
fn expect_text(trace: &hwe::Trace, tick: usize, row: usize) -> String {
    if !trace.has_expectation(tick) {
        return String::new();
    }
    // Each row's own expectation. It comes to the same number for all three only
    // when they share a frequency, which is exactly what the line under the
    // table is there to say.
    hwe::count(trace.example.rows[row].expected_hetero())
}

/// How far short that row falls.
fn deficit_text(trace: &hwe::Trace, tick: usize, row: usize) -> String {
    if row >= trace.rows_read(tick) {
        return String::new();
    }
    hwe::fixed(trace.example.rows[row].deficit())
}

/// The split panel's heading: the subpopulation and its own frequency.
fn part_head(trace: &hwe::Trace, tick: usize, part: usize, lang: Lang) -> String {
    if part >= trace.parts_open(tick) {
        return String::new();
    }
    let Some(merged) = trace.merged() else {
        return String::new();
    };
    let Some(parts) = merged.parts else {
        return String::new();
    };
    let owner = hwe::Population {
        zh: "",
        en: "",
        counts: parts[part],
        parts: None,
    };
    match lang {
        Lang::Zh => format!(
            "亚群{} · 频率 {}",
            part + 1,
            hwe::fixed(owner.frequency() as i32)
        ),
        Lang::En => format!(
            "subpopulation {} at {}",
            part + 1,
            hwe::fixed(owner.frequency() as i32)
        ),
    }
}

/// One count of the split panel.
fn part_cell(trace: &hwe::Trace, tick: usize, part: usize, slot: usize) -> String {
    if part >= trace.parts_open(tick) {
        return String::new();
    }
    let value = trace
        .merged()
        .and_then(|row| row.parts)
        .map_or(0, |parts| parts[part][slot]);
    hwe::count(value as usize)
}

/// The line under the table: one frequency for all three, or one each.
fn shared_text(trace: &hwe::Trace, tick: usize, lang: Lang) -> String {
    if !trace.has_expectation(tick) {
        return String::new();
    }
    let rows = &trace.example.rows;
    let first = rows[0].frequency();
    let same = rows.iter().all(|row| row.frequency() == first);
    if same {
        let want = rows[0].expected();
        match lang {
            Lang::Zh => format!(
                "三行的等位频率都是 {}，所以期望都是 {} : {} : {}",
                hwe::fixed(first as i32),
                hwe::count(want[0]),
                hwe::count(want[1]),
                hwe::count(want[2])
            ),
            Lang::En => format!(
                "all three carry the first allele at {}, so all three are measured against {} : {} : {}",
                hwe::fixed(first as i32),
                hwe::count(want[0]),
                hwe::count(want[1]),
                hwe::count(want[2])
            ),
        }
    } else {
        let each = rows
            .iter()
            .map(|row| hwe::fixed(row.frequency() as i32))
            .collect::<Vec<_>>()
            .join(" / ");
        match lang {
            Lang::Zh => format!("三行的频率是 {each}，各按各的算期望"),
            Lang::En => format!(
                "the three frequencies are {each}, so each row has its own expectation"
            ),
        }
    }
}

/// The arithmetic line: the identity the screen is built around.
fn strip_text(trace: &hwe::Trace, tick: usize, lang: Lang) -> String {
    let Some(merged) = trace.merged() else {
        return String::new();
    };
    if trace.parts_open(tick) < 2 {
        return String::new();
    }
    let between = merged.between().unwrap_or(0);
    match lang {
        Lang::Zh => format!(
            "合并表的少掉 {} = 亚群之间的 F_ST {}",
            hwe::fixed(merged.deficit()),
            hwe::fixed(between as i32)
        ),
        Lang::En => format!(
            "the merge is short by {} = the F_ST between them, {}",
            hwe::fixed(merged.deficit()),
            hwe::fixed(between as i32)
        ),
    }
}

/// The sentence under it.
fn note_text(trace: &hwe::Trace, tick: usize, lang: Lang) -> String {
    if trace.stage(tick) != Stage::Report {
        return String::new();
    }
    if trace.merged().is_some() {
        match lang {
            Lang::Zh => "同一张基因型表，近交也能给出这个数；分不开，除非知道亚群".to_owned(),
            Lang::En => {
                "inbreeding alone could hand you the same table; only the subpopulations tell them apart"
                    .to_owned()
            }
        }
    } else {
        match lang {
            Lang::Zh => {
                "少掉是正的、多出是负的：F_IS 只报方向与大小，不报原因".to_owned()
            }
            Lang::En => {
                "short is positive, surplus negative: F_IS reports a size, never a cause"
                    .to_owned()
            }
        }
    }
}

/// The last line.
fn closing_text(trace: &hwe::Trace, tick: usize, lang: Lang) -> String {
    if trace.stage(tick) != Stage::Report {
        return String::new();
    }
    let rows = &trace.example.rows;
    // Signed: only the surplus dataset reaches the arm that prints it, but the
    // merged one has fewer heterozygotes than it expects and must not underflow.
    let over = rows[2].counts[HETERO] as i64 - rows[2].expected_hetero() as i64;
    match (lang, trace.merged().is_some()) {
        (Lang::Zh, true) => format!(
            "{} 一个不缺，{} 少了 {}；第三行少了同样的数，而它的两个亚群一个都没少。",
            rows[0].zh,
            rows[1].zh,
            hwe::fixed(rows[1].deficit())
        ),
        (Lang::En, true) => format!(
            "{} is exactly on the line, {} is {} short; the third row is short by an amount its two halves never are.",
            rows[0].en,
            rows[1].en,
            hwe::fixed(rows[1].deficit())
        ),
        (Lang::Zh, false) => format!(
            "{} 一个不缺，{} 反倒多了 {}；{} 更彻底，比期望多出 {over} 个。",
            rows[0].zh,
            rows[1].zh,
            hwe::fixed(-rows[1].deficit()),
            rows[2].zh
        ),
        (Lang::En, false) => format!(
            "{} is exactly on the line, {} runs {} over; {} goes further, holding {over} more than expected.",
            rows[0].en,
            rows[1].en,
            hwe::fixed(-rows[1].deficit()),
            rows[2].en
        ),
    }
}

/// What the report says out loud, so it is not the closing line again.
fn report_text(trace: &hwe::Trace, lang: Lang) -> String {
    let merged = trace.merged();
    match (lang, merged) {
        (Lang::Zh, Some(row)) => format!(
            "差 {} 在基因型表上只有一种读法：杂合子少了。它有两种来历，而这张表两种都装得下。",
            hwe::fixed(row.deficit())
        ),
        (Lang::En, Some(row)) => format!(
            "a gap of {} reads one way in a genotype table: heterozygotes are missing. It has two histories, and this table cannot hold them apart.",
            hwe::fixed(row.deficit())
        ),
        (Lang::Zh, None) => "F_IS 是负的：这一行不是少，是多。同一个公式，两个方向。".to_owned(),
        (Lang::En, None) => {
            "F_IS is negative: this row is not short, it is over. One formula, both directions."
                .to_owned()
        }
    }
}

/// Marks the sync system recolours.
#[derive(Component, Clone, Copy)]
pub enum Shape {
    /// The band behind the row being read.
    Cursor,
}

/// Texts the sync system rewrites.
#[derive(Component, Clone, Copy)]
pub enum Part {
    /// One genotype count.
    Cell { row: usize, slot: usize },
    /// The expected heterozygotes for a row.
    Expect { row: usize },
    /// How far short the row's heterozygotes fall.
    Deficit { row: usize },
    /// One subpopulation's heading.
    SubHead { part: usize },
    /// One count of the split panel.
    SubCell { part: usize, slot: usize },
    /// The line under the table.
    Shared,
    /// The arithmetic line.
    Strip,
    /// The sentence under it.
    Note,
    /// The report, only on the last tick.
    Closing,
}

fn draw(ctx: &mut BuildCtx, state: &State) {
    let board = state.board;
    let font = ctx.font;
    let mono = ctx.mono;
    let lang = ctx.lang;
    let commands = &mut *ctx.commands;
    let trace = &state.trace;
    let rows = &trace.example.rows;

    commands.spawn((
        Text2d::new(match lang {
            Lang::Zh => "三种群体，同一个等位频率",
            Lang::En => "three populations, one allele frequency",
        }),
        TextFont {
            font: font.clone().into(),
            font_size: (board.text * 1.15).into(),
            ..default()
        },
        TextColor(theme::TEXT_DIM),
        Anchor::CENTER_LEFT,
        Transform::from_xyz(board.label_x - 4.0, 336.0, 1.0),
        ViewMarker::Hwe,
    ));

    // Column headings.
    for (slot, phrase) in COLUMNS.iter().take(GENOTYPES + 1).enumerate() {
        let x = if slot == 0 {
            board.label_x
        } else {
            board.count_x[slot - 1]
        };
        commands.spawn((
            Text2d::new(phrase.get(lang)),
            TextFont {
                font: font.clone().into(),
                font_size: board.small.into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(x, board.head_y, 1.0),
            ViewMarker::Hwe,
        ));
    }
    for (x, phrase) in [
        (board.expect_x, COLUMNS[4]),
        (board.deficit_x, DEFICIT_HEAD),
    ] {
        commands.spawn((
            Text2d::new(phrase.get(lang)),
            TextFont {
                font: font.clone().into(),
                font_size: board.small.into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Anchor::CENTER_RIGHT,
            Transform::from_xyz(x, board.head_y, 1.0),
            ViewMarker::Hwe,
        ));
    }

    // The three rows.
    for (row, population) in rows.iter().enumerate() {
        let y = board.row_y(row);
        commands.spawn((
            Sprite {
                color: Color::NONE,
                custom_size: Some(Vec2::new(
                    board.deficit_x - board.label_x + 40.0,
                    34.0,
                )),
                ..default()
            },
            Transform::from_xyz((board.label_x + board.deficit_x) / 2.0, y, 0.6),
            Shape::Cursor,
            ViewMarker::Hwe,
        ));
        commands.spawn((
            Text2d::new(match lang {
                Lang::Zh => population.zh,
                Lang::En => population.en,
            }),
            TextFont {
                font: font.clone().into(),
                font_size: board.text.into(),
                ..default()
            },
            TextColor(theme::TEXT),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(board.label_x, y, 1.0),
            ViewMarker::Hwe,
        ));
        for slot in 0..GENOTYPES {
            commands.spawn((
                Text2d::new(String::new()),
                TextFont {
                    font: mono.clone().into(),
                    font_size: board.text.into(),
                    ..default()
                },
                TextColor(theme::TEXT_SECONDARY),
                Anchor::CENTER_RIGHT,
                Transform::from_xyz(board.count_x[slot], y, 1.0),
                Part::Cell { row, slot },
                ViewMarker::Hwe,
            ));
        }
        commands.spawn((
            Text2d::new(String::new()),
            TextFont {
                font: mono.clone().into(),
                font_size: board.text.into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Anchor::CENTER_RIGHT,
            Transform::from_xyz(board.expect_x, y, 1.0),
            Part::Expect { row },
            ViewMarker::Hwe,
        ));
        commands.spawn((
            Text2d::new(String::new()),
            TextFont {
                font: mono.clone().into(),
                font_size: board.text.into(),
                ..default()
            },
            TextColor(theme::TEXT),
            Anchor::CENTER_RIGHT,
            Transform::from_xyz(board.deficit_x, y, 1.0),
            Part::Deficit { row },
            ViewMarker::Hwe,
        ));
    }

    commands.spawn((
        Text2d::new(String::new()),
        TextFont {
            font: font.clone().into(),
            font_size: board.small.into(),
            ..default()
        },
        TextColor(theme::TEXT_DIM),
        Anchor::CENTER_LEFT,
        Transform::from_xyz(board.label_x, board.shared_y, 1.0),
        Part::Shared,
        ViewMarker::Hwe,
    ));

    // The split panel.
    if let Some(merged) = trace.merged() {
        commands.spawn((
            Text2d::new(SPLIT_HEAD.get(lang)),
            TextFont {
                font: font.clone().into(),
                font_size: board.small.into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(board.split_x, board.split_head_y, 1.0),
            ViewMarker::Hwe,
        ));
        for part in 0..merged.parts.map_or(0, |parts| parts.len()) {
            let y = board.split_y(part);
            commands.spawn((
                Text2d::new(String::new()),
                TextFont {
                    font: font.clone().into(),
                    font_size: board.small.into(),
                    ..default()
                },
                TextColor(theme::TEXT),
                Anchor::CENTER_LEFT,
                Transform::from_xyz(board.split_x, y, 1.0),
                Part::SubHead { part },
                ViewMarker::Hwe,
            ));
            for slot in 0..GENOTYPES {
                commands.spawn((
                    Text2d::new(String::new()),
                    TextFont {
                        font: mono.clone().into(),
                        font_size: board.text.into(),
                        ..default()
                    },
                    TextColor(theme::TEXT_SECONDARY),
                    Anchor::CENTER_RIGHT,
                    Transform::from_xyz(
                        board.split_value_x - (GENOTYPES - 1 - slot) as f32 * 62.0,
                        y - COUNT_DROP,
                        1.0,
                    ),
                    Part::SubCell { part, slot },
                    ViewMarker::Hwe,
                ));
            }
        }
        commands.spawn((
            Text2d::new(SPLIT_NOTE.get(lang)),
            TextFont {
                font: font.clone().into(),
                font_size: board.small.into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(board.split_x, board.split_note_y, 1.0),
            ViewMarker::Hwe,
        ));
    }

    // The three lines under everything.
    for (y, part) in [
        (board.strip_y, Part::Strip),
        (board.note_y, Part::Note),
        (board.closing_y, Part::Closing),
    ] {
        commands.spawn((
            Text2d::new(String::new()),
            TextFont {
                font: font.clone().into(),
                font_size: board.text.into(),
                ..default()
            },
            TextColor(theme::TEXT_SECONDARY),
            Anchor::CENTER,
            Transform::from_xyz(0.0, y, 1.0),
            part,
            ViewMarker::Hwe,
        ));
    }
}

/// Fills the table and the split panel as the replay runs.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<Loc>,
    mut shapes: Query<(&Shape, &mut Sprite, &mut Transform)>,
    mut parts: Query<(&Part, &mut Text2d, &mut TextColor), Without<Shape>>,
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

    for (shape, mut sprite, mut transform) in &mut shapes {
        let Shape::Cursor = *shape;
        if step.row.is_some() && stage == Stage::Deviate {
            transform.translation.y = board.row_y(step.row.unwrap_or(0));
            sprite.color = theme::ACCENT.with_alpha(0.10);
        } else {
            sprite.color = Color::NONE;
        }
    }

    for (part, mut text, mut color) in &mut parts {
        match *part {
            Part::Cell { row, slot } => {
                let wanted = cell_text(trace, tick, row, slot);
                set_value(&mut text.0, &wanted);
            }
            Part::Expect { row } => {
                let wanted = expect_text(trace, tick, row);
                set_value(&mut text.0, &wanted);
            }
            Part::Deficit { row } => {
                let wanted = deficit_text(trace, tick, row);
                set_value(&mut text.0, &wanted);
                color.0 = if row < trace.rows_read(tick)
                    && trace.example.rows[row].deficit() != 0
                {
                    theme::WARM
                } else {
                    theme::TEXT
                };
            }
            Part::SubHead { part } => {
                let wanted = part_head(trace, tick, part, lang);
                set_value(&mut text.0, &wanted);
            }
            Part::SubCell { part, slot } => {
                let wanted = part_cell(trace, tick, part, slot);
                set_value(&mut text.0, &wanted);
            }
            Part::Shared => {
                let wanted = shared_text(trace, tick, lang);
                set_value(&mut text.0, &wanted);
            }
            Part::Strip => {
                let wanted = strip_text(trace, tick, lang);
                set_value(&mut text.0, &wanted);
                color.0 = theme::TEXT;
            }
            Part::Note => {
                let wanted = note_text(trace, tick, lang);
                set_value(&mut text.0, &wanted);
                color.0 = theme::TEXT_SECONDARY;
            }
            Part::Closing => {
                let wanted = closing_text(trace, tick, lang);
                set_value(&mut text.0, &wanted);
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
    fn the_counts_wait_for_their_row() {
        let trace = state(0).trace;
        assert_eq!(cell_text(&trace, 1, 0, 0), "");
        assert_eq!(cell_text(&trace, 2, 0, 0), "72");
        assert_eq!(cell_text(&trace, 2, 0, HETERO), "96");
        assert_eq!(cell_text(&trace, 4, 2, 0), "90");
        assert_eq!(cell_text(&trace, 4, 2, 2), "50");
    }

    #[test]
    fn the_expectation_arrives_once_and_serves_every_row() {
        let trace = state(0).trace;
        assert_eq!(expect_text(&trace, 0, 0), "");
        for row in 0..3 {
            assert_eq!(expect_text(&trace, 1, row), "96", "row {row}");
        }
    }

    #[test]
    fn the_deficits_arrive_one_row_at_a_time() {
        let trace = state(0).trace;
        assert_eq!(deficit_text(&trace, 2, 0), "0.000");
        assert_eq!(deficit_text(&trace, 2, 1), "");
        assert_eq!(deficit_text(&trace, 3, 1), "0.500");
        assert_eq!(deficit_text(&trace, 4, 2), "0.375");
    }

    #[test]
    fn the_split_panel_opens_one_part_at_a_time() {
        let trace = state(0).trace;
        assert_eq!(part_head(&trace, 4, 0, Lang::Zh), "");
        assert!(part_head(&trace, 5, 0, Lang::Zh).contains("0.900"));
        assert!(part_head(&trace, 5, 1, Lang::Zh).is_empty());
        assert!(part_head(&trace, 6, 1, Lang::Zh).contains("0.300"));
        assert_eq!(part_cell(&trace, 6, 0, 1), "18");
        assert_eq!(part_cell(&trace, 6, 1, 1), "42");
    }

    #[test]
    fn the_strip_waits_for_both_halves() {
        let trace = state(0).trace;
        assert_eq!(strip_text(&trace, 5, Lang::Zh), "");
        let line = strip_text(&trace, 6, Lang::Zh);
        assert!(line.contains("0.375"), "{line}");
    }

    #[test]
    fn the_shared_line_follows_the_frequencies_it_has() {
        let merged = state(0).trace;
        assert_eq!(shared_text(&merged, 0, Lang::Zh), "");
        let line = shared_text(&merged, 1, Lang::Zh);
        assert!(line.contains("0.600"), "{line}");
        assert!(line.contains("72 : 96 : 32"), "{line}");
        // Everyone heterozygous drags p to 0.5, so the three rows no longer
        // share one expectation and the line has to say so.
        let excess = state(1).trace;
        let line = shared_text(&excess, 1, Lang::Zh);
        assert!(line.contains("0.500"), "{line}");
        assert!(!line.contains("72 : 96 : 32"), "{line}");
    }

    #[test]
    fn a_row_with_its_own_frequency_gets_its_own_expectation() {
        let trace = state(1).trace;
        assert_eq!(expect_text(&trace, 1, 0), "96");
        // Everyone heterozygous puts p at 0.5, so this row expects 100 - and its
        // deficit has to be read against that, not against the 96 above.
        assert_eq!(expect_text(&trace, 1, 2), "100");
        assert_eq!(deficit_text(&trace, 4, 2), "-1.000");
    }

    #[test]
    fn the_closing_line_follows_the_story_the_data_has() {
        let merged = state(0);
        let line =
            closing_text(&merged.trace, merged.trace.timeline_len() - 1, Lang::Zh);
        assert!(line.contains("亚群"), "{line}");
        let excess = state(1);
        let line =
            closing_text(&excess.trace, excess.trace.timeline_len() - 1, Lang::Zh);
        assert!(line.contains("多出"), "{line}");
        assert!(!line.contains("亚群"), "{line}");
    }

    #[test]
    fn the_panel_reports_one_row_signed_not_a_count() {
        let trace = state(0);
        assert!(trace.stats(0, Lang::Zh)[2].ends_with('-'));
        assert_eq!(trace.stats(2, Lang::Zh)[2], "偏离 0.000");
        assert_eq!(trace.stats(4, Lang::Zh)[2], "偏离 0.375");
        // A surplus reads negative instead of being clamped away.
        assert_eq!(state(1).stats(3, Lang::Zh)[2], "偏离 -0.250");
    }

    #[test]
    fn the_split_panel_only_opens_on_halves_that_are_in_equilibrium() {
        // The narration says each subpopulation is missing nothing at all, so
        // every dataset that has a split has to make that true.
        for example in &hwe::EXAMPLES {
            let Some(parts) = example.rows.iter().find_map(|row| row.parts) else {
                continue;
            };
            for counts in parts {
                let part = hwe::Population {
                    zh: "",
                    en: "",
                    counts,
                    parts: None,
                };
                assert_eq!(part.deficit(), 0, "{} {counts:?}", example.id);
            }
        }
    }

    #[test]
    fn the_report_tick_has_the_three_lines() {
        let trace = state(0).trace;
        let last = trace.timeline_len() - 1;
        assert!(note_text(&trace, last - 1, Lang::Zh).is_empty());
        assert!(!closing_text(&trace, last, Lang::Zh).is_empty());
        assert!(closing_text(&trace, last - 1, Lang::Zh).is_empty());
    }

    #[test]
    fn the_report_does_not_repeat_the_closing_line() {
        let trace = state(0).trace;
        let last = trace.timeline_len() - 1;
        assert_ne!(
            report_text(&trace, Lang::Zh),
            closing_text(&trace, last, Lang::Zh)
        );
    }

    #[test]
    fn the_second_example_has_no_split_panel() {
        let trace = state(1).trace;
        let last = trace.timeline_len() - 1;
        assert!(part_head(&trace, last, 0, Lang::Zh).is_empty());
        assert_eq!(strip_text(&trace, last, Lang::Zh), "");
        assert!(note_text(&trace, last, Lang::Zh).contains("方向"));
    }

    #[test]
    fn the_rows_and_the_lines_below_them_do_not_collide() {
        let board = Board::compute(Vec2::new(1600.0, 900.0));
        assert!(board.row_y(0) > board.row_y(2));
        assert!(board.row_y(2) > board.shared_y);
        assert!(board.shared_y > board.strip_y);
        assert!(board.strip_y > board.note_y);
        assert!(board.note_y > board.closing_y);
        assert!(board.deficit_x < board.split_x);
        assert!(board.split_y(1) > board.split_note_y);
    }

    #[test]
    fn the_phases_follow_the_acts() {
        let state = state(0);
        assert_eq!(state.phase(0), Phase::Test);
        assert_eq!(state.phase(1), Phase::Count);
        assert_eq!(state.phase(2), Phase::Ratio);
        assert_eq!(state.phase(5), Phase::Classify);
        assert_eq!(state.phase(state.timeline_len() - 1), Phase::Test);
    }
}
