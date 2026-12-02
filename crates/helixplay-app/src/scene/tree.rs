//! Distance-based tree building, recorded as replayable merge steps.
//!
//! Only UPGMA is wired up: it produces an ultrametric tree, so a dendrogram
//! draws straight from the merge heights and the demo can show the distance
//! matrix shrinking next to the tree growing. The clustering itself is
//! `helixplay_core::tree`; this file owns the examples, the two distance models
//! the reader can flip between, the stats and the drawing.

use bevy::prelude::*;
use helixplay_core::tree::{DistanceModel, EXAMPLES, Linkage, TreeTrace};
use helixsvg::Anchor;

use crate::cli::Options;
use crate::layout::{Frame, Sheet};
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
    sheet: crate::layout::Sheet::Stage,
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
/// Size of the current cluster list.
const TAXA: Phrase = Phrase::new("物种", "taxa");
/// The single cluster every merge leads to.
const ROOT: Phrase = Phrase::new("根节点", "root node");

const HANDOUT_1: Phrase = Phrase::new(
    "叶子是今天测到的物种，内部节点是它们的共同祖先；枝条高度是合并时的距离，不是年代。",
    "Leaves are the species measured today, internal nodes their common ancestors; a branch's height is the merge distance, not a date.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "每次合并最近的一对，直到只剩一个根；左边矩阵随合并缩小，顶部一行写着合并了谁、距离多少。想分组就横切一刀。",
    "Each round merges the closest pair until one root is left; the matrix shrinks as it goes, and the top line names the merge and its distance. To get groups, cut the tree at a height.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "新簇到别人的距离有三种算法：平均链取加权平均（簇越大权重越高），单链取两者较小，全链取较大。节点高度都是这次距离的一半。",
    "Three rules set a new cluster's distance: average linkage takes the size-weighted mean, single takes the smaller of the two rows, complete the larger. Every node's height is half that distance.",
);
const HANDOUT_4: Phrase = Phrase::new(
    "待合并的一对是暖色。先猜哪两个最近，按 → 核对。控制条「规则」依次换：JC 修正（差异过 75% 就分不出远近）、单链、全链——单链爱串成一条，全链把簇压紧。",
    "The pair about to merge is tinted. Guess which two are closest, press → to check. The bar's rule button cycles: JC correction (past 75% nothing is far), single linkage, complete linkage - single chains, complete packs.",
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
        Self {
            index: 0,
            layout: TreeLayout::compute(
                &Frame::of(Vec2::new(1600.0, 900.0), Sheet::Stage),
                trace.leaves.len(),
                trace.max_height(),
                110.0,
                60.0,
            ),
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
        let leaves = self.trace.leaves.len();
        let max_height = self.trace.max_height();
        self.layout = TreeLayout::compute(
            &Frame::of(ctx.window, Sheet::Stage),
            leaves,
            max_height,
            gutter(&self.trace, ctx.lang),
            leaf_room(&self.trace),
        );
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
    /// Edge length of one distance-matrix cell.
    pub cell: f32,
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
    /// Number of taxa.
    pub n: usize,
    /// Height that maps to `top`.
    pub max_height: f32,
}

impl Default for TreeLayout {
    fn default() -> Self {
        Self::compute(
            &Frame::of(Vec2::new(1600.0, 900.0), Sheet::Stage),
            4,
            1.0,
            110.0,
            60.0,
        )
    }
}

impl TreeLayout {
    /// Fits the matrix and the dendrogram side by side on the canvas.
    ///
    /// The two are one picture, not a table and its product: the pair lit up in
    /// the matrix is the pair the tree is merging, so they share a column. The
    /// screen writes nothing under the picture, so the canvas is the height to
    /// fit into. `gutter` is the room the row labels need to the left of the
    /// matrix and the cell size is whichever limit bites first — the canvas
    /// height after the column labels above the matrix, or a third of its
    /// width once the gutter is taken out.
    pub fn compute(
        frame: &Frame,
        n: usize,
        max_height: f32,
        gutter: f32,
        leaf_room: f32,
    ) -> Self {
        let canvas = frame.canvas;
        let n = n.max(1);
        let usable = canvas.width() - gutter - leaf_room;
        let by_height = (canvas.height() - 96.0) / n as f32;
        let by_width = usable * 0.30 / n as f32;
        let cell = by_height.min(by_width).clamp(26.0, 68.0);
        let block_h = cell * n as f32;
        let matrix_topleft =
            Vec2::new(frame.left() + gutter, canvas.center().y + block_h * 0.5);
        let left = matrix_topleft.x + block_h + 84.0;
        Self {
            cell,
            matrix_topleft,
            left,
            right: canvas.max.x - leaf_room,
            // The caption is this screen's heading, so it sits on the frame's
            // heading line and the tree starts under it — not the other way
            // round, which is what left the line floating over the branches.
            caption_y: frame.head,
            top: frame.head - 34.0,
            bottom: canvas.min.y + 34.0,
            n,
            max_height: max_height.max(f32::EPSILON),
        }
    }

    /// Centre of matrix cell `(row, col)`.
    pub fn matrix_cell(&self, row: usize, col: usize) -> Vec2 {
        Vec2::new(
            self.matrix_topleft.x + (col as f32 + 0.5) * self.cell,
            self.matrix_topleft.y - (row as f32 + 0.5) * self.cell,
        )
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

    /// Font size of the values inside the cells.
    pub fn number_size(&self) -> f32 {
        (self.cell * 0.30).clamp(9.0, 14.0)
    }

    /// Font size of the row and column labels.
    pub fn label_size(&self) -> f32 {
        (self.cell * 0.28).clamp(9.0, 13.0)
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

/// Baseline for a column label, which grows upward from the matrix top.
///
/// A two-line label (`A+\nB`) is two line boxes tall, and `place` hangs a box
/// downward from the baseline it is given; without the extra line the second
/// row would start on the matrix instead of above it.
fn column_baseline(layout: &TreeLayout, text: &str, size: f32) -> f32 {
    let extra = text.matches('\n').count() as f32;
    layout.matrix_topleft.y + 8.0 + extra * 1.2 * size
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
    /// Cluster name above matrix column `index`.
    ColLabel(usize),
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

/// Column header variant: split a two-taxon cluster onto two lines so a wide
/// name cannot run into its neighbours.
fn column_label(
    trace: &helixplay_core::tree::TreeTrace,
    node: usize,
    lang: Lang,
) -> String {
    let name = cluster_name(trace, node, lang);
    match name.split_once('+') {
        Some((left, right)) => format!("{left}+\n{right}"),
        None => name,
    }
}

/// Room the row labels need to the left of the matrix.
///
/// A row label is right-anchored on the matrix edge, so its whole width sits
/// outside the cells: measure the widest cluster name — `human+Drosophila` is
/// nine times the width of `3 taxa` — instead of reserving a constant.
fn gutter(trace: &TreeTrace, lang: Lang) -> f32 {
    let widest = (0..trace.nodes.len())
        .map(|node| textgfx::width(&cluster_name(trace, node, lang), Face::Ui, 13.0))
        .fold(0.0, f32::max);
    (widest + 16.0).clamp(64.0, 240.0)
}

/// Room the last leaf name needs to the right of its node.
///
/// Leaf names are centred under their node, so half of the widest one hangs
/// past the right edge of the tree.
fn leaf_room(trace: &TreeTrace) -> f32 {
    let widest = trace
        .leaves
        .iter()
        .map(|name| textgfx::width(name, Face::Ui, 13.0))
        .fold(0.0, f32::max);
    widest * 0.5 + 12.0
}

/// Spawns every entity of the tree scene.
fn render(ctx: &mut BuildCtx, trace: &TreeTrace, layout: TreeLayout) {
    let n = layout.n;
    let number = layout.number_size();
    let label = layout.label_size();
    let size = Vec2::splat(layout.cell * 0.9);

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
        Run::new("", Face::Ui, label, theme::TEXT_DIM).draw(
            ctx,
            line(
                Vec2::new(layout.matrix_topleft.x - 10.0, y),
                Face::Ui,
                label,
            ),
            Anchor::East,
            (Part::RowLabel(index), ViewMarker::Tree),
        );
        let x = layout.matrix_cell(0, index).x;
        Run::new("", Face::Ui, label, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(x, layout.matrix_topleft.y + 8.0),
            Anchor::Center,
            (Part::ColLabel(index), ViewMarker::Tree),
        );
    }

    for index in 0..n {
        let x = layout.node_x(index as f32);
        Run::new(&trace.leaves[index], Face::Ui, 13.0, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(x, layout.bottom - 18.0),
            Anchor::Center,
            (Part::LeafLabel(index), ViewMarker::Tree),
        );
    }

    Run::new("", Face::Ui, 14.0, theme::WARM).draw(
        ctx,
        Vec2::new((layout.left + layout.right) * 0.5, layout.caption_y),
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
    let label_size = layout.label_size();
    for (part, mut text, mut color, mut transform, mut visibility) in &mut parts {
        match *part {
            Part::RowLabel(index) | Part::ColLabel(index) => {
                if index < width {
                    let wanted = match part {
                        Part::ColLabel(_) => {
                            column_label(trace, active[index], loc.lang)
                        }
                        _ => name_of(active[index]),
                    };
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
                    match *part {
                        Part::RowLabel(_) => {
                            let y = layout.matrix_cell(index, 0).y;
                            textgfx::place(
                                &mut transform,
                                &wanted,
                                Face::Ui,
                                line(
                                    Vec2::new(layout.matrix_topleft.x - 10.0, y),
                                    Face::Ui,
                                    label_size,
                                ),
                                Anchor::East,
                                label_size,
                            );
                        }
                        _ => {
                            let x = layout.matrix_cell(0, index).x;
                            let y = column_baseline(&layout, &wanted, label_size);
                            textgfx::place(
                                &mut transform,
                                &wanted,
                                Face::Ui,
                                Vec2::new(x, y),
                                Anchor::Center,
                                label_size,
                            );
                        }
                    }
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
                    Vec2::new((layout.left + layout.right) * 0.5, layout.caption_y),
                    Anchor::Center,
                    14.0,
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
        let frame = Frame::of(Vec2::new(1600.0, 900.0), Sheet::Stage);
        let layout = TreeLayout::compute(&frame, 4, 0.5, 110.0, 60.0);
        assert!((layout.node_x(0.0) - layout.left).abs() < 1e-4);
        assert!((layout.node_x(3.0) - layout.right).abs() < 1e-4);
        assert!((layout.node_y(0.0) - layout.bottom).abs() < 1e-4);
        assert!((layout.node_y(0.5) - layout.top).abs() < 1e-4);
        assert!(layout.node_y(2.0) <= layout.top);
        // The caption is the heading, and the tree hangs below it while the
        // leaves sit above the canvas' bottom edge.
        assert!((layout.caption_y - frame.head).abs() < 1e-4);
        assert!(layout.top < layout.caption_y);
        assert!(layout.bottom > frame.canvas.min.y);
    }

    #[test]
    fn matrix_cells_do_not_overlap_the_tree() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), Sheet::Stage);
        let layout = TreeLayout::compute(&frame, 6, 1.0, 110.0, 60.0);
        let last = layout.matrix_cell(0, 5);
        assert!(last.x + layout.cell * 0.5 <= layout.left);
        // The gutter is outside the left edge of the screen, not on it: the
        // row labels are anchored there.
        assert!((layout.matrix_topleft.x - frame.left() - 110.0).abs() < 1e-4);
        assert!(layout.matrix_topleft.y - layout.cell * 6.0 > frame.canvas.min.y);
        assert!(layout.matrix_topleft.y + 16.0 < frame.canvas.max.y);
    }
}
