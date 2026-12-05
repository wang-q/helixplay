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
//! This is not the scene registry learning the scenes' content: `Model` has no
//! knowledge of any particular screen, and the generic `Driver` impl below is
//! still just forwarding. What moved is the *shape* they all share.

use bevy::prelude::*;
use helixsvg::Vars;

use crate::cli::Options;
use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene_figure;
use crate::scene_reel::{self, Still};

use crate::scene::{BuildCtx, Driver, Phase, Scene, ViewMarker};

/// What one scene has to say for itself.
///
/// Everything here is the screen's own: which specimens it offers, how a run is
/// computed, where the pieces sit in the frame, what the panel and the narration
/// read at a tick, and how the picture is built. Nothing here is shared state.
pub trait Model: Sized + 'static {
    /// The run this screen replays.
    type Trace: Send + Sync + 'static;
    /// One specimen of this screen.
    type Example: 'static;
    /// Where the pieces sit for one window: a board, a table, a layout.
    type Plan: Send + Sync + 'static;

    /// Which scene this is, as the gallery and the URL know it.
    const SCENE: Scene;
    /// The template its page is set on.
    const TEMPLATE: Template;
    /// The figure file this screen draws from, if its drawing is a file.
    ///
    /// `Some((目录, 标记))` means every mark on this screen comes from
    /// `assets/scenes/<目录>/figure.hxs`, compiled once per tick against
    /// [`Model::vars`]. A screen that still spawns its own shapes leaves this
    /// `None` and writes [`Model::paint`] itself.
    const FIGURE: Option<(&'static str, ViewMarker)> = None;

    /// Every specimen this screen offers, in presentation order.
    fn examples() -> &'static [Self::Example];

    /// The `--example` id of one specimen.
    fn id(example: &Self::Example) -> &'static str;

    /// The specimen's name in `lang`, without the scene name.
    fn name(example: &Self::Example, lang: Lang) -> &'static str;

    /// Computes the run for one specimen.
    ///
    /// The reference is `'static` because a run borrows the specimen it walked:
    /// the core keeps `&'static Example` inside its `Trace`, so a story that
    /// handed down a shorter one would not compile (and should not — the trace
    /// outlives the tick that built it).
    fn trace(example: &'static Self::Example) -> Self::Trace;

    /// Places the pieces for `frame`, given the specimen and its run.
    ///
    /// Both are parameters because a screen's geometry usually depends on its
    /// data — how many rows the table has, how wide the widest bar is, how many
    /// columns the block carries — and that dependence is the scene's
    /// arithmetic, not the shell's. Some screens read it off the specimen
    /// (`blosum` counts a block's columns), some off the run (`fst` reads the
    /// locus count the walk found); both are handed down so neither has to be
    /// smuggled through the other.
    fn plan(frame: &Frame, example: &Self::Example, trace: &Self::Trace) -> Self::Plan;

    /// Number of replayable states.
    fn timeline_len(trace: &Self::Trace) -> usize;

    /// Steps per second this scene opens at; see [`Driver::speed`].
    fn speed() -> f32 {
        crate::playback::DEFAULT_SPEED
    }

    /// Which phase `tick` belongs to.
    fn phase(trace: &Self::Trace, tick: usize) -> Phase;

    /// Live statistics panel, one string per row.
    fn stats(story: &Story<Self>, tick: usize, lang: Lang) -> Vec<String>;

    /// One line of commentary under the drawing.
    fn narration(story: &Story<Self>, tick: usize, lang: Lang) -> String;

    /// This tick's values, under the names the figure spells with `$`.
    ///
    /// One bag for the whole screen, and the same bag its sentences read: a
    /// `{gap}` in a line of prose and a `$gap` under a bar are one value. A
    /// screen that draws entities of its own ignores this.
    fn vars(_story: &Story<Self>, _tick: usize, _lang: Lang) -> Vars {
        Vars::new()
    }

    /// Builds the picture for the current window.
    ///
    /// The default is the renderer for a screen whose drawing is a file: every
    /// tick compiled once, the whole strip handed to the reel. Nothing is
    /// spawned per frame, and tick `t` cannot inherit anything from `t - 1`.
    fn paint(ctx: &mut BuildCtx, story: &Story<Self>) {
        let Some((dir, marker)) = Self::FIGURE else {
            panic!(
                "{}: 既没有 figure.hxs，也没有自己的 paint",
                std::any::type_name::<Self>()
            );
        };
        let lang = ctx.lang;
        let stills: Vec<Still> = (0..Self::timeline_len(&story.trace))
            .map(|tick| {
                Still::of(scene_figure::compile(dir, &Self::vars(story, tick, lang)))
            })
            .collect();
        scene_reel::mount(ctx, stills, marker);
    }
}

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
    pub fn new(_options: &Options) -> Self {
        let index = 0;
        let example = &M::examples()[index];
        let trace = M::trace(example);
        let window = Vec2::new(1600.0, 900.0);
        let plan = M::plan(&Frame::of(window, M::TEMPLATE), example, &trace);
        Self {
            index,
            trace,
            plan,
            window,
            revision: 0,
        }
    }

    /// Current specimen.
    pub fn example(&self) -> &'static M::Example {
        &M::examples()[self.index]
    }

    /// Rebuilds the run after the specimen changed.
    pub fn rebuild(&mut self) {
        let example = self.example();
        self.trace = M::trace(example);
        self.plan = M::plan(&Frame::of(self.window, M::TEMPLATE), example, &self.trace);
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
        M::speed()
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
        M::name(self.example(), lang).to_owned()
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
        self.plan = M::plan(&Frame::of(ctx.window, M::TEMPLATE), example, &self.trace);
        M::paint(ctx, self);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The smallest possible screen: no drawing, one example, one tick.
    struct One;

    impl Model for One {
        type Trace = u32;
        type Example = &'static str;
        type Plan = f32;

        const SCENE: Scene = Scene::Fst;
        const TEMPLATE: Template = Template::Figure;

        fn examples() -> &'static [Self::Example] {
            &["only"]
        }

        fn id(example: &Self::Example) -> &'static str {
            example
        }

        fn name(_example: &Self::Example, _lang: Lang) -> &'static str {
            "one"
        }

        fn trace(_example: &'static Self::Example) -> u32 {
            7
        }

        fn plan(frame: &Frame, _example: &Self::Example, _trace: &u32) -> f32 {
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

        fn paint(_ctx: &mut BuildCtx, _story: &Story<Self>) {}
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
