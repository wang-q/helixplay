//! Linkage disequilibrium between two loci: four haplotype cells, the residual
//! independence leaves behind, and the ceiling that residual is measured
//! against.
//!
//! `D = f_AB - p_A p_B` is the part of the joint table that independence does
//! not explain. `r^2` scales it by the variance of both loci, so it reads as the
//! share of one locus's state that knowing the other would tell you - the same
//! thing as the squared correlation of two 0/1 columns.
//!
//! The name is misleading, and the screen starts there (Slatkin 2008): detecting
//! disequilibrium says nothing about whether the two loci are on the same
//! chromosome, and nothing about whether the population is out of equilibrium.
//! Two loci next door can sit at `r^2 = 0`, and two loci on different chromosomes
//! can sit well above it if two populations were pooled.
//!
//! The second trap is the ceiling. `r^2` cannot reach 1 unless the two loci
//! share a frequency (`p_B = p_A`) or mirror it (`p_B = q_A`) - elsewhere the
//! four cells run out of room before the correlation can reach the top, because
//! no cell may go negative. The third example here has an empty cell (`AB` never
//! occurs), so `D` is at its physical maximum, and `r^2` is still 0.643: that is
//! a full score at those frequencies, not a moderate one.

/// Cells in the 2x2 table, in reading order.
pub const HAPLOTYPES: usize = 4;
/// Both first alleles: the `AB` corner.
pub const BOTH: usize = 0;
/// First allele at the first locus, second at the second: `Ab`.
pub const FIRST_ONLY: usize = 1;
/// Second at the first locus, first at the second: `aB`.
pub const SECOND_ONLY: usize = 2;
/// Neither: the `ab` corner.
pub const NEITHER: usize = 3;

/// One dataset: the four haplotype cells of a single population.
pub struct Example {
    /// Stable identifier, used by the CLI and the tests.
    pub id: &'static str,
    /// Chinese label for the table row.
    pub zh: &'static str,
    /// English label.
    pub en: &'static str,
    /// The question the example is meant to raise.
    pub question: &'static str,
    /// English question.
    pub question_en: &'static str,
    /// The four cells, in [`HAPLOTYPES`] order.
    pub counts: [u32; HAPLOTYPES],
}

impl Example {
    /// Haplotypes sampled.
    pub fn total(&self) -> u32 {
        self.counts.iter().sum()
    }

    /// Frequency of one cell.
    pub fn frequency(&self, cell: usize) -> f64 {
        f64::from(self.counts[cell]) / f64::from(self.total())
    }

    /// Frequency of the first allele at the first locus: the `AB` and `Ab` cells.
    pub fn first(&self) -> f64 {
        f64::from(self.counts[BOTH] + self.counts[FIRST_ONLY]) / f64::from(self.total())
    }

    /// Frequency of the first allele at the second locus: `AB` and `aB`.
    pub fn second(&self) -> f64 {
        f64::from(self.counts[BOTH] + self.counts[SECOND_ONLY]) / f64::from(self.total())
    }

    /// What independence predicts for the `AB` cell.
    pub fn expected(&self) -> f64 {
        self.first() * self.second()
    }

    /// `D`: observed `AB` frequency minus what independence predicts.
    pub fn residual(&self) -> f64 {
        self.frequency(BOTH) - self.expected()
    }

    /// `D^2` over the variance of both loci, `None` when a locus is fixed.
    pub fn r2(&self) -> Option<f64> {
        let denominator = variance(self.first(), self.second());
        if denominator <= 0.0 {
            return None;
        }
        Some(self.residual() * self.residual() / denominator)
    }

    /// The largest `r^2` these two frequencies allow.
    pub fn ceiling(&self) -> Option<f64> {
        ceiling(self.first(), self.second())
    }

    /// Whether the observed `r^2` is the most this table could carry.
    pub fn at_ceiling(&self) -> bool {
        match (self.r2(), self.ceiling()) {
            (Some(value), Some(top)) => (value - top).abs() < 1e-9,
            _ => false,
        }
    }
}

/// `p_A q_A p_B q_B`: the denominator both `r^2` and its ceiling divide by.
fn variance(first: f64, second: f64) -> f64 {
    first * (1.0 - first) * second * (1.0 - second)
}

/// The largest `r^2` two loci at these frequencies can reach, `None` when
/// either locus is fixed and the correlation is undefined.
///
/// No cell may be negative, so `D` is bounded above and below; the ceiling is
/// the larger of the two bounds, squared and divided by the variances. It is 1
/// exactly when `p_B = p_A` or `p_B = 1 - p_A`, and it dips in between - fixing
/// the first frequency and sweeping the second traces an M.
pub fn ceiling(first: f64, second: f64) -> Option<f64> {
    let denominator = variance(first, second);
    if denominator <= 0.0 {
        return None;
    }
    let above = (first * (1.0 - second)).min((1.0 - first) * second);
    let below = (first * second).min((1.0 - first) * (1.0 - second));
    let best = above.max(below);
    Some(best * best / denominator)
}

/// A share in thousandths, written with three decimals: `0.643`.
pub fn fixed(milli: i32) -> String {
    format!("{}.{:03}", milli / 1000, (milli % 1000).abs())
}

/// A signed share in thousandths: `+0.250`, `-0.180`.
pub fn signed(milli: i32) -> String {
    let sign = if milli < 0 { '-' } else { '+' };
    format!("{sign}{}", fixed(milli.abs()))
}

/// Thousandths, rounded.
pub fn milli(value: f64) -> i32 {
    (value * 1000.0).round() as i32
}

/// The acts the screen walks through, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    /// The question, with an empty table.
    Ask,
    /// The four cells appear together: one observation, not four.
    Table,
    /// The two edge frequencies.
    Edges,
    /// What independence predicts for `AB`, and the residual `D`.
    Residual,
    /// `D` scaled by both variances.
    Ratio,
    /// The largest `r^2` these frequencies allow.
    Ceiling,
    /// The sentence that ties the examples together.
    Report,
}

/// The acts in order; the timeline is exactly these, one tick each.
pub const STAGES: [Stage; 7] = [
    Stage::Ask,
    Stage::Table,
    Stage::Edges,
    Stage::Residual,
    Stage::Ratio,
    Stage::Ceiling,
    Stage::Report,
];

/// One run over one table.
pub struct Trace {
    /// The table being read.
    pub example: &'static Example,
    steps: Vec<Stage>,
}

/// Builds the replay for one example.
pub fn trace(example: &'static Example) -> Trace {
    Trace {
        example,
        steps: STAGES.to_vec(),
    }
}

impl Trace {
    /// How many ticks the replay has.
    pub fn timeline_len(&self) -> usize {
        self.steps.len()
    }

    /// The act at `tick`, clamped to the last one.
    pub fn stage(&self, tick: usize) -> Stage {
        self.steps[tick.min(self.steps.len() - 1)]
    }

    /// Whether the four cells have been read by `tick`.
    pub fn cells_shown(&self, tick: usize) -> bool {
        self.stage(tick) >= Stage::Table
    }

    /// Whether the edge frequencies have been read by `tick`.
    pub fn edges_shown(&self, tick: usize) -> bool {
        self.stage(tick) >= Stage::Edges
    }

    /// Whether the residual `D` has been computed by `tick`.
    pub fn residual_shown(&self, tick: usize) -> bool {
        self.stage(tick) >= Stage::Residual
    }

    /// Whether `r^2` has been computed by `tick`.
    pub fn ratio_shown(&self, tick: usize) -> bool {
        self.stage(tick) >= Stage::Ratio
    }

    /// Whether the ceiling has been computed by `tick`.
    pub fn ceiling_shown(&self, tick: usize) -> bool {
        self.stage(tick) >= Stage::Ceiling
    }
}

/// Three populations drawn from one table each: a full block, an independent
/// pair, and a pair whose frequencies leave no room for a large `r^2`.
pub const EXAMPLES: [&Example; 3] = [
    &Example {
        id: "ld-block",
        zh: "一个块",
        en: "One block",
        question: "两个位点永远一起出现，是不是说明它们挨得很近？",
        question_en: "The two loci always travel together - does that mean they are close?",
        counts: [50, 0, 0, 50],
    },
    &Example {
        id: "ld-mixed",
        zh: "各自独立",
        en: "Independent",
        question: "四格正好等于乘积，是不是说明它们在不同染色体上？",
        question_en: "The four cells are exactly the products - are they on different chromosomes?",
        counts: [25, 25, 25, 25],
    },
    &Example {
        id: "ld-capped",
        zh: "一个格是空的",
        en: "One cell empty",
        question: "AB 一条都没有，D 已经到顶，r² 为什么只有 0.64？",
        question_en: "AB never occurs and D is maxed out - why is r^2 only 0.64?",
        counts: [0, 60, 30, 10],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn close(left: f64, right: f64) -> bool {
        (left - right).abs() < 1e-9
    }

    fn example(id: &str) -> &'static Example {
        EXAMPLES
            .iter()
            .copied()
            .find(|example| example.id == id)
            .expect("example id")
    }

    #[test]
    fn every_table_sums_to_its_sample() {
        for example in EXAMPLES {
            let total: u32 = example.counts.iter().sum();
            assert!(total > 0, "{}", example.id);
            assert_eq!(example.total(), total);
            let shares: f64 = (0..HAPLOTYPES).map(|cell| example.frequency(cell)).sum();
            assert!(close(shares, 1.0), "{}", example.id);
        }
    }

    #[test]
    fn the_two_frequencies_are_the_edges() {
        let block = example("ld-block");
        assert!(close(block.first(), 0.5));
        assert!(close(block.second(), 0.5));

        let capped = example("ld-capped");
        assert!(close(capped.first(), 0.6));
        assert!(close(capped.second(), 0.3));
    }

    #[test]
    fn the_residual_is_observed_minus_expected() {
        let mixed = example("ld-mixed");
        assert!(close(mixed.expected(), 0.25));
        assert!(close(mixed.frequency(BOTH), 0.25));
        assert!(close(mixed.residual(), 0.0));

        let capped = example("ld-capped");
        assert!(close(capped.expected(), 0.18));
        assert!(close(capped.residual(), -0.18));
    }

    #[test]
    fn a_full_block_has_r_squared_one() {
        let block = example("ld-block");
        assert!(close(block.r2().expect("ratio"), 1.0));
        assert!(close(block.ceiling().expect("ceiling"), 1.0));
        assert!(block.at_ceiling());
    }

    #[test]
    fn independent_cells_have_no_residual() {
        let mixed = example("ld-mixed");
        assert!(close(mixed.r2().expect("ratio"), 0.0));
        assert!(!mixed.at_ceiling());
    }

    /// The point of the screen: a maximal `D` is not a maximal `r^2`.
    #[test]
    fn the_third_example_sits_on_its_ceiling() {
        let capped = example("ld-capped");
        let ratio = capped.r2().expect("ratio");
        let top = capped.ceiling().expect("ceiling");
        assert!(close(ratio, top), "{ratio} vs {top}");
        assert!(capped.at_ceiling());
        assert_eq!(milli(ratio), 643);
        assert!(ratio < 0.65);
    }

    #[test]
    fn a_lone_empty_cell_is_what_puts_d_at_its_bound() {
        let capped = example("ld-capped");
        // No `AB` haplotypes at all: the table cannot hold a larger |D|.
        assert_eq!(capped.counts[BOTH], 0);
        assert!(capped.residual() < 0.0);
    }

    #[test]
    fn the_ceiling_is_one_when_the_frequencies_match() {
        for frequency in [0.2, 0.5, 0.6, 0.9] {
            let top = ceiling(frequency, frequency).expect("ceiling");
            assert!(close(top, 1.0), "{frequency} gave {top}");
        }
    }

    #[test]
    fn the_ceiling_is_one_when_the_frequencies_mirror() {
        for frequency in [0.2, 0.5, 0.6, 0.9] {
            let top = ceiling(frequency, 1.0 - frequency).expect("ceiling");
            assert!(close(top, 1.0), "{frequency} gave {top}");
        }
    }

    #[test]
    fn the_ceiling_dips_between_the_two_peaks() {
        let top = ceiling(0.6, 0.5).expect("ceiling");
        assert!(close(top, 2.0 / 3.0), "{top}");
        let low = ceiling(0.6, 0.3).expect("ceiling");
        assert!(close(low, 0.642_857_142_857_142_9), "{low}");
        assert!(close(ceiling(0.6, 0.2).expect("ceiling"), 0.375));
    }

    #[test]
    fn no_table_ever_beats_its_own_ceiling() {
        // Every legal four-cell count with 20 haplotypes, not just the samples.
        for both in 0..=20u32 {
            for first_only in 0..=(20 - both) {
                for second_only in 0..=(20 - both - first_only) {
                    let neither = 20 - both - first_only - second_only;
                    let table = Example {
                        id: "probe",
                        zh: "",
                        en: "",
                        question: "",
                        question_en: "",
                        counts: [both, first_only, second_only, neither],
                    };
                    let (Some(ratio), Some(top)) = (table.r2(), table.ceiling()) else {
                        continue;
                    };
                    assert!(
                        ratio <= top + 1e-9,
                        "{} beat {} for {:?}",
                        ratio,
                        top,
                        table.counts
                    );
                    assert!((-1e-9..=1.0 + 1e-9).contains(&ratio), "{ratio}");
                }
            }
        }
    }

    #[test]
    fn a_fixed_locus_has_no_correlation_to_report() {
        let fixed = Example {
            id: "fixed",
            zh: "",
            en: "",
            question: "",
            question_en: "",
            counts: [20, 0, 0, 0],
        };
        assert!(fixed.r2().is_none());
        assert!(fixed.ceiling().is_none());
        assert!(ceiling(0.0, 0.5).is_none());
        assert!(ceiling(1.0, 0.5).is_none());
    }

    #[test]
    fn shares_are_written_with_three_decimals() {
        assert_eq!(fixed(643), "0.643");
        assert_eq!(fixed(1000), "1.000");
        assert_eq!(fixed(0), "0.000");
        assert_eq!(signed(250), "+0.250");
        assert_eq!(signed(-180), "-0.180");
        assert_eq!(signed(0), "+0.000");
    }

    #[test]
    fn the_replay_has_one_tick_per_act() {
        for example in EXAMPLES {
            let trace = trace(example);
            assert_eq!(trace.timeline_len(), STAGES.len());
            for (tick, stage) in STAGES.iter().enumerate() {
                assert_eq!(trace.stage(tick), *stage);
            }
            // Past the end stays on the last act rather than panicking.
            assert_eq!(trace.stage(STAGES.len() + 5), Stage::Report);
        }
    }

    /// §51/§52: a number may not appear before the act that computes it.
    #[test]
    fn nothing_is_shown_before_its_act() {
        let trace = trace(example("ld-capped"));
        assert!(!trace.cells_shown(0));
        assert!(!trace.edges_shown(1));
        assert!(!trace.residual_shown(2));
        assert!(!trace.ratio_shown(3));
        assert!(!trace.ceiling_shown(4));
        assert!(trace.cells_shown(1));
        assert!(trace.edges_shown(2));
        assert!(trace.residual_shown(3));
        assert!(trace.ratio_shown(4));
        assert!(trace.ceiling_shown(5));
    }

    #[test]
    fn the_examples_have_distinct_ids() {
        for (index, left) in EXAMPLES.iter().enumerate() {
            for right in EXAMPLES.iter().skip(index + 1) {
                assert_ne!(left.id, right.id);
            }
        }
    }
}
