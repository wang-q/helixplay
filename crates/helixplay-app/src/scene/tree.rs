//! Distance-based tree building, recorded as replayable merge steps.
//!
//! Only UPGMA is wired up: it produces an ultrametric tree, so a dendrogram
//! draws straight from the merge heights and the demo can show the distance
//! matrix shrinking next to the tree growing. The clustering itself is
//! `helixplay_core::tree`; what stays here is which specimens the reader can
//! open, the two dials that shape the tree, and the numbers each tick hands the
//! drawing. Every mark — the matrix, the dendrogram, the taxa names and the
//! caption — is placed by `assets/scenes/tree/figure.hxs`.

use helixlang::{Record, Var, Vars, record};
use helixplay_core::tree::{DistanceModel, Linkage, TreeExample, TreeTrace};

use crate::cli::Options;
use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{Category, Knob, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// Directory under `assets/scenes/` that holds this screen's figure and words.
const DIR: &str = "tree";

/// A matrix and a tree side by side: one picture, with no footer under it.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Tree, Category::Phylogeny, PAGE);

/// The first dial: how two sequences are compared.
const KNOB_DISTANCE: Phrase = Phrase::asset(DIR, "knob.distance");
/// The second dial: how a joined cluster is measured against the others.
const KNOB_LINKAGE: Phrase = Phrase::asset(DIR, "knob.linkage");

/// The phylogeny screen.
pub struct Tree;

/// One specimen, its run, and the page its figure is drawn on.
pub type State = Story<Tree>;

/// A specimen's clustering, and the linkage rule that produced it.
///
/// The trace already carries its distance model; the rule is the reader's
/// setting, so it travels beside the trace to survive a change of specimen.
pub struct Run {
    /// The merge steps this screen replays.
    pub trace: TreeTrace,
    /// The rule the run was clustered with.
    pub linkage: Linkage,
}

impl Model for Tree {
    type Trace = Run;
    type Example = TreeExample;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Tree;
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Tree));
    // The matrix is a board of `width²` cells and the tree grows a node per
    // merge, so the list of text runs is the walk's, not a fixed pool.
    const POOL: Pool = Pool::Grows;
    // Three merges, and each one rearranges the whole drawing: two seconds per
    // merge, because the eye needs to find the branch that moved.
    const SPEED: f32 = 0.5;

    runs!(
        |example| Run {
            trace: example.trace(DistanceModel::P, Linkage::Average),
            linkage: Linkage::Average,
        },
        |run| run.trace.merge_count() + 1
    );

    /// A switch of specimen keeps both dials: they are the reader's, not the
    /// specimen's, and `--distance` / `--linkage` stay in force the same way.
    fn retrace(example: &'static Self::Example, previous: &Self::Trace) -> Self::Trace {
        Run {
            trace: example.trace(previous.trace.model, previous.linkage),
            linkage: previous.linkage,
        }
    }

    /// The command line opens on its own model and rule, when it names them.
    fn open(story: &mut Story<Self>, options: &Options) {
        let model = match options
            .distance
            .as_deref()
            .map(str::to_ascii_lowercase)
            .as_deref()
        {
            Some("jc") | Some("jukes-cantor") => DistanceModel::JukesCantor,
            _ => DistanceModel::P,
        };
        let linkage = match options
            .linkage
            .as_deref()
            .map(str::to_ascii_lowercase)
            .as_deref()
        {
            Some("single") | Some("min") => Linkage::Single,
            Some("complete") | Some("max") => Linkage::Complete,
            _ => Linkage::Average,
        };
        story.trace = Run {
            trace: story.example().trace(model, linkage),
            linkage,
        };
    }

    /// Every tick is one merge.
    fn stage(_trace: &Self::Trace, _tick: usize) -> Option<&'static str> {
        Some("merge")
    }

    /// The bag the figure and the panel share: the matrix's cells, the clusters
    /// it still holds, the nodes and branches of the tree so far, and the
    /// numbers the caption and the panel spell.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let run = &story.trace;
        let trace = &run.trace;
        let count = trace.merge_count();
        let tick = tick.min(count);
        let step = trace.steps.get(tick);
        let taxa = trace.leaves.len().max(1);
        let width = step.map_or(1, |step| step.active.len());
        let span = heat_span(trace);

        scene_figure::num(vars, "n", taxa as f64);
        scene_figure::num(vars, "width", width as f64);
        scene_figure::num(vars, "count", count as f64);
        scene_figure::num(vars, "done", tick as f64);
        scene_figure::num(vars, "span", span);
        scene_figure::num(vars, "max_height", max_height(trace));
        scene_figure::text(
            vars,
            "model",
            copy::sentence(DIR, model_word(trace.model), lang),
        );
        scene_figure::text(
            vars,
            "linkage",
            copy::sentence(DIR, linkage_word(run.linkage), lang),
        );

        // The pair the caption names, when there is one. At the root there is
        // no next merge, so the names repeat the root's own label: the caption
        // then reads `cap.root` and never asks for them, but the audit fills
        // every part of the stage's line on every tick.
        match step {
            Some(step) => {
                scene_figure::num(vars, "distance", step.distance);
                scene_figure::num(vars, "height", step.height);
                scene_figure::text(vars, "left", &cluster_name(trace, step.left, lang));
                scene_figure::text(
                    vars,
                    "right",
                    &cluster_name(trace, step.right, lang),
                );
            }
            None => {
                scene_figure::text(
                    vars,
                    "distance",
                    copy::sentence(DIR, "distance.none", lang),
                );
                scene_figure::num(vars, "height", max_height(trace));
                let root = cluster_name(trace, trace.root, lang);
                scene_figure::text(vars, "left", &root);
                scene_figure::text(vars, "right", &root);
            }
        }
        let caption = copy::key_of("cap", if step.is_some() { "merge" } else { "root" });
        scene_figure::word(vars, "caption", &caption);

        let pair = step.map(|step| {
            (
                step.active.iter().position(|node| *node == step.left),
                step.active.iter().position(|node| *node == step.right),
            )
        });

        let matrix: Vec<f32> = step
            .map(|step| step.matrix.clone())
            .unwrap_or_else(|| vec![0.0]);
        let mut cells = Vec::with_capacity(width * width);
        for row in 0..width {
            for col in 0..width {
                let value = matrix[row * width + col];
                cells.push(record([
                    ("row", Var::Num(row as f64)),
                    ("col", Var::Num(col as f64)),
                    ("value", Var::Num(f64::from(value))),
                    ("heat", Var::Num(f64::from(value / span))),
                    ("chosen", scene_figure::flag(is_chosen(pair, row, col))),
                    ("diag", scene_figure::flag(row == col)),
                ]));
            }
        }
        vars.insert("cells".to_owned(), Var::Records(cells));

        let rows: Vec<Record> = (0..width)
            .map(|index| {
                let node = step.map_or(trace.root, |step| step.active[index]);
                record([
                    ("row", Var::Num(index as f64)),
                    ("label", Var::Text(cluster_name(trace, node, lang))),
                    ("chosen", scene_figure::flag(is_picked(pair, index))),
                ])
            })
            .collect();
        vars.insert("rows".to_owned(), Var::Records(rows));

        let parents = parents_of(trace);
        let nodes: Vec<Record> = (0..trace.nodes.len())
            .filter(|index| visible(trace, *index, tick))
            .map(|index| {
                let node = &trace.nodes[index];
                record([
                    ("mean", Var::Num(f64::from(mean_leaf(trace, index)))),
                    ("height", Var::Num(f64::from(node.height))),
                    ("leaf", scene_figure::flag(node.leaf.is_some())),
                    ("fresh", scene_figure::flag(fresh(node, tick))),
                ])
            })
            .collect();
        vars.insert("nodes".to_owned(), Var::Records(nodes));

        let edges: Vec<Record> = (0..trace.nodes.len())
            .filter(|index| {
                visible(trace, *index, tick) && trace.nodes[*index].leaf.is_none()
            })
            .filter_map(|index| {
                let parent = parents[index]?;
                let node = &trace.nodes[index];
                Some(record([
                    ("mean", Var::Num(f64::from(mean_leaf(trace, index)))),
                    ("parent_mean", Var::Num(f64::from(mean_leaf(trace, parent)))),
                    ("height", Var::Num(f64::from(node.height))),
                    (
                        "parent_height",
                        Var::Num(f64::from(trace.nodes[parent].height)),
                    ),
                    ("fresh", scene_figure::flag(fresh(node, tick))),
                ]))
            })
            .collect();
        vars.insert("edges".to_owned(), Var::Records(edges));

        let leaves: Vec<Record> = (0..taxa)
            .map(|index| {
                let hot = step.is_some_and(|step| {
                    trace.descendants(step.left).contains(&index)
                        || trace.descendants(step.right).contains(&index)
                });
                record([
                    ("index", Var::Num(index as f64)),
                    ("name", Var::Text(trace.leaves[index].clone())),
                    ("hot", scene_figure::flag(hot)),
                ])
            })
            .collect();
        vars.insert("leaves".to_owned(), Var::Records(leaves));
    }

    /// The two settings, as two buttons: the distance model, then the merge rule.
    fn knobs(story: &Story<Self>, lang: Lang) -> Vec<Knob> {
        let run = &story.trace;
        vec![
            Knob::new(
                KNOB_DISTANCE,
                copy::sentence(DIR, model_word(run.trace.model), lang),
            ),
            Knob::new(
                KNOB_LINKAGE,
                copy::sentence(DIR, linkage_word(run.linkage), lang),
            ),
        ]
    }

    /// Pressing a dial steps it and re-clusters the specimen.
    fn turn(story: &mut Story<Self>, index: usize) {
        let (mut model, mut linkage) = (story.trace.trace.model, story.trace.linkage);
        match index {
            0 => {
                model = match model {
                    DistanceModel::P => DistanceModel::JukesCantor,
                    DistanceModel::JukesCantor => DistanceModel::P,
                }
            }
            1 => {
                linkage = match linkage {
                    Linkage::Average => Linkage::Single,
                    Linkage::Single => Linkage::Complete,
                    Linkage::Complete => Linkage::Average,
                }
            }
            _ => return,
        }
        story.trace = Run {
            trace: story.example().trace(model, linkage),
            linkage,
        };
    }
}

/// The copy key naming a distance model.
fn model_word(model: DistanceModel) -> &'static str {
    match model {
        DistanceModel::P => "distance.p",
        DistanceModel::JukesCantor => "distance.jc",
    }
}

/// The copy key naming a linkage rule.
fn linkage_word(linkage: Linkage) -> &'static str {
    match linkage {
        Linkage::Average => "linkage.average",
        Linkage::Single => "linkage.single",
        Linkage::Complete => "linkage.complete",
    }
}

/// Largest distance in the initial matrix, used to normalize the heat map.
fn heat_span(trace: &TreeTrace) -> f32 {
    trace.initial.iter().copied().fold(0.0, f32::max).max(1e-6)
}

/// Height that maps to the top of the dendrogram.
fn max_height(trace: &TreeTrace) -> f32 {
    trace.max_height().max(1e-6)
}

/// Whether matrix cell `(row, col)` is one of the pair about to merge.
fn is_chosen(
    pair: Option<(Option<usize>, Option<usize>)>,
    row: usize,
    col: usize,
) -> bool {
    match pair {
        Some((Some(left), Some(right))) => {
            (row == left && col == right) || (row == right && col == left)
        }
        _ => false,
    }
}

/// Whether matrix row `index` is one of the pair about to merge.
fn is_picked(pair: Option<(Option<usize>, Option<usize>)>, index: usize) -> bool {
    match pair {
        Some((Some(left), Some(right))) => index == left || index == right,
        _ => false,
    }
}

/// Whether a node is on the page at `tick`: every leaf, and every join already made.
fn visible(trace: &TreeTrace, node: usize, tick: usize) -> bool {
    let node = &trace.nodes[node];
    node.leaf.is_some() || node.born < tick
}

/// Whether a node was made by the merge this tick is about to show.
fn fresh(node: &helixplay_core::tree::Node, tick: usize) -> bool {
    node.leaf.is_none() && node.born + 1 == tick
}

/// The index of each node's parent; `None` for the root.
fn parents_of(trace: &TreeTrace) -> Vec<Option<usize>> {
    let mut parents = vec![None; trace.nodes.len()];
    for (index, node) in trace.nodes.iter().enumerate() {
        for child in [node.left, node.right].into_iter().flatten() {
            parents[child] = Some(index);
        }
    }
    parents
}

/// Mean index of a node's leaves: where the node sits along the leaf axis.
fn mean_leaf(trace: &TreeTrace, node: usize) -> f32 {
    let leaves = trace.descendants(node);
    if leaves.is_empty() {
        return 0.0;
    }
    leaves.iter().map(|index| *index as f32).sum::<f32>() / leaves.len() as f32
}

/// The name shown for a cluster: the members when there are one or two,
/// otherwise the cluster size, so wide clusters stay inside the gutter.
fn cluster_name(trace: &TreeTrace, node: usize, lang: Lang) -> String {
    let leaves = trace.descendants(node);
    let mut vars = Vars::new();
    match leaves.as_slice() {
        [only] => {
            scene_figure::text(&mut vars, "a", &trace.leaves[*only]);
            copy::say(DIR, "cluster.one", lang, &vars)
        }
        [first, second] => {
            scene_figure::text(&mut vars, "a", &trace.leaves[*first]);
            scene_figure::text(&mut vars, "b", &trace.leaves[*second]);
            copy::say(DIR, "cluster.pair", lang, &vars)
        }
        members => {
            scene_figure::num(&mut vars, "size", members.len() as f64);
            copy::say(DIR, "cluster.many", lang, &vars)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::figure_check::{audit, labels_of, number_of, rows_of, vars_at, word_of};
    use crate::scene::Driver;
    use crate::scene_phase::Phase;

    fn number(vars: &Vars, name: &str) -> f64 {
        match vars.get(name) {
            Some(Var::Num(value)) => *value,
            other => panic!("`{name}` is {other:?}, not a number"),
        }
    }

    /// The shell's checks: every tick in a stage, every sentence in the files,
    /// every mark on the page, the pool as declared.
    #[test]
    fn every_claim_the_page_makes_holds() {
        audit::<Tree>();
    }

    /// UPGMA joins until one root is left, and never comes back down.
    #[test]
    fn merges_run_until_one_root() {
        let story = Story::<Tree>::at(1);
        let trace = &story.trace.trace;
        assert_eq!(trace.merge_count(), trace.leaves.len() - 1);
        let heights: Vec<f32> = trace.steps.iter().map(|step| step.height).collect();
        assert!(
            heights.windows(2).all(|pair| pair[0] <= pair[1] + 1e-6),
            "{heights:?}"
        );
        assert_eq!(story.timeline_len(), trace.merge_count() + 1);
    }

    /// The matrix loses a row and a column at every merge; the tree gains one
    /// node and one branch.
    #[test]
    fn the_matrix_shrinks_as_the_tree_grows() {
        let story = Story::<Tree>::at(0);
        let taxa = story.trace.trace.leaves.len();
        for tick in 0..story.timeline_len() {
            let vars = vars_at(&story, tick);
            let width = number(&vars, "width") as usize;
            assert_eq!(rows_of(&vars, "cells").len(), width * width);
            assert_eq!(rows_of(&vars, "rows").len(), width);
            assert_eq!(rows_of(&vars, "leaves").len(), taxa);
        }

        let first = vars_at(&story, 0);
        assert_eq!(rows_of(&first, "nodes").len(), taxa);
        assert!(rows_of(&first, "edges").is_empty());

        let last = vars_at(&story, story.timeline_len() - 1);
        assert_eq!(rows_of(&last, "nodes").len(), 2 * taxa - 1);
        // Every join but the root hangs from a parent: the root has no branch.
        assert_eq!(rows_of(&last, "edges").len(), taxa - 2);
    }

    /// The pair about to merge is lit on both row labels and both cells.
    #[test]
    fn the_next_pair_is_warm_on_the_matrix() {
        let story = Story::<Tree>::at(1);
        for tick in 0..story.trace.trace.merge_count() {
            let vars = vars_at(&story, tick);
            let rows = rows_of(&vars, "rows");
            let cells = rows_of(&vars, "cells");
            let warm_rows = rows
                .iter()
                .filter(|row| number_of(row, "chosen") > 0.0)
                .count();
            let warm_cells = cells
                .iter()
                .filter(|cell| number_of(cell, "chosen") > 0.0)
                .count();
            assert_eq!(warm_rows, 2, "tick {tick}");
            assert_eq!(warm_cells, 2, "tick {tick}");
        }
    }

    /// Every tick is a merge, before and at the root.
    #[test]
    fn every_tick_is_a_merge() {
        let story = Story::<Tree>::at(0);
        for tick in 0..story.timeline_len() {
            assert_eq!(Tree::stage(&story.trace, tick), Some("merge"));
            assert_eq!(story.phase(tick), Phase::Merge);
        }
    }

    /// Four rows, and the distance gives way to a dash when no merge is left.
    #[test]
    fn the_panel_has_four_rows() {
        let story = Story::<Tree>::at(0);
        let count = story.trace.trace.merge_count();
        for tick in 0..=count {
            let rows = story.stats(tick, Lang::Zh);
            assert_eq!(rows.len(), 4, "{rows:?}");
            assert!(rows.iter().all(|row| !row.trim().is_empty()), "{rows:?}");
        }
        assert!(matches!(
            vars_at(&story, count).get("distance"),
            Some(Var::Text(_))
        ));
        assert!(matches!(
            vars_at(&story, 0).get("distance"),
            Some(Var::Num(_))
        ));
    }

    /// The caption names the merge on every tick but the last, which names the
    /// root instead.
    #[test]
    fn the_caption_follows_the_step() {
        let story = Story::<Tree>::at(0);
        let count = story.trace.trace.merge_count();
        for tick in 0..count {
            assert_eq!(
                word_of(&vars_at(&story, tick), "caption"),
                copy::key_of("cap", "merge")
            );
        }
        assert_eq!(
            word_of(&vars_at(&story, count), "caption"),
            copy::key_of("cap", "root")
        );
    }

    /// Two dials, each stepping its own list, and neither touching the other.
    #[test]
    fn the_dials_step_one_list_each() {
        let mut story = Story::<Tree>::at(0);
        let knobs = story.knobs(Lang::Zh);
        assert_eq!(knobs.len(), 2);

        story.turn(0);
        assert_eq!(story.trace.trace.model, DistanceModel::JukesCantor);
        assert_eq!(story.trace.linkage, Linkage::Average);

        story.turn(1);
        assert_eq!(story.trace.linkage, Linkage::Single);
        story.turn(1);
        assert_eq!(story.trace.linkage, Linkage::Complete);
        story.turn(1);
        assert_eq!(story.trace.linkage, Linkage::Average);

        story.turn(0);
        assert_eq!(story.trace.trace.model, DistanceModel::P);
    }

    /// The dials survive a change of specimen.
    #[test]
    fn a_new_specimen_keeps_both_dials() {
        let mut story = Story::<Tree>::at(0);
        story.turn(0);
        story.turn(1);
        let (model, linkage) = (story.trace.trace.model, story.trace.linkage);
        story.next_example();
        assert_eq!(story.trace.trace.model, model);
        assert_eq!(story.trace.linkage, linkage);
    }

    /// A new model redraws the matrix: the heat map and its numbers move.
    #[test]
    fn another_model_redraws_the_picture() {
        let mut story = Story::<Tree>::at(0);
        let plain = labels_of(&Tree::still(&story, 0, Lang::Zh));
        story.turn(0);
        let corrected = labels_of(&Tree::still(&story, 0, Lang::Zh));
        assert_ne!(plain, corrected);
    }
}
