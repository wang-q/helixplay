//! The taxonomy tree: one name's lineage, then the tree a few names share.
//!
//! The drawing is a left-to-right tree whose horizontal axis is the number of
//! ranks between a node and the root. The first act walks one lineage up that
//! axis one node at a time; the second lets the other lineages meet it; the
//! third cuts across one rank; the fourth removes every one-child chain, which
//! is why the picture on a poster has nothing left but forks and leaves.

use bevy::mesh::{Mesh, Mesh2d};
use bevy::prelude::*;
use bevy::sprite_render::{ColorMaterial, MeshMaterial2d};
use helixlang::{Anchor, Figure, Item, P};
use helixplay_core::taxonomy::{EXAMPLES, Trace};

use crate::cli::Options;
use crate::ink;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::playback::Playback;
use crate::scene::{
    BuildCtx, Category, Demo, Driver, Knob, Meta, Phase, Scene, ViewMarker,
};
use crate::textgfx::{Face, Run};
use crate::theme;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Taxonomy,
    name: Phrase::new("分类树", "Taxonomy tree"),
    subtitle: Phrase::new("分类树 · 一条线到一棵树", "Taxonomy · one path, one tree"),
    tagline: Phrase::new(
        "树先在那里：往上走，再让它长出来",
        "The tree comes first: climb it, then let it grow",
    ),
    template: crate::layout::Template::Figure,
    category: Category::Phylogeny,
    aliases: &["taxonomy", "taxon", "lineage", "lca"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3, HANDOUT_4],
};

/// Row label: nodes on screen over nodes this example keeps.
const NODES: Phrase = Phrase::new("节点", "nodes");
/// Row label: depth of the node being explained.
const DEPTH: Phrase = Phrase::new("深", "depth");
/// Row label: lineages fully on screen.
const PATHS: Phrase = Phrase::new("支路", "paths");
/// Row label: chains removed so far.
const PRUNED: Phrase = Phrase::new("收掉", "pruned");
/// Unit the climbing hairline counts in.
const LEVELS: Phrase = Phrase::new("格", "levels");

/// Type sizes. The spawn and the repaint both read them, because `place` has to
/// measure the string in the size it was set in.
const NAME_SIZE: f32 = 12.5;
const RANK_SIZE: f32 = 10.5;
const LEAF_SIZE: f32 = 13.0;
const CAPTION_SIZE: f32 = 11.0;

const HANDOUT_1: Phrase = Phrase::new(
    "检索得到两百条同源蛋白后，第一件事是看它们分布在哪些物种上；给出该属的全部基因组，同样是在这棵树上过滤。树已经存在，难点在读取。",
    "After a search returns two hundred homologues, the first question is which species they come from; asking for every genome in a genus is a filter on the same tree. The tree exists already, and reading it is the hard part.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "界、门、纲、目、科、属、种并非七层等距的层级。一条世系由根到种可走十六步，其中大半是进化支或未定级；同一等级的节点深度可以相差十七层。",
    "Kingdom, phylum, class, order, family, genus, species is not seven evenly spaced shelves. One line of descent from root to species can take sixteen steps, most of them unranked clades, and nodes of the same rank can sit seventeen levels apart.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "文献中的树都经过剪裁：只保留若干条通向叶节点的路径，再合并只有一个子节点的节点。因此几个物种的树只剩几个分叉，那不是完整分类，而是一次查询的结果。",
    "Published trees are pruned: a few paths to leaves are kept and nodes with a single child are collapsed. A tree of a few species is therefore a few forks, which is the result of one query, not the whole classification.",
);
const HANDOUT_4: Phrase = Phrase::new(
    "按 → 逐格上行，可数出由叶到根经过的节点数，并确定六种生物的最近共同祖先所在的位置；末步横向切一刀即为一次查询。",
    "Step up with → to count the nodes from leaf to root and to locate the most recent common ancestor of the six organisms; the cut across the tree at the end is one query.",
);

/// The question, asked before the first step up.
const OPENING: Phrase = Phrase::new(
    "一棵有几百万个名字的树，怎么从一个物种走到它的祖先？",
    "A tree with millions of names: how does one walk from a species to its ancestors?",
);

/// Taxonomy state.
pub struct State {
    index: usize,
    trace: Trace,
    layout: TaxLayout,
    revision: u64,
}

impl State {
    /// Builds the first example.
    pub fn new(_options: &Options) -> Self {
        let trace = Trace::build(&EXAMPLES[0]);
        let window = Vec2::new(1600.0, 900.0);
        let layout =
            TaxLayout::compute(&Frame::of(window, Template::Figure), leaf_room(&trace));
        Self {
            index: 0,
            trace,
            layout,
            revision: 0,
        }
    }

    /// Current example.
    fn example(&self) -> &'static helixplay_core::taxonomy::TaxExample {
        &EXAMPLES[self.index]
    }

    /// Rebuilds the trace after the example changed.
    fn rebuild(&mut self) {
        self.trace = Trace::build(self.example());
        self.revision += 1;
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Taxonomy
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn phase(&self, tick: usize) -> Phase {
        if tick <= self.trace.climb_len() {
            Phase::Climb
        } else if tick <= self.trace.join_end() {
            Phase::Join
        } else if tick <= self.trace.cut_end() {
            Phase::Rank
        } else {
            Phase::Prune
        }
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let trace = &self.trace;
        let screen = trace.on_screen_at(tick);
        let current = trace.focus_at(tick).map(|id| {
            let node = trace.node(id);
            format!(
                "{} · {} {}",
                node.rank,
                DEPTH.get(lang),
                screen.depth[id].unwrap_or(0)
            )
        });
        vec![
            format!(
                "{} {}/{}",
                NODES.get(lang),
                screen.count(),
                trace.kept_count()
            ),
            current.unwrap_or_else(|| format!("{} —", DEPTH.get(lang))),
            format!(
                "{} {}/{}",
                PATHS.get(lang),
                trace.paths_at(tick),
                trace.leaves().len()
            ),
            format!(
                "{} {}/{}",
                PRUNED.get(lang),
                trace.pruned_at(tick),
                trace.chains().len()
            ),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let trace = &self.trace;
        if tick == 0 {
            return OPENING.get(lang).to_owned();
        }
        if tick > trace.prune_end() {
            return match lang {
                Lang::Zh => format!(
                    "{} 步走到根；收掉 {} 段之后，树上只剩分叉点和叶子",
                    trace.climb_len(),
                    trace.chains().len()
                ),
                Lang::En => format!(
                    "{} steps to the root; after {} chains come out, only forks and leaves are left",
                    trace.climb_len(),
                    trace.chains().len()
                ),
            };
        }
        if tick <= trace.climb_len() {
            let id = trace.focus_at(tick).expect("a climb tick has a node");
            let node = trace.node(id);
            let left = trace.climb_len() - tick;
            return match lang {
                Lang::Zh => {
                    if left == 0 {
                        format!("第 {} 格：{}（{}）——到根了", tick, node.name, node.rank)
                    } else {
                        format!(
                            "第 {} 格：{}（{}），再往上 {} 格才到根",
                            tick, node.name, node.rank, left
                        )
                    }
                }
                Lang::En => {
                    if left == 0 {
                        format!(
                            "step {tick}: {} ({}) — this is the root",
                            node.name, node.rank
                        )
                    } else {
                        format!(
                            "step {tick}: {} ({}) — {left} more to the root",
                            node.name, node.rank
                        )
                    }
                }
            };
        }
        if let Some((rank, nodes)) = trace.cut_at(tick) {
            let spread = nodes
                .last()
                .zip(nodes.first())
                .map(|(last, first)| last.1 - first.1)
                .unwrap_or(0);
            let names = join_names(trace, &nodes, lang);
            let depths = nodes
                .iter()
                .map(|(_, depth)| depth.to_string())
                .collect::<Vec<_>>()
                .join(if lang == Lang::Zh { "、" } else { ", " });
            return match lang {
                Lang::Zh => match nodes.len() {
                    0 => format!("这个叶集里没有 {rank}"),
                    1 => format!("{} 只剩一个：{}，在第 {} 格", rank, names, depths),
                    _ => format!(
                        "{} {} 个：{}，分别在第 {} 格——同一个等级，深度差 {} 格",
                        rank,
                        nodes.len(),
                        names,
                        depths,
                        spread
                    ),
                },
                Lang::En => match nodes.len() {
                    0 => format!("no {rank} in this leaf set"),
                    1 => format!("just one {rank} left: {names}, at depth {depths}"),
                    _ => format!(
                        "{} nodes of rank {rank}: {names}, at depths {depths} — same rank, {spread} levels apart",
                        nodes.len()
                    ),
                },
            };
        }
        if tick > trace.cut_end() {
            let chain = &trace.chains()[trace.pruned_at(tick) - 1];
            let first = trace.node(chain[0]).name;
            let last = trace
                .node(*chain.last().expect("a chain is not empty"))
                .name;
            return match lang {
                Lang::Zh => {
                    if chain.len() == 1 {
                        format!("收掉 {}：它只有一个孩子，画不成分叉", first)
                    } else {
                        format!(
                            "收掉 {} 到 {} 这 {} 级：每级只有一个孩子，画在纸上是一条线",
                            first,
                            last,
                            chain.len()
                        )
                    }
                }
                Lang::En => {
                    if chain.len() == 1 {
                        format!("drop {first}: one child, so it cannot be a fork")
                    } else {
                        format!(
                            "drop {} levels from {first} to {last}: one child each, so the drawing shows one line",
                            chain.len()
                        )
                    }
                }
            };
        }
        if tick <= trace.join_end() {
            let join = &trace.joins()[tick - trace.climb_len() - 1];
            let leaf = trace.node(join.leaf).name;
            let merge = trace.node(join.merge).name;
            let depth = trace.on_screen_at(tick).depth[join.merge].unwrap_or(0);
            return match lang {
                Lang::Zh => format!(
                    "{} 在 {} 汇入：那是它和 {} 的共同祖先（第 {} 格）",
                    leaf,
                    merge,
                    trace.node(trace.focus()).name,
                    depth
                ),
                Lang::En => format!(
                    "{leaf} meets the tree at {merge} — the common ancestor with {} (depth {depth})",
                    trace.node(trace.focus()).name
                ),
            };
        }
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

    fn knobs(&self, _lang: Lang) -> Vec<Knob> {
        Vec::new()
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
        self.layout = TaxLayout::compute(
            &Frame::of(ctx.window, Template::Figure),
            leaf_room(&self.trace),
        );
        render(ctx, &self.trace);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Names of the nodes in `nodes`, joined for the caption.
fn join_names(trace: &Trace, nodes: &[(usize, usize)], lang: Lang) -> String {
    let separator = if lang == Lang::Zh { "、" } else { ", " };
    nodes
        .iter()
        .map(|(id, _)| trace.node(*id).name)
        .collect::<Vec<_>>()
        .join(separator)
}

// ---------------------------------------------------------------------------
// Geometry
// ---------------------------------------------------------------------------

/// Layer of the tree mesh: under the labels (z = 1), over the background.
const TREE_Z: f32 = 0.9;

/// Width the longest leaf name needs to the right of its own node.
///
/// Measured, not guessed: a species name is the one string on this screen that
/// can be longer than its column, and the gap a ringed leaf gets is the floor.
fn leaf_room(trace: &Trace) -> f32 {
    let widest = trace
        .leaves()
        .iter()
        .map(|id| crate::textgfx::width(trace.node(*id).name, Face::Ui, LEAF_SIZE))
        .fold(0.0, f32::max);
    widest + 34.0
}

/// Baseline of a line given by the middle of its box.
fn line(at: Vec2, size: f32) -> Vec2 {
    Vec2::new(
        at.x,
        crate::textgfx::baseline_of_middle(at.y, Face::Ui, size),
    )
}

/// Room on the left for the root, on the right for the leaf names.
#[derive(Clone, Copy, Debug)]
pub struct TaxLayout {
    /// x of the root.
    pub left: f32,
    /// x of the deepest node.
    pub right: f32,
    /// y of the first leaf.
    pub top: f32,
    /// y of the last leaf.
    pub bottom: f32,
}

impl Default for TaxLayout {
    fn default() -> Self {
        Self::compute(
            &Frame::of(Vec2::new(1600.0, 900.0), Template::Figure),
            150.0,
        )
    }
}

impl TaxLayout {
    /// Fits the tree on the canvas.
    ///
    /// Nothing is written under the picture on this screen — the closing line is
    /// the narration — so the tree takes the canvas rather than the stage, and
    /// `room` is what the longest leaf name needs to the right of its own node.
    /// The top stops short of the title block by the height of the two labels
    /// that hang above a fork; the bottom by the bracket the last act draws.
    pub fn compute(frame: &Frame, room: f32) -> Self {
        let canvas = frame.main;
        Self {
            left: frame.left(),
            right: (canvas.max.x - room).max(frame.left() + 240.0),
            top: canvas.max.y - 56.0,
            bottom: canvas.min.y + 52.0,
        }
    }

    /// x of a node `depth` levels from the root, when `columns` levels are the
    /// most any node sits from it. Hiding chains shrinks `columns`, which is
    /// why the tree spreads out as the third act runs.
    pub fn x(&self, depth: usize, columns: usize) -> f32 {
        if columns == 0 {
            return self.left;
        }
        let t = depth as f32 / columns as f32;
        self.left + t * (self.right - self.left)
    }

    /// y of the leaf in `slot` of `count`.
    pub fn leaf_y(&self, slot: usize, count: usize) -> f32 {
        if count <= 1 {
            return (self.top + self.bottom) * 0.5;
        }
        let t = slot as f32 / (count - 1) as f32;
        self.top + t * (self.bottom - self.top)
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// A fork's name, a fork's rank, a leaf name, or one of the two captions under
/// a measuring line.
#[derive(Component)]
pub enum Part {
    /// Name above a fork.
    Name { node: usize },
    /// Rank under the name, which is the label the whole scene is about.
    RankLabel { node: usize },
    /// Leaf name at the end of its branch.
    Leaf { node: usize },
    /// `0` counts the steps left in the climb, `1` names the rank cut.
    Caption { slot: usize },
}

/// The one mesh the whole tree is drawn into.
///
/// The tick it was last drawn for is the dirty flag: the picture only changes
/// when the clock does, and rebuilding a ~60-quad mesh every frame for a still
/// image would be work with nothing to show for it.
#[derive(Component)]
pub struct Drawn {
    tick: usize,
}

/// Spawns the text; positions and visibility are settled every frame by `sync`.
///
/// Every node gets a name and a rank, because the one being explained is not
/// always a fork: the climb frontier is a plain node of the chain.
fn render(ctx: &mut BuildCtx, trace: &Trace) {
    // The tree itself: one empty mesh that `sync` fills on the first frame.
    // Everything drawn here sits below the labels, which live at z = 1.
    let geometry = ctx.meshes.add(ink::mesh(&Figure::default()));
    let material = ctx.materials.add(ColorMaterial::from_color(Color::WHITE));
    ctx.commands.spawn((
        Mesh2d(geometry),
        MeshMaterial2d(material),
        Transform::from_xyz(0.0, 0.0, TREE_Z),
        Drawn { tick: usize::MAX },
        ViewMarker::Taxonomy,
    ));

    for id in 0..trace.node_count() {
        Run::new("", Face::Ui, NAME_SIZE, theme::TEXT_SECONDARY).draw(
            ctx,
            Vec2::ZERO,
            Anchor::Center,
            (Part::Name { node: id }, ViewMarker::Taxonomy),
        );
        Run::new("", Face::Ui, RANK_SIZE, theme::TEXT_DIM).draw(
            ctx,
            Vec2::ZERO,
            Anchor::Center,
            (Part::RankLabel { node: id }, ViewMarker::Taxonomy),
        );
    }
    for leaf in trace.leaves() {
        Run::new("", Face::Ui, LEAF_SIZE, theme::TEXT_SECONDARY).draw(
            ctx,
            Vec2::ZERO,
            Anchor::West,
            (Part::Leaf { node: *leaf }, ViewMarker::Taxonomy),
        );
    }
    for slot in 0..2 {
        Run::new("", Face::Ui, CAPTION_SIZE, theme::TEXT_DIM).draw(
            ctx,
            Vec2::ZERO,
            Anchor::Center,
            (Part::Caption { slot }, ViewMarker::Taxonomy),
        );
    }
}

/// Repaints the tree for the current tick.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<crate::loc::Loc>,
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
    let screen = trace.on_screen_at(tick);
    let count = trace.node_count();
    let columns = screen.max_depth().max(1);

    // Children as the drawing sees them: the nearest ancestor still on screen,
    // so a collapsed chain leaves one long edge instead of a gap.
    let mut kids: Vec<Vec<usize>> = vec![Vec::new(); count];
    for (id, parent) in screen.parent.iter().enumerate() {
        if screen.visible[id]
            && let Some(parent) = parent
        {
            kids[*parent].push(id);
        }
    }

    // Leaves sit in their slots; a fork sits midway between its children. The
    // sample is stored parents-first, so one reverse pass is enough.
    let mut y = vec![0.0f32; count];
    for (slot, leaf) in trace.leaves().iter().enumerate() {
        y[*leaf] = layout.leaf_y(slot, trace.leaves().len());
    }
    for id in (0..count).rev() {
        if !screen.visible[id] || kids[id].is_empty() {
            continue;
        }
        let sum: f32 = kids[id].iter().map(|child| y[*child]).sum();
        y[id] = sum / kids[id].len() as f32;
    }

    let x_of = |id: usize| layout.x(screen.depth[id].unwrap_or(0), columns);
    let focus = trace.focus_at(tick);
    // The lineage being climbed ends at this leaf; the hairline runs from the
    // frontier down to it and counts the steps already taken.
    let climb_leaf = *trace.climb().last().expect("the climb ends at a leaf");
    // The chain that came out on this tick: its surviving edge is drawn warm so
    // the reader sees what replaced it. The chain itself is hidden, so the edge
    // starts at the nearest ancestor that is still there. The closing tick has
    // nothing new to report, so the warmth goes out with the last chain.
    let collapsed_edge = (tick > trace.cut_end() && tick <= trace.prune_end())
        .then(|| trace.pruned_at(tick).checked_sub(1))
        .flatten()
        .and_then(|index| trace.chains().get(index))
        .and_then(|chain| {
            let mut current = trace.node(chain[0]).parent;
            while let Some(candidate) = current {
                if screen.visible[candidate] {
                    return Some(candidate);
                }
                current = trace.node(candidate).parent;
            }
            None
        });

    let cut = trace.cut_at(tick);
    let cut_nodes = cut
        .as_ref()
        .map(|(_, nodes)| nodes.as_slice())
        .unwrap_or(&[]);
    let ringed = |id: usize| cut_nodes.iter().any(|(node, _)| *node == id);

    // Names sit on forks and on the node being explained; a leaf carries its
    // own label, so naming it here would print it twice. Everything else is a
    // step of a chain the last act takes away, and stays a bare dot until then.
    let labelled = |node: usize| {
        kids[node].len() >= 2
            || node == 0
            || (Some(node) == focus && !kids[node].is_empty())
    };

    for (part, mut text, mut color, mut transform, mut visibility) in &mut parts {
        match *part {
            Part::Name { node } => {
                let shown = screen.visible[node] && labelled(node);
                *visibility = if shown {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
                if !shown {
                    continue;
                }
                let name = trace.node(node).name;
                if text.0 != name {
                    text.0 = name.to_owned();
                }
                color.0 = if Some(node) == focus {
                    theme::WARM
                } else {
                    theme::TEXT_SECONDARY
                };
                let at = Vec2::new(x_of(node), y[node] + 26.0);
                crate::textgfx::place(
                    &mut transform,
                    name,
                    Face::Ui,
                    line(at, NAME_SIZE),
                    Anchor::Center,
                    NAME_SIZE,
                );
            }
            Part::RankLabel { node } => {
                let shown = screen.visible[node] && labelled(node);
                *visibility = if shown {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
                if !shown {
                    continue;
                }
                let rank = trace.node(node).rank;
                if text.0 != rank {
                    text.0 = rank.to_owned();
                }
                color.0 = theme::TEXT_DIM;
                let at = Vec2::new(x_of(node), y[node] + 13.0);
                crate::textgfx::place(
                    &mut transform,
                    rank,
                    Face::Ui,
                    line(at, RANK_SIZE),
                    Anchor::Center,
                    RANK_SIZE,
                );
            }
            Part::Leaf { node } => {
                *visibility = if screen.visible[node] {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
                let name = trace.node(node).name;
                if text.0 != name {
                    text.0 = name.to_owned();
                }
                color.0 = if Some(node) == focus {
                    theme::WARM
                } else {
                    theme::TEXT_SECONDARY
                };
                // A ringed leaf keeps its name clear of the ring; the name is
                // left-anchored, so the offset is where the text starts.
                let gap = if ringed(node) { 26.0 } else { 14.0 };
                let at = Vec2::new(x_of(node) + gap, y[node]);
                crate::textgfx::place(
                    &mut transform,
                    name,
                    Face::Ui,
                    line(at, LEAF_SIZE),
                    Anchor::West,
                    LEAF_SIZE,
                );
            }
            Part::Caption { slot } => {
                let shown = if slot == 0 {
                    (1..=trace.climb_len()).contains(&tick)
                } else {
                    cut.is_some()
                };
                *visibility = if shown {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
                if !shown {
                    continue;
                }
                if slot == 0 {
                    let Some(node) = focus else { continue };
                    let depth = screen.depth[node].unwrap_or(0);
                    let wanted = format!(
                        "{depth} / {} {}",
                        trace.climb_len(),
                        LEVELS.get(loc.lang)
                    );
                    if text.0 != wanted {
                        text.0 = wanted.clone();
                    }
                    color.0 = theme::TEXT_DIM;
                    let at =
                        Vec2::new((x_of(node) + x_of(climb_leaf)) * 0.5, y[node] - 40.0);
                    crate::textgfx::place(
                        &mut transform,
                        &wanted,
                        Face::Ui,
                        line(at, CAPTION_SIZE),
                        Anchor::Center,
                        CAPTION_SIZE,
                    );
                } else {
                    let Some((rank, nodes)) = &cut else { continue };
                    if nodes.is_empty() {
                        *visibility = Visibility::Hidden;
                        continue;
                    }
                    let first = nodes[0].0;
                    let last = nodes[nodes.len() - 1].0;
                    let low = nodes[0].1;
                    let high = nodes[nodes.len() - 1].1;
                    let wanted = match loc.lang {
                        Lang::Zh => {
                            format!(
                                "{} {} 个 · 第 {}–{} 格",
                                rank,
                                nodes.len(),
                                low,
                                high
                            )
                        }
                        Lang::En => {
                            format!("{rank} ×{} · depth {low}–{high}", nodes.len())
                        }
                    };
                    if text.0 != wanted {
                        text.0 = wanted.clone();
                    }
                    color.0 = theme::WARM;
                    let at = Vec2::new(
                        (x_of(first) + x_of(last)) * 0.5,
                        layout.bottom - 34.0,
                    );
                    crate::textgfx::place(
                        &mut transform,
                        &wanted,
                        Face::Ui,
                        line(at, CAPTION_SIZE),
                        Anchor::Center,
                        CAPTION_SIZE,
                    );
                }
            }
        }
    }

    // Edges: a vertical bar at the parent spanning its children, then one
    // horizontal line per child. Every piece of the tree goes into one figure,
    // so the whole drawing is a single mesh and a single draw call.
    let mut figure = Figure::default();
    for (parent, children) in kids.iter().enumerate() {
        if children.is_empty() {
            continue;
        }
        let x = x_of(parent);
        let warm = collapsed_edge == Some(parent);
        let style = if warm {
            ink::stroke(theme::WARM, 1.8)
        } else {
            ink::stroke(theme::TEXT_DIM, 1.4)
        };
        let low = children
            .iter()
            .map(|child| y[*child])
            .fold(f32::INFINITY, f32::min);
        let high = children
            .iter()
            .map(|child| y[*child])
            .fold(f32::NEG_INFINITY, f32::max);
        if children.len() > 1 {
            figure.items.push(Item::Line {
                pts: vec![P::new(x, low), P::new(x, high)],
                closed: false,
                style,
            });
        }
        for child in children {
            figure.items.push(Item::Line {
                pts: vec![P::new(x, y[*child]), P::new(x_of(*child), y[*child])],
                closed: false,
                style,
            });
        }
    }

    // Dots: a fork or a leaf, with the node being explained larger.
    for id in 0..count {
        if !screen.visible[id] {
            continue;
        }
        let colour = if Some(id) == focus {
            theme::ACCENT
        } else if kids[id].is_empty() {
            theme::TEXT_SECONDARY
        } else {
            theme::TEXT_DIM
        };
        let radius = if Some(id) == focus { 5.0 } else { 3.0 };
        figure.items.push(Item::Circle {
            center: P::new(x_of(id), y[id]),
            r: radius,
            style: ink::fill(colour),
        });
    }

    // The cut: ring every node of that rank and bracket the depths they span,
    // because the point is that one rank is not one row.
    if let Some((_, nodes)) = &cut
        && let (Some((first, _)), Some((last, _))) = (nodes.first(), nodes.last())
    {
        for (id, _) in nodes {
            figure.items.push(Item::Circle {
                center: P::new(x_of(*id), y[*id]),
                r: 9.0,
                style: ink::stroke(theme::WARM, 1.2),
            });
        }
        let y_cut = layout.bottom - 16.0;
        figure.items.push(Item::Line {
            pts: vec![P::new(x_of(*first), y_cut), P::new(x_of(*last), y_cut)],
            closed: false,
            style: ink::stroke(theme::WARM, 1.2),
        });
        for (id, _) in nodes {
            figure.items.push(Item::Line {
                pts: vec![
                    P::new(x_of(*id), y_cut - 5.0),
                    P::new(x_of(*id), y_cut + 5.0),
                ],
                closed: false,
                style: ink::stroke(theme::WARM, 1.2),
            });
        }
    }

    // While climbing, a hairline under the lineage counts the steps taken.
    if tick >= 1
        && tick <= trace.climb_len()
        && let Some(focus) = focus
    {
        let y_line = y[focus] - 26.0;
        figure.items.push(Item::Line {
            pts: vec![
                P::new(x_of(focus), y_line),
                P::new(x_of(climb_leaf), y_line),
            ],
            closed: false,
            style: ink::stroke(theme::TEXT_DIM, 1.0),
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

    fn demo(scene: &str) -> Demo {
        Demo::new(&Options {
            scene: Some(scene.to_owned()),
            ..Default::default()
        })
    }

    #[test]
    fn the_caption_asks_then_climbs_then_says_what_is_left() {
        let demo = demo("taxonomy");
        assert!(demo.narration(0, Lang::Zh).contains('？'));
        assert!(demo.narration(1, Lang::Zh).contains("Homo"));
        let last = demo.narration(demo.timeline_len() - 1, Lang::Zh);
        assert!(last.contains("分叉"), "{last}");
    }

    #[test]
    fn the_panel_counts_nodes_and_paths() {
        let demo = demo("taxonomy");
        let first = demo.stats(0, Lang::En);
        assert!(first[0].starts_with("nodes 1/"), "{}", first[0]);
        assert!(first[1].starts_with("species"), "{}", first[1]);
        assert!(first[2].ends_with("/6"), "{}", first[2]);
        let last = demo.stats(demo.timeline_len() - 1, Lang::Zh);
        assert!(last[3].starts_with("收掉 9/9"), "{}", last[3]);
    }

    #[test]
    fn the_root_is_on_the_left_and_the_deepest_leaf_on_the_right() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), Template::Figure);
        let layout = TaxLayout::compute(&frame, 150.0);
        assert!((layout.x(0, 16) - layout.left).abs() < 1e-3);
        assert!((layout.x(16, 16) - layout.right).abs() < 1e-3);
        assert!(layout.x(3, 16) < layout.x(9, 16));
        assert!(layout.top > layout.bottom);
        // The leaf names end where the canvas does, and the top label stays
        // under the heading.
        assert!(layout.right + 150.0 <= frame.main.max.x + 1e-3);
        assert!(layout.top + 26.0 < frame.head, "{}", layout.top);
        assert!(layout.bottom - 34.0 > frame.main.min.y);
    }

    #[test]
    fn a_smaller_example_keeps_its_own_clock() {
        let six = demo("taxonomy").timeline_len();
        let three = Demo::new(&Options {
            example: Some("tax-genus".to_owned()),
            ..Default::default()
        });
        assert_eq!(three.scene(), Scene::Taxonomy);
        assert!(three.timeline_len() < six);
        assert!(three.stats(0, Lang::Zh)[0].ends_with("/20"));
    }
}
