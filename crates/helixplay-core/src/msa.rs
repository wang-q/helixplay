//! Progressive alignment: several sequences built into one block, two blocks at
//! a time.
//!
//! Star alignment splices every sequence against one centre row, so a centre that
//! turns out to be a poor choice spoils the whole block, and a sequence merged
//! late can tear apart columns the earlier merges had already agreed on. The
//! textbook alternative walks a guide tree: merge the two closest sequences
//! first, then treat the result as one block — a *profile* — and align it, as a
//! whole, against the next block. Nothing is ever spliced into the middle of an
//! existing alignment.
//!
//! The guide tree is built here from the same pairwise scores the viewer already
//! shows, by merging the pair of blocks whose members are closest *on average*:
//! UPGMA's rule, applied to similarity instead of distance. The replayable unit
//! stays the block after each merge.

use crate::score::Scoring;
use crate::seq::Sequence;

/// One merge: two aligned blocks joined into a wider one.
#[derive(Clone, Debug)]
pub struct MergeStep {
    /// Sequence indices of the left block, ascending.
    pub left: Vec<usize>,
    /// Sequence indices of the right block, ascending.
    pub right: Vec<usize>,
    /// Sum-of-pairs score of the whole block after this merge.
    pub score: i32,
    /// Every row after the merge, in input order. Rows in blocks the merge does
    /// not touch keep their own width, which is exactly how the viewer draws
    /// them.
    pub rows: Vec<String>,
}

impl MergeStep {
    /// Width of the merged block after this step.
    pub fn width(&self) -> usize {
        self.rows.iter().map(|row| row.len()).max().unwrap_or(0)
    }

    /// How many sequences this merge brings together.
    pub fn merged(&self) -> usize {
        self.left.len() + self.right.len()
    }

    /// True when `seq` is in either block.
    pub fn contains(&self, seq: usize) -> bool {
        self.left.contains(&seq) || self.right.contains(&seq)
    }
}

/// Everything the viewer needs to replay one multiple alignment.
#[derive(Clone, Debug)]
pub struct MsaTrace {
    /// Sequence names in input order.
    pub names: Vec<String>,
    /// Raw sequences, no padding: the state before any merge.
    pub initial: Vec<String>,
    /// Merges in the order the guide tree performs them.
    pub steps: Vec<MergeStep>,
    /// Fully merged rows, in input order.
    pub rows: Vec<String>,
    /// Width of the finished block.
    pub columns: usize,
    /// Per column, how many rows carry a residue rather than a gap.
    pub covered: Vec<usize>,
    /// Per column, true when every row carries the same residue.
    pub conserved: Vec<bool>,
}

impl MsaTrace {
    /// Number of merges.
    pub fn merge_steps(&self) -> usize {
        self.steps.len()
    }

    /// Total ticks: the unmerged state, one per merge, then one per column
    /// while the block is read back.
    pub fn timeline_len(&self) -> usize {
        self.steps.len() + self.columns + 1
    }

    /// Rows shown at `tick`, in input order.
    pub fn rows_at(&self, tick: usize) -> &[String] {
        match tick.checked_sub(1) {
            Some(index) if index < self.steps.len() => &self.steps[index].rows,
            Some(_) => &self.rows,
            None => &self.initial,
        }
    }

    /// True once every sequence is in the block.
    pub fn is_complete(&self, tick: usize) -> bool {
        tick > self.steps.len()
    }

    /// Which rows are already part of a block at `tick`, in input order.
    ///
    /// A row no merge has reached is still its raw, unaligned string, so it is
    /// drawn without cells: it does not have columns to belong to yet.
    pub fn merged_rows(&self, tick: usize) -> Vec<bool> {
        let mut merged = vec![false; self.names.len()];
        for step in self.steps.iter().take(tick) {
            for seq in step.left.iter().chain(&step.right) {
                merged[*seq] = true;
            }
        }
        merged
    }

    /// Columns whose conservation mark is lit at `tick`; zero while merging.
    pub fn revealed_columns(&self, tick: usize) -> usize {
        tick.saturating_sub(self.steps.len()).min(self.columns)
    }

    /// Columns where every row agrees.
    pub fn conserved_count(&self) -> usize {
        self.conserved.iter().filter(|same| **same).count()
    }

    /// Residue at `column` of `row`, `None` when the row does not reach it yet.
    pub fn residue(&self, row: &str, column: usize) -> Option<u8> {
        row.as_bytes().get(column).copied()
    }
}

/// An aligned block: its sequence indices and the rows they occupy.
struct Block {
    /// Sequence indices, ascending.
    members: Vec<usize>,
    /// One padded row per member, in the same order.
    rows: Vec<Vec<u8>>,
}

/// Global alignment score of two residue strings with linear gaps.
///
/// Separate from [`crate::align`] on purpose: that one records a replayable
/// table for the screen, and the guide tree only needs the number.
fn pairwise_score(a: &[u8], b: &[u8], scoring: Scoring) -> i32 {
    let cols = b.len() + 1;
    let mut previous: Vec<i32> = (0..=b.len()).map(|j| scoring.gap * j as i32).collect();
    let mut current = vec![0i32; cols];
    for &residue in a {
        current[0] = previous[0] + scoring.gap;
        for j in 1..cols {
            let diag = previous[j - 1] + scoring.pair(residue, b[j - 1]);
            let up = previous[j] + scoring.gap;
            let left = current[j - 1] + scoring.gap;
            current[j] = diag.max(up).max(left);
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous[cols - 1]
}

/// Score of one aligned column against a fresh gap column, sum-of-pairs over
/// every row of both blocks.
///
/// A residue pair costs its substitution score, one gap costs the gap penalty,
/// and a double gap costs nothing. `column` belongs to the block that keeps its
/// residues; `other_rows` is the size of the block that takes the gaps, because
/// each of its rows pairs with every residue of `column`.
fn gap_penalty(
    column: &[Vec<u8>],
    index: usize,
    other_rows: usize,
    scoring: Scoring,
) -> i32 {
    let residues = column.iter().filter(|row| row[index] != b'-').count() as i32;
    other_rows as i32 * residues * scoring.gap
}

/// Sum-of-pairs score of two columns, one from each block.
fn column_pairs(
    left: &[Vec<u8>],
    i: usize,
    right: &[Vec<u8>],
    j: usize,
    scoring: Scoring,
) -> i32 {
    let mut total = 0;
    for row in left {
        for other in right {
            total += pair_columns(row[i], other[j], scoring);
        }
    }
    total
}

/// Score of two aligned cells; double gaps are free.
fn pair_columns(a: u8, b: u8, scoring: Scoring) -> i32 {
    match (a == b'-', b == b'-') {
        (false, false) => scoring.pair(a, b),
        (true, true) => 0,
        _ => scoring.gap,
    }
}

/// Aligns two blocks as wholes, keeping each row in its block's order.
///
/// The recurrence is the pairwise one with a column of one block in place of a
/// residue: a diagonal pairs two columns, up or left pairs a column against a
/// gap in the other block, priced for every row that has to take it.
fn align_profiles(
    left: &[Vec<u8>],
    right: &[Vec<u8>],
    scoring: Scoring,
) -> (Vec<Vec<u8>>, Vec<Vec<u8>>) {
    let rows = left[0].len();
    let cols = right[0].len();
    let stride = cols + 1;
    let mut score = vec![0i32; (rows + 1) * stride];
    // 0 border, 1 diagonal, 2 up, 3 left — the same tie order as `align`.
    let mut from = vec![0u8; (rows + 1) * stride];
    for j in 1..=cols {
        score[j] = score[j - 1] + gap_penalty(right, j - 1, left.len(), scoring);
        from[j] = 3;
    }
    for i in 1..=rows {
        score[i * stride] =
            score[(i - 1) * stride] + gap_penalty(left, i - 1, right.len(), scoring);
        from[i * stride] = 2;
        for j in 1..=cols {
            let diag = score[(i - 1) * stride + j - 1]
                + column_pairs(left, i - 1, right, j - 1, scoring);
            let up = score[(i - 1) * stride + j]
                + gap_penalty(left, i - 1, right.len(), scoring);
            let left_gap = score[i * stride + j - 1]
                + gap_penalty(right, j - 1, left.len(), scoring);
            let (best, step) = if diag >= up && diag >= left_gap {
                (diag, 1)
            } else if up >= left_gap {
                (up, 2)
            } else {
                (left_gap, 3)
            };
            score[i * stride + j] = best;
            from[i * stride + j] = step;
        }
    }

    // Walk back to the origin collecting the column pairs, then replay them
    // forwards to fill the aligned rows.
    let mut ops = Vec::with_capacity(rows + cols);
    let (mut i, mut j) = (rows, cols);
    while i > 0 || j > 0 {
        let step = from[i * stride + j];
        ops.push(step);
        match step {
            1 => {
                i -= 1;
                j -= 1;
            }
            2 => i -= 1,
            _ => j -= 1,
        }
    }
    ops.reverse();

    let width = ops.len();
    let mut left_rows: Vec<Vec<u8>> = vec![Vec::with_capacity(width); left.len()];
    let mut right_rows: Vec<Vec<u8>> = vec![Vec::with_capacity(width); right.len()];
    let (mut i, mut j) = (0usize, 0usize);
    for op in ops {
        match op {
            1 => {
                for (row, cells) in left_rows.iter_mut().enumerate() {
                    cells.push(left[row][i]);
                }
                for (row, cells) in right_rows.iter_mut().enumerate() {
                    cells.push(right[row][j]);
                }
                i += 1;
                j += 1;
            }
            2 => {
                for (row, cells) in left_rows.iter_mut().enumerate() {
                    cells.push(left[row][i]);
                }
                for cells in right_rows.iter_mut() {
                    cells.push(b'-');
                }
                i += 1;
            }
            _ => {
                for cells in left_rows.iter_mut() {
                    cells.push(b'-');
                }
                for (row, cells) in right_rows.iter_mut().enumerate() {
                    cells.push(right[row][j]);
                }
                j += 1;
            }
        }
    }
    (left_rows, right_rows)
}

/// Sum-of-pairs score of a whole block: every pair of rows, every column.
fn sp_score(rows: &[Vec<u8>], scoring: Scoring) -> i32 {
    let mut total = 0;
    for (index, row) in rows.iter().enumerate() {
        for other in &rows[index + 1..] {
            for (a, b) in row.iter().zip(other) {
                total += pair_columns(*a, *b, scoring);
            }
        }
    }
    total
}

/// The two blocks whose members are closest on average.
///
/// Ties go to the first pair in list order, so a fixed input always yields one
/// guide tree and therefore one trace.
fn closest_pair(blocks: &[Block], scores: &[i32], count: usize) -> (usize, usize) {
    let mut best = (0, 1);
    let mut best_mean = f64::NEG_INFINITY;
    for a in 0..blocks.len() {
        for b in (a + 1)..blocks.len() {
            let mut total = 0i64;
            for &i in &blocks[a].members {
                for &j in &blocks[b].members {
                    total += i64::from(scores[i * count + j]);
                }
            }
            let pairs = (blocks[a].members.len() * blocks[b].members.len()) as f64;
            let mean = total as f64 / pairs;
            if mean > best_mean {
                best_mean = mean;
                best = (a, b);
            }
        }
    }
    best
}

/// Builds the multiple alignment of `seqs` by progressive alignment.
///
/// At least one sequence is required; a single sequence is a block of one with
/// no merges. The guide tree and every tie inside it are deterministic, so the
/// same input always produces the same trace.
pub fn align_many(seqs: &[Sequence], scoring: Scoring) -> MsaTrace {
    assert!(
        !seqs.is_empty(),
        "multiple alignment needs at least one sequence"
    );
    let residues: Vec<&[u8]> = seqs.iter().map(|s| s.residues()).collect();
    let count = seqs.len();

    let mut scores = vec![0i32; count * count];
    for i in 0..count {
        for j in (i + 1)..count {
            let score = pairwise_score(residues[i], residues[j], scoring);
            scores[i * count + j] = score;
            scores[j * count + i] = score;
        }
    }

    let mut blocks: Vec<Block> = (0..count)
        .map(|index| Block {
            members: vec![index],
            rows: vec![residues[index].to_vec()],
        })
        .collect();
    let mut steps: Vec<MergeStep> = Vec::with_capacity(count.saturating_sub(1));

    while blocks.len() > 1 {
        let (a, b) = closest_pair(&blocks, &scores, count);
        let second = blocks.remove(b);
        let first = blocks.remove(a);
        // Always name the earlier sequence's block first, so the narration of a
        // merge does not depend on which slot the pair happened to occupy.
        let (first, second) = if first.members[0] <= second.members[0] {
            (first, second)
        } else {
            (second, first)
        };

        let (first_rows, second_rows) =
            align_profiles(&first.rows, &second.rows, scoring);

        let mut tagged: Vec<(usize, Vec<u8>)> = first
            .members
            .iter()
            .copied()
            .zip(first_rows)
            .chain(second.members.iter().copied().zip(second_rows))
            .collect();
        tagged.sort_by_key(|(seq, _)| *seq);
        let (members, rows): (Vec<usize>, Vec<Vec<u8>>) = tagged.into_iter().unzip();

        let mut snapshot: Vec<String> = residues
            .iter()
            .map(|residue| String::from_utf8_lossy(residue).into_owned())
            .collect();
        for (row, seq) in rows.iter().zip(&members) {
            snapshot[*seq] = String::from_utf8_lossy(row).into_owned();
        }

        steps.push(MergeStep {
            left: first.members,
            right: second.members,
            score: sp_score(&rows, scoring),
            rows: snapshot,
        });
        blocks.push(Block { members, rows });
    }

    let rows = blocks
        .pop()
        .map(|block| block.rows)
        .unwrap_or_else(|| residues.iter().map(|residue| residue.to_vec()).collect());
    let columns = rows.first().map_or(0, |row| row.len());
    let mut covered = vec![0usize; columns];
    let mut conserved = vec![false; columns];
    for column in 0..columns {
        let first = rows[0][column];
        covered[column] = rows.iter().filter(|row| row[column] != b'-').count();
        conserved[column] = first != b'-' && rows.iter().all(|row| row[column] == first);
    }

    MsaTrace {
        names: seqs.iter().map(|s| s.name().to_owned()).collect(),
        initial: residues
            .iter()
            .map(|r| String::from_utf8_lossy(r).into_owned())
            .collect(),
        steps,
        rows: rows_text(&rows),
        columns,
        covered,
        conserved,
    }
}

/// Rows as strings, gaps included.
fn rows_text(rows: &[Vec<u8>]) -> Vec<String> {
    rows.iter()
        .map(|row| String::from_utf8_lossy(row).into_owned())
        .collect()
}

/// A set of sequences for the multiple-alignment scene.
pub struct MsaExample {
    /// Stable identifier used by `--example` and the CLI tools.
    pub id: &'static str,
    /// Chinese title.
    pub zh: &'static str,
    /// English title.
    pub en: &'static str,
    /// Sequences in display order: name and residues.
    pub seqs: &'static [(&'static str, &'static str)],
}

impl MsaExample {
    /// Builds the sequences of this example.
    pub fn sequences(&self) -> Vec<Sequence> {
        self.seqs
            .iter()
            .map(|(name, text)| {
                Sequence::new(*name, text).expect("built-in example is valid")
            })
            .collect()
    }

    /// Builds the alignment trace of this example.
    pub fn trace(&self, scoring: Scoring) -> MsaTrace {
        align_many(&self.sequences(), scoring)
    }
}

/// Multiple-alignment examples, shortest block first.
pub static EXAMPLES: &[MsaExample] = &[
    MsaExample {
        id: "msa-reads",
        zh: "四条测序片段",
        en: "Four reads",
        seqs: &[
            ("read1", "ACGTACGTAC"),
            ("read2", "ACGTAACGTAC"),
            ("read3", "ACGTACGTAG"),
            ("read4", "ACGTTCGTAC"),
        ],
    },
    MsaExample {
        id: "msa-protein",
        zh: "三条蛋白",
        en: "Three proteins",
        seqs: &[
            ("alpha", "MKTAYIAK"),
            ("beta", "MKTAYIAKQ"),
            ("gamma", "MKSAYIAK"),
        ],
    },
];

/// Looks up a multiple-alignment example by identifier.
pub fn example(id: &str) -> Option<&'static MsaExample> {
    EXAMPLES.iter().find(|entry| entry.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seq(name: &str, text: &str) -> Sequence {
        Sequence::new(name, text).unwrap()
    }

    #[test]
    fn every_example_produces_a_rectangular_block() {
        for entry in EXAMPLES {
            let trace = entry.trace(Scoring::default());
            assert_eq!(trace.rows.len(), entry.seqs.len(), "{}", entry.id);
            assert_eq!(trace.merge_steps(), entry.seqs.len() - 1, "{}", entry.id);
            let width = trace.rows[0].len();
            assert!(width > 0);
            for row in &trace.rows {
                assert_eq!(row.len(), width, "{} has a ragged row", entry.id);
            }
            assert_eq!(trace.columns, width);
            assert_eq!(trace.covered.len(), width);
            assert_eq!(trace.conserved.len(), width);
        }
    }

    #[test]
    fn merging_never_touches_the_original_residues() {
        for entry in EXAMPLES {
            let trace = entry.trace(Scoring::default());
            for (row, (_, text)) in trace.rows.iter().zip(entry.seqs) {
                let stripped: String = row.chars().filter(|c| *c != '-').collect();
                assert_eq!(&stripped, text, "{}", entry.id);
            }
        }
    }

    #[test]
    fn every_merge_joins_two_disjoint_blocks() {
        for entry in EXAMPLES {
            let trace = entry.trace(Scoring::default());
            for step in &trace.steps {
                // Blocks are named earlier-first and never overlap.
                assert!(step.left[0] < step.right[0], "{}", entry.id);
                assert!(!step.left.is_empty() && !step.right.is_empty());
                assert!(
                    step.left.iter().all(|seq| !step.right.contains(seq)),
                    "{}",
                    entry.id
                );
                assert!(step.merged() >= 2, "{}", entry.id);
            }
            // The last merge of a binary guide tree brings everyone together.
            let last = trace.steps.last().unwrap();
            for seq in 0..entry.seqs.len() {
                assert!(last.contains(seq), "{} left {seq} out", entry.id);
            }
        }
    }

    #[test]
    fn the_closest_pair_merges_first() {
        let seqs = example("msa-reads").unwrap().sequences();
        let trace = align_many(&seqs, Scoring::default());
        let mut best = (0, 1);
        let mut best_score = i32::MIN;
        for i in 0..seqs.len() {
            for j in (i + 1)..seqs.len() {
                let here = pairwise_score(
                    seqs[i].residues(),
                    seqs[j].residues(),
                    Scoring::default(),
                );
                if here > best_score {
                    best_score = here;
                    best = (i, j);
                }
            }
        }
        let first = &trace.steps[0];
        assert_eq!((first.left[0], first.right[0]), best);
    }

    #[test]
    fn a_block_is_aligned_as_a_whole() {
        // Two close pairs: the guide tree must build (1,2) and (3,4) first, then
        // merge the two finished blocks instead of splicing rows one by one.
        let trace = align_many(
            &[
                seq("a", "ACGTACGT"),
                seq("b", "ACGTACGT"),
                seq("c", "TTTTGGGG"),
                seq("d", "TTTTGGGG"),
            ],
            Scoring::default(),
        );
        assert_eq!(trace.steps.len(), 3);
        assert_eq!(
            (trace.steps[0].left.len(), trace.steps[0].right.len()),
            (1, 1)
        );
        assert_eq!(
            (trace.steps[1].left.len(), trace.steps[1].right.len()),
            (1, 1)
        );
        let last = &trace.steps[2];
        assert_eq!((last.left.len(), last.right.len()), (2, 2));
        assert_eq!(last.merged(), 4);
    }

    #[test]
    fn the_block_only_grows() {
        let trace = example("msa-reads").unwrap().trace(Scoring::default());
        let mut width = 0;
        for step in &trace.steps {
            assert_eq!(step.rows.len(), trace.rows.len());
            assert!(step.width() >= width);
            width = step.width();
        }
        assert_eq!(width, trace.columns);
    }

    #[test]
    fn a_shared_core_is_reported_as_conserved() {
        let trace = align_many(
            &[seq("a", "AACCGG"), seq("b", "AATCGG"), seq("c", "AACCGG")],
            Scoring::default(),
        );
        assert_eq!(trace.columns, 6);
        assert_eq!(trace.conserved_count(), 5);
        assert!(!trace.conserved[2]);
        assert_eq!(trace.covered, vec![3, 3, 3, 3, 3, 3]);
    }

    #[test]
    fn identical_sequences_need_no_gaps() {
        let trace = align_many(
            &[seq("a", "ACGT"), seq("b", "ACGT"), seq("c", "ACGT")],
            Scoring::default(),
        );
        assert_eq!(trace.columns, 4);
        assert_eq!(trace.conserved_count(), 4);
        // Three identical rows: three pairs, four columns, one point each.
        assert_eq!(trace.steps.last().unwrap().score, 12);
    }

    #[test]
    fn the_timeline_merges_then_reads_the_columns() {
        let trace = example("msa-protein").unwrap().trace(Scoring::default());
        let merges = trace.merge_steps();
        assert_eq!(trace.timeline_len(), merges + trace.columns + 1);

        // Before any merge every row is still its raw sequence and no row is in
        // a block.
        assert_eq!(trace.rows_at(0), &trace.initial[..]);
        assert!(!trace.is_complete(0));
        assert_eq!(trace.revealed_columns(0), 0);
        assert!(trace.merged_rows(0).iter().all(|merged| !merged));

        // After the last merge the block is rectangular but unread.
        let merged = trace.rows_at(merges);
        assert_eq!(merged, &trace.rows[..]);
        assert!(!trace.is_complete(merges));
        assert_eq!(trace.revealed_columns(merges), 0);
        assert!(trace.merged_rows(merges).iter().all(|merged| *merged));

        // Then one column per tick, up to the whole block.
        assert_eq!(trace.revealed_columns(merges + 1), 1);
        assert_eq!(
            trace.revealed_columns(trace.timeline_len() - 1),
            trace.columns
        );
    }

    #[test]
    fn a_short_sequence_keeps_its_own_width_until_it_merges() {
        let trace = align_many(
            &[
                seq("long", "ACGTACGTAC"),
                seq("short", "ACGTAC"),
                seq("middle", "ACGTAAC"),
            ],
            Scoring::default(),
        );
        for (row, text) in trace.rows.iter().zip(["ACGTACGTAC", "ACGTAC", "ACGTAAC"]) {
            let stripped: String = row.chars().filter(|c| *c != '-').collect();
            assert_eq!(stripped, text);
        }
        // The first step merges two rows; the third one is untouched and still
        // carries its raw text.
        let first = &trace.steps[0];
        let idle = (0..3).find(|seq| !first.contains(*seq)).unwrap();
        assert_eq!(first.rows[idle].len(), trace.initial[idle].len());
    }

    #[test]
    fn one_sequence_is_a_block_of_one() {
        let trace = align_many(&[seq("solo", "ACGT")], Scoring::default());
        assert!(trace.steps.is_empty());
        assert_eq!(trace.columns, 4);
        assert_eq!(trace.conserved_count(), 4);
        assert!(trace.merged_rows(0).is_empty() || !trace.merged_rows(0)[0]);
    }

    #[test]
    fn two_sequences_reproduce_their_pairwise_score() {
        let a = seq("a", "ACGTACGT");
        let b = seq("b", "ACGTAGT");
        let trace = align_many(&[a.clone(), b.clone()], Scoring::default());
        let expected = pairwise_score(a.residues(), b.residues(), Scoring::default());
        assert_eq!(trace.steps.len(), 1);
        assert_eq!(trace.steps[0].score, expected);
    }
}
