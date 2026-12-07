//! The k-mer spectrum: one histogram, and the coverage read off its bells.
//!
//! This is the eukaryotic reading: the plot holds an error pile, a half-depth
//! shoulder where k-mers straddle a heterozygous site, a bell at the coverage,
//! and a second bell over repeats. The bacterial screen next door
//! ([`microbe`](super::microbe)) is the same picture with one copy — two
//! stretches instead of four. Both compile `assets/scenes/spectrum/figure.hxs`
//! and read `assets/scenes/spectrum/copy.*.txt`; what this file owns is the
//! diploid half of the data: its name and handout (its copy file is the one in
//! `assets/scenes/spectrum/`; the bacterial screen's is in
//! `assets/scenes/microbe/`), the five examples `E` cycles, where its depth
//! dial starts, and the half-depth mark.
//!
//! This is the one screen with no replay. A table fills and a tree merges, but
//! a histogram is a thing you read, not a thing you watch: the whole figure is
//! on the glass from the first frame, and the three dials are the only moving
//! part. `timeline_len` therefore reports a single state, the transport bar
//! drops its counter, its progress and its speed, and the reader is left with
//! the dials and the plot — which is the experiment the screen is about.
//!
//! Nothing is counted at run time. What the screen reads is the shape a real
//! sequencing run leaves behind: the bin heights are the probability mass of a
//! negative-binomial mixture, scaled by how many k-mer positions each component
//! owns. The error pile is the one component that is *derived* from a physical
//! number: a per-base error rate ε puts `ε·λ·k` distinct bad k-mers on every
//! k-mer position of the genome, which is why the left column grows with depth.

use helixplay_core::spectrum::{Params, Spectrum, SpectrumExample};
use helixsvg::Vars;

use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene::{Category, Knob, Meta, Scene, ViewMarker};
use crate::scene_spectrum::{self, DIR, PAGE, Reading};
use crate::scene_story::{Model, Story};

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(
    DIR,
    Scene::Spectrum,
    Category::Survey,
    PAGE,
    &[
        "spectrum",
        "hist",
        "histogram",
        "genomescope",
        "coverage",
        "depth",
    ],
);

/// Two copies: the mark half the coverage is the heterozygote's shoulder.
pub struct Diploid;

impl Reading for Diploid {
    type Example = SpectrumExample;

    /// The diploid screen can go to ten because its shoulder gives the left
    /// half something else to look at.
    const DEPTH_MIN: f64 = 10.0;

    fn params(example: &SpectrumExample) -> Params {
        example.params
    }

    fn first_mark(trace: &Spectrum) -> (f32, &'static str) {
        (trace.peak() as f32 * 0.5, "half")
    }
}

/// The story the shell drives: this screen's model, one run, one still.
pub type State = Story<Diploid>;

impl Model for Diploid {
    type Trace = Spectrum;
    type Example = SpectrumExample;
    type Plan = Frame;

    const SCENE: Scene = Scene::Spectrum;
    const TEMPLATE: Template = PAGE;

    /// The whole picture, layout included, is
    /// `assets/scenes/spectrum/figure.hxs` — the file `microbe` compiles too.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Spectrum));

    /// And every word: the panel, the two lines and the legend's cases are keys
    /// in the same directory's `copy.*.txt`.
    const ASSETS: Option<&'static str> = Some(DIR);

    fn trace(example: &'static SpectrumExample) -> Spectrum {
        scene_spectrum::run::<Self>(example)
    }

    /// The window is the plan: nothing is placed here, and the page's slots are
    /// what the file turns into columns and rows.
    fn plan(frame: &Frame, _example: &SpectrumExample, _trace: &Spectrum) -> Frame {
        *frame
    }

    /// One state, and it is the whole picture.
    ///
    /// The other screens are processes: a table fills, a tree merges, and the
    /// replay is what shows the order. A histogram has no order to show — the
    /// bars are simultaneous, and a cursor walking them would be a reveal the
    /// plot does not have. Reporting a single state is how this screen tells the
    /// transport bar to drop its counter, its progress and its speed.
    fn timeline_len(_trace: &Spectrum) -> usize {
        1
    }

    /// The shape the dials left the curve in: which sentence names the
    /// stretches, and therefore which `say.*` line carries the panel, the line
    /// under the plot, and the phase.
    fn stage(trace: &Spectrum, _tick: usize) -> Option<&'static str> {
        Some(scene_spectrum::plot_case::<Self>(trace))
    }

    fn facts(story: &Story<Self>, _tick: usize, lang: Lang, vars: &mut Vars) {
        scene_spectrum::facts::<Self>(&story.trace, story.window, lang, vars);
    }

    fn knobs(story: &Story<Self>, lang: Lang) -> Vec<Knob> {
        scene_spectrum::dials::<Self>(&story.trace, lang)
    }

    /// A dial turn rebuilds the run: the dial positions are inside `Params`, so
    /// there is no second place to keep them in step.
    fn slide(story: &mut Story<Self>, index: usize, amount: f32) {
        if let Some(trace) = scene_spectrum::turned::<Self>(&story.trace, index, amount)
        {
            story.trace = trace;
        }
    }

    fn set_param(story: &mut Story<Self>, name: &str, value: f64) -> bool {
        match scene_spectrum::named::<Self>(&story.trace, name, value) {
            Some(trace) => {
                story.trace = trace;
                true
            }
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Vec2;
    use helixplay_core::spectrum::Guess;
    use helixsvg::{Var, Vars};

    use super::*;
    use crate::cli::Options;
    use crate::copy;
    use crate::layout::Frame;
    use crate::loc::Lang;
    use crate::scene::Driver;
    use crate::scene::microbe;
    use crate::scene_figure;
    use crate::scene_spectrum::{DEPTH_LABEL, ERROR_LABEL, REPEAT_LABEL};

    fn state() -> State {
        Story::new(&Options::default())
    }

    /// The same engine, told to read one copy.
    fn haploid() -> microbe::State {
        Story::new(&Options::default())
    }

    /// The figure this run compiles to, at the window the reviews use.
    fn figure_of<M: Model>(story: &Story<M>, lang: Lang) -> helixsvg::Figure {
        scene_figure::compile(DIR, &M::vars(story, 0, lang))
    }

    /// Every word this scene prints is a key in
    /// `assets/scenes/spectrum/copy.*.txt`: a typo is not a compile error, it is
    /// a panic the first time the screen prints, so this walks every key in both
    /// languages — the ones the scene names, and the ones its lists point at.
    #[test]
    fn every_string_this_scene_asks_for_is_in_its_files() {
        let mut keys = vec![
            "half",
            "full",
            "double",
            "trough",
            "mean",
            "tallest",
            "peak",
            "axis_y",
            "stat.rows",
            "legend.haploid",
            "legend.repeats",
            "legend.plain",
            "readout.haploid",
            "readout.repeats",
            "readout.plain",
            "example.reads",
            "example.single-copy",
            "example.bacterium",
        ];
        // The two lists name keys of their own; a row renamed here without its
        // sentence is a panic on the first frame.
        keys.extend(copy::items(DIR, "stat.rows"));
        for key in keys {
            for lang in [Lang::Zh, Lang::En] {
                assert!(
                    copy::lookup(DIR, key, lang).is_some(),
                    "`{key}` is missing in {lang:?}"
                );
            }
        }
        // The five the gallery and the control bar ask for by `Phrase`.
        for phrase in [
            META.name,
            META.subtitle,
            META.tagline,
            DEPTH_LABEL,
            ERROR_LABEL,
            REPEAT_LABEL,
        ] {
            assert!(
                phrase.is_asset(),
                "spectrum's copy lives in assets/scenes/spectrum"
            );
            for lang in [Lang::Zh, Lang::En] {
                assert!(
                    phrase.resolved(lang).is_some(),
                    "a key in copy.{} is missing",
                    match lang {
                        Lang::Zh => "zh.txt",
                        Lang::En => "en.txt",
                    }
                );
            }
        }
        // The paragraphs are the files' own `handout.N` keys; what is worth
        // pinning is that the count is the text's.
        assert_eq!(META.scene.handout().len(), 4);
    }

    /// The file turns the page's slots into columns and rows, so what it draws
    /// has to stay on the page: inside the margins, under the heading, and above
    /// the closing line — which is the frame's own third footer baseline, the
    /// one every screen's last line sits on.
    fn assert_plot_fits<M: Model>(story: &Story<M>, frame: &Frame) {
        let figure = scene_figure::compile(DIR, &M::vars(story, 0, Lang::Zh));
        let bounds = figure.bounds;
        assert!(bounds.min.x > frame.main.min.x, "{bounds:?}");
        assert!(bounds.max.x < frame.main.max.x, "{bounds:?}");
        assert!(bounds.min.y > frame.main.min.y, "{bounds:?}");
        assert!(bounds.max.y < frame.head, "{bounds:?}");

        let mut lowest = f32::INFINITY;
        let mut readout = 0;
        for item in &figure.items {
            match item {
                helixsvg::Item::Line { pts, .. } => {
                    for point in pts {
                        lowest = lowest.min(point.y);
                    }
                }
                helixsvg::Item::Rect { min, .. } => lowest = lowest.min(min.y),
                helixsvg::Item::Text { pos, size, .. } if (size - 15.0).abs() < 1e-3 => {
                    readout += 1;
                    assert!(
                        (pos.y - frame.foot.closing).abs() < 0.5,
                        "the closing line belongs on the footer's baseline"
                    );
                }
                _ => {}
            }
        }
        assert_eq!(readout, 1, "one closing line");
        // The axis, its numbers and the bars all stop well above it.
        assert!(lowest > frame.foot.closing + 40.0, "{lowest}");
    }

    #[test]
    fn the_plot_fits_inside_the_window() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        assert_plot_fits(&state(), &frame);
        assert_plot_fits(&haploid(), &frame);
    }

    /// Two labels over neighbouring columns would print on top of each other.
    /// The file pushes a row rightward one label at a time, which only works if
    /// the labels arrive in the order the reader meets them — so this pins the
    /// order, and that no two land on one spot. Tenfold is the crowded case: the
    /// average and the peak are two columns apart.
    #[test]
    fn labels_on_one_row_never_overlap() {
        let mut crowded = state();
        crowded.slide(0, 0.0);
        for state in [state(), crowded] {
            let figure = figure_of(&state, Lang::Zh);
            let mut rows: Vec<(i32, Vec<(f32, String)>)> = Vec::new();
            for item in &figure.items {
                let helixsvg::Item::Text {
                    pos, size, text, ..
                } = item
                else {
                    continue;
                };
                if (size - 12.5).abs() > 1e-3 {
                    continue;
                }
                let key = pos.y.round() as i32;
                match rows.iter_mut().find(|(at, _)| *at == key) {
                    Some((_, row)) => row.push((pos.x, text.clone())),
                    None => rows.push((key, vec![(pos.x, text.clone())])),
                }
            }
            assert_eq!(rows.len(), 2, "two rows of flags");
            for (_, mut row) in rows {
                row.sort_by(|a, b| a.0.total_cmp(&b.0));
                assert_eq!(row.len(), 3, "{row:?}");
                for pair in row.windows(2) {
                    // The right edge can shorten the last gap (the file says
                    // so); what it cannot do is put two words on one spot.
                    assert!(
                        pair[1].0 - pair[0].0 >= 30.0,
                        "{} and {} are {} apart",
                        pair[0].1,
                        pair[1].1,
                        pair[1].0 - pair[0].0
                    );
                }
            }
        }
    }

    /// The scale is logarithmic: a bar's height is a straight line in
    /// `log10(count + 1)`, and the whole plot shares one slope.
    ///
    /// That is the definition, not a re-statement of the file's constants: any
    /// two bars fix the line, and every other bar has to fall on it. The heights
    /// used to be `ratio`, computed here; the file's `log10` does it now, so the
    /// test asks the drawing (§180).
    #[test]
    fn the_scale_is_logarithmic() {
        let state = state();
        let figure = figure_of(&state, Lang::Zh);
        let heights: Vec<f32> = figure
            .items
            .iter()
            .filter_map(|item| match item {
                helixsvg::Item::Rect { min, max, .. } => Some(max.y - min.y),
                _ => None,
            })
            .collect();
        let counts = state.trace.bins();
        // The 0.6-pixel stubs are the clamped ones; a bar above them is the
        // logarithm itself.
        let points: Vec<(f32, f32)> = heights
            .iter()
            .enumerate()
            .filter(|(_, height)| **height > 1.0)
            .map(|(i, height)| (*height, (counts[i] as f32 + 1.0).log10()))
            .collect();
        assert!(points.len() >= 3, "{points:?}");
        // Two points fix the pitch; the rest have to sit on it.
        let (h0, l0) = points[0];
        let (h1, l1) = points[1];
        assert!((l1 - l0).abs() > 0.05, "two bars in one decade: {points:?}");
        let pitch = (h1 - h0) / (l1 - l0);
        for (height, log) in &points {
            let want = h0 + pitch * (log - l0);
            assert!(
                (height - want).abs() < pitch.abs() * 0.02 + 0.5,
                "{height} is off the line ({want}) at {log}"
            );
        }
    }

    #[test]
    fn the_bars_sit_on_the_axis() {
        let state = state();
        let figure = figure_of(&state, Lang::Zh);
        let bars: Vec<(f32, f32)> = figure
            .items
            .iter()
            .filter_map(|item| match item {
                helixsvg::Item::Rect { min, max, .. } => Some((min.y, max.y)),
                _ => None,
            })
            .collect();
        assert_eq!(bars.len(), state.trace.columns());
        // Every bar stands on the one base line, and none is thinner than the
        // stub the file gives a column with nothing in it.
        let base = bars[0].0;
        for (low, high) in &bars {
            assert!((low - base).abs() < 0.01, "a bar floats off the axis");
            assert!(high - low >= 0.599, "a bar thinner than a stub");
        }
    }

    /// One state, and nothing to play: the bar keeps its dials and drops the
    /// rest. This is the screen's contract with the HUD.
    fn assert_still(mut state: impl Driver) {
        assert_eq!(state.timeline_len(), 1);
        assert!(!state.replayable(), "a still screen claims a replay");
        // A dial must not turn it into one.
        state.slide(0, 1.0);
        assert_eq!(state.timeline_len(), 1);
    }

    #[test]
    fn the_screen_is_a_still_picture() {
        assert_still(state());
        assert_still(haploid());
    }

    /// The line is the legend for the stretches this run actually has: with a
    /// double-depth column it is the `repeats` case, which names all four —
    /// errors, heterozygous, homozygous and the repeats. Which case is data, so
    /// that is what the screen decides here; the words are the file's.
    #[test]
    fn the_line_names_every_stretch_at_once() {
        let state = state();
        assert!(state.trace.has_double_depth());
        assert_eq!(Diploid::plot_case(true), "repeats");
        let line = state.narration(0, Lang::Zh);
        assert!(!line.is_empty());
        // The same line at every tick: there is only one tick.
        assert_eq!(line, state.narration(999, Lang::Zh));
    }

    /// Dragging repeats to zero takes the last stretch away with it: the run has
    /// no double-depth column, so the case is `plain` rather than a sentence
    /// pointing at an empty stretch.
    #[test]
    fn the_line_follows_the_dials() {
        let mut state = state();
        let before = state.narration(0, Lang::Zh);
        state.slide(2, 0.0);
        assert!(!state.trace.has_double_depth());
        assert_eq!(Diploid::plot_case(false), "plain");
        let line = state.narration(0, Lang::Zh);
        assert!(!line.is_empty());
        assert_ne!(line, before, "the case follows the repeats dial");
    }

    /// The panel carries the answer from the first frame: no dashes waiting for
    /// a scan that does not exist.
    #[test]
    fn the_panel_has_every_number_at_once() {
        let state = state();
        let rows = state.stats(0, Lang::Zh);
        assert_eq!(rows.len(), 5);
        assert!(
            rows[3].contains(&state.trace.peak().to_string()),
            "{rows:?}"
        );
        assert!(rows[4].contains("Mb"), "{rows:?}");
        assert!(!rows.iter().any(|row| row.ends_with('-')), "{rows:?}");
        assert_eq!(rows, state.stats(999, Lang::Zh));
    }

    /// The three guesses are far apart, which is the point of the screen: the
    /// average is not the peak, and the tallest column is not either.
    #[test]
    fn the_three_guesses_are_far_apart() {
        let state = state();
        let trace = &state.trace;
        let mean = trace.genome(Guess::Mean);
        let tallest = trace.genome(Guess::Tallest);
        let peak = trace.genome(Guess::Peak);
        assert!(tallest > mean * 5.0);
        assert!(mean > peak * 1.2);
    }

    #[test]
    fn the_depth_dial_moves_the_bell() {
        let mut state = state();
        let before = state.trace.peak();
        state.slide(0, 1.0);
        let after = state.trace.peak();
        assert!(after as f32 > before as f32 * 1.5, "{before} then {after}");
    }

    /// The left column is `ε·λ·k` bad k-mers: turning the error rate up fills it.
    #[test]
    fn the_error_dial_fills_the_left_column() {
        let mut state = state();
        let before = state.trace.bins()[0];
        state.slide(1, 1.0);
        let after = state.trace.bins()[0];
        assert!(after > before * 3, "{before} then {after}");
        assert!(state.knobs(Lang::Zh)[1].value.contains('%'));
    }

    /// Nothing at double depth until repeats are dialled in.
    #[test]
    fn the_repeat_dial_puts_a_bell_at_twice_the_depth() {
        let mut state = state();
        state.slide(2, 0.0);
        let clean = state.trace.bins()[state.trace.double_depth() - 1];
        state.slide(2, 1.0);
        let repeated = state.trace.bins()[state.trace.double_depth() - 1];
        assert!(repeated > clean * 5, "{clean} then {repeated}");
    }

    #[test]
    fn the_dials_report_where_they_stand() {
        let mut state = state();
        let values: Vec<String> = state
            .knobs(Lang::Zh)
            .into_iter()
            .map(|knob| knob.value)
            .collect();
        assert_eq!(values, ["30×", "0.10%", "30%"]);
        state.slide(0, 0.0);
        state.slide(1, 0.0);
        assert_eq!(state.knobs(Lang::Zh)[0].value, "10×");
        assert_eq!(state.knobs(Lang::Zh)[1].value, "0.00%");
    }

    /// The whole plot is `assets/scenes/spectrum/figure.hxs`, and this is the
    /// contract between the two halves: every name the file asks for is one the
    /// scene hands over, in both readings and both languages.
    ///
    /// `scene_figure::compile` panics on an unbound name, so a file that asks
    /// for something the scene stopped handing over fails here, not on screen.
    #[test]
    fn the_whole_plot_is_a_figure_the_scene_can_fill() {
        fn check<M: Model<Trace = Spectrum>>(story: &Story<M>) {
            for lang in [Lang::Zh, Lang::En] {
                let figure = figure_of::<M>(story, lang);
                // Two layers: the frame with its flags, then one bar per column.
                assert_eq!(figure.splits.len(), 1, "{lang:?}");
                let bars = figure
                    .items
                    .iter()
                    .filter(|item| matches!(item, helixsvg::Item::Rect { .. }))
                    .count();
                assert_eq!(bars, story.trace.columns(), "one rect per column");
                // No bar of a spectrum is at zero: every column is a stub.
                assert!(figure.items.len() > bars + 1, "the frame is drawn too");
            }
        }
        check(&state());
        check(&haploid());
    }

    /// A flag stands only where its label does: a genome with no repeats has no
    /// double-depth mark, so the file must not draw one. The language has no
    /// conditions, so "do not draw it" is an opacity of zero and an empty word.
    #[test]
    fn a_mark_with_nothing_under_it_is_not_drawn() {
        let mut state = state();
        state.slide(2, 0.0);
        assert!(!state.trace.has_double_depth());
        let quiet = Diploid::bag(&state, 0, Lang::Zh);
        assert_eq!(alpha(&quiet), 0.0);
        assert!(label(&quiet).is_empty());
        // Dialled in: the same third flag is drawn and named.
        state.slide(2, 1.0);
        assert!(state.trace.has_double_depth());
        let loud = Diploid::bag(&state, 0, Lang::Zh);
        assert!(alpha(&loud) > 0.5, "{}", alpha(&loud));
        // The word is the file's name for the third stretch, not a copy of it.
        assert_eq!(
            label(&loud),
            copy::lookup("spectrum", "double", Lang::Zh)
                .expect("the third stretch's name")
        );
    }

    /// `--param` is how a screenshot reproduces a dragged dial.
    #[test]
    fn a_named_param_reaches_its_dial() {
        let mut state = state();
        assert!(state.set_param("depth", 45.0));
        assert_eq!(state.trace.peak(), 44);
        assert!(state.set_param("repeats", 0.0));
        assert!(!state.trace.has_double_depth());
        assert!(!state.set_param("nonsense", 1.0));
    }

    /// One field of the third mark, read the way the file reads it: the marks
    /// sorted by the column each one falls on, then the third row of that run
    /// (`sort( $marks, col )` and `item( …, 2 )`).
    fn third_mark(vars: &Vars, field: &str) -> Var {
        let mut rows = match vars.get("marks") {
            Some(Var::Records(rows)) => rows.clone(),
            other => panic!("marks should be a run of records, got {other:?}"),
        };
        // The sort is stable, so two marks on one column keep the bag's order.
        rows.sort_by(|a, b| match (a.get("col"), b.get("col")) {
            (Some(Var::Num(one)), Some(Var::Num(two))) => one.total_cmp(two),
            _ => panic!("every mark names its column"),
        });
        let row = rows.get(2).expect("three marks");
        match row.get(field) {
            Some(value) => value.clone(),
            None => panic!("a mark has no {field}"),
        }
    }

    /// The third flag's opacity, as the file reads it.
    fn alpha(vars: &Vars) -> f64 {
        match third_mark(vars, "alpha") {
            Var::Num(value) => value,
            other => panic!("a mark's alpha should be a number, got {other:?}"),
        }
    }

    /// The third flag's label, as the file reads it.
    fn label(vars: &Vars) -> String {
        match third_mark(vars, "label") {
            Var::Text(text) => text,
            other => panic!("a mark's label should be a line, got {other:?}"),
        }
    }
}
