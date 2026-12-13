//! Neighbour joining: the same distances, a tree whose branches differ.
//!
//! The left panel is the distance matrix of the round that decided the join,
//! shown as a lower triangle with each row's sum beside it — Q is a function of
//! those sums, so the numbers that decide are on screen. The right panel is a
//! phylogram: leaves end at different distances from the root, which is exactly
//! what UPGMA's equal-rate assumption forbids.

use bevy::mesh::Mesh2d;
use bevy::prelude::*;
use bevy::sprite_render::{ColorMaterial, MeshMaterial2d};
use helixlang::{Anchor, Figure, Item, P};
use helixplay_core::nj::{EXAMPLES, NjTrace};
use helixplay_core::tree::DistanceModel;

use crate::cli::Options;
use crate::ink;
use crate::layout::Slot;
use crate::loc::{Lang, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Demo, Driver, Knob, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{Face, Run};
use crate::theme;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Nj,
    name: Phrase::new("邻接法", "Neighbour joining"),
    subtitle: Phrase::new(
        "邻接法 · 枝长各算各的",
        "Neighbour joining · branch by branch",
    ),
    tagline: Phrase::new(
        "不假设速度一样，叶子就不在同一高度",
        "No equal-rate assumption, so leaves stop lining up",
    ),
    template: crate::layout::Template::Figure,
    category: crate::scene::Category::Phylogeny,
    aliases: &["nj", "neighbor", "neighbour", "neighbor-joining"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// Merge counter.
const MERGE: Phrase = Phrase::new("合并", "merge");
/// Smallest Q value of the round.
const QMIN: Phrase = Phrase::new("Q 最小", "smallest Q");
/// The two branch lengths of the chosen pair.
const LIMBS: Phrase = Phrase::new("枝长", "limbs");
/// Deepest leaf.
const DEEPEST: Phrase = Phrase::new("最深", "deepest");
/// Plain p-distance.
const DISTANCE_P: Phrase = Phrase::new("p 距离", "p-distance");
/// Jukes-Cantor correction.
const DISTANCE_JC: Phrase = Phrase::new("JC 修正", "JC corrected");
/// Bar knob: which distance the matrix holds.
const MODEL: Phrase = Phrase::new("距离", "distance");
/// Header over the distance columns.
const HEAD_D: Phrase = Phrase::new("距离", "d");
/// Header over the row sums.
const HEAD_R: Phrase = Phrase::new("行和", "r");

const HANDOUT_1: Phrase = Phrase::new(
    "UPGMA 假定各枝的突变速率相同，故所有叶节点等高。真实数据常不满足：有的谱系速率快、有的慢，树因此不等高。",
    "UPGMA assumes every branch mutates at the same rate, so all leaves end up level. Real data often disagree, some lineages fast and some slow, and the tree stops being level.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "邻接法只问谁与谁应为邻居：Q = (n-2)*d(i,j) - r_i - r_j，r 为该行距离之和。只比 d 会被长枝骗过；减去两行之和，等于只问「彼此近、且都远离其余」，长枝也能得最小 Q。",
    "Neighbour joining only asks who should be neighbours: Q = (n-2)*d(i,j) - r_i - r_j, with r the row sum. Comparing d alone is fooled by long branches; subtracting both row sums asks whether the pair is close to each other and far from the rest, so long branches can still give the smallest Q.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "图中最深与最浅的叶节点相差若干代。按 → 可逐步查看每次合并分出的两根枝长；末了距离矩阵被收掉，只余这棵叶节点不等高的树。",
    "The deepest and shallowest leaves differ by a measurable number of generations. Step through with → to read the two branch lengths each merge creates; at the end the matrix is gone and the uneven tree remains.",
);

/// The question, asked before the first join.
const OPENING: Phrase = Phrase::new(
    "各枝速度不同时，树怎么建？先扣除离群的部分，再取最近的一对",
    "How is a tree built when rates differ? Subtract how far each is from the rest, then take the closest pair",
);
/// Closing sentence.
const DONE: Phrase = Phrase::new(
    "叶子不在同一高度：它们到根的距离不同，这正是 UPGMA 假设掉的那件事",
    "the leaves sit at different heights: their distances to the root differ, which is exactly what UPGMA assumes away",
);

/// Neighbour-joining state.
pub struct State {
    index: usize,
    trace: NjTrace,
    distance: DistanceModel,
    layout: NjLayout,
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
        let trace = EXAMPLES[0].trace(distance);
        let layout = NjLayout::compute(
            Vec2::new(1600.0, 900.0),
            trace.leaves.len(),
            trace.max_depth,
        );
        Self {
            index: 0,
            trace,
            distance,
            layout,
            revision: 0,
        }
    }

    /// Current example.
    fn example(&self) -> &'static helixplay_core::nj::NjExample {
        &EXAMPLES[self.index]
    }

    /// Rebuilds the tree after the example or the model changed.
    fn rebuild(&mut self) {
        self.trace = self.example().trace(self.distance);
        self.layout = NjLayout::compute(
            Vec2::new(1600.0, 900.0),
            self.trace.leaves.len(),
            self.trace.max_depth,
        );
        self.revision += 1;
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Nj
    }

    fn speed(&self) -> f32 {
        // Four merges and a distance matrix that is rewritten under them: two
        // seconds each, or the matrix looks like it jumped.
        0.5
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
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
        let joined = trace.joined_at(tick);
        let step = joined.checked_sub(1).map(|index| &trace.steps[index]);
        let (q, limbs) = match step {
            Some(step) => (
                format!("{} {:.3}", QMIN.get(lang), step.q),
                format!(
                    "{} {:.3} + {:.3}",
                    LIMBS.get(lang),
                    step.left_limb.max(0.0),
                    step.right_limb.max(0.0)
                ),
            ),
            None => (
                format!("{} —", QMIN.get(lang)),
                format!("{} —", LIMBS.get(lang)),
            ),
        };
        vec![
            format!(
                "{model} · {} {}/{}",
                MERGE.get(lang),
                joined,
                trace.merge_count()
            ),
            q,
            limbs,
            format!("{} {:.3}", DEEPEST.get(lang), trace.max_depth),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let trace = &self.trace;
        if tick == 0 {
            return OPENING.get(lang).to_owned();
        }
        let joined = trace.joined_at(tick);
        if joined > trace.merge_count() || tick > trace.merge_count() {
            return DONE.get(lang).to_owned();
        }
        let step = &trace.steps[joined - 1];
        let left = side_name(trace, step.left, lang);
        let right = side_name(trace, step.right, lang);
        match lang {
            Lang::Zh => format!(
                "合并 {left} 与 {right}：Q {:.3}，两枝 {:.3} 与 {:.3}，加起来就是距离 {:.3}",
                step.q,
                step.left_limb.max(0.0),
                step.right_limb.max(0.0),
                step.distance
            ),
            Lang::En => format!(
                "join {left} with {right}: Q {:.3}, limbs {:.3} and {:.3}, summing to the distance {:.3}",
                step.q,
                step.left_limb.max(0.0),
                step.right_limb.max(0.0),
                step.distance
            ),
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
        EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % EXAMPLES.len();
        self.rebuild();
    }

    fn knobs(&self, lang: Lang) -> Vec<Knob> {
        let value = match self.distance {
            DistanceModel::P => DISTANCE_P.get(lang),
            DistanceModel::JukesCantor => DISTANCE_JC.get(lang),
        };
        vec![Knob::new(MODEL, value)]
    }

    fn turn(&mut self, index: usize) {
        if index != 0 {
            return;
        }
        self.distance = match self.distance {
            DistanceModel::P => DistanceModel::JukesCantor,
            DistanceModel::JukesCantor => DistanceModel::P,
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
        self.layout =
            NjLayout::compute(ctx.window, self.trace.leaves.len(), self.trace.max_depth);
        render(ctx, &self.trace, self.layout);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Width of the row-label gutter.
const GUTTER: f32 = 104.0;

/// Air left between a matrix value and its cell edge, in pixels.
const CELL_PAD: f32 = 8.0;

/// The widest a matrix value gets: three decimals behind a leading zero.
///
/// Sizing the numbers as a fraction of the cell — the old `text * 0.9` — put
/// `0.125` at 58 px across a 54 px cell, so it ran into `0.275` beside it. A
/// value is measured, not guessed: five characters in the mono face are three
/// ems, and the cell decides the size.
const VALUE_SHAPE: &str = "0.125";

/// Geometry: lower-triangle matrix on the left, phylogram on the right.
#[derive(Clone, Copy, Debug)]
pub struct NjLayout {
    /// Edge length of one matrix cell.
    pub cell: f32,
    /// Font size for row labels, headers and leaf names.
    pub text: f32,
    /// Font size for matrix values and row sums.
    ///
    /// Its own number because it is bounded from the other side: the row label
    /// may be as big as the cell allows, but a value has to *fit* the cell.
    pub value: f32,
    /// Left edge of the matrix block, labels included.
    pub matrix_left: f32,
    /// Top edge of the first matrix row.
    pub matrix_top: f32,
    /// Number of taxa in the example.
    pub n: usize,
    /// Left edge of the phylogram.
    pub left: f32,
    /// x of the deepest node.
    pub right: f32,
    /// y of the first leaf.
    pub top: f32,
    /// y of the last leaf.
    pub bottom: f32,
    /// Depth mapped to `right`.
    pub max_depth: f32,
}

impl Default for NjLayout {
    fn default() -> Self {
        Self::compute(Vec2::new(1600.0, 900.0), 4, 1.0)
    }
}

impl NjLayout {
    /// Fits the triangle and the tree side by side, across the canvas.
    ///
    /// The pair is one picture, not a table with a side panel, so the template is
    /// `Stage` and both halves live in its canvas: the matrix starts inside the
    /// left edge and the tree ends short of the right one, where the leaf names
    /// hang. What is left to this scene is how wide a cell is and how far apart
    /// the two halves sit.
    pub fn compute(window: Vec2, n: usize, max_depth: f32) -> Self {
        let n = n.max(1);
        let canvas =
            crate::layout::Frame::of(window, crate::layout::Template::Figure).main;
        let cell = ((canvas.width() * 0.20) / n as f32).clamp(30.0, 54.0);
        let matrix_left = canvas.min.x + 40.0;
        let matrix_top = n as f32 * cell * 0.5 + 10.0;
        let block_w = GUTTER + n as f32 * cell + 64.0;
        let height = (canvas.height() - 40.0).min(470.0);
        let text = (cell * 0.42).clamp(10.0, 20.0);
        let value = ((cell - CELL_PAD)
            / crate::textgfx::width(VALUE_SHAPE, crate::textgfx::Face::Mono, 1.0))
        .min(text);
        Self {
            cell,
            text,
            value,
            matrix_left,
            matrix_top,
            n,
            left: matrix_left + block_w + 46.0,
            right: canvas.max.x - 80.0,
            top: height * 0.5,
            bottom: -height * 0.5,
            max_depth: max_depth.max(f32::EPSILON),
        }
    }

    /// Centre of value cell `(row, col)`, with `col < row`.
    pub fn matrix_cell(&self, row: usize, col: usize) -> Vec2 {
        Vec2::new(
            self.matrix_left + GUTTER + (col as f32 + 0.5) * self.cell,
            self.matrix_top - (row as f32 + 0.5) * self.cell,
        )
    }

    /// Centre of the row label of `row`.
    pub fn row_label(&self, row: usize) -> Vec2 {
        Vec2::new(
            self.matrix_left + GUTTER * 0.5,
            self.matrix_top - (row as f32 + 0.5) * self.cell,
        )
    }

    /// Centre of the row sum of `row`.
    pub fn row_sum(&self, row: usize) -> Vec2 {
        Vec2::new(
            self.matrix_left + GUTTER + self.n as f32 * self.cell + 26.0,
            self.matrix_top - (row as f32 + 0.5) * self.cell,
        )
    }

    /// Baseline every run on matrix row `row` sits on: its label, its values
    /// and its sum.
    ///
    /// The row label is the biggest thing on the row, so it sets the line; the
    /// smaller mono values land on that baseline instead of being centred on
    /// their own boxes. Centring each would leave the row's numbers a couple of
    /// pixels above its label, which reads as a wobbling table.
    pub fn row_baseline(&self, row: usize) -> f32 {
        let middle = self.matrix_top - (row as f32 + 0.5) * self.cell;
        crate::textgfx::baseline_of_middle(middle, crate::textgfx::Face::Ui, self.text)
    }

    /// Size of a leaf name: a touch smaller than the row labels.
    pub fn leaf_text(&self) -> f32 {
        self.text * 0.95
    }

    /// Header over the first distance column.
    pub fn head_distance(&self) -> Vec2 {
        Vec2::new(
            self.matrix_left + GUTTER + 0.5 * self.cell,
            self.matrix_top + 0.4 * self.cell,
        )
    }

    /// Baseline of the two column headers, which sit one size class below the
    /// row labels above the matrix.
    pub fn head_baseline(&self) -> f32 {
        crate::textgfx::baseline_of_middle(
            self.matrix_top + 0.4 * self.cell,
            Face::Ui,
            self.head_text(),
        )
    }

    /// Size of those headers: a touch below the row labels.
    pub fn head_text(&self) -> f32 {
        self.text * 0.8
    }

    /// Header over the row sums.
    pub fn head_sum(&self) -> Vec2 {
        Vec2::new(
            self.matrix_left + GUTTER + self.n as f32 * self.cell + 26.0,
            self.matrix_top + 0.4 * self.cell,
        )
    }

    /// y of the leaf in slot `slot`.
    pub fn leaf_y(&self, slot: usize, n: usize) -> f32 {
        if n <= 1 {
            return (self.top + self.bottom) * 0.5;
        }
        let t = slot as f32 / (n as f32 - 1.0);
        self.top + t * (self.bottom - self.top)
    }

    /// x of a node at `depth`.
    pub fn depth_x(&self, depth: f32) -> f32 {
        let t = (depth / self.max_depth).clamp(0.0, 1.0);
        self.left + t * (self.right - self.left)
    }

    /// Left edge of the phylogram once the matrix has stepped aside.
    pub fn alone_left(&self) -> f32 {
        self.matrix_left
    }

    /// Right edge of the phylogram once the matrix has stepped aside, kept a
    /// little inside the frame so the deepest label has room.
    pub fn alone_right(&self) -> f32 {
        self.right - 24.0
    }

    /// x of a node at `depth` when the tree has the whole width to itself.
    pub fn alone_x(&self, depth: f32) -> f32 {
        let t = (depth / self.max_depth).clamp(0.0, 1.0);
        self.alone_left() + t * (self.alone_right() - self.alone_left())
    }
}

/// Where the tree's mesh sits: under the labels, which are at z = 1.
const TREE_Z: f32 = 0.9;

/// A matrix value, a row label, a row sum, a header, or a leaf name.
#[derive(Component)]
pub enum Part {
    /// Distance `(row, col)` of the round being explained.
    Distance { row: usize, col: usize },
    /// Row label: a taxon name or a cluster size.
    Label { row: usize },
    /// Row sum beside the triangle.
    Sum { row: usize },
    /// Column header over the triangle; only there while the matrix is.
    Head,
    /// Leaf name at the end of its branch.
    Leaf { leaf: usize },
}

/// Which tick the tree mesh was built for.
///
/// The tree changes on every join, so it is rebuilt rather than edited; the
/// tick is what keeps a still frame from rebuilding the same mesh each frame.
#[derive(Component)]
pub struct Drawn {
    tick: usize,
}

/// Spawns the matrix text, the leaf names, and one empty mesh for the tree.
///
/// The tree itself is a single vertex-coloured mesh filled in by `sync`: it
/// changes shape on every tick, so the drawing is rebuilt and the entity is
/// not. `Gizmos` cannot do this job — it has no fill, no width, and no z.
fn render(ctx: &mut BuildCtx, trace: &NjTrace, layout: NjLayout) {
    let geometry = ctx.meshes.add(ink::mesh(&Figure::default()));
    let material = ctx.materials.add(ColorMaterial::from_color(Color::WHITE));
    ctx.commands.spawn((
        Mesh2d(geometry),
        MeshMaterial2d(material),
        Transform::from_xyz(0.0, 0.0, TREE_Z),
        Drawn { tick: usize::MAX },
        ViewMarker::Nj,
    ));

    for row in 0..layout.n {
        // One baseline for the whole row; every run on it is placed by that
        // line rather than by its own box, so sizes may differ without the row
        // tilting.
        let base = layout.row_baseline(row);
        for col in 0..row {
            let pos = layout.matrix_cell(row, col);
            Run::new("", Face::Mono, layout.value, theme::TEXT_SECONDARY).draw(
                ctx,
                Vec2::new(pos.x, base),
                Anchor::Center,
                (Part::Distance { row, col }, ViewMarker::Nj),
            );
        }
        let label = layout.row_label(row);
        Run::new("", Face::Ui, layout.text, theme::ACCENT).draw(
            ctx,
            Vec2::new(label.x, base),
            Anchor::Center,
            (Part::Label { row }, ViewMarker::Nj),
        );
        let sum = layout.row_sum(row);
        Run::new("", Face::Mono, layout.value, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(sum.x, base),
            Anchor::Center,
            (Part::Sum { row }, ViewMarker::Nj),
        );
    }

    for (pos, phrase) in [
        (layout.head_distance(), HEAD_D),
        (layout.head_sum(), HEAD_R),
    ] {
        Run::new(
            phrase.get(ctx.lang),
            Face::Ui,
            layout.head_text(),
            theme::TEXT_DIM,
        )
        .draw(
            ctx,
            Vec2::new(pos.x, layout.head_baseline()),
            Anchor::Center,
            (Part::Head, ViewMarker::Nj),
        );
    }

    for leaf in 0..trace.leaves.len() {
        let y = layout.leaf_y(leaf, trace.leaves.len());
        // Left edge at the tip, not the middle of the name: a five-character
        // accession centred on a point 16 px past the tip reaches back over the
        // branch.
        Run::new(
            &trace.leaves[leaf],
            Face::Ui,
            layout.leaf_text(),
            theme::TEXT_SECONDARY,
        )
        .draw(
            ctx,
            Vec2::new(0.0, tip_baseline(&layout, y)),
            Anchor::West,
            (Part::Leaf { leaf }, ViewMarker::Nj),
        );
    }
}

/// Baseline of a leaf name, centred on its slot.
fn tip_baseline(layout: &NjLayout, y: f32) -> f32 {
    crate::textgfx::baseline_of_middle(y, Face::Ui, layout.leaf_text())
}

/// Name of one side of a join: the taxon, or every taxon in the cluster.
fn side_name(trace: &NjTrace, node: usize, lang: Lang) -> String {
    if trace.nodes[node].leaf.is_some() {
        return cluster_label(trace, node);
    }
    let names: Vec<&str> = trace
        .descendants(node)
        .iter()
        .map(|leaf| trace.leaves[*leaf].as_str())
        .collect();
    let separator = match lang {
        Lang::Zh => "、",
        Lang::En => ", ",
    };
    names.join(separator)
}

/// Label for a cluster row: the taxon itself, or its first member plus an
/// ellipsis, which tells two same-sized clusters apart.
fn cluster_label(trace: &NjTrace, node: usize) -> String {
    match trace.nodes[node].leaf {
        Some(leaf) => trace.leaves[leaf].clone(),
        None => format!("{}…", trace.leaves[trace.descendants(node)[0]]),
    }
}

/// Repaints the matrix of the current round and draws the tree so far.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut drawn: Query<(&mut Mesh2d, &mut Drawn)>,
    mut parts: Query<(
        &Part,
        &mut Text2d,
        &mut TextColor,
        &mut Transform,
        &mut Visibility,
    )>,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let trace = &state.trace;
    let layout = state.layout;
    let tick = playback.tick();
    let joined = trace.joined_at(tick);
    let steps = trace.merge_count();
    let n = trace.leaves.len();

    // The matrix is the one that decided this round; once every join is done it
    // steps aside and leaves the tree alone on the screen.
    let round = if tick == 0 {
        Some(((0..n).collect::<Vec<_>>(), trace.initial.clone(), None))
    } else if tick <= steps {
        let step = &trace.steps[tick - 1];
        Some((
            step.active.clone(),
            step.matrix.clone(),
            Some((step.left, step.right)),
        ))
    } else {
        None
    };
    // With no matrix to stand beside, the tree spreads over the whole width
    // instead of hugging the right edge.
    let alone = round.is_none();
    let x_of = |depth: f32| {
        if alone {
            layout.alone_x(depth)
        } else {
            layout.depth_x(depth)
        }
    };

    // A leaf whose parent has not been drawn yet is still waiting for a join,
    // so it is shown as a bare label instead of an end of a branch.
    let visible = trace.visible_nodes(joined);
    let mut linked = vec![false; n];
    for node in n..visible {
        if let (Some(left), Some(right)) =
            (trace.nodes[node].left, trace.nodes[node].right)
        {
            for child in [left, right] {
                if child < n {
                    linked[child] = true;
                }
            }
        }
    }

    for (part, mut text, mut color, mut transform, mut visibility) in &mut parts {
        match *part {
            Part::Distance { row, col } => {
                let Some((active, matrix, pair)) = &round else {
                    *visibility = Visibility::Hidden;
                    continue;
                };
                let size = active.len();
                if row >= size || col >= row {
                    *visibility = Visibility::Hidden;
                    continue;
                }
                *visibility = Visibility::Visible;
                let value = matrix[row * size + col];
                let wanted = format!("{value:.3}");
                if text.0 != wanted {
                    text.0 = wanted;
                }
                let on_pair = pair.is_some_and(|(left, right)| {
                    let left = active.iter().position(|node| *node == left);
                    let right = active.iter().position(|node| *node == right);
                    matches!((left, right), (Some(l), Some(r)) if
                        (row == l && col == r) || (row == r && col == l))
                });
                color.0 = if on_pair {
                    theme::WARM
                } else {
                    theme::TEXT_SECONDARY
                };
                let pos = layout.matrix_cell(row, col);
                crate::textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(pos.x, layout.row_baseline(row)),
                    Anchor::Center,
                    layout.value,
                );
            }
            Part::Label { row } => {
                let Some((active, _, _)) = &round else {
                    *visibility = Visibility::Hidden;
                    continue;
                };
                if row >= active.len() {
                    *visibility = Visibility::Hidden;
                    continue;
                }
                *visibility = Visibility::Visible;
                let node = active[row];
                let wanted = cluster_label(trace, node);
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = if trace.nodes[node].leaf.is_some() {
                    theme::ACCENT
                } else {
                    theme::WARM
                };
                let pos = layout.row_label(row);
                crate::textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    Vec2::new(pos.x, layout.row_baseline(row)),
                    Anchor::Center,
                    layout.text,
                );
            }
            Part::Sum { row } => {
                let Some((active, matrix, _)) = &round else {
                    *visibility = Visibility::Hidden;
                    continue;
                };
                let size = active.len();
                if row >= size {
                    *visibility = Visibility::Hidden;
                    continue;
                }
                *visibility = Visibility::Visible;
                let sum: f32 = (0..size)
                    .filter(|col| *col != row)
                    .map(|col| matrix[row * size + col])
                    .sum();
                let wanted = format!("{sum:.3}");
                if text.0 != wanted {
                    text.0 = wanted;
                }
                let pos = layout.row_sum(row);
                crate::textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(pos.x, layout.row_baseline(row)),
                    Anchor::Center,
                    layout.value,
                );
            }
            Part::Head => {
                *visibility = if round.is_some() {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
            }
            Part::Leaf { leaf } => {
                color.0 = if linked[leaf] {
                    theme::TEXT_SECONDARY
                } else {
                    theme::TEXT_DIM
                };
                let x = x_of(trace.nodes[leaf].depth) + 16.0;
                let y = layout.leaf_y(leaf, n);
                crate::textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    Vec2::new(x, tip_baseline(&layout, y)),
                    Anchor::West,
                    layout.leaf_text(),
                );
            }
        }
    }

    // Node positions: leaves on their slots, joins midway between their two
    // children. The arena puts every parent after its children, so one forward
    // pass is enough.
    let mut y = vec![0.0f32; trace.nodes.len()];
    for (leaf, slot) in y.iter_mut().take(n).enumerate() {
        *slot = layout.leaf_y(leaf, n);
    }
    for node in n..visible {
        if let (Some(left), Some(right)) =
            (trace.nodes[node].left, trace.nodes[node].right)
        {
            y[node] = (y[left] + y[right]) * 0.5;
        }
    }

    // Branches and tips, as one figure. A join is warm while it is the thing
    // being explained, dim once it is history.
    let mut figure = Figure::default();
    for node in 0..visible {
        let (Some(left), Some(right)) =
            (trace.nodes[node].left, trace.nodes[node].right)
        else {
            continue;
        };
        let x = x_of(trace.nodes[node].depth);
        let current = tick >= 1 && tick <= steps && trace.steps[tick - 1].node == node;
        let style = if current {
            ink::stroke(theme::WARM, 1.8)
        } else {
            ink::stroke(theme::TEXT_DIM, 1.4)
        };
        figure.items.push(Item::Line {
            pts: vec![P::new(x, y[left]), P::new(x, y[right])],
            closed: false,
            style,
        });
        for child in [left, right] {
            figure.items.push(Item::Line {
                pts: vec![
                    P::new(x, y[child]),
                    P::new(x_of(trace.nodes[child].depth), y[child]),
                ],
                closed: false,
                style,
            });
        }
    }
    // Tip dots make the unequal leaf depths easy to compare; a leaf still
    // waiting for its join gets a faint one.
    for leaf in 0..n {
        let colour = if linked[leaf] {
            theme::ACCENT
        } else {
            theme::TEXT_DIM
        };
        figure.items.push(Item::Circle {
            center: P::new(x_of(trace.nodes[leaf].depth), y[leaf]),
            r: 2.5,
            style: ink::fill(colour),
        });
    }

    // One mesh for the whole tree, rebuilt only when the picture moves.
    if let Some((mut mesh, mut marker)) = drawn.iter_mut().next()
        && marker.tick != tick
    {
        ink::repaint(&mut meshes, &mut mesh.0, &figure);
        marker.tick = tick;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_fits_inside_its_cell() {
        // The reason `value` is not `text`: at the label's size a five
        // character value is wider than the cell, and the next one's digits
        // land on top of it (`0.125` over `0.275`).
        for (n, max_depth) in [(4, 0.9), (6, 0.9), (2, 0.4)] {
            let layout = NjLayout::compute(Vec2::new(1600.0, 900.0), n, max_depth);
            let widest = crate::textgfx::width(
                VALUE_SHAPE,
                crate::textgfx::Face::Mono,
                layout.value,
            );
            assert!(
                widest <= layout.cell - CELL_PAD + 1e-3,
                "n={n}: {widest} in {}",
                layout.cell
            );
            // And the numbers are not shrunk to nothing to get there.
            assert!(layout.value >= 10.0, "n={n}: {}", layout.value);
        }
    }

    #[test]
    fn every_example_writes_five_character_values() {
        // `VALUE_SHAPE` is the budget the cell was sized against; a longer
        // number would silently overflow it again.
        for entry in EXAMPLES {
            for model in [DistanceModel::P, DistanceModel::JukesCantor] {
                let trace = entry.trace(model);
                for step in &trace.steps {
                    for value in &step.matrix {
                        let text = format!("{value:.3}");
                        assert_eq!(text.chars().count(), 5, "{text} in {}", entry.id);
                    }
                }
            }
        }
    }

    #[test]
    fn a_row_puts_its_label_and_its_values_on_one_line() {
        let layout = NjLayout::compute(Vec2::new(1600.0, 900.0), 4, 0.9);
        let kit = crate::textgfx::Face::Ui;
        let base = layout.row_baseline(2);
        // The label's own box centre is where the row sits; its baseline is
        // therefore the row's line, and the value is placed against that.
        let label_middle = layout.row_label(2).y;
        assert!((base - label_middle + 0.4 * layout.text).abs() < 1e-3);
        assert!(
            (base - crate::textgfx::baseline_of_middle(label_middle, kit, layout.text))
                .abs()
                < 1e-3
        );
        // A smaller value on that baseline has its middle *below* the row's.
        let value_middle = base + (0.935 - 0.265) * 0.5 * layout.value;
        assert!(value_middle < label_middle, "{value_middle} {label_middle}");
        // How far below: the two half-heights differ, which is exactly what
        // centring each box on its own would have hidden.
        assert!((label_middle - value_middle - 2.6).abs() < 0.6);
    }

    #[test]
    fn the_triangle_and_the_tree_do_not_overlap() {
        let window = Vec2::new(1600.0, 900.0);
        let layout = NjLayout::compute(window, 6, 0.9);
        let matrix_right = layout.row_sum(0).x + layout.cell;
        assert!(matrix_right < layout.left, "{window:?}");
        assert!(layout.right < window.x * 0.5);
        assert!(layout.top < window.y * 0.5);
        assert!(layout.bottom > -window.y * 0.5);
    }

    #[test]
    fn depth_maps_left_to_right() {
        let layout = NjLayout::compute(Vec2::new(1600.0, 900.0), 4, 0.5);
        assert!((layout.depth_x(0.0) - layout.left).abs() < 1e-3);
        assert!((layout.depth_x(0.5) - layout.right).abs() < 1e-3);
        assert!(layout.depth_x(0.25) < layout.depth_x(0.4));
        // Out-of-range depths clamp instead of drawing outside the panel.
        assert!((layout.depth_x(9.0) - layout.right).abs() < 1e-3);
    }

    #[test]
    fn rows_go_down_and_columns_go_right() {
        let layout = NjLayout::compute(Vec2::new(1600.0, 900.0), 4, 0.5);
        assert!(layout.matrix_cell(1, 0).y < layout.matrix_cell(0, 0).y);
        assert!(layout.matrix_cell(2, 1).x > layout.matrix_cell(2, 0).x);
        assert!(layout.row_label(0).x < layout.matrix_cell(0, 0).x);
        assert!(layout.row_sum(0).x > layout.matrix_cell(3, 2).x);
    }

    #[test]
    fn the_tree_widens_when_the_matrix_leaves() {
        let layout = NjLayout::compute(Vec2::new(1600.0, 900.0), 4, 0.2);
        // Once the matrix is gone the tree starts further left and covers more
        // width than it did beside the triangle, and the deepest label still
        // has room inside the frame.
        assert!(layout.alone_x(0.0) < layout.depth_x(0.0));
        assert!(layout.alone_right() - layout.alone_left() > layout.right - layout.left);
        assert!(layout.alone_x(0.0) > -800.0);
        assert!(layout.alone_x(0.2) + 16.0 < 800.0);
    }

    #[test]
    fn two_clusters_of_the_same_size_are_named_differently() {
        let entry = helixplay_core::nj::example("nj-strains").expect("built-in example");
        let trace = entry.trace(DistanceModel::P);
        let first = trace.steps[0].node;
        let second = trace.steps[1].node;
        assert_eq!(cluster_label(&trace, first), "st-03…");
        assert_eq!(cluster_label(&trace, second), "st-05…");
    }

    #[test]
    fn the_panel_reports_the_join_and_its_limbs() {
        let demo = Demo::new(&Options {
            scene: Some("nj".to_owned()),
            ..Default::default()
        });
        let first = demo.stats(0, Lang::En);
        assert!(
            first[0].starts_with("p-distance · merge 0/"),
            "{}",
            first[0]
        );
        assert!(first[1].ends_with('—'), "{}", first[1]);

        let second = demo.stats(1, Lang::En);
        assert!(second[1].starts_with("smallest Q "), "{}", second[1]);
        assert!(second[2].starts_with("limbs "), "{}", second[2]);
    }

    #[test]
    fn the_caption_asks_then_names_each_join() {
        let demo = Demo::new(&Options {
            scene: Some("nj".to_owned()),
            ..Default::default()
        });
        assert!(demo.narration(0, Lang::Zh).contains('？'));
        assert!(demo.narration(1, Lang::Zh).contains("合并"));
        let last = demo.narration(demo.timeline_len() - 1, Lang::Zh);
        assert!(last.contains("叶子"), "{last}");
    }
}
