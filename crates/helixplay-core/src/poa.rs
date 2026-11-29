//! Partial order alignment: a sequence aligned into a graph of the ones before
//! it, and the graph grown by the path it took.
//!
//! Reference: `POA-POST`. Flattening a multiple alignment into rows and columns
//! forces a choice that the data does not make: when one sequence inserts a run
//! of `T` and another a run of `A`, the gaps can go anywhere, and every placement
//! scores the same. The flattened table has to pick one — the example shipped
//! here has seventy tied optima — and every later sequence is then aligned
//! against that arbitrary choice.
//!
//! The partial order graph keeps both runs. A node is one base; an edge is a
//! predecessor step, labelled with the sequences that cross it. A base can have
//! several predecessors, so the graph is a DAG, not a sequence.
//!
//! Aligning a sequence to that graph is the same table as before, with one
//! change deep in the loop: the *diagonal* (align) and the *left* (skip a graph
//! node) moves have to consider every predecessor of the node, while the *up*
//! move (skip a query base) still has exactly one neighbour — the same cell
//! one row above. That asymmetry is the whole algorithm.
//!
//! Once the path is known the sequence is written back into the graph: a base
//! that lines up with a node of the same letter reuses it, anything else becomes
//! a new node, and each step adds an edge carrying that sequence's label. The
//! fourth act walks the finished graph and reports the heaviest path — the
//! consensus — as the sum of the edge weights it crosses.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::score::Scoring;

/// Marker base of the synthetic start node, index 0 in every graph.
pub const START: u8 = b'^';

/// Price list this scene uses: `+1` match, `-3` mismatch, `-1` gap.
///
/// A gap pair costs less than one mismatch, which is what makes the two runs in
/// the built-in example tie: the middle of the pair is never matched base by
/// base. With the textbook `+1/-1/-1` the same pair has a single optimum and the
/// screen has nothing to show.
pub const SCORING: Scoring = Scoring {
    hit: 1,
    miss: -3,
    gap: -1,
    matrix: None,
};

/// One directed edge between two nodes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PoaEdge {
    /// Index of the source node.
    pub from: usize,
    /// Index of the target node.
    pub to: usize,
    /// Bit `i` is set when sequence `i` crosses this edge.
    pub seqs: u64,
}

/// Bases and edges of one partial order graph.
///
/// Node 0 is the synthetic start: it carries no base and has no predecessors,
/// so every sequence begins at the same place and the drawing has one left end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PoaGraph {
    bases: Vec<u8>,
    edges: Vec<PoaEdge>,
}

impl PoaGraph {
    /// A graph holding only the start node.
    pub fn new() -> Self {
        Self {
            bases: vec![START],
            edges: Vec::new(),
        }
    }

    /// Base of every node, start included.
    pub fn bases(&self) -> &[u8] {
        &self.bases
    }

    /// Every edge, in the order the edges were first added.
    pub fn edges(&self) -> &[PoaEdge] {
        &self.edges
    }

    /// Number of nodes, start included.
    pub fn node_count(&self) -> usize {
        self.bases.len()
    }

    /// Base of `node`; `None` for the start node.
    pub fn base(&self, node: usize) -> Option<u8> {
        match node {
            0 => None,
            _ => self.bases.get(node).copied(),
        }
    }

    /// Predecessors of `node`, in edge order.
    pub fn predecessors(&self, node: usize) -> Vec<usize> {
        self.edges
            .iter()
            .filter(|edge| edge.to == node)
            .map(|edge| edge.from)
            .collect()
    }

    /// Successors of `node`, in edge order.
    pub fn successors(&self, node: usize) -> Vec<usize> {
        self.edges
            .iter()
            .filter(|edge| edge.from == node)
            .map(|edge| edge.to)
            .collect()
    }

    /// How many sequences cross the edge `from -> to`; zero when it is absent.
    pub fn weight(&self, from: usize, to: usize) -> u32 {
        self.edges
            .iter()
            .find(|edge| edge.from == from && edge.to == to)
            .map_or(0, |edge| edge.seqs.count_ones())
    }

    /// Every node ordered so that a node always follows its predecessors.
    ///
    /// Ties go to the lower node index, which keeps the order stable across
    /// runs and puts the branch that was inserted first on the left.
    pub fn topological_order(&self) -> Vec<usize> {
        let mut indegree = vec![0usize; self.bases.len()];
        for edge in &self.edges {
            indegree[edge.to] += 1;
        }
        let mut ready: BinaryHeap<Reverse<usize>> = indegree
            .iter()
            .enumerate()
            .filter(|(_, count)| **count == 0)
            .map(|(node, _)| Reverse(node))
            .collect();
        let mut order = Vec::with_capacity(self.bases.len());
        while let Some(Reverse(node)) = ready.pop() {
            order.push(node);
            for next in self.successors(node) {
                indegree[next] -= 1;
                if indegree[next] == 0 {
                    ready.push(Reverse(next));
                }
            }
        }
        order
    }

    /// Appends a node carrying `base`.
    fn add_node(&mut self, base: u8) -> usize {
        self.bases.push(base);
        self.bases.len() - 1
    }

    /// Adds an edge, or records `seq` on the edge that already exists.
    fn link(&mut self, from: usize, to: usize, seq: usize) {
        let bit = 1u64 << seq;
        match self
            .edges
            .iter_mut()
            .find(|edge| edge.from == from && edge.to == to)
        {
            Some(edge) => edge.seqs |= bit,
            None => self.edges.push(PoaEdge {
                from,
                to,
                seqs: bit,
            }),
        }
    }
}

impl Default for PoaGraph {
    fn default() -> Self {
        Self::new()
    }
}

/// The move that filled a cell: which of the three neighbours it came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    /// Diagonal: this query base is aligned to this graph node.
    Align,
    /// Up: the query base is left out, the node stays where it is.
    GapInGraph,
    /// Left: the graph node is left out, the query prefix stays where it is.
    GapInQuery,
}

/// One scored neighbour of a cell, kept for the run-time narration.
#[derive(Clone, Copy, Debug)]
pub struct Candidate {
    /// Which move this candidate stands for.
    pub step: Move,
    /// Predecessor node the move came from; `None` only when it is the start.
    pub from: Option<usize>,
    /// Score of that neighbour plus the price of the move.
    pub value: i32,
}

/// One filled cell of the graph table.
#[derive(Clone, Debug)]
pub struct Cell {
    /// Query prefix length, `1..=query.len()`.
    pub row: usize,
    /// Column index, `1..graph node count`; column 0 is the start.
    pub col: usize,
    /// Graph node this column stands for.
    pub node: usize,
    /// Best score reaching this cell.
    pub value: i32,
    /// The move that produced it.
    pub step: Move,
    /// The neighbour it came from.
    pub from: Option<usize>,
    /// Best candidate per move, indexed by `Move as usize`; `None` when the
    /// move is not available in this cell.
    pub candidates: [Option<Candidate>; 3],
}

/// One step of the traceback, as a move on the table.
#[derive(Clone, Debug)]
pub struct WalkStep {
    /// Query prefix length after the move.
    pub row: usize,
    /// Column after the move.
    pub col: usize,
    /// The move that got here.
    pub step: Move,
    /// Row the move started from.
    pub from_row: usize,
    /// Column the move started from.
    pub from_col: usize,
}

/// One step of writing the query back into the graph.
#[derive(Clone, Debug)]
pub struct PoaStep {
    /// Query base, counted from zero.
    pub row: usize,
    /// Node this base ends up on: an existing one, or a new one.
    pub node: usize,
    /// True when an existing node of the same base was reused.
    pub reused: bool,
    /// Node the previous base sits on, start for the first one.
    pub from: usize,
}

/// One node scored while looking for the heaviest path.
#[derive(Clone, Debug)]
pub struct ConsensusStep {
    /// Node being scored.
    pub node: usize,
    /// Heaviest total reaching this node, start included.
    pub score: i32,
    /// Node the heaviest edge comes from; `None` only for the start.
    pub from: Option<usize>,
    /// How many sequences cross the chosen edge.
    pub weight: u32,
}

/// Everything the viewer replays for one sequence going into one graph.
#[derive(Clone, Debug)]
pub struct PoaTrace {
    /// Number of sequences already in the graph before this one.
    pub settled: usize,
    /// The sequence being aligned, no whitespace.
    pub query: String,
    /// The graph as it stands before the alignment.
    pub initial: PoaGraph,
    /// Nodes in topological order; `topo[0]` is the start.
    pub topo: Vec<usize>,
    /// Column of every node, the inverse of `topo`.
    pub column: Vec<usize>,
    /// Scores, row-major over `(query.len() + 1) x topo.len()`.
    pub grid: Vec<i32>,
    /// Cells in fill order: one column after another, top to bottom.
    pub cells: Vec<Cell>,
    /// The node each query base ended up aligned to; `None` for a base the
    /// path left out.
    pub path: Vec<Option<usize>>,
    /// The traceback move by move, starting from the cell after the origin.
    pub walk: Vec<WalkStep>,
    /// Node the best path ends on.
    pub end: usize,
    /// The graph after each inserted base; `graphs[0]` is `initial`.
    pub graphs: Vec<PoaGraph>,
    /// Topological order of each snapshot in `graphs`.
    pub topos: Vec<Vec<usize>>,
    /// One step per query base, in sequence order.
    pub inserts: Vec<PoaStep>,
    /// Nodes on the heaviest path, start excluded.
    pub consensus: Vec<usize>,
    /// One step per node, in topological order, start excluded.
    pub consensus_steps: Vec<ConsensusStep>,
    /// Weight the consensus path collects.
    pub consensus_score: i32,
    /// How many alignments tie for the best score. This is the number that
    /// makes the screen worth drawing: the flattened table has to pick one.
    pub optimal: u64,
    /// Rows of the table, `query.len() + 1`.
    pub rows: usize,
}

impl PoaTrace {
    /// Columns of the table, one per graph node.
    pub fn cols(&self) -> usize {
        self.topo.len()
    }

    /// Score at `(row, col)`; borders are filled before the first tick.
    pub fn value(&self, row: usize, col: usize) -> i32 {
        self.grid[row * self.cols() + col]
    }

    /// Number of cells filled by `tick`.
    pub fn revealed_cells(&self, tick: usize) -> usize {
        tick.min(self.cells.len())
    }

    /// Number of traceback moves shown by `tick`.
    pub fn revealed_path(&self, tick: usize) -> usize {
        tick.saturating_sub(self.cells.len()).min(self.walk.len())
    }

    /// Number of bases written back by `tick`.
    pub fn revealed_inserts(&self, tick: usize) -> usize {
        tick.saturating_sub(self.cells.len() + self.walk.len())
            .min(self.inserts.len())
    }

    /// Number of nodes scored by `tick`.
    pub fn revealed_consensus(&self, tick: usize) -> usize {
        tick.saturating_sub(self.cells.len() + self.walk.len() + self.inserts.len())
            .min(self.consensus_steps.len())
    }

    /// Total ticks: the question, the fill, the traceback, the write-back, the
    /// heaviest path, and one last tick that reports it.
    pub fn timeline_len(&self) -> usize {
        1 + self.cells.len()
            + self.walk.len()
            + self.inserts.len()
            + self.consensus_steps.len()
            + 1
    }

    /// True on the last tick, where the consensus path is on screen.
    pub fn is_answer(&self, tick: usize) -> bool {
        tick + 1 >= self.timeline_len()
    }

    /// Graph shown at `tick`: the one being aligned against until the write-back
    /// starts, then the one built so far.
    pub fn graph_at(&self, tick: usize) -> &PoaGraph {
        let inserted = self.revealed_inserts(tick);
        &self.graphs[inserted]
    }

    /// Topological order of the graph shown at `tick`, which is the column
    /// order the viewer lays the nodes out in.
    pub fn topo_at(&self, tick: usize) -> &[usize] {
        let inserted = self.revealed_inserts(tick);
        &self.topos[inserted]
    }

    /// Cell filled at `tick`, while the fill is running.
    pub fn cell_at(&self, tick: usize) -> Option<&Cell> {
        let filled = self.revealed_cells(tick);
        filled
            .checked_sub(1)
            .and_then(|index| self.cells.get(index))
    }

    /// Insertion step shown at `tick`, while the write-back is running.
    pub fn insert_at(&self, tick: usize) -> Option<&PoaStep> {
        let shown = self.revealed_inserts(tick);
        shown
            .checked_sub(1)
            .and_then(|index| self.inserts.get(index))
    }

    /// Consensus sequence: the bases on the heaviest path.
    pub fn consensus_string(&self) -> String {
        let graph = self.graphs.last().expect("a trace always has a graph");
        self.consensus
            .iter()
            .filter_map(|node| graph.base(*node))
            .map(char::from)
            .collect()
    }
}

/// One built-in example: the reads already in the graph and the one going in.
pub struct PoaExample {
    /// Stable id for `--example`.
    pub id: &'static str,
    /// Name in the HUD subtitle.
    pub zh: &'static str,
    /// Name in the HUD subtitle.
    pub en: &'static str,
    /// Sequences already merged, in insertion order.
    pub settled: &'static [&'static str],
    /// Sequence this screen aligns into that graph.
    pub query: &'static str,
}

impl PoaExample {
    /// Builds the graph and replays one sequence into it.
    pub fn trace(&self) -> PoaTrace {
        build(self.settled, self.query)
    }
}

/// The two shapes worth showing: a pair that ties, and a third read that breaks
/// the tie.
pub static EXAMPLES: &[PoaExample] = &[
    PoaExample {
        id: "poa-runs",
        zh: "两段等长",
        en: "Two runs",
        settled: &["CCGCTTTTCCGC"],
        query: "CCGCAAAACCGC",
    },
    PoaExample {
        id: "poa-third",
        zh: "第三条 read",
        en: "Third read",
        settled: &["GACTTACAG", "GACAACAG"],
        query: "GACTTACAG",
    },
];

/// Looks an example up by id.
pub fn example(id: &str) -> Option<&'static PoaExample> {
    EXAMPLES.iter().find(|example| example.id == id)
}

/// Builds the graph from `settled`, aligns `query` into it and writes it back.
pub fn build(settled: &[&str], query: &str) -> PoaTrace {
    let sequences: Vec<&[u8]> = settled.iter().map(|seq| seq.as_bytes()).collect();
    let mut graph = PoaGraph::new();
    for (index, bases) in sequences.iter().enumerate() {
        if index == 0 {
            let mut previous = 0;
            for &base in *bases {
                let node = graph.add_node(base);
                graph.link(previous, node, index);
                previous = node;
            }
        } else {
            let alignment = align(&graph, bases, SCORING);
            write_back(&mut graph, bases, &alignment.path, index, &mut Vec::new());
        }
    }

    let query = query.to_ascii_uppercase();
    let bases = query.as_bytes();
    let rows = bases.len() + 1;
    let alignment = align(&graph, bases, SCORING);
    let initial = graph.clone();
    let mut graphs = vec![graph.clone()];
    let inserts = write_back(
        &mut graph,
        bases,
        &alignment.path,
        sequences.len(),
        &mut graphs,
    );
    let current = graph;
    let (consensus, consensus_steps, consensus_score) = heaviest_path(&current);
    let topos = graphs.iter().map(PoaGraph::topological_order).collect();

    PoaTrace {
        settled: sequences.len(),
        query,
        initial,
        topo: alignment.topo,
        column: alignment.column,
        grid: alignment.grid,
        cells: alignment.cells,
        path: alignment.path,
        walk: alignment.walk,
        end: alignment.end,
        graphs,
        topos,
        inserts,
        consensus,
        consensus_steps,
        consensus_score,
        optimal: alignment.optimal,
        rows,
    }
}

/// Scores every cell of the graph table and walks the best path back.
struct Alignment {
    topo: Vec<usize>,
    column: Vec<usize>,
    grid: Vec<i32>,
    cells: Vec<Cell>,
    path: Vec<Option<usize>>,
    walk: Vec<WalkStep>,
    end: usize,
    optimal: u64,
}

/// The dynamic programming step: one column per node, in topological order.
fn align(graph: &PoaGraph, query: &[u8], scoring: Scoring) -> Alignment {
    let topo = graph.topological_order();
    let cols = topo.len();
    let rows = query.len() + 1;
    let mut column = vec![0usize; graph.node_count()];
    for (index, node) in topo.iter().enumerate() {
        column[*node] = index;
    }

    let mut grid = vec![0i32; rows * cols];
    let mut counts = vec![0u64; rows * cols];
    let mut moves = vec![(Move::GapInQuery, None); rows * cols];
    counts[0] = 1;
    // Column 0 is the start node: the query prefix hangs off it one gap at a time.
    for row in 1..rows {
        grid[row * cols] = grid[(row - 1) * cols] + scoring.gap;
        counts[row * cols] = counts[(row - 1) * cols];
    }

    let mut cells = Vec::with_capacity((rows - 1) * (cols - 1));
    for col in 1..cols {
        let node = topo[col];
        let preds = graph.predecessors(node);

        // Row 0: no query base yet, so the node is reached by skipping into it.
        let mut skip_best: Option<Candidate> = None;
        for pred in &preds {
            let value = grid[column[*pred]] + scoring.gap;
            if skip_best.is_none_or(|best| value > best.value) {
                skip_best = Some(Candidate {
                    step: Move::GapInQuery,
                    from: Some(*pred),
                    value,
                });
            }
        }
        let winner = skip_best.expect("every node but the start has a predecessor");
        grid[col] = winner.value;
        moves[col] = (winner.step, winner.from);
        for pred in &preds {
            if grid[column[*pred]] + scoring.gap == winner.value {
                counts[col] = counts[col].saturating_add(counts[column[*pred]]);
            }
        }

        let base = graph.base(node).expect("columns 1.. are graph nodes");
        for row in 1..rows {
            let here = row * cols + col;
            let mut candidates = [None; 3];

            let mut align_best: Option<Candidate> = None;
            for pred in &preds {
                let value = grid[(row - 1) * cols + column[*pred]]
                    + scoring.pair(query[row - 1], base);
                if align_best.is_none_or(|best| value > best.value) {
                    align_best = Some(Candidate {
                        step: Move::Align,
                        from: Some(*pred),
                        value,
                    });
                }
            }
            candidates[Move::Align as usize] = align_best;

            candidates[Move::GapInGraph as usize] = Some(Candidate {
                step: Move::GapInGraph,
                from: None,
                value: grid[(row - 1) * cols + col] + scoring.gap,
            });

            let mut left_best: Option<Candidate> = None;
            for pred in &preds {
                let value = grid[row * cols + column[*pred]] + scoring.gap;
                if left_best.is_none_or(|best| value > best.value) {
                    left_best = Some(Candidate {
                        step: Move::GapInQuery,
                        from: Some(*pred),
                        value,
                    });
                }
            }
            candidates[Move::GapInQuery as usize] = left_best;

            // Ties go to the earlier move: matching a base beats leaving it
            // out, which keeps the path on the graph wherever it can be.
            let mut winner = align_best.expect("every node has a predecessor");
            for candidate in candidates.iter().flatten().skip(1) {
                if candidate.value > winner.value {
                    winner = *candidate;
                }
            }
            grid[here] = winner.value;
            moves[here] = (winner.step, winner.from);
            for candidate in candidates.iter().flatten() {
                if candidate.value == winner.value {
                    let source = source_index(&column, cols, row, col, *candidate);
                    counts[here] = counts[here].saturating_add(counts[source]);
                }
            }
            cells.push(Cell {
                row,
                col,
                node,
                value: winner.value,
                step: winner.step,
                from: winner.from,
                candidates,
            });
        }
    }

    let last = (rows - 1) * cols;
    let best = (0..cols).map(|col| grid[last + col]).max().unwrap_or(0);
    let end_col = (0..cols)
        .find(|col| grid[last + col] == best)
        .expect("the last row always has a column");
    let optimal = (0..cols)
        .filter(|col| grid[last + col] == best)
        .map(|col| counts[last + col])
        .fold(0u64, |sum, count| sum.saturating_add(count));

    let (path, walk) = walk_back(&moves, &column, &topo, cols, rows, end_col);
    let end = topo[end_col];
    Alignment {
        topo,
        column,
        grid,
        cells,
        path,
        walk,
        end,
        optimal,
    }
}

/// Index of the cell a candidate came from.
fn source_index(
    column: &[usize],
    cols: usize,
    row: usize,
    col: usize,
    candidate: Candidate,
) -> usize {
    match candidate.step {
        Move::Align => {
            (row - 1) * cols + column[candidate.from.expect("align came from a node")]
        }
        Move::GapInGraph => (row - 1) * cols + col,
        Move::GapInQuery => {
            row * cols + column[candidate.from.expect("skip came from a node")]
        }
    }
}

/// Follows the chosen moves from the last cell back to the start.
fn walk_back(
    moves: &[(Move, Option<usize>)],
    column: &[usize],
    topo: &[usize],
    cols: usize,
    rows: usize,
    end_col: usize,
) -> (Vec<Option<usize>>, Vec<WalkStep>) {
    let mut path = vec![None; rows.saturating_sub(1)];
    let mut walk = Vec::new();
    let mut row = rows - 1;
    let mut col = end_col;
    let mut guard = rows * cols;
    while (row > 0 || col > 0) && guard > 0 {
        guard -= 1;
        let (step, from) = moves[row * cols + col];
        let pred_col = from.map_or(0, |node| column[node]);
        let (next_row, next_col) = match step {
            Move::Align => {
                path[row - 1] = Some(topo[col]);
                (row - 1, pred_col)
            }
            Move::GapInGraph => (row - 1, col),
            Move::GapInQuery => (row, pred_col),
        };
        walk.push(WalkStep {
            row: next_row,
            col: next_col,
            step,
            from_row: row,
            from_col: col,
        });
        row = next_row;
        col = next_col;
    }
    walk.reverse();
    (path, walk)
}

/// Writes one sequence into the graph along the path the table chose, keeping a
/// snapshot of the graph after every base.
fn write_back(
    graph: &mut PoaGraph,
    query: &[u8],
    path: &[Option<usize>],
    seq: usize,
    snapshots: &mut Vec<PoaGraph>,
) -> Vec<PoaStep> {
    let mut steps = Vec::with_capacity(query.len());
    let mut previous = 0;
    for (row, &base) in query.iter().enumerate() {
        let aligned = path.get(row).copied().flatten();
        let reused = aligned.filter(|node| graph.base(*node) == Some(base));
        let node = match reused {
            Some(node) => node,
            None => graph.add_node(base),
        };
        graph.link(previous, node, seq);
        steps.push(PoaStep {
            row,
            node,
            reused: reused.is_some(),
            from: previous,
        });
        snapshots.push(graph.clone());
        previous = node;
    }
    steps
}

/// Heaviest path through the graph: for each node, the best edge into it, then
/// the node with the largest total.
fn heaviest_path(graph: &PoaGraph) -> (Vec<usize>, Vec<ConsensusStep>, i32) {
    let topo = graph.topological_order();
    if topo.len() < 2 {
        return (Vec::new(), Vec::new(), 0);
    }
    let mut score = vec![0i32; graph.node_count()];
    let mut from: Vec<Option<usize>> = vec![None; graph.node_count()];
    let mut steps = Vec::with_capacity(topo.len().saturating_sub(1));
    for node in topo.iter().skip(1) {
        let mut best: Option<(i32, u32, usize)> = None;
        for pred in graph.predecessors(*node) {
            let weight = graph.weight(pred, *node);
            let total = score[pred] + weight as i32;
            let better = match best {
                None => true,
                Some((value, heaviest, _)) => {
                    total > value || (total == value && weight > heaviest)
                }
            };
            if better {
                best = Some((total, weight, pred));
            }
        }
        let (total, weight, pred) =
            best.expect("every node but the start has a predecessor");
        score[*node] = total;
        from[*node] = Some(pred);
        steps.push(ConsensusStep {
            node: *node,
            score: total,
            from: Some(pred),
            weight,
        });
    }

    let end = topo.iter().skip(1).fold(topo[1], |best, node| {
        if score[*node] > score[best] {
            *node
        } else {
            best
        }
    });
    let mut nodes = Vec::new();
    let mut current = Some(end);
    while let Some(node) = current {
        if node != 0 {
            nodes.push(node);
        }
        current = from[node];
    }
    nodes.reverse();
    (nodes, steps, score[end])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn graph_of(seq: &str) -> PoaGraph {
        build(&[seq], "").initial
    }

    #[test]
    fn the_first_sequence_becomes_a_chain() {
        let graph = graph_of("ACGT");
        assert_eq!(graph.node_count(), 5);
        assert_eq!(graph.edges().len(), 4);
        for edges in graph.edges() {
            assert_eq!(edges.seqs, 1);
        }
        assert_eq!(graph.topological_order(), vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn topological_order_follows_every_edge() {
        let trace = build(&["GACTTACAG", "GACAACAG"], "GACTTACAG");
        let graph = trace.graphs.last().unwrap();
        let order = graph.topological_order();
        let mut column = vec![0usize; graph.node_count()];
        for (index, node) in order.iter().enumerate() {
            column[*node] = index;
        }
        for edge in graph.edges() {
            assert!(
                column[edge.from] < column[edge.to],
                "edge {} -> {} runs backwards",
                edge.from,
                edge.to
            );
        }
    }

    #[test]
    fn every_sequence_can_be_walked_back_out_of_the_graph() {
        let settled = ["GACTTACAG", "GACAACAG"];
        let trace = build(&settled, "GACTTACAG");
        let graph = trace.graphs.last().unwrap();
        let mut expected: Vec<&str> = settled.to_vec();
        expected.push("GACTTACAG");
        for (seq, want) in expected.iter().enumerate() {
            let mut node = 0;
            let mut spelled = String::new();
            while let Some(next) = graph
                .successors(node)
                .into_iter()
                .find(|to| edge_has(graph, node, *to, seq))
            {
                spelled.push(graph.base(next).expect("a base") as char);
                node = next;
            }
            assert_eq!(&spelled, want, "sequence {seq}");
        }
    }

    fn edge_has(graph: &PoaGraph, from: usize, to: usize, seq: usize) -> bool {
        graph.edges().iter().any(|edge| {
            edge.from == from && edge.to == to && edge.seqs & (1 << seq) != 0
        })
    }

    #[test]
    fn the_fill_visits_every_cell_once() {
        let trace = build(&["CCGCTTTTCCGC"], "CCGCAAAACCGC");
        assert_eq!(trace.cells.len(), (trace.rows - 1) * (trace.cols() - 1));
        let mut seen = vec![false; trace.rows * trace.cols()];
        for cell in &trace.cells {
            let index = cell.row * trace.cols() + cell.col;
            assert!(!seen[index], "cell {:?} filled twice", (cell.row, cell.col));
            seen[index] = true;
        }
    }

    #[test]
    fn the_traceback_only_aligns_bases_it_can_place() {
        let trace = build(&["CCGCTTTTCCGC"], "CCGCAAAACCGC");
        for (row, aligned) in trace.path.iter().enumerate() {
            if let Some(node) = aligned {
                assert_eq!(
                    trace.initial.base(*node),
                    Some(trace.query.as_bytes()[row]),
                    "row {row} is aligned to a different base"
                );
            }
        }
        // The four `A` bases are left out of the path — they line up with
        // nothing — but the write-back still puts them in the graph.
        assert_eq!(trace.path.iter().filter(|step| step.is_none()).count(), 4);
        assert_eq!(
            trace.graphs.last().unwrap().node_count(),
            trace.initial.node_count() + 4
        );
    }

    #[test]
    fn the_article_pair_has_seventy_optimal_alignments() {
        let trace = build(&["CCGCTTTTCCGC"], "CCGCAAAACCGC");
        assert_eq!(trace.optimal, 70);
        assert_eq!(trace.value(trace.rows - 1, trace.column[trace.end]), 0);
    }

    #[test]
    fn inserting_the_second_read_shares_the_flanks() {
        let trace = build(&["CCGCTTTTCCGC"], "CCGCAAAACCGC");
        let graph = trace.graphs.last().unwrap();
        // The first two edges of the chain are crossed by both sequences.
        assert_eq!(graph.weight(0, 1), 2);
        assert_eq!(graph.weight(1, 2), 2);
        assert_eq!(trace.inserts.len(), trace.query.len());
        assert!(trace.inserts.iter().any(|step| step.reused));
        assert!(trace.inserts.iter().any(|step| !step.reused));
    }

    #[test]
    fn a_forked_node_has_two_predecessors() {
        let trace = build(&["GACTTACAG", "GACAACAG"], "GACTTACAG");
        let graph = trace.graphs.last().unwrap();
        let forked = (0..graph.node_count())
            .find(|node| graph.predecessors(*node).len() > 1)
            .expect("the second read forks the graph");
        assert!(graph.predecessors(forked).len() >= 2);
    }

    #[test]
    fn fill_and_traceback_never_share_a_tick() {
        let trace = build(&["CCGCTTTTCCGC"], "CCGCAAAACCGC");
        let fill = trace.cells.len();
        assert_eq!(trace.revealed_path(fill), 0);
        assert_eq!(trace.revealed_path(fill + 1), 1);
        assert_eq!(trace.revealed_cells(fill), fill);
        assert_eq!(trace.revealed_inserts(fill + trace.walk.len()), 0);
        assert_eq!(trace.revealed_inserts(fill + trace.walk.len() + 1), 1);
    }

    #[test]
    fn the_last_tick_reports_the_consensus() {
        let trace = build(&["CCGCTTTTCCGC"], "CCGCAAAACCGC");
        let last = trace.timeline_len() - 1;
        assert!(trace.is_answer(last));
        assert!(!trace.is_answer(last - 1));
        assert_eq!(trace.revealed_consensus(last), trace.consensus_steps.len());
    }

    #[test]
    fn the_third_read_pulls_the_consensus_onto_its_branch() {
        let trace = build(&["GACTTACAG", "GACAACAG"], "GACTTACAG");
        assert_eq!(trace.consensus_string(), "GACTTACAG");
        let graph = trace.graphs.last().unwrap();
        let collected: i32 = trace
            .consensus
            .iter()
            .map(|node| {
                let from = trace
                    .consensus_steps
                    .iter()
                    .find(|step| step.node == *node)
                    .and_then(|step| step.from)
                    .expect("the start is not on the path");
                graph.weight(from, *node) as i32
            })
            .sum();
        assert_eq!(collected, trace.consensus_score);
    }

    #[test]
    fn a_single_base_query_still_fills_and_traces() {
        let trace = build(&["ACGT"], "A");
        assert_eq!(trace.rows, 2);
        assert_eq!(trace.cells.len(), trace.cols() - 1);
        assert_eq!(trace.path.len(), 1);
        assert!(!trace.consensus_string().is_empty());
    }

    #[test]
    fn an_empty_query_is_a_harmless_trace() {
        let trace = build(&["ACGT"], "");
        assert_eq!(trace.rows, 1);
        assert_eq!(trace.cells.len(), 0);
        assert_eq!(trace.path.len(), 0);
        assert!(trace.timeline_len() >= 2);
    }
}
