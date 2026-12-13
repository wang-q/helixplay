//! The part every scene that walks one specimen repeats.
//!
//! Most screens open the same way: one example in, one run computed, a geometry
//! for the window it is drawn in, and the same dozen answers for the viewer.
//! Those dozen answers were written out by hand in every scene file — about a
//! hundred and ninety lines each, the same lines with the module name changed.
//! At fifty scenes that is the largest single block of duplicated code in the
//! app, and it sits at the top of every file, in front of the screen's own
//! content: a reader had to wade through it before learning what the screen
//! even shows.
//!
//! So the walk is written once. [`Model`] is what one scene still supplies —
//! its examples, its run, its geometry, what it says on each tick, and how it
//! paints. [`Story`] holds that model and answers the viewer: the scene id, the
//! timeline, the phases, the statistics, the narration, the example cycling and
//! the rebuild. A scene that fits is a `Model` impl plus its own drawing; a
//! scene that keeps extra state (knobs, a cursor of its own, a search stack)
//! keeps writing its own [`Driver`], and can still put a `Story` inside.
//!
//! **A screen whose drawing is a file paints itself.** Once a scene's picture is
//! `assets/scenes/<dir>/figure.hxs` — every mark and every word placed by the
//! file, only the numbers per tick arriving from Rust — there is nothing left
//! for the scene to build: [`Model::FIGURE`] names the file and the marker that
//! owns its entities, [`Model::vars`] hands over one tick's values, and the
//! default [`Model::paint`] compiles the timeline and mounts it. That default is
//! the whole renderer for such a screen, and the scene no longer contains a
//! line of drawing code (`fst` is the first).
//!
//! **The same holds for a screen whose words are files** (2026-12-06). Once the
//! copy is `assets/scenes/<dir>/copy.*.txt`, the shell reads it too: the page's
//! slots, the panels the file names (`panels: card | ledger`), the whole table
//! the figure looks headings up in (`$copy:…`), this tick's line of the script
//! (`$say:…`), the statistics panel, and — through `stage.phase` — the phase the
//! counter shows. A screen declares [`Model::ASSETS`] and nothing else about its
//! wording. What is left is the one thing no file can know: what a tick's run
//! came to ([`Model::facts`]). [`crate::scene_script`] is the reader.
//!
//! This is not the scene registry learning the scenes' content: `Model` has no
//! knowledge of any particular screen, and the generic `Driver` impl below is
//! still just forwarding. What moved is the *shape* they all share.

use bevy::prelude::*;
use helixlang::{Figure, Var, Vars};

use crate::cli::Options;
use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene_figure;
use crate::scene_reel::{self, Still};

use crate::scene::{BuildCtx, Driver, Knob, Phase, Scene, ViewMarker};
use crate::scene_specimen::Specimen;

/// What a screen's text pool does from tick to tick.
///
/// The reel finds a label by position, so a pool that changes length between
/// ticks silently shifts every label after the change onto the wrong mark. A
/// list that has not arrived yet is shorter *on purpose* (`LESSONS.md` §190),
/// so this cannot be one rule for every screen: the screen says which kind it
/// has, and the shell checks that ([`crate::figure_check::audit`]).
// The shell's checks live under `cfg(test)`, so a release build never reads
// this; the screen's declaration is still here, beside the rest of its shape.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pool {
    /// The list grows and shrinks with the walk; its length is the design.
    Grows,
    /// Every still of one specimen carries the same number of runs.
    Same,
    /// Every still carries exactly this many runs.
    Pinned(usize),
}

/// What one scene has to say for itself.
///
/// Everything here is the screen's own: which specimens it offers, how a run is
/// computed, where the pieces sit in the frame, what the panel and the narration
/// read at a tick, and how the picture is built. Nothing here is shared state.
pub trait Model: Sized + 'static {
    /// The run this screen replays.
    type Trace: Send + Sync + 'static;
    /// One specimen of this screen.
    ///
    /// A specimen says what it is called ([`Specimen`]); what this screen does
    /// with it — the run, the board, the sentences — is below.
    type Example: Specimen;
    /// Where the pieces sit for one window: a board, a table, a layout.
    type Plan: Send + Sync + 'static;

    /// Which scene this is, as the gallery and the URL know it.
    const SCENE: Scene;

    /// The template its page is set on.
    ///
    /// Read off the gallery entry ([`crate::scene::Meta::template`]) rather
    /// than declared a second time under the same name: a screen says its
    /// composition once, in its `META`, and a screen whose page changes changes
    /// that one line.
    fn template() -> Template {
        Self::SCENE.meta().template
    }

    /// The figure file this screen draws from, if its drawing is a file.
    ///
    /// `Some((目录, 标记))` means every mark on this screen comes from
    /// `assets/scenes/<目录>/figure.hxs`, compiled once per tick against
    /// [`Model::vars`]. A screen that still spawns its own shapes leaves this
    /// `None` and writes [`Model::paint`] itself.
    const FIGURE: Option<(&'static str, ViewMarker)> = None;

    /// Every specimen this screen offers, in presentation order.
    ///
    /// The default is the specimen type's own list, which is the order its
    /// module declares. A screen that offers a subset, or a different order,
    /// says so; nothing else about the list is the screen's.
    fn examples() -> &'static [Self::Example] {
        <Self::Example as Specimen>::all()
    }

    /// The `--example` id of one specimen.
    fn id(example: &Self::Example) -> &'static str {
        example.id()
    }

    /// The specimen's name in `lang`, without the scene name.
    fn name(example: &Self::Example, lang: Lang) -> &'static str {
        example.name(lang)
    }

    /// Computes the run for one specimen.
    ///
    /// The reference is `'static` because a run borrows the specimen it walked:
    /// the core keeps `&'static Example` inside its `Trace`, so a story that
    /// handed down a shorter one would not compile (and should not — the trace
    /// outlives the tick that built it).
    fn trace(example: &'static Self::Example) -> Self::Trace;

    /// The run for `example`, given the run the screen already had.
    ///
    /// `rebuild` recomputes the run from the specimen whenever the reader steps
    /// to the next one (`E`, `--example`), which is right for a screen whose
    /// knobs are part of the specimen — `spectrum`'s dials start where each
    /// genome says. A knob that is a *reading* rather than a sample is not in the
    /// specimen, and a plain recompute would silently drop it: `align`'s
    /// recurrence and gap prices survive the step here, because the mode the
    /// reader chose is still the mode the next specimen is read in.
    fn retrace(example: &'static Self::Example, _previous: &Self::Trace) -> Self::Trace {
        Self::trace(example)
    }

    /// Places the pieces for `frame`, given the specimen and its run.
    ///
    /// Both are parameters because a screen's geometry usually depends on its
    /// data — how many rows the table has, how wide the widest bar is, how many
    /// columns the block carries — and that dependence is the scene's
    /// arithmetic, not the shell's. Some screens read it off the specimen
    /// (`blosum` counts a block's columns), some off the run (`fst` reads the
    /// locus count the walk found); both are handed down so neither has to be
    /// smuggled through the other.
    ///
    /// A screen whose figure places every mark has no geometry of its own: its
    /// plan is the page, and [`plan_is_the_page!`] writes both this method and
    /// the type for it.
    fn plan(frame: &Frame, example: &Self::Example, trace: &Self::Trace) -> Self::Plan;

    /// Number of replayable states.
    fn timeline_len(trace: &Self::Trace) -> usize;

    /// Steps per second this scene opens at; see [`Driver::speed`].
    ///
    /// A constant, not a method: how fast a screen reads is a property of the
    /// screen, and the player's own speed control overrides it anyway.
    const SPEED: f32 = crate::playback::DEFAULT_SPEED;

    /// The directory this screen's words live in, if every word is a file.
    ///
    /// `Some("fst")` means the screen says nothing itself: its headings, its
    /// sentences, its panels' rows and the stage each tick belongs to are
    /// `assets/scenes/<dir>/copy.*.txt`. The shell then reads the file for it —
    /// the page's slots, the panels the file names, the stage's line, the
    /// statistics panel — and the screen is left with its arithmetic
    /// ([`Model::facts`]) and its lists.
    ///
    /// It is the figure's directory as well: a screen has one, and the file
    /// that holds its words sits beside the file that holds its drawing. So a
    /// screen whose whole picture is a figure names the directory once, in
    /// [`Model::FIGURE`], and this reads it back. A screen whose words live in
    /// another scene's directory (`microbe` reads `spectrum`'s copy files) still
    /// writes its own.
    const ASSETS: Option<&'static str> = match Self::FIGURE {
        Some((dir, _)) => Some(dir),
        None => None,
    };

    /// What this screen's text pool does from tick to tick; see [`Pool`].
    ///
    /// A screen that draws a list which has not arrived yet leaves this alone:
    /// nothing can be claimed about a length that is the walk's. Only the
    /// shell's own check reads it, so a release build never asks.
    #[allow(dead_code)]
    const POOL: Pool = Pool::Grows;

    /// How far a mark may hang past the page's safe area.
    ///
    /// Zero for a picture that stays inside, which is every screen but a few:
    /// the shell asks [`crate::figure_check::marks_on_the_page`] for the number
    /// declared here, so a screen that overhangs on purpose (`fst`'s cursor band
    /// runs a little past the stage on both sides) says by how much. It is not a
    /// relaxation — a mark on the footer line is a hundred pixels out, and no
    /// slack worth the name would hide it.
    #[allow(dead_code)]
    const SLACK: f32 = 0.0;

    /// Which phase `tick` belongs to.
    ///
    /// A screen of files says it in its copy (`stage.phase: ask=test | …`), so
    /// for those this is the whole lookup; a screen whose copy is not a script
    /// names its own, and would have nothing to look the stage up in.
    fn phase(trace: &Self::Trace, tick: usize) -> Phase {
        match (Self::ASSETS, Self::stage(trace, tick)) {
            (Some(dir), Some(stage)) => copy::phase(dir, stage),
            _ => panic!(
                "{}: 没有脚本（ASSETS / stage），要自己写 phase",
                std::any::type_name::<Self>()
            ),
        }
    }

    /// The stage `tick` is in, as the script's own `say.<stage>` key.
    ///
    /// Only a screen whose words are files has stages, and the key is the file's
    /// word rather than a sentence: `say.walk: card=… | nar=…` is what it names.
    /// `None` means this screen's copy is not a script of stages.
    ///
    /// The stage is not necessarily a counter. A screen whose line is picked by
    /// the data rather than by the walk may name the case it fell in as the
    /// stage (`phred`: `ask`, `miss`, `turn`, `call`, `close.vote`), and put all
    /// of them under one phase in `stage.phase`; the sentence table is a table
    /// either way.
    fn stage(_trace: &Self::Trace, _tick: usize) -> Option<&'static str> {
        None
    }

    /// The page's slots, when this screen's plan *is* a page.
    ///
    /// A `Frame` is the plan of every screen whose drawing places itself; a
    /// board, a table or a histogram is not one and says nothing here. The check
    /// is a downcast rather than a line in each scripted screen, because a plan
    /// that is a page cannot be told from one that is not at compile time, and
    /// the line would only repeat what the type already says.
    fn page(plan: &Self::Plan) -> Option<&Frame> {
        (plan as &dyn std::any::Any).downcast_ref::<Frame>()
    }

    /// Adds this tick's numbers, records and lists to the bag.
    ///
    /// Under the names the sentences and the figure spell: a `{between}` in a
    /// line of prose and a `$between` beside a bar are one value, written once.
    /// This is the screen's own arithmetic — the walk's cursor, the run's totals,
    /// one record per row — and the only part of the bag the shell cannot work
    /// out for it.
    fn facts(_story: &Story<Self>, _tick: usize, _lang: Lang, _vars: &mut Vars) {}

    /// Live statistics panel, one string per row.
    ///
    /// A screen of files gets this for free: the stage's line names the list
    /// (`stat=stat.rows`), the list names its sentences, and the sentences read
    /// the same bag the figure does.
    fn stats(story: &Story<Self>, tick: usize, lang: Lang) -> Vec<String> {
        let (Some(dir), Some(stage)) = (Self::ASSETS, Self::stage(&story.trace, tick))
        else {
            return Vec::new();
        };
        // The same bag the figure reads: a statistics row may quote the
        // specimen's question, and a sentence that is one place must not be
        // folded twice (`phred`).
        let vars = Self::vars(story, tick, lang);
        crate::scene_script::stat_rows(
            dir,
            crate::scene_script::part(dir, stage, "stat"),
            lang,
            &vars,
        )
    }

    /// One line of commentary under the drawing; the stage's `nar=` names it.
    fn narration(story: &Story<Self>, tick: usize, lang: Lang) -> String {
        let (Some(dir), Some(stage)) = (Self::ASSETS, Self::stage(&story.trace, tick))
        else {
            return String::new();
        };
        let vars = Self::vars(story, tick, lang);
        let key = crate::scene_script::part(dir, stage, "nar");
        copy::say(dir, key, lang, &vars)
    }

    /// The specimen's name under the title, when it is a sentence rather than a
    /// word.
    ///
    /// [`Model::name`] answers with a `&'static str`, which is what a field or a
    /// copy line without holes can give. A screen whose caption has a hole in it
    /// (`codon` prints `AUG Met`) fills it here, out of the same bag its figure
    /// reads; the default is the word.
    fn example_name(story: &Story<Self>, lang: Lang) -> String {
        Self::name(story.example(), lang).to_owned()
    }

    /// Buttons this screen puts in the transport bar, in order.
    ///
    /// Read off the story rather than the plan because a bar is about what the
    /// screen can *do*: `codon`'s one button says which drawing the card carries,
    /// and that is state, not geometry. The defaults are the ones a screen with
    /// nothing to adjust keeps, which is most of them.
    fn knobs(_story: &Story<Self>, _lang: Lang) -> Vec<Knob> {
        Vec::new()
    }

    /// Presses the knob at `index`.
    fn turn(_story: &mut Story<Self>, _index: usize) {}

    /// Drags the range dial at `index` to `amount` (0 left, 1 right).
    fn slide(_story: &mut Story<Self>, _index: usize, _amount: f32) {}

    /// Sets a named dial from the command line, e.g. `--param depth=45`.
    fn set_param(_story: &mut Story<Self>, _name: &str, _value: f64) -> bool {
        false
    }

    /// Handles a click at `point` (world units); true when the screen used it.
    ///
    /// The point is in the frame the story was last laid out for, and a screen
    /// whose plan is a picture answers with the geometry that picture measured
    /// ([`Model::absorb`]).
    fn click(_story: &mut Story<Self>, _point: Vec2) -> bool {
        false
    }

    /// Takes back the numbers the figure measured, once a tick is compiled.
    ///
    /// A plan is cut from the frame and the specimen; a few are also cut from
    /// the picture — where a wheel's four bands ended up is the file's own
    /// arithmetic (`let r0_in = $( 0.100 * $radius )`), and a click has to land
    /// on the ring the reader sees. Those screens read the compiled page here,
    /// before the still eats it, rather than measure the same thing a second
    /// time (`LESSONS.md` §184).
    fn absorb(_plan: &mut Self::Plan, _tick: usize, _figure: &Figure) {}

    /// Reads the command line once, before the first build.
    ///
    /// `Story::new` hands the options down after the run exists and before
    /// anything is drawn: a screen whose opening state is not its specimen
    /// (`codon` opens with `--figure 3d` on the model) sets it here.
    fn open(_story: &mut Story<Self>, _options: &Options) {}

    /// This tick's values, under the names the figure spells with `$`.
    ///
    /// One bag for the whole screen, and the same bag its sentences read. A
    /// screen of files only writes [`Model::facts`]: the page's slots, the
    /// panels its copy file names, the copy table (`$copy:…`), the stage's
    /// line (`$say:…`) and the specimen's own question (`$question`, from
    /// `question.<id>`) are the shell's, and identical on every such screen. A
    /// screen that draws entities of its own ignores this.
    fn vars(story: &Story<Self>, tick: usize, lang: Lang) -> Vars {
        let mut vars = Vars::new();
        // First the numbers: a panel prints the bag's values, so it has to read a
        // bag that already holds them.
        Self::facts(story, tick, lang, &mut vars);
        if let Some(dir) = Self::ASSETS {
            if let Some(page) = Self::page(&story.plan) {
                scene_figure::page(page, &mut vars);
            }
            for panel in crate::scene_script::panels(dir) {
                scene_figure::panel(&mut vars, dir, panel, lang);
            }
            // The specimen's own question: `question.<id>` in the copy file,
            // drawn as `$question`. Every scripted screen asks it the same way,
            // so the shell reads it — a screen whose copy has one question for
            // all its specimens (`change`) has no `question.<id>` here and keeps
            // its own line.
            let key = format!("question.{}", Self::id(story.example()));
            if let Some(line) = copy::lookup(dir, &key, lang) {
                scene_figure::text(&mut vars, "question", line);
            }
            vars.insert("copy".to_owned(), Var::Record(copy::table(dir, lang)));
            // The whole script as a table, plus the name of this tick's stage:
            // the drawing says `$says[$stage]:strip` and picks its own row.
            // The judgement (which stage a tick is in) stays the scene's — what
            // each row says, and that there are rows at all, is the copy
            // file's. Nothing here picks a row on the figure's behalf: a screen
            // that draws a stage's line reads the table.
            vars.insert(
                "says".to_owned(),
                Var::Records(crate::scene_script::say_rows(dir, lang)),
            );
            // The whole file by key, for a drawing that prints a sentence the
            // data picked rather than the stage: `$lines[$verdict_key]:text`.
            // The scene still decides *which* case the run came to (that is a
            // judgement over the trace); which sentence that case says, and
            // whether there is one at all, is the file's.
            vars.insert(
                "lines".to_owned(),
                Var::Records(
                    copy::lines(dir, lang)
                        .into_iter()
                        .map(|(key, text)| {
                            helixlang::record([
                                ("key", Var::Word(key.to_owned())),
                                ("text", Var::Text(text.to_owned())),
                            ])
                        })
                        .collect(),
                ),
            );
            if let Some(stage) = Self::stage(&story.trace, tick) {
                vars.insert("stage".to_owned(), Var::Word(stage.to_owned()));
            }
        }
        vars
    }

    /// This screen's own numbers for one tick, without the page or the words.
    ///
    /// What [`Model::facts`] puts in the bag — the arithmetic a test is usually
    /// about. The page's slots, the panels and the sentences are the shell's, and
    /// a test that wants those asks for [`Model::vars`].
    #[cfg(test)]
    fn bag(story: &Story<Self>, tick: usize, lang: Lang) -> Vars {
        let mut vars = Vars::new();
        Self::facts(story, tick, lang, &mut vars);
        vars
    }

    /// One tick's whole picture, exactly as [`Model::paint`] compiles it.
    #[cfg(test)]
    fn still(story: &Story<Self>, tick: usize, lang: Lang) -> Still {
        let (dir, _) = Self::FIGURE.expect("this screen has no figure to compile");
        Still::of(scene_figure::compile(dir, &Self::vars(story, tick, lang)))
    }

    /// Builds the picture for the current window.
    /// The default is the renderer for a screen whose drawing is a file: every
    /// tick compiled once, the whole strip handed to the reel. Nothing is
    /// spawned per frame, and tick `t` cannot inherit anything from `t - 1`.
    ///
    /// It takes the story mutably because a plan may be part of the picture:
    /// [`Model::absorb`] lets a screen take a figure's measurements back into
    /// its plan before the still consumes them.
    fn paint(ctx: &mut BuildCtx, story: &mut Story<Self>) {
        let Some((dir, marker)) = Self::FIGURE else {
            panic!(
                "{}: 既没有 figure.hxs，也没有自己的 paint",
                std::any::type_name::<Self>()
            );
        };
        let lang = ctx.lang;
        let len = Self::timeline_len(&story.trace);
        let mut stills = Vec::with_capacity(len);
        for tick in 0..len {
            let figure = scene_figure::compile(dir, &Self::vars(story, tick, lang));
            Self::absorb(&mut story.plan, tick, &figure);
            stills.push(Still::of(figure));
        }
        scene_reel::mount(ctx, stills, marker);
    }
}

/// A screen whose plan is the page itself.
///
/// Expands to the associated type and the three lines eighteen of the nineteen
/// screens wrote out identically: `type Plan = Frame`, and a [`Model::plan`]
/// that hands the frame straight back. It is what a screen means when its
/// figure places every mark — the page is then all it asks the window for, and
/// there is nothing left for it to place. A screen whose picture needs a plan of
/// its own (`codon`'s wheel, measured from the frame) writes both by hand.
macro_rules! plan_is_the_page {
    ($frame:ty) => {
        /// The page itself: every mark is placed by the figure.
        type Plan = $frame;

        /// Nothing to place: the page the shell cut is the plan.
        fn plan(
            frame: &$frame,
            _example: &Self::Example,
            _trace: &Self::Trace,
        ) -> $frame {
            *frame
        }
    };
}

pub(crate) use plan_is_the_page;

/// A screen whose run is one expression, and whose length is another.
///
/// Expands to the two methods every screen writes: [`Model::trace`] — the
/// algorithm this specimen goes through — and [`Model::timeline_len`], how many
/// ticks that run has. Both are one expression here because that is what they
/// are in the screen: which function the specimen is handed to, and how the run
/// counts its own ticks (`trace.timeline_len()`, `1` for a screen that settles
/// in a single frame, a constant for one whose walk is the same every time).
/// A screen whose run needs more than an expression (`plan`, or a specimen the
/// list is not the type's) still writes these by hand.
///
/// Each expression is taken as a function pointer, which is what pins the two
/// signatures: a closure that captured something would not coerce, and none of
/// these do — they name a function, not a value.
macro_rules! runs {
    ($run:expr, $len:expr) => {
        fn trace(example: &'static Self::Example) -> Self::Trace {
            let run: fn(&'static Self::Example) -> Self::Trace = $run;
            run(example)
        }

        fn timeline_len(trace: &Self::Trace) -> usize {
            let len: fn(&Self::Trace) -> usize = $len;
            len(trace)
        }
    };
}

pub(crate) use runs;

/// One example, its run, and where the pieces sit.
///
/// Generic over the scene's [`Model`]: the field names are the ones the scene
/// files already used (`trace`, `index`, `revision`), so a converted scene keeps
/// its tests and its drawing code as they were.
pub struct Story<M: Model> {
    /// Which specimen is open.
    pub index: usize,
    /// What the walk made of it.
    pub trace: M::Trace,
    /// Where everything sits in the current window.
    pub plan: M::Plan,
    /// Last window this was laid out for.
    pub window: Vec2,
    /// Bumped whenever the drawing must be rebuilt.
    pub revision: u64,
}

impl<M: Model> Story<M> {
    /// Opens on the first specimen.
    pub fn new(options: &Options) -> Self {
        let index = 0;
        let example = &M::examples()[index];
        let trace = M::trace(example);
        let window = Vec2::new(1600.0, 900.0);
        let plan = M::plan(&Frame::of(window, M::template()), example, &trace);
        let mut story = Self {
            index,
            trace,
            plan,
            window,
            revision: 0,
        };
        M::open(&mut story, options);
        story
    }

    /// Current specimen.
    pub fn example(&self) -> &'static M::Example {
        &M::examples()[self.index]
    }

    /// Opens on specimen `index`, with its run and plan already cut.
    ///
    /// The same state `next_example` reaches, without cycling through the ones
    /// in front of it: tests open the specimen they are about, and a screen
    /// whose opening state is not the first is a mistake the player cannot make
    /// (it only ever moves by one).
    #[cfg(test)]
    pub fn at(index: usize) -> Self {
        let mut story = Self::new(&Options::default());
        story.index = index;
        story.rebuild();
        story
    }

    /// Rebuilds the run after the specimen changed.
    pub fn rebuild(&mut self) {
        let example = self.example();
        let trace = M::retrace(example, &self.trace);
        self.trace = trace;
        self.plan =
            M::plan(&Frame::of(self.window, M::template()), example, &self.trace);
        self.revision += 1;
    }
}

impl<M: Model> Driver for Story<M> {
    fn scene(&self) -> Scene {
        M::SCENE
    }

    fn timeline_len(&self) -> usize {
        M::timeline_len(&self.trace)
    }

    fn speed(&self) -> f32 {
        M::SPEED
    }

    fn phase(&self, tick: usize) -> Phase {
        M::phase(&self.trace, tick)
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        M::stats(self, tick, lang)
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        M::narration(self, tick, lang)
    }

    fn example_name(&self, lang: Lang) -> String {
        M::example_name(self, lang)
    }

    fn example_count(&self) -> usize {
        M::examples().len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % M::examples().len();
        self.rebuild();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = M::examples().iter().position(|entry| M::id(entry) == id)
        else {
            return false;
        };
        self.index = index;
        self.rebuild();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.window = ctx.window;
        let example = &M::examples()[self.index];
        self.plan = M::plan(&Frame::of(ctx.window, M::template()), example, &self.trace);
        M::paint(ctx, self);
    }

    fn knobs(&self, lang: Lang) -> Vec<Knob> {
        M::knobs(self, lang)
    }

    /// A turn always rebuilds: the knob moved the screen, and the plan was cut
    /// from the state it moved. A screen whose knob changes nothing visible is
    /// a screen with a knob it should not have.
    fn turn(&mut self, index: usize) {
        M::turn(self, index);
        self.revision += 1;
    }

    fn slide(&mut self, index: usize, amount: f32) {
        M::slide(self, index, amount);
        self.revision += 1;
    }

    fn set_param(&mut self, name: &str, value: f64) -> bool {
        if !M::set_param(self, name, value) {
            return false;
        }
        self.revision += 1;
        true
    }

    fn click(&mut self, point: Vec2) -> bool {
        if !M::click(self, point) {
            return false;
        }
        self.revision += 1;
        true
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::Slot;

    /// The smallest possible screen: no drawing, one example, one tick.
    struct One;

    /// Its one specimen. The name is not the id: the two are allowed to differ,
    /// and a test below pins which is which.
    struct Only;

    impl Specimen for Only {
        fn all() -> &'static [Self] {
            &[Only]
        }

        fn id(&self) -> &'static str {
            "only"
        }

        fn zh(&self) -> &'static str {
            "one"
        }

        fn en(&self) -> &'static str {
            "one"
        }
    }

    impl Model for One {
        type Trace = u32;
        type Example = Only;
        type Plan = f32;

        const SCENE: Scene = Scene::Fst;

        fn trace(_example: &'static Only) -> u32 {
            7
        }

        fn plan(frame: &Frame, _example: &Only, _trace: &u32) -> f32 {
            frame.main.width()
        }

        fn timeline_len(_trace: &u32) -> usize {
            1
        }

        fn phase(_trace: &u32, _tick: usize) -> Phase {
            Phase::Test
        }

        fn stats(_story: &Story<Self>, _tick: usize, _lang: Lang) -> Vec<String> {
            Vec::new()
        }

        fn narration(_story: &Story<Self>, _tick: usize, _lang: Lang) -> String {
            String::new()
        }

        fn paint(_ctx: &mut BuildCtx, _story: &mut Story<Self>) {}
    }

    #[test]
    fn a_story_carries_the_model_it_was_told_to() {
        let story = Story::<One>::new(&Options::default());
        assert_eq!(story.scene(), Scene::Fst);
        assert_eq!(story.trace, 7);
        assert_eq!(story.timeline_len(), 1);
        assert_eq!(story.example_index(), 0);
        assert_eq!(story.example_count(), 1);
        assert!(story.plan > 0.0);
    }

    #[test]
    fn the_last_window_is_the_one_the_plan_was_cut_for() {
        // `rebuild` has to keep the window: a story that forgot it would lay the
        // next example out for the default 1600x900 and drift on a resized one.
        let mut story = Story::<One>::new(&Options::default());
        story.window = Vec2::new(1000.0, 700.0);
        story.rebuild();
        let narrow = Frame::of(Vec2::new(1000.0, 700.0), Template::Figure);
        assert!((story.plan - narrow.main.width()).abs() < 1e-3);
        assert_eq!(story.revision, 1);
    }

    #[test]
    fn one_example_cycles_to_itself_and_a_stranger_is_refused() {
        let mut story = Story::<One>::new(&Options::default());
        assert!(!story.select_example("nothing"));
        assert!(story.select_example("only"));
        story.next_example();
        assert_eq!(story.example_index(), 0);
        assert_eq!(story.example_name(Lang::Zh), "one");
    }

    #[test]
    fn the_id_the_command_line_matches_is_the_one_the_model_reports() {
        // `--example` matches the model's id, the caption prints its name. The
        // two are allowed to differ, so this pins the direction rather than the
        // spelling: a scene whose id forgot a specimen is unreachable.
        let mut story = Story::<One>::new(&Options::default());
        assert!(story.select_example("only"));
        assert!(!story.select_example("one"));
    }
}
