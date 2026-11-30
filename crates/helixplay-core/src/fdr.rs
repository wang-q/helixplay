//! Multiple testing: twenty p-values, and the question of what to report.
//!
//! One test at five percent is a promise about that one test. Twenty of them
//! are a different question: at five percent a batch of twenty is expected to
//! hand you one false hit even when nothing happened, and a study that reports
//! every gene under 0.05 reports whatever chance offered. Benjamini & Hochberg
//! (1995) swapped "how often may I be wrong" for "what share of my list may be
//! wrong": sort the tests, draw a line that rises with the rank, and keep the
//! first `k` tests up to the last rank that sits under it. The line starts at
//! the Bonferroni cutoff and ends at alpha, so the two flat rules are its two
//! ends — the part in between is the space you earn by reporting more.

/// The per-test error rate every paper quotes.
pub const ALPHA: f64 = 0.05;

/// One test: a gene, its p-value, and whether something really happened.
///
/// `real` is ground truth. It exists because the two examples are made up, and
/// without it neither rule could be checked: the screen can say "two of these
/// ten are false" only because the data was written down, not measured.
#[derive(Clone, Copy, Debug)]
pub struct Test {
    /// Identifier shown in the row, e.g. `G07`.
    pub id: &'static str,
    /// The p-value this test came back with.
    pub p: f64,
    /// Ground truth: the gene really did change. Hidden until the report.
    pub real: bool,
}

/// One batch of tests, in the order they were measured.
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
    /// Every test, in measurement order.
    pub tests: &'static [Test],
}

impl Example {
    /// How many tests the batch holds.
    pub fn count(&self) -> usize {
        self.tests.len()
    }

    /// How many of them really changed; the truth, not the answer.
    pub fn real(&self) -> usize {
        self.tests.iter().filter(|test| test.real).count()
    }
}

/// What the replay is doing at one tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The batch as measured: twenty rows, no order, no decision.
    Ask,
    /// The same rows by p-value, smallest first.
    Sort,
    /// One rank under the line.
    Walk,
    /// Every rank tried: the three lists.
    Report,
}

/// The state of the walk after some number of ranks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    /// Ranks examined so far; zero before the walk starts.
    pub examined: usize,
    /// The line at this rank, `k * alpha / m`; zero when no rank is under it.
    pub cutoff: f64,
    /// Whether the rank under examination sits under its line.
    pub passes: bool,
    /// Largest rank that passed so far; zero means nothing is kept.
    pub best: usize,
}

/// The three rules the screen compares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// Report everything under `alpha`, one test at a time.
    Plain,
    /// Report everything under `alpha / m`: no false hit at all.
    Bonferroni,
    /// Report the prefix that ends under the rising line.
    Benjamini,
}

/// What one rule reports, and what that costs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Verdict {
    /// Rows on the list.
    pub kept: usize,
    /// Rows on the list where nothing really happened.
    pub false_discoveries: usize,
    /// Real changes the list leaves out.
    pub missed: usize,
}

/// Every state of one batch, from the measurement sheet to the three lists.
pub struct Trace {
    /// The batch being replayed.
    pub example: &'static Example,
    /// Indices into `example.tests`, ascending by p-value.
    pub ranked: Vec<usize>,
    steps: Vec<Step>,
}

impl Trace {
    /// How many tests the batch holds.
    pub fn count(&self) -> usize {
        self.example.tests.len()
    }

    /// Number of replayable states: a question, the sort, one rank per tick,
    /// and the report.
    pub fn timeline_len(&self) -> usize {
        self.count() + 3
    }

    /// State at `tick`, clamped to the last one.
    pub fn step(&self, tick: usize) -> &Step {
        &self.steps[tick.min(self.steps.len() - 1)]
    }

    /// What the replay is doing at `tick`.
    pub fn stage(&self, tick: usize) -> Stage {
        if tick == 0 {
            Stage::Ask
        } else if tick == 1 {
            Stage::Sort
        } else if tick > self.count() + 1 {
            Stage::Report
        } else {
            Stage::Walk
        }
    }

    /// The test at `rank`, counting from one in the sorted list.
    pub fn test_at(&self, rank: usize) -> &Test {
        &self.example.tests[self.ranked[rank - 1]]
    }

    /// Its p-value.
    pub fn p_at(&self, rank: usize) -> f64 {
        self.test_at(rank).p
    }

    /// The line at `rank`: alpha times the rank over the size of the batch.
    pub fn cutoff_at(&self, rank: usize) -> f64 {
        ALPHA * rank as f64 / self.count() as f64
    }

    /// The flat cutoff Bonferroni uses.
    pub fn bonferroni(&self) -> f64 {
        ALPHA / self.count() as f64
    }

    /// Ranks kept once the walk is over.
    pub fn best(&self) -> usize {
        self.steps.last().expect("a trace has steps").best
    }

    /// What one rule reports, counted against the truth.
    pub fn verdict(&self, rule: Rule) -> Verdict {
        let mut verdict = Verdict {
            kept: 0,
            false_discoveries: 0,
            missed: 0,
        };
        for (position, index) in self.ranked.iter().enumerate() {
            let test = &self.example.tests[*index];
            let inside = match rule {
                Rule::Plain => test.p <= ALPHA,
                Rule::Bonferroni => test.p <= self.bonferroni(),
                Rule::Benjamini => position < self.best(),
            };
            if inside {
                verdict.kept += 1;
                if !test.real {
                    verdict.false_discoveries += 1;
                }
            } else if test.real {
                verdict.missed += 1;
            }
        }
        verdict
    }
}

/// Runs one batch, tick by tick.
pub fn trace(example: &'static Example) -> Trace {
    let count = example.tests.len();
    let mut ranked: Vec<usize> = (0..count).collect();
    ranked.sort_by(|a, b| {
        let left = example.tests[*a].p;
        let right = example.tests[*b].p;
        left.partial_cmp(&right)
            .expect("a p-value is a number")
            .then(a.cmp(b))
    });

    let quiet = Step {
        examined: 0,
        cutoff: 0.0,
        passes: false,
        best: 0,
    };
    let mut steps = vec![quiet, quiet];
    let mut best = 0;
    for rank in 1..=count {
        let cutoff = ALPHA * rank as f64 / count as f64;
        let passes = example.tests[ranked[rank - 1]].p <= cutoff;
        if passes {
            best = rank;
        }
        steps.push(Step {
            examined: rank,
            cutoff,
            passes,
            best,
        });
    }
    let last = *steps.last().expect("one step per rank");
    steps.push(last);
    Trace {
        example,
        ranked,
        steps,
    }
}

/// A p-value at the width the rows print it: four places, no trailing zeros.
///
/// Below `0.0001` four places would print `0`, which reads as "no test at all"
/// rather than "an overwhelming one", so those switch to exponent form.
pub fn show_p(p: f64) -> String {
    if p < 0.0001 {
        return format!("{p:.0e}");
    }
    let text = format!("{p:.4}");
    let trimmed = text.trim_end_matches('0').trim_end_matches('.');
    if trimmed.is_empty() {
        "0".to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// Twenty tests where eight genes really changed.
///
/// The p-values are written out rather than drawn from a distribution, so a
/// reader can sort the rows by hand and check every line. The two nulls that
/// slip under 0.05 sit at ranks seven and nine, which is where the plain rule
/// picks up its false hits.
pub const PANEL: Example = Example {
    id: "fdr-panel",
    zh: "八个真变",
    en: "eight real",
    question: "二十个基因各查一次——报告单上该写几个？",
    question_en: "Twenty genes, one test each - how many belong on the list?",
    tests: &[
        Test {
            id: "G01",
            p: 0.0002,
            real: true,
        },
        Test {
            id: "G02",
            p: 0.42,
            real: false,
        },
        Test {
            id: "G03",
            p: 0.0011,
            real: true,
        },
        Test {
            id: "G04",
            p: 0.062,
            real: false,
        },
        Test {
            id: "G05",
            p: 0.003,
            real: true,
        },
        Test {
            id: "G06",
            p: 0.91,
            real: false,
        },
        Test {
            id: "G07",
            p: 0.008,
            real: true,
        },
        Test {
            id: "G08",
            p: 0.17,
            real: false,
        },
        Test {
            id: "G09",
            p: 0.0042,
            real: true,
        },
        Test {
            id: "G10",
            p: 0.019,
            real: false,
        },
        Test {
            id: "G11",
            p: 0.013,
            real: true,
        },
        Test {
            id: "G12",
            p: 0.55,
            real: false,
        },
        Test {
            id: "G13",
            p: 0.026,
            real: true,
        },
        Test {
            id: "G14",
            p: 0.11,
            real: false,
        },
        Test {
            id: "G15",
            p: 0.038,
            real: false,
        },
        Test {
            id: "G16",
            p: 0.79,
            real: false,
        },
        Test {
            id: "G17",
            p: 0.044,
            real: true,
        },
        Test {
            id: "G18",
            p: 0.23,
            real: false,
        },
        Test {
            id: "G19",
            p: 0.67,
            real: false,
        },
        Test {
            id: "G20",
            p: 0.31,
            real: false,
        },
    ],
};

/// The same twenty rows with nothing behind any of them.
///
/// A batch of nulls still hands the plain rule one hit — that is what five
/// percent means — and the rising line, which asks how many the batch can
/// afford, keeps none.
pub const NULL: Example = Example {
    id: "fdr-null",
    zh: "什么都没发生",
    en: "nothing happened",
    question: "这一次一个基因都没变——报告单上会剩下什么？",
    question_en: "Nothing changed this time - what is left on the list?",
    tests: &[
        Test {
            id: "G01",
            p: 0.031,
            real: false,
        },
        Test {
            id: "G02",
            p: 0.51,
            real: false,
        },
        Test {
            id: "G03",
            p: 0.074,
            real: false,
        },
        Test {
            id: "G04",
            p: 0.88,
            real: false,
        },
        Test {
            id: "G05",
            p: 0.11,
            real: false,
        },
        Test {
            id: "G06",
            p: 0.29,
            real: false,
        },
        Test {
            id: "G07",
            p: 0.62,
            real: false,
        },
        Test {
            id: "G08",
            p: 0.15,
            real: false,
        },
        Test {
            id: "G09",
            p: 0.97,
            real: false,
        },
        Test {
            id: "G10",
            p: 0.39,
            real: false,
        },
        Test {
            id: "G11",
            p: 0.19,
            real: false,
        },
        Test {
            id: "G12",
            p: 0.73,
            real: false,
        },
        Test {
            id: "G13",
            p: 0.45,
            real: false,
        },
        Test {
            id: "G14",
            p: 0.24,
            real: false,
        },
        Test {
            id: "G15",
            p: 0.83,
            real: false,
        },
        Test {
            id: "G16",
            p: 0.57,
            real: false,
        },
        Test {
            id: "G17",
            p: 0.34,
            real: false,
        },
        Test {
            id: "G18",
            p: 0.68,
            real: false,
        },
        Test {
            id: "G19",
            p: 0.93,
            real: false,
        },
        Test {
            id: "G20",
            p: 0.78,
            real: false,
        },
    ],
};

/// Both batches, in the order `E` cycles through them.
pub static EXAMPLES: &[&Example] = &[&PANEL, &NULL];

#[cfg(test)]
mod tests {
    use super::*;

    fn run(example: &'static Example) -> Trace {
        trace(example)
    }

    #[test]
    fn the_timeline_is_a_question_a_sort_a_walk_and_a_report() {
        for example in EXAMPLES {
            let count = example.count();
            assert_eq!(run(example).timeline_len(), count + 3);
        }
    }

    #[test]
    fn the_stages_change_where_the_ticks_say() {
        let trace = run(&PANEL);
        assert_eq!(trace.stage(0), Stage::Ask);
        assert_eq!(trace.stage(1), Stage::Sort);
        assert_eq!(trace.stage(2), Stage::Walk);
        assert_eq!(trace.stage(PANEL.count() + 1), Stage::Walk);
        assert_eq!(trace.stage(PANEL.count() + 2), Stage::Report);
    }

    #[test]
    fn the_batch_is_sorted_once_and_stays_sorted() {
        for example in EXAMPLES {
            let trace = run(example);
            assert_eq!(trace.ranked.len(), example.count());
            for pair in trace.ranked.windows(2) {
                assert!(
                    example.tests[pair[0]].p <= example.tests[pair[1]].p,
                    "{}: {} comes before {}",
                    example.id,
                    example.tests[pair[0]].p,
                    example.tests[pair[1]].p
                );
            }
            let mut seen = trace.ranked.clone();
            seen.sort_unstable();
            seen.dedup();
            assert_eq!(
                seen.len(),
                example.count(),
                "{}: a row appears twice",
                example.id
            );
        }
    }

    #[test]
    fn the_line_rises_from_bonferroni_to_alpha() {
        let trace = run(&PANEL);
        assert!((trace.cutoff_at(1) - trace.bonferroni()).abs() < 1e-12);
        assert!((trace.cutoff_at(trace.count()) - ALPHA).abs() < 1e-12);
        for rank in 2..=trace.count() {
            assert!(trace.cutoff_at(rank) > trace.cutoff_at(rank - 1));
        }
    }

    #[test]
    fn the_walk_keeps_the_last_rank_under_the_line() {
        let trace = run(&PANEL);
        // Six rows pass, all of them in a row, and the seventh is over.
        for rank in 1..=6 {
            assert!(trace.p_at(rank) <= trace.cutoff_at(rank), "rank {rank}");
        }
        for rank in 7..=trace.count() {
            assert!(trace.p_at(rank) > trace.cutoff_at(rank), "rank {rank}");
        }
        assert_eq!(trace.best(), 6);
        // The step at rank seven remembers the six it has.
        assert_eq!(trace.step(2 + 6).best, 6);
        assert!(!trace.step(2 + 6).passes);
        assert!(trace.step(2 + 5).passes);
    }

    #[test]
    fn the_plain_rule_buys_hits_with_false_ones() {
        let trace = run(&PANEL);
        let verdict = trace.verdict(Rule::Plain);
        assert_eq!(verdict.kept, 10);
        assert_eq!(verdict.false_discoveries, 2);
        assert_eq!(verdict.missed, 0);
    }

    #[test]
    fn the_flat_cutoff_keeps_two_and_loses_six() {
        let trace = run(&PANEL);
        let verdict = trace.verdict(Rule::Bonferroni);
        assert_eq!(verdict.kept, 2);
        assert_eq!(verdict.false_discoveries, 0);
        assert_eq!(verdict.missed, 6);
    }

    #[test]
    fn the_rising_line_keeps_six_real_ones() {
        let trace = run(&PANEL);
        let verdict = trace.verdict(Rule::Benjamini);
        assert_eq!(verdict.kept, 6);
        assert_eq!(verdict.false_discoveries, 0);
        assert_eq!(verdict.missed, 2);
        // Every row it keeps is one that really changed.
        for rank in 1..=trace.best() {
            assert!(trace.test_at(rank).real, "rank {rank} is not real");
        }
    }

    #[test]
    fn a_batch_of_nulls_reports_nothing() {
        let trace = run(&NULL);
        assert_eq!(NULL.real(), 0);
        let plain = trace.verdict(Rule::Plain);
        assert_eq!(plain.kept, 1);
        assert_eq!(plain.false_discoveries, 1);
        assert_eq!(trace.verdict(Rule::Bonferroni).kept, 0);
        assert_eq!(trace.verdict(Rule::Benjamini).kept, 0);
        assert_eq!(trace.best(), 0);
    }

    #[test]
    fn a_kept_row_is_never_a_false_one_here() {
        // Both examples are written so that the rising line is clean; if a
        // future batch is not, this test is the one to change, deliberately.
        for example in EXAMPLES {
            let verdict = run(example).verdict(Rule::Benjamini);
            assert_eq!(verdict.false_discoveries, 0, "{}", example.id);
        }
    }

    #[test]
    fn the_walk_never_loses_a_rank() {
        for example in EXAMPLES {
            let trace = run(example);
            let mut previous = 0;
            for tick in 2..=example.count() + 1 {
                let step = trace.step(tick);
                assert!(step.best >= previous, "{}: tick {tick}", example.id);
                previous = step.best;
            }
        }
    }

    #[test]
    fn every_p_value_is_a_number_between_zero_and_one() {
        for example in EXAMPLES {
            for test in example.tests {
                assert!(test.p > 0.0 && test.p < 1.0, "{}: {}", test.id, test.p);
            }
        }
    }

    #[test]
    fn p_values_print_at_four_places_without_padding() {
        assert_eq!(show_p(0.0002), "0.0002");
        assert_eq!(show_p(0.003), "0.003");
        assert_eq!(show_p(0.91), "0.91");
        // Four places would round this to zero, which is the opposite of the
        // truth: it is the smallest number in the batch.
        assert_eq!(show_p(0.00002), "2e-5");
    }
}
