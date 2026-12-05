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
use helixplay_core::net::{self, Block, Fill, NetTrace, Space};
use helixsvg::Anchor;

use crate::cli::Options;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Loc, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// One picture: the axis, its fills and the queue it came from. The closing
/// line is the narration, which the HUD draws outside the frame.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Net,
    name: Phrase::new("net 层级", "Net levels"),
    subtitle: Phrase::new("空位里再放空位 · 比对成一棵树", "Gaps inside gaps"),
    tagline: Phrase::new(
        "先铺最好的，剩下的空位分给下一个",
        "Best chain first; the leftovers go to the next",
    ),
    template: PAGE,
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
    "同一段参考上有六条互相重叠的链，哪条链解释哪一段？",
    "Six chains overlap on one stretch of reference: which chain explains which part?",
);
const HANDOUT_1: Phrase = Phrase::new(
    "共线性链只给一条答案：一组有序的命中块。但一对基因组有数千条链，互相重叠，重复序列、基因家族、假基因都在抢同一段参考。于是问题变了：这一段该由谁解释。",
    "One colinear chain answers once: an ordered set of blocks. But a genome pair holds thousands of chains that overlap, and repeats, gene families and pseudogenes all compete for the same stretch. The question becomes which chain explains this piece.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "做法是按分数从高到低逐条放置。最高分的链占住它覆盖的整段；它两侧、以及链内两块之间没盖住的地方，成了更小的空位。后来的链只能落进空位，层级因此比造出它的那条链深一层。",
    "Chains go in from the highest score down. The best takes the whole span it covers; its flanks, plus the stretches between its blocks that it leaves uncovered, become smaller holes. Later chains may only fall into holes, so each sits one level below the chain that made the hole.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "所以覆盖不是「对上／没对上」的开关，而是层数：同一段参考可由三层不同来源解释。只读第 1 层，剩下的就是最可信的一份；装不下的链被丢掉，这是 net 的正常输出，不是算错了。",
    "So coverage is a depth, not a yes-or-no: one stretch can be explained by three sources at once. Reading only level 1 leaves the most trusted piece; chains that do not fit are dropped, which is normal output, not a mistake.",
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
    /// Baseline of the line explaining the nesting.
    pub caption_y: f32,
    /// Baseline of the list of free spaces.
    pub spaces_y: f32,
    /// Centre of the queue of chips at the bottom.
    pub queue_y: f32,
    /// Height of a bar.
    pub bar: f32,
    /// Font size for labels.
    pub text: f32,
}

impl Board {
    /// Fits the axis, its rows and the queue into the canvas.
    ///
    /// Nothing is written in the footer on this screen — the closing line is the
    /// narration — so the picture takes the canvas and the level tags sit just
    /// inside the page's left edge, where the axis begins.
    pub fn compute(frame: &Frame) -> Self {
        let canvas = frame.main;
        let left = frame.left() + 76.0;
        // The stack is a fixed shape: the axis on top, three rows one bar apart,
        // then the turned-away row, the caption and the spaces. Anchoring it at
        // the canvas centre keeps both ends off the edges whichever window it
        // is drawn in; the queue is pinned to the bottom because it is the input
        // the whole picture is about.
        let axis_y = canvas.center().y + 246.0;
        let width = (frame.main.max.x - left).max(320.0);
        Self {
            left,
            unit: width / net::REF as f32,
            axis_y,
            rows: [axis_y - 72.0, axis_y - 158.0, axis_y - 244.0],
            reject_y: axis_y - 310.0,
            caption_y: axis_y - 356.0,
            spaces_y: axis_y - 396.0,
            queue_y: canvas.min.y + 80.0,
            bar: 40.0,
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
    fn example(&self) -> &'static net::Example {
        &net::EXAMPLES[self.index]
    }

    /// Rebuilds the net after the example changed.
    fn rebuild(&mut self) {
        self.trace = net::trace(self.example());
        self.board = Board::compute(&Frame::of(self.window, PAGE));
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

    fn example_count(&self) -> usize {
        net::EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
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
        self.board = Board::compute(&Frame::of(self.window, PAGE));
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
    let trace = &state.trace;
    let lang = ctx.lang;
    let mid = board.x_of(net::REF / 2);
    let small = board.text * 0.9;

    // The axis, its ticks and the level baselines.
    ctx.commands.spawn((
        Sprite::from_color(theme::TEXT_DIM, Vec2::new(board.span(net::REF), 2.0)),
        Transform::from_xyz(mid, board.axis_y, 0.0),
        ViewMarker::Net,
    ));
    for index in 0..=net::REF / 10 {
        let base = index * 10;
        let x = board.x_of(base);
        ctx.commands.spawn((
            Sprite::from_color(theme::TEXT_DIM, Vec2::new(1.5, 8.0)),
            Transform::from_xyz(x, board.axis_y - 7.0, 0.0),
            ViewMarker::Net,
        ));
        Run::new(
            &base.to_string(),
            Face::Mono,
            board.text * 0.72,
            theme::TEXT_DIM,
        )
        .draw(
            ctx,
            Vec2::new(x, board.axis_y - 20.0),
            Anchor::Center,
            ViewMarker::Net,
        );
    }
    Run::new(REFERENCE.get(lang), Face::Ui, small, theme::TEXT_SECONDARY).draw(
        ctx,
        Vec2::new(board.left, board.axis_y + 20.0),
        Anchor::West,
        ViewMarker::Net,
    );

    for level in 1..=3 {
        let y = board.row_y(level);
        ctx.commands.spawn((
            Sprite::from_color(
                Color::srgba(0.45, 0.55, 0.70, 0.10),
                Vec2::new(board.span(net::REF), 1.0),
            ),
            Transform::from_xyz(mid, y - board.bar * 0.5 - 6.0, 0.0),
            ViewMarker::Net,
        ));
        Run::new(
            &format!("L{level}"),
            Face::Mono,
            board.text * 0.85,
            theme::TEXT_DIM,
        )
        .draw(
            ctx,
            Vec2::new(
                board.left - 14.0,
                textgfx::baseline_of_middle(y, Face::Mono, board.text * 0.85),
            ),
            Anchor::East,
            (Part::LevelTag { level }, ViewMarker::Net),
        );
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
        ctx.commands.spawn((
            Sprite::from_color(theme::mix(theme::BG, color, 0.30), Vec2::ZERO),
            Transform::from_xyz(0.0, 0.0, 0.1),
            Shape::Span { chain },
            Visibility::Hidden,
            ViewMarker::Net,
        ));
        for index in 0..inner_count {
            ctx.commands.spawn((
                Sprite::from_color(color, Vec2::ZERO),
                Transform::from_xyz(0.0, 0.0, 0.3),
                Shape::Block { chain, index },
                Visibility::Hidden,
                ViewMarker::Net,
            ));
        }
        Run::new("", Face::Mono, board.text * 1.05, theme::TEXT_SECONDARY).draw(
            ctx,
            Vec2::ZERO,
            Anchor::Center,
            (Part::FillLabel { chain }, ViewMarker::Net),
        );
        // The rows below hold the chains that never got a place.
        ctx.commands.spawn((
            Sprite::from_color(theme::mix(theme::BG, theme::MISS, 0.22), Vec2::ZERO),
            Transform::from_xyz(0.0, 0.0, 0.2),
            Shape::Rejected { chain },
            Visibility::Hidden,
            ViewMarker::Net,
        ));
        Run::new("", Face::Mono, board.text * 0.95, theme::MISS).draw(
            ctx,
            Vec2::ZERO,
            Anchor::West,
            (Part::RejectLabel { chain }, ViewMarker::Net),
        );
    }

    Run::new(NOT_IN_NET.get(lang), Face::Ui, small, theme::MISS).draw(
        ctx,
        Vec2::new(
            board.left - 14.0,
            textgfx::baseline_of_middle(board.reject_y, Face::Ui, small),
        ),
        Anchor::East,
        ViewMarker::Net,
    );
    Run::new(SPACES.get(lang), Face::Ui, small, theme::TEXT_DIM).draw(
        ctx,
        Vec2::new(
            board.left,
            textgfx::baseline_of_middle(board.spaces_y, Face::Ui, small),
        ),
        Anchor::West,
        ViewMarker::Net,
    );
    // The list starts where the label ends rather than at a fixed indent: the
    // label is `空位` in one language and `free` in the other.
    let spaces_x = board.left + textgfx::width(SPACES.get(lang), Face::Ui, small) + 18.0;
    Run::new("", Face::Mono, board.text * 0.95, theme::TEXT_SECONDARY).draw(
        ctx,
        Vec2::new(
            spaces_x,
            textgfx::baseline_of_middle(board.spaces_y, Face::Mono, board.text * 0.95),
        ),
        Anchor::West,
        (Part::Spaces, ViewMarker::Net),
    );
    Run::new(
        QUEUE.get(lang),
        Face::Ui,
        board.text * 0.85,
        theme::TEXT_DIM,
    )
    .draw(
        ctx,
        Vec2::new(board.left, board.queue_y + CHIP_H * 0.5 + 10.0),
        Anchor::West,
        ViewMarker::Net,
    );
    for (index, spec) in trace.chains().iter().enumerate() {
        let x = board.left + index as f32 * (CHIP_W + CHIP_GAP);
        ctx.commands.spawn((
            Sprite::from_color(CHIP_IDLE, Vec2::new(CHIP_W, CHIP_H)),
            Transform::from_xyz(x + CHIP_W * 0.5, board.queue_y, 0.2),
            Shape::Chip { index },
            ViewMarker::Net,
        ));
        Run::new(
            &format!("{} {}", spec.id, spec.score),
            Face::Mono,
            board.text * 0.78,
            theme::TEXT_DIM,
        )
        .draw(
            ctx,
            Vec2::new(
                x + CHIP_W * 0.5,
                textgfx::baseline_of_middle(
                    board.queue_y,
                    Face::Mono,
                    board.text * 0.78,
                ),
            ),
            Anchor::Center,
            (Part::ChipText { index }, ViewMarker::Net),
        );
    }
    Run::new(CAPTION.get(lang), Face::Ui, small, theme::TEXT_DIM).draw(
        ctx,
        Vec2::new(board.left, board.caption_y),
        Anchor::West,
        ViewMarker::Net,
    );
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
                    text.0 = wanted.clone();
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
                    let at = Vec2::new(
                        board.x_of(widest.t0) + width * 0.5,
                        board.row_y(fill.level) + board.bar * 0.5 + 6.0,
                    );
                    textgfx::place(
                        &mut transform,
                        &wanted,
                        Face::Mono,
                        at,
                        Anchor::Center,
                        board.text * 1.05,
                    );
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
                    text.0 = wanted.clone();
                }
                if shown {
                    let spec = trace.chain(chain);
                    let at = Vec2::new(
                        board.x_of(spec.t1) + 8.0,
                        textgfx::baseline_of_middle(
                            board.reject_y,
                            Face::Mono,
                            board.text * 0.95,
                        ),
                    );
                    textgfx::place(
                        &mut transform,
                        &wanted,
                        Face::Mono,
                        at,
                        Anchor::West,
                        board.text * 0.95,
                    );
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
                    text.0 = wanted.clone();
                }
                // The list starts where the label ends, so it moves with the
                // language: `空位` is two characters wide, `free` is four.
                let small = board.text * 0.9;
                let x = board.left
                    + textgfx::width(SPACES.get(lang), Face::Ui, small)
                    + 18.0;
                let at = Vec2::new(
                    x,
                    textgfx::baseline_of_middle(
                        board.spaces_y,
                        Face::Mono,
                        board.text * 0.95,
                    ),
                );
                textgfx::place(
                    &mut transform,
                    &wanted,
                    Face::Mono,
                    at,
                    Anchor::West,
                    board.text * 0.95,
                );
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
