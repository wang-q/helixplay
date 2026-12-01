//! A permutation test: twelve numbers, two groups, and the question of whether
//! the gap between them is a finding or an artefact of how they were split.
//!
//! The top left is the data exactly as it came off the bench. Below it, a strip
//! of dots: each dot is one re-dealing of the twelve labels and the gap it
//! produced. The real split sits off to the right as a line. How many dots
//! reach it is `k`, and the whole screen is about what goes under `k`.

use std::any::Any;

use bevy::prelude::*;
use bevy::sprite::Anchor;
use helixplay_core::permutation::{self, DRAWS, Example, GROUP, Stage};

use crate::cli::Options;
use crate::loc::{Lang, Loc, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Category, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::theme;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Permutation,
    name: Phrase::new("一个差算不算大", "Is the gap real"),
    subtitle: Phrase::new("p 值的分母是重新分组的次数", "the denominator of a p value"),
    tagline: Phrase::new(
        "分母是 B+1，不是 B：原样不动那一份也在里面",
        "the denominator is B + 1, not B: the split you started with counts too",
    ),
    sheet: crate::layout::Sheet::Board,
    category: Category::Probability,
    aliases: &[
        "permutation",
        "permutation-test",
        "shuffle",
        "randomization",
    ],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

const GROUP_ONE: Phrase = Phrase::new("对照", "control");
const GROUP_TWO: Phrase = Phrase::new("处理", "treated");
const SUM: Phrase = Phrase::new("和", "sum");
const PLOT_HEAD: Phrase = Phrase::new(
    "把标签重发二十四次，每次得到的一个差",
    "one gap per re-dealing of the labels",
);
const LEDGER_HEAD: Phrase = Phrase::new("数出来的", "counted");
const LEDGER_DRAWS: Phrase = Phrase::new("洗牌", "draws");
const LEDGER_REACH: Phrase = Phrase::new("追上的", "reached");
const LEDGER_NAIVE: Phrase = Phrase::new("k / B", "k / B");
const LEDGER_EXACT: Phrase = Phrase::new("(k+1)/(B+1)", "(k+1)/(B+1)");
const LEDGER_ENOUGH: Phrase = Phrase::new("全部 924 种", "all 924 splits");

const STAT_VALUES: Phrase = Phrase::new("数", "values");
const STAT_DRAWS: Phrase = Phrase::new("洗牌", "draws");

const HANDOUT_1: Phrase = Phrase::new(
    "显著性那一屏拿到一列 p 值就开始截，而那一列是怎么来的从没演过。这一屏只回答一件事：十二个数分成两组、差 45，这个 45 凭什么变成一个 p。",
    "The significance screen took a column of p values and started cutting; where that column came from was never shown. This screen answers one thing: twelve numbers split into two groups with a gap of 45, and how that gap becomes a p.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "最顺手的算法是数：把标签重发二十四次，看有几次差得一样多。一次都没有，于是写下 p = 0.000——错在分母。原样不动的那一份也在里面，所以分子至少是 1。",
    "The handiest algorithm counts: deal the labels out again twenty-four times and see how often the gap comes out as wide. Never - so the paper writes p = 0.000, wrong denominator. The split you started with counts too.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "十二个数只有 924 种分法，全试一遍是 0.002，而洗牌最小只能报 0.040——差的十八倍全是洗牌次数。",
    "Twelve numbers have only 924 splits, so all of them can be tried: the answer is 0.002, while twenty-four draws cannot report below 0.040. That eighteen-fold gap is the draw count.",
);

/// How wide the strip plot's axis runs, either side of zero.
const GAP_MAX: i32 = 48;

/// How many dots can stack before they run out of plot.
const LEVELS: usize = 5;

/// Where the data, the strip and the ledger sit.
#[derive(Clone, Copy)]
pub struct Board {
    /// Left edge of the group labels.
    pub label_x: f32,
    /// Right edge of each of the six value columns.
    pub cell_x: [f32; 6],
    /// Left edge of the running sum.
    pub sum_x: f32,
    /// Height of the heading over the values.
    pub head_y: f32,
    /// Centre of the first group's row.
    pub row_a_y: f32,
    /// Centre of the second group's row.
    pub row_b_y: f32,
    /// Height of the gap line.
    pub gap_y: f32,
    /// Left edge of the strip plot.
    pub plot_x: f32,
    /// Bottom edge of the strip plot.
    pub plot_y: f32,
    /// Width of the strip plot.
    pub plot_w: f32,
    /// Height of the strip plot.
    pub plot_h: f32,
    /// Height of the plot's heading.
    pub plot_head_y: f32,
    /// Height of the axis labels.
    pub axis_y: f32,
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
    /// Places the data, the strip and the ledger.
    pub fn compute(_window: Vec2) -> Self {
        Self {
            label_x: -770.0,
            cell_x: [-704.0, -652.0, -600.0, -548.0, -496.0, -444.0],
            sum_x: -382.0,
            head_y: 332.0,
            row_a_y: 288.0,
            row_b_y: 242.0,
            gap_y: 196.0,
            plot_x: -770.0,
            plot_y: 24.0,
            plot_w: 858.0,
            plot_h: 152.0,
            plot_head_y: 332.0,
            axis_y: 2.0,
            ledger_x: 300.0,
            ledger_value_x: 762.0,
            ledger_y: 296.0,
            ledger_gap: 34.0,
            strip_y: -62.0,
            note_y: -128.0,
            closing_y: -196.0,
            text: 20.0,
            small: 15.0,
        }
    }

    /// Where a gap sits along the strip: zero in the middle.
    pub fn x_of(&self, gap: i32) -> f32 {
        let t = gap as f32 / GAP_MAX as f32;
        self.plot_x + self.plot_w * (t + 1.0) / 2.0
    }

    /// Where the `level`-th dot of a stack sits.
    pub fn dot_y(&self, level: usize) -> f32 {
        let height = self.plot_h / LEVELS as f32;
        self.plot_y + height * (level as f32 + 0.5)
    }
}

/// Which example is on screen and what the draws have made of it.
pub struct State {
    index: usize,
    trace: permutation::Trace,
    board: Board,
    window: Vec2,
    revision: u64,
}

impl State {
    /// Opens on the split that does not overlap.
    pub fn new(_options: &Options) -> Self {
        let index = 0;
        let trace = permutation::trace(permutation::EXAMPLES[index]);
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
        permutation::EXAMPLES[self.index]
    }

    /// Rebuilds the run after the example changed.
    fn rebuild(&mut self) {
        self.trace = permutation::trace(self.example());
        self.board = Board::compute(self.window);
        self.revision += 1;
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Permutation
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn speed(&self) -> f32 {
        4.0
    }

    fn phase(&self, tick: usize) -> Phase {
        match self.trace.stage(tick) {
            Stage::Ask | Stage::Report => Phase::Test,
            Stage::Shuffle => Phase::Draw,
            Stage::Count => Phase::Seen,
        }
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let trace = &self.trace;
        vec![
            format!("{} {}", STAT_VALUES.get(lang), permutation::TOTAL),
            format!("{} {}", STAT_DRAWS.get(lang), trace.taken(tick)),
            format!("{} {}", LEDGER_REACH.get(lang), trace.reaching(tick)),
            format!(
                "{} {}",
                LEDGER_EXACT.get(lang),
                match trace.stage(tick) {
                    Stage::Count | Stage::Report =>
                        permutation::fixed(trace.exact(tick)),
                    _ => "-".to_owned(),
                }
            ),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let trace = &self.trace;
        let step = trace.step(tick);
        let example = self.example();
        match trace.stage(tick) {
            Stage::Ask => match lang {
                Lang::Zh => example.question.to_owned(),
                Lang::En => example.question_en.to_owned(),
            },
            Stage::Shuffle => {
                let index = step.draw.unwrap_or(0) + 1;
                match lang {
                    Lang::Zh => format!(
                        "第 {} 次：标签重发一遍，两组和差 {}——{}\u{3002}",
                        index,
                        permutation::signed(step.value),
                        if step.value.abs() >= example.observed().abs() {
                            "这次追上了"
                        } else {
                            "还是没那么大"
                        }
                    ),
                    Lang::En => format!(
                        "draw {}: the labels go out again and the gap comes to {} - {}.",
                        index,
                        permutation::signed(step.value),
                        if step.value.abs() >= example.observed().abs() {
                            "this one reaches it"
                        } else {
                            "still not that wide"
                        }
                    ),
                }
            }
            Stage::Count => match lang {
                Lang::Zh => format!(
                    "二十四次里 {} 次追上 {}：把这一列数完就是 p，剩下的只是分母写哪一个。",
                    trace.reaching(tick),
                    permutation::signed(example.observed())
                ),
                Lang::En => format!(
                    "{} of the twenty-four reach {}: counting this column is the p value, and all that is left is which denominator to write.",
                    trace.reaching(tick),
                    permutation::signed(example.observed())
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

    fn next_example(&mut self) {
        self.index = (self.index + 1) % permutation::EXAMPLES.len();
        self.rebuild();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = permutation::EXAMPLES
            .iter()
            .position(|entry| entry.id == id)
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

/// A cell of the value table: one number, printed as it came in.
fn cell_text(trace: &permutation::Trace, group: usize, slot: usize) -> String {
    let value = trace.example.values[group * GROUP + slot];
    value.to_string()
}

/// Shown on the last tick: how wide the split between the groups is.
fn gap_text(trace: &permutation::Trace, lang: Lang) -> String {
    let example = trace.example;
    match lang {
        Lang::Zh => format!(
            "差 = {} − {} = {}",
            example.sum_second(),
            example.sum_first(),
            permutation::signed(example.observed())
        ),
        Lang::En => format!(
            "gap = {} - {} = {}",
            example.sum_second(),
            example.sum_first(),
            permutation::signed(example.observed())
        ),
    }
}

/// One ledger row: a label and a value, computed from the run.
///
/// The three p values stay blank until the count is in: a p printed next to a
/// running `k` would be read as already settled.
fn ledger_value(trace: &permutation::Trace, tick: usize, row: usize) -> String {
    let counted = matches!(trace.stage(tick), Stage::Count | Stage::Report);
    match row {
        0 => format!("{DRAWS}"),
        1 => format!("{}", trace.reaching(tick)),
        2 if counted => permutation::fixed(trace.naive(tick)),
        3 if counted => permutation::fixed(trace.exact(tick)),
        _ if !counted => String::new(),
        _ => permutation::fixed(trace.enumerated()),
    }
}

/// The arithmetic: both denominators, side by side.
fn strip_text(trace: &permutation::Trace, tick: usize) -> String {
    if matches!(trace.stage(tick), Stage::Ask | Stage::Shuffle) {
        return String::new();
    }
    let k = trace.reaching(tick);
    format!(
        "{k}/{DRAWS} = {}      ({k}+1)/({DRAWS}+1) = {}",
        permutation::fixed(trace.naive(tick)),
        permutation::fixed(trace.exact(tick))
    )
}

/// Why the two numbers differ.
fn note_text(trace: &permutation::Trace, tick: usize, lang: Lang) -> String {
    if matches!(trace.stage(tick), Stage::Ask | Stage::Shuffle) {
        return String::new();
    }
    if trace.reaching(tick) == 0 {
        match lang {
            Lang::Zh => format!(
                "一次都没追上：{} 不是四舍五入，原样不动那一份也在分母里",
                permutation::fixed(trace.naive(tick))
            ),
            Lang::En => format!(
                "never once: {} is not rounding - the split you started with is in the denominator too",
                permutation::fixed(trace.naive(tick))
            ),
        }
    } else {
        match lang {
            Lang::Zh => "p 大的时候那一加几乎看不出来；p 小的时候它就是全部".to_owned(),
            Lang::En => {
                "a large p barely notices the extra one; a small p is nothing else"
                    .to_owned()
            }
        }
    }
}

/// The last line: what the counts could have said if there were no limit.
fn closing_text(trace: &permutation::Trace, tick: usize, lang: Lang) -> String {
    if trace.stage(tick) != Stage::Report {
        return String::new();
    }
    let (all, reach) = trace.splits();
    if trace.reaching(tick) == 0 {
        match lang {
            Lang::Zh => format!(
                "把 {all} 种分法全试一遍是 {}；{DRAWS} 次洗牌最小只能报 {}——分辨率是洗牌次数定的",
                permutation::fixed(trace.enumerated()),
                permutation::fixed(trace.floor())
            ),
            Lang::En => format!(
                "trying all {all} splits gives {}; {DRAWS} draws can report no less than {} - the resolution is the draw count",
                permutation::fixed(trace.enumerated()),
                permutation::fixed(trace.floor())
            ),
        }
    } else {
        match lang {
            Lang::Zh => format!(
                "全试一遍是 {reach}/{all} = {}，洗牌给 {}：p 大的时候，抽二十四次就够",
                permutation::fixed(trace.enumerated()),
                permutation::fixed(trace.exact(tick))
            ),
            Lang::En => format!(
                "all {all} splits give {reach}/{all} = {}; the draws give {} - for a large p, twenty-four is plenty",
                permutation::fixed(trace.enumerated()),
                permutation::fixed(trace.exact(tick))
            ),
        }
    }
}

/// What the report tick says out loud, so it is not the closing line again.
fn report_text(trace: &permutation::Trace, tick: usize, lang: Lang) -> String {
    match lang {
        Lang::Zh => format!(
            "分母写 {DRAWS} 就是 {}，写 {DRAWS} 加一就是 {}。两句话在屏幕上只差一个字符，在论文里差一次能不能发表。",
            permutation::fixed(trace.naive(tick)),
            permutation::fixed(trace.exact(tick))
        ),
        Lang::En => format!(
            "with {DRAWS} underneath the answer is {}; with {DRAWS} plus one it is {}. One character apart on screen, and the difference between publishable and not.",
            permutation::fixed(trace.naive(tick)),
            permutation::fixed(trace.exact(tick))
        ),
    }
}

/// Marks and dots the sync system moves or recolours.
#[derive(Component, Clone, Copy)]
pub enum Shape {
    /// One re-dealing, placed along the strip.
    Dot { draw: usize },
    /// The real split, as a line.
    Observed,
    /// Zero, so the eye has somewhere to start.
    Zero,
}

/// Texts the sync system rewrites.
#[derive(Component, Clone, Copy)]
pub enum Part {
    /// One number of the value table.
    Cell { group: usize, slot: usize },
    /// The running sum at the end of a row.
    Sum { group: usize },
    /// The gap between the two sums.
    Gap,
    /// One ledger value.
    Ledger { row: usize },
    /// The name over the line the real split draws.
    Observed,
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

    commands.spawn((
        Text2d::new(match lang {
            Lang::Zh => "这十二个数，还能怎么分",
            Lang::En => "twelve numbers, and every other way to split them",
        }),
        TextFont {
            font: font.clone().into(),
            font_size: (board.text * 1.15).into(),
            ..default()
        },
        TextColor(theme::TEXT_DIM),
        Anchor::CENTER_LEFT,
        Transform::from_xyz(board.label_x - 4.0, board.head_y, 1.0),
        ViewMarker::Permutation,
    ));

    // Two rows: the group's name, its six numbers, its sum.
    for (group, y, name) in [
        (0usize, board.row_a_y, GROUP_ONE),
        (1, board.row_b_y, GROUP_TWO),
    ] {
        commands.spawn((
            Text2d::new(name.get(lang)),
            TextFont {
                font: font.clone().into(),
                font_size: board.small.into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(board.label_x, y, 1.0),
            ViewMarker::Permutation,
        ));
        for slot in 0..GROUP {
            commands.spawn((
                Text2d::new(cell_text(trace, group, slot)),
                TextFont {
                    font: mono.clone().into(),
                    font_size: board.text.into(),
                    ..default()
                },
                TextColor(theme::TEXT),
                Anchor::CENTER_RIGHT,
                Transform::from_xyz(board.cell_x[slot], y, 1.0),
                Part::Cell { group, slot },
                ViewMarker::Permutation,
            ));
        }
        commands.spawn((
            Text2d::new(String::new()),
            TextFont {
                // The line reads "sum 92", so it carries a Han character and
                // cannot use the monospaced face.
                font: font.clone().into(),
                font_size: board.text.into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Anchor::CENTER_RIGHT,
            Transform::from_xyz(board.sum_x, y, 1.0),
            Part::Sum { group },
            ViewMarker::Permutation,
        ));
    }

    commands.spawn((
        Text2d::new(gap_text(trace, lang)),
        TextFont {
            font: font.clone().into(),
            font_size: board.text.into(),
            ..default()
        },
        TextColor(theme::ACCENT),
        Anchor::CENTER_LEFT,
        Transform::from_xyz(board.label_x, board.gap_y, 1.0),
        Part::Gap,
        ViewMarker::Permutation,
    ));

    // The strip: zero in the middle, then one dot per draw.
    commands.spawn((
        Text2d::new(PLOT_HEAD.get(lang)),
        TextFont {
            font: font.clone().into(),
            font_size: board.small.into(),
            ..default()
        },
        TextColor(theme::TEXT_DIM),
        Anchor::CENTER_LEFT,
        Transform::from_xyz(board.plot_x + board.plot_w, board.plot_head_y, 1.0),
        ViewMarker::Permutation,
    ));
    for gap in [-GAP_MAX, 0, GAP_MAX] {
        commands.spawn((
            Text2d::new(permutation::signed(gap)),
            TextFont {
                font: mono.clone().into(),
                font_size: board.small.into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Anchor::CENTER,
            Transform::from_xyz(board.x_of(gap), board.axis_y, 1.0),
            ViewMarker::Permutation,
        ));
    }
    commands.spawn((
        Sprite {
            color: theme::GAP.with_alpha(0.45),
            custom_size: Some(Vec2::new(board.plot_w, 1.2)),
            ..default()
        },
        Transform::from_xyz(board.plot_x + board.plot_w / 2.0, board.plot_y - 2.0, 0.4),
        ViewMarker::Permutation,
    ));
    commands.spawn((
        Sprite {
            color: theme::GAP.with_alpha(0.55),
            custom_size: Some(Vec2::new(1.4, board.plot_h + 8.0)),
            ..default()
        },
        Transform::from_xyz(board.x_of(0), board.plot_y + board.plot_h / 2.0, 0.5),
        Shape::Zero,
        ViewMarker::Permutation,
    ));
    commands.spawn((
        Sprite {
            color: theme::ACCENT.with_alpha(0.85),
            custom_size: Some(Vec2::new(2.0, board.plot_h + 18.0)),
            ..default()
        },
        Transform::from_xyz(
            board.x_of(trace.example.observed()),
            board.plot_y + board.plot_h / 2.0,
            0.7,
        ),
        Shape::Observed,
        ViewMarker::Permutation,
    ));
    commands.spawn((
        Text2d::new(Phrase::new("观察值", "the real gap").get(lang).to_owned()),
        TextFont {
            font: font.clone().into(),
            font_size: board.small.into(),
            ..default()
        },
        TextColor(theme::ACCENT.with_alpha(0.8)),
        Anchor::CENTER,
        Transform::from_xyz(
            board.x_of(trace.example.observed()),
            board.plot_y + board.plot_h + 12.0,
            1.0,
        ),
        Part::Observed,
        ViewMarker::Permutation,
    ));
    for draw in 0..DRAWS {
        commands.spawn((
            Sprite {
                color: Color::NONE,
                custom_size: Some(Vec2::splat(13.0)),
                ..default()
            },
            Transform::from_xyz(board.plot_x, board.plot_y, 1.1),
            Shape::Dot { draw },
            ViewMarker::Permutation,
        ));
    }

    // The ledger and its numbers.
    commands.spawn((
        Text2d::new(LEDGER_HEAD.get(lang)),
        TextFont {
            font: font.clone().into(),
            font_size: board.small.into(),
            ..default()
        },
        TextColor(theme::TEXT_DIM),
        Anchor::CENTER_LEFT,
        Transform::from_xyz(board.ledger_x, board.head_y, 1.0),
        ViewMarker::Permutation,
    ));
    for (row, phrase) in [
        LEDGER_DRAWS,
        LEDGER_REACH,
        LEDGER_NAIVE,
        LEDGER_EXACT,
        LEDGER_ENOUGH,
    ]
    .into_iter()
    .enumerate()
    {
        let y = board.ledger_y - row as f32 * board.ledger_gap;
        commands.spawn((
            Text2d::new(phrase.get(lang)),
            TextFont {
                font: font.clone().into(),
                font_size: board.small.into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(board.ledger_x, y, 1.0),
            ViewMarker::Permutation,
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
            Transform::from_xyz(board.ledger_value_x, y, 1.0),
            Part::Ledger { row },
            ViewMarker::Permutation,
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
            ViewMarker::Permutation,
        ));
    }
}

/// Moves the dots into place and fills the ledger as the replay runs.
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
    let target = trace.example.observed().abs();

    for (shape, mut sprite, mut transform) in &mut shapes {
        match *shape {
            Shape::Dot { draw } => {
                let shown = draw < step.taken;
                if !shown {
                    sprite.color = Color::NONE;
                    continue;
                }
                let value = trace.value_of(draw);
                let level = (0..draw)
                    .filter(|&earlier| trace.value_of(earlier) == value)
                    .count()
                    .min(LEVELS - 1);
                transform.translation =
                    Vec3::new(board.x_of(value), board.dot_y(level), 1.1);
                let current = step.draw == Some(draw);
                let reaches = value.abs() >= target;
                sprite.color = if current {
                    theme::ACCENT
                } else if reaches {
                    theme::WARM.with_alpha(0.9)
                } else {
                    theme::TEXT_SECONDARY.with_alpha(0.55)
                };
            }
            Shape::Observed => {
                transform.translation.x = board.x_of(trace.example.observed());
                let shown = !matches!(stage, Stage::Ask);
                sprite.color = if shown {
                    theme::ACCENT.with_alpha(0.85)
                } else {
                    theme::ACCENT.with_alpha(0.45)
                };
            }
            Shape::Zero => {}
        }
    }

    for (part, mut text, mut color) in &mut parts {
        match *part {
            Part::Cell { group, slot } => {
                let wanted = cell_text(trace, group, slot);
                set_value(&mut text.0, &wanted);
            }
            Part::Sum { group } => {
                let sum = if group == 0 {
                    trace.example.sum_first()
                } else {
                    trace.example.sum_second()
                };
                set_value(&mut text.0, &format!("{} {}", SUM.get(lang), sum));
            }
            Part::Gap => {
                if text.0 != gap_text(trace, lang) {
                    text.0 = gap_text(trace, lang);
                }
            }
            Part::Ledger { row } => {
                let wanted = ledger_value(trace, tick, row);
                set_value(&mut text.0, &wanted);
                color.0 = match row {
                    // The wrong one stays visible but goes quiet; the right one
                    // is the only bright number in the column.
                    2 => theme::WARM,
                    3 => theme::ACCENT,
                    4 => theme::TEXT_SECONDARY,
                    _ => theme::TEXT,
                };
                if row == 4 && stage != Stage::Report {
                    color.0 = theme::TEXT_DIM;
                }
            }
            Part::Observed => {
                // The line only means something once the draws exist.
                let wanted = if stage == Stage::Ask {
                    String::new()
                } else {
                    Phrase::new("观察值", "the real gap").get(lang).to_owned()
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Strip => {
                let wanted = strip_text(trace, tick);
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = theme::TEXT;
            }
            Part::Note => {
                let wanted = note_text(trace, tick, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = theme::TEXT_SECONDARY;
            }
            Part::Closing => {
                let wanted = closing_text(trace, tick, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = theme::ACCENT;
            }
        }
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

    fn state(index: usize) -> State {
        let mut state = State::new(&Options::default());
        state.index = index;
        state.rebuild();
        state
    }

    #[test]
    fn the_twelve_numbers_are_on_screen_from_the_first_tick() {
        let trace = state(0).trace;
        assert_eq!(cell_text(&trace, 0, 0), "12");
        assert_eq!(cell_text(&trace, 0, 5), "18");
        assert_eq!(cell_text(&trace, 1, 0), "19");
        assert_eq!(cell_text(&trace, 1, 5), "27");
    }

    #[test]
    fn the_sums_are_the_two_groups() {
        let trace = state(0).trace;
        assert_eq!(trace.example.sum_first(), 92);
        assert_eq!(trace.example.sum_second(), 137);
    }

    #[test]
    fn the_gap_line_reads_both_ways_round() {
        let trace = state(0).trace;
        let line = gap_text(&trace, Lang::Zh);
        assert!(line.contains("137"), "{line}");
        assert!(line.contains("+45"), "{line}");
        let english = gap_text(&trace, Lang::En);
        assert!(english.contains("gap"), "{english}");
    }

    #[test]
    fn the_wrong_denominator_shows_zero() {
        let trace = state(0).trace;
        let last = trace.timeline_len() - 1;
        assert_eq!(ledger_value(&trace, last, 2), "0.000");
        assert_eq!(ledger_value(&trace, last, 3), "0.040");
        assert_eq!(ledger_value(&trace, last, 4), "0.002");
    }

    #[test]
    fn the_strip_waits_for_the_count() {
        let trace = state(0).trace;
        assert_eq!(strip_text(&trace, 0), "");
        assert_eq!(strip_text(&trace, 5), "");
        let last = trace.timeline_len() - 1;
        let line = strip_text(&trace, last);
        assert!(line.contains("0/24 = 0.000"), "{line}");
        assert!(line.contains("(0+1)/(24+1) = 0.040"), "{line}");
    }

    #[test]
    fn nothing_is_after_the_first_draw_that_has_not_happened() {
        let trace = state(0).trace;
        // The count column is empty until the draws are all in.
        assert_eq!(trace.reaching(1), 0);
        assert_eq!(ledger_value(&trace, 1, 1), "0");
        // And the strip does not show draws that have not been made.
        assert_eq!(trace.taken(0), 0);
        assert_eq!(trace.taken(1), 1);
    }

    #[test]
    fn no_p_value_is_shown_before_the_count() {
        let trace = state(0).trace;
        for tick in 0..=DRAWS {
            assert_eq!(ledger_value(&trace, tick, 2), "", "tick {tick}");
            assert_eq!(ledger_value(&trace, tick, 3), "", "tick {tick}");
            assert_eq!(ledger_value(&trace, tick, 4), "", "tick {tick}");
        }
        let last = trace.timeline_len() - 1;
        assert_eq!(ledger_value(&trace, last, 3), "0.040");
    }

    #[test]
    fn the_note_says_zero_is_not_rounding_when_nothing_reached() {
        let trace = state(0).trace;
        let last = trace.timeline_len() - 1;
        let note = note_text(&trace, last, Lang::Zh);
        assert!(note.contains("一次都没追上"), "{note}");
        assert!(!note.contains("四舍五入是"), "{note}");
    }

    #[test]
    fn the_note_says_the_extra_one_barely_matters_when_it_did_reach() {
        let trace = state(1).trace;
        let last = trace.timeline_len() - 1;
        let note = note_text(&trace, last, Lang::Zh);
        assert!(note.contains("p 大的时候"), "{note}");
    }

    #[test]
    fn the_closing_line_names_the_enumeration() {
        let trace = state(0).trace;
        let last = trace.timeline_len() - 1;
        let closing = closing_text(&trace, last, Lang::Zh);
        assert!(closing.contains("924"), "{closing}");
        assert!(closing.contains("0.002"), "{closing}");
        assert!(closing.contains("0.040"), "{closing}");
    }

    #[test]
    fn the_closing_line_is_empty_before_the_report() {
        let trace = state(0).trace;
        let last = trace.timeline_len() - 1;
        assert!(closing_text(&trace, last - 1, Lang::Zh).is_empty());
        assert!(closing_text(&trace, 3, Lang::Zh).is_empty());
    }

    #[test]
    fn the_report_does_not_repeat_the_closing_line() {
        let trace = state(0).trace;
        let last = trace.timeline_len() - 1;
        assert_ne!(
            report_text(&trace, last, Lang::Zh),
            closing_text(&trace, last, Lang::Zh)
        );
    }

    #[test]
    fn the_dots_stay_inside_the_strip() {
        let board = Board::compute(Vec2::new(1600.0, 900.0));
        for gap in -GAP_MAX..=GAP_MAX {
            let x = board.x_of(gap);
            assert!(x >= board.plot_x - 0.01, "{gap}");
            assert!(x <= board.plot_x + board.plot_w + 0.01, "{gap}");
        }
        assert!((board.x_of(0) - (board.plot_x + board.plot_w / 2.0)).abs() < 0.01);
        for level in 0..LEVELS {
            assert!(board.dot_y(level) >= board.plot_y);
            assert!(board.dot_y(level) <= board.plot_y + board.plot_h);
        }
    }

    #[test]
    fn the_rows_and_the_strip_clear_the_lines_under_them() {
        let board = Board::compute(Vec2::new(1600.0, 900.0));
        assert!(board.row_a_y > board.row_b_y);
        assert!(board.row_b_y > board.gap_y);
        assert!(board.plot_y > board.strip_y);
        assert!(board.strip_y > board.note_y);
        assert!(board.note_y > board.closing_y);
    }

    #[test]
    fn the_ledger_sits_clear_of_the_value_table() {
        let board = Board::compute(Vec2::new(1600.0, 900.0));
        assert!(board.sum_x < board.ledger_x);
        assert!(board.ledger_value_x < 800.0);
    }

    #[test]
    fn the_phases_follow_the_acts() {
        let state = state(0);
        let trace = &state.trace;
        let last = trace.timeline_len() - 1;
        assert_eq!(state.phase(0), Phase::Test);
        assert_eq!(state.phase(1), Phase::Draw);
        assert_eq!(state.phase(last - 1), Phase::Seen);
        assert_eq!(state.phase(last), Phase::Test);
    }
}
