//! Sorting by reversals: one row of numbered blocks, flipped one span at a
//! time. What the reader is meant to catch is the counter under the row: the
//! greedy can spend three flips without removing a single breakpoint.
//!
//! The recurrence is `helixplay_core::reversal`; the drawing is
//! `assets/scenes/reversal/figure.hxs` and every sentence is the same
//! directory's `copy.*.txt`, so this file keeps the number arithmetic and the
//! one judgement no file can make — which stage a tick belongs to.

use helixlang::{Record, Var, Vars, record};
use helixplay_core::reversal::{self, ReversalTrace, Strategy};

use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{Category, Knob, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_figure::flag;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// This screen's copy and figure directory.
const DIR: &str = "reversal";

/// The row of blocks and the two readings under them.
const PAGE: Template = Template::FigureCaption;

/// The knob's label: the flip rule.
const KNOB: Phrase = Phrase::asset(DIR, "knob.strategy");

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Reversal, Category::Mapping, PAGE);

/// Reversal sorting: the row, its breakpoints and the shortest sequence.
pub struct Reversal;

/// The open genome and its run.
pub type State = Story<Reversal>;

/// One sorting run together with the rule that chose its flips.
pub struct ReversalRun {
    /// The permutations and flips the run passes through.
    pub trace: ReversalTrace,
    /// The rule the reader chose; it survives a switch of genome.
    pub strategy: Strategy,
}

impl ReversalRun {
    /// Sorts `example` with `strategy`.
    fn new(example: &'static reversal::ReversalExample, strategy: Strategy) -> Self {
        Self {
            trace: example.trace(strategy),
            strategy,
        }
    }
}

impl Model for Reversal {
    type Trace = ReversalRun;
    type Example = reversal::ReversalExample;

    const SCENE: Scene = Scene::Reversal;
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Reversal));
    const POOL: Pool = Pool::Same;

    plan_is_the_page!(Frame);
    runs!(
        |example| ReversalRun::new(example, Strategy::Greedy),
        |run| run.trace.timeline_len()
    );

    /// A switch of genome keeps the rule the reader chose.
    fn retrace(example: &'static Self::Example, previous: &Self::Trace) -> Self::Trace {
        ReversalRun::new(example, previous.strategy)
    }

    /// Which sentence this tick says: the question before any flip, the flip
    /// just made (or one that removed no breakpoint), then the closing line.
    fn stage(run: &Self::Trace, tick: usize) -> Option<&'static str> {
        if tick == 0 {
            return Some("ask");
        }
        let last = run.trace.timeline_len().saturating_sub(1);
        let stuck = run
            .trace
            .step_at(tick)
            .is_some_and(|step| step.breaks_before == step.breaks_after);
        Some(match (tick >= last, stuck) {
            (false, false) => "flip",
            (false, true) => "wasted",
            (true, false) => "done",
            (true, true) => "donewasted",
        })
    }

    /// The flip rule, as a button that toggles between the two.
    fn knobs(story: &Story<Self>, lang: Lang) -> Vec<Knob> {
        vec![Knob::new(
            KNOB,
            copy::case(DIR, "strategy", story.trace.strategy.label(), lang),
        )]
    }

    /// Toggles the flip rule and re-runs the sort.
    fn turn(story: &mut Story<Self>, index: usize) {
        if index != 0 {
            return;
        }
        let example = story.example();
        let strategy = story.trace.strategy.toggled();
        story.trace = ReversalRun::new(example, strategy);
    }

    /// The numbers this tick has: the blocks, the gaps, the flip's span, and
    /// the readings the panel and the two footer lines quote.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let run = &story.trace;
        let trace = &run.trace;
        let tick = tick.min(trace.timeline_len().saturating_sub(1));
        let blocks = trace.state_at(tick);
        let step = trace.step_at(tick);
        let count = blocks.len();
        let breaks = reversal::breakpoints(blocks);
        let home = blocks
            .iter()
            .enumerate()
            .filter(|(index, value)| **value as usize == index + 1)
            .count();
        let moves = trace.moves_at(tick);
        let steps = trace.steps().len();
        let best = trace.optimal();

        scene_figure::num(vars, "count", count as f64);
        scene_figure::num(vars, "breaks", breaks as f64);
        scene_figure::num(vars, "home", home as f64);
        scene_figure::num(vars, "moves", moves as f64);
        scene_figure::num(vars, "steps", steps as f64);
        scene_figure::num(vars, "best", best as f64);

        let mode = copy::say(DIR, "mode", lang, vars);
        scene_figure::text(vars, "mode", &mode);
        scene_figure::text(vars, "strategy", run.strategy.label());

        let (rho_from, rho_to) =
            step.map_or((1, 1), |step| (step.from + 1, step.to + 1));
        scene_figure::num(vars, "rho_from", rho_from as f64);
        scene_figure::num(vars, "rho_to", rho_to as f64);
        let (before, after) = step.map_or((breaks, breaks), |step| {
            (step.breaks_before, step.breaks_after)
        });
        scene_figure::num(vars, "before", before as f64);
        scene_figure::num(vars, "after", after as f64);

        let row = copy::chain_of(
            DIR,
            "row",
            "item",
            lang,
            blocks.iter().map(|value| Var::Num(f64::from(*value))),
            vars,
        );
        scene_figure::text(vars, "row", &row);

        let bracket = match step {
            Some(_) => copy::say(DIR, "bracket", lang, vars),
            None => String::new(),
        };
        scene_figure::text(vars, "bracket", &bracket);

        // One record per block: its number, whether it is home, and whether the
        // flip just made turned it. The ink is the figure's pick.
        let bars: Vec<Record> = blocks
            .iter()
            .enumerate()
            .map(|(index, value)| {
                let in_place = *value as usize == index + 1;
                let in_span =
                    step.is_some_and(|step| index >= step.from && index <= step.to);
                record([
                    ("value", Var::Num(f64::from(*value))),
                    ("in_place", flag(in_place)),
                    ("in_span", flag(in_span)),
                ])
            })
            .collect();
        vars.insert("blocks".to_owned(), Var::Records(bars));

        // Gap `at` sits before block `at`; the last gap sits after the row.
        let mut break_marks = Vec::new();
        let mut join_marks = Vec::new();
        for (at, broken) in reversal::gap_is_break(blocks).into_iter().enumerate() {
            let mark = record([("at", Var::Num(at as f64))]);
            if broken {
                break_marks.push(mark);
            } else {
                join_marks.push(mark);
            }
        }
        vars.insert("break_marks".to_owned(), Var::Records(break_marks));
        vars.insert("join_marks".to_owned(), Var::Records(join_marks));

        let span: Vec<Record> = step
            .map(|step| {
                record([
                    ("from", Var::Num(step.from as f64)),
                    ("to", Var::Num(step.to as f64)),
                ])
            })
            .into_iter()
            .collect();
        vars.insert("span".to_owned(), Var::Records(span));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::figure_check::{audit, number_of};
    use crate::scene::Driver;

    #[test]
    fn the_figure_and_its_script_are_whole() {
        audit::<Reversal>();
    }

    /// Five rows, and the panel's best is the run's own optimum.
    #[test]
    fn the_panel_quotes_the_run_and_the_best() {
        let story = State::at(0);
        let last = story.timeline_len() - 1;
        let lines = story.stats(last, Lang::Zh);
        assert_eq!(lines.len(), 5);
        let vars = Reversal::vars(&story, last, Lang::Zh);
        assert_eq!(number_of(&vars, "best"), story.trace.trace.optimal() as f64);
        assert_eq!(
            number_of(&vars, "steps"),
            story.trace.trace.steps().len() as f64
        );
        assert_eq!(number_of(&vars, "moves"), number_of(&vars, "steps"));
    }

    /// The row the reader sees changes with the tick, not only its captions.
    #[test]
    fn the_picture_follows_the_tick() {
        let story = State::at(0);
        let words = |tick: usize| -> Vec<String> {
            Reversal::still(&story, tick, Lang::Zh)
                .labels
                .into_iter()
                .map(|label| label.text)
                .collect()
        };
        assert_ne!(words(0), words(1));
        assert_ne!(words(1), words(2));
        assert_ne!(words(0), words(story.timeline_len() - 1));
    }

    /// The greedy lecture row spends three flips without removing a breakpoint.
    #[test]
    fn the_greedy_row_wastes_three_flips() {
        let story = State::at(0);
        let wasted = (1..story.timeline_len())
            .filter(|tick| Reversal::stage(&story.trace, *tick) == Some("wasted"))
            .count();
        assert_eq!(wasted, 3);
    }

    /// The rule is a dial: toggling re-runs the sort, and the replay stays
    /// inside the new trace.
    #[test]
    fn the_flip_rule_dial_reruns_the_sort() {
        let mut story = State::at(0);
        assert_eq!(story.timeline_len(), 6);
        story.turn(0);
        assert_eq!(story.timeline_len(), 3);
        story.turn(0);
        assert_eq!(story.timeline_len(), 6);
    }
}
