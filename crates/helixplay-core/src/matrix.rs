//! Substitution scores as evidence, and the sum that turns them into a score.
//!
//! A pairwise alignment needs one number for every possible pair of residues.
//! The `+1/-1` scheme answers that with a rule; a substitution matrix answers it
//! with counts of what actually happens to proteins that are still related.
//! This module holds the table, the lookup, and the small arithmetic that reads
//! an alignment's score off it, column by column.
//!
//! The numbers are the 250-PAM matrix printed in Lopresti lecture 11
//! (`LOPRESTI-L11`, slide 21): log-odds scores scaled by ten, so a score of
//! `+12` means that pair is seen about sixteen times more often in related
//! proteins than chance alone would give.

use crate::align::{self, AlignMode, GapCost};
use crate::codon::AminoAcid;
use crate::score::Scoring;
use crate::seq::Sequence;

/// The twenty residues the table is indexed by, in [`AminoAcid::ALL`] order.
pub const RESIDUES: [AminoAcid; 20] = [
    AminoAcid::Ala,
    AminoAcid::Arg,
    AminoAcid::Asn,
    AminoAcid::Asp,
    AminoAcid::Cys,
    AminoAcid::Gln,
    AminoAcid::Glu,
    AminoAcid::Gly,
    AminoAcid::His,
    AminoAcid::Ile,
    AminoAcid::Leu,
    AminoAcid::Lys,
    AminoAcid::Met,
    AminoAcid::Phe,
    AminoAcid::Pro,
    AminoAcid::Ser,
    AminoAcid::Thr,
    AminoAcid::Trp,
    AminoAcid::Tyr,
    AminoAcid::Val,
];

/// Table index of the gap row and column: one past the last residue.
pub const GAP_INDEX: usize = RESIDUES.len();

/// Gap price of the 250-PAM table: the lecture's slide leaves it to the
/// aligner, and the demo takes the rounded day rate, `-8`. Dearer than any
/// conservative replacement, so a gap only shows up when the two peptides
/// really differ in length.
pub const GAP: i32 = -8;

/// Upper triangle of the 250-PAM matrix, as printed; entries below the
/// diagonal are zero and filled in by [`symmetric`].
#[rustfmt::skip]
const UPPER: [[i8; 20]; 20] = [
    [ 2,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0],
    [-2,  6,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0],
    [ 0,  0,  2,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0],
    [ 0, -1,  2,  4,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0],
    [-2, -4, -4, -5, 12,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0],
    [ 0,  1,  1,  2, -5,  4,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0],
    [ 0, -1,  1,  3, -5,  2,  4,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0],
    [ 1, -3,  0,  1, -3, -1,  0,  5,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0],
    [-1,  2,  2,  1, -3,  3,  1, -2,  6,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0],
    [-1, -2, -2, -2, -2, -2, -2, -3, -2,  5,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0],
    [-2, -3, -3, -4, -6, -2, -3, -4, -2,  2,  6,  0,  0,  0,  0,  0,  0,  0,  0,  0],
    [-1,  3,  1,  0, -5,  1,  0, -2,  0, -2, -3,  5,  0,  0,  0,  0,  0,  0,  0,  0],
    [-1,  0, -2, -3, -5, -1, -2, -3, -2,  2,  4,  0,  6,  0,  0,  0,  0,  0,  0,  0],
    [-4, -4, -4, -6, -4, -5, -5, -5, -2,  1,  2, -5,  0,  9,  0,  0,  0,  0,  0,  0],
    [ 1,  0, -1, -1, -3,  0, -1, -1,  0, -2, -3, -1, -2, -5,  6,  0,  0,  0,  0,  0],
    [ 1,  0,  1,  0,  0, -1,  0,  1, -1, -1, -3,  0, -2, -3,  1,  2,  0,  0,  0,  0],
    [ 1, -1,  0,  0, -2, -1,  0,  0, -1,  0, -2,  0, -1, -3,  0,  1,  3,  0,  0,  0],
    [-6,  2, -4, -7, -8, -5, -7, -7, -3, -5, -2, -3, -4,  0, -6, -2, -5, 17,  0,  0],
    [-3, -4, -2, -4,  0, -4, -4, -5,  0, -1, -1, -4, -2,  7, -5, -3, -3,  0, 10,  0],
    [ 0, -2, -2, -2, -2, -2, -2, -1, -2,  4,  2, -2,  2, -1, -1, -1,  0, -6, -2,  4],
];

/// Mirrors [`UPPER`] into a full symmetric table.
const fn symmetric() -> [[i8; 20]; 20] {
    let mut table = [[0i8; 20]; 20];
    let mut row = 0;
    while row < 20 {
        let mut col = 0;
        while col < 20 {
            table[row][col] = if col <= row {
                UPPER[row][col]
            } else {
                UPPER[col][row]
            };
            col += 1;
        }
        row += 1;
    }
    table
}

/// One substitution table: twenty residues, symmetric, integer scores.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Substitution {
    /// Name in both languages, for the price list's label.
    pub name: (&'static str, &'static str),
    /// Score for a residue against a gap.
    pub gap: i32,
    /// Score of `row` against `col`.
    table: [[i8; 20]; 20],
}

/// The 250-PAM table the demo scores protein pairs with.
pub static PAM250: Substitution = Substitution {
    name: ("PAM250", "PAM250"),
    gap: GAP,
    table: symmetric(),
};

/// The `+1/-1/-1` rule written as the table it really is: one on the
/// diagonal, minus one everywhere else. Flipping to it is the quickest way to
/// see how little the flat rule knows.
pub static FLAT: Substitution = Substitution {
    name: ("统一打分", "flat +1/-1"),
    gap: -1,
    table: flat(),
};

/// Fills a table with `+1` on the diagonal and `-1` off it.
const fn flat() -> [[i8; 20]; 20] {
    let mut table = [[-1i8; 20]; 20];
    let mut index = 0;
    while index < 20 {
        table[index][index] = 1;
        index += 1;
    }
    table
}

impl Substitution {
    /// Score of two residues, in either order.
    pub fn score(&self, a: AminoAcid, b: AminoAcid) -> Option<i32> {
        Some(self.at(index_of(a)?, index_of(b)?))
    }

    /// Score at a table position. Index [`GAP_INDEX`] is the gap row or
    /// column, worth the table's own gap price against anything.
    pub fn at(&self, row: usize, col: usize) -> i32 {
        if row >= GAP_INDEX || col >= GAP_INDEX {
            self.gap
        } else {
            self.table[row][col] as i32
        }
    }

    /// The alignment scoring that reads this table.
    pub fn scoring(&'static self) -> Scoring {
        Scoring {
            hit: 1,
            miss: -1,
            gap: self.gap,
            matrix: Some(self),
        }
    }

    /// Byte-coded lookup for the alignment engine; `None` when either letter is
    /// outside the twenty, so the caller falls back to its own scheme.
    pub fn lookup(&self, a: u8, b: u8) -> Option<i32> {
        let a = AminoAcid::from_code(a as char)?;
        let b = AminoAcid::from_code(b as char)?;
        self.score(a, b)
    }

    /// Largest and smallest entry, used to normalize cell colours.
    pub fn extremes(&self) -> (i32, i32) {
        let mut high = 0;
        let mut low = 0;
        for row in self.table {
            for value in row {
                high = high.max(value as i32);
                low = low.min(value as i32);
            }
        }
        (high, low)
    }
}

/// Index of `acid` in [`RESIDUES`]; `None` for the stop signal.
pub fn index_of(acid: AminoAcid) -> Option<usize> {
    RESIDUES.iter().position(|entry| *entry == acid)
}

/// How free a substitution is, judged by side-chain family.
///
/// This is the same [`Group`] the genetic-code wheel colours by, so the reader
/// who has seen that screen already knows what "same family" means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The same residue on both sides.
    Same,
    /// Two residues of one family: a conservative replacement.
    Conservative,
    /// Two different families: a radical replacement.
    Radical,
    /// One side is a gap.
    Gap,
}

impl Verdict {
    /// Family of a residue, or `None` for a gap.
    fn of(a: Option<AminoAcid>, b: Option<AminoAcid>) -> Self {
        match (a, b) {
            (Some(a), Some(b)) if a == b => Verdict::Same,
            (Some(a), Some(b)) if a.group() == b.group() => Verdict::Conservative,
            (Some(_), Some(_)) => Verdict::Radical,
            _ => Verdict::Gap,
        }
    }
}

/// One aligned column, and the table cell it was read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lookup {
    /// Residue of the first row, `None` for a gap.
    pub a: Option<AminoAcid>,
    /// Residue of the second row, `None` for a gap.
    pub b: Option<AminoAcid>,
    /// Table row: an index into [`RESIDUES`], or [`GAP_INDEX`].
    pub row: usize,
    /// Table column, same convention as [`Lookup::row`].
    pub col: usize,
    /// What this column is worth.
    pub score: i32,
    /// Total up to and including this column.
    pub running: i32,
    /// Whether the swap is free, tolerated or drastic.
    pub verdict: Verdict,
}

/// A peptide pair replayed as a sequence of table lookups.
pub struct MatrixTrace {
    /// Columns in reading order; one tick reads one.
    pub lookups: Vec<Lookup>,
    /// Score of the whole alignment.
    pub total: i32,
    /// What the same alignment would score under `+1/-1/-1`.
    pub naive: i32,
}

impl MatrixTrace {
    /// Number of replayable states: one per column, plus the empty table.
    pub fn timeline_len(&self) -> usize {
        self.lookups.len() + 1
    }

    /// Columns already summed at `tick`.
    pub fn read(&self, tick: usize) -> usize {
        tick.min(self.lookups.len())
    }

    /// The column `tick` is reading, `None` at tick 0 and past the end.
    pub fn current(&self, tick: usize) -> Option<&Lookup> {
        tick.checked_sub(1)
            .and_then(|index| self.lookups.get(index))
    }

    /// Total after `tick` columns.
    pub fn running(&self, tick: usize) -> i32 {
        self.current(tick).map_or(0, |lookup| lookup.running)
    }
}

/// One peptide pair in [`EXAMPLES`].
pub struct MatrixExample {
    /// Stable id for `--example`.
    pub id: &'static str,
    /// Chinese name for the subtitle.
    pub zh: &'static str,
    /// English name for the subtitle.
    pub en: &'static str,
    /// First peptide: name and residues.
    pub a: (&'static str, &'static str),
    /// Second peptide: name and residues.
    pub b: (&'static str, &'static str),
}

impl MatrixExample {
    /// Aligns the pair under `table` and reads every column off it.
    pub fn trace(&self, table: &'static Substitution) -> MatrixTrace {
        let a = Sequence::new(self.a.0, self.a.1).expect("built-in peptide parses");
        let b = Sequence::new(self.b.0, self.b.1).expect("built-in peptide parses");
        let aligned = align::align_with(
            &a,
            &b,
            AlignMode::Global,
            table.scoring(),
            GapCost::Linear,
        );
        let plain = Scoring::default();
        let mut lookups = Vec::with_capacity(aligned.columns.len());
        let mut running = 0;
        for column in &aligned.columns {
            let first = side(column.a);
            let second = side(column.b);
            let score = table.at(first.1, second.1);
            running += score;
            lookups.push(Lookup {
                a: first.0,
                b: second.0,
                row: first.1,
                col: second.1,
                score,
                running,
                verdict: Verdict::of(first.0, second.0),
            });
        }
        debug_assert_eq!(running, aligned.best_score);
        MatrixTrace {
            lookups,
            total: running,
            naive: aligned
                .columns
                .iter()
                .map(|column| plain.column(column.a, column.b))
                .sum(),
        }
    }
}

/// Residue and its table index; a gap becomes `None` and [`GAP_INDEX`].
fn side(residue: Option<u8>) -> (Option<AminoAcid>, usize) {
    let Some(acid) = residue.and_then(|code| AminoAcid::from_code(code as char)) else {
        return (None, GAP_INDEX);
    };
    match index_of(acid) {
        Some(index) => (Some(acid), index),
        None => (None, GAP_INDEX),
    }
}

/// The peptide pairs the screen offers.
///
/// Both are short on purpose: the table is the subject, and five columns is as
/// much arithmetic as a reader can check against the grid at a glance. The
/// first pair covers all four verdicts (identical, two conservative swaps, one
/// radical one); the second differs by a single residue, so the gap row of the
/// table has to be read too.
pub static EXAMPLES: &[MatrixExample] = &[
    MatrixExample {
        id: "matrix-swaps",
        zh: "蛋白 · 两处保守、一处激进",
        en: "Protein · two kept, one broken",
        a: ("peptide-a", "RKLAC"),
        b: ("peptide-b", "KRDVC"),
    },
    MatrixExample {
        id: "matrix-gap",
        zh: "蛋白 · 少一个残基",
        en: "Protein · one residue short",
        a: ("peptide-a", "ACDEFGHIK"),
        b: ("peptide-b", "ACDFGHIK"),
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_residues_are_the_twenty_amino_acids_in_table_order() {
        assert_eq!(RESIDUES[..], AminoAcid::ALL[..20]);
        assert_eq!(index_of(AminoAcid::Ala), Some(0));
        assert_eq!(index_of(AminoAcid::Val), Some(19));
        assert_eq!(index_of(AminoAcid::Stop), None);
    }

    #[test]
    fn the_table_is_symmetric() {
        for row in 0..GAP_INDEX {
            for col in 0..GAP_INDEX {
                assert_eq!(
                    PAM250.at(row, col),
                    PAM250.at(col, row),
                    "({row}, {col}) is not mirrored"
                );
            }
        }
    }

    #[test]
    fn diagonal_and_spot_values_match_the_lecture() {
        let diagonal = [
            2, 6, 2, 4, 12, 4, 4, 5, 6, 5, 6, 5, 6, 9, 6, 2, 3, 17, 10, 4,
        ];
        for (index, expected) in diagonal.iter().enumerate() {
            assert_eq!(PAM250.at(index, index), *expected, "diagonal {index}");
        }
        assert_eq!(PAM250.score(AminoAcid::Arg, AminoAcid::Lys), Some(3));
        assert_eq!(PAM250.score(AminoAcid::Cys, AminoAcid::Trp), Some(-8));
        assert_eq!(PAM250.score(AminoAcid::Cys, AminoAcid::Cys), Some(12));
        assert_eq!(PAM250.at(GAP_INDEX, 7), GAP);
        assert_eq!(FLAT.at(GAP_INDEX, 7), -1);
        assert_eq!(FLAT.at(3, 3), 1);
        assert_eq!(FLAT.at(3, 4), -1);
    }

    #[test]
    fn every_row_prefers_its_own_residue() {
        // The property that makes the table readable: a residue never has a
        // better partner than itself.
        for index in 0..GAP_INDEX {
            for other in 0..GAP_INDEX {
                assert!(
                    PAM250.at(index, index) >= PAM250.at(index, other),
                    "row {index} scores {other} above itself"
                );
            }
        }
    }

    #[test]
    fn a_conservative_swap_outscores_a_radical_one() {
        // Arg for Lys keeps the charge; Cys for Trp does not.
        let conservative = PAM250.score(AminoAcid::Arg, AminoAcid::Lys).unwrap();
        let radical = PAM250.score(AminoAcid::Cys, AminoAcid::Trp).unwrap();
        assert!(conservative > 0 && radical < 0);
        assert_eq!(
            Verdict::of(Some(AminoAcid::Arg), Some(AminoAcid::Lys)),
            Verdict::Conservative
        );
        assert_eq!(
            Verdict::of(Some(AminoAcid::Cys), Some(AminoAcid::Trp)),
            Verdict::Radical
        );
        assert_eq!(
            Verdict::of(Some(AminoAcid::Cys), Some(AminoAcid::Cys)),
            Verdict::Same
        );
        assert_eq!(Verdict::of(Some(AminoAcid::Cys), None), Verdict::Gap);
    }

    #[test]
    fn the_sum_of_the_lookups_is_the_alignment_score() {
        for example in EXAMPLES {
            let trace = example.trace(&PAM250);
            let summed: i32 = trace.lookups.iter().map(|lookup| lookup.score).sum();
            assert_eq!(summed, trace.total, "{} does not add up", example.id);
            // Every running total is the sum of the columns before it.
            let mut running = 0;
            for lookup in &trace.lookups {
                running += lookup.score;
                assert_eq!(lookup.running, running, "{}", example.id);
            }
        }
    }

    #[test]
    fn the_first_tick_reads_nothing_and_the_last_reads_everything() {
        for example in EXAMPLES {
            let trace = example.trace(&PAM250);
            assert_eq!(trace.read(0), 0);
            assert!(trace.current(0).is_none());
            assert_eq!(trace.running(0), 0);
            let last = trace.timeline_len() - 1;
            assert_eq!(trace.read(last), trace.lookups.len());
            assert_eq!(trace.running(last), trace.total);
        }
    }

    #[test]
    fn the_matrix_beats_the_plus_minus_rule_on_every_example() {
        // The screen's whole point: a table is not a rule with two numbers.
        for example in EXAMPLES {
            let trace = example.trace(&PAM250);
            assert!(
                trace.total > trace.naive,
                "{} scores no better under PAM250",
                example.id
            );
        }
    }

    #[test]
    fn the_flat_table_reproduces_the_two_number_scheme() {
        // Read as a table, `+1/-1/-1` is just a matrix that knows nothing
        // about chemistry: on the diagonal or off it, and nothing between.
        for example in EXAMPLES {
            let flat = example.trace(&FLAT);
            assert_eq!(flat.total, flat.naive, "{}", example.id);
            assert!(flat.lookups.iter().all(|lookup| lookup.score.abs() <= 1));
        }
    }

    #[test]
    fn every_example_only_uses_the_twenty_residues() {
        for example in EXAMPLES {
            for (_, text) in [example.a, example.b] {
                for code in text.bytes() {
                    let acid = AminoAcid::from_code(code as char).unwrap_or_else(|| {
                        panic!("{} has an unknown residue", example.id)
                    });
                    assert!(index_of(acid).is_some(), "{}: {acid:?}", example.id);
                }
            }
        }
    }
}
