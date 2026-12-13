//! Walking back: a sample's genealogy, merged one pair at a time.
//!
//! Everything else on the shelf treats a tree as the answer. This screen puts
//! the tree at the bottom of the page and asks where it came from: eight
//! sequences out of one population, followed backwards, two lineages merging at
//! a time until one is left. The vertical axis is time walked back, not time
//! passed, so the picture is read bottom-up and the narration says so.
//!
//! The ledger on the right records each merge as it happens: how long the wait
//! was, and how many pairs could have merged instead. The two numbers at the
//! bottom put the realisation next to the expectation, because the point is that
//! a single tree is one draw among 1,587,600.

use std::any::Any;

use bevy::prelude::*;
use helixlang::Anchor;
use helixplay_core::coalescent::{self, Example, Stage, Trace};

use crate::cli::Options;
use crate::layout::{Frame, Slot, Template};
use crate::loc::{Lang, Loc, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Category, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// The tree on the left, what every merge cost on the right: a picture and the
/// record it wrote, so a board.
const PAGE: Template = Template::TableSidebar;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Coalescent,
    name: Phrase::new("溯祖过程", "Coalescent"),
    subtitle: Phrase::new("溯祖过程 · 八条序列回追", "eight sequences, walking back"),
    tagline: Phrase::new(
        "一个群内部的祖先，不是物种起源",
        "a genealogy is not a species tree",
    ),
    template: PAGE,
    category: Category::Population,
    aliases: &["coalescent", "kingman", "genealogy", "mrca"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// Heading over the tree.
const TREE_HEAD: Phrase = Phrase::new("谱系树", "the genealogy");
/// Heading over the ledger.
const LEDGER_HEAD: Phrase = Phrase::new("每一次合并", "every merge");
/// The two ends of the time axis.
const NOW: Phrase = Phrase::new("现在", "now");
const PAST: Phrase = Phrase::new("往回", "back");

const HANDOUT_1: Phrase = Phrase::new(
    "前面各节都在给定数据下建树；本节讨论树的来源：在同一个群体中取若干条序列，沿时间回溯，两两合并，直到只剩一条。N 按基因拷贝数计，时间轴与通常方向相反。",
    "Earlier sections build a tree from given data; this one asks where the tree comes from. Take several sequences from one population, trace them back in time, and merge pairs until one remains. N counts gene copies, and the time axis runs the other way.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "合并速率与谱系数的平方成正比：8 条有 28 对可选，2 条只有 1 对。首次合并平均等 2N/56 ≈ 0.04N 代，末次为 N 代，相差 28 倍；深度因此不与样本数成正比。",
    "The merger rate goes as the square of the lineage count: 28 pairs at eight lineages, 1 at two. The first merger averages 2N/56, about 0.04N generations, the last N: a factor of 28, so depth is not proportional to sample size.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "这一份回溯 1.19N 代，期望 1.75N；两条序列为 1N：样本增至四倍，期望深度只增至 1.75 倍。增加样本主要增加分离位点。把基因谱系的分叉时间当物种分化时间，是常见误读。",
    "This run reaches its ancestor at 1.19N, expected 1.75N; two sequences at 1N: four times the sample buys 1.75 times the expected depth. More sequences buy segregating sites, not depth. Reading a gene genealogy's split as a species divergence is the usual mistake.",
);

/// Geometry of the tree, the ledger and the bills.
#[derive(Clone, Copy)]
pub struct Board {
    /// Horizontal centre of the tree.
    pub center_x: f32,
    /// Width the samples spread over.
    pub span: f32,
    /// Height of "now".
    pub bottom_y: f32,
    /// How far back the deepest tree is drawn.
    pub height: f32,
    /// Left edge of the ledger.
    pub panel_x: f32,
    /// Height of the ledger heading.
    pub panel_top: f32,
    /// Distance between ledger rows.
    pub panel_gap: f32,
    /// Left end of the time axis.
    pub axis_x: f32,
    /// Height of the two bills.
    pub bill_y: f32,
    /// Height of the line under them.
    pub note_y: f32,
    /// Height of the closing line.
    pub closing_y: f32,
    /// Left edge of every full-width line.
    pub label_x: f32,
    /// Font size for sample names.
    pub number: f32,
    /// Font size for labels.
    pub text: f32,
}

impl Board {
    /// Places the tree, the ledger and the bills on the frame.
    ///
    /// The tree is the picture a fixed pitch of samples needs, so it is centred
    /// in the stage rather than stretched to its width; the ledger of merges
    /// goes in the rail, where its rows line up as a column of their own; the
    /// two bills and the sentence under them take the frame's footer, which
    /// leaves the tree the stage's whole height.
    pub fn compute(frame: &Frame) -> Self {
        let stage = frame.main;
        let rail = frame.rail.unwrap_or(stage);
        // The two ends of the time axis stand at the page's left edge, so the
        // tree is centred in what is left of the stage after them.
        let area_left = stage.min.x + 96.0;
        let span = (stage.width() - 136.0).clamp(160.0, 520.0);
        let bottom_y = frame.foot.strip + 60.0;
        let panel_top = frame.head - 32.0;
        Self {
            center_x: (area_left + stage.max.x) * 0.5,
            span,
            bottom_y,
            // The deepest node stands on the line the axis ends at, which is
            // the first ledger row's own line: the tree then starts under the
            // two headings instead of running into them.
            height: (panel_top - bottom_y).max(80.0),
            panel_x: rail.min.x,
            panel_top,
            panel_gap: 42.0,
            axis_x: frame.left(),
            bill_y: frame.foot.strip,
            note_y: frame.foot.note,
            closing_y: frame.foot.closing,
            label_x: frame.left(),
            number: 17.0,
            text: 15.0,
        }
    }

    /// Centre of sample `slot` of `slots`.
    pub fn sample_x(&self, slot: usize, slots: usize) -> f32 {
        if slots <= 1 {
            return self.center_x;
        }
        let step = self.span / (slots - 1) as f32;
        self.center_x - self.span / 2.0 + slot as f32 * step
    }

    /// Height of a node that lived `when` thousandths of N back, given the
    /// deepest point of this tree.
    pub fn y_for(&self, when: i32, deepest: i32) -> f32 {
        if deepest <= 0 {
            return self.bottom_y;
        }
        self.bottom_y + self.height * when as f32 / deepest as f32
    }
}

/// Which example is on screen and where its tree sits.
pub struct State {
    index: usize,
    trace: Trace,
    board: Board,
    window: Vec2,
    revision: u64,
    spots: Vec<Vec2>,
    deepest: i32,
}

impl State {
    /// Opens on the sample with nothing merged.
    pub fn new(_options: &Options) -> Self {
        let index = 0;
        let trace = coalescent::trace(&coalescent::EXAMPLES[index]);
        let window = Vec2::new(1600.0, 900.0);
        let board = Board::compute(&Frame::of(window, PAGE));
        let deepest = trace.step(trace.timeline_len() - 1).depth;
        let spots = layout(&trace, board, deepest);
        Self {
            index,
            trace,
            board,
            window,
            revision: 0,
            spots,
            deepest,
        }
    }

    /// Current example.
    fn example(&self) -> &'static Example {
        &coalescent::EXAMPLES[self.index]
    }

    /// Rebuilds the run after the example changed.
    fn rebuild(&mut self) {
        self.trace = coalescent::trace(self.example());
        self.board = Board::compute(&Frame::of(self.window, PAGE));
        self.deepest = self.trace.step(self.trace.timeline_len() - 1).depth;
        self.spots = layout(&self.trace, self.board, self.deepest);
        self.revision += 1;
    }
}

/// Where every node sits: samples at the bottom, merges at the height of their
/// own `when`, a parent over the middle of its two children.
fn layout(trace: &Trace, board: Board, deepest: i32) -> Vec<Vec2> {
    let sample = trace.example.sample;
    let mut spots = vec![Vec2::ZERO; trace.example.nodes()];
    for (index, spot) in spots.iter_mut().enumerate().take(sample) {
        *spot = Vec2::new(board.sample_x(index, sample), board.bottom_y);
    }
    for merge in trace.example.merges {
        let y = board.y_for(trace.when(merge.node), deepest);
        let x = (spots[merge.left].x + spots[merge.right].x) / 2.0;
        spots[merge.node] = Vec2::new(x, y);
    }
    spots
}

/// Name of a node as the ledger prints it: samples are `S1..`, merges `M1..`.
fn name(example: &Example, node: usize) -> String {
    if node < example.sample {
        format!("S{}", node + 1)
    } else {
        format!("M{}", node - example.sample + 1)
    }
}

/// Backgrounds the sync system recolours or resizes.
#[derive(Component, Clone, Copy)]
pub enum Shape {
    /// The vertical stretch of one lineage, from its own time to its parent's.
    Trunk { node: usize },
    /// The horizontal join at a merge.
    Bar { node: usize },
    /// The square standing for one node.
    Dot { node: usize },
}

/// Texts the sync system rewrites.
#[derive(Component, Clone, Copy)]
pub enum Part {
    /// One sample name under the axis.
    Sample { node: usize },
    /// One row of the ledger.
    Record { merge: usize },
    /// The height of the axis in N.
    Depth,
    /// The two bills.
    Bill,
    /// The line under them.
    Note,
    /// The line that only appears at the end.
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
        (part, ViewMarker::Coalescent),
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
        ViewMarker::Coalescent,
    );
}

fn draw(ctx: &mut BuildCtx, state: &State) {
    let board = state.board;
    let trace = &state.trace;
    let example = trace.example;
    let lang = ctx.lang;
    let text = board.text;

    // Headings and the two ends of the time axis.
    spawn_label(
        ctx,
        TREE_HEAD.get(lang),
        false,
        text,
        theme::TEXT_DIM,
        Anchor::West,
        Vec2::new(board.label_x, board.panel_top + 34.0),
    );
    spawn_label(
        ctx,
        LEDGER_HEAD.get(lang),
        false,
        text,
        theme::TEXT_DIM,
        Anchor::West,
        Vec2::new(board.panel_x, board.panel_top + 34.0),
    );
    spawn_label(
        ctx,
        NOW.get(lang),
        false,
        text * 0.9,
        theme::TEXT_DIM,
        Anchor::West,
        Vec2::new(board.axis_x, board.bottom_y - 4.0),
    );
    spawn_text(
        ctx,
        false,
        text * 0.9,
        theme::TEXT_DIM,
        Anchor::West,
        Vec2::new(board.axis_x, board.panel_top),
        Part::Depth,
    );

    // Trunks first, then the joins, then the dots.
    for (node, spot) in state.spots.iter().enumerate() {
        let Some(parent) = parent_of(example, node) else {
            continue;
        };
        let up = state.spots[parent];
        ctx.commands.spawn((
            Sprite {
                color: theme::NEUTRAL,
                custom_size: Some(Vec2::new(2.0, (up.y - spot.y).abs())),
                ..default()
            },
            Transform::from_xyz(spot.x, (spot.y + up.y) / 2.0, 0.5),
            Shape::Trunk { node },
            ViewMarker::Coalescent,
        ));
    }
    for merge in example.merges {
        let left = state.spots[merge.left];
        let right = state.spots[merge.right];
        ctx.commands.spawn((
            Sprite {
                color: theme::NEUTRAL,
                custom_size: Some(Vec2::new((right.x - left.x).abs().max(2.0), 2.0)),
                ..default()
            },
            Transform::from_xyz(
                (left.x + right.x) / 2.0,
                state.spots[merge.node].y,
                0.6,
            ),
            Shape::Bar { node: merge.node },
            ViewMarker::Coalescent,
        ));
    }
    for (node, spot) in state.spots.iter().enumerate() {
        ctx.commands.spawn((
            Sprite {
                color: theme::NEUTRAL,
                custom_size: Some(Vec2::splat(if node < example.sample {
                    10.0
                } else {
                    12.0
                })),
                ..default()
            },
            Transform::from_xyz(spot.x, spot.y, 1.0),
            Shape::Dot { node },
            ViewMarker::Coalescent,
        ));
    }

    // Sample names under the axis.
    for node in 0..example.sample {
        Run::new(
            &name(example, node),
            Face::Mono,
            board.number,
            theme::TEXT_SECONDARY,
        )
        .draw(
            ctx,
            line(
                Vec2::new(state.spots[node].x, board.bottom_y - 26.0),
                true,
                board.number,
            ),
            Anchor::Center,
            (Part::Sample { node }, ViewMarker::Coalescent),
        );
    }

    // The ledger: one row per merge, empty until it happens.
    for index in 0..example.merges.len() {
        spawn_text(
            ctx,
            true,
            text,
            theme::TEXT_DIM,
            Anchor::West,
            Vec2::new(
                board.panel_x,
                board.panel_top - index as f32 * board.panel_gap,
            ),
            Part::Record { merge: index },
        );
    }

    // The two bills, the line under them, and the closing line.
    for (y, part, size) in [
        (board.bill_y, Part::Bill, text),
        (board.note_y, Part::Note, text * 0.93),
        (board.closing_y, Part::Closing, text * 0.93),
    ] {
        let color = if matches!(part, Part::Bill) {
            theme::TEXT_SECONDARY
        } else {
            theme::TEXT_DIM
        };
        spawn_text(
            ctx,
            false,
            size,
            color,
            Anchor::West,
            Vec2::new(board.label_x, y),
            part,
        );
    }
}

/// The merge a node came out of, if any.
fn parent_of(example: &Example, node: usize) -> Option<usize> {
    example
        .merges
        .iter()
        .find(|merge| merge.left == node || merge.right == node)
        .map(|merge| merge.node)
}

/// Recolours the tree and rewrites the ledger as the replay walks back.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<Loc>,
    mut shapes: Query<(&Shape, &mut Sprite)>,
    mut parts: Query<(&Part, &mut Text2d, &mut TextColor), Without<Shape>>,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let tick = playback.tick();
    let trace = &state.trace;
    let step = trace.step(tick);
    let example = trace.example;
    let lang = loc.lang;

    for (shape, mut sprite) in &mut shapes {
        match *shape {
            Shape::Trunk { node } => {
                // The stretch belongs to the parent: it exists once that merge
                // has happened, not before.
                let Some(parent) = parent_of(example, node) else {
                    sprite.color = Color::NONE;
                    continue;
                };
                let just_merged = step.stage == Stage::Merge
                    && step.merged > 0
                    && example.merges[step.merged - 1].node == parent;
                sprite.color = if !trace.exists(tick, parent) {
                    Color::NONE
                } else if just_merged {
                    theme::WARM
                } else {
                    theme::NEUTRAL
                };
            }
            Shape::Bar { node } => {
                let index = node - example.sample;
                let alive = node < example.sample || index < step.merged;
                let just = step.stage == Stage::Merge
                    && step.merged > 0
                    && example.merges[step.merged - 1].node == node;
                sprite.color = if just {
                    theme::ACCENT
                } else if alive {
                    theme::NEUTRAL
                } else {
                    Color::NONE
                };
            }
            Shape::Dot { node } => {
                let exists = trace.exists(tick, node);
                let just = step.stage == Stage::Merge
                    && step.merged > 0
                    && example.merges[step.merged - 1].node == node;
                sprite.color = if !exists {
                    Color::NONE
                } else if just {
                    theme::ACCENT
                } else if node == example.root() {
                    theme::WARM
                } else {
                    theme::NEUTRAL
                };
            }
        }
    }

    for (part, mut text, mut color) in &mut parts {
        match *part {
            Part::Sample { node } => {
                let taken = step.stage != Stage::Ask
                    && example.merges[..step.merged.min(example.merges.len())]
                        .iter()
                        .any(|merge| merge.left == node || merge.right == node);
                color.0 = if taken {
                    theme::TEXT
                } else {
                    theme::TEXT_SECONDARY
                };
            }
            Part::Record { merge } => {
                let entry = example.merges[merge];
                let wanted = if merge < step.merged {
                    format!(
                        "{} {:>5}  {} + {}",
                        name(example, entry.node),
                        coalescent::turns(entry.wait),
                        name(example, entry.left),
                        name(example, entry.right)
                    )
                } else {
                    String::new()
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = if merge + 1 == step.merged {
                    theme::ACCENT
                } else {
                    theme::TEXT_SECONDARY
                };
            }
            Part::Depth => {
                let wanted = format!(
                    "{} {}",
                    PAST.get(lang),
                    coalescent::turns(trace.step(trace.timeline_len() - 1).depth)
                );
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Bill => {
                let wanted = bill_text(trace, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Note => {
                let wanted = note_text(example, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Closing => {
                let wanted = if step.stage == Stage::Report {
                    closing_text(trace, lang)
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

/// The realisation next to the expectation.
fn bill_text(trace: &Trace, lang: Lang) -> String {
    let n = trace.example.sample;
    match lang {
        Lang::Zh => format!(
            "{n} 条谱系 {} 次合并：深度 {}，总枝长 {}；期望 {} 与 {}",
            trace.example.merges.len(),
            coalescent::turns(trace.step(trace.timeline_len() - 1).depth),
            coalescent::turns(trace.total()),
            coalescent::turns(trace.expected_depth()),
            coalescent::turns(trace.expected_total())
        ),
        Lang::En => format!(
            "{n} lineages, {} merges: depth {}, total branch {}; expected {} and {}",
            trace.example.merges.len(),
            coalescent::turns(trace.step(trace.timeline_len() - 1).depth),
            coalescent::turns(trace.total()),
            coalescent::turns(trace.expected_depth()),
            coalescent::turns(trace.expected_total())
        ),
    }
}

/// The sentence under the bill: why early merges come fast.
fn note_text(example: &Example, lang: Lang) -> String {
    let pairs = Example::pairs(example.sample);
    match lang {
        Lang::Zh => format!(
            "越早合并越快：{} 条谱系有 {pairs} 对可选，最后只剩 1 对，所以那一步等得最久",
            example.sample
        ),
        Lang::En => format!(
            "early merges come fast: {pairs} pairs to choose from at the start, one at the end"
        ),
    }
}

/// The line that only appears once the tree reaches its root.
fn closing_text(trace: &Trace, lang: Lang) -> String {
    let histories = trace.histories();
    let depth = coalescent::turns(trace.step(trace.timeline_len() - 1).depth);
    // A small sample has a handful of histories; the eight-lineage one has over
    // a million, which is the number worth saying out loud.
    let count = |unit: &str| {
        if histories >= 10_000 {
            format!("近 {:.0} 万{unit}", histories as f64 / 10_000.0)
        } else {
            format!("{histories} {unit}")
        }
    };
    match lang {
        Lang::Zh => format!(
            "这一棵只是{}同样可能的来历之一；{depth} 是同一群内部的祖先，不是物种起源",
            count("种")
        ),
        Lang::En => format!(
            "one of {} equally likely histories; a depth of {depth} is one population's ancestor",
            grouped(histories)
        ),
    }
}

/// Digits grouped in threes, for the English sentence only: the Chinese one
/// says "万".
fn grouped(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::new();
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// One line of commentary for the tick being shown.
fn narrate(trace: &Trace, tick: usize, lang: Lang) -> String {
    let step = trace.step(tick);
    let example = trace.example;
    match step.stage {
        Stage::Ask => match lang {
            Lang::Zh => example.question.to_owned(),
            Lang::En => example.question_en.to_owned(),
        },
        Stage::Merge => {
            let entry = example.merges[step.merged - 1];
            let pairs = Example::pairs(step.lineages + 1);
            match lang {
                Lang::Zh => format!(
                    "第 {} 次合并：{} 与 {} 等 {} 后合流；这一刻有 {pairs} 对可选，还剩 {} 条",
                    step.merged,
                    name(example, entry.left),
                    name(example, entry.right),
                    coalescent::turns(entry.wait),
                    step.lineages
                ),
                Lang::En => format!(
                    "merge {}: {} and {} after {}; {pairs} pairs could have merged, {} left",
                    step.merged,
                    name(example, entry.left),
                    name(example, entry.right),
                    coalescent::turns(entry.wait),
                    step.lineages
                ),
            }
        }
        Stage::Report => match lang {
            Lang::Zh => format!(
                "{} 条序列回到共同祖先 {}，期望 {}；两条只要 1.00N——样本加几倍，深度涨不到一倍",
                example.sample,
                coalescent::turns(step.depth),
                coalescent::turns(trace.expected_depth())
            ),
            Lang::En => format!(
                "{} sequences reach their ancestor {} back, expectation {}; two would take 1.00N",
                example.sample,
                coalescent::turns(step.depth),
                coalescent::turns(trace.expected_depth())
            ),
        },
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Coalescent
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn speed(&self) -> f32 {
        2.0
    }

    fn phase(&self, _tick: usize) -> Phase {
        Phase::Trace
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let step = self.trace.step(tick);
        let example = self.example();
        let total = example.merges.len();
        let label = |zh: &'static str, en: &'static str| match lang {
            Lang::Zh => zh,
            Lang::En => en,
        };
        vec![
            format!("{} {}/{}", label("合并", "merged"), step.merged, total),
            format!("{} {}", label("还剩", "left"), step.lineages),
            format!(
                "{} {}",
                label("深度", "depth"),
                coalescent::turns(step.depth)
            ),
            format!(
                "{} {}",
                label("期望", "expected"),
                coalescent::turns(self.trace.expected_depth())
            ),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        narrate(&self.trace, tick, lang)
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
        coalescent::EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % coalescent::EXAMPLES.len();
        self.rebuild();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = coalescent::EXAMPLES.iter().position(|entry| entry.id == id)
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
        self.deepest = self.trace.step(self.trace.timeline_len() - 1).depth;
        self.spots = layout(&self.trace, self.board, self.deepest);
        draw(ctx, self);
    }

    fn as_any(&self) -> &dyn Any {
        self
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
    fn the_tree_grows_upwards_and_the_samples_sit_at_the_bottom() {
        let state = state(0);
        for node in 0..state.example().sample {
            assert!((state.spots[node].y - state.board.bottom_y).abs() < 0.01);
        }
        for merge in state.example().merges {
            let spot = state.spots[merge.node];
            assert!(spot.y > state.board.bottom_y);
            // A parent sits over the middle of its children.
            let left = state.spots[merge.left].x;
            let right = state.spots[merge.right].x;
            assert!((spot.x - (left + right) / 2.0).abs() < 0.01);
        }
        // The root is the highest node.
        let top = state
            .spots
            .iter()
            .map(|spot| spot.y)
            .fold(f32::MIN, f32::max);
        assert!((state.spots[state.example().root()].y - top).abs() < 0.01);
    }

    #[test]
    fn every_tick_has_a_line_in_both_languages() {
        for index in 0..coalescent::EXAMPLES.len() {
            let state = state(index);
            for tick in 0..state.trace.timeline_len() {
                for lang in [Lang::Zh, Lang::En] {
                    let line = narrate(&state.trace, tick, lang);
                    assert!(!line.trim().is_empty(), "{index} tick {tick} in {lang:?}");
                }
            }
        }
    }

    #[test]
    fn the_bill_puts_the_realisation_beside_the_expectation() {
        let state = state(0);
        let bill = bill_text(&state.trace, Lang::Zh);
        assert!(bill.contains("1.19N"), "{bill}");
        assert!(bill.contains("1.75N"), "{bill}");
        assert!(bill.contains("4.47N"), "{bill}");
        let closing = closing_text(&state.trace, Lang::Zh);
        assert!(closing.contains("159 万"), "{closing}");
        let four = self::state(1);
        let small = closing_text(&four.trace, Lang::Zh);
        assert!(small.contains("18 种"), "{small}");
    }

    #[test]
    fn the_statistics_count_the_merges_and_the_depth() {
        let state = state(0);
        let rows = state.stats(state.trace.timeline_len() - 1, Lang::Zh);
        assert_eq!(rows.len(), 4);
        assert!(rows[0].contains("7/7"), "{}", rows[0]);
        assert!(rows[1].contains("1"), "{}", rows[1]);
        assert!(rows[2].contains("1.19N"), "{}", rows[2]);
        assert!(rows[3].contains("1.75N"), "{}", rows[3]);
    }

    #[test]
    fn the_tree_and_the_ledger_keep_to_their_columns() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let board = Board::compute(&frame);
        let rail = frame.rail.expect("a board has a rail");
        // Eight samples spread over the stage, clear of the axis labels at its
        // left edge.
        assert!(board.sample_x(0, 8) > frame.left() + 60.0);
        assert!(board.sample_x(7, 8) < frame.main.max.x);
        // The deepest node stands on the first ledger row's line, and the
        // sample names stand above the arithmetic.
        assert!((board.bottom_y + board.height - board.panel_top).abs() < 1e-3);
        assert!(board.bottom_y - 26.0 > board.bill_y + 10.0);
        // The ledger starts in the rail and its last row clears the footer.
        assert!(board.panel_x >= rail.min.x);
        let last = board.panel_top - 6.0 * board.panel_gap;
        assert!(last > frame.foot.strip, "{last}");
        // The three lines are the frame's.
        assert!((board.bill_y - frame.foot.strip).abs() < 1e-4);
        assert!((board.note_y - frame.foot.note).abs() < 1e-4);
        assert!((board.closing_y - frame.foot.closing).abs() < 1e-4);
    }

    #[test]
    fn the_ledger_names_the_pair_that_merges() {
        let state = state(0);
        // The first merge joins samples 3 and 7 (indices 2 and 6).
        assert_eq!(name(state.example(), 2), "S3");
        assert_eq!(name(state.example(), 6), "S7");
        assert_eq!(name(state.example(), 8), "M1");
        // The first merge creates node 8 from S3 and S7.
        let first = state.example().merges[0];
        assert_eq!((first.left, first.right, first.node), (2, 6, 8));
    }
}
