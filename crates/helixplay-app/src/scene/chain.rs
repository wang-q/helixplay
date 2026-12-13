//! Chaining: which hits belong to the same piece of homology.
//!
//! The screen picks up where `dotplot` stops: a pile of high-scoring pairs on a
//! coordinate grid, and two ways to stitch them into a chain. Greedy takes the
//! biggest block first and appends whatever still fits behind the tail; the
//! chain pass asks every block which predecessor leaves the best total once the
//! gaps are paid. On this example the two disagree on one move, and the jump the
//! greedy pass never priced costs it 54 points.

use bevy::prelude::*;
use helixlang::Anchor;

use helixplay_core::chain::{Block, Chain, EXAMPLES, GRID, Stage, Trace};

use crate::cli::Options;
use crate::layout::{Frame, Slot, Template};
use crate::loc::{Lang, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// The plot has to be square and 560 px is what the blocks need, so the picture
/// wants the whole body: a two-column template would hand it a 370 px main slot
/// and the blocks would have to shrink by a third. The column is not a side
/// panel either — it belongs beside the plot, on the same centre line.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Chain,
    name: Phrase::new("共线性链", "Colinear chaining"),
    subtitle: Phrase::new("共线性链 · 接谁最优", "Blocks into chains"),
    tagline: Phrase::new(
        "在命中块中选出共线性的最优链",
        "Choosing the best colinear chain from a set of hits",
    ),
    template: PAGE,
    category: crate::scene::Category::Pairwise,
    aliases: &["chain", "chaining", "axtchain", "synteny", "blocks"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3, HANDOUT_4],
};

const HANDOUT_1: Phrase = Phrase::new(
    "点阵比对最后交出的不是一串对齐的字母，而是一组命中块——两条序列上彼此相似的一段。一对基因组能有上百万块，大半来自重复序列。要挑的是其中同向、不交叉的那一串：一条共线性链。",
    "A dot plot does not hand back a string of aligned letters but a set of blocks, each a stretch where the two sequences look alike. A genome pair yields millions, mostly repeats. What we want is the run that keeps the same order on both axes without crossing: one colinear chain.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "最直接的做法是按分数从高到低贪心：能接在链尾就接。分数与「接上要跨多少格」是两回事，代价要等接上之后才结算。",
    "The direct approach is greedy by score: take blocks from the top and append whatever fits the chain's end. Score and the gap a join must cross are two different things, and the bill is settled only after the join.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "正确做法是对每一块求「以它结尾的最优链」：它自身分数 + 某个前驱的最优链 − 两轴间空格的罚分，在全部合格前驱中取最大。合格指在两轴上都排在它前面、不交叉。",
    "The correct recurrence asks, for each block, the best chain ending there: its own score, plus one predecessor's best chain, minus the gap penalty between them, maximised over every legal predecessor — one that comes earlier on both axes and does not cross.",
);
const HANDOUT_4: Phrase = Phrase::new(
    "图中贪心先取最高分的块，它落在重复序列上；能与之相接的只有末端块，衔接要跨 44 格。逐块求最优的链停在主对角线上，四块净得 46 分。",
    "Here greedy takes the highest-scoring hit, which sits on a repeat; the only hit it can reach is the last one, and the join spans 44 cells. The chained answer stays on the main diagonal and nets 46 over four hits.",
);

const OPENING: Phrase = Phrase::new(
    "七个块，怎么串成一条链？",
    "Seven blocks: how do they make a chain?",
);
const ASK: Phrase = Phrase::new("接谁不接谁？", "which joins pay?");
const BLOCKS: Phrase = Phrase::new("块", "blocks");
const GRID_LABEL: Phrase = Phrase::new("网格", "grid");
const GREEDY: Phrase = Phrase::new("贪心", "greedy");
const BEST: Phrase = Phrase::new("逐块", "best");
const BAND: Phrase = Phrase::new("重复带", "repeat band");
const QUERY_AXIS: Phrase = Phrase::new("查询", "query");
const TARGET_AXIS: Phrase = Phrase::new("目标", "target");
const REFUSED: Phrase = Phrase::new("接不上", "does not fit");
const JUMP: Phrase = Phrase::new("跳", "jump");
const CELLS: Phrase = Phrase::new("格", "bases");
const POINTS: Phrase = Phrase::new("分", "points");
const NET: Phrase = Phrase::new("净", "net");
const CANDIDATES: Phrase = Phrase::new("个前驱", "predecessors");
const NO_PRED: Phrase = Phrase::new("没有前驱", "no predecessor");
const ANSWER: Phrase = Phrase::new("两条链的净分", "the two nets");
const APART: Phrase = Phrase::new("差", "apart");
const WATCH: Phrase = Phrase::new(
    "贪心先接链，逐块再求最优：两者差在哪里？",
    "Greedy joins first, then the best chain per block: where do they differ?",
);
const COUNT: Phrase = Phrase::new("块", "blocks");
const COUNT_ONE: Phrase = Phrase::new("块", "block");
const WAYS: Phrase = Phrase::new("两种串法", "two ways to chain");
const LEGEND: Phrase = Phrase::new(
    "虚线：接上时要付的空格",
    "dashes: the gap a join has to pay",
);

/// Largest side the plot takes, in world units.
const SIDE: f32 = 560.0;
/// Room left of the plot for the target labels.
const TARGET_BAND: f32 = 16.0;
/// Block bar thickness.
const BAR: f32 = 8.0;
/// Spacing between two dashes of a connector.
const DASH: f32 = 8.0;
/// Dashes one connector may use; longer jumps space them out instead.
const DASH_MAX: usize = 48;
/// Gap between the plot and the right-hand column.
const COLUMN_GAP: f32 = 64.0;
/// Width the right-hand column is given when the block is centred.
const COLUMN_WIDTH: f32 = 260.0;
/// Steps between two ticks on either axis.
const TICK: u32 = 20;
/// From the column's heading down to the legend under the working.
const COLUMN_HEIGHT: f32 = 264.0;
/// Baselines inside the column, measured down from the heading's.
const ROW_STEPS: [f32; 3] = [44.0, 38.0, 34.0];
/// Distance from the last priced row to the first line of working.
const NOTE_STEP: f32 = 48.0;
/// Distance between two lines of working.
const NOTE_GAP: f32 = 30.0;
/// Distance from the last line of working down to the legend.
const LEGEND_STEP: f32 = 60.0;
/// Size of the numbers on the two axes.
const TICK_SIZE: f32 = 11.0;
/// Size of a block's letter and score.
const LABEL_SIZE: f32 = 12.0;
/// Size of the two axis names.
const AXIS_SIZE: f32 = 13.0;
/// Size of the column's heading.
const HEAD_SIZE: f32 = 15.0;
/// Size of the column's three priced rows: the last one is the reminder.
const ROW_SIZE: [f32; 3] = [16.0, 16.0, 13.0];
/// Size of a line of working, and of the legend under it.
const NOTE_SIZE: f32 = 14.0;
const LEGEND_SIZE: f32 = 13.0;

/// Where everything sits for the current frame.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    /// Bottom-left corner of the plot.
    pub origin: Vec2,
    /// World units per base.
    pub scale: f32,
    /// Left edge of the right-hand column.
    pub column: f32,
    /// Baselines of the column's heading and its three priced rows.
    pub rows: [f32; 4],
    /// Baseline of the first line of working.
    pub first_note: f32,
    /// Distance between two lines of working.
    pub note_gap: f32,
    /// Baseline of the legend.
    pub legend: f32,
}

impl Default for Layout {
    fn default() -> Self {
        Self::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE))
    }
}

impl Layout {
    /// Centres the plot plus the column inside the canvas.
    ///
    /// The square is cut from the canvas' height, so the picture keeps the
    /// block's true shape and the whole group - square, gap, column - is
    /// centred horizontally. The column hangs off the middle of the square
    /// rather than off its top: the four lines of type are the caption of the
    /// whole plot, and the plot has no other caption.
    pub fn compute(frame: &Frame) -> Self {
        let canvas = frame.main;
        // The height is the binding constraint: a square 560 tall leaves the
        // column its 260 px beside it with room to spare on both sides.
        // 52 px of the height are the target axis' name and its breathing
        // room: the square is centred, so anything taken off the top is taken
        // off the bottom too.
        let side = SIDE
            .min(canvas.height() - 52.0)
            .min(canvas.width() - COLUMN_GAP - COLUMN_WIDTH)
            .max(240.0);
        let block = side + COLUMN_GAP + COLUMN_WIDTH;
        let left = canvas.center().x - block * 0.5;
        let origin = Vec2::new(left, canvas.center().y - side * 0.5);
        let heading = origin.y + side * 0.5 + COLUMN_HEIGHT * 0.5;
        let rows = [
            heading,
            heading - ROW_STEPS[0],
            heading - ROW_STEPS[0] - ROW_STEPS[1],
            heading - ROW_STEPS[0] - ROW_STEPS[1] - ROW_STEPS[2],
        ];
        let first_note = rows[3] - NOTE_STEP;
        Self {
            origin,
            scale: side / GRID as f32,
            column: origin.x + side + COLUMN_GAP,
            rows,
            first_note,
            note_gap: NOTE_GAP,
            legend: first_note - 2.0 * NOTE_GAP - LEGEND_STEP,
        }
    }

    /// Where base `q` of the query and base `t` of the target meet.
    pub fn at(&self, q: u32, t: u32) -> Vec2 {
        self.origin + Vec2::new(q as f32 * self.scale, t as f32 * self.scale)
    }

    /// Centre of a block's diagonal bar.
    pub fn block_centre(&self, block: &Block) -> Vec2 {
        self.at((block.q0 + block.q1) / 2, (block.t0 + block.t1) / 2)
    }

    /// Baseline of a block's letter and score: clear of the bar's upper end.
    pub fn label_at(&self, block: &Block) -> Vec2 {
        let at = self.block_centre(block) + Vec2::new(13.0, -14.0);
        Vec2::new(
            at.x,
            textgfx::baseline_of_middle(at.y, Face::Mono, LABEL_SIZE),
        )
    }

    /// Length of a block's bar: its bases run one base right and one base up.
    pub fn bar_length(&self, block: &Block) -> f32 {
        block.len() as f32 * self.scale * std::f32::consts::SQRT_2
    }

    /// Baseline of the query-axis tick for `q`, hanging under the axis.
    pub fn query_tick(&self, q: u32) -> Vec2 {
        self.at(q, 0) - Vec2::new(0.0, 12.0)
    }

    /// Middle of the target-axis tick for `t`, left of the axis.
    pub fn target_tick(&self, t: u32) -> Vec2 {
        self.at(0, t) - Vec2::new(TARGET_BAND, 0.0)
    }

    /// Baseline of the query axis' name.
    pub fn query_name(&self) -> Vec2 {
        self.at(GRID / 2, 0) - Vec2::new(0.0, 36.0)
    }

    /// Baseline of the target axis' name, right-aligned to the axis' top.
    pub fn target_name(&self) -> Vec2 {
        self.at(0, GRID) + Vec2::new(-4.0, 22.0)
    }

    /// Baseline of one line of working.
    pub fn note_y(&self, index: usize) -> f32 {
        self.first_note - index as f32 * self.note_gap
    }
}

/// Which chain a connector belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    /// The greedy pass.
    Greedy,
    /// The chain pass.
    Best,
    /// What is left once the winner is taken: the duplicate band.
    Second,
}

/// One connector between two blocks of a chain.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Connector {
    /// Which chain.
    pub which: Which,
    /// Position of the pair inside that chain.
    pub index: usize,
}

/// One dash of a connector.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dash;

/// One block's diagonal bar.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bar(pub usize);

/// A text node the scene rewrites as the replay moves.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The block's letter and score.
    Label(usize),
    /// Heading of the right-hand column.
    Heading,
    /// One priced chain: 0 greedy, 1 best, 2 duplicate band.
    Row(usize),
    /// One line of working, top to bottom.
    Note(usize),
    /// Query axis name.
    QueryAxis,
    /// Target axis name.
    TargetAxis,
}

/// The open example, at whatever tick the transport is on.
pub struct State {
    trace: Trace,
    layout: Layout,
    revision: u64,
}

impl State {
    /// Opens the example asked for, else the first one.
    pub fn new(options: &Options) -> Self {
        let example = options
            .example
            .as_deref()
            .and_then(|id| EXAMPLES.iter().find(|entry| entry.id == id).copied())
            .unwrap_or(EXAMPLES[0]);
        Self {
            trace: example.trace(),
            layout: Layout::default(),
            revision: 0,
        }
    }

    /// Clamps a tick to the trace.
    fn clamp(&self, tick: usize) -> usize {
        tick.min(self.trace.timeline_len() - 1)
    }

    /// The chain a row is showing at `tick`, priced as far as it has grown.
    fn row(&self, which: Which, tick: usize) -> Chain {
        let blocks = match which {
            Which::Greedy => self.trace.greedy_chain_at(tick),
            Which::Best => self.trace.best_chain_at(tick),
            Which::Second => {
                if self.trace.is_final(tick) {
                    self.trace.second_chain().blocks.clone()
                } else {
                    Vec::new()
                }
            }
        };
        price(&self.trace, blocks)
    }
}

/// Prices a list of blocks with the same rule the trace uses.
fn price(trace: &Trace, blocks: Vec<usize>) -> Chain {
    let mut gross = 0;
    let mut cost = 0;
    for (index, id) in blocks.iter().enumerate() {
        gross += trace.block(*id).score();
        if index > 0 {
            let gap = trace
                .block(blocks[index - 1])
                .gap_to(trace.block(*id))
                .unwrap_or(0);
            cost += gap as i32;
        }
    }
    Chain {
        blocks,
        gross,
        cost,
        net: gross - cost,
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Chain
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn phase(&self, tick: usize) -> Phase {
        match self.trace.stage_at(self.clamp(tick)) {
            Stage::Greedy(_) => Phase::Greedy,
            Stage::Ask | Stage::Choose(_) | Stage::Verdict => Phase::Best,
        }
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let tick = self.clamp(tick);
        vec![
            format!(
                "{} {} · {} {GRID}",
                BLOCKS.get(lang),
                self.trace.blocks().len(),
                GRID_LABEL.get(lang)
            ),
            priced(GREEDY.get(lang), &self.row(Which::Greedy, tick), lang),
            priced(BEST.get(lang), &self.row(Which::Best, tick), lang),
            priced(BAND.get(lang), self.trace.second_chain(), lang),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let trace = &self.trace;
        let tick = self.clamp(tick);
        match trace.stage_at(tick) {
            Stage::Ask => format!(
                "{}\n{} {} · {}",
                OPENING.get(lang),
                trace.blocks().len(),
                BLOCKS.get(lang),
                ASK.get(lang)
            ),
            Stage::Greedy(_) => match trace.join_at(tick) {
                Some(join) => {
                    let letter = letter(join.block);
                    let score = trace.block(join.block).score();
                    if join.taken {
                        match (join.cost, lang) {
                            (0, Lang::Zh) => {
                                format!(
                                    "{letter} {score} {} · {}",
                                    POINTS.get(lang),
                                    FIRST.get(lang)
                                )
                            }
                            (0, Lang::En) => {
                                format!("{letter} {score} points · {}", FIRST.get(lang))
                            }
                            (cost, Lang::Zh) => format!(
                                "{letter} {score} 分 · 接在 {} 后，跳 {cost} 格",
                                previous(trace, tick)
                            ),
                            (cost, Lang::En) => format!(
                                "{letter} {score} points · after {}, jump {cost} bases",
                                previous(trace, tick)
                            ),
                        }
                    } else {
                        format!(
                            "{letter} {score} {} · {}",
                            POINTS.get(lang),
                            REFUSED.get(lang)
                        )
                    }
                }
                None => OPENING.get(lang).to_owned(),
            },
            Stage::Choose(_) => match trace.step_at(tick) {
                Some(step) => {
                    let tag = letter(step.block);
                    let mut line = format!(
                        "{tag} · {} {}",
                        step.candidates.len(),
                        CANDIDATES.get(lang)
                    );
                    for candidate in step.candidates.iter().take(2) {
                        line.push_str(&format!(
                            " · {} {} {}",
                            letter(candidate.pred),
                            ARROW.get(lang),
                            signed(candidate.total, lang)
                        ));
                    }
                    if step.candidates.is_empty() {
                        line = format!("{tag} · {}", NO_PRED.get(lang));
                    }
                    line
                }
                None => OPENING.get(lang).to_owned(),
            },
            Stage::Verdict => format!(
                "{} {} · {} {}",
                GREEDY.get(lang),
                signed(trace.greedy_chain().net, lang),
                BEST.get(lang),
                signed(trace.best_chain().net, lang)
            ),
        }
    }

    fn example_name(&self, lang: Lang) -> String {
        match lang {
            Lang::Zh => EXAMPLES[0].zh.to_owned(),
            Lang::En => EXAMPLES[0].en.to_owned(),
        }
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    fn next_example(&mut self) {}

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.layout = Layout::compute(&Frame::of(ctx.window, PAGE));
        render(ctx, self.layout, &self.trace);
        self.revision += 1;
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

const FIRST: Phrase = Phrase::new("起点", "start");
const ARROW: Phrase = Phrase::new("→", "->");

/// `A` for block 0 and so on: the letters are the screen's names for the blocks.
fn letter(index: usize) -> String {
    char::from(b'A' + (index as u8 % 26)).to_string()
}

/// A score that keeps its sign, because the comparison is the point.
fn signed(value: i32, lang: Lang) -> String {
    match lang {
        Lang::Zh => format!("{value:+}{}", POINTS.get(lang)),
        Lang::En => format!("{value:+}"),
    }
}

/// One priced chain row: `贪心 2 块 · 38 - 46 = -8`.
fn priced(label: &str, chain: &Chain, lang: Lang) -> String {
    let count = chain.blocks.len();
    if count == 0 {
        return format!("{label} {DASH_MARK}");
    }
    let unit = if count > 1 {
        COUNT.get(lang)
    } else {
        COUNT_ONE.get(lang)
    };
    match lang {
        Lang::Zh => format!(
            "{label} {count} {unit} · {} - {} = {}",
            chain.gross, chain.cost, chain.net
        ),
        Lang::En => format!(
            "{label}: {count} {unit} · {} - {} = {}",
            chain.gross, chain.cost, chain.net
        ),
    }
}

/// Shown instead of a price when a chain has not started yet.
const DASH_MARK: &str = "—";

/// Spawns the grid, the bars, the connectors and the column.
fn render(ctx: &mut BuildCtx, layout: Layout, trace: &Trace) {
    let lang = ctx.lang;

    // Faint grid every ten bases, the two axes solid on top of it.
    for step in (0..=GRID).step_by(10) {
        for (from, to) in [
            (layout.at(step, 0), layout.at(step, GRID)),
            (layout.at(0, step), layout.at(GRID, step)),
        ] {
            ctx.commands.spawn((
                Sprite::from_color(
                    theme::mix(theme::BG, theme::TEXT_DIM, 0.18),
                    (to - from).abs() + Vec2::splat(1.0),
                ),
                Transform::from_xyz((from.x + to.x) * 0.5, (from.y + to.y) * 0.5, -2.0),
                ViewMarker::Chain,
            ));
        }
    }
    for (from, to) in [
        (layout.at(0, 0), layout.at(GRID, 0)),
        (layout.at(0, 0), layout.at(0, GRID)),
    ] {
        ctx.commands.spawn((
            Sprite::from_color(theme::TEXT_DIM, (to - from).abs() + Vec2::splat(1.4)),
            Transform::from_xyz((from.x + to.x) * 0.5, (from.y + to.y) * 0.5, -1.0),
            ViewMarker::Chain,
        ));
    }

    // Tick labels. The query row hangs under its axis, the target column stands
    // left of its own, so one is given a baseline and the other a middle.
    for step in (0..=GRID).step_by(TICK as usize) {
        Run::new(&step.to_string(), Face::Mono, TICK_SIZE, theme::TEXT_DIM).draw(
            ctx,
            layout.query_tick(step),
            Anchor::Center,
            ViewMarker::Chain,
        );
        let at = layout.target_tick(step);
        Run::new(&step.to_string(), Face::Mono, TICK_SIZE, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(
                at.x,
                textgfx::baseline_of_middle(at.y, Face::Mono, TICK_SIZE),
            ),
            Anchor::East,
            ViewMarker::Chain,
        );
    }
    for (at, anchor, phrase, part) in [
        (
            layout.query_name(),
            Anchor::Center,
            QUERY_AXIS,
            Part::QueryAxis,
        ),
        (
            layout.target_name(),
            Anchor::East,
            TARGET_AXIS,
            Part::TargetAxis,
        ),
    ] {
        Run::new(phrase.get(lang), Face::Ui, AXIS_SIZE, theme::TEXT_SECONDARY).draw(
            ctx,
            at,
            anchor,
            (part, ViewMarker::Chain),
        );
    }

    // One bar per block, rotated onto the diagonal, with its letter and score.
    for (index, block) in trace.blocks().iter().enumerate() {
        let centre = layout.block_centre(block);
        ctx.commands.spawn((
            Sprite::from_color(theme::NEUTRAL, Vec2::new(layout.bar_length(block), BAR)),
            Transform::from_xyz(centre.x, centre.y, 1.0)
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)),
            Bar(index),
            ViewMarker::Chain,
        ));
        let at = layout.label_at(block);
        Run::new(
            &format!("{} {}", letter(index), block.score()),
            Face::Mono,
            LABEL_SIZE,
            theme::TEXT_DIM,
        )
        .draw(
            ctx,
            at,
            Anchor::Center,
            (Part::Label(index), ViewMarker::Chain),
        );
    }

    // Connectors: the two chains, plus the duplicate band the verdict adds.
    for (which, chain) in [
        (Which::Greedy, trace.greedy_chain()),
        (Which::Best, trace.best_chain()),
        (Which::Second, trace.second_chain()),
    ] {
        for index in 0..chain.blocks.len().saturating_sub(1) {
            let from = trace.block(chain.blocks[index]);
            let to = trace.block(chain.blocks[index + 1]);
            for (at, horizontal) in dashes(
                layout.at(from.q1, from.t1),
                layout.at(from.q1, to.t0),
                layout.at(to.q0, to.t0),
            ) {
                ctx.commands.spawn((
                    Sprite::from_color(
                        Color::NONE,
                        if horizontal {
                            Vec2::new(4.0, 1.6)
                        } else {
                            Vec2::new(1.6, 4.0)
                        },
                    ),
                    Transform::from_xyz(at.x, at.y, 1.5),
                    Connector { which, index },
                    Dash,
                    ViewMarker::Chain,
                ));
            }
        }
    }

    // The right-hand column: heading, three priced rows, three lines of working,
    // then the legend. Every line starts on the column's left edge - centring
    // them rags them against each other, since the rows are not the same width.
    let column = layout.column;
    for (y, size, part) in [
        (layout.rows[0], HEAD_SIZE, Part::Heading),
        (layout.rows[1], ROW_SIZE[0], Part::Row(0)),
        (layout.rows[2], ROW_SIZE[1], Part::Row(1)),
        (layout.rows[3], ROW_SIZE[2], Part::Row(2)),
    ] {
        Run::new("", Face::Ui, size, theme::TEXT_SECONDARY).draw(
            ctx,
            Vec2::new(column, y),
            Anchor::West,
            (part, ViewMarker::Chain),
        );
    }
    Run::new(LEGEND.get(lang), Face::Ui, LEGEND_SIZE, theme::TEXT_DIM).draw(
        ctx,
        Vec2::new(column, layout.legend),
        Anchor::West,
        ViewMarker::Chain,
    );
    for index in 0..3 {
        Run::new("", Face::Ui, NOTE_SIZE, theme::TEXT_SECONDARY).draw(
            ctx,
            Vec2::new(column, layout.note_y(index)),
            Anchor::West,
            (Part::Note(index), ViewMarker::Chain),
        );
    }
}

/// Dashes along the two legs of an L-shaped connector.
fn dashes(start: Vec2, corner: Vec2, end: Vec2) -> Vec<(Vec2, bool)> {
    let mut out = Vec::new();
    for (from, to, horizontal) in [(start, corner, false), (corner, end, true)] {
        let length = from.distance(to);
        if length < 2.0 {
            continue;
        }
        let step = (length / DASH_MAX as f32).max(DASH);
        let count = (length / step).floor().max(1.0) as usize;
        for index in 0..count {
            let at = from.lerp(to, (index as f32 + 0.5) / count as f32);
            out.push((at, horizontal));
        }
    }
    out
}

/// Repaints the bars, the connectors and the column for the current tick.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<crate::loc::Loc>,
    mut bars: Query<(&Bar, &mut Sprite), Without<Dash>>,
    mut marks: Query<(&Connector, &mut Sprite), With<Dash>>,
    mut parts: Query<(&Part, &mut Text2d, &mut TextColor, &mut Transform), Without<Bar>>,
    mut frame: Local<Option<(usize, u64, Lang)>>,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let tick = state.clamp(playback.tick());
    let key = (tick, state.revision, loc.lang);
    if *frame == Some(key) {
        return;
    }
    *frame = Some(key);

    let greedy = state.row(Which::Greedy, tick);
    let best = state.row(Which::Best, tick);
    let band = state.row(Which::Second, tick);
    let stage = state.trace.stage_at(tick);

    for (bar, mut sprite) in &mut bars {
        sprite.color = bar_colour(state, bar.0, tick, &greedy, &best, stage);
    }

    for (connector, mut sprite) in &mut marks {
        let packed = match connector.which {
            Which::Greedy => state.trace.greedy_chain(),
            Which::Best => state.trace.best_chain(),
            Which::Second => state.trace.second_chain(),
        };
        let grown = match connector.which {
            Which::Greedy => &greedy.blocks,
            Which::Best => &best.blocks,
            Which::Second => &band.blocks,
        };
        // A connector shows once both of its blocks are in the chain being
        // drawn; the chain pass can switch branches, so compare the pair.
        let shown = packed
            .blocks
            .get(connector.index..connector.index + 2)
            .is_some_and(|pair| grown.windows(2).any(|step| step == pair));
        sprite.color = if shown {
            match connector.which {
                Which::Greedy => theme::MISS,
                Which::Best => theme::MATCH,
                Which::Second => theme::TEXT_SECONDARY,
            }
        } else {
            Color::NONE
        };
    }

    let heading = match stage {
        Stage::Ask => WAYS.get(loc.lang),
        Stage::Greedy(_) => GREEDY.get(loc.lang),
        Stage::Choose(_) => BEST.get(loc.lang),
        Stage::Verdict => ANSWER.get(loc.lang),
    };
    let rows = [
        priced(GREEDY.get(loc.lang), &greedy, loc.lang),
        priced(BEST.get(loc.lang), &best, loc.lang),
        priced(BAND.get(loc.lang), &band, loc.lang),
    ];
    let notes = working(state, tick, loc.lang);

    for (part, mut text, mut color, mut transform) in &mut parts {
        match part {
            Part::Label(index) => {
                let at = state.layout.label_at(state.trace.block(*index));
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    at,
                    Anchor::Center,
                    LABEL_SIZE,
                );
                let paint = bar_colour(state, *index, tick, &greedy, &best, stage);
                *color = TextColor(if paint == theme::NEUTRAL {
                    theme::TEXT_DIM
                } else {
                    theme::TEXT
                });
            }
            Part::Heading => {
                if text.0 != heading {
                    text.0 = heading.to_owned();
                }
                *color = TextColor(theme::TEXT_SECONDARY);
            }
            Part::Row(index) => {
                let line = rows.get(*index).cloned().unwrap_or_default();
                if text.0 != line {
                    text.0 = line;
                }
                *color = TextColor(match index {
                    0 => theme::MISS,
                    1 => theme::MATCH,
                    _ => theme::TEXT_DIM,
                });
            }
            Part::Note(index) => match notes.get(*index) {
                Some((line, tone)) => {
                    if text.0 != *line {
                        text.0 = line.clone();
                    }
                    *color = TextColor(*tone);
                }
                None => {
                    if !text.0.is_empty() {
                        text.0.clear();
                    }
                }
            },
            Part::QueryAxis | Part::TargetAxis => {
                let (at, anchor, phrase) = if matches!(part, Part::QueryAxis) {
                    (state.layout.query_name(), Anchor::Center, QUERY_AXIS)
                } else {
                    (state.layout.target_name(), Anchor::East, TARGET_AXIS)
                };
                if text.0 != phrase.get(loc.lang) {
                    text.0 = phrase.get(loc.lang).to_owned();
                }
                textgfx::place(&mut transform, &text.0, Face::Ui, at, anchor, AXIS_SIZE);
            }
        }
    }
}

/// Colour of one block at this tick.
fn bar_colour(
    state: &State,
    index: usize,
    tick: usize,
    greedy: &Chain,
    best: &Chain,
    stage: Stage,
) -> Color {
    if state
        .trace
        .join_at(tick)
        .is_some_and(|join| join.block == index)
    {
        return theme::WARM;
    }
    if state
        .trace
        .step_at(tick)
        .is_some_and(|step| step.block == index)
    {
        return theme::WARM;
    }
    if best.blocks.contains(&index) {
        return theme::MATCH;
    }
    if greedy.blocks.contains(&index) {
        return theme::MISS;
    }
    if matches!(stage, Stage::Verdict)
        && state.trace.second_chain().blocks.contains(&index)
    {
        return theme::TEXT_SECONDARY;
    }
    theme::mix(theme::BG, theme::ACCENT, 0.35)
}

/// The three lines of working under the priced rows.
fn working(state: &State, tick: usize, lang: Lang) -> Vec<(String, Color)> {
    let trace = &state.trace;
    let mut lines = Vec::new();
    match trace.stage_at(tick) {
        Stage::Ask => {
            lines.push((
                format!(
                    "{} {} · {} {GRID}",
                    trace.blocks().len(),
                    BLOCKS.get(lang),
                    GRID_LABEL.get(lang)
                ),
                theme::TEXT_SECONDARY,
            ));
            lines.push((WATCH.get(lang).to_owned(), theme::TEXT_SECONDARY));
        }
        Stage::Greedy(_) => {
            if let Some(join) = trace.join_at(tick) {
                let block = trace.block(join.block);
                lines.push((
                    format!("{} · {}", letter(join.block), span(block)),
                    theme::TEXT_SECONDARY,
                ));
                if join.taken && join.cost > 0 {
                    lines.push((
                        format!("{} {} {}", JUMP.get(lang), join.cost, CELLS.get(lang)),
                        theme::WARM,
                    ));
                    lines.push((
                        format!(
                            "{} {}",
                            NET.get(lang),
                            state.row(Which::Greedy, tick).net
                        ),
                        theme::MISS,
                    ));
                } else if join.taken {
                    lines.push((FIRST.get(lang).to_owned(), theme::WARM));
                } else {
                    lines.push((REFUSED.get(lang).to_owned(), theme::TEXT_DIM));
                }
            }
        }
        Stage::Choose(_) => {
            if let Some(step) = trace.step_at(tick) {
                lines.push((
                    format!(
                        "{} {} {}",
                        letter(step.block),
                        step.candidates.len(),
                        CANDIDATES.get(lang)
                    ),
                    theme::TEXT_SECONDARY,
                ));
                for candidate in step.candidates.iter().take(2) {
                    lines.push((
                        format!(
                            "{} {} {}",
                            letter(candidate.pred),
                            ARROW.get(lang),
                            signed(candidate.total, lang)
                        ),
                        if step.pred == Some(candidate.pred) {
                            theme::MATCH
                        } else {
                            theme::MISS
                        },
                    ));
                }
            }
        }
        Stage::Verdict => {
            let greedy = trace.greedy_chain();
            let best = trace.best_chain();
            lines.push((
                format!(
                    "{} {} {}",
                    BEST.get(lang),
                    best.blocks.len(),
                    COUNT.get(lang)
                ),
                theme::MATCH,
            ));
            lines.push((
                format!(
                    "{} {} {}",
                    GREEDY.get(lang),
                    greedy.blocks.len(),
                    COUNT.get(lang)
                ),
                theme::MISS,
            ));
            lines.push((
                format!(
                    "{} {}",
                    APART.get(lang),
                    signed(best.net - greedy.net, lang)
                ),
                theme::TEXT_SECONDARY,
            ));
        }
    }
    lines
}

/// `q 8-26 · t 10-28` for a block.
fn span(block: &Block) -> String {
    format!("q {}-{} · t {}-{}", block.q0, block.q1, block.t0, block.t1)
}

/// Letter of the block the greedy tail sits on when the tick asks: the last
/// block it took, ignoring the ones it refused.
fn previous(trace: &Trace, tick: usize) -> String {
    let shown = trace.greedy_shown(tick).saturating_sub(1);
    trace
        .joins()
        .iter()
        .take(shown)
        .rev()
        .find(|join| join.taken)
        .map_or_else(String::new, |join| letter(join.block))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> State {
        State::new(&Options::default())
    }

    #[test]
    fn the_plot_stays_inside_the_canvas() {
        for window in [
            Vec2::new(1600.0, 900.0),
            Vec2::new(1280.0, 720.0),
            Vec2::new(1920.0, 1080.0),
        ] {
            let frame = Frame::of(window, PAGE);
            let layout = Layout::compute(&frame);
            let corner = layout.at(GRID, GRID);
            // The plot is square, so the top-right corner is what would leave.
            assert!(corner.x < frame.main.max.x, "{window:?}");
            assert!(corner.y < frame.main.max.y, "{window:?}");
            assert!(layout.origin.x > frame.main.min.x, "{window:?}");
            assert!(layout.origin.y > frame.main.min.y, "{window:?}");
            // The target axis is named above the top-left corner, and that name
            // is the highest ink on the screen.
            assert!(
                layout.target_name().y < frame.main.max.y,
                "the axis name reaches the title block: {window:?}"
            );
            // The column ends to the right of the plot and inside the canvas.
            assert!(layout.column > corner.x, "{window:?}");
            assert!(
                layout.column + COLUMN_WIDTH <= frame.main.max.x,
                "{window:?}"
            );
        }
    }

    #[test]
    fn the_axes_grow_up_and_right() {
        let layout = Layout::default();
        assert!(layout.at(10, 0).x > layout.at(0, 0).x);
        assert!(layout.at(0, 10).y > layout.at(0, 0).y);
        assert_eq!(layout.at(0, 0), layout.origin);
    }

    #[test]
    fn a_block_bar_is_as_long_as_its_bases() {
        let layout = Layout::default();
        let trace = EXAMPLES[0].trace();
        for block in trace.blocks() {
            let along = block.len() as f32 * layout.scale * std::f32::consts::SQRT_2;
            assert!((layout.bar_length(block) - along).abs() < 0.001);
        }
    }

    #[test]
    fn every_block_has_a_letter() {
        let trace = EXAMPLES[0].trace();
        let letters: Vec<String> = (0..trace.blocks().len()).map(letter).collect();
        assert_eq!(letters[0], "A");
        assert_eq!(letters[6], "G");
    }

    #[test]
    fn the_opening_asks_and_the_last_tick_answers() {
        let state = state();
        assert!(state.narration(0, Lang::Zh).contains('？'));
        assert!(state.narration(0, Lang::En).contains('?'));
        let last = state.timeline_len() - 1;
        assert!(state.trace.is_final(last));
        assert!(state.narration(last, Lang::Zh).contains("+46"));
    }

    #[test]
    fn the_stats_panel_prices_both_chains() {
        let state = state();
        let first = state.stats(0, Lang::Zh);
        assert_eq!(first.len(), 4);
        assert!(first[0].contains('7'), "{first:?}");
        let last = state.timeline_len() - 1;
        let rows = state.stats(last, Lang::Zh);
        assert!(rows[1].contains("-5"), "{rows:?}");
        assert!(rows[2].contains("46"), "{rows:?}");
        assert!(rows[3].contains("29"), "{rows:?}");
    }

    #[test]
    fn both_languages_say_something_on_every_tick() {
        let state = state();
        for tick in 0..state.timeline_len() {
            for lang in [Lang::Zh, Lang::En] {
                assert!(!state.narration(tick, lang).is_empty(), "{tick} {lang:?}");
                assert_eq!(state.stats(tick, lang).len(), 4, "{tick} {lang:?}");
            }
        }
    }

    #[test]
    fn the_rows_are_priced_as_far_as_they_have_grown() {
        let state = state();
        let first = state.row(Which::Greedy, 0);
        assert!(first.blocks.is_empty());
        let one = state.row(Which::Greedy, 1);
        assert_eq!(one.blocks.len(), 1);
        assert_eq!(one.net, 21);
        let done = state.row(Which::Greedy, 7);
        assert_eq!((done.gross, done.cost, done.net), (39, 44, -5));
        let best = state.row(Which::Best, state.timeline_len() - 1);
        assert_eq!(best.net, 46);
        assert!(state.row(Which::Second, 7).blocks.is_empty());
    }

    #[test]
    fn the_greedy_step_names_the_jump_it_pays() {
        let state = state();
        // Block D is the one greedy appends after the repeat band's block.
        let line = state.narration(4, Lang::Zh);
        assert!(line.contains('D'), "{line}");
        assert!(line.contains("44"), "{line}");
        // The tail it appends to sits on the repeat band's block, E.
        assert!(line.contains("E"), "{line}");
        assert!(state.narration(4, Lang::En).contains("D"), "english");
    }

    #[test]
    fn a_connector_needs_both_of_its_blocks() {
        let state = state();
        let greedy = state.row(Which::Greedy, 1);
        assert_eq!(greedy.blocks, vec![4]);
        let grown = state.row(Which::Greedy, 4);
        assert_eq!(grown.blocks, vec![4, 3]);
        assert!(grown.blocks.windows(2).any(|pair| pair == [4, 3]));
    }
}
