//! Partial order alignment: a sequence aligned into a graph, and the graph
//! grown by the path it took.
//!
//! The four acts are the four things the reference does, in order: the graph is
//! laid out and topologically sorted, the sequence is aligned against it (the
//! same table as before, except that a node can have several predecessors), the
//! path is written back into the graph, and the heaviest path through the
//! finished graph is read out as the consensus.
//!
//! The table only exists while it is being filled. Once the write-back starts
//! it steps aside — the graph is the subject from then on, and the columns of
//! the table no longer mean the same nodes.

use bevy::prelude::*;
use helixlang::Anchor;
use helixplay_core::poa::{self, EXAMPLES, Move, PoaGraph, PoaTrace, WalkStep};

use crate::cli::Options;
use crate::layout::{Frame, Slot, Template};
use crate::loc::{Lang, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Category, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// One picture across the width: the graph over the table, and the consensus
/// line under the graph once the table steps aside. Nothing lives in a footer,
/// so the whole canvas belongs to the picture.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Poa,
    name: Phrase::new("部分顺序比对", "Partial-order alignment"),
    subtitle: Phrase::new(
        "多序列比对 · 空位不必选",
        "Multiple alignment · no column to pick",
    ),
    tagline: Phrase::new(
        "同一堆序列写成一张图，没有几十条并列的表",
        "One graph for the reads, instead of dozens of tied tables",
    ),
    template: PAGE,
    category: Category::Multiple,
    aliases: &["poa", "partial", "order", "graph"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3, HANDOUT_4],
};

/// The question, asked before the first cell.
const OPENING: Phrase = Phrase::new(
    "同一对序列空位放哪都同分，表只能挑一条：能不能把两条路都留下？",
    "One pair scores the same wherever the gaps fall, and the table must choose one path: can both be kept?",
);
/// A cell on a node with one predecessor.
const CELL_ONE: Phrase = Phrase::new("前驱 1 个", "1 predecessor");
/// A cell on a node with several predecessors.
const CELL_MANY: Phrase = Phrase::new("前驱", "predecessors");
/// The three candidate names, in the order the table reads them.
const ALIGN: Phrase = Phrase::new("配", "align");
/// Query base left out.
const SKIP_BASE: Phrase = Phrase::new("跳碱基", "skip base");
/// Graph node left out.
const SKIP_NODE: Phrase = Phrase::new("跳节点", "skip node");
/// A node reused by the sequence going in.
const REUSE: Phrase = Phrase::new("复用", "reuse");
/// A node created for the sequence going in.
const FRESH: Phrase = Phrase::new("新建", "new");
/// The closing line of the write-back.
const GRAPH_DONE: Phrase = Phrase::new(
    "表可以收起来了：同一条路径现在写成图，分叉还留在里面",
    "the table can step aside: the path is now part of the graph, forks and all",
);
/// Label over the consensus string.
const CONSENSUS: Phrase = Phrase::new("共识", "consensus");
/// Closing line once the heaviest path is on screen.
const DONE: Phrase = Phrase::new(
    "它不一定是长的那条，是被走得最多的那条",
    "it is not the longest path, it is the one most sequences take",
);

/// Row label: how many sequences are in the graph.
const SEQUENCES: Phrase = Phrase::new("序列", "sequences");
/// Row label: nodes in the graph on screen.
const NODES: Phrase = Phrase::new("节点", "nodes");
/// Row label: alignments that tie for the best score.
const TIES: Phrase = Phrase::new("并列最优", "ties");
/// Row label: weight the consensus path collects.
const WEIGHT: Phrase = Phrase::new("共识权重", "consensus");

const HANDOUT_1: Phrase = Phrase::new(
    "同一对序列，空位插在何处往往同分：这里的样例中有七十条并列最优。若压成行列表就必须选一条，其后的每条序列都对着这个任意选择比对。",
    "For one pair of sequences, where the gaps fall often scores the same: the example here has seventy equally optimal alignments. Flattening them into rows forces a choice, and every later sequence is aligned to that arbitrary one.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "图不选：一个节点是一个碱基，一条边是一步相邻，一个节点可以有多个前驱。边上的数字为经过它的序列条数，因此两条支路同时保留在图中。",
    "A graph chooses nothing: a node is a base, an edge is one step of adjacency, and a node may have several predecessors. Each edge counts the sequences that pass through it, so both branches stay in the graph.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "填表几乎不变：行不再是序列的位置，而是节点的拓扑序；对角与左步需对每个前驱取最大，上步仍只有一个邻居——该序列多出的那个碱基。",
    "Filling the table hardly changes: rows are topological order, not sequence position; the diagonal and left moves maximise over all predecessors, and the up move still has one neighbour, the extra base of that sequence.",
);
const HANDOUT_4: Phrase = Phrase::new(
    "按 → 走到底，可先判断共识路径走哪条支路。每个节点的得分为最优入边所带来；得分最高的路径未必最长，只是被最多序列经过。",
    "Step to the end with → and decide which branch the consensus takes. A node's score comes from its best incoming edge; the highest-scoring path is not necessarily the longest, only the one most sequences follow.",
);

/// Scene state: which example, its trace, and the cell fill order.
pub struct State {
    index: usize,
    trace: PoaTrace,
    layout: PoaLayout,
    /// Fill order of the table, indexed by `row * cols + col`.
    order: Vec<Option<usize>>,
    /// Lowest and highest score on the table, for the colour ramp.
    low: i32,
    high: i32,
    revision: u64,
}

impl State {
    /// Builds the first example for the command line.
    pub fn new(_options: &Options) -> Self {
        let trace = EXAMPLES[0].trace();
        let layout = PoaLayout::compute(
            &Frame::of(Vec2::new(1600.0, 900.0), PAGE),
            trace.rows,
            trace.cols(),
            trace.graphs.last().map_or(1, PoaGraph::node_count),
        );
        let mut state = Self {
            index: 0,
            trace,
            layout,
            order: Vec::new(),
            low: 0,
            high: 0,
            revision: 0,
        };
        state.index_table();
        state
    }

    /// Current example.
    fn example(&self) -> &'static poa::PoaExample {
        &EXAMPLES[self.index]
    }

    /// Rebuilds the trace and the layout after the example changed.
    fn rebuild(&mut self, window: Vec2) {
        self.trace = self.example().trace();
        self.layout = PoaLayout::compute(
            &Frame::of(window, PAGE),
            self.trace.rows,
            self.trace.cols(),
            self.trace.graphs.last().map_or(1, PoaGraph::node_count),
        );
        self.index_table();
        self.revision += 1;
    }

    /// Maps every table cell to the tick that fills it.
    fn index_table(&mut self) {
        let cols = self.trace.cols();
        self.order = vec![None; self.trace.rows * cols];
        for (index, cell) in self.trace.cells.iter().enumerate() {
            self.order[cell.row * cols + cell.col] = Some(index);
        }
        self.low = self.trace.grid.iter().copied().min().unwrap_or(0);
        self.high = self.trace.grid.iter().copied().max().unwrap_or(0);
    }

    /// True while the graph is being written back: the table has stepped aside.
    fn wide(&self, tick: usize) -> bool {
        self.trace.revealed_inserts(tick) > 0
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Poa
    }

    fn speed(&self) -> f32 {
        // Nearly two hundred states, one per cell of the graph: this is the
        // screen most in need of speed, but the consensus walk at the end
        // still has to be readable, so not the top notch.
        4.0
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn phase(&self, tick: usize) -> Phase {
        let trace = &self.trace;
        if tick <= trace.cells.len() {
            Phase::Fill
        } else if tick <= trace.cells.len() + trace.walk.len() {
            Phase::Trace
        } else if tick <= trace.cells.len() + trace.walk.len() + trace.inserts.len() {
            Phase::Insert
        } else {
            Phase::Consensus
        }
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let trace = &self.trace;
        let graph = trace.graph_at(tick);
        let shown = trace
            .revealed_consensus(tick)
            .checked_sub(1)
            .and_then(|index| trace.consensus_steps.get(index))
            .map_or(0, |step| step.score);
        vec![
            format!("{} {}", SEQUENCES.get(lang), trace.settled + 1),
            format!("{} {}", NODES.get(lang), graph.node_count()),
            format!("{} {}", TIES.get(lang), trace.optimal),
            format!("{} {}", WEIGHT.get(lang), shown),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let trace = &self.trace;
        let fill = trace.cells.len();
        let walk = trace.walk.len();
        if tick == 0 {
            return OPENING.get(lang).to_owned();
        }
        if tick <= fill {
            return trace
                .cell_at(tick)
                .map(|cell| cell_line(trace, cell, lang))
                .unwrap_or_default();
        }
        let shown = trace.revealed_path(tick);
        if let Some(step) = trace.walk.get(shown.saturating_sub(1))
            && shown > 0
            && tick <= fill + walk
        {
            return walk_line(trace, step, lang);
        }
        if let Some(step) = trace.insert_at(tick)
            && tick <= fill + walk + trace.inserts.len()
        {
            return insert_line(trace, step, lang);
        }
        if trace.is_answer(tick) {
            return format!(
                "{}：{} · {} {}（{}）",
                DONE.get(lang),
                CONSENSUS.get(lang),
                trace.consensus_string(),
                trace.consensus_score,
                trace.consensus.len()
            );
        }
        let shown = trace.revealed_consensus(tick);
        match trace.consensus_steps.get(shown.saturating_sub(1)) {
            Some(step) => consensus_line(trace, step, lang),
            None => GRAPH_DONE.get(lang).to_owned(),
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
        self.rebuild(Vec2::new(1600.0, 900.0));
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = EXAMPLES.iter().position(|entry| entry.id == id) else {
            return false;
        };
        self.index = index;
        self.rebuild(Vec2::new(1600.0, 900.0));
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        let final_nodes = self.trace.graphs.last().map_or(1, PoaGraph::node_count);
        self.layout = PoaLayout::compute(
            &Frame::of(ctx.window, PAGE),
            self.trace.rows,
            self.trace.cols(),
            final_nodes,
        );
        self.index_table();
        render(ctx, &self.trace, self.layout);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Sentence for the cell the fill is writing.
fn cell_line(trace: &PoaTrace, cell: &poa::Cell, lang: Lang) -> String {
    let base = trace.initial.base(cell.node).map_or('-', char::from);
    let preds = trace.initial.predecessors(cell.node).len();
    let alignment = cell.candidates[Move::Align as usize].map_or(i32::MIN, |c| c.value);
    let skip_base =
        cell.candidates[Move::GapInGraph as usize].map_or(i32::MIN, |c| c.value);
    let skip_node =
        cell.candidates[Move::GapInQuery as usize].map_or(i32::MIN, |c| c.value);
    let won = move_name(cell.step, lang);
    match lang {
        Lang::Zh => {
            let head = if preds > 1 {
                format!(
                    "第 {} 行 第 {} 列（{base}，{} {preds}）",
                    cell.row,
                    cell.col,
                    CELL_MANY.get(lang)
                )
            } else {
                format!(
                    "第 {} 行 第 {} 列（{base}，{}）",
                    cell.row,
                    cell.col,
                    CELL_ONE.get(lang)
                )
            };
            format!(
                "{head}：{} {alignment} · {} {skip_base} · {} {skip_node} → 取{won}",
                ALIGN.get(lang),
                SKIP_BASE.get(lang),
                SKIP_NODE.get(lang)
            )
        }
        Lang::En => {
            let head = if preds > 1 {
                format!(
                    "row {}, column {} ({base}, {preds} {})",
                    cell.row,
                    cell.col,
                    CELL_MANY.get(lang)
                )
            } else {
                format!(
                    "row {}, column {} ({base}, {})",
                    cell.row,
                    cell.col,
                    CELL_ONE.get(lang)
                )
            };
            format!(
                "{head}: {} {alignment} · {} {skip_base} · {} {skip_node} → {won}",
                ALIGN.get(lang),
                SKIP_BASE.get(lang),
                SKIP_NODE.get(lang)
            )
        }
    }
}

/// Name of one move.
fn move_name(step: Move, lang: Lang) -> &'static str {
    match step {
        Move::Align => ALIGN.get(lang),
        Move::GapInGraph => SKIP_BASE.get(lang),
        Move::GapInQuery => SKIP_NODE.get(lang),
    }
}

/// Sentence for one traceback move.
fn walk_line(trace: &PoaTrace, step: &WalkStep, lang: Lang) -> String {
    let base = trace
        .query
        .as_bytes()
        .get(step.from_row.saturating_sub(1))
        .copied();
    let cell = format!("D[{}][{}]", step.row, step.col);
    match (step.step, lang) {
        (Move::Align, Lang::Zh) => format!(
            "回走到 {cell}：{} 对上了这一列的 {}",
            base.map_or('-', char::from),
            trace
                .initial
                .base(trace.topo[step.col.min(trace.cols() - 1)])
                .map_or('-', char::from)
        ),
        (Move::Align, Lang::En) => format!(
            "back to {cell}: {} is aligned to the column's base",
            base.map_or('-', char::from)
        ),
        (Move::GapInGraph, Lang::Zh) => {
            format!("回走到 {cell}：往上一步，这个碱基哪一列都没对上")
        }
        (Move::GapInGraph, Lang::En) => {
            format!("back to {cell}: one row up, this base lines up with nothing")
        }
        (Move::GapInQuery, Lang::Zh) => {
            format!("回走到 {cell}：往左一步，这个节点被跳过")
        }
        (Move::GapInQuery, Lang::En) => {
            format!("back to {cell}: one column left, this node is skipped")
        }
    }
}

/// Sentence for one base written back into the graph.
fn insert_line(trace: &PoaTrace, step: &poa::PoaStep, lang: Lang) -> String {
    let base = trace.query.as_bytes()[step.row] as char;
    let graph = trace.graphs.get(step.row + 1).unwrap_or(&trace.initial);
    let weight = graph.weight(step.from, step.node);
    match lang {
        Lang::Zh => format!(
            "第 {} 个碱基 {base}：{}节点 {}，连边 {} → {}（现在 {weight} 条序列走过）",
            step.row + 1,
            if step.reused {
                REUSE.get(lang)
            } else {
                FRESH.get(lang)
            },
            step.node,
            step.from,
            step.node
        ),
        Lang::En => format!(
            "base {} {base}: {} node {}, edge {} → {} ({weight} sequences now)",
            step.row + 1,
            if step.reused {
                REUSE.get(lang)
            } else {
                FRESH.get(lang)
            },
            step.node,
            step.from,
            step.node
        ),
    }
}

/// Sentence for one node scored while looking for the heaviest path.
fn consensus_line(trace: &PoaTrace, step: &poa::ConsensusStep, lang: Lang) -> String {
    let graph = trace.graphs.last().expect("a trace always has a graph");
    let base = graph.base(step.node).map_or('-', char::from);
    let from = step.from.unwrap_or(0);
    match lang {
        Lang::Zh => format!(
            "节点 {}（{base}）：入边 {} → {} 被 {} 条走过，累计 {}",
            step.node, from, step.node, step.weight, step.score
        ),
        Lang::En => format!(
            "node {} ({base}): edge {} → {} carries {}, total {}",
            step.node, from, step.node, step.weight, step.score
        ),
    }
}

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

/// Room above the table for the graph: node boxes, arcs, and their labels.
const GRAPH_BAND: f32 = 120.0;

/// Geometry of the table and the graph above it.
///
/// The graph's columns sit directly over the table's columns while the table is
/// on screen. Once the table steps aside the nodes spread across the canvas,
/// which is what [`PoaLayout::column_x`] switches on with `wide`.
#[derive(Clone, Copy, Debug)]
pub struct PoaLayout {
    /// Edge length of one table cell.
    pub cell: f32,
    /// Font size inside a cell and in the headers.
    pub text: f32,
    /// Left edge of column 0, in world units.
    pub left: f32,
    /// Top edge of row 0.
    pub top: f32,
    /// Table rows, border row included.
    pub rows: usize,
    /// Table columns, start column included.
    pub cols: usize,
    /// Height of the graph's baseline while the table is on screen.
    pub baseline: f32,
    /// Edge length of a node box while the table is on screen.
    pub node: f32,
    /// Column step once the table is gone.
    pub spread: f32,
    /// Height of the graph's baseline once the table steps aside.
    pub wide_baseline: f32,
    /// Edge length of a node box once the graph has the canvas to itself.
    pub wide_node: f32,
    /// Baseline of the consensus line under the finished graph.
    pub caption_y: f32,
    /// Horizontal centre of the canvas: the table, the spread graph and the
    /// consensus line all hang from this line.
    pub center_x: f32,
}

impl Default for PoaLayout {
    fn default() -> Self {
        Self::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE), 13, 13, 17)
    }
}

impl PoaLayout {
    /// Fits the table and the graph over it into the canvas.
    ///
    /// The two are one block — the graph band, then the rows — and the block is
    /// centred in the canvas rather than hung from the head line: the examples
    /// are not the same height, and a table pinned to the top leaves the short
    /// ones with a third of the screen empty under them. Thirteen rows is what
    /// sets the cell size here; the columns only follow.
    pub fn compute(frame: &Frame, rows: usize, cols: usize, final_nodes: usize) -> Self {
        let canvas = frame.main;
        let rows = rows.max(1);
        let cols = cols.max(1);
        let avail_w = (canvas.width() - 120.0).max(200.0);
        let room = (canvas.height() - 40.0).max(120.0);
        let cell = (avail_w / (cols as f32 + 2.0))
            .min((room - GRAPH_BAND).max(120.0) / (rows as f32 + 1.0))
            .clamp(16.0, 42.0);
        let block_w = (cols as f32 + 2.0) * cell;
        let block_h = GRAPH_BAND + rows as f32 * cell;
        let top = canvas.center().y + block_h * 0.5 - GRAPH_BAND;
        let spread =
            ((canvas.width() - 160.0) / final_nodes.max(2) as f32).clamp(cell, 86.0);
        let node = (cell * 0.72).clamp(19.0, 30.0);
        let wide_node = (spread * 0.62).clamp(node, 46.0);
        // The finished graph is a short wide figure: the consensus line takes a
        // fixed place under the middle of the canvas and the graph is hung over
        // it, so both acts keep the picture off the narration line.
        let caption_y = canvas.center().y - 46.0;
        Self {
            cell,
            text: (cell * 0.38).clamp(10.0, 17.0),
            left: canvas.center().x - block_w * 0.5 + cell,
            top,
            rows,
            cols,
            baseline: top + 52.0,
            node,
            spread,
            wide_baseline: caption_y + 56.0 + wide_node * 0.78,
            wide_node,
            caption_y,
            center_x: canvas.center().x,
        }
    }

    /// Baseline of the graph in the current act.
    pub fn baseline_at(&self, wide: bool) -> f32 {
        if wide {
            self.wide_baseline
        } else {
            self.baseline
        }
    }

    /// Edge length of a node box in the current act.
    pub fn node_at(&self, wide: bool) -> f32 {
        if wide { self.wide_node } else { self.node }
    }

    /// Centre of table cell `(row, col)`.
    pub fn cell_center(&self, row: usize, col: usize) -> Vec2 {
        Vec2::new(
            self.left + (col as f32 + 0.5) * self.cell,
            self.top - (row as f32 + 0.5) * self.cell,
        )
    }

    /// Centre of the column header above `col`.
    pub fn header_pos(&self, col: usize) -> Vec2 {
        Vec2::new(
            self.left + (col as f32 + 0.5) * self.cell,
            self.top + 0.5 * self.cell,
        )
    }

    /// Centre of the row label left of `row`.
    pub fn row_label(&self, row: usize) -> Vec2 {
        Vec2::new(
            self.left - 0.5 * self.cell,
            self.top - (row as f32 + 0.5) * self.cell,
        )
    }

    /// X of the node in column `col`; `wide` spreads the nodes over the window.
    pub fn column_x(&self, col: usize, nodes: usize, wide: bool) -> f32 {
        if wide {
            self.center_x - (nodes as f32 - 1.0) * self.spread * 0.5
                + col as f32 * self.spread
        } else {
            self.left + (col as f32 + 0.5) * self.cell
        }
    }

    /// Centre of the node in `col` of a graph with `nodes` nodes.
    pub fn node_pos(&self, col: usize, nodes: usize, wide: bool) -> Vec2 {
        Vec2::new(self.column_x(col, nodes, wide), self.baseline_at(wide))
    }
}

/// Background of one table cell.
#[derive(Component)]
pub struct CellBg {
    /// Table row.
    pub row: usize,
    /// Table column.
    pub col: usize,
}

/// Number inside one table cell.
#[derive(Component)]
pub struct CellText {
    /// Table row.
    pub row: usize,
    /// Table column.
    pub col: usize,
}

/// A column header or a row label.
#[derive(Component)]
pub enum Header {
    /// Base of graph node `col`.
    Col(usize),
    /// Query base of row `row`.
    Row(usize),
}

/// Base letter of one graph node.
#[derive(Component)]
pub struct NodeLabel {
    /// Node index in the graph.
    pub slot: usize,
}

/// Weight printed over one edge.
#[derive(Component)]
pub struct EdgeLabel {
    /// Index into the graph's edge list.
    pub slot: usize,
}

/// The consensus string under a finished graph.
#[derive(Component)]
pub struct ConsensusText;

/// Background of a cell that has not been filled yet: the theme's empty fill,
/// a touch translucent so the panel behind it shows through.
fn unfilled() -> Color {
    theme::UNFILLED.with_alpha(0.9)
}

/// Size of the weight printed over an arc.
const EDGE_SIZE: f32 = 11.0;

/// Size of the consensus line under the finished graph.
const CAPTION_SIZE: f32 = 20.0;

/// Cell fill for a score, ramped from the table's own lowest to highest.
///
/// Two-sided normalisation would paint every cell red here: the best score in
/// this scene is usually zero and everything else is negative, so the sign is
/// not the thing to read — the distance from the best is.
fn ramp(value: i32, low: i32, high: i32) -> Color {
    let span = (high - low).max(1) as f32;
    let t = (value - low) as f32 / span;
    theme::mix(theme::NEUTRAL, theme::POSITIVE, t)
}

/// Letter colour of one base, the same four hues as the other scenes.
fn base_color(base: u8) -> Color {
    match base {
        b'T' | b'U' => theme::BASE_COLORS[0],
        b'C' => theme::BASE_COLORS[1],
        b'A' => theme::BASE_COLORS[2],
        b'G' => theme::BASE_COLORS[3],
        _ => theme::TEXT,
    }
}

/// Spawns every entity of the scene: table, headers, graph pool, consensus row.
///
/// Every label starts empty here and is written by the sync systems; the point
/// of the spawn is to have the entity (and its component) in place. The text
/// goes through [`Run::draw`] so the first frame and every later one are placed
/// by the same baseline arithmetic as the rest of the screens.
fn render(ctx: &mut BuildCtx, trace: &PoaTrace, layout: PoaLayout) {
    let size = Vec2::splat(layout.cell * 0.94);
    for row in 0..layout.rows {
        for col in 0..layout.cols {
            let center = layout.cell_center(row, col);
            ctx.commands.spawn((
                Sprite::from_color(unfilled(), size),
                Transform::from_xyz(center.x, center.y, 0.0),
                CellBg { row, col },
                ViewMarker::Poa,
            ));
            Run::new("", Face::Mono, layout.text, theme::TEXT).draw(
                ctx,
                Vec2::new(
                    center.x,
                    textgfx::baseline_of_middle(center.y, Face::Mono, layout.text),
                ),
                Anchor::Center,
                (CellText { row, col }, ViewMarker::Poa),
            );
        }
        let at = layout.row_label(row);
        Run::new("", Face::Mono, layout.text, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(
                at.x,
                textgfx::baseline_of_middle(at.y, Face::Mono, layout.text),
            ),
            Anchor::Center,
            (Header::Row(row), ViewMarker::Poa),
        );
    }
    for col in 0..layout.cols {
        let at = layout.header_pos(col);
        Run::new("", Face::Mono, layout.text, theme::TEXT_SECONDARY).draw(
            ctx,
            Vec2::new(
                at.x,
                textgfx::baseline_of_middle(at.y, Face::Mono, layout.text),
            ),
            Anchor::Center,
            (Header::Col(col), ViewMarker::Poa),
        );
    }

    let nodes = trace
        .graphs
        .iter()
        .map(PoaGraph::node_count)
        .max()
        .unwrap_or(1);
    let edges = trace
        .graphs
        .iter()
        .map(|graph| graph.edges().len())
        .max()
        .unwrap_or(0);
    let node_size = (layout.node * 0.5).clamp(11.0, 22.0);
    for slot in 0..nodes {
        Run::new("", Face::Mono, node_size, theme::TEXT).draw(
            ctx,
            Vec2::new(0.0, textgfx::baseline_of_middle(0.0, Face::Mono, node_size)),
            Anchor::Center,
            (NodeLabel { slot }, ViewMarker::Poa),
        );
    }
    for slot in 0..edges {
        Run::new("", Face::Mono, EDGE_SIZE, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(0.0, textgfx::baseline_of_middle(0.0, Face::Mono, EDGE_SIZE)),
            Anchor::Center,
            (EdgeLabel { slot }, ViewMarker::Poa),
        );
    }
    Run::new("", Face::Ui, CAPTION_SIZE, theme::ACCENT).draw(
        ctx,
        Vec2::new(layout.center_x, layout.caption_y),
        Anchor::Center,
        (ConsensusText, ViewMarker::Poa),
    );
}

/// Cell fills; disjoint from `CellText` and `Header`.
type Cells<'w, 's> = Query<
    'w,
    's,
    (
        &'static CellBg,
        &'static mut Sprite,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    (Without<CellText>, Without<Header>),
>;

/// Numbers inside the table; disjoint from `Cells` and `Header`.
type CellTexts<'w, 's> = Query<
    'w,
    's,
    (
        &'static CellText,
        &'static mut Text2d,
        &'static mut TextColor,
        &'static mut Transform,
    ),
    (Without<CellBg>, Without<Header>),
>;

/// The two header rows; disjoint from the cells and their numbers.
type Headers<'w, 's> = Query<
    'w,
    's,
    (
        &'static Header,
        &'static mut Text2d,
        &'static mut TextColor,
        &'static mut Transform,
    ),
    (Without<CellBg>, Without<CellText>),
>;

/// Repaints the table: fills, numbers and the two headers.
pub fn sync_table(
    demo: Res<Demo>,
    playback: Res<Playback>,
    mut cells: Cells,
    mut texts: CellTexts,
    mut headers: Headers,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let trace = &state.trace;
    let layout = state.layout;
    let tick = playback.tick();
    let wide = state.wide(tick);
    let cols = trace.cols();

    for (cell, mut sprite, mut transform, mut visibility) in &mut cells {
        let filled = match state.order[cell.row * cols + cell.col] {
            Some(index) => index < trace.revealed_cells(tick),
            None => true,
        };
        *visibility = if wide || !filled {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        let value = trace.value(cell.row, cell.col);
        sprite.color = if filled {
            ramp(value, state.low, state.high)
        } else {
            unfilled()
        };
        let center = layout.cell_center(cell.row, cell.col);
        transform.translation.x = center.x;
        transform.translation.y = center.y;
    }

    for (cell, mut text, mut color, mut transform) in &mut texts {
        let filled = match state.order[cell.row * cols + cell.col] {
            Some(index) => index < trace.revealed_cells(tick),
            None => true,
        };
        let wanted = if filled && !wide {
            trace.value(cell.row, cell.col).to_string()
        } else {
            String::new()
        };
        if text.0 != wanted {
            text.0 = wanted;
        }
        color.0 = if trace.value(cell.row, cell.col) < 0 {
            theme::TEXT_SECONDARY
        } else {
            theme::TEXT
        };
        let center = layout.cell_center(cell.row, cell.col);
        textgfx::place(
            &mut transform,
            &text.0,
            Face::Mono,
            Vec2::new(
                center.x,
                textgfx::baseline_of_middle(center.y, Face::Mono, layout.text),
            ),
            Anchor::Center,
            layout.text,
        );
    }

    for (header, mut text, mut color, mut transform) in &mut headers {
        let (wanted, at) = match *header {
            Header::Col(col) => {
                let letter = trace.initial.base(trace.topo[col]).map_or('-', char::from);
                (
                    if wide {
                        String::new()
                    } else {
                        letter.to_string()
                    },
                    layout.header_pos(col),
                )
            }
            Header::Row(row) => {
                let letter = if row == 0 {
                    '-'
                } else {
                    trace.query.as_bytes()[row - 1] as char
                };
                (
                    if wide {
                        String::new()
                    } else {
                        letter.to_string()
                    },
                    layout.row_label(row),
                )
            }
        };
        if text.0 != wanted {
            text.0 = wanted;
        }
        color.0 = theme::TEXT_DIM;
        textgfx::place(
            &mut transform,
            &text.0,
            Face::Mono,
            Vec2::new(
                at.x,
                textgfx::baseline_of_middle(at.y, Face::Mono, layout.text),
            ),
            Anchor::Center,
            layout.text,
        );
    }
}

/// Repaints the node and edge labels of the graph on screen.
pub fn sync_graph(
    demo: Res<Demo>,
    playback: Res<Playback>,
    mut nodes: Query<
        (
            &NodeLabel,
            &mut Text2d,
            &mut TextColor,
            &mut TextFont,
            &mut Transform,
        ),
        Without<EdgeLabel>,
    >,
    mut edges: Query<
        (&EdgeLabel, &mut Text2d, &mut TextColor, &mut Transform),
        Without<NodeLabel>,
    >,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let trace = &state.trace;
    let layout = state.layout;
    let tick = playback.tick();
    let graph = trace.graph_at(tick);
    let topo = trace.topo_at(tick);
    let wide = state.wide(tick);
    let count = topo.len();
    let mut column = vec![0usize; graph.node_count()];
    for (index, node) in topo.iter().enumerate() {
        column[*node] = index;
    }

    for (label, mut text, mut color, mut font, mut transform) in &mut nodes {
        let shown = label.slot < graph.node_count() && label.slot != 0;
        let wanted = if shown {
            graph.base(label.slot).map_or('-', char::from).to_string()
        } else {
            String::new()
        };
        if text.0 != wanted {
            text.0 = wanted;
        }
        let size = (layout.node_at(wide) * 0.5).clamp(11.0, 22.0);
        font.font_size = size.into();
        let at =
            layout.node_pos(column.get(label.slot).copied().unwrap_or(0), count, wide);
        textgfx::place(
            &mut transform,
            &text.0,
            Face::Mono,
            Vec2::new(at.x, textgfx::baseline_of_middle(at.y, Face::Mono, size)),
            Anchor::Center,
            size,
        );
        let newest = trace
            .insert_at(tick)
            .is_some_and(|step| step.node == label.slot && !step.reused);
        color.0 = if newest {
            theme::WARM
        } else {
            graph.base(label.slot).map_or(theme::TEXT, base_color)
        };
    }

    for (label, mut text, mut color, mut transform) in &mut edges {
        let edge = graph.edges().get(label.slot);
        let wanted = edge
            .map(|edge| edge.seqs.count_ones())
            .filter(|weight| *weight > 1 && wide)
            .map(|weight| weight.to_string())
            .unwrap_or_default();
        if text.0 != wanted {
            text.0 = wanted;
        }
        color.0 = theme::TEXT_DIM;
        let Some(edge) = edge else {
            transform.translation = Vec3::new(0.0, 0.0, -1000.0);
            continue;
        };
        let from = column[edge.from];
        let to = column[edge.to];
        let node = layout.node_at(wide);
        let rim = Vec2::new(0.0, node * 0.5 + 1.0);
        let a = layout.node_pos(from, count, wide) + rim;
        let b = layout.node_pos(to, count, wide) + rim;
        let apex = arc_point(a, b, lift(from, to, node));
        textgfx::place(
            &mut transform,
            &text.0,
            Face::Mono,
            Vec2::new(
                apex.x,
                textgfx::baseline_of_middle(apex.y + 10.0, Face::Mono, EDGE_SIZE),
            ),
            Anchor::Center,
            EDGE_SIZE,
        );
    }
}

/// Lift of the arc over an edge that spans `to - from` columns.
///
/// Keeping the lift proportional to the node box is what stops the chain of
/// short edges from turning into a row of tall crescents over the table.
fn lift(from: usize, to: usize, node: f32) -> f32 {
    let span = to.abs_diff(from) as f32;
    (node * 0.5 + 5.0 * (span - 1.0).max(0.0)).min(node * 1.4)
}

/// Sample point of the quadratic curve between two node centres.
fn arc_point(from: Vec2, to: Vec2, lift: f32) -> Vec2 {
    let mid = (from + to) * 0.5;
    Vec2::new(mid.x, mid.y + lift * 0.5)
}

/// Samples one edge's curve.
const SEGMENTS: usize = 18;

/// Points along the edge between two node centres.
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

/// Draws one edge and, above `from`/`to` spans more than one column, an
/// arrowhead where it lands.
fn edge_arc(gizmos: &mut Gizmos, points: &[Vec2], color: Color, head: bool) {
    gizmos.linestrip_2d(points.iter().copied(), color);
    if !head {
        return;
    }
    let Some(target) = points.last() else {
        return;
    };
    let Some(before) = points.get(points.len().saturating_sub(2)) else {
        return;
    };
    let heading = (*target - *before).normalize_or_zero();
    for turn in [0.5_f32, -0.5] {
        let barb = Vec2::from_angle(turn).rotate(heading) * 5.0;
        gizmos.line_2d(*target, *target - barb, color);
    }
}

/// Draws the graph edges, the traceback path, the current cell and the
/// consensus thread.
pub fn sync_draw(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<crate::loc::Loc>,
    mut gizmos: Gizmos,
    mut caption: Query<(&ConsensusText, &mut Text2d, &mut TextColor, &mut Transform)>,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let trace = &state.trace;
    let layout = state.layout;
    let tick = playback.tick();
    let graph = trace.graph_at(tick);
    let topo = trace.topo_at(tick);
    let wide = state.wide(tick);
    let count = topo.len();
    let mut column = vec![0usize; graph.node_count()];
    for (index, node) in topo.iter().enumerate() {
        column[*node] = index;
    }

    // Node boxes: the start is a dot, every other node a square. A junction,
    // where two paths meet, gets a second ring — at table size the bypass arc
    // alone is too faint to announce that the graph has forked.
    let node = layout.node_at(wide);
    for (index, at) in topo.iter().enumerate() {
        let pos = layout.node_pos(index, count, wide);
        if *at == 0 {
            gizmos.circle_2d(pos, node * 0.18, theme::TEXT_DIM);
        } else {
            if graph.predecessors(*at).len() > 1 {
                gizmos.rect_2d(pos, Vec2::splat(node + 7.0), theme::ACCENT);
            }
            let newest = trace
                .insert_at(tick)
                .is_some_and(|step| step.node == *at && !step.reused);
            let color = if newest {
                theme::WARM
            } else {
                theme::TEXT_SECONDARY
            };
            gizmos.rect_2d(pos, Vec2::splat(node), color);
        }
    }

    // Edges: a second line carries how many sequences cross them.
    let rim = Vec2::new(0.0, node * 0.5 + 1.0);
    for edge in graph.edges() {
        let from = column[edge.from];
        let to = column[edge.to];
        let a = layout.node_pos(from, count, wide) + rim;
        let b = layout.node_pos(to, count, wide) + rim;
        let weight = edge.seqs.count_ones();
        let color = if weight > 1 {
            theme::ACCENT
        } else {
            theme::GAP
        };
        let points = curve(a, b, lift(from, to, node));
        edge_arc(&mut gizmos, &points, color, to.abs_diff(from) > 1 || wide);
        if weight > 1 {
            let heavy: Vec<Vec2> =
                points.iter().map(|point| *point + Vec2::Y * 2.5).collect();
            gizmos.linestrip_2d(heavy.iter().copied(), color);
        }
    }

    // The consensus path, once it is complete: the heaviest thread on the
    // graph. It hangs under the boxes so it never runs through the letters.
    if trace.is_answer(tick) {
        let thread = Vec2::NEG_Y * (node * 0.78);
        let heavy: Vec<Vec2> = trace
            .consensus
            .iter()
            .map(|at| layout.node_pos(column[*at], count, wide) + thread)
            .collect();
        gizmos.linestrip_2d(heavy.iter().copied(), theme::WARM);
        for pair in heavy.windows(2) {
            let heading = (pair[1] - pair[0]).normalize_or_zero();
            let target = pair[1] - heading * node * 0.3;
            for turn in [0.5_f32, -0.5] {
                let barb = Vec2::from_angle(turn).rotate(heading) * 8.0;
                gizmos.line_2d(target, target - barb, theme::WARM);
            }
        }
    }

    // The cell being filled, and the step being walked back.
    if tick <= trace.cells.len()
        && let Some(cell) = trace.cell_at(tick)
    {
        let center = layout.cell_center(cell.row, cell.col);
        gizmos.rect_2d(center, Vec2::splat(layout.cell * 0.94), theme::ACCENT);
    }

    let shown = trace.revealed_path(tick);
    if shown > 0 && !wide {
        let mut points = vec![layout.cell_center(0, 0)];
        for step in trace.walk.iter().take(shown) {
            points.push(layout.cell_center(step.row, step.col));
        }
        gizmos.linestrip_2d(points.iter().copied(), theme::WARM);
        for point in points.iter().skip(1) {
            gizmos.circle_2d(*point, layout.cell * 0.16, theme::WARM);
        }
    }

    // The consensus row under the graph, once the write-back is done.
    for (_, mut text, mut color, mut transform) in &mut caption {
        let wanted = if trace.is_answer(tick) {
            format!(
                "{}  {} · {}",
                CONSENSUS.get(loc.lang),
                trace.consensus_string(),
                trace.consensus_score
            )
        } else if wide {
            GRAPH_DONE.get(loc.lang).to_owned()
        } else {
            String::new()
        };
        if text.0 != wanted {
            text.0 = wanted;
        }
        color.0 = if trace.is_answer(tick) {
            theme::ACCENT
        } else {
            theme::TEXT_DIM
        };
        // The line changes width as the consensus grows, and it is centred, so
        // its box has to be walked back to the middle every tick.
        textgfx::place(
            &mut transform,
            &text.0,
            Face::Ui,
            Vec2::new(layout.center_x, layout.caption_y),
            Anchor::Center,
            CAPTION_SIZE,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demo(id: &str) -> Demo {
        Demo::new(&Options {
            scene: Some("poa".to_owned()),
            example: Some(id.to_owned()),
            ..Default::default()
        })
    }

    fn frame() -> Frame {
        Frame::of(Vec2::new(1600.0, 900.0), PAGE)
    }

    #[test]
    fn the_layout_keeps_the_table_inside_the_canvas() {
        let frame = frame();
        let layout = PoaLayout::compute(&frame, 13, 13, 17);
        let left = layout.left - layout.cell;
        let right = layout.left + layout.cols as f32 * layout.cell;
        let bottom = layout.top - layout.rows as f32 * layout.cell;
        assert!(left > frame.main.min.x, "gutter off screen: {left}");
        assert!(right < frame.main.max.x, "table off screen: {right}");
        assert!(bottom > frame.main.min.y, "table under the canvas");
        // The block is centred in the canvas: the graph sits in the band over
        // the table, and neither reaches past the canvas' edges.
        assert!(layout.top < frame.head, "table starts under the heading");
        assert!(layout.baseline > layout.top, "graph sits over the table");
        assert!(
            layout.baseline + layout.node * 1.4 < frame.main.max.y,
            "the arcs hit the top of the canvas"
        );
    }

    #[test]
    fn the_graph_sits_over_its_own_column() {
        let layout = PoaLayout::compute(&frame(), 13, 13, 17);
        for col in [0, 3, 12] {
            assert!(
                (layout.node_pos(col, 13, false).x - layout.cell_center(0, col).x).abs()
                    < 1e-3
            );
        }
        let wide = layout.node_pos(0, 17, true).x;
        assert!(wide < layout.node_pos(16, 17, true).x);
    }

    #[test]
    fn the_graph_spreads_out_when_the_table_steps_aside() {
        let frame = frame();
        let layout = PoaLayout::compute(&frame, 13, 13, 17);
        assert!(layout.node_at(true) > layout.node_at(false) * 1.5);
        assert!(
            layout.baseline_at(true) < layout.baseline_at(false),
            "the graph drops to the middle of the canvas"
        );
        let first = layout.node_pos(0, 17, true).x - layout.node_at(true) * 0.5;
        let last = layout.node_pos(16, 17, true).x + layout.node_at(true) * 0.5;
        assert!(first > frame.main.min.x, "first node off screen: {first}");
        assert!(last < frame.main.max.x, "last node off screen: {last}");
        // The consensus thread hangs under the boxes and the line under the
        // thread: 40 px of daylight between them, so the two never touch.
        let thread = layout.baseline_at(true) - layout.node_at(true) * 0.78;
        assert!(
            thread - layout.caption_y > 40.0,
            "consensus line hits the thread: {thread} over {}",
            layout.caption_y
        );
        assert!(
            layout.caption_y > frame.main.min.y,
            "caption under the canvas"
        );
    }

    #[test]
    fn the_phases_run_fill_trace_write_consensus() {
        let demo = demo("poa-runs");
        let trace = EXAMPLES[0].trace();
        let fill = trace.cells.len();
        let walk = trace.walk.len();
        assert_eq!(demo.phase(0), Phase::Fill);
        assert_eq!(demo.phase(fill), Phase::Fill);
        assert_eq!(demo.phase(fill + 1), Phase::Trace);
        assert_eq!(demo.phase(fill + walk), Phase::Trace);
        assert_eq!(demo.phase(fill + walk + 1), Phase::Insert);
        assert_eq!(demo.phase(trace.timeline_len() - 1), Phase::Consensus);
    }

    #[test]
    fn the_first_frame_asks_the_question() {
        let demo = demo("poa-runs");
        let zh = demo.narration(0, Lang::Zh);
        let en = demo.narration(0, Lang::En);
        assert!(zh.contains('？'), "{zh}");
        assert!(en.contains('?'), "{en}");
    }

    #[test]
    fn the_panel_counts_ties_and_weight() {
        let demo = demo("poa-runs");
        let first = demo.stats(0, Lang::En);
        assert_eq!(first[0], "sequences 2");
        assert_eq!(first[2], "ties 70");
        let last = demo.stats(demo.timeline_len() - 1, Lang::En);
        assert!(last[3].starts_with("consensus "), "{}", last[3]);
        assert!(!last[3].ends_with(" 0"), "{}", last[3]);
    }

    #[test]
    fn the_last_tick_names_the_consensus() {
        let demo = demo("poa-third");
        let last = demo.timeline_len() - 1;
        let line = demo.narration(last, Lang::Zh);
        assert!(line.contains("GACTTACAG"), "{line}");
    }
}
