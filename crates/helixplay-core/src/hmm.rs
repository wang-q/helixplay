//! Hidden Markov models: the state you cannot see, inferred from what you can.
//!
//! Two states, one sequence of observations, and one table. Column `i` holds
//! the best log-probability of every state at position `i`, given the letters
//! up to `i`; the arrow back to the state that paid for it is kept in `psi`.
//! Reading `psi` right to left is the decoding, and it is a separate pass over
//! the same table — the reason this scene's timeline is columns, not cells.
//!
//! No floats are ever compared for equality here: everything is `f64` log10
//! and the tests compare scores to a tolerance.

/// Number of hidden states. Two is the teaching minimum: one switch to find.
pub const STATES: usize = 2;

/// Symbols an example can use. Dice have six faces, DNA has four letters.
pub const MAX_SYMBOLS: usize = 6;

/// Which state a column is assigned to, as an index into the example's names.
pub type Hidden = usize;

/// One model plus the observations it is run on.
pub struct Example {
    /// Identifier used by `--example`.
    pub id: &'static str,
    /// Name in the gallery subtitle.
    pub zh: &'static str,
    /// Name in the gallery subtitle, English.
    pub en: &'static str,
    /// The observations, one symbol per column.
    pub symbols: &'static [u8],
    /// Every symbol that can occur, in the order `emissions` counts them.
    pub alphabet: &'static [u8],
    /// `emissions[state][symbol]`, aligned with `alphabet`.
    pub emissions: [[f64; MAX_SYMBOLS]; STATES],
    /// `transitions[from][to]`.
    pub transitions: [[f64; STATES]; STATES],
    /// Prior over the two states at the first column.
    pub initial: [f64; STATES],
    /// What the states mean, for the terminal dump. English only.
    pub names: [&'static str; STATES],
    /// One sentence the dump prints: what the reader should find.
    pub question: &'static str,
}

impl Example {
    /// Probability of `symbol` under `state`.
    pub fn emission(&self, state: Hidden, symbol: u8) -> Option<f64> {
        let index = self.alphabet.iter().position(|letter| *letter == symbol)?;
        Some(self.emissions[state][index])
    }
}

/// The two examples: a loaded die, then a CpG island.
///
/// The casino comes first on purpose. It has no biology in it at all, so the
/// only thing left to read is the idea: a state you never see, evidence that
/// arrives one symbol at a time, and a switch that has to be paid for.
pub static EXAMPLES: &[Example] = &[
    Example {
        id: "hmm-casino",
        zh: "换了骰子（12 投）",
        en: "A switched die",
        symbols: b"253146666564",
        alphabet: b"123456",
        emissions: [[1.0 / 6.0; MAX_SYMBOLS], [0.1, 0.1, 0.1, 0.1, 0.1, 0.5]],
        transitions: [[0.9, 0.1], [0.1, 0.9]],
        initial: [0.5, 0.5],
        names: ["fair", "loaded"],
        question: "which rolls came from the loaded die?",
    },
    Example {
        id: "hmm-cpg",
        zh: "CpG 岛（23 bp）",
        en: "CpG island (23 bp)",
        symbols: b"ATATGCATCGCGCCGACGTATAT",
        alphabet: b"ACGT",
        // Background is AT-rich (0.35 each) and CpG-poor (0.15 each); the
        // island swaps those weights. A real promoter is not this clean, but
        // a screen has to fit one island between two shores.
        emissions: [
            [0.35, 0.15, 0.15, 0.35, 0.0, 0.0],
            [0.10, 0.40, 0.40, 0.10, 0.0, 0.0],
        ],
        transitions: [[0.9, 0.1], [0.1, 0.9]],
        initial: [0.5, 0.5],
        names: ["back", "island"],
        question: "where does the island start and end?",
    },
];

/// Looks up an example by identifier.
pub fn example(id: &str) -> Option<&'static Example> {
    EXAMPLES.iter().find(|entry| entry.id == id)
}

/// Where one tick sits in the replay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The question, with nothing filled in.
    Ask,
    /// Column `column` was just scored, in both states.
    Fill(usize),
    /// Column `column` was just assigned during the walk back.
    Back(usize),
    /// Past the end: the whole decoding is on screen.
    Done,
}

/// The filled table and the decoding read off it.
pub struct Trace {
    example: &'static Example,
    /// Best log10 score of each state, column by column.
    delta: Vec<[f64; STATES]>,
    /// Which state in the previous column paid for this one.
    psi: Vec<[Hidden; STATES]>,
    /// The decoding, one state per column.
    path: Vec<Hidden>,
    /// Score of the decoding.
    score: f64,
}

impl Trace {
    /// Number of columns: one per observation.
    pub fn columns(&self) -> usize {
        self.example.symbols.len()
    }

    /// Observations, in order.
    pub fn symbols(&self) -> &[u8] {
        self.example.symbols
    }

    /// The model behind the trace.
    pub fn example(&self) -> &'static Example {
        self.example
    }

    /// Number of replayable states: the question, one tick per column, then
    /// one per column walking back.
    pub fn timeline_len(&self) -> usize {
        2 * self.columns() + 1
    }

    /// Which phase `tick` belongs to.
    pub fn stage_at(&self, tick: usize) -> Stage {
        let columns = self.columns();
        if tick == 0 {
            Stage::Ask
        } else if tick <= columns {
            Stage::Fill(tick - 1)
        } else if tick < self.timeline_len() {
            Stage::Back(2 * columns - tick)
        } else {
            Stage::Done
        }
    }

    /// True once the walk back has reached the first column.
    pub fn is_final(&self, tick: usize) -> bool {
        tick + 1 >= self.timeline_len()
    }

    /// How many columns have been scored at `tick`.
    pub fn filled(&self, tick: usize) -> usize {
        tick.min(self.columns())
    }

    /// Best score of `state` at `column`, once that column is scored.
    pub fn delta(&self, column: usize, state: Hidden) -> Option<f64> {
        self.delta.get(column).map(|row| row[state])
    }

    /// State that wins `column`.
    pub fn best(&self, column: usize) -> Hidden {
        let row = self.delta[column];
        if row[1] > row[0] { 1 } else { 0 }
    }

    /// State in the previous column that paid for `state` here.
    pub fn from(&self, column: usize, state: Hidden) -> Hidden {
        self.psi[column][state]
    }

    /// The decoding, one state per column.
    pub fn path(&self) -> &[Hidden] {
        &self.path
    }

    /// Log10 probability of the decoding.
    pub fn score(&self) -> f64 {
        self.score
    }

    /// Number of columns where the decoding stays in the state it was in.
    pub fn stays(&self) -> usize {
        self.path
            .windows(2)
            .filter(|pair| pair[0] == pair[1])
            .count()
    }

    /// First column of the run of `state`, if the decoding has one.
    pub fn first_run(&self, state: Hidden) -> Option<(usize, usize)> {
        let start = self.path.iter().position(|held| *held == state)?;
        let length = self.path[start..]
            .iter()
            .take_while(|held| **held == state)
            .count();
        Some((start, length))
    }
}

/// Runs Viterbi and records every step the screen needs.
pub fn trace(example: &'static Example) -> Trace {
    let columns = example.symbols.len();
    let mut delta = vec![[f64::NEG_INFINITY; STATES]; columns];
    let mut psi = vec![[0; STATES]; columns];

    let first = example.symbols[0];
    for state in 0..STATES {
        delta[0][state] = example.initial[state].log10()
            + example
                .emission(state, first)
                .expect("an example only uses its own alphabet")
                .log10();
        psi[0][state] = state;
    }

    for column in 1..columns {
        let symbol = example.symbols[column];
        for state in 0..STATES {
            let (best_score, best_from) = (0..STATES)
                .map(|from| {
                    (
                        delta[column - 1][from]
                            + example.transitions[from][state].log10(),
                        from,
                    )
                })
                .fold((f64::NEG_INFINITY, 0), |best, candidate| {
                    if candidate.0 > best.0 {
                        candidate
                    } else {
                        best
                    }
                });
            delta[column][state] = best_score
                + example
                    .emission(state, symbol)
                    .expect("an example only uses its own alphabet")
                    .log10();
            psi[column][state] = best_from;
        }
    }

    let mut state = if delta[columns - 1][1] > delta[columns - 1][0] {
        1
    } else {
        0
    };
    let score = delta[columns - 1][state];
    let mut path = vec![state; columns];
    for column in (1..columns).rev() {
        state = psi[column][state];
        path[column - 1] = state;
    }

    Trace {
        example,
        delta,
        psi,
        path,
        score,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn casino() -> &'static Example {
        example("hmm-casino").unwrap()
    }

    fn cpg() -> &'static Example {
        example("hmm-cpg").unwrap()
    }

    /// Every distribution the model states has to sum to one, or the scores
    /// mean nothing and the reader is reading tea leaves.
    #[test]
    fn every_distribution_sums_to_one() {
        for entry in EXAMPLES {
            for state in 0..STATES {
                let total: f64 =
                    entry.emissions[state][..entry.alphabet.len()].iter().sum();
                assert!((total - 1.0).abs() < 1e-9, "{} emits {total}", entry.id);
                let out: f64 = entry.transitions[state].iter().sum();
                assert!((out - 1.0).abs() < 1e-9, "{} moves {out}", entry.id);
            }
            let prior: f64 = entry.initial.iter().sum();
            assert!((prior - 1.0).abs() < 1e-9, "{} starts {prior}", entry.id);
        }
    }

    /// The decoding is the best one. Short examples are compared against every
    /// possible state string; longer ones against every one-column change,
    /// because 2²³ is eight million paths and the point is the table, not the
    /// patience of the test suite.
    #[test]
    fn the_decoding_is_the_best_path_there_is() {
        for entry in EXAMPLES {
            let trace = trace(entry);
            let columns = entry.symbols.len();
            let score_of = |path: &[usize]| {
                let mut total = 0.0;
                for column in 0..columns {
                    let state = path[column];
                    let emission = entry.emission(state, entry.symbols[column]).unwrap();
                    let move_probability = if column == 0 {
                        entry.initial[state]
                    } else {
                        entry.transitions[path[column - 1]][state]
                    };
                    total += (move_probability * emission).log10();
                }
                total
            };
            assert!(
                (score_of(trace.path()) - trace.score()).abs() < 1e-9,
                "{}",
                entry.id
            );
            if columns <= 16 {
                let mut best = f64::NEG_INFINITY;
                for mask in 0..(1u32 << columns) {
                    let path: Vec<usize> =
                        (0..columns).map(|c| ((mask >> c) & 1) as usize).collect();
                    best = best.max(score_of(&path));
                }
                assert!(
                    trace.score() >= best - 1e-9,
                    "{} decoded {:.4} but {best:.4} is reachable",
                    entry.id,
                    trace.score()
                );
                continue;
            }
            let mut flipped = trace.path().to_vec();
            for column in 0..columns {
                flipped[column] = 1 - flipped[column];
                assert!(
                    score_of(&flipped) <= trace.score() + 1e-9,
                    "{}: flipping column {column} scores better",
                    entry.id
                );
                flipped[column] = 1 - flipped[column];
            }
        }
    }

    /// The casino's switch sits on the first six: five fair rolls, then the
    /// loaded die. The boundaries are what the scene points at, so they are
    /// pinned rather than printed.
    #[test]
    fn the_casino_switches_on_the_first_six() {
        let trace = trace(casino());
        let (start, length) = trace.first_run(1).unwrap();
        assert_eq!(start, 5);
        assert_eq!(length, 7);
        assert_eq!(trace.path()[..5], [0; 5]);
        assert_eq!(trace.stays(), 10);
    }

    /// The island the example was built around: ten bases, starting at 8.
    #[test]
    fn the_cpg_island_covers_the_planted_stretch() {
        let trace = trace(cpg());
        let (start, length) = trace.first_run(1).unwrap();
        assert_eq!((start, length), (8, 10));
        assert_eq!(trace.path().len(), 23);
    }

    /// The screen reveals columns one at a time, then walks back: the two
    /// phases must tile the timeline with no gap and no overlap.
    #[test]
    fn the_timeline_is_columns_then_the_walk_back() {
        let trace = trace(casino());
        let columns = trace.columns();
        assert_eq!(trace.timeline_len(), 2 * columns + 1);
        assert_eq!(trace.stage_at(0), Stage::Ask);
        assert_eq!(trace.stage_at(1), Stage::Fill(0));
        assert_eq!(trace.stage_at(columns), Stage::Fill(columns - 1));
        assert_eq!(trace.stage_at(columns + 1), Stage::Back(columns - 1));
        assert_eq!(trace.stage_at(2 * columns), Stage::Back(0));
        assert_eq!(trace.stage_at(2 * columns + 1), Stage::Done);
        assert!(trace.is_final(2 * columns));
        assert!(!trace.is_final(2 * columns - 1));
        assert_eq!(trace.filled(0), 0);
        assert_eq!(trace.filled(columns + 4), columns);
    }

    /// Each scored cell has to say where it came from, and that predecessor
    /// must be a column that has already been scored.
    #[test]
    fn every_arrow_points_at_an_earlier_column() {
        let trace = trace(cpg());
        for column in 1..trace.columns() {
            for state in 0..STATES {
                let from = trace.from(column, state);
                assert!(from < STATES);
                let expected = trace.delta(column - 1, from).unwrap()
                    + trace.example().transitions[from][state].log10();
                let got = trace.delta(column, state).unwrap()
                    - trace
                        .example()
                        .emission(state, trace.symbols()[column])
                        .unwrap()
                        .log10();
                assert!((expected - got).abs() < 1e-9, "column {column}");
            }
        }
    }
}
