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
    /// Prefix alignment: borders and recurrence as global, but the trace starts
    /// at the best cell anywhere, so either end of the pair may go unused.
    Prefix,
    /// Smith-Waterman: negative scores reset to zero, the best cell ends the trace.
    Local,
}

impl AlignMode {
    /// Short label for the viewer.
    pub fn tag(self) -> &'static str {
        match self {
            AlignMode::Global => "NW",
            AlignMode::Prefix => "prefix",
            AlignMode::Local => "SW",
        }
    }
}

/// How a run of gap columns is priced.
///
/// Linear is the basics model: every gap column costs the same, so two gaps of
/// one residue cost the same as one gap of two. Affine charges for the run once
/// and then per extra column, which is why real aligners pay more to open a gap
/// than to lengthen one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GapCost {
    /// Every gap column costs `Scoring::gap`.
    #[default]
    Linear,
    /// The first column of a run pays `open`, every further column `extend`.
    /// Both are negative, like `Scoring::gap`.
    Affine {
        /// Penalty for starting a gap run.
        open: i32,
        /// Penalty for each extra column of a gap run.
        extend: i32,
    },
}

impl GapCost {
    /// The demo setting: open `-3`, extend `-1`. A one-column gap is worse than
    /// a mismatch, a long gap is cheaper than several short ones.
    pub fn affine() -> Self {
        Self::Affine {
            open: -3,
            extend: -1,
        }
    }

    /// Price lists the alignment screen's second button walks: every column the same,
    /// the demo's steep opening, then an opening cheap enough that two short
    /// runs beat one long one. The third entry exists to show that the numbers,
    /// not the word "affine", decide whether runs merge.
    pub const PRESETS: [Self; 3] = [
        Self::Linear,
        Self::Affine {
            open: -3,
            extend: -1,
        },
        Self::Affine {
            open: -2,
            extend: -1,
        },
    ];

    /// Next price list in [`GapCost::PRESETS`], wrapping back to the first.
    ///
    /// Prices outside the table start the cycle from the beginning rather than
    /// from whichever entry happens to be nearest.
    pub fn next(self) -> Self {
        match Self::PRESETS.iter().position(|preset| *preset == self) {
            Some(index) => Self::PRESETS[(index + 1) % Self::PRESETS.len()],
            None => Self::PRESETS[0],
        }
    }

    /// True when runs are priced by `open`/`extend` rather than per column.
    pub fn is_affine(self) -> bool {
        matches!(self, Self::Affine { .. })
    }

    /// Cost of a gap run `length` columns long.
    pub fn run(self, length: usize, scoring: Scoring) -> i32 {
        match self {
            Self::Linear => scoring.gap * length as i32,
            Self::Affine { open, extend } => {
                if length == 0 {
                    0
                } else {
                    open + (length as i32 - 1) * extend
                }
            }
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

/// The three table values behind one affine cell.
///
/// The affine recurrence keeps a paired table `M` and two gap tables, `X` for a
/// residue of the first sequence against nothing (a move up) and `Y` for the
/// other side (a move left). Only their maximum is written into the visible
/// table; these numbers let the narration say which table won and by how much.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AffineCell {
    /// Paired table value.
    pub m: i32,
    /// Gap-in-`b` table value: consumes a residue of `a`, moves up.
    pub x: i32,
    /// Gap-in-`a` table value: consumes a residue of `b`, moves left.
    pub y: i32,
    /// True when the winning gap cell opened a run instead of extending one.
    pub opened: bool,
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
    /// The three linear candidates before picking, as `[diag, up, left]`.
    /// `None` under the affine model, where the neighbours above and to the
    /// left are not candidates of the visible table.
    pub candidates: Option<[i32; 3]>,
    /// The three affine table values, when this cell was filled by the
    /// three-table recurrence.
    pub affine: Option<AffineCell>,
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
    /// Runs of gap columns; under the affine model each run pays once.
    pub gap_runs: usize,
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
    /// How gap runs were priced.
    pub gaps: GapCost,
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
    align_with(a, b, mode, scoring, GapCost::Linear)
}

/// Fills a table under the chosen gap model, then walks the traceback.
pub fn align_with(
    a: &Sequence,
    b: &Sequence,
    mode: AlignMode,
    scoring: Scoring,
    gaps: GapCost,
) -> AlignTrace {
    let filled = match gaps {
        GapCost::Linear => fill_linear(a, b, mode, scoring),
        GapCost::Affine { open, extend } => {
            fill_affine(a, b, mode, scoring, open, extend)
        }
    };
    finish(a, b, mode, scoring, gaps, filled)
}

/// A filled table before the traceback: one value per cell, where each came
/// from, and the steps in fill order.
struct Filled {
    /// Visible table values, row-major.
    table: Vec<i32>,
    /// Winning neighbour of each cell, row-major.
    froms: Vec<StepFrom>,
    /// Filled cells in fill order.
    steps: Vec<AlignStep>,
}

/// Far below any real score. Borders that cannot be reached hold it, and adding
/// a penalty to it must stay clear of `i32::MIN`.
const NEG: i32 = i32::MIN / 4;

/// One table: every neighbour of a cell is a candidate.
fn fill_linear(a: &Sequence, b: &Sequence, mode: AlignMode, scoring: Scoring) -> Filled {
    let rows = a.len() + 1;
    let cols = b.len() + 1;
    let mut table = vec![0i32; rows * cols];
    let mut froms = vec![StepFrom::Border; rows * cols];
    let mut steps = Vec::with_capacity(rows * cols);

    let border_value = |gap_index: usize| match mode {
        AlignMode::Global | AlignMode::Prefix => scoring.gap * gap_index as i32,
        AlignMode::Local => 0,
    };

    for (col, cell) in table.iter_mut().enumerate().take(cols) {
        let value = border_value(col);
        *cell = value;
        steps.push(AlignStep {
            row: 0,
            col,
            value,
            from: StepFrom::Border,
            candidates: None,
            affine: None,
        });
    }

    for row in 1..rows {
        let base = row * cols;
        let value = border_value(row);
        table[base] = value;
        steps.push(AlignStep {
            row,
            col: 0,
            value,
            from: StepFrom::Border,
            candidates: None,
            affine: None,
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
            steps.push(AlignStep {
                row,
                col,
                value,
                from,
                candidates: Some([diag, up, left]),
                affine: None,
            });
        }
    }
    Filled {
        table,
        froms,
        steps,
    }
}

/// Three tables: paired `m`, gap-in-`b` `x` (moves up), gap-in-`a` `y` (moves
/// left). Only the maximum of the three is written into the visible table, so
/// the grid the reader sees is the same one the linear model fills — the
/// difference is where a gap may come from. `x` can only continue an `x` run or
/// open one from `m`; it can never chain onto a `y`, which is what stops a run
/// of gaps from switching sides for free.
fn fill_affine(
    a: &Sequence,
    b: &Sequence,
    mode: AlignMode,
    scoring: Scoring,
    open: i32,
    extend: i32,
) -> Filled {
    let rows = a.len() + 1;
    let cols = b.len() + 1;
    let mut table = vec![0i32; rows * cols];
    let mut froms = vec![StepFrom::Border; rows * cols];
    let mut steps = Vec::with_capacity(rows * cols);
    let mut m = vec![NEG; rows * cols];
    let mut x = vec![NEG; rows * cols];
    let mut y = vec![NEG; rows * cols];
    let local = mode == AlignMode::Local;

    // A leading run is still one gap: the border pays `open` once, then
    // `extend` per extra column. Local alignment charges nothing and restarts.
    for col in 0..cols {
        let value = if local || col == 0 {
            0
        } else {
            open + (col as i32 - 1) * extend
        };
        table[col] = value;
        if local {
            m[col] = 0;
            x[col] = 0;
            y[col] = 0;
        } else if col == 0 {
            m[col] = 0;
        } else {
            x[col] = value;
        }
        steps.push(AlignStep {
            row: 0,
            col,
            value,
            from: StepFrom::Border,
            candidates: None,
            affine: None,
        });
    }

    for row in 1..rows {
        let base = row * cols;
        let value = if local {
            0
        } else {
            open + (row as i32 - 1) * extend
        };
        table[base] = value;
        if local {
            m[base] = 0;
            x[base] = 0;
            y[base] = 0;
        } else {
            y[base] = value;
        }
        steps.push(AlignStep {
            row,
            col: 0,
            value,
            from: StepFrom::Border,
            candidates: None,
            affine: None,
        });

        for col in 1..cols {
            let index = base + col;
            let diag = table[base - cols + col - 1];
            let mut pair = diag + scoring.pair(a.residue(row - 1), b.residue(col - 1));
            // Opening from `m` beats extending a run on a tie? No: a tie keeps
            // the run going, which is the cheaper reading of the same score.
            let open_up = m[base - cols + col] + open;
            let extend_up = x[base - cols + col] + extend;
            let open_left = m[base + col - 1] + open;
            let extend_left = y[base + col - 1] + extend;
            let mut up = open_up.max(extend_up);
            let mut left = open_left.max(extend_left);
            if local {
                pair = pair.max(0);
                up = up.max(0);
                left = left.max(0);
            }
            let best = pair.max(up).max(left);
            let (value, from) = if local && best <= 0 {
                (0, StepFrom::Zero)
            } else if best == pair {
                (pair, StepFrom::Diag)
            } else if best == up {
                (up, StepFrom::Up)
            } else {
                (left, StepFrom::Left)
            };
            table[index] = value;
            m[index] = pair;
            x[index] = up;
            y[index] = left;
            froms[index] = from;
            let opened = match from {
                StepFrom::Up => open_up > extend_up,
                StepFrom::Left => open_left > extend_left,
                _ => false,
            };
            steps.push(AlignStep {
                row,
                col,
                value,
                from,
                candidates: None,
                affine: Some(AffineCell {
                    m: pair,
                    x: up,
                    y: left,
                    opened,
                }),
            });
        }
    }
    Filled {
        table,
        froms,
        steps,
    }
}

/// Shared tail: best cell, traceback, aligned columns and summary numbers.
fn finish(
    a: &Sequence,
    b: &Sequence,
    mode: AlignMode,
    scoring: Scoring,
    gaps: GapCost,
    filled: Filled,
) -> AlignTrace {
    let rows = a.len() + 1;
    let cols = b.len() + 1;
    let Filled {
        table,
        froms,
        steps,
    } = filled;
    let mut order = vec![0u32; rows * cols];
    for (index, step) in steps.iter().enumerate() {
        order[step.row * cols + step.col] = index as u32;
    }

    let best_cell = match mode {
        AlignMode::Global => (rows - 1, cols - 1),
        // Prefix and local both end on the best cell anywhere; the difference is
        // the borders, which a prefix alignment still pays for.
        AlignMode::Prefix | AlignMode::Local => {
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
    if mode != AlignMode::Local || best_score > 0 {
        let mut cell = best_cell;
        loop {
            let from = froms[cell.0 * cols + cell.1];
            if from == StepFrom::Zero {
                break;
            }
            path.push(cell);
            if from == StepFrom::Border {
                // The trace ends where the alignment starts. A path that meets
                // the first row or column away from the corner still owes the
                // gaps between there and the corner, and those gaps are part of
                // the alignment (`--AB` against `XXAB`). A local trace starts
                // mid-string instead, so its border cell is a start, not a gap.
                if mode != AlignMode::Local {
                    if cell.0 == 0 {
                        for col in (1..cell.1).rev() {
                            path.push((0, col));
                        }
                    } else {
                        for row in (1..cell.0).rev() {
                            path.push((row, 0));
                        }
                    }
                }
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
    // corner itself filled nothing, so it contributes none; a border cell away
    // from the corner is one leading gap, paid for and shown.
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
            StepFrom::Border if mode != AlignMode::Local && col > 0 => {
                columns.push(Column {
                    a: None,
                    b: Some(b.residue(col - 1)),
                })
            }
            StepFrom::Border if mode != AlignMode::Local && row > 0 => {
                columns.push(Column {
                    a: Some(a.residue(row - 1)),
                    b: None,
                })
            }
            StepFrom::Border | StepFrom::Zero => {}
        }
        marks.push(columns.len());
    }

    let mut stats = AlignStats {
        matches: 0,
        mismatches: 0,
        gaps: 0,
        gap_runs: 0,
        columns: columns.len(),
    };
    // A run is a stretch of gap columns on the same side; switching sides
    // starts a new run, which is what the affine model charges for.
    let mut run_side = 0u8;
    for column in &columns {
        let side = match (column.a, column.b) {
            (Some(_), None) => 1,
            (None, Some(_)) => 2,
            _ => 0,
        };
        if column.is_gap() {
            stats.gaps += 1;
            if side != run_side {
                stats.gap_runs += 1;
            }
        } else if column.is_match() {
            stats.matches += 1;
        } else {
            stats.mismatches += 1;
        }
        run_side = side;
    }

    AlignTrace {
        a: a.clone(),
        b: b.clone(),
        mode,
        scoring,
        gaps,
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
        self.trace_with(mode, scoring, GapCost::Linear)
    }

    /// Builds the trace under a chosen gap model.
    pub fn trace_with(
        &self,
        mode: AlignMode,
        scoring: Scoring,
        gaps: GapCost,
    ) -> AlignTrace {
        let a = Sequence::new(self.a.0, self.a.1).expect("built-in example is valid");
        let b = Sequence::new(self.b.0, self.b.1).expect("built-in example is valid");
        align_with(&a, &b, mode, scoring, gaps)
    }
}

/// Alignment examples, shortest first.
pub static EXAMPLES: &[PairExample] = &[
    PairExample {
        id: "dna-global",
        zh: "DNA · 短对",
        en: "DNA · short pair",
        a: ("seq1", "GATTACA"),
        b: ("seq2", "GCATGCA"),
    },
    PairExample {
        id: "dna-local",
        zh: "DNA · 含共用片段",
        en: "DNA · shared core",
        a: ("read1", "TTACGTAA"),
        b: ("read2", "GGACGTCC"),
    },
    PairExample {
        id: "dna-indel",
        zh: "DNA · 两处缺失",
        en: "DNA · two deletions",
        a: ("ref", "ACGTACGT"),
        b: ("alt", "AGACGT"),
    },
    PairExample {
        id: "protein",
        zh: "蛋白 · 不等长",
        en: "Protein · unequal pair",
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
    fn leading_gaps_on_the_border_become_columns() {
        let trace = align(
            &seq("a", "AB"),
            &seq("b", "XXAB"),
            AlignMode::Global,
            Scoring::default(),
        );
        // Two leading gaps plus two matches score 0, exactly like `AB` against a
        // bare `AB`; only the columns can tell those two apart.
        assert_eq!(trace.best_score, 0);
        assert_eq!(trace.stats.gaps, 2);
        assert_eq!(trace.columns.len(), 4);
        assert_eq!(trace.rows_text(), ("--AB".into(), "XXAB".into()));
    }

    #[test]
    fn prefix_alignment_drops_the_unused_tail() {
        let long = seq("a", "ACGTAA");
        let short = seq("b", "ACGT");
        let global = align(&long, &short, AlignMode::Global, Scoring::default());
        let prefix = align(&long, &short, AlignMode::Prefix, Scoring::default());
        // Global pays for the two trailing gaps; the prefix trace stops at the
        // cell where both strings agree and leaves them unused.
        assert_eq!(global.best_score, 2);
        assert_eq!(prefix.best_score, 4);
        assert_eq!(prefix.stats.gaps, 0);
        assert_eq!(prefix.columns.len(), 4);
    }

    #[test]
    fn prefix_alignment_still_pays_for_the_starts() {
        let a = seq("a", "GGACGT");
        let b = seq("b", "ACGT");
        // The borders keep the gap penalty, so the two leading Gs cannot be
        // skipped the way a local alignment skips them.
        let prefix = align(&a, &b, AlignMode::Prefix, Scoring::default());
        let local = align(&a, &b, AlignMode::Local, Scoring::default());
        assert_eq!(prefix.best_score, 2);
        assert_eq!(local.best_score, 4);
        assert_eq!(local.columns.len(), 4);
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

    #[test]
    fn affine_with_linear_prices_matches_the_linear_model() {
        // With open == extend == the linear gap price, a run costs the same
        // whether it is read as one run or as columns, so the three-table
        // recurrence must land on the linear answer.
        let scoring = Scoring::default();
        let flat = GapCost::Affine {
            open: scoring.gap,
            extend: scoring.gap,
        };
        for entry in EXAMPLES {
            for mode in [AlignMode::Global, AlignMode::Prefix, AlignMode::Local] {
                let linear = entry.trace(mode, scoring);
                let affine = entry.trace_with(mode, scoring, flat);
                assert_eq!(
                    linear.rows_text(),
                    affine.rows_text(),
                    "{} {:?}",
                    entry.id,
                    mode
                );
                assert_eq!(
                    linear.best_score, affine.best_score,
                    "{} {:?}",
                    entry.id, mode
                );
            }
        }
    }

    #[test]
    fn affine_borders_price_one_run() {
        let trace = align_with(
            &seq("a", "AC"),
            &seq("b", "A"),
            AlignMode::Global,
            Scoring::default(),
            GapCost::affine(),
        );
        // Two leading gaps are one run: 3 for opening, 1 for the second column.
        assert_eq!(trace.value(0, 0), 0);
        assert_eq!(trace.value(0, 1), -3);
        assert_eq!(trace.value(1, 0), -3);
        assert_eq!(trace.value(2, 0), -4);
        assert_eq!(trace.best_score, -2);
        assert_eq!(trace.stats.gap_runs, 1);
    }

    #[test]
    fn affine_score_sums_columns_and_runs() {
        let scoring = Scoring::default();
        let gaps = GapCost::affine();
        let trace = align_with(
            &seq("a", "ACGTACGT"),
            &seq("b", "AGACGT"),
            AlignMode::Global,
            scoring,
            gaps,
        );
        let mut total = 0;
        let mut run = 0usize;
        let mut side = 0u8;
        for column in &trace.columns {
            let column_side = match (column.a, column.b) {
                (Some(_), None) => 1,
                (None, Some(_)) => 2,
                _ => 0,
            };
            if column_side != 0 {
                if column_side != side && run > 0 {
                    total += gaps.run(run, scoring);
                    run = 0;
                }
                run += 1;
            } else {
                if run > 0 {
                    total += gaps.run(run, scoring);
                    run = 0;
                }
                total += scoring.column(column.a, column.b);
            }
            side = column_side;
        }
        if run > 0 {
            total += gaps.run(run, scoring);
        }
        assert_eq!(total, trace.best_score);
    }

    #[test]
    fn two_short_gaps_merge_under_the_affine_model() {
        let scoring = Scoring::default();
        let a = seq("a", "ACGTACGT");
        let b = seq("b", "AGACGT");
        let linear = align(&a, &b, AlignMode::Global, scoring);
        let affine = align_with(&a, &b, AlignMode::Global, scoring, GapCost::affine());
        // Linear dodges both deletions with one gap each and pays 2 in total.
        assert_eq!(linear.rows_text(), ("ACGTACGT".into(), "A-G-ACGT".into()));
        assert_eq!(linear.stats.gap_runs, 2);
        // Affine will not open a second run: one two-column gap costs 4, two
        // one-column gaps cost 6, so it takes the mismatch instead.
        assert_eq!(affine.rows_text(), ("ACGTACGT".into(), "A--GACGT".into()));
        assert_eq!(affine.stats.gap_runs, 1);
        assert!(affine.best_score < linear.best_score);
        // The one run opens exactly once along the traced path.
        let opens = affine
            .path
            .iter()
            .filter_map(|&(row, col)| affine.steps[affine.step_of(row, col)].affine)
            .filter(|cell| cell.opened)
            .count();
        assert_eq!(opens, 1);
    }

    #[test]
    fn affine_local_still_restarts_at_zero() {
        let trace = align_with(
            &seq("a", "AAAA"),
            &seq("b", "TTTTT"),
            AlignMode::Local,
            Scoring::default(),
            GapCost::affine(),
        );
        assert_eq!(trace.best_score, 0);
        assert!(trace.path.is_empty());
        assert!(trace.columns.is_empty());
    }

    #[test]
    fn the_price_cycle_walks_all_presets_and_comes_back() {
        let mut gaps = GapCost::PRESETS[0];
        for _ in 0..GapCost::PRESETS.len() {
            gaps = gaps.next();
        }
        assert_eq!(gaps, GapCost::PRESETS[0]);
        // The demo setting is the middle entry: `--affine` starts there.
        assert_eq!(GapCost::affine(), GapCost::PRESETS[1]);
        // A price pair the scene never produces starts the cycle over instead of
        // landing somewhere in the middle.
        let custom = GapCost::Affine {
            open: -7,
            extend: -2,
        };
        assert_eq!(custom.next(), GapCost::PRESETS[0]);
    }

    #[test]
    fn the_price_list_decides_whether_the_two_deletions_merge() {
        let scoring = Scoring::default();
        let entry = example("dna-indel").expect("built-in example");
        // Linear splits, the steep opening merges, the cheap opening splits
        // again: the merge is the prices' doing, not the model's name.
        let runs: Vec<(usize, i32)> = GapCost::PRESETS
            .iter()
            .map(|gaps| {
                let trace = entry.trace_with(AlignMode::Global, scoring, *gaps);
                (trace.stats.gap_runs, trace.best_score)
            })
            .collect();
        assert_eq!(runs, vec![(2, 4), (1, 0), (2, 2)]);
    }
}
