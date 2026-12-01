//! Sequencing by hybridization: reads back into the genome.
//!
//! Reference: `LOPRESTI-L13` (pp. 17–33). A chip reports every l-mer of an
//! unknown strand, in no particular order. Assembling those reads directly is
//! the shortest-superstring problem, which is NP-complete. The way out is to
//! change what a vertex means: each read becomes an edge from its first `l−1`
//! bases to its last `l−1`, and the genome becomes a walk that crosses every
//! edge exactly once — an Euler path, found in linear time.
//!
//! The trace is that walk: tick 0 lays the spectrum down as a graph, and every
//! tick after it crosses one edge, so the assembled string grows by exactly one
//! base. A spectrum with two Euler paths (repeats) is the reason the screen
//! exists: the same reads give two different genomes.

/// One spectrum: reads of equal length, in no meaningful order.
pub struct SbhExample {
    /// Stable id for `--example`.
    pub id: &'static str,
    /// Name in the HUD subtitle.
    pub zh: &'static str,
    /// Name in the HUD subtitle.
    pub en: &'static str,
    /// The l-mers the chip reported.
    pub reads: &'static [&'static str],
}

/// One read, seen as a directed edge between two `(l-1)`-mers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge {
    /// Index into [`SbhTrace::nodes`], the read without its last base.
    pub from: usize,
    /// Index into [`SbhTrace::nodes`], the read without its first base.
    pub to: usize,
    /// Index into [`SbhTrace::reads`].
    pub read: usize,
}

/// How many Euler paths one spectrum is allowed to report. The built-in
/// examples have one or two; the cap only matters for data nobody ships.
const MAX_PATHS: usize = 32;

/// One spectrum, its graph, and every walk across it.
pub struct SbhTrace {
    reads: Vec<String>,
    nodes: Vec<String>,
    edges: Vec<Edge>,
    paths: Vec<Vec<usize>>,
    chosen: usize,
    stride: usize,
}

/// Assembles a spectrum: builds the de Bruijn graph and walks every edge.
pub fn assemble(reads: &[&str]) -> SbhTrace {
    let stride = reads
        .iter()
        .map(|read| read.len())
        .min()
        .unwrap_or(1)
        .max(1)
        - 1;

    let mut nodes: Vec<String> = Vec::new();
    let mut edges = Vec::with_capacity(reads.len());
    for (index, read) in reads.iter().enumerate() {
        let from = intern(&mut nodes, &read[..stride]);
        let to = intern(&mut nodes, &read[read.len() - stride..]);
        edges.push(Edge {
            from,
            to,
            read: index,
        });
    }

    let paths = euler_paths(&edges, nodes.len());
    SbhTrace {
        reads: reads.iter().map(|read| (*read).to_owned()).collect(),
        nodes,
        edges,
        paths,
        chosen: 0,
        stride,
    }
}

/// Finds `label` among the nodes, appending it when it is new.
fn intern(nodes: &mut Vec<String>, label: &str) -> usize {
    match nodes.iter().position(|node| node == label) {
        Some(index) => index,
        None => {
            nodes.push(label.to_owned());
            nodes.len() - 1
        }
    }
}

/// Every trail that crosses each edge exactly once, in edge order.
fn euler_paths(edges: &[Edge], nodes: usize) -> Vec<Vec<usize>> {
    let mut outgoing = vec![Vec::new(); nodes];
    for (index, edge) in edges.iter().enumerate() {
        outgoing[edge.from].push(index);
    }
    let mut paths = Vec::new();
    // A trail starts wherever it can; trying the nodes in order finds the one
    // an Euler path must start at without computing degrees first.
    for start in 0..nodes {
        let mut used = vec![false; edges.len()];
        let mut walk = Vec::with_capacity(edges.len());
        search(&outgoing, edges, start, &mut used, &mut walk, &mut paths);
        if !paths.is_empty() {
            break;
        }
    }
    paths
}

/// Depth-first walk over unused edges; records every complete trail.
fn search(
    outgoing: &[Vec<usize>],
    edges: &[Edge],
    at: usize,
    used: &mut [bool],
    walk: &mut Vec<usize>,
    paths: &mut Vec<Vec<usize>>,
) {
    if paths.len() >= MAX_PATHS {
        return;
    }
    if walk.len() == edges.len() {
        paths.push(walk.clone());
        return;
    }
    for &edge in &outgoing[at] {
        if used[edge] {
            continue;
        }
        used[edge] = true;
        walk.push(edge);
        search(outgoing, edges, edges[edge].to, used, walk, paths);
        walk.pop();
        used[edge] = false;
        if paths.len() >= MAX_PATHS {
            return;
        }
    }
}

impl SbhTrace {
    /// The read behind one edge, e.g. `ATG`.
    pub fn read(&self, edge: usize) -> &str {
        &self.reads[self.edges[edge].read]
    }

    /// The `(l-1)`-mer behind one node, e.g. `TG`.
    pub fn node(&self, node: usize) -> &str {
        &self.nodes[node]
    }

    /// Every node, in the order the reads first mention it.
    pub fn nodes(&self) -> &[String] {
        &self.nodes
    }

    /// Every edge, in read order.
    pub fn edges(&self) -> &[Edge] {
        &self.edges
    }

    /// Reads in the spectrum, longest first is not promised: they are unordered.
    pub fn reads(&self) -> &[String] {
        &self.reads
    }

    /// Bases that make one read's overlap with the next: `l - 1`.
    pub fn stride(&self) -> usize {
        self.stride
    }

    /// Every Euler path found, as edge indices.
    pub fn paths(&self) -> &[Vec<usize>] {
        &self.paths
    }

    /// Which path the replay walks.
    pub fn chosen(&self) -> usize {
        self.chosen
    }

    /// Points the replay at another path; wraps, so `M` can cycle.
    pub fn choose(&mut self, index: usize) {
        if !self.paths.is_empty() {
            self.chosen = index % self.paths.len();
        }
    }

    /// Edges the replay walks, in order.
    pub fn walk(&self) -> &[usize] {
        self.paths.get(self.chosen).map_or(&[], Vec::as_slice)
    }

    /// Replayable states: the graph laid out, then one per edge crossed.
    pub fn timeline_len(&self) -> usize {
        self.walk().len() + 1
    }

    /// Edges crossed by `tick`.
    pub fn walked_at(&self, tick: usize) -> usize {
        tick.min(self.walk().len())
    }

    /// The edge crossed at `tick`; `None` at tick 0.
    pub fn edge_at(&self, tick: usize) -> Option<usize> {
        let index = tick.checked_sub(1)?;
        self.walk().get(index).copied()
    }

    /// Where the walk stands at `tick`: the node it has just arrived at.
    pub fn node_at(&self, tick: usize) -> Option<usize> {
        let walk = self.walk();
        match self.walked_at(tick) {
            0 => walk.first().map(|edge| self.edges[*edge].from),
            walked => walk.get(walked - 1).map(|edge| self.edges[*edge].to),
        }
    }

    /// The string assembled by `tick`; empty before the first edge.
    pub fn string_at(&self, tick: usize) -> String {
        self.string_of(&self.walk()[..self.walked_at(tick)])
    }

    /// The string one walk spells: its first read, then one base per edge.
    pub fn string_of(&self, path: &[usize]) -> String {
        let Some(first) = path.first() else {
            return String::new();
        };
        let mut out = self.read(*first).to_owned();
        for edge in &path[1..] {
            if let Some(base) = self.node(self.edges[*edge].to).chars().next_back() {
                out.push(base);
            }
        }
        out
    }

    /// Every pair of reads where the first one's suffix is the second one's
    /// prefix, as `(earlier, later)` read indices.
    ///
    /// This is the same data as the Euler graph with the roles swapped: a pair
    /// here is one arc of the graph a reader would draw first, the one whose
    /// vertices are the reads themselves. Reads are never paired with
    /// themselves — a vertex can only be visited once.
    pub fn overlaps(&self) -> Vec<(usize, usize)> {
        let mut pairs = Vec::new();
        for (earlier, head) in self.edges.iter().enumerate() {
            for (later, tail) in self.edges.iter().enumerate() {
                if earlier != later && head.to == tail.from {
                    pairs.push((earlier, later));
                }
            }
        }
        pairs
    }

    /// True once every edge has been crossed.
    pub fn finished_at(&self, tick: usize) -> bool {
        tick + 1 >= self.timeline_len()
    }

    /// How many reads arrive at, and how many leave, each node.
    pub fn degrees(&self) -> (Vec<usize>, Vec<usize>) {
        let mut incoming = vec![0; self.nodes.len()];
        let mut outgoing = vec![0; self.nodes.len()];
        for edge in &self.edges {
            outgoing[edge.from] += 1;
            incoming[edge.to] += 1;
        }
        (incoming, outgoing)
    }

    /// The nodes where the walk has a choice, or where two runs meet: anything
    /// that is not entered once and left once.
    pub fn junctions(&self) -> Vec<bool> {
        let (incoming, outgoing) = self.degrees();
        (0..self.nodes.len())
            .map(|node| incoming[node] > 1 || outgoing[node] > 1)
            .collect()
    }

    /// The graph cut into runs the walk has no choice about: from a junction
    /// (or an end) along every node that is entered once and left once, to the
    /// next junction. Each read lands in exactly one run.
    ///
    /// These are the contigs a real assembler hands back: where a run ends is
    /// where the answer stops being forced.
    pub fn unitigs(&self) -> Vec<Vec<usize>> {
        let (incoming, outgoing) = self.degrees();
        let forced = |node: usize| incoming[node] == 1 && outgoing[node] == 1;
        let mut leaving = vec![Vec::new(); self.nodes.len()];
        for (index, edge) in self.edges.iter().enumerate() {
            leaving[edge.from].push(index);
        }
        let mut taken = vec![false; self.edges.len()];
        let mut runs = Vec::new();
        // Two passes: a graph that is forced all the way round has no junction
        // to start from, so the second pass opens the ring wherever it likes.
        for pass in 0..2 {
            for start in 0..self.edges.len() {
                if taken[start] {
                    continue;
                }
                let head = self.edges[start].from;
                if pass == 0 && forced(head) {
                    continue;
                }
                let mut run = vec![start];
                taken[start] = true;
                let mut at = self.edges[start].to;
                while forced(at) && !taken[leaving[at][0]] {
                    let next = leaving[at][0];
                    run.push(next);
                    taken[next] = true;
                    at = self.edges[next].to;
                }
                runs.push(run);
            }
        }
        runs
    }

    /// Reads the walk has no choice about, as a count: one per contig.
    pub fn contigs(&self) -> usize {
        self.unitigs().len()
    }
}

/// One junction splitting and rejoining: two or more runs that leave a node
/// and meet at another, with nothing to choose between them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bubble {
    /// Node every side leaves.
    pub from: usize,
    /// Node every side arrives at.
    pub to: usize,
    /// Indices into [`SbhTrace::unitigs`].
    pub sides: Vec<usize>,
}

impl SbhTrace {
    /// Every split that rejoins, as `(from, to, sides)`.
    pub fn bubbles(&self) -> Vec<Bubble> {
        let runs = self.unitigs();
        let mut ends = Vec::with_capacity(runs.len());
        for run in &runs {
            let first = self.edges[run[0]];
            let last = self.edges[*run.last().unwrap()];
            ends.push((first.from, last.to));
        }
        let mut bubbles: Vec<Bubble> = Vec::new();
        for (index, (from, to)) in ends.iter().enumerate() {
            if from == to {
                continue;
            }
            match bubbles
                .iter_mut()
                .find(|bubble| bubble.from == *from && bubble.to == *to)
            {
                Some(bubble) => bubble.sides.push(index),
                None => bubbles.push(Bubble {
                    from: *from,
                    to: *to,
                    sides: vec![index],
                }),
            }
        }
        bubbles.retain(|bubble| bubble.sides.len() > 1);
        bubbles
    }

    /// How many places the graph splits and rejoins.
    pub fn bubble_count(&self) -> usize {
        self.bubbles().len()
    }
}

/// The examples on the `E` key: a chain, a unique answer, and an ambiguous one.
pub static EXAMPLES: &[SbhExample] = &[
    SbhExample {
        id: "sbh-five",
        zh: "五条读串，一条直链",
        en: "Five reads in a row",
        reads: &["ATC", "CCA", "CAG", "TCC", "AGT"],
    },
    SbhExample {
        id: "sbh-unique",
        zh: "八条读串，答案唯一",
        en: "A single answer",
        reads: &["ATG", "AGG", "TGC", "TCC", "GTC", "GGT", "GCA", "CAG"],
    },
    SbhExample {
        id: "sbh-two",
        zh: "同一堆读串，两条走法",
        en: "Two valid genomes",
        reads: &["ATG", "TGG", "TGC", "GTG", "GGC", "GCA", "GCG", "CGT"],
    },
];

/// Looks up an example id.
pub fn example(id: &str) -> Option<&'static SbhExample> {
    EXAMPLES.iter().find(|entry| entry.id == id)
}

impl SbhExample {
    /// Builds the graph for this spectrum.
    pub fn trace(&self) -> SbhTrace {
        assemble(self.reads)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_path_crosses_every_edge_once() {
        for entry in EXAMPLES {
            let trace = entry.trace();
            assert!(!trace.paths().is_empty(), "{} found no walk", entry.id);
            for path in trace.paths() {
                let mut sorted = path.clone();
                sorted.sort_unstable();
                assert_eq!(
                    sorted,
                    (0..trace.edges().len()).collect::<Vec<_>>(),
                    "{} did not use every read",
                    entry.id
                );
            }
        }
    }

    #[test]
    fn a_path_only_moves_along_edges_it_can_reach() {
        for entry in EXAMPLES {
            let trace = entry.trace();
            for path in trace.paths() {
                for pair in path.windows(2) {
                    assert_eq!(
                        trace.edges()[pair[0]].to,
                        trace.edges()[pair[1]].from,
                        "{} jumped between edges",
                        entry.id
                    );
                }
            }
        }
    }

    #[test]
    fn the_assembled_string_carries_every_read() {
        for entry in EXAMPLES {
            let trace = entry.trace();
            for path_index in 0..trace.paths().len() {
                let mut walk = entry.trace();
                walk.choose(path_index);
                let last = walk.timeline_len() - 1;
                let text = walk.string_at(last);
                assert_eq!(
                    text.len(),
                    entry.reads.len() + trace.stride(),
                    "{} assembled the wrong length",
                    entry.id
                );
                for read in entry.reads {
                    assert!(text.contains(read), "{} lost {read} in {text}", entry.id);
                }
            }
        }
    }

    #[test]
    fn each_tick_adds_exactly_one_base_after_the_first_edge() {
        for entry in EXAMPLES {
            let trace = entry.trace();
            let first = trace.string_at(1);
            assert_eq!(first, trace.read(trace.walk()[0]));
            for tick in 2..trace.timeline_len() {
                let before = trace.string_at(tick - 1);
                let after = trace.string_at(tick);
                assert_eq!(after.len(), before.len() + 1, "{}", entry.id);
                assert!(after.starts_with(&before), "{} rewound", entry.id);
            }
        }
    }

    #[test]
    fn the_opening_state_has_a_graph_and_no_string() {
        for entry in EXAMPLES {
            let trace = entry.trace();
            assert_eq!(trace.timeline_len(), entry.reads.len() + 1);
            assert_eq!(trace.walked_at(0), 0);
            assert!(trace.string_at(0).is_empty());
            assert!(trace.node_at(0).is_some(), "{} has no start", entry.id);
            assert_eq!(
                trace.edges().len(),
                entry.reads.len(),
                "{} lost a read",
                entry.id
            );
        }
    }

    #[test]
    fn every_edge_starts_and_ends_on_its_own_overlap() {
        for entry in EXAMPLES {
            let trace = entry.trace();
            for edge in trace.edges() {
                let read = trace.read(edge.read);
                assert!(read.starts_with(trace.node(edge.from)), "{read}");
                assert!(read.ends_with(trace.node(edge.to)), "{read}");
                assert_eq!(
                    trace.node(edge.from).len(),
                    trace.stride(),
                    "{} node width",
                    entry.id
                );
            }
        }
    }

    #[test]
    fn the_tiny_example_is_one_chain() {
        let trace = EXAMPLES[0].trace();
        assert_eq!(trace.paths().len(), 1);
        assert_eq!(trace.nodes().len(), 6);
        assert_eq!(trace.string_at(trace.timeline_len() - 1), "ATCCAGT");
    }

    #[test]
    fn the_eight_read_example_has_one_answer() {
        let trace = EXAMPLES[1].trace();
        assert_eq!(trace.paths().len(), 1);
        assert_eq!(trace.string_at(trace.timeline_len() - 1), "ATGCAGGTCC");
    }

    #[test]
    fn the_ambiguous_example_really_has_two_answers() {
        let mut trace = EXAMPLES[2].trace();
        assert_eq!(trace.paths().len(), 2);
        let mut answers = Vec::new();
        for path in 0..2 {
            trace.choose(path);
            answers.push(trace.string_at(trace.timeline_len() - 1));
        }
        answers.sort();
        assert_eq!(answers, vec!["ATGCGTGGCA", "ATGGCGTGCA"]);
    }

    #[test]
    fn cycling_paths_wraps_and_keeps_the_tick_count() {
        let mut trace = EXAMPLES[2].trace();
        let len = trace.timeline_len();
        assert_eq!(trace.chosen(), 0);
        trace.choose(1);
        assert_eq!(trace.chosen(), 1);
        assert_eq!(trace.timeline_len(), len);
        trace.choose(2);
        assert_eq!(trace.chosen(), 0);
        // A single-answer spectrum simply stays on its one path.
        let mut unique = EXAMPLES[1].trace();
        unique.choose(1);
        assert_eq!(unique.chosen(), 0);
    }

    #[test]
    fn the_last_tick_has_crossed_every_edge() {
        for entry in EXAMPLES {
            let trace = entry.trace();
            let last = trace.timeline_len() - 1;
            assert_eq!(trace.walked_at(last), trace.edges().len());
            assert!(trace.finished_at(last));
            assert!(!trace.finished_at(last.saturating_sub(1)) || last == 0);
        }
    }

    #[test]
    fn the_overlap_pairs_carry_the_walk_and_only_it() {
        for entry in EXAMPLES {
            let trace = entry.trace();
            let pairs = trace.overlaps();
            // The walk needs one pair per step, so there can never be fewer.
            assert!(
                pairs.len() + 1 >= trace.walk().len(),
                "{} walks more steps than it has overlaps",
                entry.id
            );
            // Every step of the walk is one of the pairs.
            for step in trace.walk().windows(2) {
                assert!(
                    pairs.contains(&(step[0], step[1])),
                    "{} stepped from {} to {} with no overlap",
                    entry.id,
                    step[0],
                    step[1]
                );
            }
            // A pair means exactly what it says: head's suffix is tail's prefix.
            for (earlier, later) in &pairs {
                let head = trace.edges()[*earlier];
                let tail = trace.edges()[*later];
                assert_eq!(head.to, tail.from);
                assert_eq!(trace.node(head.to), trace.node(tail.from));
            }
        }
    }

    #[test]
    fn a_read_is_never_its_own_neighbour() {
        for entry in EXAMPLES {
            let trace = entry.trace();
            assert!(
                trace.overlaps().iter().all(|(a, b)| a != b),
                "{} paired a read with itself",
                entry.id
            );
        }
    }

    #[test]
    fn a_chain_of_five_reads_has_four_overlaps() {
        let trace = EXAMPLES[0].trace();
        assert_eq!(trace.overlaps().len(), 4);
    }

    #[test]
    fn an_empty_spectrum_still_replays() {
        let trace = assemble(&[]);
        assert_eq!(trace.timeline_len(), 1);
        assert!(trace.paths().is_empty());
        assert!(trace.string_at(0).is_empty());
        assert!(trace.node_at(0).is_none());
    }

    #[test]
    fn every_read_lands_in_exactly_one_run() {
        for entry in EXAMPLES {
            let trace = entry.trace();
            let mut seen: Vec<usize> =
                trace.unitigs().iter().flatten().copied().collect();
            seen.sort_unstable();
            assert_eq!(
                seen,
                (0..trace.edges().len()).collect::<Vec<_>>(),
                "{} split a read into two runs or lost one",
                entry.id
            );
        }
    }

    /// A run may only pass through a node that is entered once and left once;
    /// every stop is either a junction or an end of the graph.
    #[test]
    fn a_run_only_stops_where_the_choice_is() {
        for entry in EXAMPLES {
            let trace = entry.trace();
            let (incoming, outgoing) = trace.degrees();
            let junction = trace.junctions();
            for run in trace.unitigs() {
                for pair in run.windows(2) {
                    let node = trace.edges()[pair[0]].to;
                    assert_eq!(
                        (incoming[node], outgoing[node]),
                        (1, 1),
                        "{} ran through a junction at {node}",
                        entry.id
                    );
                }
                for end in [
                    trace.edges()[run[0]].from,
                    trace.edges()[*run.last().unwrap()].to,
                ] {
                    assert!(
                        junction[end] || incoming[end] != outgoing[end],
                        "{} stopped at {end} for no reason",
                        entry.id
                    );
                }
            }
        }
    }

    #[test]
    fn a_run_is_a_walk_of_reads_that_overlap() {
        for entry in EXAMPLES {
            let trace = entry.trace();
            for run in trace.unitigs() {
                for pair in run.windows(2) {
                    assert_eq!(
                        trace.edges()[pair[0]].to,
                        trace.edges()[pair[1]].from,
                        "{} joined two reads that do not overlap",
                        entry.id
                    );
                }
            }
        }
    }

    #[test]
    fn the_two_unambiguous_examples_are_one_run() {
        for entry in &EXAMPLES[..2] {
            let trace = entry.trace();
            assert_eq!(trace.unitigs().len(), 1, "{}", entry.id);
            assert_eq!(trace.contigs(), 1, "{}", entry.id);
            assert_eq!(trace.unitigs()[0].len(), trace.reads().len());
            assert!(trace.junctions().iter().all(|flag| !flag), "{}", entry.id);
            assert!(trace.bubbles().is_empty(), "{}", entry.id);
        }
    }

    /// The point of the third knob: the same eight reads give five contigs,
    /// not one, and the number of answers is neither of those two numbers.
    #[test]
    fn the_ambiguous_example_breaks_into_five_runs() {
        let trace = EXAMPLES[2].trace();
        assert_eq!(trace.reads().len(), 8);
        assert_eq!(trace.unitigs().len(), 5);
        assert_eq!(trace.paths().len(), 2);
        let junctions: Vec<usize> = (0..trace.nodes().len())
            .filter(|node| trace.junctions()[*node])
            .collect();
        assert_eq!(junctions.len(), 2);
        let names: Vec<&str> = junctions.iter().map(|node| trace.node(*node)).collect();
        assert_eq!(names, vec!["TG", "GC"]);
    }

    #[test]
    fn the_ambiguous_example_has_one_split_that_rejoins() {
        let trace = EXAMPLES[2].trace();
        let bubbles = trace.bubbles();
        assert_eq!(bubbles.len(), 1);
        let bubble = &bubbles[0];
        assert_eq!(trace.node(bubble.from), "TG");
        assert_eq!(trace.node(bubble.to), "GC");
        assert_eq!(bubble.sides.len(), 2);
        let runs = trace.unitigs();
        let lengths: Vec<usize> =
            bubble.sides.iter().map(|side| runs[*side].len()).collect();
        assert_eq!(lengths, vec![2, 1], "the two sides differ in length");
        // Both sides really leave the same node and arrive at the same one.
        for side in &bubble.sides {
            let run = &runs[*side];
            assert_eq!(trace.edges()[run[0]].from, bubble.from);
            assert_eq!(trace.edges()[*run.last().unwrap()].to, bubble.to);
        }
    }

    #[test]
    fn a_ring_without_a_junction_is_still_one_run() {
        // Two reads that close on each other: one base in, one base out, at
        // both nodes, so nothing tells the walk where a run should start.
        let trace = assemble(&["AT", "TA"]);
        assert_eq!(trace.junctions(), vec![false, false]);
        assert_eq!(trace.unitigs().len(), 1);
        assert_eq!(trace.unitigs()[0].len(), 2);
        assert_eq!(trace.string_of(&trace.unitigs()[0]), "ATA");
    }

    #[test]
    fn a_junction_is_exactly_a_node_with_two_ways() {
        for entry in EXAMPLES {
            let trace = entry.trace();
            let (incoming, outgoing) = trace.degrees();
            for node in 0..trace.nodes().len() {
                assert_eq!(
                    trace.junctions()[node],
                    incoming[node] > 1 || outgoing[node] > 1,
                    "{} {node}",
                    entry.id
                );
            }
        }
    }
}
