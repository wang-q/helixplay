//! Distance-based tree building, recorded as replayable merge steps.
//!
//! Every run picks the closest pair, merges it, and re-measures the new cluster
//! against the rest. What changes between methods is only that last step: the
//! average of the two rows (UPGMA), the smaller of them (single linkage), or the
//! larger (complete linkage). All three produce a dendrogram whose heights are
//! the merge distances, so the viewer draws them the same way.

use crate::seq::Sequence;

/// How raw mismatch fractions are turned into evolutionary distance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DistanceModel {
    /// Plain p-distance: mismatches over sites.
    #[default]
    P,
    /// Jukes-Cantor correction, `-3/4 ln(1 - 4p/3)`.
    JukesCantor,
}

impl DistanceModel {
    /// Short label for the viewer.
    pub fn tag(self) -> &'static str {
        match self {
            DistanceModel::P => "p",
            DistanceModel::JukesCantor => "JC",
        }
    }
}

/// How a merged cluster is measured against the clusters still in the matrix.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Linkage {
    /// UPGMA: the size-weighted average of the two rows.
    #[default]
    Average,
    /// Single linkage: the smaller of the two rows, so clusters chain up.
    Single,
    /// Complete linkage: the larger of the two rows, so clusters stay compact.
    Complete,
}

impl Linkage {
    /// Short label for the viewer.
    pub fn tag(self) -> &'static str {
        match self {
            Linkage::Average => "avg",
            Linkage::Single => "min",
            Linkage::Complete => "max",
        }
    }
}

/// Fraction of sites that differ between two equal-length sequences.
pub fn p_distance(a: &[u8], b: &[u8]) -> f32 {
    assert_eq!(
        a.len(),
        b.len(),
        "distance needs aligned sequences of equal length"
    );
    if a.is_empty() {
        return 0.0;
    }
    let mismatches = a.iter().zip(b).filter(|(x, y)| x != y).count();
    mismatches as f32 / a.len() as f32
}

/// Jukes-Cantor correction of a p-distance.
///
/// The correction is undefined at `p >= 0.75`; such pairs saturate at the
/// correction's limit instead of producing infinities, which keeps the demo
/// matrix finite and monotone.
pub fn jukes_cantor(p: f32) -> f32 {
    let p = p.clamp(0.0, 0.749_999);
    -0.75 * (1.0 - 4.0 * p / 3.0).ln()
}

/// One taxon's distance to every other, before clustering starts.
#[derive(Clone, Debug)]
pub struct Matrix {
    size: usize,
    cells: Vec<f32>,
}

impl Matrix {
    /// Zero-filled square matrix.
    pub fn new(size: usize) -> Self {
        Self {
            size,
            cells: vec![0.0; size * size],
        }
    }

    /// Side length.
    pub fn size(&self) -> usize {
        self.size
    }

    /// Entry at row `i`, column `j`.
    pub fn get(&self, i: usize, j: usize) -> f32 {
        self.cells[i * self.size + j]
    }

    /// Writes both `(i, j)` and `(j, i)`.
    pub fn set(&mut self, i: usize, j: usize, value: f32) {
        self.cells[i * self.size + j] = value;
        self.cells[j * self.size + i] = value;
    }

    /// Row `i` as a slice.
    pub fn row(&self, i: usize) -> &[f32] {
        &self.cells[i * self.size..(i + 1) * self.size]
    }

    /// Largest entry, used to normalize the on-screen heat map.
    pub fn max(&self) -> f32 {
        self.cells.iter().copied().fold(0.0, f32::max)
    }
}

/// Builds the initial p-distance matrix for a set of equal-length sequences.
pub fn distance_matrix(taxa: &[Sequence], model: DistanceModel) -> Matrix {
    let mut matrix = Matrix::new(taxa.len());
    for i in 0..taxa.len() {
        for j in (i + 1)..taxa.len() {
            let p = p_distance(taxa[i].residues(), taxa[j].residues());
            let d = match model {
                DistanceModel::P => p,
                DistanceModel::JukesCantor => jukes_cantor(p),
            };
            matrix.set(i, j, d);
        }
    }
    matrix
}

/// A node of the dendrogram; leaves and joins live in the same arena.
#[derive(Clone, Debug)]
pub struct Node {
    /// Left child, `None` for a leaf.
    pub left: Option<usize>,
    /// Right child, `None` for a leaf.
    pub right: Option<usize>,
    /// Index into `TreeTrace::leaves` for a leaf.
    pub leaf: Option<usize>,
    /// Merge height, `0.0` for a leaf.
    pub height: f32,
    /// Number of leaves below this node.
    pub size: usize,
    /// Merge step that created the node; `0` for leaves.
    pub born: usize,
}

/// One UPGMA iteration: the matrix before the merge and the pair chosen.
#[derive(Clone, Debug)]
pub struct MergeStep {
    /// Node merged from the left of the pair.
    pub left: usize,
    /// Node merged from the right of the pair.
    pub right: usize,
    /// Node created by the merge.
    pub node: usize,
    /// Distance between the pair, the matrix minimum.
    pub distance: f32,
    /// Height of the new node, `distance / 2`.
    pub height: f32,
    /// Nodes in matrix order before the merge.
    pub active: Vec<usize>,
    /// Square matrix over `active`, row-major.
    pub matrix: Vec<f32>,
    /// Cluster sizes over `active`, used for the weighted average.
    pub sizes: Vec<usize>,
}

/// Everything the viewer needs to replay one UPGMA run.
#[derive(Clone, Debug)]
pub struct TreeTrace {
    /// Taxon names in input order.
    pub leaves: Vec<String>,
    /// Leaf arena followed by the joins.
    pub nodes: Vec<Node>,
    /// Merge steps in clustering order.
    pub steps: Vec<MergeStep>,
    /// Final node.
    pub root: usize,
    /// Distance model used.
    pub model: DistanceModel,
    /// Initial p-distance matrix, row-major.
    pub initial: Vec<f32>,
}

/// Clusters taxa bottom-up, merging the closest pair until one root is left.
///
/// Requires at least one taxon and equal-length sequences. Ties are broken by
/// the first pair in index order, so a fixed input always yields one trace.
pub fn cluster(taxa: &[Sequence], model: DistanceModel, linkage: Linkage) -> TreeTrace {
    assert!(!taxa.is_empty(), "upgma needs at least one taxon");
    let start = distance_matrix(taxa, model);
    let size = taxa.len();

    let mut nodes: Vec<Node> = taxa
        .iter()
        .enumerate()
        .map(|(index, _)| Node {
            left: None,
            right: None,
            leaf: Some(index),
            height: 0.0,
            size: 1,
            born: 0,
        })
        .collect();

    let mut active: Vec<usize> = (0..size).collect();
    let mut sizes: Vec<usize> = vec![1; size];
    let mut cells: Vec<f32> = start.row(0).to_vec();
    for row in 1..size {
        cells.extend_from_slice(start.row(row));
    }

    let mut steps = Vec::with_capacity(size.saturating_sub(1));
    while active.len() > 1 {
        let n = active.len();
        let (mut bi, mut bj) = (0usize, 1usize);
        let mut best = cells[bi * n + bj];
        for i in 0..n {
            for j in (i + 1)..n {
                if cells[i * n + j] < best {
                    best = cells[i * n + j];
                    bi = i;
                    bj = j;
                }
            }
        }

        steps.push(MergeStep {
            left: active[bi],
            right: active[bj],
            node: nodes.len(),
            distance: best,
            height: best * 0.5,
            active: active.clone(),
            matrix: cells.clone(),
            sizes: sizes.clone(),
        });

        let new_node = nodes.len();
        nodes.push(Node {
            left: Some(active[bi]),
            right: Some(active[bj]),
            leaf: None,
            height: best * 0.5,
            size: sizes[bi] + sizes[bj],
            born: steps.len() - 1,
        });

        let (wi, wj) = (sizes[bi] as f32, sizes[bj] as f32);
        let keep: Vec<usize> = (0..n).filter(|k| *k != bi && *k != bj).collect();
        let width = keep.len() + 1;
        let new_index = keep.len();
        let mut next_cells = vec![0.0; width * width];
        let mut next_active = Vec::with_capacity(width);
        let mut next_sizes = Vec::with_capacity(width);
        for (row, &k) in keep.iter().enumerate() {
            next_active.push(active[k]);
            next_sizes.push(sizes[k]);
            for (col, &other) in keep.iter().enumerate() {
                next_cells[row * width + col] = cells[k * n + other];
            }
            // Only this line separates the three methods: a weighted average
            // (UPGMA), the closer of the two rows, or the farther one.
            let d = match linkage {
                Linkage::Average => {
                    (wi * cells[k * n + bi] + wj * cells[k * n + bj]) / (wi + wj)
                }
                Linkage::Single => cells[k * n + bi].min(cells[k * n + bj]),
                Linkage::Complete => cells[k * n + bi].max(cells[k * n + bj]),
            };
            next_cells[row * width + new_index] = d;
            next_cells[new_index * width + row] = d;
        }
        next_active.push(new_node);
        next_sizes.push(nodes[new_node].size);
        active = next_active;
        sizes = next_sizes;
        cells = next_cells;
    }

    TreeTrace {
        leaves: taxa.iter().map(|t| t.name().to_owned()).collect(),
        root: active[0],
        nodes,
        steps,
        model,
        initial: (0..start.size())
            .flat_map(|row| start.row(row).to_vec())
            .collect(),
    }
}

impl TreeTrace {
    /// Number of merge steps.
    pub fn merge_count(&self) -> usize {
        self.steps.len()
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

    /// Nodes visible after `step` merges, leaves included.
    pub fn visible_nodes(&self, step: usize) -> usize {
        self.leaves.len() + step.min(self.steps.len())
    }

    /// Active clusters and distances after `step` merges.
    pub fn matrix_at(&self, step: usize) -> Option<&MergeStep> {
        self.steps.get(step)
    }

    /// Largest height, used to normalize the vertical axis.
    pub fn max_height(&self) -> f32 {
        self.nodes
            .iter()
            .map(|n| n.height)
            .fold(0.0, f32::max)
            .max(f32::EPSILON)
    }
}

/// A set of equal-length sequences for the tree scene.
pub struct TreeExample {
    /// Stable identifier used by `--example` and the CLI tools.
    pub id: &'static str,
    /// Chinese title.
    pub zh: &'static str,
    /// English title.
    pub en: &'static str,
    /// Taxa in display order: name and residues.
    pub taxa: &'static [(&'static str, &'static str)],
}

impl TreeExample {
    /// Builds the taxon list for this example.
    pub fn taxa(&self) -> Vec<Sequence> {
        self.taxa
            .iter()
            .map(|(name, text)| {
                Sequence::new(*name, text).expect("built-in example is valid")
            })
            .collect()
    }

    /// Builds the clustering trace for this example.
    pub fn trace(&self, model: DistanceModel, linkage: Linkage) -> TreeTrace {
        cluster(&self.taxa(), model, linkage)
    }
}

/// Tree examples, fewest taxa first.
pub static EXAMPLES: &[TreeExample] = &[
    TreeExample {
        id: "apes",
        zh: "四种类人猿",
        en: "Four apes",
        taxa: &[
            ("human", "ACGTACGTACGT"),
            ("chimp", "ACGTACGTACGA"),
            ("gorilla", "ACGTACGAACGA"),
            ("orangutan", "TTTTTTTTTTTA"),
        ],
    },
    TreeExample {
        id: "strains",
        zh: "六个菌株",
        en: "Six strains",
        taxa: &[
            ("st-01", "ACGTTGCAACGTTGCA"),
            ("st-02", "ACGTTGCAACGTTGAA"),
            ("st-03", "ACGTTGCATCGTTGCA"),
            ("st-04", "ACGTTGCATCGTTGAA"),
            ("st-05", "TTTTGGGGCCCCAAAA"),
            ("st-06", "TTTTGGGGCCCCAAAT"),
        ],
    },
];

/// Looks up a tree example by identifier.
pub fn example(id: &str) -> Option<&'static TreeExample> {
    EXAMPLES.iter().find(|entry| entry.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seq::Sequence;

    #[test]
    fn every_example_builds_a_rooted_tree() {
        for entry in EXAMPLES {
            let trace = entry.trace(DistanceModel::P, Linkage::Average);
            assert_eq!(trace.nodes.len(), 2 * entry.taxa.len() - 1, "{}", entry.id);
            assert_eq!(trace.descendants(trace.root).len(), entry.taxa.len());
        }
    }

    #[test]
    fn the_ape_example_groups_human_with_chimp() {
        let trace = example("apes")
            .unwrap()
            .trace(DistanceModel::P, Linkage::Average);
        let first = &trace.steps[0];
        assert_eq!(first.left, 0);
        assert_eq!(first.right, 1);
        assert!(trace.max_height() > 0.0);
    }

    fn seq(name: &str, text: &str) -> Sequence {
        Sequence::new(name, text).unwrap()
    }

    #[test]
    fn p_distance_counts_site_differences() {
        assert_eq!(p_distance(b"ACGT", b"ACGT"), 0.0);
        assert!((p_distance(b"ACGT", b"ACGA") - 0.25).abs() < 1e-6);
        assert_eq!(p_distance(b"AAAA", b"TTTT"), 1.0);
    }

    #[test]
    fn jukes_cantor_stays_finite_at_saturation() {
        let d = jukes_cantor(1.0);
        assert!(d.is_finite());
        assert!(d > 0.0);
        // Well under the saturation point the correction is close to p.
        assert!((jukes_cantor(0.01) - 0.0101).abs() < 1e-3);
    }

    #[test]
    fn upgma_merges_the_closest_pair_first() {
        let taxa = vec![seq("a", "AAAA"), seq("b", "AAAT"), seq("c", "AATT")];
        let trace = cluster(&taxa, DistanceModel::P, Linkage::Average);
        assert_eq!(trace.steps.len(), 2);
        assert_eq!(trace.nodes.len(), 5);

        let first = &trace.steps[0];
        assert_eq!((first.left, first.right), (0, 1));
        assert!((first.distance - 0.25).abs() < 1e-6);
        assert!((first.height - 0.125).abs() < 1e-6);

        let second = &trace.steps[1];
        assert_eq!(second.node, trace.root);
        assert!((second.distance - 0.375).abs() < 1e-6);
        assert!((second.height - 0.1875).abs() < 1e-6);
        assert_eq!(trace.nodes[trace.root].size, 3);
    }

    #[test]
    fn upgma_keeps_heights_monotone() {
        let taxa = vec![
            seq("a", "ACGTACGT"),
            seq("b", "ACGTACGA"),
            seq("c", "ACGTTCGA"),
            seq("d", "AGGTTCGA"),
            seq("e", "AGGTTCAA"),
        ];
        let trace = cluster(&taxa, DistanceModel::JukesCantor, Linkage::Average);
        assert_eq!(trace.nodes.len(), 2 * taxa.len() - 1);
        for pair in trace.steps.windows(2) {
            assert!(pair[1].height >= pair[0].height - 1e-6);
        }
        assert_eq!(trace.descendants(trace.root).len(), taxa.len());
        assert_eq!(trace.visible_nodes(0), taxa.len());
        assert_eq!(trace.visible_nodes(usize::MAX), trace.nodes.len());
    }

    #[test]
    fn linkage_changes_the_shape_not_the_leaves() {
        let taxa = vec![
            seq("a", "AAAAAAAA"),
            seq("b", "AAAAAAAT"),
            seq("c", "AAAAAATT"),
            seq("d", "TTTTTTTT"),
        ];
        let average = cluster(&taxa, DistanceModel::P, Linkage::Average);
        let single = cluster(&taxa, DistanceModel::P, Linkage::Single);
        let complete = cluster(&taxa, DistanceModel::P, Linkage::Complete);

        for trace in [&average, &single, &complete] {
            assert_eq!(trace.nodes.len(), 2 * taxa.len() - 1);
            assert_eq!(trace.descendants(trace.root).len(), taxa.len());
            for pair in trace.steps.windows(2) {
                assert!(pair[1].distance >= pair[0].distance - 1e-6);
            }
        }
        // Single linkage chains: the new cluster keeps the smaller distance to
        // everything, so later merges happen as early as possible.
        assert!(single.max_height() <= complete.max_height() + 1e-6);
        assert!(single.steps[2].distance <= average.steps[2].distance + 1e-6);
        assert!(complete.steps[2].distance >= average.steps[2].distance - 1e-6);
    }

    #[test]
    fn single_linkage_keeps_the_minimum_and_complete_the_maximum() {
        let taxa = vec![
            seq("a", "AAAAAAAA"),
            seq("b", "AAAAAAAT"),
            seq("c", "AAAAAATT"),
        ];
        let single = cluster(&taxa, DistanceModel::P, Linkage::Single);
        let complete = cluster(&taxa, DistanceModel::P, Linkage::Complete);
        // The second merge joins the cluster {a,b} to c: single linkage keeps
        // the smaller of d(a,c) and d(b,c), complete the larger.
        assert!((single.steps[1].distance - 0.125).abs() < 1e-6);
        assert!((complete.steps[1].distance - 0.25).abs() < 1e-6);
    }

    #[test]
    fn upgma_of_one_taxon_is_the_leaf_itself() {
        let trace = cluster(&[seq("solo", "ACGT")], DistanceModel::P, Linkage::Average);
        assert_eq!(trace.root, 0);
        assert!(trace.steps.is_empty());
        assert_eq!(trace.descendants(trace.root), vec![0]);
    }

    #[test]
    #[should_panic(expected = "equal length")]
    fn unequal_sequences_are_rejected() {
        let taxa = vec![seq("a", "ACGT"), seq("b", "ACG")];
        cluster(&taxa, DistanceModel::P, Linkage::Average);
    }
}
