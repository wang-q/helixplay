//! The standard genetic code, indexed the way the NHGRI codon wheel draws it.
//!
//! Bases run clockwise in the order `U, C, A, G` on all three rings, so a
//! codon's position is just `first * 16 + second * 4 + third` with each base
//! counted in that same order. DNA triplets are accepted on input (`T` is read
//! as `U`) because the alignment demos speak DNA.

use std::fmt;

/// One RNA base, in the wheel's clockwise order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Base {
    /// Uracil.
    U,
    /// Cytosine.
    C,
    /// Adenine.
    A,
    /// Guanine.
    G,
}

impl Base {
    /// Every base, clockwise from the top of the wheel.
    pub const ALL: [Base; 4] = [Base::U, Base::C, Base::A, Base::G];

    /// Position in `ALL`, which is also the base's slot on a ring.
    pub fn index(self) -> usize {
        match self {
            Base::U => 0,
            Base::C => 1,
            Base::A => 2,
            Base::G => 3,
        }
    }

    /// The letter shown on the wheel.
    pub fn letter(self) -> char {
        match self {
            Base::U => 'U',
            Base::C => 'C',
            Base::A => 'A',
            Base::G => 'G',
        }
    }

    /// The DNA spelling of this base: `T` for uracil, the letter otherwise.
    pub fn dna_letter(self) -> char {
        match self {
            Base::U => 'T',
            other => other.letter(),
        }
    }

    /// Reads a base, mapping DNA `T` onto [`Base::U`]; case is ignored.
    pub fn from_byte(byte: u8) -> Option<Self> {
        match byte.to_ascii_uppercase() {
            b'U' | b'T' => Some(Base::U),
            b'C' => Some(Base::C),
            b'A' => Some(Base::A),
            b'G' => Some(Base::G),
            _ => None,
        }
    }
}

impl fmt::Display for Base {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.letter().to_string())
    }
}

/// Chemical family, which is what the wheel colours by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    /// Hydrophobic side chain.
    Nonpolar,
    /// Uncharged but polar side chain.
    Polar,
    /// Negatively charged at pH 7.
    Acidic,
    /// Positively charged at pH 7.
    Basic,
    /// Not an amino acid: the three stop codons.
    Stop,
}

impl Group {
    /// Every group, in the order the legend lists them.
    pub const ALL: [Group; 5] = [
        Group::Nonpolar,
        Group::Polar,
        Group::Acidic,
        Group::Basic,
        Group::Stop,
    ];

    /// Position in `ALL`.
    pub fn index(self) -> usize {
        match self {
            Group::Nonpolar => 0,
            Group::Polar => 1,
            Group::Acidic => 2,
            Group::Basic => 3,
            Group::Stop => 4,
        }
    }

    /// The name a copy file gives this class: `family.<key>`.
    ///
    /// A key, not a word: the file says 非极性 or nonpolar, and the card and the
    /// colour key both read it there. The same rule `Verdict::key` and
    /// `Stage::key` follow — one name per case, spelled once.
    pub fn key(self) -> &'static str {
        match self {
            Group::Nonpolar => "nonpolar",
            Group::Polar => "polar",
            Group::Acidic => "acidic",
            Group::Basic => "basic",
            Group::Stop => "stop",
        }
    }
}

/// One of the twenty amino acids, or the stop signal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AminoAcid {
    /// Phenylalanine.
    Phe,
    /// Leucine.
    Leu,
    /// Serine.
    Ser,
    /// Tyrosine.
    Tyr,
    /// Cysteine.
    Cys,
    /// Tryptophan.
    Trp,
    /// Proline.
    Pro,
    /// Histidine.
    His,
    /// Glutamine.
    Gln,
    /// Arginine.
    Arg,
    /// Isoleucine.
    Ile,
    /// Methionine, the start codon.
    Met,
    /// Threonine.
    Thr,
    /// Asparagine.
    Asn,
    /// Lysine.
    Lys,
    /// Valine.
    Val,
    /// Alanine.
    Ala,
    /// Aspartic acid.
    Asp,
    /// Glutamic acid.
    Glu,
    /// Glycine.
    Gly,
    /// Stop translating.
    Stop,
}

impl AminoAcid {
    /// Every amino acid plus the stop signal, alphabetical by three-letter code.
    pub const ALL: [AminoAcid; 21] = [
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
        AminoAcid::Stop,
    ];

    /// Position in `ALL`, used by the viewer for per-residue colour steps.
    pub fn index(self) -> usize {
        AminoAcid::ALL
            .iter()
            .position(|acid| *acid == self)
            .expect("every variant is listed in ALL")
    }

    /// One-letter code; `*` for stop.
    pub fn code(self) -> char {
        match self {
            AminoAcid::Ala => 'A',
            AminoAcid::Arg => 'R',
            AminoAcid::Asn => 'N',
            AminoAcid::Asp => 'D',
            AminoAcid::Cys => 'C',
            AminoAcid::Gln => 'Q',
            AminoAcid::Glu => 'E',
            AminoAcid::Gly => 'G',
            AminoAcid::His => 'H',
            AminoAcid::Ile => 'I',
            AminoAcid::Leu => 'L',
            AminoAcid::Lys => 'K',
            AminoAcid::Met => 'M',
            AminoAcid::Phe => 'F',
            AminoAcid::Pro => 'P',
            AminoAcid::Ser => 'S',
            AminoAcid::Thr => 'T',
            AminoAcid::Trp => 'W',
            AminoAcid::Tyr => 'Y',
            AminoAcid::Val => 'V',
            AminoAcid::Stop => '*',
        }
    }

    /// Three-letter code; `Stop` for the stop signal.
    pub fn triplet(self) -> &'static str {
        match self {
            AminoAcid::Ala => "Ala",
            AminoAcid::Arg => "Arg",
            AminoAcid::Asn => "Asn",
            AminoAcid::Asp => "Asp",
            AminoAcid::Cys => "Cys",
            AminoAcid::Gln => "Gln",
            AminoAcid::Glu => "Glu",
            AminoAcid::Gly => "Gly",
            AminoAcid::His => "His",
            AminoAcid::Ile => "Ile",
            AminoAcid::Leu => "Leu",
            AminoAcid::Lys => "Lys",
            AminoAcid::Met => "Met",
            AminoAcid::Phe => "Phe",
            AminoAcid::Pro => "Pro",
            AminoAcid::Ser => "Ser",
            AminoAcid::Thr => "Thr",
            AminoAcid::Trp => "Trp",
            AminoAcid::Tyr => "Tyr",
            AminoAcid::Val => "Val",
            AminoAcid::Stop => "Stop",
        }
    }

    /// Full English name.
    pub fn name_en(self) -> &'static str {
        match self {
            AminoAcid::Ala => "Alanine",
            AminoAcid::Arg => "Arginine",
            AminoAcid::Asn => "Asparagine",
            AminoAcid::Asp => "Aspartic acid",
            AminoAcid::Cys => "Cysteine",
            AminoAcid::Gln => "Glutamine",
            AminoAcid::Glu => "Glutamic acid",
            AminoAcid::Gly => "Glycine",
            AminoAcid::His => "Histidine",
            AminoAcid::Ile => "Isoleucine",
            AminoAcid::Leu => "Leucine",
            AminoAcid::Lys => "Lysine",
            AminoAcid::Met => "Methionine",
            AminoAcid::Phe => "Phenylalanine",
            AminoAcid::Pro => "Proline",
            AminoAcid::Ser => "Serine",
            AminoAcid::Thr => "Threonine",
            AminoAcid::Trp => "Tryptophan",
            AminoAcid::Tyr => "Tyrosine",
            AminoAcid::Val => "Valine",
            AminoAcid::Stop => "Stop",
        }
    }

    /// Full Chinese name.
    pub fn name_zh(self) -> &'static str {
        match self {
            AminoAcid::Ala => "丙氨酸",
            AminoAcid::Arg => "精氨酸",
            AminoAcid::Asn => "天冬酰胺",
            AminoAcid::Asp => "天冬氨酸",
            AminoAcid::Cys => "半胱氨酸",
            AminoAcid::Gln => "谷氨酰胺",
            AminoAcid::Glu => "谷氨酸",
            AminoAcid::Gly => "甘氨酸",
            AminoAcid::His => "组氨酸",
            AminoAcid::Ile => "异亮氨酸",
            AminoAcid::Leu => "亮氨酸",
            AminoAcid::Lys => "赖氨酸",
            AminoAcid::Met => "甲硫氨酸",
            AminoAcid::Phe => "苯丙氨酸",
            AminoAcid::Pro => "脯氨酸",
            AminoAcid::Ser => "丝氨酸",
            AminoAcid::Thr => "苏氨酸",
            AminoAcid::Trp => "色氨酸",
            AminoAcid::Tyr => "酪氨酸",
            AminoAcid::Val => "缬氨酸",
            AminoAcid::Stop => "终止",
        }
    }

    /// Chemical family, used for the wheel's fill colour.
    pub fn group(self) -> Group {
        match self {
            AminoAcid::Gly
            | AminoAcid::Ala
            | AminoAcid::Val
            | AminoAcid::Leu
            | AminoAcid::Ile
            | AminoAcid::Pro
            | AminoAcid::Phe
            | AminoAcid::Met
            | AminoAcid::Trp => Group::Nonpolar,
            AminoAcid::Ser
            | AminoAcid::Thr
            | AminoAcid::Cys
            | AminoAcid::Tyr
            | AminoAcid::Asn
            | AminoAcid::Gln => Group::Polar,
            AminoAcid::Asp | AminoAcid::Glu => Group::Acidic,
            AminoAcid::Lys | AminoAcid::Arg | AminoAcid::His => Group::Basic,
            AminoAcid::Stop => Group::Stop,
        }
    }

    /// True for the three codons that end translation.
    pub fn is_stop(self) -> bool {
        self == AminoAcid::Stop
    }

    /// True for the amino acid that doubles as the start codon: Met.
    pub fn is_start(self) -> bool {
        self == AminoAcid::Met
    }

    /// Amino acid for a one-letter code, `*` included.
    pub fn from_code(code: char) -> Option<Self> {
        AminoAcid::ALL
            .into_iter()
            .find(|acid| acid.code() == code.to_ascii_uppercase())
    }
}

impl fmt::Display for AminoAcid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.triplet())
    }
}

/// A triplet, always held as RNA even when it was read from DNA.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Codon {
    /// First base: the innermost ring.
    pub first: Base,
    /// Second base: the middle ring.
    pub second: Base,
    /// Third base: the outer letter ring.
    pub third: Base,
}

impl Codon {
    /// Every codon in wheel order: first base outermost, third fastest.
    pub const ALL: [Codon; 64] = build_all();

    /// Builds a codon from its three bases.
    pub fn new(first: Base, second: Base, third: Base) -> Self {
        Self {
            first,
            second,
            third,
        }
    }

    /// Parses `AUG` or the DNA spelling `ATG`; case is ignored.
    pub fn parse(text: &str) -> Option<Self> {
        let bytes = text.trim().as_bytes();
        if bytes.len() != 3 {
            return None;
        }
        Some(Self {
            first: Base::from_byte(bytes[0])?,
            second: Base::from_byte(bytes[1])?,
            third: Base::from_byte(bytes[2])?,
        })
    }

    /// Slot in [`Codon::ALL`], and the codon each ring points at.
    pub fn index(self) -> usize {
        self.first.index() * 16 + self.second.index() * 4 + self.third.index()
    }

    /// Inverse of [`Codon::index`]; wraps past the end.
    pub fn from_index(index: usize) -> Self {
        Codon::ALL[index % Codon::ALL.len()]
    }

    /// The amino acid this triplet codes for.
    pub fn amino(self) -> AminoAcid {
        let code = TABLE[self.index()] as char;
        AminoAcid::from_code(code).expect("table only spells known codes")
    }

    /// RNA spelling, e.g. `AUG`.
    pub fn rna(self) -> String {
        format!("{}{}{}", self.first, self.second, self.third)
    }

    /// DNA spelling, e.g. `ATG`.
    pub fn dna(self) -> String {
        let bases = [self.first, self.second, self.third];
        bases.iter().map(|base| base.dna_letter()).collect()
    }

    /// Advances `steps` codons through wheel order, wrapping around.
    pub fn stepped(self, steps: i32) -> Self {
        let len = Codon::ALL.len() as i32;
        let next = (self.index() as i32 + steps).rem_euclid(len);
        Codon::from_index(next as usize)
    }
}

impl fmt::Display for Codon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.rna())
    }
}

/// A run of adjacent codons on the wheel that code for the same amino acid.
///
/// The wheel draws one wedge per run rather than one per codon, which is what
/// the printed NHGRI wheel does: a family that sits in one piece looks like one
/// block, and a family split in two (Leu, Ser, Arg, Stop) shows up twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    /// First slot, in [`Codon::ALL`] order.
    pub start: usize,
    /// How many slots the run covers.
    pub len: usize,
    /// The amino acid every codon of the run codes for.
    pub amino: AminoAcid,
}

impl Span {
    /// Slots covered by the run.
    pub fn slots(&self) -> std::ops::Range<usize> {
        self.start..self.start + self.len
    }

    /// True when `slot` falls inside the run.
    pub fn contains(&self, slot: usize) -> bool {
        self.slots().contains(&slot)
    }
}

/// Runs of adjacent codons that share an amino acid, in wheel order.
///
/// Adjacent codons differ in exactly one base, so a run is a set of triplets you
/// can swap by changing the fastest base — the visual form of degeneracy. The
/// table starts on Phe and ends on Gly, so no run wraps past 12 o'clock; the
/// test below pins that down, because a wrapping run would need different
/// geometry.
pub fn spans() -> Vec<Span> {
    let mut out: Vec<Span> = Vec::new();
    for (slot, codon) in Codon::ALL.iter().enumerate() {
        let amino = codon.amino();
        match out.last_mut() {
            Some(span) if span.amino == amino => span.len += 1,
            _ => out.push(Span {
                start: slot,
                len: 1,
                amino,
            }),
        }
    }
    out
}

/// How many codons code for `acid`.
pub fn codon_count(acid: AminoAcid) -> usize {
    Codon::ALL
        .iter()
        .filter(|codon| codon.amino() == acid)
        .count()
}

/// The standard code as 64 one-letter codes in [`Codon::ALL`] order: four
/// blocks of sixteen, one per first base, each block running second × third.
const TABLE: [u8; 64] =
    *b"FFLLSSSSYY**CC*WLLLLPPPPHHQQRRRRIIIMTTTTNNKKSSRRVVVVAAAADDEEGGGG";

/// Builds [`Codon::ALL`] at compile time.
const fn build_all() -> [Codon; 64] {
    let mut out = [Codon {
        first: Base::U,
        second: Base::U,
        third: Base::U,
    }; 64];
    let mut index = 0;
    while index < 64 {
        out[index] = Codon {
            first: Base::ALL[index / 16],
            second: Base::ALL[(index / 4) % 4],
            third: Base::ALL[index % 4],
        };
        index += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_codon_appears_once_in_wheel_order() {
        assert_eq!(Codon::ALL.len(), 64);
        for (slot, codon) in Codon::ALL.iter().enumerate() {
            assert_eq!(codon.index(), slot, "{codon} sits in the wrong slot");
            assert_eq!(Codon::from_index(slot), *codon);
        }
        // Wheel order really is first-outermost, third-fastest.
        assert_eq!(Codon::ALL[0].rna(), "UUU");
        assert_eq!(Codon::ALL[1].rna(), "UUC");
        assert_eq!(Codon::ALL[4].rna(), "UCU");
        assert_eq!(Codon::ALL[16].rna(), "CUU");
        assert_eq!(Codon::ALL[63].rna(), "GGG");
    }

    #[test]
    fn the_table_covers_all_sixty_four_slots() {
        assert_eq!(TABLE.len(), 64);
        assert_eq!(
            Codon::ALL
                .iter()
                .filter(|codon| codon.amino().is_stop())
                .count(),
            3
        );
    }

    #[test]
    fn known_codons_resolve_to_known_amino_acids() {
        let cases = [
            ("AUG", AminoAcid::Met),
            ("UUU", AminoAcid::Phe),
            ("UGG", AminoAcid::Trp),
            ("UAA", AminoAcid::Stop),
            ("UAG", AminoAcid::Stop),
            ("UGA", AminoAcid::Stop),
            ("GGA", AminoAcid::Gly),
            ("GAG", AminoAcid::Glu),
            ("AAA", AminoAcid::Lys),
            ("CGC", AminoAcid::Arg),
        ];
        for (text, expected) in cases {
            let codon = Codon::parse(text).expect(text);
            assert_eq!(codon.amino(), expected, "{text}");
        }
    }

    #[test]
    fn dna_input_and_dna_output_round_trip() {
        let codon = Codon::parse("atg").unwrap();
        assert_eq!(codon, Codon::new(Base::A, Base::U, Base::G));
        assert_eq!(codon.rna(), "AUG");
        assert_eq!(codon.dna(), "ATG");
        assert_eq!(Codon::parse("ATG"), Codon::parse("AUG"));
    }

    #[test]
    fn malformed_triplets_are_rejected() {
        assert!(Codon::parse("AU").is_none());
        assert!(Codon::parse("AUGG").is_none());
        assert!(Codon::parse("AXG").is_none());
        assert!(Codon::parse("").is_none());
    }

    #[test]
    fn met_is_the_only_start_and_codes_once() {
        let starts: Vec<Codon> = Codon::ALL
            .iter()
            .filter(|codon| codon.amino().is_start())
            .copied()
            .collect();
        assert_eq!(starts, vec![Codon::parse("AUG").unwrap()]);
        assert_eq!(codon_count(AminoAcid::Met), 1);
        assert_eq!(codon_count(AminoAcid::Trp), 1);
    }

    #[test]
    fn degenerate_families_have_the_documented_sizes() {
        assert_eq!(codon_count(AminoAcid::Leu), 6);
        assert_eq!(codon_count(AminoAcid::Ser), 6);
        assert_eq!(codon_count(AminoAcid::Arg), 6);
        assert_eq!(codon_count(AminoAcid::Ile), 3);
        assert_eq!(codon_count(AminoAcid::Stop), 3);
        let total: usize = AminoAcid::ALL.into_iter().map(codon_count).sum();
        assert_eq!(total, 64, "every codon belongs to exactly one family");
    }

    #[test]
    fn every_amino_acid_is_reachable() {
        for acid in AminoAcid::ALL {
            assert!(codon_count(acid) > 0, "{acid} has no codon");
        }
        for group in Group::ALL {
            assert!(
                AminoAcid::ALL.into_iter().any(|acid| acid.group() == group),
                "group {group:?} is empty"
            );
        }
    }

    #[test]
    fn codes_and_names_are_unique_enough_to_look_up() {
        for acid in AminoAcid::ALL {
            assert_eq!(AminoAcid::from_code(acid.code()), Some(acid));
            assert!(!acid.name_en().is_empty());
            assert!(!acid.name_zh().is_empty());
            assert_eq!(acid.index(), AminoAcid::ALL[acid.index()].index());
        }
    }

    #[test]
    fn stepping_wraps_around_the_wheel() {
        let first = Codon::from_index(0);
        assert_eq!(first.stepped(1), Codon::from_index(1));
        assert_eq!(first.stepped(-1), Codon::from_index(63));
        assert_eq!(first.stepped(64), first);
        assert_eq!(first.stepped(65), Codon::from_index(1));
    }

    fn span_of(slot: usize) -> Span {
        *spans()
            .iter()
            .find(|span| span.contains(slot))
            .expect("every slot belongs to a run")
    }

    #[test]
    fn runs_tile_the_wheel_without_gaps_or_overlap() {
        let runs = spans();
        assert_eq!(runs.first().map(|span| span.start), Some(0));
        let mut next = 0;
        for span in &runs {
            assert_eq!(span.start, next, "run starts where the last one ended");
            assert!(span.len > 0, "{:?} is empty", span.amino);
            next = span.start + span.len;
        }
        assert_eq!(next, Codon::ALL.len(), "runs cover all 64 codons");
    }

    #[test]
    fn a_run_holds_one_amino_acid_and_neighbours_never_match() {
        let runs = spans();
        for (index, span) in runs.iter().enumerate() {
            for slot in span.slots() {
                assert_eq!(
                    Codon::from_index(slot).amino(),
                    span.amino,
                    "slot {slot} breaks the run"
                );
            }
            if let Some(next) = runs.get(index + 1) {
                assert_ne!(span.amino, next.amino, "adjacent runs would be one");
            }
        }
    }

    #[test]
    fn the_wheel_does_not_wrap_across_twelve_oclock() {
        // `spans` merges linearly; a table whose first and last codon shared an
        // amino acid would need a run split across the seam.
        let first = Codon::ALL[0].amino();
        let last = Codon::ALL[Codon::ALL.len() - 1].amino();
        assert_ne!(
            first, last,
            "{first} would wrap and the geometry has to change"
        );
        assert_eq!(
            spans().len(),
            25,
            "20 amino acids plus stop, four of them split"
        );
    }

    #[test]
    fn split_families_keep_their_printed_blocks() {
        // (start, len) of every run a family owns, in wheel order.
        let blocks = |acid: AminoAcid| -> Vec<(usize, usize)> {
            spans()
                .iter()
                .filter(|span| span.amino == acid)
                .map(|span| (span.start, span.len))
                .collect()
        };
        assert_eq!(blocks(AminoAcid::Leu), vec![(2, 2), (16, 4)]);
        assert_eq!(blocks(AminoAcid::Ser), vec![(4, 4), (44, 2)]);
        assert_eq!(blocks(AminoAcid::Arg), vec![(28, 4), (46, 2)]);
        assert_eq!(blocks(AminoAcid::Stop), vec![(10, 2), (14, 1)]);
        // A family that sits in one piece is one block, however wide.
        assert_eq!(blocks(AminoAcid::Met), vec![(35, 1)]);
        assert_eq!(blocks(AminoAcid::Val), vec![(48, 4)]);
        for acid in AminoAcid::ALL {
            let covered: usize = blocks(acid).iter().map(|(_, len)| len).sum();
            assert_eq!(
                covered,
                codon_count(acid),
                "{acid} runs disagree with count"
            );
        }
    }

    #[test]
    fn a_span_answers_whether_a_slot_is_inside_it() {
        let span = span_of(17);
        assert_eq!(span.amino, AminoAcid::Leu);
        assert_eq!((span.start, span.len), (16, 4));
        assert!(span.contains(17) && span.contains(19));
        assert!(!span.contains(15) && !span.contains(20));
        assert_eq!(span.slots().collect::<Vec<_>>(), vec![16, 17, 18, 19]);
    }
}
