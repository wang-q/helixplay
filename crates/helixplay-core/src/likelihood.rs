//! Scoring a tree instead of building one: partial likelihoods up, one sum at
//! the root.
//!
//! `tree` and `nj` turn a distance matrix into a tree; `fitch` counts the fewest
//! changes a column needs on it. Both answer "how many events", and both price
//! every event the same: a change on a long branch costs what a change on a
//! short one costs. This screen asks the other question — **how probable is this
//! data on this tree, given the branch lengths** — so the price of a change is
//! whatever the branch length says it is.
//!
//! The model is the two-state half of Jukes–Cantor: a branch of length `t`
//! changes state with probability `(1 - e^-t)/2`. The screen picks lengths whose
//! `e^-t` is a small fraction, so every partial is a rational with a small
//! denominator and the reader can check it on paper: long branches keep the
//! state 3/4 of the time, short ones 7/8.
//!
//! Four taxa, two candidate pairings. Eight sites: four in which `A` and `C`
//! share a state (they look like a pair) and four in which `A` and `B` do. The
//! two pairings then need the same number of changes — twelve each — so counting
//! cannot separate them, while likelihood can, because the four "look like a
//! pair" sites put their changes on long branches, and that is cheap. Flatten
//! the branches and the same eight sites give a likelihood difference of exactly
//! zero: the whole gap came from the lengths.
//!
//! What this screen does *not* do is refit branch lengths per topology, which is
//! what the strongest form of Felsenstein's 1978 point needs (there, with four
//! states, counting settles on the wrong tree however much data you add). The
//! gap this screen fills is narrower and honest: the project had no screen that
//! ever computed a likelihood at all.
//!
//! Timeline: one tick per site on the first pairing, one per site on the second,
//! then the bill. Per-site log-likelihoods are kept in thousandths of a nat so a
//! column of them adds exactly to the number printed as the total.

/// The four taxa, in the order sites and trees print them.
pub const TAXA: [&str; 4] = ["A", "B", "C", "D"];

/// Branch class for a taxon that sits on a long branch: 3/4 stay, 1/4 change.
pub const LONG: (f64, f64) = (0.75, 0.25);
/// Branch class for a taxon that sits on a short branch: 7/8 stay, 1/8 change.
pub const SHORT: (f64, f64) = (0.875, 0.125);
/// The two branches below the root use the short class as well.
pub const INNER: (f64, f64) = SHORT;

/// One sample: a handful of sites and which taxa sit on long branches.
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
    /// One state per taxon per site; `0` or `1`.
    pub sites: &'static [[u8; 4]],
    /// Which taxa sit on the long branch. All `false` means every branch is the
    /// same length, which is the control case.
    pub long: [bool; 4],
}

impl Example {
    /// Whether any branch is long.
    pub fn uneven(&self) -> bool {
        self.long.iter().any(|flag| *flag)
    }
}

/// The sites both examples share: four that look like an `A`–`C` pair, four
/// that look like an `A`–`B` pair.
const SITES: [[u8; 4]; 8] = [
    [1, 0, 1, 0],
    [1, 0, 1, 0],
    [1, 0, 1, 0],
    [1, 0, 1, 0],
    [0, 0, 1, 1],
    [0, 0, 1, 1],
    [0, 0, 1, 1],
    [0, 0, 1, 1],
];

/// The examples.
pub static EXAMPLES: &[Example] = &[
    Example {
        id: "likelihood-long",
        zh: "两个物种走长枝",
        en: "two taxa on long branches",
        question: "八个位点，两种分组，数变更分得出来吗？似然呢？",
        question_en: "eight sites, two pairings: can counting tell them apart, and can likelihood?",
        sites: &SITES,
        long: [true, false, true, false],
    },
    Example {
        id: "likelihood-even",
        zh: "枝长抹平以后",
        en: "with the lengths flattened",
        question: "位点一个不改，只把长枝抹平，那个差额会去哪？",
        question_en: "same sites, even branches: what happens to the difference?",
        sites: &SITES,
        long: [false, false, false, false],
    },
];

/// Looks up an example by identifier.
pub fn example(id: &str) -> Option<&'static Example> {
    EXAMPLES.iter().find(|entry| entry.id == id)
}

/// One candidate pairing of the four taxa.
pub struct Topology {
    /// Identifier for the dump.
    pub id: &'static str,
    /// How the screen names it.
    pub zh: &'static str,
    /// The same, English.
    pub en: &'static str,
    /// Which two taxa share an internal node, twice.
    pub groups: [(usize, usize); 2],
}

/// The two pairings compared. Four taxa have three unrooted pairings; the third
/// (`((A,D),(B,C))`) is left out because no example here is built to favour it.
pub static TOPOLOGIES: [Topology; 2] = [
    Topology {
        id: "AB-CD",
        zh: "((A,B),(C,D))",
        en: "((A,B),(C,D))",
        groups: [(0, 1), (2, 3)],
    },
    Topology {
        id: "AC-BD",
        zh: "((A,C),(B,D))",
        en: "((A,C),(B,D))",
        groups: [(0, 2), (1, 3)],
    },
];

/// Everything one site costs on one pairing.
#[derive(Clone, Copy, Debug)]
pub struct SiteScore {
    /// Partial likelihood at each internal node, for state 0 and state 1.
    pub partial: [[f64; 2]; 2],
    /// Probability of the site on this pairing.
    pub likelihood: f64,
    /// Fewest changes the site needs on this pairing.
    pub parsimony: usize,
}

/// Which part of the story a tick belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The four taxa and the question.
    Ask,
    /// Scoring one site on one pairing.
    Score,
    /// The two totals and the verdicts.
    Report,
}

/// One replayable state.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    /// Which part of the story this is.
    pub stage: Stage,
    /// Which pairing is being scored, `None` before the first site.
    pub topology: Option<usize>,
    /// Which site is being scored, `0` before the first one.
    pub site: usize,
    /// Running log-likelihood per pairing, thousandths of a nat.
    pub running: [i32; 2],
}

/// The replay: per-site scores for both pairings, and the running totals.
pub struct Trace {
    /// The example being replayed.
    pub example: &'static Example,
    scores: Vec<[SiteScore; 2]>,
    steps: Vec<Step>,
}

impl Trace {
    /// Number of sites.
    pub fn sites(&self) -> usize {
        self.example.sites.len()
    }

    /// Number of replayable states: the question, both passes, then the bill.
    pub fn timeline_len(&self) -> usize {
        self.steps.len()
    }

    /// The state at `tick`, clamped to the last one.
    pub fn step(&self, tick: usize) -> &Step {
        &self.steps[tick.min(self.steps.len() - 1)]
    }

    /// The score of one site on one pairing.
    pub fn score(&self, site: usize, topology: usize) -> SiteScore {
        self.scores[site][topology]
    }

    /// Log-likelihood of one site on one pairing, thousandths of a nat.
    pub fn site_log(&self, site: usize, topology: usize) -> i32 {
        (self.scores[site][topology].likelihood.ln() * 1000.0).round() as i32
    }

    /// Total log-likelihood of one pairing, thousandths of a nat.
    pub fn total(&self, topology: usize) -> i32 {
        (0..self.sites())
            .map(|site| self.site_log(site, topology))
            .sum()
    }

    /// How far ahead of the second pairing the first one is, thousandths of a
    /// nat. Negative means the second one leads.
    pub fn gap(&self) -> i32 {
        self.total(0) - self.total(1)
    }

    /// The same gap as the sentences print it: no sign, three decimals.
    pub fn gap_text(&self) -> String {
        format!("{:.3}", f64::from(self.gap().abs()) / 1000.0)
    }

    /// Total changes counting needs on one pairing.
    pub fn changes(&self, topology: usize) -> usize {
        (0..self.sites())
            .map(|site| self.scores[site][topology].parsimony)
            .sum()
    }

    /// The pairing likelihood prefers, or `None` when the two are level.
    pub fn likelihood_verdict(&self) -> Option<usize> {
        match self.gap() {
            0 => None,
            gap if gap > 0 => Some(0),
            _ => Some(1),
        }
    }

    /// The pairing counting prefers, or `None` when the two are level. With a
    /// level count the counting method has no answer: it compares numbers of
    /// changes, and there is nothing else in it to break a tie.
    pub fn parsimony_verdict(&self) -> Option<usize> {
        match self.changes(0).cmp(&self.changes(1)) {
            std::cmp::Ordering::Equal => None,
            std::cmp::Ordering::Less => Some(0),
            std::cmp::Ordering::Greater => Some(1),
        }
    }

    /// The states of one site, one per taxon.
    pub fn states(&self, site: usize) -> [u8; 4] {
        self.example.sites[site]
    }
}

/// How likely a branch is to keep or change the state.
fn branch(example: &Example, taxon: usize) -> (f64, f64) {
    if example.long[taxon] { LONG } else { SHORT }
}

/// Probability of one taxon's state given its parent's.
fn tip(example: &Example, taxon: usize, state: u8, parent: usize) -> f64 {
    let (same, diff) = branch(example, taxon);
    if usize::from(state) == parent {
        same
    } else {
        diff
    }
}

/// Scores one site on one pairing: partials bottom-up, then the root.
fn score_site(example: &Example, topology: &Topology, site: usize) -> SiteScore {
    let states = example.sites[site];
    let (same, diff) = INNER;
    let mut partial = [[0.0f64; 2]; 2];
    for (group, &(left, right)) in topology.groups.iter().enumerate() {
        for (parent, slot) in partial[group].iter_mut().enumerate() {
            *slot = tip(example, left, states[left], parent)
                * tip(example, right, states[right], parent);
        }
    }
    // The root sits between the two groups: sum over its two states, mixing each
    // group's partial through one short branch.
    let mut likelihood = 0.0;
    for root in 0..2 {
        let mut product = 1.0;
        for cell in &partial {
            let mixed = if root == 0 {
                same * cell[0] + diff * cell[1]
            } else {
                diff * cell[0] + same * cell[1]
            };
            product *= mixed;
        }
        likelihood += 0.5 * product;
    }
    SiteScore {
        partial,
        likelihood,
        parsimony: changes_on(example, topology, site),
    }
}

/// Fitch on a four-taxon tree: one change inside a group whose two taxa
/// disagree, one more if the two groups end up with disjoint state sets.
fn changes_on(example: &Example, topology: &Topology, site: usize) -> usize {
    let states = example.sites[site];
    let mut changes = 0;
    let mut sets = [0u8; 2];
    for (group, &(left, right)) in topology.groups.iter().enumerate() {
        let a = 1u8 << states[left];
        let b = 1u8 << states[right];
        if a == b {
            sets[group] = a;
        } else {
            changes += 1;
            sets[group] = a | b;
        }
    }
    if sets[0] & sets[1] == 0 {
        changes += 1;
    }
    changes
}

/// Builds the replay: every site on the first pairing, then on the second.
pub fn trace(example: &'static Example) -> Trace {
    let scores: Vec<[SiteScore; 2]> = example
        .sites
        .iter()
        .enumerate()
        .map(|(site, _)| {
            [
                score_site(example, &TOPOLOGIES[0], site),
                score_site(example, &TOPOLOGIES[1], site),
            ]
        })
        .collect();

    let mut steps = vec![Step {
        stage: Stage::Ask,
        topology: None,
        site: 0,
        running: [0, 0],
    }];
    let mut running = [0, 0];
    for topology in 0..2 {
        for (site, pair) in scores.iter().enumerate() {
            running[topology] +=
                (pair[topology].likelihood.ln() * 1000.0).round() as i32;
            steps.push(Step {
                stage: Stage::Score,
                topology: Some(topology),
                site,
                running,
            });
        }
    }
    steps.push(Step {
        stage: Stage::Report,
        topology: None,
        site: example.sites.len(),
        running,
    });
    Trace {
        example,
        scores,
        steps,
    }
}

/// Thousandths of a nat as the screen prints them.
pub fn nats(thousandths: i32) -> String {
    format!("{:+.3}", f64::from(thousandths) / 1000.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn replay(index: usize) -> Trace {
        trace(&EXAMPLES[index])
    }

    #[test]
    fn the_converged_site_is_cheap_where_the_changes_are_long() {
        let trace = replay(0);
        // By hand on `[1,0,1,0]` with A and C long, B and D short:
        // group partials 3/32 and 7/32 either side, root mix 13/64 and 7/64,
        // so ((A,B),(C,D)) gives 109/4096 and ((A,C),(B,D)) gives 71/1024.
        let split = trace.score(0, 0).likelihood;
        let crossed = trace.score(0, 1).likelihood;
        assert!((split - 109.0 / 4096.0).abs() < 1e-12, "{split}");
        assert!((crossed - 71.0 / 1024.0).abs() < 1e-12, "{crossed}");
        // The pairing that groups the two long branches wins by 284/109, which
        // is what "two similar long branches" is worth.
        assert!((crossed / split - 284.0 / 109.0).abs() < 1e-12);
    }

    #[test]
    fn counting_gets_no_verdict_but_likelihood_does() {
        let trace = replay(0);
        // Four sites each way: twelve changes either way.
        assert_eq!(trace.changes(0), 12);
        assert_eq!(trace.changes(1), 12);
        assert_eq!(trace.parsimony_verdict(), None);
        // Likelihood is not level: the four sites that look like an `A`–`C`
        // pair need their changes on short branches, the four that look like an
        // `A`–`B` pair need theirs on long ones.
        assert_eq!(trace.likelihood_verdict(), Some(0));
        assert_eq!(trace.gap(), 676);
        assert_eq!(trace.total(0), -25548);
        assert_eq!(trace.total(1), -26224);
    }

    #[test]
    fn flattening_the_branches_flattens_the_gap() {
        let same = replay(1);
        // Same eight sites, same twelve changes either way ...
        assert_eq!(same.changes(0), 12);
        assert_eq!(same.changes(1), 12);
        // ... and now the likelihoods are identical to the thousandth, because
        // with every branch the same length the two pairings are mirror images
        // of each other. The whole gap in the first example came from the
        // lengths, not from the sites.
        assert_eq!(same.gap(), 0);
        assert_eq!(same.likelihood_verdict(), None);
        assert_eq!(same.parsimony_verdict(), None);
    }

    #[test]
    fn one_extra_change_is_not_worth_a_factor_of_two() {
        let trace = replay(0);
        // On the same pairing, `[0,0,1,1]` needs one change and `[1,0,1,0]` two:
        // 259/4096 against 109/4096, a factor of 259/109 rather than 1/2.
        assert!((trace.score(4, 0).likelihood - 259.0 / 4096.0).abs() < 1e-12);
        assert_eq!(trace.score(4, 0).parsimony, 1);
        assert_eq!(trace.score(0, 0).parsimony, 2);
    }

    #[test]
    fn a_mismatch_inside_a_group_costs_one_change_not_two() {
        let trace = replay(0);
        // `[1,0,1,0]` on ((A,B),(C,D)): each group holds both states, so each
        // costs one change and the groups then share a state - two in all, not
        // three. On ((A,C),(B,D)) each group is unanimous, and the two groups
        // are disjoint, so it is one change on the branch between them.
        assert_eq!(trace.score(0, 0).parsimony, 2);
        assert_eq!(trace.score(0, 1).parsimony, 1);
        // `[0,0,1,1]` is the mirror image.
        assert_eq!(trace.score(4, 0).parsimony, 1);
        assert_eq!(trace.score(4, 1).parsimony, 2);
    }

    #[test]
    fn the_partials_are_the_products_of_the_two_tips() {
        let trace = replay(0);
        let score = trace.score(0, 0);
        // Group (A,B) on `[1,0,1,0]`: A is long, B short, and they differ, so
        // the parent at 1 gets 3/4 * 1/8 and at 0 gets 1/4 * 7/8.
        assert!((score.partial[0][1] - 3.0 / 32.0).abs() < 1e-12);
        assert!((score.partial[0][0] - 7.0 / 32.0).abs() < 1e-12);
    }

    #[test]
    fn the_running_totals_add_up_site_by_site() {
        let trace = replay(0);
        let last = trace.step(trace.timeline_len() - 1);
        assert_eq!(last.running, [trace.total(0), trace.total(1)]);
        // Halfway through, only the first pairing has moved.
        let half = trace.step(trace.sites());
        assert_eq!(half.running[1], 0);
        assert_eq!(half.running[0], trace.total(0));
        // Each step adds exactly the site's own log.
        for tick in 1..=trace.sites() {
            let step = trace.step(tick);
            let here = trace.site_log(step.site, 0);
            let before = trace.step(tick - 1).running[0];
            assert_eq!(step.running[0] - before, here);
        }
    }

    #[test]
    fn the_timeline_scores_every_site_twice_then_reports() {
        let trace = replay(0);
        assert_eq!(trace.timeline_len(), 2 * trace.sites() + 2);
        assert_eq!(trace.step(0).stage, Stage::Ask);
        assert_eq!(trace.step(1).topology, Some(0));
        assert_eq!(trace.step(trace.sites()).topology, Some(0));
        assert_eq!(trace.step(trace.sites() + 1).topology, Some(1));
        assert_eq!(trace.step(trace.timeline_len() - 1).stage, Stage::Report);
    }

    #[test]
    fn both_examples_score_the_same_sites_with_different_lengths() {
        assert_eq!(EXAMPLES.len(), 2);
        let (uneven, even) = (&EXAMPLES[0], &EXAMPLES[1]);
        assert!(uneven.uneven());
        assert!(!even.uneven());
        assert_eq!(uneven.sites, even.sites);
        for entry in EXAMPLES {
            assert!(entry.sites.len() >= 8);
            for site in entry.sites {
                assert!(site.iter().all(|state| *state < 2));
            }
            assert_eq!(example(entry.id).map(|found| found.id), Some(entry.id));
        }
    }
}
