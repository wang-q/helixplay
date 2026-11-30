//! Where a substitution score comes from.
//!
//! `matrix` reads scores off a table and says the table was counted, never
//! shown counting. This module counts: a small block of aligned sequences,
//! every pair within a column, the same pairs a real block would give, and
//! then the two steps that turn counts into scores — divide by how often the
//! pair would turn up by chance, and take the log.
//!
//! Scores are half-bits, the scale BLOSUM prints: `2 log2(f / e)`, so a score
//! of `+2` means the pair is seen four times more often than chance. A pair
//! that was never counted has no score at all: the ratio is zero and the log
//! runs to minus infinity, which is what the real tables clamp.
//!
//! The alphabet is the four hydrophobic-or-acidic residues this block uses,
//! not all twenty: the arithmetic has to fit on one screen and be checkable by
//! hand, and the point is the two steps, not the twenty rows.

/// Letters the block is built from, in table order.
pub const LETTERS: [char; 4] = ['L', 'I', 'D', 'E'];

/// One side of the count table.
pub const SIDE: usize = LETTERS.len();

/// Rows in every example block.
pub const ROWS: usize = 6;

/// Upper bound on the columns an example may have.
pub const MAX_COLUMNS: usize = 10;

/// Pairs one column contributes: every unordered pair of the six rows.
pub const PAIRS_PER_COLUMN: u32 = (ROWS as u32) * (ROWS as u32 - 1) / 2;

/// Tick for a step other than counting, counted from the end of the columns.
const SHARE_AFTER: usize = 1;
/// Tick for the log step.
const LOG_AFTER: usize = 2;
/// Tick for the report.
const REPORT_AFTER: usize = 3;

/// Table index of a letter, or `None` for anything outside [`LETTERS`].
pub fn index_of(letter: char) -> Option<usize> {
    LETTERS.iter().position(|known| *known == letter)
}

/// Which block is on screen and what it is meant to show.
pub struct Example {
    /// `--example` id.
    pub id: &'static str,
    /// Name under the title, Chinese.
    pub zh: &'static str,
    /// Name under the title, English.
    pub en: &'static str,
    /// What the reader is asked before the counting starts.
    pub question: &'static str,
    /// The same question in English.
    pub question_en: &'static str,
    /// The aligned block, one string per row, all the same length.
    pub rows: [&'static str; ROWS],
    /// The pair the arithmetic strip works through.
    pub focal: (char, char),
    /// The pair the closing line compares the focal pair against.
    pub rival: (char, char),
}

impl Example {
    /// Number of aligned columns.
    pub fn columns(&self) -> usize {
        self.rows[0].chars().count()
    }

    /// The letter in one cell.
    pub fn letter(&self, row: usize, column: usize) -> char {
        self.rows[row]
            .chars()
            .nth(column)
            .expect("every row is as long as the block")
    }
}

/// Counts of every unordered pair, held in a symmetric table.
///
/// `cells[x][y] == cells[y][x]` is the number of pairs with one `x` and one
/// `y`; the diagonal counts pairs of equal letters. One pair therefore lands in
/// two cells, which is why totals are kept beside the table rather than summed
/// from it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// The table itself.
    pub cells: [[u32; SIDE]; SIDE],
    /// Unordered pairs counted so far.
    pub total: u32,
}

impl Counts {
    /// Adds one pair, in both cells.
    ///
    /// A pair of equal letters lands in one cell, not two: writing both halves
    /// of a symmetric table would double the diagonal and quietly inflate every
    /// score on it.
    pub fn add(&mut self, a: usize, b: usize) {
        self.cells[a][b] += 1;
        if a != b {
            self.cells[b][a] += 1;
        }
        self.total += 1;
    }

    /// Adds every pair counted in one column of the block.
    pub fn add_column(&mut self, example: &Example, column: usize) {
        for first in 0..ROWS {
            for second in (first + 1)..ROWS {
                let a = index_of(example.letter(first, column)).expect("block letters");
                let b = index_of(example.letter(second, column)).expect("block letters");
                self.add(a, b);
            }
        }
    }

    /// How often one letter is present, over both members of every pair.
    pub fn q(&self) -> [f64; SIDE] {
        let total = f64::from(self.total) * 2.0;
        if total == 0.0 {
            return [0.0; SIDE];
        }
        let mut q = [0.0; SIDE];
        for (x, slot) in q.iter_mut().enumerate() {
            let mut present = 0.0;
            for y in 0..SIDE {
                // A pair of two `x` holds two of them; any other pair holds one.
                present += if x == y {
                    2.0 * f64::from(self.cells[x][y])
                } else {
                    f64::from(self.cells[x][y])
                };
            }
            *slot = present / total;
        }
        q
    }

    /// Pairs of `x` with `y` this block would hold if letters met at random.
    pub fn expected(&self, x: usize, y: usize) -> f64 {
        let q = self.q();
        let chance = if x == y {
            q[x] * q[y]
        } else {
            2.0 * q[x] * q[y]
        };
        chance * f64::from(self.total)
    }

    /// Share of all pairs that this pair takes up.
    pub fn share(&self, x: usize, y: usize) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            f64::from(self.cells[x][y]) / f64::from(self.total)
        }
    }

    /// How many times more often the pair turns up than chance would give.
    pub fn ratio(&self, x: usize, y: usize) -> Option<f64> {
        if self.cells[x][y] == 0 || self.total == 0 {
            return None;
        }
        Some(f64::from(self.cells[x][y]) / self.expected(x, y))
    }

    /// Half-bit score of the pair, or `None` when the pair was never counted.
    pub fn score(&self, x: usize, y: usize) -> Option<f64> {
        self.ratio(x, y).map(|ratio| 2.0 * ratio.log2())
    }
}

/// Which part of the story a tick belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Before anything is counted: the block and an empty table.
    Ask,
    /// One column per tick.
    Count,
    /// Shares and the frequencies they imply.
    Share,
    /// The log step, one cell at a time.
    Log,
    /// The finished table and what it says about the block.
    Report,
}

/// One replayable state: how much has been counted and what it works out to.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    /// Which part of the story this is.
    pub stage: Stage,
    /// Columns counted so far.
    pub counted: usize,
    /// Pairs counted so far.
    pub counts: Counts,
    /// What the last counted column added, for the narration.
    pub added: Option<Counts>,
}

/// The whole replay for one example.
pub struct Trace {
    /// The block being counted.
    pub example: &'static Example,
    /// One state per tick.
    pub steps: Vec<Step>,
}

impl Trace {
    /// Number of replayable states.
    pub fn timeline_len(&self) -> usize {
        self.example.columns() + 1 + REPORT_AFTER
    }

    /// The state at `tick`, clamped to the last one.
    pub fn step(&self, tick: usize) -> &Step {
        &self.steps[tick.min(self.steps.len() - 1)]
    }
}

/// Counts the block one column at a time, then works the table out.
pub fn trace(example: &'static Example) -> Trace {
    let columns = example.columns();
    let mut counts = Counts::default();
    let mut steps = vec![Step {
        stage: Stage::Ask,
        counted: 0,
        counts,
        added: None,
    }];

    for column in 0..columns {
        let mut added = Counts::default();
        added.add_column(example, column);
        for x in 0..SIDE {
            for y in 0..SIDE {
                counts.cells[x][y] += added.cells[x][y];
            }
        }
        counts.total += added.total;
        steps.push(Step {
            stage: Stage::Count,
            counted: column + 1,
            counts,
            added: Some(added),
        });
    }

    let finished = *steps.last().expect("the block has columns");
    for (offset, stage) in [(SHARE_AFTER, Stage::Share), (LOG_AFTER, Stage::Log)] {
        debug_assert_eq!(steps.len(), columns + offset);
        steps.push(Step {
            stage,
            counted: columns,
            counts: finished.counts,
            added: None,
        });
    }
    steps.push(Step {
        stage: Stage::Report,
        counted: columns,
        counts: finished.counts,
        added: None,
    });
    debug_assert_eq!(steps.len(), columns + 1 + REPORT_AFTER);

    Trace { example, steps }
}

/// The block every screen opens on: six rows, ten columns, four letters.
pub const CORE: Example = Example {
    id: "blosum-core",
    zh: "六条疏水核心",
    en: "six rows of a core",
    question: "右边这十六个分数，是从左边这块比对的哪里来的？",
    question_en: "Where do those sixteen scores come from?",
    rows: [
        "LLDDLILDLD",
        "LLDDLIIEIE",
        "LLDDLIDLLD",
        "ILEDIEDIIE",
        "IIEEIEEDDL",
        "IIEEEEEEDI",
    ],
    focal: ('L', 'E'),
    rival: ('D', 'E'),
};

/// The same block with three rows entered twice: what counting every pair does
/// to a table when the block is not clustered first.
pub const COPIES: Example = Example {
    id: "blosum-copies",
    zh: "三条各算了两遍",
    en: "three rows, each entered twice",
    question: "同样的三条序列各数两遍，表会变成什么样？",
    question_en: "What happens to the table when three rows are counted twice?",
    rows: [
        "LLDDLILDLD",
        "LLDDLIIEIE",
        "LLDDLIDLLD",
        "LLDDLILDLD",
        "LLDDLIIEIE",
        "LLDDLIDLLD",
    ],
    focal: ('L', 'D'),
    rival: ('I', 'I'),
};

/// Every block, in the order `E` cycles them.
pub const EXAMPLES: [&Example; 2] = [&CORE, &COPIES];

#[cfg(test)]
mod tests {
    use super::*;

    fn counts_of(example: &Example) -> Counts {
        let mut counts = Counts::default();
        for column in 0..example.columns() {
            counts.add_column(example, column);
        }
        counts
    }

    fn cell(example: &Example, a: char, b: char) -> u32 {
        let x = index_of(a).expect("letter");
        let y = index_of(b).expect("letter");
        counts_of(example).cells[x][y]
    }

    #[test]
    fn every_column_contributes_every_pair() {
        for example in EXAMPLES {
            let counts = counts_of(example);
            assert_eq!(counts.total, PAIRS_PER_COLUMN * example.columns() as u32);
        }
    }

    #[test]
    fn counts_are_symmetric() {
        for example in EXAMPLES {
            let counts = counts_of(example);
            for x in 0..SIDE {
                for y in 0..SIDE {
                    assert_eq!(counts.cells[x][y], counts.cells[y][x]);
                }
            }
        }
    }

    #[test]
    fn the_core_block_gives_every_letter_a_quarter() {
        let q = counts_of(&CORE).q();
        for (letter, share) in LETTERS.iter().zip(q) {
            assert!(
                (share - 0.25).abs() < 1e-9,
                "{letter} holds {share}, not a quarter"
            );
        }
    }

    #[test]
    fn the_core_block_counts_are_the_ones_the_copy_quotes() {
        // Hand-counted from the block; the handout and the screen both print
        // these, so they have to stay put.
        assert_eq!(cell(&CORE, 'L', 'L'), 13);
        assert_eq!(cell(&CORE, 'L', 'I'), 30);
        assert_eq!(cell(&CORE, 'L', 'D'), 10);
        assert_eq!(cell(&CORE, 'L', 'E'), 9);
        assert_eq!(cell(&CORE, 'I', 'I'), 9);
        assert_eq!(cell(&CORE, 'I', 'D'), 10);
        assert_eq!(cell(&CORE, 'I', 'E'), 17);
        assert_eq!(cell(&CORE, 'D', 'D'), 13);
        assert_eq!(cell(&CORE, 'D', 'E'), 29);
        assert_eq!(cell(&CORE, 'E', 'E'), 10);
    }

    #[test]
    fn a_quarter_alphabet_makes_every_expected_count_the_same() {
        let counts = counts_of(&CORE);
        for x in 0..SIDE {
            for y in x..SIDE {
                let wanted = if x == y { 9.375 } else { 18.75 };
                assert!(
                    (counts.expected(x, y) - wanted).abs() < 1e-9,
                    "{x}{y} expects {}",
                    counts.expected(x, y)
                );
            }
        }
    }

    #[test]
    fn the_scores_are_half_bits_over_chance() {
        let counts = counts_of(&CORE);
        // 13 pairs against 9.375 expected is 1.39 times chance: 2 log2 = 0.94.
        let same = counts.score(0, 0).expect("counted");
        assert!((same - 0.943).abs() < 0.005, "L/L scores {same}");
        // 30 against 18.75 is 1.60 times: 2 log2 = 1.36.
        let kept = counts.score(0, 1).expect("counted");
        assert!((kept - 1.356).abs() < 0.005, "L/I scores {kept}");
        // 9 against 18.75 is 0.48 times: 2 log2 = -2.12.
        let broken = counts.score(0, 3).expect("counted");
        assert!((broken + 2.117).abs() < 0.005, "L/E scores {broken}");
        // 29 against 18.75 is 1.55 times: 2 log2 = 1.26.
        let common = counts.score(2, 3).expect("counted");
        assert!((common - 1.258).abs() < 0.005, "D/E scores {common}");
    }

    #[test]
    fn counting_column_by_column_reaches_the_same_table() {
        let whole = counts_of(&CORE);
        let run = trace(&CORE);
        let last = run.step(run.timeline_len() - 1);
        assert_eq!(last.counts.cells, whole.cells);
        assert_eq!(last.counts.total, whole.total);
    }

    #[test]
    fn each_step_adds_exactly_what_the_column_holds() {
        let run = trace(&CORE);
        for tick in 1..=CORE.columns() {
            let before = run.step(tick - 1).counts;
            let after = run.step(tick).counts;
            let added = run.step(tick).added.expect("a counted column");
            assert_eq!(added.total, PAIRS_PER_COLUMN);
            for x in 0..SIDE {
                for y in 0..SIDE {
                    assert_eq!(
                        after.cells[x][y] - before.cells[x][y],
                        added.cells[x][y]
                    );
                }
            }
        }
    }

    #[test]
    fn the_stages_come_in_order() {
        let run = trace(&CORE);
        let columns = CORE.columns();
        assert_eq!(run.timeline_len(), columns + 4);
        assert_eq!(run.step(0).stage, Stage::Ask);
        assert_eq!(run.step(1).stage, Stage::Count);
        assert_eq!(run.step(columns).stage, Stage::Count);
        assert_eq!(run.step(columns).counted, columns);
        assert_eq!(run.step(columns + 1).stage, Stage::Share);
        assert_eq!(run.step(columns + 2).stage, Stage::Log);
        assert_eq!(run.step(columns + 3).stage, Stage::Report);
        // Writing the table out twice must not add a state.
        assert_eq!(run.step(columns + 10).stage, Stage::Report);
    }

    #[test]
    fn a_pair_nobody_saw_has_no_score() {
        let counts = counts_of(&COPIES);
        assert_eq!(counts.cells[1][3], 0, "I/E is never counted here");
        // No count means no ratio and no score, which is what the screen prints
        // as minus infinity; the guard is what makes the log safe to take.
        assert!(counts.ratio(1, 3).is_none());
        assert!(counts.score(1, 3).is_none());
    }

    #[test]
    fn counting_the_same_rows_twice_inflates_the_diagonal() {
        let clustered = counts_of(&CORE);
        let doubled = counts_of(&COPIES);
        for (x, letter) in LETTERS.iter().enumerate() {
            let before = clustered.ratio(x, x).expect("counted");
            let after = doubled.ratio(x, x).expect("counted");
            assert!(
                after > before,
                "{letter} should gain when its rows are doubled: {before} -> {after}"
            );
        }
    }

    #[test]
    fn every_row_is_as_long_as_the_first_and_inside_the_alphabet() {
        for example in EXAMPLES {
            let columns = example.columns();
            assert!(columns > 0 && columns <= MAX_COLUMNS);
            for row in example.rows {
                assert_eq!(row.chars().count(), columns);
                for letter in row.chars() {
                    assert!(index_of(letter).is_some(), "{letter} is not a letter");
                }
            }
        }
    }

    #[test]
    fn the_focal_pairs_are_counted_in_their_own_example() {
        for example in EXAMPLES {
            let counts = counts_of(example);
            let (a, b) = example.focal;
            let x = index_of(a).expect("letter");
            let y = index_of(b).expect("letter");
            assert!(counts.cells[x][y] > 0, "{a}/{b} has to be countable");
            let (c, d) = example.rival;
            let i = index_of(c).expect("letter");
            let j = index_of(d).expect("letter");
            assert!(counts.cells[i][j] > 0, "{c}/{d} has to be countable");
        }
    }
}
