//! Neighbour joining: a tree whose branch lengths can differ.
//!
//! UPGMA assumes every lineage mutates at the same rate, which shows up as a
//! dendrogram where all leaves sit on one line. Neighbour joining drops that
//! assumption: it picks the pair that is closest *after* subtracting how far
//! each of them sits from everything else (the Q criterion), then gives the two
//! branches their own lengths. The result is a phylogram — leaves end at
//! different distances, and those distances mean something.

use crate::seq::Sequence;
use crate::tree::{DistanceModel, distance_matrix};

/// One NJ iteration: the matrix it saw, the pair it joined, the two limbs.
#[derive(Clone, Debug)]
pub struct NjStep {
    /// Cluster joined on the left.
    pub left: usize,
    /// Cluster joined on the right.
    pub right: usize,
    /// Node the join creates.
    pub node: usize,
    /// Q value of the winning pair; the smallest in the table.
    pub q: f32,
    /// Branch length from the new node to `left`.
    pub left_limb: f32,
    /// Branch length from the new node to `right`.
    pub right_limb: f32,
    /// Distance between the pair before the join.
    pub distance: f32,
    /// Clusters in matrix order before the join.
    pub active: Vec<usize>,
    /// Square distance matrix over `active`, row-major.
    pub matrix: Vec<f32>,
    /// Q values over `active`, row-major; the joined pair is the minimum.
    pub q_matrix: Vec<f32>,
}

/// A node of the phylogram; leaves and joins share the arena.
#[derive(Clone, Debug)]
pub struct NjNode {
    /// Left child, `None` for a leaf.
    pub left: Option<usize>,
    /// Right child, `None` for a leaf.
    pub right: Option<usize>,
    /// Index into `NjTrace::leaves` for a leaf.
    pub leaf: Option<usize>,
    /// Branch length from the parent, `0.0` for the root.
    pub limb: f32,
    /// Distance from the root along the branches.
    pub depth: f32,
    /// Join step that created the node; `0` for leaves and the root.
    pub born: usize,
}

/// Everything the viewer needs to replay one neighbour-joining run.
#[derive(Clone, Debug)]
pub struct NjTrace {
    /// Leaf names in input order.
    pub leaves: Vec<String>,
    /// Leaf arena followed by the joins.
    pub nodes: Vec<NjNode>,
    /// Joins in order.
    pub steps: Vec<NjStep>,
    /// Last node; every leaf hangs below it.
    pub root: usize,
    /// Distance model used.
    pub model: DistanceModel,
    /// Initial distance matrix, row-major.
    pub initial: Vec<f32>,
    /// Deepest node, used to scale the horizontal axis.
    pub max_depth: f32,
}

impl NjTrace {
    /// Number of joins.
    pub fn merge_count(&self) -> usize {
        self.steps.len()
    }

    /// Total ticks: the question, one per join, then the finished tree.
    pub fn timeline_len(&self) -> usize {
        self.steps.len() + 2
    }

    /// Joins finished at `tick`, clamped to the last one.
    pub fn joined_at(&self, tick: usize) -> usize {
        tick.min(self.steps.len())
    }

    /// Nodes visible after `step` joins: the leaves plus every join so far.
    pub fn visible_nodes(&self, step: usize) -> usize {
        self.leaves.len() + step.min(self.steps.len())
    }

    /// Matrix and clusters shown at `tick`: the initial table before the first
    /// join, the shrunken one afterwards.
    pub fn matrix_at(&self, tick: usize) -> (Vec<usize>, Vec<f32>) {
        match tick.checked_sub(1).and_then(|index| self.steps.get(index)) {
            Some(step) => (step.active.clone(), step.matrix.clone()),
            None => ((0..self.leaves.len()).collect(), self.initial.clone()),
        }
    }

    /// Leaf indices below `node`, in input order.
    pub fn descendants(&self, node: usize) -> Vec<usize> {
        match self.nodes[node].leaf {
            Some(leaf) => vec![leaf],
            None => {
                let mut out = Vec::new();
                if let Some(left) = self.nodes[node].left {
                    out.extend(self.descendants(left));
                }
                if let Some(right) = self.nodes[node].right {
                    out.extend(self.descendants(right));
                }
                out.sort_unstable();
                out
            }
        }
    }
}

/// Joins taxa by the neighbour-joining criterion.
///
/// Requires at least one taxon and equal-length sequences. Ties go to the first
/// pair in index order, so a fixed input always yields one trace.
pub fn neighbor_joining(taxa: &[Sequence], model: DistanceModel) -> NjTrace {
    assert!(
        !taxa.is_empty(),
        "neighbour joining needs at least one taxon"
    );
    let start = distance_matrix(taxa, model);
    let count = taxa.len();

    let mut nodes: Vec<NjNode> = taxa
        .iter()
        .enumerate()
        .map(|(index, _)| NjNode {
            left: None,
            right: None,
            leaf: Some(index),
            limb: 0.0,
            depth: 0.0,
            born: 0,
        })
        .collect();
    let mut limbs: Vec<f32> = vec![0.0; count];

    let mut active: Vec<usize> = (0..count).collect();
    let mut cells: Vec<f32> =
        (0..count).flat_map(|row| start.row(row).to_vec()).collect();
    let mut steps = Vec::new();

    while active.len() > 2 {
        let n = active.len();
        let rows: Vec<f32> = (0..n)
            .map(|i| (0..n).filter(|j| *j != i).map(|j| cells[i * n + j]).sum())
            .collect();
        let mut q_matrix = vec![0.0f32; n * n];
        let (mut bi, mut bj) = (0usize, 1usize);
        let mut best = f32::INFINITY;
        for i in 0..n {
            for j in (i + 1)..n {
                let q = (n as f32 - 2.0) * cells[i * n + j] - rows[i] - rows[j];
                q_matrix[i * n + j] = q;
                q_matrix[j * n + i] = q;
                // With three clusters left every Q is the same number, and
                // exact ties show up on any symmetric matrix, so the criterion
                // alone cannot decide. The closer pair wins, then the earlier
                // one, which keeps a fixed input on one tree.
                let nearer =
                    (q - best).abs() <= 1e-6 && cells[i * n + j] < cells[bi * n + bj];
                if q < best - 1e-6 || nearer {
                    best = q;
                    bi = i;
                    bj = j;
                }
            }
        }
        let q = q_matrix[bi * n + bj];

        let distance = cells[bi * n + bj]; // The Q criterion pulls the pair apart by how far each sits from the
        // rest, so a long limb is shortened and a short one lengthened.
        let left_limb =
            0.5 * distance + (rows[bi] - rows[bj]) / (2.0 * (n as f32 - 2.0));
        let right_limb = distance - left_limb;

        let new_node = nodes.len();
        steps.push(NjStep {
            left: active[bi],
            right: active[bj],
            node: new_node,
            q,
            left_limb,
            right_limb,
            distance,
            active: active.clone(),
            matrix: cells.clone(),
            q_matrix,
        });
        nodes.push(NjNode {
            left: Some(active[bi]),
            right: Some(active[bj]),
            leaf: None,
            limb: 0.0,
            depth: 0.0,
            born: steps.len(),
        });
        limbs.push(0.0);

        let keep: Vec<usize> = (0..n).filter(|k| *k != bi && *k != bj).collect();
        let width = keep.len() + 1;
        let last = keep.len();
        let mut next = vec![0.0f32; width * width];
        let mut next_active = Vec::with_capacity(width);
        let mut next_limbs = Vec::with_capacity(width);
        for (row, &k) in keep.iter().enumerate() {
            next_active.push(active[k]);
            next_limbs.push(limbs[k]);
            for (col, &other) in keep.iter().enumerate() {
                next[row * width + col] = cells[k * n + other];
            }
            let d = 0.5 * (cells[k * n + bi] + cells[k * n + bj] - distance);
            next[row * width + last] = d;
            next[last * width + row] = d;
        }
        next_active.push(new_node);
        next_limbs.push(0.0);
        active = next_active;
        limbs = next_limbs;
        cells = next;
    }

    // Two clusters left: the last join takes half the distance on each side.
    if active.len() == 2 {
        let (left, right) = (active[0], active[1]);
        let distance = cells[1];
        let new_node = nodes.len();
        steps.push(NjStep {
            left,
            right,
            node: new_node,
            q: 0.0,
            left_limb: distance * 0.5,
            right_limb: distance * 0.5,
            distance,
            active: active.clone(),
            matrix: cells.clone(),
            q_matrix: vec![0.0; 4],
        });
        nodes.push(NjNode {
            left: Some(left),
            right: Some(right),
            leaf: None,
            limb: 0.0,
            depth: 0.0,
            born: steps.len(),
        });
        active = vec![new_node];
    }

    let root = active[0];
    // Every node's limb is the one its parent recorded; a negative limb means
    // the data pushes the node past its parent, which draws as a kink, so it is
    // clamped to zero for the picture.
    for step in &steps {
        let left = step.left_limb.max(0.0);
        let right = step.right_limb.max(0.0);
        nodes[step.left].limb = left;
        nodes[step.right].limb = right;
    }
    // Depth grows away from the root, so walk it top-down; the arena puts every
    // parent after its children, so a reverse pass sees parents first.
    nodes[root].depth = 0.0;
    for index in (0..nodes.len()).rev() {
        let depth = nodes[index].depth;
        if let (Some(left), Some(right)) = (nodes[index].left, nodes[index].right) {
            let (left_limb, right_limb) = (nodes[left].limb, nodes[right].limb);
            nodes[left].depth = depth + left_limb;
            nodes[right].depth = depth + right_limb;
        }
    }
    let max_depth = nodes.iter().map(|node| node.depth).fold(0.0f32, f32::max);

    NjTrace {
        leaves: taxa.iter().map(|t| t.name().to_owned()).collect(),
        root,
        nodes,
        steps,
        model,
        initial: (0..start.size())
            .flat_map(|row| start.row(row).to_vec())
            .collect(),
        max_depth: max_depth.max(f32::EPSILON),
    }
}

/// A set of equal-length sequences for the neighbour-joining scene.
pub struct NjExample {
    /// Stable identifier used by `--example` and the CLI tools.
    pub id: &'static str,
    /// Chinese title.
    pub zh: &'static str,
    /// English title.
    pub en: &'static str,
    /// Taxa in display order: name and residues.
    pub taxa: &'static [(&'static str, &'static str)],
}

impl NjExample {
    /// Builds the taxon list for this example.
    pub fn taxa(&self) -> Vec<Sequence> {
        self.taxa
            .iter()
            .map(|(name, text)| {
                Sequence::new(*name, text).expect("built-in example is valid")
            })
            .collect()
    }

    /// Builds the tree of this example.
    pub fn trace(&self, model: DistanceModel) -> NjTrace {
        neighbor_joining(&self.taxa(), model)
    }
}

/// Neighbour-joining examples; the first one has no molecular clock, so UPGMA
/// and NJ disagree about its shape.
pub static EXAMPLES: &[NjExample] = &[
    NjExample {
        id: "nj-rates",
        zh: "四条序列 · 速率不同",
        en: "Four sequences, unequal rates",
        taxa: &[
            ("a", "CGGTCGGTACGTACGTACTAACGTACGTACGTACGTACGT"),
            ("b", "ACTACGGTACGTACGTACTAACGTACGTACGTACGTACGT"),
            ("c", "ACGTACTACCGTACGTACTAACGTACGTACGTACGTACGT"),
            ("d", "ACGTACGTAGTACGTACGTAACGTACGTACGTACGTACGT"),
        ],
    },
    NjExample {
        id: "nj-strains",
        zh: "六个菌株 · 速率不同",
        en: "Six strains, unequal rates",
        taxa: &[
            ("st-01", "AGTTACGTAGTTACGTACGTACTAACGTACGACGTTACGT"),
            ("st-02", "ACGTCGTAAGTTACGTACGTACTAACGTACGACGTTACGT"),
            ("st-03", "ACGTACGTACGTCGGTACTACCTAACGTACGACGTTACGT"),
            ("st-04", "ACGTACGTACGTACGACCTACCTAACGTACGACGTTACGT"),
            ("st-05", "ACGTACGTACGTACGTACGTACGTAGGTACGACGTTACGT"),
            ("st-06", "ACGTACGTACGTACGTACGTACGTACGACGGACGTTACGT"),
        ],
    },
];

/// Looks up a neighbour-joining example by identifier.
pub fn example(id: &str) -> Option<&'static NjExample> {
    EXAMPLES.iter().find(|entry| entry.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seq(name: &str, text: &str) -> Sequence {
        Sequence::new(name, text).unwrap()
    }

    #[test]
    fn every_example_builds_a_rooted_binary_tree() {
        for entry in EXAMPLES {
            let trace = entry.trace(DistanceModel::P);
            assert_eq!(trace.nodes.len(), 2 * entry.taxa.len() - 1, "{}", entry.id);
            assert_eq!(trace.merge_count(), entry.taxa.len() - 1);
            assert_eq!(trace.descendants(trace.root).len(), entry.taxa.len());
            assert_eq!(trace.nodes[trace.root].limb, 0.0);
        }
    }

    #[test]
    fn the_timeline_asks_then_joins_then_stops() {
        let trace = example("nj-rates").unwrap().trace(DistanceModel::P);
        assert_eq!(trace.timeline_len(), trace.merge_count() + 2);
        assert_eq!(trace.joined_at(0), 0);
        assert_eq!(trace.joined_at(1), 1);
        assert_eq!(trace.joined_at(2), 2);
        assert_eq!(trace.joined_at(usize::MAX), trace.merge_count());
        // Before the first join the whole matrix is on screen.
        let (active, matrix) = trace.matrix_at(0);
        assert_eq!(active.len(), trace.leaves.len());
        assert_eq!(matrix.len(), active.len() * active.len());
    }

    #[test]
    fn every_step_joins_two_active_clusters() {
        let trace = example("nj-rates").unwrap().trace(DistanceModel::P);
        for (index, step) in trace.steps.iter().enumerate() {
            assert!(step.active.contains(&step.left));
            assert!(step.active.contains(&step.right));
            assert_ne!(step.left, step.right);
            assert_eq!(step.node, trace.leaves.len() + index);
            // The limbs add up to the distance they replace.
            assert!((step.left_limb + step.right_limb - step.distance).abs() < 1e-4);
        }
    }

    #[test]
    fn the_joined_pair_has_the_smallest_q() {
        let trace = example("nj-rates").unwrap().trace(DistanceModel::P);
        let step = &trace.steps[0];
        let n = step.active.len();
        let mut best = f32::INFINITY;
        for i in 0..n {
            for j in (i + 1)..n {
                best = best.min(
                    (n as f32 - 2.0) * step.matrix[i * n + j]
                        - (0..n).map(|k| step.matrix[i * n + k]).sum::<f32>()
                        - (0..n).map(|k| step.matrix[j * n + k]).sum::<f32>(),
                );
            }
        }
        assert!((step.q - best).abs() < 1e-3, "{} vs {best}", step.q);
    }

    #[test]
    fn every_step_picks_the_smallest_q() {
        for entry in EXAMPLES {
            let trace = entry.trace(DistanceModel::P);
            for (index, step) in trace.steps.iter().enumerate() {
                let n = step.active.len();
                if n <= 2 {
                    continue;
                }
                let mut best = f32::INFINITY;
                for i in 0..n {
                    for j in (i + 1)..n {
                        best = best.min(
                            (n as f32 - 2.0) * step.matrix[i * n + j]
                                - (0..n).map(|k| step.matrix[i * n + k]).sum::<f32>()
                                - (0..n).map(|k| step.matrix[j * n + k]).sum::<f32>(),
                        );
                    }
                }
                assert!(
                    (step.q - best).abs() < 1e-3,
                    "{} step {}: {} vs {best}",
                    entry.id,
                    index + 1,
                    step.q
                );
            }
        }
    }

    #[test]
    fn the_three_cluster_tie_goes_to_the_closer_pair() {
        // With three clusters left every Q is the same number, so the
        // criterion cannot decide. Picking the nearer pair keeps the tree from
        // depending on the order of the rows.
        for entry in EXAMPLES {
            let trace = entry.trace(DistanceModel::P);
            let Some(step) = trace.steps.iter().find(|step| step.active.len() == 3)
            else {
                continue;
            };
            let n = 3;
            let left = step.active.iter().position(|c| *c == step.left).unwrap();
            let right = step.active.iter().position(|c| *c == step.right).unwrap();
            let chosen = step.matrix[left * n + right];
            for i in 0..n {
                for j in (i + 1)..n {
                    assert!(
                        chosen <= step.matrix[i * n + j] + 1e-6,
                        "{}: {chosen} vs {}",
                        entry.id,
                        step.matrix[i * n + j]
                    );
                }
            }
        }
    }

    #[test]
    fn depth_never_shrinks_away_from_the_root() {
        let trace = example("nj-rates").unwrap().trace(DistanceModel::P);
        // A negative limb means the data pushes a node past its parent; the
        // picture clamps it to zero, so a child can sit level with its parent
        // but never above it.
        for node in 0..trace.nodes.len() {
            if let (Some(left), Some(right)) =
                (trace.nodes[node].left, trace.nodes[node].right)
            {
                assert!(trace.nodes[left].depth >= trace.nodes[node].depth);
                assert!(trace.nodes[right].depth >= trace.nodes[node].depth);
            }
        }
        assert!(trace.max_depth > 0.0);
    }

    #[test]
    fn legs_are_not_all_the_same_length() {
        // A tree with a clock would put every leaf at the same depth; NJ does
        // not, which is the whole point of the scene. Both examples are built
        // so no limb needs the zero clamp.
        for entry in EXAMPLES {
            let trace = entry.trace(DistanceModel::P);
            let depths: Vec<f32> = (0..trace.leaves.len())
                .map(|leaf| trace.nodes[leaf].depth)
                .collect();
            let mut buckets: Vec<i32> =
                depths.iter().map(|d| (d * 1000.0).round() as i32).collect();
            buckets.sort_unstable();
            buckets.dedup();
            assert!(buckets.len() >= 3, "{}: {depths:?}", entry.id);
            for step in &trace.steps {
                assert!(
                    step.left_limb > 0.0 && step.right_limb > 0.0,
                    "{}",
                    entry.id
                );
            }
        }
    }

    #[test]
    fn one_taxon_is_its_own_root() {
        let trace = neighbor_joining(&[seq("solo", "ACGT")], DistanceModel::P);
        assert_eq!(trace.root, 0);
        assert!(trace.steps.is_empty());
        assert_eq!(trace.descendants(trace.root), vec![0]);
    }
}
