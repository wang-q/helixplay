//! Hardy-Weinberg: three genotypes, one allele frequency, and the two reasons
//! heterozygotes can come up short.
//!
//! Every population in the first dataset has the same allele frequency, so they
//! all share one expected row `p^2 : 2pq : q^2`. What differs is how many
//! heterozygotes they actually have - and a deficit has two causes that look
//! identical in a genotype table: inbreeding, and pooling two subpopulations that
//! were each in perfect equilibrium on their own. The second dataset runs the
//! same table the other way, with heterozygotes in surplus; its last row is all
//! heterozygotes, which pins the frequency at 0.500, so that row's expectation is
//! its own.

/// The three genotypes, in this order: homozygous first allele, heterozygous,
/// homozygous second.
pub const GENOTYPES: usize = 3;

/// Index of the heterozygous count.
pub const HETERO: usize = 1;

/// One population's genotype table.
pub struct Population {
    /// Name on screen.
    pub zh: &'static str,
    /// Name on screen, English.
    pub en: &'static str,
    /// `AA`, `Aa`, `aa`.
    pub counts: [u32; GENOTYPES],
    /// The two subpopulations it was merged from, when that is the point.
    pub parts: Option<[[u32; GENOTYPES]; 2]>,
}

impl Population {
    /// Individuals counted.
    pub fn individuals(&self) -> u32 {
        self.counts.iter().sum()
    }

    /// Copies of the first allele.
    pub fn alleles_first(&self) -> u32 {
        2 * self.counts[0] + self.counts[1]
    }

    /// Allele copies in total.
    pub fn alleles(&self) -> u32 {
        2 * self.individuals()
    }

    /// Frequency of the first allele, in thousandths.
    pub fn frequency(&self) -> usize {
        thousandths(self.alleles_first() as usize, self.alleles() as usize)
    }

    /// The three counts `p^2 : 2pq : q^2` predicts, rounded to whole people.
    pub fn expected(&self) -> [usize; GENOTYPES] {
        let all = self.alleles() as usize;
        let first = self.alleles_first() as usize;
        let second = all - first;
        let n = self.individuals() as usize;
        [
            round_div(first * first * n, all * all),
            round_div(2 * first * second * n, all * all),
            round_div(second * second * n, all * all),
        ]
    }

    /// How many heterozygotes the allele frequency predicts.
    pub fn expected_hetero(&self) -> usize {
        self.expected()[HETERO]
    }

    /// How far the observed heterozygotes fall short, in thousandths.
    ///
    /// Positive means fewer than expected; negative means more.
    pub fn deficit(&self) -> i32 {
        let want = self.expected_hetero();
        if want == 0 {
            return 0;
        }
        1000 - round_div(self.counts[HETERO] as usize * 1000, want) as i32
    }

    /// The goodness-of-fit statistic, in thousandths.
    pub fn chi_square(&self) -> usize {
        self.counts
            .iter()
            .zip(self.expected())
            .map(|(&seen, want)| {
                let gap = seen as i64 - want as i64;
                round_div_signed(gap * gap * 1000, want as i64)
            })
            .sum::<i64>() as usize
    }

    /// The share of the deficit that the split into subpopulations explains,
    /// in thousandths: `Var(p) / (mean p * mean q)`.
    pub fn between(&self) -> Option<usize> {
        let parts = self.parts?;
        let first = Population {
            zh: "",
            en: "",
            counts: parts[0],
            parts: None,
        };
        let second = Population {
            zh: "",
            en: "",
            counts: parts[1],
            parts: None,
        };
        let one = first.frequency() as i64;
        let two = second.frequency() as i64;
        let mean = (one + two) / 2;
        let variance = ((one - mean).pow(2) + (two - mean).pow(2)) / 2;
        let spread = mean * (1000 - mean);
        if spread == 0 {
            return Some(0);
        }
        Some((variance * 1000 / spread) as usize)
    }
}

/// One dataset: three populations measured against `p^2 : 2pq : q^2`.
pub struct Example {
    /// Stable id, used by `--example`.
    pub id: &'static str,
    /// Name on screen.
    pub zh: &'static str,
    /// Name on screen, English.
    pub en: &'static str,
    /// The question the screen opens with.
    pub question: &'static str,
    /// The question, English.
    pub question_en: &'static str,
    /// The three rows, in the order they are read.
    pub rows: [Population; 3],
}

/// The datasets the screen cycles through.
pub static EXAMPLES: [Example; 2] = [
    Example {
        id: "hwe-merged",
        zh: "同一个频率，三种来历",
        en: "One frequency, three histories",
        question: "杂合子少了四成——是这群人在近交吗？",
        question_en: "Heterozygotes are down by a third: is this population inbred?",
        rows: [
            Population {
                zh: "随机交配",
                en: "random mating",
                counts: [72, 96, 32],
                parts: None,
            },
            Population {
                zh: "近交",
                en: "inbred",
                counts: [96, 48, 56],
                parts: None,
            },
            Population {
                zh: "两个亚群合并",
                en: "two subpopulations",
                counts: [90, 60, 50],
                parts: Some([[81, 18, 1], [9, 42, 49]]),
            },
        ],
    },
    Example {
        id: "hwe-excess",
        zh: "杂合子偏多",
        en: "Too many heterozygotes",
        question: "这一行反过来多出两成半，又是为什么？",
        question_en: "This row runs a quarter the other way: why?",
        rows: [
            Population {
                zh: "随机交配",
                en: "random mating",
                counts: [72, 96, 32],
                parts: None,
            },
            Population {
                zh: "杂合子偏多",
                en: "heterozygote excess",
                counts: [60, 120, 20],
                parts: None,
            },
            Population {
                zh: "全是杂合",
                en: "all heterozygous",
                counts: [0, 200, 0],
                parts: None,
            },
        ],
    },
];

/// What the screen is doing at a given tick.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    /// Asking the question with the three tables on screen.
    Ask,
    /// Working out the row every one of them is measured against.
    Expect,
    /// Reading each row's deficit.
    Deviate,
    /// Breaking the last row into the subpopulations it came from.
    Split,
    /// Reading the two coefficients side by side.
    Report,
}

/// One tick.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    /// The act this tick belongs to.
    pub stage: Stage,
    /// Which row this tick reads, when it reads one.
    pub row: Option<usize>,
    /// Which subpopulation this tick opens, when it opens one.
    pub part: Option<usize>,
}

/// The whole run, replayable tick by tick.
pub struct Trace {
    /// The dataset this run belongs to.
    pub example: &'static Example,
    steps: Vec<Step>,
}

impl Trace {
    /// Ticks to replay.
    pub fn timeline_len(&self) -> usize {
        self.steps.len()
    }

    /// The tick's step.
    pub fn step(&self, tick: usize) -> &Step {
        let end = tick.min(self.steps.len() - 1);
        &self.steps[end]
    }

    /// The act this tick belongs to.
    pub fn stage(&self, tick: usize) -> Stage {
        self.step(tick).stage
    }

    /// How many rows have a deficit by `tick`.
    pub fn rows_read(&self, tick: usize) -> usize {
        match self.stage(tick) {
            Stage::Ask | Stage::Expect => 0,
            Stage::Deviate => self.step(tick).row.map_or(0, |row| row + 1),
            _ => self.example.rows.len(),
        }
    }

    /// How many subpopulations have been opened by `tick`.
    pub fn parts_open(&self, tick: usize) -> usize {
        match self.stage(tick) {
            Stage::Split => self.step(tick).part.map_or(0, |part| part + 1),
            Stage::Report => self.example.rows[2].parts.map_or(0, |parts| parts.len()),
            _ => 0,
        }
    }

    /// Whether the shared expected row exists by `tick`.
    pub fn has_expectation(&self, tick: usize) -> bool {
        !matches!(self.stage(tick), Stage::Ask)
    }

    /// The row the third entry is measured against.
    pub fn reference(&self) -> &Population {
        &self.example.rows[0]
    }

    /// The row that came from pooling two subpopulations, when there is one.
    pub fn merged(&self) -> Option<&Population> {
        self.example.rows.iter().find(|row| row.parts.is_some())
    }
}

/// `part / whole` in thousandths, rounded to nearest.
fn thousandths(part: usize, whole: usize) -> usize {
    round_div(part * 1000, whole)
}

/// `top / bottom`, rounded to nearest.
fn round_div(top: usize, bottom: usize) -> usize {
    if bottom == 0 {
        return 0;
    }
    (top + bottom / 2) / bottom
}

/// The same, for a signed numerator.
fn round_div_signed(top: i64, bottom: i64) -> i64 {
    if bottom == 0 {
        return 0;
    }
    (top + bottom / 2) / bottom
}

/// Builds the whole run for one dataset.
pub fn trace(example: &'static Example) -> Trace {
    let mut steps = vec![Step {
        stage: Stage::Ask,
        row: None,
        part: None,
    }];
    steps.push(Step {
        stage: Stage::Expect,
        row: None,
        part: None,
    });
    for row in 0..example.rows.len() {
        steps.push(Step {
            stage: Stage::Deviate,
            row: Some(row),
            part: None,
        });
    }
    let parts = example.rows[2].parts.map_or(0, |parts| parts.len());
    for part in 0..parts {
        steps.push(Step {
            stage: Stage::Split,
            row: None,
            part: Some(part),
        });
    }
    steps.push(Step {
        stage: Stage::Report,
        row: None,
        part: None,
    });
    Trace { example, steps }
}

/// A count, printed without a decimal point.
pub fn count(value: usize) -> String {
    value.to_string()
}

/// A frequency or a coefficient in thousandths, printed with three decimals.
pub fn fixed(thousandths: i32) -> String {
    let sign = if thousandths < 0 { "-" } else { "" };
    let size = thousandths.unsigned_abs() as usize;
    format!("{sign}{}.{:03}", size / 1000, size % 1000)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn last(trace: &Trace) -> usize {
        trace.timeline_len() - 1
    }

    #[test]
    fn all_three_rows_share_one_allele_frequency() {
        let example = &EXAMPLES[0];
        for row in &example.rows {
            assert_eq!(row.frequency(), 600, "{}", row.en);
            assert_eq!(row.individuals(), 200);
        }
    }

    #[test]
    fn the_expected_row_is_the_same_for_all_of_them() {
        let example = &EXAMPLES[0];
        for row in &example.rows {
            assert_eq!(row.expected_hetero(), 96, "{}", row.en);
        }
    }

    #[test]
    fn the_expected_row_is_a_whole_triplet() {
        assert_eq!(EXAMPLES[0].rows[0].expected(), [72, 96, 32]);
        // Everyone heterozygous puts p at 0.5, so the expectation moves with it.
        assert_eq!(EXAMPLES[1].rows[2].expected(), [50, 100, 50]);
    }

    #[test]
    fn the_deficits_are_the_three_stories() {
        let rows = &EXAMPLES[0].rows;
        assert_eq!(rows[0].deficit(), 0);
        assert_eq!(rows[1].deficit(), 500);
        assert_eq!(rows[2].deficit(), 375);
        assert_eq!(fixed(rows[1].deficit()), "0.500");
        assert_eq!(fixed(rows[2].deficit()), "0.375");
    }

    #[test]
    fn the_merge_explains_its_own_deficit() {
        let merged = &EXAMPLES[0].rows[2];
        assert_eq!(merged.between(), Some(375));
        assert_eq!(merged.between(), Some(merged.deficit() as usize));
    }

    #[test]
    fn the_two_subpopulations_are_each_in_perfect_equilibrium() {
        let parts = EXAMPLES[0].rows[2].parts.unwrap();
        for counts in parts {
            let part = Population {
                zh: "",
                en: "",
                counts,
                parts: None,
            };
            assert_eq!(part.chi_square(), 0, "{counts:?}");
            assert_eq!(part.deficit(), 0, "{counts:?}");
        }
        assert_eq!(parts[0][1], 18);
        assert_eq!(parts[1][1], 42);
    }

    #[test]
    fn the_subpopulations_add_up_to_the_merged_row() {
        let merged = &EXAMPLES[0].rows[2];
        let parts = merged.parts.unwrap();
        for (slot, count) in merged.counts.iter().enumerate() {
            assert_eq!(parts[0][slot] + parts[1][slot], *count);
        }
    }

    #[test]
    fn the_inbred_row_is_far_outside_equilibrium() {
        let rows = &EXAMPLES[0].rows;
        assert_eq!(rows[0].chi_square(), 0);
        assert_eq!(rows[1].chi_square(), 50_000);
        assert_eq!(rows[2].chi_square(), 28_125);
    }

    #[test]
    fn a_negative_deficit_is_a_surplus() {
        let rows = &EXAMPLES[1].rows;
        assert_eq!(rows[1].deficit(), -250);
        assert_eq!(fixed(rows[1].deficit()), "-0.250");
        // Everyone heterozygous: the whole expectation is missing.
        assert_eq!(rows[2].deficit(), -1000);
    }

    #[test]
    fn the_expectation_waits_for_its_tick() {
        let trace = trace(&EXAMPLES[0]);
        assert!(!trace.has_expectation(0));
        assert!(trace.has_expectation(1));
        assert_eq!(trace.rows_read(1), 0);
        assert_eq!(trace.rows_read(2), 1);
        assert_eq!(trace.rows_read(5), 3);
    }

    #[test]
    fn the_split_opens_one_part_at_a_time() {
        let trace = trace(&EXAMPLES[0]);
        assert_eq!(trace.parts_open(4), 0);
        assert_eq!(trace.parts_open(5), 1);
        assert_eq!(trace.parts_open(6), 2);
        let last = last(&trace);
        assert_eq!(trace.parts_open(last), 2);
    }

    #[test]
    fn the_report_does_not_share_a_tick_with_the_last_split() {
        let trace = trace(&EXAMPLES[0]);
        let last = last(&trace);
        assert_eq!(trace.timeline_len(), 8);
        assert_eq!(trace.stage(last), Stage::Report);
        assert_eq!(trace.stage(last - 1), Stage::Split);
        assert_eq!(trace.stage(last - 2), Stage::Split);
        assert_eq!(trace.stage(last - 3), Stage::Deviate);
    }

    #[test]
    fn the_second_dataset_has_nothing_to_split() {
        let trace = trace(&EXAMPLES[1]);
        assert_eq!(trace.timeline_len(), 6);
        assert_eq!(trace.parts_open(last(&trace)), 0);
        assert!(trace.merged().is_none());
    }

    #[test]
    fn a_coefficient_prints_with_three_decimals() {
        assert_eq!(fixed(0), "0.000");
        assert_eq!(fixed(-250), "-0.250");
        assert_eq!(fixed(1000), "1.000");
    }
}
