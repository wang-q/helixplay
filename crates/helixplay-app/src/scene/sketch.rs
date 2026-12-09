//! Sketch distance: how alike two strands are without lining them up.
//!
//! Every screen since the coin change has answered "how alike" by filling a
//! table. This one does not fill anything. It cuts both strands into k-mers,
//! keeps a random sample of each set, and counts how much the two samples
//! overlap. Four acts, and each one removes something the last act depended on.
//!
//! The first act cuts: a twelve-base window slides along both strands, and the
//! reader sees a k-mer survive one window and break at the next substitution.
//! The second act draws every distinct k-mer of the pair on one axis, ordered
//! by its hash, coloured by who carries it, and slides a threshold across. That
//! is all a sketch is: the points to the left of the line. The third act is
//! arithmetic — a Jaccard index of a half means the bases agree 96.6% of the
//! time, which is the step readers get wrong. The fourth act fills a distance
//! matrix from the sketches: the table the next screen builds its tree from.
//!
//! Nothing here is simulated. The three strands are real strings in
//! `helixplay-core`, the k-mers are cut from them at build time, and the
//! numbers on the glass — including the ones that miss the truth by half a
//! percent — are what those strings actually give.

use bevy::prelude::*;
use helixlang::Anchor;
use helixplay_core::sketch::{Convert, K, SCALES, STRANDS, Side, Trace, WINDOWS};

use crate::cli::Options;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::playback::Playback;
use crate::scene::{
    BuildCtx, Category, Demo, Driver, Knob, Meta, Phase, Scene, ViewMarker,
};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// Four acts on one axis, with nothing under them but the narration: a stage.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Sketch,
    name: Phrase::new("sketch 距离", "Sketch distance"),
    subtitle: Phrase::new("不用比对 · 只数 k-mer", "no alignment · k-mers only"),
    tagline: Phrase::new(
        "排不完的表，就只比一小撮 k-mer",
        "When the table is too big, compare a sample of k-mers",
    ),
    template: PAGE,
    category: Category::Phylogeny,
    aliases: &["sketch", "mash", "jaccard", "ani", "fracminhash", "dist"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3, HANDOUT_4],
};

const HANDOUT_1: Phrase = Phrase::new(
    "在两台笔记本上比较数千个基因组，能在数秒内得到距离矩阵，原因是这里不做比对，只统计两边共有多少个 k-mer。",
    "Comparing thousands of genomes on two laptops in seconds works because nothing here aligns at all: it counts the k-mers the two sides share.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "常见的误读是把重合度当作相似度：两边各留一半，便以为碱基只有一半相同。但一个 k-mer 含十二个碱基；若每个碱基一致的概率是 s，整个 k-mer 全对只有 s 的十二次方。",
    "The common misreading takes the shared fraction as sequence identity: half the k-mers shared, so half the bases alike. But a k-mer holds twelve bases; if each base agrees with probability s, the whole k-mer agrees only with probability s to the twelfth.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "整条序列可切出 289 个 k-mer，全部比较并不昂贵；昂贵的是数百万条序列的两两比较。因此只保留哈希值最小的一小部分——两边使用同一阈值，保留的集合才可比。",
    "One sequence yields 289 k-mers and comparing them all is cheap; comparing millions of sequences pairwise is not. So only the smallest hashes are kept, and both sides must use the same threshold for the sets to be comparable.",
);
const HANDOUT_4: Phrase = Phrase::new(
    "两条序列的 k-mer 只有一半重合时，碱基相似度并非 50%。把控制条右端的阈值向左拖，保留的点越少，估计值波动越大。",
    "Half the k-mers shared does not mean 50% identity. Drag the threshold on the right of the dial to the left: fewer sketches kept, wider the spread of the estimate.",
);

const OPENING: Phrase = Phrase::new(
    "两条三百个碱基的片段。不排表，怎么知道它们多像？",
    "Two strands of three hundred bases. Without a table, how alike are they?",
);

/// Rows of the statistics panel.
const KMER: Phrase = Phrase::new("k-mer", "k-mer");
const KEPT: Phrase = Phrase::new("留下", "kept");
const SHARED: Phrase = Phrase::new("共有", "shared");
const DISTANCE: Phrase = Phrase::new("距离", "distance");
const POINTS: Phrase = Phrase::new("点", "points");
const PAIRS: Phrase = Phrase::new("对数", "pairs");
const WINDOW: Phrase = Phrase::new("窗口", "window");
const SAME: Phrase = Phrase::new("两边一样", "identical");
const DIFFERENT: Phrase = Phrase::new("这里不同", "one base differs");

/// Labels of the four conversion blocks.
const BLOCK_LABELS: [(Phrase, Phrase); 4] = [
    (
        Phrase::new("重合度 J", "Jaccard J"),
        Phrase::new("共有 ÷ 全部", "shared ÷ union"),
    ),
    (
        Phrase::new("命中率 p", "overlap p"),
        Phrase::new("2J / (1+J)", "2J / (1+J)"),
    ),
    (
        Phrase::new("每碱基相似度 s", "identity s"),
        Phrase::new("p 开 k 次方", "p to the 1/k"),
    ),
    (
        Phrase::new("Mash 距离", "Mash distance"),
        Phrase::new("-ln(s)", "-ln(s)"),
    ),
];

/// Strand names down the side and across the top of the matrix.
const STRAND_NAMES: [(Phrase, Phrase); 3] = [
    (Phrase::new("参考", "ref"), Phrase::new("参考", "ref")),
    (Phrase::new("近缘", "close"), Phrase::new("近缘", "close")),
    (Phrase::new("远缘", "far"), Phrase::new("远缘", "far")),
];

/// Which act `tick` belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    /// The question, with nothing cut yet.
    Ask,
    /// The window at index `n` of `WINDOWS`.
    Cut(usize),
    /// The sampling rate at index `n` of `SCALES`.
    Sample(usize),
    /// The conversion step, 0 to 3.
    Convert(usize),
    /// `n` cells of the matrix are filled.
    Matrix(usize),
}

/// The scene's state: one trace and one layout.
pub struct State {
    trace: Trace,
    layout: Layout,
    revision: u64,
}

impl State {
    /// Opens the screen. The strands are fixed, so there is nothing to pick.
    pub fn new(_options: &Options) -> Self {
        Self {
            trace: Trace::build(),
            layout: Layout::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE)),
            revision: 0,
        }
    }

    /// Clamps a tick to the trace.
    fn clamp(&self, tick: usize) -> usize {
        tick.min(self.trace.timeline_len() - 1)
    }

    /// Which act `tick` belongs to.
    fn stage(&self, tick: usize) -> Stage {
        if tick == 0 {
            return Stage::Ask;
        }
        if let Some(window) = self.trace.window_at(tick) {
            return Stage::Cut(window);
        }
        if let Some(scale) = self.trace.scale_at(tick) {
            return Stage::Sample(scale);
        }
        if let Some(step) = self.trace.convert_at(tick) {
            return Stage::Convert(step);
        }
        Stage::Matrix(self.trace.matrix_at(tick).unwrap_or(1))
    }

    /// The tally the third act is showing at `tick`.
    fn tally(&self, tick: usize) -> &helixplay_core::sketch::Tally {
        let index = match self.stage(tick) {
            Stage::Sample(index) => index,
            _ => SCALES.len() - 1,
        };
        self.trace.pair(0).tally(index)
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Sketch
    }

    fn speed(&self) -> f32 {
        // Fourteen states, each one a sentence of arithmetic the reader has to
        // follow: one a second, the default.
        crate::playback::DEFAULT_SPEED
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn phase(&self, tick: usize) -> Phase {
        match self.stage(tick) {
            Stage::Ask | Stage::Cut(_) => Phase::Cut,
            Stage::Sample(_) => Phase::Sample,
            Stage::Convert(_) => Phase::Convert,
            Stage::Matrix(_) => Phase::Table,
        }
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let mut rows = vec![
            format!("k {K}"),
            format!("{} {}", KMER.get(lang), self.trace.kmer_count()),
        ];
        match self.stage(tick) {
            Stage::Ask | Stage::Cut(_) => {
                rows.push(format!("{} {}", WINDOW.get(lang), K));
                rows.push(format!(
                    "{} {}",
                    SHARED.get(lang),
                    self.trace.pair(0).tally(SCALES.len() - 1).shared
                ));
            }
            Stage::Matrix(filled) => {
                let index = filled.saturating_sub(1).min(self.trace.pair_count() - 1);
                let tally = self.trace.pair(index).tally(SCALES.len() - 1);
                rows.push(format!("{} {}", PAIRS.get(lang), self.trace.pair_count()));
                rows.push(format!("{} {:.4}", DISTANCE.get(lang), tally.distance));
            }
            _ => {
                let tally = self.tally(tick);
                rows.push(format!(
                    "{} {} {}",
                    KEPT.get(lang),
                    tally.kept,
                    POINTS.get(lang)
                ));
                rows.push(format!("{} {:.4}", DISTANCE.get(lang), tally.distance));
            }
        }
        rows
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let trace = &self.trace;
        let pair = trace.pair(0);
        let full = pair.tally(SCALES.len() - 1);
        match self.stage(tick) {
            Stage::Ask => OPENING.get(lang).to_owned(),
            Stage::Cut(index) => {
                let at = WINDOWS[index];
                let reference = trace.kmers(0);
                let close = trace.kmers(1);
                let shared = reference
                    .iter()
                    .find(|k| k.at == at)
                    .map(|k| close.iter().any(|c| c.canonical == k.canonical))
                    .unwrap_or(false);
                let word = if shared {
                    SAME.get(lang)
                } else {
                    DIFFERENT.get(lang)
                };
                match lang {
                    Lang::Zh => format!("从第 {at} 个碱基切起，窗口里 12 个：{word}。"),
                    Lang::En => format!("From base {at}, twelve bases: {word}."),
                }
            }
            Stage::Sample(index) => {
                let tally = pair.tally(index);
                let rate = SCALES[index];
                match (lang, rate) {
                    (Lang::Zh, 1) => format!(
                        "全留下：{} 个点，{} 个共有，J = {:.4}。这才是全集。",
                        tally.kept, tally.shared, tally.jaccard
                    ),
                    (Lang::Zh, _) => format!(
                        "只留哈希分位最低的 1/{rate}：{} 个点，{} 个共有，J 读成 {:.4}。",
                        tally.kept, tally.shared, tally.jaccard
                    ),
                    (Lang::En, 1) => format!(
                        "Keep everything: {} points, {} shared, J = {:.4}. This is the full set.",
                        tally.kept, tally.shared, tally.jaccard
                    ),
                    (Lang::En, _) => format!(
                        "Only the lowest 1/{rate} of the hashes: {} points, {} shared, J reads {:.4}.",
                        tally.kept, tally.shared, tally.jaccard
                    ),
                }
            }
            Stage::Convert(step) => {
                let converted = trace.converted();
                match (lang, step) {
                    (Lang::Zh, 0) => format!(
                        "J = {} / {} = {:.4}。两条序列的 k-mer 只有一半重合。",
                        full.shared, full.kept, converted.jaccard
                    ),
                    (Lang::Zh, 1) => {
                        format!(
                            "一个 k-mer 在两边都出现的概率是 2J/(1+J) = {:.4}。",
                            converted.overlap
                        )
                    }
                    (Lang::Zh, 2) => format!(
                        "k-mer 有 {K} 个碱基，开 {K} 次方落到每个碱基：{:.4}。这就是相似度。",
                        converted.identity
                    ),
                    (Lang::Zh, _) => format!(
                        "距离 = -ln({:.4}) = {:.4}，真值 {:.4}。",
                        converted.identity, converted.distance, pair.truth
                    ),
                    (Lang::En, 0) => format!(
                        "J = {} / {} = {:.4}. The two k-mer sets share half.",
                        full.shared, full.kept, converted.jaccard
                    ),
                    (Lang::En, 1) => format!(
                        "The chance a k-mer is in both sets is 2J/(1+J) = {:.4}.",
                        converted.overlap
                    ),
                    (Lang::En, 2) => format!(
                        "A k-mer is {K} bases, so take the {K}th root: {:.4} per base.",
                        converted.identity
                    ),
                    (Lang::En, _) => format!(
                        "Distance = -ln({:.4}) = {:.4}; the truth is {:.4}.",
                        converted.identity, converted.distance, pair.truth
                    ),
                }
            }
            Stage::Matrix(filled) => {
                let index = filled.saturating_sub(1).min(trace.pair_count() - 1);
                let picked = trace.pair(index);
                let tally = picked.tally(SCALES.len() - 1);
                let left = STRAND_NAMES[picked.left].0.get(lang);
                let right = STRAND_NAMES[picked.right].0.get(lang);
                match lang {
                    Lang::Zh => format!(
                        "{left} 与 {right}：距离 {:.4}，相似度 {:.1}%。这一格没比对过任何一个碱基。",
                        tally.distance,
                        tally.ani * 100.0
                    ),
                    Lang::En => format!(
                        "{left} against {right}: distance {:.4}, identity {:.1}%. Not one base was aligned to get it.",
                        tally.distance,
                        tally.ani * 100.0
                    ),
                }
            }
        }
    }

    fn example_name(&self, lang: Lang) -> String {
        match lang {
            Lang::Zh => "三条 300 bp 片段".to_owned(),
            Lang::En => "three 300 bp strands".to_owned(),
        }
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    fn next_example(&mut self) {}

    fn knobs(&self, _lang: Lang) -> Vec<Knob> {
        Vec::new()
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.layout = Layout::compute(&Frame::of(ctx.window, PAGE));
        render(ctx, self.layout, &self.trace);
        self.revision += 1;
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Where everything sits, recomputed when the window changes.
#[derive(Clone, Copy, Debug)]
struct Layout {
    /// Left edge of the base strips.
    left: f32,
    /// Right edge of the point cloud's axis.
    right: f32,
    /// Width of one base on a strip.
    base: f32,
    /// Centres of the two strips during the cutting act.
    strips: [f32; 2],
    /// Centres of the two strips while the question is being asked: lower, so
    /// the opening frame does not leave the bottom half of the glass empty.
    waiting: [f32; 2],
    /// Height of a strip in each of those two placements.
    tall: f32,
    /// Height of a strip once the tiles have taken over the middle.
    short: f32,
    /// Centres of the two rows of enlarged tiles.
    tiles: [f32; 2],
    /// Side of one enlarged tile.
    tile: f32,
    /// Y of the window readout.
    readout: f32,
    /// Centre of the point cloud.
    cloud: f32,
    /// Centre of the four conversion blocks.
    blocks: f32,
    /// Centre of the matrix.
    matrix: Vec2,
    /// Size of one matrix cell.
    cell: Vec2,
}

impl Layout {
    /// Fits the drawing to the page.
    ///
    /// The strips run from the same left edge as every other screen to the
    /// same right edge; the four acts share that span, so the hash axis, the
    /// strips and the conversion chain are all the same width.
    fn compute(frame: &Frame) -> Self {
        let left = frame.left();
        let right = frame.safe.max.x;
        Self {
            left,
            right,
            base: (right - left) / 300.0,
            strips: [170.0, 140.0],
            waiting: [70.0, 18.0],
            tall: 40.0,
            short: 16.0,
            tiles: [-6.0, -78.0],
            tile: 52.0,
            readout: -152.0,
            cloud: 20.0,
            blocks: 10.0,
            matrix: Vec2::new(34.0, 0.0),
            cell: Vec2::new(150.0, 66.0),
        }
    }

    /// Centre of one base on a strip.
    fn base_x(&self, at: usize) -> f32 {
        self.left + (at as f32 + 0.5) * self.base
    }

    /// Centre of the window that starts at `at`.
    fn window_x(&self, at: usize) -> f32 {
        self.left + (at as f32 + K as f32 / 2.0) * self.base
    }

    /// Horizontal position of a hash quantile.
    fn quantile_x(&self, quantile: f64) -> f32 {
        self.left + quantile as f32 * (self.right - self.left)
    }

    /// Centre of tile `slot` of the enlarged window.
    fn tile_x(&self, slot: usize) -> f32 {
        let step = self.tile + 2.0;
        (slot as f32 - (K as f32 - 1.0) / 2.0) * step
    }

    /// Centre of the matrix cell at `(row, column)`.
    fn cell_at(&self, row: usize, column: usize) -> Vec2 {
        self.matrix
            + Vec2::new(
                (column as f32 - 1.0) * self.cell.x,
                (1.0 - row as f32) * self.cell.y,
            )
    }

    /// Centre of conversion block `index`.
    fn block_at(&self, index: usize) -> Vec2 {
        let step = (self.right - self.left) / 4.0;
        Vec2::new(self.left + step * (index as f32 + 0.5), self.blocks)
    }
}

/// One drawable piece, tagged so `sync` can find it.
#[derive(Component, Clone, Copy, Debug)]
pub enum Part {
    /// One base of a strip.
    Base { strand: usize, at: usize },
    /// A mark over a base the two strands disagree on.
    Difference,
    /// The highlight over the bases the window is cutting.
    Window,
    /// The background of one enlarged letter.
    Tile { strand: usize, slot: usize },
    /// A wash over a tile whose two strands disagree.
    TileMark { strand: usize, slot: usize },
    /// The one-line verdict above the strips while the question is asked.
    Verdict,
    /// The letter itself.
    Letter { strand: usize, slot: usize },
    /// Line `row` of the readout under the tiles.
    Readout { row: usize },
    /// One point of the union cloud.
    Point { index: usize },
    /// The line every kept point sits left of.
    Threshold,
    /// The cloud's hash axis.
    Axis,
    /// A tick under that axis: 0, the name, or 1.
    AxisLabel { slot: usize },
    /// The sampling rate, written beside the threshold.
    RateLabel,
    /// Row `row` of conversion block `index`.
    Block { index: usize, row: usize },
    /// The arrow from block `index` to the next.
    Arrow { index: usize },
    /// A matrix cell's background.
    Cell { row: usize, column: usize },
    /// The distance written in a matrix cell.
    CellDistance { row: usize, column: usize },
    /// The identity written under that distance.
    CellIdentity { row: usize, column: usize },
    /// A strand name: across the top when `across`, down the side otherwise.
    Header { index: usize, across: bool },
}

impl Part {
    /// Whether the act at `stage` shows this part at all.
    fn shown(&self, stage: Stage) -> bool {
        match self {
            Part::Base { .. } | Part::Difference => {
                matches!(stage, Stage::Ask | Stage::Cut(_))
            }
            Part::Window
            | Part::Tile { .. }
            | Part::TileMark { .. }
            | Part::Letter { .. }
            | Part::Readout { .. } => {
                matches!(stage, Stage::Cut(_))
            }
            Part::Verdict => matches!(stage, Stage::Ask),
            Part::Point { .. }
            | Part::Threshold
            | Part::Axis
            | Part::AxisLabel { .. }
            | Part::RateLabel => matches!(stage, Stage::Sample(_)),
            Part::Block { .. } | Part::Arrow { .. } => {
                matches!(stage, Stage::Convert(_))
            }
            Part::Cell { .. }
            | Part::CellDistance { .. }
            | Part::CellIdentity { .. }
            | Part::Header { .. } => matches!(stage, Stage::Matrix(_)),
        }
    }
}

/// Which face a label is set in.
fn face(mono: bool) -> Face {
    if mono { Face::Mono } else { Face::Ui }
}

/// The baseline of a line given by its vertical middle.
fn line(at: Vec2, mono: bool, size: f32) -> Vec2 {
    Vec2::new(at.x, textgfx::baseline_of_middle(at.y, face(mono), size))
}

/// Spawns one line; every line here is rewritten by `sync`, so all of them are
/// born empty and placed on the frame they first appear in.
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
        (part, ViewMarker::Sketch),
    );
}

/// Spawns every piece; `sync` settles colour, size and position each frame.
fn render(ctx: &mut BuildCtx, layout: Layout, trace: &Trace) {
    // Two strips, one sprite per base: a substitution has to be able to change
    // one base without redrawing the strip.
    for (strand, entry) in STRANDS.iter().take(2).enumerate() {
        for (at, base) in entry.bases.bytes().enumerate() {
            ctx.commands.spawn((
                Sprite::from_color(
                    base_colour(base),
                    Vec2::new(layout.base + 0.4, layout.short),
                ),
                Transform::from_xyz(layout.base_x(at), layout.strips[strand], 0.0),
                Part::Base { strand, at },
                ViewMarker::Sketch,
            ));
        }
    }

    // A tick over every base the two strands disagree on.
    for (at, (left, right)) in STRANDS[0]
        .bases
        .bytes()
        .zip(STRANDS[1].bases.bytes())
        .enumerate()
    {
        if left == right {
            continue;
        }
        ctx.commands.spawn((
            Sprite::from_color(theme::WARM, Vec2::new(3.0, 9.0)),
            Transform::from_xyz(layout.base_x(at), layout.strips[0] + 13.0, 1.0),
            Part::Difference,
            ViewMarker::Sketch,
        ));
    }

    // The window: a translucent bar over the bases it is cutting.
    ctx.commands.spawn((
        Sprite::from_color(theme::ACCENT.with_alpha(0.30), Vec2::new(12.0, 40.0)),
        Transform::from_xyz(0.0, layout.strips[1], 2.0),
        Part::Window,
        ViewMarker::Sketch,
    ));

    // The same twelve bases again, grown to a size the letters fit in.
    for strand in 0..2 {
        for slot in 0..K {
            ctx.commands.spawn((
                Sprite::from_color(theme::NEUTRAL, Vec2::splat(layout.tile)),
                Transform::from_xyz(layout.tile_x(slot), layout.tiles[strand], 0.0),
                Part::Tile { strand, slot },
                ViewMarker::Sketch,
            ));
            spawn_text(
                ctx,
                true,
                26.0,
                theme::TEXT,
                Anchor::Center,
                Vec2::new(layout.tile_x(slot), layout.tiles[strand]),
                Part::Letter { strand, slot },
            );
        }
    }
    // A wash over any tile the two strands disagree on. It sits above the
    // coloured tile and below the letter, so the substitution is visible while
    // the base stays readable.
    for strand in 0..2 {
        for slot in 0..K {
            ctx.commands.spawn((
                Sprite::from_color(SUBSTITUTION, Vec2::splat(layout.tile)),
                Transform::from_xyz(layout.tile_x(slot), layout.tiles[strand], 1.0),
                Part::TileMark { strand, slot },
                ViewMarker::Sketch,
            ));
        }
    }
    // The opening frame needs one number to hold the eye above the strips.
    spawn_text(
        ctx,
        false,
        20.0,
        theme::TEXT_SECONDARY,
        Anchor::Center,
        Vec2::new(0.0, layout.waiting[0] + layout.tall / 2.0 + 46.0),
        Part::Verdict,
    );

    // Two lines under the tiles: where the k-mer's hash falls, and whether the
    // two strands carry it.
    for row in 0..2 {
        spawn_text(
            ctx,
            false,
            if row == 0 { 16.0 } else { 20.0 },
            if row == 0 {
                theme::TEXT_DIM
            } else {
                theme::TEXT_SECONDARY
            },
            Anchor::Center,
            Vec2::new(0.0, layout.readout - row as f32 * 28.0),
            Part::Readout { row },
        );
    }

    // The union cloud: one sprite per distinct k-mer.
    for index in 0..trace.cloud().len() {
        ctx.commands.spawn((
            Sprite::from_color(theme::TEXT_DIM, Vec2::splat(4.6)),
            Transform::from_xyz(0.0, layout.cloud, 0.0),
            Part::Point { index },
            ViewMarker::Sketch,
        ));
    }
    ctx.commands.spawn((
        Sprite::from_color(theme::ACCENT, Vec2::new(2.0, 160.0)),
        Transform::from_xyz(0.0, layout.cloud, 1.0),
        Part::Threshold,
        ViewMarker::Sketch,
    ));
    ctx.commands.spawn((
        Sprite::from_color(Color::srgba(0.5, 0.55, 0.65, 0.35), Vec2::new(1.0, 1.0)),
        Transform::from_xyz(0.0, layout.cloud - 84.0, 0.0),
        Part::Axis,
        ViewMarker::Sketch,
    ));
    for slot in 0..3 {
        spawn_text(
            ctx,
            false,
            12.0,
            theme::TEXT_DIM,
            Anchor::Center,
            Vec2::new(0.0, layout.cloud - 104.0),
            Part::AxisLabel { slot },
        );
    }
    spawn_text(
        ctx,
        false,
        15.0,
        theme::ACCENT,
        Anchor::Center,
        Vec2::new(0.0, layout.cloud + 90.0),
        Part::RateLabel,
    );

    // Four conversion blocks, three rows of text each.
    for index in 0..4 {
        for row in 0..3 {
            let at = layout.block_at(index)
                + Vec2::new(
                    0.0,
                    match row {
                        0 => 38.0,
                        1 => 0.0,
                        _ => -38.0,
                    },
                );
            spawn_text(
                ctx,
                false,
                if row == 1 { 32.0 } else { 13.0 },
                theme::TEXT,
                Anchor::Center,
                at,
                Part::Block { index, row },
            );
        }
    }

    // Three arrows: the four blocks are one chain, not four facts.
    for index in 0..3 {
        spawn_text(
            ctx,
            false,
            22.0,
            theme::TEXT_DIM,
            Anchor::Center,
            Vec2::new(0.0, layout.blocks),
            Part::Arrow { index },
        );
    }

    // The matrix: nine cells, plus a name across the top and down the side.
    for row in 0..3 {
        for column in 0..3 {
            let at = layout.cell_at(row, column);
            ctx.commands.spawn((
                Sprite::from_color(theme::NEUTRAL, layout.cell - Vec2::splat(4.0)),
                Transform::from_xyz(at.x, at.y, 0.0),
                Part::Cell { row, column },
                ViewMarker::Sketch,
            ));
            spawn_text(
                ctx,
                true,
                24.0,
                theme::TEXT,
                Anchor::Center,
                at + Vec2::new(0.0, 9.0),
                Part::CellDistance { row, column },
            );
            spawn_text(
                ctx,
                false,
                12.0,
                theme::TEXT_DIM,
                Anchor::Center,
                at - Vec2::new(0.0, 18.0),
                Part::CellIdentity { row, column },
            );
        }
    }
    for index in 0..3 {
        let across =
            layout.cell_at(0, index) + Vec2::new(0.0, layout.cell.y / 2.0 + 18.0);
        let side = layout.cell_at(index, 0) - Vec2::new(layout.cell.x / 2.0 + 14.0, 0.0);
        spawn_text(
            ctx,
            false,
            14.0,
            theme::TEXT_SECONDARY,
            Anchor::Center,
            across,
            Part::Header {
                index,
                across: true,
            },
        );
        spawn_text(
            ctx,
            false,
            14.0,
            theme::TEXT_SECONDARY,
            Anchor::East,
            side,
            Part::Header {
                index,
                across: false,
            },
        );
    }
}

/// Paints the act `tick` is in.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<crate::loc::Loc>,
    mut sprites: Query<(&Part, &mut Sprite, &mut Transform), Without<Text2d>>,
    mut parts: Query<
        (
            &Part,
            &mut Text2d,
            &mut TextColor,
            &mut Transform,
            &mut Visibility,
        ),
        Without<Sprite>,
    >,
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

    let stage = state.stage(tick);
    let layout = state.layout;
    let trace = &state.trace;
    let waiting = matches!(stage, Stage::Ask);
    let window = match stage {
        Stage::Cut(index) => Some(WINDOWS[index]),
        _ => None,
    };

    for (part, mut sprite, mut transform) in &mut sprites {
        if !part.shown(stage) {
            sprite.color = Color::NONE;
            continue;
        }
        match part {
            Part::Base { strand, at } => {
                // The two strips sit low while the question is being asked and
                // move up once the tiles need the middle of the glass.
                let (centre, height) = if waiting {
                    (layout.waiting[*strand], layout.tall)
                } else {
                    (layout.strips[*strand], layout.short)
                };
                sprite.color = base_colour(STRANDS[*strand].bases.as_bytes()[*at]);
                sprite.custom_size = Some(Vec2::new(layout.base + 0.4, height));
                transform.translation.y = centre;
            }
            Part::Difference => {
                // A bridge between the two strips while the question is open,
                // so the reader can count the places they part; a short tick
                // once the strips are a map and only their position matters.
                sprite.color = theme::WARM;
                if waiting {
                    let top = layout.waiting[0] + layout.tall / 2.0;
                    let bottom = layout.waiting[1] - layout.tall / 2.0;
                    sprite.custom_size = Some(Vec2::new(4.0, top - bottom));
                    transform.translation.y = (top + bottom) / 2.0;
                } else {
                    sprite.custom_size = Some(Vec2::new(3.0, 9.0));
                    transform.translation.y =
                        layout.strips[0] + layout.short / 2.0 + 6.0;
                }
            }
            Part::Window => {
                let Some(at) = window else {
                    sprite.color = Color::NONE;
                    continue;
                };
                sprite.color = theme::ACCENT.with_alpha(0.30);
                sprite.custom_size = Some(Vec2::new(K as f32 * layout.base + 3.0, 46.0));
                transform.translation.x = layout.window_x(at);
            }
            Part::Tile { strand, slot } => {
                let Some(at) = window else {
                    sprite.color = Color::NONE;
                    continue;
                };
                sprite.color =
                    base_colour(STRANDS[*strand].bases.as_bytes()[at + *slot]);
            }
            Part::TileMark { strand, slot } => {
                let Some(at) = window else {
                    sprite.color = Color::NONE;
                    continue;
                };
                let differs = STRANDS[0].bases.as_bytes()[at + *slot]
                    != STRANDS[1].bases.as_bytes()[at + *slot];
                sprite.color = if differs { SUBSTITUTION } else { Color::NONE };
                sprite.custom_size = Some(Vec2::splat(layout.tile));
                transform.translation.y = layout.tiles[*strand];
            }
            Part::Point { index } => {
                let point = trace.cloud()[*index];
                let keep = match stage {
                    Stage::Sample(slot) => point.quantile < 1.0 / SCALES[slot] as f64,
                    _ => true,
                };
                let colour = match point.side {
                    Side::Both => theme::MATCH,
                    Side::Left => theme::ACCENT,
                    Side::Right => theme::WARM,
                };
                sprite.color = if keep {
                    colour
                } else {
                    colour.with_alpha(0.10)
                };
                sprite.custom_size = Some(Vec2::splat(if keep { 7.0 } else { 3.6 }));
                transform.translation.x = layout.quantile_x(point.quantile);
                // Five rows, dealt out in turn: four hundred points on one
                // line merge into a bar, and a bar cannot be counted or
                // coloured. The row carries no meaning — only room.
                transform.translation.y =
                    layout.cloud + (*index % 5) as f32 * 30.0 - 60.0;
            }
            Part::Threshold => {
                let Stage::Sample(slot) = stage else {
                    sprite.color = Color::NONE;
                    continue;
                };
                sprite.color = theme::ACCENT;
                sprite.custom_size = Some(Vec2::new(2.5, 130.0));
                transform.translation.x = layout.quantile_x(1.0 / SCALES[slot] as f64);
            }
            Part::Axis => {
                sprite.color = Color::srgba(0.5, 0.55, 0.65, 0.35);
                sprite.custom_size = Some(Vec2::new(layout.right - layout.left, 1.5));
                transform.translation.x = (layout.left + layout.right) / 2.0;
                transform.translation.y = layout.cloud - 86.0;
            }
            Part::Cell { row, column } => {
                sprite.color = if cell_filled(stage, *row, *column) {
                    theme::COLD
                } else {
                    theme::NEUTRAL
                };
            }
            _ => {}
        }
    }

    for (part, mut text, mut color, mut transform, mut visibility) in &mut parts {
        let shown = part.shown(stage);
        *visibility = if shown {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if !shown {
            continue;
        }
        match *part {
            Part::Letter { strand, slot } => {
                let Some(at) = window else {
                    *visibility = Visibility::Hidden;
                    continue;
                };
                let base = STRANDS[strand].bases.as_bytes()[at + slot];
                set_text(&mut text, &String::from(base as char));
                // The ring around this column already says "these differ". The
                // letter keeps its base colour: an orange warning on an orange
                // A would make the substitution disappear.
                *color = TextColor(theme::TEXT);
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    line(
                        Vec2::new(layout.tile_x(slot), layout.tiles[strand]),
                        true,
                        26.0,
                    ),
                    Anchor::Center,
                    26.0,
                );
            }
            Part::Readout { row } => {
                let Some(at) = window else {
                    *visibility = Visibility::Hidden;
                    continue;
                };
                let probe = trace.kmers(0).iter().find(|k| k.at == at);
                let quantile = probe.map(|k| k.quantile).unwrap_or(0.0);
                let shared = probe
                    .map(|k| trace.kmers(1).iter().any(|c| c.canonical == k.canonical))
                    .unwrap_or(false);
                let wanted = match (loc.lang, row) {
                    (Lang::Zh, 0) => format!("这个 12-mer 的哈希分位 {quantile:.3}"),
                    (Lang::Zh, _) if shared => "两边一样：它留在交集里".to_owned(),
                    (Lang::Zh, _) => "这里不同：这个 k-mer 只在一侧".to_owned(),
                    (Lang::En, 0) => {
                        format!("this 12-mer sits at hash quantile {quantile:.3}")
                    }
                    (Lang::En, _) if shared => {
                        "Identical: it stays in the intersection".to_owned()
                    }
                    (Lang::En, _) => {
                        "One base differs: it belongs to one side only".to_owned()
                    }
                };
                set_text(&mut text, &wanted);
                *color = TextColor(if row == 0 {
                    theme::TEXT_DIM
                } else if shared {
                    theme::MATCH
                } else {
                    theme::WARM
                });
                let size = if row == 0 { 16.0 } else { 20.0 };
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    line(
                        Vec2::new(0.0, layout.readout - row as f32 * 28.0),
                        false,
                        size,
                    ),
                    Anchor::Center,
                    size,
                );
            }
            Part::Block { index, row } => {
                let Stage::Convert(step) = stage else {
                    *visibility = Visibility::Hidden;
                    continue;
                };
                if index > step {
                    *visibility = Visibility::Hidden;
                    continue;
                }
                let converted: Convert = trace.converted();
                let (label, note) = BLOCK_LABELS[index];
                let wanted = match row {
                    0 => label.get(loc.lang).to_owned(),
                    1 => block_value(converted, index),
                    _ => note.get(loc.lang).to_owned(),
                };
                set_text(&mut text, &wanted);
                let size = if row == 1 { 32.0 } else { 13.0 };
                let at = layout.block_at(index)
                    + Vec2::new(
                        0.0,
                        match row {
                            0 => 38.0,
                            1 => 0.0,
                            _ => -38.0,
                        },
                    );
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    line(at, false, size),
                    Anchor::Center,
                    size,
                );
                *color = TextColor(match row {
                    0 => theme::TEXT_SECONDARY,
                    1 if index == step => theme::ACCENT,
                    1 => theme::TEXT,
                    _ => theme::TEXT_DIM,
                });
            }
            Part::Arrow { index } => {
                let Stage::Convert(step) = stage else {
                    *visibility = Visibility::Hidden;
                    continue;
                };
                // Born empty like every other line, so it has to be given its
                // glyph here rather than at build time.
                set_text(&mut text, "→");
                let left = layout.block_at(index);
                let right = layout.block_at(index + 1);
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    line(
                        Vec2::new((left.x + right.x) / 2.0, layout.blocks),
                        false,
                        22.0,
                    ),
                    Anchor::Center,
                    22.0,
                );
                *color = TextColor(if step > index {
                    theme::ACCENT
                } else {
                    theme::TEXT_DIM
                });
            }
            Part::CellDistance { row, column } | Part::CellIdentity { row, column } => {
                let Stage::Matrix(filled) = stage else {
                    *visibility = Visibility::Hidden;
                    continue;
                };
                let Some(index) = pair_index(row, column) else {
                    // The diagonal is zero by definition: one glyph says it,
                    // and the identity under it would only say it again.
                    if row == column && matches!(*part, Part::CellDistance { .. }) {
                        set_text(&mut text, "0");
                        *color = TextColor(theme::TEXT_DIM);
                        // With the identity hidden the glyph has the cell to
                        // itself, so it moves to the centre.
                        let at = layout.cell_at(row, column);
                        textgfx::place(
                            &mut transform,
                            &text.0,
                            Face::Mono,
                            line(at, true, 24.0),
                            Anchor::Center,
                            24.0,
                        );
                    } else {
                        *visibility = Visibility::Hidden;
                    }
                    continue;
                };
                if index >= filled {
                    *visibility = Visibility::Hidden;
                    continue;
                }
                let tally = trace.pair(index).tally(SCALES.len() - 1);
                let wanted = match *part {
                    Part::CellDistance { .. } => format!("{:.4}", tally.distance),
                    _ => format!("{:.1}%", tally.ani * 100.0),
                };
                set_text(&mut text, &wanted);
                *color = TextColor(match *part {
                    Part::CellDistance { .. } => theme::TEXT,
                    _ => theme::TEXT_SECONDARY,
                });
                let (mono, size, offset) = match *part {
                    Part::CellDistance { .. } => (true, 24.0, 9.0),
                    _ => (false, 12.0, -18.0),
                };
                textgfx::place(
                    &mut transform,
                    &text.0,
                    face(mono),
                    line(
                        layout.cell_at(row, column) + Vec2::new(0.0, offset),
                        mono,
                        size,
                    ),
                    Anchor::Center,
                    size,
                );
            }
            Part::AxisLabel { slot } => {
                let wanted = match (loc.lang, slot) {
                    (Lang::Zh, 0) => "0".to_owned(),
                    (Lang::Zh, 1) => "哈希分位".to_owned(),
                    (Lang::Zh, _) => "1".to_owned(),
                    (Lang::En, 0) => "0".to_owned(),
                    (Lang::En, 1) => "hash quantile".to_owned(),
                    (Lang::En, _) => "1".to_owned(),
                };
                set_text(&mut text, &wanted);
                // The two ends hang inside the axis rather than astride it:
                // the axis runs to the page edge, so a centred `0` would sit
                // half outside it.
                let (x, anchor) = match slot {
                    0 => (layout.left, Anchor::West),
                    1 => ((layout.left + layout.right) / 2.0, Anchor::Center),
                    _ => (layout.right, Anchor::East),
                };
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    line(Vec2::new(x, layout.cloud - 104.0), false, 12.0),
                    anchor,
                    12.0,
                );
            }
            Part::RateLabel => {
                let Stage::Sample(index) = stage else {
                    *visibility = Visibility::Hidden;
                    continue;
                };
                let rate = SCALES[index];
                let wanted = match (loc.lang, rate) {
                    (Lang::Zh, 1) => "全部".to_owned(),
                    (Lang::Zh, _) => format!("1/{rate}"),
                    (Lang::En, 1) => "all".to_owned(),
                    (Lang::En, _) => format!("1/{rate}"),
                };
                set_text(&mut text, &wanted);
                let x = layout.quantile_x(1.0 / rate as f64);
                let at =
                    Vec2::new((x + 34.0).min(layout.right - 26.0), layout.cloud + 90.0);
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    line(at, false, 15.0),
                    Anchor::West,
                    15.0,
                );
            }
            Part::Verdict => {
                let differences = STRANDS[0]
                    .bases
                    .bytes()
                    .zip(STRANDS[1].bases.bytes())
                    .filter(|(a, b)| a != b)
                    .count();
                let wanted = match loc.lang {
                    Lang::Zh => format!("300 个碱基，{differences} 处不同"),
                    Lang::En => format!("300 bases, {differences} differences"),
                };
                set_text(&mut text, &wanted);
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    line(
                        Vec2::new(0.0, layout.waiting[0] + layout.tall / 2.0 + 46.0),
                        false,
                        20.0,
                    ),
                    Anchor::Center,
                    20.0,
                );
            }
            Part::Header { index, across } => {
                let (zh, en) = STRAND_NAMES[index];
                let wanted = match loc.lang {
                    Lang::Zh => zh.get(Lang::Zh).to_owned(),
                    Lang::En => en.get(Lang::En).to_owned(),
                };
                set_text(&mut text, &wanted);
                let (at, anchor) = if across {
                    (
                        layout.cell_at(0, index)
                            + Vec2::new(0.0, layout.cell.y / 2.0 + 18.0),
                        Anchor::Center,
                    )
                } else {
                    (
                        layout.cell_at(index, 0)
                            - Vec2::new(layout.cell.x / 2.0 + 14.0, 0.0),
                        Anchor::East,
                    )
                };
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    line(at, false, 14.0),
                    anchor,
                    14.0,
                );
            }
            _ => {}
        }
    }
}

/// Writes `wanted` into `text` only when it changed.
fn set_text(text: &mut Text2d, wanted: &str) {
    if text.0 != wanted {
        text.0 = wanted.to_owned();
    }
}

/// Which matrix cell holds pair `index`.
fn pair_cell(index: usize) -> (usize, usize) {
    [(0, 1), (0, 2), (1, 2)][index.min(2)]
}

/// The pair index of a matrix cell, if it is off the diagonal.
fn pair_index(row: usize, column: usize) -> Option<usize> {
    if row == column {
        return None;
    }
    let (low, high) = if row < column {
        (row, column)
    } else {
        (column, row)
    };
    (0..3).find(|index| pair_cell(*index) == (low, high))
}

/// Whether `(row, column)` has been filled.
fn cell_filled(stage: Stage, row: usize, column: usize) -> bool {
    let Stage::Matrix(filled) = stage else {
        return false;
    };
    pair_index(row, column).is_some_and(|index| index < filled)
}

/// The number block `index` shows.
fn block_value(converted: Convert, index: usize) -> String {
    match index {
        0 => format!("{:.4}", converted.jaccard),
        1 => format!("{:.4}", converted.overlap),
        2 => format!("{:.4}", converted.identity),
        _ => format!("{:.4}", converted.distance),
    }
}

/// Background of a tile whose two strands disagree.
///
/// Dark enough that the white letter on top still reads: a translucent wash
/// over a bright base left the letter at about 1.3:1 against its own tile,
/// which is not a marker, it is a smudge.
const SUBSTITUTION: Color = Color::srgb(0.62, 0.38, 0.16);

/// Colour of one base on a strip.
fn base_colour(base: u8) -> Color {
    match base {
        b'A' => theme::BASE_COLORS[2],
        b'C' => theme::BASE_COLORS[1],
        b'G' => theme::BASE_COLORS[3],
        _ => theme::BASE_COLORS[0],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loc::Loc;

    fn state() -> State {
        State::new(&Options::default())
    }

    fn loc() -> Loc {
        Loc { lang: Lang::Zh }
    }

    #[test]
    fn the_acts_cover_every_tick() {
        let state = state();
        let last = state.trace.timeline_len() - 1;
        assert_eq!(state.stage(0), Stage::Ask);
        assert_eq!(state.stage(1), Stage::Cut(0));
        assert_eq!(state.stage(1 + WINDOWS.len()), Stage::Sample(0));
        assert_eq!(
            state.stage(1 + WINDOWS.len() + SCALES.len()),
            Stage::Convert(0)
        );
        assert!(matches!(state.stage(last), Stage::Matrix(_)));
    }

    #[test]
    fn the_narration_names_the_numbers_on_the_glass() {
        let state = state();
        let lang = loc().lang;
        let opening = state.narration(0, lang);
        assert!(opening.contains("不排表"), "{opening}");
        // The last sampling tick has the whole cloud on screen.
        let sample = 1 + WINDOWS.len() + SCALES.len() - 1;
        let line = state.narration(sample, lang);
        assert!(line.contains("386"), "{line}");
        // The conversion's last step names the truth, so the reader can
        // measure the estimate against it.
        let closing = 1 + WINDOWS.len() + SCALES.len() + 3;
        let line = state.narration(closing, lang);
        assert!(line.contains("0.9700"), "{line}");
    }

    #[test]
    fn the_statistics_follow_the_act() {
        let state = state();
        let lang = loc().lang;
        let early = state.stats(1, lang);
        assert!(early[0].contains("12"), "{early:?}");
        assert!(early.iter().any(|row| row.contains("窗口")), "{early:?}");
        let late = state.stats(state.trace.timeline_len() - 1, lang);
        assert!(late.iter().any(|row| row.contains("距离")), "{late:?}");
    }

    #[test]
    fn the_drawing_fits_between_the_gutters() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let layout = Layout::compute(&frame);
        // The strips run from the page's left edge to its right edge, like
        // every other screen's picture.
        assert!((layout.left - frame.left()).abs() < 1e-4);
        assert!((layout.right - frame.safe.max.x).abs() < 1e-4);
        let corner = layout.cell_at(2, 2);
        assert!(corner.x + layout.cell.x / 2.0 < layout.right);
        assert!(corner.y - layout.cell.y / 2.0 > frame.main.min.y);
    }

    /// All four acts share one span: the hash axis, the conversion chain and
    /// the matrix never run past the strips.
    #[test]
    fn every_act_stays_inside_the_page() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let layout = Layout::compute(&frame);
        assert!(layout.quantile_x(0.0) >= frame.main.min.x);
        assert!(layout.quantile_x(1.0) <= frame.main.max.x);
        for index in 0..4 {
            let at = layout.block_at(index);
            assert!(at.x > layout.left && at.x < layout.right);
        }
        assert!(layout.cloud + 90.0 < frame.main.max.y);
        assert!(layout.cloud - 104.0 - 8.0 > frame.main.min.y);
    }

    #[test]
    fn every_cell_finds_its_pair() {
        assert_eq!(pair_index(0, 1), Some(0));
        assert_eq!(pair_index(1, 0), Some(0));
        assert_eq!(pair_index(0, 2), Some(1));
        assert_eq!(pair_index(1, 2), Some(2));
        assert_eq!(pair_index(2, 2), None);
        for index in 0..3 {
            let (row, column) = pair_cell(index);
            assert_eq!(pair_index(row, column), Some(index));
        }
    }
}
