//! RNA secondary structure: the base pairs one sequence forms with itself.
//!
//! Reference: `LOPRESTI-L18`. The lecture puts two objectives side by side
//! (p.7): count the pairs and ignore the loops, which is "a bit simplistic, but
//! leads to a nice algorithm", or give every pair an energy and minimise the
//! sum, which is "more realistic, but also more complex". The recurrence is the
//! same either way — only `+ 1` turns into `+ e(k, j)` and `max` into `min`.
//! Both are here, behind [`Objective`], because that one-line difference is the
//! best thing the screen has to say.
//!
//! `E(i, j)` is the best the stretch `i..=j` can do. A cell has only two kinds
//! of answer — either base `j` stays unpaired, or some `k` pairs with it and the
//! rest splits into `i..k-1` and `k+1..j-1`. Filling by increasing span is what
//! makes both halves already known, which is the whole point of the screen: the
//! table is read in a different order from every other table in this viewer.
//!
//! The energies are the lecture's own assumption (p.8): each pair is worth a
//! number that does not depend on its neighbours or on the loop it sits in. That
//! is what buys the dynamic programming, and it is also why the numbers are only
//! an approximation — in a real stack almost none of the energy is in the pair
//! itself.
//!
//! Two bases closer than [`MIN_LOOP`] may not pair, so a hairpin always keeps a
//! loop of at least four bases. That single rule is what makes the recurrence
//! worth writing down: without it every sequence would pair up greedily from
//! the ends.

/// Bases that must stay unpaired inside a hairpin loop.
///
/// Two positions `i` and `j` may pair only when `j - i > MIN_LOOP`, so the
/// loop between them holds at least four bases.
pub const MIN_LOOP: usize = 4;

/// Which pairs the fold is allowed to use.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PairRule {
    /// A-U and G-C only.
    #[default]
    WatsonCrick,
    /// Also the G-U wobble pair, which makes almost every real structure.
    Wobble,
}

impl PairRule {
    /// True when this rule lets the two bases pair.
    ///
    /// The test is symmetric: `can_pair(a, b) == can_pair(b, a)`.
    pub fn can_pair(self, left: char, right: char) -> bool {
        let (left, right) = (left.to_ascii_uppercase(), right.to_ascii_uppercase());
        let watson_crick = matches!(
            (left, right),
            ('A', 'U') | ('U', 'A') | ('G', 'C') | ('C', 'G')
        );
        match self {
            PairRule::WatsonCrick => watson_crick,
            PairRule::Wobble => {
                watson_crick || matches!((left, right), ('G', 'U') | ('U', 'G'))
            }
        }
    }

    /// Short label for the statistics panel.
    pub fn label(self) -> &'static str {
        match self {
            PairRule::WatsonCrick => "AU GC",
            PairRule::Wobble => "AU GC GU",
        }
    }

    /// Flips between the two rules.
    pub fn toggled(self) -> Self {
        match self {
            PairRule::WatsonCrick => PairRule::Wobble,
            PairRule::Wobble => PairRule::WatsonCrick,
        }
    }
}

/// What one base pair is worth, in kcal/mol.
///
/// Lecture 18's assumption in miniature: the energy of a pair depends on
/// nothing but which two bases it is, so three numbers cover every legal pair
/// and everything else is zero. A real fold takes its energy from the stack of
/// two neighbouring pairs instead, so these keep the order (G-C steadiest, then
/// A-U, then G-U) and only roughly the size.
pub fn energy(left: char, right: char) -> i32 {
    let (left, right) = (left.to_ascii_uppercase(), right.to_ascii_uppercase());
    match (left, right) {
        ('G', 'C') | ('C', 'G') => -3,
        ('A', 'U') | ('U', 'A') => -2,
        ('G', 'U') | ('U', 'G') => -1,
        _ => 0,
    }
}

/// What the recurrence is optimizing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Objective {
    /// One point per pair, and the most points wins. Ignores loops entirely.
    #[default]
    Pairs,
    /// Each pair costs its [`energy`], and the least negative total wins.
    Energy,
}

impl Objective {
    /// Language-free label, for the CLI tools.
    pub fn label(self) -> &'static str {
        match self {
            Objective::Pairs => "pairs",
            Objective::Energy => "energy",
        }
    }
}

/// Which pairs are legal and what they are worth: the two knobs the `M` key
/// cycles on screen.
///
/// They stay separate because they answer different questions — the rule says
/// whether a G-U pair may be drawn at all, the objective says what a drawn pair
/// scores once it is there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Scoring {
    /// Pairs the fold may use.
    pub rule: PairRule,
    /// What a pair is worth.
    pub objective: Objective,
}

impl Scoring {
    /// The three the screen cycles through, in the order `M` visits them.
    pub const ALL: [Scoring; 3] = [
        Scoring {
            rule: PairRule::WatsonCrick,
            objective: Objective::Pairs,
        },
        Scoring {
            rule: PairRule::Wobble,
            objective: Objective::Pairs,
        },
        Scoring {
            rule: PairRule::Wobble,
            objective: Objective::Energy,
        },
    ];

    /// The next scoring table, wrapping back to the first.
    pub fn next(self) -> Self {
        let index = Self::ALL.iter().position(|entry| *entry == self);
        match index {
            Some(index) => Self::ALL[(index + 1) % Self::ALL.len()],
            // A combination the key cannot reach (energy without the wobble
            // pair) still has a defined next: back to the top of the cycle.
            None => Self::ALL[0],
        }
    }

    /// What a legal pair scores. Only called after [`PairRule::can_pair`].
    pub fn value(self, left: char, right: char) -> i32 {
        match self.objective {
            Objective::Pairs => 1,
            Objective::Energy => energy(left, right),
        }
    }

    /// True when `candidate` beats `current`. Ties never do, which is what
    /// keeps the earliest branch (and, with it, "do not pair for nothing").
    pub fn beats(self, candidate: i32, current: i32) -> bool {
        match self.objective {
            Objective::Pairs => candidate > current,
            Objective::Energy => candidate < current,
        }
    }
}

/// What the recurrence did in one cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RnaMove {
    /// Base `j` stays unpaired; the count comes from the cell to its left.
    Skip,
    /// Base `k` pairs with base `j`.
    Pair(usize),
}

/// One branch the recurrence weighed, with the value it would produce.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RnaCandidate {
    /// What the branch does.
    pub choice: RnaMove,
    /// Pairs that follow from taking it, or the energy they sum to.
    pub value: i32,
}

/// One subproblem, in fill order.
#[derive(Clone, Debug)]
pub struct RnaStep {
    /// Left end of the stretch, inclusive.
    pub i: usize,
    /// Right end, inclusive.
    pub j: usize,
    /// Best value `i..=j` can reach.
    pub best: i32,
    /// Every branch weighed, skip first and then the pairs in `k` order.
    pub candidates: Vec<RnaCandidate>,
    /// The branch that won; ties keep the earliest, which is always `Skip`.
    pub chosen: RnaMove,
}

/// One decision the traceback makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TraceStep {
    /// Base `index` is not paired with anything in its stretch.
    Unpaired(usize),
    /// `left` and `right` form a base pair.
    Paired(usize, usize),
}

/// Everything the viewer needs to replay one fold.
#[derive(Clone, Debug)]
pub struct RnaTrace {
    /// Input sequence, uppercase, one base per position.
    pub bases: Vec<char>,
    /// Which pairs were legal and what they were worth.
    pub scoring: Scoring,
    /// `n × n` best values; only cells with `j - i > MIN_LOOP` are filled.
    best: Vec<i32>,
    /// Filled cells, in fill order.
    pub steps: Vec<RnaStep>,
    /// Traceback decisions, outermost pair first.
    pub trace: Vec<TraceStep>,
}

/// Folds `sequence` into its best non-crossing set of base pairs.
///
/// "Best" is whatever `scoring` says: the most pairs, or the lowest energy.
/// Non-letters are skipped first, so `"GGG AAA AUC CC"` folds the same as the
/// squashed string. Returns an empty trace for a sequence short enough to have
/// no pairable stretch at all.
pub fn fold(sequence: &str, scoring: Scoring) -> RnaTrace {
    let bases: Vec<char> = sequence
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .map(|c| c.to_ascii_uppercase())
        .collect();
    let n = bases.len();
    let mut best = vec![0i32; n * n];
    let mut choice = vec![None; n * n];
    let mut steps = Vec::new();

    // Increasing span: every cell reads stretches strictly shorter than itself.
    for span in (MIN_LOOP + 1)..n {
        for i in 0..(n - span) {
            let j = i + span;
            let mut candidates = Vec::with_capacity(span);
            candidates.push(RnaCandidate {
                choice: RnaMove::Skip,
                value: peek(&best, n, i, j - 1),
            });
            // `j - k > MIN_LOOP` keeps the hairpin open; `k` walks outwards so
            // the shortest possible stem is the last branch listed.
            for k in i..=(j - MIN_LOOP - 1) {
                if !scoring.rule.can_pair(bases[k], bases[j]) {
                    continue;
                }
                let left = if k > i { peek(&best, n, i, k - 1) } else { 0 };
                let right = peek(&best, n, k + 1, j - 1);
                candidates.push(RnaCandidate {
                    choice: RnaMove::Pair(k),
                    value: left + scoring.value(bases[k], bases[j]) + right,
                });
            }
            // Ties keep the first branch, and skip is first, so a sequence never
            // grows a pair it does not need.
            let mut winner = candidates[0];
            for candidate in &candidates[1..] {
                if scoring.beats(candidate.value, winner.value) {
                    winner = *candidate;
                }
            }
            best[i * n + j] = winner.value;
            choice[i * n + j] = Some(winner.choice);
            steps.push(RnaStep {
                i,
                j,
                best: winner.value,
                candidates,
                chosen: winner.choice,
            });
        }
    }

    let mut trace = Vec::new();
    if n > 0 {
        walk(&choice, n, 0, n - 1, &mut trace);
    }

    RnaTrace {
        bases,
        scoring,
        best,
        steps,
        trace,
    }
}

/// Reads a cell that may lie outside the filled triangle, where the answer is 0.
fn peek(best: &[i32], n: usize, i: usize, j: usize) -> i32 {
    if i > j || j >= n || j - i <= MIN_LOOP {
        0
    } else {
        best[i * n + j]
    }
}

/// Walks the winning branches down to single bases, writing them out in the
/// order a reader follows them: the outermost pair, then its two halves.
fn walk(
    choice: &[Option<RnaMove>],
    n: usize,
    i: usize,
    j: usize,
    out: &mut Vec<TraceStep>,
) {
    if i >= j || j - i <= MIN_LOOP {
        return;
    }
    match choice[i * n + j] {
        Some(RnaMove::Skip) => {
            out.push(TraceStep::Unpaired(j));
            walk(choice, n, i, j - 1, out);
        }
        Some(RnaMove::Pair(k)) => {
            out.push(TraceStep::Paired(k, j));
            if k > i {
                walk(choice, n, i, k - 1, out);
            }
            walk(choice, n, k + 1, j - 1, out);
        }
        None => {}
    }
}

impl RnaTrace {
    /// Length of the sequence, in bases.
    pub fn len(&self) -> usize {
        self.bases.len()
    }

    /// True when there is nothing to fold.
    pub fn is_empty(&self) -> bool {
        self.bases.is_empty()
    }

    /// Number of filled cells; tick 0 is the first of them.
    pub fn fill_steps(&self) -> usize {
        self.steps.len()
    }

    /// Total replayable states: the fill, then the traceback.
    ///
    /// Never zero, so a replay always has one state to show even when the
    /// sequence is too short to have any cell.
    pub fn timeline_len(&self) -> usize {
        (self.fill_steps() + self.trace.len()).max(1)
    }

    /// The cell filled at `tick`, or `None` during the traceback.
    pub fn step_at(&self, tick: usize) -> Option<&RnaStep> {
        self.steps.get(tick)
    }

    /// How many cells are on the table by `tick`, counting the one being filled.
    pub fn revealed_cells(&self, tick: usize) -> usize {
        (tick + 1).min(self.steps.len())
    }

    /// How many traceback decisions are visible by `tick`.
    pub fn revealed_steps(&self, tick: usize) -> usize {
        (tick + 1)
            .saturating_sub(self.fill_steps())
            .min(self.trace.len())
    }

    /// Best value of a stretch; `0` when the stretch is too short.
    pub fn best_of(&self, i: usize, j: usize) -> i32 {
        if self.bases.is_empty() {
            return 0;
        }
        peek(&self.best, self.bases.len(), i, j)
    }

    /// What the whole sequence reaches: a pair count, or an energy.
    pub fn total(&self) -> i32 {
        if self.bases.is_empty() {
            0
        } else {
            self.best_of(0, self.bases.len() - 1)
        }
    }

    /// Pairs the traceback has revealed by `tick`, outermost first.
    pub fn revealed_pairs(&self, tick: usize) -> Vec<(usize, usize)> {
        self.trace
            .iter()
            .take(self.revealed_steps(tick))
            .filter_map(|step| match *step {
                TraceStep::Paired(left, right) => Some((left, right)),
                TraceStep::Unpaired(_) => None,
            })
            .collect()
    }

    /// Bases the traceback has settled by `tick`, whether paired or not.
    pub fn settled(&self, tick: usize) -> Vec<bool> {
        let mut settled = vec![false; self.bases.len()];
        for step in self.trace.iter().take(self.revealed_steps(tick)) {
            match *step {
                TraceStep::Unpaired(index) => settled[index] = true,
                TraceStep::Paired(left, right) => {
                    settled[left] = true;
                    settled[right] = true;
                }
            }
        }
        settled
    }
}

/// One foldable sequence, with the title the gallery shows for it.
pub struct RnaExample {
    /// Stable identifier used by `--example` and the CLI tools.
    pub id: &'static str,
    /// Chinese title.
    pub zh: &'static str,
    /// English title.
    pub en: &'static str,
    /// The sequence, spaces allowed for reading.
    pub sequence: &'static str,
}

impl RnaExample {
    /// Folds this example under one scoring table.
    pub fn trace(&self, scoring: Scoring) -> RnaTrace {
        fold(self.sequence, scoring)
    }
}

/// Folding examples. The first is the plain stem-loop; the second makes the
/// wobble rule decide the shape, and the third makes the objective decide it:
/// counting cannot tell its two answers apart, pricing can.
pub static EXAMPLES: &[RnaExample] = &[
    RnaExample {
        id: "rna-stem",
        zh: "发夹：三档茎四碱基环",
        en: "Hairpin: three-rung stem, four-base loop",
        sequence: "GGGAAAUCCC",
    },
    RnaExample {
        id: "rna-wobble",
        zh: "摇摆对：G-U 算不算",
        en: "Wobble: does G-U count",
        sequence: "GGCAAAAGCCUUUU",
    },
    RnaExample {
        id: "rna-split",
        zh: "一个发夹加一段独茎",
        en: "One hairpin plus a loose stem",
        sequence: "GGGAAAACCCAAAAUU",
    },
    RnaExample {
        id: "rna-price",
        zh: "都是 1 对，价钱不同",
        en: "One pair either way, different price",
        sequence: "GAAAAAU",
    },
];

/// Looks up a folding example by identifier.
pub fn example(id: &str) -> Option<&'static RnaExample> {
    EXAMPLES.iter().find(|entry| entry.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The two counting tables and the one energy table, named for reading.
    const STRICT: Scoring = Scoring {
        rule: PairRule::WatsonCrick,
        objective: Objective::Pairs,
    };
    const LOOSE: Scoring = Scoring {
        rule: PairRule::Wobble,
        objective: Objective::Pairs,
    };
    const PRICE: Scoring = Scoring {
        rule: PairRule::Wobble,
        objective: Objective::Energy,
    };

    /// The value the winning branch should have, worked out independently.
    fn best_of_candidates(step: &RnaStep, scoring: Scoring) -> i32 {
        step.candidates[1..]
            .iter()
            .fold(step.candidates[0].value, |best, candidate| {
                if scoring.beats(candidate.value, best) {
                    candidate.value
                } else {
                    best
                }
            })
    }

    #[test]
    fn watson_crick_pairs_are_symmetric_and_reject_mismatches() {
        for (left, right) in [('A', 'U'), ('U', 'A'), ('G', 'C'), ('C', 'G')] {
            assert!(PairRule::WatsonCrick.can_pair(left, right), "{left}{right}");
        }
        for (left, right) in [('A', 'A'), ('G', 'U'), ('U', 'G'), ('C', 'U'), ('G', 'A')]
        {
            assert!(
                !PairRule::WatsonCrick.can_pair(left, right),
                "{left}{right}"
            );
        }
        use PairRule::*;
        for rule in [WatsonCrick, Wobble] {
            assert!(rule.can_pair('g', 'c'), "lowercase is accepted");
            assert!(rule.can_pair('G', 'U') == rule.can_pair('U', 'G'));
        }
        assert!(PairRule::Wobble.can_pair('G', 'U'));
        assert!(!PairRule::Wobble.can_pair('A', 'C'));
    }

    #[test]
    fn a_pair_is_worth_three_two_or_one_by_which_two_bases() {
        for (left, right, value) in [
            ('G', 'C', -3),
            ('c', 'g', -3),
            ('A', 'U', -2),
            ('u', 'a', -2),
            ('G', 'U', -1),
            ('u', 'g', -1),
            ('A', 'G', 0),
            ('C', 'C', 0),
        ] {
            assert_eq!(energy(left, right), value, "{left}{right}");
        }
        // Pricing a G-U pair does not make it legal: the rule still decides
        // whether the arc may be drawn at all.
        assert!(!STRICT.rule.can_pair('G', 'U'));
        assert!(LOOSE.rule.can_pair('G', 'U'));
        assert_eq!(LOOSE.value('G', 'U'), 1);
        assert_eq!(PRICE.value('G', 'U'), -1);
        assert_eq!(PRICE.value('G', 'C'), -3);
    }

    #[test]
    fn the_key_cycles_through_the_three_tables_and_wraps() {
        assert_eq!(Scoring::ALL[0].next(), Scoring::ALL[1]);
        assert_eq!(Scoring::ALL[1].next(), Scoring::ALL[2]);
        assert_eq!(Scoring::ALL[2].next(), Scoring::ALL[0]);
        // Three presses come home, and no table is visited twice on the way.
        let mut seen = Vec::new();
        let mut scoring = Scoring::default();
        for _ in 0..Scoring::ALL.len() {
            assert!(!seen.contains(&scoring), "{scoring:?} repeats");
            seen.push(scoring);
            scoring = scoring.next();
        }
        assert_eq!(scoring, Scoring::default(), "the cycle does not close");
    }

    #[test]
    fn a_stem_loop_fills_one_cell_per_stretch() {
        let trace = fold("GGGAAAUCCC", LOOSE);
        assert_eq!(trace.len(), 10);
        assert_eq!(trace.scoring, LOOSE);
        // Spans 5..=9 over ten bases: 5 + 4 + 3 + 2 + 1 cells.
        assert_eq!(trace.steps.len(), 15);
        assert_eq!(trace.fill_steps(), 15);
        let first = &trace.steps[0];
        assert_eq!((first.i, first.j), (0, 5), "the widest row is not first");
    }

    #[test]
    fn every_cell_is_the_best_of_the_branches_it_lists() {
        for scoring in Scoring::ALL {
            for entry in EXAMPLES {
                let trace = entry.trace(scoring);
                for step in &trace.steps {
                    assert_eq!(
                        step.best,
                        best_of_candidates(step, scoring),
                        "{} {scoring:?} at ({},{})",
                        entry.id,
                        step.i,
                        step.j
                    );
                    assert!(
                        step.candidates
                            .iter()
                            .any(|candidate| candidate.choice == step.chosen)
                    );
                }
            }
        }
    }

    #[test]
    fn the_traceback_never_crosses() {
        for scoring in Scoring::ALL {
            for entry in EXAMPLES {
                let trace = entry.trace(scoring);
                let pairs = trace.revealed_pairs(trace.timeline_len() - 1);
                for (index, left) in pairs.iter().enumerate() {
                    for right in &pairs[index + 1..] {
                        // Two pairs may nest either way round, or sit end to
                        // end; anything else is a pseudoknot.
                        let nested = left.0 < right.0 && right.1 < left.1;
                        let swapped = right.0 < left.0 && left.1 < right.1;
                        let disjoint = left.1 < right.0 || right.1 < left.0;
                        assert!(
                            nested || swapped || disjoint,
                            "{} {scoring:?} crosses: {left:?} {right:?} in {pairs:?}",
                            entry.id
                        );
                    }
                }
                for (left, right) in &pairs {
                    assert!(right - left > MIN_LOOP, "{} loop too tight", entry.id);
                    assert!(
                        scoring
                            .rule
                            .can_pair(trace.bases[*left], trace.bases[*right]),
                        "{} pairs unpairable bases",
                        entry.id
                    );
                }
            }
        }
    }

    #[test]
    fn the_answer_is_what_the_winning_pairs_add_up_to() {
        for entry in EXAMPLES {
            for scoring in [STRICT, LOOSE] {
                let trace = entry.trace(scoring);
                let pairs = trace.revealed_pairs(trace.timeline_len() - 1);
                assert_eq!(pairs.len() as i32, trace.total(), "{}", entry.id);
            }
            // Under pricing the total is the sum of the energies of the pairs
            // the traceback settled on, and it can never be positive: leaving a
            // stretch empty is always worth 0.
            let priced = entry.trace(PRICE);
            let pairs = priced.revealed_pairs(priced.timeline_len() - 1);
            let sum: i32 = pairs
                .iter()
                .map(|(left, right)| energy(priced.bases[*left], priced.bases[*right]))
                .sum();
            assert_eq!(sum, priced.total(), "{}", entry.id);
            assert!(priced.total() <= 0, "{}", entry.id);
        }
    }

    #[test]
    fn no_cell_can_ever_be_positive_under_pricing() {
        for entry in EXAMPLES {
            let trace = entry.trace(PRICE);
            for step in &trace.steps {
                assert!(step.best <= 0, "{} at ({},{})", entry.id, step.i, step.j);
                for candidate in &step.candidates {
                    assert!(
                        candidate.value <= 0,
                        "{} at ({},{})",
                        entry.id,
                        step.i,
                        step.j
                    );
                }
            }
        }
    }

    #[test]
    fn a_short_sequence_has_no_states_and_no_pairs() {
        let trace = fold("GCGC", LOOSE);
        assert_eq!(trace.total(), 0);
        assert!(trace.steps.is_empty());
        assert!(trace.trace.is_empty());
        assert_eq!(trace.timeline_len(), 1);
        assert_eq!(trace.revealed_cells(0), 0);
        assert_eq!(trace.revealed_steps(0), 0);
        assert_eq!(fold("", LOOSE).timeline_len(), 1);
    }

    #[test]
    fn the_hairpin_loop_rule_blocks_the_innermost_rung() {
        // GGGAAAUCCC wants a fourth rung at (3, 6); that leaves a two-base
        // loop, so the fold has to stop one rung early.
        let trace = fold("GGGAAAUCCC", LOOSE);
        assert_eq!(trace.total(), 3);
        let pairs = trace.revealed_pairs(trace.timeline_len() - 1);
        assert_eq!(pairs, vec![(0, 9), (1, 8), (2, 7)]);
    }

    #[test]
    fn the_examples_fold_into_the_shapes_the_handout_claims() {
        let stem = example("rna-stem").unwrap().trace(LOOSE);
        assert_eq!(
            stem.revealed_pairs(stem.timeline_len() - 1),
            vec![(0, 9), (1, 8), (2, 7)]
        );

        // The same sequence under the two rules is two different structures,
        // not one structure with an extra rung.
        let wobble = example("rna-wobble").unwrap();
        let strict = wobble.trace(STRICT);
        let loose = wobble.trace(LOOSE);
        assert_eq!(strict.total(), 3);
        assert_eq!(loose.total(), 4);
        assert_eq!(
            strict.revealed_pairs(strict.timeline_len() - 1),
            vec![(0, 9), (1, 8), (2, 7)]
        );
        assert_eq!(
            loose.revealed_pairs(loose.timeline_len() - 1),
            vec![(0, 13), (1, 12), (3, 11), (4, 10)]
        );

        // A hairpin, then a stem that sits outside it: the split branch.
        let split = example("rna-split").unwrap().trace(LOOSE);
        assert_eq!(
            split.revealed_pairs(split.timeline_len() - 1),
            vec![(10, 15), (0, 9), (1, 8), (2, 7)]
        );

        // GAAAAAU is the example built for the objective: counting sees one
        // pair either way and keeps the first, so it takes the G-U; pricing
        // sees -2 against -1 and moves the arc one base to the right.
        let price = example("rna-price").unwrap();
        let counted = price.trace(LOOSE);
        let priced = price.trace(PRICE);
        assert_eq!(
            counted.revealed_pairs(counted.timeline_len() - 1),
            vec![(0, 6)]
        );
        assert_eq!(
            priced.revealed_pairs(priced.timeline_len() - 1),
            vec![(1, 6)]
        );
        assert_eq!(counted.total(), 1);
        assert_eq!(priced.total(), -2);
    }

    #[test]
    fn the_wobble_rule_only_ever_adds_pairs() {
        for entry in EXAMPLES {
            let strict = entry.trace(STRICT).total();
            let loose = entry.trace(LOOSE).total();
            assert!(loose >= strict, "{}", entry.id);
        }
        // The wobble example is the one built to show the difference.
        let entry = example("rna-wobble").unwrap();
        assert!(entry.trace(LOOSE).total() > entry.trace(STRICT).total());
    }

    #[test]
    fn the_last_fill_tick_reveals_no_pair_yet() {
        let trace = fold("GGGAAAUCCC", LOOSE);
        let fill = trace.fill_steps();
        assert_eq!(trace.steps.len(), fill, "the fill has no spare tick");
        assert_eq!(trace.revealed_steps(fill - 1), 0);
        assert!(trace.revealed_steps(fill) > 0);
        assert_eq!(
            trace.revealed_steps(trace.timeline_len() - 1),
            trace.trace.len()
        );
        assert_eq!(trace.revealed_cells(fill - 1), trace.steps.len());
    }

    #[test]
    fn example_ids_are_unique_and_every_example_folds() {
        let mut ids: Vec<&str> = EXAMPLES.iter().map(|entry| entry.id).collect();
        ids.sort_unstable();
        let unique = ids.len();
        ids.dedup();
        assert_eq!(ids.len(), unique);
        for entry in EXAMPLES {
            for scoring in Scoring::ALL {
                let trace = entry.trace(scoring);
                assert!(trace.timeline_len() > 1, "{}", entry.id);
                assert!(!trace.is_empty(), "{}", entry.id);
            }
        }
        assert!(example("rna-stem").is_some());
        assert!(example("rna-price").is_some());
        assert!(example("nope").is_none());
    }
}
