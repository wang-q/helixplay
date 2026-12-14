//! One module per scene.
//!
//! A scene is one file. Everything that only that scene needs lives there: its
//! example data, the parameters it lets the reader flip, the live statistics,
//! the narration, the handout, and the values its figure is drawn from. What it
//! does not write out is the walk they all share — one example in, one run, one
//! geometry, one picture per tick — which is [`crate::scene_story::Story`];
//! [`crate::scene_story::Model`] is what a scene says about itself to get that.
//!
//! This module holds only what every scene shares: the gallery's [`Meta`], the
//! [`Screen`] contract the host drives, the [`Opening`] a run is started from,
//! and the [`Catalog`] that owns one screen per scene.

pub use crate::scene_phase::Phase;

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
pub mod taxonomy;
pub mod tour;
pub mod tree;
pub mod wave;

use std::any::Any;

use helixlang::{Figure, P};

use crate::layout::Template;
use crate::loc::{Lang, Phrase};

/// Gallery section.
///
/// The heading a section prints is the host's word for it, not this crate's:
/// the section is content, its translation is the shell's.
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

/// What every scene publishes about itself: the gallery needs this without
/// building the scene, so it is plain data rather than a method on [`Screen`].
pub struct Meta {
    /// The scene's id: its directory under `assets/scenes/`, and the word the
    /// command line and the gallery know it by.
    pub id: &'static str,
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
    pub template: Template,
    /// `--scene` spellings, lowercase.
    ///
    /// Empty when the scene's words are files: then the spellings are the line
    /// this screen keeps in `assets/scenes/aliases.txt`, and [`Meta::matches`]
    /// reads them there. A screen of files has nothing left to spell in Rust.
    pub aliases: &'static [&'static str],
    /// Handout paragraphs in reading order.
    ///
    /// Empty when the scene's copy lives in `assets/scenes/`; then the
    /// paragraphs are the `handout.N` keys there, and [`Meta::handout`] is the
    /// one to call — it knows which.
    pub handout: &'static [Phrase],
}

impl Meta {
    /// The metadata of a scene whose words are files.
    ///
    /// Name, subtitle and tagline are the copy file's `name`, `subtitle` and
    /// `tagline`, and the handout is `handout.1`.. there — read by
    /// [`Meta::handout`]. A scene that has moved its copy out therefore declares
    /// one line instead of writing the same four fields every time, and the
    /// three keys become a condition the build can see.
    ///
    /// The `--scene` spellings are the directory's line in
    /// `assets/scenes/aliases.txt`, so they are not a field here either: a
    /// screen of files keeps no words at all.
    pub const fn of(dir: &'static str, category: Category, template: Template) -> Self {
        Self {
            id: dir,
            name: Phrase::asset(dir, "name"),
            subtitle: Phrase::asset(dir, "subtitle"),
            tagline: Phrase::asset(dir, "tagline"),
            category,
            template,
            aliases: &[],
            handout: &[],
        }
    }

    /// True when `value` names this scene on the command line.
    ///
    /// Two places to look, and exactly one of them answers for a given scene:
    /// the field, for a screen still written in Rust; the alias table, for a
    /// screen whose directory names it. Both are lowercase, and the command
    /// line folds the value before asking.
    pub fn matches(&self, value: &str) -> bool {
        self.aliases.contains(&value) || crate::copy::answers_to(self.id, value)
    }

    /// The scene's one-word name: its directory.
    ///
    /// This is the word a file name is built from (`change-03.svg`) and a
    /// warning names the screen with.
    pub fn slug(&self) -> &'static str {
        self.id
    }

    /// Handout paragraphs in reading order.
    ///
    /// A scene whose copy has moved to `assets/scenes/` reads them from its
    /// files (`copy::handout`); every other scene keeps them in this table. The
    /// paragraph count is therefore the text's, not a constant here: adding
    /// `handout.5` to a copy file lengthens the card without touching Rust.
    pub fn handout(&self) -> Vec<Phrase> {
        crate::copy::handout(self.id).unwrap_or_else(|| self.handout.to_vec())
    }
}

/// Every scene's metadata, in gallery order. A new screen is one row here and
/// one box in [`Catalog::new`].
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

/// The screen the viewer opens on when nothing is asked for.
///
/// Coin change: one row of amounts, no grid, no prefix trick. Opening on the
/// hardest table would ask a newcomer to read a 21×20 matrix before knowing
/// what a cell means.
pub const ENTRY: &str = "change";

/// Position of the scene `value` names, as a `--scene` spelling or a directory.
///
/// The value is folded to lowercase before it is asked, because a spelling is a
/// word rather than a program name.
pub fn scene_index(value: Option<&str>) -> Option<usize> {
    let value = value?.to_ascii_lowercase();
    META.iter().position(|meta| meta.matches(&value))
}

/// Metadata of the scene `id` names, by directory.
pub fn meta_of(id: &str) -> &'static Meta {
    META.iter()
        .find(|meta| meta.id == id)
        .unwrap_or_else(|| panic!("no scene is called `{id}`"))
}

/// What a run is started from: the command line, in the content's own terms.
///
/// The host parses `argv` into its own options and copies the four fields here;
/// this crate never sees a parser. A field is an id or a number the screen
/// knows how to read — never a path, a window or a flag.
#[derive(Clone, Debug, Default)]
pub struct Opening {
    /// Scene id or `--scene` spelling; `None` keeps [`ENTRY`].
    pub scene: Option<String>,
    /// `--example`: a specimen id some screen owns.
    pub example: Option<String>,
    /// `--turn`: bar buttons pressed before the first frame, one per entry.
    pub turn: Vec<usize>,
    /// `--param`: named range dials, applied after the buttons.
    pub param: Vec<(String, f64)>,
    /// `--mode`: the alignment recurrence or another screen's named reading.
    pub mode: Option<String>,
    /// `--view`: which shape a screen draws (assembly graph, for one).
    pub view: Option<String>,
    /// `--figure`: which drawing the card carries.
    pub figure: Option<String>,
    /// `--distance`: which distance model a tree screen reads.
    pub distance: Option<String>,
    /// `--linkage`: which merge rule a tree screen follows.
    pub linkage: Option<String>,
    /// `--k`: the window length, in bases.
    pub k: Option<usize>,
}

/// One button a scene puts in the transport bar.
///
/// The scene names the button and says where the dial stands now; the bar only
/// lays the buttons out and forwards the click. Keeping the label and the action
/// in the same scene file is the point: a parameter that can be changed but not
/// seen was the reason the old per-scene keys existed.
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
/// Implemented once, generically, by [`crate::scene_story::Story`]; the host
/// holds the boxes behind this trait, so it never learns a screen's state type.
/// A screen's picture is a [`Figure`], not an entity: the back end inks it.
pub trait Screen: Send + Sync {
    /// Which scene this is: its directory under `assets/scenes/`.
    fn scene(&self) -> &'static str;

    /// Number of replayable states.
    ///
    /// One state means a still picture: a chart the reader studies and adjusts
    /// rather than a process they watch. Nothing about the scene is hidden
    /// behind the cursor in that case, and [`Screen::replayable`] says so.
    fn timeline_len(&self) -> usize;

    /// Whether there is anything to play.
    ///
    /// Derived from the timeline rather than declared beside it, so the two can
    /// never disagree. A still scene reports one state; the transport bar then
    /// drops the step counter, the progress bar and the speed, keeping only the
    /// scene's own dials.
    fn replayable(&self) -> bool {
        self.timeline_len() > 1
    }

    /// Steps per second this scene opens at.
    ///
    /// A state costs a different amount of reading on different screens, so the
    /// rate is the screen's. Must be a notch from [`crate::SPEEDS`], otherwise
    /// the first arrow key press jumps.
    fn speed(&self) -> f32 {
        crate::DEFAULT_SPEED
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
    /// line drops `E` — pressing it would do nothing.
    fn example_count(&self) -> usize {
        1
    }

    /// Which example is open, zero-based.
    fn example_index(&self) -> usize {
        0
    }

    /// Bumped whenever the drawing must be rebuilt.
    fn revision(&self) -> u64;

    /// Moves to the next example of this scene.
    fn next_example(&mut self);

    /// Buttons this scene puts in the transport bar, in order.
    fn knobs(&self, _lang: Lang) -> Vec<Knob> {
        Vec::new()
    }

    /// Presses the knob at `index`. The caller rewinds the replay afterwards,
    /// so a scene only changes its state and rebuilds.
    fn turn(&mut self, _index: usize) {}

    /// Drags the range dial at `index` to `amount` (0 left, 1 right). The caller
    /// does *not* rewind: a dial is read on a finished picture.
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

    /// Lays the plan out for `window` before the timeline is compiled.
    fn prepare(&mut self, window: P);

    /// One tick's whole picture, as the host will ink it.
    fn figure(&mut self, tick: usize, lang: Lang) -> Figure;

    /// Handles a click at `point` (world units); true when the scene used it.
    fn click(&mut self, _point: P) -> bool {
        false
    }

    /// Downcast hook for the systems that own a scene's private widgets.
    fn as_any(&self) -> &dyn Any;
}

/// The open scene and the screens behind it.
pub struct Catalog {
    index: usize,
    screens: [Box<dyn Screen>; 51],
    /// Example id from the command line that matched nothing.
    pub unknown_example: Option<String>,
    /// `--param` name no scene took, reported once at startup.
    pub unknown_param: Option<String>,
}

impl Catalog {
    /// Resolves the command line into concrete screens.
    pub fn new(options: &Opening) -> Self {
        let index = scene_index(options.scene.as_deref()).unwrap_or_else(|| {
            scene_index(Some(ENTRY)).expect("the entry scene is in META")
        });
        let mut catalog = Self {
            index,
            screens: [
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
                Box::new(microbe::State::new(options)),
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
        if let Some(id) = options.example.as_deref() {
            match catalog
                .screens
                .iter_mut()
                .position(|screen| screen.select_example(id))
            {
                Some(found) => {
                    if options.scene.is_none() {
                        catalog.index = found;
                    }
                }
                None => catalog.unknown_example = Some(id.to_owned()),
            }
        }
        // `--turn` goes through the same door as the click, so a scripted state
        // cannot drift from the one the bar produces. It runs last: "opened on
        // this example, then pressed twice".
        for slot in &options.turn {
            catalog.turn(*slot);
        }
        // Range dials cannot be stated as "press it n times", so they get a
        // name. Same door as the drag: a scripted state is a state the bar can
        // reach, and one it cannot is reported rather than ignored.
        for (name, value) in &options.param {
            if !catalog.set_param(name, *value) && catalog.unknown_param.is_none() {
                catalog.unknown_param = Some(name.clone());
            }
        }
        catalog
    }

    /// The open scene's id.
    pub fn scene(&self) -> &'static str {
        META[self.index].id
    }

    /// Position of the open scene in [`META`].
    pub fn index(&self) -> usize {
        self.index
    }

    /// Metadata of the open scene.
    pub fn meta(&self) -> &'static Meta {
        META[self.index]
    }

    /// The open scene's screen.
    pub fn current(&self) -> &dyn Screen {
        self.screens[self.index].as_ref()
    }

    /// The open scene's screen, for the keys that change it.
    pub fn current_mut(&mut self) -> &mut dyn Screen {
        self.screens[self.index].as_mut()
    }

    /// The open scene's screen, or any scene's, asked for by type.
    ///
    /// Each screen owns its own state type, so a type names at most one box.
    pub fn driver<T: 'static>(&self) -> Option<&T> {
        self.screens
            .iter()
            .find_map(|screen| screen.as_any().downcast_ref::<T>())
    }

    /// Switches scene by position in [`META`], keeping every run as it is.
    pub fn set_index(&mut self, index: usize) {
        self.index = index;
    }

    /// Switches scene by id, keeping every run as it is.
    pub fn set_scene(&mut self, id: &str) {
        self.index =
            scene_index(Some(id)).unwrap_or_else(|| panic!("no scene is called `{id}`"));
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
    ///
    /// Two lines, not one: what this screen is, then which data it shows. The
    /// counter rides on the specimen line rather than on the hint line, because
    /// it is a fact about the data, not about the keyboard; it prints nothing
    /// when there is only one (`1/1` says "no choice here").
    pub fn subtitle(&self, lang: Lang) -> String {
        let head = self.meta().subtitle.get(lang);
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

    /// Handout paragraphs of the open scene, in reading order.
    pub fn handout(&self) -> Vec<Phrase> {
        self.meta().handout()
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

    /// Lays the open scene's plan out for a window.
    pub fn prepare(&mut self, window: P) {
        self.current_mut().prepare(window);
    }

    /// One tick of the open scene's picture.
    pub fn figure(&mut self, tick: usize, lang: Lang) -> Figure {
        self.current_mut().figure(tick, lang)
    }

    /// Lets the open scene handle a click.
    pub fn click(&mut self, point: P) -> bool {
        self.current_mut().click(point)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every scene is one module and one row, and the row names the module it
    /// describes: the table does not keep a second list of screens.
    #[test]
    fn every_module_has_one_row_in_the_gallery() {
        let source = include_str!("mod.rs");
        let modules: Vec<&str> = source
            .lines()
            .filter_map(|line| line.strip_prefix("pub mod "))
            .map(|line| line.trim_end_matches(';').trim())
            .collect();
        assert_eq!(modules.len(), META.len(), "a module has no gallery row");
        for module in &modules {
            let rows = META.iter().filter(|meta| meta.id == *module).count();
            assert_eq!(rows, 1, "`{module}` has {rows} gallery rows");
        }
    }

    /// A scene id is unique: two rows sharing one would make `--scene` a choice.
    #[test]
    fn every_scene_id_is_unique() {
        for (index, meta) in META.iter().enumerate() {
            for other in &META[index + 1..] {
                assert_ne!(meta.id, other.id, "two scenes are called `{}`", meta.id);
            }
        }
    }

    /// A scene opens on a notch of the speed ladder, and the exceptions are the
    /// ones the screens asked for: a grid is swept faster than it is read, a
    /// tree that rearranges itself gets half speed.
    #[test]
    fn scenes_open_at_their_own_tempo() {
        let mut catalog = Catalog::new(&Opening::default());
        let mut tempo = |id: &str| {
            catalog.set_scene(id);
            catalog.speed()
        };
        assert_eq!(tempo("change"), 1.0);
        assert_eq!(tempo("taxonomy"), 1.0);
        assert_eq!(tempo("dp"), 2.0);
        assert_eq!(tempo("poa"), 4.0);
        assert_eq!(tempo("tree"), 0.5);
        assert_eq!(tempo("magic"), 0.5);
    }

    /// A rate between two notches would be looked up, missed, and jumped from on
    /// the first arrow key press — the reader would see the speed change twice.
    #[test]
    fn every_scene_opens_on_a_speed_notch() {
        let mut catalog = Catalog::new(&Opening::default());
        for meta in META {
            catalog.set_scene(meta.id);
            let speed = catalog.speed();
            assert!(
                crate::SPEEDS.contains(&speed),
                "{} opens at {speed}, which is not a notch",
                meta.id
            );
        }
    }

    #[test]
    fn every_template_has_a_scene_on_it() {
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
        // One picture with nothing beside it is the shape most screens have; if
        // it empties out, a template that means the same thing crept in.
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
            // A screen of code spells its `--scene` names next to its `Meta`; a
            // screen of files spells them in `assets/scenes/aliases.txt`, which
            // `copy` checks line by line. One of the two, never neither.
            assert!(!meta.aliases.is_empty() || meta.handout.is_empty());
            assert!(!meta.handout().is_empty(), "{} has no handout", meta.id);
        }
    }

    #[test]
    fn an_example_id_opens_the_scene_that_owns_it() {
        let opens = |example: &str| {
            Catalog::new(&Opening {
                example: Some(example.to_owned()),
                ..Default::default()
            })
            .scene()
        };
        assert_eq!(opens("apes"), "tree");
        assert_eq!(opens("dp-lecture"), "dp");
        assert_eq!(opens("edit-words"), "edit");
        assert_eq!(opens("change-greedy"), "change");
        assert_eq!(opens("tour-lecture"), "tour");
        assert_eq!(opens("sbh-two"), "sbh");
        assert_eq!(opens("frames-flip"), "frames");
    }

    #[test]
    fn an_unknown_example_is_reported_not_fatal() {
        let catalog = Catalog::new(&Opening {
            example: Some("nope".to_owned()),
            ..Default::default()
        });
        assert_eq!(catalog.unknown_example.as_deref(), Some("nope"));
        assert_eq!(catalog.scene(), ENTRY);
    }

    /// `--turn` and the click share the door, so a scripted state cannot drift
    /// from the one the bar shows.
    #[test]
    fn the_turn_flag_presses_the_same_button_the_bar_does() {
        let base = Catalog::new(&Opening {
            scene: Some("align".to_owned()),
            ..Default::default()
        });
        let scripted = Catalog::new(&Opening {
            scene: Some("align".to_owned()),
            turn: vec![1],
            ..Default::default()
        });
        let mut clicked = Catalog::new(&Opening {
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
        let mut clicked = Catalog::new(&Opening {
            scene: Some("align".to_owned()),
            ..Default::default()
        });
        clicked.turn(1);
        clicked.turn(1);
        let scripted = Catalog::new(&Opening {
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
        let two = Catalog::new(&Opening {
            scene: Some("cluster".to_owned()),
            turn: vec![0],
            ..Default::default()
        });
        assert_eq!(two.knobs(Lang::Zh)[0].value, "2");
        let four = Catalog::new(&Opening {
            scene: Some("cluster".to_owned()),
            turn: vec![0, 0],
            ..Default::default()
        });
        assert_eq!(four.knobs(Lang::Zh)[0].value, "4");
    }

    #[test]
    fn the_energy_goal_is_one_press_not_a_flag() {
        let energy = Catalog::new(&Opening {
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
        let sections: Vec<Category> = META.iter().map(|meta| meta.category).collect();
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
        assert_eq!(scene_index(Some("sw")), scene_index(Some("align")));
        assert_eq!(scene_index(Some("coins")), scene_index(Some("change")));
        assert_eq!(scene_index(Some("nope")), None);
    }

    /// Only the alignment scene prices gaps, so only it shows a second button.
    /// Before the bar existed this was a key that every screen answered and
    /// sixteen of them ignored.
    #[test]
    fn only_the_alignment_scene_offers_the_gap_prices() {
        let mut catalog = Catalog::new(&Opening {
            scene: Some("change".to_owned()),
            ..Default::default()
        });
        assert!(catalog.knobs(Lang::Zh).is_empty());
        catalog.turn(1);
        assert!(catalog.knobs(Lang::Zh).is_empty(), "nothing to press");

        catalog.set_scene("align");
        assert_eq!(catalog.knobs(Lang::Zh).len(), 2);
    }

    /// Every button fits the bar, names itself in both languages, and — the
    /// part that matters — actually moves a live one. A greyed button is
    /// allowed to do nothing; a bright one that does nothing is the failure
    /// this whole bar replaced.
    #[test]
    fn every_knob_fits_the_bar_and_moves() {
        for meta in META {
            let mut catalog = Catalog::new(&Opening {
                scene: Some(meta.id.to_owned()),
                ..Default::default()
            });
            let knobs = catalog.knobs(Lang::Zh);
            assert!(
                knobs.len() <= crate::KNOBS_MAX,
                "{} declares {} knobs",
                meta.id,
                knobs.len()
            );
            for (index, knob) in knobs.iter().enumerate() {
                assert!(!knob.label.zh().is_empty() && !knob.label.en().is_empty());
                assert!(
                    !knob.value.is_empty(),
                    "{} knob {index} has no value",
                    meta.id
                );
                if !knob.live {
                    continue;
                }
                // A step button moves on a press, a range dial on a drag; both
                // have to move something, or the bar is offering a dead knob.
                if knob.fill.is_some() {
                    catalog.slide(index, 1.0);
                } else {
                    catalog.turn(index);
                }
                let after = catalog.knobs(Lang::Zh);
                assert_ne!(
                    after[index].value, knob.value,
                    "{} knob {index} did nothing",
                    meta.id
                );
            }
        }
    }

    /// The bar is the only way to change a dial now, so both languages have to
    /// come out of it whole: an empty label would leave an unlabelled button.
    /// The label may be the same word twice — `k` is `k`.
    #[test]
    fn the_knobs_are_written_in_both_languages() {
        for meta in META {
            let catalog = Catalog::new(&Opening {
                scene: Some(meta.id.to_owned()),
                ..Default::default()
            });
            let zh = catalog.knobs(Lang::Zh);
            let en = catalog.knobs(Lang::En);
            assert_eq!(zh.len(), en.len(), "{}", meta.id);
            for (zh, en) in zh.iter().zip(&en) {
                assert!(!zh.label.zh().is_empty() && !zh.label.en().is_empty());
                assert!(!en.value.is_empty(), "{} value missing in English", meta.id);
                assert!(!zh.value.is_empty(), "{} value missing in Chinese", meta.id);
            }
        }
    }

    /// A dial set through the bar must reach the state the view reads: the
    /// panel and the plot have to report the same run, not one at the opening
    /// depth and one at the dragged one. Each spectrum screen owns its own
    /// state type, so a type names exactly one box.
    #[test]
    fn the_view_finds_the_state_the_bar_edits() {
        fn check<T: Screen + 'static>(id: &str) {
            let catalog = Catalog::new(&Opening {
                scene: Some(id.to_owned()),
                param: vec![("depth".to_owned(), 45.0)],
                ..Default::default()
            });
            let seen = catalog
                .driver::<T>()
                .expect("the scene's screen is in the registry")
                .stats(0, Lang::Zh);
            assert_eq!(seen, catalog.current().stats(0, Lang::Zh), "{id}");
            assert!(seen[3].ends_with("44"), "{id}: {seen:?}");
        }
        check::<microbe::State>("microbe");
        check::<spectrum::State>("spectrum");
    }

    /// A handout is prose, not a form: two to four paragraphs depending on the
    /// scene, none a stub, none an essay, and no paragraph lent to two scenes.
    #[test]
    fn handouts_vary_in_length_with_the_scene() {
        let mut shortest = usize::MAX;
        let mut longest = 0;
        for lang in [Lang::Zh, Lang::En] {
            let mut seen = Vec::new();
            for meta in META {
                let paragraphs = meta.handout();
                assert!(
                    (2..=4).contains(&paragraphs.len()),
                    "{} has {} paragraphs",
                    meta.id,
                    paragraphs.len()
                );
                shortest = shortest.min(paragraphs.len());
                longest = longest.max(paragraphs.len());
                for phrase in paragraphs {
                    assert!(!seen.contains(&phrase), "{} repeats {phrase:?}", meta.id);
                    seen.push(phrase);
                    let text = phrase.get(lang);
                    let chars = text.chars().count();
                    assert!(chars > 20, "{} is a stub: {text}", meta.id);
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
                        "{} runs {chars} characters, over {limit}: {text}",
                        meta.id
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
        for meta in META {
            let catalog = Catalog::new(&Opening {
                scene: Some(meta.id.to_owned()),
                ..Default::default()
            });
            assert_eq!(catalog.scene(), meta.id);
            // One state is allowed — the spectrum is a still picture — but the
            // two numbers have to agree about it, or the bar would show a
            // transport over a scene that has nothing to play.
            assert_eq!(
                catalog.replayable(),
                catalog.timeline_len() > 1,
                "{} disagrees with itself",
                meta.id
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
        let mut catalog = Catalog::new(&Opening::default());
        for meta in META {
            catalog.set_scene(meta.id);
            assert_eq!(
                catalog.current().scene(),
                meta.id,
                "{} is drawn by another screen's state",
                meta.id
            );
        }
    }

    /// A newcomer needs the question before the motion. The screens that replay
    /// an operation open by asking it; the tree names the merge in its own
    /// header, so it is exempt.
    #[test]
    fn scenes_that_replay_ask_their_question_first() {
        for id in [
            "change", "tour", "dp", "edit", "align", "dotplot", "msa", "poa", "rna",
            "sbh", "magic", "motif", "taxonomy", "wave", "phred",
        ] {
            let catalog = Catalog::new(&Opening {
                scene: Some(id.to_owned()),
                ..Default::default()
            });
            assert_eq!(catalog.scene(), id);
            assert!(
                catalog.replayable(),
                "{id} is a still screen: it has a line to say, not a question to ask"
            );
            let zh = catalog.narration(0, Lang::Zh);
            let en = catalog.narration(0, Lang::En);
            assert!(zh.contains('？'), "{id} opens without asking: {zh}");
            assert!(en.contains('?'), "{id} opens without asking: {en}");
        }
    }

    /// The other half of that rule: a still screen has no "before", so its one
    /// frame must already be the answer, and the line must not move.
    #[test]
    fn still_screens_state_their_answer_on_the_only_frame() {
        for id in ["spectrum", "microbe", "codon", "frames", "kmer", "matrix"] {
            let catalog = Catalog::new(&Opening {
                scene: Some(id.to_owned()),
                ..Default::default()
            });
            assert_eq!(catalog.scene(), id);
            assert_eq!(catalog.timeline_len(), 1, "{id} kept a clock");
            assert!(!catalog.replayable(), "{id} still offers to play");
            for lang in [Lang::Zh, Lang::En] {
                let line = catalog.narration(0, lang);
                assert!(!line.trim().is_empty(), "{id} says nothing");
                assert!(
                    !line.contains('？') && !line.contains('?'),
                    "{id} asks a question with no answer to follow: {line}"
                );
                assert_eq!(
                    catalog.narration(7, lang),
                    line,
                    "{id} had something to reveal after all"
                );
                assert_eq!(catalog.stats(7, lang), catalog.stats(0, lang));
            }
        }
    }
}
