//! A permutation test: twelve numbers, two groups, and the question of whether
//! the gap between them is a finding or an artefact of how they were split.
//!
//! The top left is the data exactly as it came off the bench. Below it, a strip
//! of dots: each dot is one re-dealing of the twelve labels and the gap it
//! produced. The real split sits off to the right as a line. How many dots
//! reach it is `k`, and the whole screen is about what goes under `k`.
//!
//! The table and the strip share the stage, one above the other; the counted
//! ledger takes the right column, because "how many reached it" is a reading of
//! the same numbers, not a caption to the axis.

use std::any::Any;

use bevy::prelude::*;
use helixlang::Anchor;
use helixplay_core::permutation::{self, DRAWS, Example, GROUP, Stage};

use crate::cli::Options;
use crate::layout::{Frame, Slot, Template};
use crate::loc::{Lang, Loc, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Category, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// The value table and its strip are one column; the ledger is the other one.
const PAGE: Template = Template::TableSidebar;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Permutation,
    name: Phrase::new("置换检验", "Permutation test"),
    subtitle: Phrase::new("置换检验 · p 值的分母", "the denominator of a p value"),
    tagline: Phrase::new(
        "分母是 B+1，不是 B：原样不动那一份也在里面",
        "the denominator is B + 1, not B: the split you started with counts too",
    ),
    template: PAGE,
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
/// The name that hangs over the line the real split draws.
const OBSERVED: Phrase = Phrase::new("观察值", "the real gap");

const STAT_VALUES: Phrase = Phrase::new("数", "values");
const STAT_DRAWS: Phrase = Phrase::new("洗牌", "draws");

const HANDOUT_1: Phrase = Phrase::new(
    "显著性一节拿到一列 p 值后直接截断，而这一列 p 值的来源从未演示。本节只回答一件事：十二个数分成两组、差为 45，这个 45 如何变为一个 p 值。",
    "The significance section takes a column of p values and cuts it, never showing where the column came from. This section answers one question: twelve numbers split into two groups with a difference of 45, how does 45 become a p value.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "最直接的做法是重排标签若干次，统计差值不小于观测的次数。若一次也没有，便写 p = 0.000——错在分母：原样不动的那一次也在其中，分子至少为 1。",
    "The direct method permutes the labels and counts differences at least as large. If none occur it writes p = 0.000, which is wrong in the denominator: the unchanged arrangement is one of the permutations, so the numerator is at least one.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "十二个数只有 924 种分组，全部枚举得 p = 0.002；而洗牌法最少只能报 0.040，相差十八倍，全部来自洗牌次数不足。",
    "Twelve numbers admit only 924 splits, and enumerating them gives p = 0.002; shuffling can report no lower than 0.040. The eighteenfold gap comes entirely from too few shuffles.",
);

/// How wide the strip plot's axis runs, either side of zero.
const GAP_MAX: i32 = 48;

/// How many dots can stack before they run out of plot.
const LEVELS: usize = 5;

/// Right edge of the first value column, from the stage's left edge.
///
/// Wide enough for the widest of the four group names plus the two digits that
/// end on this column: the names are `对照` / `处理` in Chinese and `control` /
/// `treated` in English, and 66 px was enough for two Han characters and not
/// for seven Latin ones.
const FIRST_CELL: f32 = 92.0;
/// Distance from one value column to the next: a little over two digits.
const CELL_PITCH: f32 = 52.0;
/// The running sum stands a column and a half past the last number.
const SUM_GAP: f32 = 90.0;
/// One baseline band: heading, group, group, gap.
const ROW_PITCH: f32 = 44.0;
/// Room between the gap line and the top of the strip, for the label that
/// hangs over the real split's line.
const PLOT_TOP_GAP: f32 = 50.0;
/// Room under the strip for its axis labels.
const AXIS_ROOM: f32 = 40.0;
/// Distance from one ledger row to the next.
const LEDGER_PITCH: f32 = 34.0;

/// Where the data, the strip and the ledger sit.
///
/// Everything is measured off the frame: the table hangs from its heading, the
/// strip fills the stage's width and sits on its bottom, and the ledger starts
/// at the rail. The old numbers were a frame of their own — the headings sat
/// 2 px *above* the safe area, and the three lines under the screen were
/// centred on the window, so stepping to this scene and back moved the whole
/// picture.
#[derive(Clone, Copy)]
pub struct Board {
    /// Left edge of the content: the table's labels, and the three lines under
    /// everything.
    pub left: f32,
    /// Right edge of each of the six value columns.
    pub cell_x: [f32; 6],
    /// Right edge of the running sum.
    pub sum_x: f32,
    /// Baseline of the three headings.
    pub head_line: f32,
    /// Centre of the first group's row.
    pub row_a_y: f32,
    /// Centre of the second group's row.
    pub row_b_y: f32,
    /// Centre of the gap line.
    pub gap_y: f32,
    /// Left edge of the strip plot.
    pub plot_x: f32,
    /// Bottom edge of the strip plot.
    pub plot_y: f32,
    /// Width of the strip plot.
    pub plot_w: f32,
    /// Height of the strip plot.
    pub plot_h: f32,
    /// Baseline of the axis labels.
    pub axis_line: f32,
    /// Baseline of the name over the real split's line.
    pub observed_line: f32,
    /// Left edge of the ledger labels.
    pub ledger_x: f32,
    /// Right edge of the ledger values.
    pub ledger_value_x: f32,
    /// Centre of the ledger's first row.
    pub ledger_top_y: f32,
    /// Baseline of the arithmetic line.
    pub strip_line: f32,
    /// Baseline of the line under it.
    pub note_line: f32,
    /// Baseline of the closing line.
    pub closing_line: f32,
    /// Font size for values.
    pub text: f32,
    /// Font size for headings and labels.
    pub small: f32,
}

impl Board {
    /// Places the data, the strip and the ledger from the frame.
    pub fn compute(frame: &Frame) -> Self {
        let stage = frame.main;
        // A window too narrow for two columns drops the rail, and the frame has
        // already said so: the ledger then starts where the table does.
        let rail = frame.rail.unwrap_or(stage);

        let left = stage.min.x;
        let cell_x =
            [0, 1, 2, 3, 4, 5].map(|slot| left + FIRST_CELL + slot as f32 * CELL_PITCH);
        let row_a_y = frame.head - ROW_PITCH;
        let row_b_y = row_a_y - ROW_PITCH;
        let gap_y = row_b_y - ROW_PITCH;
        let plot_y = stage.min.y + AXIS_ROOM;
        // The strip stops far enough below the gap line that the name over the
        // real split does not touch it.
        let plot_h = ((gap_y - PLOT_TOP_GAP) - plot_y).max(40.0);

        Self {
            left,
            cell_x,
            sum_x: cell_x[5] + SUM_GAP,
            head_line: frame.head,
            row_a_y,
            row_b_y,
            gap_y,
            plot_x: stage.min.x,
            plot_y,
            plot_w: stage.width(),
            plot_h,
            axis_line: plot_y - 22.0,
            observed_line: plot_y + plot_h + 14.0,
            ledger_x: rail.min.x,
            ledger_value_x: rail.max.x,
            ledger_top_y: frame.head - ROW_PITCH,
            strip_line: frame.foot.strip,
            note_line: frame.foot.note,
            closing_line: frame.foot.closing,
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

    /// Centre of group `group`'s row.
    pub fn row_y(&self, group: usize) -> f32 {
        if group == 0 {
            self.row_a_y
        } else {
            self.row_b_y
        }
    }

    /// Baseline shared by a row's label, its six numbers and its sum.
    ///
    /// The numbers are the tallest run in the row, so they set the line: set
    /// each run on its own middle and the label sits 2.6 px off the digits.
    pub fn row_line(&self, group: usize) -> f32 {
        textgfx::baseline_of_middle(self.row_y(group), Face::Mono, self.text)
    }

    /// Baseline of the gap line.
    pub fn gap_line(&self) -> f32 {
        textgfx::baseline_of_middle(self.gap_y, Face::Ui, self.text)
    }

    /// Baseline of ledger row `row`.
    pub fn ledger_line(&self, row: usize) -> f32 {
        let middle = self.ledger_top_y - row as f32 * LEDGER_PITCH;
        textgfx::baseline_of_middle(middle, Face::Mono, self.text)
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
        permutation::EXAMPLES[self.index]
    }

    /// Rebuilds the run after the example changed.
    fn rebuild(&mut self) {
        self.trace = permutation::trace(self.example());
        self.board = Board::compute(&Frame::of(self.window, PAGE));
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

    fn example_count(&self) -> usize {
        permutation::EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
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
        self.board = Board::compute(&Frame::of(ctx.window, PAGE));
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
            "分母写 {DRAWS} 就是 {}，写 {DRAWS} 加一就是 {}。两种写法只差一个字符，报出的 p 值却差一个量级。",
            permutation::fixed(trace.naive(tick)),
            permutation::fixed(trace.exact(tick))
        ),
        Lang::En => format!(
            "with {DRAWS} underneath the answer is {}; with {DRAWS} plus one it is {}. One character apart, and the reported p differs by an order of magnitude.",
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
    let lang = ctx.lang;
    let view = ViewMarker::Permutation;
    let trace = &state.trace;

    // Three headings on one baseline: the table at the left edge, the strip's
    // own name at the far end of the axis below it, the ledger over the rail.
    Run::new(
        match lang {
            Lang::Zh => "这十二个数，还能怎么分",
            Lang::En => "twelve numbers, and every other way to split them",
        },
        Face::Ui,
        board.text * 1.15,
        theme::TEXT_DIM,
    )
    .draw(
        ctx,
        Vec2::new(board.left, board.head_line),
        Anchor::West,
        view,
    );

    // Two rows: the group's name, its six numbers, its sum. All three take the
    // row's baseline, so the label and the sum sit with the digits.
    for (group, name) in [(0usize, GROUP_ONE), (1, GROUP_TWO)] {
        let line = board.row_line(group);
        Run::new(name.get(lang), Face::Ui, board.small, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(board.left, line),
            Anchor::West,
            view,
        );
        for slot in 0..GROUP {
            Run::new(
                &cell_text(trace, group, slot),
                Face::Mono,
                board.text,
                theme::TEXT,
            )
            .draw(
                ctx,
                Vec2::new(board.cell_x[slot], line),
                Anchor::East,
                (Part::Cell { group, slot }, view),
            );
        }
        Run::new("", Face::Ui, board.text, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(board.sum_x, line),
            Anchor::East,
            (Part::Sum { group }, view),
        );
    }

    Run::new(&gap_text(trace, lang), Face::Ui, board.text, theme::ACCENT).draw(
        ctx,
        Vec2::new(board.left, board.gap_line()),
        Anchor::West,
        (Part::Gap, view),
    );

    // The strip: zero in the middle, then one dot per draw.
    Run::new(PLOT_HEAD.get(lang), Face::Ui, board.small, theme::TEXT_DIM).draw(
        ctx,
        Vec2::new(board.plot_x + board.plot_w, board.head_line),
        Anchor::East,
        view,
    );
    // The axis now runs the stage's whole width, so its two end labels are
    // hung inside the ends rather than centred on them: centred, half of `-48`
    // sits out in the margin.
    for (gap, anchor) in [
        (-GAP_MAX, Anchor::West),
        (0, Anchor::Center),
        (GAP_MAX, Anchor::East),
    ] {
        Run::new(
            &permutation::signed(gap),
            Face::Mono,
            board.small,
            theme::TEXT_DIM,
        )
        .draw(
            ctx,
            Vec2::new(board.x_of(gap), board.axis_line),
            anchor,
            view,
        );
    }
    ctx.commands.spawn((
        Sprite {
            color: theme::GAP.with_alpha(0.45),
            custom_size: Some(Vec2::new(board.plot_w, 1.2)),
            ..default()
        },
        Transform::from_xyz(board.plot_x + board.plot_w / 2.0, board.plot_y - 2.0, 0.4),
        view,
    ));
    ctx.commands.spawn((
        Sprite {
            color: theme::GAP.with_alpha(0.55),
            custom_size: Some(Vec2::new(1.4, board.plot_h + 8.0)),
            ..default()
        },
        Transform::from_xyz(board.x_of(0), board.plot_y + board.plot_h / 2.0, 0.5),
        Shape::Zero,
        view,
    ));
    ctx.commands.spawn((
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
        view,
    ));
    Run::new(
        OBSERVED.get(lang),
        Face::Ui,
        board.small,
        theme::ACCENT.with_alpha(0.8),
    )
    .draw(
        ctx,
        Vec2::new(board.x_of(trace.example.observed()), board.observed_line),
        Anchor::Center,
        (Part::Observed, view),
    );
    for draw in 0..DRAWS {
        ctx.commands.spawn((
            Sprite {
                color: Color::NONE,
                custom_size: Some(Vec2::splat(13.0)),
                ..default()
            },
            Transform::from_xyz(board.plot_x, board.plot_y, 1.1),
            Shape::Dot { draw },
            view,
        ));
    }

    // The ledger and its numbers.
    Run::new(
        LEDGER_HEAD.get(lang),
        Face::Ui,
        board.small,
        theme::TEXT_DIM,
    )
    .draw(
        ctx,
        Vec2::new(board.ledger_x, board.head_line),
        Anchor::West,
        view,
    );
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
        let line = board.ledger_line(row);
        Run::new(phrase.get(lang), Face::Ui, board.small, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(board.ledger_x, line),
            Anchor::West,
            view,
        );
        Run::new("", Face::Mono, board.text, theme::TEXT).draw(
            ctx,
            Vec2::new(board.ledger_value_x, line),
            Anchor::East,
            (Part::Ledger { row }, view),
        );
    }

    // The three lines under everything, from the frame's own footers and
    // left-aligned like every other screen's: centring them on the window made
    // this the one scene whose sentences slid while the rest stood still.
    for (line, part) in [
        (board.strip_line, Part::Strip),
        (board.note_line, Part::Note),
        (board.closing_line, Part::Closing),
    ] {
        Run::new("", Face::Ui, board.text, theme::TEXT_SECONDARY).draw(
            ctx,
            Vec2::new(board.left, line),
            Anchor::West,
            (part, view),
        );
    }
}

/// Moves the dots into place and fills the ledger as the replay runs.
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

    for (part, mut text, mut color, mut transform) in &mut parts {
        match *part {
            Part::Cell { group, slot } => {
                set_value(&mut text.0, &cell_text(trace, group, slot));
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(board.cell_x[slot], board.row_line(group)),
                    Anchor::East,
                    board.text,
                );
            }
            Part::Sum { group } => {
                let sum = if group == 0 {
                    trace.example.sum_first()
                } else {
                    trace.example.sum_second()
                };
                set_value(&mut text.0, &format!("{} {}", SUM.get(lang), sum));
                // Built as an empty run and aimed at its right edge: without a
                // second placement the words grow out past the column.
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    Vec2::new(board.sum_x, board.row_line(group)),
                    Anchor::East,
                    board.text,
                );
            }
            Part::Gap => {
                set_value(&mut text.0, &gap_text(trace, lang));
            }
            Part::Ledger { row } => {
                set_value(&mut text.0, &ledger_value(trace, tick, row));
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
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(board.ledger_value_x, board.ledger_line(row)),
                    Anchor::East,
                    board.text,
                );
            }
            Part::Observed => {
                // The line only means something once the draws exist.
                let wanted = if stage == Stage::Ask {
                    ""
                } else {
                    OBSERVED.get(lang)
                };
                set_value(&mut text.0, wanted);
                // Centred over the line, and emptied on the opening frame: the
                // anchor has to be worked out again once there are words in it.
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    Vec2::new(board.x_of(trace.example.observed()), board.observed_line),
                    Anchor::Center,
                    board.small,
                );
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

    fn board() -> Board {
        Board::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE))
    }

    #[test]
    fn the_dots_stay_inside_the_strip() {
        let board = board();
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
        let board = board();
        assert!(board.row_a_y > board.row_b_y);
        assert!(board.row_b_y > board.gap_y);
        assert!(board.plot_y > board.strip_line);
        assert!(board.strip_line > board.note_line);
        assert!(board.note_line > board.closing_line);
    }

    #[test]
    fn the_ledger_sits_clear_of_the_value_table() {
        let board = board();
        assert!(board.sum_x < board.ledger_x);
        assert!(board.ledger_value_x < 800.0);
    }

    #[test]
    fn the_table_hangs_from_the_frame_s_heading() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let board = Board::compute(&frame);
        assert_eq!(board.head_line, frame.head);
        // And the three lines under everything are the frame's, not this
        // scene's: they used to be centred on the window instead.
        assert_eq!(board.strip_line, frame.foot.strip);
        assert_eq!(board.note_line, frame.foot.note);
        assert_eq!(board.closing_line, frame.foot.closing);
        assert_eq!(board.left, frame.safe.min.x);
    }

    #[test]
    fn the_strip_fills_the_stage_and_the_ledger_opens_the_rail() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let board = Board::compute(&frame);
        assert_eq!(board.plot_x, frame.main.min.x);
        assert!((board.plot_w - frame.main.width()).abs() < 1e-4);
        let rail = frame.rail.expect("a board has a right column");
        assert_eq!(board.ledger_x, rail.min.x);
        assert_eq!(board.ledger_value_x, rail.max.x);
        // The table stops short of the rail, and the ledger starts after it.
        assert!(board.sum_x < board.ledger_x);
    }

    #[test]
    fn the_group_names_clear_the_first_number() {
        // Measured, not guessed: the widest of the four names plus a seam has
        // to end before the first number's box begins. 66 px held two Han
        // characters and ran `control` straight into the `12`.
        let board = board();
        let widest = [GROUP_ONE, GROUP_TWO]
            .iter()
            .flat_map(|phrase| [phrase.get(Lang::Zh), phrase.get(Lang::En)])
            .map(|name| textgfx::width(name, Face::Ui, board.small))
            .fold(0.0_f32, f32::max);
        let number = textgfx::width("00", Face::Mono, board.text);
        assert!(
            board.left + widest + 12.0 <= board.cell_x[0] - number,
            "widest name {widest}"
        );
    }

    #[test]
    fn the_sum_clears_the_last_number() {
        let board = board();
        let widest = [Lang::Zh, Lang::En]
            .into_iter()
            .map(|lang| {
                textgfx::width(&format!("{} 137", SUM.get(lang)), Face::Ui, board.text)
            })
            .fold(0.0_f32, f32::max);
        // The last number ends on its column; the sum begins a seam after it.
        assert!(
            board.cell_x[5] + 12.0 <= board.sum_x - widest,
            "widest sum {widest}"
        );
    }

    #[test]
    fn the_name_over_the_line_clears_the_gap_line() {
        // On this sample the two land side by side, but only because the label
        // is a row lower than the gap: a short gap line would put them in the
        // same place, and the strip is what would stop being readable.
        let board = board();
        assert!(board.observed_line < board.gap_line() - 20.0);
        assert!(board.observed_line > board.plot_y + board.plot_h);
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
