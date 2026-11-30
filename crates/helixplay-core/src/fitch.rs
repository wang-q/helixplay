//! Fitch small parsimony: the tree votes, one column at a time.
//!
//! `tree` and `nj` squeeze two sequences into one distance and build a tree
//! from the numbers. This one never builds a distance. The tree is given, and
//! every column is scored on it: a bottom-up pass collects the letters each
//! node could hold, a top-down pass picks one. Where two child sets share no
//! letter the column has to pay for a change — that is the whole algorithm.
//!
//! Six ticks per column, three up and three down. The two passes are not
//! symmetric: the upward pass only narrows sets and counts what it pays, the
//! downward pass is where a letter is actually chosen, and a chosen letter that
//! is missing from a child's set is a change on that edge.

/// Leaves in the fixed topology, left to right.
pub const LEAVES: usize = 4;
/// Arena size: four leaves, two inner nodes, then the root.
pub const NODES: usize = LEAVES + 3;
/// Index of the root.
pub const ROOT: usize = NODES - 1;
/// Inner nodes in the order the upward pass reaches them.
pub const UP: [usize; 3] = [4, 5, ROOT];
/// Inner nodes in the order the downward pass reaches them.
pub const DOWN: [usize; 3] = [ROOT, 4, 5];
/// Ticks one column takes: three up, three down.
pub const PER_COLUMN: usize = UP.len() + DOWN.len();

/// Children of every node; leaves have none.
const CHILDREN: [Option<(usize, usize)>; NODES] = [
    None,
    None,
    None,
    None,
    Some((0, 1)),
    Some((2, 3)),
    Some((4, 5)),
];

/// Parent of every node; the root has none.
const PARENT: [Option<usize>; NODES] = [
    Some(4),
    Some(4),
    Some(5),
    Some(5),
    Some(ROOT),
    Some(ROOT),
    None,
];

/// One tree plus the columns scored on it.
pub struct Example {
    /// Identifier used by `--example`.
    pub id: &'static str,
    /// Name in the subtitle.
    pub zh: &'static str,
    /// Name in the subtitle, English.
    pub en: &'static str,
    /// One sentence the dump prints: what the reader should find.
    pub question: &'static str,
    /// Species at the leaves, in leaf order; `(zh, en)`.
    pub taxa: [(&'static str, &'static str); LEAVES],
    /// One row per column, one letter per leaf.
    pub columns: &'static [&'static [u8; LEAVES]],
}

/// The examples. Both sit on the same tree so the reader can compare columns,
/// not shapes: only the letters change.
pub static EXAMPLES: &[Example] = &[
    Example {
        id: "fitch-apes",
        zh: "四种灵长类",
        en: "Four primates",
        question: "这六列合起来，最少要改几个字母？",
        taxa: [
            ("人", "human"),
            ("黑猩猩", "chimp"),
            ("大猩猩", "gorilla"),
            ("猩猩", "orang"),
        ],
        columns: &[b"AAAA", b"AAAG", b"AGGA", b"CCTC", b"AAGG", b"GAAG"],
    },
    Example {
        id: "fitch-four",
        zh: "四个字母都出现",
        en: "All four letters",
        question: "字母种类多，就一定更贵吗？",
        taxa: [
            ("人", "human"),
            ("黑猩猩", "chimp"),
            ("大猩猩", "gorilla"),
            ("猩猩", "orang"),
        ],
        columns: &[b"ACGT", b"AAAA", b"CCCC", b"ACCC", b"GGGA", b"TTTT"],
    },
];

/// Looks up an example by identifier.
pub fn example(id: &str) -> Option<&'static Example> {
    EXAMPLES.iter().find(|entry| entry.id == id)
}

/// Where one tick sits in the replay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The question: the leaves carry the first column, no node has a set yet.
    Ask,
    /// Node `node` of column `column` just got its set.
    Up { column: usize, node: usize },
    /// Node `node` of column `column` just got its letter.
    Down { column: usize, node: usize },
    /// Past the end: every column is scored.
    Done,
}

/// How far the two passes have got inside one column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    /// Column on screen.
    pub column: usize,
    /// Inner nodes whose set is known, in `UP` order.
    pub up: usize,
    /// Inner nodes whose letter is fixed, in `DOWN` order.
    pub down: usize,
}

impl Progress {
    /// True once `node` has its set.
    pub fn has_set(&self, node: usize) -> bool {
        UP.iter()
            .position(|slot| *slot == node)
            .is_some_and(|index| index < self.up)
    }

    /// True once `node` has its letter.
    pub fn has_letter(&self, node: usize) -> bool {
        DOWN.iter()
            .position(|slot| *slot == node)
            .is_some_and(|index| index < self.down)
    }

    /// True for the node the current tick is working on.
    pub fn working(&self, node: usize) -> bool {
        if self.down > 0 {
            DOWN.get(self.down - 1) == Some(&node)
        } else if self.up > 0 {
            UP.get(self.up - 1) == Some(&node)
        } else {
            false
        }
    }
}

/// One column, scored: the sets the upward pass built and the letters the
/// downward pass chose.
pub struct Column {
    /// Letters each node could hold after the upward pass, in alphabet order.
    pub sets: [Vec<u8>; NODES],
    /// Letter each node ended up with, once the downward pass reached it.
    pub fixed: [Option<u8>; NODES],
    /// Nodes whose two children shared no letter: one change is paid there.
    pub paid: [bool; NODES],
    /// Nodes whose edge to the parent carries a change; the root never does.
    pub changed: [bool; NODES],
    /// Minimum number of changes for this column.
    pub cost: usize,
}

impl Column {
    /// Scores one column: the upward pass, then the downward pass.
    fn score(symbols: &[u8; LEAVES]) -> Self {
        let mut sets: [Vec<u8>; NODES] = std::array::from_fn(|_| Vec::new());
        let mut paid = [false; NODES];
        for leaf in 0..LEAVES {
            sets[leaf] = vec![symbols[leaf]];
        }
        for node in UP {
            let (left, right) = CHILDREN[node].expect("inner node has children");
            let mut shared: Vec<u8> = sets[left]
                .iter()
                .copied()
                .filter(|letter| sets[right].contains(letter))
                .collect();
            if shared.is_empty() {
                paid[node] = true;
                let mut both: Vec<u8> = sets[left]
                    .iter()
                    .chain(sets[right].iter())
                    .copied()
                    .collect();
                both.sort_unstable();
                both.dedup();
                shared = both;
            }
            sets[node] = shared;
        }

        let mut fixed = [None; NODES];
        for leaf in 0..LEAVES {
            fixed[leaf] = Some(symbols[leaf]);
        }
        for node in DOWN {
            let chosen = match PARENT[node] {
                None => sets[node][0],
                Some(parent) => {
                    let above = fixed[parent].expect("the parent is fixed first");
                    if sets[node].contains(&above) {
                        above
                    } else {
                        sets[node][0]
                    }
                }
            };
            fixed[node] = Some(chosen);
        }

        // A change can land on a leaf's edge, not only on an inner one: when
        // the root picks `A` for a set `{A,G}`, the `G` leaf below it is the
        // one that changes. Counting every edge is what matches the upward
        // pass, which only counts inner nodes.
        let mut changed = [false; NODES];
        for node in 0..NODES {
            if let Some(parent) = PARENT[node] {
                changed[node] = fixed[node] != fixed[parent];
            }
        }

        let cost = paid.iter().filter(|flag| **flag).count();
        debug_assert_eq!(
            cost,
            changed.iter().filter(|flag| **flag).count(),
            "the two passes must agree on what the column costs"
        );
        Self {
            sets,
            fixed,
            paid,
            changed,
            cost,
        }
    }
}

/// Every column scored, plus the totals the panel reports.
pub struct Trace {
    example: &'static Example,
    columns: Vec<Column>,
}

impl Trace {
    /// Number of columns.
    pub fn columns(&self) -> usize {
        self.columns.len()
    }

    /// The example behind the trace.
    pub fn example(&self) -> &'static Example {
        self.example
    }

    /// One scored column.
    pub fn column(&self, index: usize) -> &Column {
        &self.columns[index]
    }

    /// Letters at the leaves of `column`, in leaf order.
    pub fn symbols(&self, column: usize) -> [u8; LEAVES] {
        *self.example.columns[column]
    }

    /// Ticks: the question, six per column, then one for the total.
    pub fn timeline_len(&self) -> usize {
        self.columns.len() * PER_COLUMN + 2
    }

    /// Where a tick sits.
    pub fn stage_at(&self, tick: usize) -> Stage {
        if tick == 0 {
            return Stage::Ask;
        }
        if tick + 1 >= self.timeline_len() {
            return Stage::Done;
        }
        let index = tick - 1;
        let column = index / PER_COLUMN;
        let step = index % PER_COLUMN;
        match UP.get(step) {
            Some(node) => Stage::Up {
                column,
                node: *node,
            },
            None => Stage::Down {
                column,
                node: DOWN[step - UP.len()],
            },
        }
    }

    /// Which column is on screen and how far its two passes have got.
    pub fn progress_at(&self, tick: usize) -> Progress {
        let last = self.columns.len() - 1;
        if tick == 0 {
            return Progress {
                column: 0,
                up: 0,
                down: 0,
            };
        }
        if tick >= self.timeline_len() - 1 {
            return Progress {
                column: last,
                up: UP.len(),
                down: DOWN.len(),
            };
        }
        let index = tick - 1;
        let column = index / PER_COLUMN;
        let step = index % PER_COLUMN;
        if step < UP.len() {
            Progress {
                column,
                up: step + 1,
                down: 0,
            }
        } else {
            Progress {
                column,
                up: UP.len(),
                down: step - UP.len() + 1,
            }
        }
    }

    /// Columns fully scored at `tick`.
    pub fn scored_columns(&self, tick: usize) -> usize {
        let progress = self.progress_at(tick);
        if progress.down == DOWN.len() {
            progress.column + 1
        } else {
            progress.column
        }
    }

    /// Changes in the columns finished so far.
    pub fn score_upto(&self, tick: usize) -> usize {
        self.columns
            .iter()
            .take(self.scored_columns(tick))
            .map(|column| column.cost)
            .sum()
    }

    /// What the "count the letters, subtract one" rule would charge for the
    /// columns finished so far. The screen shows this beside the real total,
    /// because the gap is the lesson.
    pub fn naive_upto(&self, tick: usize) -> usize {
        (0..self.scored_columns(tick))
            .map(|index| naive_cost(self.example.columns[index]))
            .sum()
    }

    /// Changes in every column.
    pub fn total(&self) -> usize {
        self.columns.iter().map(|column| column.cost).sum()
    }

    /// What the letter-counting rule would charge for every column.
    pub fn naive_total(&self) -> usize {
        self.example.columns.iter().map(|row| naive_cost(row)).sum()
    }
}

/// "One column has k different letters, so it costs k − 1" — the rule that
/// ignores the tree and therefore lets the two `A`s in `A G G A` share one
/// change nobody can actually make.
pub fn naive_cost(symbols: &[u8; LEAVES]) -> usize {
    let mut letters: Vec<u8> = symbols.to_vec();
    letters.sort_unstable();
    letters.dedup();
    letters.len().saturating_sub(1)
}

/// Scores an example.
pub fn trace(example: &'static Example) -> Trace {
    let columns = example
        .columns
        .iter()
        .map(|row| Column::score(row))
        .collect();
    Trace { example, columns }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apes() -> &'static Example {
        EXAMPLES
            .iter()
            .find(|entry| entry.id == "fitch-apes")
            .unwrap()
    }

    /// The six columns of the first example, worked out by hand: no change,
    /// one leaf changed, a sandwich, one leaf changed, one split at the root,
    /// another sandwich.
    #[test]
    fn the_upward_pass_pays_once_per_disjoint_pair() {
        let trace = super::trace(apes());
        let costs: Vec<usize> =
            (0..trace.columns()).map(|i| trace.column(i).cost).collect();
        assert_eq!(costs, vec![0, 1, 2, 1, 1, 2]);
        assert_eq!(trace.total(), 7);
    }

    /// The set on each node is the letters it could still hold, and the upward
    /// pass only ever shrinks what its children offered.
    #[test]
    fn a_node_keeps_the_letters_its_children_share() {
        let trace = super::trace(apes());
        // Column 3 is A G G A: neither inner node has a letter both children
        // share, so both pay, and the root can still be either letter.
        let column = trace.column(2);
        assert_eq!(column.sets[4], vec![b'A', b'G']);
        assert_eq!(column.sets[5], vec![b'A', b'G']);
        assert_eq!(column.sets[ROOT], vec![b'A', b'G']);
        assert!(column.paid[4] && column.paid[5]);
        assert!(!column.paid[ROOT], "the root's children do intersect");
        assert_eq!(column.cost, 2);

        // Column 5 is A A G G: the split is at the root, so the root pays and
        // both inner nodes keep one letter.
        let column = trace.column(4);
        assert_eq!(column.sets[4], vec![b'A']);
        assert_eq!(column.sets[5], vec![b'G']);
        assert!(column.paid[ROOT]);
        assert_eq!(column.cost, 1);
    }

    /// The downward pass is not free information: it has to pick a letter, and
    /// the count of changed edges has to match what the upward pass paid.
    #[test]
    fn the_downward_pass_agrees_with_the_upward_one() {
        for entry in EXAMPLES {
            let trace = super::trace(entry);
            for index in 0..trace.columns() {
                let column = trace.column(index);
                let changed = column.changed.iter().filter(|flag| **flag).count();
                assert_eq!(changed, column.cost, "{} column {}", entry.id, index + 1);
                for node in DOWN {
                    assert!(column.fixed[node].is_some(), "{} column {index}", entry.id);
                    assert!(
                        column.sets[node].contains(&column.fixed[node].unwrap()),
                        "{} column {index}: the letter must come from the set",
                        entry.id
                    );
                }
            }
        }
    }

    /// No assignment of letters to the three inner nodes beats what the two
    /// passes found: 4^3 combinations is small enough to check them all.
    #[test]
    fn no_assignment_is_cheaper_than_the_two_passes() {
        for entry in EXAMPLES {
            let trace = super::trace(entry);
            for (index, symbols) in entry.columns.iter().enumerate() {
                let symbols = *symbols;
                let mut letters: Vec<u8> = symbols.to_vec();
                letters.sort_unstable();
                letters.dedup();
                let mut best = usize::MAX;
                for left in &letters {
                    for right in &letters {
                        for root in &letters {
                            let pick = |node: usize| -> u8 {
                                match node {
                                    0..=3 => symbols[node],
                                    4 => *left,
                                    5 => *right,
                                    _ => *root,
                                }
                            };
                            let total = (0..NODES)
                                .filter_map(|node| {
                                    PARENT[node].map(|parent| (node, parent))
                                })
                                .filter(|(node, parent)| pick(*node) != pick(*parent))
                                .count();
                            best = best.min(total);
                        }
                    }
                }
                assert_eq!(
                    trace.column(index).cost,
                    best,
                    "{} column {}",
                    entry.id,
                    index + 1
                );
            }
        }
    }

    /// Counting the letters and subtracting one is always at most the tree's
    /// answer, and on the first example it is strictly less: that gap is what
    /// the screen is for.
    #[test]
    fn counting_letters_understates_the_tree() {
        let trace = super::trace(apes());
        assert_eq!(trace.naive_total(), 5);
        assert!(trace.naive_total() < trace.total());
        // The sandwich column is where the two rules disagree first.
        assert_eq!(naive_cost(&trace.symbols(2)), 1);
        assert_eq!(trace.column(2).cost, 2);

        // The second example is the counter-case: four different letters cost
        // three, and the rule happens to get that one right.
        let four = EXAMPLES
            .iter()
            .find(|entry| entry.id == "fitch-four")
            .unwrap();
        let trace = super::trace(four);
        assert_eq!(naive_cost(&trace.symbols(0)), 3);
        assert_eq!(trace.column(0).cost, 3);
        assert!(trace.naive_total() <= trace.total());
    }

    /// Six ticks a column, and the two passes never interleave: the third up
    /// tick is always followed by the root's letter, never by another set.
    #[test]
    fn the_ticks_walk_up_three_then_down_three() {
        let trace = super::trace(apes());
        assert_eq!(trace.timeline_len(), 38);
        assert_eq!(trace.stage_at(0), Stage::Ask);
        assert_eq!(trace.stage_at(1), Stage::Up { column: 0, node: 4 });
        assert_eq!(trace.stage_at(6), Stage::Down { column: 0, node: 5 });
        assert_eq!(trace.stage_at(7), Stage::Up { column: 1, node: 4 });
        assert_eq!(trace.stage_at(37), Stage::Done);
        for tick in 0..trace.timeline_len() {
            let progress = trace.progress_at(tick);
            assert!(progress.column < trace.columns());
            assert!(progress.up <= UP.len() && progress.down <= DOWN.len());
        }
    }

    /// Nothing is scored before the column is finished, so the running total
    /// never jumps by half a column.
    #[test]
    fn a_column_only_counts_once_both_passes_are_done() {
        let trace = super::trace(apes());
        assert_eq!(trace.score_upto(0), 0);
        assert_eq!(trace.score_upto(5), 0, "five ticks into the first column");
        assert_eq!(trace.score_upto(6), 0, "the first column costs nothing");
        assert_eq!(trace.score_upto(8), 0, "two ticks into column two");
        assert_eq!(trace.score_upto(12), 1, "column two is done");
        assert_eq!(trace.score_upto(37), trace.total());
    }
}
