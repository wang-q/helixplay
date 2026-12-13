//! Distance-based tree building, recorded as replayable merge steps.
//!
//! Only UPGMA is wired up: it produces an ultrametric tree, so a dendrogram
//! draws straight from the merge heights and the demo can show the distance
//! matrix shrinking next to the tree growing. The clustering itself is
//! `helixplay_core::tree`; this file owns the examples, the two distance models
//! the reader can flip between, the stats and the drawing.

use bevy::prelude::*;
use helixlang::Anchor;
use helixplay_core::tree::{DistanceModel, EXAMPLES, Linkage, TreeTrace};

use crate::cli::Options;
use crate::layout::{Frame, Slot, Steps, Template};
use crate::loc::{Lang, Loc, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Demo, Driver, Knob, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Tree,
    name: Phrase::new("系统发生树", "Phylogeny"),
    subtitle: Phrase::new("系统发生树 · 逐步聚类", "Phylogeny · cluster by cluster"),
    tagline: Phrase::new(
        "两两距离，逐次合并成树",
        "Pairwise distances, merged step by step",
    ),
    template: crate::layout::Template::Figure,
    category: crate::scene::Category::Phylogeny,
    aliases: &["tree", "phylo", "phylogeny"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3, HANDOUT_4],
};

/// Plain p-distance.
const DISTANCE_P: Phrase = Phrase::new("p 距离", "p-distance");
/// Jukes-Cantor correction.
const DISTANCE_JC: Phrase = Phrase::new("JC 修正", "JC corrected");
/// Average linkage: the UPGMA rule.
const LINKAGE_AVERAGE: Phrase = Phrase::new("平均链", "average");
/// Single linkage.
const LINKAGE_SINGLE: Phrase = Phrase::new("单链", "single");
/// Complete linkage.
const LINKAGE_COMPLETE: Phrase = Phrase::new("全链", "complete");
/// Bar knob: distance model and linkage rule, the two dials that shape the tree.
const RULE: Phrase = Phrase::new("规则", "rule");
/// Merge counter.
const MERGE: Phrase = Phrase::new("合并", "merge");
/// Merge distance.
const DISTANCE: Phrase = Phrase::new("距离", "distance");
/// Node height.
const HEIGHT: Phrase = Phrase::new("高度", "height");

/// How far the tree hangs below the frame's heading line, in logical pixels.
///
/// The statistics panel in the corner is taller than `MARGIN_TOP`: it carries
/// the title, the example, the dials and — since the transport moved up off the
/// bottom of the window — the phase, the step counter and the groove. At
/// 1600×900 its foot now reaches about y = 253, and the tree's first node sat
/// too close: the crown was drawn behind the glass. This is the gap that keeps
/// it in front.
const PANEL_CLEAR: f32 = 72.0;
/// Size of the current cluster list.
const TAXA: Phrase = Phrase::new("物种", "taxa");
/// The single cluster every merge leads to.
const ROOT: Phrase = Phrase::new("根节点", "root node");

const HANDOUT_1: Phrase = Phrase::new(
    "叶节点是当前取样的物种，内部节点为其共同祖先；枝的高度是合并时的距离，不是年代。",
    "Leaves are the species sampled today and internal nodes their common ancestors; branch height is the distance at which they merged, not a date.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "每次合并最近的一对，直到只剩一个根；左侧矩阵随合并而缩小，上方一行记录本次合并的对象与距离。要分组可在所需高度横切一刀。",
    "Merge the closest pair each time until one root remains; the matrix on the left shrinks with every merge, and the top row records which pair merged and at what distance. Cut across the tree at a chosen height to get groups.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "新簇到其他簇的距离有三种定义：平均链对两簇的成员配对逐一取平均（每对等权，大簇因此影响更大），单链取两者中较小者，全链取较大者。节点高度均为本次距离的一半。",
    "Distance from a new cluster to another has three definitions: average linkage averages the member pairs, each pair once, single linkage takes the smaller of the two, complete linkage the larger. Node height is half the distance at that merge.",
);
const HANDOUT_4: Phrase = Phrase::new(
    "待合并的一对以暖色标出。控制条的规则依次切换：JC 修正（差异超过 75% 即无法分辨远近）、单链、全链——单链易串成一条，全链使簇更紧凑。",
    "The pair about to merge is warm. The dial switches the rule: JC correction, which cannot resolve distances past 75% difference, single linkage, and complete linkage; single linkage chains, complete linkage tightens.",
);

/// Tree state: which example, its trace, the model, and where it is drawn.
pub struct State {
    index: usize,
    trace: TreeTrace,
    distance: DistanceModel,
    linkage: Linkage,
    layout: TreeLayout,
    revision: u64,
}

impl State {
    /// Builds the first example with the model from the command line.
    pub fn new(options: &Options) -> Self {
        let distance = match options
            .distance
            .as_deref()
            .map(str::to_ascii_lowercase)
            .as_deref()
        {
            Some("jc") | Some("jukes-cantor") => DistanceModel::JukesCantor,
            _ => DistanceModel::P,
        };
        let linkage = match options
            .linkage
            .as_deref()
            .map(str::to_ascii_lowercase)
            .as_deref()
        {
            Some("single") | Some("min") => Linkage::Single,
            Some("complete") | Some("max") => Linkage::Complete,
            _ => Linkage::Average,
        };
        let trace = EXAMPLES[0].trace(distance, linkage);
        let layout = TreeLayout::compute(Vec2::new(1600.0, 900.0), &trace, Lang::Zh);
        Self {
            index: 0,
            layout,
            trace,
            distance,
            linkage,
            revision: 0,
        }
    }

    /// Current example.
    fn example(&self) -> &'static helixplay_core::tree::TreeExample {
        &EXAMPLES[self.index]
    }

    /// Rebuilds the trace after the example or the model changed.
    fn rebuild(&mut self) {
        self.trace = self.example().trace(self.distance, self.linkage);
        self.revision += 1;
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Tree
    }

    fn speed(&self) -> f32 {
        // Three merges, and each one rearranges the whole drawing: two seconds
        // per merge, because the eye needs to find the branch that moved.
        0.5
    }

    fn timeline_len(&self) -> usize {
        self.trace.merge_count() + 1
    }

    fn phase(&self, _tick: usize) -> Phase {
        Phase::Merge
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let trace = &self.trace;
        let model = match self.distance {
            DistanceModel::P => DISTANCE_P.get(lang),
            DistanceModel::JukesCantor => DISTANCE_JC.get(lang),
        };
        let linkage = match self.linkage {
            Linkage::Average => LINKAGE_AVERAGE.get(lang),
            Linkage::Single => LINKAGE_SINGLE.get(lang),
            Linkage::Complete => LINKAGE_COMPLETE.get(lang),
        };
        let step = trace.steps.get(tick.min(trace.merge_count()));
        let (distance, height) = match step {
            Some(step) => (
                format!("{} {:.3}", DISTANCE.get(lang), step.distance),
                format!("{} {:.3}", HEIGHT.get(lang), step.height),
            ),
            None => (
                format!("{} —", DISTANCE.get(lang)),
                format!("{} {:.3}", HEIGHT.get(lang), trace.max_height()),
            ),
        };
        [
            format!("{linkage} · {model}"),
            format!("{} {}/{}", MERGE.get(lang), tick, trace.merge_count()),
            distance,
            height,
        ]
        .to_vec()
    }

    fn narration(&self, _tick: usize, _lang: Lang) -> String {
        String::new()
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
        EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % EXAMPLES.len();
        self.rebuild();
    }

    /// One button, four named combinations: the corrected distance first, then
    /// the two linkage rules that trade chaining against compactness.
    fn knobs(&self, lang: Lang) -> Vec<Knob> {
        let distance = match self.distance {
            DistanceModel::P => DISTANCE_P.get(lang),
            DistanceModel::JukesCantor => DISTANCE_JC.get(lang),
        };
        let linkage = match self.linkage {
            Linkage::Average => LINKAGE_AVERAGE.get(lang),
            Linkage::Single => LINKAGE_SINGLE.get(lang),
            Linkage::Complete => LINKAGE_COMPLETE.get(lang),
        };
        vec![Knob::new(RULE, format!("{distance} · {linkage}"))]
    }

    fn turn(&mut self, index: usize) {
        if index != 0 {
            return;
        }
        (self.distance, self.linkage) = match (self.distance, self.linkage) {
            (DistanceModel::P, _) => (DistanceModel::JukesCantor, Linkage::Average),
            (DistanceModel::JukesCantor, Linkage::Average) => {
                (DistanceModel::JukesCantor, Linkage::Single)
            }
            (DistanceModel::JukesCantor, Linkage::Single) => {
                (DistanceModel::JukesCantor, Linkage::Complete)
            }
            (DistanceModel::JukesCantor, Linkage::Complete) => {
                (DistanceModel::P, Linkage::Average)
            }
        };
        self.rebuild();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = EXAMPLES.iter().position(|entry| entry.id == id) else {
            return false;
        };
        self.index = index;
        self.rebuild();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.layout = TreeLayout::compute(ctx.window, &self.trace, ctx.lang);
        render(ctx, &self.trace, self.layout);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Geometry of the tree scene: matrix on the left, dendrogram on the right.
#[derive(Clone, Copy, Debug)]
pub struct TreeLayout {
    /// One distance-matrix cell: `x` across, `y` down.
    pub cell: Vec2,
    /// Top-left corner of the matrix.
    pub matrix_topleft: Vec2,
    /// Left edge of the dendrogram.
    pub left: f32,
    /// Right edge of the dendrogram.
    pub right: f32,
    /// Baseline of the dendrogram, where leaves sit.
    pub bottom: f32,
    /// Top of the dendrogram, where the root sits.
    pub top: f32,
    /// Baseline of the line naming the merge, which is the heading line.
    pub caption_y: f32,
    /// Centre the merge line is written on.
    ///
    /// The canvas centre, not the middle of the dendrogram: the dendrogram
    /// starts further right the wider the matrix is, and a merge line centred
    /// over it grew into the statistics panel once the type got large.
    pub caption_x: f32,
    /// Number of taxa.
    pub n: usize,
    /// Height that maps to `top`.
    pub max_height: f32,
    /// The five steps this screen drew with.
    ///
    /// `body` is what the cells and the leaf names use, `label` the row names,
    /// `head` the merge caption. Keeping the whole ladder here means the caller
    /// never computes a size: it asks for the role it needs.
    pub steps: Steps,
}

impl TreeLayout {
    /// Fits the matrix and the dendrogram side by side at the largest body that
    /// still fits.
    ///
    /// The two are one picture, not a table and its product: the pair lit up in
    /// the matrix is the pair the tree is merging, so they share a column. The
    /// screen writes nothing under the picture, so the canvas is the height to
    /// fit into. A body that does not fit drops one rung (`Steps::down`) before
    /// the fixed cramped geometry is used.
    pub fn compute(window: Vec2, trace: &TreeTrace, lang: Lang) -> Self {
        let frame = Frame::of(window, Template::Figure);
        let steps = Steps::of(window.y);
        Self::fit(&frame, trace, lang, steps)
            .or_else(|| Self::fit(&frame, trace, lang, steps.down()))
            .unwrap_or_else(|| Self::cramped(&frame, trace, steps))
    }

    /// One candidate ladder, or `None` when it does not fit.
    fn fit(frame: &Frame, trace: &TreeTrace, lang: Lang, steps: Steps) -> Option<Self> {
        let canvas = frame.main;
        let n = trace.leaves.len().max(1);
        let body = steps.body;
        let small = steps.label;
        let widest_row = (0..trace.nodes.len())
            .map(|node| {
                textgfx::width(&cluster_name(trace, node, lang), Face::Ui, small)
            })
            .fold(0.0, f32::max);
        let widest_leaf = trace
            .leaves
            .iter()
            .map(|name| textgfx::width(name, Face::Ui, body))
            .fold(0.0, f32::max);

        let gutter = widest_row + small * 0.8;
        // A cell is as wide as its widest value plus a gap, not a multiple of
        // the type: `0.00` set in mono at 40 px is 96 px, which is exactly the
        // width a 2.4× rule gave it, so the two cells ran together.
        let digits = textgfx::width("0.00", Face::Mono, body);
        let cell = Vec2::new((digits + body * 0.6).max(body * 2.4), body * 2.2);
        let block = cell * n as f32;
        // Only the matrix sits above the block now, so the band is breathing
        // room rather than a second line box.
        let band = body * 0.9;
        let gap = body * 2.0;

        if block.y + band > canvas.height() {
            return None;
        }
        let tree = canvas.width() - gutter - block.x - gap;
        // Leaf names are centred on their node, so the run of them has to leave
        // a gap between neighbours: six strain names at 40 px needed 106 px of
        // pitch for a 96 px name and read as one word.
        if tree < (n as f32 - 1.0) * (widest_leaf + body * 0.5) + body * 2.0 {
            return None;
        }

        // The block is centred in what the row labels leave; the tree hangs
        // from the heading down to the floor, because its axis is height, not
        // rows.
        let room_top = canvas.max.y - band;
        let top = ((canvas.min.y + room_top) * 0.5 + block.y * 0.5).min(room_top);
        let matrix_topleft = Vec2::new(frame.left() + gutter, top);
        // The merge line is centred on what is left after the statistics
        // panel, not on the canvas: at 1600 px it reached the glass.
        let heading_right = frame.heading_right().max(frame.left() + steps.head);
        Some(Self {
            cell,
            matrix_topleft,
            left: matrix_topleft.x + block.x + gap,
            right: canvas.max.x - widest_leaf * 0.5 - body * 1.1,
            bottom: canvas.min.y + body * 2.2,
            // The caption is this screen's heading, so it sits on the frame's
            // heading line and the tree starts under it — far enough under to
            // clear the statistics panel, which now carries the title and the
            // example and hangs lower than the margin it was given.
            caption_y: frame.head,
            caption_x: (canvas.min.x + heading_right) * 0.5,
            top: frame.head - steps.head * 1.4 - PANEL_CLEAR,
            n,
            max_height: trace.max_height().max(f32::EPSILON),
            steps,
        })
    }

    /// Smallest geometry, for a window no candidate fits: every role drops to
    /// the readout rung, so nothing invents a size below the ladder.
    fn cramped(frame: &Frame, trace: &TreeTrace, steps: Steps) -> Self {
        let canvas = frame.main;
        let n = trace.leaves.len().max(1);
        let size = steps.readout;
        let cell = Vec2::splat(size);
        let block = cell * n as f32;
        let matrix_topleft =
            Vec2::new(frame.left() + size * 4.0, canvas.center().y + block.y * 0.5);
        let flat = Steps {
            title: size,
            head: size,
            body: size,
            label: size,
            readout: size,
        };
        Self {
            cell,
            matrix_topleft,
            left: matrix_topleft.x + block.x + size * 1.6,
            right: canvas.max.x - size * 2.0,
            bottom: canvas.min.y + size * 1.4,
            top: frame.head - size * 1.4,
            caption_y: frame.head,
            caption_x: (canvas.min.x + canvas.max.x) * 0.5,
            n,
            max_height: trace.max_height().max(f32::EPSILON),
            steps: flat,
        }
    }

    /// Centre of matrix cell `(row, col)`.
    pub fn matrix_cell(&self, row: usize, col: usize) -> Vec2 {
        Vec2::new(
            self.matrix_topleft.x + (col as f32 + 0.5) * self.cell.x,
            self.matrix_topleft.y - (row as f32 + 0.5) * self.cell.y,
        )
    }

    /// Right edge of the row labels: the matrix edge less one gap.
    ///
    /// The gap is a fraction of the label size, not a constant, so a 36-pixel
    /// label does not end up touching the cells the way a 13-pixel one could.
    pub fn row_label_x(&self) -> f32 {
        self.matrix_topleft.x - self.steps.label * 0.65
    }

    /// Horizontal position of a node, given the mean index of its leaves.
    pub fn node_x(&self, leaf_mean: f32) -> f32 {
        if self.n <= 1 {
            return (self.left + self.right) * 0.5;
        }
        let t = leaf_mean / (self.n as f32 - 1.0);
        self.left + t * (self.right - self.left)
    }

    /// Vertical position of a node at `height`.
    pub fn node_y(&self, height: f32) -> f32 {
        let t = (height / self.max_height).clamp(0.0, 1.0);
        self.bottom + t * (self.top - self.bottom)
    }

    /// Font size of the values inside the cells: the body rung.
    pub fn number_size(&self) -> f32 {
        self.steps.body
    }

    /// Font size of a cluster name left of its matrix row: one rung down.
    ///
    /// The same name appears twice on this screen, as a row label and as a
    /// leaf. The row label only has to be found, not read letter by letter, so
    /// it takes the label rung and buys the matrix the width it frees.
    pub fn row_label_size(&self) -> f32 {
        self.steps.label
    }

    /// Font size of the taxon names under the dendrogram: the body rung.
    pub fn leaf_label_size(&self) -> f32 {
        self.steps.body
    }

    /// Font size of the merge caption on the heading line: the title rung.
    pub fn caption_size(&self) -> f32 {
        self.steps.head
    }
}

/// Largest distance in the initial matrix, used to normalize the heat map.
fn heat_span(trace: &TreeTrace) -> f32 {
    trace.initial.iter().copied().fold(0.0, f32::max).max(1e-6)
}

/// Baseline of a line given by the middle of its box.
fn line(at: Vec2, face: Face, size: f32) -> Vec2 {
    Vec2::new(at.x, textgfx::baseline_of_middle(at.y, face, size))
}

/// A drawable rectangle: a matrix cell or a node dot.
#[derive(Component)]
pub enum Shape {
    /// Distance-matrix cell at `(row, col)`.
    Matrix { row: usize, col: usize },
    /// Dendrogram node, index into the arena.
    Node(usize),
}

/// A text element of the tree scene.
#[derive(Component)]
pub enum Part {
    /// Cluster name left of matrix row `index`.
    RowLabel(usize),
    /// Taxon name under leaf `index`.
    LeafLabel(usize),
    /// One-line description of the current merge.
    Caption,
}

/// Numbers inside the matrix cells; disjoint from `Shape` and `Part`.
type NumbersQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static MatrixNumber,
        &'static mut Text2d,
        &'static mut Visibility,
        &'static mut Transform,
    ),
    (Without<Shape>, Without<Part>),
>;

/// Returns the name shown for a cluster: the members when there are one or
/// two, otherwise the cluster size, so wide clusters stay inside the gutter.
pub(crate) fn cluster_name(
    trace: &helixplay_core::tree::TreeTrace,
    node: usize,
    lang: Lang,
) -> String {
    let leaves = trace.descendants(node);
    if leaves.len() <= 2 {
        return leaves
            .iter()
            .map(|index| trace.leaves[*index].as_str())
            .collect::<Vec<_>>()
            .join("+");
    }
    format!("{} {}", leaves.len(), TAXA.get(lang))
}

/// Spawns every entity of the tree scene.
fn render(ctx: &mut BuildCtx, trace: &TreeTrace, layout: TreeLayout) {
    let n = layout.n;
    let number = layout.number_size();
    let row_label = layout.row_label_size();
    let leaf_label = layout.leaf_label_size();
    let size = layout.cell * 0.9;

    for row in 0..n {
        for col in 0..n {
            let center = layout.matrix_cell(row, col);
            ctx.commands.spawn((
                Sprite::from_color(theme::COLD, size),
                Transform::from_xyz(center.x, center.y, 0.0),
                Shape::Matrix { row, col },
                ViewMarker::Tree,
            ));
            Run::new("", Face::Mono, number, theme::TEXT).draw(
                ctx,
                line(center, Face::Mono, number),
                Anchor::Center,
                (MatrixNumber { row, col }, ViewMarker::Tree),
            );
        }
    }

    for index in 0..trace.nodes.len() {
        ctx.commands.spawn((
            Sprite::from_color(theme::ACCENT, Vec2::splat(9.0)),
            Transform::from_xyz(0.0, 0.0, 2.0),
            Shape::Node(index),
            ViewMarker::Tree,
        ));
    }

    for index in 0..n {
        let y = layout.matrix_cell(index, 0).y;
        Run::new("", Face::Ui, row_label, theme::TEXT_DIM).draw(
            ctx,
            line(Vec2::new(layout.row_label_x(), y), Face::Ui, row_label),
            Anchor::East,
            (Part::RowLabel(index), ViewMarker::Tree),
        );
    }

    for index in 0..n {
        let x = layout.node_x(index as f32);
        Run::new(&trace.leaves[index], Face::Ui, leaf_label, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(x, layout.bottom - leaf_label * 1.5),
            Anchor::Center,
            (Part::LeafLabel(index), ViewMarker::Tree),
        );
    }

    Run::new("", Face::Ui, layout.caption_size(), theme::WARM).draw(
        ctx,
        Vec2::new(layout.caption_x, layout.caption_y),
        Anchor::Center,
        (Part::Caption, ViewMarker::Tree),
    );
}

/// Numbers inside the matrix cells; kept apart so their colour can differ.
#[derive(Component)]
pub struct MatrixNumber {
    row: usize,
    col: usize,
}

/// Repaints the matrix, the dendrogram and the labels for the current tick.
#[allow(clippy::too_many_arguments)]
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<Loc>,
    mut gizmos: Gizmos,
    mut shapes: Query<(&Shape, &mut Sprite, &mut Transform, &mut Visibility)>,
    mut parts: Query<
        (
            &Part,
            &mut Text2d,
            &mut TextColor,
            &mut Transform,
            &mut Visibility,
        ),
        Without<Shape>,
    >,
    mut numbers: NumbersQuery,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let trace = &state.trace;
    let layout = state.layout;
    let tick = playback.tick().min(trace.merge_count());
    let span = heat_span(trace);
    let step = trace.steps.get(tick);
    let active = step
        .map(|s| s.active.clone())
        .unwrap_or_else(|| vec![trace.root]);
    let matrix = step.map(|s| s.matrix.clone()).unwrap_or_else(|| vec![0.0]);
    let width = active.len();
    let pair = step.map(|s| {
        let left = s.active.iter().position(|node| *node == s.left);
        let right = s.active.iter().position(|node| *node == s.right);
        (left, right)
    });

    for (shape, mut sprite, mut transform, mut visibility) in &mut shapes {
        match *shape {
            Shape::Matrix { row, col } => {
                if row < width && col < width {
                    let value = matrix[row * width + col];
                    let base = theme::heat_color(value / span.max(1e-6));
                    let chosen = match pair {
                        Some((Some(left), Some(right))) => {
                            (row == left && col == right)
                                || (row == right && col == left)
                        }
                        _ => false,
                    };
                    sprite.color = if chosen {
                        theme::mix(base, theme::WARM, 0.85)
                    } else if row == col {
                        theme::COLD
                    } else {
                        base
                    };
                    *visibility = Visibility::Visible;
                    let center = layout.matrix_cell(row, col);
                    transform.translation.x = center.x;
                    transform.translation.y = center.y;
                } else {
                    *visibility = Visibility::Hidden;
                }
            }
            Shape::Node(index) => {
                let node = &trace.nodes[index];
                let visible = match node.leaf {
                    Some(_) => true,
                    None => node.born < tick,
                };
                if visible {
                    *visibility = Visibility::Visible;
                    let mean = mean_leaf(trace, index);
                    transform.translation.x = layout.node_x(mean);
                    transform.translation.y = layout.node_y(node.height);
                    sprite.color = if node.born + 1 == tick && node.leaf.is_none() {
                        theme::WARM
                    } else if node.leaf.is_some() {
                        theme::TEXT_DIM
                    } else {
                        theme::ACCENT
                    };
                } else {
                    *visibility = Visibility::Hidden;
                }
            }
        }
    }

    // Branches, drawn straight from the arena.
    for index in 0..trace.nodes.len() {
        let node = &trace.nodes[index];
        if node.leaf.is_some() || node.born >= tick {
            continue;
        }
        let (Some(left), Some(right)) = (node.left, node.right) else {
            continue;
        };
        let color = if node.born + 1 == tick {
            theme::WARM
        } else {
            theme::ACCENT
        };
        let parent = Vec2::new(
            layout.node_x(mean_leaf(trace, index)),
            layout.node_y(node.height),
        );
        for child in [left, right] {
            let child_pos = Vec2::new(
                layout.node_x(mean_leaf(trace, child)),
                layout.node_y(trace.nodes[child].height),
            );
            gizmos.line_2d(
                Vec2::new(child_pos.x, child_pos.y),
                Vec2::new(child_pos.x, parent.y),
                color,
            );
            gizmos.line_2d(
                Vec2::new(child_pos.x, parent.y),
                Vec2::new(parent.x, parent.y),
                color,
            );
        }
    }

    let name_of = |node: usize| cluster_name(trace, node, loc.lang);
    let label_size = layout.row_label_size();
    for (part, mut text, mut color, mut transform, mut visibility) in &mut parts {
        match *part {
            Part::RowLabel(index) => {
                if index < width {
                    let wanted = name_of(active[index]);
                    if text.0 != wanted {
                        text.0 = wanted.clone();
                    }
                    let chosen = match pair {
                        Some((Some(left), Some(right))) => {
                            index == left || index == right
                        }
                        _ => false,
                    };
                    color.0 = if chosen { theme::WARM } else { theme::TEXT_DIM };
                    *visibility = Visibility::Visible;
                    let y = layout.matrix_cell(index, 0).y;
                    textgfx::place(
                        &mut transform,
                        &wanted,
                        Face::Ui,
                        line(Vec2::new(layout.row_label_x(), y), Face::Ui, label_size),
                        Anchor::East,
                        label_size,
                    );
                } else {
                    *visibility = Visibility::Hidden;
                }
            }
            Part::LeafLabel(index) => {
                let chosen = step
                    .map(|step| {
                        trace.descendants(step.left).contains(&index)
                            || trace.descendants(step.right).contains(&index)
                    })
                    .unwrap_or(false);
                let tone = if chosen { theme::WARM } else { theme::TEXT_DIM };
                if color.0 != tone {
                    color.0 = tone;
                }
                *visibility = Visibility::Visible;
            }
            Part::Caption => {
                let wanted = match step {
                    Some(step) => format!(
                        "{} {} + {}   d={:.3}   h={:.3}",
                        MERGE.get(loc.lang),
                        name_of(step.left),
                        name_of(step.right),
                        step.distance,
                        step.height
                    ),
                    None => format!("{} {:.3}", ROOT.get(loc.lang), trace.max_height()),
                };
                if text.0 != wanted {
                    text.0 = wanted.clone();
                }
                textgfx::place(
                    &mut transform,
                    &wanted,
                    Face::Ui,
                    Vec2::new(layout.caption_x, layout.caption_y),
                    Anchor::Center,
                    layout.caption_size(),
                );
            }
        }
    }

    let number_size = layout.number_size();
    for (number, mut text, mut visibility, mut transform) in &mut numbers {
        if number.row < width && number.col < width {
            let value = matrix[number.row * width + number.col];
            let wanted = format!("{value:.2}");
            if text.0 != wanted {
                text.0 = wanted.clone();
            }
            *visibility = Visibility::Visible;
            let center = layout.matrix_cell(number.row, number.col);
            textgfx::place(
                &mut transform,
                &wanted,
                Face::Mono,
                line(center, Face::Mono, number_size),
                Anchor::Center,
                number_size,
            );
        } else {
            *visibility = Visibility::Hidden;
        }
    }
}

/// Mean leaf index below a node, the horizontal anchor of its branch.
fn mean_leaf(trace: &TreeTrace, node: usize) -> f32 {
    let leaves = trace.descendants(node);
    if leaves.is_empty() {
        return 0.0;
    }
    leaves.iter().sum::<usize>() as f32 / leaves.len() as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Options;

    #[test]
    fn the_panel_counts_merges() {
        let demo = Demo::new(&Options {
            scene: Some("tree".to_owned()),
            ..Default::default()
        });
        let lines = demo.stats(0, Lang::En);
        assert_eq!(lines[1], "merge 0/3");
        assert_eq!(lines[0], "average · p-distance");
    }

    #[test]
    fn m_cycles_distance_then_linkage() {
        let mut demo = Demo::new(&Options {
            scene: Some("tree".to_owned()),
            ..Default::default()
        });
        let mut seen = Vec::new();
        for _ in 0..4 {
            seen.push(demo.stats(0, Lang::En)[0].clone());
            demo.turn(0);
        }
        assert_eq!(
            seen,
            vec![
                "average · p-distance",
                "average · JC corrected",
                "single · JC corrected",
                "complete · JC corrected",
            ]
        );
        // Four flips come back to where they started.
        assert_eq!(demo.stats(0, Lang::En)[0], "average · p-distance");
    }

    #[test]
    fn the_linkage_flag_opens_the_matching_rule() {
        let demo = Demo::new(&Options {
            scene: Some("tree".to_owned()),
            linkage: Some("complete".to_owned()),
            ..Default::default()
        });
        assert_eq!(demo.stats(0, Lang::En)[0], "complete · p-distance");
    }

    #[test]
    fn the_tree_scene_has_no_narration() {
        let demo = Demo::new(&Options {
            scene: Some("tree".to_owned()),
            ..Default::default()
        });
        assert!(demo.narration(0, Lang::Zh).is_empty());
    }

    #[test]
    fn the_axis_maps_leaves_and_root() {
        let window = Vec2::new(1600.0, 900.0);
        let frame = Frame::of(window, Template::Figure);
        let trace = EXAMPLES[0].trace(DistanceModel::P, Linkage::Average);
        let layout = TreeLayout::compute(window, &trace, Lang::En);
        let last = trace.leaves.len() as f32 - 1.0;
        assert!((layout.node_x(0.0) - layout.left).abs() < 1e-4);
        assert!((layout.node_x(last) - layout.right).abs() < 1e-4);
        assert!((layout.node_y(0.0) - layout.bottom).abs() < 1e-4);
        assert!((layout.node_y(layout.max_height) - layout.top).abs() < 1e-4);
        // The caption is the heading, and the tree hangs below it while the
        // leaves sit above the canvas' bottom edge.
        assert!((layout.caption_y - frame.head).abs() < 1e-4);
        assert!(layout.top < layout.caption_y);
        assert!(layout.bottom > frame.main.min.y);
    }

    #[test]
    fn the_matrix_keeps_clear_of_the_tree_and_the_floor() {
        let window = Vec2::new(1600.0, 900.0);
        let frame = Frame::of(window, Template::Figure);
        let trace = EXAMPLES[1].trace(DistanceModel::P, Linkage::Average);
        let layout = TreeLayout::compute(window, &trace, Lang::En);
        let n = layout.n;
        let last = layout.matrix_cell(0, n - 1);
        assert!(last.x + layout.cell.x * 0.5 <= layout.left);
        // The gutter is outside the left edge of the screen, not on it: the
        // row labels are anchored there.
        assert!(layout.matrix_topleft.x > frame.left());
        assert!(layout.matrix_topleft.y - layout.cell.y * n as f32 >= frame.main.min.y);
        // The block fills the frame at this size, so containment is the only
        // thing to assert: nothing pokes out of the canvas.
        assert!(layout.matrix_topleft.y <= frame.main.max.y);
        assert!(
            layout.matrix_topleft.y - layout.cell.y * n as f32 - 0.5 >= frame.main.min.y
        );
    }

    /// The screen offers a ladder, and takes the largest size that fits: the
    /// four ape names are what stops it, not the canvas.
    #[test]
    fn the_largest_type_that_fits_wins() {
        let window = Vec2::new(1600.0, 900.0);
        let apes = EXAMPLES[0].trace(DistanceModel::P, Linkage::Average);
        let apes_layout = TreeLayout::compute(window, &apes, Lang::En);
        assert_eq!(apes_layout.steps.body, 40.0);
        // Row labels sit one rung down: the same name is already on the leaf.
        assert_eq!(apes_layout.steps.label, 36.0);
        assert_eq!(apes_layout.caption_size(), 47.0);
        // The lecture slides set body text at 12 pt on a 272 pt page, which is
        // 4.4 % of the frame height; this is the same step, and it is the
        // reason the ladder has a 40 rung at a 900-pixel frame.
        let slide_body: f32 = 12.0 / 272.13;
        assert!((40.0 / 900.0 - slide_body).abs() < 1e-3);
        // Six leaves do not fit the body rung: each name needs a gap to its
        // neighbour, and five pitches of 106 px do not fit beside the matrix,
        // so the screen drops one rung rather than letting the names run
        // together. This is the documented reason to step down.
        let strains = EXAMPLES[1].trace(DistanceModel::P, Linkage::Average);
        let strains_layout = TreeLayout::compute(window, &strains, Lang::En);
        assert_eq!(strains_layout.steps.body, 36.0);
        assert_eq!(strains_layout.steps.label, 26.0);
        // A bigger window carries a bigger rung: this is the whole point.
        let wide = Vec2::new(1920.0, 1080.0);
        let big = TreeLayout::compute(wide, &apes, Lang::En);
        assert_eq!(big.steps.body, 48.0);
        assert_eq!(big.steps.label, 43.0);
        assert_eq!(big.caption_size(), 57.0);
        assert!((48.0 / 1080.0 - slide_body).abs() < 1e-3);
    }
}
