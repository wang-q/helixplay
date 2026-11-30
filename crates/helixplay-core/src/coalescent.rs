//! Backwards in time: where a sample's tree comes from.
//!
//! Every other tree on this shelf is built from data - distances, characters,
//! likelihoods - and then treated as the answer. This screen asks the question
//! underneath: if you take eight sequences out of **one** population, how far
//! back do you have to walk before they share an ancestor, and why is that tree
//! not a species tree?
//!
//! The rule is Kingman's: with `k` lineages alive, each pair merges at rate
//! `1/N` per generation, so the wait for the next merge is `2N/(k(k-1))` and the
//! pair that merges is one of `C(k,2)`. Early merges come fast (28 pairs to pick
//! from at the start), the last one is slow (one pair, nothing else to do).
//!
//! The screen replays **one** realisation, with the waits written out as
//! constants so the picture is the same every time. The expectations it prints
//! are the arithmetic of the same rule: `E[MRCA] = 2N(1 - 1/n)` and total branch
//! length `2N * H(n-1)`. For eight lineages that is 1.75N, and the number of
//! labelled histories is `n!(n-1)!/2^(n-1)` - 1,587,600 of them.

/// Waits are kept in thousandths of `N` so a column of them adds exactly.
pub const SCALE: i32 = 1000;

/// One merge: two living lineages become one.
#[derive(Clone, Copy, Debug)]
pub struct Merge {
    /// One child: a sample index (`0..n`) or an earlier merge node.
    pub left: usize,
    /// The other child.
    pub right: usize,
    /// The node this merge creates; `sample + index`.
    pub node: usize,
    /// How long this wait lasted, in thousandths of `N` generations.
    pub wait: i32,
}

/// One sample of lineages and the tree they happen to have.
pub struct Example {
    /// Identifier used by `--example`.
    pub id: &'static str,
    /// Name in the subtitle.
    pub zh: &'static str,
    /// Name in the subtitle, English.
    pub en: &'static str,
    /// One sentence the dump prints: what the reader should find.
    pub question: &'static str,
    /// The English version of the question.
    pub question_en: &'static str,
    /// Effective population size, in generations.
    pub population: i32,
    /// How many sequences were sampled.
    pub sample: usize,
    /// The merges, in the order they happen (earliest first).
    pub merges: &'static [Merge],
}

/// The examples.
pub static EXAMPLES: &[Example] = &[
    Example {
        id: "coalescent-eight",
        zh: "八条序列，一个群",
        en: "eight sequences, one population",
        question: "同一个群里取八条序列，它们的共同祖先要往回找多久？",
        question_en: "how far back is the common ancestor of eight sequences from one population?",
        population: 1000,
        sample: 8,
        merges: &[
            Merge {
                left: 2,
                right: 6,
                node: 8,
                wait: 70,
            },
            Merge {
                left: 8,
                right: 5,
                node: 9,
                wait: 110,
            },
            Merge {
                left: 0,
                right: 4,
                node: 10,
                wait: 30,
            },
            Merge {
                left: 10,
                right: 7,
                node: 11,
                wait: 190,
            },
            Merge {
                left: 1,
                right: 3,
                node: 12,
                wait: 60,
            },
            Merge {
                left: 12,
                right: 9,
                node: 13,
                wait: 310,
            },
            Merge {
                left: 11,
                right: 13,
                node: 14,
                wait: 420,
            },
        ],
    },
    Example {
        id: "coalescent-four",
        zh: "四条序列，深得多",
        en: "four sequences, deeper",
        question: "换成四条，树的深度会不会只有八条的一半？",
        question_en: "with four sequences, is the tree half as deep?",
        population: 1000,
        sample: 4,
        merges: &[
            Merge {
                left: 1,
                right: 2,
                node: 4,
                wait: 300,
            },
            Merge {
                left: 4,
                right: 0,
                node: 5,
                wait: 520,
            },
            Merge {
                left: 5,
                right: 3,
                node: 6,
                wait: 1100,
            },
        ],
    },
];

/// Looks up an example by identifier.
pub fn example(id: &str) -> Option<&'static Example> {
    EXAMPLES.iter().find(|entry| entry.id == id)
}

impl Example {
    /// Nodes in the whole tree: the samples plus one per merge.
    pub fn nodes(&self) -> usize {
        self.sample + self.merges.len()
    }

    /// The root, which is the last merge.
    pub fn root(&self) -> usize {
        self.nodes() - 1
    }

    /// `C(k, 2)`: how many pairs could have merged next with `k` lineages alive.
    pub fn pairs(k: usize) -> usize {
        if k < 2 {
            return 0;
        }
        k * (k - 1) / 2
    }
}

/// Which part of the story a tick belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The sample and the question, nothing merged yet.
    Ask,
    /// One merge per tick, walking towards the ancestor.
    Merge,
    /// The depth, the total branch length, and the odds against this tree.
    Report,
}

/// One replayable state: how many merges have happened and how deep we are.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    /// Which part of the story this is.
    pub stage: Stage,
    /// Merges completed.
    pub merged: usize,
    /// Generations walked back so far, in thousandths of `N`.
    pub depth: i32,
    /// Lineages still alive.
    pub lineages: usize,
}

/// The whole replay, plus the numbers the screen prints beside it.
pub struct Trace {
    /// The example being replayed.
    pub example: &'static Example,
    steps: Vec<Step>,
}

impl Trace {
    /// Number of replayable states: the question, one tick per merge, the bill.
    pub fn timeline_len(&self) -> usize {
        self.steps.len()
    }

    /// The state at `tick`, clamped to the last one.
    pub fn step(&self, tick: usize) -> &Step {
        &self.steps[tick.min(self.steps.len() - 1)]
    }

    /// When a node lived, in thousandths of `N` back from the present.
    pub fn when(&self, node: usize) -> i32 {
        if node < self.example.sample {
            return 0;
        }
        self.example.merges[..=node - self.example.sample]
            .iter()
            .map(|merge| merge.wait)
            .sum()
    }

    /// Whether a node exists at `tick`: samples always do, a merge node appears
    /// on its own tick.
    pub fn exists(&self, tick: usize, node: usize) -> bool {
        node < self.example.sample || node - self.example.sample < self.step(tick).merged
    }

    /// Sample indices and merge nodes alive right before merge `merged`.
    pub fn lineages_at(&self, merged: usize) -> Vec<usize> {
        let mut alive: Vec<usize> = (0..self.example.sample).collect();
        for merge in &self.example.merges[..merged] {
            alive.retain(|&node| node != merge.left && node != merge.right);
            alive.push(merge.node);
        }
        alive.sort_unstable();
        alive
    }

    /// Total branch length of this realisation: every lineage is counted for
    /// each wait it sat through.
    pub fn total(&self) -> i32 {
        self.example
            .merges
            .iter()
            .enumerate()
            .map(|(index, merge)| merge.wait * (self.example.sample - index) as i32)
            .sum()
    }

    /// `2N(1 - 1/n)`: the expected depth of the whole sample, in thousandths.
    pub fn expected_depth(&self) -> i32 {
        let n = self.example.sample as f64;
        (2.0 * SCALE as f64 * (1.0 - 1.0 / n)).round() as i32
    }

    /// `2N * H(n-1)`: the expected total branch length, in thousandths.
    pub fn expected_total(&self) -> i32 {
        let harmonic: f64 = (1..self.example.sample).map(|k| 1.0 / k as f64).sum();
        (2.0 * SCALE as f64 * harmonic).round() as i32
    }

    /// How many labelled histories lead to a tree of this shape:
    /// `n!(n-1)! / 2^(n-1)`.
    pub fn histories(&self) -> u64 {
        let n = self.example.sample as u64;
        let mut top = 1u64;
        for k in 1..=n {
            top *= k;
        }
        let mut second = 1u64;
        for k in 1..n {
            second *= k;
        }
        top * second / (1u64 << (n - 1))
    }
}

/// Builds the replay: one tick per merge, with the running depth.
pub fn trace(example: &'static Example) -> Trace {
    let mut steps = vec![Step {
        stage: Stage::Ask,
        merged: 0,
        depth: 0,
        lineages: example.sample,
    }];
    let mut depth = 0;
    for (index, merge) in example.merges.iter().enumerate() {
        depth += merge.wait;
        steps.push(Step {
            stage: Stage::Merge,
            merged: index + 1,
            depth,
            lineages: example.sample - index - 1,
        });
    }
    steps.push(Step {
        stage: Stage::Report,
        merged: example.merges.len(),
        depth,
        lineages: 1,
    });
    Trace { example, steps }
}

/// Thousandths of `N` as the screen prints them.
pub fn turns(thousandths: i32) -> String {
    format!("{:.2}N", f64::from(thousandths) / f64::from(SCALE))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn replay(index: usize) -> Trace {
        trace(&EXAMPLES[index])
    }

    #[test]
    fn every_merge_joins_two_lineages_that_are_still_alive() {
        for entry in EXAMPLES {
            for (index, merge) in entry.merges.iter().enumerate() {
                let alive = trace(entry).lineages_at(index);
                assert!(alive.contains(&merge.left), "{} left", entry.id);
                assert!(alive.contains(&merge.right), "{} right", entry.id);
                assert_ne!(merge.left, merge.right);
                assert_eq!(merge.node, entry.sample + index);
            }
            // After the last merge exactly one lineage is left, and it is the root.
            let last = trace(entry).lineages_at(entry.merges.len());
            assert_eq!(last, vec![entry.root()]);
        }
    }

    #[test]
    fn the_depth_is_the_sum_of_the_waits() {
        let trace = replay(0);
        let last = trace.step(trace.timeline_len() - 1);
        let sum: i32 = EXAMPLES[0].merges.iter().map(|merge| merge.wait).sum();
        assert_eq!(last.depth, sum);
        assert_eq!(turns(last.depth), "1.19N");
        // And the state after merge `i` is the sum of the first `i + 1` waits.
        assert_eq!(trace.step(1).depth, 70);
        assert_eq!(trace.step(2).depth, 180);
    }

    #[test]
    fn the_expected_numbers_are_the_harmonic_ones() {
        let eight = replay(0);
        // 2N(1 - 1/8) = 1.75N and 2N * H(7) = 5.186N.
        assert_eq!(turns(eight.expected_depth()), "1.75N");
        assert_eq!(eight.expected_total(), 5186);
        // This realisation is shallower than the expectation and shorter than
        // it in total, which is allowed: it is one draw.
        assert!(eight.step(8).depth < eight.expected_depth());
        assert!(eight.total() < eight.expected_total());
        let four = replay(1);
        assert_eq!(turns(four.expected_depth()), "1.50N");
        // The four-lineage example goes the other way.
        assert!(four.step(3).depth > four.expected_depth());
    }

    #[test]
    fn the_total_branch_length_counts_every_lineage_that_sat_there() {
        let trace = replay(0);
        // 8*0.07 + 7*0.11 + 6*0.03 + 5*0.19 + 4*0.06 + 3*0.31 + 2*0.42
        assert_eq!(trace.total(), 560 + 770 + 180 + 950 + 240 + 930 + 840);
        assert_eq!(turns(trace.total()), "4.47N");
    }

    #[test]
    fn the_pairs_available_fall_from_twenty_eight_to_one() {
        let trace = replay(0);
        let counts: Vec<usize> = (1..=EXAMPLES[0].merges.len())
            .map(|tick| Example::pairs(trace.step(tick - 1).lineages))
            .collect();
        assert_eq!(counts, vec![28, 21, 15, 10, 6, 3, 1]);
        assert_eq!(Example::pairs(1), 0);
    }

    #[test]
    fn the_number_of_histories_is_the_factorial_formula() {
        // 8! * 7! / 2^7 and 4! * 3! / 2^3.
        assert_eq!(replay(0).histories(), 1_587_600);
        assert_eq!(replay(1).histories(), 18);
    }

    #[test]
    fn a_node_exists_only_after_its_merge() {
        let trace = replay(0);
        assert!(trace.exists(0, 0));
        assert!(!trace.exists(0, 8));
        assert!(trace.exists(1, 8));
        assert!(!trace.exists(1, 9));
        // The root appears on the very last merge tick, not at the report.
        assert!(!trace.exists(6, 14));
        assert!(trace.exists(7, 14));
    }

    #[test]
    fn every_example_names_itself() {
        for entry in EXAMPLES {
            assert_eq!(entry.nodes(), entry.sample + entry.merges.len());
            assert_eq!(entry.root(), entry.nodes() - 1);
            assert!(entry.population > 0);
            assert_eq!(example(entry.id).map(|found| found.id), Some(entry.id));
        }
    }
}
