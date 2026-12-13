//! What a specimen is, for every screen that offers one.
//!
//! A screen offers a handful of specimens — `fst`'s two samples, `lambda`'s
//! three tables — and each screen's `Model` impl used to spell out the same
//! three answers for them: the list, the `--example` id, and the two names.
//! Those lines were identical in every file with the module name changed, and
//! they sat at the top, in front of the screen's own content.
//!
//! So a specimen says it once, here: which list it belongs to and what it is
//! called in each language. [`crate::scene_story::Model`] then needs none of
//! those three, and a new screen with ordinary specimens writes one line about
//! them and nothing else.
//!
//! **Almost every impl has one of two shapes** (2026-12-08). Sixteen of the
//! nineteen spelled the same four methods with a different type and list, so
//! each is now one line naming one of the two macros below; the three that do
//! something else (`One`, `Bacterium`, the codon wheel) are still written out.
//!
//! **Where the name comes from is the impl's choice.** Most screens keep the two
//! names as fields on the core type, because a short label travels with the data
//! it labels — that is `named_by_the_data`. A screen whose words have all moved
//! into a copy file reads them there instead — `example.<id>`, the same naming
//! rule as `question.<id>` — and its core type then carries data only
//! (`named_by_the_copy`; `fst` is the first).
//!
//! **Where the impl goes.** Specimens are data types from `helixplay-core`, and
//! `Lang` is this crate's — so the impl cannot live beside the data (core knows
//! nothing about languages) and it is not the screen's either (the screen does
//! not own the struct). It lives here, one block per specimen type, in the order
//! the scenes appear in the gallery.

use helixplay_core::{
    align, automaton, blosum, bwt, chain, change, cluster, coalescent, codon, cover,
    digest, dispersion, dnds, dotplot, evalue, fdr, fitch, frames, fst, hmm, hwe, kmer,
    lambda, ld, likelihood, linkage, matrix, motif, msa, net, nj, permutation, phase,
    phred, poa, profile, quant, reversal, rna, sbh, spectrum, splice, taxonomy, tour,
    tree, wave,
};

use crate::copy;
use crate::loc::Lang;

/// One specimen: the list it belongs to and what it is called.
///
/// Only the naming. How a specimen is walked stays the screen's `Model::trace`:
/// that line is the call to the algorithm this screen is about, and the two
/// shapes the core uses for it (`trace(&'static Example)` in one module,
/// `example.trace()` in another) do not answer to one receiver.
pub trait Specimen: Sized + 'static {
    /// Every specimen of this kind, in presentation order.
    fn all() -> &'static [Self];

    /// The `--example` id.
    fn id(&self) -> &'static str;

    /// The name under the title, Chinese.
    ///
    /// A specimen may answer this from its own field or from the screen's copy
    /// file (`fst` does the latter); [`Specimen::name`] is the only caller, so
    /// which of the two it is stays the impl's business.
    fn zh(&self) -> &'static str;

    /// The name under the title, English. Same choice as [`Specimen::zh`].
    fn en(&self) -> &'static str;

    /// The name under the title, in the reader's language.
    fn name(&self, lang: Lang) -> &'static str {
        match lang {
            Lang::Zh => self.zh(),
            Lang::En => self.en(),
        }
    }
}

/// A specimen whose own fields are its three words: `id`, `zh`, `en`.
///
/// The ordinary shape. The list is the one its module declares, so a screen
/// that offers a subset or another order says so in `Model::examples` — nothing
/// about the list is this file's.
macro_rules! named_by_the_data {
    ($specimen:ty, $list:expr) => {
        impl Specimen for $specimen {
            fn all() -> &'static [Self] {
                $list
            }

            fn id(&self) -> &'static str {
                self.id
            }

            fn zh(&self) -> &'static str {
                self.zh
            }

            fn en(&self) -> &'static str {
                self.en
            }
        }
    };
}

/// A specimen whose name is the screen's prose: `example.<id>` in its copy file.
///
/// For a screen whose words have all moved out: the core type carries data
/// only, and even the line under the title is a key. A new specimen without a
/// line fails on the tick that prints it, naming the file and the key.
macro_rules! named_by_the_copy {
    ($specimen:ty, $list:expr, $dir:literal) => {
        impl Specimen for $specimen {
            fn all() -> &'static [Self] {
                $list
            }

            fn id(&self) -> &'static str {
                self.id
            }

            fn zh(&self) -> &'static str {
                copy::case($dir, "example", self.id, Lang::Zh)
            }

            fn en(&self) -> &'static str {
                copy::case($dir, "example", self.id, Lang::En)
            }
        }
    };
}

/// A screen with one specimen and nothing to switch.
///
/// `magic` walks a fixed seven-step argument: the content is the argument, not a
/// chosen sample, so there is nothing for `--example` to name. The shell still
/// asks every screen for a specimen — it is what the title line under the
/// heading is built from — and an empty one is the honest answer: the caption
/// then shows the scene's own name, which is what this screen wants.
pub struct One;

static ONE: [One; 1] = [One];

impl Specimen for One {
    fn all() -> &'static [Self] {
        &ONE
    }

    fn id(&self) -> &'static str {
        "magic"
    }

    fn zh(&self) -> &'static str {
        ""
    }

    fn en(&self) -> &'static str {
        ""
    }
}

named_by_the_data!(&'static blosum::Example, &blosum::EXAMPLES);

// `change` keeps its specimens as values rather than references; both shapes
// the core uses are fine, and a screen's `type Example` says which one it has.
named_by_the_data!(change::CoinExample, change::EXAMPLES);

named_by_the_data!(digest::DigestExample, digest::EXAMPLES);

// A specimen of this screen is a grid and its two sets of street weights, and
// what it is called under the title is prose.
named_by_the_copy!(tour::TourExample, tour::EXAMPLES, "tour");

// A specimen here is a permutation and the flip rule it is sorted under; what
// it is called under the title is prose.
named_by_the_copy!(reversal::ReversalExample, reversal::EXAMPLES, "reversal");

// A specimen is a genome and the depth it is read at; the name is prose.
named_by_the_copy!(&'static cover::Example, cover::EXAMPLES, "cover");

// A specimen is a pair of sequences; the name is prose.
named_by_the_copy!(splice::Example, splice::EXAMPLES, "splice");

// A specimen is a read, a target and a k; the name is prose.
named_by_the_copy!(kmer::KmerExample, kmer::EXAMPLES, "kmer");

// A search is a query and a library: what it is called under the title is
// prose, so the names are the copy file's.
named_by_the_copy!(evalue::Example, evalue::EXAMPLES, "evalue");

// A batch is twenty p-values; what it is called under the title is prose.
named_by_the_copy!(&'static fdr::Example, fdr::EXAMPLES, "fdr");

named_by_the_data!(frames::FrameExample, frames::EXAMPLES);

// The core type is the alignment, and what it is called under the title is
// prose: `dnds` names its two pairs in its copy file, like `fst`.
named_by_the_copy!(&'static dnds::Example, dnds::EXAMPLES, "dnds");

// A specimen is data, and what it is called under the title is prose — so even
// its name moved out of the core type, keyed by the specimen's own id.
named_by_the_copy!(&'static fst::Example, &fst::EXAMPLES, "fst");

// One specimen type, three screens: `dp`, `edit` and scoring alignment all walk
// `PairExample`, so the list here is `edit`'s and a screen with a different
// list says so in `Model::examples` (all three do). The two names are `edit`'s
// copy file's, keyed by the specimen's id like `fst`'s. This is `edit`'s
// answer and the other two screens' fallback: `dp` and `align` keep their words
// in their own copy files, so each of those two overrides `Model::name`.
named_by_the_copy!(align::PairExample, helixplay_core::edit::EXAMPLES, "edit");

// A spectrum specimen is a genome and the dial positions it opens on; what it
// is called under the title is the copy file's prose (`example.<id>`), like
// `fst`'s specimens — the core type carries data only.
//
// Both spectrum screens read the same names: the bacterial screen's genome is
// not in this table (it is [`Bacterium`] below), but its line lives in the
// same `assets/scenes/spectrum/` copy file.
named_by_the_copy!(spectrum::SpectrumExample, spectrum::EXAMPLES, "spectrum");

/// The bacterial screen's one genome.
///
/// `E` has nothing to cycle here: a bacterium's chromosome is fixed, and the
/// screen exists to teach the bell before the eukaryotic one adds its shoulder.
/// It is not in [`spectrum::EXAMPLES`] — it has a screen of its own — so it
/// names itself, with the id its URL takes and the line the shared copy file
/// already has for it.
pub struct Bacterium;

static BACTERIUM: [Bacterium; 1] = [Bacterium];

impl Specimen for Bacterium {
    fn all() -> &'static [Self] {
        &BACTERIUM
    }

    fn id(&self) -> &'static str {
        "bacterium"
    }

    fn zh(&self) -> &'static str {
        copy::case("spectrum", "example", "bacterium", Lang::Zh)
    }

    fn en(&self) -> &'static str {
        copy::case("spectrum", "example", "bacterium", Lang::En)
    }
}

named_by_the_data!(hwe::Example, &hwe::EXAMPLES);

named_by_the_data!(&'static profile::Example, &profile::EXAMPLES);

// A specimen here is four cells; what it is called is prose.
named_by_the_copy!(&'static ld::Example, &ld::EXAMPLES, "ld");

// A specimen here is four counts; what it is called is prose.
named_by_the_copy!(&'static linkage::Example, &linkage::EXAMPLES, "linkage");

// A specimen here is a reference and the chains offered for it; what it is
// called under the title is prose.
named_by_the_copy!(net::Example, &net::EXAMPLES, "net");

// A specimen of this screen is a scoring table, and what it is called under the
// title is prose.
named_by_the_copy!(&'static lambda::Example, &lambda::EXAMPLES, "lambda");

// A specimen of this screen is sites and reads, and what it is called under the
// title is prose.
named_by_the_copy!(&'static phred::Example, phred::EXAMPLES, "phred");

// A multiple alignment's specimens are sets of sequences, and what one is called
// under the title is a short label of its own — like `frames`' specimens.
named_by_the_data!(msa::MsaExample, msa::EXAMPLES);

// A specimen here is two sequences and nothing else; what it is called under
// the title is prose, and it moved to this screen's own file.
named_by_the_copy!(dotplot::Example, &dotplot::EXAMPLES, "dotplot");

// A specimen of the chain screen is a set of hits; the name under the title is
// prose.
named_by_the_copy!(chain::Example, &chain::EXAMPLES, "chain");

// A specimen is the text and the pattern it is searched for; the name is prose.
named_by_the_copy!(bwt::Example, bwt::EXAMPLES, "bwt");

// The core type carries data only, and the two names are the copy file's.
named_by_the_copy!(matrix::MatrixExample, matrix::EXAMPLES, "matrix");

// A specimen here is two sequences and a band of edits; the name is prose.
named_by_the_copy!(wave::Example, &wave::EXAMPLES, "wave");

// The core type carries data only, and the two names are the copy file's.
named_by_the_copy!(quant::Example, &quant::EXAMPLES, "quant");

// A specimen is a set of sites and the reads across them; the name is prose.
named_by_the_copy!(&'static phase::Example, phase::EXAMPLES, "phase");

// A specimen is a set of observations and the two hidden states; the names
// travel with the data.
named_by_the_data!(hmm::Example, hmm::EXAMPLES);

// A specimen is a family of sequences and the window length searched for; the
// names travel with the data.
named_by_the_data!(motif::Example, &motif::EXAMPLES);

// A specimen is a set of taxa and a distance; what it is called under the
// title is prose.
named_by_the_copy!(tree::TreeExample, tree::EXAMPLES, "tree");

// A specimen is a set of taxa and a distance; the name is prose.
named_by_the_copy!(nj::NjExample, nj::EXAMPLES, "nj");

// A specimen is a tree and the columns scored on it; the names are prose.
named_by_the_copy!(fitch::Example, fitch::EXAMPLES, "fitch");

// A specimen is a set of tips and the sites; the names travel with the data.
named_by_the_data!(likelihood::Example, likelihood::EXAMPLES);

// A specimen is a set of lineages and the times they merge; the names are prose.
named_by_the_copy!(coalescent::Example, coalescent::EXAMPLES, "coalescent");

// A specimen is one tree and the path up it; the names are prose.
named_by_the_copy!(taxonomy::TaxExample, taxonomy::EXAMPLES, "taxonomy");

/// The sketch screen's one specimen: the three built-in strands.
pub struct SketchExample;

static SKETCH_EXAMPLES: [SketchExample; 1] = [SketchExample];

// Its one specimen has no field to read an id from, so the four answers are
// written out; the name is still the copy file's `example.strands`.
impl Specimen for SketchExample {
    fn all() -> &'static [Self] {
        &SKETCH_EXAMPLES
    }

    fn id(&self) -> &'static str {
        "strands"
    }

    fn zh(&self) -> &'static str {
        copy::case("sketch", "example", "strands", Lang::Zh)
    }

    fn en(&self) -> &'static str {
        copy::case("sketch", "example", "strands", Lang::En)
    }
}

// A specimen is three runs of counts; the names are prose.
named_by_the_copy!(
    &'static dispersion::Example,
    &dispersion::EXAMPLES,
    "dispersion"
);

// A specimen is a text and a set of patterns; the names are prose.
named_by_the_copy!(automaton::Example, automaton::EXAMPLES, "automaton");

// A specimen is two rows of values; the names are prose.
named_by_the_copy!(
    &'static permutation::Example,
    &permutation::EXAMPLES,
    "permutation"
);

// A specimen is a set of reads and the graph they build; the names are prose.
named_by_the_copy!(poa::PoaExample, poa::EXAMPLES, "poa");

// A specimen is one sequence and the pairs it can form; the names are prose.
named_by_the_copy!(rna::RnaExample, rna::EXAMPLES, "rna");

// A specimen is a pile of reads; the names are prose.
named_by_the_copy!(sbh::SbhExample, sbh::EXAMPLES, "sbh");

// A specimen is a set of points; the names are prose.
named_by_the_copy!(cluster::ClusterExample, cluster::EXAMPLES, "cluster");

/// The codon wheel's specimens are its sixty-four triplets.
///
/// A triplet's `--example` id is the codon itself (`AUG`) — the same three
/// letters the wheel reads — and [`Specimen::id`] answers a `&'static str`, so
/// the names are written out once, in the wheel's own order (first base
/// outermost, third fastest). A test below pins the table to `Codon::rna`, so a
/// typo here cannot point at the wrong triplet.
static CODON_NAMES: [&str; 64] = [
    "UUU", "UUC", "UUA", "UUG", "UCU", "UCC", "UCA", "UCG", "UAU", "UAC", "UAA", "UAG",
    "UGU", "UGC", "UGA", "UGG", "CUU", "CUC", "CUA", "CUG", "CCU", "CCC", "CCA", "CCG",
    "CAU", "CAC", "CAA", "CAG", "CGU", "CGC", "CGA", "CGG", "AUU", "AUC", "AUA", "AUG",
    "ACU", "ACC", "ACA", "ACG", "AAU", "AAC", "AAA", "AAG", "AGU", "AGC", "AGA", "AGG",
    "GUU", "GUC", "GUA", "GUG", "GCU", "GCC", "GCA", "GCG", "GAU", "GAC", "GAA", "GAG",
    "GGU", "GGC", "GGA", "GGG",
];

impl Specimen for codon::Codon {
    fn all() -> &'static [Self] {
        &codon::Codon::ALL
    }

    fn id(&self) -> &'static str {
        CODON_NAMES[self.index()]
    }

    /// The wheel's specimens are named by the codon and nothing else, so the
    /// two languages say the same word — the amino acid's name is the caption's
    /// job (`example: {codon} {name}`).
    fn zh(&self) -> &'static str {
        CODON_NAMES[self.index()]
    }

    fn en(&self) -> &'static str {
        CODON_NAMES[self.index()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every specimen names itself: an id for the command line, and two names
    /// that are not blank — the subtitle would otherwise print an empty line.
    fn every_specimen_names_itself<S: Specimen>(ids: &mut Vec<&'static str>) {
        assert!(!S::all().is_empty(), "a screen with no specimens");
        for specimen in S::all() {
            for lang in [Lang::Zh, Lang::En] {
                assert!(
                    !specimen.name(lang).is_empty(),
                    "{}: no name in {lang:?}",
                    specimen.id()
                );
            }
            assert!(
                !ids.contains(&specimen.id()),
                "two screens both call a specimen `{}`",
                specimen.id()
            );
            ids.push(specimen.id());
        }
    }

    /// The codon table is the wheel's order and the codon's own spelling.
    ///
    /// A slip in the table would make `--example AUG` open some other triplet
    /// and the caption would still read correctly — the failure would look like
    /// "clicking the wrong slice", not like a typo.
    #[test]
    fn the_codon_ids_are_the_codons_they_name() {
        assert_eq!(CODON_NAMES.len(), codon::Codon::ALL.len());
        for entry in codon::Codon::ALL {
            assert_eq!(
                CODON_NAMES[entry.index()],
                entry.rna(),
                "index {} is named wrongly",
                entry.index()
            );
        }
        // The first and the thirty-sixth, in the wheel's order: U first, and
        // AUG where the reading starts.
        assert_eq!(CODON_NAMES[0], "UUU");
        assert_eq!(CODON_NAMES[35], "AUG");
    }

    #[test]
    fn every_screen_lists_specimens_that_name_themselves() {
        // Ids are `--example` arguments, so they are unique across the app, not
        // just within one screen.
        let mut ids = Vec::new();
        every_specimen_names_itself::<&'static blosum::Example>(&mut ids);
        every_specimen_names_itself::<change::CoinExample>(&mut ids);
        every_specimen_names_itself::<tour::TourExample>(&mut ids);
        every_specimen_names_itself::<reversal::ReversalExample>(&mut ids);
        every_specimen_names_itself::<&'static cover::Example>(&mut ids);
        every_specimen_names_itself::<splice::Example>(&mut ids);
        every_specimen_names_itself::<kmer::KmerExample>(&mut ids);
        every_specimen_names_itself::<codon::Codon>(&mut ids);
        every_specimen_names_itself::<digest::DigestExample>(&mut ids);
        every_specimen_names_itself::<evalue::Example>(&mut ids);
        every_specimen_names_itself::<&'static fdr::Example>(&mut ids);
        every_specimen_names_itself::<frames::FrameExample>(&mut ids);
        every_specimen_names_itself::<&'static dnds::Example>(&mut ids);
        every_specimen_names_itself::<&'static fst::Example>(&mut ids);
        every_specimen_names_itself::<hwe::Example>(&mut ids);
        every_specimen_names_itself::<&'static lambda::Example>(&mut ids);
        every_specimen_names_itself::<&'static linkage::Example>(&mut ids);
        every_specimen_names_itself::<&'static ld::Example>(&mut ids);
        every_specimen_names_itself::<net::Example>(&mut ids);
        every_specimen_names_itself::<&'static phred::Example>(&mut ids);
        every_specimen_names_itself::<msa::MsaExample>(&mut ids);
        every_specimen_names_itself::<spectrum::SpectrumExample>(&mut ids);
        every_specimen_names_itself::<Bacterium>(&mut ids);
        every_specimen_names_itself::<chain::Example>(&mut ids);
        every_specimen_names_itself::<bwt::Example>(&mut ids);
        every_specimen_names_itself::<matrix::MatrixExample>(&mut ids);
        every_specimen_names_itself::<wave::Example>(&mut ids);
        every_specimen_names_itself::<quant::Example>(&mut ids);
        every_specimen_names_itself::<&'static phase::Example>(&mut ids);
        every_specimen_names_itself::<hmm::Example>(&mut ids);
        every_specimen_names_itself::<motif::Example>(&mut ids);
        every_specimen_names_itself::<tree::TreeExample>(&mut ids);
        every_specimen_names_itself::<nj::NjExample>(&mut ids);
        every_specimen_names_itself::<fitch::Example>(&mut ids);
        every_specimen_names_itself::<likelihood::Example>(&mut ids);
        every_specimen_names_itself::<coalescent::Example>(&mut ids);
        every_specimen_names_itself::<taxonomy::TaxExample>(&mut ids);
        every_specimen_names_itself::<SketchExample>(&mut ids);
        every_specimen_names_itself::<&'static dispersion::Example>(&mut ids);
        every_specimen_names_itself::<automaton::Example>(&mut ids);
        every_specimen_names_itself::<&'static permutation::Example>(&mut ids);
        every_specimen_names_itself::<poa::PoaExample>(&mut ids);
        every_specimen_names_itself::<rna::RnaExample>(&mut ids);
        every_specimen_names_itself::<sbh::SbhExample>(&mut ids);
        every_specimen_names_itself::<cluster::ClusterExample>(&mut ids);
    }
}
