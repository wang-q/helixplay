//! The phase vocabulary: one word for what a tick is doing.
//!
//! The HUD prints a phase beside the step counter; a screen whose copy file
//! scripts its stages names its phases there too (`stage.phase: walk=tally`).
//! Both readings are the same word, so the word and the variant are one row of
//! [`PHASES`]. A new phase is one variant and one row; the HUD's label for it is
//! the host's `loc::Key`, looked up there, so this crate stays out of `loc`.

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

/// Every phase, in enum order: the word a copy file writes, and the variant.
///
/// The word is lowercase and spelled the way a sentence would say it; it is the
/// only name a phase has, so `stage.phase: walk=tally` cannot drift from what
/// the HUD calls the same tick. The HUD's label is the host's, by variant.
pub const PHASES: &[(&str, Phase)] = &[
    ("read", Phase::Read),
    ("fill", Phase::Fill),
    ("build", Phase::Build),
    ("trace", Phase::Trace),
    ("merge", Phase::Merge),
    ("search", Phase::Search),
    ("sort", Phase::Sort),
    ("scan", Phase::Scan),
    ("seed", Phase::Seed),
    ("assign", Phase::Assign),
    ("recenter", Phase::Recenter),
    ("walk", Phase::Walk),
    ("count", Phase::Count),
    ("test", Phase::Test),
    ("insert", Phase::Insert),
    ("consensus", Phase::Consensus),
    ("climb", Phase::Climb),
    ("join", Phase::Join),
    ("rank", Phase::Rank),
    ("prune", Phase::Prune),
    ("cut", Phase::Cut),
    ("sample", Phase::Sample),
    ("convert", Phase::Convert),
    ("table", Phase::Table),
    ("greedy", Phase::Greedy),
    ("best", Phase::Best),
    ("wave", Phase::Wave),
    ("rise", Phase::Rise),
    ("fall", Phase::Fall),
    ("narrow", Phase::Narrow),
    ("nest", Phase::Nest),
    ("estimate", Phase::Estimate),
    ("weigh", Phase::Weigh),
    ("link", Phase::Link),
    ("tally", Phase::Tally),
    ("score", Phase::Score),
    ("spread", Phase::Spread),
    ("seen", Phase::Seen),
    ("order", Phase::Order),
    ("classify", Phase::Classify),
    ("correct", Phase::Correct),
    ("ratio", Phase::Ratio),
    ("pool", Phase::Pool),
    ("draw", Phase::Draw),
];

impl Phase {
    /// The phase a copy file's word names, if it names one at all.
    pub fn from_name(name: &str) -> Option<Phase> {
        PHASES
            .iter()
            .find(|(word, _)| *word == name)
            .map(|(_, phase)| *phase)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The table is the only list: every variant is in it, and every word names
    /// exactly one variant.
    #[test]
    fn every_phase_has_one_word() {
        assert_eq!(PHASES.len(), 44, "a variant was added without a row");
        for (index, (word, phase)) in PHASES.iter().enumerate() {
            assert_eq!(
                Phase::from_name(word),
                Some(*phase),
                "`{word}` does not name its own row"
            );
            for (other, _) in &PHASES[index + 1..] {
                assert_ne!(word, other, "two phases are spelled `{word}`");
            }
            for (_, other) in &PHASES[index + 1..] {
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
