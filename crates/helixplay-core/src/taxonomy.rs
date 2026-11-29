//! The taxonomy tree: one name's lineage, and the tree several names share.
//!
//! Nothing here is computed from sequences. The tree already exists — it is
//! stored as one row per node with a single parent pointer — and the replay is
//! about reading it: climb one lineage to the root, let the other lineages meet
//! it, then keep only the nodes that are still forks. That last step is why a
//! printed tree has fewer nodes than the database it came from.
//!
//! The sample below is hand-written after NCBI's tree, with some cladistic
//! levels left out so the whole thing fits one screen. It is teaching data, not
//! a dump: the names and ranks are right, the counts are not.

use std::collections::HashSet;

/// One node of the built-in sample.
#[derive(Clone, Copy, Debug)]
pub struct Taxon {
    /// Scientific name, as written on the screen.
    pub name: &'static str,
    /// Rank in NCBI's spelling: `species`, `genus`, `clade`, `no rank`.
    pub rank: &'static str,
    /// Index of the parent; `None` only for the root.
    pub parent: Option<usize>,
}

/// The sample tree, shared by every example.
///
/// A parent always sits before its children, so one forward pass can tell the
/// shape. Every path ends at `root` (index 0), which is the way NCBI stores it:
/// the root is the one node without a parent.
pub static NODES: &[Taxon] = &[
    Taxon {
        name: "root",
        rank: "no rank",
        parent: None,
    },
    Taxon {
        name: "cellular organisms",
        rank: "no rank",
        parent: Some(0),
    },
    Taxon {
        name: "Bacteria",
        rank: "superkingdom",
        parent: Some(1),
    },
    Taxon {
        name: "Proteobacteria",
        rank: "phylum",
        parent: Some(2),
    },
    Taxon {
        name: "Gammaproteobacteria",
        rank: "class",
        parent: Some(3),
    },
    Taxon {
        name: "Enterobacterales",
        rank: "order",
        parent: Some(4),
    },
    Taxon {
        name: "Enterobacteriaceae",
        rank: "family",
        parent: Some(5),
    },
    Taxon {
        name: "Escherichia",
        rank: "genus",
        parent: Some(6),
    },
    Taxon {
        name: "Escherichia coli",
        rank: "species",
        parent: Some(7),
    },
    Taxon {
        name: "Eukaryota",
        rank: "superkingdom",
        parent: Some(1),
    },
    Taxon {
        name: "Viridiplantae",
        rank: "kingdom",
        parent: Some(9),
    },
    Taxon {
        name: "Streptophyta",
        rank: "clade",
        parent: Some(10),
    },
    Taxon {
        name: "Arabidopsis",
        rank: "genus",
        parent: Some(11),
    },
    Taxon {
        name: "Arabidopsis thaliana",
        rank: "species",
        parent: Some(12),
    },
    Taxon {
        name: "Opisthokonta",
        rank: "clade",
        parent: Some(9),
    },
    Taxon {
        name: "Metazoa",
        rank: "kingdom",
        parent: Some(14),
    },
    Taxon {
        name: "Arthropoda",
        rank: "phylum",
        parent: Some(15),
    },
    Taxon {
        name: "Insecta",
        rank: "class",
        parent: Some(16),
    },
    Taxon {
        name: "Drosophila",
        rank: "genus",
        parent: Some(17),
    },
    Taxon {
        name: "Drosophila melanogaster",
        rank: "species",
        parent: Some(18),
    },
    Taxon {
        name: "Chordata",
        rank: "phylum",
        parent: Some(15),
    },
    Taxon {
        name: "Craniata",
        rank: "clade",
        parent: Some(20),
    },
    Taxon {
        name: "Vertebrata",
        rank: "clade",
        parent: Some(21),
    },
    Taxon {
        name: "Teleostei",
        rank: "clade",
        parent: Some(22),
    },
    Taxon {
        name: "Danio rerio",
        rank: "species",
        parent: Some(23),
    },
    Taxon {
        name: "Tetrapoda",
        rank: "clade",
        parent: Some(22),
    },
    Taxon {
        name: "Amniota",
        rank: "clade",
        parent: Some(25),
    },
    Taxon {
        name: "Mammalia",
        rank: "class",
        parent: Some(26),
    },
    Taxon {
        name: "Eutheria",
        rank: "clade",
        parent: Some(27),
    },
    Taxon {
        name: "Primates",
        rank: "order",
        parent: Some(28),
    },
    Taxon {
        name: "Hominoidea",
        rank: "clade",
        parent: Some(29),
    },
    Taxon {
        name: "Hominidae",
        rank: "family",
        parent: Some(30),
    },
    Taxon {
        name: "Homo",
        rank: "genus",
        parent: Some(31),
    },
    Taxon {
        name: "Homo sapiens",
        rank: "species",
        parent: Some(32),
    },
    Taxon {
        name: "Homo neanderthalensis",
        rank: "species",
        parent: Some(32),
    },
    Taxon {
        name: "Pan",
        rank: "genus",
        parent: Some(31),
    },
    Taxon {
        name: "Pan troglodytes",
        rank: "species",
        parent: Some(35),
    },
    Taxon {
        name: "Rodentia",
        rank: "order",
        parent: Some(27),
    },
    Taxon {
        name: "Muridae",
        rank: "family",
        parent: Some(37),
    },
    Taxon {
        name: "Mus",
        rank: "genus",
        parent: Some(38),
    },
    Taxon {
        name: "Mus musculus",
        rank: "species",
        parent: Some(39),
    },
];

/// The two ranks the last act cuts across: an internal one whose nodes sit at
/// very different depths, then the leaves.
pub const CUT_RANKS: [&str; 2] = ["class", "species"];

/// A set of leaves to read the sample tree with.
pub struct TaxExample {
    /// Stable identifier used by `--example` and the CLI tools.
    pub id: &'static str,
    /// Chinese title.
    pub zh: &'static str,
    /// English title.
    pub en: &'static str,
    /// Leaf whose lineage the first act climbs.
    pub focus: &'static str,
    /// Leaves on screen, by scientific name.
    pub leaves: &'static [&'static str],
}

/// Built-in examples: the familiar six, and three apes that show what a smaller
/// leaf set does to the same tree.
pub static EXAMPLES: &[TaxExample] = &[
    TaxExample {
        id: "tax-familiar",
        zh: "六种生物 · 一条到根",
        en: "Six species, one path to the root",
        focus: "Homo sapiens",
        leaves: &[
            "Escherichia coli",
            "Arabidopsis thaliana",
            "Drosophila melanogaster",
            "Danio rerio",
            "Homo sapiens",
            "Mus musculus",
        ],
    },
    TaxExample {
        id: "tax-genus",
        zh: "三种人科 · 共同祖先在属内",
        en: "Three hominids, ancestor inside the genus",
        focus: "Homo sapiens",
        leaves: &["Homo sapiens", "Homo neanderthalensis", "Pan troglodytes"],
    },
];

/// Looks up an example by identifier.
pub fn example(id: &str) -> Option<&'static TaxExample> {
    EXAMPLES.iter().find(|entry| entry.id == id)
}

/// One lineage coming in: the nodes it adds and where it meets the tree.
#[derive(Clone, Debug)]
pub struct Join {
    /// Leaf this lineage ends at.
    pub leaf: usize,
    /// Node where it meets a lineage already on screen: their common ancestor.
    pub merge: usize,
    /// Nodes between `merge` and `leaf`, root-most first, leaf included.
    pub path: Vec<usize>,
}

/// Everything the viewer needs to replay one reading of the tree.
pub struct Trace {
    nodes: Vec<Taxon>,
    kept: Vec<bool>,
    children: Vec<Vec<usize>>,
    leaves: Vec<usize>,
    focus: usize,
    climb: Vec<usize>,
    joins: Vec<Join>,
    chains: Vec<Vec<usize>>,
}

/// The tree as it is drawn at one tick.
///
/// Hiding a chain leaves its two ends on screen with nothing between them, so
/// the drawing does not follow `Taxon::parent`: it follows [`parent`], the
/// nearest ancestor that is still there. That is also why depth shrinks when a
/// chain goes away — the edge is still one edge on paper.
///
/// [`parent`]: OnScreen::parent
pub struct OnScreen {
    /// Whether each node is on screen.
    pub visible: Vec<bool>,
    /// Nearest ancestor still on screen; `None` for the root and hidden nodes.
    pub parent: Vec<Option<usize>>,
    /// Edges to the root; `None` when hidden. The climb frontier counts the
    /// edges above it that are not drawn yet, the rest count what is on screen.
    pub depth: Vec<Option<usize>>,
}

impl OnScreen {
    /// Deepest node on screen.
    pub fn max_depth(&self) -> usize {
        self.depth.iter().flatten().copied().max().unwrap_or(0)
    }

    /// How many nodes are on screen.
    pub fn count(&self) -> usize {
        self.visible.iter().filter(|on| **on).count()
    }
}

impl Trace {
    /// Prunes [`NODES`] to the example's leaves and works out the four acts.
    pub fn build(example: &TaxExample) -> Trace {
        let nodes = NODES.to_vec();
        let index_of = |name: &str| {
            nodes
                .iter()
                .position(|node| node.name == name)
                .unwrap_or_else(|| panic!("no node named '{name}' in the sample"))
        };

        let focus = index_of(example.focus);
        let mut kept = vec![false; nodes.len()];
        for leaf in example.leaves {
            let mut current = Some(index_of(leaf));
            while let Some(id) = current {
                kept[id] = true;
                current = nodes[id].parent;
            }
        }

        let mut children = vec![Vec::new(); nodes.len()];
        for (id, node) in nodes.iter().enumerate() {
            if !kept[id] {
                continue;
            }
            if let Some(parent) = node.parent {
                children[parent].push(id);
            }
        }

        let leaves = depth_first_leaves(0, &children);
        debug_assert_eq!(leaves.len(), example.leaves.len());

        // The first act: the focus leaf up to the root, root first.
        let mut climb = Vec::new();
        let mut current = Some(focus);
        while let Some(id) = current {
            climb.push(id);
            current = nodes[id].parent;
        }
        climb.reverse();

        // Every other leaf meets the focus lineage somewhere; that node is the
        // common ancestor, and the unshared tail is what this join adds.
        let on_climb: HashSet<usize> = climb.iter().copied().collect();
        let mut joins: Vec<Join> = leaves
            .iter()
            .filter(|leaf| **leaf != focus)
            .map(|leaf| {
                let mut path = vec![*leaf];
                let mut current = nodes[*leaf].parent;
                while let Some(id) = current {
                    if on_climb.contains(&id) {
                        path.reverse();
                        return Join {
                            leaf: *leaf,
                            merge: id,
                            path,
                        };
                    }
                    path.push(id);
                    current = nodes[id].parent;
                }
                panic!("every leaf must reach the focus lineage");
            })
            .collect();
        // Closest relative first, so the tree grows outwards.
        joins.sort_by_key(|join| std::cmp::Reverse(depth_of(&nodes, join.merge)));

        let chains = collapse_order(&nodes, &kept, &children);

        Trace {
            nodes,
            kept,
            children,
            leaves,
            focus,
            climb,
            joins,
            chains,
        }
    }

    /// Node at `id`.
    pub fn node(&self, id: usize) -> &Taxon {
        &self.nodes[id]
    }

    /// Every node in the sample, on screen or not.
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Nodes this example keeps: the leaves and their ancestors.
    pub fn kept_count(&self) -> usize {
        self.kept.iter().filter(|kept| **kept).count()
    }

    /// Leaves in the order the drawing puts them, top to bottom.
    pub fn leaves(&self) -> &[usize] {
        &self.leaves
    }

    /// Leaf whose lineage the first act climbs.
    pub fn focus(&self) -> usize {
        self.focus
    }

    /// The focus lineage, root first.
    pub fn climb(&self) -> &[usize] {
        &self.climb
    }

    /// Lineages that join after the first one, closest relative first.
    pub fn joins(&self) -> &[Join] {
        &self.joins
    }

    /// Maximal runs of one-child nodes, in the order the third act removes
    /// them: deepest first, so the tree contracts from the tips inwards.
    pub fn chains(&self) -> &[Vec<usize>] {
        &self.chains
    }

    /// Nodes with two or more children in the pruned tree: the forks a drawing
    /// has room to label.
    pub fn forks(&self) -> Vec<usize> {
        (0..self.nodes.len())
            .filter(|id| self.kept[*id] && self.children[*id].len() >= 2)
            .collect()
    }

    /// Number of steps the climb takes: one per edge between focus and root.
    pub fn climb_len(&self) -> usize {
        self.climb.len() - 1
    }

    /// Last tick of the join act.
    pub fn join_end(&self) -> usize {
        self.climb_len() + self.joins.len()
    }

    /// Last tick of the rank cut.
    pub fn cut_end(&self) -> usize {
        self.join_end() + CUT_RANKS.len()
    }

    /// Tick the last chain disappears; the tick after it is the closing line.
    pub fn prune_end(&self) -> usize {
        self.cut_end() + self.chains.len()
    }

    /// Total replayable states: the question, the three acts, the closing line.
    pub fn timeline_len(&self) -> usize {
        self.prune_end() + 2
    }

    /// Which nodes are on screen at `tick`.
    pub fn visible_at(&self, tick: usize) -> Vec<bool> {
        let mut visible = vec![false; self.nodes.len()];
        visible[self.focus] = true;

        let climb_end = self.climb_len();
        if tick >= 1 {
            let revealed = (tick + 1).min(self.climb.len());
            for node in &self.climb[self.climb.len() - revealed..] {
                visible[*node] = true;
            }
        }

        if tick > climb_end {
            let done = (tick - climb_end).min(self.joins.len());
            for join in &self.joins[..done] {
                visible[join.leaf] = true;
                visible[join.merge] = true;
                for node in &join.path {
                    visible[*node] = true;
                }
            }
        }

        for chain in &self.chains[..self.pruned_at(tick)] {
            for node in chain {
                visible[*node] = false;
            }
        }

        visible
    }

    /// Distance from the root; `None` when the node is hidden. Hiding a chain
    /// is what shrinks these numbers.
    pub fn depths_at(&self, tick: usize) -> Vec<Option<usize>> {
        self.on_screen_at(tick).depth
    }

    /// The tree as the drawing sees it at `tick`.
    pub fn on_screen_at(&self, tick: usize) -> OnScreen {
        let visible = self.visible_at(tick);
        let mut parent = vec![None; self.nodes.len()];
        let mut depth: Vec<Option<usize>> = vec![None; self.nodes.len()];
        for id in 0..self.nodes.len() {
            if !visible[id] {
                continue;
            }
            let mut current = self.nodes[id].parent;
            while let Some(candidate) = current {
                if visible[candidate] {
                    parent[id] = Some(candidate);
                    depth[id] = Some(depth[candidate].unwrap_or(0) + 1);
                    break;
                }
                current = self.nodes[candidate].parent;
            }
            if parent[id].is_none() {
                // Nothing above this node is drawn yet -- the climb frontier,
                // whose parents only appear on the next ticks. Count those
                // edges anyway, so the axis keeps its length while the climb
                // runs and the frontier reports its real distance to the root.
                depth[id] = Some(depth_of(&self.nodes, id));
            }
        }
        OnScreen {
            visible,
            parent,
            depth,
        }
    }

    /// Deepest node on screen, used to scale the horizontal axis.
    pub fn max_depth_at(&self, tick: usize) -> usize {
        self.on_screen_at(tick).max_depth()
    }

    /// Node the narration is about at `tick`: the step just revealed, the merge
    /// that just happened, or the fork a chain left behind.
    pub fn focus_at(&self, tick: usize) -> Option<usize> {
        let climb_end = self.climb_len();
        if tick <= climb_end {
            return self.climb.get(self.climb.len() - 1 - tick).copied();
        }
        if tick <= self.join_end() {
            return Some(self.joins[tick - climb_end - 1].merge);
        }
        // The rank cuts are about a whole set of nodes, not one node.
        if tick > self.cut_end() && tick <= self.prune_end() {
            let chain = self.chains.get(tick - self.cut_end() - 1)?;
            return chain.first().and_then(|node| self.nodes[*node].parent);
        }
        None
    }

    /// How many lineages are fully on screen at `tick`.
    pub fn paths_at(&self, tick: usize) -> usize {
        let climbed = usize::from(tick >= self.climb_len());
        let joined = tick.saturating_sub(self.climb_len()).min(self.joins.len());
        let total = self.leaves.len();
        (climbed + joined).min(total)
    }

    /// Chains removed at `tick`.
    pub fn pruned_at(&self, tick: usize) -> usize {
        tick.saturating_sub(self.cut_end()).min(self.chains.len())
    }

    /// Visible nodes carrying `rank`, shallowest first.
    pub fn rank_nodes(&self, rank: &str, tick: usize) -> Vec<(usize, usize)> {
        let screen = self.on_screen_at(tick);
        let mut found: Vec<(usize, usize)> = screen
            .depth
            .iter()
            .enumerate()
            .filter_map(|(id, depth)| {
                let depth = (*depth)?;
                (self.nodes[id].rank == rank).then_some((id, depth))
            })
            .collect();
        found.sort_by_key(|(_, depth)| *depth);
        found
    }

    /// Rank cut on screen at `tick`, with each node and its depth.
    pub fn cut_at(&self, tick: usize) -> Option<(&'static str, Vec<(usize, usize)>)> {
        let after = tick.checked_sub(self.join_end())?;
        if after == 0 || after > CUT_RANKS.len() {
            return None;
        }
        let rank = CUT_RANKS[after - 1];
        Some((rank, self.rank_nodes(rank, tick)))
    }

    /// True when every node still on screen is a fork or a leaf.
    ///
    /// The root is exempt: it is the anchor the drawing hangs from, and in
    /// NCBI's shape it has a single child (`cellular organisms`) until the day
    /// that child is a fork itself.
    pub fn is_compact_at(&self, tick: usize) -> bool {
        let screen = self.on_screen_at(tick);
        let mut shown_children = vec![0usize; self.nodes.len()];
        for (id, parent) in screen.parent.iter().enumerate() {
            if screen.visible[id]
                && let Some(parent) = parent
            {
                shown_children[*parent] += 1;
            }
        }
        (1..self.nodes.len())
            .filter(|id| screen.visible[*id])
            .all(|id| shown_children[id] != 1)
    }
}

/// Depth of a node in the pruned tree, as a plain count of edges to the root.
fn depth_of(nodes: &[Taxon], id: usize) -> usize {
    let mut depth = 0;
    let mut current = nodes[id].parent;
    while let Some(parent) = current {
        depth += 1;
        current = nodes[parent].parent;
    }
    depth
}

/// Leaves under `root`, left to right, so branches never cross.
fn depth_first_leaves(root: usize, children: &[Vec<usize>]) -> Vec<usize> {
    let mut out = Vec::new();
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        if children[id].is_empty() {
            out.push(id);
        } else {
            for child in children[id].iter().rev() {
                stack.push(*child);
            }
        }
    }
    out
}

/// Maximal one-child runs, deepest first.
///
/// A run stops at a fork or a leaf, so collapsing every run in one pass leaves
/// a tree where no node has exactly one child.
fn collapse_order(
    nodes: &[Taxon],
    kept: &[bool],
    children: &[Vec<usize>],
) -> Vec<Vec<usize>> {
    let unary = |id: usize| children[id].len() == 1;
    let mut chains: Vec<Vec<usize>> = Vec::new();

    for (id, node) in nodes.iter().enumerate() {
        if !kept[id] || id == 0 || !unary(id) {
            continue;
        }
        // Only the head of a run starts one.
        if let Some(parent) = node.parent
            && parent != 0
            && unary(parent)
        {
            continue;
        }
        let mut chain = vec![id];
        let mut current = children[id][0];
        while unary(current) {
            chain.push(current);
            current = children[current][0];
        }
        chains.push(chain);
    }

    chains.sort_by_key(|chain| {
        let head = chain[0];
        (
            std::cmp::Reverse(depth_of(nodes, head)),
            std::cmp::Reverse(chain.len()),
            head,
        )
    });
    chains
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trace(id: &str) -> Trace {
        Trace::build(example(id).expect("built-in example"))
    }

    #[test]
    fn the_sample_is_a_tree_with_the_root_first() {
        assert!(NODES[0].parent.is_none());
        let mut names = HashSet::new();
        for (id, node) in NODES.iter().enumerate() {
            assert!(names.insert(node.name), "{} appears twice", node.name);
            if let Some(parent) = node.parent {
                assert!(parent < id, "{} has a parent after it", node.name);
            }
            assert!(!node.rank.is_empty());
        }
        // Every node reaches the root, which is what "one parent pointer" buys.
        for (id, node) in NODES.iter().enumerate() {
            assert_eq!(depth_of(NODES, id) > 0, id != 0, "{}", node.name);
        }
    }

    #[test]
    fn every_example_names_leaves_that_exist() {
        for entry in EXAMPLES {
            assert!(NODES.iter().any(|node| node.name == entry.focus));
            for leaf in entry.leaves {
                assert!(
                    NODES.iter().any(|node| node.name == *leaf),
                    "{}: no node named {leaf}",
                    entry.id
                );
            }
            assert_eq!(
                entry
                    .leaves
                    .iter()
                    .filter(|leaf| **leaf == entry.focus)
                    .count(),
                1,
                "{}: the focus has to be on screen",
                entry.id
            );
        }
    }

    #[test]
    fn the_climb_starts_at_the_root_and_ends_at_the_focus() {
        for entry in EXAMPLES {
            let trace = Trace::build(entry);
            assert_eq!(trace.climb().first(), Some(&0));
            assert_eq!(trace.climb().last(), Some(&trace.focus()));
            assert_eq!(trace.climb_len(), trace.climb().len() - 1);
            // The first act reveals exactly one node per tick, upwards.
            for tick in 1..=trace.climb_len() {
                let visible = trace.visible_at(tick);
                assert_eq!(visible.iter().filter(|on| **on).count(), tick + 1);
                assert!(visible[trace.focus()]);
            }
        }
    }

    #[test]
    fn every_join_meets_a_lineage_already_on_screen() {
        for entry in EXAMPLES {
            let trace = Trace::build(entry);
            let mut seen: HashSet<usize> = trace.climb().iter().copied().collect();
            for (index, join) in trace.joins().iter().enumerate() {
                assert!(
                    seen.contains(&join.merge),
                    "{}/{}: merge is not on screen yet",
                    entry.id,
                    index
                );
                assert_eq!(join.path.last(), Some(&join.leaf));
                for node in &join.path {
                    assert!(seen.insert(*node), "two joins add the same node");
                }
                // The path really is connected: every node is the child of the
                // one before it, or of the merge.
                let mut parent = join.merge;
                for node in &join.path {
                    assert_eq!(trace.node(*node).parent, Some(parent));
                    parent = *node;
                }
            }
        }
    }

    #[test]
    fn joins_run_closest_relative_first() {
        let trace = trace("tax-familiar");
        let merges: Vec<&str> = trace
            .joins()
            .iter()
            .map(|join| trace.node(join.merge).name)
            .collect();
        assert_eq!(
            merges,
            vec![
                "Mammalia",
                "Vertebrata",
                "Metazoa",
                "Eukaryota",
                "cellular organisms"
            ]
        );
    }

    #[test]
    fn chains_cover_every_one_child_node_and_nothing_else() {
        for entry in EXAMPLES {
            let trace = Trace::build(entry);
            let mut covered = HashSet::new();
            for chain in trace.chains() {
                for node in chain {
                    assert!(covered.insert(*node), "{}: node in two chains", entry.id);
                    assert_eq!(
                        (0..trace.node_count())
                            .filter(|child| trace.node(*child).parent == Some(*node))
                            .filter(|child| trace.kept[*child])
                            .count(),
                        1,
                        "{}: {} is not a one-child node",
                        entry.id,
                        trace.node(*node).name
                    );
                }
            }
            let unary = (1..trace.node_count())
                .filter(|id| trace.kept[*id])
                .filter(|id| trace.children[*id].len() == 1)
                .count();
            assert_eq!(covered.len(), unary, "{}", entry.id);
        }
    }

    #[test]
    fn the_third_act_leaves_only_forks_and_leaves() {
        let trace = trace("tax-familiar");
        let last = trace.timeline_len() - 1;
        let visible: Vec<usize> = trace
            .visible_at(last)
            .iter()
            .enumerate()
            .filter_map(|(id, on)| on.then_some(id))
            .collect();
        // Root, five forks and the six leaves: every other rank was a link in
        // a chain, and a chain is one line on paper.
        assert_eq!(visible.len(), 12, "{:?}", visible);
        let names: Vec<&str> = visible.iter().map(|id| trace.node(*id).name).collect();
        assert!(names.contains(&"cellular organisms"));
        assert!(names.contains(&"Eukaryota"));
        assert!(names.contains(&"Metazoa"));
        assert!(names.contains(&"Vertebrata"));
        assert!(names.contains(&"Mammalia"));
        assert!(!names.contains(&"Homo"), "the human chain was collapsed");
        assert!(trace.is_compact_at(last));
    }

    #[test]
    fn the_climb_frontier_is_the_only_node_without_its_parent() {
        for entry in EXAMPLES {
            let trace = Trace::build(entry);
            // Tick zero is the lone leaf; from the first climb step on, every
            // node that appears brings its parent with it, except the one the
            // narration is standing on.
            for tick in 1..=trace.join_end() {
                let screen = trace.on_screen_at(tick);
                for id in 0..trace.node_count() {
                    if !screen.visible[id] || Some(id) == trace.focus_at(tick) {
                        continue;
                    }
                    if let Some(parent) = trace.node(id).parent {
                        assert!(
                            screen.visible[parent],
                            "{}/tick {tick}: {} hangs off hidden {}",
                            entry.id,
                            trace.node(id).name,
                            trace.node(parent).name
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn depth_counts_the_edges_still_on_screen() {
        let trace = trace("tax-familiar");
        for tick in 1..trace.timeline_len() {
            let screen = trace.on_screen_at(tick);
            for id in 0..trace.node_count() {
                let Some(depth) = screen.depth[id] else {
                    continue;
                };
                match screen.parent[id] {
                    Some(parent) => assert_eq!(screen.depth[parent], Some(depth - 1)),
                    // The climb frontier has nothing drawn above it yet, so it
                    // reports its real distance to the root rather than zero.
                    None => assert_eq!(depth, depth_of(&trace.nodes, id)),
                }
            }
        }
        // The axis therefore keeps the climb's length while the climb runs: the
        // frontier does not slide when the joins start.
        for tick in 0..=trace.climb_len() {
            assert_eq!(trace.max_depth_at(tick), trace.climb_len(), "tick {tick}");
        }
        // Twenty-one steps up, then nine chains come out: the root is six
        // edges from a species once only the forks are left.
        let last = trace.timeline_len() - 1;
        assert_eq!(trace.max_depth_at(last), 6);
        assert_eq!(trace.depths_at(last)[trace.focus()], Some(6));
        assert_eq!(trace.climb_len(), 16);
    }

    #[test]
    fn the_timeline_asks_then_climbs_then_joins_then_cuts_then_prunes() {
        let trace = trace("tax-familiar");
        assert_eq!(trace.climb_len(), 16);
        assert_eq!(trace.joins().len(), 5);
        assert_eq!(trace.timeline_len(), 1 + 16 + 5 + 2 + 9 + 1);

        // Tick zero is the question: one dot on screen, the leaf to start from.
        let first = trace.visible_at(0);
        assert_eq!(first.iter().filter(|on| **on).count(), 1);
        assert!(first[trace.focus()]);
        assert_eq!(trace.focus_at(0), Some(trace.focus()));

        // The cut act shows both ranks, then gives way to the pruning.
        assert!(trace.cut_at(trace.join_end()).is_none());
        let (rank, nodes) = trace.cut_at(trace.join_end() + 1).expect("first cut");
        assert_eq!(rank, "class");
        assert_eq!(nodes.len(), 3);
        let (rank, nodes) = trace.cut_at(trace.join_end() + 2).expect("second cut");
        assert_eq!(rank, "species");
        assert_eq!(nodes.len(), 6);
        assert!(trace.cut_at(trace.prune_end()).is_none());
    }

    #[test]
    fn a_rank_cut_shows_the_same_rank_at_very_different_depths() {
        let trace = trace("tax-familiar");
        let (_, classes) = trace.cut_at(trace.join_end() + 1).expect("class cut");
        let depths: Vec<usize> = classes.iter().map(|(_, depth)| *depth).collect();
        assert_eq!(depths, vec![4, 6, 10]);
        let (_, species) = trace.cut_at(trace.join_end() + 2).expect("species cut");
        let deepest = species.iter().map(|(_, depth)| *depth).max().unwrap();
        let shallowest = species.iter().map(|(_, depth)| *depth).min().unwrap();
        assert!(deepest - shallowest >= 8);
    }

    #[test]
    fn a_smaller_leaf_set_leaves_longer_chains() {
        let six = trace("tax-familiar");
        let three = trace("tax-genus");
        assert!(three.climb_len() == six.climb_len());
        assert!(three.chains().len() < six.chains().len());
        let longest = three.chains().iter().map(Vec::len).max().unwrap();
        assert!(longest >= 13, "the three-ape tree is one long chain");
    }

    #[test]
    fn the_pruned_tree_keeps_every_tick_addressable() {
        for entry in EXAMPLES {
            let trace = Trace::build(entry);
            for tick in 0..trace.timeline_len() {
                let visible = trace.visible_at(tick);
                assert!(visible.iter().any(|on| *on));
                assert!(trace.max_depth_at(tick) <= trace.climb_len());
            }
            assert_eq!(trace.pruned_at(trace.prune_end()), trace.chains().len());
        }
    }
}
