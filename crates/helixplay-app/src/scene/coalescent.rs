//! Walking back: a sample's genealogy, merged one pair at a time.
//!
//! Everything else on the shelf treats a tree as the answer. This screen puts
//! the tree at the bottom of the page and asks where it came from: eight
//! sequences out of one population, followed backwards, two lineages merging at
//! a time until one is left. The vertical axis is time walked back, not time
//! passed, so the picture is read bottom-up and the narration says so.
//!
//! The ledger on the right records each merge as it happens: how long the wait
//! was, and which two lineages joined. The two numbers at the bottom put the
//! realisation next to the expectation, because the point is that a single tree
//! is one draw among 1,587,600.
//!
//! The drawing is a file. The scene hands over the leaf slots and names, every
//! merge's place and time, and the ledger rows the walk has reached; the file
//! turns slots into pixels and picks the ink.

use helixlang::{Record, Var, Vars, record};
use helixplay_core::coalescent::{self, Example, Stage, Trace};

use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// The directory the words and the drawing live in.
const DIR: &str = "coalescent";

/// The tree on the left, what every merge cost on the right: a picture and the
/// record it wrote, so a board.
const PAGE: Template = Template::TableSidebar;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Coalescent, Category::Population, PAGE);

/// A sample from one population, walked back to its common ancestor.
pub struct Coalescent;

/// One sample, its run, and the page it is drawn on.
pub type State = Story<Coalescent>;

impl Model for Coalescent {
    type Trace = Trace;
    type Example = Example;

    const SCENE: Scene = Scene::Coalescent;
    const FIGURE: Option<(&'static str, ViewMarker)> =
        Some((DIR, ViewMarker::Coalescent));
    /// The ledger gains a row per merge, so the list has not arrived yet and
    /// the pool says nothing about its length.
    const POOL: Pool = Pool::Grows;
    /// One merge a second: each tick is one line of the ledger.
    const SPEED: f32 = 2.0;

    plan_is_the_page!(Frame);
    runs!(|example| coalescent::trace(example), |trace| trace
        .timeline_len());

    /// Ask, one merge per tick, then the report.
    fn stage(trace: &Trace, tick: usize) -> Option<&'static str> {
        Some(match trace.step(tick).stage {
            Stage::Ask => "ask",
            Stage::Merge => "merge",
            Stage::Report => "report",
        })
    }

    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let example = trace.example;
        let step = trace.step(tick);
        let scale = f64::from(coalescent::SCALE);
        let deepest = trace.step(trace.timeline_len() - 1).depth;
        let merging = (step.stage == Stage::Merge && step.merged > 0)
            .then(|| example.merges[step.merged - 1]);

        // Numbers as they are: the sentences and the statements say how many
        // places to print.
        scene_figure::num(vars, "n", example.sample as f64);
        scene_figure::num(vars, "merges", example.merges.len() as f64);
        scene_figure::num(vars, "merged", step.merged as f64);
        scene_figure::num(vars, "left", step.lineages as f64);
        scene_figure::num(vars, "depth", f64::from(step.depth) / scale);
        scene_figure::num(vars, "deepest", f64::from(deepest) / scale);
        scene_figure::num(vars, "total", f64::from(trace.total()) / scale);
        scene_figure::num(vars, "expected", f64::from(trace.expected_depth()) / scale);
        scene_figure::num(
            vars,
            "expected_total",
            f64::from(trace.expected_total()) / scale,
        );
        scene_figure::num(vars, "histories", trace.histories() as f64);
        scene_figure::num(vars, "hist", trace.histories() as f64 / 10_000.0);
        scene_figure::num(vars, "pairs_all", Example::pairs(example.sample) as f64);
        scene_figure::num(vars, "pairs", Example::pairs(step.lineages + 1) as f64);
        if let Some(entry) = merging {
            scene_figure::num(vars, "wait", f64::from(entry.wait) / scale);
            scene_figure::text(vars, "left_name", &name(example, entry.left));
            scene_figure::text(vars, "right_name", &name(example, entry.right));
        }

        // The two lines under the bill: one from the specimen, the closing one
        // only once the root is reached, and it says "万" for the big sample.
        scene_figure::text(vars, "note", copy::sentence(DIR, "note", lang));
        let closing = if step.stage == Stage::Report {
            copy::case(
                DIR,
                "closing",
                if trace.histories() >= 10_000 {
                    "many"
                } else {
                    "few"
                },
                lang,
            )
        } else {
            ""
        };
        scene_figure::text(vars, "closing", closing);

        // Where every node sits in leaf-slot space: the samples on their own
        // slots, a parent over the middle of its two children. This is the
        // tree's arithmetic, not a coordinate.
        let mut slots = vec![0.0; example.nodes()];
        for (slot, spot) in slots.iter_mut().enumerate().take(example.sample) {
            *spot = slot as f64;
        }
        for merge in example.merges {
            slots[merge.node] = (slots[merge.left] + slots[merge.right]) / 2.0;
        }

        let taken = |node: usize| {
            example.merges[..step.merged]
                .iter()
                .any(|merge| merge.left == node || merge.right == node)
        };
        let leaves: Vec<Record> = (0..example.sample)
            .map(|node| {
                record([
                    ("slot", Var::Num(node as f64)),
                    ("name", Var::Text(name(example, node))),
                    ("taken", scene_figure::flag(taken(node))),
                    (
                        "lit",
                        scene_figure::flag(merging.is_some_and(|merge| {
                            merge.left == node || merge.right == node
                        })),
                    ),
                ])
            })
            .collect();
        vars.insert("leaves".to_owned(), Var::Records(leaves));

        // Every merge of the specimen, with whether it has happened yet: the
        // file keeps the geometry and hides the branches that are not there.
        let root = example.root();
        let joins: Vec<Record> = example
            .merges
            .iter()
            .map(|entry| {
                let shown = trace.exists(tick, entry.node);
                let fresh = merging.is_some_and(|merge| merge.node == entry.node);
                record([
                    ("x", Var::Num(slots[entry.node])),
                    ("left_x", Var::Num(slots[entry.left])),
                    ("right_x", Var::Num(slots[entry.right])),
                    ("when", Var::Num(f64::from(trace.when(entry.node)) / scale)),
                    (
                        "left_when",
                        Var::Num(f64::from(trace.when(entry.left)) / scale),
                    ),
                    (
                        "right_when",
                        Var::Num(f64::from(trace.when(entry.right)) / scale),
                    ),
                    ("shown", scene_figure::flag(shown)),
                    ("fresh", scene_figure::flag(fresh)),
                    ("root", scene_figure::flag(shown && entry.node == root)),
                ])
            })
            .collect();
        vars.insert("joins".to_owned(), Var::Records(joins));

        // The ledger only carries the merges that have happened: a row that has
        // not arrived is not a blank line, it is no line.
        let ledger: Vec<Record> = example
            .merges
            .iter()
            .take(step.merged)
            .enumerate()
            .map(|(index, entry)| {
                record([
                    ("row", Var::Num((index + 1) as f64)),
                    ("name", Var::Text(name(example, entry.node))),
                    ("wait", Var::Num(f64::from(entry.wait) / scale)),
                    ("left", Var::Text(name(example, entry.left))),
                    ("right", Var::Text(name(example, entry.right))),
                    ("current", scene_figure::flag(index + 1 == step.merged)),
                ])
            })
            .collect();
        vars.insert("ledger".to_owned(), Var::Records(ledger));
    }
}

/// Name of a node as the ledger prints it: samples are `S1..`, merges `M1..`.
fn name(example: &Example, node: usize) -> String {
    if node < example.sample {
        format!("S{}", node + 1)
    } else {
        format!("M{}", node - example.sample + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::figure_check::{audit, labels_of, number_of, rows_of, text_of, vars_at};
    use crate::scene::Driver;

    fn number(vars: &Vars, name: &str) -> f64 {
        match vars.get(name) {
            Some(Var::Num(value)) => *value,
            other => panic!("`{name}` is {other:?}, not a number"),
        }
    }

    #[test]
    fn the_shell_holds() {
        audit::<Coalescent>();
    }

    #[test]
    fn the_walk_climbs_one_merge_a_tick() {
        let story = State::at(0);
        let trace = &story.trace;
        let merges = trace.example.merges.len();
        assert_eq!(story.timeline_len(), merges + 2);
        let mut last = -1.0;
        for tick in 0..story.timeline_len() {
            let vars = vars_at(&story, tick);
            let joins = rows_of(&vars, "joins");
            assert_eq!(joins.len(), merges);
            let shown: f64 = joins.iter().map(|join| number_of(join, "shown")).sum();
            assert_eq!(shown, trace.step(tick).merged as f64, "tick {tick}");
            let depth = number(&vars, "depth");
            assert!(depth >= last, "tick {tick}: depth fell from {last}");
            last = depth;
            let leaves = rows_of(&vars, "leaves");
            assert_eq!(leaves.len(), trace.example.sample);
            let lit: f64 = leaves.iter().map(|leaf| number_of(leaf, "lit")).sum();
            // A merge lights the sample leaves among its two children; the other
            // side may already be a merge node.
            let want = match trace.step(tick).merged {
                0 => 0.0,
                merged => {
                    let entry = trace.example.merges[merged - 1];
                    [entry.left, entry.right]
                        .iter()
                        .filter(|node| **node < trace.example.sample)
                        .count() as f64
                }
            };
            assert_eq!(lit, want, "tick {tick}: a merge lights its leaf children");
        }
        // The root stands highest, and the deepest number is the root's time.
        let vars = vars_at(&story, story.timeline_len() - 1);
        assert_eq!(number(&vars, "depth"), number(&vars, "deepest"));
        let joins = rows_of(&vars, "joins");
        let top = joins
            .iter()
            .map(|join| number_of(join, "when"))
            .fold(f64::MIN, f64::max);
        assert_eq!(top, number(&vars, "deepest"));
    }

    #[test]
    fn a_parent_sits_over_its_two_children() {
        let story = State::at(0);
        let vars = vars_at(&story, story.timeline_len() - 1);
        for join in rows_of(&vars, "joins") {
            let middle =
                (number_of(&join, "left_x") + number_of(&join, "right_x")) / 2.0;
            assert_eq!(number_of(&join, "x"), middle);
            assert!(number_of(&join, "when") > number_of(&join, "left_when"));
            assert!(number_of(&join, "when") > number_of(&join, "right_when"));
        }
    }

    #[test]
    fn the_ledger_grows_with_the_walk() {
        let story = State::at(0);
        let trace = &story.trace;
        for tick in 0..story.timeline_len() {
            let vars = vars_at(&story, tick);
            let rows = rows_of(&vars, "ledger");
            let merged = trace.step(tick).merged;
            assert_eq!(rows.len(), merged, "tick {tick}");
            for (row, entry) in rows.iter().zip(&trace.example.merges[..merged]) {
                let want = f64::from(entry.wait) / f64::from(coalescent::SCALE);
                assert_eq!(number_of(row, "wait"), want);
            }
            let current: f64 = rows.iter().map(|row| number_of(row, "current")).sum();
            assert_eq!(current, if merged > 0 { 1.0 } else { 0.0 });
        }
    }

    #[test]
    fn the_panel_keeps_four_rows_at_every_tick() {
        let story = State::at(0);
        for tick in 0..story.timeline_len() {
            for lang in [Lang::Zh, Lang::En] {
                assert_eq!(story.stats(tick, lang).len(), 4);
            }
        }
    }

    #[test]
    fn the_phases_follow_the_stages() {
        let story = State::at(0);
        let last = story.timeline_len() - 1;
        assert_eq!(Coalescent::stage(&story.trace, 0), Some("ask"));
        assert_eq!(Coalescent::stage(&story.trace, 1), Some("merge"));
        assert_eq!(Coalescent::stage(&story.trace, last), Some("report"));
        for tick in 0..story.timeline_len() {
            assert_eq!(story.phase(tick), crate::scene::Phase::Trace);
        }
    }

    #[test]
    fn the_picture_follows_the_tick_and_the_specimen() {
        let story = State::at(0);
        let first = labels_of(&Coalescent::still(&story, 0, Lang::Zh));
        let merging = labels_of(&Coalescent::still(&story, 1, Lang::Zh));
        assert_ne!(first, merging, "the first merge must arrive on screen");
        let last = labels_of(&Coalescent::still(
            &story,
            story.timeline_len() - 1,
            Lang::Zh,
        ));
        assert!(
            last.len() > first.len(),
            "the ledger gains a line per merge"
        );
        let four = labels_of(&Coalescent::still(&State::at(1), 0, Lang::Zh));
        assert_ne!(first, four, "the four-lineage sample names four leaves");
        // The closing line only speaks at the report.
        assert_eq!(text_of(&vars_at(&story, 0), "closing"), "");
        assert!(
            !text_of(&vars_at(&story, story.timeline_len() - 1), "closing").is_empty()
        );
    }
}
