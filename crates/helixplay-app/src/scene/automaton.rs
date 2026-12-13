//! Six patterns, one pass: the automaton drawn as a tree with failure links.
//!
//! The trie grows one character per tick on the left, then the failure links are
//! threaded in breadth first order, then the text row underneath is read once.
//! Whatever state the machine sits in is accent, a node where a pattern ends is
//! warm, and every report lights that pattern in the rail's list. The two
//! counters in the footer are the point: the obvious method compares characters
//! once per start position per pattern, while the machine reads each base once
//! and hops along failure links.
//!
//! The picture, its layout included, is `assets/scenes/automaton/figure.hxs`;
//! the words are `copy.*.txt` beside it. This file hands over one tick's facts —
//! the trie's topology, each node's depth and state, the failure links' two ends
//! and how lit they are, the text's letters with their three states, and the
//! pattern list's counts — and nothing that is a coordinate.

use helixlang::{Record, Var, Vars, record};
use helixplay_core::automaton::{self, Stage, Trace};

use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// Directory under `assets/scenes/` that holds this screen's figure and words.
const DIR: &str = "automaton";

/// The trie and the text on the left, the list of patterns in the rail, the
/// two counters under both: a board.
const PAGE: Template = Template::TableSidebar;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Automaton, Category::Pairwise, PAGE);

/// The multi-pattern screen.
pub struct Automaton;

/// One specimen, its run, and the page its figure is drawn on.
pub type State = Story<Automaton>;

impl Model for Automaton {
    type Trace = Trace;
    type Example = automaton::Example;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Automaton;
    const FIGURE: Option<(&'static str, ViewMarker)> =
        Some((DIR, ViewMarker::Automaton));
    const POOL: Pool = Pool::Same;
    const SPEED: f32 = 2.0;

    runs!(|example| automaton::trace(example), |trace| trace
        .timeline_len());

    /// The stage is the act the walk is in: the trie, its links, the reading.
    fn stage(trace: &Trace, tick: usize) -> Option<&'static str> {
        Some(match trace.step(tick).stage {
            Stage::Ask => "ask",
            Stage::Build => "build",
            Stage::Link => "link",
            Stage::Scan => "scan",
            Stage::Report => "report",
        })
    }

    /// The bag the figure and the sentences share: the trie as one row per node
    /// and one per edge, the failure links, the text row, the pattern list, and
    /// the numbers the two counters spell.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let step = trace.step(tick);
        let nodes = trace.nodes();
        let bases = trace.text().len();
        let pattern_count = trace.patterns().len();
        let total_hits = trace.hits().len();
        let total_edges = nodes.len().saturating_sub(1);
        let total_links = trace.links().len();
        let reading = matches!(step.stage, Stage::Scan | Stage::Report);

        // Where each node's leaves sit in depth-first order: a node's x is the
        // middle of the leaves under it, and the file turns the range into a
        // number. Leaf slots are topology, not coordinates.
        let mut order: Vec<usize> = Vec::with_capacity(nodes.len());
        let mut slot: Vec<usize> = vec![0; nodes.len()];
        let mut leaves = 0usize;
        let mut stack = vec![0usize];
        while let Some(node) = stack.pop() {
            order.push(node);
            if nodes[node].children.is_empty() {
                slot[node] = leaves;
                leaves += 1;
            } else {
                for &(_, child) in nodes[node].children.iter().rev() {
                    stack.push(child);
                }
            }
        }
        let mut lo = slot.clone();
        let mut hi = slot;
        for &node in order.iter().rev() {
            if nodes[node].children.is_empty() {
                continue;
            }
            let mut low = usize::MAX;
            let mut high = 0usize;
            for &(_, child) in &nodes[node].children {
                low = low.min(lo[child]);
                high = high.max(hi[child]);
            }
            lo[node] = low;
            hi[node] = high;
        }

        let current = if reading { trace.state(tick) } else { None };
        let newest = (step.stage == Stage::Build).then_some(step.edges);
        let linking = (step.stage == Stage::Link && step.linked > 0)
            .then(|| trace.links()[step.linked - 1]);

        let node_rows: Vec<Record> = (0..nodes.len())
            .map(|node| {
                let hot = current == Some(node)
                    || newest == Some(node)
                    || linking == Some(node);
                record([
                    ("depth", Var::Num(nodes[node].depth as f64)),
                    ("lo", Var::Num(lo[node] as f64)),
                    ("hi", Var::Num(hi[node] as f64)),
                    ("shown", scene_figure::flag(trace.appears(tick, node))),
                    ("hot", scene_figure::flag(hot)),
                    ("output", scene_figure::flag(nodes[node].is_output())),
                ])
            })
            .collect();
        vars.insert("nodes".to_owned(), Var::Records(node_rows));

        let edge_rows: Vec<Record> = (1..nodes.len())
            .map(|node| {
                let parent = nodes[node].parent.unwrap_or(0);
                record([
                    ("from_lo", Var::Num(lo[parent] as f64)),
                    ("from_hi", Var::Num(hi[parent] as f64)),
                    ("from_depth", Var::Num(nodes[parent].depth as f64)),
                    ("to_lo", Var::Num(lo[node] as f64)),
                    ("to_hi", Var::Num(hi[node] as f64)),
                    ("to_depth", Var::Num(nodes[node].depth as f64)),
                    ("letter", Var::Text(nodes[node].letter.to_string())),
                    ("shown", scene_figure::flag(trace.appears(tick, node))),
                ])
            })
            .collect();
        vars.insert("edges".to_owned(), Var::Records(edge_rows));

        let mut fail_rows: Vec<Record> = Vec::new();
        for node in 1..nodes.len() {
            let target = nodes[node].fail.unwrap_or(0);
            if target == 0 {
                continue;
            }
            let linked = trace.linked(tick, node);
            let lit = linking == Some(node) || current == Some(node);
            // Zero is hidden; one is the faint line of a link just set, two the
            // slightly brighter one of the finished machine.
            let step_at = if lit || !linked {
                0
            } else if step.stage == Stage::Link {
                1
            } else if step.stage == Stage::Report {
                2
            } else {
                0
            };
            fail_rows.push(record([
                ("node", Var::Num(node as f64)),
                ("target", Var::Num(target as f64)),
                ("from_lo", Var::Num(lo[node] as f64)),
                ("from_hi", Var::Num(hi[node] as f64)),
                ("from_depth", Var::Num(nodes[node].depth as f64)),
                ("to_lo", Var::Num(lo[target] as f64)),
                ("to_hi", Var::Num(hi[target] as f64)),
                ("to_depth", Var::Num(nodes[target].depth as f64)),
                ("lit", scene_figure::flag(lit)),
                ("step", Var::Num(step_at as f64)),
            ]));
        }
        vars.insert("fails".to_owned(), Var::Records(fail_rows));

        let text_rows: Vec<Record> = trace
            .text()
            .iter()
            .enumerate()
            .map(|(pos, letter)| {
                let read = reading && pos + 1 < step.scanned;
                let at_cursor = reading && pos + 1 == step.scanned;
                let hit = trace.hits_until(tick).any(|found| found.end == pos);
                record([
                    ("pos", Var::Num(pos as f64)),
                    ("letter", Var::Text(letter.to_string())),
                    ("read", scene_figure::flag(read)),
                    ("current", scene_figure::flag(at_cursor)),
                    ("hit", scene_figure::flag(hit)),
                ])
            })
            .collect();
        vars.insert("texts".to_owned(), Var::Records(text_rows));

        let pattern_rows: Vec<Record> = trace
            .patterns()
            .iter()
            .enumerate()
            .map(|(index, pattern)| {
                let count = trace.count_until(index, tick);
                record([
                    ("name", Var::Text(pattern.iter().collect::<String>())),
                    ("hits", Var::Num(count as f64)),
                    ("found", scene_figure::flag(count > 0)),
                ])
            })
            .collect();
        vars.insert("patterns".to_owned(), Var::Records(pattern_rows));

        let cursor: Vec<Record> = if reading {
            vec![record([(
                "pos",
                Var::Num(step.scanned.saturating_sub(1) as f64),
            )])]
        } else {
            Vec::new()
        };
        vars.insert("cursor".to_owned(), Var::Records(cursor));

        scene_figure::num(vars, "leaf_count", leaves as f64);
        scene_figure::num(
            vars,
            "max_depth",
            nodes.iter().map(|node| node.depth).max().unwrap_or(1) as f64,
        );
        scene_figure::num(vars, "text_count", bases as f64);
        scene_figure::num(vars, "edges_done", step.edges as f64);
        scene_figure::num(vars, "total_edges", total_edges as f64);
        scene_figure::num(vars, "linked", step.linked as f64);
        scene_figure::num(vars, "total_links", total_links as f64);
        scene_figure::num(vars, "scanned", step.scanned as f64);
        scene_figure::num(vars, "bases", bases as f64);
        scene_figure::num(vars, "hits", trace.hits_until(tick).count() as f64);
        scene_figure::num(vars, "total_hits", total_hits as f64);
        scene_figure::num(vars, "pattern_count", pattern_count as f64);
        scene_figure::num(vars, "naive", trace.naive_comparisons() as f64);
        scene_figure::num(vars, "hops", trace.follows() as f64);
        scene_figure::num(vars, "steps", trace.machine_steps() as f64);

        // The words this tick's narration spells: the node being built, the path
        // it names, the link's target, the state the machine sits in, and the
        // patterns reported on this base.
        let root = copy::sentence(DIR, "node.root", lang);
        let node_now = match step.stage {
            Stage::Build => Some(step.edges),
            Stage::Link => (step.linked > 0).then(|| trace.links()[step.linked - 1]),
            Stage::Scan | Stage::Report => trace.state(tick),
            Stage::Ask => None,
        };
        let path = node_now.map(|node| trace.path(node)).unwrap_or_default();
        let above = match step.stage {
            Stage::Build => match nodes[step.edges].parent.unwrap_or(0) {
                0 => root.to_owned(),
                parent => trace.path(parent),
            },
            _ => String::new(),
        };
        let target = match step.stage {
            Stage::Link if step.linked > 0 => {
                let node = trace.links()[step.linked - 1];
                match nodes[node].fail.unwrap_or(0) {
                    0 => root.to_owned(),
                    fail => trace.path(fail),
                }
            }
            _ => String::new(),
        };
        let carries = match step.stage {
            Stage::Link if step.linked > 0 => {
                let node = trace.links()[step.linked - 1];
                if nodes[node].outputs.len() > 1 {
                    copy::sentence(DIR, "link.carries", lang)
                } else {
                    ""
                }
            }
            _ => "",
        };
        let state_word = if reading {
            match trace.state(tick).unwrap_or(0) {
                0 => root.to_owned(),
                node => trace.path(node),
            }
        } else {
            String::new()
        };
        let base = if step.stage == Stage::Scan {
            trace.text()[step.scanned - 1].to_string()
        } else {
            String::new()
        };
        let letter = if step.stage == Stage::Build {
            nodes[step.edges].letter.to_string()
        } else {
            base.clone()
        };
        let reported = if step.stage == Stage::Scan {
            let names: Vec<String> = trace
                .hits_until(tick)
                .filter(|found| found.tick == tick)
                .map(|found| trace.patterns()[found.pattern].iter().collect())
                .collect();
            copy::chain(
                DIR,
                "scan.reported",
                lang,
                names.len(),
                |index, vars| {
                    vars.insert("pattern".to_owned(), Var::Text(names[index].clone()));
                },
                vars,
            )
        } else {
            String::new()
        };
        let closing = if step.stage == Stage::Report {
            copy::sentence(DIR, "closing", lang)
        } else {
            ""
        };

        scene_figure::text(vars, "letter", &letter);
        scene_figure::text(vars, "path", &path);
        scene_figure::text(vars, "above", &above);
        scene_figure::text(vars, "target", &target);
        scene_figure::text(vars, "carries", carries);
        scene_figure::text(vars, "state", &state_word);
        scene_figure::text(vars, "base", &base);
        scene_figure::text(vars, "reported", &reported);
        scene_figure::text(vars, "closing", closing);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::figure_check;
    use crate::scene::Driver;

    fn story(index: usize) -> Story<Automaton> {
        Story::<Automaton>::at(index)
    }

    /// One bag value, as a number.
    fn number(vars: &Vars, name: &str) -> f64 {
        match vars.get(name) {
            Some(Var::Num(value)) => *value,
            other => panic!("`{name}` is {other:?}, not a number"),
        }
    }

    fn find(trace: &Trace, path: &str) -> usize {
        let mut at = 0;
        for letter in path.chars() {
            at = trace.nodes()[at]
                .children
                .iter()
                .find(|(seen, _)| *seen == letter)
                .map(|(_, next)| *next)
                .unwrap_or_else(|| panic!("no path {path}"));
        }
        at
    }

    #[test]
    fn the_shell_holds() {
        figure_check::audit::<Automaton>();
    }

    /// One row per node and one per edge, and the root spans all four leaves of
    /// `GATTACA`: the ranges are the tree's own topology, not coordinates.
    #[test]
    fn the_trie_lays_itself_out_from_leaf_slots() {
        let story = story(0);
        let vars = Automaton::bag(&story, 0, Lang::Zh);
        let nodes = figure_check::rows_of(&vars, "nodes");
        let edges = figure_check::rows_of(&vars, "edges");
        assert_eq!(nodes.len(), story.trace.nodes().len());
        assert_eq!(edges.len(), story.trace.nodes().len() - 1);
        assert_eq!(number(&vars, "leaf_count"), 4.0);
        assert_eq!(figure_check::number_of(&nodes[0], "lo"), 0.0);
        assert_eq!(figure_check::number_of(&nodes[0], "hi"), 3.0);
        assert_eq!(figure_check::number_of(&nodes[0], "depth"), 0.0);
    }

    /// Four levels of path, and every node's range holds its children's.
    #[test]
    fn the_leaf_ranges_are_nested() {
        let story = story(0);
        let vars = Automaton::bag(&story, 0, Lang::Zh);
        let nodes = figure_check::rows_of(&vars, "nodes");
        assert_eq!(number(&vars, "max_depth"), 4.0, "the deepest path is GATT");
        for (node, row) in nodes.iter().enumerate() {
            if let Some(parent) = story.trace.nodes()[node].parent {
                let parent_row = &nodes[parent];
                assert!(
                    figure_check::number_of(row, "lo")
                        >= figure_check::number_of(parent_row, "lo")
                );
                assert!(
                    figure_check::number_of(row, "hi")
                        <= figure_check::number_of(parent_row, "hi")
                );
                assert!(
                    figure_check::number_of(row, "depth")
                        > figure_check::number_of(parent_row, "depth")
                );
            }
        }
    }

    /// Every failure link the core set is a record, and `GAT`'s lands on `AT`.
    #[test]
    fn every_failure_link_lands_where_the_core_says() {
        let story = story(0);
        let vars = Automaton::bag(&story, 0, Lang::Zh);
        let fails = figure_check::rows_of(&vars, "fails");
        let wanted = (1..story.trace.nodes().len())
            .filter(|&node| story.trace.fail(node).is_some_and(|target| target != 0))
            .count();
        assert_eq!(fails.len(), wanted);
        let gat = find(&story.trace, "GAT") as f64;
        let at = find(&story.trace, "AT") as f64;
        let row = fails
            .iter()
            .find(|row| figure_check::number_of(row, "node") == gat)
            .expect("GAT has a failure link");
        assert_eq!(figure_check::number_of(row, "target"), at);
    }

    /// The scan reads every base, the cursor stops on the last one, and a tick
    /// under a base means some occurrence ends there.
    #[test]
    fn the_scan_counts_bases_and_hits() {
        let story = story(0);
        let last = story.trace.timeline_len() - 1;
        let vars = Automaton::bag(&story, last, Lang::Zh);
        assert_eq!(number(&vars, "scanned"), story.trace.text().len() as f64);
        assert_eq!(number(&vars, "hits"), story.trace.hits().len() as f64);

        let mut ends: Vec<usize> =
            story.trace.hits().iter().map(|hit| hit.end).collect();
        ends.sort_unstable();
        ends.dedup();
        let texts = figure_check::rows_of(&vars, "texts");
        let lit: Vec<usize> = texts
            .iter()
            .enumerate()
            .filter(|(_, row)| figure_check::number_of(row, "hit") > 0.0)
            .map(|(pos, _)| pos)
            .collect();
        assert_eq!(lit, ends);

        let cursor = figure_check::rows_of(&vars, "cursor");
        assert_eq!(cursor.len(), 1);
        assert_eq!(
            figure_check::number_of(&cursor[0], "pos"),
            (story.trace.text().len() - 1) as f64
        );
        // Nothing is read before the scan starts, so there is no band.
        let opening = Automaton::bag(&story, 0, Lang::Zh);
        assert!(figure_check::rows_of(&opening, "cursor").is_empty());
    }

    /// Four acts in order, and the phases the copy file folds them into.
    #[test]
    fn the_stages_follow_the_three_acts() {
        let story = story(0);
        let edges = story.trace.nodes().len() - 1;
        let links = story.trace.links().len();
        assert_eq!(Automaton::stage(&story.trace, 0), Some("ask"));
        assert_eq!(Automaton::stage(&story.trace, 1), Some("build"));
        assert_eq!(Automaton::stage(&story.trace, edges), Some("build"));
        assert_eq!(Automaton::stage(&story.trace, edges + 1), Some("link"));
        assert_eq!(Automaton::stage(&story.trace, edges + links), Some("link"));
        assert_eq!(
            Automaton::stage(&story.trace, edges + links + 1),
            Some("scan")
        );
        assert_eq!(
            Automaton::stage(&story.trace, story.trace.timeline_len() - 1),
            Some("report")
        );
        assert_eq!(story.phase(0), crate::scene::Phase::Build);
        assert_eq!(story.phase(edges + 1), crate::scene::Phase::Link);
        assert_eq!(story.phase(edges + links + 1), crate::scene::Phase::Scan);
    }

    /// The panel is the file's list of four rows, printed with this run's
    /// numbers, and the naming catches every occurrence at the end.
    #[test]
    fn the_panel_prints_the_files_four_rows() {
        let story = story(0);
        let last = story.trace.timeline_len() - 1;
        let rows = story.stats(last, Lang::Zh);
        assert_eq!(rows.len(), 4);
        assert!(rows.iter().all(|row| !row.trim().is_empty()));

        let vars = Automaton::vars(&story, last, Lang::Zh);
        let wanted: Vec<String> = copy::items(DIR, "stat.rows")
            .into_iter()
            .map(|key| copy::say(DIR, key, Lang::Zh, &vars))
            .collect();
        assert_eq!(rows, wanted);
        assert!(rows[3].ends_with(&format!(
            "{}/{}",
            story.trace.hits().len(),
            story.trace.hits().len()
        )));
    }

    /// The list carries one row per pattern, its name and its tally.
    #[test]
    fn the_pattern_list_counts_every_report() {
        let story = story(0);
        let last = story.trace.timeline_len() - 1;
        let vars = Automaton::bag(&story, last, Lang::Zh);
        let rows = figure_check::rows_of(&vars, "patterns");
        assert_eq!(rows.len(), story.trace.patterns().len());
        for (index, row) in rows.iter().enumerate() {
            assert_eq!(
                figure_check::word_of(row, "name"),
                story.trace.patterns()[index].iter().collect::<String>()
            );
            assert_eq!(
                figure_check::number_of(row, "hits"),
                story.trace.count_until(index, last) as f64
            );
        }
    }

    /// The closing line is blank until the text is read, and the picture itself
    /// moves with the tick and with the specimen.
    #[test]
    fn the_picture_changes_with_the_tick_and_the_specimen() {
        let first = story(0);
        let last = first.trace.timeline_len() - 1;
        let opening = Automaton::bag(&first, 0, Lang::Zh);
        let finished = Automaton::bag(&first, last, Lang::Zh);
        assert!(figure_check::text_of(&opening, "closing").is_empty());
        assert!(!figure_check::text_of(&finished, "closing").is_empty());

        let opening = figure_check::labels_of(&Automaton::still(&first, 0, Lang::Zh));
        let reading = figure_check::labels_of(&Automaton::still(&first, last, Lang::Zh));
        assert_ne!(opening, reading);

        let other = story(1);
        let other_last = other.trace.timeline_len() - 1;
        let tandem =
            figure_check::labels_of(&Automaton::still(&other, other_last, Lang::Zh));
        assert_ne!(reading, tandem);
    }
}
