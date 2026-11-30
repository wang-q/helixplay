//! Chaining: turning a pile of hits into a few long chains.
//!
//! `dotplot` ends with a handful of high-scoring pairs. A genome comparison ends
//! with thousands of them, and the question is no longer "does this stretch
//! match" but "which of these hits belong to the same piece of homology". The
//! answer is a chain: an ordered set of blocks, each strictly later than the one
//! before on both axes, priced as
//!
//! ```text
//! chain = sum of the block scores - sum of the gaps between them
//! ```
//!
//! Two ways to build one, and the screen shows both:
//!
//! 1. **greedy** - sort the blocks by score and append the next one that fits
//!    behind the tail, without ever asking what the jump costs;
//! 2. **chain pass** - for every block ask which predecessor leaves the best
//!    total, i.e. `total = score + max(predecessor total - gap cost)`.
//!
//! The example is built so the two disagree on exactly one move. A duplicated
//! segment puts two high-scoring blocks on a parallel band; greedy reaches them
//! first (they are the biggest), then takes the next block that fits, paying a
//! gap it never looks at. The chain pass looks at the same two candidates and
//! takes the one 54 points better.
//!
//! Three places where this is simpler than the tool it comes from (see
//! `docs/REFERENCE.md` §12): a block scores one point per base instead of going
//! through a substitution matrix; a gap costs one point per base skipped instead
//! of the logarithmic price table `axtChain` uses; and no two blocks overlap, so
//! the overlap trimming and the crossover search are not needed here. The screen
//! teaches the choice, not the price list.

/// Side of the square the two sequences are drawn in, in bases.
pub const GRID: u32 = 120;

/// One worked example: where its blocks are.
#[derive(Clone, Copy)]
pub struct Example {
    /// Id for `--example`.
    pub id: &'static str,
    /// Name in the subtitle.
    pub zh: &'static str,
    /// Name in the subtitle, English.
    pub en: &'static str,
    /// Blocks as `(query start, query end, target start, target end)`.
    pub blocks: &'static [(u32, u32, u32, u32)],
}

impl Example {
    /// The trace this example replays.
    pub fn trace(&self) -> Trace {
        Trace::new(self.blocks)
    }
}

/// Every example, in `E` order.
pub static EXAMPLES: [Example; 1] = [Example {
    id: "chain-repeat",
    zh: "主对角线加重复带",
    en: "diagonal + repeat",
    // Four blocks along the main diagonal (0-3), a duplicate band of two blocks
    // (4, 5) that runs parallel above it, and one short hit (6) that is worth
    // nothing on its own.
    blocks: &[
        (8, 26, 10, 28),
        (30, 46, 32, 48),
        (50, 68, 52, 70),
        (72, 90, 74, 92),
        (10, 31, 50, 71),
        (34, 50, 76, 92),
        (96, 104, 8, 16),
    ],
}];

/// One hit: a stretch that matches exactly, so it has no gaps inside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Block {
    /// First query base.
    pub q0: u32,
    /// One past the last query base.
    pub q1: u32,
    /// First target base.
    pub t0: u32,
    /// One past the last target base.
    pub t1: u32,
}

impl Block {
    /// Bases the block covers; also its score, one point per base.
    pub fn len(&self) -> u32 {
        self.q1 - self.q0
    }

    /// True when the block covers no bases, which no example does.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Score: one point per base.
    pub fn score(&self) -> i32 {
        self.len() as i32
    }

    /// True when `self` sits strictly before `next` on both axes, so the two
    /// can share a chain.
    pub fn precedes(&self, next: &Block) -> bool {
        self.q1 <= next.q0 && self.t1 <= next.t0
    }

    /// Bases skipped on both axes when `next` follows `self`; `None` when they
    /// cannot be chained, or would overlap.
    pub fn gap_to(&self, next: &Block) -> Option<u32> {
        self.precedes(next)
            .then(|| (next.q0 - self.q1) + (next.t0 - self.t1))
    }
}

/// One step of the greedy pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Join {
    /// Block under consideration.
    pub block: usize,
    /// True when greedy appended it to the tail.
    pub taken: bool,
    /// Gap it costs to append it; zero when it is the first block.
    pub cost: u32,
}

/// One candidate predecessor, with the total the chain would reach through it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Candidate {
    /// Predecessor block.
    pub pred: usize,
    /// Total for a chain ending here through that predecessor.
    pub total: i32,
}

/// One step of the chain pass.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// Block under consideration, in target order.
    pub block: usize,
    /// Predecessor that left the best total, if one beats standing alone.
    pub pred: Option<usize>,
    /// Gap cost paid to reach that predecessor.
    pub cost: u32,
    /// Best total for a chain ending here.
    pub total: i32,
    /// Every feasible predecessor, best first.
    pub candidates: Vec<Candidate>,
}

/// A finished chain, priced with the same rule for both passes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Chain {
    /// Blocks in order.
    pub blocks: Vec<usize>,
    /// Sum of the block scores.
    pub gross: i32,
    /// Sum of the gaps between them.
    pub cost: i32,
    /// `gross - cost`.
    pub net: i32,
}

impl Chain {
    /// Prices a list of blocks; `None` when two neighbours cannot be chained.
    fn price(blocks: Vec<usize>, all: &[Block]) -> Option<Self> {
        let mut gross = 0;
        let mut cost = 0;
        for (index, block) in blocks.iter().enumerate() {
            gross += all[*block].score();
            if index > 0 {
                cost += all[blocks[index - 1]].gap_to(&all[*block])? as i32;
            }
        }
        Some(Self {
            blocks,
            gross,
            cost,
            net: gross - cost,
        })
    }
}

/// Where a tick falls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The question, before either pass runs.
    Ask,
    /// Greedy is looking at step `step` of its own order.
    Greedy(usize),
    /// The chain pass has finished step `step` of the target order.
    Choose(usize),
    /// Both chains are on screen with their totals.
    Verdict,
}

/// One example, as a timeline.
pub struct Trace {
    blocks: Vec<Block>,
    joins: Vec<Join>,
    steps: Vec<Step>,
    greedy: Chain,
    best: Chain,
    second: Chain,
}

impl Trace {
    /// Runs both passes over `spec`.
    pub fn new(spec: &[(u32, u32, u32, u32)]) -> Self {
        let blocks: Vec<Block> = spec
            .iter()
            .map(|(q0, q1, t0, t1)| Block {
                q0: *q0,
                q1: *q1,
                t0: *t0,
                t1: *t1,
            })
            .collect();
        let joins = greedy(&blocks);
        let steps = chain_pass(&blocks);
        let taken: Vec<usize> = joins
            .iter()
            .filter(|join| join.taken)
            .map(|join| join.block)
            .collect();
        let greedy = Chain::price(taken, &blocks).unwrap_or_default();
        let (best, second) = peel(&steps, &blocks);
        Self {
            blocks,
            joins,
            steps,
            greedy,
            best,
            second,
        }
    }

    /// Every block, in the order the example lists them.
    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    /// Block `index`.
    pub fn block(&self, index: usize) -> &Block {
        &self.blocks[index]
    }

    /// The greedy pass, in the order it looked at the blocks.
    pub fn joins(&self) -> &[Join] {
        &self.joins
    }

    /// The chain pass, in target order.
    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    /// What greedy ended up with.
    pub fn greedy_chain(&self) -> &Chain {
        &self.greedy
    }

    /// The chain with the best total.
    pub fn best_chain(&self) -> &Chain {
        &self.best
    }

    /// The best chain left once the winner is taken out: the duplicate band.
    pub fn second_chain(&self) -> &Chain {
        &self.second
    }

    /// Ticks of playback: the question, one greedy step per block, one chain
    /// step per block, then the verdict.
    pub fn timeline_len(&self) -> usize {
        1 + self.joins.len() + self.steps.len() + 1
    }

    /// Where `tick` falls.
    pub fn stage_at(&self, tick: usize) -> Stage {
        let last = self.timeline_len() - 1;
        if tick >= last {
            return Stage::Verdict;
        }
        match tick {
            0 => Stage::Ask,
            tick if tick <= self.joins.len() => Stage::Greedy(tick - 1),
            tick => Stage::Choose(tick - self.joins.len() - 1),
        }
    }

    /// Greedy steps on screen at `tick`; the step being worked on already
    /// counts, the same way a table shows the cell it is filling.
    pub fn greedy_shown(&self, tick: usize) -> usize {
        tick.min(self.joins.len())
    }

    /// Chain steps on screen at `tick`.
    pub fn choose_shown(&self, tick: usize) -> usize {
        tick.saturating_sub(self.joins.len()).min(self.steps.len())
    }

    /// The greedy step this tick is working on, once the pass has started.
    pub fn join_at(&self, tick: usize) -> Option<&Join> {
        match self.stage_at(tick) {
            Stage::Greedy(step) => self.joins.get(step),
            _ => None,
        }
    }

    /// The chain step this tick is working on, once the pass has started.
    pub fn step_at(&self, tick: usize) -> Option<&Step> {
        match self.stage_at(tick) {
            Stage::Choose(step) => self.steps.get(step),
            _ => None,
        }
    }

    /// Greedy chain as it stands at `tick`.
    pub fn greedy_chain_at(&self, tick: usize) -> Vec<usize> {
        self.joins
            .iter()
            .take(self.greedy_shown(tick))
            .filter(|join| join.taken)
            .map(|join| join.block)
            .collect()
    }

    /// Best chain built so far at `tick`: the best total among the blocks the
    /// pass has reached, followed back through its predecessors.
    pub fn best_chain_at(&self, tick: usize) -> Vec<usize> {
        let shown = self.choose_shown(tick);
        let winner = self
            .steps
            .iter()
            .take(shown)
            .enumerate()
            .max_by_key(|(_, step)| step.total)
            .map(|(index, _)| index);
        let Some(mut index) = winner else {
            return Vec::new();
        };
        let mut chain = vec![self.steps[index].block];
        while let Some(pred) = self.steps[index].pred {
            let Some(at) = self.steps.iter().position(|step| step.block == pred) else {
                break;
            };
            chain.push(pred);
            index = at;
        }
        chain.reverse();
        chain
    }

    /// True on the last tick.
    pub fn is_final(&self, tick: usize) -> bool {
        tick + 1 >= self.timeline_len()
    }
}

/// Greedy: biggest block first, then whatever still fits behind the tail.
fn greedy(blocks: &[Block]) -> Vec<Join> {
    let mut order: Vec<usize> = (0..blocks.len()).collect();
    order.sort_by_key(|index| {
        (
            -blocks[*index].score(),
            blocks[*index].t0,
            blocks[*index].q0,
        )
    });
    let mut joins = Vec::new();
    let mut tail: Option<usize> = None;
    for index in order {
        match tail {
            None => {
                joins.push(Join {
                    block: index,
                    taken: true,
                    cost: 0,
                });
                tail = Some(index);
            }
            Some(last) => match blocks[last].gap_to(&blocks[index]) {
                Some(cost) => {
                    joins.push(Join {
                        block: index,
                        taken: true,
                        cost,
                    });
                    tail = Some(index);
                }
                None => joins.push(Join {
                    block: index,
                    taken: false,
                    cost: 0,
                }),
            },
        }
    }
    joins
}

/// The chain pass: every block asks which predecessor leaves the best total.
fn chain_pass(blocks: &[Block]) -> Vec<Step> {
    let mut order: Vec<usize> = (0..blocks.len()).collect();
    order.sort_by_key(|index| (blocks[*index].t0, blocks[*index].q0));
    let mut totals = vec![0i32; blocks.len()];
    let mut steps = Vec::with_capacity(blocks.len());
    for index in order {
        let block = &blocks[index];
        let mut candidates: Vec<Candidate> = blocks
            .iter()
            .enumerate()
            .filter(|(candidate, _)| *candidate != index)
            .filter_map(|(candidate, other)| {
                let cost = other.gap_to(block)?;
                Some(Candidate {
                    pred: candidate,
                    total: totals[candidate] - cost as i32 + block.score(),
                })
            })
            .collect();
        candidates.sort_by_key(|candidate| (-candidate.total, candidate.pred));
        let winner = candidates
            .first()
            .copied()
            .filter(|candidate| candidate.total > block.score());
        let (pred, cost, total) = match winner {
            Some(candidate) => (
                Some(candidate.pred),
                blocks[candidate.pred].gap_to(block).unwrap_or(0),
                candidate.total,
            ),
            None => (None, 0, block.score()),
        };
        totals[index] = total;
        steps.push(Step {
            block: index,
            pred,
            cost,
            total,
            candidates,
        });
    }
    steps
}

/// Best and runner-up chains: take the best total, then the best one left.
fn peel(steps: &[Step], blocks: &[Block]) -> (Chain, Chain) {
    let mut order: Vec<usize> = (0..steps.len()).collect();
    order.sort_by_key(|index| (-steps[*index].total, steps[*index].block));
    let mut used = vec![false; blocks.len()];
    let mut chains: Vec<Chain> = Vec::new();
    for index in order {
        let mut chain = Vec::new();
        let mut cursor = Some(index);
        while let Some(at) = cursor {
            let block = steps[at].block;
            if used[block] {
                break;
            }
            used[block] = true;
            chain.push(block);
            cursor = steps[at]
                .pred
                .and_then(|pred| steps.iter().position(|step| step.block == pred));
        }
        if chain.is_empty() {
            continue;
        }
        chain.reverse();
        if let Some(priced) = Chain::price(chain, blocks) {
            chains.push(priced);
        }
        if chains.len() == 2 {
            break;
        }
    }
    let empty = Chain::default();
    let best = chains.first().cloned().unwrap_or_else(|| empty.clone());
    let second = chains.get(1).cloned().unwrap_or(empty);
    (best, second)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trace() -> Trace {
        EXAMPLES[0].trace()
    }

    #[test]
    fn every_block_is_an_exact_match_within_the_grid() {
        for example in EXAMPLES {
            let trace = example.trace();
            for block in trace.blocks() {
                assert_eq!(block.len(), block.t1 - block.t0, "{block:?}");
                assert!(!block.is_empty());
                assert!(block.q1 <= GRID && block.t1 <= GRID, "{block:?}");
            }
        }
    }

    #[test]
    fn no_two_blocks_overlap_on_either_axis() {
        // The screen does not show overlap trimming, so the data must not need
        // it: any two blocks are apart on at least one axis.
        let trace = trace();
        for (index, left) in trace.blocks().iter().enumerate() {
            for right in trace.blocks().iter().skip(index + 1) {
                assert!(
                    left.q1 <= right.q0
                        || left.t1 <= right.t0
                        || right.q1 <= left.q0
                        || right.t1 <= left.t0,
                    "{left:?} and {right:?} overlap"
                );
            }
        }
    }

    #[test]
    fn the_gap_is_what_both_axes_skip() {
        let trace = trace();
        // Query 30..46 against 50..68, target 32..48 against 52..70.
        assert_eq!(trace.block(1).gap_to(trace.block(2)), Some(8));
        assert_eq!(trace.block(3).gap_to(trace.block(1)), None);
        assert!(trace.block(1).precedes(trace.block(2)));
        assert!(!trace.block(2).precedes(trace.block(1)));
    }

    #[test]
    fn greedy_takes_the_biggest_block_first() {
        let trace = trace();
        let first = trace.joins()[0];
        assert_eq!(first.block, 4);
        assert!(first.taken);
        assert_eq!(trace.block(first.block).score(), 21);
    }

    #[test]
    fn greedy_walks_off_the_diagonal_onto_the_repeat_band() {
        let trace = trace();
        let chain = trace.greedy_chain();
        assert_eq!(chain.blocks, vec![4, 3], "{chain:?}");
        assert_eq!((chain.gross, chain.cost, chain.net), (39, 44, -5));
    }

    #[test]
    fn the_chain_pass_keeps_the_diagonal() {
        let trace = trace();
        let best = trace.best_chain();
        assert_eq!(best.blocks, vec![0, 1, 2, 3], "{best:?}");
        assert_eq!((best.gross, best.cost, best.net), (70, 24, 46));
    }

    #[test]
    fn the_same_move_is_taken_by_one_pass_and_refused_by_the_other() {
        // Both passes consider block 3 following block 4: greedy appends it
        // because it fits, the chain pass prefers block 2 by 54 points.
        let trace = trace();
        let step = trace
            .steps()
            .iter()
            .find(|step| step.block == 3)
            .expect("block 3 is in the pass");
        assert_eq!(step.pred, Some(2));
        assert_eq!(step.total, 46);
        let through_four = step
            .candidates
            .iter()
            .find(|candidate| candidate.pred == 4)
            .copied()
            .expect("block 4 is a candidate");
        assert_eq!(through_four.total, -5, "{step:?}");
        assert_eq!(step.candidates[0].pred, 2);

        let greedy = trace
            .joins()
            .iter()
            .find(|join| join.block == 3)
            .expect("block 3 is in the greedy order");
        assert!(greedy.taken);
        assert_eq!(greedy.cost, 44);
    }

    #[test]
    fn the_duplicate_band_becomes_the_second_chain() {
        let trace = trace();
        let second = trace.second_chain();
        assert_eq!(second.blocks, vec![4, 5], "{second:?}");
        assert_eq!(second.net, 29);
    }

    #[test]
    fn a_block_the_pass_cannot_reach_stands_alone() {
        let trace = trace();
        let alone = trace
            .steps()
            .iter()
            .find(|step| step.block == 6)
            .expect("the short hit is in the pass");
        assert_eq!(alone.pred, None);
        assert_eq!(alone.total, 8);
        assert!(alone.candidates.is_empty());
    }

    #[test]
    fn every_tick_has_a_stage() {
        let trace = trace();
        assert_eq!(trace.timeline_len(), 16);
        assert_eq!(trace.stage_at(0), Stage::Ask);
        assert_eq!(trace.stage_at(1), Stage::Greedy(0));
        assert_eq!(trace.stage_at(7), Stage::Greedy(6));
        assert_eq!(trace.stage_at(8), Stage::Choose(0));
        assert_eq!(trace.stage_at(14), Stage::Choose(6));
        assert_eq!(trace.stage_at(15), Stage::Verdict);
        assert!(trace.is_final(15));
        assert!(!trace.is_final(14));
    }

    #[test]
    fn the_chains_grow_one_block_at_a_time() {
        let trace = trace();
        assert!(trace.greedy_chain_at(0).is_empty());
        assert_eq!(trace.greedy_chain_at(1), vec![4]);
        assert_eq!(trace.greedy_chain_at(7), vec![4, 3]);
        assert!(trace.best_chain_at(7).is_empty());
        assert_eq!(trace.best_chain_at(8), vec![6]);
        assert_eq!(trace.best_chain_at(10), vec![0, 1]);
        assert_eq!(trace.best_chain_at(15), vec![0, 1, 2, 3]);
    }

    #[test]
    fn the_shown_counts_follow_the_tick() {
        let trace = trace();
        assert_eq!(trace.greedy_shown(0), 0);
        assert_eq!(trace.greedy_shown(3), 3);
        assert_eq!(trace.greedy_shown(7), 7);
        assert_eq!(trace.greedy_shown(8), 7);
        assert_eq!(trace.choose_shown(7), 0);
        assert_eq!(trace.choose_shown(8), 1);
        assert_eq!(trace.choose_shown(9), 2);
        assert_eq!(trace.choose_shown(15), 7);
    }

    #[test]
    fn the_step_and_join_helpers_match_the_stage() {
        let trace = trace();
        assert!(trace.join_at(0).is_none());
        assert_eq!(trace.join_at(1).map(|join| join.block), Some(4));
        assert!(trace.step_at(7).is_none());
        assert_eq!(trace.step_at(8).map(|step| step.block), Some(6));
        assert!(trace.join_at(15).is_none());
        assert!(trace.step_at(15).is_none());
    }
}
