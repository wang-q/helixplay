//! Built-in teaching examples.
//!
//! Examples live in the core rather than the viewer so the offline tools can
//! dump the same traces the app draws; names carry both languages.

use crate::align::{AlignMode, AlignTrace, align};
use crate::score::Scoring;
use crate::seq::Sequence;
use crate::tree::{DistanceModel, TreeTrace, upgma};

/// A pair of sequences for the alignment demo.
pub struct AlignExample {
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

/// A set of equal-length sequences for the tree demo.
pub struct TreeExample {
    /// Stable identifier used by `--example` and the CLI tools.
    pub id: &'static str,
    /// Chinese title.
    pub zh: &'static str,
    /// English title.
    pub en: &'static str,
    /// Taxa in display order: name and residues.
    pub taxa: &'static [(&'static str, &'static str)],
}

impl AlignExample {
    /// Builds the trace for this example.
    pub fn trace(&self, mode: AlignMode, scoring: Scoring) -> AlignTrace {
        let a = Sequence::new(self.a.0, self.a.1).expect("built-in example is valid");
        let b = Sequence::new(self.b.0, self.b.1).expect("built-in example is valid");
        align(&a, &b, mode, scoring)
    }
}

impl TreeExample {
    /// Builds the taxon list for this example.
    pub fn taxa(&self) -> Vec<Sequence> {
        self.taxa
            .iter()
            .map(|(name, text)| {
                Sequence::new(*name, text).expect("built-in example is valid")
            })
            .collect()
    }

    /// Builds the clustering trace for this example.
    pub fn trace(&self, model: DistanceModel) -> TreeTrace {
        upgma(&self.taxa(), model)
    }
}

/// Alignment examples, shortest first.
pub static ALIGN_EXAMPLES: &[AlignExample] = &[
    AlignExample {
        id: "dna-global",
        zh: "DNA · 全局比对",
        en: "DNA · global",
        a: ("seq1", "GATTACA"),
        b: ("seq2", "GCATGCA"),
    },
    AlignExample {
        id: "dna-local",
        zh: "DNA · 局部比对",
        en: "DNA · local",
        a: ("read1", "TTACGTAA"),
        b: ("read2", "GGACGTCC"),
    },
    AlignExample {
        id: "protein",
        zh: "蛋白 · 全局比对",
        en: "Protein · global",
        a: ("HEAGAWGHE", "HEAGAWGHEE"),
        b: ("PAWHEAE", "PAWHEAE"),
    },
    AlignExample {
        id: "dna-long",
        zh: "DNA · 较长序列",
        en: "DNA · longer pair",
        a: ("gene-a", "ACGTTGCAGATTACAGGCTA"),
        b: ("gene-b", "ACGTTGCAGTTTACAGCTA"),
    },
];

/// Edit-distance examples: unit cost for substitution, insertion and deletion.
pub static EDIT_EXAMPLES: &[AlignExample] = &[
    AlignExample {
        id: "edit-dna",
        zh: "DNA · 编辑距离",
        en: "DNA · edit distance",
        a: ("seq1", "GATTACA"),
        b: ("seq2", "GCATGCA"),
    },
    AlignExample {
        id: "edit-words",
        zh: "单词 · 编辑距离",
        en: "Words · edit distance",
        a: ("kitten", "KITTEN"),
        b: ("sitting", "SITTING"),
    },
];

/// Examples for the dynamic-programming scene: small enough to read cell by
/// cell. The first one is the table worked through in the reference notes.
pub static DP_EXAMPLES: &[AlignExample] = &[
    AlignExample {
        id: "dp-lecture",
        zh: "ABBA → ACA（讲义例子）",
        en: "ABBA to ACA (lecture)",
        a: ("seq1", "ABBA"),
        b: ("seq2", "ACA"),
    },
    AlignExample {
        id: "dp-tiny",
        zh: "AC → GC（三格宽）",
        en: "AC to GC (three cells wide)",
        a: ("seq1", "AC"),
        b: ("seq2", "GC"),
    },
];

/// Tree examples, fewest taxa first.
pub static TREE_EXAMPLES: &[TreeExample] = &[
    TreeExample {
        id: "apes",
        zh: "四种类人猿",
        en: "Four apes",
        taxa: &[
            ("human", "ACGTACGTACGT"),
            ("chimp", "ACGTACGTACGA"),
            ("gorilla", "ACGTACGAACGA"),
            ("orangutan", "TTTTTTTTTTTA"),
        ],
    },
    TreeExample {
        id: "strains",
        zh: "六个菌株",
        en: "Six strains",
        taxa: &[
            ("st-01", "ACGTTGCAACGTTGCA"),
            ("st-02", "ACGTTGCAACGTTGAA"),
            ("st-03", "ACGTTGCATCGTTGCA"),
            ("st-04", "ACGTTGCATCGTTGAA"),
            ("st-05", "TTTTGGGGCCCCAAAA"),
            ("st-06", "TTTTGGGGCCCCAAAT"),
        ],
    },
];

/// Looks up an alignment example by identifier.
pub fn align_example(id: &str) -> Option<&'static AlignExample> {
    ALIGN_EXAMPLES.iter().find(|example| example.id == id)
}

/// Looks up an edit-distance example by identifier.
pub fn edit_example(id: &str) -> Option<&'static AlignExample> {
    EDIT_EXAMPLES.iter().find(|example| example.id == id)
}

/// Looks up a dynamic-programming example by identifier.
pub fn dp_example(id: &str) -> Option<&'static AlignExample> {
    DP_EXAMPLES.iter().find(|example| example.id == id)
}

/// Looks up a tree example by identifier.
pub fn tree_example(id: &str) -> Option<&'static TreeExample> {
    TREE_EXAMPLES.iter().find(|example| example.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_alignment_example_builds_a_trace() {
        for example in ALIGN_EXAMPLES {
            let trace = example.trace(AlignMode::Global, Scoring::default());
            assert!(!trace.columns.is_empty(), "{} has no alignment", example.id);
            assert_eq!(trace.stats.columns, trace.columns.len());
        }
    }

    #[test]
    fn the_local_example_finds_a_shorter_core_than_global() {
        let example = align_example("dna-local").unwrap();
        let global = example.trace(AlignMode::Global, Scoring::default());
        let local = example.trace(AlignMode::Local, Scoring::default());
        assert!(local.stats.columns < global.stats.columns);
        assert!(local.stats.identity() >= global.stats.identity());
    }

    #[test]
    fn every_edit_example_costs_a_small_number_of_edits() {
        for example in EDIT_EXAMPLES {
            let trace = example.trace(AlignMode::Global, Scoring::edit());
            assert!(trace.is_edit(), "{}", example.id);
            let (substitutions, deletions, insertions) = trace.edit_ops();
            assert_eq!(
                substitutions + deletions + insertions,
                trace.best_cost() as usize,
                "{}",
                example.id
            );
        }
        assert_eq!(
            edit_example("edit-words")
                .unwrap()
                .trace(AlignMode::Global, Scoring::edit())
                .best_cost(),
            3
        );
    }

    #[test]
    fn the_dp_examples_stay_small_enough_to_read() {
        for example in DP_EXAMPLES {
            let trace = example.trace(AlignMode::Global, Scoring::edit());
            assert!(
                trace.rows * trace.cols <= 20,
                "{} has {} cells",
                example.id,
                trace.rows * trace.cols
            );
        }
        assert_eq!(
            dp_example("dp-lecture")
                .unwrap()
                .trace(AlignMode::Global, Scoring::edit())
                .best_cost(),
            2
        );
    }

    #[test]
    fn every_tree_example_builds_a_rooted_tree() {
        for example in TREE_EXAMPLES {
            let trace = example.trace(DistanceModel::P);
            assert_eq!(
                trace.nodes.len(),
                2 * example.taxa.len() - 1,
                "{}",
                example.id
            );
            assert_eq!(trace.descendants(trace.root).len(), example.taxa.len());
        }
    }

    #[test]
    fn the_ape_example_groups_human_with_chimp() {
        let trace = tree_example("apes").unwrap().trace(DistanceModel::P);
        let first = &trace.steps[0];
        assert_eq!(first.left, 0);
        assert_eq!(first.right, 1);
        assert!(trace.max_height() > 0.0);
    }
}
