//! The edit-distance scene: the alignment table read as a count of edits.
//!
//! Unit cost for substitution, insertion and deletion, so the number in each
//! cell is literally "how many edits turn this prefix into that one".

use crate::align::{AlignMode, AlignTrace, PairExample};
use crate::score::Scoring;

/// Edit-distance examples, unit cost for every operation.
pub static EXAMPLES: &[PairExample] = &[
    PairExample {
        id: "edit-dna",
        zh: "DNA · 编辑距离",
        en: "DNA · edit distance",
        a: ("seq1", "GATTACA"),
        b: ("seq2", "GCATGCA"),
    },
    PairExample {
        id: "edit-words",
        zh: "单词 · 编辑距离",
        en: "Words · edit distance",
        a: ("kitten", "KITTEN"),
        b: ("sitting", "SITTING"),
    },
];

/// Looks up an edit-distance example by identifier.
pub fn example(id: &str) -> Option<&'static PairExample> {
    EXAMPLES.iter().find(|entry| entry.id == id)
}

/// Builds the unit-cost trace for one example.
pub fn trace(example: &PairExample) -> AlignTrace {
    example.trace(AlignMode::Global, Scoring::edit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_example_costs_a_small_number_of_edits() {
        for entry in EXAMPLES {
            let trace = entry.trace(AlignMode::Global, Scoring::edit());
            assert!(trace.is_edit(), "{}", entry.id);
            let (substitutions, deletions, insertions) = trace.edit_ops();
            assert_eq!(
                substitutions + deletions + insertions,
                trace.best_cost() as usize,
                "{}",
                entry.id
            );
        }
        assert_eq!(
            example("edit-words")
                .unwrap()
                .trace(AlignMode::Global, Scoring::edit())
                .best_cost(),
            3
        );
    }
}
