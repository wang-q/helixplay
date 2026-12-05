//! One module per scene.
//!
//! A scene is one file. Everything that only that scene needs lives there: its
//! example data, the parameters it lets the reader flip, the live statistics,
//! the narration, the handout, and the drawing. This module holds only what
//! every scene shares — the [`Scene`] enum, the [`Driver`] contract, the
//! resource that owns the open scene, and the systems that rebuild it.
//!
//! Adding a scene means writing one file, adding one variant to [`Scene`], one
//! entry to [`META`] and one box to [`Demo::new`]. Nothing else should need to
//! learn the new scene's name.

pub mod align;
pub mod automaton;
pub mod blosum;
pub mod bwt;
pub mod chain;
pub mod change;
pub mod cluster;
pub mod coalescent;
pub mod codon;
pub mod cover;
pub mod digest;
pub mod dispersion;
pub mod dnds;
pub mod dotplot;
pub mod dp;
pub mod edit;
pub mod evalue;
pub mod fdr;
pub mod fitch;
pub mod frames;
pub mod fst;
pub mod hmm;
pub mod hwe;
pub mod kmer;
pub mod lambda;
pub mod ld;
pub mod likelihood;
pub mod linkage;
pub mod magic;
pub mod matrix;
pub mod microbe;
pub mod motif;
pub mod msa;
pub mod net;
pub mod nj;
pub mod permutation;
pub mod phase;
pub mod phred;
pub mod poa;
pub mod profile;
pub mod quant;
pub mod reversal;
pub mod rna;
pub mod sbh;
pub mod sketch;
pub mod spectrum;
pub mod splice;
pub mod table;
pub mod taxonomy;
pub mod tour;
pub mod tree;
pub mod wave;

use std::any::Any;

use bevy::prelude::*;
use bevy::sprite_render::ColorMaterial;
use bevy::window::PrimaryWindow;

use crate::cli::Options;
use crate::loc::{Lang, Phrase};
use crate::{Frame, Startup};

/// Which demo is on screen, in teaching order: the code first, then the grids
/// comparison needs, then the problems no grid fits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    /// The genetic code wheel: what a triplet codes for.
    Codon,
    /// The same strand cut six ways: three offsets on each strand.
    Frames,
    /// Why the code is three bases and twenty amino acids.
    Magic,
    /// Coin change: the one-dimensional warm-up for dynamic programming.
    Change,
    /// Manhattan tourist: the longest path across a weighted grid.
    Tour,
    /// Dynamic programming on the smallest table.
    Dp,
    /// Unit-cost edit distance.
    Edit,
    /// Substitution scores: what one aligned column is worth.
    Matrix,
    /// Where those scores come from: count the pairs, then log the ratio.
    Blosum,
    /// One price table per aligned column instead of one for all of them.
    Profile,
    /// Scoring-based sequence alignment.
    Align,
    /// cDNA against the genome it was spliced from: a jump between GT and AG.
    Splice,
    /// k-mer seeding: the cheap pass that decides where to align.
    Kmer,
    /// Burrows-Wheeler: counting a pattern by narrowing a band of rows.
    Bwt,
    /// Many patterns at once: a trie with failure links, one pass over the text.
    Automaton,
    /// Dot matrix: seeds, diagonals, and the pairs worth aligning.
    DotPlot,
    /// Chaining: stitching those pairs into one ordered chain.
    Chain,
    /// Netting: which chain explains which stretch, level by level.
    Net,
    /// Wavefront: the same table walked by edit count.
    Wave,
    /// Partial digest: the cut sites behind a pile of fragment lengths.
    Digest,
    /// Sorting by reversals: flipping a genome back into order.
    Reversal,
    /// Shotgun assembly: reads walked back into one strand.
    Sbh,
    /// Distances without an alignment: a sample of k-mers, counted.
    Sketch,
    /// k-means: points with no labels, grouped by distance.
    Cluster,
    /// UPGMA dendrogram.
    Tree,
    /// Neighbour joining: a tree with branch lengths.
    Nj,
    /// Small parsimony: a given tree, scored column by column.
    Fitch,
    /// The taxonomy tree: one lineage, then the tree several names share.
    Taxonomy,
    /// One short window per sequence, lined up by profile score.
    Motif,
    /// Several sequences spliced into one block.
    Msa,
    /// A sequence aligned into the graph of the ones before it.
    Poa,
    /// RNA folding: the most base pairs one sequence can form.
    Rna,
    /// Coverage: how many reads it takes before nothing is left unseen.
    Cover,
    /// A haploid k-mer spectrum: one copy, two stretches, one division.
    Microbe,
    /// k-mer spectrum: the genome size read off one histogram.
    Spectrum,
    /// Hidden states: a die swap or a CpG island, inferred from symbols.
    Hmm,
    /// What a score is worth, once the library it survived is named.
    Evalue,
    /// What to report when twenty tests come back, not one.
    Fdr,
    /// How many reads came from each isoform: split, count, repeat.
    Quant,
    /// Repeats: how far a count wobbles, and what one gene cannot measure.
    Dispersion,
    /// Where the constant in the E value comes from: the root of the table.
    Lambda,
    /// Whether a gap between two groups is a finding or a property of the split.
    Permutation,
    /// Why a genotype table can be short of heterozygotes for two reasons.
    Hwe,
    /// How much a base is worth: the score behind every letter.
    Phred,
    /// Which copy of the chromosome each heterozygous allele came from.
    Phase,
    /// What changed between two versions of one gene, and how much was allowed.
    Dnds,
    /// Two samples of one species: the diversity their split accounts for.
    Fst,
    /// Where a sample's tree comes from: lineages merging backwards in time.
    Coalescent,
    /// Two loci on one chromosome: how often a crossover splits them.
    Linkage,
    /// How well a given tree explains the data, once branch lengths count.
    Likelihood,
    /// Two loci on one chromosome: whether the alleles travel together.
    Ld,
}

/// Gallery section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    /// The genetic code: the one screen that is biology, not an algorithm.
    GeneticCode,
    /// Warm-ups before the tables: making change and the tourist grid.
    Basics,
    /// Searches over a genome rather than a table: the digest and reversals.
    Mapping,
    /// Pairwise alignment: two sequences, one table at a time.
    Pairwise,
    /// Distances first, then clustering: sketch, tree, NJ, k-means — and the
    /// tree that already exists, which one screen walks and prunes.
    Phylogeny,
    /// One block, several rows; and the structure one sequence folds into.
    Multiple,
    /// Counting a sequencing run instead of aligning two sequences.
    Survey,
    /// A state the data does not show: probability, not a table of costs.
    Probability,
    /// One individual, two copies: the data is diploid, not a single strand.
    Variation,
    /// Two scales of one question: substitutions between species, and the
    /// diversity between two samples of one species.
    Population,
}

impl Category {
    /// Section heading.
    pub fn label(self) -> crate::loc::Key {
        match self {
            Category::GeneticCode => crate::loc::Key::CategoryGeneticCode,
            Category::Basics => crate::loc::Key::CategoryBasics,
            Category::Mapping => crate::loc::Key::CategoryMapping,
            Category::Pairwise => crate::loc::Key::CategoryPairwise,
            Category::Phylogeny => crate::loc::Key::CategoryPhylogeny,
            Category::Multiple => crate::loc::Key::CategoryMultiple,
            Category::Survey => crate::loc::Key::CategorySurvey,
            Category::Probability => crate::loc::Key::CategoryProbability,
            Category::Variation => crate::loc::Key::CategoryVariation,
            Category::Population => crate::loc::Key::CategoryPopulation,
        }
    }
}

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

/// What every scene publishes about itself: the gallery needs this without
/// building the scene, so it is plain data rather than a method on [`Driver`].
pub struct Meta {
    /// The scene this entry describes.
    pub scene: Scene,
    /// Name in the gallery.
    pub name: Phrase,
    /// Longer line under the title, ending in the example name.
    pub subtitle: Phrase,
    /// One line saying what the scene teaches.
    pub tagline: Phrase,
    /// Gallery section.
    pub category: Category,
    /// The composition this scene is set in.
    ///
    /// Every scene names one, and the template it asks for hands it the slots it
    /// may draw in. A screen that turns out to need a different composition
    /// changes this one line — it does not re-cut the split itself.
    pub template: crate::layout::Template,
    /// `--scene` spellings, lowercase.
    pub aliases: &'static [&'static str],
    /// Handout paragraphs in reading order.
    ///
    /// Empty when the scene's copy lives in `assets/scenes/`; then the
    /// paragraphs are the `handout.N` keys there, and [`Scene::handout`] is the
    /// one to call — it knows which.
    pub handout: &'static [Phrase],
}

impl Meta {
    /// True when `value` names this scene on the command line.
    pub fn matches(&self, value: &str) -> bool {
        self.aliases.contains(&value)
    }
}

/// Every scene's metadata, in [`Scene::ALL`] order.
pub static META: [&Meta; 51] = [
    &codon::META,
    &frames::META,
    &magic::META,
    &change::META,
    &tour::META,
    &dp::META,
    &edit::META,
    &matrix::META,
    &blosum::META,
    &profile::META,
    &align::META,
    &splice::META,
    &kmer::META,
    &bwt::META,
    &automaton::META,
    &dotplot::META,
    &chain::META,
    &net::META,
    &wave::META,
    &digest::META,
    &reversal::META,
    &sbh::META,
    &sketch::META,
    &tree::META,
    &nj::META,
    &fitch::META,
    &likelihood::META,
    &cluster::META,
    &taxonomy::META,
    &motif::META,
    &msa::META,
    &poa::META,
    &rna::META,
    &cover::META,
    &microbe::META,
    &spectrum::META,
    &hmm::META,
    &evalue::META,
    &fdr::META,
    &quant::META,
    &dispersion::META,
    &lambda::META,
    &permutation::META,
    &phred::META,
    &phase::META,
    &hwe::META,
    &dnds::META,
    &fst::META,
    &coalescent::META,
    &linkage::META,
    &ld::META,
];

impl Scene {
    /// Every scene, in the order the gallery lists them.
    pub const ALL: [Scene; 51] = [
        Scene::Codon,
        Scene::Frames,
        Scene::Magic,
        Scene::Change,
        Scene::Tour,
        Scene::Dp,
        Scene::Edit,
        Scene::Matrix,
        Scene::Blosum,
        Scene::Profile,
        Scene::Align,
        Scene::Splice,
        Scene::Kmer,
        Scene::Bwt,
        Scene::Automaton,
        Scene::DotPlot,
        Scene::Chain,
        Scene::Net,
        Scene::Wave,
        Scene::Digest,
        Scene::Reversal,
        Scene::Sbh,
        Scene::Sketch,
        Scene::Tree,
        Scene::Nj,
        Scene::Fitch,
        Scene::Likelihood,
        Scene::Cluster,
        Scene::Taxonomy,
        Scene::Motif,
        Scene::Msa,
        Scene::Poa,
        Scene::Rna,
        Scene::Cover,
        Scene::Microbe,
        Scene::Spectrum,
        Scene::Hmm,
        Scene::Evalue,
        Scene::Fdr,
        Scene::Quant,
        Scene::Dispersion,
        Scene::Lambda,
        Scene::Permutation,
        Scene::Phred,
        Scene::Phase,
        Scene::Hwe,
        Scene::Dnds,
        Scene::Fst,
        Scene::Coalescent,
        Scene::Linkage,
        Scene::Ld,
    ];

    /// Position in [`Scene::ALL`], which is also the driver index.
    pub fn index(self) -> usize {
        Scene::ALL
            .iter()
            .position(|scene| *scene == self)
            .expect("Scene::ALL lists every variant")
    }

    /// The screen the app opens on when nothing is asked for.
    ///
    /// Coin change: one row of amounts, no grid, no prefix trick. Opening on
    /// the hardest table would ask a newcomer to read a 21×20 matrix before
    /// knowing what a cell means. The drawer marks this row, so the list and
    /// the opening picture cannot point at different screens.
    pub const ENTRY: Scene = Scene::Change;

    /// Parses `--scene`; unknown values fall back to the alignment demo.
    pub fn from_option(value: Option<&str>) -> Option<Self> {
        let value = value?.to_ascii_lowercase();
        META.iter()
            .find(|meta| meta.matches(&value))
            .map(|meta| meta.scene)
    }

    /// Metadata, including the name and the tagline.
    pub fn meta(self) -> &'static Meta {
        META[self.index()]
    }

    /// Scene name, used by the subtitle and the gallery.
    pub fn name(self) -> Phrase {
        self.meta().name
    }

    /// One line saying what this scene teaches.
    pub fn tagline(self) -> Phrase {
        self.meta().tagline
    }

    /// Section the gallery files this scene under.
    pub fn category(self) -> Category {
        self.meta().category
    }

    /// Handout paragraphs in reading order.
    ///
    /// A scene whose copy has moved to `assets/scenes/` reads them from its
    /// files (`copy::handout`); every other scene keeps them in [`Meta`]. The
    /// paragraph count is therefore the text's, not a constant here: adding
    /// `handout.5` to a copy file lengthens the card without touching Rust.
    pub fn handout(self) -> Vec<Phrase> {
        crate::copy::handout(self).unwrap_or_else(|| self.meta().handout.to_vec())
    }
}

/// What a scene needs to draw itself: the entity commands, the font, and the
/// two asset stores meshes and materials come from.
pub struct BuildCtx<'a, 'w, 's> {
    /// Entity commands owned by the rebuild system.
    pub commands: &'a mut Commands<'w, 's>,
    /// Embedded UI font.
    pub font: &'a Handle<Font>,
    /// Embedded monospaced font, for residues and numbers only.
    pub mono: &'a Handle<Font>,
    /// KaTeX faces, for formulas.
    pub math: &'a crate::mathgfx::MathFonts,
    /// Logical window size.
    pub window: Vec2,
    /// Language the labels are built in; a language toggle rebuilds the scene.
    pub lang: Lang,
    /// Mesh store for the wheel wedges.
    pub meshes: &'a mut Assets<Mesh>,
    /// Material store for the wheel wedges.
    pub materials: &'a mut Assets<ColorMaterial>,
}

/// One button a scene puts in the transport bar.
///
/// The scene names the button and says where the dial stands now; the bar only
/// lays the buttons out and forwards the click to [`Driver::turn`]. Keeping the
/// label and the action in the same scene file is the point: a parameter that
/// can be changed but not seen was the reason the old per-scene keys existed.
pub struct Knob {
    /// What the button sets, e.g. "空位价目".
    pub label: Phrase,
    /// Current value, already written in the active language.
    pub value: String,
    /// False when pressing would change nothing, e.g. a graph with one walk.
    /// The bar greys such a button out instead of pretending it works.
    pub live: bool,
    /// `Some(fraction)` makes this a range dial: the bar draws a hairline filled
    /// to `fraction` of the way across, and a drag moves it instead of a click
    /// stepping it. `None` is a step button.
    pub fill: Option<f32>,
}

impl Knob {
    /// A button that does something when pressed.
    pub fn new(label: Phrase, value: impl Into<String>) -> Self {
        Self {
            label,
            value: value.into(),
            live: true,
            fill: None,
        }
    }

    /// A button that has nothing to change: shown, greyed, inert.
    pub fn stuck(label: Phrase, value: impl Into<String>) -> Self {
        Self {
            label,
            value: value.into(),
            live: false,
            fill: None,
        }
    }

    /// A dial the reader drags, `fraction` of the way across its range.
    ///
    /// The scene owns the range; the bar only knows how full the hairline is,
    /// so a dial with a log scale or a table of steps is the same code here.
    pub fn dial(label: Phrase, value: impl Into<String>, fraction: f32) -> Self {
        Self {
            label,
            value: value.into(),
            live: true,
            fill: Some(fraction.clamp(0.0, 1.0)),
        }
    }
}

/// Everything the viewer asks of the open scene.
///
/// Implemented once per scene, in that scene's file. `Demo` is only the
/// registry: it forwards every call to the open driver instead of matching on
/// the scene, so no shared file has to know what the scenes contain.
pub trait Driver: Send + Sync {
    /// Which scene this is.
    fn scene(&self) -> Scene;

    /// Points this state at the screen it is about to be drawn for.
    ///
    /// Called when the drawer opens a scene, and once per box at startup. Most
    /// scenes are one state in one box and need nothing; the two spectra are
    /// one type in two boxes and differ in which copy count they read, so the
    /// state has to hear which screen it is behind rather than infer it from
    /// the flag the app was started with.
    fn enter(&mut self, _scene: Scene) {}

    /// Number of replayable states.
    ///
    /// One state means a still picture: a chart the reader studies and adjusts
    /// rather than a process they watch. Nothing about the scene is hidden
    /// behind the cursor in that case, and [`Driver::replayable`] says so.
    fn timeline_len(&self) -> usize;

    /// Whether there is anything to play.
    ///
    /// Derived from the timeline rather than declared beside it, so the two can
    /// never disagree. A still scene reports one state; the transport bar then
    /// drops the step counter, the progress bar and the speed, keeping only the
    /// scene's own dials — a play button over a picture that never moves is a
    /// promise the app cannot keep.
    fn replayable(&self) -> bool {
        self.timeline_len() > 1
    }

    /// Steps per second this scene opens at.
    ///
    /// A state costs a different amount of reading on different screens. Most
    /// spend one state on one thing and want a second each; the table scenes
    /// spend one state on one cell of a grid that is already on screen, which
    /// is worth a quarter of a second, so they open faster. Must be a notch
    /// from `playback::SPEEDS`, otherwise the first arrow key press jumps.
    fn speed(&self) -> f32 {
        crate::playback::DEFAULT_SPEED
    }

    /// Which phase `tick` belongs to.
    fn phase(&self, tick: usize) -> Phase;

    /// Live statistics panel, one string per row.
    fn stats(&self, tick: usize, lang: Lang) -> Vec<String>;

    /// One line of commentary under the drawing; empty when the scene has none.
    fn narration(&self, tick: usize, lang: Lang) -> String;

    /// Example name for the subtitle, without the scene name.
    fn example_name(&self, lang: Lang) -> String;

    /// How many examples this scene has.
    ///
    /// One means a single specimen: the caption prints no counter, and the hint
    /// line drops `E` — pressing it would do nothing, and a key that promises a
    /// move it cannot make is worse than no key at all (four scenes did exactly
    /// that until 2026-12-05). The default says "one"; a scene reports itself
    /// only when it has something to step through.
    fn example_count(&self) -> usize {
        1
    }

    /// Which example is open, zero-based.
    ///
    /// The caption counts from one, because it tells the reader which specimen
    /// they are looking at, not an array offset.
    fn example_index(&self) -> usize {
        0
    }

    /// Bumped whenever the drawing must be rebuilt.
    fn revision(&self) -> u64;

    /// Moves to the next example of this scene.
    fn next_example(&mut self);

    /// Buttons this scene puts in the transport bar, in order.
    ///
    /// A scene with nothing to adjust returns nothing and the bar keeps its
    /// usual three parts. The labels are the scene's own copy, like its
    /// statistics rows, so the bar never has to know what a knob means.
    fn knobs(&self, _lang: Lang) -> Vec<Knob> {
        Vec::new()
    }

    /// Presses the knob at `index`. The caller rewinds the replay afterwards,
    /// so a scene only changes its state and rebuilds.
    fn turn(&mut self, _index: usize) {}

    /// Drags the range dial at `index` to `amount` (0 at the left end, 1 at the
    /// right). The caller does *not* rewind: a dial is read on a finished
    /// picture, and rewinding would empty the plot under the reader's hand.
    fn slide(&mut self, _index: usize, _amount: f32) {}

    /// Sets a named dial from the command line, e.g. `--param depth=45`.
    ///
    /// Returns false for a name this scene does not own, so a typo is reported
    /// instead of silently ignored.
    fn set_param(&mut self, _name: &str, _value: f64) -> bool {
        false
    }

    /// Looks up an `--example` id; returns true when this scene owns it.
    fn select_example(&mut self, _id: &str) -> bool {
        false
    }

    /// Rebuilds this scene's entities for the current window.
    fn build(&mut self, ctx: &mut BuildCtx);

    /// Handles a click at `point` (world units); true when the scene used it.
    fn click(&mut self, _point: Vec2) -> bool {
        false
    }

    /// The table this scene draws, for the shared table renderer.
    fn table(&self) -> Option<&table::Table> {
        None
    }

    /// Downcast hook for the systems that own a scene's private widgets.
    fn as_any(&self) -> &dyn Any;
}

/// The open scene and the drivers behind it.
#[derive(Resource)]
pub struct Demo {
    scene: Scene,
    drivers: [Box<dyn Driver>; 51],
    /// Example id from the command line that matched nothing.
    pub unknown_example: Option<String>,
    /// `--param` name no scene took, reported once at startup.
    pub unknown_param: Option<String>,
}

impl Demo {
    /// Resolves the command line into concrete traces.
    pub fn new(options: &Options) -> Self {
        let mut demo = Self {
            // Coin change is the entry point: one row of amounts, no grid, no
            // prefix trick. Opening on the hardest table would ask a newcomer
            // to read a 21×20 matrix before knowing what a cell means.
            scene: Scene::from_option(options.scene.as_deref()).unwrap_or(Scene::ENTRY),
            drivers: [
                Box::new(codon::State::new(options)),
                Box::new(frames::State::new(options)),
                Box::new(magic::State::new(options)),
                Box::new(change::State::new(options)),
                Box::new(tour::State::new(options)),
                Box::new(dp::State::new(options)),
                Box::new(edit::State::new(options)),
                Box::new(matrix::State::new(options)),
                Box::new(blosum::State::new(options)),
                Box::new(profile::State::new(options)),
                Box::new(align::State::new(options)),
                Box::new(splice::State::new(options)),
                Box::new(kmer::State::new(options)),
                Box::new(bwt::State::new(options)),
                Box::new(automaton::State::new(options)),
                Box::new(dotplot::State::new(options)),
                Box::new(chain::State::new(options)),
                Box::new(net::State::new(options)),
                Box::new(wave::State::new(options)),
                Box::new(digest::State::new(options)),
                Box::new(reversal::State::new(options)),
                Box::new(sbh::State::new(options)),
                Box::new(sketch::State::new(options)),
                Box::new(tree::State::new(options)),
                Box::new(nj::State::new(options)),
                Box::new(fitch::State::new(options)),
                Box::new(likelihood::State::new(options)),
                Box::new(cluster::State::new(options)),
                Box::new(taxonomy::State::new(options)),
                Box::new(motif::State::new(options)),
                Box::new(msa::State::new(options)),
                Box::new(poa::State::new(options)),
                Box::new(rna::State::new(options)),
                Box::new(cover::State::new(options)),
                Box::new(spectrum::State::new(options)),
                Box::new(spectrum::State::new(options)),
                Box::new(hmm::State::new(options)),
                Box::new(evalue::State::new(options)),
                Box::new(fdr::State::new(options)),
                Box::new(quant::State::new(options)),
                Box::new(dispersion::State::new(options)),
                Box::new(lambda::State::new(options)),
                Box::new(permutation::State::new(options)),
                Box::new(phred::State::new(options)),
                Box::new(phase::State::new(options)),
                Box::new(hwe::State::new(options)),
                Box::new(dnds::State::new(options)),
                Box::new(fst::State::new(options)),
                Box::new(coalescent::State::new(options)),
                Box::new(linkage::State::new(options)),
                Box::new(ld::State::new(options)),
            ],
            unknown_example: None,
            unknown_param: None,
        };
        // Each box is told which screen it sits at. Two of them share a type,
        // so the constructor cannot tell them apart on its own.
        for index in 0..demo.drivers.len() {
            let scene = Scene::ALL[index];
            demo.drivers[index].enter(scene);
        }
        if let Some(id) = options.example.as_deref() {
            match demo
                .drivers
                .iter_mut()
                .position(|driver| driver.select_example(id))
            {
                Some(index) => {
                    if options.scene.is_none() {
                        demo.scene = demo.drivers[index].scene();
                    }
                }
                None => demo.unknown_example = Some(id.to_owned()),
            }
        }
        // `--turn` goes through the same door as the click, so a scripted state
        // cannot drift from the one the bar produces. It runs last: "opened on
        // this example, then pressed twice".
        for slot in &options.turn {
            demo.turn(*slot);
        }
        // Range dials cannot be stated as "press it n times", so they get a
        // name. Same door as the drag: a scripted state is a state the bar can
        // reach, and one it cannot is reported rather than ignored.
        for (name, value) in &options.param {
            if !demo.set_param(name, *value) && demo.unknown_param.is_none() {
                demo.unknown_param = Some(name.clone());
            }
        }
        demo
    }

    /// The open scene.
    pub fn scene(&self) -> Scene {
        self.scene
    }

    /// The open scene's driver.
    pub fn current(&self) -> &dyn Driver {
        self.drivers[self.scene.index()].as_ref()
    }

    /// The open scene's driver, for the keys that change it.
    pub fn current_mut(&mut self) -> &mut dyn Driver {
        self.drivers[self.scene.index()].as_mut()
    }

    /// The open scene's driver, or any scene's, asked for by type.
    ///
    /// The open scene is tried first, and that is not an optimisation: two
    /// screens can share one state type (the two spectra are two boxes of
    /// `spectrum::State`), and a scan from the top would hand the view the
    /// *other* box — the plot would then freeze at the opening run while the
    /// statistics panel reported the dragged one. Everything else still works,
    /// because a type that appears once is found either way.
    pub fn driver<T: 'static>(&self) -> Option<&T> {
        if let Some(found) = self.current().as_any().downcast_ref::<T>() {
            return Some(found);
        }
        self.drivers
            .iter()
            .find_map(|driver| driver.as_any().downcast_ref::<T>())
    }

    /// Switches scene, keeping every trace as it is.
    pub fn set_scene(&mut self, scene: Scene) {
        self.scene = scene;
        self.drivers[scene.index()].enter(scene);
    }

    /// Number of replayable states in the open scene.
    pub fn timeline_len(&self) -> usize {
        self.current().timeline_len()
    }

    /// Whether the open scene has anything to play.
    pub fn replayable(&self) -> bool {
        self.current().replayable()
    }

    /// Steps per second the open scene opens at.
    pub fn speed(&self) -> f32 {
        self.current().speed()
    }

    /// Which phase `tick` belongs to.
    pub fn phase(&self, tick: usize) -> Phase {
        self.current().phase(tick)
    }

    /// Live statistics panel of the open scene.
    pub fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        self.current().stats(tick, lang)
    }

    /// Commentary of the open scene at `tick`.
    pub fn narration(&self, tick: usize, lang: Lang) -> String {
        self.current().narration(tick, lang)
    }

    /// `场景名\n样例名 · 2/5`, the two lines above the drawing.
    /// Two lines, not one: what this screen is, then which data it shows.
    /// One line was wide enough on the eight- or nine-word scenes to wrap
    /// inside a word once the panel had a width; and they are two facts, so
    /// they read better stacked, the way a caption stacks a title and a
    /// specimen number.
    ///
    /// The counter rides on the specimen line rather than on the hint line,
    /// because it is a fact about the data, not about the keyboard: a reader
    /// who never presses `E` still learns that this colour scheme has six
    /// examples and that this is the second. It prints nothing when there is
    /// only one — `1/1` is a reading that says "no choice here", and the hint
    /// line already drops the key.
    pub fn subtitle(&self, lang: Lang) -> String {
        let head = self.scene.meta().subtitle.get(lang);
        let example = self.current().example_name(lang);
        if example.is_empty() {
            head.to_owned()
        } else {
            format!("{head}\n{example}{}", self.counter(lang))
        }
    }

    /// `（2/5）` when this scene has more than one example, nothing when it has
    /// one.
    ///
    /// Bracketed, not ` · 2/5`: several specimen names carry slashes of their
    /// own (`1/3/5 凑 10`), and an appended `· 1/3` beside it reads as more of
    /// the same list rather than as a position in a different one.
    fn counter(&self, lang: Lang) -> String {
        let count = self.current().example_count();
        if count < 2 {
            return String::new();
        }
        let index = self.current().example_index() + 1;
        match lang {
            Lang::Zh => format!("（{index}/{count}）"),
            Lang::En => format!(" ({index}/{count})"),
        }
    }

    /// How many examples the open scene has.
    pub fn example_count(&self) -> usize {
        self.current().example_count()
    }

    /// Advances to the next example of the open scene.
    pub fn next_example(&mut self) {
        self.current_mut().next_example();
    }

    /// Buttons the open scene puts in the transport bar.
    pub fn knobs(&self, lang: Lang) -> Vec<Knob> {
        self.current().knobs(lang)
    }

    /// Presses the open scene's knob at `index`.
    pub fn turn(&mut self, index: usize) {
        self.current_mut().turn(index);
    }

    /// Drags the open scene's range dial to `amount` of the way across it.
    pub fn slide(&mut self, index: usize, amount: f32) {
        self.current_mut().slide(index, amount);
    }

    /// Sets one of the open scene's named dials, from `--param`.
    pub fn set_param(&mut self, name: &str, value: f64) -> bool {
        self.current_mut().set_param(name, value)
    }

    /// The open table, if the scene draws one.
    pub fn table(&self) -> Option<&table::Table> {
        self.current().table()
    }

    /// Lets the open scene handle a click.
    pub fn click(&mut self, point: Vec2) -> bool {
        self.current_mut().click(point)
    }

    /// Rebuilds the open scene's entities.
    pub fn build(&mut self, ctx: &mut BuildCtx) {
        self.current_mut().build(ctx);
    }
}

/// Marks entities owned by a scene so a rebuild can clear them.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum ViewMarker {
    /// Entity belongs to a table scene: DP, edit distance or alignment.
    Table,
    /// Entity belongs to the tree scene.
    Tree,
    /// Entity belongs to the genetic-code wheel.
    Codon,
    /// Entity belongs to the six reading frames.
    Frames,
    /// Entity belongs to the "why twenty" grid.
    Magic,
    /// Entity belongs to the coin-change line.
    Change,
    /// Entity belongs to the tourist grid.
    Tour,
    /// Entity belongs to the k-mer strips.
    Kmer,
    /// Entity belongs to the dot matrix.
    DotPlot,
    /// Entity belongs to the chain of hits.
    Chain,
    /// Entity belongs to the net of fills.
    Net,
    /// Entity belongs to the wavefront grid.
    Wave,
    /// Entity belongs to the neighbour-joining tree.
    Nj,
    /// Entity belongs to the parsimony tree.
    Fitch,
    /// Entity belongs to the multiple-alignment block.
    Msa,
    /// Entity belongs to the partial order graph.
    Poa,
    /// Entity belongs to the RNA fold.
    Rna,
    /// Entity belongs to the partial-digest search.
    Digest,
    /// Entity belongs to the reversal row.
    Reversal,
    /// Entity belongs to the assembly graph.
    Sbh,
    /// Entity belongs to the substitution matrix.
    Matrix,
    /// Entity belongs to the counted table.
    Blosum,
    /// Entity belongs to the per-column table and its two query rows.
    Profile,
    /// Entity belongs to the coverage screen.
    Cover,
    /// Entity belongs to the k-means plot.
    Cluster,
    /// Entity belongs to the motif search.
    Motif,
    /// Entity belongs to the k-mer spectrum.
    Spectrum,
    /// Entity belongs to the taxonomy tree.
    Taxonomy,
    /// Entity belongs to the sketch-distance screen.
    Sketch,
    /// Entity belongs to the spliced-alignment table.
    Splice,
    /// Entity belongs to the Burrows-Wheeler square.
    Bwt,
    /// Entity belongs to the pattern trie and its failure links.
    Automaton,
    /// Entity belongs to the hidden-state grid.
    Hmm,
    /// Entity belongs to the significance plot.
    Evalue,
    /// Entity belongs to the multiple-testing list.
    Fdr,
    /// Entity belongs to the quantification table and bars.
    Quant,
    /// Entity belongs to the count table and the mean-variance plot.
    Dispersion,
    /// Entity belongs to the scoring grid and the curve it defines.
    Lambda,
    /// Entity belongs to the value table and the strip of draws.
    Permutation,
    /// Entity belongs to the genotype table and the split panel.
    Hwe,
    /// Entity belongs to the pileup and the belief panel.
    Phred,
    /// Entity belongs to the two haplotype rows and their read lines.
    Phase,
    /// Entity belongs to the codon card and its ledger.
    Dnds,
    /// Entity belongs to the frequency bars, the card and the ledger.
    Fst,
    /// Entity belongs to the genealogy walked backwards in time.
    Coalescent,
    /// Entity belongs to the chromosome, the gamete rows and the derivation.
    Linkage,
    /// Entity belongs to the haplotype table, the formula and the ceiling plot.
    Ld,
    /// Entity belongs to the tree being scored and its ledger.
    Likelihood,
}

/// Embedded fonts: proportional for prose, monospaced for residues and numbers.
#[derive(Resource, Clone)]
pub struct UiFont {
    /// Handle to the subset font built by `tools/make_font_subset.py`.
    pub text: Handle<Font>,
    /// Bevy's built-in Fira Mono subset, the default handle. Every printable
    /// ASCII character is 600 units wide, so letters in a column line up and a
    /// `-` occupies as much room as an `A`. Only for pure-ASCII content: it has
    /// no CJK glyphs.
    pub mono: Handle<Font>,
}

/// What the scene entities were last built for.
#[derive(Clone, Copy, PartialEq, Eq)]
struct BuiltKey {
    scene: Scene,
    revision: u64,
    width: u32,
    height: u32,
    lang: Lang,
}

/// Installs the scene systems.
pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Startup,
            (load_font, configure_gizmos).in_set(Startup::Assets),
        )
        .add_systems(Update, rebuild.in_set(Frame::Build))
        .add_systems(
            Update,
            (
                table::sync.run_if(in_table),
                tree::sync.run_if(in_tree),
                codon::sync.run_if(in_codon),
                frames::sync.run_if(in_frames),
                magic::sync.run_if(in_magic),
                change::sync.run_if(in_change),
                tour::sync.run_if(in_tour),
                kmer::sync.run_if(in_kmer),
                dotplot::sync.run_if(in_dotplot),
                matrix::sync.run_if(in_matrix),
                nj::sync.run_if(in_nj),
                fitch::sync.run_if(in_fitch),
                cluster::sync.run_if(in_cluster),
                taxonomy::sync.run_if(in_taxonomy),
                sketch::sync.run_if(in_sketch),
                motif::sync.run_if(in_motif),
                msa::sync.run_if(in_msa),
                rna::sync.run_if(in_rna),
                digest::sync.run_if(in_digest),
            )
                .in_set(Frame::Paint),
        )
        // Bevy's tuple limit is twenty systems, so the tail gets its own block.
        .add_systems(
            Update,
            (reversal::sync.run_if(in_reversal), sbh::sync.run_if(in_sbh))
                .in_set(Frame::Paint),
        )
        .add_systems(
            Update,
            (poa::sync_table, poa::sync_graph, poa::sync_draw)
                .run_if(in_poa)
                .in_set(Frame::Paint),
        )
        .add_systems(
            Update,
            (
                spectrum::sync.run_if(in_spectrum),
                chain::sync.run_if(in_chain),
                wave::sync.run_if(in_wave),
                splice::sync.run_if(in_splice),
                bwt::sync.run_if(in_bwt),
                automaton::sync.run_if(in_automaton),
                net::sync.run_if(in_net),
                hmm::sync.run_if(in_hmm),
                evalue::sync.run_if(in_evalue),
                quant::sync.run_if(in_quant),
                dispersion::sync.run_if(in_dispersion),
                lambda::sync.run_if(in_lambda),
                permutation::sync.run_if(in_permutation),
                hwe::sync.run_if(in_hwe),
                phred::sync.run_if(in_phred),
                phase::sync.run_if(in_phase),
                blosum::sync.run_if(in_blosum),
            )
                .in_set(Frame::Paint),
        )
        // ...and a third block once the tail itself reached twenty.
        .add_systems(
            Update,
            (
                profile::sync.run_if(in_profile),
                cover::sync.run_if(in_cover),
                fdr::sync.run_if(in_fdr),
                dnds::sync.run_if(in_dnds),
                fst::sync.run_if(in_fst),
                coalescent::sync.run_if(in_coalescent),
                likelihood::sync.run_if(in_likelihood),
                linkage::sync.run_if(in_linkage),
                ld::sync.run_if(in_ld),
            )
                .in_set(Frame::Paint),
        );
    }
}

/// True while one of the table scenes is open.
fn in_table(demo: Res<Demo>) -> bool {
    demo.table().is_some()
}

/// Draws the current scene's frame over it, when `--outline` asked for one.
///
/// The point is to see whether a scene actually sits in its slots: a table that
/// starts four pixels inside the main slot, a column that drifted into the gap,
/// or a footer line that moved is otherwise only visible by stepping between
/// two screens and trusting your eye. Colours are deliberately not in the
/// theme: this is a measuring tool, and it should never look like part of the
/// picture.
pub fn paint_outline(
    outline: Res<crate::layout::Outline>,
    demo: Res<Demo>,
    windows: Query<&Window>,
    mut gizmos: Gizmos,
) {
    if !outline.0 {
        return;
    }
    let Some(window) = windows.iter().next() else {
        return;
    };
    let template = META[demo.scene().index()].template;
    let frame =
        crate::layout::Frame::of(Vec2::new(window.width(), window.height()), template);
    let safe = Color::srgb(0.35, 0.85, 1.0);
    let main = Color::srgb(1.0, 0.72, 0.25);
    let rail = Color::srgb(0.55, 1.0, 0.45);
    let foot = Color::srgb(1.0, 0.45, 0.65);

    box_2d(&mut gizmos, frame.main, main);
    if let Some(column) = frame.rail {
        // The safe border only earns its place when there is a second column:
        // it is the edge the column is measured against.
        box_2d(&mut gizmos, frame.safe, safe);
        box_2d(&mut gizmos, column, rail);
    }
    ticks(&mut gizmos, &frame, frame.head, foot);
    if frame.has_foot() {
        for y in [frame.foot.strip, frame.foot.note, frame.foot.closing] {
            ticks(&mut gizmos, &frame, y, foot);
        }
    }
}

/// A reference line, drawn only at the right end.
///
/// A full-width line lands on top of the heading and the footers it is meant to
/// measure — the first version cut straight through "同一个条件做三遍" and made
/// it look like a strikethrough. Even a 44 px tick at the left end covers the
/// first character, because that is where a left-aligned run starts. The right
/// end is the one place a scene leaves empty, so the tick goes there; the safe
/// area's own border already gives the horizontal position.
fn ticks(gizmos: &mut Gizmos, frame: &crate::layout::Frame, y: f32, color: Color) {
    const LENGTH: f32 = 44.0;
    let x = frame.safe.max.x - LENGTH;
    gizmos.line_2d(Vec2::new(x, y), Vec2::new(x + LENGTH, y), color);
}

/// One rectangle, closed.
fn box_2d(gizmos: &mut Gizmos, rect: bevy::math::Rect, color: Color) {
    gizmos.linestrip_2d(
        [
            rect.min,
            Vec2::new(rect.max.x, rect.min.y),
            rect.max,
            Vec2::new(rect.min.x, rect.max.y),
            rect.min,
        ],
        color,
    );
}

/// True while the tree scene is open.
fn in_tree(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Tree
}

/// True while the codon wheel is open.
fn in_codon(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Codon
}

/// True while the six reading frames are open.
fn in_frames(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Frames
}

/// True while the "why twenty" grid is open.
fn in_magic(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Magic
}

/// True while the coin-change line is open.
fn in_change(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Change
}

/// True while the neighbour-joining tree is open.
fn in_fitch(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Fitch
}

fn in_nj(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Nj
}

/// True while the sketch-distance screen is open.
fn in_sketch(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Sketch
}

/// True while the taxonomy tree is open.
fn in_taxonomy(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Taxonomy
}

/// True while the k-means plot is open.
fn in_cluster(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Cluster
}

/// True while the k-mer strips are open.
fn in_kmer(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Kmer
}

/// True while the dot matrix is open.
fn in_dotplot(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::DotPlot
}

/// True while the chain-of-hits screen is open.
fn in_chain(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Chain
}

/// True while the net of fills is open.
fn in_net(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Net
}

/// True while the wavefront screen is open.
fn in_wave(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Wave
}

/// True while the spliced-alignment table is open.
fn in_splice(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Splice
}

/// True while the Burrows-Wheeler square is open.
fn in_bwt(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Bwt
}

/// True while the pattern trie is open.
fn in_automaton(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Automaton
}

/// True while the hidden-state grid is open.
fn in_hmm(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Hmm
}

/// True while the significance plot is open.
fn in_evalue(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Evalue
}

/// True while the quantification screen is open.
fn in_quant(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Quant
}

/// True while the repeat table is open.
fn in_dispersion(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Dispersion
}

/// True while the scoring table is open.
fn in_lambda(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Lambda
}

/// True while the value table and its strip of draws are open.
fn in_permutation(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Permutation
}

/// True while the genotype table and its split panel are open.
fn in_hwe(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Hwe
}

/// True while the base-quality screen is open.
fn in_phred(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Phred
}

/// True while the phasing screen is open.
fn in_phase(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Phase
}

/// True while the counted table is open.
fn in_blosum(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Blosum
}

/// True while the per-column table is open.
fn in_profile(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Profile
}

fn in_matrix(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Matrix
}

/// True while the multiple-alignment block is open.
fn in_msa(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Msa
}

/// True while the partial order graph is open.
fn in_poa(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Poa
}

/// True while either k-mer spectrum is open. The two readings share one
/// drawing: bars, axis and labels are built once and repainted by the same
/// system, so a scene is either reading or the other.
fn in_spectrum(demo: Res<Demo>) -> bool {
    matches!(demo.scene(), Scene::Microbe | Scene::Spectrum)
}

/// True while the shared-motif search is open.
fn in_motif(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Motif
}

/// True while the partial-digest search is open.
fn in_digest(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Digest
}

/// True while the reversal row is open.
fn in_reversal(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Reversal
}

/// True while the assembly graph is open.
fn in_sbh(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Sbh
}

/// True while the tourist grid is open.
fn in_tour(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Tour
}

/// True while the RNA fold is open.
fn in_rna(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Rna
}

fn in_cover(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Cover
}

/// True while the multiple-testing list is open.
fn in_fdr(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Fdr
}

/// True while the two-species card and ledger are open.
fn in_dnds(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Dnds
}

/// True while the frequency bars and the differentiation card are open.
fn in_fst(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Fst
}

/// True while the genealogy is open.
fn in_coalescent(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Coalescent
}

/// True while a tree is being scored.
fn in_likelihood(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Likelihood
}

/// True while the chromosome and its gametes are open.
fn in_linkage(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Linkage
}

/// True while the haplotype table and the ceiling plot are open.
fn in_ld(demo: Res<Demo>) -> bool {
    demo.scene() == Scene::Ld
}

/// Loads the embedded subset font once.
fn load_font(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let text = fonts.add(Font::from_bytes(
        include_bytes!("../../../../assets/fonts/NotoSansSC-subset.ttf").to_vec(),
    ));
    // The `default_font` feature inserts Fira Mono at the default asset id, so
    // the default handle already points at it; nothing to add here.
    commands.insert_resource(UiFont {
        text,
        mono: Handle::default(),
    });
    commands.insert_resource(crate::mathgfx::MathFonts::load(&mut fonts));
}

/// Thickens gizmo lines: the default hairline vanishes on a 4K screen.
fn configure_gizmos(mut store: ResMut<GizmoConfigStore>) {
    let (config, _) = store.config_mut::<DefaultGizmoConfigGroup>();
    config.line.width = 2.5;
}

/// Rebuilds the open scene when the trace, the scene or the window changes.
#[allow(clippy::too_many_arguments)]
fn rebuild(
    mut commands: Commands,
    mut demo: ResMut<Demo>,
    font: Option<Res<UiFont>>,
    math: Option<Res<crate::mathgfx::MathFonts>>,
    loc: Res<crate::loc::Loc>,
    windows: Query<&Window, With<PrimaryWindow>>,
    existing: Query<Entity, With<ViewMarker>>,
    mut built: Local<Option<BuiltKey>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let Some(font) = font else {
        return;
    };
    let Some(math) = math else {
        return;
    };
    let Ok(window) = windows.single() else {
        return;
    };
    let window_size = Vec2::new(window.resolution.width(), window.resolution.height());
    let key = BuiltKey {
        scene: demo.scene(),
        revision: demo.current().revision(),
        width: window_size.x as u32,
        height: window_size.y as u32,
        lang: loc.lang,
    };
    if *built == Some(key) {
        return;
    }

    for entity in &existing {
        commands.entity(entity).despawn();
    }

    let mut ctx = BuildCtx {
        commands: &mut commands,
        font: &font.text,
        mono: &font.mono,
        math: &math,
        window: window_size,
        lang: loc.lang,
        meshes: &mut meshes,
        materials: &mut materials,
    };
    demo.build(&mut ctx);
    // A build may bump the revision (the wheel does); store what the state
    // reports now so the next frame sees a stable key instead of rebuilding
    // forever.
    *built = Some(BuiltKey {
        revision: demo.current().revision(),
        ..key
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tempo decisions, spot-checked: a grid is swept, a lineage is
    /// walked, and a tree that rearranges itself gets half speed. Most scenes
    /// inherit [`playback::DEFAULT_SPEED`], so only the exceptions are named.
    #[test]
    fn scenes_open_at_their_own_tempo() {
        let mut demo = Demo::new(&Options::default());
        let mut tempo = |scene: Scene| {
            demo.set_scene(scene);
            demo.speed()
        };
        assert_eq!(tempo(Scene::Change), 1.0);
        assert_eq!(tempo(Scene::Taxonomy), 1.0);
        assert_eq!(tempo(Scene::Dp), 2.0);
        assert_eq!(tempo(Scene::Poa), 4.0);
        assert_eq!(tempo(Scene::Tree), 0.5);
        assert_eq!(tempo(Scene::Magic), 0.5);
    }

    /// A scene opens on a notch of the speed ladder. A rate between two
    /// notches would be looked up, missed, and jumped from on the first arrow
    /// key press — the reader would see the speed change twice as fast.
    #[test]
    fn every_scene_opens_on_a_speed_notch() {
        let mut demo = Demo::new(&Options::default());
        for scene in Scene::ALL {
            demo.set_scene(scene);
            let speed = demo.speed();
            assert!(
                crate::playback::SPEEDS.contains(&speed),
                "{} opens at {speed}, which is not a notch",
                scene.meta().aliases[0]
            );
        }
    }

    /// Each scene's sync system is wired in once.
    ///
    /// Registering one twice compiles, and every other test still passes:
    /// `sync` repaints from the current state, so the second call draws the
    /// same picture. It has happened twice, both times while moving a system
    /// into a new block to stay under Bevy's twenty-system tuple limit, so the
    /// count is read off the source text - there is no behaviour to observe.
    #[test]
    fn every_scene_syncs_once() {
        let source = include_str!("mod.rs");
        for line in source.lines().filter(|line| line.starts_with("pub mod ")) {
            let name = line
                .trim_start_matches("pub mod ")
                .trim_end_matches(';')
                .trim();
            let needle = format!("{name}::sync.run_if");
            let count = source.matches(&needle).count();
            assert!(count <= 1, "{name} is wired in {count} times");
        }
    }

    #[test]
    fn the_metadata_table_follows_the_gallery_order() {
        for (index, scene) in Scene::ALL.iter().enumerate() {
            assert_eq!(META[index].scene, *scene);
            assert_eq!(scene.index(), index);
            assert_eq!(scene.name().zh(), META[index].name.zh());
        }
    }

    #[test]
    fn every_template_has_a_scene_on_it() {
        // A template nobody is set on is not a reservation: it drifts back to
        // whatever the first scene to use it happened to need. `FigureSidebar`
        // has exactly one client (`phred`); `Figure` has most of them.
        use crate::layout::Template;
        for template in [
            Template::Figure,
            Template::FigureCaption,
            Template::TableSidebar,
            Template::FigureSidebar,
        ] {
            let count = META.iter().filter(|meta| meta.template == template).count();
            assert!(count >= 1, "{template:?} has no scene");
        }
        // One picture with nothing beside it is the shape most screens have;
        // if it empties out, a template that means the same thing crept in.
        let picture = META
            .iter()
            .filter(|meta| meta.template == Template::Figure)
            .count();
        assert!(picture >= 10, "only {picture} scenes on Figure");
    }

    #[test]
    fn every_scene_names_itself_in_both_languages() {
        for meta in META {
            assert!(!meta.name.zh().is_empty());
            assert!(!meta.name.en().is_empty());
            assert!(!meta.tagline.zh().is_empty());
            assert!(!meta.tagline.en().is_empty());
            assert!(!meta.aliases.is_empty());
            // From `Scene`, not `Meta`: a scene whose copy lives in
            // `assets/scenes/` keeps `Meta.handout` empty on purpose.
            assert!(!meta.scene.handout().is_empty());
        }
    }

    #[test]
    fn an_example_id_opens_the_scene_that_owns_it() {
        let tree = Demo::new(&Options {
            example: Some("apes".to_owned()),
            ..Default::default()
        });
        assert_eq!(tree.scene(), Scene::Tree);

        let dp = Demo::new(&Options {
            example: Some("dp-lecture".to_owned()),
            ..Default::default()
        });
        assert_eq!(dp.scene(), Scene::Dp);

        let edit = Demo::new(&Options {
            example: Some("edit-words".to_owned()),
            ..Default::default()
        });
        assert_eq!(edit.scene(), Scene::Edit);

        let change = Demo::new(&Options {
            example: Some("change-greedy".to_owned()),
            ..Default::default()
        });
        assert_eq!(change.scene(), Scene::Change);

        let tour = Demo::new(&Options {
            example: Some("tour-lecture".to_owned()),
            ..Default::default()
        });
        assert_eq!(tour.scene(), Scene::Tour);

        let sbh = Demo::new(&Options {
            example: Some("sbh-two".to_owned()),
            ..Default::default()
        });
        assert_eq!(sbh.scene(), Scene::Sbh);

        let frames = Demo::new(&Options {
            example: Some("frames-flip".to_owned()),
            ..Default::default()
        });
        assert_eq!(frames.scene(), Scene::Frames);
    }

    #[test]
    fn an_unknown_example_is_reported_not_fatal() {
        let demo = Demo::new(&Options {
            example: Some("nope".to_owned()),
            ..Default::default()
        });
        assert_eq!(demo.unknown_example.as_deref(), Some("nope"));
        assert_eq!(demo.scene(), Scene::Change);
    }

    /// `--turn` and the click share the door, so a scripted state cannot drift
    /// from the one the bar shows.
    #[test]
    fn the_turn_flag_presses_the_same_button_the_bar_does() {
        let base = Demo::new(&Options {
            scene: Some("align".to_owned()),
            ..Default::default()
        });
        let scripted = Demo::new(&Options {
            scene: Some("align".to_owned()),
            turn: vec![1],
            ..Default::default()
        });
        let mut clicked = Demo::new(&Options {
            scene: Some("align".to_owned()),
            ..Default::default()
        });
        clicked.turn(1);
        for lang in [Lang::Zh, Lang::En] {
            assert_eq!(scripted.knobs(lang)[1].value, clicked.knobs(lang)[1].value);
        }
        assert_eq!(
            scripted.narration(0, Lang::Zh),
            clicked.narration(0, Lang::Zh)
        );
        assert_ne!(
            scripted.knobs(Lang::Zh)[1].value,
            base.knobs(Lang::Zh)[1].value,
            "the flag pressed nothing"
        );
    }

    #[test]
    fn a_flag_can_be_repeated() {
        let mut clicked = Demo::new(&Options {
            scene: Some("align".to_owned()),
            ..Default::default()
        });
        clicked.turn(1);
        clicked.turn(1);
        let scripted = Demo::new(&Options {
            scene: Some("align".to_owned()),
            turn: vec![1, 1],
            ..Default::default()
        });
        assert_eq!(
            scripted.knobs(Lang::Zh)[1].value,
            clicked.knobs(Lang::Zh)[1].value
        );
    }

    /// `--scene cluster` used to be stuck on three groups: the k had no flag
    /// and the only way to photograph another was to edit `State::new`.
    #[test]
    fn the_turn_flag_reaches_the_k_that_had_no_flag() {
        let two = Demo::new(&Options {
            scene: Some("cluster".to_owned()),
            turn: vec![0],
            ..Default::default()
        });
        assert_eq!(two.knobs(Lang::Zh)[0].value, "2");
        let four = Demo::new(&Options {
            scene: Some("cluster".to_owned()),
            turn: vec![0, 0],
            ..Default::default()
        });
        assert_eq!(four.knobs(Lang::Zh)[0].value, "4");
    }

    #[test]
    fn the_energy_goal_is_one_press_not_a_flag() {
        let energy = Demo::new(&Options {
            scene: Some("rna".to_owned()),
            turn: vec![0],
            ..Default::default()
        });
        assert_eq!(energy.stats(0, Lang::En)[0], "goal energy · kcal/mol");
    }

    #[test]
    fn the_gallery_groups_scenes_into_sections() {
        // The gallery inserts a heading wherever the section changes, so this
        // list is also the check that no section is split in two.
        let sections: Vec<Category> =
            Scene::ALL.iter().map(|scene| scene.category()).collect();
        assert_eq!(
            sections,
            vec![
                Category::GeneticCode,
                Category::GeneticCode,
                Category::GeneticCode,
                Category::Basics,
                Category::Basics,
                Category::Pairwise,
                Category::Pairwise,
                Category::Pairwise,
                Category::Pairwise,
                Category::Pairwise,
                Category::Pairwise,
                Category::Pairwise,
                Category::Pairwise,
                Category::Pairwise,
                Category::Pairwise,
                Category::Pairwise,
                Category::Pairwise,
                Category::Pairwise,
                Category::Pairwise,
                Category::Mapping,
                Category::Mapping,
                Category::Mapping,
                Category::Phylogeny,
                Category::Phylogeny,
                Category::Phylogeny,
                Category::Phylogeny,
                Category::Phylogeny,
                Category::Phylogeny,
                Category::Phylogeny,
                Category::Multiple,
                Category::Multiple,
                Category::Multiple,
                Category::Multiple,
                Category::Survey,
                Category::Survey,
                Category::Survey,
                Category::Probability,
                Category::Probability,
                Category::Probability,
                Category::Probability,
                Category::Probability,
                Category::Probability,
                Category::Probability,
                Category::Variation,
                Category::Variation,
                Category::Variation,
                Category::Population,
                Category::Population,
                Category::Population,
                Category::Population,
                Category::Population,
            ]
        );
    }

    #[test]
    fn scene_aliases_resolve_to_their_scene() {
        assert_eq!(Scene::from_option(Some("sw")), Some(Scene::Align));
        assert_eq!(Scene::from_option(Some("coins")), Some(Scene::Change));
        assert_eq!(Scene::from_option(Some("nope")), None);
    }

    /// Only the alignment scene prices gaps, so only it shows a second button.
    /// Before the bar existed this was a key that every screen answered and
    /// sixteen of them ignored.
    #[test]
    fn only_the_alignment_scene_offers_the_gap_prices() {
        let mut demo = Demo::new(&Options {
            scene: Some("change".to_owned()),
            ..Default::default()
        });
        assert!(demo.knobs(Lang::Zh).is_empty());
        demo.turn(1);
        assert!(demo.knobs(Lang::Zh).is_empty(), "nothing to press");

        demo.set_scene(Scene::Align);
        assert_eq!(demo.knobs(Lang::Zh).len(), 2);
    }

    /// Every button fits the bar, names itself in both languages, and — the
    /// part that matters — actually moves a live one. A greyed button is
    /// allowed to do nothing; a bright one that does nothing is the failure
    /// this whole bar replaced.
    #[test]
    fn every_knob_fits_the_bar_and_moves() {
        for scene in Scene::ALL {
            let mut demo = Demo::new(&Options {
                scene: Some(format!("{scene:?}").to_ascii_lowercase()),
                ..Default::default()
            });
            let knobs = demo.knobs(Lang::Zh);
            assert!(
                knobs.len() <= crate::knobs::MAX,
                "{scene:?} declares {} knobs",
                knobs.len()
            );
            for (index, knob) in knobs.iter().enumerate() {
                assert!(!knob.label.zh().is_empty() && !knob.label.en().is_empty());
                assert!(
                    !knob.value.is_empty(),
                    "{scene:?} knob {index} has no value"
                );
                if !knob.live {
                    continue;
                }
                // A step button moves on a press, a range dial on a drag; both
                // have to move something, or the bar is offering a dead knob.
                if knob.fill.is_some() {
                    demo.slide(index, 1.0);
                } else {
                    demo.turn(index);
                }
                let after = demo.knobs(Lang::Zh);
                assert_ne!(
                    after[index].value, knob.value,
                    "{scene:?} knob {index} did nothing"
                );
            }
        }
    }

    /// The bar is the only way to change a dial now, so both languages have to
    /// come out of it whole: an empty label would leave an unlabelled button.
    /// The label may be the same word twice — `k` is `k`.
    #[test]
    fn the_knobs_are_written_in_both_languages() {
        for scene in Scene::ALL {
            let demo = Demo::new(&Options {
                scene: Some(format!("{scene:?}").to_ascii_lowercase()),
                ..Default::default()
            });
            let zh = demo.knobs(Lang::Zh);
            let en = demo.knobs(Lang::En);
            assert_eq!(zh.len(), en.len(), "{scene:?}");
            for (zh, en) in zh.iter().zip(&en) {
                assert!(!zh.label.zh().is_empty() && !zh.label.en().is_empty());
                assert!(!en.value.is_empty(), "{scene:?} value missing in English");
                assert!(!zh.value.is_empty(), "{scene:?} value missing in Chinese");
            }
        }
    }
}

#[cfg(test)]
mod registry_tests {
    use super::*;

    /// The view asks for `spectrum::State` by type, and this is the one place a
    /// type is not unique: the two spectrum screens are two boxes of it. Both
    /// are built from the same command line, so a dial set through the bar has
    /// to reach the box the view is handed — otherwise the plot freezes at the
    /// opening run while the panel reports the new one.
    #[test]
    fn the_view_finds_the_state_the_bar_edits() {
        for scene in [Scene::Microbe, Scene::Spectrum] {
            let demo = Demo::new(&Options {
                scene: Some(format!("{scene:?}").to_ascii_lowercase()),
                param: vec![("depth".to_owned(), 45.0)],
                ..Default::default()
            });
            let seen = demo
                .driver::<spectrum::State>()
                .expect("the spectrum driver is in the registry")
                .stats(0, Lang::Zh);
            // The panel reads the open scene; the view reads by type. Both
            // numbers have to be the 45-fold run, or the plot is frozen at the
            // opening depth while the panel reports the new one.
            assert_eq!(seen, demo.current().stats(0, Lang::Zh), "{scene:?}");
            assert!(seen[3].ends_with("44"), "{scene:?}: {seen:?}");
        }
    }
}

#[cfg(test)]
mod handout_tests {
    use super::*;

    /// A handout is prose, not a form: two to four paragraphs depending on the
    /// scene, none a stub, none an essay, and no paragraph lent to two scenes.
    #[test]
    fn handouts_vary_in_length_with_the_scene() {
        let mut shortest = usize::MAX;
        let mut longest = 0;
        for lang in [Lang::Zh, Lang::En] {
            let mut seen = Vec::new();
            for scene in Scene::ALL {
                let paragraphs = scene.handout();
                assert!(
                    (2..=4).contains(&paragraphs.len()),
                    "{scene:?} has {} paragraphs",
                    paragraphs.len()
                );
                shortest = shortest.min(paragraphs.len());
                longest = longest.max(paragraphs.len());
                for phrase in paragraphs {
                    assert!(!seen.contains(&phrase), "{scene:?} repeats {phrase:?}");
                    seen.push(phrase);
                    let text = phrase.get(lang);
                    let chars = text.chars().count();
                    assert!(chars > 20, "{scene:?} is a stub: {text}");
                    // One idea per paragraph. 100 characters is about one
                    // complete textbook sentence with its recurrence — at 80
                    // the Chinese was arriving with the verb dropped, which
                    // reads as a slide caption rather than prose (2026-12-05).
                    let limit = match lang {
                        Lang::Zh => 100,
                        Lang::En => 300,
                    };
                    assert!(
                        chars <= limit,
                        "{scene:?} runs {chars} characters, over {limit}: {text}"
                    );
                }
            }
        }
        // Dropping the fixed four sections only helps if the simple screens
        // stay short. If every scene ends up the same length again, this fails.
        assert_eq!(
            (shortest, longest),
            (2, 4),
            "handouts run {shortest}..{longest} paragraphs"
        );
    }

    #[test]
    fn every_scene_answers_its_own_example_list() {
        for scene in Scene::ALL {
            let demo = Demo::new(&Options {
                scene: Some(format!("{scene:?}").to_ascii_lowercase()),
                ..Default::default()
            });
            assert_eq!(demo.scene(), scene);
            // One state is allowed — the spectrum is a still picture — but the
            // two numbers have to agree about it, or the bar would show a
            // transport over a scene that has nothing to play.
            assert_eq!(
                demo.replayable(),
                demo.timeline_len() > 1,
                "{scene:?} disagrees with itself"
            );
        }
    }

    /// The box a scene sits in has to report that scene.
    ///
    /// Two screens share one state type, and a state that decides which screen
    /// it is from the startup flag draws the other one's data under this
    /// title when the drawer opens it.
    #[test]
    fn every_scene_draws_its_own_state() {
        let mut demo = Demo::new(&Options::default());
        for scene in Scene::ALL {
            demo.set_scene(scene);
            assert_eq!(
                demo.current().scene(),
                scene,
                "{scene:?} is drawn by another screen's state"
            );
        }
    }

    /// A newcomer needs the question before the motion. The screens that replay
    /// an operation open by asking it; the tree names the merge in its own
    /// header, so it is exempt.
    #[test]
    fn scenes_that_replay_ask_their_question_first() {
        for scene in [
            Scene::Change,
            Scene::Tour,
            Scene::Dp,
            Scene::Edit,
            Scene::Align,
            Scene::DotPlot,
            Scene::Msa,
            Scene::Poa,
            Scene::Rna,
            Scene::Sbh,
            Scene::Magic,
            Scene::Motif,
            Scene::Taxonomy,
            Scene::Wave,
            Scene::Phred,
        ] {
            let demo = Demo::new(&Options {
                scene: Some(format!("{scene:?}").to_ascii_lowercase()),
                ..Default::default()
            });
            assert_eq!(demo.scene(), scene);
            assert!(
                demo.replayable(),
                "{scene:?} is a still screen: it has a line to say, not a question to ask"
            );
            let zh = demo.narration(0, Lang::Zh);
            let en = demo.narration(0, Lang::En);
            assert!(zh.contains('？'), "{scene:?} opens without asking: {zh}");
            assert!(en.contains('?'), "{scene:?} opens without asking: {en}");
        }
    }

    /// The other half of that rule: a still screen has no "before", so its one
    /// frame must already be the answer, and the line must not move.
    #[test]
    fn still_screens_state_their_answer_on_the_only_frame() {
        for scene in [
            Scene::Spectrum,
            Scene::Microbe,
            Scene::Codon,
            Scene::Frames,
            Scene::Kmer,
            Scene::Matrix,
        ] {
            let demo = Demo::new(&Options {
                scene: Some(format!("{scene:?}").to_ascii_lowercase()),
                ..Default::default()
            });
            assert_eq!(demo.scene(), scene);
            assert_eq!(demo.timeline_len(), 1, "{scene:?} kept a clock");
            assert!(!demo.replayable(), "{scene:?} still offers to play");
            for lang in [Lang::Zh, Lang::En] {
                let line = demo.narration(0, lang);
                assert!(!line.trim().is_empty(), "{scene:?} says nothing");
                assert!(
                    !line.contains('？') && !line.contains('?'),
                    "{scene:?} asks a question with no answer to follow: {line}"
                );
                assert_eq!(
                    demo.narration(7, lang),
                    line,
                    "{scene:?} had something to reveal after all"
                );
                assert_eq!(demo.stats(7, lang), demo.stats(0, lang));
            }
        }
    }
}
