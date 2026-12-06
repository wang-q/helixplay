//! Where a scoring matrix's lambda comes from.
//!
//! The significance screen treats lambda as a given: it is a constant of the
//! scoring system, and all that screen does is put a score through
//! `E = K m n e^(-lambda S)`. This one asks the prior question. A table of
//! scores is usable only if there is a positive `lambda` with
//!
//! ```text
//! sum p_i p_j exp(lambda s_ij) = 1
//! ```
//!
//! and that root exists exactly when the table's expected score is negative.
//! The reason is visible in the curve: it starts at `(0, 1)` - the sum of the
//! sixteen probabilities is one - and its slope at zero *is* the expected
//! score. A negative slope means the curve dips below the line and has to come
//! back up through it; a zero or positive slope means it never leaves.
//!
//! Two harmless-looking edits test the condition. Scaling the whole table by a
//! positive number divides lambda by that number and changes nothing else -
//! which is what the tables in every paper do when they say "multiply by two
//! and round". Adding a constant to every cell lifts the curve off the line
//! for good: the expected score turns positive, no positive root exists, and
//! the E values computed from that table would be meaningless.
//!
//! With four equally common letters and a `+1/-1` table the arithmetic folds
//! into a quadratic: `f = 0.25 e^l + 0.75 e^-l`, so `u = e^l` gives
//! `u^2 - 4u + 3 = 0`, roots `u = 1` and `u = 3`. The first is "nothing
//! happened"; the second is the answer, `lambda = ln 3`. The screen finds it
//! the way a program does - halving a bracket until it is under a thousandth -
//! and then shows the algebra that lands on the same number exactly.

/// Letters on the grid, in row-major order.
pub const LETTERS: [&str; 4] = ["A", "C", "G", "T"];

/// Cells in the table.
pub const CELLS: usize = 16;

/// Every letter is equally common in this background.
pub const BACKGROUND: f64 = 0.25;

/// Top of the bracket the search starts from, in nats.
pub const START: f64 = 2.0;

/// The search stops once the bracket is narrower than this.
pub const WIDTH: f64 = 1e-3;

/// One scoring table: sixteen scores, rows in [`LETTERS`] order.
///
/// The names and the question are the copy file's (`assets/scenes/lambda/copy.*.txt`),
/// keyed by [`Example::id`]: what a scoring table is called under the title is
/// prose, and prose does not belong in an arithmetic crate.
pub struct Example {
    /// Stable id used by `--example`, and the copy file's key.
    pub id: &'static str,
    /// Row-major scores: cell `row * 4 + column`.
    pub scores: [i32; CELLS],
}

impl Example {
    /// The score in one cell.
    pub fn score(&self, cell: usize) -> i32 {
        self.scores[cell]
    }

    /// `p_i p_j` for a cell: one sixteenth, since every letter is as common as
    /// every other one.
    pub fn weight(&self) -> f64 {
        BACKGROUND * BACKGROUND
    }

    /// What one cell adds to the expected score.
    pub fn contribution(&self, cell: usize) -> f64 {
        self.weight() * f64::from(self.score(cell))
    }

    /// The expected score: the slope of the curve at zero, and the reason a
    /// positive root exists at all.
    pub fn expected(&self) -> f64 {
        (0..CELLS).map(|cell| self.contribution(cell)).sum()
    }

    /// `f(lambda)`, the sum the root has to bring to one.
    pub fn curve(&self, lambda: f64) -> f64 {
        (0..CELLS)
            .map(|cell| self.weight() * (lambda * f64::from(self.score(cell))).exp())
            .sum()
    }

    /// The two scores the table is built from, match first.
    pub fn pair(&self) -> (i32, i32) {
        let mut high = self.scores[0];
        let mut low = self.scores[0];
        for cell in 1..CELLS {
            high = high.max(self.scores[cell]);
            low = low.min(self.scores[cell]);
        }
        (high, low)
    }

    /// True when the two scores are equal and opposite, which is what makes
    /// the curve a pair of reciprocal exponentials.
    pub fn symmetric(&self) -> bool {
        let (high, low) = self.pair();
        high + low == 0
    }

    /// True when the table is scaled by an odd number of nats, i.e. the score
    /// that stands in for `u = e^lambda`: the match score.
    pub fn step(&self) -> i32 {
        self.pair().0
    }

    /// Which of the three shapes this table has, as the copy file's key.
    ///
    /// The algebra column is written out per shape rather than fitted to the
    /// numbers: `e^lambda` and `e^2lambda` are different sentences, not the same
    /// sentence with a different hole. `plain` and `doubled` are the symmetric
    /// pair at one and two nats a match; `shifted` is the table that has no root
    /// left. A fourth table would add a name here and four lines per language —
    /// the structure is this enum, the words are the file.
    pub fn key(&self) -> &'static str {
        if self.symmetric() {
            if self.step() == 1 { "plain" } else { "doubled" }
        } else {
            "shifted"
        }
    }
}

/// The `+1/-1` table on four equally common letters.
static PLAIN: Example = Example {
    id: "lambda-plain",
    scores: [1, -1, -1, -1, -1, 1, -1, -1, -1, -1, 1, -1, -1, -1, -1, 1],
};

/// The same table doubled: the only difference is the unit.
static DOUBLED: Example = Example {
    id: "lambda-doubled",
    scores: [2, -2, -2, -2, -2, 2, -2, -2, -2, -2, 2, -2, -2, -2, -2, 2],
};

/// The same table with one added to every cell: the well-meant edit that
/// destroys the root.
static SHIFTED: Example = Example {
    id: "lambda-shifted",
    scores: [2, 0, 0, 0, 0, 2, 0, 0, 0, 0, 2, 0, 0, 0, 0, 2],
};

/// Every dataset, in the order `E` cycles them.
pub static EXAMPLES: [&Example; 3] = [&PLAIN, &DOUBLED, &SHIFTED];

/// Where the walk is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The question, before a cell has been weighed.
    Ask,
    /// One cell per tick: the expected score accumulates.
    Score,
    /// One probe per tick: the bracket halves.
    Solve,
    /// What the arithmetic came to.
    Report,
}

/// What the screen shows at one tick.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    /// Which part of the run this is.
    pub stage: Stage,
    /// Cell under the cursor, row-major.
    pub cell: Option<usize>,
    /// Cells already added.
    pub scored: usize,
    /// Expected score so far.
    pub running: f64,
    /// Probe under the cursor.
    pub probe: Option<usize>,
    /// Where the probe was taken.
    pub point: f64,
    /// `f` at the probe.
    pub value: f64,
    /// Bracket left by the probe: below the root.
    pub low: f64,
    /// Bracket left by the probe: above the root.
    pub high: f64,
}

/// Every tick of one run.
pub struct Trace {
    /// The table being walked.
    pub example: &'static Example,
    steps: Vec<Step>,
}

impl Trace {
    /// Number of replayable states: the question, sixteen cells, one probe per
    /// halving of the bracket, and the report. The whole search act is missing
    /// when the expected score is not negative, because then there is nothing
    /// to look for.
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

    /// One cell's score.
    pub fn score(&self, cell: usize) -> i32 {
        self.example.score(cell)
    }

    /// `f` at an arbitrary point, for the plot.
    pub fn curve(&self, lambda: f64) -> f64 {
        self.example.curve(lambda)
    }

    /// The expected score, once every cell has been added.
    pub fn expected(&self) -> f64 {
        self.example.expected()
    }

    /// The last probe at or before `tick`, if the search has started by then.
    fn last_probe(&self, tick: usize) -> Option<&Step> {
        let end = tick.min(self.steps.len() - 1);
        self.steps[..=end]
            .iter()
            .rev()
            .find(|step| step.probe.is_some())
    }

    /// Whether a positive root has been found by `tick`.
    pub fn found(&self, tick: usize) -> bool {
        self.last_probe(tick).is_some()
    }

    /// Number of probes taken.
    pub fn probes(&self) -> usize {
        self.steps
            .iter()
            .filter(|step| step.probe.is_some())
            .count()
    }

    /// The bracket the last probe left as of `tick`, or `None` while the
    /// search has not started.
    pub fn bracket(&self, tick: usize) -> Option<(f64, f64)> {
        self.last_probe(tick).map(|step| (step.low, step.high))
    }

    /// How wide the bracket still is at `tick`.
    pub fn width(&self, tick: usize) -> f64 {
        self.bracket(tick).map_or(0.0, |(low, high)| high - low)
    }

    /// The exact root the algebra gives, when the table has one: the quadratic
    /// `u^2 - 4u + 3 = 0` solved for `u = e^(lambda * step)`.
    pub fn exact(&self) -> Option<f64> {
        if !self.found(self.timeline_len() - 1) || !self.example.symmetric() {
            return None;
        }
        let step = f64::from(self.example.step());
        Some(3f64.ln() / step)
    }
}

/// Walks one table and keeps every state.
pub fn trace(example: &'static Example) -> Trace {
    let mut steps = Vec::with_capacity(CELLS + 16);
    let mut acc = Step {
        stage: Stage::Ask,
        cell: None,
        scored: 0,
        running: 0.0,
        probe: None,
        point: 0.0,
        value: 0.0,
        low: 0.0,
        high: 0.0,
    };
    steps.push(acc);
    // First act: weigh each cell by its probability and add the lot up. The
    // total is the slope of the curve at zero.
    for cell in 0..CELLS {
        acc.stage = Stage::Score;
        acc.cell = Some(cell);
        acc.scored = cell + 1;
        acc.running += example.contribution(cell);
        steps.push(acc);
    }
    // Second act. Only a negative slope dips the curve below one, so only then
    // is there a root to halve the bracket towards.
    if acc.running < 0.0 {
        let mut low = 0.0;
        let mut high = START;
        let mut probe = 0;
        while high - low > WIDTH {
            let point = (low + high) / 2.0;
            let value = example.curve(point);
            if value > 1.0 {
                high = point;
            } else {
                low = point;
            }
            acc.stage = Stage::Solve;
            acc.cell = None;
            acc.probe = Some(probe);
            acc.point = point;
            acc.value = value;
            acc.low = low;
            acc.high = high;
            steps.push(acc);
            probe += 1;
        }
    }
    acc.stage = Stage::Report;
    acc.cell = None;
    acc.probe = None;
    // The report keeps the last bracket rather than clearing it: the dump
    // should show the interval the search ended on.
    acc.running = example.expected();
    steps.push(acc);
    Trace { example, steps }
}

/// Four decimals, with a minus sign carried through.
pub fn fixed(value: f64) -> String {
    format!("{value:.4}")
}

/// The same number without trailing zeros, and without a decimal point when it
/// is a whole number.
pub fn show(value: f64) -> String {
    trimmed(format!("{value:.4}"))
}

/// Five decimals: the one number that has to show it went below a thousandth.
pub fn precise(value: f64) -> String {
    trimmed(format!("{value:.5}"))
}

/// Drops the trailing zeros of a fixed-point number.
fn trimmed(text: String) -> String {
    let cut = text.trim_end_matches('0');
    let cut = cut.strip_suffix('.').unwrap_or(cut);
    match cut {
        "" | "-" | "-0" => "0".to_owned(),
        other => other.to_owned(),
    }
}

/// A cell's position on the grid: `(row, column)`.
pub fn row_of(cell: usize) -> usize {
    cell / 4
}

/// A cell's column.
pub fn column_of(cell: usize) -> usize {
    cell % 4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_curve_starts_at_one_for_every_table() {
        // `sum p_i p_j = 1` for any frequencies, so `f(0) = 1` always. If this
        // failed the whole "the curve leaves from (0, 1)" argument would be
        // wrong, not just this screen.
        for example in EXAMPLES {
            assert!(
                (example.curve(0.0) - 1.0).abs() < 1e-12,
                "{}: {}",
                example.id,
                example.curve(0.0)
            );
        }
    }

    #[test]
    fn the_slope_at_zero_is_the_expected_score() {
        // The teaching claim, tested as a derivative rather than asserted in
        // prose: the first act is literally the slope of the second.
        let h = 1e-6;
        for example in EXAMPLES {
            let slope = (example.curve(h) - example.curve(-h)) / (2.0 * h);
            assert!(
                (slope - example.expected()).abs() < 1e-6,
                "{}: slope {} vs expected {}",
                example.id,
                slope,
                example.expected()
            );
        }
    }

    #[test]
    fn the_plain_table_adds_up_to_a_negative_expected_score() {
        let plain = &EXAMPLES[0];
        assert!((plain.expected() + 0.5).abs() < 1e-12);
        assert_eq!(plain.pair(), (1, -1));
        assert!(plain.symmetric());
    }

    #[test]
    fn the_search_brackets_log_three() {
        let trace = trace(EXAMPLES[0]);
        let (low, high) = trace.bracket(trace.timeline_len() - 1).unwrap();
        assert!(low < 3f64.ln() && 3f64.ln() < high, "{low} {high}");
        assert!(trace.width(trace.timeline_len() - 1) < WIDTH);
        assert!((trace.exact().unwrap() - 3f64.ln()).abs() < 1e-12);
    }

    #[test]
    fn the_doubled_table_halves_the_root() {
        // Scaling by c divides lambda by c: the one fact that makes "multiply
        // by two and round" a legitimate edit to a scoring table.
        let trace = trace(EXAMPLES[1]);
        let (low, high) = trace.bracket(trace.timeline_len() - 1).unwrap();
        let half = 3f64.ln() / 2.0;
        assert!(low < half && half < high, "{low} {half} {high}");
        assert!((trace.exact().unwrap() - half).abs() < 1e-12);
    }

    #[test]
    fn adding_one_to_every_cell_leaves_no_root() {
        let trace = trace(EXAMPLES[2]);
        let last = trace.timeline_len() - 1;
        assert!(!trace.found(last));
        assert!(trace.expected() > 0.0);
        assert!(trace.exact().is_none());
        // Not a sign quibble either: the curve is above one everywhere it is
        // sampled, so no bracket could ever be found.
        for step in 0..=20 {
            let lambda = f64::from(step) / 10.0;
            assert!(
                trace.curve(lambda) >= 1.0 - 1e-12,
                "at {lambda}: {}",
                trace.curve(lambda)
            );
        }
    }

    #[test]
    fn every_probe_halves_the_bracket() {
        let trace = trace(EXAMPLES[0]);
        let mut previous = START;
        for step in trace.steps.iter().filter(|step| step.probe.is_some()) {
            let width = step.high - step.low;
            assert!((width - previous / 2.0).abs() < 1e-12, "{width}");
            previous = width;
        }
    }

    #[test]
    fn the_running_total_lands_on_the_expected_score() {
        let trace = trace(EXAMPLES[0]);
        let last = trace.steps.last().unwrap();
        assert!((last.running - trace.expected()).abs() < 1e-12);
        // Sixteen exact sixteenths, so the total is exactly minus a half.
        let scored = trace
            .steps
            .iter()
            .find(|step| step.scored == CELLS)
            .unwrap();
        assert_eq!(scored.running, -0.5);
    }

    #[test]
    fn the_two_acts_do_not_share_a_tick() {
        let trace = trace(EXAMPLES[0]);
        let scored = (1..trace.timeline_len())
            .find(|tick| trace.stage(*tick) == Stage::Solve)
            .unwrap();
        assert_eq!(trace.step(scored - 1).stage, Stage::Score);
        assert_eq!(trace.step(scored - 1).scored, CELLS);
        assert_eq!(trace.timeline_len(), 1 + CELLS + trace.probes() + 1);
    }

    #[test]
    fn the_table_without_a_root_still_has_a_report() {
        let trace = trace(EXAMPLES[2]);
        assert_eq!(trace.timeline_len(), 1 + CELLS + 1);
        assert_eq!(trace.stage(trace.timeline_len() - 1), Stage::Report);
    }

    #[test]
    fn the_quadratic_really_has_the_roots_the_screen_names() {
        // 0.25 u + 0.75 / u = 1 has u = 1 and u = 3, whatever the scale.
        for u in [1.0f64, 3.0] {
            assert!((0.25 * u + 0.75 / u - 1.0).abs() < 1e-12);
        }
    }

    #[test]
    fn the_grid_reads_row_by_row() {
        assert_eq!((row_of(0), column_of(0)), (0, 0));
        assert_eq!((row_of(5), column_of(5)), (1, 1));
        assert_eq!((row_of(15), column_of(15)), (3, 3));
        // The diagonal is where the matches are, in every table here.
        let plain = &EXAMPLES[0];
        for cell in 0..CELLS {
            let diagonal = row_of(cell) == column_of(cell);
            assert_eq!(plain.score(cell) == 1, diagonal, "cell {cell}");
        }
    }

    #[test]
    fn numbers_print_without_their_trailing_zeros() {
        assert_eq!(fixed(-0.0625), "-0.0625");
        assert_eq!(show(-0.0625), "-0.0625");
        assert_eq!(show(-0.5), "-0.5");
        assert_eq!(show(1.0), "1");
        assert_eq!(show(0.0), "0");
        assert_eq!(show(1.2878), "1.2878");
        assert_eq!(show(-0.0), "0");
        assert_eq!(precise(0.0009766), "0.00098");
        assert_eq!(precise(1.0), "1");
    }
}
