//! The dynamic-programming scene: the smallest possible alignment table.
//!
//! Same recurrence as `align`, with unit costs, on a table small enough to
//! read cell by cell. Kept in its own module so the scene's data and its
//! preset live next to each other rather than in a shared example table.

use crate::align::{AlignMode, AlignTrace, PairExample};
use crate::score::Scoring;

/// Examples for the dynamic-programming scene. The first one is the table
/// worked through in the reference notes; both stay under twenty cells.
pub static EXAMPLES: &[PairExample] = &[
    PairExample {
        id: "dp-lecture",
        zh: "ABBA → ACA（讲义例子）",
        en: "ABBA to ACA (lecture)",
        a: ("seq1", "ABBA"),
        b: ("seq2", "ACA"),
    },
    PairExample {
        id: "dp-tiny",
        zh: "AC → GC（三格宽）",
        en: "AC to GC (three cells wide)",
        a: ("seq1", "AC"),
        b: ("seq2", "GC"),
    },
];

/// Looks up a dynamic-programming example by identifier.
pub fn example(id: &str) -> Option<&'static PairExample> {
    EXAMPLES.iter().find(|entry| entry.id == id)
}

/// Builds the tiny unit-cost table for one example.
pub fn trace(example: &PairExample) -> AlignTrace {
    example.trace(AlignMode::Global, Scoring::edit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_examples_stay_small_enough_to_read() {
        for entry in EXAMPLES {
            let trace = entry.trace(AlignMode::Global, Scoring::edit());
            assert!(
                trace.rows * trace.cols <= 20,
                "{} has {} cells",
                entry.id,
                trace.rows * trace.cols
            );
        }
        assert_eq!(
            example("dp-lecture")
                .unwrap()
                .trace(AlignMode::Global, Scoring::edit())
                .best_cost(),
            2
        );
    }
}
