//! RNA folding: how one sequence pairs with itself, drawn as arcs.
//!
//! The screen shows the two branches of the recurrence as geometry: either base
//! `j` is boxed (it stays unpaired) or an arc runs from some `k` to `j`. The
//! candidates are dashed, the winner is solid, and a bracket under the row names
//! the stretch being solved. The drawing, its layout included, is
//! `assets/scenes/rna/figure.hxs`; this file hands over the bases, the arcs, the
//! candidate scores and this tick's numbers, and nothing that is a coordinate.

use helixlang::{Record, Var, Vars, record};
use helixplay_core::rna::{
    self, MIN_LOOP, Objective, PairRule, RnaCandidate, RnaMove, RnaTrace, Scoring,
    TraceStep, energy,
};

use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{Category, Knob, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// Directory under `assets/scenes/` that holds this screen's figure and words.
const DIR: &str = "rna";

/// The row, its arcs and the three readings: the page keeps a footer band.
const PAGE: Template = Template::FigureCaption;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Rna, Category::Multiple, PAGE);

/// The folding screen.
pub struct Rna;

/// One specimen, its run, the scoring table it is folded under, and the page.
pub type State = Story<Rna>;

impl Model for Rna {
    type Trace = RnaTrace;
    type Example = rna::RnaExample;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Rna;
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Rna));
    // The belly of the screen is fixed per specimen: `2n + 3` runs (one letter
    // and one number per base, plus the three footer lines). The arcs are marks,
    // not words, so they do not enter the pool.
    const POOL: Pool = Pool::Same;

    runs!(
        |example| example.trace(Scoring {
            rule: PairRule::Wobble,
            objective: Objective::Pairs,
        }),
        |trace| trace.timeline_len()
    );

    /// A switch of specimen keeps the scoring table: the dial is the reader's,
    /// not the specimen's, so the next sequence is folded under the same prices.
    fn retrace(example: &'static Self::Example, previous: &Self::Trace) -> Self::Trace {
        example.trace(previous.scoring)
    }

    /// Fill comes first, then the traceback; which branch of the cell won is
    /// part of the stage so the footer's line is the file's.
    fn stage(trace: &Self::Trace, tick: usize) -> Option<&'static str> {
        let tick = tick.min(trace.timeline_len().saturating_sub(1));
        let fill = trace.fill_steps();
        if fill == 0 {
            return Some("empty");
        }
        let last = fill - 1;
        if tick == last {
            return Some("done");
        }
        if tick < fill {
            if tick == 0 {
                return Some("ask");
            }
            let step = trace.step_at(tick)?;
            return Some(match step.chosen {
                RnaMove::Skip => "fill.skip",
                RnaMove::Pair(_) => "fill.pair",
            });
        }
        let revealed = trace.revealed_steps(tick);
        Some(match trace.trace.get(revealed.saturating_sub(1)) {
            Some(TraceStep::Paired(_, _)) => match trace.scoring.objective {
                Objective::Pairs => "trace.pair.pairs",
                Objective::Energy => "trace.pair.energy",
            },
            Some(TraceStep::Unpaired(_)) => match trace.scoring.objective {
                Objective::Pairs => "trace.skip.pairs",
                Objective::Energy => "trace.skip.energy",
            },
            None => "trace.none",
        })
    }

    /// The bar says what the recurrence is optimizing, in the file's own words.
    fn knobs(story: &Story<Self>, lang: Lang) -> Vec<Knob> {
        vec![Knob::new(
            Phrase::asset(DIR, "knob.goal"),
            goal_label(story, lang),
        )]
    }

    /// Pressing the dial walks the three scoring tables; the run is folded again
    /// under the next one.
    fn turn(story: &mut Story<Self>, index: usize) {
        if index != 0 {
            return;
        }
        let scoring = story.trace.scoring.next();
        story.trace = story.example().trace(scoring);
    }

    /// One tick's facts: the row, the arcs that are up, the candidate arcs that
    /// lost, the bracket of the cell being filled, and the numbers the sentences
    /// and the footer spell.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let tick = tick.min(trace.timeline_len().saturating_sub(1));
        let fill = trace.fill_steps();
        let last = trace.len().saturating_sub(1);
        let total = trace.total();
        let step = trace.step_at(tick);
        let revealed_steps = trace.revealed_steps(tick);
        let pairs = trace.revealed_pairs(tick);
        let settled = trace.settled(tick);
        let last_step = revealed_steps
            .checked_sub(1)
            .and_then(|index| trace.trace.get(index));
        let current = match last_step {
            Some(TraceStep::Paired(left, right)) => Some((*left, *right)),
            _ => None,
        };
        let unpaired_index = match last_step {
            Some(TraceStep::Unpaired(index)) => Some(*index),
            _ => None,
        };
        let folded = trace
            .trace
            .iter()
            .filter(|step| matches!(step, TraceStep::Paired(_, _)))
            .count();
        let running: i32 = pairs
            .iter()
            .map(|(left, right)| energy(trace.bases[*left], trace.bases[*right]))
            .sum();
        let settled_count = settled.iter().filter(|done| **done).count();
        let paired = |index: usize| {
            pairs
                .iter()
                .any(|(left, right)| index == *left || index == *right)
        };

        let skip_value = step
            .and_then(|step| step.candidates.first())
            .map_or(0, |candidate| candidate.value);
        let best_pair = step.and_then(|step| {
            step.candidates
                .iter()
                .filter(|candidate| matches!(candidate.choice, RnaMove::Pair(_)))
                .fold(None, |best: Option<&RnaCandidate>, candidate| match best {
                    Some(best) if !trace.scoring.beats(candidate.value, best.value) => {
                        Some(best)
                    }
                    _ => Some(candidate),
                })
        });
        let mut k = 0usize;
        let mut left = 0i32;
        let mut right = 0i32;
        let mut value = 0i32;
        if let Some(candidate) = best_pair
            && let RnaMove::Pair(pair_k) = candidate.choice
        {
            k = pair_k;
            left = if k > step.map_or(0, |step| step.i) {
                trace.best_of(step.map_or(0, |step| step.i), k - 1)
            } else {
                0
            };
            right =
                trace.best_of(k + 1, step.map_or(0, |step| step.j.saturating_sub(1)));
            value = candidate.value;
        }
        let j = step.map_or(last, |step| step.j);
        let price = if best_pair.is_some() {
            energy(trace.bases[k], trace.bases[j])
        } else if let Some((left, right)) = current {
            energy(trace.bases[left], trace.bases[right])
        } else {
            0
        };
        let i = step.map_or(0, |step| step.i);
        let best = step.map_or(total, |step| step.best);
        let j1 = j.saturating_sub(1);
        let k1 = k.saturating_sub(1);
        let i2 = k + 1;
        let j2 = j.saturating_sub(1);
        let winner = usize::from(
            step.is_some_and(|step| matches!(step.chosen, RnaMove::Pair(_))),
        );

        let finished = fill > 0 && tick == fill - 1;
        let lead = if tick == 0 && !finished {
            match trace.scoring.objective {
                Objective::Pairs => copy::sentence(DIR, "opening.pairs", lang),
                Objective::Energy => copy::sentence(DIR, "opening.energy", lang),
            }
        } else if finished {
            match trace.scoring.objective {
                Objective::Pairs => copy::sentence(DIR, "total.pairs", lang),
                Objective::Energy => copy::sentence(DIR, "total.energy", lang),
            }
        } else {
            ""
        };
        let tail = match step.map(|step| step.chosen) {
            Some(RnaMove::Skip) => copy::sentence(DIR, "tail.skip", lang),
            _ => copy::sentence(DIR, "tail.pair", lang),
        };
        scene_figure::text(vars, "lead", lead);
        scene_figure::text(vars, "tail", tail);
        scene_figure::text(vars, "goal", &goal_label(story, lang));
        scene_figure::text(
            vars,
            "left_base",
            &current.map_or(String::new(), |(left, _)| trace.bases[left].to_string()),
        );
        scene_figure::text(
            vars,
            "right_base",
            &current.map_or(String::new(), |(_, right)| trace.bases[right].to_string()),
        );

        let closing_key = if let Some(step) = step {
            if best_pair.is_some() {
                match (trace.scoring.objective, k > step.i) {
                    (Objective::Pairs, true) => "closing.fill.left.pairs",
                    (Objective::Pairs, false) => "closing.fill.root.pairs",
                    (Objective::Energy, true) => "closing.fill.left.energy",
                    (Objective::Energy, false) => "closing.fill.root.energy",
                }
            } else {
                "closing.no_pair"
            }
        } else if fill == 0 {
            "closing.empty"
        } else {
            "closing.trace"
        };
        scene_figure::word(vars, "closing_key", closing_key);

        scene_figure::num(vars, "i", i as f64);
        scene_figure::num(vars, "j", j as f64);
        scene_figure::num(vars, "j1", j1 as f64);
        scene_figure::num(vars, "k", k as f64);
        scene_figure::num(vars, "k1", k1 as f64);
        scene_figure::num(vars, "i2", i2 as f64);
        scene_figure::num(vars, "j2", j2 as f64);
        scene_figure::num(vars, "best", best as f64);
        scene_figure::num(vars, "skip_value", skip_value as f64);
        scene_figure::num(vars, "left", left as f64);
        scene_figure::num(vars, "right", right as f64);
        scene_figure::num(vars, "value", value as f64);
        scene_figure::num(vars, "price", price as f64);
        scene_figure::num(vars, "last", last as f64);
        scene_figure::num(vars, "total", total as f64);
        scene_figure::num(vars, "loop", MIN_LOOP as f64);
        scene_figure::num(vars, "filled", trace.revealed_cells(tick) as f64);
        scene_figure::num(vars, "steps", fill as f64);
        scene_figure::num(vars, "pairs", pairs.len() as f64);
        scene_figure::num(vars, "folded", folded as f64);
        scene_figure::num(vars, "running", running as f64);
        scene_figure::num(vars, "settled", settled_count as f64);
        scene_figure::num(vars, "winner", winner as f64);
        scene_figure::num(
            vars,
            "index",
            unpaired_index.map_or(0, |index| index + 1) as f64,
        );
        scene_figure::num(vars, "li", current.map_or(0, |(left, _)| left + 1) as f64);
        scene_figure::num(vars, "ri", current.map_or(0, |(_, right)| right + 1) as f64);

        let bases: Vec<Record> = trace
            .bases
            .iter()
            .enumerate()
            .map(|(pos, base)| {
                let inside = step.is_some_and(|step| pos >= step.i && pos <= step.j);
                let lit = if step.is_some() { inside } else { settled[pos] };
                let now =
                    current.is_some_and(|(left, right)| pos == left || pos == right);
                let mark = step.is_some_and(|step| pos == step.i || pos == step.j);
                record([
                    ("pos", Var::Num(pos as f64)),
                    ("letter", Var::Text(base.to_string())),
                    ("ink", Var::Word(base_ink(*base).to_owned())),
                    ("lit", scene_figure::flag(lit)),
                    ("current", scene_figure::flag(now)),
                    ("mark", scene_figure::flag(mark)),
                    (
                        "unpaired",
                        scene_figure::flag(
                            step.is_none() && settled[pos] && !paired(pos),
                        ),
                    ),
                ])
            })
            .collect();
        vars.insert("bases".to_owned(), Var::Records(bases));

        let unpaired: Vec<Record> = (0..trace.bases.len())
            .filter(|pos| step.is_none() && settled[*pos] && !paired(*pos))
            .map(|pos| record([("pos", Var::Num(pos as f64))]))
            .collect();
        vars.insert("unpaired".to_owned(), Var::Records(unpaired));

        let mut arcs: Vec<Record> = Vec::new();
        if let Some(step) = step {
            if let RnaMove::Pair(pair_k) = step.chosen {
                let value = step
                    .candidates
                    .iter()
                    .find(|candidate| candidate.choice == step.chosen)
                    .map_or(step.best, |candidate| candidate.value);
                arcs.push(record([
                    ("i", Var::Num(pair_k as f64)),
                    ("j", Var::Num(step.j as f64)),
                    ("value", Var::Num(value as f64)),
                    ("current", scene_figure::flag(true)),
                ]));
            }
        } else {
            for (left, right) in &pairs {
                arcs.push(record([
                    ("i", Var::Num(*left as f64)),
                    ("j", Var::Num(*right as f64)),
                    (
                        "value",
                        Var::Num(
                            trace.scoring.value(trace.bases[*left], trace.bases[*right])
                                as f64,
                        ),
                    ),
                    (
                        "current",
                        scene_figure::flag(Some((*left, *right)) == current),
                    ),
                ]));
            }
        }
        vars.insert("arcs".to_owned(), Var::Records(arcs));

        let candidates: Vec<Record> = match step {
            Some(step) => step
                .candidates
                .iter()
                .filter_map(|candidate| match candidate.choice {
                    RnaMove::Pair(pair_k) if candidate.choice != step.chosen => {
                        Some(record([
                            ("i", Var::Num(pair_k as f64)),
                            ("j", Var::Num(step.j as f64)),
                            ("value", Var::Num(candidate.value as f64)),
                            ("current", scene_figure::flag(false)),
                        ]))
                    }
                    _ => None,
                })
                .collect(),
            None => Vec::new(),
        };
        vars.insert("candidates".to_owned(), Var::Records(candidates));

        let bracket: Vec<Record> = step
            .map(|step| {
                vec![record([
                    ("i", Var::Num(step.i as f64)),
                    ("j", Var::Num(step.j as f64)),
                ])]
            })
            .unwrap_or_default();
        vars.insert("bracket".to_owned(), Var::Records(bracket));

        let skip_box: Vec<Record> = match step {
            Some(step) if step.chosen == RnaMove::Skip => {
                vec![record([("j", Var::Num(step.j as f64))])]
            }
            _ => Vec::new(),
        };
        vars.insert("skip".to_owned(), Var::Records(skip_box));
    }
}

/// The goal as the bar and the statistics panel name it: the objective, and for
/// counting, the pair rule the fold is allowed to use.
fn goal_label(story: &Story<Rna>, lang: Lang) -> String {
    let mut vars = Vars::new();
    scene_figure::text(&mut vars, "rule", story.trace.scoring.rule.label());
    let key = match story.trace.scoring.objective {
        Objective::Pairs => "goal.pairs",
        Objective::Energy => "goal.energy",
    };
    copy::say(DIR, key, lang, &vars)
}

/// The palette name of a base's own colour.
fn base_ink(base: char) -> &'static str {
    match base {
        'U' => "base_u",
        'C' => "base_c",
        'A' => "base_a",
        'G' => "base_g",
        _ => "text_secondary",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::figure_check;
    use crate::scene::{Driver, Phase};

    #[test]
    fn the_shell_checks_the_figure_and_its_words() {
        figure_check::audit::<Rna>();
    }

    #[test]
    fn the_panel_names_the_cell_the_loop_and_the_cells_filled() {
        let story = Story::<Rna>::at(0);
        let vars = Rna::bag(&story, 0, Lang::En);
        let rows = Rna::stats(&story, 0, Lang::En);
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0], copy::say(DIR, "stat.goal.line", Lang::En, &vars));
        assert_eq!(rows[1], copy::say(DIR, "stat.cell.fill", Lang::En, &vars));
        assert_eq!(rows[2], copy::say(DIR, "stat.loop.line", Lang::En, &vars));
        assert_eq!(rows[3], copy::say(DIR, "stat.filled.line", Lang::En, &vars));
    }

    #[test]
    fn the_stage_names_the_branch_the_cell_took_and_the_phase_follows_it() {
        let story = Story::<Rna>::at(0);
        let trace = &story.trace;
        let fill = trace.fill_steps();
        assert_eq!(Rna::stage(trace, 0), Some("ask"));
        assert_eq!(Rna::phase(trace, 0), Phase::Fill);
        assert_eq!(Rna::stage(trace, fill - 1), Some("done"));
        assert_eq!(Rna::phase(trace, fill - 1), Phase::Fill);
        for tick in 1..fill - 1 {
            let step = trace.step_at(tick).expect("a fill tick");
            let want = match step.chosen {
                RnaMove::Skip => "fill.skip",
                RnaMove::Pair(_) => "fill.pair",
            };
            assert_eq!(Rna::stage(trace, tick), Some(want));
            assert_eq!(Rna::phase(trace, tick), Phase::Fill);
        }
        for tick in fill..trace.timeline_len() {
            let revealed = trace.revealed_steps(tick);
            let want = match trace.trace.get(revealed.saturating_sub(1)) {
                Some(TraceStep::Paired(_, _)) => "trace.pair.pairs",
                Some(TraceStep::Unpaired(_)) => "trace.skip.pairs",
                None => "trace.none",
            };
            assert_eq!(Rna::stage(trace, tick), Some(want));
            assert_eq!(Rna::phase(trace, tick), Phase::Trace);
        }

        let mut priced = Story::<Rna>::at(3);
        Rna::turn(&mut priced, 0);
        assert_eq!(priced.trace.scoring.objective, Objective::Energy);
        let trace = &priced.trace;
        let fill = trace.fill_steps();
        for tick in fill..trace.timeline_len() {
            let revealed = trace.revealed_steps(tick);
            let want = match trace.trace.get(revealed.saturating_sub(1)) {
                Some(TraceStep::Paired(_, _)) => "trace.pair.energy",
                Some(TraceStep::Unpaired(_)) => "trace.skip.energy",
                None => "trace.none",
            };
            assert_eq!(Rna::stage(trace, tick), Some(want));
        }
    }

    #[test]
    fn every_revealed_pair_is_an_arc_and_the_arcs_never_cross() {
        let story = Story::<Rna>::at(2);
        let last = story.timeline_len() - 1;
        let vars = Rna::bag(&story, last, Lang::Zh);
        let arcs = figure_check::rows_of(&vars, "arcs");
        let pairs = story.trace.revealed_pairs(last);
        assert_eq!(arcs.len(), pairs.len());
        let mut drawn: Vec<(usize, usize)> = arcs
            .iter()
            .map(|arc| {
                (
                    figure_check::number_of(arc, "i") as usize,
                    figure_check::number_of(arc, "j") as usize,
                )
            })
            .collect();
        let mut expected = pairs.clone();
        drawn.sort_unstable();
        expected.sort_unstable();
        assert_eq!(drawn, expected);
        for (index, left) in drawn.iter().enumerate() {
            for right in &drawn[index + 1..] {
                let nested = left.0 < right.0 && right.1 < left.1;
                let swapped = right.0 < left.0 && left.1 < right.1;
                let disjoint = left.1 < right.0 || right.1 < left.0;
                assert!(nested || swapped || disjoint, "{left:?} crosses {right:?}");
            }
        }
    }

    #[test]
    fn the_priced_arcs_add_up_to_the_run_total() {
        let mut story = Story::<Rna>::at(3);
        Rna::turn(&mut story, 0);
        let last = story.timeline_len() - 1;
        let vars = Rna::bag(&story, last, Lang::Zh);
        let arcs = figure_check::rows_of(&vars, "arcs");
        let sum: i32 = arcs
            .iter()
            .map(|arc| figure_check::number_of(arc, "value") as i32)
            .sum();
        assert_eq!(sum, story.trace.total());
    }

    #[test]
    fn the_picture_changes_with_the_tick_the_specimen_and_the_dial() {
        let first = Rna::still(&Story::<Rna>::at(0), 0, Lang::Zh);
        let next = Rna::still(&Story::<Rna>::at(0), 1, Lang::Zh);
        assert_ne!(
            figure_check::labels_of(&first),
            figure_check::labels_of(&next)
        );
        let other = Rna::still(&Story::<Rna>::at(1), 0, Lang::Zh);
        assert_ne!(
            figure_check::labels_of(&first),
            figure_check::labels_of(&other)
        );

        let counted = Story::<Rna>::at(3);
        let counted_last = counted.timeline_len() - 1;
        let counted = Rna::still(&counted, counted_last, Lang::Zh);
        let mut priced = Story::<Rna>::at(3);
        Rna::turn(&mut priced, 0);
        let priced_last = priced.timeline_len() - 1;
        let priced = Rna::still(&priced, priced_last, Lang::Zh);
        assert_ne!(
            figure_check::labels_of(&counted),
            figure_check::labels_of(&priced)
        );
    }

    #[test]
    fn a_switch_of_specimen_keeps_the_scoring_table() {
        let mut story = Story::<Rna>::at(0);
        Rna::turn(&mut story, 0);
        let scoring = story.trace.scoring;
        let next = &Rna::examples()[1];
        let trace = Rna::retrace(next, &story.trace);
        assert_eq!(trace.scoring, scoring);
        assert_ne!(trace.scoring, Scoring::default());
    }

    #[test]
    fn the_dial_walks_the_three_tables_and_comes_home() {
        let mut story = Story::<Rna>::at(0);
        assert_eq!(
            story.trace.scoring,
            Scoring {
                rule: PairRule::Wobble,
                objective: Objective::Pairs,
            }
        );
        for _ in 0..3 {
            Rna::turn(&mut story, 0);
        }
        assert_eq!(
            story.trace.scoring,
            Scoring {
                rule: PairRule::Wobble,
                objective: Objective::Pairs,
            }
        );
        assert!(!Rna::knobs(&story, Lang::En)[0].value.trim().is_empty());
    }
}
