//! What a specimen is, for every screen that offers one.
//!
//! A screen offers a handful of specimens — `fst`'s two samples, `lambda`'s
//! three tables — and each screen's `Model` impl used to spell out the same
//! three answers for them: the list, the `--example` id, and the two names.
//! Those lines were identical in all eight files with the module name changed,
//! and they sat at the top, in front of the screen's own content.
//!
//! So a specimen says it once, here: which list it belongs to and what it is
//! called in each language. [`crate::scene_story::Model`] then needs none of
//! those three, and a new screen with ordinary specimens writes one
//! `impl Specimen` and nothing else about them.
//!
//! **Where the name comes from is the impl's choice.** Most screens keep the two
//! names as fields on the core type, because a short label travels with the data
//! it labels. A screen whose words have all moved into a copy file reads them
//! there instead — `example.<id>`, the same naming rule as `question.<id>` — and
//! its core type then carries data only (`fst` is the first).
//!
//! **Where the impl goes.** Specimens are data types from `helixplay-core`, and
//! `Lang` is this crate's — so the impl cannot live beside the data (core knows
//! nothing about languages) and it is not the screen's either (the screen does
//! not own the struct). It lives here, one block per specimen type, in the order
//! the scenes appear in the gallery.

use helixplay_core::{
    align, blosum, change, codon, digest, dnds, evalue, fdr, frames, fst, hwe, lambda,
    ld, linkage, phred, profile, spectrum,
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

impl Specimen for &'static blosum::Example {
    fn all() -> &'static [Self] {
        &blosum::EXAMPLES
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

/// `change` keeps its specimens as values rather than references; both shapes
/// the core uses are fine, and a screen's `type Example` says which one it has.
impl Specimen for change::CoinExample {
    fn all() -> &'static [Self] {
        change::EXAMPLES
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

impl Specimen for digest::DigestExample {
    fn all() -> &'static [Self] {
        digest::EXAMPLES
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

impl Specimen for evalue::Example {
    fn all() -> &'static [Self] {
        evalue::EXAMPLES
    }

    fn id(&self) -> &'static str {
        self.id
    }

    /// The copy file's names, like `fst`'s: a search is a query and a library,
    /// and what it is called under the title is prose.
    fn zh(&self) -> &'static str {
        copy::case("evalue", "example", self.id, Lang::Zh)
    }

    fn en(&self) -> &'static str {
        copy::case("evalue", "example", self.id, Lang::En)
    }
}

impl Specimen for &'static fdr::Example {
    fn all() -> &'static [Self] {
        fdr::EXAMPLES
    }

    fn id(&self) -> &'static str {
        self.id
    }

    /// The copy file's names, like `fst`'s and `phred`'s: a batch is twenty
    /// p-values, and what it is called under the title is prose.
    fn zh(&self) -> &'static str {
        copy::case("fdr", "example", self.id, Lang::Zh)
    }

    fn en(&self) -> &'static str {
        copy::case("fdr", "example", self.id, Lang::En)
    }
}

impl Specimen for frames::FrameExample {
    fn all() -> &'static [Self] {
        frames::EXAMPLES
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

/// `dnds` names its two pairs in its copy file, like `fst`: the core type is
/// the alignment, and what it is called under the title is prose.
impl Specimen for &'static dnds::Example {
    fn all() -> &'static [Self] {
        dnds::EXAMPLES
    }

    fn id(&self) -> &'static str {
        self.id
    }

    fn zh(&self) -> &'static str {
        copy::case("dnds", "example", self.id, Lang::Zh)
    }

    fn en(&self) -> &'static str {
        copy::case("dnds", "example", self.id, Lang::En)
    }
}

impl Specimen for &'static fst::Example {
    fn all() -> &'static [Self] {
        &fst::EXAMPLES
    }

    fn id(&self) -> &'static str {
        self.id
    }

    /// Both names are the screen's copy file's, keyed by the specimen's own id
    /// (`example.<id>`): a specimen is data, and what it is called under the
    /// title is prose — so even its name moved out of the core type. A new
    /// specimen without a line fails on the tick that prints it, naming the
    /// file and the key.
    fn zh(&self) -> &'static str {
        copy::case("fst", "example", self.id, Lang::Zh)
    }

    fn en(&self) -> &'static str {
        copy::case("fst", "example", self.id, Lang::En)
    }
}

/// One specimen type, three screens: `dp`, `edit` and scoring alignment all walk
/// `PairExample`, so the list here is `edit`'s and a screen with a different
/// list says so in `Model::examples` (`edit` does). The two names are `edit`'s
/// copy file's, keyed by the specimen's id like `fst`'s — `dp` and `align` still
/// answer their own `Driver` and read the core fields, so this moves them
/// nothing.
impl Specimen for align::PairExample {
    fn all() -> &'static [Self] {
        helixplay_core::edit::EXAMPLES
    }

    fn id(&self) -> &'static str {
        self.id
    }

    fn zh(&self) -> &'static str {
        copy::case("edit", "example", self.id, Lang::Zh)
    }

    fn en(&self) -> &'static str {
        copy::case("edit", "example", self.id, Lang::En)
    }
}

/// A spectrum specimen is a genome and the dial positions it opens on; what it
/// is called under the title is the copy file's prose (`example.<id>`), like
/// `fst`'s specimens — the core type carries data only.
///
/// Both spectrum screens read the same names: the bacterial screen's genome is
/// not in this table (it is [`Bacterium`] below), but its line lives in the
/// same `assets/scenes/spectrum/` copy file.
impl Specimen for spectrum::SpectrumExample {
    fn all() -> &'static [Self] {
        spectrum::EXAMPLES
    }

    fn id(&self) -> &'static str {
        self.id
    }

    fn zh(&self) -> &'static str {
        copy::case("spectrum", "example", self.id, Lang::Zh)
    }

    fn en(&self) -> &'static str {
        copy::case("spectrum", "example", self.id, Lang::En)
    }
}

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

impl Specimen for hwe::Example {
    fn all() -> &'static [Self] {
        &hwe::EXAMPLES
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

impl Specimen for &'static profile::Example {
    fn all() -> &'static [Self] {
        &profile::EXAMPLES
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

impl Specimen for &'static ld::Example {
    fn all() -> &'static [Self] {
        &ld::EXAMPLES
    }

    fn id(&self) -> &'static str {
        self.id
    }

    /// A specimen here is four cells; what it is called is prose, so the name
    /// is `example.<id>` in the copy file.
    fn zh(&self) -> &'static str {
        copy::case("ld", "example", self.id, Lang::Zh)
    }

    fn en(&self) -> &'static str {
        copy::case("ld", "example", self.id, Lang::En)
    }
}

impl Specimen for &'static linkage::Example {
    fn all() -> &'static [Self] {
        &linkage::EXAMPLES
    }

    fn id(&self) -> &'static str {
        self.id
    }

    /// A specimen here is four counts; what it is called is prose, so the name
    /// is `example.<id>` in the copy file.
    fn zh(&self) -> &'static str {
        copy::case("linkage", "example", self.id, Lang::Zh)
    }

    fn en(&self) -> &'static str {
        copy::case("linkage", "example", self.id, Lang::En)
    }
}

impl Specimen for &'static lambda::Example {
    fn all() -> &'static [Self] {
        &lambda::EXAMPLES
    }

    fn id(&self) -> &'static str {
        self.id
    }

    /// The copy file's names, like `fst`'s: a specimen of this screen is a
    /// scoring table, and what it is called under the title is prose.
    fn zh(&self) -> &'static str {
        copy::case("lambda", "example", self.id, Lang::Zh)
    }

    fn en(&self) -> &'static str {
        copy::case("lambda", "example", self.id, Lang::En)
    }
}

impl Specimen for &'static phred::Example {
    fn all() -> &'static [Self] {
        phred::EXAMPLES
    }

    fn id(&self) -> &'static str {
        self.id
    }

    /// The copy file's names, like `fst`'s: a specimen of this screen is sites
    /// and reads, and what it is called under the title is prose.
    fn zh(&self) -> &'static str {
        copy::case("phred", "example", self.id, Lang::Zh)
    }

    fn en(&self) -> &'static str {
        copy::case("phred", "example", self.id, Lang::En)
    }
}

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
        every_specimen_names_itself::<&'static phred::Example>(&mut ids);
        every_specimen_names_itself::<spectrum::SpectrumExample>(&mut ids);
        every_specimen_names_itself::<Bacterium>(&mut ids);
    }
}
