//! k-means clustering: a scatter of points, k centres, and the loop that
//! settles them.
//!
//! Every other screen in the project walks through a fixed amount of work: a
//! table has as many cells as it has, a tree merges a known number of times.
//! This one runs until *nothing moves*, which is why it is the only screen
//! where the last frame is the interesting one — the picture that stopped
//! changing. The bar's button changes `k`, `E` changes the points, and the third
//! point set is there to show a run that stops in the wrong place.
//!
//! The picture is `assets/scenes/cluster/figure.hxs`: the square plot, the
//! ladder beside it, the four family hues, the rings and the arrows. What is
//! here is what one tick knows — both coordinates of every point, the cluster it
//! joined and whether it changed sides, where each centre is and where it came
//! from, and the error at every rung of the ladder. `k` is a reading, so it
//! survives `E` ([`Model::retrace`]).

use helixlang::{Record, Var, Vars};
use helixplay_core::cluster::{self, Action, ClusterTrace};
use helixplay_core::codon::Group;

use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{Category, Knob, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};
use crate::theme;

/// This screen's copy directory, `assets/scenes/cluster/`.
const DIR: &str = "cluster";

/// A square plot and the ladder it wrote: one picture, so one stage.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Cluster, Category::Phylogeny, PAGE);

/// Bar knob: the number of centres.
const K_LABEL: Phrase = Phrase::asset(DIR, "knob.k");

/// One family hue per centre. The old screen's four hues set the count, and
/// `KS` never asks for more than four.
const FAMILIES: [Group; theme::CLUSTER_COLORS.len()] =
    [Group::Nonpolar, Group::Polar, Group::Acidic, Group::Basic];

/// What this screen offers and how it says it.
pub struct Cluster;

/// The open specimen and its run.
pub type State = Story<Cluster>;

impl Model for Cluster {
    type Trace = ClusterTrace;
    type Example = cluster::ClusterExample;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Cluster;
    /// This screen's own picture: a scatter and its ladder, not a table.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Cluster));

    /// A label is indexed by position, so every still of one specimen carries
    /// the same list: twelve tick labels, two axis titles, one number per centre,
    /// four ladder labels. The centre count changes with the knob, not with the
    /// tick, and the reel is mounted again when it does.
    const POOL: Pool = Pool::Same;

    runs!(|example| example.trace(cluster::KS[0]), |trace| trace
        .timeline_len());

    /// `k` is a reading, not a sample: a reader who chose two centres keeps two
    /// when `E` brings the next point set up.
    fn retrace(example: &'static Self::Example, previous: &Self::Trace) -> Self::Trace {
        example.trace(previous.k())
    }

    /// Which half of the loop this tick is: the seeding, an assignment that moved
    /// somebody, an assignment that moved nobody (which is also the last tick),
    /// or a recentring. The words are the copy file's stage names.
    fn stage(trace: &ClusterTrace, tick: usize) -> Option<&'static str> {
        Some(match trace.step_at(tick) {
            None => "seed",
            Some(step) => match step.action {
                Action::Assign if step.moved == 0 => "settle",
                Action::Assign => "assign",
                Action::Recenter => "recenter",
                Action::Seed => "seed",
            },
        })
    }

    /// This tick's numbers, and one record per point, per centre and per rung of
    /// the ladder. Every coordinate stays in the figure; what is here is data.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let tick = tick.min(trace.timeline_len().saturating_sub(1));
        let state = trace.state_at(tick);
        let before = trace.state_at(tick.saturating_sub(1));
        let total = trace.points().len();
        let step = trace.step_at(tick);
        let assigning = matches!(step.map(|step| step.action), Some(Action::Assign));

        scene_figure::num(vars, "k", trace.k() as f64);
        scene_figure::num(vars, "iterations", trace.iterations_at(tick) as f64);
        scene_figure::num(vars, "error", state.distortion);
        scene_figure::num(vars, "moved", state.moved as f64);
        scene_figure::num(vars, "total", total as f64);
        scene_figure::num(vars, "shift", furthest_move(trace, tick));
        scene_figure::num(vars, "chart_max", chart_max(trace));
        scene_figure::num(vars, "chart_n", trace.timeline_len() as f64);
        scene_figure::num(vars, "tick", tick as f64);

        // The sizes are one list printed as one line; the separators are the
        // copy file's (`sizes.first` / `sizes.next`).
        let sizes = copy::chain_of(
            DIR,
            "sizes",
            "item",
            lang,
            state
                .sizes()
                .into_iter()
                .map(|count| Var::Num(count as f64)),
            vars,
        );
        scene_figure::text(vars, "sizes", &sizes);

        // One record per point: where it is, who claimed it, where that centre
        // is (so the figure can draw the line without a second lookup), and the
        // two flags this tick turns on.
        let points: Vec<Record> = trace
            .points()
            .iter()
            .enumerate()
            .map(|(index, point)| {
                let cluster = state.assignment.get(index).copied().flatten();
                let moved = assigning
                    && state.assignment.get(index) != before.assignment.get(index);
                let centre = cluster.map_or(*point, |index| state.centers[index]);
                let (own, shade) = cluster.map_or(("text_dim", 0.0), family);
                helixlang::record([
                    ("x", Var::Num(point.x)),
                    ("y", Var::Num(point.y)),
                    ("cx", Var::Num(centre.x)),
                    ("cy", Var::Num(centre.y)),
                    ("own", Var::Word(own.to_owned())),
                    ("step", Var::Num(shade)),
                    ("assigned", scene_figure::flag(cluster.is_some())),
                    ("moved", scene_figure::flag(moved)),
                    ("linked", scene_figure::flag(assigning && cluster.is_some())),
                ])
            })
            .collect();
        vars.insert("points".to_owned(), Var::Records(points));

        // One record per centre: where it is now, where it was on the previous
        // tick, which family hue it wears, and whether a recentring moved it.
        let centres: Vec<Record> = state
            .centers
            .iter()
            .enumerate()
            .map(|(index, centre)| {
                let from = before.centers.get(index).copied().unwrap_or(*centre);
                let (own, shade) = family(index);
                let shifted =
                    matches!(step.map(|step| step.action), Some(Action::Recenter))
                        && !centre.same(from);
                helixlang::record([
                    ("x", Var::Num(centre.x)),
                    ("y", Var::Num(centre.y)),
                    ("from_x", Var::Num(from.x)),
                    ("from_y", Var::Num(from.y)),
                    ("own", Var::Word(own.to_owned())),
                    ("step", Var::Num(shade)),
                    ("index", Var::Num((index + 1) as f64)),
                    ("shifted", scene_figure::flag(shifted)),
                ])
            })
            .collect();
        vars.insert("centres".to_owned(), Var::Records(centres));

        // The ladder: rung `i` is the error at tick `i`. The first record walks
        // the seeded error across to the first `x`, every later one drops from
        // the previous error to its own and then runs right one tick.
        let steps = trace.steps();
        let chart: Vec<Record> = steps
            .iter()
            .enumerate()
            .map(|(index, step)| {
                let (x0, x1, v0, v1) = if index == 0 {
                    (0.0, 1.0, step.distortion, step.distortion)
                } else {
                    (
                        (index - 1) as f64,
                        index as f64,
                        steps[index - 1].distortion,
                        step.distortion,
                    )
                };
                let walked = usize::max(index, 1) <= tick;
                helixlang::record([
                    ("x0", Var::Num(x0)),
                    ("x1", Var::Num(x1)),
                    ("v0", Var::Num(v0)),
                    ("v1", Var::Num(v1)),
                    ("rung", scene_figure::flag(walked)),
                    ("step", scene_figure::flag(index > 0)),
                ])
            })
            .collect();
        vars.insert("chart".to_owned(), Var::Records(chart));
    }

    /// One button, and it walks `cluster::KS`: three centres, two, four.
    fn knobs(story: &Story<Self>, lang: Lang) -> Vec<Knob> {
        let mut vars = Vars::new();
        scene_figure::num(&mut vars, "k", story.trace.k() as f64);
        vec![Knob::new(
            K_LABEL,
            copy::say(DIR, "knob.k.value", lang, &vars),
        )]
    }

    /// Two centres force a merge, four split a blob, and the cycle closes.
    fn turn(story: &mut Story<Self>, index: usize) {
        if index != 0 {
            return;
        }
        let at = cluster::KS
            .iter()
            .position(|k| *k == story.trace.k())
            .unwrap_or(0);
        story.trace = story
            .example()
            .trace(cluster::KS[(at + 1) % cluster::KS.len()]);
    }
}

/// A family's hue and the shade this member sits on.
///
/// The hue is the palette's name for the class (`group_name`); the shade is the
/// member's own step (`group_step`), which the figure mixes towards `lift`. No
/// colour leaves this file as a number.
fn family(index: usize) -> (&'static str, f64) {
    (
        theme::group_name(FAMILIES[index % FAMILIES.len()]),
        f64::from(theme::group_step(index)),
    )
}

/// How far the furthest centre travelled on `tick`, in plot units.
fn furthest_move(trace: &ClusterTrace, tick: usize) -> f64 {
    let now = &trace.state_at(tick).centers;
    let before = &trace.state_at(tick.saturating_sub(1)).centers;
    now.iter()
        .zip(before)
        .map(|(a, b)| a.squared_distance(*b).sqrt())
        .fold(0.0, f64::max)
}

/// The top of the ladder: the seeded error, or 1 when the data is too flat to
/// give the scale a height.
fn chart_max(trace: &ClusterTrace) -> f64 {
    trace
        .steps()
        .first()
        .map_or(1.0, |step| step.distortion)
        .max(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::cli::Options;
    use crate::figure_check::{labels_of, number_of, rows_of};
    use crate::scene::{Driver, Phase};

    fn state() -> State {
        State::new(&Options::default())
    }

    /// The shell's claims: every tick lands in a stage the file has a line for,
    /// the drawing compiles, and the pool keeps its length.
    #[test]
    fn the_shell_holds() {
        crate::figure_check::audit::<Cluster>();
    }

    /// Five rows, every stage, and every row reads in both languages.
    #[test]
    fn five_rows_of_panel_on_every_tick() {
        let state = state();
        for tick in 0..state.timeline_len() {
            let zh = state.stats(tick, Lang::Zh);
            assert_eq!(zh.len(), 5, "tick {tick}: {zh:?}");
            assert!(zh.iter().all(|row| !row.trim().is_empty()), "tick {tick}");
            assert!(!state.narration(tick, Lang::Zh).is_empty(), "tick {tick}");
            assert!(!state.narration(tick, Lang::En).is_empty(), "tick {tick}");
        }
    }

    /// The stages are the loop's four words, and the phases are the three the
    /// counter knows: the settling assignment is still an assignment.
    #[test]
    fn the_phase_names_the_half_of_the_loop() {
        let state = state();
        let trace = &state.trace;
        let last = state.timeline_len() - 1;
        assert_eq!(Cluster::stage(trace, 0), Some("seed"));
        assert_eq!(Cluster::stage(trace, 1), Some("assign"));
        assert_eq!(Cluster::stage(trace, 2), Some("recenter"));
        assert_eq!(Cluster::stage(trace, 3), Some("assign"));
        assert_eq!(Cluster::stage(trace, last), Some("settle"));
        assert_eq!(state.phase(0), Phase::Seed);
        assert_eq!(state.phase(1), Phase::Assign);
        assert_eq!(state.phase(2), Phase::Recenter);
        assert_eq!(state.phase(last), Phase::Assign);
    }

    /// The opening line is the specimen's question, and the last one is the
    /// settling stage: both are the copy file's lines, not the screen's.
    #[test]
    fn the_first_and_last_lines_are_the_files() {
        let state = state();
        let last = state.timeline_len() - 1;
        for lang in [Lang::Zh, Lang::En] {
            let question =
                copy::lookup(DIR, "question.cluster-chain", lang).expect("a question");
            assert!(state.narration(0, lang).contains(question), "{lang:?}");
            assert_eq!(Cluster::stage(&state.trace, last), Some("settle"));
            assert!(copy::lookup(DIR, "nar.settle", lang).is_some());
        }
    }

    /// The `k` button visits every size, keeps the reading across a specimen,
    /// and prints the number the trace is using.
    #[test]
    fn the_k_toggle_visits_every_size() {
        let mut state = state();
        assert_eq!(state.trace.k(), 3);
        state.turn(0);
        assert_eq!(state.trace.k(), 2);
        assert_eq!(state.knobs(Lang::Zh)[0].value, "2");
        state.next_example();
        assert_eq!(state.trace.k(), 2, "the reading did not survive `E`");
        assert_eq!(state.example().id, "cluster-blobs");
        state.turn(0);
        assert_eq!(state.trace.k(), 4);
        assert_eq!(state.knobs(Lang::Zh)[0].value, "4");
        state.turn(0);
        assert_eq!(state.trace.k(), 3);
    }

    /// One record per point on every tick, and the points flagged as moved are
    /// exactly the ones the core counted (nobody on a seeding or a recentring).
    #[test]
    fn every_point_has_one_record_and_the_moved_flags_match() {
        let mut state = state();
        for _ in 0..cluster::KS.len() {
            let trace = &state.trace;
            let total = trace.points().len();
            for tick in 0..trace.timeline_len() {
                let vars = Cluster::bag(&state, tick, Lang::Zh);
                let points = rows_of(&vars, "points");
                assert_eq!(points.len(), total, "tick {tick}: one record per point");
                let moved = points
                    .iter()
                    .filter(|point| number_of(point, "moved") > 0.0)
                    .count();
                assert_eq!(moved, trace.state_at(tick).moved, "tick {tick}");
                for point in &points {
                    for key in ["x", "y"] {
                        let at = number_of(point, key);
                        assert!((0.0..=5.0).contains(&at), "tick {tick}: {key}={at}");
                    }
                }
            }
            state.turn(0);
        }
    }

    /// one record per centre, sitting in the data square, and none of them is
    /// lost when the loop recentres.
    #[test]
    fn the_centres_stay_inside_the_data_square() {
        let mut state = state();
        for _ in 0..cluster::KS.len() {
            let trace = &state.trace;
            for tick in 0..trace.timeline_len() {
                let vars = Cluster::bag(&state, tick, Lang::Zh);
                let centres = rows_of(&vars, "centres");
                assert_eq!(centres.len(), trace.k(), "tick {tick}");
                for centre in &centres {
                    for key in ["x", "y", "from_x", "from_y"] {
                        let at = number_of(centre, key);
                        assert!((0.0..=5.0).contains(&at), "tick {tick}: {key}={at}");
                    }
                    assert!(
                        (1.0..=trace.k() as f64).contains(&number_of(centre, "index"))
                    );
                }
            }
            state.turn(0);
        }
    }

    /// The sizes row adds up to the point count, and nothing is assigned before
    /// the first assignment.
    #[test]
    fn the_sizes_line_adds_up_to_the_point_count() {
        let mut state = state();
        for _ in 0..cluster::KS.len() {
            let total = state.trace.points().len();
            for tick in [0, 1, state.timeline_len() - 1] {
                let stats = state.stats(tick, Lang::Zh);
                let sizes = stats.last().expect("a sizes row");
                let sum: usize = sizes
                    .rsplit(' ')
                    .next()
                    .expect("sizes after the label")
                    .split('·')
                    .map(|part| part.parse::<usize>().expect("a count"))
                    .sum();
                let expected = if tick == 0 { 0 } else { total };
                assert_eq!(sum, expected, "{sizes} at tick {tick}");
            }
            state.turn(0);
        }
    }

    /// The picture is rebuilt from the tick, the specimen and the knob: each of
    /// the three moves something.
    #[test]
    fn the_picture_follows_the_tick_the_specimen_and_the_knob() {
        let state = state();
        let first = Cluster::still(&state, 0, Lang::Zh);
        let later = Cluster::still(&state, 1, Lang::Zh);
        assert_ne!(format!("{:?}", first.items), format!("{:?}", later.items));

        let other = State::at(1);
        assert_ne!(
            format!("{:?}", Cluster::still(&other, 1, Lang::Zh).items),
            format!("{:?}", Cluster::still(&state, 1, Lang::Zh).items)
        );

        let mut turned = State::at(0);
        let before = labels_of(&Cluster::still(&turned, 1, Lang::Zh)).len();
        turned.turn(0);
        let after = labels_of(&Cluster::still(&turned, 1, Lang::Zh)).len();
        assert_eq!(before - after, 1, "one fewer centre, one fewer number");
    }
}
