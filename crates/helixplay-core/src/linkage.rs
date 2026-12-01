//! Linkage: three loci in a row, a hundred gametes, and the reason two
//! recombination fractions cannot be added.
//!
//! A gamete counts as recombinant in an interval if a crossover fell inside it.
//! Two intervals side by side, so there are four classes: neither, the first,
//! the second, both. The first and the second are what `theta` per interval
//! reports; the double is the class that makes the arithmetic interesting.
//!
//! `theta` is a probability, so it stops at one half: at that point the loci are
//! no more associated than two random positions. Adding 0.30 and 0.30 gives
//! 0.60, which cannot be a recombination fraction at all. The fix is to subtract
//! the doubles twice - once because they were counted in each interval, and once
//! because a double crossover puts the two ends back in their original
//! combination: `0.30 + 0.30 - 2 * 0.09 = 0.42`.
//!
//! Haldane's map function says the same thing in the currency that does add:
//! crossovers. `d = -ln(1 - 2 theta) / 2` turns each interval into an expected
//! number of crossovers, distances add, and the way back lands on 0.42 again -
//! because `0.4 * 0.4 = 0.16` and `(1 - 0.16) / 2 = 0.42`.

/// Gametes counted in every dataset.
pub const GAMETES: u32 = 100;

/// The four classes, in the order the walk visits them.
pub const PARENTAL: usize = 0;
/// Recombinant in the first interval only.
pub const FIRST_ONLY: usize = 1;
/// Recombinant in the second interval only.
pub const SECOND_ONLY: usize = 2;
/// Recombinant in both intervals: the double crossover.
pub const BOTH: usize = 3;

/// One dataset: a hundred gametes sorted into the four classes.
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
    /// Counts in the order of the four constants above.
    pub classes: [u32; 4],
}

impl Example {
    /// Total gametes, which the four classes have to add up to.
    pub fn total(&self) -> u32 {
        self.classes.iter().sum()
    }
}

/// Two intervals of 0.30 each: adding them gives a number that cannot exist.
static HUNDRED: Example = Example {
    id: "linkage-hundred",
    zh: "两段各 0.30，100 个配子",
    en: "two intervals at 0.30",
    question: "两段各 0.30，合起来是 0.60 吗？",
    question_en: "each interval recombines at 0.30: does the pair recombine at 0.60?",
    classes: [49, 21, 21, 9],
};

/// Two short intervals: the naive sum is almost right, and the LOD is much
/// larger, because a short interval is read more sharply.
static TIGHT: Example = Example {
    id: "linkage-tight",
    zh: "两段各 0.10，100 个配子",
    en: "two intervals at 0.10",
    question: "隔得近的时候，直接相加错得多吗？",
    question_en: "when the loci are close, how wrong is adding them up?",
    classes: [81, 9, 9, 1],
};

/// Every dataset, in the order `E` cycles them.
pub static EXAMPLES: [&Example; 2] = [&HUNDRED, &TIGHT];

/// Where the walk is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The question, before a gamete has been counted.
    Ask,
    /// One class per tick: the counts land.
    Count,
    /// One estimate per tick: the two intervals, then the pair.
    Estimate,
    /// One conversion per tick: crossovers, then the LOD.
    Convert,
    /// What the arithmetic came to.
    Report,
}

/// What the screen shows at one tick.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    /// Which part of the run this is.
    pub stage: Stage,
    /// Class under the cursor, if any.
    pub class: Option<usize>,
    /// Classes already counted.
    pub counted: usize,
    /// Estimate under the cursor: 0 first interval, 1 second, 2 the pair.
    pub estimate: Option<usize>,
    /// Conversion under the cursor: 0 crossovers, 1 the LOD.
    pub convert: Option<usize>,
    /// Counts accumulated so far, in class order.
    pub tally: [u32; 4],
}

/// Every tick of one run.
pub struct Trace {
    /// The dataset being walked.
    pub example: &'static Example,
    steps: Vec<Step>,
}

impl Trace {
    /// Number of replayable states: the question, four classes, three
    /// estimates, two conversions and the report.
    pub fn timeline_len(&self) -> usize {
        self.steps.len()
    }

    /// The state at `tick`.
    pub fn step(&self, tick: usize) -> &Step {
        &self.steps[tick.min(self.steps.len() - 1)]
    }

    /// Which part of the run `tick` belongs to.
    pub fn stage(&self, tick: usize) -> Stage {
        self.step(tick).stage
    }

    /// One class count.
    pub fn class(&self, index: usize) -> u32 {
        self.example.classes[index]
    }

    /// Gametes recombinant in the first interval: singles there plus doubles.
    pub fn recombinant_first(&self) -> u32 {
        self.class(FIRST_ONLY) + self.class(BOTH)
    }

    /// Gametes recombinant in the second interval.
    pub fn recombinant_second(&self) -> u32 {
        self.class(SECOND_ONLY) + self.class(BOTH)
    }

    /// Gametes recombinant between the outer two loci: anything that differs
    /// in exactly one interval.
    pub fn recombinant_outer(&self) -> u32 {
        self.class(FIRST_ONLY) + self.class(SECOND_ONLY)
    }

    /// Recombination fraction of the first interval.
    pub fn theta_first(&self) -> f64 {
        ratio(
            f64::from(self.recombinant_first()),
            f64::from(self.example.total()),
        )
    }

    /// Recombination fraction of the second interval.
    pub fn theta_second(&self) -> f64 {
        ratio(
            f64::from(self.recombinant_second()),
            f64::from(self.example.total()),
        )
    }

    /// Recombination fraction between the two outer loci, counted directly.
    pub fn theta_outer(&self) -> f64 {
        ratio(
            f64::from(self.recombinant_outer()),
            f64::from(self.example.total()),
        )
    }

    /// The rate of double crossovers: the class the naive sum forgets.
    pub fn double_rate(&self) -> f64 {
        ratio(f64::from(self.class(BOTH)), f64::from(self.example.total()))
    }

    /// What the doubles would be if the two intervals were independent.
    pub fn expected_double(&self) -> f64 {
        self.theta_first() * self.theta_second()
    }

    /// Adding the two intervals: the obvious answer, which can exceed 1/2.
    pub fn naive(&self) -> f64 {
        self.theta_first() + self.theta_second()
    }

    /// The same sum with the doubles taken out twice.
    pub fn corrected(&self) -> f64 {
        self.theta_first() + self.theta_second() - 2.0 * self.double_rate()
    }

    /// Haldane's map function: recombination fraction to expected crossovers.
    pub fn distance(theta: f64) -> f64 {
        let inner = 1.0 - 2.0 * theta;
        if inner <= 0.0 {
            f64::INFINITY
        } else {
            -0.5 * inner.ln()
        }
    }

    /// And back again: expected crossovers to a recombination fraction.
    pub fn theta_of(distance: f64) -> f64 {
        (1.0 - (-2.0 * distance).exp()) / 2.0
    }

    /// The two intervals converted and added.
    pub fn distance_sum(&self) -> f64 {
        Self::distance(self.theta_first()) + Self::distance(self.theta_second())
    }

    /// The outer recombination fraction reached by crossing the two intervals
    /// on the map instead of adding their fractions.
    pub fn theta_mapped(&self) -> f64 {
        Self::theta_of(self.distance_sum())
    }

    /// `log10` of the odds that the first interval is linked rather than
    /// unlinked. Three is Morton's threshold.
    pub fn lod(&self) -> f64 {
        let total = f64::from(self.example.total());
        let recombinant = f64::from(self.recombinant_first());
        let parental = total - recombinant;
        let theta = self.theta_first();
        if theta <= 0.0 || theta >= 0.5 {
            return 0.0;
        }
        recombinant * (theta / 0.5).log10() + parental * ((1.0 - theta) / 0.5).log10()
    }
}

/// `top / bottom`, or zero when the bottom is zero.
fn ratio(top: f64, bottom: f64) -> f64 {
    if bottom > 0.0 { top / bottom } else { 0.0 }
}

/// Walks one dataset and keeps every state.
pub fn trace(example: &'static Example) -> Trace {
    let mut steps = Vec::with_capacity(11);
    let mut acc = Step {
        stage: Stage::Ask,
        class: None,
        counted: 0,
        estimate: None,
        convert: None,
        tally: [0; 4],
    };
    steps.push(acc);
    for (index, count) in example.classes.iter().enumerate() {
        acc.stage = Stage::Count;
        acc.class = Some(index);
        acc.counted = index + 1;
        acc.tally[index] = *count;
        steps.push(acc);
    }
    // The estimates read the finished table, so the cursor comes off the rows.
    acc.class = None;
    for estimate in 0..3 {
        acc.stage = Stage::Estimate;
        acc.estimate = Some(estimate);
        steps.push(acc);
    }
    acc.estimate = None;
    for convert in 0..2 {
        acc.stage = Stage::Convert;
        acc.convert = Some(convert);
        steps.push(acc);
    }
    acc.stage = Stage::Report;
    acc.convert = None;
    steps.push(acc);
    Trace { example, steps }
}

/// Three decimals: `0.3` prints as `0.300`.
pub fn fixed(value: f64) -> String {
    format!("{value:.3}")
}

/// Two decimals, trailing zeros dropped.
pub fn show(value: f64) -> String {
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
    fn the_four_classes_add_up_to_the_sample() {
        for example in EXAMPLES {
            assert_eq!(example.total(), GAMETES, "{}", example.id);
        }
    }

    #[test]
    fn the_two_intervals_recombine_at_three_in_ten() {
        let trace = trace(EXAMPLES[0]);
        assert_eq!(trace.recombinant_first(), 30);
        assert_eq!(trace.recombinant_second(), 30);
        assert!((trace.theta_first() - 0.30).abs() < 1e-12);
        assert!((trace.theta_second() - 0.30).abs() < 1e-12);
        assert_eq!(trace.class(BOTH), 9);
        assert!((trace.double_rate() - 0.09).abs() < 1e-12);
    }

    #[test]
    fn adding_the_intervals_gives_a_number_that_cannot_be_a_fraction() {
        let trace = trace(EXAMPLES[0]);
        assert!((trace.naive() - 0.60).abs() < 1e-12);
        assert!(trace.naive() > 0.5);
    }

    #[test]
    fn taking_the_doubles_out_twice_lands_on_the_outer_count() {
        let trace = trace(EXAMPLES[0]);
        assert!((trace.corrected() - 0.42).abs() < 1e-12);
        assert!((trace.corrected() - trace.theta_outer()).abs() < 1e-12);
        // The doubles are counted in both intervals, and a double restores the
        // parental combination at the ends - hence twice.
        assert!(
            (2.0 * trace.double_rate() - (trace.naive() - trace.theta_outer())).abs()
                < 1e-12
        );
    }

    #[test]
    fn haldane_walks_to_the_same_place_and_back() {
        let trace = trace(EXAMPLES[0]);
        let distance = Trace::distance(0.30);
        assert!((distance - 0.458_145).abs() < 1e-6);
        assert!((trace.distance_sum() - 0.916_290).abs() < 1e-6);
        assert!((trace.theta_mapped() - 0.42).abs() < 1e-12);
        // There and back: the map is invertible on its own range.
        let theta = 0.42;
        assert!((Trace::theta_of(Trace::distance(theta)) - theta).abs() < 1e-12);
    }

    #[test]
    fn the_odds_clear_mortons_threshold_on_the_first_dataset() {
        let trace = trace(EXAMPLES[0]);
        assert!((trace.lod() - 3.574).abs() < 1e-3, "{}", trace.lod());
        assert!(trace.lod() >= 3.0);
    }

    #[test]
    fn the_short_intervals_are_read_more_sharply() {
        let tight = trace(EXAMPLES[1]);
        let wide = trace(EXAMPLES[0]);
        assert!((tight.theta_outer() - 0.18).abs() < 1e-12);
        assert!((tight.naive() - 0.20).abs() < 1e-12);
        // Closer loci give a bigger LOD for the same sample size.
        assert!(tight.lod() > wide.lod());
        assert!(tight.lod() > 11.0, "{}", tight.lod());
    }

    #[test]
    fn both_datasets_carry_exactly_the_doubles_independence_predicts() {
        for example in EXAMPLES {
            let trace = trace(example);
            assert!(
                (trace.double_rate() - trace.expected_double()).abs() < 1e-12,
                "{}: {} vs {}",
                example.id,
                trace.double_rate(),
                trace.expected_double()
            );
        }
    }

    #[test]
    fn the_timeline_is_four_three_two_and_a_report() {
        let trace = trace(EXAMPLES[0]);
        assert_eq!(trace.timeline_len(), 4 + 3 + 2 + 2);
        assert_eq!(trace.stage(0), Stage::Ask);
        assert_eq!(trace.stage(1), Stage::Count);
        assert_eq!(trace.stage(4), Stage::Count);
        assert_eq!(trace.stage(5), Stage::Estimate);
        assert_eq!(trace.stage(7), Stage::Estimate);
        assert_eq!(trace.stage(8), Stage::Convert);
        assert_eq!(trace.stage(9), Stage::Convert);
        assert_eq!(trace.stage(10), Stage::Report);
        assert_eq!(trace.step(0).class, None);
        assert_eq!(trace.step(4).class, Some(3));
        assert_eq!(trace.step(4).counted, 4);
        assert_eq!(trace.step(5).class, None);
        assert_eq!(trace.step(8).estimate, None);
    }

    #[test]
    fn the_counts_land_one_class_at_a_time() {
        let trace = trace(EXAMPLES[0]);
        assert_eq!(trace.step(0).tally, [0; 4]);
        assert_eq!(trace.step(2).tally, [49, 21, 0, 0]);
        assert_eq!(trace.step(4).tally, [49, 21, 21, 9]);
        assert_eq!(trace.step(5).tally, [49, 21, 21, 9]);
    }

    #[test]
    fn three_decimals_keep_their_zeros() {
        assert_eq!(fixed(0.3), "0.300");
        assert_eq!(fixed(0.458_145), "0.458");
        assert_eq!(show(3.574), "3.57");
    }
}
