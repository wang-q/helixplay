//! Coverage: how much of a genome a sequencing run actually looked at.
//!
//! Reads start at random positions, so the number of reads covering one base
//! is Poisson with mean `c`, the sequencing depth. The fraction of bases that
//! nobody read is therefore `exp(-c)` rather than zero: at one fold coverage
//! a third of the genome is still unseen, and a run has to reach eight to ten
//! fold before that number stops mattering. Lander & Waterman (1988) worked
//! this out to predict how many clones a physical map would need; the same
//! arithmetic is why every sequencing project quotes a depth.

/// One sequencing run, with every read start written out by hand.
///
/// Nothing here is drawn at random: the starts are the data, so a reader can
/// check any base by counting the strips that cover it.
#[derive(Clone, Copy, Debug)]
pub struct Example {
    /// Stable id used by `--example`.
    pub id: &'static str,
    /// Chinese label, shown after the scene name.
    pub zh: &'static str,
    /// English label, shown after the scene name.
    pub en: &'static str,
    /// The question this screen asks, in Chinese.
    pub question: &'static str,
    /// The same question in English.
    pub question_en: &'static str,
    /// Genome length, in bases.
    pub genome: usize,
    /// Length of every read, in bases.
    pub read_len: usize,
    /// Where each read starts, in the order the sequencer produced them.
    pub starts: &'static [usize],
}

impl Example {
    /// Number of reads in the run.
    pub fn reads(&self) -> usize {
        self.starts.len()
    }

    /// Sequencing volume divided by genome length: the depth `c`.
    pub fn depth(&self) -> f64 {
        (self.starts.len() * self.read_len) as f64 / self.genome as f64
    }

    /// Where the last base of a read sits.
    pub fn end(&self, start: usize) -> usize {
        start + self.read_len
    }
}

/// What the replay is doing at one tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Nothing has landed: the question comes first.
    Ask,
    /// One read has landed on the genome.
    Land,
    /// Every read is down; count what was seen.
    Report,
}

/// The state of the run after some number of reads have landed.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    /// Reads landed so far.
    pub reads: usize,
    /// How many reads cover each base.
    pub coverage: Vec<u32>,
    /// Start of the read that landed on this tick, if one did.
    pub landed: Option<usize>,
}

impl Step {
    /// Mean depth over the whole genome; the `c` of the Poisson model.
    pub fn depth(&self) -> f64 {
        let total: u32 = self.coverage.iter().sum();
        total as f64 / self.coverage.len() as f64
    }

    /// Bases covered at least once.
    pub fn covered(&self) -> usize {
        self.coverage.iter().filter(|depth| **depth > 0).count()
    }

    /// Bases no read touched.
    pub fn holes(&self) -> usize {
        self.coverage.len() - self.covered()
    }

    /// Deepest base in the run.
    pub fn peak(&self) -> u32 {
        self.coverage.iter().copied().max().unwrap_or(0)
    }

    /// Runs of untouched bases, as `(first base, length)`.
    ///
    /// A gap is one thing to the reader even when it is eight bases long, and
    /// drawing it as a single stretch is what makes "a third is missing" a
    /// shape rather than a count.
    pub fn gaps(&self) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        let mut index = 0;
        while index < self.coverage.len() {
            if self.coverage[index] == 0 {
                let start = index;
                while index < self.coverage.len() && self.coverage[index] == 0 {
                    index += 1;
                }
                out.push((start, index - start));
            } else {
                index += 1;
            }
        }
        out
    }

    /// Share of the genome the Poisson model says is still unseen at this
    /// depth: `exp(-c)`.
    pub fn unseen_share(&self) -> f64 {
        (-self.depth()).exp()
    }

    /// Share the model says has been seen: `1 - exp(-c)`.
    pub fn seen_share(&self) -> f64 {
        1.0 - self.unseen_share()
    }
}

/// Every state of one run, from the empty genome to the final count.
pub struct Trace {
    /// The run being replayed.
    pub example: &'static Example,
    /// One step per tick: the empty genome, one per read, then the report.
    pub steps: Vec<Step>,
}

impl Trace {
    /// Number of replayable states: a question tick, one read per tick, and a
    /// tick for the count.
    pub fn timeline_len(&self) -> usize {
        self.example.reads() + 2
    }

    /// State at `tick`, clamped to the last one.
    pub fn step(&self, tick: usize) -> &Step {
        let last = self.steps.len() - 1;
        &self.steps[tick.min(last)]
    }

    /// What the replay is doing at `tick`.
    pub fn stage(&self, tick: usize) -> Stage {
        if tick == 0 {
            Stage::Ask
        } else if tick > self.example.reads() {
            Stage::Report
        } else {
            Stage::Land
        }
    }
}

/// Runs one example, tick by tick.
pub fn trace(example: &'static Example) -> Trace {
    let mut coverage = vec![0u32; example.genome];
    let mut steps = vec![Step {
        reads: 0,
        coverage: coverage.clone(),
        landed: None,
    }];
    for &start in example.starts {
        for depth in coverage.iter_mut().skip(start).take(example.read_len) {
            *depth += 1;
        }
        let reads = steps.len();
        steps.push(Step {
            reads,
            coverage: coverage.clone(),
            landed: Some(start),
        });
    }
    steps.push(Step {
        reads: example.reads(),
        coverage: coverage.clone(),
        landed: None,
    });
    Trace { example, steps }
}

/// One fold of sequencing: six reads of six bases on a genome of thirty-six.
///
/// The starts are bunched on purpose. A run that spread them evenly would
/// cover everything, and the point of this screen is that reads do not.
pub const THIN: Example = Example {
    id: "cover-thin",
    zh: "1 倍测序",
    en: "one fold",
    question: "六条 read 正好是这个基因组的 1 倍——每一处都看到了吗？",
    question_en: "Six reads are exactly one copy of this genome - was every base seen?",
    genome: 36,
    read_len: 6,
    // In the order the sequencer produced them, not in genome order: a run
    // does not walk along the chromosome, and sorting these would draw a
    // staircase that no sequencing run ever looks like.
    starts: &[26, 3, 20, 6, 0, 23],
};

/// Three fold: eighteen reads, and still one base nobody read.
pub const DEEP: Example = Example {
    id: "cover-deep",
    zh: "3 倍测序",
    en: "three fold",
    question: "三倍的测序量，还漏得掉吗？",
    question_en: "Three covers of the genome - can anything still be missed?",
    genome: 36,
    read_len: 6,
    starts: &[
        19, 2, 30, 5, 23, 13, 0, 27, 4, 17, 21, 1, 25, 6, 29, 15, 20, 3,
    ],
};

/// Both runs, in the order `E` cycles through them.
pub static EXAMPLES: &[&Example] = &[&THIN, &DEEP];

#[cfg(test)]
mod tests {
    use super::*;

    fn run(example: &'static Example) -> Trace {
        trace(example)
    }

    #[test]
    fn every_read_stays_on_the_genome() {
        for example in EXAMPLES {
            for &start in example.starts {
                assert!(
                    example.end(start) <= example.genome,
                    "{}: read at {start} runs off the end",
                    example.id
                );
            }
        }
    }

    #[test]
    fn the_timeline_is_a_question_every_read_and_a_count() {
        for example in EXAMPLES {
            assert_eq!(run(example).timeline_len(), example.reads() + 2);
        }
    }

    #[test]
    fn coverage_adds_up_to_the_sequencing_volume() {
        for example in EXAMPLES {
            let last = run(example);
            let step = last.step(last.timeline_len() - 1);
            let total: u32 = step.coverage.iter().sum();
            assert_eq!(
                total as usize,
                example.reads() * example.read_len,
                "{}",
                example.id
            );
        }
    }

    #[test]
    fn one_fold_leaves_a_third_unseen() {
        let trace = run(&THIN);
        let last = trace.step(trace.timeline_len() - 1);
        assert_eq!(last.depth(), 1.0);
        // Twenty-four of thirty-six bases, the twelve in between untouched.
        assert_eq!(last.covered(), 24);
        assert_eq!(last.holes(), 12);
        assert_eq!(last.gaps(), vec![(12, 8), (32, 4)]);
        // The model says 36.8%; this run happened to leave 33%.
        assert!((last.unseen_share() - 0.3679).abs() < 0.001);
    }

    #[test]
    fn three_fold_still_misses_one_base() {
        let trace = run(&DEEP);
        let last = trace.step(trace.timeline_len() - 1);
        assert_eq!(last.depth(), 3.0);
        assert_eq!(last.holes(), 1);
        assert_eq!(last.gaps(), vec![(12, 1)]);
        assert!((last.unseen_share() - 0.0498).abs() < 0.001);
    }

    #[test]
    fn a_base_is_covered_only_while_its_read_is_on_it() {
        let trace = run(&THIN);
        let first = trace.step(1);
        let start = THIN.starts[0];
        assert_eq!(first.landed, Some(start));
        assert_eq!(first.covered(), THIN.read_len);
        for (index, depth) in first.coverage.iter().enumerate() {
            let inside = (start..start + THIN.read_len).contains(&index);
            assert_eq!(*depth, u32::from(inside), "base {index}");
        }
    }

    #[test]
    fn reads_that_overlap_stack_up() {
        let trace = run(&THIN);
        // Reads two and four start three bases apart, so three bases are twice.
        let step = trace.step(4);
        let doubled: Vec<usize> = (0..THIN.genome)
            .filter(|index| step.coverage[*index] == 2)
            .collect();
        assert_eq!(doubled, vec![6, 7, 8]);
        assert_eq!(step.peak(), 2);
    }

    #[test]
    fn the_question_tick_sees_nothing() {
        let trace = run(&THIN);
        let step = trace.step(0);
        assert_eq!(step.reads, 0);
        assert_eq!(step.covered(), 0);
        assert_eq!(step.gaps(), vec![(0, 36)]);
        assert_eq!(trace.stage(0), Stage::Ask);
        assert_eq!(trace.stage(1), Stage::Land);
        assert_eq!(trace.stage(trace.timeline_len() - 1), Stage::Report);
    }

    #[test]
    fn more_reads_never_uncover_a_base() {
        let trace = run(&DEEP);
        let mut previous = 0;
        for tick in 0..trace.timeline_len() {
            let covered = trace.step(tick).covered();
            assert!(covered >= previous, "tick {tick} lost a base");
            previous = covered;
        }
    }

    #[test]
    fn the_model_sees_more_as_the_run_deepens() {
        assert!(THIN.depth() < DEEP.depth());
        let thin = run(&THIN);
        let deep = run(&DEEP);
        let thin_last = thin.step(thin.timeline_len() - 1);
        let deep_last = deep.step(deep.timeline_len() - 1);
        assert!(deep_last.seen_share() > thin_last.seen_share());
        // The real gap count falls faster than the model's share suggests,
        // because one run is a sample, not an expectation.
        assert!(deep_last.holes() < thin_last.holes());
    }
}
