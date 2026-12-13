//! The taxonomy tree: one name's lineage, then the tree a few names share.
//!
//! The drawing is a left-to-right tree whose horizontal axis is the number of
//! ranks between a node and the root. The first act walks one lineage up that
//! axis one node at a time; the second lets the other lineages meet it; the
//! third cuts across one rank; the fourth removes every one-child chain, which
//! is why the picture on a poster has nothing left but forks and leaves.
//!
//! The whole picture — the two ends of the depth axis, the leaf pitch, the
//! labels' two sizes, the rings of a cut, the hairline that counts the climb —
//! is `assets/scenes/taxonomy/figure.hxs`, and every word is the directory's
//! copy file. What travels from here is one tick's data: each visible node's
//! slot on the leaf axis and its depth, each branch's two ends, the nodes that
//! carry a name, the ranks the last acts read, and the numbers the sentences
//! spell.

use helixlang::{Record, Var, Vars, record};
use helixplay_core::taxonomy::{OnScreen, TaxExample, Trace};

use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// This screen's copy and figure directory, `assets/scenes/taxonomy/`.
const DIR: &str = "taxonomy";

/// One tree on the whole page, with no footer under it.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Taxonomy, Category::Phylogeny, PAGE);

/// The taxonomy screen.
pub struct Taxonomy;

/// The open specimen and its run.
pub type State = Story<Taxonomy>;

impl Model for Taxonomy {
    type Trace = Trace;
    type Example = TaxExample;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Taxonomy;
    /// The whole picture is the file, so nothing is drawn here.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Taxonomy));
    /// Nodes appear with the climb and chains leave with the pruning, so the
    /// list of runs is the walk's rather than a fixed pool.
    const POOL: Pool = Pool::Grows;

    runs!(|example| Trace::build(example), |trace| {
        trace.timeline_len()
    });

    /// The stage the script is in: the opening question, the climb (and the
    /// tick that reaches the root), one join, the two rank cuts, one pruning per
    /// chain, and the closing line. The cut and prune stages name the case the
    /// data fell in, because the sentence differs with it.
    fn stage(trace: &Trace, tick: usize) -> Option<&'static str> {
        if tick == 0 {
            return Some("open");
        }
        if tick <= trace.climb_len() {
            return Some(if tick == trace.climb_len() {
                "climb.root"
            } else {
                "climb"
            });
        }
        if tick <= trace.join_end() {
            return Some("join");
        }
        if let Some((_, nodes)) = trace.cut_at(tick) {
            return Some(match nodes.len() {
                0 => "rank.none",
                1 => "rank.single",
                _ => "rank.many",
            });
        }
        if tick <= trace.prune_end() {
            let chain = trace
                .pruned_at(tick)
                .checked_sub(1)
                .and_then(|index| trace.chains().get(index));
            return Some(if chain.is_some_and(|chain| chain.len() == 1) {
                "prune.one"
            } else {
                "prune.many"
            });
        }
        Some("close")
    }

    /// The bag the figure and the panel share: the nodes on screen, the
    /// branches between them, the cut set, and the numbers each sentence says.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let last = trace.timeline_len().saturating_sub(1);
        let tick = tick.min(last);
        let screen = trace.on_screen_at(tick);
        let count = trace.node_count();

        // The vertical axis is the leaf order: a leaf keeps its slot, and a fork
        // sits at the mean of the slots below it — the picture's y, in slot
        // units. The sample is stored parents-first, so one reverse pass is
        // enough.
        let mut slot = vec![0.0f64; count];
        for (index, leaf) in trace.leaves().iter().enumerate() {
            slot[*leaf] = index as f64;
        }
        let mut kids: Vec<Vec<usize>> = vec![Vec::new(); count];
        for (id, parent) in screen.parent.iter().enumerate() {
            if screen.visible[id]
                && let Some(parent) = parent
            {
                kids[*parent].push(id);
            }
        }
        let mut mean = vec![0.0f64; count];
        for id in (0..count).rev() {
            if !screen.visible[id] {
                continue;
            }
            mean[id] = if kids[id].is_empty() {
                slot[id]
            } else {
                kids[id].iter().map(|child| mean[*child]).sum::<f64>()
                    / kids[id].len() as f64
            };
        }

        let depth = |id: usize| screen.depth[id].unwrap_or(0);
        let focus = trace.focus_at(tick);
        let cut = trace.cut_at(tick);
        let cut_nodes: &[(usize, usize)] =
            cut.as_ref().map_or(&[], |(_, nodes)| nodes.as_slice());
        let ringed = |id: usize| cut_nodes.iter().any(|(node, _)| *node == id);
        let climb_len = trace.climb_len();
        let chains = trace.chains();
        let focus_depth = focus.map_or(0, depth);
        let focus_node = focus.map(|id| trace.node(id));

        // The numbers the panel, the captions and the sentences spell.
        scene_figure::num(vars, "columns", screen.max_depth().max(1) as f64);
        scene_figure::num(vars, "step", tick as f64);
        scene_figure::num(vars, "steps", climb_len as f64);
        scene_figure::num(vars, "left", climb_len.saturating_sub(tick) as f64);
        scene_figure::num(vars, "count", screen.count() as f64);
        scene_figure::num(vars, "kept", trace.kept_count() as f64);
        scene_figure::num(vars, "paths", trace.paths_at(tick) as f64);
        scene_figure::num(vars, "total", trace.leaves().len() as f64);
        scene_figure::num(vars, "pruned", trace.pruned_at(tick) as f64);
        scene_figure::num(vars, "chains", chains.len() as f64);
        scene_figure::num(vars, "depth", focus_depth as f64);
        scene_figure::text(vars, "rank", focus_node.map_or("", |node| node.rank));

        // Every node on screen: its slot, its depth, and what the drawing is to
        // make of it — the node being explained, a leaf, a node the cut rings.
        let nodes: Vec<Record> = (0..count)
            .filter(|id| screen.visible[*id])
            .map(|id| {
                record([
                    ("mean", Var::Num(mean[id])),
                    ("depth", Var::Num(depth(id) as f64)),
                    ("focus", scene_figure::flag(focus == Some(id))),
                    ("leaf", scene_figure::flag(kids[id].is_empty())),
                    ("ring", scene_figure::flag(ringed(id))),
                ])
            })
            .collect();
        vars.insert("nodes".to_owned(), Var::Records(nodes));

        // A branch, drawn as the old screen drew it: the vertical on the
        // parent's column, the horizontal on the child's row. The edge a
        // collapsed chain left behind is warm for the tick it came out.
        let warm = collapsed_edge(trace, tick, &screen);
        let edges: Vec<Record> = (0..count)
            .filter(|id| screen.visible[*id])
            .filter_map(|id| {
                let parent = screen.parent[id]?;
                Some(record([
                    ("mean", Var::Num(mean[id])),
                    ("depth", Var::Num(depth(id) as f64)),
                    ("parent_mean", Var::Num(mean[parent])),
                    ("parent_depth", Var::Num(depth(parent) as f64)),
                    ("warm", scene_figure::flag(warm == Some(parent))),
                ]))
            })
            .collect();
        vars.insert("edges".to_owned(), Var::Records(edges));

        // The names: a fork, the root, and the node the climb stands on. A leaf
        // carries its own label, so naming it here would print it twice.
        let labels: Vec<Record> = (0..count)
            .filter(|id| screen.visible[*id])
            .filter(|id| {
                kids[*id].len() >= 2
                    || *id == 0
                    || (focus == Some(*id) && !kids[*id].is_empty())
            })
            .map(|id| {
                let node = trace.node(id);
                record([
                    ("mean", Var::Num(mean[id])),
                    ("depth", Var::Num(depth(id) as f64)),
                    ("name", Var::Text(node.name.to_owned())),
                    ("rank", Var::Text(node.rank.to_owned())),
                    ("focus", scene_figure::flag(focus == Some(id))),
                ])
            })
            .collect();
        vars.insert("labels".to_owned(), Var::Records(labels));

        let leaves: Vec<Record> = trace
            .leaves()
            .iter()
            .filter(|leaf| screen.visible[**leaf])
            .map(|leaf| {
                record([
                    ("mean", Var::Num(slot[*leaf])),
                    ("name", Var::Text(trace.node(*leaf).name.to_owned())),
                    ("focus", scene_figure::flag(focus == Some(*leaf))),
                    ("ring", scene_figure::flag(ringed(*leaf))),
                ])
            })
            .collect();
        vars.insert("leaves".to_owned(), Var::Records(leaves));

        // While the climb runs, a hairline under the focus counts the steps
        // taken, and the caption above it prints the frontier's depth.
        let climbing = tick >= 1 && tick <= climb_len && focus.is_some();
        let climb_leaf = trace.climb().last().copied();
        scene_figure::num(vars, "hair_on", u8::from(climbing) as f64);
        scene_figure::num(vars, "hair_from", focus.map_or(0.0, |id| depth(id) as f64));
        scene_figure::num(
            vars,
            "hair_to",
            climb_leaf.map_or(0.0, |leaf| depth(leaf) as f64),
        );
        scene_figure::num(vars, "hair_mean", focus.map_or(0.0, |id| mean[id]));

        // The cut: one bracket under the tree spanning the shallowest and the
        // deepest node of that rank, a tick under every ringed node, and the
        // line naming the rank and the depth it spans.
        let band_on = !cut_nodes.is_empty();
        let first = cut_nodes.first().map(|(id, d)| (depth(*id), *d));
        let last_cut = cut_nodes.last().map(|(id, d)| (depth(*id), *d));
        scene_figure::num(vars, "band_on", u8::from(band_on) as f64);
        scene_figure::num(vars, "band_from", first.map_or(0, |pair| pair.0) as f64);
        scene_figure::num(vars, "band_to", last_cut.map_or(0, |pair| pair.0) as f64);
        scene_figure::num(vars, "cut_n", cut_nodes.len() as f64);
        scene_figure::num(
            vars,
            "spread",
            last_cut
                .zip(first)
                .map_or(0, |(last, first)| last.1 - first.1) as f64,
        );
        scene_figure::text(vars, "cut_rank", cut.as_ref().map_or("", |(rank, _)| *rank));

        // The lines whose subject changes with the tick: the node the climb
        // stands on, the join that just happened, the chain that just came out.
        let (mut name, mut rank) = ("", "");
        if let Some(node) = focus_node {
            name = node.name;
            rank = node.rank;
        }
        scene_figure::text(vars, "name", name);
        scene_figure::text(vars, "rank", rank);
        scene_figure::text(vars, "focus", trace.node(trace.focus()).name);

        let mut leaf = "";
        let mut merge = "";
        if tick > climb_len && tick <= trace.join_end() {
            let join = &trace.joins()[tick - climb_len - 1];
            leaf = trace.node(join.leaf).name;
            merge = trace.node(join.merge).name;
        }
        scene_figure::text(vars, "leaf", leaf);
        scene_figure::text(vars, "merge", merge);

        let (mut first_node, mut last_node, mut length) = ("", "", 0);
        if tick > trace.cut_end()
            && tick <= trace.prune_end()
            && let Some(chain) = trace
                .pruned_at(tick)
                .checked_sub(1)
                .and_then(|index| chains.get(index))
        {
            first_node = trace.node(chain[0]).name;
            last_node = trace
                .node(*chain.last().expect("a chain is not empty"))
                .name;
            length = chain.len();
        }
        scene_figure::text(vars, "first", first_node);
        scene_figure::text(vars, "last", last_node);
        scene_figure::num(vars, "length", length as f64);

        // The rank's nodes printed as one line: the file owns the separator.
        let names = copy::chain(
            DIR,
            "cut.names",
            lang,
            cut_nodes.len(),
            |index, vars| {
                scene_figure::text(vars, "item", trace.node(cut_nodes[index].0).name);
            },
            vars,
        );
        let depths = copy::chain(
            DIR,
            "cut.depths",
            lang,
            cut_nodes.len(),
            |index, vars| {
                scene_figure::num(vars, "item", cut_nodes[index].1 as f64);
            },
            vars,
        );
        scene_figure::text(vars, "names", &names);
        scene_figure::text(vars, "depths", &depths);
    }
}

/// The parent whose edge a collapsed chain left behind on this tick.
///
/// The chain itself is hidden, so the warm edge starts at the nearest ancestor
/// that is still on screen. The closing tick has nothing new to report, so the
/// warmth goes out with the last chain.
fn collapsed_edge(trace: &Trace, tick: usize, screen: &OnScreen) -> Option<usize> {
    if tick <= trace.cut_end() || tick > trace.prune_end() {
        return None;
    }
    let chain = trace
        .pruned_at(tick)
        .checked_sub(1)
        .and_then(|index| trace.chains().get(index))?;
    let mut current = trace.node(chain[0]).parent;
    while let Some(candidate) = current {
        if screen.visible[candidate] {
            return Some(candidate);
        }
        current = trace.node(candidate).parent;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::figure_check::{audit, labels_of, rows_of, vars_at};
    use crate::scene::Driver;
    use crate::scene_phase::Phase;

    fn number(vars: &Vars, name: &str) -> f64 {
        match vars.get(name) {
            Some(Var::Num(value)) => *value,
            other => panic!("`{name}` is {other:?}, not a number"),
        }
    }

    /// The shell's claims: every tick in a stage, every sentence in the files,
    /// every mark on the page, the pool as declared.
    #[test]
    fn the_shell_checks_the_figure_and_its_words() {
        audit::<Taxonomy>();
    }

    /// The first tick is the one leaf, one step from the root per tick after
    /// it; the last leaves only forks and leaves.
    #[test]
    fn the_climb_reveals_one_node_and_the_prune_leaves_forks() {
        let story = Story::<Taxonomy>::at(0);
        let trace = &story.trace;

        let first = vars_at(&story, 0);
        assert_eq!(rows_of(&first, "nodes").len(), 1);
        assert_eq!(number(&first, "depth"), trace.climb_len() as f64);
        assert_eq!(number(&first, "columns"), trace.climb_len() as f64);

        let last = story.timeline_len() - 1;
        let end = vars_at(&story, last);
        assert_eq!(rows_of(&end, "nodes").len(), 12);
        assert_eq!(rows_of(&end, "edges").len(), 11);
        assert_eq!(number(&end, "pruned"), trace.chains().len() as f64);
        // Twenty-one steps up, then nine chains come out: the axis is six deep
        // once only the forks are left.
        assert_eq!(number(&end, "columns"), 6.0);
    }

    /// Each act has its own stage, and the stage's phase is the old screen's.
    #[test]
    fn each_act_has_its_own_stage() {
        let story = Story::<Taxonomy>::at(0);
        let trace = &story.trace;

        assert_eq!(Taxonomy::stage(trace, 0), Some("open"));
        assert_eq!(Taxonomy::stage(trace, 1), Some("climb"));
        assert_eq!(
            Taxonomy::stage(trace, trace.climb_len()),
            Some("climb.root")
        );
        assert_eq!(Taxonomy::stage(trace, trace.climb_len() + 1), Some("join"));
        assert_eq!(
            Taxonomy::stage(trace, trace.join_end() + 1),
            Some("rank.many")
        );
        assert_eq!(Taxonomy::stage(trace, trace.prune_end() + 1), Some("close"));

        for tick in 0..=trace.climb_len() {
            assert_eq!(story.phase(tick), Phase::Climb, "tick {tick}");
        }
        for tick in trace.climb_len() + 1..=trace.join_end() {
            assert_eq!(story.phase(tick), Phase::Join, "tick {tick}");
        }
        for tick in trace.join_end() + 1..=trace.cut_end() {
            assert_eq!(story.phase(tick), Phase::Rank, "tick {tick}");
        }
        for tick in trace.cut_end() + 1..story.timeline_len() {
            assert_eq!(story.phase(tick), Phase::Prune, "tick {tick}");
        }
    }

    /// Four rows on every tick: nodes, depth, paths, pruned.
    #[test]
    fn the_panel_has_four_rows() {
        let story = Story::<Taxonomy>::at(0);
        for tick in 0..story.timeline_len() {
            let rows = story.stats(tick, Lang::Zh);
            assert_eq!(rows.len(), 4, "tick {tick}: {rows:?}");
            assert!(
                rows.iter().all(|row| !row.trim().is_empty()),
                "tick {tick}: {rows:?}"
            );
        }
        assert_eq!(number(&vars_at(&story, 0), "paths"), 0.0);
        let end = vars_at(&story, story.timeline_len() - 1);
        assert_eq!(number(&end, "paths"), story.trace.leaves().len() as f64);
    }

    /// The picture is a function of the tick and the specimen: the climb adds
    /// a name every step, and a smaller leaf set leaves longer chains.
    #[test]
    fn the_picture_moves_with_the_tick_and_the_specimen() {
        let story = Story::<Taxonomy>::at(0);
        let first = labels_of(&Taxonomy::still(&story, 0, Lang::Zh));
        let climbed =
            labels_of(&Taxonomy::still(&story, story.trace.climb_len(), Lang::Zh));
        assert_ne!(first, climbed);

        let other = Story::<Taxonomy>::at(1);
        let joined = story.trace.climb_len() + 1;
        let mine = labels_of(&Taxonomy::still(&story, joined, Lang::Zh));
        let theirs = labels_of(&Taxonomy::still(&other, joined, Lang::Zh));
        assert_ne!(mine, theirs);
        assert!(other.timeline_len() < story.timeline_len());
        // Three hominids keep twenty nodes: the two extra species' paths share
        // almost all of the familiar tree.
        let kept = vars_at(&other, 0);
        assert_eq!(number(&kept, "kept"), 20.0);
    }
}
