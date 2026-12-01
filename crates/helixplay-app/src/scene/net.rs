//! Netting: a comparison is a tree, not an answer.
//!
//! `chain` ends with one chain - an ordered set of blocks. A genome comparison
//! ends with thousands of them, all partly disagreeing about the same stretch,
//! and the question changes from "can these blocks be chained" to "who explains
//! this part of the reference". The answer is a tree: sort by score, let the
//! best chain take its span, and whatever it leaves free - either side of it,
//! or between its own blocks - becomes the space the next chain may land in.
//! Every landing is one level deeper than the space it used.
//!
//! So coverage is not a switch between aligned and unaligned; it is a depth.
//! The same stretch of reference can be explained by three different sources,
//! one nested in the next. And a chain that finds no space is turned away, which
//! is a normal outcome: a net records what could be placed, not what was offered.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use helixplay_core::net::{self, Block, Fill, NetTrace, Space};

use crate::cli::Options;
use crate::loc::{Lang, Loc, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::theme;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Net,
    name: Phrase::new("net 层级", "Net levels"),
    subtitle: Phrase::new("空位里再放空位 · 比对成一棵树", "Gaps inside gaps"),
    tagline: Phrase::new(
        "先铺最好的，剩下的空位分给下一个",
        "Best chain first; the leftovers go to the next",
    ),
    sheet: crate::layout::Sheet::Stage,
    category: crate::scene::Category::Pairwise,
    aliases: &["net", "chainnet", "ucsc", "hierarchy", "intron"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// Label over the reference axis.
const REFERENCE: Phrase = Phrase::new("参考序列", "reference");
/// Label of the row holding the chains that found no space.
const NOT_IN_NET: Phrase = Phrase::new("没进 net", "turned away");
/// Caption under the rows.
const CAPTION: Phrase = Phrase::new(
    "每一层只铺进上一层的空位里 · 落不进去的链不进 net",
    "each level only lands in a space the level above left free",
);
/// Said when no space is left at all.
const NONE_LEFT: Phrase = Phrase::new("一段都没有了", "none left");
/// Label of the queue of chains.
const QUEUE: Phrase = Phrase::new("按分数排队", "queue, best first");
/// Label of the list of free spaces.
const SPACES: Phrase = Phrase::new("空位", "free");
/// Word for a level, used as `第 2 层`.
const LEVEL: Phrase = Phrase::new("层", "levels");
/// Stats labels.
const COVERAGE: Phrase = Phrase::new("覆盖", "covered");
const DEPTH: Phrase = Phrase::new("最深", "deepest");
const PLACED: Phrase = Phrase::new("进了", "placed");
const TURNED: Phrase = Phrase::new("拒", "turned away");

/// The question the screen answers, said before any chain is tried.
const OPENING: Phrase = Phrase::new(
    "问：同一段参考上有六条互相重叠的链，谁解释哪一段？",
    "Q: six chains disagree about the same reference. Who explains which stretch?",
);
const HANDOUT_1: Phrase = Phrase::new(
    "链化给出一条链：一串有序的块。库里一对基因组有几千条，它们互相重叠、抢同一段参考，问题于是变成「这一段由谁解释」。",
    "Chaining gives one chain: blocks in order. A genome pair gives thousands, overlapping and competing for the same stretch - so the question becomes who explains which part.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "做法是按分数从高到低插。最好的那条占住它那一段，它两边剩下的、以及它自己两块之间的缝，都成为更小的空位；后面的链只能落进空位里，落一次深一层。",
    "Insert them best score first. The top chain takes its span; what is left on either side, and the gaps between its own blocks, become smaller spaces. A later chain may only land in one of those, one level deeper.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "所以覆盖不是「对齐/没对齐」的开关，而是层数：同一段参考可以由三层不同来源解释。装不下的链被丢掉——这是 net 的正常输出，不是算错了。",
    "Coverage is therefore a depth, not a switch: one stretch can be explained by three sources, one inside the next. A chain that fits nowhere is dropped - that is the net's normal output, not an error.",
);

/// Marks a bar on the canvas.
#[derive(Component)]
pub enum Shape {
    /// Background of a fill's whole span, gaps included.
    Span { chain: usize },
    /// One aligned block inside a fill.
    Block { chain: usize, index: usize },
    /// A chain that found no space.
    Rejected { chain: usize },
    /// One chip in the queue along the bottom.
    Chip { index: usize },
}

/// A text element the replay updates.
#[derive(Component)]
pub enum Part {
    /// Id and score inside a fill's span.
    FillLabel { chain: usize },
    /// Id inside the turned-away row.
    RejectLabel { chain: usize },
    /// Depth tag on the left of a row.
    LevelTag { level: usize },
    /// The spaces still free, which is where the next chain can land.
    Spaces,
    /// Id and score on one chip.
    ChipText { index: usize },
}

/// Widest a chain's span label may get before it is dropped.
const LABEL_MIN_WIDTH: f32 = 54.0;
/// Gap between the blocks of one fill, in pixels: the space inside it.
const INNER_GAP: f32 = 6.0;
/// Size of one chip in the queue, and the gap after it.
const CHIP_W: f32 = 78.0;
const CHIP_H: f32 = 30.0;
const CHIP_GAP: f32 = 10.0;
/// Fill of a chip nobody has tried yet.
const CHIP_IDLE: Color = Color::srgba(0.12, 0.15, 0.21, 1.0);

/// Geometry of the axis and the three rows under it.
#[derive(Clone, Copy)]
pub struct Board {
    /// Left edge of the span area.
    pub left: f32,
    /// Pixels per reference base.
    pub unit: f32,
    /// Centre of the axis.
    pub axis_y: f32,
    /// Centre of each level row, level 1 first.
    pub rows: [f32; 3],
    /// Centre of the row holding rejected chains.
    pub reject_y: f32,
    /// Centre of the queue of chips at the bottom.
    pub queue_y: f32,
    /// Height of a bar.
    pub bar: f32,
    /// Font size for labels.
    pub text: f32,
}

impl Board {
    /// Fits the axis and its rows into the window, clear of the stats panel.
    pub fn compute(window: Vec2) -> Self {
        let left = -window.x * 0.5 + 104.0;
        // The stats panel owns the top right corner, so the axis stops short of
        // it rather than running under twelve lines of numbers.
        let width = (window.x - 104.0 - 372.0).max(560.0);
        let unit = width / net::REF as f32;
        Self {
            left,
            unit,
            axis_y: 286.0,
            rows: [212.0, 116.0, 20.0],
            reject_y: -76.0,
            queue_y: -238.0,
            bar: 46.0,
            text: 15.0,
        }
    }

    /// World x of reference base `base`.
    pub fn x_of(&self, base: u32) -> f32 {
        self.left + base as f32 * self.unit
    }

    /// Centre of the bar for level `level`, clamped to the three rows.
    pub fn row_y(&self, level: usize) -> f32 {
        self.rows[level.saturating_sub(1).min(self.rows.len() - 1)]
    }

    /// Width in pixels of `bases`.
    pub fn span(&self, bases: u32) -> f32 {
        (bases as f32 * self.unit).max(2.0)
    }
}

/// Which example is on screen and what the net says.
pub struct State {
    index: usize,
    trace: NetTrace,
    board: Board,
    window: Vec2,
    revision: u64,
}

impl State {
    /// Opens on the first example, nothing tried yet.
    pub fn new(_options: &Options) -> Self {
        let index = 0;
        let trace = net::trace(&net::EXAMPLES[index]);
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
    fn example(&self) -> &'static net::Example {
        &net::EXAMPLES[self.index]
    }

    /// Rebuilds the net after the example changed.
    fn rebuild(&mut self) {
        self.trace = net::trace(self.example());
        self.board = Board::compute(self.window);
        self.revision += 1;
    }

    /// The fill of chain `chain` on screen at `tick`, if it was placed.
    fn shown_fill(&self, tick: usize, chain: usize) -> Option<&Fill> {
        self.trace
            .fills_at(tick)
            .into_iter()
            .find(|fill| fill.chain == chain)
    }

    /// True while `index` is the chip the replay is working on; before the
    /// queue starts, that is the first one, so the opening frame says who goes
    /// first.
    fn chip_is_next(&self, tick: usize, index: usize) -> bool {
        match tick {
            0 => index == 0,
            _ => index + 1 == tick.min(self.trace.steps().len()),
        }
    }

    /// True once `chain` has been tried and turned away by `tick`.
    fn shown_reject(&self, tick: usize, chain: usize) -> bool {
        self.trace
            .steps()
            .iter()
            .take(tick.min(self.trace.steps().len()))
            .any(|step| step.chain == chain && !step.placed())
    }
}

/// Which earlier attempt opened `space`, counted from 1.
fn opener(trace: &NetTrace, tick: usize, space: Space) -> Option<usize> {
    trace
        .steps()
        .iter()
        .take(tick.saturating_sub(1))
        .position(|step| {
            step.inner.contains(&space)
                || step.left == Some(space)
                || step.right == Some(space)
        })
        .map(|at| at + 1)
}

/// `12..15`, the way the screen writes a stretch.
fn span_text(from: u32, to: u32) -> String {
    format!("{from}..{to}")
}

/// The colour a chain from `group` is drawn in.
fn group_color(group: char) -> Color {
    match group {
        'A' => theme::GROUP_NONPOLAR,
        'B' => theme::GROUP_POLAR,
        _ => theme::GROUP_BASIC,
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Net
    }

    fn speed(&self) -> f32 {
        // One chain per beat, and each beat is one sentence about where it
        // landed: the default.
        1.0
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn phase(&self, _tick: usize) -> Phase {
        Phase::Nest
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        vec![
            format!("{} {}", REFERENCE.get(lang), net::REF),
            format!(
                "{} {} / {}",
                COVERAGE.get(lang),
                self.trace.covered_at(tick),
                net::REF
            ),
            format!(
                "{} {} {}",
                DEPTH.get(lang),
                self.trace.levels_at(tick),
                LEVEL.get(lang)
            ),
            format!(
                "{} {} · {} {}",
                PLACED.get(lang),
                self.trace.placed_at(tick),
                TURNED.get(lang),
                self.trace.rejects_at(tick)
            ),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        if tick == 0 {
            return OPENING.get(lang).to_owned();
        }
        let trace = &self.trace;
        let last = trace.timeline_len() - 1;
        if tick >= last {
            return closing_line(trace, lang);
        }
        attempt_line(trace, tick, lang)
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
        self.index = (self.index + 1) % net::EXAMPLES.len();
        self.rebuild();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = net::EXAMPLES.iter().position(|entry| entry.id == id) else {
            return false;
        };
        self.index = index;
        self.rebuild();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.window = ctx.window;
        self.board = Board::compute(self.window);
        draw(ctx, self);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// One attempt, as a sentence: where it landed, or why it did not.
fn attempt_line(trace: &NetTrace, tick: usize, lang: Lang) -> String {
    let step = &trace.steps()[tick - 1];
    let chain = trace.chain(step.chain);
    let Some(fill) = &step.fill else {
        return turned_away(trace, tick, lang);
    };
    let space = step.space.expect("a placed step keeps its space");
    let opened = opener(trace, tick, space);
    match lang {
        Lang::Zh => {
            let mut line = format!(
                "第 {} 条 {}（{} 组，{} 分）：落进第 {} 层 {}",
                tick,
                chain.id,
                chain.group,
                chain.score,
                fill.level,
                span_text(space.t0, space.t1)
            );
            if let Some(at) = opened {
                line.push_str(&format!("，那是第 {at} 条留下的空位"));
            }
            line.push('。');
            if !step.inner.is_empty() {
                let gaps = step
                    .inner
                    .iter()
                    .map(|gap| span_text(gap.t0, gap.t1))
                    .collect::<Vec<_>>()
                    .join("、");
                line.push_str(&format!(
                    "它自己中间还空出 {gaps}，第 {} 层。",
                    fill.level + 1
                ));
            } else if step.left.is_some() || step.right.is_some() {
                line.push_str("它两边剩下的还是上一层，等同样落不进更高层的链来填。");
            } else {
                line.push_str("这一段到此再没有空位了。");
            }
            line
        }
        Lang::En => {
            let mut line = format!(
                "chain {} {} ({} group, {} points): lands on level {} at {}",
                tick,
                chain.id,
                chain.group,
                chain.score,
                fill.level,
                span_text(space.t0, space.t1)
            );
            if let Some(at) = opened {
                line.push_str(&format!(", the space chain {at} opened"));
            }
            line.push('.');
            if !step.inner.is_empty() {
                let gaps = step
                    .inner
                    .iter()
                    .map(|gap| span_text(gap.t0, gap.t1))
                    .collect::<Vec<_>>()
                    .join(", ");
                line.push_str(&format!(
                    " Between its own blocks it leaves {gaps}, level {}.",
                    fill.level + 1
                ));
            } else if step.left.is_some() || step.right.is_some() {
                line.push_str(" What is left on either side stays on the level above.");
            } else {
                line.push_str(" Nothing is left free here.");
            }
            line
        }
    }
}

/// The chain that found no space, and why.
fn turned_away(trace: &NetTrace, tick: usize, lang: Lang) -> String {
    let step = &trace.steps()[tick - 1];
    let chain = trace.chain(step.chain);
    // The widest free run that touches the span it wanted.
    let widest = trace
        .spaces_at(tick - 1)
        .iter()
        .filter(|space| space.t0 < chain.t1 && chain.t0 < space.t1)
        .map(|space| space.width())
        .max();
    let need = span_text(chain.t0, chain.t1);
    match lang {
        Lang::Zh => match widest {
            Some(width) => format!(
                "第 {tick} 条 {}（{} 组，{} 分）：它要 {need}，可最长的一段空位只剩 {width} 个位置，装不下——不进 net。",
                chain.id, chain.group, chain.score
            ),
            None => format!(
                "第 {tick} 条 {}（{} 组，{} 分）：它要 {need}，这一段已经全被别的链占住——不进 net。",
                chain.id, chain.group, chain.score
            ),
        },
        Lang::En => match widest {
            Some(width) => format!(
                "chain {tick} {} ({} group, {} points): it wants {need}, but the longest free run is only {width} bases - turned away.",
                chain.id, chain.group, chain.score
            ),
            None => format!(
                "chain {tick} {} ({} group, {} points): it wants {need}, and every base of that is already taken - turned away.",
                chain.id, chain.group, chain.score
            ),
        },
    }
}

/// The tally, once every chain has been tried.
fn closing_line(trace: &NetTrace, lang: Lang) -> String {
    let end = trace.steps().len();
    let placed = trace.placed_at(end);
    let turned = trace.rejects_at(end);
    let levels = trace.levels_at(end);
    let covered = trace.covered_at(end);
    match lang {
        Lang::Zh => format!(
            "{placed} 条进了 net，占 {levels} 层，覆盖 {covered} / {}；{turned} 条没位置。被拒不是出错，是 net 的正常输出。",
            net::REF
        ),
        Lang::En => format!(
            "{placed} chains are in the net, {levels} levels deep, covering {covered} of {}; {turned} found no space. Being turned away is the net's normal output, not an error.",
            net::REF
        ),
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Spawns the axis, the three rows and one bar per chain.
fn draw(ctx: &mut BuildCtx, state: &State) {
    let board = state.board;
    let mono = ctx.mono;
    let font = ctx.font;
    let commands = &mut *ctx.commands;
    let trace = &state.trace;
    let mid = board.x_of(net::REF / 2);

    // The axis, its ticks and the level baselines.
    commands.spawn((
        Sprite::from_color(theme::TEXT_DIM, Vec2::new(board.span(net::REF), 2.0)),
        Transform::from_xyz(mid, board.axis_y, 0.0),
        ViewMarker::Net,
    ));
    for index in 0..=net::REF / 10 {
        let base = index * 10;
        let x = board.x_of(base);
        commands.spawn((
            Sprite::from_color(theme::TEXT_DIM, Vec2::new(1.5, 8.0)),
            Transform::from_xyz(x, board.axis_y - 7.0, 0.0),
            ViewMarker::Net,
        ));
        commands.spawn((
            Text2d::new(base.to_string()),
            TextFont {
                font: mono.clone().into(),
                font_size: (board.text * 0.72).into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Anchor::TOP_CENTER,
            Transform::from_xyz(x, board.axis_y - 14.0, 1.0),
            ViewMarker::Net,
        ));
    }
    commands.spawn((
        Text2d::new(REFERENCE.get(ctx.lang)),
        TextFont {
            font: font.clone().into(),
            font_size: (board.text * 0.9).into(),
            ..default()
        },
        TextColor(theme::TEXT_SECONDARY),
        Anchor::BOTTOM_LEFT,
        Transform::from_xyz(board.left, board.axis_y + 12.0, 1.0),
        ViewMarker::Net,
    ));

    for level in 1..=3 {
        let y = board.row_y(level);
        commands.spawn((
            Sprite::from_color(
                Color::srgba(0.45, 0.55, 0.70, 0.10),
                Vec2::new(board.span(net::REF), 1.0),
            ),
            Transform::from_xyz(mid, y - board.bar * 0.5 - 6.0, 0.0),
            ViewMarker::Net,
        ));
        commands.spawn((
            Text2d::new(format!("L{level}")),
            TextFont {
                font: mono.clone().into(),
                font_size: (board.text * 0.85).into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Anchor::CENTER_RIGHT,
            Transform::from_xyz(board.left - 14.0, y, 1.0),
            Part::LevelTag { level },
            ViewMarker::Net,
        ));
    }

    // One set of bars per chain, hidden until the chain is tried.
    let inner_count = trace
        .chains()
        .iter()
        .map(|chain| chain.blocks.len())
        .max()
        .unwrap_or(1)
        .max(1);
    for (chain, spec) in trace.chains().iter().enumerate() {
        let color = group_color(spec.group);
        commands.spawn((
            Sprite::from_color(theme::mix(theme::BG, color, 0.30), Vec2::ZERO),
            Transform::from_xyz(0.0, 0.0, 0.1),
            Shape::Span { chain },
            Visibility::Hidden,
            ViewMarker::Net,
        ));
        for index in 0..inner_count {
            commands.spawn((
                Sprite::from_color(color, Vec2::ZERO),
                Transform::from_xyz(0.0, 0.0, 0.3),
                Shape::Block { chain, index },
                Visibility::Hidden,
                ViewMarker::Net,
            ));
        }
        commands.spawn((
            Text2d::new(""),
            TextFont {
                font: mono.clone().into(),
                font_size: (board.text * 1.05).into(),
                ..default()
            },
            TextColor(theme::TEXT_SECONDARY),
            Anchor::BOTTOM_CENTER,
            Transform::from_xyz(0.0, 0.0, 1.0),
            Part::FillLabel { chain },
            ViewMarker::Net,
        ));
        // The rows below hold the chains that never got a place.
        commands.spawn((
            Sprite::from_color(theme::mix(theme::BG, theme::MISS, 0.22), Vec2::ZERO),
            Transform::from_xyz(0.0, 0.0, 0.2),
            Shape::Rejected { chain },
            Visibility::Hidden,
            ViewMarker::Net,
        ));
        commands.spawn((
            Text2d::new(""),
            TextFont {
                font: mono.clone().into(),
                font_size: (board.text * 0.95).into(),
                ..default()
            },
            TextColor(theme::MISS),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(0.0, 0.0, 1.0),
            Part::RejectLabel { chain },
            ViewMarker::Net,
        ));
    }

    commands.spawn((
        Text2d::new(NOT_IN_NET.get(ctx.lang)),
        TextFont {
            font: font.clone().into(),
            font_size: (board.text * 0.9).into(),
            ..default()
        },
        TextColor(theme::MISS),
        Anchor::CENTER_RIGHT,
        Transform::from_xyz(board.left - 14.0, board.reject_y, 1.0),
        ViewMarker::Net,
    ));
    commands.spawn((
        Text2d::new(SPACES.get(ctx.lang)),
        TextFont {
            font: font.clone().into(),
            font_size: (board.text * 0.9).into(),
            ..default()
        },
        TextColor(theme::TEXT_DIM),
        Anchor::CENTER_LEFT,
        Transform::from_xyz(board.left, board.reject_y - 96.0, 1.0),
        ViewMarker::Net,
    ));
    commands.spawn((
        Text2d::new(""),
        TextFont {
            font: mono.clone().into(),
            font_size: (board.text * 0.95).into(),
            ..default()
        },
        TextColor(theme::TEXT_SECONDARY),
        Anchor::CENTER_LEFT,
        Transform::from_xyz(board.left + 84.0, board.reject_y - 96.0, 1.0),
        Part::Spaces,
        ViewMarker::Net,
    ));
    commands.spawn((
        Text2d::new(QUEUE.get(ctx.lang)),
        TextFont {
            font: font.clone().into(),
            font_size: (board.text * 0.85).into(),
            ..default()
        },
        TextColor(theme::TEXT_DIM),
        Anchor::BOTTOM_LEFT,
        Transform::from_xyz(board.left, board.queue_y + CHIP_H * 0.5 + 8.0, 1.0),
        ViewMarker::Net,
    ));
    for (index, spec) in trace.chains().iter().enumerate() {
        let x = board.left + index as f32 * (CHIP_W + CHIP_GAP);
        commands.spawn((
            Sprite::from_color(CHIP_IDLE, Vec2::new(CHIP_W, CHIP_H)),
            Transform::from_xyz(x + CHIP_W * 0.5, board.queue_y, 0.2),
            Shape::Chip { index },
            ViewMarker::Net,
        ));
        commands.spawn((
            Text2d::new(format!("{} {}", spec.id, spec.score)),
            TextFont {
                font: mono.clone().into(),
                font_size: (board.text * 0.78).into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Transform::from_xyz(x + CHIP_W * 0.5, board.queue_y, 1.0),
            Part::ChipText { index },
            ViewMarker::Net,
        ));
    }
    commands.spawn((
        Text2d::new(CAPTION.get(ctx.lang)),
        TextFont {
            font: font.clone().into(),
            font_size: (board.text * 0.9).into(),
            ..default()
        },
        TextColor(theme::TEXT_DIM),
        Anchor::CENTER_LEFT,
        Transform::from_xyz(board.left, board.reject_y - 56.0, 1.0),
        ViewMarker::Net,
    ));
}

/// Repaints the bars and the labels for the current tick.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<Loc>,
    mut shapes: Query<(&Shape, &mut Sprite, &mut Transform, &mut Visibility)>,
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
    let lang = loc.lang;

    for (shape, mut sprite, mut transform, mut visibility) in &mut shapes {
        match *shape {
            Shape::Span { chain } => {
                let Some(fill) = state.shown_fill(tick, chain) else {
                    *visibility = Visibility::Hidden;
                    continue;
                };
                let color = group_color(trace.chain(fill.chain).group);
                sprite.color = theme::mix(theme::BG, color, 0.30);
                sprite.custom_size =
                    Some(Vec2::new(board.span(fill.t1 - fill.t0), board.bar));
                transform.translation.x =
                    board.x_of(fill.t0) + board.span(fill.t1 - fill.t0) * 0.5;
                transform.translation.y = board.row_y(fill.level);
                *visibility = Visibility::Visible;
            }
            Shape::Block { chain, index } => {
                let Some(fill) = state.shown_fill(tick, chain) else {
                    *visibility = Visibility::Hidden;
                    continue;
                };
                let Some(block) = fill.blocks.get(index) else {
                    *visibility = Visibility::Hidden;
                    continue;
                };
                let color = group_color(trace.chain(fill.chain).group);
                sprite.color = theme::mix(theme::BG, color, 0.88);
                let width = (board.span(block.t1 - block.t0) - INNER_GAP).max(2.0);
                sprite.custom_size = Some(Vec2::new(width, board.bar));
                transform.translation.x = board.x_of(block.t0) + width * 0.5;
                transform.translation.y = board.row_y(fill.level);
                *visibility = Visibility::Visible;
            }
            Shape::Chip { index } => {
                let current = state.chip_is_next(tick, index);
                sprite.color = if current {
                    theme::mix(theme::BG, theme::ACCENT, 0.62)
                } else if state.shown_reject(tick, index) {
                    theme::mix(theme::BG, theme::MISS, 0.32)
                } else if state.shown_fill(tick, index).is_some() {
                    let group = trace.chain(index).group;
                    theme::mix(theme::BG, group_color(group), 0.34)
                } else {
                    CHIP_IDLE
                };
            }
            Shape::Rejected { chain } => {
                if !state.shown_reject(tick, chain) {
                    *visibility = Visibility::Hidden;
                    continue;
                }
                let spec = trace.chain(chain);
                let width = board.span(spec.t1 - spec.t0);
                sprite.color = theme::mix(theme::BG, theme::MISS, 0.55);
                sprite.custom_size = Some(Vec2::new(width, 12.0));
                transform.translation.x = board.x_of(spec.t0) + width * 0.5;
                transform.translation.y = board.reject_y;
                *visibility = Visibility::Visible;
            }
        }
    }

    for (part, mut text, mut color, mut transform) in &mut parts {
        match *part {
            Part::FillLabel { chain } => {
                let fill = state.shown_fill(tick, chain);
                let wanted = match fill {
                    Some(fill) => {
                        let spec = trace.chain(fill.chain);
                        if board.span(fill.t1 - fill.t0) < LABEL_MIN_WIDTH {
                            String::new()
                        } else {
                            format!("{} {}", spec.id, spec.score)
                        }
                    }
                    None => String::new(),
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                if let Some(fill) = fill {
                    // Above the widest block, not above the span: a label over
                    // the span would sit in the gap the fill leaves in itself
                    // and read as the gap's own name.
                    let widest = fill
                        .blocks
                        .iter()
                        .max_by_key(|block| block.t1 - block.t0)
                        .copied()
                        .unwrap_or(Block {
                            t0: fill.t0,
                            t1: fill.t1,
                        });
                    let width = board.span(widest.t1 - widest.t0);
                    transform.translation.x = board.x_of(widest.t0) + width * 0.5;
                    transform.translation.y =
                        board.row_y(fill.level) + board.bar * 0.5 + 2.0;
                }
            }
            Part::RejectLabel { chain } => {
                // The row is labelled on its own; the bar only carries the id,
                // which reads the same in both languages.
                let shown = state.shown_reject(tick, chain);
                let wanted = if shown {
                    trace.chain(chain).id.to_string()
                } else {
                    String::new()
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                if shown {
                    let spec = trace.chain(chain);
                    transform.translation.x = board.x_of(spec.t1) + 8.0;
                    transform.translation.y = board.reject_y;
                }
            }
            Part::ChipText { index } => {
                let current = state.chip_is_next(tick, index);
                let tone = if current {
                    theme::TEXT
                } else if state.shown_reject(tick, index) {
                    theme::MISS
                } else {
                    theme::TEXT_SECONDARY
                };
                if color.0 != tone {
                    color.0 = tone;
                }
            }
            Part::Spaces => {
                let wanted = trace
                    .spaces_at(tick)
                    .iter()
                    .map(|space| format!("{}..{}", space.t0, space.t1))
                    .collect::<Vec<_>>()
                    .join("  ");
                let wanted = if wanted.is_empty() {
                    NONE_LEFT.get(lang).to_owned()
                } else {
                    wanted
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::LevelTag { level } => {
                let tone = if trace.levels_at(tick) >= level {
                    theme::TEXT_SECONDARY
                } else {
                    theme::TEXT_DIM
                };
                if color.0 != tone {
                    color.0 = tone;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Demo;

    fn demo() -> Demo {
        Demo::new(&Options {
            scene: Some("net".to_owned()),
            ..Default::default()
        })
    }

    #[test]
    fn the_screen_opens_with_nothing_placed() {
        let demo = demo();
        let stats = demo.stats(0, Lang::Zh);
        assert_eq!(stats[1], "覆盖 0 / 60");
        assert_eq!(stats[2], "最深 0 层");
        assert!(demo.narration(0, Lang::Zh).contains('？'));
        assert_eq!(demo.knobs(Lang::Zh).len(), 0, "no knobs on this screen");
    }

    #[test]
    fn the_second_chain_lands_in_the_space_the_first_left() {
        let demo = demo();
        let line = demo.narration(2, Lang::Zh);
        assert!(line.contains("落进第 1 层 28..60"), "{line}");
        assert!(line.contains("第 1 条留下的空位"), "{line}");
    }

    #[test]
    fn the_screen_says_which_level_each_chain_landed_on() {
        let demo = demo();
        let third = demo.narration(3, Lang::Zh);
        assert!(third.contains("落进第 2 层 44..48"), "{third}");
        let fifth = demo.narration(5, Lang::Zh);
        assert!(fifth.contains("落进第 3 层 45..47"), "{fifth}");
    }

    #[test]
    fn the_turned_away_chain_says_how_much_room_was_left() {
        let demo = demo();
        let line = demo.narration(6, Lang::Zh);
        assert!(line.contains("它要 12..15"), "{line}");
        assert!(line.contains("不进 net"), "{line}");
    }

    #[test]
    fn the_closing_line_tallies_what_got_in() {
        let demo = demo();
        let end = demo.timeline_len() - 1;
        assert_eq!(demo.stats(end, Lang::Zh)[1], "覆盖 55 / 60");
        assert_eq!(demo.stats(end, Lang::Zh)[2], "最深 3 层");
        let line = demo.narration(end, Lang::Zh);
        assert!(line.contains("5 条进了 net"), "{line}");
        assert!(line.contains("1 条没位置"), "{line}");
    }

    #[test]
    fn the_flat_example_keeps_one_level() {
        let demo = Demo::new(&Options {
            scene: Some("net".to_owned()),
            example: Some("net-one-level".to_owned()),
            ..Default::default()
        });
        let end = demo.timeline_len() - 1;
        assert_eq!(demo.stats(end, Lang::Zh)[2], "最深 1 层");
        assert_eq!(demo.stats(end, Lang::Zh)[1], "覆盖 59 / 60");
    }
}
