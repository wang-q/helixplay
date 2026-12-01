//! Permutation test: where the denominator of a p value comes from.
//!
//! Twelve numbers, six in each of two groups. The statistic is the gap between
//! the two group sums. The null says the labels mean nothing, so the gap gets
//! re-drawn by handing the twelve labels out again — and the p value is how
//! often the re-draw does as well as the real split.
//!
//! Two answers differ only in the denominator: `k / draws` (what papers print)
//! and `(k + 1) / (draws + 1)` (what the number actually is). The second one
//! counts the split you started with, which is one of the (draws + 1) equally
//! likely outcomes, so the numerator is never zero.

/// Values in each group.
pub const GROUP: usize = 6;
/// Values in the pooled set: both groups together.
pub const TOTAL: usize = GROUP * 2;
/// How many times the labels are handed out again.
pub const DRAWS: usize = 24;
/// Seed of the label shuffle. Fixed so a run is reproducible, not so it is
/// unpredictable — see `REFERENCE.md` §35.2.
const SEED: u32 = 7;

/// One dataset: twelve values, the first group before the second.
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
    /// The twelve values, first group then second.
    pub values: [i32; TOTAL],
}

impl Example {
    /// Sum of the first group.
    pub fn sum_first(&self) -> i32 {
        self.values[..GROUP].iter().sum()
    }

    /// Sum of the second group.
    pub fn sum_second(&self) -> i32 {
        self.values[GROUP..].iter().sum()
    }

    /// The statistic: second group minus first.
    pub fn observed(&self) -> i32 {
        self.sum_second() - self.sum_first()
    }

    /// Every split, counted: `(all, how many reach the observed gap)`.
    ///
    /// Twelve values have only 924 ways to pick six, so the exact p value is
    /// within reach — which is what makes this dataset worth putting on screen
    /// next to a sampled one.
    pub fn enumerate(&self) -> (u32, u32) {
        let target = self.observed().abs();
        let pooled: i32 = self.values.iter().sum();
        let mut all = 0;
        let mut reach = 0;
        for mask in 0u32..(1 << TOTAL) {
            if (mask.count_ones() as usize) != GROUP {
                continue;
            }
            let mut first = 0;
            for (index, value) in self.values.iter().enumerate() {
                if mask & (1 << index) != 0 {
                    first += value;
                }
            }
            let second = pooled - first;
            all += 1;
            if (second - first).abs() >= target {
                reach += 1;
            }
        }
        (all, reach)
    }
}

/// The datasets the screen cycles through.
pub const EXAMPLES: [&Example; 2] = [
    &Example {
        id: "permutation-separated",
        zh: "完全分开的两组",
        en: "Two groups that do not overlap",
        question: "差 45，是处理真的有效，还是分组分出来的？",
        question_en: "A gap of 45: did the treatment do it, or did the split?",
        values: [12, 14, 15, 16, 17, 18, 19, 21, 22, 23, 25, 27],
    },
    &Example {
        id: "permutation-overlap",
        zh: "交错的两组",
        en: "Two groups that overlap",
        question: "差 6，这还算得上一个差吗？",
        question_en: "A gap of 6: does that count as a gap at all?",
        values: [10, 13, 15, 18, 20, 24, 11, 14, 16, 19, 21, 25],
    },
];

/// What the screen is doing at a given tick.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    /// Asking the question, nothing drawn yet.
    Ask,
    /// Handing the labels out again.
    Shuffle,
    /// Counting how many draws reached the observed gap.
    Count,
    /// Reading the two denominators side by side.
    Report,
}

/// One tick: which draw landed, and the running count.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    /// The act this tick belongs to.
    pub stage: Stage,
    /// Which draw landed on this tick, zero based.
    pub draw: Option<usize>,
    /// The gap that draw produced.
    pub value: i32,
    /// Draws taken by the end of this tick.
    pub taken: usize,
    /// Draws by the end of this tick that reach the observed gap.
    pub reaching: usize,
}

/// One draw of the labels: which pooled value went into the first group.
pub type Draw = [usize; GROUP];

/// The whole run, replayable tick by tick.
pub struct Trace {
    /// The dataset this run belongs to.
    pub example: &'static Example,
    draws: [Draw; DRAWS],
    values: [i32; DRAWS],
    steps: Vec<Step>,
}

impl Trace {
    /// Ticks to replay: the question, every draw, the count, the report.
    pub fn timeline_len(&self) -> usize {
        DRAWS + 3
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

    /// How many draws have landed by `tick`.
    pub fn taken(&self, tick: usize) -> usize {
        self.step(tick).taken
    }

    /// How many of them reach the observed gap by `tick`.
    pub fn reaching(&self, tick: usize) -> usize {
        self.step(tick).reaching
    }

    /// The gap draw `index` produced. Static data: how many of these are
    /// shown is [`Trace::taken`]'s business.
    pub fn value_of(&self, index: usize) -> i32 {
        self.values[index]
    }

    /// The gaps drawn so far, for the strip of dots.
    pub fn drawn(&self) -> &[i32] {
        &self.values
    }

    /// The first group of draw `index`.
    pub fn first_of(&self, index: usize) -> Draw {
        self.draws[index]
    }

    /// `k / draws` in thousandths, rounded — the number that gets printed.
    pub fn naive(&self, tick: usize) -> usize {
        thousandths(self.reaching(tick), DRAWS)
    }

    /// `(k + 1) / (draws + 1)` in thousandths — the number that is right.
    pub fn exact(&self, tick: usize) -> usize {
        thousandths(self.reaching(tick) + 1, DRAWS + 1)
    }

    /// The smallest p this many draws can report, in thousandths.
    pub fn floor(&self) -> usize {
        thousandths(1, DRAWS + 1)
    }

    /// The exact p from enumerating every split, in thousandths.
    pub fn enumerated(&self) -> usize {
        let (all, reach) = self.example.enumerate();
        thousandths(reach as usize, all as usize)
    }

    /// Every split, and how many of them reach the observed gap.
    pub fn splits(&self) -> (u32, u32) {
        self.example.enumerate()
    }
}

/// `part / whole` in thousandths, rounded to nearest.
fn thousandths(part: usize, whole: usize) -> usize {
    (part * 1000 + whole / 2) / whole
}

/// A fixed-seed xorshift32. The run has to be reproducible, which is a
/// different requirement from being unpredictable.
fn next(state: &mut u32) -> u32 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    *state = x;
    x
}

/// Builds the whole run for one dataset.
pub fn trace(example: &'static Example) -> Trace {
    let mut state = SEED;
    let mut draws = [[0usize; GROUP]; DRAWS];
    let mut values = [0i32; DRAWS];

    for (index, slot) in draws.iter_mut().enumerate() {
        let mut order: [usize; TOTAL] = [0; TOTAL];
        for (position, cell) in order.iter_mut().enumerate() {
            *cell = position;
        }
        // Fisher-Yates, back to front. At twelve elements the modulo bias is
        // far below anything the screen can show.
        for cut in (1..TOTAL).rev() {
            let swap = (next(&mut state) as usize) % (cut + 1);
            order.swap(cut, swap);
        }
        slot.copy_from_slice(&order[..GROUP]);
        let first: i32 = slot.iter().map(|&i| example.values[i]).sum();
        let pooled: i32 = example.values.iter().sum();
        values[index] = (pooled - first) - first;
    }

    let target = example.observed().abs();
    let mut steps = Vec::with_capacity(DRAWS + 3);
    steps.push(Step {
        stage: Stage::Ask,
        draw: None,
        value: example.observed(),
        taken: 0,
        reaching: 0,
    });

    let mut reaching = 0;
    for (index, value) in values.iter().enumerate() {
        if value.abs() >= target {
            reaching += 1;
        }
        steps.push(Step {
            stage: Stage::Shuffle,
            draw: Some(index),
            value: *value,
            taken: index + 1,
            reaching,
        });
    }

    for stage in [Stage::Count, Stage::Report] {
        steps.push(Step {
            stage,
            draw: None,
            value: example.observed(),
            taken: DRAWS,
            reaching,
        });
    }

    Trace {
        example,
        draws,
        values,
        steps,
    }
}

/// A p value in thousandths, printed with three decimals.
pub fn fixed(thousandths: usize) -> String {
    format!("{}.{:03}", thousandths / 1000, thousandths % 1000)
}

/// A whole number with its sign kept: the gaps run negative.
pub fn signed(value: i32) -> String {
    if value > 0 {
        format!("+{value}")
    } else {
        value.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn last(trace: &Trace) -> usize {
        trace.timeline_len() - 1
    }

    #[test]
    fn the_default_split_is_the_widest_one_available() {
        let example = EXAMPLES[0];
        let (all, reach) = example.enumerate();
        assert_eq!(all, 924);
        // The six smallest against the six largest, and its mirror image.
        assert_eq!(reach, 2);
        assert_eq!(example.observed(), 45);
    }

    #[test]
    fn the_overlapping_split_is_unremarkable() {
        let example = EXAMPLES[1];
        let (all, reach) = example.enumerate();
        assert_eq!(all, 924);
        assert_eq!(reach, 714);
        assert_eq!(example.observed(), 6);
    }

    #[test]
    fn no_draw_of_the_widest_split_comes_close() {
        let trace = trace(EXAMPLES[0]);
        assert_eq!(trace.reaching(last(&trace)), 0);
        for index in 0..DRAWS {
            assert!(trace.value_of(index).abs() < 45, "{index}");
        }
    }

    #[test]
    fn the_plus_one_is_the_whole_answer_when_nothing_was_drawn() {
        let trace = trace(EXAMPLES[0]);
        assert_eq!(trace.naive(last(&trace)), 0);
        assert_eq!(trace.exact(last(&trace)), 40);
        assert_eq!(fixed(trace.naive(last(&trace))), "0.000");
        assert_eq!(fixed(trace.exact(last(&trace))), "0.040");
    }

    #[test]
    fn the_plus_one_barely_moves_a_large_p() {
        let trace = trace(EXAMPLES[1]);
        assert_eq!(trace.reaching(last(&trace)), 19);
        assert_eq!(trace.naive(last(&trace)), 792);
        assert_eq!(trace.exact(last(&trace)), 800);
    }

    #[test]
    fn the_floor_is_one_over_draws_plus_one() {
        let trace = trace(EXAMPLES[0]);
        assert_eq!(trace.floor(), 40);
        // No draw count can report below its own floor, and the exact answer
        // for this dataset sits underneath it.
        assert!(trace.enumerated() < trace.floor());
        assert_eq!(trace.enumerated(), 2);
    }

    #[test]
    fn the_count_only_grows_and_never_exceeds_the_draws_taken() {
        let trace = trace(EXAMPLES[1]);
        for tick in 0..trace.timeline_len() {
            assert!(trace.reaching(tick) <= trace.taken(tick));
            if tick > 0 {
                assert!(trace.taken(tick) >= trace.taken(tick - 1));
                assert!(trace.reaching(tick) >= trace.reaching(tick - 1));
            }
        }
    }

    #[test]
    fn the_ask_tick_has_drawn_nothing() {
        let trace = trace(EXAMPLES[0]);
        assert_eq!(trace.stage(0), Stage::Ask);
        assert_eq!(trace.taken(0), 0);
        assert_eq!(trace.reaching(0), 0);
    }

    #[test]
    fn the_report_does_not_share_a_tick_with_the_count() {
        let trace = trace(EXAMPLES[0]);
        let last = last(&trace);
        assert_eq!(trace.stage(last), Stage::Report);
        assert_eq!(trace.stage(last - 1), Stage::Count);
        assert_eq!(trace.stage(last - 2), Stage::Shuffle);
    }

    #[test]
    fn every_draw_keeps_the_group_sizes() {
        let trace = trace(EXAMPLES[0]);
        for index in 0..DRAWS {
            let mut first = trace.first_of(index);
            first.sort_unstable();
            assert!(first.windows(2).all(|pair| pair[0] < pair[1]));
            assert!(first.iter().all(|&value| value < TOTAL));
        }
    }

    #[test]
    fn the_draws_are_reproducible() {
        let one = trace(EXAMPLES[0]);
        let two = trace(EXAMPLES[0]);
        for index in 0..DRAWS {
            assert_eq!(one.value_of(index), two.value_of(index));
        }
    }

    #[test]
    fn the_second_group_is_the_complement() {
        let example = EXAMPLES[0];
        assert_eq!(example.sum_first() + example.sum_second(), 229);
    }

    #[test]
    fn a_p_value_prints_with_three_decimals() {
        assert_eq!(fixed(0), "0.000");
        assert_eq!(fixed(40), "0.040");
        assert_eq!(fixed(1000), "1.000");
        assert_eq!(signed(45), "+45");
        assert_eq!(signed(-21), "-21");
        assert_eq!(signed(0), "0");
    }
}
