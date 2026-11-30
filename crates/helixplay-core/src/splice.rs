//! Spliced alignment: the cDNA read back onto the genome it was cut from.
//!
//! An ordinary alignment prices a gap by its length, so the intron between two
//! exons costs one penalty per column while the exons it separates are worth a
//! few dozen points. The fix is not a cheaper gap, it is a *different move*:
//! between a `GT` and an `AG` the path may jump, and that jump pays one fixed
//! fee no matter how many letters it skips. The constraint lives in the letters,
//! not in the price.
//!
//! Two models run over the same pair. `Plain` has only the three ordinary moves
//! and is the obvious wrong answer: the best local alignment is one exon, never
//! the gene. `Splice` adds the jump and finds the second exon.
//!
//! Both are local alignments, because that is how a cDNA is looked up in a
//! genome in practice: the best cell anywhere ends the answer. Fill order is
//! row-major, then the traceback reveals the path cell by cell — the same
//! timeline shape the other table scenes use.

use crate::seq::Sequence;

/// Score for two identical residues.
pub const HIT: i32 = 1;
/// Score for two different residues.
pub const MISS: i32 = -1;
/// Price of one genome or cDNA letter aligned against nothing. Charged per
/// column, which is exactly why a real intron is unaffordable.
pub const GAP: i32 = -2;
/// Price of one splice event, whatever the intron length.
pub const SPLICE: i32 = -1;
/// Shortest intron the model accepts, counting the `GT` and `AG` that delimit
/// it: four letters in between. Real introns run to thousands.
pub const MIN_INTRON: usize = 8;

/// Which moves the table offers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Model {
    /// The three ordinary moves, gaps priced per column.
    #[default]
    Plain,
    /// The same three plus a jump between `GT` and `AG`.
    Splice,
}

impl Model {
    /// Stage name used by the command-line dump.
    pub fn tag(self) -> &'static str {
        match self {
            Model::Plain => "plain",
            Model::Splice => "splice",
        }
    }

    /// The other model.
    pub fn next(self) -> Self {
        match self {
            Model::Plain => Model::Splice,
            Model::Splice => Model::Plain,
        }
    }
}

/// One cDNA and the genomic stretch it came from.
pub struct Example {
    /// Identifier used by `--example`.
    pub id: &'static str,
    /// Name in the subtitle.
    pub zh: &'static str,
    /// Name in the subtitle, English.
    pub en: &'static str,
    /// One sentence the dump prints: what the reader should find.
    pub question: &'static str,
    /// The spliced message, exon one followed by exon two.
    pub cdna: &'static str,
    /// The gene as it sits in the genome: exon, intron, exon.
    pub genome: &'static str,
}

/// The examples.
pub static EXAMPLES: &[Example] = &[Example {
    id: "splice-two-exons",
    zh: "两段外显子",
    en: "Two exons",
    question: "一段 16 个字母的 cDNA，为什么普通比对只找回 9 个？",
    cdna: "ATGGCTTCAATTCCTG",
    genome: "ATGGCTTCAGTACTTCACCTTACAGATTCCTG",
}];

/// Looks up an example by identifier.
pub fn example(id: &str) -> Option<&'static Example> {
    EXAMPLES.iter().find(|entry| entry.id == id)
}

/// A `GT`…`AG` pair: `genome[start..start + 2]` is the donor and
/// `genome[end..end + 2]` the acceptor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Site {
    /// Column of the `G` of `GT`.
    pub start: usize,
    /// Column of the `A` of `AG`.
    pub end: usize,
}

impl Site {
    /// Genome letters the jump skips, `GT` and `AG` included.
    pub fn span(self) -> usize {
        self.end + 2 - self.start
    }

    /// Letters strictly between the donor and the acceptor.
    pub fn skipped(self) -> usize {
        self.end - self.start - 2
    }
}

/// Every `GT`…`AG` pair at least [`MIN_INTRON`] letters apart.
pub fn sites(genome: &[u8]) -> Vec<Site> {
    let mut out = Vec::new();
    for start in 0..genome.len().saturating_sub(1) {
        if &genome[start..start + 2] != b"GT" {
            continue;
        }
        for end in (start + MIN_INTRON - 2)..genome.len().saturating_sub(1) {
            if &genome[end..end + 2] == b"AG" {
                out.push(Site { start, end });
            }
        }
    }
    out
}

/// Where a cell's score came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    /// First row or column of a local table: the score floor, nothing paid.
    Border,
    /// The cell is zero and the path restarts here.
    Zero,
    /// Both sides consume one letter.
    Diag,
    /// The cDNA consumes a letter, the genome does not.
    Up,
    /// The genome consumes a letter, the cDNA does not: a gap column.
    Left,
    /// A splice: the genome jumps from `GT` to `AG` at this column, the cDNA
    /// stands still. Carries the column the jump started from.
    Jump(usize),
}

/// One filled cell, in fill order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// Table row; `0` is the empty cDNA prefix.
    pub row: usize,
    /// Table column; `0` is the empty genome prefix.
    pub col: usize,
    /// Score written into the cell.
    pub value: i32,
    /// Which neighbour won.
    pub from: Move,
    /// Candidate from the diagonal, before the local floor.
    pub diag: i32,
    /// Candidate from above.
    pub up: i32,
    /// Candidate from the left.
    pub left: i32,
    /// Candidate from a splice ending at this column, with the column it
    /// started from. `None` under [`Model::Plain`] and wherever no `AG` lands.
    pub jump: Option<(usize, i32)>,
}

/// One column of the result; a jump is a column with both sides empty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Column {
    /// Residue of the cDNA, `None` for a gap or a jump.
    pub cdna: Option<u8>,
    /// Residue of the genome, `None` for a gap or a jump.
    pub genome: Option<u8>,
    /// Genome letters skipped by a splice; `0` for ordinary columns.
    pub jump: usize,
}

impl Column {
    /// True when both sides carry the same residue.
    pub fn is_match(&self) -> bool {
        matches!((self.cdna, self.genome), (Some(a), Some(b)) if a == b)
    }

    /// True when either side is empty.
    pub fn is_gap(&self) -> bool {
        self.cdna.is_none() || self.genome.is_none()
    }

    /// True for the column that marks a splice.
    pub fn is_jump(&self) -> bool {
        self.jump > 0
    }

    /// cDNA character, `-` for a gap.
    pub fn cdna_char(&self) -> char {
        self.cdna.map_or('-', |r| r as char)
    }

    /// Genome character, `-` for a gap.
    pub fn genome_char(&self) -> char {
        self.genome.map_or('-', |r| r as char)
    }
}

/// Numbers the panel reports once the traceback finishes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stats {
    /// Columns where both residues agree.
    pub matches: usize,
    /// Columns where both residues differ.
    pub mismatches: usize,
    /// Columns holding a gap on either side.
    pub gaps: usize,
    /// Splices taken.
    pub jumps: usize,
    /// Genome letters skipped by those splices.
    pub skipped: usize,
    /// cDNA letters the path accounts for.
    pub covered: usize,
    /// Columns in the alignment, the jump markers included.
    pub columns: usize,
}

/// Everything the viewer needs to replay one spliced alignment.
pub struct SpliceTrace {
    /// The message.
    pub cdna: Sequence,
    /// The gene.
    pub genome: Sequence,
    /// Moves the table offered.
    pub model: Model,
    /// Every splice site of the genome, whether used or not.
    pub sites: Vec<Site>,
    /// Table height, `cDNA length + 1`.
    pub rows: usize,
    /// Table width, `genome length + 1`.
    pub cols: usize,
    /// Visible scores, row-major.
    table: Vec<i32>,
    /// Fill order index per cell, row-major.
    order: Vec<u32>,
    /// Arriving move per cell, row-major.
    froms: Vec<Move>,
    /// Filled cells in fill order.
    pub steps: Vec<Step>,
    /// Cell the traceback starts from.
    pub best_cell: (usize, usize),
    /// Score at `best_cell`.
    pub best_score: i32,
    /// Traceback cells, from the start of the alignment to `best_cell`.
    pub path: Vec<(usize, usize)>,
    /// Columns produced up to and including each path cell.
    marks: Vec<usize>,
    /// Result columns in reading order.
    pub columns: Vec<Column>,
    /// Summary numbers.
    pub stats: Stats,
}

/// Scores one pair under `model`.
pub fn trace(example: &Example, model: Model) -> SpliceTrace {
    let cdna = Sequence::new(example.id, example.cdna)
        .expect("built-in example is a valid sequence");
    let genome = Sequence::new(example.id, example.genome)
        .expect("built-in example is a valid sequence");
    let sites = sites(genome.residues());
    let rows = cdna.len() + 1;
    let cols = genome.len() + 1;
    let mut table = vec![0i32; rows * cols];
    let mut froms = vec![Move::Border; rows * cols];
    let mut steps = Vec::with_capacity(rows * cols);

    // Local alignment: the empty prefixes score zero, so a path may start
    // anywhere without paying for the letters it left behind.
    for col in 0..cols {
        steps.push(Step {
            row: 0,
            col,
            value: 0,
            from: Move::Border,
            diag: 0,
            up: 0,
            left: 0,
            jump: None,
        });
    }
    for row in 1..rows {
        steps.push(Step {
            row,
            col: 0,
            value: 0,
            from: Move::Border,
            diag: 0,
            up: 0,
            left: 0,
            jump: None,
        });
        for col in 1..cols {
            let index = row * cols + col;
            let diag = table[index - cols - 1]
                + pair(cdna.residue(row - 1), genome.residue(col - 1));
            let up = table[index - cols] + GAP;
            let left = table[index - 1] + GAP;
            let jump = if model == Model::Splice {
                best_jump(&sites, &table, row, col, cols)
            } else {
                None
            };
            // Local: a cell never goes below zero, and a zero cell restarts.
            let mut best = diag.max(up).max(left).max(0);
            if let Some((_, value)) = jump {
                best = best.max(value);
            }
            // Ties go diagonal, jump, up, left: the order the alignment scenes
            // already use, with the jump slotted in after the paired column.
            // The demo numbers keep the jump strictly ahead wherever it matters,
            // so no answer depends on this order.
            let from = if best <= 0 {
                Move::Zero
            } else if best == diag {
                Move::Diag
            } else if let Some((start, value)) = jump
                && value == best
            {
                Move::Jump(start)
            } else if best == up {
                Move::Up
            } else {
                Move::Left
            };
            table[index] = best;
            froms[index] = from;
            steps.push(Step {
                row,
                col,
                value: best,
                from,
                diag,
                up,
                left,
                jump,
            });
        }
    }

    let mut order = vec![0u32; rows * cols];
    for (index, step) in steps.iter().enumerate() {
        order[step.row * cols + step.col] = index as u32;
    }

    let mut best_cell = (0usize, 0usize);
    let mut best_score = 0;
    for row in 1..rows {
        for col in 1..cols {
            let value = table[row * cols + col];
            if value > best_score {
                best_score = value;
                best_cell = (row, col);
            }
        }
    }

    let mut path = Vec::new();
    if best_score > 0 {
        let mut cell = best_cell;
        loop {
            let from = froms[cell.0 * cols + cell.1];
            if from == Move::Zero {
                break;
            }
            path.push(cell);
            cell = match from {
                Move::Diag => (cell.0 - 1, cell.1 - 1),
                Move::Up => (cell.0 - 1, cell.1),
                Move::Left => (cell.0, cell.1 - 1),
                Move::Jump(start) => (cell.0, start),
                Move::Zero | Move::Border => break,
            };
        }
    }
    path.reverse();

    // One column per path cell, read off the move that arrived at it. A jump
    // contributes one marker column instead of one per skipped letter: the
    // whole point is that its length never enters the score.
    let mut columns = Vec::with_capacity(path.len());
    let mut marks = Vec::with_capacity(path.len());
    for &(row, col) in &path {
        match froms[row * cols + col] {
            Move::Diag => columns.push(Column {
                cdna: Some(cdna.residue(row - 1)),
                genome: Some(genome.residue(col - 1)),
                jump: 0,
            }),
            Move::Up => columns.push(Column {
                cdna: Some(cdna.residue(row - 1)),
                genome: None,
                jump: 0,
            }),
            Move::Left => columns.push(Column {
                cdna: None,
                genome: Some(genome.residue(col - 1)),
                jump: 0,
            }),
            Move::Jump(start) => columns.push(Column {
                cdna: None,
                genome: None,
                jump: col - start,
            }),
            Move::Border | Move::Zero => {}
        }
        marks.push(columns.len());
    }

    let mut stats = Stats {
        matches: 0,
        mismatches: 0,
        gaps: 0,
        jumps: 0,
        skipped: 0,
        covered: 0,
        columns: columns.len(),
    };
    for column in &columns {
        if column.is_jump() {
            stats.jumps += 1;
            stats.skipped += column.jump - 4;
            continue;
        }
        if column.cdna.is_some() && column.genome.is_some() {
            if column.is_match() {
                stats.matches += 1;
            } else {
                stats.mismatches += 1;
            }
        } else {
            stats.gaps += 1;
        }
        if column.cdna.is_some() {
            stats.covered += 1;
        }
    }

    SpliceTrace {
        cdna,
        genome,
        model,
        sites,
        rows,
        cols,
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

/// Substitution score of one letter pair.
fn pair(a: u8, b: u8) -> i32 {
    if a == b { HIT } else { MISS }
}

/// Best splice candidate landing on `col`: the largest score over every site
/// whose acceptor ends here.
fn best_jump(
    sites: &[Site],
    table: &[i32],
    row: usize,
    col: usize,
    cols: usize,
) -> Option<(usize, i32)> {
    let mut best: Option<(usize, i32)> = None;
    for site in sites {
        if site.end + 2 != col {
            continue;
        }
        let value = table[row * cols + site.start] + SPLICE;
        if best.is_none_or(|(_, top)| value > top) {
            best = Some((site.start, value));
        }
    }
    best
}

impl SpliceTrace {
    /// Number of fill states, one per table cell.
    pub fn fill_steps(&self) -> usize {
        self.steps.len()
    }

    /// Number of replayable states: fill, then traceback.
    pub fn timeline_len(&self) -> usize {
        self.fill_steps() + self.path.len()
    }

    /// Score written into a cell.
    pub fn value(&self, row: usize, col: usize) -> i32 {
        self.table[row * self.cols + col]
    }

    /// Position of a cell in the fill order.
    pub fn step_of(&self, row: usize, col: usize) -> usize {
        self.order[row * self.cols + col] as usize
    }

    /// How the path arrives at a cell.
    pub fn from_of(&self, row: usize, col: usize) -> Move {
        self.froms[row * self.cols + col]
    }

    /// Cell the fill phase is writing at `tick`.
    pub fn cell_of(&self, tick: usize) -> Option<(usize, usize)> {
        self.steps.get(tick).map(|step| (step.row, step.col))
    }

    /// Path cells revealed at `tick`; empty while the table is still filling.
    pub fn revealed_path(&self, tick: usize) -> &[(usize, usize)] {
        let revealed = (tick + 1)
            .saturating_sub(self.fill_steps())
            .min(self.path.len());
        &self.path[..revealed]
    }

    /// Result columns revealed at `tick`.
    pub fn revealed_columns(&self, tick: usize) -> usize {
        let revealed = (tick + 1)
            .saturating_sub(self.fill_steps())
            .min(self.path.len());
        if revealed == 0 {
            0
        } else {
            self.marks[revealed - 1]
        }
    }

    /// Highest score written so far; the final best once the fill is done.
    pub fn running_best(&self, tick: usize) -> i32 {
        self.steps
            .iter()
            .take(tick + 1)
            .map(|step| step.value)
            .max()
            .unwrap_or(0)
    }

    /// True when the table has no splice move at all.
    pub fn is_plain(&self) -> bool {
        self.model == Model::Plain
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trace_model(model: Model) -> SpliceTrace {
        trace(&EXAMPLES[0], model)
    }

    #[test]
    fn the_example_has_exactly_one_splice_site() {
        let trace = trace_model(Model::Splice);
        assert_eq!(
            trace.sites.len(),
            1,
            "a second GT..AG pair would confuse the band"
        );
        let site = trace.sites[0];
        assert_eq!(site.start, 9);
        assert_eq!(site.span(), 16);
        assert_eq!(site.skipped(), 12);
    }

    /// The whole teaching point: pricing the intron per column leaves the
    /// second exon out of the answer.
    #[test]
    fn the_plain_model_answers_with_one_exon() {
        let trace = trace_model(Model::Plain);
        assert_eq!(trace.best_score, 9);
        assert_eq!(trace.stats.jumps, 0);
        assert_eq!(trace.stats.covered, 9);
        assert_eq!(trace.best_cell, (9, 9));
        // No jump move is even offered, so no step may carry one.
        assert!(trace.steps.iter().all(|step| step.jump.is_none()));
    }

    #[test]
    fn one_fixed_fee_brings_the_second_exon_back() {
        let trace = trace_model(Model::Splice);
        assert_eq!(trace.best_score, 9 - 1 + 7);
        assert_eq!(trace.stats.jumps, 1);
        assert_eq!(trace.stats.skipped, 12);
        assert_eq!(trace.stats.covered, 16);
        assert_eq!(trace.best_cell, (16, 32));
        // The jump is the only move that skips letters, and it lands where
        // exon two starts.
        let jump = trace
            .path
            .iter()
            .find(|&&(row, col)| matches!(trace.from_of(row, col), Move::Jump(_)))
            .copied()
            .expect("the path crosses the intron");
        assert_eq!(jump, (9, 25));
    }

    /// The score in the cell has to be the score of the columns on the path:
    /// per-column conservation, the check every table scene carries.
    #[test]
    fn the_score_is_the_sum_of_the_columns() {
        for model in [Model::Plain, Model::Splice] {
            let trace = trace_model(model);
            let mut sum = 0;
            for column in &trace.columns {
                if column.is_jump() {
                    sum += SPLICE;
                } else if column.cdna.is_some() && column.genome.is_some() {
                    sum += pair(column.cdna.unwrap(), column.genome.unwrap());
                } else {
                    sum += GAP;
                }
            }
            assert_eq!(sum, trace.best_score, "{:?}", model);
        }
    }

    #[test]
    fn every_cell_is_filled_exactly_once() {
        let trace = trace_model(Model::Splice);
        assert_eq!(trace.steps.len(), trace.rows * trace.cols);
        let mut seen = vec![false; trace.steps.len()];
        for (index, step) in trace.steps.iter().enumerate() {
            let slot = trace.step_of(step.row, step.col);
            assert_eq!(slot, index, "fill order disagrees with the index");
            assert!(!seen[slot]);
            seen[slot] = true;
        }
    }

    /// The hard rule every table scene repeats: the last fill state must show
    /// no traceback cell, so the first path cell gets its own tick.
    #[test]
    fn fill_and_traceback_never_share_a_tick() {
        let trace = trace_model(Model::Splice);
        let fill = trace.fill_steps();
        assert_eq!(trace.timeline_len(), fill + trace.path.len());
        assert!(trace.revealed_path(fill - 1).is_empty());
        assert_eq!(trace.revealed_path(fill).len(), 1);
        assert_eq!(trace.revealed_columns(fill - 1), 0);
        assert_eq!(
            trace.revealed_columns(trace.timeline_len() - 1),
            trace.columns.len()
        );
    }

    /// A jump contributes one column, not one per skipped letter.
    #[test]
    fn a_jump_is_one_column_whatever_its_length() {
        let trace = trace_model(Model::Splice);
        assert_eq!(
            trace.columns.len(),
            trace.stats.matches + trace.stats.mismatches + trace.stats.gaps + 1
        );
        let column = trace
            .columns
            .iter()
            .find(|column| column.is_jump())
            .copied()
            .expect("one jump column");
        assert_eq!(column.jump, 16);
    }
}
