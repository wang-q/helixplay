//! Sequencing by hybridization: a spectrum of reads walked back into a genome.
//!
//! The one screen in here whose subject is a graph rather than a table or a
//! tree. Two graphs can be drawn from the same pile of reads, and the button on
//! the bar switches between them:
//!
//! * **reads as edges** — each read runs between the `(l-1)`-mer it starts with
//!   and the one it ends with, so the genome is a walk crossing every edge once
//!   (Euler, linear). This is the default picture.
//! * **reads as vertices** — each read is a node of its own and an overlap is
//!   an arc between two reads, so the same genome is a path through every
//!   vertex once (Hamiltonian, NP-hard). This is the obvious graph, and the
//!   reason the other one exists.
//!
//! Either way the nodes sit on one line in the order the walk first meets them:
//! forward arcs bow above it, the ones that double back bow below, and the
//! assembled string grows along the bottom.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use helixplay_core::sbh::{self, SbhTrace};

use crate::cli::Options;
use crate::loc::{Lang, Phrase};
use crate::playback::Playback;
use crate::scene::{
    BuildCtx, Category, Demo, Driver, Knob, Meta, Phase, Scene, ViewMarker,
};
use crate::theme;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Sbh,
    name: Phrase::new("测序拼接", "Shotgun assembly"),
    subtitle: Phrase::new("测序拼接 · 读串拼回基因组", "Assembly · reads to a genome"),
    tagline: Phrase::new(
        "一堆短串，拼回原来那条链",
        "A pile of short reads: what was the strand?",
    ),
    category: Category::Mapping,
    aliases: &["sbh", "assembly", "euler", "reads"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// The question, asked before any motion: reads as edges.
const OPENING: Phrase = Phrase::new(
    "问：芯片只报出一堆短串，原来的基因组是什么？每条读串变成一条边，两端是它前后的碱基",
    "Q: the chip reported only short reads — what was the genome? Each read becomes an edge, its head at one end and its tail at the other",
);
/// The same question, with the reads as vertices instead.
const OPENING_POINTS: Phrase = Phrase::new(
    "问：换成每读串一个点、重叠才连一条线，这条“每点过一遭”的路好找吗？它是哈密尔顿路，不比最短超串容易",
    "Q: now give every read its own vertex and join the ones that overlap — is a path through every vertex once any easier? It is Hamiltonian, as hard as the superstring",
);
/// One edge crossed, the string starting from it.
const FIRST_EDGE: Phrase = Phrase::new(
    "第一条边：整条串从这条读串开始，还没有碱基要补",
    "the first edge: the string starts as this read, with nothing to append yet",
);
/// One edge crossed after the first.
const NEXT_EDGE: Phrase = Phrase::new(
    "沿着这条边走：串尾补上终点那位碱基",
    "cross this edge: its target base is appended to the string",
);
/// Every edge used, one walk.
const DONE_ONE: Phrase = Phrase::new(
    "每条边正好走过一次，拼回的串就是它；这张图没有第二条走法",
    "every edge was crossed exactly once; that is the genome, and this graph has no second walk",
);
/// Every edge used, another walk exists.
const DONE_MANY: Phrase = Phrase::new(
    "每条边走过一次，得到这条串；同一堆读串还有别的走法，用控制条上的「走法」换一条",
    "every edge crossed once, giving this string; the same reads support another walk - switch it in the bar",
);

/// Reads on the table.
const READS: Phrase = Phrase::new("读串", "reads");
/// Vertices of the drawn graph.
const NODES: Phrase = Phrase::new("节点", "nodes");
/// Arcs crossed so far.
const WALKED: Phrase = Phrase::new("走边", "walked");
/// Bases assembled so far.
const BASES: Phrase = Phrase::new("拼出", "bases");
/// Walks this spectrum supports, and which one is on screen.
const WALKS: Phrase = Phrase::new("走法", "walks");
/// Only walk this spectrum supports.
const ONLY: Phrase = Phrase::new("唯一", "only");
/// Caption over the assembled string.
const ASSEMBLED: Phrase = Phrase::new("拼出的串", "assembled");
/// The button that says what a read is in the picture.
const VERTEX: Phrase = Phrase::new("顶点", "vertex");
/// Reads as edges: the vertices are the overlaps.
const EDGE_VIEW: Phrase = Phrase::new("前后缀", "prefixes");
/// Reads as vertices: the arcs are the overlaps.
const POINT_VIEW: Phrase = Phrase::new("读串", "reads");

const HANDOUT_1: Phrase = Phrase::new(
    "测序把基因组打成很多短串，芯片只报出这些短串本身，顺序全丢了。要还原的是最短的、能把它们全包进去的那条串——最短超串问题，NP-hard。",
    "Sequencing shreds the genome into short reads, and the chip reports only the reads themselves, in no order. The genome is the shortest string holding them all — NP-hard.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "最直白的图是读串当点、重叠连边：一条每点只过一遭的路，哈密尔顿路，一样难。控制条上的「顶点」换成读串当边、前后缀当点，同一条路就成了欧拉路径。",
    "The obvious graph makes each read a vertex, joined where they overlap: a path through every vertex once, which is Hamiltonian and just as hard. The vertex button makes reads edges, and the same path becomes an Euler walk.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "按 → 每条读走一步：箭头亮起，底下的串长一个碱基。第三组有两条欧拉路径，两个答案都成立——重复序列让拼装不唯一，换「走法」看另一条。",
    "Press → once per read: an arrow lights up and the string gains one base. The third set has two Euler paths, so both genomes are valid — repeats make assembly ambiguous. Switch walks in the bar.",
);

/// Which graph is on screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View {
    /// Reads are edges, `(l-1)`-mers are vertices: the Euler picture.
    #[default]
    Edges,
    /// Reads are vertices, overlaps are edges: the Hamiltonian picture.
    Vertices,
}

impl View {
    /// The other picture.
    fn flip(self) -> Self {
        match self {
            View::Edges => View::Vertices,
            View::Vertices => View::Edges,
        }
    }
}

/// One arc of the drawn graph: where it leaves, where it lands, what it says.
struct Arc {
    from: usize,
    to: usize,
    label: String,
}

/// What is drawn: node labels, arcs, where each node sits, and the arc order
/// the walk crosses them in. Both views fill this in, so the drawing code below
/// never asks which one it is looking at.
pub struct Picture {
    nodes: Vec<String>,
    arcs: Vec<Arc>,
    /// Graph node id -> position on the line.
    slots: Vec<usize>,
    /// Arc indices in the order the replay crosses them.
    walk: Vec<usize>,
}

impl Picture {
    /// Builds the picture for `view` out of the same trace.
    fn build(trace: &SbhTrace, view: View) -> Self {
        let (nodes, arcs, walk): (Vec<String>, Vec<Arc>, Vec<usize>) = match view {
            View::Edges => {
                let nodes = trace.nodes().to_vec();
                let arcs = trace
                    .edges()
                    .iter()
                    .enumerate()
                    .map(|(index, edge)| Arc {
                        from: edge.from,
                        to: edge.to,
                        label: trace.read(index).to_owned(),
                    })
                    .collect();
                (nodes, arcs, trace.walk().to_vec())
            }
            View::Vertices => {
                let nodes = trace.reads().to_vec();
                let pairs = trace.overlaps();
                let arcs = pairs
                    .iter()
                    .map(|(earlier, later)| Arc {
                        from: *earlier,
                        to: *later,
                        // Two reads overlap on exactly the bases the Euler
                        // edge would have crossed: the shared `(l-1)`-mer.
                        label: trace.node(trace.edges()[*earlier].to).to_owned(),
                    })
                    .collect();
                let walk = trace
                    .walk()
                    .windows(2)
                    .filter_map(|step| {
                        pairs.iter().position(|pair| *pair == (step[0], step[1]))
                    })
                    .collect();
                (nodes, arcs, walk)
            }
        };
        let slots = visit_order(&arcs, &walk, nodes.len());
        Self {
            nodes,
            arcs,
            slots,
            walk,
        }
    }

    /// Nodes in the picture.
    fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Arcs in the picture.
    fn arc_count(&self) -> usize {
        self.arcs.len()
    }

    /// Arcs crossed by `tick`; the vertex picture has one arc fewer than it
    /// has reads, so the last tick simply has nothing left to cross.
    fn walked_at(&self, tick: usize) -> usize {
        tick.min(self.walk.len())
    }

    /// The arc crossed at `tick`; `None` at tick 0 and once the walk is done.
    fn arc_at(&self, tick: usize) -> Option<usize> {
        self.walk.get(tick.checked_sub(1)?).copied()
    }

    /// Where the walk stands at `tick`: the node it has just arrived at.
    fn node_at(&self, tick: usize) -> Option<usize> {
        match self.walked_at(tick) {
            0 => self.walk.first().map(|arc| self.arcs[*arc].from),
            walked => self.walk.get(walked - 1).map(|arc| self.arcs[*arc].to),
        }
    }
}

/// Which example, which walk and which picture are on screen.
pub struct State {
    index: usize,
    view: View,
    trace: SbhTrace,
    picture: Picture,
    layout: SbhLayout,
    revision: u64,
}

impl State {
    /// Builds the first example for the command line.
    pub fn new(options: &Options) -> Self {
        let view = match options.view.as_deref() {
            Some("vertices" | "points" | "tsp" | "ssp") => View::Vertices,
            _ => View::Edges,
        };
        let trace = sbh::EXAMPLES[0].trace();
        let picture = Picture::build(&trace, view);
        Self {
            index: 0,
            view,
            trace,
            picture,
            layout: SbhLayout::default(),
            revision: 0,
        }
    }

    /// Current example.
    fn example(&self) -> &'static sbh::SbhExample {
        &sbh::EXAMPLES[self.index]
    }

    /// Rebuilds the graph after the example changed.
    fn reload(&mut self) {
        self.trace = self.example().trace();
        self.picture = Picture::build(&self.trace, self.view);
        self.revision += 1;
    }

    /// Rebuilds the picture after the walk or the view changed.
    fn redraw(&mut self) {
        self.picture = Picture::build(&self.trace, self.view);
        self.revision += 1;
    }

    /// Tick clamped to the trace, so `E` after a longer example cannot leave
    /// the replay past its end.
    fn clamp(&self, tick: usize) -> usize {
        tick.min(self.trace.timeline_len().saturating_sub(1))
    }
}

/// Numbers the nodes in the order the walk first meets them: the walk then runs
/// left to right, and every arc that doubles back stands out below.
fn visit_order(arcs: &[Arc], walk: &[usize], nodes: usize) -> Vec<usize> {
    let mut slots = vec![usize::MAX; nodes];
    let mut next = 0;
    for arc in walk {
        let arc = &arcs[*arc];
        for node in [arc.from, arc.to] {
            if slots[node] == usize::MAX {
                slots[node] = next;
                next += 1;
            }
        }
    }
    for slot in &mut slots {
        if *slot == usize::MAX {
            *slot = next;
            next += 1;
        }
    }
    slots
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Sbh
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn phase(&self, tick: usize) -> Phase {
        let _ = tick;
        Phase::Walk
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let tick = self.clamp(tick);
        vec![
            format!("{} {}", READS.get(lang), self.trace.reads().len()),
            format!("{} {}", NODES.get(lang), self.picture.node_count()),
            format!(
                "{} {}/{}",
                WALKED.get(lang),
                self.picture.walked_at(tick),
                self.picture.arc_count()
            ),
            format!("{} {}", BASES.get(lang), self.trace.string_at(tick).len()),
            format!(
                "{} {}/{}",
                WALKS.get(lang),
                self.trace.chosen() + 1,
                self.trace.paths().len()
            ),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let tick = self.clamp(tick);
        let last = self.trace.timeline_len().saturating_sub(1);
        if tick == 0 {
            return match self.view {
                View::Edges => OPENING,
                View::Vertices => OPENING_POINTS,
            }
            .get(lang)
            .to_owned();
        }
        let Some(edge) = self.trace.edge_at(tick) else {
            return OPENING.get(lang).to_owned();
        };
        let from = self.trace.node(self.trace.edges()[edge].from);
        let to = self.trace.node(self.trace.edges()[edge].to);
        let read = self.trace.read(edge);
        let body = if tick == 1 {
            format!("{} {}   {from} → {to}", FIRST_EDGE.get(lang), read)
        } else {
            let base = to.chars().next_back().unwrap_or('?');
            format!("{} {}   {from} → {to}   +{base}", NEXT_EDGE.get(lang), read)
        };
        if tick == last {
            let done = if self.trace.paths().len() > 1 {
                DONE_MANY
            } else {
                DONE_ONE
            };
            format!(
                "{body}   {}   {}",
                done.get(lang),
                self.trace.string_at(tick)
            )
        } else {
            body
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

    fn next_example(&mut self) {
        self.index = (self.index + 1) % sbh::EXAMPLES.len();
        self.reload();
    }

    fn knobs(&self, lang: Lang) -> Vec<Knob> {
        let paths = self.trace.paths().len();
        let walks = if paths <= 1 {
            // Nothing to switch to: the button reads grey rather than doing
            // the same thing twice.
            Knob::stuck(WALKS, ONLY.get(lang))
        } else {
            let value = match lang {
                Lang::Zh => format!("{} / {}", self.trace.chosen() + 1, paths),
                Lang::En => format!("{} of {}", self.trace.chosen() + 1, paths),
            };
            Knob::new(WALKS, value)
        };
        let vertices = match self.view {
            View::Edges => EDGE_VIEW,
            View::Vertices => POINT_VIEW,
        };
        vec![walks, Knob::new(VERTEX, vertices.get(lang))]
    }

    /// First button walks the graph the other way round; second swaps which
    /// thing is a vertex.
    fn turn(&mut self, index: usize) {
        match index {
            0 if self.trace.paths().len() > 1 => {
                let next = self.trace.chosen() + 1;
                self.trace.choose(next);
                self.redraw();
            }
            1 => {
                self.view = self.view.flip();
                self.redraw();
            }
            _ => {}
        }
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = sbh::EXAMPLES.iter().position(|entry| entry.id == id) else {
            return false;
        };
        self.index = index;
        self.reload();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.layout = SbhLayout::compute(
            ctx.window,
            self.picture.node_count(),
            self.trace.edges().len() + self.trace.stride(),
        );
        render(
            ctx,
            &self.picture,
            self.layout,
            self.trace.edges().len() + self.trace.stride(),
        );
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

/// Geometry of the node line, the arcs above and below it, and the string row.
#[derive(Clone, Copy, Debug)]
pub struct SbhLayout {
    /// Nodes on the line.
    pub nodes: usize,
    /// Horizontal distance between neighbouring nodes.
    pub node_step: f32,
    /// Y of the node line.
    pub node_y: f32,
    /// Size of one node box.
    pub node: Vec2,
    /// Font size of the node labels.
    pub text: f32,
    /// Font size of the read labels.
    pub edge_text: f32,
    /// X of the first character slot.
    pub string_x: f32,
    /// Y of the string row.
    pub string_y: f32,
    /// Horizontal distance between characters.
    pub string_step: f32,
    /// Font size of the assembled string.
    pub string_text: f32,
}

impl Default for SbhLayout {
    fn default() -> Self {
        Self::compute(Vec2::new(1600.0, 900.0), 7, 10)
    }
}

impl SbhLayout {
    /// Spreads the nodes across the window; the arcs use the space above them.
    pub fn compute(window: Vec2, nodes: usize, chars: usize) -> Self {
        let span = (window.x * 0.68).clamp(320.0, 1040.0);
        let node_step = if nodes > 1 {
            span / (nodes - 1) as f32
        } else {
            0.0
        };
        let width = (node_step - 30.0).clamp(40.0, 74.0);
        let string_step = 24.0;
        Self {
            nodes,
            node_step,
            node_y: 80.0,
            node: Vec2::new(width, 38.0),
            text: 18.0,
            edge_text: 14.0,
            string_x: -(chars.max(1) as f32 - 1.0) * string_step * 0.5,
            string_y: -175.0,
            string_step,
            string_text: 32.0,
        }
    }

    /// Centre of the node at `slot`.
    pub fn node_pos(&self, slot: usize) -> Vec2 {
        let left = -(self.nodes.saturating_sub(1) as f32) * self.node_step * 0.5;
        Vec2::new(left + slot as f32 * self.node_step, self.node_y)
    }

    /// How far an edge is lifted off the line: enough to clear the box for a
    /// short hop, capped so a long one stays inside the window.
    pub fn lift(&self, from: Vec2, to: Vec2) -> f32 {
        let span = (to.x - from.x).abs();
        // Backward arcs get a lower ceiling: their labels must stay above the
        // assembled string, which sits under the whole graph.
        let (cap, sign) = if to.x >= from.x {
            (240.0, 1.0)
        } else {
            (170.0, -1.0)
        };
        (56.0 + 0.20 * span).min(cap) * sign
    }

    /// The two box edges an arc runs between. An edge leaves the top of its
    /// source when it runs forward and the bottom when it doubles back, so the
    /// curve never crosses a node's own label.
    pub fn anchors(&self, from: usize, to: usize) -> (Vec2, Vec2) {
        let a = self.node_pos(from);
        let b = self.node_pos(to);
        let gap = self.node.y * 0.5 + 5.0;
        let side = if b.x >= a.x { gap } else { -gap };
        (a + Vec2::new(0.0, side), b + Vec2::new(0.0, side))
    }
}

/// A node label, an arc label, one character of the assembled string, or the
/// caption over it.
#[derive(Component)]
pub enum Part {
    /// Label of graph node `index`.
    Node {
        /// Index into the picture's nodes.
        index: usize,
    },
    /// Label of arc `index`.
    Edge {
        /// Index into the picture's arcs.
        index: usize,
    },
    /// Character `slot` of the assembled string.
    Char {
        /// Position in the string, from the left.
        slot: usize,
    },
    /// The caption over the string row.
    Caption,
}

/// Spawns the node labels, the arc labels, the string slots and its caption.
fn render(ctx: &mut BuildCtx, picture: &Picture, layout: SbhLayout, chars: usize) {
    let mono = ctx.mono.clone();
    for index in 0..picture.node_count() {
        ctx.commands.spawn((
            Text2d::new(""),
            TextFont {
                font: mono.clone().into(),
                font_size: layout.text.into(),
                ..default()
            },
            TextColor(theme::TEXT_SECONDARY),
            Transform::from_xyz(0.0, 0.0, 2.0),
            Part::Node { index },
            ViewMarker::Sbh,
        ));
    }
    for index in 0..picture.arc_count() {
        ctx.commands.spawn((
            Text2d::new(""),
            TextFont {
                font: mono.clone().into(),
                font_size: layout.edge_text.into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Transform::from_xyz(0.0, 0.0, 2.0),
            Part::Edge { index },
            ViewMarker::Sbh,
        ));
    }
    // One slot per base the finished string can have: each read contributes its
    // first base and every later edge one more. The string is the same in both
    // pictures, so this count comes from the trace, not from the arcs drawn.
    for slot in 0..chars {
        ctx.commands.spawn((
            Text2d::new(""),
            TextFont {
                font: mono.clone().into(),
                font_size: layout.string_text.into(),
                ..default()
            },
            TextColor(theme::TEXT),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(0.0, 0.0, 2.0),
            Part::Char { slot },
            ViewMarker::Sbh,
        ));
    }
    ctx.commands.spawn((
        Text2d::new(""),
        TextFont {
            font: ctx.font.clone().into(),
            font_size: 15.0.into(),
            ..default()
        },
        TextColor(theme::TEXT_DIM),
        Anchor::CENTER_LEFT,
        Transform::from_xyz(0.0, 0.0, 2.0),
        Part::Caption,
        ViewMarker::Sbh,
    ));
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Points sampled along one edge: a quadratic curve bowed off the line.
const SEGMENTS: usize = 20;

/// Samples the curve between two node centres, lifted by `lift`.
fn curve(from: Vec2, to: Vec2, lift: f32) -> Vec<Vec2> {
    let control = Vec2::new((from.x + to.x) * 0.5, (from.y + to.y) * 0.5 + lift);
    (0..=SEGMENTS)
        .map(|step| {
            let t = step as f32 / SEGMENTS as f32;
            let rest = 1.0 - t;
            from * (rest * rest) + control * (2.0 * rest * t) + to * (t * t)
        })
        .collect()
}

/// Draws one edge and an arrowhead at its far end.
fn edge_arc(gizmos: &mut Gizmos, points: &[Vec2], color: Color) {
    gizmos.linestrip_2d(points.iter().copied(), color);
    let Some(target) = points.last() else {
        return;
    };
    let Some(before) = points.get(points.len().saturating_sub(2)) else {
        return;
    };
    let heading = (*target - *before).normalize_or_zero();
    for turn in [0.5_f32, -0.5] {
        let barb = Vec2::from_angle(turn).rotate(heading) * 11.0;
        gizmos.line_2d(*target, *target - barb, color);
    }
}

/// Repaints the arcs, the node boxes, the labels and the assembled string.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<crate::loc::Loc>,
    mut gizmos: Gizmos,
    mut parts: Query<(&Part, &mut Text2d, &mut TextColor, &mut Transform)>,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let trace = &state.trace;
    let picture = &state.picture;
    let layout = state.layout;
    let tick = state.clamp(playback.tick());
    let walked = picture.walked_at(tick);
    let current_edge = picture.arc_at(tick);
    let current_node = picture.node_at(tick);
    let text = trace.string_at(tick);

    let mut used = vec![false; picture.arc_count()];
    for arc in &picture.walk[..walked] {
        used[*arc] = true;
    }

    let arcs: Vec<(Vec2, Vec2, f32)> = picture
        .arcs
        .iter()
        .map(|arc| {
            let (from, to) =
                layout.anchors(picture.slots[arc.from], picture.slots[arc.to]);
            (from, to, layout.lift(from, to))
        })
        .collect();

    for (index, arc) in picture.arcs.iter().enumerate() {
        let (from, to, lift) = arcs[index];
        let color = if current_edge == Some(index) {
            theme::WARM
        } else if used[index] {
            theme::MATCH
        } else {
            theme::mix(theme::BG, theme::GAP, 0.8)
        };
        if arc.from == arc.to {
            // No span to bow: a self-loop becomes a small circle above its node.
            gizmos.circle_2d(
                layout.node_pos(picture.slots[arc.from]) + Vec2::new(0.0, 34.0),
                22.0,
                color,
            );
            continue;
        }
        edge_arc(&mut gizmos, &curve(from, to, lift), color);
    }

    for node in 0..picture.node_count() {
        let center = layout.node_pos(picture.slots[node]);
        gizmos.rect_2d(
            center,
            layout.node,
            theme::mix(theme::BG, theme::NEUTRAL, 0.9),
        );
        let half = layout.node * 0.5;
        let corners = vec![
            center + Vec2::new(-half.x, -half.y),
            center + Vec2::new(half.x, -half.y),
            center + Vec2::new(half.x, half.y),
            center + Vec2::new(-half.x, half.y),
            center + Vec2::new(-half.x, -half.y),
        ];
        gizmos.linestrip_2d(
            corners,
            if current_node == Some(node) {
                theme::ACCENT
            } else {
                theme::GLASS_BORDER
            },
        );
    }

    for (part, mut label, mut color, mut transform) in &mut parts {
        match *part {
            Part::Node { index } => {
                let Some(slot) = picture.slots.get(index) else {
                    continue;
                };
                let line = picture.nodes[index].to_owned();
                if label.0 != line {
                    label.0 = line;
                }
                transform.translation = layout.node_pos(*slot).extend(2.0);
                color.0 = if current_node == Some(index) {
                    theme::ACCENT
                } else {
                    theme::TEXT_SECONDARY
                };
            }
            Part::Edge { index } => {
                let Some((from, to, lift)) = arcs.get(index).copied() else {
                    continue;
                };
                let line = picture.arcs[index].label.to_owned();
                if label.0 != line {
                    label.0 = line;
                }
                let apex = curve(from, to, lift)[SEGMENTS / 2];
                let away = if lift >= 0.0 { 11.0 } else { -11.0 };
                transform.translation = (apex + Vec2::new(0.0, away)).extend(2.0);
                color.0 = if current_edge == Some(index) {
                    theme::WARM
                } else if used[index] {
                    theme::MATCH
                } else {
                    theme::TEXT_DIM
                };
            }
            Part::Char { slot } => {
                let base = text.chars().nth(slot);
                let line = base.map(String::from).unwrap_or_default();
                if label.0 != line {
                    label.0 = line;
                }
                transform.translation = Vec2::new(
                    layout.string_x + slot as f32 * layout.string_step,
                    layout.string_y,
                )
                .extend(2.0);
                // The base just appended is warm, the rest of the string white:
                // the growth is one character per tick and has to be findable.
                color.0 = if base.is_some() && text.chars().count() == slot + 1 {
                    theme::WARM
                } else {
                    theme::TEXT
                };
            }
            Part::Caption => {
                // Nothing to caption until the first read sets the string going.
                let line = if text.is_empty() {
                    String::new()
                } else {
                    ASSEMBLED.get(loc.lang).to_owned()
                };
                if label.0 != line {
                    label.0 = line;
                }
                transform.translation = Vec2::new(
                    layout.string_x,
                    layout.string_y + layout.string_text * 0.9,
                )
                .extend(2.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demo(scene: &str, example: &str) -> Demo {
        Demo::new(&Options {
            scene: Some(scene.to_owned()),
            example: Some(example.to_owned()),
            ..Default::default()
        })
    }

    #[test]
    fn the_nodes_fit_inside_the_window() {
        let window = Vec2::new(1600.0, 900.0);
        for entry in sbh::EXAMPLES {
            let trace = entry.trace();
            for view in [View::Edges, View::Vertices] {
                let picture = Picture::build(&trace, view);
                let nodes = picture.node_count();
                let layout = SbhLayout::compute(
                    window,
                    nodes,
                    entry.reads.len() + trace.stride(),
                );
                let first = layout.node_pos(0).x - layout.node.x * 0.5;
                let last = layout.node_pos(nodes - 1).x + layout.node.x * 0.5;
                assert!(
                    first >= -window.x * 0.5,
                    "{} {view:?} off the left",
                    entry.id
                );
                assert!(
                    last <= window.x * 0.5,
                    "{} {view:?} off the right",
                    entry.id
                );
            }
        }
    }

    #[test]
    fn the_walk_line_orders_every_node_once() {
        for entry in sbh::EXAMPLES {
            let trace = entry.trace();
            for view in [View::Edges, View::Vertices] {
                let picture = Picture::build(&trace, view);
                let mut sorted = picture.slots.clone();
                sorted.sort_unstable();
                assert_eq!(
                    sorted,
                    (0..picture.node_count()).collect::<Vec<_>>(),
                    "{} {view:?} left a node without a slot",
                    entry.id
                );
            }
        }
    }

    #[test]
    fn the_caption_opens_with_the_question() {
        let mut demo = demo("sbh", "sbh-five");
        assert!(demo.narration(0, Lang::Zh).contains('？'));
        assert!(demo.narration(0, Lang::En).contains('?'));
        demo.turn(1);
        assert!(demo.narration(0, Lang::Zh).contains('？'));
        assert!(demo.narration(0, Lang::En).contains('?'));
    }

    #[test]
    fn the_last_line_names_the_assembled_string() {
        let demo = demo("sbh", "sbh-unique");
        let last = demo.timeline_len() - 1;
        let zh = demo.narration(last, Lang::Zh);
        let en = demo.narration(last, Lang::En);
        assert!(zh.contains("ATGCAGGTCC"), "{zh}");
        assert!(en.contains("ATGCAGGTCC"), "{en}");
    }

    #[test]
    fn the_ambiguous_example_offers_the_other_walk() {
        let demo = demo("sbh", "sbh-two");
        let last = demo.timeline_len() - 1;
        assert!(demo.narration(last, Lang::Zh).contains("走法"));
        assert!(demo.narration(last, Lang::En).contains("bar"));
        let walk = demo.knobs(Lang::En).remove(0).value;
        assert_eq!(walk, "1 of 2", "the button has to say there is another");
    }

    #[test]
    fn the_walk_button_swaps_the_walk_and_keeps_the_same_ticks() {
        let mut demo = demo("sbh", "sbh-two");
        let len = demo.timeline_len();
        let first = demo.narration(len - 1, Lang::Zh);
        demo.turn(0);
        assert_eq!(demo.timeline_len(), len);
        let second = demo.narration(len - 1, Lang::Zh);
        assert_ne!(first, second, "the button changed nothing");
        demo.turn(0);
        assert_eq!(demo.narration(len - 1, Lang::Zh), first);
    }

    /// The second button is the whole point of the lecture's "obvious wrong
    /// move": the same reads, drawn with reads as vertices, and one arc fewer
    /// than there are reads.
    #[test]
    fn the_view_button_swaps_what_a_read_is() {
        let mut demo = demo("sbh", "sbh-five");
        assert_eq!(demo.knobs(Lang::Zh)[1].value, "前后缀");
        demo.turn(1);
        assert_eq!(demo.knobs(Lang::Zh)[1].value, "读串");
        let trace = sbh::EXAMPLES[0].trace();
        let edges = Picture::build(&trace, View::Edges);
        let points = Picture::build(&trace, View::Vertices);
        assert_eq!(edges.node_count(), trace.nodes().len());
        assert_eq!(edges.arc_count(), trace.reads().len());
        assert_eq!(points.node_count(), trace.reads().len());
        assert_eq!(points.arc_count(), trace.reads().len() - 1);
        assert_eq!(points.walk.len(), trace.reads().len() - 1);
    }

    /// `--view vertices` is only a starting position: the button still works.
    #[test]
    fn the_view_flag_opens_on_the_vertex_picture() {
        let mut demo = Demo::new(&Options {
            scene: Some("sbh".to_owned()),
            view: Some("vertices".to_owned()),
            ..Default::default()
        });
        assert_eq!(demo.knobs(Lang::Zh)[1].value, "读串");
        demo.turn(1);
        assert_eq!(demo.knobs(Lang::Zh)[1].value, "前后缀");
    }

    #[test]
    fn the_vertex_picture_walks_the_same_reads_in_the_same_order() {
        let trace = sbh::EXAMPLES[2].trace();
        let points = Picture::build(&trace, View::Vertices);
        let reads: Vec<&str> =
            trace.walk().iter().map(|edge| trace.read(*edge)).collect();
        let mut walked = vec![points.arcs[points.walk[0]].from];
        for arc in &points.walk {
            walked.push(points.arcs[*arc].to);
        }
        let labels: Vec<&str> = walked
            .iter()
            .map(|node| points.nodes[*node].as_str())
            .collect();
        assert_eq!(labels, reads);
    }

    #[test]
    fn the_stat_panel_holds_a_full_block() {
        let mut demo = demo("sbh", "sbh-five");
        for _view in 0..2 {
            for tick in [0, demo.timeline_len() / 2, demo.timeline_len() - 1] {
                let stats = demo.stats(tick, Lang::Zh);
                assert!(!stats.is_empty());
                assert!(stats.len() <= crate::hud::STAT_LINES);
                assert!(stats.iter().all(|row| !row.trim().is_empty()));
            }
            demo.turn(1);
        }
    }
}
