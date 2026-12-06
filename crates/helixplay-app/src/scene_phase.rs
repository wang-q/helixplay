//! The phase vocabulary: one word for what a tick is doing.
//!
//! The HUD prints a phase beside the step counter; a screen whose copy file
//! scripts its stages names its phases there too (`stage.phase: walk=tally`).
//! Both readings are the same word, so the word, the variant and the label are
//! one row of [`PHASES`]. A new phase is one variant, one row, and one `Key` in
//! `loc.rs` — no `match` grows anywhere.

use crate::loc::Key;

/// Phase of the current trace, shown next to the step counter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The wheel lighting up one reading step at a time.
    Read,
    /// Alignment table being filled.
    Fill,
    /// A trie growing one character at a time.
    Build,
    /// Traceback walking the chosen cells.
    Trace,
    /// Tree clusters being merged.
    Merge,
    /// A search walking the candidates and backing out of dead branches.
    Search,
    /// Flipping spans until the genome is in order.
    Sort,
    /// Reading a finished block back, one column at a time.
    Scan,
    /// k-means: the centres are placed and nothing is assigned yet.
    Seed,
    /// k-means: every point joins its nearest centre.
    Assign,
    /// k-means: every centre moves to the mean of its members.
    Recenter,
    /// Crossing edges of a graph, one read at a time.
    Walk,
    /// Counting the ways to twenty.
    Count,
    /// What the bench said about the count.
    Test,
    /// Writing the aligned sequence back into the graph.
    Insert,
    /// Reading the heaviest path off the finished graph.
    Consensus,
    /// Walking one lineage towards the root.
    Climb,
    /// Other lineages meeting the one already on screen.
    Join,
    /// Cutting across one rank to show its nodes at different depths.
    Rank,
    /// Dropping every node with a single child.
    Prune,
    /// Cutting a window of k bases out of a strand.
    Cut,
    /// Keeping one k-mer in `scale`, by hash.
    Sample,
    /// Turning a Jaccard index into a distance.
    Convert,
    /// Filling a distance matrix.
    Table,
    /// Appending hits to a chain by score alone.
    Greedy,
    /// Asking every block which predecessor pays.
    Best,
    /// Edit distance reached in waves instead of rows.
    Wave,
    /// Character methods: parsimony sets, or likelihood partials, climbing.
    Rise,
    /// Parsimony: letters coming back down as single letters.
    Fall,
    /// Burrows-Wheeler: one pattern letter cutting the band of candidate rows.
    Narrow,
    /// Netting: one chain landing in a space a better chain left free.
    Nest,
    /// Quantification: one round of splitting reads, then counting them back.
    Estimate,
    /// Weighing: one read folded into the belief at a disputed site.
    Weigh,
    /// Phasing: one read tying two sites, or failing to.
    Link,
    /// Counting pairs into a table, one aligned column per tick.
    Tally,
    /// Turning those counts into scores: the share, then the log.
    Score,
    /// Reads landing on the genome, one per tick.
    Spread,
    /// Counting what the run saw and what it missed.
    Seen,
    /// Putting a batch of tests in order, then walking the list.
    Order,
    /// Sorting one codon's changes into synonymous and nonsynonymous.
    Classify,
    /// Correcting a proportion for the changes a site can hide.
    Correct,
    /// Dividing two running totals into the number the screen is about.
    Ratio,
    /// Borrowing a pooled value so one noisy row can be read against it.
    Pool,
    /// Handing the labels out again to see what the gap would have been.
    Draw,
}

/// Every phase, in enum order: the word a copy file writes, the variant, and
/// the label the HUD prints.
///
/// The word is lowercase and spelled the way a sentence would say it; it is the
/// only name a phase has, so `stage.phase: walk=tally` cannot drift from what
/// the HUD calls the same tick.
pub const PHASES: &[(&str, Phase, Key)] = &[
    ("read", Phase::Read, Key::PhaseRead),
    ("fill", Phase::Fill, Key::PhaseFill),
    ("build", Phase::Build, Key::PhaseBuild),
    ("trace", Phase::Trace, Key::PhaseTrace),
    ("merge", Phase::Merge, Key::PhaseMerge),
    ("search", Phase::Search, Key::PhaseSearch),
    ("sort", Phase::Sort, Key::PhaseSort),
    ("scan", Phase::Scan, Key::PhaseScan),
    ("seed", Phase::Seed, Key::PhaseSeed),
    ("assign", Phase::Assign, Key::PhaseAssign),
    ("recenter", Phase::Recenter, Key::PhaseRecenter),
    ("walk", Phase::Walk, Key::PhaseWalk),
    ("count", Phase::Count, Key::PhaseCount),
    ("test", Phase::Test, Key::PhaseTest),
    ("insert", Phase::Insert, Key::PhaseInsert),
    ("consensus", Phase::Consensus, Key::PhaseConsensus),
    ("climb", Phase::Climb, Key::PhaseClimb),
    ("join", Phase::Join, Key::PhaseJoin),
    ("rank", Phase::Rank, Key::PhaseRank),
    ("prune", Phase::Prune, Key::PhasePrune),
    ("cut", Phase::Cut, Key::PhaseCut),
    ("sample", Phase::Sample, Key::PhaseSample),
    ("convert", Phase::Convert, Key::PhaseConvert),
    ("table", Phase::Table, Key::PhaseTable),
    ("greedy", Phase::Greedy, Key::PhaseGreedy),
    ("best", Phase::Best, Key::PhaseBest),
    ("wave", Phase::Wave, Key::PhaseWave),
    ("rise", Phase::Rise, Key::PhaseRise),
    ("fall", Phase::Fall, Key::PhaseFall),
    ("narrow", Phase::Narrow, Key::PhaseNarrow),
    ("nest", Phase::Nest, Key::PhaseNest),
    ("estimate", Phase::Estimate, Key::PhaseEstimate),
    ("weigh", Phase::Weigh, Key::PhaseWeigh),
    ("link", Phase::Link, Key::PhaseLink),
    ("tally", Phase::Tally, Key::PhaseTally),
    ("score", Phase::Score, Key::PhaseScore),
    ("spread", Phase::Spread, Key::PhaseSpread),
    ("seen", Phase::Seen, Key::PhaseSeen),
    ("order", Phase::Order, Key::PhaseOrder),
    ("classify", Phase::Classify, Key::PhaseClassify),
    ("correct", Phase::Correct, Key::PhaseCorrect),
    ("ratio", Phase::Ratio, Key::PhaseRatio),
    ("pool", Phase::Pool, Key::PhasePool),
    ("draw", Phase::Draw, Key::PhaseDraw),
];

impl Phase {
    /// The phase a copy file's word names, if it names one at all.
    pub fn from_name(name: &str) -> Option<Phase> {
        PHASES
            .iter()
            .find(|(word, _, _)| *word == name)
            .map(|(_, phase, _)| *phase)
    }

    /// The HUD's label for this phase.
    pub fn label(self) -> Key {
        PHASES
            .iter()
            .find(|(_, phase, _)| *phase == self)
            .map(|(_, _, key)| *key)
            .expect("every phase has a row in PHASES")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::loc::{Lang, Loc};

    /// The table is the only list: every variant is in it, every word names
    /// exactly one variant, and every label is a sentence in both languages.
    #[test]
    fn every_phase_has_one_word_and_one_label() {
        assert_eq!(PHASES.len(), 44, "a variant was added without a row");
        for (index, (word, phase, label)) in PHASES.iter().enumerate() {
            assert_eq!(
                Phase::from_name(word),
                Some(*phase),
                "`{word}` does not name its own row"
            );
            assert_eq!(phase.label(), *label);
            for lang in [Lang::Zh, Lang::En] {
                assert!(
                    !Loc { lang }.text(*label).is_empty(),
                    "`{word}` has no label in {lang:?}"
                );
            }
            for (other, _, _) in &PHASES[index + 1..] {
                assert_ne!(word, other, "two phases are spelled `{word}`");
            }
            for (_, other, _) in &PHASES[index + 1..] {
                assert_ne!(phase, other, "`{word}` is asked for twice");
            }
        }
    }

    #[test]
    fn a_word_that_names_no_phase_is_refused() {
        assert_eq!(Phase::from_name("walking"), None);
        assert_eq!(Phase::from_name("WALK"), None);
    }
}
