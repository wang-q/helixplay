//! Population differentiation: one species split into two samples, twelve loci
//! each, and the share of the diversity that the split accounts for.
//!
//! Nei's `Gst` is `(Ht - Hs) / Ht`. `Ht` is the heterozygosity of the two
//! samples pooled; `Hs` is the mean of the two taken separately. The numerator
//! is therefore the diversity that only exists *because* the samples are apart,
//! and the ratio is the part of the total that the split explains. It is not
//! the frequency difference: samples sitting at 0.8 and 0.4 differ by 0.4 and
//! still keep most of their diversity inside, so the ratio is 0.17.
//!
//! Nor is the ceiling one. With two samples it is `(1 - Hs) / (1 + Hs)`
//! (Hedrick 2005), which is 0.43 when `Hs` is 0.40. Wright's bands call 0.05
//! to 0.15 "moderate" and 0.15 to 0.25 "great", but they are written on a scale
//! that runs to one: against its own ceiling 0.14 is already a third of the way
//! up, and at a lower `Hs` the same ratio would be a larger share of a smaller
//! ceiling. That gap between the two readings is what the screen is for, so the
//! totals carry both numbers.

/// Alleles each sample contributes at every locus.
pub const SAMPLE: u8 = 10;

/// One locus: how many of the sampled alleles are the reference one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Locus {
    /// Reference alleles in the first sample, out of [`SAMPLE`].
    pub first: u8,
    /// Reference alleles in the second sample, out of [`SAMPLE`].
    pub second: u8,
}

impl Locus {
    /// A locus holding `first` and `second` copies of the reference allele.
    pub const fn new(first: u8, second: u8) -> Self {
        Self { first, second }
    }

    /// Frequency of the reference allele in the first sample.
    pub fn p1(&self) -> f64 {
        f64::from(self.first) / f64::from(SAMPLE)
    }

    /// Frequency of the reference allele in the second sample.
    pub fn p2(&self) -> f64 {
        f64::from(self.second) / f64::from(SAMPLE)
    }

    /// Expected heterozygosity of one sample: `2p(1 - p)`.
    pub fn heterozygosity(p: f64) -> f64 {
        2.0 * p * (1.0 - p)
    }

    /// Mean heterozygosity of the two samples taken separately (`Hs`).
    pub fn within(&self) -> f64 {
        (Self::heterozygosity(self.p1()) + Self::heterozygosity(self.p2())) / 2.0
    }

    /// Heterozygosity of the two samples pooled (`Ht`).
    pub fn pooled(&self) -> f64 {
        Self::heterozygosity((self.p1() + self.p2()) / 2.0)
    }

    /// Diversity the split accounts for: `Ht - Hs`.
    pub fn between(&self) -> f64 {
        self.pooled() - self.within()
    }

    /// This locus's own `(Ht - Hs) / Ht`, `None` when both samples are fixed
    /// for the same allele and there is no diversity to divide by.
    pub fn ratio(&self) -> Option<f64> {
        let pooled = self.pooled();
        if pooled <= 0.0 {
            None
        } else {
            Some(self.between() / pooled)
        }
    }

    /// Distance between the two frequencies: what counting alone would report.
    pub fn gap(&self) -> f64 {
        (self.p1() - self.p2()).abs()
    }
}

/// One dataset: twelve loci scored in two samples of one species.
pub struct Example {
    /// Stable id used by `--example` and the gallery.
    pub id: &'static str,
    /// Name in the drawer.
    pub zh: &'static str,
    /// Name in the drawer, English.
    pub en: &'static str,
    /// The question the first tick asks.
    pub question: &'static str,
    /// The same question in English.
    pub question_en: &'static str,
    /// One entry per locus, in the order they are read.
    pub loci: &'static [Locus],
}

impl Example {
    /// How many loci the walk has to visit.
    pub fn len(&self) -> usize {
        self.loci.len()
    }

    /// Whether the dataset is empty. Never is; `len` needs the pair.
    pub fn is_empty(&self) -> bool {
        self.loci.is_empty()
    }
}

/// The two samples keep most of their diversity inside, and the ratio says so.
static GENE_FLOW: Example = Example {
    id: "fst-gene-flow",
    zh: "两个采样点，十二个位点",
    en: "two samples, twelve loci",
    question: "同一个物种分成两群，这点差别算大还是小？",
    question_en: "one species, two samples: is this much difference a lot?",
    loci: &[
        Locus::new(8, 4),
        Locus::new(9, 5),
        Locus::new(7, 4),
        Locus::new(8, 3),
        Locus::new(6, 3),
        Locus::new(9, 6),
        Locus::new(7, 5),
        Locus::new(7, 2),
        Locus::new(5, 4),
        Locus::new(9, 4),
        Locus::new(6, 2),
        Locus::new(7, 4),
    ],
};

/// Every locus fixed for a different allele: the largest split there is.
static ISOLATED: Example = Example {
    id: "fst-isolated",
    zh: "两群各自固定",
    en: "each sample fixed",
    question: "差到最满是什么样子？",
    question_en: "what does the most difference look like?",
    loci: &[
        Locus::new(10, 0),
        Locus::new(10, 0),
        Locus::new(10, 0),
        Locus::new(10, 0),
        Locus::new(10, 0),
        Locus::new(10, 0),
        Locus::new(10, 0),
        Locus::new(10, 0),
        Locus::new(10, 0),
        Locus::new(10, 0),
        Locus::new(10, 0),
        Locus::new(10, 0),
    ],
};

/// Every dataset, in the order `E` cycles them.
pub static EXAMPLES: [&Example; 2] = [&GENE_FLOW, &ISOLATED];

/// Where the walk is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The question, before any locus has been counted.
    Ask,
    /// One locus per tick.
    Walk,
    /// The two tallies divided.
    Sum,
    /// What the division means.
    Report,
}

impl Stage {
    /// The word the screen's copy file uses: `strip.<key>`, `note.<key>`.
    ///
    /// The stages and the keys are the same four words in the same order, so a
    /// screen can build the key instead of keeping a `match` in step with the
    /// copy file.
    pub fn key(self) -> &'static str {
        match self {
            Self::Ask => "ask",
            Self::Walk => "walk",
            Self::Sum => "sum",
            Self::Report => "report",
        }
    }
}

/// What the screen shows at one tick.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    /// Which part of the run this is.
    pub stage: Stage,
    /// Locus under the cursor, if any.
    pub locus: Option<usize>,
    /// Loci already counted.
    pub walked: usize,
    /// Running `sum(Ht - Hs)`.
    pub between: f64,
    /// Running `sum(Ht)`.
    pub pooled: f64,
    /// Running `sum(Hs)`.
    pub within: f64,
}

/// What the totals say once every locus is counted.
#[derive(Clone, Copy, Debug)]
pub struct Summary {
    /// `sum(Ht - Hs)`: diversity the split accounts for.
    pub between: f64,
    /// `sum(Ht)`: diversity of the pooled samples.
    pub pooled: f64,
    /// Mean `Hs`, the diversity kept inside the samples.
    pub within: f64,
    /// Mean `|p1 - p2|`: what counting frequencies alone would report.
    pub gap: f64,
}

impl Summary {
    /// Nei's `Gst`: `sum(Ht - Hs) / sum(Ht)`.
    pub fn fst(&self) -> f64 {
        if self.pooled > 0.0 {
            self.between / self.pooled
        } else {
            0.0
        }
    }

    /// The largest ratio this much `Hs` allows: `(1 - Hs) / (1 + Hs)`.
    pub fn ceiling(&self) -> f64 {
        (1.0 - self.within) / (1.0 + self.within)
    }

    /// How much of the ceiling the ratio has used, between zero and one.
    pub fn share(&self) -> f64 {
        let ceiling = self.ceiling();
        if ceiling > 0.0 {
            self.fst() / ceiling
        } else {
            0.0
        }
    }

    /// The reading of [`Summary::share`].
    pub fn verdict(&self) -> Verdict {
        Verdict::of(self.share())
    }
}

/// How far up its own ceiling a ratio sits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Under a tenth: the samples behave as one.
    Open,
    /// Under a half: some structure, most diversity still inside.
    Partly,
    /// Under nine tenths: most of what the ceiling allows.
    Mostly,
    /// At the ceiling: the samples share nothing.
    Split,
}

impl Verdict {
    /// The word the screen's copy file uses: `verdict.<key>`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Partly => "partly",
            Self::Mostly => "mostly",
            Self::Split => "split",
        }
    }

    /// The band a share falls in.
    pub fn of(share: f64) -> Self {
        if share < 0.10 {
            Verdict::Open
        } else if share < 0.50 {
            Verdict::Partly
        } else if share < 0.90 {
            Verdict::Mostly
        } else {
            Verdict::Split
        }
    }
}

/// Every tick of one run, and the totals it leaves behind.
pub struct Trace {
    /// The dataset being walked.
    pub example: &'static Example,
    steps: Vec<Step>,
    summary: Summary,
}

impl Trace {
    /// Number of replayable states: the question, one per locus, the division
    /// and the report.
    pub fn timeline_len(&self) -> usize {
        self.steps.len()
    }

    /// How many loci there are.
    pub fn count(&self) -> usize {
        self.example.len()
    }

    /// Which part of the run `tick` belongs to.
    pub fn stage(&self, tick: usize) -> Stage {
        self.steps[tick.min(self.steps.len() - 1)].stage
    }

    /// The state at `tick`.
    pub fn step(&self, tick: usize) -> &Step {
        &self.steps[tick.min(self.steps.len() - 1)]
    }

    /// The totals after the last locus.
    pub fn summary(&self) -> &Summary {
        &self.summary
    }

    /// One locus of the dataset.
    pub fn locus(&self, index: usize) -> Locus {
        self.example.loci[index]
    }
}

/// Walks one dataset and keeps every state.
pub fn trace(example: &'static Example) -> Trace {
    let count = example.len();
    let mut steps = Vec::with_capacity(count + 3);
    let mut acc = Step {
        stage: Stage::Ask,
        locus: None,
        walked: 0,
        between: 0.0,
        pooled: 0.0,
        within: 0.0,
    };
    steps.push(acc);
    for (index, locus) in example.loci.iter().enumerate() {
        acc.stage = Stage::Walk;
        acc.locus = Some(index);
        acc.walked = index + 1;
        acc.between += locus.between();
        acc.pooled += locus.pooled();
        acc.within += locus.within();
        steps.push(acc);
    }
    // The division and the report keep the tallies and take the cursor off the
    // last locus: what they show belongs to no single row.
    acc.stage = Stage::Sum;
    acc.locus = None;
    steps.push(acc);
    acc.stage = Stage::Report;
    steps.push(acc);

    let summary = Summary {
        between: acc.between,
        pooled: acc.pooled,
        within: acc.within / count as f64,
        gap: example.loci.iter().map(Locus::gap).sum::<f64>() / count as f64,
    };
    Trace {
        example,
        steps,
        summary,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_locus_keeps_most_of_its_diversity_inside() {
        let locus = Locus::new(8, 4);
        assert!((locus.within() - 0.40).abs() < 1e-9);
        assert!((locus.pooled() - 0.48).abs() < 1e-9);
        assert!((locus.between() - 0.08).abs() < 1e-9);
        assert!((locus.ratio().expect("polymorphic") - 0.1 / 0.6).abs() < 1e-9);
        assert!((locus.gap() - 0.4).abs() < 1e-9);
    }

    #[test]
    fn no_locus_keeps_more_diversity_inside_than_pooled() {
        for example in EXAMPLES {
            for locus in example.loci {
                assert!(
                    locus.within() <= locus.pooled() + 1e-12,
                    "{}: {} > {}",
                    example.id,
                    locus.within(),
                    locus.pooled()
                );
            }
        }
    }

    #[test]
    fn a_locus_fixed_alike_has_no_ratio() {
        let fixed = Locus::new(10, 10);
        assert_eq!(fixed.ratio(), None);
        assert_eq!(fixed.between(), 0.0);
        let empty = Locus::new(0, 0);
        assert_eq!(empty.ratio(), None);
        assert_eq!(empty.between(), 0.0);
    }

    #[test]
    fn the_split_screen_adds_up_to_the_numbers_on_it() {
        let trace = trace(EXAMPLES[0]);
        let summary = trace.summary();
        assert!((summary.between - 0.82).abs() < 1e-9, "{summary:?}");
        assert!((summary.pooled - 5.66).abs() < 1e-9);
        assert!((summary.within - 0.403_333_3).abs() < 1e-6);
        assert!((summary.gap - 0.35).abs() < 1e-9);
        assert!((summary.fst() - 0.144_876).abs() < 1e-5);
        assert!((summary.ceiling() - 0.425_178).abs() < 1e-5);
        assert!((summary.share() - 0.340_743).abs() < 1e-5);
        assert_eq!(summary.verdict(), Verdict::Partly);
    }

    #[test]
    fn the_tallies_agree_with_the_sums_they_were_built_from() {
        for example in EXAMPLES {
            let trace = trace(example);
            let summary = trace.summary();
            let within: f64 = example.loci.iter().map(Locus::within).sum();
            assert!((summary.pooled - summary.between - within).abs() < 1e-9);
            assert!((summary.within * trace.count() as f64 - within).abs() < 1e-9);
        }
    }

    #[test]
    fn the_isolated_samples_hit_the_ceiling() {
        let trace = trace(EXAMPLES[1]);
        let summary = trace.summary();
        assert!((summary.within - 0.0).abs() < 1e-12);
        assert!((summary.pooled - 6.0).abs() < 1e-9);
        assert!((summary.fst() - 1.0).abs() < 1e-12);
        assert!((summary.ceiling() - 1.0).abs() < 1e-12);
        assert!((summary.share() - 1.0).abs() < 1e-12);
        assert!((summary.gap - 1.0).abs() < 1e-12);
        assert_eq!(summary.verdict(), Verdict::Split);
    }

    #[test]
    fn the_gap_is_bigger_than_the_ratio_on_the_first_screen() {
        let trace = trace(EXAMPLES[0]);
        let summary = trace.summary();
        // The whole point: 0.35 of frequency says nothing yet, the ratio is
        // 0.14, and the ceiling it is measured against is 0.43.
        assert!(summary.gap > summary.fst() * 2.0);
        assert!(summary.fst() < summary.ceiling());
    }

    #[test]
    fn the_timeline_counts_loci_plus_three() {
        let trace = trace(EXAMPLES[0]);
        assert_eq!(trace.timeline_len(), 12 + 3);
        assert_eq!(trace.stage(0), Stage::Ask);
        assert_eq!(trace.stage(1), Stage::Walk);
        assert_eq!(trace.stage(12), Stage::Walk);
        assert_eq!(trace.stage(13), Stage::Sum);
        assert_eq!(trace.stage(14), Stage::Report);
        assert_eq!(trace.step(1).walked, 1);
        assert_eq!(trace.step(12).walked, 12);
        assert_eq!(trace.step(0).locus, None);
        assert_eq!(trace.step(1).locus, Some(0));
        assert_eq!(trace.step(13).locus, None);
    }

    #[test]
    fn the_walk_only_ever_adds() {
        let trace = trace(EXAMPLES[0]);
        for tick in 2..=12 {
            let before = trace.step(tick - 1);
            let after = trace.step(tick);
            assert!(after.between >= before.between);
            assert!(after.pooled >= before.pooled);
            assert!(after.within >= before.within);
        }
        // The last three ticks keep the totals and change nothing.
        let end = trace.step(trace.timeline_len() - 1);
        assert!((end.pooled - 5.66).abs() < 1e-9);
    }

    #[test]
    fn the_verdict_bands_sit_where_they_say() {
        assert_eq!(Verdict::of(0.0), Verdict::Open);
        assert_eq!(Verdict::of(0.09), Verdict::Open);
        assert_eq!(Verdict::of(0.10), Verdict::Partly);
        assert_eq!(Verdict::of(0.49), Verdict::Partly);
        assert_eq!(Verdict::of(0.50), Verdict::Mostly);
        assert_eq!(Verdict::of(0.89), Verdict::Mostly);
        assert_eq!(Verdict::of(0.90), Verdict::Split);
        assert_eq!(Verdict::of(1.0), Verdict::Split);
    }
}
