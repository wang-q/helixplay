//! Star alignment: several sequences built into one block, one merge at a time.
//!
//! The pairwise tables are the ones the three preceding scenes fill; what is new
//! here is the merge. Pick the sequence that is closest to all the others as the
//! centre, align every other sequence to it, and splice each result into the
//! growing block — widening every existing row wherever the newcomer needs a gap.
//! The replayable unit is that block after each merge, because that is the state
//! a reader wants to look at: one more row, maybe one more column.

use crate::score::Scoring;
use crate::seq::Sequence;

/// One merge: a sequence aligned to the centre and spliced into the block.
#[derive(Clone, Debug)]
pub struct MergeStep {
    /// Index of the sequence this step adds; its row in the block.
    pub seq: usize,
    /// Pairwise alignment against the centre's residues, gaps included:
    /// `(centre, newcomer)`.
    pub pair: (String, String),
    /// Score of that pairwise alignment.
    pub score: i32,
    /// Columns this merge forces into the block.
    pub inserted: usize,
    /// Every row after the merge, in input order. Rows not merged yet are still
    /// unpadded, which is exactly how the viewer draws them.
    pub rows: Vec<String>,
}

impl MergeStep {
    /// Width of the merged block after this step.
    pub fn width(&self) -> usize {
        self.rows.iter().map(|row| row.len()).max().unwrap_or(0)
    }
}

/// Everything the viewer needs to replay one multiple alignment.
#[derive(Clone, Debug)]
pub struct MsaTrace {
    /// Sequence names in input order.
    pub names: Vec<String>,
    /// Row the others were aligned against.
    pub centre: usize,
    /// Total pairwise score of each sequence against all the others; the centre
    /// is the row with the largest total.
    pub similarity: Vec<i32>,
    /// Raw sequences, no padding: the state before any merge.
    pub initial: Vec<String>,
    /// Merges in the order they happen.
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

    /// Which rows are already part of the block at `tick`, in input order.
    ///
    /// The centre is the block's first row, so it is in from the start; a row
    /// the block has not reached yet is still its raw, unaligned string.
    pub fn merged_rows(&self, tick: usize) -> Vec<bool> {
        let mut merged = vec![false; self.names.len()];
        merged[self.centre] = true;
        for step in self.steps.iter().take(tick) {
            merged[step.seq] = true;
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

/// Global alignment of two residue strings with linear gaps.
///
/// Separate from [`crate::align`] on purpose: that one records a replayable
/// table, this one only needs the two aligned strings, and the centre row it is
/// called with may already contain gaps from an earlier merge.
fn pairwise(a: &[u8], b: &[u8], scoring: Scoring) -> (Vec<u8>, Vec<u8>, i32) {
    let rows = a.len() + 1;
    let cols = b.len() + 1;
    let mut score = vec![0i32; rows * cols];
    // 0 border, 1 diagonal, 2 up, 3 left — the same tie order as `align`.
    let mut from = vec![0u8; rows * cols];
    for col in 1..cols {
        score[col] = score[col - 1] + scoring.gap;
        from[col] = 3;
    }
    for row in 1..rows {
        score[row * cols] = score[(row - 1) * cols] + scoring.gap;
        from[row * cols] = 2;
        for col in 1..cols {
            let diag =
                score[(row - 1) * cols + col - 1] + scoring.pair(a[row - 1], b[col - 1]);
            let up = score[(row - 1) * cols + col] + scoring.gap;
            let left = score[row * cols + col - 1] + scoring.gap;
            let (best, step) = if diag >= up && diag >= left {
                (diag, 1)
            } else if up >= left {
                (up, 2)
            } else {
                (left, 3)
            };
            score[row * cols + col] = best;
            from[row * cols + col] = step;
        }
    }

    let (mut top, mut bottom) = (Vec::new(), Vec::new());
    let (mut row, mut col) = (rows - 1, cols - 1);
    while row > 0 || col > 0 {
        match from[row * cols + col] {
            1 => {
                top.push(a[row - 1]);
                bottom.push(b[col - 1]);
                row -= 1;
                col -= 1;
            }
            2 => {
                top.push(a[row - 1]);
                bottom.push(b'-');
                row -= 1;
            }
            _ => {
                top.push(b'-');
                bottom.push(b[col - 1]);
                col -= 1;
            }
        }
    }
    top.reverse();
    bottom.reverse();
    (top, bottom, score[rows * cols - 1])
}

/// Builds the multiple alignment of `seqs` by star alignment.
///
/// Ties for the centre go to the earliest sequence, so a fixed input always
/// yields one trace.
pub fn align_many(seqs: &[Sequence], scoring: Scoring) -> MsaTrace {
    assert!(
        !seqs.is_empty(),
        "multiple alignment needs at least one sequence"
    );
    let residues: Vec<&[u8]> = seqs.iter().map(|s| s.residues()).collect();
    let count = seqs.len();

    let mut similarity = vec![0i32; count];
    for i in 0..count {
        for j in (i + 1)..count {
            let (_, _, score) = pairwise(residues[i], residues[j], scoring);
            similarity[i] += score;
            similarity[j] += score;
        }
    }
    let mut centre = 0;
    for (index, score) in similarity.iter().enumerate() {
        if *score > similarity[centre] {
            centre = index;
        }
    }

    let mut rows: Vec<Vec<u8>> = residues.iter().map(|r| r.to_vec()).collect();
    let mut steps: Vec<MergeStep> = Vec::with_capacity(count.saturating_sub(1));

    // The centre is already in the block; the rest follow in input order.
    for seq in (0..count).filter(|index| *index != centre) {
        let (top, bottom, score) = pairwise(residues[centre], residues[seq], scoring);
        let width = rows[centre].len();
        // Which block column each centre residue sits in. Columns where the
        // centre carries a gap belong to no residue and are copied by position.
        let residue_cols: Vec<usize> = (0..width)
            .filter(|col| rows[centre][*col] != b'-')
            .collect();
        debug_assert_eq!(residue_cols.len(), residues[centre].len());

        // New columns, grouped by the centre residue they sit in front of.
        let mut pending: Vec<Vec<u8>> = vec![Vec::new(); residue_cols.len() + 1];
        let mut aligned: Vec<Option<u8>> = vec![None; residue_cols.len()];
        let mut index = 0;
        for j in 0..top.len() {
            if top[j] == b'-' {
                pending[index].push(bottom[j]);
            } else {
                aligned[index] = Some(bottom[j]).filter(|residue| *residue != b'-');
                index += 1;
            }
        }

        // The newcomer enters as a row of gaps and is filled in column by
        // column, so every row can be copied the same way.
        rows[seq] = vec![b'-'; width];
        let mut widened: Vec<Vec<u8>> = vec![Vec::new(); count];
        let mut column = 0usize;
        for index in 0..=residue_cols.len() {
            let limit = residue_cols.get(index).copied().unwrap_or(width);
            while column < limit {
                for (row, cells) in widened.iter_mut().enumerate() {
                    // A row the block has not reached yet is still shorter than
                    // the block; it holds a placeholder gap until it is merged.
                    cells.push(rows[row].get(column).copied().unwrap_or(b'-'));
                }
                column += 1;
            }
            for &residue in &pending[index] {
                for (row, cells) in widened.iter_mut().enumerate() {
                    cells.push(if row == seq { residue } else { b'-' });
                }
            }
            if index < residue_cols.len() {
                for (row, cells) in widened.iter_mut().enumerate() {
                    cells.push(if row == seq {
                        aligned[index].unwrap_or(b'-')
                    } else {
                        rows[row].get(column).copied().unwrap_or(b'-')
                    });
                }
                column += 1;
            }
        }

        let inserted: usize = pending.iter().map(|group| group.len()).sum();
        rows = widened;
        steps.push(MergeStep {
            seq,
            pair: (
                String::from_utf8_lossy(&top).into_owned(),
                String::from_utf8_lossy(&bottom).into_owned(),
            ),
            score,
            inserted,
            rows: rows_text(&rows),
        });
    }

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
        centre,
        similarity,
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
    fn the_centre_is_the_sequence_closest_to_all_the_others() {
        let trace = example("msa-reads").unwrap().trace(Scoring::default());
        let best = *trace.similarity.iter().max().unwrap();
        assert_eq!(trace.similarity[trace.centre], best);
        // Ties are broken by input order, so the answer is stable.
        let first_best = trace
            .similarity
            .iter()
            .position(|score| *score == best)
            .unwrap();
        assert_eq!(trace.centre, first_best);
    }

    #[test]
    fn one_deletion_widens_the_block_by_one_column() {
        let trace = align_many(
            &[
                seq("a", "ACGTACGT"),
                seq("b", "ACGTAGT"),
                seq("c", "ACGTACGT"),
            ],
            Scoring::default(),
        );
        assert_eq!(trace.columns, 8);
        let gap_columns = trace
            .rows
            .iter()
            .filter(|row| row.as_bytes()[0] != b'-' && row.contains('-'))
            .count();
        assert_eq!(gap_columns, 1);
        assert_eq!(trace.covered.iter().filter(|n| **n < 3).count(), 1);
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
        assert!(trace.steps.iter().all(|step| step.inserted == 0));
    }

    #[test]
    fn the_timeline_merges_then_reads_the_columns() {
        let trace = example("msa-protein").unwrap().trace(Scoring::default());
        let merges = trace.merge_steps();
        assert_eq!(trace.timeline_len(), merges + trace.columns + 1);

        // Before any merge every row is still its raw sequence.
        assert_eq!(trace.rows_at(0), &trace.initial[..]);
        assert!(!trace.is_complete(0));
        assert_eq!(trace.revealed_columns(0), 0);

        // After the last merge the block is rectangular but unread.
        let merged = trace.rows_at(merges);
        assert_eq!(merged, &trace.rows[..]);
        assert!(!trace.is_complete(merges));
        assert_eq!(trace.revealed_columns(merges), 0);

        // Then one column per tick, up to the whole block.
        assert_eq!(trace.revealed_columns(merges + 1), 1);
        assert_eq!(
            trace.revealed_columns(trace.timeline_len() - 1),
            trace.columns
        );
    }

    #[test]
    fn merging_keeps_the_row_count_and_grows_the_width() {
        let trace = example("msa-reads").unwrap().trace(Scoring::default());
        let mut width = 0;
        for step in &trace.steps {
            assert_eq!(step.rows.len(), trace.rows.len());
            assert!(step.width() >= width);
            // The newcomer is padded like every other row by the end of the step.
            assert_eq!(step.rows[step.seq].len(), step.width());
            width = step.width();
        }
        assert_eq!(width, trace.columns);
    }

    #[test]
    fn a_short_sequence_merges_into_a_long_centre() {
        // The centre is the longest here, so the very first merge has to pad a
        // row that is shorter than the block.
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
    }

    #[test]
    fn one_sequence_is_a_block_of_one() {
        let trace = align_many(&[seq("solo", "ACGT")], Scoring::default());
        assert!(trace.steps.is_empty());
        assert_eq!(trace.columns, 4);
        assert_eq!(trace.conserved_count(), 4);
    }
}
