//! Repeated samples: how much a count wobbles, and why one gene cannot say.
//!
//! A count table invites the Poisson test, and the Poisson test has one
//! assumption baked in: the variance of a count equals its mean. Repeats say
//! otherwise. Three libraries of the same condition differ by far more than
//! counting noise, because individuals, libraries and capture all differ; the
//! negative binomial writes that as `V = m + phi * m^2`, and `sqrt(phi)` is the
//! biological coefficient of variation.
//!
//! The second half is the part people skip. With three replicates a gene has
//! four degrees of freedom, so its own `phi` is almost noise - here it runs
//! from 0.03 to 0.24 on one experiment. Pooling gives
//! `phi = sum(V - m) / sum(m^2)`, which is the same move as `fst`'s tally:
//! numerator and denominator each add up, divided once. Six genes that cannot
//! measure themselves can measure their shared wobble.
//!
//! The punchline is a count, not a decimal: four genes clear 1.96 under
//! Poisson, and none of them do once the pooled `phi` is in the standard error.

/// Libraries per condition.
pub const REPLICATES: usize = 3;

/// The two-sided 5% line, in standard errors.
pub const LINE: f64 = 1.96;

/// One gene: the same condition measured three times, twice over.
#[derive(Clone, Copy, Debug)]
pub struct Gene {
    /// Label on the row.
    pub name: &'static str,
    /// Counts in the first condition.
    pub a: [u32; REPLICATES],
    /// Counts in the second condition.
    pub b: [u32; REPLICATES],
}

impl Gene {
    /// A row of six counts.
    pub const fn new(
        name: &'static str,
        a: [u32; REPLICATES],
        b: [u32; REPLICATES],
    ) -> Self {
        Self { name, a, b }
    }

    /// Mean of the first condition.
    pub fn mean_a(&self) -> f64 {
        mean(&self.a)
    }

    /// Mean of the second condition.
    pub fn mean_b(&self) -> f64 {
        mean(&self.b)
    }

    /// Mean of the two conditions pooled: half their average.
    pub fn mean(&self) -> f64 {
        (self.mean_a() + self.mean_b()) / 2.0
    }

    /// Sample variance of the first condition.
    pub fn variance_a(&self) -> f64 {
        variance(&self.a)
    }

    /// Sample variance of the second condition.
    pub fn variance_b(&self) -> f64 {
        variance(&self.b)
    }

    /// Mean of the two variances.
    pub fn variance(&self) -> f64 {
        (self.variance_a() + self.variance_b()) / 2.0
    }

    /// What the variance holds over the mean: `V - m`, the part Poisson does
    /// not predict. Never negative on these datasets.
    pub fn excess(&self) -> f64 {
        self.variance() - self.mean()
    }

    /// The denominator this gene contributes: `m^2`.
    pub fn square(&self) -> f64 {
        self.mean() * self.mean()
    }

    /// This gene's own dispersion, `(V - m) / m^2`. On four degrees of freedom
    /// it is a number with a huge error bar, which is the reason for pooling.
    pub fn own_phi(&self) -> f64 {
        let square = self.square();
        if square > 0.0 {
            self.excess() / square
        } else {
            0.0
        }
    }

    /// How far apart the two conditions sit.
    pub fn gap(&self) -> f64 {
        (self.mean_a() - self.mean_b()).abs()
    }

    /// Standard error of that gap if the counts were Poisson.
    pub fn error_poisson(&self) -> f64 {
        ((self.mean_a() + self.mean_b()) / REPLICATES as f64).sqrt()
    }

    /// Standard error of the gap once the variance is `m + phi * m^2`.
    pub fn error_pooled(&self, phi: f64) -> f64 {
        let a = self.mean_a();
        let b = self.mean_b();
        let spread = a + phi * a * a + b + phi * b * b;
        (spread / REPLICATES as f64).sqrt()
    }

    /// The gap in Poisson standard errors.
    pub fn z_poisson(&self) -> f64 {
        ratio(self.gap(), self.error_poisson())
    }

    /// The same gap in the standard errors the repeats actually show.
    pub fn z_pooled(&self, phi: f64) -> f64 {
        ratio(self.gap(), self.error_pooled(phi))
    }
}

/// Mean of a handful of counts.
fn mean(counts: &[u32]) -> f64 {
    let total: u32 = counts.iter().sum();
    f64::from(total) / counts.len() as f64
}

/// Sample variance, `n - 1` in the denominator.
fn variance(counts: &[u32]) -> f64 {
    let centre = mean(counts);
    let squares: f64 = counts
        .iter()
        .map(|count| {
            let offset = f64::from(*count) - centre;
            offset * offset
        })
        .sum();
    squares / (counts.len() - 1) as f64
}

/// `top / bottom`, or zero when the bottom is zero.
fn ratio(top: f64, bottom: f64) -> f64 {
    if bottom > 0.0 { top / bottom } else { 0.0 }
}

/// One dataset: a handful of genes, each condition measured three times.
pub struct Example {
    /// Stable id used by `--example`.
    pub id: &'static str,
    /// Name in the drawer.
    pub zh: &'static str,
    /// Name in the drawer, English.
    pub en: &'static str,
    /// The question the first tick asks.
    pub question: &'static str,
    /// The same question in English.
    pub question_en: &'static str,
    /// Rows, in the order they are measured.
    pub genes: &'static [Gene],
}

/// Counts written as symmetric triples, so a row's variance is the square of
/// its spread: six genes whose repeats wobble far more than counting allows.
static REPEATS: Example = Example {
    id: "dispersion-repeats",
    zh: "六个基因，各三个重复",
    en: "six genes, three replicates",
    question: "同一个条件做三遍，差 10 次还算不算数？",
    question_en: "the same condition run three times: is a gap of 10 still a gap?",
    genes: &[
        Gene::new("G1", [4, 10, 16], [10, 20, 30]),
        Gene::new("G2", [6, 9, 12], [6, 9, 12]),
        Gene::new("G3", [16, 24, 32], [30, 48, 66]),
        Gene::new("G4", [18, 30, 42], [36, 60, 84]),
        Gene::new("G5", [8, 12, 16], [4, 12, 20]),
        Gene::new("G6", [30, 50, 70], [60, 100, 140]),
    ],
};

/// Every gene exactly Poisson (`V = m`), so the two error bars coincide: what
/// the screen looks like when the pooled `phi` is zero.
static POISSON: Example = Example {
    id: "dispersion-poisson",
    zh: "四个基因，恰好 Poisson",
    en: "four genes, exactly Poisson",
    question: "如果重复真的只差在计数上，两个办法会分开吗？",
    question_en: "if the repeats differed only by counting, would the two methods part?",
    genes: &[
        Gene::new("G1", [2, 4, 6], [6, 9, 12]),
        Gene::new("G2", [6, 9, 12], [12, 16, 20]),
        Gene::new("G3", [12, 16, 20], [20, 25, 30]),
        Gene::new("G4", [20, 25, 30], [30, 36, 42]),
    ],
};

/// Every dataset, in the order `E` cycles them.
pub static EXAMPLES: [&Example; 2] = [&REPEATS, &POISSON];

/// Where the walk is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The question, before any gene has been measured.
    Ask,
    /// One gene per tick: both means and the variance.
    Measure,
    /// One gene per tick: its gap against the pooled spread.
    Shrink,
    /// What the two error bars did to the verdicts.
    Report,
}

/// What the screen shows at one tick.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    /// Which part of the run this is.
    pub stage: Stage,
    /// Gene under the cursor, if any.
    pub gene: Option<usize>,
    /// Genes already measured.
    pub measured: usize,
    /// Genes already re-scored against the pooled spread.
    pub shrunk: usize,
    /// Running `sum(V - m)`.
    pub excess: f64,
    /// Running `sum(m^2)`.
    pub square: f64,
}

/// Every tick of one run, and what the tallies come to.
pub struct Trace {
    /// The dataset being walked.
    pub example: &'static Example,
    steps: Vec<Step>,
}

impl Trace {
    /// Number of replayable states: the question, one tick per gene per pass,
    /// and the report.
    pub fn timeline_len(&self) -> usize {
        self.steps.len()
    }

    /// How many genes there are.
    pub fn count(&self) -> usize {
        self.example.genes.len()
    }

    /// The state at `tick`.
    pub fn step(&self, tick: usize) -> &Step {
        &self.steps[tick.min(self.steps.len() - 1)]
    }

    /// Which part of the run `tick` belongs to.
    pub fn stage(&self, tick: usize) -> Stage {
        self.step(tick).stage
    }

    /// One gene of the dataset.
    pub fn gene(&self, index: usize) -> &Gene {
        &self.example.genes[index]
    }

    /// The pooled dispersion: `sum(V - m) / sum(m^2)`. Zero until every gene
    /// has been measured, and zero for a dataset that is exactly Poisson.
    pub fn phi(&self) -> f64 {
        let last = self.step(self.steps.len() - 1);
        ratio(last.excess, last.square)
    }

    /// The pooled dispersion in thousandths, the integer the screen prints.
    pub fn phi_thousandths(&self) -> i32 {
        thousandths(self.phi())
    }

    /// The biological coefficient of variation, `sqrt(phi)`.
    pub fn bcv(&self) -> f64 {
        self.phi().sqrt()
    }

    /// How many genes clear [`LINE`] under Poisson.
    pub fn passing_poisson(&self) -> usize {
        self.example
            .genes
            .iter()
            .filter(|gene| gene.z_poisson() >= LINE)
            .count()
    }

    /// How many clear it once the repeats are believed.
    pub fn passing_pooled(&self) -> usize {
        let phi = self.phi();
        self.example
            .genes
            .iter()
            .filter(|gene| gene.z_pooled(phi) >= LINE)
            .count()
    }
}

/// Walks one dataset and keeps every state.
pub fn trace(example: &'static Example) -> Trace {
    let count = example.genes.len();
    let mut steps = Vec::with_capacity(2 * count + 2);
    let mut acc = Step {
        stage: Stage::Ask,
        gene: None,
        measured: 0,
        shrunk: 0,
        excess: 0.0,
        square: 0.0,
    };
    steps.push(acc);
    // First pass: what each gene's repeats say about its own variance.
    for (index, gene) in example.genes.iter().enumerate() {
        acc.stage = Stage::Measure;
        acc.gene = Some(index);
        acc.measured = index + 1;
        acc.excess += gene.excess();
        acc.square += gene.square();
        steps.push(acc);
    }
    // Second pass: the same genes, now read against the pooled spread. It has
    // to be a second pass - the pooled value needs every gene in it.
    for index in 0..count {
        acc.stage = Stage::Shrink;
        acc.gene = Some(index);
        acc.shrunk = index + 1;
        steps.push(acc);
    }
    acc.stage = Stage::Report;
    acc.gene = None;
    steps.push(acc);
    Trace { example, steps }
}

/// A fraction in thousandths, rounded.
pub fn thousandths(value: f64) -> i32 {
    (value * 1000.0).round() as i32
}

/// Thousandths back to a string with three decimals: `157` -> `0.157`.
pub fn fixed(value: i32) -> String {
    let sign = if value < 0 { "-" } else { "" };
    let size = value.abs();
    format!("{sign}{}.{:03}", size / 1000, size % 1000)
}

/// Whole numbers without a decimal point, everything else to two decimals
/// with trailing zeros dropped.
pub fn show(value: f64) -> String {
    if (value - value.round()).abs() < 1e-9 {
        return format!("{value:.0}");
    }
    let text = format!("{value:.2}");
    match text.strip_suffix('0') {
        Some(rest) => rest.to_owned(),
        None => text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_symmetric_triple_has_the_spread_for_its_variance() {
        let gene = Gene::new("G", [4, 10, 16], [10, 20, 30]);
        assert!((gene.mean_a() - 10.0).abs() < 1e-12);
        assert!((gene.variance_a() - 36.0).abs() < 1e-12);
        assert!((gene.mean_b() - 20.0).abs() < 1e-12);
        assert!((gene.variance_b() - 100.0).abs() < 1e-12);
        assert!((gene.mean() - 15.0).abs() < 1e-12);
        assert!((gene.variance() - 68.0).abs() < 1e-12);
        assert!((gene.excess() - 53.0).abs() < 1e-12);
        assert!((gene.gap() - 10.0).abs() < 1e-12);
    }

    #[test]
    fn every_gene_wobbles_at_least_as_much_as_poisson() {
        // The whole premise of the screen: if this failed, `phi` would be
        // negative and the pooled model would be the wrong one.
        for example in EXAMPLES {
            for gene in example.genes {
                assert!(
                    gene.variance() >= gene.mean() - 1e-12,
                    "{}: {} < {}",
                    gene.name,
                    gene.variance(),
                    gene.mean()
                );
            }
        }
    }

    #[test]
    fn the_tallies_come_to_the_printed_numbers() {
        let trace = trace(EXAMPLES[0]);
        let last = trace.step(trace.timeline_len() - 1);
        assert!((last.excess - 1479.0).abs() < 1e-9, "{}", last.excess);
        assert!((last.square - 9396.0).abs() < 1e-9, "{}", last.square);
        assert_eq!(trace.phi_thousandths(), 157);
        assert!((trace.bcv() - 0.397).abs() < 0.001);
        assert_eq!(fixed(trace.phi_thousandths()), "0.157");
    }

    #[test]
    fn the_two_error_bars_disagree_on_the_first_gene() {
        let trace = trace(EXAMPLES[0]);
        let gene = trace.gene(0);
        assert!((gene.z_poisson() - 3.162).abs() < 0.001);
        assert!((gene.z_pooled(trace.phi()) - 1.661).abs() < 0.001);
        assert!(gene.z_poisson() >= LINE);
        assert!(gene.z_pooled(trace.phi()) < LINE);
    }

    #[test]
    fn poisson_convicts_four_and_the_repeats_convict_none() {
        let trace = trace(EXAMPLES[0]);
        assert_eq!(trace.passing_poisson(), 4);
        assert_eq!(trace.passing_pooled(), 0);
    }

    #[test]
    fn a_poisson_dataset_leaves_the_two_methods_agreeing() {
        let trace = trace(EXAMPLES[1]);
        assert_eq!(trace.phi_thousandths(), 0);
        for gene in trace.example.genes {
            assert!((gene.z_poisson() - gene.z_pooled(0.0)).abs() < 1e-12);
        }
        assert_eq!(trace.passing_poisson(), trace.passing_pooled());
    }

    #[test]
    fn the_timeline_is_each_gene_twice_and_a_report() {
        let trace = trace(EXAMPLES[0]);
        assert_eq!(trace.timeline_len(), 6 * 2 + 2);
        assert_eq!(trace.stage(0), Stage::Ask);
        assert_eq!(trace.stage(1), Stage::Measure);
        assert_eq!(trace.stage(6), Stage::Measure);
        assert_eq!(trace.stage(7), Stage::Shrink);
        assert_eq!(trace.stage(12), Stage::Shrink);
        assert_eq!(trace.stage(13), Stage::Report);
        assert_eq!(trace.step(0).gene, None);
        assert_eq!(trace.step(6).measured, 6);
        assert_eq!(trace.step(7).shrunk, 1);
        assert_eq!(trace.step(13).gene, None);
    }

    #[test]
    fn the_first_pass_only_ever_adds() {
        let trace = trace(EXAMPLES[0]);
        for tick in 2..=6 {
            assert!(trace.step(tick).excess >= trace.step(tick - 1).excess);
            assert!(trace.step(tick).square >= trace.step(tick - 1).square);
        }
        // The second pass keeps the tallies and changes nothing in them.
        for tick in 7..trace.timeline_len() {
            assert_eq!(trace.step(tick).excess, trace.step(6).excess);
            assert_eq!(trace.step(tick).square, trace.step(6).square);
        }
    }

    #[test]
    fn a_gene_with_the_same_counts_twice_has_nothing_to_report() {
        let gene = Gene::new("G", [6, 9, 12], [6, 9, 12]);
        assert_eq!(gene.gap(), 0.0);
        assert_eq!(gene.z_poisson(), 0.0);
        assert_eq!(gene.z_pooled(0.157), 0.0);
    }

    #[test]
    fn the_own_dispersions_are_all_over_the_place() {
        // Why they have to be pooled: the spread of the six estimates.
        let trace = trace(EXAMPLES[0]);
        let smallest = trace
            .example
            .genes
            .iter()
            .map(Gene::own_phi)
            .fold(f64::INFINITY, f64::min);
        let largest = trace
            .example
            .genes
            .iter()
            .map(Gene::own_phi)
            .fold(f64::NEG_INFINITY, f64::max);
        assert!(smallest < 0.005, "{smallest}");
        assert!(largest > 0.20, "{largest}");
    }

    #[test]
    fn thousandths_round_trip() {
        assert_eq!(thousandths(0.1574), 157);
        assert_eq!(fixed(157), "0.157");
        assert_eq!(fixed(0), "0.000");
        assert_eq!(fixed(1000), "1.000");
        assert_eq!(show(0.40), "0.4");
        assert_eq!(show(3.162), "3.16");
        assert_eq!(show(15.0), "15");
        assert_eq!(show(12.5), "12.5");
    }
}
