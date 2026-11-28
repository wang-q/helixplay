//! Pairwise alignment recorded as a replayable fill trace.
//!
//! The demos never show only the final table: they replay how each cell was
//! filled and then walk the traceback. Both phases are stored as ordered data,
//! so the viewer can seek anywhere without re-running the recurrence.

use crate::score::Scoring;
use crate::seq::Sequence;

/// Which recurrence fills the table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AlignMode {
    /// Needleman-Wunsch: every residue is aligned, borders pay the gap penalty.
    #[default]
    Global,
    /// Smith-Waterman: negative scores reset to zero, the best cell ends the trace.
    Local,
}

impl AlignMode {
    /// Short label for the viewer.
    pub fn tag(self) -> &'static str {
        match self {
            AlignMode::Global => "NW",
            AlignMode::Local => "SW",
        }
    }
}

/// Where a cell's score came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepFrom {
    /// First row or column: the cumulative gap penalty.
    Border,
    /// From the cell up-left (residues aligned).
    Diag,
    /// From the cell above (gap in the second sequence).
    Up,
    /// From the cell to the left (gap in the first sequence).
    Left,
    /// Local alignment restart; the cell is zero and starts nothing.
    Zero,
}

/// One filled cell, in fill order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlignStep {
    /// Table row; `0` is the gap-only border.
    pub row: usize,
    /// Table column; `0` is the gap-only border.
    pub col: usize,
    /// Score written into the cell.
    pub value: i32,
    /// Which neighbour won.
    pub from: StepFrom,
    /// The three candidates before picking, as `[diag, up, left]`.
    pub candidates: Option<[i32; 3]>,
}

/// One column of the resulting alignment; `None` is a gap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Column {
    /// Residue from the first sequence.
    pub a: Option<u8>,
    /// Residue from the second sequence.
    pub b: Option<u8>,
}

impl Column {
    /// True when both sides carry the same residue.
    pub fn is_match(&self) -> bool {
        matches!((self.a, self.b), (Some(a), Some(b)) if a == b)
    }

    /// True when either side is a gap.
    pub fn is_gap(&self) -> bool {
        self.a.is_none() || self.b.is_none()
    }

    /// First row character, `-` for a gap.
    pub fn a_char(&self) -> char {
        self.a.map_or('-', |r| r as char)
    }

    /// Second row character, `-` for a gap.
    pub fn b_char(&self) -> char {
        self.b.map_or('-', |r| r as char)
    }
}

/// Summary numbers shown in the HUD once the traceback finishes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AlignStats {
    /// Columns where both residues agree.
    pub matches: usize,
    /// Columns where both residues differ.
    pub mismatches: usize,
    /// Columns holding a gap.
    pub gaps: usize,
    /// Columns in the alignment.
    pub columns: usize,
}

impl AlignStats {
    /// Matches over alignment length, `0.0` for an empty alignment.
    pub fn identity(&self) -> f32 {
        if self.columns == 0 {
            0.0
        } else {
            self.matches as f32 / self.columns as f32
        }
    }
}

/// Everything the viewer needs to replay one alignment.
#[derive(Clone, Debug)]
pub struct AlignTrace {
    /// First sequence (rows).
    pub a: Sequence,
    /// Second sequence (columns).
    pub b: Sequence,
    /// Recurrence used.
    pub mode: AlignMode,
    /// Scoring scheme used.
    pub scoring: Scoring,
    /// Table width, `b.len() + 1`.
    pub cols: usize,
    /// Table height, `a.len() + 1`.
    pub rows: usize,
    /// Final scores, row-major.
    table: Vec<i32>,
    /// Fill order index for each cell, row-major.
    order: Vec<u32>,
    /// Which neighbour each cell came from, row-major.
    froms: Vec<StepFrom>,
    /// Filled cells in fill order.
    pub steps: Vec<AlignStep>,
    /// Cell the traceback starts from.
    pub best_cell: (usize, usize),
    /// Score at `best_cell`.
    pub best_score: i32,
    /// Traceback cells, from the start of the alignment to `best_cell`.
    pub path: Vec<(usize, usize)>,
    /// Columns produced up to and including each path cell.
    marks: Vec<usize>,
    /// Aligned columns in reading order.
    pub columns: Vec<Column>,
    /// Summary numbers.
    pub stats: AlignStats,
}

/// Fills a table, then walks the traceback. Deterministic: ties prefer the
/// diagonal, then the cell above, then the cell to the left.
pub fn align(
    a: &Sequence,
    b: &Sequence,
    mode: AlignMode,
    scoring: Scoring,
) -> AlignTrace {
    let rows = a.len() + 1;
    let cols = b.len() + 1;
    let mut table = vec![0i32; rows * cols];
    let mut froms = vec![StepFrom::Border; rows * cols];
    let mut order = vec![0u32; rows * cols];
    let mut steps = Vec::with_capacity(rows * cols);

    let border_value = |gap_index: usize| match mode {
        AlignMode::Global => scoring.gap * gap_index as i32,
        AlignMode::Local => 0,
    };

    for col in 0..cols {
        let value = border_value(col);
        table[col] = value;
        order[col] = steps.len() as u32;
        steps.push(AlignStep {
            row: 0,
            col,
            value,
            from: StepFrom::Border,
            candidates: None,
        });
    }

    for row in 1..rows {
        let base = row * cols;
        let value = border_value(row);
        table[base] = value;
        order[base] = steps.len() as u32;
        steps.push(AlignStep {
            row,
            col: 0,
            value,
            from: StepFrom::Border,
            candidates: None,
        });

        for col in 1..cols {
            let diag = table[base - cols + col - 1]
                + scoring.pair(a.residue(row - 1), b.residue(col - 1));
            let up = table[base - cols + col] + scoring.gap;
            let left = table[base + col - 1] + scoring.gap;
            let (value, from) = pick(diag, up, left, mode);
            let index = base + col;
            table[index] = value;
            froms[index] = from;
            order[index] = steps.len() as u32;
            steps.push(AlignStep {
                row,
                col,
                value,
                from,
                candidates: Some([diag, up, left]),
            });
        }
    }

    let best_cell = match mode {
        AlignMode::Global => (rows - 1, cols - 1),
        AlignMode::Local => {
            let mut best = (0usize, 0usize);
            let mut best_value = 0;
            for row in 1..rows {
                for col in 1..cols {
                    let value = table[row * cols + col];
                    if value > best_value {
                        best_value = value;
                        best = (row, col);
                    }
                }
            }
            best
        }
    };
    let best_score = table[best_cell.0 * cols + best_cell.1];

    let mut path = Vec::new();
    if best_score > 0 || mode == AlignMode::Global {
        let mut cell = best_cell;
        loop {
            let from = froms[cell.0 * cols + cell.1];
            if from == StepFrom::Zero {
                break;
            }
            path.push(cell);
            if from == StepFrom::Border {
                break;
            }
            cell = match from {
                StepFrom::Diag => (cell.0 - 1, cell.1 - 1),
                StepFrom::Up => (cell.0 - 1, cell.1),
                StepFrom::Left => (cell.0, cell.1 - 1),
                StepFrom::Zero | StepFrom::Border => break,
            };
        }
    }
    path.reverse();

    // One column per traceback cell, derived from the step that filled it. The
    // origin cell of a global alignment filled nothing, so it contributes none;
    // a local alignment starts on a filled cell and its first column counts.
    let mut columns = Vec::with_capacity(path.len());
    let mut marks = Vec::with_capacity(path.len());
    for &(row, col) in &path {
        match froms[row * cols + col] {
            StepFrom::Diag => columns.push(Column {
                a: Some(a.residue(row - 1)),
                b: Some(b.residue(col - 1)),
            }),
            StepFrom::Up => columns.push(Column {
                a: Some(a.residue(row - 1)),
                b: None,
            }),
            StepFrom::Left => columns.push(Column {
                a: None,
                b: Some(b.residue(col - 1)),
            }),
            StepFrom::Border | StepFrom::Zero => {}
        }
        marks.push(columns.len());
    }

    let mut stats = AlignStats {
        matches: 0,
        mismatches: 0,
        gaps: 0,
        columns: columns.len(),
    };
    for column in &columns {
        if column.is_gap() {
            stats.gaps += 1;
        } else if column.is_match() {
            stats.matches += 1;
        } else {
            stats.mismatches += 1;
        }
    }

    AlignTrace {
        a: a.clone(),
        b: b.clone(),
        mode,
        scoring,
        cols,
        rows,
        table,
        order,
        froms,
        steps,
        best_cell,
        best_score,
        path,
        marks,
        columns,
        stats,
    }
}

/// Picks the winner among the three candidates, preferring the diagonal.
fn pick(diag: i32, up: i32, left: i32, mode: AlignMode) -> (i32, StepFrom) {
    let best = diag.max(up).max(left);
    if mode == AlignMode::Local && best <= 0 {
        return (0, StepFrom::Zero);
    }
    if diag >= up && diag >= left {
        (diag, StepFrom::Diag)
    } else if up >= left {
        (up, StepFrom::Up)
    } else {
        (left, StepFrom::Left)
    }
}

impl AlignTrace {
    /// Number of cells the fill phase visits.
    pub fn fill_steps(&self) -> usize {
        self.steps.len()
    }

    /// Total ticks: filling, then one tick per traceback cell.
    pub fn timeline_len(&self) -> usize {
        self.steps.len() + self.path.len()
    }

    /// Final score of a cell.
    pub fn value(&self, row: usize, col: usize) -> i32 {
        self.table[row * self.cols + col]
    }

    /// True when the table holds edit costs, so the numbers shown to the reader
    /// are `-value`.
    pub fn is_edit(&self) -> bool {
        self.scoring.is_edit()
    }

    /// Cost of a cell: the score negated under the unit-cost scheme.
    pub fn cost(&self, row: usize, col: usize) -> i32 {
        -self.value(row, col)
    }

    /// Which neighbour the cell was computed from.
    pub fn from_of(&self, row: usize, col: usize) -> StepFrom {
        self.froms[row * self.cols + col]
    }

    /// Edit distance between the two full sequences, i.e. the cost of the last
    /// cell. Meaningful only for the unit-cost scheme.
    pub fn best_cost(&self) -> i32 {
        -self.best_score
    }

    /// Edit operations of the finished alignment, as
    /// `(substitutions, deletions, insertions)`. A deletion drops a residue of
    /// the first sequence, an insertion adds one from the second.
    pub fn edit_ops(&self) -> (usize, usize, usize) {
        let mut substitutions = 0;
        let mut deletions = 0;
        let mut insertions = 0;
        for column in &self.columns {
            match (column.a, column.b) {
                (Some(a), Some(b)) if a != b => substitutions += 1,
                (Some(_), None) => deletions += 1,
                (None, Some(_)) => insertions += 1,
                _ => {}
            }
        }
        (substitutions, deletions, insertions)
    }

    /// Fill-order index of a cell.
    pub fn step_of(&self, row: usize, col: usize) -> usize {
        self.order[row * self.cols + col] as usize
    }

    /// Cell filled by `step`, or `None` past the end.
    pub fn cell_of(&self, step: usize) -> Option<(usize, usize)> {
        self.steps.get(step).map(|s| (s.row, s.col))
    }

    /// Highest score written so far, used by the HUD during the fill phase.
    pub fn running_best(&self, step: usize) -> i32 {
        self.steps
            .iter()
            .take(step.saturating_add(1))
            .map(|s| s.value)
            .max()
            .unwrap_or(0)
    }

    /// How many traceback cells are visible at `tick`.
    ///
    /// The last fill step already shows a complete table, so the first
    /// traceback cell appears on the tick right after it.
    pub fn revealed_path(&self, tick: usize) -> &[(usize, usize)] {
        let shown = tick
            .saturating_add(1)
            .saturating_sub(self.steps.len())
            .min(self.path.len());
        &self.path[..shown]
    }

    /// How many aligned columns are visible at `tick`.
    ///
    /// The global origin cell carries no column, so this can lag the number of
    /// revealed cells by one.
    pub fn revealed_columns(&self, tick: usize) -> usize {
        let shown = self.revealed_path(tick).len();
        if shown == 0 { 0 } else { self.marks[shown - 1] }
    }

    /// The two aligned rows as text, gaps included.
    pub fn rows_text(&self) -> (String, String) {
        let mut top = String::with_capacity(self.columns.len());
        let mut bottom = String::with_capacity(self.columns.len());
        for column in &self.columns {
            top.push(column.a_char());
            bottom.push(column.b_char());
        }
        (top, bottom)
    }
}

/// A named pair of sequences: the data behind one alignment example.
pub struct PairExample {
    /// Stable identifier used by `--example` and the CLI tools.
    pub id: &'static str,
    /// Chinese title.
    pub zh: &'static str,
    /// English title.
    pub en: &'static str,
    /// First record: name and residues.
    pub a: (&'static str, &'static str),
    /// Second record: name and residues.
    pub b: (&'static str, &'static str),
}

impl PairExample {
    /// Builds the trace for this example.
    pub fn trace(&self, mode: AlignMode, scoring: Scoring) -> AlignTrace {
        let a = Sequence::new(self.a.0, self.a.1).expect("built-in example is valid");
        let b = Sequence::new(self.b.0, self.b.1).expect("built-in example is valid");
        align(&a, &b, mode, scoring)
    }
}

/// Alignment examples, shortest first.
pub static EXAMPLES: &[PairExample] = &[
    PairExample {
        id: "dna-global",
        zh: "DNA · 全局比对",
        en: "DNA · global",
        a: ("seq1", "GATTACA"),
        b: ("seq2", "GCATGCA"),
    },
    PairExample {
        id: "dna-local",
        zh: "DNA · 局部比对",
        en: "DNA · local",
        a: ("read1", "TTACGTAA"),
        b: ("read2", "GGACGTCC"),
    },
    PairExample {
        id: "protein",
        zh: "蛋白 · 全局比对",
        en: "Protein · global",
        a: ("HEAGAWGHE", "HEAGAWGHEE"),
        b: ("PAWHEAE", "PAWHEAE"),
    },
    PairExample {
        id: "dna-long",
        zh: "DNA · 较长序列",
        en: "DNA · longer pair",
        a: ("gene-a", "ACGTTGCAGATTACAGGCTA"),
        b: ("gene-b", "ACGTTGCAGTTTACAGCTA"),
    },
];

/// Looks up an alignment example by identifier.
pub fn example(id: &str) -> Option<&'static PairExample> {
    EXAMPLES.iter().find(|entry| entry.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seq::Sequence;

    #[test]
    fn every_example_builds_a_trace() {
        for entry in EXAMPLES {
            let trace = entry.trace(AlignMode::Global, Scoring::default());
            assert!(!trace.columns.is_empty(), "{} has no alignment", entry.id);
            assert_eq!(trace.stats.columns, trace.columns.len());
        }
    }

    #[test]
    fn the_local_example_finds_a_shorter_core_than_global() {
        let entry = example("dna-local").unwrap();
        let global = entry.trace(AlignMode::Global, Scoring::default());
        let local = entry.trace(AlignMode::Local, Scoring::default());
        assert!(local.stats.columns < global.stats.columns);
        assert!(local.stats.identity() >= global.stats.identity());
    }

    fn seq(name: &str, text: &str) -> Sequence {
        Sequence::new(name, text).unwrap()
    }

    #[test]
    fn identical_sequences_align_without_gaps() {
        let trace = align(
            &seq("a", "ACGT"),
            &seq("b", "ACGT"),
            AlignMode::Global,
            Scoring::default(),
        );
        assert_eq!(trace.best_score, 4);
        assert_eq!(trace.stats.gaps, 0);
        assert_eq!(trace.stats.identity(), 1.0);
        assert_eq!(trace.rows_text(), ("ACGT".into(), "ACGT".into()));
    }

    #[test]
    fn global_alignment_places_one_gap_for_a_deletion() {
        let trace = align(
            &seq("a", "ACGT"),
            &seq("b", "AGT"),
            AlignMode::Global,
            Scoring::default(),
        );
        // Three matches minus one gap.
        assert_eq!(trace.best_score, 2);
        assert_eq!(trace.columns.len(), 4);
        assert_eq!(trace.stats.gaps, 1);
        let (top, bottom) = trace.rows_text();
        assert_eq!(top, "ACGT");
        assert_eq!(bottom, "A-GT");
        assert!((trace.stats.identity() - 0.75).abs() < 1e-6);
    }

    #[test]
    fn borders_carry_the_cumulative_gap_penalty() {
        let trace = align(
            &seq("a", "AC"),
            &seq("b", "A"),
            AlignMode::Global,
            Scoring::default(),
        );
        assert_eq!(trace.value(0, 0), 0);
        assert_eq!(trace.value(0, 1), -1);
        assert_eq!(trace.value(1, 0), -1);
        assert_eq!(trace.value(2, 0), -2);
        assert_eq!(trace.stats.columns, 2);
    }

    #[test]
    fn local_alignment_finds_the_shared_core() {
        let trace = align(
            &seq("a", "TTACGTAA"),
            &seq("b", "GGACGTCC"),
            AlignMode::Local,
            Scoring::default(),
        );
        assert_eq!(trace.best_score, 4);
        assert_eq!(trace.rows_text(), ("ACGT".into(), "ACGT".into()));
        assert_eq!(trace.stats.identity(), 1.0);
        assert_eq!(trace.revealed_columns(usize::MAX), 4);
        // The zero cells that precede the hit are not part of the alignment.
        assert!(trace.path.iter().all(|(r, c)| *r > 0 && *c > 0));
    }

    #[test]
    fn local_alignment_of_unrelated_sequences_is_empty() {
        let trace = align(
            &seq("a", "AAAA"),
            &seq("b", "TTTTT"),
            AlignMode::Local,
            Scoring::default(),
        );
        assert_eq!(trace.best_score, 0);
        assert!(trace.path.is_empty());
        assert!(trace.columns.is_empty());
        assert_eq!(trace.stats.identity(), 0.0);
    }

    #[test]
    fn every_cell_is_filled_exactly_once() {
        let trace = align(
            &seq("a", "GATTACA"),
            &seq("b", "GCATGCU"),
            AlignMode::Global,
            Scoring::default(),
        );
        assert_eq!(trace.fill_steps(), trace.rows * trace.cols);
        let mut seen = vec![false; trace.rows * trace.cols];
        for step in 0..trace.fill_steps() {
            let (row, col) = trace.cell_of(step).unwrap();
            let index = row * trace.cols + col;
            assert!(!seen[index], "cell {row},{col} filled twice");
            seen[index] = true;
            assert_eq!(trace.step_of(row, col), step);
        }
        assert!(seen.iter().all(|hit| *hit));
    }

    #[test]
    fn traceback_chain_is_contiguous() {
        let trace = align(
            &seq("a", "GATTACA"),
            &seq("b", "GCATGCU"),
            AlignMode::Global,
            Scoring::default(),
        );
        for pair in trace.path.windows(2) {
            let (r0, c0) = pair[0];
            let (r1, c1) = pair[1];
            assert!(r1 >= r0 && c1 >= c0);
            assert!(r1 - r0 <= 1 && c1 - c0 <= 1);
            assert_ne!((r0, c0), (r1, c1));
        }
        assert_eq!(*trace.path.first().unwrap(), (0, 0));
        assert_eq!(*trace.path.last().unwrap(), trace.best_cell);
        assert_eq!(trace.columns.len() + 1, trace.path.len());
    }

    #[test]
    fn score_equals_the_sum_of_column_scores() {
        let scoring = Scoring::default();
        let trace = align(
            &seq("a", "GATTACA"),
            &seq("b", "GCATGCU"),
            AlignMode::Global,
            scoring,
        );
        let total: i32 = trace.columns.iter().map(|c| scoring.column(c.a, c.b)).sum();
        assert_eq!(total, trace.best_score);
    }

    #[test]
    fn timeline_reveals_the_path_after_the_fill() {
        let trace = align(
            &seq("a", "ACGT"),
            &seq("b", "AGT"),
            AlignMode::Global,
            Scoring::default(),
        );
        assert_eq!(trace.revealed_path(trace.fill_steps() - 1).len(), 0);
        assert_eq!(trace.revealed_path(trace.fill_steps()).len(), 1);
        assert_eq!(trace.revealed_path(trace.fill_steps() + 1).len(), 2);
        assert_eq!(trace.revealed_path(usize::MAX).len(), trace.path.len());
        assert_eq!(trace.timeline_len(), trace.fill_steps() + trace.path.len());
        let last = trace.timeline_len() - 1;
        assert_eq!(trace.revealed_columns(last), trace.columns.len());
    }

    #[test]
    fn identical_sequences_have_zero_edit_distance() {
        let trace = align(
            &seq("a", "ACGT"),
            &seq("b", "ACGT"),
            AlignMode::Global,
            Scoring::edit(),
        );
        assert!(trace.is_edit());
        assert_eq!(trace.best_cost(), 0);
        assert_eq!(trace.cost(0, 0), 0);
        assert_eq!(trace.edit_ops(), (0, 0, 0));
    }

    #[test]
    fn edit_distance_counts_one_edit_per_operation() {
        // The classic word pair: kitten -> sitting needs 3 edits.
        let trace = align(
            &seq("a", "KITTEN"),
            &seq("b", "SITTING"),
            AlignMode::Global,
            Scoring::edit(),
        );
        assert_eq!(trace.best_cost(), 3);
        let (substitutions, deletions, insertions) = trace.edit_ops();
        assert_eq!(substitutions + deletions + insertions, 3);
    }

    #[test]
    fn the_lecture_example_costs_two() {
        // ABBA -> ACA, the table worked through in the reference notes.
        let trace = align(
            &seq("a", "ABBA"),
            &seq("b", "ACA"),
            AlignMode::Global,
            Scoring::edit(),
        );
        assert_eq!(trace.best_cost(), 2);
        assert_eq!(trace.rows_text(), ("ABBA".into(), "A-CA".into()));
    }

    #[test]
    fn bordered_costs_follow_the_number_of_leading_edits() {
        let trace = align(
            &seq("a", "AC"),
            &seq("b", "GC"),
            AlignMode::Global,
            Scoring::edit(),
        );
        assert_eq!(trace.cost(0, 0), 0);
        assert_eq!(trace.cost(0, 2), 2);
        assert_eq!(trace.cost(2, 0), 2);
        assert_eq!(trace.best_cost(), 1);
    }
}
