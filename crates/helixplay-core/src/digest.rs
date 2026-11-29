//! Restriction mapping from a partial digest.
//!
//! Reference: `LOPRESTI-L7`. A partial digest lets the enzyme cut only some of
//! the sites, so the gel shows the length of every fragment that can be cut out
//! — in other words the multiset of *all* pairwise distances between sites, and
//! nothing about which pair produced which fragment.
//!
//! Recovering the sites is a search, not a table. The widest fragment is the
//! whole strand, so it names the two ends and leaves the multiset. After that
//! the largest remaining length `y` must sit either `y` from the left end or
//! `y` from the right one — two branches, and a branch dies as soon as one of
//! the distances it owes is not in the multiset.
//!
//! This screen exists for the two moves no table in this viewer can show: a
//! candidate that is tested and cut ([`StepKind::Prune`]), and the walk back out
//! of a branch that had already been entered ([`StepKind::Undo`]).

/// One partial-digest experiment: every fragment length, duplicates kept.
pub struct DigestExample {
    /// Stable id for `--example`.
    pub id: &'static str,
    /// Name in the HUD subtitle.
    pub zh: &'static str,
    /// Name in the HUD subtitle.
    pub en: &'static str,
    /// Measured fragment lengths, in any order.
    pub fragments: &'static [u32],
}

/// What the search did at one tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepKind {
    /// Put a site at `at`, which took the owed distances out of the multiset.
    Place,
    /// Tried to put a site at `at`, but `missing` is not in the multiset.
    Prune,
    /// The multiset ran out: the sites placed so far reproduce every fragment.
    Accept,
    /// Took the site at `at` back out and returned its distances.
    Undo,
}

/// The site a rejected candidate could not reach, and the length it was short of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unpaid {
    /// Index into the sites that were on the strand when the candidate was tried.
    pub point: usize,
    /// Distance to that site, which the multiset does not contain.
    pub distance: u32,
}

/// One replayable state of the search.
#[derive(Clone, Debug)]
pub struct DigestStep {
    /// What happened.
    pub kind: StepKind,
    /// Sites on the strand after this step, sorted.
    pub points: Vec<u32>,
    /// Fragment lengths still unaccounted for after this step, sorted.
    pub remaining: Vec<u32>,
    /// The site this step placed, tried or removed.
    pub at: Option<u32>,
    /// Distances the placement consumed, or gave back on an undo.
    pub taken: Vec<u32>,
    /// Which distance could not be paid, on a prune.
    pub unpaid: Option<Unpaid>,
    /// Distinct reconstructions known once this step is done.
    pub solutions: usize,
}

/// The whole search, as an ordered list of states.
pub struct DigestTrace {
    /// Longest fragment: the length of the strand.
    pub width: u32,
    /// The measured multiset, sorted; this is the input, not the state.
    pub fragments: Vec<u32>,
    start_points: Vec<u32>,
    start_remaining: Vec<u32>,
    steps: Vec<DigestStep>,
    solutions: Vec<Vec<u32>>,
}

/// Runs the partial-digest search over a measured multiset.
pub fn digest(fragments: &[u32]) -> DigestTrace {
    let mut measured = fragments.to_vec();
    measured.sort_unstable();

    let Some(&width) = measured.last() else {
        // Nothing was measured: the strand has one site and no fragments.
        return DigestTrace {
            width: 0,
            fragments: measured,
            start_points: vec![0],
            start_remaining: Vec::new(),
            steps: Vec::new(),
            solutions: vec![vec![0]],
        };
    };

    // The widest fragment is the whole strand, which names both ends, so it
    // never enters the search's multiset.
    let mut remaining = measured.clone();
    remaining.pop();
    let start_points = vec![0, width];

    let mut search = Search {
        width,
        remaining: remaining.clone(),
        points: start_points.clone(),
        steps: Vec::new(),
        solutions: Vec::new(),
    };
    search.run();

    DigestTrace {
        width,
        fragments: measured,
        start_points,
        start_remaining: remaining,
        steps: search.steps,
        solutions: search.solutions,
    }
}

struct Search {
    width: u32,
    remaining: Vec<u32>,
    points: Vec<u32>,
    steps: Vec<DigestStep>,
    solutions: Vec<Vec<u32>>,
}

impl Search {
    fn run(&mut self) {
        if self.remaining.is_empty() {
            if !self.solutions.contains(&self.points) {
                self.solutions.push(self.points.clone());
            }
            let step = self.snapshot(StepKind::Accept, None, Vec::new(), None);
            self.steps.push(step);
            return;
        }

        let y = *self.remaining.last().expect("the multiset is not empty");
        // `y` and `width - y` are the same site when the length sits exactly in
        // the middle, and trying it twice would grow a duplicate branch.
        let candidates = if y * 2 == self.width {
            vec![y]
        } else {
            vec![y, self.width - y]
        };

        for at in candidates {
            match self.place(at) {
                Ok(taken) => {
                    let step =
                        self.snapshot(StepKind::Place, Some(at), taken.clone(), None);
                    self.steps.push(step);
                    self.run();
                    self.undo(at, &taken);
                    let step = self.snapshot(StepKind::Undo, Some(at), taken, None);
                    self.steps.push(step);
                }
                Err(unpaid) => {
                    let step = self.snapshot(
                        StepKind::Prune,
                        Some(at),
                        Vec::new(),
                        Some(unpaid),
                    );
                    self.steps.push(step);
                }
            }
        }
    }

    /// Tries to put a site at `at`; on failure reports the first distance the
    /// multiset cannot pay.
    fn place(&mut self, at: u32) -> Result<Vec<u32>, Unpaid> {
        let mut left = self.remaining.clone();
        let mut taken = Vec::with_capacity(self.points.len());
        for (point, site) in self.points.iter().enumerate() {
            let distance = at.abs_diff(*site);
            match left.iter().position(|value| *value == distance) {
                Some(index) => {
                    left.remove(index);
                    taken.push(distance);
                }
                None => return Err(Unpaid { point, distance }),
            }
        }
        self.remaining = left;
        let index = self.points.partition_point(|value| *value < at);
        self.points.insert(index, at);
        Ok(taken)
    }

    /// Takes the site at `at` back out and returns the distances it had used.
    fn undo(&mut self, at: u32, taken: &[u32]) {
        self.points.retain(|value| *value != at);
        for distance in taken {
            let index = self.remaining.partition_point(|value| value < distance);
            self.remaining.insert(index, *distance);
        }
    }

    fn snapshot(
        &self,
        kind: StepKind,
        at: Option<u32>,
        mut taken: Vec<u32>,
        unpaid: Option<Unpaid>,
    ) -> DigestStep {
        taken.sort_unstable();
        DigestStep {
            kind,
            points: self.points.clone(),
            remaining: self.remaining.clone(),
            at,
            taken,
            unpaid,
            solutions: self.solutions.len(),
        }
    }
}

impl DigestTrace {
    /// Replayable states: the opening position, then one per search action.
    pub fn timeline_len(&self) -> usize {
        self.steps.len() + 1
    }

    /// The action taken at `tick`; `None` at tick 0.
    pub fn step_at(&self, tick: usize) -> Option<&DigestStep> {
        self.steps.get(tick.checked_sub(1)?)
    }

    /// Every action, in replay order; the offline tool prints these.
    pub fn steps(&self) -> &[DigestStep] {
        &self.steps
    }

    /// Sites on the strand at `tick`.
    pub fn points_at(&self, tick: usize) -> &[u32] {
        match self.step_at(tick) {
            Some(step) => &step.points,
            None => &self.start_points,
        }
    }

    /// Fragment lengths still unaccounted for at `tick`.
    pub fn remaining_at(&self, tick: usize) -> &[u32] {
        match self.step_at(tick) {
            Some(step) => &step.remaining,
            None => &self.start_remaining,
        }
    }

    /// Every distinct reconstruction the search ended up with.
    pub fn solutions(&self) -> &[Vec<u32>] {
        &self.solutions
    }

    /// How many sites the fragment count implies: `n(n-1)/2` fragments for `n`
    /// sites, so the reader can see how far the search has got.
    pub fn site_count(&self) -> usize {
        let mut sites = 1;
        while sites * (sites - 1) / 2 < self.fragments.len() {
            sites += 1;
        }
        sites
    }

    /// Distinct reconstructions known at `tick`.
    pub fn found_at(&self, tick: usize) -> usize {
        match self.step_at(tick) {
            Some(step) => step.solutions,
            None => 0,
        }
    }

    /// How many candidates have been cut by `tick`.
    pub fn pruned_at(&self, tick: usize) -> usize {
        let done = tick.min(self.steps.len());
        self.steps[..done]
            .iter()
            .filter(|step| step.kind == StepKind::Prune)
            .count()
    }

    /// True once every solution is on the table.
    pub fn finished_at(&self, tick: usize) -> bool {
        tick + 1 >= self.timeline_len()
    }
}

/// The examples on the `E` key.
pub static EXAMPLES: &[DigestExample] = &[
    DigestExample {
        id: "digest-hand",
        zh: "四点，手算得出来",
        en: "Four sites, small enough to check",
        fragments: &[1, 2, 3, 4, 5, 6],
    },
    DigestExample {
        id: "digest-twin",
        zh: "一组长度，两个答案",
        en: "One multiset, two answers",
        fragments: &[2, 2, 3, 3, 4, 5, 6, 7, 8, 10],
    },
    DigestExample {
        id: "digest-prune",
        zh: "六点：多数分支走不通",
        en: "Six sites: most branches die",
        fragments: &[1, 1, 1, 2, 2, 3, 3, 4, 5, 5, 6, 8, 9, 10, 11],
    },
];

/// Looks up an example id.
pub fn example(id: &str) -> Option<&'static DigestExample> {
    EXAMPLES.iter().find(|entry| entry.id == id)
}

impl DigestExample {
    /// Runs the search on this example's fragments.
    pub fn trace(&self) -> DigestTrace {
        digest(self.fragments)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_search_always_reproduces_the_measured_multiset() {
        for entry in EXAMPLES {
            let trace = entry.trace();
            assert!(!trace.solutions().is_empty(), "{} found nothing", entry.id);
            for solution in trace.solutions() {
                let mut measured = Vec::new();
                for (index, left) in solution.iter().enumerate() {
                    for right in &solution[index + 1..] {
                        measured.push(right - left);
                    }
                }
                measured.sort_unstable();
                let mut expected = trace.fragments.clone();
                expected.sort_unstable();
                assert_eq!(measured, expected, "{} broke a solution", entry.id);
            }
        }
    }

    #[test]
    fn every_solution_is_distinct_and_sorted() {
        for entry in EXAMPLES {
            let trace = entry.trace();
            for (index, solution) in trace.solutions().iter().enumerate() {
                assert!(
                    solution.windows(2).all(|pair| pair[0] < pair[1]),
                    "{} has an unsorted or repeated site",
                    entry.id
                );
                assert_eq!(solution[0], 0, "{}", entry.id);
                assert_eq!(*solution.last().unwrap(), trace.width, "{}", entry.id);
                for other in &trace.solutions()[..index] {
                    assert_ne!(other, solution, "{} repeated a solution", entry.id);
                }
            }
        }
    }

    #[test]
    fn a_prune_names_the_first_distance_it_cannot_pay() {
        let trace = EXAMPLES[1].trace();
        let mut prunes = 0;
        for (tick, step) in trace.steps().iter().enumerate() {
            if step.kind != StepKind::Prune {
                continue;
            }
            prunes += 1;
            let unpaid = step.unpaid.expect("a prune must name what is missing");
            assert!(
                !trace.remaining_at(tick).contains(&unpaid.distance),
                "the missing distance {} was in the multiset",
                unpaid.distance
            );
            assert_eq!(
                step.points[unpaid.point].abs_diff(step.at.unwrap()),
                unpaid.distance,
                "the blamed site is not at the blamed distance"
            );
            // Every site before the blamed one was payable.
            let mut pool = trace.remaining_at(tick).to_vec();
            for site in &step.points[..unpaid.point] {
                let distance = step.at.unwrap().abs_diff(*site);
                let index = pool
                    .iter()
                    .position(|value| *value == distance)
                    .expect("an earlier site was not payable");
                pool.remove(index);
            }
        }
        assert!(prunes > 0, "the twin example should cut something");
    }

    #[test]
    fn the_opening_state_has_only_the_two_ends() {
        for entry in EXAMPLES {
            let trace = entry.trace();
            assert_eq!(trace.points_at(0), &[0, trace.width]);
            assert_eq!(
                trace.remaining_at(0).len(),
                trace.fragments.len() - 1,
                "{} kept the whole-strand fragment",
                entry.id
            );
            assert_eq!(trace.found_at(0), 0);
        }
    }

    #[test]
    fn undo_restores_exactly_what_the_placement_took() {
        let trace = EXAMPLES[1].trace();
        for (tick, step) in trace.steps().iter().enumerate() {
            if step.kind != StepKind::Undo {
                continue;
            }
            let before = trace.remaining_at(tick);
            let after = trace.remaining_at(tick + 1);
            assert_eq!(
                after.len(),
                before.len() + step.taken.len(),
                "an undo must return every distance it took"
            );
            for distance in &step.taken {
                assert!(after.contains(distance), "undo dropped {distance}");
            }
            assert!(
                !step.points.contains(&step.at.unwrap()),
                "the undone site is still on the strand"
            );
        }
    }

    #[test]
    fn the_twin_example_really_has_two_answers() {
        let trace = EXAMPLES[1].trace();
        assert_eq!(
            trace.solutions(),
            &[vec![0, 3, 6, 8, 10], vec![0, 2, 4, 7, 10]]
        );
        assert_eq!(trace.found_at(trace.timeline_len() - 1), 2);
    }

    #[test]
    fn the_last_tick_reports_every_solution() {
        for entry in EXAMPLES {
            let trace = entry.trace();
            let last = trace.timeline_len() - 1;
            assert_eq!(
                trace.found_at(last),
                trace.solutions().len(),
                "{}",
                entry.id
            );
            assert!(trace.finished_at(last));
            assert!(!trace.finished_at(last.saturating_sub(1)) || last == 0);
        }
    }

    #[test]
    fn the_fragment_count_names_the_site_count() {
        for entry in EXAMPLES {
            let trace = entry.trace();
            let expected = (1usize..)
                .find(|sites| sites * (sites - 1) / 2 == trace.fragments.len())
                .expect("every example has a whole number of sites");
            assert_eq!(trace.site_count(), expected, "{}", entry.id);
        }
        assert_eq!(digest(&[]).site_count(), 1);
    }

    #[test]
    fn an_empty_experiment_still_replays() {
        let trace = digest(&[]);
        assert_eq!(trace.timeline_len(), 1);
        assert_eq!(trace.points_at(0), &[0]);
        assert_eq!(trace.solutions(), &[vec![0]]);
        assert!(trace.step_at(0).is_none());
    }

    #[test]
    fn nested_actions_never_leave_a_dangling_site() {
        // Every Place must be matched by an Undo, so the strand is back to its
        // two ends once the search is over.
        let trace = EXAMPLES[2].trace();
        assert_eq!(trace.points_at(0), &[0, trace.width]);
        let mut open_total = 0;
        for step in &trace.steps {
            if step.kind == StepKind::Place {
                open_total += 1;
            }
            if step.kind == StepKind::Undo {
                open_total -= 1;
            }
            assert!(open_total >= 0);
        }
        assert_eq!(open_total, 0, "the search did not unwind");
    }
}
