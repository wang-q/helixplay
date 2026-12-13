//! Sequencing by hybridization: a spectrum of reads walked back into a genome.
//!
//! The one screen in here whose subject is a graph rather than a table or a
//! tree. Two graphs can be drawn from the same pile of reads, and one of the
//! bar's buttons switches between them:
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
//!
//! The third button stops asking about the walk and asks about the shape. It
//! presses the same Euler graph flat: every stretch the walk has no choice
//! about becomes one straight ridge, only the junctions keep a box, and a
//! junction that splits and rejoins shows its two sides bowing apart. The
//! picture then says what an assembler actually hands back — five contigs, not
//! one genome — and where the answers stop being forced.

use bevy::prelude::*;
use helixlang::Anchor;
use helixplay_core::sbh::{self, SbhTrace};

use crate::cli::Options;
use crate::layout::{Frame, Slot, Template};
use crate::loc::{Lang, Phrase};
use crate::playback::Playback;
use crate::scene::{
    BuildCtx, Category, Demo, Driver, Knob, Meta, Phase, Scene, ViewMarker,
};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// One line of boxes with arcs above it and the assembled string under them:
/// one picture, no footer of its own, so the canvas is the whole room.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Sbh,
    name: Phrase::new("最短超串", "Shortest superstring"),
    subtitle: Phrase::new("最短超串 · 读串拼回基因组", "Assembly · reads to a genome"),
    tagline: Phrase::new(
        "一堆短串，拼回原来那条链",
        "A pile of short reads: what was the strand?",
    ),
    template: PAGE,
    category: Category::Mapping,
    aliases: &["sbh", "assembly", "euler", "reads"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// The question, asked before any motion: reads as edges.
const OPENING: Phrase = Phrase::new(
    "芯片只报出一堆短串，原来的基因组是什么？每条读串变成一条边：前两个碱基连到后两个",
    "The array reports short reads with the order lost: what was the genome? Each read becomes an edge from its first two bases to its last two",
);
/// The same question, with the reads as vertices instead.
const OPENING_POINTS: Phrase = Phrase::new(
    "每读串一个点、重叠才连一条线，这条每点过一遭的路好找吗？它是哈密尔顿路",
    "A vertex per read and an edge per overlap: is the path through every vertex once easy to find? It is Hamiltonian",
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
/// The skeleton's opening: the same graph, asked about its shape.
const OPENING_RUNS: Phrase = Phrase::new(
    "不看这一条串怎么走，只看图的形状：哪些地方没得选，哪些地方有岔口？",
    "Not the route but the shape of the graph: where is there no choice, and where does it branch?",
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
/// The button that presses the graph flat.
const DRAWING: Phrase = Phrase::new("画法", "picture");
/// Every node with a box around it.
const WHOLE: Phrase = Phrase::new("全图", "full");
/// Only the junctions boxed, the forced runs pressed into one line.
const RUNS: Phrase = Phrase::new("骨架", "skeleton");
/// Runs the graph falls into.
const CONTIGS: Phrase = Phrase::new("段", "runs");
/// Nodes with a choice.
const JUNCTIONS: Phrase = Phrase::new("岔口", "junctions");

const HANDOUT_1: Phrase = Phrase::new(
    "测序把基因组打断成大量短串，芯片只报告这些短串本身，顺序全部丢失。要恢复的是包含全部短串的最短字符串，即最短超串问题（NP-hard）。",
    "Sequencing breaks a genome into short reads, and the array reports the reads themselves with their order lost. What must be recovered is the shortest string containing them all: the shortest superstring problem, which is NP-hard.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "最直接的图以读长为点、重叠为边：一条经过每个点一次的路即哈密尔顿路径，同样困难。控制条的顶点改为以读长为边、前后缀为点后，同一条路成为欧拉路径。",
    "The direct graph makes reads the vertices and overlaps the edges: a path through each vertex once is Hamiltonian, and just as hard. Switching the dial to reads-as-edges and prefixes as vertices turns the same path into an Eulerian one.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "按 → 每条 read 前进一步：箭头亮起，下方的串延长一个碱基。第三组有两条欧拉路径，两个答案都成立——重复序列使拼装不唯一，切换走法可查看另一条。",
    "Each → advances one read: the arrow lights and the string below grows by a base. The third example admits two Eulerian paths and both answers are correct; repeats make the assembly non-unique, and the other path is one setting away.",
);

/// Which graph is on screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View {
    /// Reads are edges, `(l-1)`-mers are vertices: the Euler picture.
    #[default]
    Edges,
    /// Reads are vertices, overlaps are edges: the Hamiltonian picture.
    Vertices,
    /// The same Euler graph, pressed flat: forced runs become one ridge line
    /// and only the junctions keep a box.
    Skeleton,
}

impl View {
    /// Whether the vertices in the picture are `(l-1)`-mers rather than reads.
    fn reads_are_edges(self) -> bool {
        !matches!(self, View::Vertices)
    }

    /// Switches what a read is, dropping the skeleton if it is on: the flat
    /// picture only exists for the Euler graph.
    fn flip_points(self) -> Self {
        match self {
            View::Edges | View::Skeleton => View::Vertices,
            View::Vertices => View::Edges,
        }
    }

    /// Presses the Euler graph flat, or lets it back out.
    fn flip_skeleton(self) -> Self {
        match self {
            View::Skeleton => View::Edges,
            _ => View::Skeleton,
        }
    }
}

/// What one arc of the drawn graph is: nothing special, a forced stretch of the
/// ridge, or one side of a bubble.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ArcKind {
    /// Drawn the way the default picture draws every arc.
    Plain,
    /// Part of a run with no choice in it.
    Ridge,
    /// Side of a bubble; `0` bows up, `1` bows down.
    Side(u8),
}

/// One arc of the drawn graph: where it leaves, where it lands, what it says.
struct Arc {
    from: usize,
    to: usize,
    label: String,
    kind: ArcKind,
}

/// Where a read sits on a bubble: the whole side is one arc, and each read is
/// a label part-way along it rather than a bow of its own.
#[derive(Clone, Copy, Debug)]
struct Span {
    /// Node the side leaves.
    from: usize,
    /// Node the side arrives at.
    to: usize,
    /// How far the side bows; negative bows down.
    lift: f32,
    /// Where this read's label sits, from `0` at the start to `1` at the end.
    at: f32,
    /// First read of the side: this is the one that draws the arc.
    head: bool,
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
    /// Nodes the picture keeps a box around. Every node in the two full
    /// pictures; only the junctions once the graph is pressed flat.
    boxed: Vec<bool>,
    /// Where each arc sits when it is part of a bubble side; `None` for the
    /// arcs that bow on their own.
    spans: Vec<Option<Span>>,
}

impl Picture {
    /// Builds the picture for `view` out of the same trace.
    fn build(trace: &SbhTrace, view: View) -> Self {
        let (nodes, arcs, walk): (Vec<String>, Vec<Arc>, Vec<usize>) = match view {
            View::Edges | View::Skeleton => {
                let nodes = trace.nodes().to_vec();
                let kinds = if view == View::Skeleton {
                    skeleton_kinds(trace)
                } else {
                    vec![ArcKind::Plain; trace.edges().len()]
                };
                let arcs = trace
                    .edges()
                    .iter()
                    .enumerate()
                    .map(|(index, edge)| Arc {
                        from: edge.from,
                        to: edge.to,
                        label: trace.read(index).to_owned(),
                        kind: kinds[index],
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
                        kind: ArcKind::Plain,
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
        let boxed = match view {
            View::Skeleton => trace.junctions(),
            _ => vec![true; nodes.len()],
        };
        let spans = match view {
            View::Skeleton => skeleton_spans(trace, &slots),
            _ => vec![None; arcs.len()],
        };
        Self {
            nodes,
            arcs,
            slots,
            walk,
            boxed,
            spans,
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
            Some("skeleton" | "runs" | "contigs") => View::Skeleton,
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

    /// Which run the walk meets first, second, ...: `edge`'s number in that
    /// order, counted from 0. Numbering by the walk keeps the picture's runs in
    /// the order the reader meets them, not in edge order.
    fn run_of(&self, edge: usize) -> Option<usize> {
        let runs = self.trace.unitigs();
        let walk = self.trace.walk();
        let mut order: Vec<(usize, usize)> = runs
            .iter()
            .enumerate()
            .map(|(index, run)| {
                let first = walk
                    .iter()
                    .position(|step| run.contains(step))
                    .unwrap_or(usize::MAX);
                (first, index)
            })
            .collect();
        order.sort_unstable();
        let here = runs.iter().position(|run| run.contains(&edge))?;
        order.iter().position(|(_, index)| *index == here)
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

/// Marks every read that sits inside a bubble; everything else is a stretch of
/// ridge the walk has no choice about.
fn skeleton_kinds(trace: &SbhTrace) -> Vec<ArcKind> {
    let runs = trace.unitigs();
    let mut kinds = vec![ArcKind::Ridge; trace.edges().len()];
    for bubble in trace.bubbles() {
        for (side, run) in bubble.sides.iter().enumerate() {
            for edge in &runs[*run] {
                kinds[*edge] = ArcKind::Side((side % 2) as u8);
            }
        }
    }
    kinds
}

/// Lays every run out as one line: which node it leaves, which it arrives at,
/// which way it goes, and where along it each read's label sits.
///
/// A run that heads right stays on the ridge; one that doubles back is bowed
/// underneath, so the two runs leaving the same junction do not print over
/// each other. A bubble's sides are bowed apart, one up one down.
fn skeleton_spans(trace: &SbhTrace, slots: &[usize]) -> Vec<Option<Span>> {
    let runs = trace.unitigs();
    let bubbles = trace.bubbles();
    let mut spans = vec![None; trace.edges().len()];
    for (index, run) in runs.iter().enumerate() {
        let from = trace.edges()[run[0]].from;
        let to = trace.edges()[*run.last().unwrap()].to;
        let side = bubbles
            .iter()
            .find_map(|bubble| bubble.sides.iter().position(|side| *side == index));
        let lift = match side {
            Some(side) if side % 2 == 0 => BUBBLE_LIFT,
            Some(_) => -BUBBLE_LIFT * 0.75,
            // No bubble: only a run that walks back needs room of its own.
            None if slots[from] > slots[to] => -BUBBLE_LIFT * 1.8,
            None => 0.0,
        };
        let count = run.len() as f32;
        for (step, edge) in run.iter().enumerate() {
            spans[*edge] = Some(Span {
                from,
                to,
                lift,
                at: (step as f32 + 1.0) / (count + 1.0),
                head: step == 0,
            });
        }
    }
    spans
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
        let mut rows = vec![format!("{} {}", READS.get(lang), self.trace.reads().len())];
        if self.view == View::Skeleton {
            let junctions = self.trace.junctions().iter().filter(|flag| **flag).count();
            rows.push(format!("{} {}", CONTIGS.get(lang), self.trace.contigs()));
            rows.push(format!("{} {junctions}", JUNCTIONS.get(lang)));
        } else {
            rows.push(format!("{} {}", NODES.get(lang), self.picture.node_count()));
        }
        rows.push(format!(
            "{} {}/{}",
            WALKED.get(lang),
            self.picture.walked_at(tick),
            self.picture.arc_count()
        ));
        rows.push(format!(
            "{} {}",
            BASES.get(lang),
            self.trace.string_at(tick).len()
        ));
        rows.push(format!(
            "{} {}/{}",
            WALKS.get(lang),
            self.trace.chosen() + 1,
            self.trace.paths().len()
        ));
        rows
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let tick = self.clamp(tick);
        let last = self.trace.timeline_len().saturating_sub(1);
        if tick == 0 {
            return match self.view {
                View::Edges => OPENING,
                View::Vertices => OPENING_POINTS,
                View::Skeleton => OPENING_RUNS,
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
        let step = if tick == 1 {
            format!("{} {}   {from} → {to}", FIRST_EDGE.get(lang), read)
        } else {
            let base = to.chars().next_back().unwrap_or('?');
            format!("{} {}   {from} → {to}   +{base}", NEXT_EDGE.get(lang), read)
        };
        // The skeleton counts its runs instead of naming the step, because on
        // that picture the run is what the eye can follow.
        let body = match self.view {
            View::Skeleton => match self.run_of(edge) {
                Some(run) => {
                    let number = run + 1;
                    match lang {
                        Lang::Zh => format!("第 {number} 段脊   {step}"),
                        Lang::En => format!("run {number}   {step}"),
                    }
                }
                None => step,
            },
            _ => step,
        };
        if tick != last {
            return body;
        }
        let done = match self.view {
            View::Skeleton => {
                let runs = self.trace.contigs();
                let junctions =
                    self.trace.junctions().iter().filter(|flag| **flag).count();
                match lang {
                    Lang::Zh => format!(
                        "这张图断成 {runs} 段、{junctions} 个岔口；没有岔口的地方只有一条路，岔口才是答案分家的地方"
                    ),
                    Lang::En => format!(
                        "the graph falls into {runs} runs with {junctions} junctions; away from a junction there is one way, and a junction is where the answers part"
                    ),
                }
            }
            _ if self.trace.paths().len() > 1 => DONE_MANY.get(lang).to_owned(),
            _ => DONE_ONE.get(lang).to_owned(),
        };
        format!("{body}   {done}   {}", self.trace.string_at(tick))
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
        sbh::EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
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
        let vertices = if self.view.reads_are_edges() {
            EDGE_VIEW
        } else {
            POINT_VIEW
        };
        let drawing = match self.view {
            View::Skeleton => RUNS,
            _ => WHOLE,
        };
        vec![
            walks,
            Knob::new(VERTEX, vertices.get(lang)),
            Knob::new(DRAWING, drawing.get(lang)),
        ]
    }

    /// First button walks the graph the other way round; second swaps which
    /// thing is a vertex; third presses the graph flat.
    fn turn(&mut self, index: usize) {
        match index {
            0 if self.trace.paths().len() > 1 => {
                let next = self.trace.chosen() + 1;
                self.trace.choose(next);
                self.redraw();
            }
            1 => {
                self.view = self.view.flip_points();
                self.redraw();
            }
            2 => {
                self.view = self.view.flip_skeleton();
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
            &Frame::of(ctx.window, PAGE),
            &self.picture,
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
        let trace = sbh::EXAMPLES[0].trace();
        let picture = Picture::build(&trace, View::Edges);
        Self::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE), &picture, 10)
    }
}

/// How far a forward bow reaches above the node line, label included.
const ARC_UP: f32 = 252.0;
/// How far the assembled string sits below the node line.
const STRING_DROP: f32 = 255.0;
/// Room the string's descenders need under its baseline.
const STRING_TAIL: f32 = 18.0;

/// How far an edge is lifted off the line: enough to clear the box for a short
/// hop, capped so a long one stays inside the canvas.
///
/// Backward arcs get a lower ceiling: their labels must stay above the
/// assembled string, which sits under the whole graph.
fn lift_between(from_x: f32, to_x: f32) -> f32 {
    let span = (to_x - from_x).abs();
    let (cap, sign) = if to_x >= from_x {
        (240.0, 1.0)
    } else {
        (170.0, -1.0)
    };
    (56.0 + 0.20 * span).min(cap) * sign
}

impl SbhLayout {
    /// Spreads the nodes across the canvas and centres the whole stack in it.
    ///
    /// The figure is three layers - forward bows, the line of boxes, the string
    /// under them - and it is the stack that is centred, not the line: putting
    /// the line at a fixed height left a hand's width of nothing above the
    /// tallest bow and a different one under the string.
    pub fn compute(frame: &Frame, picture: &Picture, chars: usize) -> Self {
        let canvas = frame.main;
        let nodes = picture.node_count();
        let span = (canvas.width() * 0.68).clamp(320.0, 1040.0);
        let node_step = if nodes > 1 {
            span / (nodes - 1) as f32
        } else {
            0.0
        };
        let width = (node_step - 30.0).clamp(40.0, 74.0);
        let string_step = 24.0;
        // How high the bows actually reach, measured from the examples' own
        // arcs: two neighbouring nodes bow 90 px, two at the ends of the line
        // bow the full 240. Reserving the cap for every example is what left
        // this picture sitting low with an empty band over it.
        let x_of = |slot: usize| {
            -(nodes.saturating_sub(1) as f32) * node_step * 0.5 + slot as f32 * node_step
        };
        let mut up = 0.0_f32;
        for arc in &picture.arcs {
            let from = x_of(picture.slots[arc.from]);
            let to = x_of(picture.slots[arc.to]);
            up = up.max(lift_between(from, to).max(0.0));
        }
        let up = (up + 16.0).max(ARC_UP * 0.4);
        let node_y = canvas.center().y - (up - STRING_DROP - STRING_TAIL) * 0.5;
        Self {
            nodes,
            node_step,
            node_y,
            node: Vec2::new(width, 38.0),
            text: 18.0,
            edge_text: 14.0,
            string_x: canvas.center().x
                - (chars.max(1) as f32 - 1.0) * string_step * 0.5,
            string_y: node_y - STRING_DROP,
            string_step,
            string_text: 32.0,
        }
    }

    /// Baseline of the caption over the assembled string.
    pub fn caption_y(&self) -> f32 {
        self.string_y + self.string_text * 1.25
    }

    /// Centre of the node at `slot`.
    pub fn node_pos(&self, slot: usize) -> Vec2 {
        let left = -(self.nodes.saturating_sub(1) as f32) * self.node_step * 0.5;
        Vec2::new(left + slot as f32 * self.node_step, self.node_y)
    }

    /// How far an edge is lifted off the line, from its two ends.
    pub fn lift(&self, from: Vec2, to: Vec2) -> f32 {
        lift_between(from.x, to.x)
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
    for index in 0..picture.node_count() {
        Run::new("", Face::Mono, layout.text, theme::TEXT_SECONDARY).draw(
            ctx,
            Vec2::new(
                0.0,
                textgfx::baseline_of_middle(0.0, Face::Mono, layout.text),
            ),
            Anchor::Center,
            (Part::Node { index }, ViewMarker::Sbh),
        );
    }
    for index in 0..picture.arc_count() {
        Run::new("", Face::Mono, layout.edge_text, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(
                0.0,
                textgfx::baseline_of_middle(0.0, Face::Mono, layout.edge_text),
            ),
            Anchor::Center,
            (Part::Edge { index }, ViewMarker::Sbh),
        );
    }
    // One slot per base the finished string can have: each read contributes its
    // first base and every later edge one more. The string is the same in both
    // pictures, so this count comes from the trace, not from the arcs drawn.
    for slot in 0..chars {
        Run::new("", Face::Mono, layout.string_text, theme::TEXT).draw(
            ctx,
            Vec2::new(
                layout.string_x + slot as f32 * layout.string_step,
                layout.string_y,
            ),
            Anchor::West,
            (Part::Char { slot }, ViewMarker::Sbh),
        );
    }
    Run::new("", Face::Ui, 15.0, theme::TEXT_DIM).draw(
        ctx,
        Vec2::new(layout.string_x, layout.caption_y()),
        Anchor::West,
        (Part::Caption, ViewMarker::Sbh),
    );
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Points sampled along one edge: a quadratic curve bowed off the line.
const SEGMENTS: usize = 20;

/// How far the two sides of a bubble bow apart on the skeleton.
const BUBBLE_LIFT: f32 = 96.0;

/// Samples the curve between two node centres, lifted by `lift`.
fn curve(from: Vec2, to: Vec2, lift: f32) -> Vec<Vec2> {
    (0..=SEGMENTS)
        .map(|step| curve_at(from, to, lift, step as f32 / SEGMENTS as f32))
        .collect()
}

/// One point on that curve, `t` running from 0 at the start to 1 at the end.
fn curve_at(from: Vec2, to: Vec2, lift: f32, t: f32) -> Vec2 {
    let control = Vec2::new((from.x + to.x) * 0.5, (from.y + to.y) * 0.5 + lift);
    let rest = 1.0 - t;
    from * (rest * rest) + control * (2.0 * rest * t) + to * (t * t)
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

/// Pulls an arc's ends back to the edge of a boxed node, so the line stops at
/// the box instead of running through the label inside it.
fn trim(
    picture: &Picture,
    from: usize,
    to: usize,
    a: Vec2,
    b: Vec2,
    half: f32,
) -> (Vec2, Vec2) {
    let direction = if b.x >= a.x { 1.0 } else { -1.0 };
    let a = if picture.boxed.get(from).copied().unwrap_or(false) {
        Vec2::new(a.x + direction * half, a.y)
    } else {
        a
    };
    let b = if picture.boxed.get(to).copied().unwrap_or(false) {
        Vec2::new(b.x - direction * half, b.y)
    } else {
        b
    };
    (a, b)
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

    let skeleton = state.view == View::Skeleton;
    let arcs: Vec<(Vec2, Vec2, f32)> = picture
        .arcs
        .iter()
        .enumerate()
        .map(|(index, arc)| match arc.kind {
            // The two full pictures bow every arc so its label clears the line.
            ArcKind::Plain => {
                let (from, to) =
                    layout.anchors(picture.slots[arc.from], picture.slots[arc.to]);
                (from, to, layout.lift(from, to))
            }
            // On the skeleton every run is one line: the reads inside it share
            // the run's arc instead of bowing one by one.
            ArcKind::Ridge | ArcKind::Side(_) => {
                let (head, tail) = match picture.spans[index] {
                    Some(span) => (span.from, span.to),
                    None => (arc.from, arc.to),
                };
                let lift = picture.spans[index].map_or(0.0, |span| span.lift);
                let a = layout.node_pos(picture.slots[head]);
                let b = layout.node_pos(picture.slots[tail]);
                let (a, b) = trim(picture, head, tail, a, b, layout.node.x * 0.5);
                (a, b, lift)
            }
        })
        .collect();

    for (index, arc) in picture.arcs.iter().enumerate() {
        let (from, to, lift) = arcs[index];
        let color = if current_edge == Some(index) {
            theme::WARM
        } else if used[index] {
            theme::MATCH
        } else if skeleton {
            // The skeleton is read for its shape, so the stretches not walked
            // yet still have to be visible.
            theme::mix(theme::BG, theme::GAP, 0.55)
        } else {
            theme::mix(theme::BG, theme::GAP, 0.8)
        };
        // One arc per bubble side: only the side's first read draws it.
        if !picture.spans[index].is_none_or(|span| span.head) {
            continue;
        }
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
        if !picture.boxed.get(node).copied().unwrap_or(true) {
            continue;
        }
        let center = layout.node_pos(picture.slots[node]);
        // The box is filled even on the skeleton: the ridge and both sides of a
        // bubble meet at the node, and the label has to sit on top of them
        // rather than under three lines at once.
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
            } else if skeleton {
                theme::WARM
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
                // Only the junctions keep a name once the graph is pressed
                // flat: the rest of the line is one continuous stretch.
                let line = if picture.boxed.get(index).copied().unwrap_or(true) {
                    picture.nodes[index].to_owned()
                } else {
                    String::new()
                };
                if label.0 != line {
                    label.0 = line;
                }
                let at = layout.node_pos(*slot);
                textgfx::place(
                    &mut transform,
                    &label.0,
                    Face::Mono,
                    Vec2::new(
                        at.x,
                        textgfx::baseline_of_middle(at.y, Face::Mono, layout.text),
                    ),
                    Anchor::Center,
                    layout.text,
                );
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
                // A read on a bubble side sits part-way along that side's arc;
                // everything else sits at the top of its own bow.
                let apex = match picture.spans.get(index).and_then(|span| *span) {
                    Some(span) => curve_at(from, to, lift, span.at),
                    None => curve(from, to, lift)[SEGMENTS / 2],
                };
                // A flat run has no bow to hang the label under, so it sits
                // clear above the line and its boxes instead.
                let away = if lift > 0.0 {
                    11.0
                } else if lift < 0.0 {
                    -11.0
                } else {
                    30.0
                };
                let at = apex + Vec2::new(0.0, away);
                textgfx::place(
                    &mut transform,
                    &label.0,
                    Face::Mono,
                    Vec2::new(
                        at.x,
                        textgfx::baseline_of_middle(at.y, Face::Mono, layout.edge_text),
                    ),
                    Anchor::Center,
                    layout.edge_text,
                );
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
                textgfx::place(
                    &mut transform,
                    &label.0,
                    Face::Mono,
                    Vec2::new(
                        layout.string_x + slot as f32 * layout.string_step,
                        layout.string_y,
                    ),
                    Anchor::West,
                    layout.string_text,
                );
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
                textgfx::place(
                    &mut transform,
                    &label.0,
                    Face::Ui,
                    Vec2::new(layout.string_x, layout.caption_y()),
                    Anchor::West,
                    15.0,
                );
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
    fn the_nodes_fit_inside_the_canvas() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        for entry in sbh::EXAMPLES {
            let trace = entry.trace();
            for view in [View::Edges, View::Vertices] {
                let picture = Picture::build(&trace, view);
                let nodes = picture.node_count();
                let layout = SbhLayout::compute(
                    &frame,
                    &picture,
                    entry.reads.len() + trace.stride(),
                );
                let first = layout.node_pos(0).x - layout.node.x * 0.5;
                let last = layout.node_pos(nodes - 1).x + layout.node.x * 0.5;
                assert!(
                    first >= frame.main.min.x,
                    "{} {view:?} off the left",
                    entry.id
                );
                assert!(
                    last <= frame.main.max.x,
                    "{} {view:?} off the right",
                    entry.id
                );
                // The stack is centred on the bows this picture actually
                // draws, so both ends stay inside: the tallest bow, and the
                // string's descenders under the line.
                let mut reach = 0.0_f32;
                for arc in &picture.arcs {
                    let from = layout.node_pos(picture.slots[arc.from]).x;
                    let to = layout.node_pos(picture.slots[arc.to]).x;
                    reach = reach.max(lift_between(from, to).max(0.0));
                }
                let top = layout.node_y + reach;
                let bottom = layout.string_y - STRING_TAIL;
                assert!(top < frame.main.max.y, "{} {view:?}", entry.id);
                assert!(bottom > frame.main.min.y, "{} {view:?}", entry.id);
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
        for _view in 0..3 {
            for tick in [0, demo.timeline_len() / 2, demo.timeline_len() - 1] {
                let stats = demo.stats(tick, Lang::Zh);
                assert!(!stats.is_empty());
                assert!(stats.len() <= crate::hud::STAT_LINES);
                assert!(stats.iter().all(|row| !row.trim().is_empty()));
            }
            demo.turn(2);
        }
    }

    /// The third button is about the shape, not the walk: the graph keeps every
    /// node and every read, but only the junctions keep a box.
    #[test]
    fn the_skeleton_boxes_only_the_junctions() {
        let trace = sbh::EXAMPLES[2].trace();
        let picture = Picture::build(&trace, View::Skeleton);
        assert_eq!(picture.node_count(), trace.nodes().len());
        assert_eq!(picture.arc_count(), trace.reads().len());
        assert_eq!(picture.boxed.iter().filter(|boxed| **boxed).count(), 2);
        let chain = Picture::build(&sbh::EXAMPLES[0].trace(), View::Skeleton);
        assert!(
            chain.boxed.iter().all(|boxed| !*boxed),
            "a straight chain has no junction to box"
        );
    }

    /// One bubble, two sides: two reads going one way round and one going the
    /// other, so the picture has something to bow apart.
    #[test]
    fn the_skeleton_marks_the_two_sides_of_a_bubble() {
        let trace = sbh::EXAMPLES[2].trace();
        let picture = Picture::build(&trace, View::Skeleton);
        let count =
            |kind: ArcKind| picture.arcs.iter().filter(|arc| arc.kind == kind).count();
        assert_eq!(count(ArcKind::Side(0)), 2);
        assert_eq!(count(ArcKind::Side(1)), 1);
        assert_eq!(count(ArcKind::Ridge), 5);
        assert_eq!(count(ArcKind::Plain), 0);
        // The side markers really are the bubble's reads.
        let bubble = &trace.bubbles()[0];
        let runs = trace.unitigs();
        for (side, run) in bubble.sides.iter().enumerate() {
            for edge in &runs[*run] {
                assert_eq!(picture.arcs[*edge].kind, ArcKind::Side(side as u8));
            }
        }
        // One line per run: only the first read of a run draws it, so the
        // picture has as many lines as there are contigs.
        let heads: Vec<Span> = picture
            .spans
            .iter()
            .flatten()
            .copied()
            .filter(|span| span.head)
            .collect();
        assert_eq!(heads.len(), trace.contigs());
        let lifts: Vec<f32> = heads.iter().map(|head| head.lift).collect();
        assert!(lifts.iter().any(|lift| *lift > 0.0), "{lifts:?}");
        assert!(
            lifts.iter().filter(|lift| **lift < 0.0).count() >= 2,
            "one for the lower bubble side, one for the run that doubles back: {lifts:?}"
        );
        // The two sides of the bubble leave the same node and arrive at the
        // same one, from opposite directions.
        let pair: Vec<&Span> = heads
            .iter()
            .filter(|head| (head.from, head.to) == (bubble.from, bubble.to))
            .collect();
        assert_eq!(pair.len(), 2);
        assert_ne!(pair[0].lift.signum(), pair[1].lift.signum());
        // Reads are spread along their run rather than piled on its apex.
        for span in picture.spans.iter().flatten() {
            assert!(span.at > 0.0 && span.at < 1.0, "{span:?}");
        }
    }

    #[test]
    fn the_drawing_button_presses_the_graph_flat() {
        let mut demo = demo("sbh", "sbh-two");
        assert_eq!(demo.knobs(Lang::Zh)[2].value, "全图");
        let len = demo.timeline_len();
        demo.turn(2);
        assert_eq!(demo.knobs(Lang::Zh)[2].value, "骨架");
        assert_eq!(demo.timeline_len(), len, "the picture changed the clock");
        let last = len - 1;
        let flat = demo.narration(last, Lang::Zh);
        assert!(flat.contains("5 段"), "{flat}");
        assert!(flat.contains("2 个岔口"), "{flat}");
        demo.turn(2);
        assert_eq!(demo.knobs(Lang::Zh)[2].value, "全图");
        assert!(!demo.narration(last, Lang::Zh).contains("5 段"));
    }

    /// The flat picture only exists for the Euler graph, so asking for reads as
    /// vertices has to let it go rather than draw a skeleton out of overlaps.
    #[test]
    fn the_vertex_button_leaves_the_skeleton() {
        let mut demo = demo("sbh", "sbh-two");
        demo.turn(2);
        assert_eq!(demo.knobs(Lang::Zh)[2].value, "骨架");
        demo.turn(1);
        assert_eq!(demo.knobs(Lang::Zh)[1].value, "读串");
        assert_eq!(demo.knobs(Lang::Zh)[2].value, "全图");
        demo.turn(2);
        assert_eq!(demo.knobs(Lang::Zh)[1].value, "前后缀");
        assert_eq!(demo.knobs(Lang::Zh)[2].value, "骨架");
    }

    #[test]
    fn the_skeleton_names_the_run_each_read_falls_in() {
        let mut demo = demo("sbh", "sbh-two");
        demo.turn(2);
        let zh = demo.narration(1, Lang::Zh);
        assert!(zh.contains("第 1 段脊"), "{zh}");
        let en = demo.narration(1, Lang::En);
        assert!(en.contains("run 1"), "{en}");
    }

    #[test]
    fn the_skeleton_panel_reports_runs_and_junctions() {
        let mut many = demo("sbh", "sbh-two");
        many.turn(2);
        let stats = many.stats(0, Lang::Zh);
        assert!(stats.iter().any(|row| row == "段 5"), "{stats:?}");
        assert!(stats.iter().any(|row| row == "岔口 2"), "{stats:?}");
        let mut chain = demo("sbh", "sbh-five");
        chain.turn(2);
        let stats = chain.stats(0, Lang::Zh);
        assert!(stats.iter().any(|row| row == "段 1"), "{stats:?}");
        assert!(stats.iter().any(|row| row == "岔口 0"), "{stats:?}");
    }

    /// `--view skeleton` is a starting position, like `--view vertices`.
    #[test]
    fn the_view_flag_opens_on_the_skeleton() {
        let mut demo = Demo::new(&Options {
            scene: Some("sbh".to_owned()),
            example: Some("sbh-two".to_owned()),
            view: Some("skeleton".to_owned()),
            ..Default::default()
        });
        assert_eq!(demo.knobs(Lang::Zh)[2].value, "骨架");
        demo.turn(2);
        assert_eq!(demo.knobs(Lang::Zh)[2].value, "全图");
    }
}
