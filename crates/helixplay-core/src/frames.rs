//! Six reading frames: one strand read three ways in each direction.
//!
//! Reference: `LOPRESTI-L1` (p. 35). Nothing says where a codon starts, so the
//! same double strand can be cut three ways going one direction and three ways
//! going the other. Only one of the six usually runs from a start codon to a
//! stop codon with a protein in between, and that is the one called a gene.
//!
//! The trace is the comparison itself: tick 0 lays the six rows down as bare
//! DNA, each tick reads one more frame into codons and amino acids, and the
//! last tick marks the longest open reading frame of the six.

use crate::codon::Codon;

/// Frames per strand; six in all.
pub const FRAMES: usize = 6;

/// One DNA sequence and the six ways of reading it.
pub struct FrameExample {
    /// Stable id for `--example`.
    pub id: &'static str,
    /// Name in the HUD subtitle.
    pub zh: &'static str,
    /// Name in the HUD subtitle.
    pub en: &'static str,
    /// The strand as it came off the sequencer, 5' end first.
    pub dna: &'static str,
}

/// Which strand a frame reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strand {
    /// The strand as written.
    Forward,
    /// Its reverse complement, read 5' to 3' the other way.
    Reverse,
}

/// One reading frame: triplets from an offset, and the longest open reading
/// frame among them.
#[derive(Clone, Debug)]
pub struct Frame {
    /// Strand this frame reads.
    pub strand: Strand,
    /// Bases skipped before the first codon: 0, 1 or 2.
    pub offset: usize,
    /// Codons from the offset; a trailing one or two bases do not make one.
    pub codons: Vec<Codon>,
    /// Longest stretch that runs from `ATG` to a stop codon (or the end).
    pub orf: Option<Orf>,
}

/// A stretch that starts at `ATG` and stops at the first stop codon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Orf {
    /// Codon the stretch starts at, always an `ATG`.
    pub first: usize,
    /// Last codon that codes for an amino acid.
    pub last: usize,
    /// Codon index of the stop that ends it; `None` when the row runs out.
    pub stop: Option<usize>,
}

impl Orf {
    /// Amino acids the stretch spells, methionine included.
    pub fn acids(self) -> usize {
        self.last + 1 - self.first
    }

    /// True when a stop codon, not the end of the row, finished it.
    pub fn closed(self) -> bool {
        self.stop.is_some()
    }
}

/// One sequence, its reverse complement, and all six frames.
pub struct FramesTrace {
    forward: String,
    reverse: String,
    frames: Vec<Frame>,
    /// Frame index and stretch of the longest open reading frame.
    longest: Option<(usize, Orf)>,
    /// Frames read by `tick`, the last tick added for the answer.
    opened: usize,
}

/// Reads one sequence in all six frames.
pub fn read(dna: &str) -> FramesTrace {
    let forward: String = dna
        .chars()
        .filter_map(|base| match base.to_ascii_uppercase() {
            // `U` is the RNA spelling of the same base: the rows are drawn as
            // DNA, so it is folded rather than dropped.
            'U' => Some('T'),
            'A' | 'C' | 'G' | 'T' => Some(base.to_ascii_uppercase()),
            _ => None,
        })
        .collect();
    let reverse = revcomp(&forward);

    let mut frames = Vec::with_capacity(FRAMES);
    for strand in [Strand::Forward, Strand::Reverse] {
        let text = match strand {
            Strand::Forward => &forward,
            Strand::Reverse => &reverse,
        };
        for offset in 0..3 {
            frames.push(cut(text, strand, offset));
        }
    }

    let mut longest: Option<(usize, Orf)> = None;
    for (index, frame) in frames.iter().enumerate() {
        let Some(orf) = frame.orf else {
            continue;
        };
        if longest.is_none_or(|(_, best)| orf.acids() > best.acids()) {
            longest = Some((index, orf));
        }
    }

    FramesTrace {
        forward,
        reverse,
        frames,
        longest,
        opened: 0,
    }
}

/// Cuts one strand into codons from `offset` and finds its longest stretch.
fn cut(text: &str, strand: Strand, offset: usize) -> Frame {
    let bases: Vec<char> = text.chars().collect();
    let mut codons = Vec::new();
    let mut at = offset;
    while at + 3 <= bases.len() {
        let triplet: String = bases[at..at + 3].iter().collect();
        match Codon::parse(&triplet) {
            Some(codon) => codons.push(codon),
            None => break,
        }
        at += 3;
    }
    let orf = longest_orf(&codons);
    Frame {
        strand,
        offset,
        codons,
        orf,
    }
}

/// The longest run of codons that starts at `ATG` and ends at a stop.
///
/// A stretch with no stop before the row runs out still counts: an open
/// reading frame is open, and the screen says so rather than pretending the
/// sequence ended with a stop.
fn longest_orf(codons: &[Codon]) -> Option<Orf> {
    let mut best: Option<Orf> = None;
    for (first, codon) in codons.iter().enumerate() {
        if !codon.amino().is_start() {
            continue;
        }
        let mut last = first;
        let mut stop = None;
        for (step, next) in codons.iter().enumerate().skip(first + 1) {
            if next.amino().is_stop() {
                stop = Some(step);
                break;
            }
            last = step;
        }
        let orf = Orf { first, last, stop };
        if best.is_none_or(|held| orf.acids() > held.acids()) {
            best = Some(orf);
        }
    }
    best
}

/// Reverse complement, with the usual DNA pairing.
pub fn revcomp(text: &str) -> String {
    text.chars()
        .rev()
        .map(|base| match base {
            'A' => 'T',
            'T' => 'A',
            'C' => 'G',
            'G' => 'C',
            other => other,
        })
        .collect()
}

impl FramesTrace {
    /// The strand as given, cleaned to upper-case `ACGT`.
    pub fn forward(&self) -> &str {
        &self.forward
    }

    /// Its reverse complement, the strand the other three frames read.
    pub fn reverse(&self) -> &str {
        &self.reverse
    }

    /// The strand a frame index reads.
    pub fn text_of(&self, index: usize) -> &str {
        match self.frames[index].strand {
            Strand::Forward => &self.forward,
            Strand::Reverse => &self.reverse,
        }
    }

    /// One of the six frames, in reading order: `+1 +2 +3 −1 −2 −3`.
    pub fn frame(&self, index: usize) -> &Frame {
        &self.frames[index]
    }

    /// Bases this sequence has; a trailing one or two are not a codon.
    pub fn bases(&self) -> usize {
        self.forward.len()
    }

    /// Frames read by `tick`; every frame after the answer tick.
    pub fn opened_at(&self, tick: usize) -> usize {
        tick.min(FRAMES)
    }

    /// Frames read by [`Self::opened`], the state before the answer tick.
    pub fn opened(&self) -> usize {
        self.opened
    }

    /// Points the replay at `tick`: frames open one at a time, the last state
    /// adds the answer.
    pub fn seek(&mut self, tick: usize) {
        self.opened = self.opened_at(tick);
    }

    /// True on the last tick, when the longest frame is marked.
    pub fn answered(&self, tick: usize) -> bool {
        tick + 1 >= self.timeline_len()
    }

    /// Replayable states: undecoded, one per frame, then the answer.
    pub fn timeline_len(&self) -> usize {
        FRAMES + 2
    }

    /// Frame index and stretch of the longest open reading frame.
    pub fn longest(&self) -> Option<(usize, Orf)> {
        self.longest
    }

    /// Amino acids the longest frame spells.
    pub fn longest_acids(&self) -> usize {
        self.longest.map_or(0, |(_, orf)| orf.acids())
    }
}

impl Frame {
    /// Strand and offset, e.g. `+2` or `−3`.
    pub fn label(&self) -> String {
        let sign = match self.strand {
            Strand::Forward => '+',
            Strand::Reverse => '−',
        };
        format!("{sign}{}", self.offset + 1)
    }

    /// Amino acids this frame spells overall, stops excluded.
    pub fn acids(&self) -> usize {
        self.codons
            .iter()
            .filter(|codon| !codon.amino().is_stop())
            .count()
    }

    /// True when the frame has a start codon at all.
    pub fn has_start(&self) -> bool {
        self.codons.iter().any(|codon| codon.amino().is_start())
    }

    /// Every base of the row, so a reader can see the same letters shifted.
    pub fn triplet(&self, index: usize) -> String {
        self.codons
            .get(index)
            .map(|codon| codon.rna())
            .unwrap_or_default()
    }
}

/// The examples on the `E` key: the same gene on either strand.
pub static EXAMPLES: &[FrameExample] = &[
    FrameExample {
        id: "frames-gene",
        zh: "正链读得到，挪一格就散",
        en: "Forward-strand gene",
        dna: "ATGGTGCACCTGACTCCTGAGGAGAAGTCTTAA",
    },
    FrameExample {
        id: "frames-flip",
        zh: "同一段 DNA，基因在反链上",
        en: "Reverse-strand gene",
        dna: "TTAAGACTTCTCCTCAGGAGTCAGGTGCACCAT",
    },
];

/// Looks up an example id.
pub fn example(id: &str) -> Option<&'static FrameExample> {
    EXAMPLES.iter().find(|entry| entry.id == id)
}

impl FrameExample {
    /// Reads this example in all six frames.
    pub fn trace(&self) -> FramesTrace {
        read(self.dna)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codon::AminoAcid;

    fn code(acid: AminoAcid) -> char {
        acid.code()
    }

    #[test]
    fn six_frames_cover_both_strands_and_all_three_offsets() {
        let trace = EXAMPLES[0].trace();
        assert_eq!(trace.timeline_len(), FRAMES + 2);
        let labels: Vec<String> = (0..FRAMES).map(|i| trace.frame(i).label()).collect();
        assert_eq!(labels, ["+1", "+2", "+3", "−1", "−2", "−3"]);
        for index in 0..3 {
            assert_eq!(trace.frame(index).strand, Strand::Forward);
            assert_eq!(trace.frame(index).offset, index);
        }
        for index in 3..FRAMES {
            assert_eq!(trace.frame(index).strand, Strand::Reverse);
            assert_eq!(trace.frame(index).offset, index - 3);
        }
    }

    #[test]
    fn every_base_lands_in_a_codon_unless_a_row_runs_out() {
        let trace = EXAMPLES[0].trace();
        for index in 0..FRAMES {
            let frame = trace.frame(index);
            let covered = frame.codons.len() * 3 + frame.offset;
            assert!(covered <= trace.bases());
            assert!(
                trace.bases() - covered < 3,
                "{} left {} bases unused",
                frame.label(),
                trace.bases() - covered
            );
        }
    }

    #[test]
    fn the_forward_frame_spells_the_known_stretch() {
        let trace = EXAMPLES[0].trace();
        let first = trace.frame(0);
        let acids: Vec<char> = first.codons.iter().map(|c| code(c.amino())).collect();
        assert_eq!(
            acids,
            ['M', 'V', 'H', 'L', 'T', 'P', 'E', 'E', 'K', 'S', '*']
        );
        let orf = first.orf.expect("the forward frame has a gene");
        assert_eq!(orf.first, 0);
        assert_eq!(orf.acids(), 10, "methionine through the last sense codon");
        assert_eq!(orf.stop, Some(10));
        assert!(orf.closed());
    }

    #[test]
    fn the_other_five_frames_are_shorter() {
        let trace = EXAMPLES[0].trace();
        let (index, orf) = trace.longest().expect("one frame wins");
        assert_eq!(index, 0);
        assert_eq!(orf.acids(), trace.longest_acids());
        for other in 0..FRAMES {
            let acids = trace.frame(other).orf.map_or(0, Orf::acids);
            assert!(acids <= trace.longest_acids(), "{} beat the answer", other);
        }
        assert_eq!(trace.longest_acids(), 10);
    }

    #[test]
    fn reading_the_complement_flips_the_answer_to_the_other_strand() {
        let forward = EXAMPLES[0].trace();
        let flipped = EXAMPLES[1].trace();
        assert_eq!(flipped.forward(), revcomp(forward.forward()));
        let (index, orf) = flipped.longest().expect("the gene is still there");
        assert_eq!(flipped.frame(index).strand, Strand::Reverse);
        assert_eq!(orf.acids(), 10);
        // Same protein, because it is the same gene read from the other side.
        let row: Vec<char> = flipped.frame(index).codons[orf.first..=orf.last]
            .iter()
            .map(|codon| code(codon.amino()))
            .collect();
        assert_eq!(row, ['M', 'V', 'H', 'L', 'T', 'P', 'E', 'E', 'K', 'S']);
    }

    #[test]
    fn a_frame_without_a_start_has_no_stretch() {
        let trace = EXAMPLES[0].trace();
        assert!(!trace.frame(1).has_start());
        assert!(trace.frame(1).orf.is_none());
    }

    #[test]
    fn a_short_stretch_between_start_and_stop_still_counts() {
        // ATG TAA: one amino acid, closed by the stop right behind it.
        let trace = read("ATGTAAGGG");
        let orf = trace.frame(0).orf.expect("ATG is a start");
        assert_eq!((orf.first, orf.last), (0, 0));
        assert_eq!(orf.stop, Some(1));
        assert_eq!(orf.acids(), 1);
    }

    #[test]
    fn a_row_that_never_stops_is_still_open() {
        let trace = read("ATGGTGGTG");
        let orf = trace.frame(0).orf.expect("ATG is a start");
        assert!(!orf.closed());
        assert_eq!(orf.acids(), 3);
    }

    #[test]
    fn the_ticks_open_one_frame_each_and_end_on_the_answer() {
        let mut trace = EXAMPLES[0].trace();
        assert_eq!(trace.opened_at(0), 0);
        for tick in 1..=FRAMES {
            assert_eq!(trace.opened_at(tick), tick);
            assert!(!trace.answered(tick), "tick {tick} is not the answer");
        }
        assert!(trace.answered(trace.timeline_len() - 1));
        trace.seek(3);
        assert_eq!(trace.opened(), 3);
    }

    #[test]
    fn lower_case_and_rna_letters_are_read_as_dna() {
        let trace = read("auggugcacctgactcctgaggagaagtcttaa");
        let acids: Vec<char> = trace
            .frame(0)
            .codons
            .iter()
            .map(|codon| code(codon.amino()))
            .collect();
        assert_eq!(acids[0], 'M');
        assert_eq!(trace.longest_acids(), 10);
    }
}
