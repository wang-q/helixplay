//! Netting: who explains which stretch of the reference.
//!
//! `chain` ends with one chain - an ordered set of blocks. A genome comparison
//! ends with thousands of them, most of which disagree about the same stretch,
//! and the question changes from "can these blocks be chained" to "who explains
//! this part of the reference".
//!
//! The answer is a tree, not a chain. Sort the chains by score and insert them
//! one at a time into whatever is still free:
//!
//! * the best chain takes its span, and the leftovers on either side become two
//!   smaller spaces, still at the level it landed in;
//! * the gaps *inside* a chain are spaces too, but one level deeper, so a later
//!   chain can land inside an earlier one;
//! * a chain whose span is not wholly inside one space is rejected. That is a
//!   normal outcome, not a failure: a net is a record of what could be placed,
//!   and "nothing fits here any more" is part of the answer.
//!
//! So coverage is not a switch between aligned and unaligned; it is a depth.
//! The same stretch of reference can be explained by three different sources,
//! one nested in the next.
//!
//! Three places where this is simpler than the tool it comes from (see
//! `docs/REFERENCE.md` §19): a chain is a span on the reference only, so the
//! query-side coordinates and the strand bookkeeping are gone; a chain is never
//! split across two spaces, it is rejected instead - the real builder cuts the
//! span at every space boundary and fills each piece; and there is no
//! score-against-subchains, no `qDup` / `qFar` annotation, no filtering pass.

/// Reference length in bases; the screen draws it end to end.
pub const REF: u32 = 60;

/// Narrowest leftover worth keeping as a space, in bases.
pub const MIN_SPACE: u32 = 2;

/// One aligned stretch of a chain, on the reference axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Block {
    /// First reference base.
    pub t0: u32,
    /// One past the last reference base.
    pub t1: u32,
}

impl Block {
    /// Bases this block aligns.
    pub fn bases(&self) -> u32 {
        self.t1 - self.t0
    }
}

/// A candidate chain: a span on the reference, made of one or more blocks.
#[derive(Clone, Copy)]
pub struct Chain {
    /// Name shown on the bar.
    pub id: &'static str,
    /// Source the chain comes from, drawn as a colour.
    pub group: char,
    /// Score, which is also its place in the queue.
    pub score: u32,
    /// First reference base of the span.
    pub t0: u32,
    /// One past the last reference base of the span.
    pub t1: u32,
    /// Aligned stretches inside the span.
    pub blocks: &'static [Block],
}

impl Chain {
    /// Bases the blocks align, i.e. the span minus the gaps inside it.
    pub fn aligned(&self) -> u32 {
        self.blocks.iter().map(Block::bases).sum()
    }

    /// Gaps inside the span, between consecutive blocks.
    pub fn inner(&self) -> Vec<(u32, u32)> {
        self.blocks
            .windows(2)
            .map(|pair| (pair[0].t1, pair[1].t0))
            .filter(|(from, to)| to > from)
            .collect()
    }
}

/// One worked example.
#[derive(Clone, Copy)]
pub struct Example {
    /// Id for `--example`.
    pub id: &'static str,
    /// Name in the subtitle.
    pub zh: &'static str,
    /// Name in the subtitle, English.
    pub en: &'static str,
    /// The question the opening frame asks.
    pub question: &'static str,
    /// Chains in any order; the trace sorts them by score.
    pub chains: &'static [Chain],
}

/// Every example, in `--example` order.
pub static EXAMPLES: [Example; 2] = [
    Example {
        id: "net-three-levels",
        zh: "三层与一条挤不进来的",
        en: "three levels, one turned away",
        question: "同一段参考上有六条互相重叠的链，哪几条能留下来？",
        chains: &[
            Chain {
                id: "A1",
                group: 'A',
                score: 860,
                t0: 0,
                t1: 28,
                blocks: &[Block { t0: 0, t1: 12 }, Block { t0: 15, t1: 28 }],
            },
            Chain {
                id: "B1",
                group: 'B',
                score: 720,
                t0: 32,
                t1: 60,
                blocks: &[Block { t0: 32, t1: 44 }, Block { t0: 48, t1: 60 }],
            },
            Chain {
                id: "C1",
                group: 'B',
                score: 540,
                t0: 44,
                t1: 48,
                blocks: &[Block { t0: 44, t1: 45 }, Block { t0: 47, t1: 48 }],
            },
            Chain {
                id: "E1",
                group: 'C',
                score: 380,
                t0: 13,
                t1: 15,
                blocks: &[Block { t0: 13, t1: 15 }],
            },
            Chain {
                id: "D1",
                group: 'C',
                score: 260,
                t0: 45,
                t1: 47,
                blocks: &[Block { t0: 45, t1: 47 }],
            },
            Chain {
                id: "F1",
                group: 'A',
                score: 150,
                t0: 12,
                t1: 15,
                blocks: &[Block { t0: 12, t1: 15 }],
            },
        ],
    },
    Example {
        id: "net-one-level",
        zh: "一层就满了",
        en: "one level is enough",
        question: "如果第一条链就把整段参考占满，后面那些还有位置吗？",
        chains: &[
            Chain {
                id: "A1",
                group: 'A',
                score: 900,
                t0: 0,
                t1: 54,
                blocks: &[Block { t0: 0, t1: 54 }],
            },
            Chain {
                id: "B1",
                group: 'B',
                score: 500,
                t0: 55,
                t1: 60,
                blocks: &[Block { t0: 55, t1: 60 }],
            },
            Chain {
                id: "C1",
                group: 'C',
                score: 300,
                t0: 10,
                t1: 30,
                blocks: &[Block { t0: 10, t1: 30 }],
            },
        ],
    },
];

/// A stretch of the reference nobody has taken yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Space {
    /// First free base.
    pub t0: u32,
    /// One past the last free base.
    pub t1: u32,
    /// How many fills it is nested inside; the root space is 0.
    pub level: usize,
}

impl Space {
    /// Bases still free here.
    pub fn width(&self) -> u32 {
        self.t1 - self.t0
    }
}

/// A chain that made it into the net.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fill {
    /// Index into `NetTrace::chains`.
    pub chain: usize,
    /// Depth, 1 being the top row of the drawing.
    pub level: usize,
    /// First reference base of the span.
    pub t0: u32,
    /// One past the last reference base of the span.
    pub t1: u32,
    /// Aligned stretches inside the span.
    pub blocks: Vec<Block>,
}

/// What happened when one chain was tried.
#[derive(Clone, Debug)]
pub struct Step {
    /// Index into `NetTrace::chains`.
    pub chain: usize,
    /// Space the chain landed in; `None` when it was turned away.
    pub space: Option<Space>,
    /// The bar it became, when it was placed.
    pub fill: Option<Fill>,
    /// Free leftover to its left.
    pub left: Option<Space>,
    /// Free leftover to its right.
    pub right: Option<Space>,
    /// Gaps inside it, one level down.
    pub inner: Vec<Space>,
}

impl Step {
    /// True when this chain got a place.
    pub fn placed(&self) -> bool {
        self.fill.is_some()
    }

    /// Depth of the placed fill, 0 when it was turned away.
    pub fn level(&self) -> usize {
        self.fill.as_ref().map_or(0, |fill| fill.level)
    }
}

/// One example, as a timeline.
pub struct NetTrace {
    chains: Vec<Chain>,
    steps: Vec<Step>,
    spaces: Vec<Vec<Space>>,
    covered: Vec<u32>,
}

/// Inserts every chain of `example`, best score first.
pub fn trace(example: &Example) -> NetTrace {
    let mut chains: Vec<Chain> = example.chains.to_vec();
    // Stable on the span so equal scores keep the example's order.
    chains.sort_by(|a, b| b.score.cmp(&a.score).then(a.t0.cmp(&b.t0)));

    let mut spaces = vec![Space {
        t0: 0,
        t1: REF,
        level: 0,
    }];
    let mut snapshots = vec![spaces.clone()];
    let mut steps = Vec::with_capacity(chains.len());
    let mut fills: Vec<Fill> = Vec::new();
    let mut covered = vec![0];

    for (index, chain) in chains.iter().enumerate() {
        let step = insert(index, chain, &mut spaces);
        if let Some(fill) = &step.fill {
            fills.push(fill.clone());
        }
        steps.push(step);
        snapshots.push(spaces.clone());
        covered.push(count_covered(&fills));
    }

    NetTrace {
        chains,
        steps,
        spaces: snapshots,
        covered,
    }
}

/// Tries to place one chain, rewriting `spaces` when it fits.
fn insert(index: usize, chain: &Chain, spaces: &mut Vec<Space>) -> Step {
    let hit = spaces
        .iter()
        .position(|space| space.t0 <= chain.t0 && chain.t1 <= space.t1);
    let Some(at) = hit else {
        return Step {
            chain: index,
            space: None,
            fill: None,
            left: None,
            right: None,
            inner: Vec::new(),
        };
    };

    let space = spaces.remove(at);
    let level = space.level + 1;
    let mut left = None;
    let mut right = None;
    let mut inner = Vec::new();

    if chain.t0 - space.t0 >= MIN_SPACE {
        let cut = Space {
            t0: space.t0,
            t1: chain.t0,
            level: space.level,
        };
        spaces.push(cut);
        left = Some(cut);
    }
    if space.t1 - chain.t1 >= MIN_SPACE {
        let cut = Space {
            t0: chain.t1,
            t1: space.t1,
            level: space.level,
        };
        spaces.push(cut);
        right = Some(cut);
    }
    for (from, to) in chain.inner() {
        if to - from >= MIN_SPACE {
            let gap = Space {
                t0: from,
                t1: to,
                level,
            };
            spaces.push(gap);
            inner.push(gap);
        }
    }
    spaces.sort_by_key(|space| space.t0);

    Step {
        chain: index,
        space: Some(space),
        fill: Some(Fill {
            chain: index,
            level,
            t0: chain.t0,
            t1: chain.t1,
            blocks: chain.blocks.to_vec(),
        }),
        left,
        right,
        inner,
    }
}

/// Reference bases covered by at least one block, gaps included as uncovered.
fn count_covered(fills: &[Fill]) -> u32 {
    let mut on = vec![false; REF as usize];
    for fill in fills {
        for block in &fill.blocks {
            for base in block.t0..block.t1 {
                on[base as usize] = true;
            }
        }
    }
    on.iter().filter(|base| **base).count() as u32
}

impl NetTrace {
    /// Chains in the order they were tried, best score first.
    pub fn chains(&self) -> &[Chain] {
        &self.chains
    }

    /// Chain `index`, in queue order.
    pub fn chain(&self, index: usize) -> &Chain {
        &self.chains[index]
    }

    /// Every attempt, in queue order.
    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    /// The attempt this tick is working on, once the queue has started.
    pub fn step_at(&self, tick: usize) -> Option<&Step> {
        tick.checked_sub(1).and_then(|at| self.steps.get(at))
    }

    /// Free spaces after `tick` attempts; `tick 0` is the untouched reference.
    pub fn spaces_at(&self, tick: usize) -> &[Space] {
        &self.spaces[tick.min(self.steps.len())]
    }

    /// Fills on screen at `tick`, in insertion order.
    pub fn fills_at(&self, tick: usize) -> Vec<&Fill> {
        self.steps
            .iter()
            .take(tick.min(self.steps.len()))
            .filter_map(|step| step.fill.as_ref())
            .collect()
    }

    /// Fills placed by `tick`.
    pub fn placed_at(&self, tick: usize) -> usize {
        self.fills_at(tick).len()
    }

    /// Chains turned away by `tick`.
    pub fn rejects_at(&self, tick: usize) -> usize {
        tick.min(self.steps.len()) - self.placed_at(tick)
    }

    /// Deepest level used by `tick`.
    pub fn levels_at(&self, tick: usize) -> usize {
        self.fills_at(tick)
            .iter()
            .map(|fill| fill.level)
            .max()
            .unwrap_or(0)
    }

    /// Reference bases aligned by `tick`, gaps inside fills excluded.
    pub fn covered_at(&self, tick: usize) -> u32 {
        self.covered[tick.min(self.steps.len())]
    }

    /// Ticks of playback: the question, one attempt per chain, the tally.
    pub fn timeline_len(&self) -> usize {
        self.steps.len() + 2
    }

    /// True on the closing frame, once every chain has been tried.
    pub fn is_answered(&self, tick: usize) -> bool {
        tick >= self.timeline_len() - 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn three_levels() -> NetTrace {
        trace(&EXAMPLES[0])
    }

    fn find(trace: &NetTrace, id: &str) -> usize {
        trace
            .chains()
            .iter()
            .position(|chain| chain.id == id)
            .expect("chain in example")
    }

    #[test]
    fn chains_are_tried_best_score_first() {
        let trace = three_levels();
        assert_eq!(trace.steps().len(), 6);
        let scores: Vec<u32> = trace.chains().iter().map(|chain| chain.score).collect();
        let mut sorted = scores.clone();
        sorted.sort_by(|a, b| b.cmp(a));
        assert_eq!(scores, sorted, "the queue is in score order");
        assert_eq!(trace.chains()[0].id, "A1");
    }

    #[test]
    fn the_first_chain_splits_the_root_into_a_right_space() {
        let trace = three_levels();
        let step = trace.step_at(1).expect("first attempt");
        assert!(step.placed());
        assert_eq!(step.level(), 1);
        assert_eq!(
            step.space,
            Some(Space {
                t0: 0,
                t1: 60,
                level: 0
            })
        );
        assert_eq!(step.left, None, "A1 starts at 0, nothing to cut");
        assert_eq!(
            step.right,
            Some(Space {
                t0: 28,
                t1: 60,
                level: 0
            })
        );
        assert_eq!(
            step.inner,
            vec![Space {
                t0: 12,
                t1: 15,
                level: 1
            }]
        );
    }

    #[test]
    fn a_chain_lands_one_level_down_when_it_fits_an_inner_gap() {
        let trace = three_levels();
        let at = find(&trace, "E1") + 1;
        let step = trace.step_at(at).expect("E1 attempt");
        assert_eq!(step.level(), 2, "E1 sits in the gap inside A1");
        assert_eq!(
            step.space,
            Some(Space {
                t0: 12,
                t1: 15,
                level: 1
            })
        );
        assert_eq!(
            step.left, None,
            "the leftover 12..13 is one base, below MIN_SPACE"
        );
    }

    #[test]
    fn the_third_level_is_a_gap_inside_a_second_level_fill() {
        let trace = three_levels();
        let at = find(&trace, "D1") + 1;
        let step = trace.step_at(at).expect("D1 attempt");
        assert_eq!(step.level(), 3);
        assert_eq!(
            step.space,
            Some(Space {
                t0: 45,
                t1: 47,
                level: 2
            })
        );
        assert_eq!(trace.levels_at(trace.steps().len()), 3);
    }

    #[test]
    fn the_chain_that_does_not_fit_is_turned_away_not_placed() {
        let trace = three_levels();
        let at = find(&trace, "F1") + 1;
        let step = trace.step_at(at).expect("F1 attempt");
        assert!(
            !step.placed(),
            "12..15 straddles a fill and a one-base sliver"
        );
        assert_eq!(step.space, None);
        assert_eq!(trace.rejects_at(trace.steps().len()), 1);
    }

    #[test]
    fn coverage_counts_aligned_bases_not_span() {
        let trace = three_levels();
        let last = trace.timeline_len() - 1;
        // A1 12+13, B1 12+12, E1 2, C1 1+1, D1 2.
        assert_eq!(trace.covered_at(last), 55);
        assert_eq!(trace.placed_at(last), 5);
        assert!(trace.covered_at(last) < REF, "five bases stay unaligned");
    }

    #[test]
    fn free_spaces_never_overlap_and_stay_inside_the_reference() {
        let trace = three_levels();
        for tick in 0..=trace.steps().len() {
            let spaces = trace.spaces_at(tick);
            for space in spaces {
                assert!(space.t0 < space.t1, "{space:?}");
                assert!(space.t1 <= REF, "{space:?}");
            }
            for pair in spaces.windows(2) {
                assert!(
                    pair[0].t1 <= pair[1].t0,
                    "{:?} overlaps {:?}",
                    pair[0],
                    pair[1]
                );
            }
        }
    }

    #[test]
    fn one_chain_can_fill_the_whole_reference_and_nothing_else_fits() {
        let trace = trace(&EXAMPLES[1]);
        let last = trace.timeline_len() - 1;
        assert_eq!(trace.levels_at(last), 1);
        assert_eq!(trace.placed_at(last), 2, "A1 and the five-base B1");
        assert_eq!(trace.rejects_at(last), 1, "C1 has nowhere to go");
        assert_eq!(trace.covered_at(last), 59);
        let step = trace.step_at(3).expect("C1 attempt");
        assert!(!step.placed(), "A1 already covers 10..30 with no gap in it");
    }

    #[test]
    fn the_closing_frame_comes_one_tick_after_the_last_attempt() {
        let trace = three_levels();
        let last = trace.timeline_len() - 1;
        assert_eq!(last, trace.steps().len() + 1);
        assert!(!trace.is_answered(last - 1));
        assert!(trace.is_answered(last));
        assert_eq!(
            trace.covered_at(last),
            trace.covered_at(last - 1),
            "the tally reads the same number, it just says it"
        );
    }
}
