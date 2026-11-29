//! Finding a shared motif: the profile score behind the search.
//!
//! Given `t` sequences and a motif length `l`, the question is which window in
//! each one to line up — the positions are not known and the pattern is not
//! either. This module walks every combination of windows, scores the profile
//! each one forms, and keeps the best. That is `BruteForceMotifSearch` from
//! `LOPRESTI-L8` (pp. 43-45): the profile matrix and the score are here, the
//! search tree the lecture walks with `NextLeaf` is not — it prunes nothing, so
//! on screen it would only be a second copy of the partial-digest tree.

/// The four bases, in the order the profile rows are drawn.
pub const BASES: [u8; 4] = *b"ACGT";

/// Slot of a base in [`BASES`].
pub fn base_index(base: u8) -> Option<usize> {
    match base {
        b'A' => Some(0),
        b'C' => Some(1),
        b'G' => Some(2),
        b'T' => Some(3),
        _ => None,
    }
}

/// One worked example: the sequences, and how long the motif is.
#[derive(Clone, Copy)]
pub struct Example {
    /// Id for `--example`.
    pub id: &'static str,
    /// Name in the subtitle.
    pub zh: &'static str,
    /// Name in the subtitle, English.
    pub en: &'static str,
    /// The sequences, all the same length.
    pub sequences: &'static [&'static str],
    /// Motif length.
    pub length: usize,
}

impl Example {
    /// The trace this example replays.
    pub fn trace(&self) -> MotifTrace {
        MotifTrace::new(self.sequences, self.length)
    }
}

/// Every example, in `E` order.
pub static EXAMPLES: [Example; 2] = [
    Example {
        id: "motif-clean",
        zh: "三条序列，一个共同的串",
        en: "Three sequences",
        sequences: &["ATGCCAT", "AATGCCA", "TCATGCT"],
        length: 4,
    },
    Example {
        id: "motif-noisy",
        zh: "第三条差一个字母",
        en: "One letter off",
        sequences: &["ATGCCAT", "AATGCCA", "TCATACT"],
        length: 4,
    },
];

/// One combination of windows per sequence, and what it scores.
pub struct MotifTrace {
    rows: Vec<Vec<u8>>,
    length: usize,
    windows: usize,
    scores: Vec<usize>,
    best: usize,
}

impl MotifTrace {
    /// Enumerates every combination of windows and scores it.
    pub fn new(sequences: &[&str], length: usize) -> Self {
        let rows: Vec<Vec<u8>> = sequences
            .iter()
            .map(|text| text.as_bytes().iter().map(u8::to_ascii_uppercase).collect())
            .collect();
        let width = rows.iter().map(Vec::len).min().unwrap_or(0);
        let length = length.max(1).min(width.max(1));
        let windows = width.saturating_sub(length) + 1;
        let count = windows.saturating_pow(rows.len() as u32);
        let mut trace = Self {
            rows,
            length,
            windows,
            scores: Vec::new(),
            best: 0,
        };
        trace.scores = (0..count).map(|index| trace.score(index)).collect();
        trace.best = trace
            .scores
            .iter()
            .enumerate()
            .max_by_key(|(_, score)| **score)
            .map_or(0, |(index, _)| index);
        trace
    }

    /// The sequences being searched.
    pub fn rows(&self) -> &[Vec<u8>] {
        &self.rows
    }

    /// Motif length.
    pub fn length(&self) -> usize {
        self.length
    }

    /// How many windows each sequence offers.
    pub fn windows(&self) -> usize {
        self.windows
    }

    /// How many combinations the search walks.
    pub fn count(&self) -> usize {
        self.scores.len()
    }

    /// Window start in every sequence for combination `index`.
    ///
    /// The first sequence changes fastest, so the walk reads like an odometer
    /// running left to right.
    pub fn starts(&self, index: usize) -> Vec<usize> {
        let mut rest = index;
        (0..self.rows.len())
            .map(|_| {
                let slot = rest % self.windows.max(1);
                rest /= self.windows.max(1);
                slot
            })
            .collect()
    }

    /// The window combination `index` picks from sequence `row`.
    pub fn window(&self, row: usize, index: usize) -> &[u8] {
        let start = self.starts(index)[row];
        &self.rows[row][start..start + self.length]
    }

    /// Counts per position, `[position][base]`, for combination `index`.
    pub fn profile(&self, index: usize) -> Vec<[usize; 4]> {
        let mut table = vec![[0_usize; 4]; self.length];
        for (row, sequence) in self.rows.iter().enumerate() {
            let start = self.starts(index)[row];
            for (slot, base) in sequence[start..start + self.length].iter().enumerate() {
                if let Some(column) = base_index(*base) {
                    table[slot][column] += 1;
                }
            }
        }
        table
    }

    /// The profile score: the largest count in each column, summed.
    pub fn score(&self, index: usize) -> usize {
        self.profile(index)
            .iter()
            .map(|column| column.iter().copied().max().unwrap_or(0))
            .sum()
    }

    /// The consensus string, one base per column, taking the most common.
    pub fn consensus(&self, index: usize) -> Vec<u8> {
        self.profile(index)
            .iter()
            .map(|column| {
                let slot = column
                    .iter()
                    .enumerate()
                    .max_by_key(|(_, count)| **count)
                    .map_or(0, |(slot, _)| slot);
                BASES[slot]
            })
            .collect()
    }

    /// Combination with the highest score; the first one wins a tie.
    pub fn best(&self) -> usize {
        self.best
    }

    /// Highest score any combination reaches.
    pub fn best_score(&self) -> usize {
        self.scores.get(self.best).copied().unwrap_or(0)
    }

    /// Steps of playback: the question, every combination, then the answer.
    pub fn timeline_len(&self) -> usize {
        self.count() + 2
    }

    /// Combination on screen at `tick`; `None` on the opening question.
    pub fn index_at(&self, tick: usize) -> Option<usize> {
        match tick {
            0 => None,
            tick if tick <= self.count() => Some(tick - 1),
            _ => Some(self.best()),
        }
    }

    /// Best combination seen up to `tick`, which is how the score climbs.
    pub fn best_by(&self, tick: usize) -> Option<usize> {
        let seen = tick.min(self.count());
        if seen == 0 {
            return None;
        }
        self.scores[..seen]
            .iter()
            .enumerate()
            .max_by_key(|(_, score)| **score)
            .map(|(index, _)| index)
    }

    /// True on the answer, once every combination has been tried.
    pub fn is_final(&self, tick: usize) -> bool {
        tick > self.count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clean() -> MotifTrace {
        EXAMPLES[0].trace()
    }

    fn noisy() -> MotifTrace {
        EXAMPLES[1].trace()
    }

    #[test]
    fn the_search_walks_every_combination_once() {
        for example in EXAMPLES {
            let trace = example.trace();
            let mut seen = Vec::new();
            for index in 0..trace.count() {
                let starts = trace.starts(index);
                assert!(starts.iter().all(|start| *start < trace.windows()));
                assert!(!seen.contains(&starts));
                seen.push(starts);
            }
            assert_eq!(seen.len(), trace.windows().pow(trace.rows().len() as u32));
        }
    }

    #[test]
    fn the_first_sequence_changes_fastest() {
        let trace = clean();
        assert_eq!(trace.starts(0), vec![0, 0, 0]);
        assert_eq!(trace.starts(1), vec![1, 0, 0]);
        assert_eq!(trace.starts(trace.windows()), vec![0, 1, 0]);
    }

    #[test]
    fn every_column_counts_every_sequence_once() {
        for example in EXAMPLES {
            let trace = example.trace();
            for index in 0..trace.count() {
                for column in trace.profile(index) {
                    assert_eq!(column.iter().sum::<usize>(), trace.rows().len());
                }
            }
        }
    }

    #[test]
    fn the_score_is_the_sum_of_the_column_maxima() {
        let trace = clean();
        for index in 0..trace.count() {
            let expected: usize = trace
                .profile(index)
                .iter()
                .map(|column| *column.iter().max().unwrap())
                .sum();
            assert_eq!(trace.score(index), expected);
        }
        // A perfect motif: every column is unanimous, so the score is t * l.
        let best = trace.best();
        assert_eq!(trace.best_score(), 12);
        assert_eq!(trace.consensus(best), b"ATGC");
    }

    #[test]
    fn the_answer_is_unique_in_both_examples() {
        for example in EXAMPLES {
            let trace = example.trace();
            let top = trace.best_score();
            let winners = (0..trace.count())
                .filter(|index| trace.score(*index) == top)
                .count();
            assert_eq!(winners, 1, "{} has {winners} best combinations", example.id);
        }
        assert_eq!(noisy().best_score(), 11, "one column is only two of three");
    }

    #[test]
    fn the_noisy_example_misses_exactly_one_column() {
        let trace = noisy();
        let profile = trace.profile(trace.best());
        let column_of_maxima: Vec<usize> = profile
            .iter()
            .map(|column| *column.iter().max().unwrap())
            .collect();
        assert_eq!(column_of_maxima, vec![3, 3, 2, 3]);
        assert_eq!(trace.consensus(trace.best()), b"ATGC");
    }

    #[test]
    fn the_motif_sits_in_a_different_place_in_each_sequence() {
        let trace = clean();
        assert_eq!(trace.starts(trace.best()), vec![0, 1, 2]);
        for row in 0..trace.rows().len() {
            assert_eq!(trace.window(row, trace.best()), b"ATGC");
        }
    }

    #[test]
    fn tick_zero_asks_and_the_last_tick_answers() {
        let trace = clean();
        assert_eq!(trace.index_at(0), None);
        assert_eq!(trace.index_at(1), Some(0));
        assert_eq!(trace.index_at(trace.count()), Some(trace.count() - 1));
        assert_eq!(trace.timeline_len(), trace.count() + 2);
        assert_eq!(trace.index_at(trace.timeline_len() - 1), Some(trace.best()));
        assert!(!trace.is_final(trace.count()));
        assert!(trace.is_final(trace.count() + 1));
    }

    #[test]
    fn the_running_best_never_goes_down() {
        for example in EXAMPLES {
            let trace = example.trace();
            let mut previous = 0;
            for tick in 1..=trace.count() {
                let score = trace.best_by(tick).map_or(0, |index| trace.score(index));
                assert!(score >= previous, "{} dips at {tick}", example.id);
                previous = score;
            }
            assert_eq!(previous, trace.best_score());
            assert_eq!(trace.best_by(0), None);
        }
    }

    #[test]
    fn a_window_that_does_not_fit_still_leaves_one_slot() {
        // Defensive: a motif as long as the sequence has exactly one window.
        let trace = MotifTrace::new(&["ACGT", "ACGT"], 4);
        assert_eq!(trace.windows(), 1);
        assert_eq!(trace.count(), 1);
        assert_eq!(trace.best_score(), 8);
    }
}
