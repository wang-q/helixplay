//! Sorting by reversals.
//!
//! Reference: `LOPRESTI-L9`. A genome is a permutation of blocks, and one
//! reversal `rho(i, j)` flips the span between two positions. Sorting means
//! reaching `1 2 .. n`.
//!
//! The screen exists for the gap between the two strategies. The obvious greedy
//! fixes position 1, then position 2, and pushes everything else along: on
//! `6 1 2 3 4 5` that takes five flips, where two are enough. The measure that
//! explains why is the breakpoint — a gap between two blocks that are not
//! consecutive either way round, once the permutation is padded with 0 and
//! n+1. One reversal can remove at most two breakpoints, so `b/2` is a lower
//! bound on the distance, and the greedy spends flips without removing any.

use std::collections::{HashMap, VecDeque};

/// How the flips are chosen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Strategy {
    /// Fix position 1, then position 2, and so on.
    #[default]
    Greedy,
    /// The shortest sequence, found by breadth-first search.
    Optimal,
}

impl Strategy {
    /// Flips between the two strategies.
    pub fn toggled(self) -> Self {
        match self {
            Strategy::Greedy => Strategy::Optimal,
            Strategy::Optimal => Strategy::Greedy,
        }
    }

    /// Short label for the statistics panel.
    pub fn label(self) -> &'static str {
        match self {
            Strategy::Greedy => "greedy",
            Strategy::Optimal => "optimal",
        }
    }
}

/// One flip, with the permutation on both sides of it.
#[derive(Clone, Debug)]
pub struct ReversalStep {
    /// First position of the span, 0-based.
    pub from: usize,
    /// Last position of the span, inclusive.
    pub to: usize,
    /// The permutation before the flip.
    pub before: Vec<u32>,
    /// The permutation after it.
    pub after: Vec<u32>,
    /// Breakpoints before the flip.
    pub breaks_before: usize,
    /// Breakpoints after it.
    pub breaks_after: usize,
}

/// The whole sorting run, as an ordered list of states.
pub struct ReversalTrace {
    /// The permutation the run started from.
    pub start: Vec<u32>,
    steps: Vec<ReversalStep>,
    optimal: usize,
}

/// Sorts `start` by flips, using `strategy` to choose them.
///
/// The shortest distance is always computed, so a greedy run can report how far
/// from the best it landed.
pub fn sort(start: &[u32], strategy: Strategy) -> ReversalTrace {
    let best = optimal_path(start);
    let mut current = start.to_vec();
    let mut steps = Vec::new();

    match strategy {
        Strategy::Greedy => {
            for position in 0..start.len().saturating_sub(1) {
                let want = position as u32 + 1;
                if current[position] == want {
                    continue;
                }
                let found = current
                    .iter()
                    .position(|value| *value == want)
                    .expect("a permutation holds every block");
                push_step(&mut steps, &mut current, position, found);
            }
        }
        Strategy::Optimal => {
            for (from, to) in best.iter() {
                push_step(&mut steps, &mut current, *from, *to);
            }
        }
    }

    ReversalTrace {
        start: start.to_vec(),
        steps,
        optimal: best.len(),
    }
}

/// Flips `from..=to` and records the step.
fn push_step(
    steps: &mut Vec<ReversalStep>,
    current: &mut [u32],
    from: usize,
    to: usize,
) {
    let before = current.to_vec();
    let breaks_before = breakpoints(current);
    current[from..=to].reverse();
    steps.push(ReversalStep {
        from,
        to,
        before,
        after: current.to_vec(),
        breaks_before,
        breaks_after: breakpoints(current),
    });
}

/// The permutation with the padding the breakpoint count needs.
fn padded(permutation: &[u32]) -> Vec<u32> {
    let n = permutation.len() as u32;
    let mut out = Vec::with_capacity(permutation.len() + 2);
    out.push(0);
    out.extend_from_slice(permutation);
    out.push(n + 1);
    out
}

/// Number of adjacencies that are not consecutive.
pub fn breakpoints(permutation: &[u32]) -> usize {
    gap_is_break(permutation)
        .iter()
        .filter(|broken| **broken)
        .count()
}

/// One flag per gap, in reading order: before block 0, between blocks, after
/// the last one. `gaps.len() == permutation.len() + 1`.
///
/// A gap is an adjacency when the two blocks are consecutive **either way
/// round**. Counting only `x, x+1` would make a reversed pair look broken, and
/// then a single flip could clear three breakpoints at once — which is exactly
/// what the lecture's `b/2` bound rules out.
pub fn gap_is_break(permutation: &[u32]) -> Vec<bool> {
    let ext = padded(permutation);
    ext.windows(2)
        .map(|pair| pair[1].abs_diff(pair[0]) != 1)
        .collect()
}

/// Shortest number of flips from `start` to the identity.
pub fn distance(start: &[u32]) -> usize {
    optimal_path(start).len()
}

/// The flips of one shortest sequence, in the order they are applied.
fn optimal_path(start: &[u32]) -> Vec<(usize, usize)> {
    let n = start.len();
    let identity: Vec<u32> = (1..=n as u32).collect();
    if start == identity.as_slice() {
        return Vec::new();
    }

    // Breadth-first from the identity, recording for every permutation the flip
    // that takes it one step closer. A flip undoes itself, so the same move
    // walks a state home.
    let mut home: HashMap<Vec<u32>, Option<(usize, usize)>> = HashMap::new();
    home.insert(identity.clone(), None);
    let mut queue = VecDeque::new();
    queue.push_back(identity);

    while let Some(state) = queue.pop_front() {
        for from in 0..n {
            for to in (from + 1)..n {
                let mut next = state.clone();
                next[from..=to].reverse();
                if home.contains_key(&next) {
                    continue;
                }
                home.insert(next.clone(), Some((from, to)));
                if next == start {
                    queue.clear();
                    break;
                }
                queue.push_back(next);
            }
        }
    }

    let mut path = Vec::new();
    let mut current = start.to_vec();
    while let Some(Some((from, to))) = home.get(&current) {
        path.push((*from, *to));
        current[*from..=*to].reverse();
    }
    path
}

impl ReversalTrace {
    /// Replayable states: the opening permutation, then one per flip.
    pub fn timeline_len(&self) -> usize {
        self.steps.len() + 1
    }

    /// The flip made at `tick`; `None` at tick 0.
    pub fn step_at(&self, tick: usize) -> Option<&ReversalStep> {
        self.steps.get(tick.checked_sub(1)?)
    }

    /// Every flip, in order.
    pub fn steps(&self) -> &[ReversalStep] {
        &self.steps
    }

    /// The permutation at `tick`.
    pub fn state_at(&self, tick: usize) -> &[u32] {
        match self.step_at(tick) {
            Some(step) => &step.after,
            None => &self.start,
        }
    }

    /// Flips taken by `tick`.
    pub fn moves_at(&self, tick: usize) -> usize {
        tick.min(self.steps.len())
    }

    /// Flips the shortest sequence needs.
    pub fn optimal(&self) -> usize {
        self.optimal
    }

    /// True once the permutation is the identity.
    pub fn sorted_at(&self, tick: usize) -> bool {
        self.state_at(tick)
            .iter()
            .enumerate()
            .all(|(index, value)| *value as usize == index + 1)
    }
}

/// One genome on the `E` key.
pub struct ReversalExample {
    /// Stable id for `--example`.
    pub id: &'static str,
    /// Name in the HUD subtitle.
    pub zh: &'static str,
    /// Name in the HUD subtitle.
    pub en: &'static str,
    /// The blocks, in genome order.
    pub blocks: &'static [u32],
}

/// The examples on the `E` key.
pub static EXAMPLES: &[ReversalExample] = &[
    ReversalExample {
        id: "reversal-lecture",
        zh: "课上那条：贪心五步，最优两步",
        en: "The lecture's genome: five flips, or two",
        blocks: &[6, 1, 2, 3, 4, 5],
    },
    ReversalExample {
        id: "reversal-pairs",
        zh: "三对倒着的邻居",
        en: "Three swapped neighbours",
        blocks: &[2, 1, 4, 3, 6, 5],
    },
    ReversalExample {
        id: "reversal-long",
        zh: "七块，两段下行",
        en: "Seven blocks, two descending runs",
        blocks: &[1, 3, 5, 7, 2, 4, 6],
    },
];

/// Looks up an example id.
pub fn example(id: &str) -> Option<&'static ReversalExample> {
    EXAMPLES.iter().find(|entry| entry.id == id)
}

impl ReversalExample {
    /// Sorts this genome with `strategy`.
    pub fn trace(&self, strategy: Strategy) -> ReversalTrace {
        sort(self.blocks, strategy)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_run_reaches_the_identity() {
        for entry in EXAMPLES {
            for strategy in [Strategy::Greedy, Strategy::Optimal] {
                let trace = entry.trace(strategy);
                let last = trace.timeline_len() - 1;
                assert!(
                    trace.sorted_at(last),
                    "{} by {} did not sort: {:?}",
                    entry.id,
                    strategy.label(),
                    trace.state_at(last)
                );
                // Every step must be one flip of the state before it.
                for step in trace.steps() {
                    let mut expected = step.before.clone();
                    expected[step.from..=step.to].reverse();
                    assert_eq!(expected, step.after, "{} flipped wrongly", entry.id);
                }
            }
        }
    }

    #[test]
    fn a_breakpoint_is_an_adjacency_that_is_not_consecutive() {
        // The identity has no breakpoints once padded with 0 and n+1.
        assert_eq!(breakpoints(&[1, 2, 3, 4]), 0);
        assert_eq!(breakpoints(&[]), 0);
        // 6 1 2 3 4 5 keeps the run 1-2-3-4-5 and breaks the three adjacencies
        // that would have to hold it in place: 0-6, 6-1 and 5-7.
        assert_eq!(breakpoints(&[6, 1, 2, 3, 4, 5]), 3);
        let gaps = gap_is_break(&[6, 1, 2, 3, 4, 5]);
        assert_eq!(gaps.len(), 7);
        assert_eq!(gaps, vec![true, true, false, false, false, false, true]);
        // A reversed pair is still an adjacency: 2 1 3 breaks only at its two
        // outer edges, which is what keeps `b/2` a lower bound.
        assert_eq!(breakpoints(&[2, 1, 3]), 2);
        assert_eq!(breakpoints(&[2, 1, 4, 3, 6, 5]), 4);
    }

    #[test]
    fn the_lecture_greedy_takes_five_and_two_are_enough() {
        let greedy = EXAMPLES[0].trace(Strategy::Greedy);
        let optimal = EXAMPLES[0].trace(Strategy::Optimal);
        assert_eq!(greedy.steps().len(), 5);
        assert_eq!(optimal.steps().len(), 2);
        assert_eq!(greedy.optimal(), 2);
        // The greedy spends its first three flips without removing a single
        // breakpoint; that is the whole lesson of the screen.
        let greedy_removed: Vec<usize> = greedy
            .steps()
            .iter()
            .map(|step| step.breaks_before - step.breaks_after)
            .collect();
        assert_eq!(greedy_removed, vec![0, 0, 0, 1, 2]);
        // The shortest sequence removes two at a time.
        let optimal_removed: Vec<usize> = optimal
            .steps()
            .iter()
            .map(|step| step.breaks_before - step.breaks_after)
            .collect();
        assert_eq!(optimal_removed, vec![1, 2]);
    }

    #[test]
    fn the_three_examples_keep_their_measured_lengths() {
        let measured: Vec<(usize, usize)> = EXAMPLES
            .iter()
            .map(|entry| {
                (
                    entry.trace(Strategy::Greedy).steps().len(),
                    entry.trace(Strategy::Optimal).steps().len(),
                )
            })
            .collect();
        assert_eq!(measured, vec![(5, 2), (3, 3), (5, 4)]);
    }

    #[test]
    fn a_sorted_genome_needs_no_flip() {
        let trace = sort(&[1, 2, 3], Strategy::Optimal);
        assert_eq!(trace.timeline_len(), 1);
        assert_eq!(trace.optimal(), 0);
        assert!(trace.sorted_at(0));
        assert!(trace.step_at(0).is_none());
    }

    #[test]
    fn the_breakpoint_count_bounds_the_distance_from_below() {
        for entry in EXAMPLES {
            let trace = entry.trace(Strategy::Optimal);
            let start = breakpoints(&trace.start);
            assert!(
                trace.optimal() * 2 >= start,
                "{} beat the bound: {} flips for {start} breakpoints",
                entry.id,
                trace.optimal()
            );
        }
    }

    #[test]
    fn breakpoints_never_drop_by_more_than_two() {
        for entry in EXAMPLES {
            for strategy in [Strategy::Greedy, Strategy::Optimal] {
                let trace = entry.trace(strategy);
                for step in trace.steps() {
                    assert!(
                        step.breaks_after + 2 >= step.breaks_before,
                        "{} lost {} breakpoints in one flip",
                        entry.id,
                        step.breaks_before - step.breaks_after
                    );
                }
            }
        }
    }
}
