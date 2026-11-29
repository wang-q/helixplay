//! Seed and extend: the dot matrix that decides what is worth aligning.
//!
//! `align` fills the whole table, and a whole table is what a database search
//! cannot afford. `LOPRESTI-L15` (pp. 6-8, 18-22) shows the cheaper picture:
//! put one sequence on each axis, drop a dot wherever a short exact match
//! starts, and read the dots that share a diagonal as one similar stretch. Keep
//! the long diagonals, extend them past a few mismatches, and the table that
//! was never filled has answered the question.
//!
//! Five steps, and each one throws work away:
//!
//! 1. **seeds** - every `k`-mer of the query that also appears in the target;
//! 2. **runs** - seeds that sit on one diagonal in consecutive rows;
//! 3. **filter** - runs covering fewer than [`MIN_SPAN`] bases are noise;
//! 4. **extend** - grow a run outward while the mismatches stay within
//!    [`BUDGET`], which is what the lecture calls linking a diagonal to its
//!    neighbours: the walk crosses the same mismatches a separate linking step
//!    would have bridged;
//! 5. **verdict** - the surviving spans are the high-scoring pairs.
//!
//! Two places where this is simpler than the lecture, both on purpose. The
//! extension stops on a mismatch *budget* rather than on a score threshold, so
//! the screen never needs a substitution matrix; and a diagonal is never
//! followed across an insertion, because that moves it to a different
//! diagonal. The screen teaches the filter, not the scoring scheme, and `align`
//! already owns scoring. Each surviving run is extended on its own, so a run
//! split by one mutation can report two overlapping pairs - which is also what
//! a real search reports.

use std::collections::BTreeMap;
use std::ops::Range;

/// Bases a run must cover before it is worth extending.
pub const MIN_SPAN: usize = 4;

/// Mismatches one high-scoring pair may contain.
pub const BUDGET: usize = 2;

/// How long a seed is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Params {
    /// Seed length in bases.
    pub k: usize,
}

impl Params {
    /// The three lengths the `M` key walks, shortest first. `k = 1` is the
    /// lecture's own figure: a dot at every matching base, dense enough that
    /// only the diagonals stand out.
    pub const ALL: [Params; 3] = [Params { k: 1 }, Params { k: 2 }, Params { k: 3 }];

    /// The next length, wrapping; a length outside the table restarts it.
    pub fn next(self) -> Self {
        match Self::ALL.iter().position(|entry| *entry == self) {
            Some(index) => Self::ALL[(index + 1) % Self::ALL.len()],
            None => Self::ALL[0],
        }
    }
}

impl Default for Params {
    fn default() -> Self {
        Self::ALL[0]
    }
}

/// One worked example: a query, a target, and what the two are.
#[derive(Clone, Copy)]
pub struct Example {
    /// Id for `--example`.
    pub id: &'static str,
    /// Name in the subtitle.
    pub zh: &'static str,
    /// Name in the subtitle, English.
    pub en: &'static str,
    /// The query, one row per base.
    pub query: &'static str,
    /// The target, one column per base.
    pub target: &'static str,
}

impl Example {
    /// The trace this example replays at `params`.
    pub fn trace(&self, params: Params) -> DotTrace {
        DotTrace::new(self.query, self.target, params.k)
    }
}

/// Every example, in `E` order.
pub static EXAMPLES: [Example; 2] = [
    Example {
        id: "seed-hsp",
        zh: "一段像，两头不像",
        en: "One similar stretch",
        query: "ACGTTGCAAGCTTAGCTACG",
        target: "TGAGCTTAGCTACCAG",
    },
    Example {
        id: "seed-repeat",
        zh: "目标里有两份同一段",
        en: "The target repeats itself",
        query: "ACGTCAGCTTAGCTACGT",
        target: "GCTTAGCTACTTGCTTAGCTAC",
    },
];

/// One run of seeds: consecutive rows on one diagonal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    /// Column index minus row index: which diagonal this run sits on.
    pub diagonal: isize,
    /// Query row the run starts at.
    pub start: usize,
    /// How many seeds the run holds back to back.
    pub seeds: usize,
}

impl Run {
    /// Bases the run matches exactly, `k` bases per seed and one more per extra
    /// seed.
    pub fn span(&self, k: usize) -> usize {
        k + self.seeds.saturating_sub(1)
    }

    /// True when the run covers at least [`MIN_SPAN`] bases.
    pub fn covers(&self, k: usize) -> bool {
        self.span(k) >= MIN_SPAN
    }

    /// Query rows the run covers.
    pub fn rows(&self, k: usize) -> Range<usize> {
        self.start..self.start + self.span(k)
    }

    /// Target column paired with `row`, if it exists.
    pub fn column(&self, row: usize) -> isize {
        row as isize + self.diagonal
    }
}

/// One high-scoring pair: a run, its neighbours on the same diagonal, and the
/// bases the extension picked up on both sides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hsp {
    /// Diagonal the pair sits on.
    pub diagonal: isize,
    /// First query row, inclusive.
    pub from: usize,
    /// Last query row, inclusive.
    pub to: usize,
    /// Bases that agree.
    pub matches: usize,
    /// Bases that do not.
    pub mismatches: usize,
}

impl Hsp {
    /// Bases the pair covers.
    pub fn len(&self) -> usize {
        self.to + 1 - self.from
    }

    /// Matches minus mismatches.
    pub fn score(&self) -> i32 {
        self.matches as i32 - self.mismatches as i32
    }

    /// True when the pair covers no rows, which only a degenerate example can
    /// produce.
    pub fn is_empty(&self) -> bool {
        self.from > self.to
    }
}

/// Where a tick falls in the five steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The question, before any dot.
    Ask,
    /// The dots of query row `row`.
    Scan(usize),
    /// Runs have been read off the diagonals and the short ones dropped.
    Filter,
    /// Pair `hsp` has been extended; earlier pairs stay on screen.
    Extend(usize),
    /// Every pair is on screen; the best one is the answer.
    Verdict,
}

/// One example at one seed length, as a timeline.
pub struct DotTrace {
    query: Vec<u8>,
    target: Vec<u8>,
    k: usize,
    seeds: Vec<(usize, usize)>,
    rows: Vec<Vec<usize>>,
    runs: Vec<Run>,
    kept: Vec<usize>,
    hsps: Vec<Hsp>,
    best: usize,
}

impl DotTrace {
    /// Places every seed, reads the runs off the diagonals, filters them and
    /// extends what is left.
    pub fn new(query: &str, target: &str, k: usize) -> Self {
        let query: Vec<u8> = query
            .bytes()
            .map(|base| base.to_ascii_uppercase())
            .collect();
        let target: Vec<u8> = target
            .bytes()
            .map(|base| base.to_ascii_uppercase())
            .collect();
        let k = k.clamp(1, 8);

        let mut seeds = Vec::new();
        if k <= query.len() && k <= target.len() {
            for row in 0..=query.len() - k {
                for column in 0..=target.len() - k {
                    if query[row..row + k] == target[column..column + k] {
                        seeds.push((row, column));
                    }
                }
            }
        }
        let mut rows = vec![Vec::new(); query.len()];
        for (row, column) in &seeds {
            rows[*row].push(*column);
        }

        let runs = read_runs(&seeds);
        let kept: Vec<usize> = runs
            .iter()
            .enumerate()
            .filter(|(_, run)| run.covers(k))
            .map(|(index, _)| index)
            .collect();
        let hsps = extend_runs(&query, &target, &runs, &kept, k);
        let best = hsps
            .iter()
            .enumerate()
            .fold(None, |best: Option<(usize, i32)>, (index, hsp)| {
                let score = hsp.score();
                match best {
                    Some((_, running)) if running >= score => best,
                    _ => Some((index, score)),
                }
            })
            .map_or(0, |(index, _)| index);

        Self {
            query,
            target,
            k,
            seeds,
            rows,
            runs,
            kept,
            hsps,
            best,
        }
    }

    /// The query, one base per row.
    pub fn query(&self) -> &[u8] {
        &self.query
    }

    /// The target, one base per column.
    pub fn target(&self) -> &[u8] {
        &self.target
    }

    /// Seed length in bases.
    pub fn k(&self) -> usize {
        self.k
    }

    /// Every seed, row-major.
    pub fn seeds(&self) -> &[(usize, usize)] {
        &self.seeds
    }

    /// Target columns with a seed in `row`.
    pub fn seeds_in(&self, row: usize) -> &[usize] {
        self.rows.get(row).map_or(&[], Vec::as_slice)
    }

    /// True when a seed starts at `(row, column)`.
    pub fn is_seed(&self, row: usize, column: usize) -> bool {
        self.seeds_in(row).contains(&column)
    }

    /// Runs, in diagonal then row order.
    pub fn runs(&self) -> &[Run] {
        &self.runs
    }

    /// True when run `index` survived the filter.
    pub fn is_kept(&self, index: usize) -> bool {
        self.kept.contains(&index)
    }

    /// Runs that survived the filter, as indices into [`Self::runs`].
    pub fn kept(&self) -> &[usize] {
        &self.kept
    }

    /// High-scoring pairs, in diagonal order.
    pub fn hsps(&self) -> &[Hsp] {
        &self.hsps
    }

    /// Index of the highest scoring pair; the first wins a tie.
    pub fn best(&self) -> usize {
        self.best
    }

    /// Score of the best pair.
    pub fn best_score(&self) -> i32 {
        self.hsps.get(self.best).map_or(0, Hsp::score)
    }

    /// Cells a full table would need.
    pub fn cells(&self) -> usize {
        self.query.len() * self.target.len()
    }

    /// Where `row` of `hsp` lands: the column, and whether the two bases agree.
    pub fn hsp_cell(&self, hsp: &Hsp, row: usize) -> Option<(usize, bool)> {
        if row < hsp.from || row > hsp.to {
            return None;
        }
        let column = row as isize + hsp.diagonal;
        if column < 0 {
            return None;
        }
        let column = column as usize;
        let query = *self.query.get(row)?;
        let target = *self.target.get(column)?;
        Some((column, query == target))
    }

    /// Ticks of playback: the question, one row of dots at a time, the filter,
    /// one extension per pair, then the verdict.
    pub fn timeline_len(&self) -> usize {
        self.scanned_rows() + self.hsps.len() + 3
    }

    /// Rows that can start a seed; the last `k - 1` cannot.
    fn scanned_rows(&self) -> usize {
        self.query.len().saturating_sub(self.k) + 1
    }

    /// Where `tick` falls in the five steps.
    pub fn stage_at(&self, tick: usize) -> Stage {
        let rows = self.scanned_rows();
        let last = self.timeline_len() - 1;
        if tick >= last {
            return Stage::Verdict;
        }
        match tick {
            0 => Stage::Ask,
            tick if tick <= rows => Stage::Scan(tick - 1),
            tick if tick == rows + 1 => Stage::Filter,
            tick => Stage::Extend(tick - rows - 2),
        }
    }

    /// Query rows whose dots are on screen at `tick`.
    pub fn rows_shown(&self, tick: usize) -> usize {
        (tick.saturating_sub(1)).min(self.scanned_rows())
    }

    /// True once the runs have been filtered.
    pub fn runs_shown(&self, tick: usize) -> bool {
        tick > self.scanned_rows()
    }

    /// Pairs on screen at `tick`.
    pub fn hsps_shown(&self, tick: usize) -> usize {
        tick.saturating_sub(self.scanned_rows() + 1)
            .min(self.hsps.len())
    }

    /// True on the verdict.
    pub fn is_final(&self, tick: usize) -> bool {
        tick + 1 >= self.timeline_len()
    }
}

/// Maximal runs of seeds on one diagonal, in diagonal order.
fn read_runs(seeds: &[(usize, usize)]) -> Vec<Run> {
    let mut by_diagonal: BTreeMap<isize, Vec<usize>> = BTreeMap::new();
    for (row, column) in seeds {
        by_diagonal
            .entry(*column as isize - *row as isize)
            .or_default()
            .push(*row);
    }
    let mut runs = Vec::new();
    for (diagonal, mut rows) in by_diagonal {
        rows.sort_unstable();
        let mut start = rows[0];
        let mut previous = rows[0];
        for row in rows.into_iter().skip(1) {
            if row == previous + 1 {
                previous = row;
            } else {
                runs.push(Run {
                    diagonal,
                    start,
                    seeds: previous - start + 1,
                });
                start = row;
                previous = row;
            }
        }
        runs.push(Run {
            diagonal,
            start,
            seeds: previous - start + 1,
        });
    }
    runs
}

/// Extends every surviving run along its own diagonal.
fn extend_runs(
    query: &[u8],
    target: &[u8],
    runs: &[Run],
    kept: &[usize],
    k: usize,
) -> Vec<Hsp> {
    kept.iter()
        .map(|index| {
            let run = runs[*index];
            let span = run.span(k);
            walk_out(query, target, run.diagonal, run.start, run.start + span - 1)
        })
        .collect()
}

/// Grows one stretch outward while the mismatch budget allows.
fn walk_out(
    query: &[u8],
    target: &[u8],
    diagonal: isize,
    start: usize,
    end: usize,
) -> Hsp {
    let mut from = start;
    let mut to = end;
    let mut mismatches = count_mismatches(query, target, diagonal, from, to);
    while to + 1 < query.len() {
        let column = (to + 1) as isize + diagonal;
        if column < 0 || column as usize >= target.len() {
            break;
        }
        let bad = query[to + 1] != target[column as usize];
        if bad && mismatches + 1 > BUDGET {
            break;
        }
        to += 1;
        if bad {
            mismatches += 1;
        }
    }
    while from > 0 {
        let column = (from - 1) as isize + diagonal;
        if column < 0 || column as usize >= target.len() {
            break;
        }
        let bad = query[from - 1] != target[column as usize];
        if bad && mismatches + 1 > BUDGET {
            break;
        }
        from -= 1;
        if bad {
            mismatches += 1;
        }
    }
    let mismatches = count_mismatches(query, target, diagonal, from, to);
    Hsp {
        diagonal,
        from,
        to,
        matches: to + 1 - from - mismatches,
        mismatches,
    }
}

/// Mismatches along one diagonal between `from` and `to`, both included.
fn count_mismatches(
    query: &[u8],
    target: &[u8],
    diagonal: isize,
    from: usize,
    to: usize,
) -> usize {
    (from..=to)
        .filter(|row| {
            let column = *row as isize + diagonal;
            column < 0
                || column as usize >= target.len()
                || query[*row] != target[column as usize]
        })
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first(params: Params) -> DotTrace {
        EXAMPLES[0].trace(params)
    }

    fn second(params: Params) -> DotTrace {
        EXAMPLES[1].trace(params)
    }

    #[test]
    fn a_seed_is_a_k_mer_that_appears_on_both_axes() {
        for example in EXAMPLES {
            for params in Params::ALL {
                let trace = example.trace(params);
                let k = trace.k();
                for (row, column) in trace.seeds() {
                    assert_eq!(
                        trace.query()[*row..*row + k],
                        trace.target()[*column..*column + k],
                        "{} {params:?}",
                        example.id
                    );
                }
            }
        }
    }

    #[test]
    fn every_matching_pair_is_one_seed_and_no_more() {
        let trace = first(Params { k: 2 });
        let expected = (0..trace.query().len() - 1)
            .flat_map(|row| {
                (0..trace.target().len() - 1).map(move |column| (row, column))
            })
            .filter(|(row, column)| {
                trace.query()[*row..*row + 2] == trace.target()[*column..*column + 2]
            })
            .count();
        assert_eq!(trace.seeds().len(), expected);
        assert_eq!(trace.seeds().len(), 26);
    }

    #[test]
    fn a_run_is_a_maximal_consecutive_diagonal() {
        for example in EXAMPLES {
            let trace = example.trace(Params { k: 1 });
            let mut seen = std::collections::HashSet::new();
            for run in trace.runs() {
                assert!(run.seeds >= 1);
                for row in run.rows(trace.k()) {
                    assert!(
                        trace.is_seed(row, run.column(row) as usize),
                        "{} run on {} skips row {row}",
                        example.id,
                        run.diagonal
                    );
                    assert!(seen.insert((run.diagonal, row)));
                }
                // The rows on each side must not be seeds, or the run was cut
                // short.
                let before = run.start as isize - 1;
                if before >= 0 {
                    assert!(
                        !trace
                            .is_seed(before as usize, (before + run.diagonal) as usize)
                    );
                }
                let after = run.start + run.span(trace.k());
                if after < trace.query().len() {
                    let column = after as isize + run.diagonal;
                    if column >= 0 && (column as usize) < trace.target().len() {
                        assert!(!trace.is_seed(after, column as usize));
                    }
                }
            }
        }
    }

    #[test]
    fn the_filter_drops_every_run_shorter_than_the_floor() {
        let trace = first(Params { k: 1 });
        assert_eq!(trace.runs().len(), 54);
        assert_eq!(trace.kept().len(), 3);
        for (index, run) in trace.runs().iter().enumerate() {
            assert_eq!(trace.is_kept(index), run.span(trace.k()) >= MIN_SPAN);
        }
    }

    #[test]
    fn a_high_scoring_pair_stays_inside_the_budget() {
        for example in EXAMPLES {
            for params in Params::ALL {
                let trace = example.trace(params);
                assert!(!trace.hsps().is_empty(), "{} {params:?}", example.id);
                for hsp in trace.hsps() {
                    assert!(hsp.mismatches <= BUDGET, "{hsp:?}");
                    assert_eq!(hsp.matches + hsp.mismatches, hsp.len());
                    assert!(hsp.len() >= MIN_SPAN, "{hsp:?}");
                    assert_eq!(
                        hsp.mismatches,
                        count_mismatches(
                            trace.query(),
                            trace.target(),
                            hsp.diagonal,
                            hsp.from,
                            hsp.to
                        )
                    );
                }
            }
        }
    }

    #[test]
    fn the_long_stretch_wins_both_examples() {
        let trace = first(Params { k: 1 });
        let best = &trace.hsps()[trace.best()];
        assert_eq!((best.diagonal, best.from, best.to), (-6, 7, 19), "{best:?}");
        assert_eq!((best.matches, best.mismatches), (11, 2));
        assert_eq!(trace.best_score(), 9);

        let repeated = second(Params { k: 1 });
        let best = &repeated.hsps()[repeated.best()];
        assert_eq!((best.diagonal, best.from, best.to), (-6, 6, 17));
        assert_eq!(repeated.best_score(), 10);
        // The repeat gives a second diagonal that is nearly as good, which is
        // the point of that example.
        let scores: Vec<i32> = repeated.hsps().iter().map(Hsp::score).collect();
        assert_eq!(scores, vec![10, 2, 8, 2]);
    }

    #[test]
    fn raising_k_thins_the_dots_without_moving_the_answer() {
        let thin = first(Params { k: 1 });
        let thick = first(Params { k: 3 });
        assert_eq!(thin.seeds().len(), 80);
        assert_eq!(thick.seeds().len(), 13);
        assert!(thick.runs().len() < thin.runs().len());
        let pairs = |trace: &DotTrace| {
            trace
                .hsps()
                .iter()
                .map(|hsp| (hsp.diagonal, hsp.from, hsp.to, hsp.score()))
                .collect::<Vec<_>>()
        };
        assert_eq!(pairs(&thin), pairs(&thick));
    }

    #[test]
    fn every_surviving_run_becomes_one_pair() {
        for example in EXAMPLES {
            for params in Params::ALL {
                let trace = example.trace(params);
                assert_eq!(trace.hsps().len(), trace.kept().len());
            }
        }
    }

    #[test]
    fn the_timeline_walks_question_rows_filter_pairs_verdict() {
        let trace = first(Params { k: 1 });
        assert_eq!(trace.timeline_len(), 26);
        assert_eq!(trace.stage_at(0), Stage::Ask);
        assert_eq!(trace.stage_at(1), Stage::Scan(0));
        assert_eq!(trace.stage_at(20), Stage::Scan(19));
        assert_eq!(trace.stage_at(21), Stage::Filter);
        assert_eq!(trace.stage_at(22), Stage::Extend(0));
        assert_eq!(trace.stage_at(25), Stage::Verdict);
        assert!(trace.is_final(25));
        assert!(!trace.is_final(24));
    }

    #[test]
    fn the_screen_shows_only_what_the_tick_has_reached() {
        let trace = first(Params { k: 1 });
        assert_eq!(trace.rows_shown(0), 0);
        assert_eq!(trace.rows_shown(1), 0);
        assert_eq!(trace.rows_shown(5), 4);
        assert_eq!(trace.rows_shown(20), 19);
        assert!(!trace.runs_shown(20));
        assert!(trace.runs_shown(21));
        assert_eq!(trace.hsps_shown(21), 0);
        assert_eq!(trace.hsps_shown(22), 1);
        assert_eq!(trace.hsps_shown(25), 3);
    }

    #[test]
    fn a_seed_length_the_table_does_not_hold_restarts_the_walk() {
        let long = Params { k: 4 };
        assert_eq!(long.next(), Params::ALL[0]);
        assert_eq!(Params::ALL[0].next(), Params::ALL[1]);
        assert_eq!(Params::ALL[2].next(), Params::ALL[0]);
        assert_eq!(Params::default(), Params::ALL[0]);
    }

    #[test]
    fn a_seed_longer_than_the_sequences_leaves_an_empty_matrix() {
        let trace = DotTrace::new("ACGT", "ACGT", 8);
        assert!(trace.seeds().is_empty());
        assert!(trace.hsps().is_empty());
        assert_eq!(trace.best_score(), 0);
        assert_eq!(trace.stage_at(trace.timeline_len() - 1), Stage::Verdict);
    }
}
