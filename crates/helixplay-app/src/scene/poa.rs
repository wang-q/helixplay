//! Partial order alignment: a sequence aligned into a graph, and the graph
//! grown by the path it took.
//!
//! The four acts are the four things the reference does, in order: the graph is
//! laid out and topologically sorted, the sequence is aligned against it (the
//! same table as before, except that a node can have several predecessors), the
//! path is written back into the graph, and the heaviest path through the
//! finished graph is read out as the consensus.
//!
//! The table only exists while it is being filled. Once the write-back starts
//! it steps aside — the graph is the subject from then on, and the columns of
//! the table no longer mean the same nodes.
//!
//! **The picture and the words are files** (2026-12-14). `assets/scenes/poa/`
//! owns the layout (the cell pitch, the graph band over the table, the node
//! boxes, the edge arcs, the consensus caption) and every sentence the stage
//! says. What is left here is one tick's facts: which cells are filled, where
//! the path has walked, how the graph looks after each write, and what the
//! heaviest path came to. The three `sync` systems that used to hold the table,
//! the graph and the drawing now collapse into one still per tick.

use helixlang::{Var, Vars, record};
use helixplay_core::poa::{self, Move, PoaGraph, PoaTrace};

use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// This screen's copy and figure directory, `assets/scenes/poa/`.
const DIR: &str = "poa";

/// One picture across the width: the graph over the table, and the consensus
/// line under the graph once the table steps aside. Nothing lives in a footer,
/// so the whole canvas belongs to the picture.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Poa, Category::Multiple, PAGE);

/// What this screen offers and how it says it.
pub struct Poa;

/// The open specimen and its run.
pub type State = Story<Poa>;

impl Model for Poa {
    type Trace = PoaTrace;
    type Example = poa::PoaExample;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Poa;
    /// The whole screen is `assets/scenes/poa/figure.hxs`.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Poa));
    /// The graph grows one node per written base and the table grows one cell
    /// per fill tick, so the pool's length is the walk's: nothing can be claimed
    /// about it.
    const POOL: Pool = Pool::Grows;
    /// Nearly two hundred states, one per cell of the graph: this is the screen
    /// most in need of speed, but the consensus walk at the end still has to be
    /// readable, so not the top notch.
    const SPEED: f32 = 4.0;

    runs!(|example| example.trace(), |trace| trace.timeline_len());

    /// The stage the script is in.
    ///
    /// The four acts of the walk; the fill and the traceback each split by which
    /// move the cell took, and the write-back by whether a node was reused or
    /// created, because the sentence says which. The phases stay the old
    /// screen's: filling, walking, writing, the heaviest path.
    fn stage(trace: &PoaTrace, tick: usize) -> Option<&'static str> {
        let fill = trace.cells.len();
        let walk = trace.walk.len();
        let writes = trace.inserts.len();
        let base = fill + walk;
        let last = trace.timeline_len().saturating_sub(1);
        Some(if tick == 0 {
            "ask"
        } else if tick <= fill {
            let cell = trace.cell_at(tick).expect("a fill tick has a cell");
            let many = trace.initial.predecessors(cell.node).len() > 1;
            match (cell.step, many) {
                (Move::Align, false) => "fill.one.align",
                (Move::GapInGraph, false) => "fill.one.gap_base",
                (Move::GapInQuery, false) => "fill.one.gap_node",
                (Move::Align, true) => "fill.many.align",
                (Move::GapInGraph, true) => "fill.many.gap_base",
                (Move::GapInQuery, true) => "fill.many.gap_node",
            }
        } else if tick <= base {
            match trace.walk[tick - fill - 1].step {
                Move::Align => "walk.align",
                Move::GapInGraph => "walk.gap_base",
                Move::GapInQuery => "walk.gap_node",
            }
        } else if tick <= base + writes {
            if trace.inserts[tick - base - 1].reused {
                "insert.reuse"
            } else {
                "insert.new"
            }
        } else if tick < last {
            "score"
        } else {
            "done"
        })
    }

    /// One tick's facts: the filled cells, the headers, the graph's nodes and
    /// edges, the path walked so far, the consensus thread, and the panel.
    fn facts(story: &Story<Self>, tick: usize, _lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let fill = trace.cells.len();
        let walk = trace.walk.len();
        let writes = trace.inserts.len();
        let base = fill + walk;
        let last = trace.timeline_len().saturating_sub(1);
        let wide = tick > base;
        let rows = trace.rows;
        let cols = trace.cols();
        let graph = trace.graph_at(tick);
        let topo = trace.topo_at(tick);
        let mut column = vec![0usize; graph.node_count()];
        for (index, node) in topo.iter().enumerate() {
            column[*node] = index;
        }

        // The table's shape and the ramp the cells are inked against.
        scene_figure::num(vars, "rows", rows as f64);
        scene_figure::num(vars, "cols", cols as f64);
        let low = trace.grid.iter().copied().min().unwrap_or(0);
        let high = trace.grid.iter().copied().max().unwrap_or(0);
        scene_figure::num(vars, "low", f64::from(low));
        scene_figure::num(vars, "span", f64::from((high - low).max(1)));
        scene_figure::num(vars, "graph_nodes", topo.len() as f64);
        scene_figure::num(
            vars,
            "node_total",
            trace.graphs.last().map_or(1, PoaGraph::node_count) as f64,
        );
        vars.insert("wide".to_owned(), scene_figure::flag(wide));
        vars.insert(
            "answer".to_owned(),
            scene_figure::flag(trace.is_answer(tick)),
        );

        // The panel: sequences in the graph, nodes on screen, ties, and the
        // weight the consensus has collected so far.
        scene_figure::num(vars, "sequences", (trace.settled + 1) as f64);
        scene_figure::num(vars, "ties", trace.optimal as f64);
        let weight = trace
            .revealed_consensus(tick)
            .checked_sub(1)
            .and_then(|index| trace.consensus_steps.get(index))
            .map_or(0, |step| step.score);
        scene_figure::num(vars, "weight", f64::from(weight));

        // The closing line's numbers, under the names the sentences use: the
        // caption draws the same string the narration says.
        scene_figure::text(vars, "sequence", &trace.consensus_string());
        scene_figure::num(vars, "score", f64::from(trace.consensus_score));
        scene_figure::num(vars, "length", trace.consensus.len() as f64);

        // The table: only the cells the fill has reached, borders included
        // (they are filled before the first tick). Once the write-back starts
        // the whole table is zero rows — the figure draws nothing for it.
        let mut cells = Vec::new();
        let mut head_cols = Vec::new();
        let mut head_rows = Vec::new();
        if !wide {
            let cursor = trace.cell_at(tick);
            let revealed = trace.revealed_cells(tick);
            let mut order = vec![None; rows * cols];
            for (index, cell) in trace.cells.iter().enumerate() {
                order[cell.row * cols + cell.col] = Some(index);
            }
            for row in 0..rows {
                for col in 0..cols {
                    if let Some(index) = order[row * cols + col]
                        && index >= revealed
                    {
                        continue;
                    }
                    let here = trace.value(row, col);
                    let on_cursor =
                        cursor.is_some_and(|cell| cell.row == row && cell.col == col);
                    cells.push(record([
                        ("row", Var::Num(row as f64)),
                        ("col", Var::Num(col as f64)),
                        ("value", Var::Num(f64::from(here))),
                        ("cursor", scene_figure::flag(on_cursor)),
                    ]));
                }
            }
            head_cols = (0..cols)
                .map(|col| {
                    let letter =
                        trace.initial.base(trace.topo[col]).map_or('-', char::from);
                    record([
                        ("col", Var::Num(col as f64)),
                        ("letter", Var::Text(letter.to_string())),
                    ])
                })
                .collect();
            head_rows = (0..rows)
                .map(|row| {
                    let letter = if row == 0 {
                        '-'
                    } else {
                        trace.query.as_bytes()[row - 1] as char
                    };
                    record([
                        ("row", Var::Num(row as f64)),
                        ("letter", Var::Text(letter.to_string())),
                    ])
                })
                .collect();
        }
        vars.insert("cells".to_owned(), Var::Records(cells));
        vars.insert("head_cols".to_owned(), Var::Records(head_cols));
        vars.insert("head_rows".to_owned(), Var::Records(head_rows));

        // The graph on screen: one record per node, a letter, its hue and the
        // three states (start, junction, newest).
        let newest = trace
            .insert_at(tick)
            .filter(|step| !step.reused)
            .map(|step| step.node);
        let nodes: Vec<_> =
            topo.iter()
                .enumerate()
                .map(|(col, node)| {
                    let base = graph.base(*node);
                    let hue = match base {
                        Some(b'T' | b'U') => "base_u",
                        Some(b'C') => "base_c",
                        Some(b'A') => "base_a",
                        Some(b'G') => "base_g",
                        _ => "text",
                    };
                    record([
                        ("col", Var::Num(col as f64)),
                        ("node", Var::Num(*node as f64)),
                        (
                            "letter",
                            Var::Text(base.map_or(String::new(), |base| {
                                (base as char).to_string()
                            })),
                        ),
                        ("hue", Var::Word(hue.to_owned())),
                        ("start", scene_figure::flag(*node == 0)),
                        (
                            "junction",
                            scene_figure::flag(
                                *node != 0 && graph.predecessors(*node).len() > 1,
                            ),
                        ),
                        ("newest", scene_figure::flag(newest == Some(*node))),
                    ])
                })
                .collect();
        vars.insert("nodes".to_owned(), Var::Records(nodes));

        // Edges by the columns they join; the span sets how high the arc
        // rises, the weight how thick it is and whether it carries a label.
        let edges: Vec<_> = graph
            .edges()
            .iter()
            .map(|edge| {
                let from = column[edge.from];
                let to = column[edge.to];
                let weight = edge.seqs.count_ones();
                record([
                    ("from", Var::Num(from as f64)),
                    ("to", Var::Num(to as f64)),
                    ("span", Var::Num(from.abs_diff(to) as f64)),
                    ("weight", Var::Num(f64::from(weight))),
                ])
            })
            .collect();
        vars.insert("edges".to_owned(), Var::Records(edges));

        // The traceback so far, one segment per revealed move; the table is on
        // screen only before the write-back, so this is zero rows once it goes.
        let trail: Vec<_> = if wide {
            Vec::new()
        } else {
            trace
                .walk
                .iter()
                .take(trace.revealed_path(tick))
                .map(|step| {
                    record([
                        ("r1", Var::Num(step.from_row as f64)),
                        ("c1", Var::Num(step.from_col as f64)),
                        ("r2", Var::Num(step.row as f64)),
                        ("c2", Var::Num(step.col as f64)),
                    ])
                })
                .collect()
        };
        vars.insert("trail".to_owned(), Var::Records(trail));

        // The consensus thread, hung under the boxes once the path is complete.
        let thread: Vec<_> = if trace.is_answer(tick) {
            trace
                .consensus
                .windows(2)
                .map(|pair| {
                    record([
                        ("from", Var::Num(column[pair[0]] as f64)),
                        ("to", Var::Num(column[pair[1]] as f64)),
                    ])
                })
                .collect()
        } else {
            Vec::new()
        };
        vars.insert("thread".to_owned(), Var::Records(thread));

        // What this tick's sentence quotes, under the names the copy file uses.
        if tick == 0 {
            return;
        }
        if tick <= fill {
            if let Some(cell) = trace.cell_at(tick) {
                let base = trace.initial.base(cell.node).map_or('-', char::from);
                scene_figure::num(vars, "row", cell.row as f64);
                scene_figure::num(vars, "col", cell.col as f64);
                scene_figure::text(vars, "base", &base.to_string());
                scene_figure::num(
                    vars,
                    "preds",
                    trace.initial.predecessors(cell.node).len() as f64,
                );
                for (name, step) in [
                    ("align", Move::Align),
                    ("skip_base", Move::GapInGraph),
                    ("skip_node", Move::GapInQuery),
                ] {
                    let value =
                        cell.candidates[step as usize].map_or(0, |best| best.value);
                    scene_figure::num(vars, name, f64::from(value));
                }
            }
        } else if tick <= base {
            let step = &trace.walk[tick - fill - 1];
            let letter = trace
                .query
                .as_bytes()
                .get(step.from_row.saturating_sub(1))
                .map_or('-', |base| char::from(*base));
            let column_base = trace
                .initial
                .base(trace.topo[step.col.min(cols - 1)])
                .map_or('-', char::from);
            scene_figure::num(vars, "row", step.row as f64);
            scene_figure::num(vars, "col", step.col as f64);
            scene_figure::text(vars, "base", &letter.to_string());
            scene_figure::text(vars, "column_base", &column_base.to_string());
        } else if tick <= base + writes {
            let step = &trace.inserts[tick - base - 1];
            let base = trace.query.as_bytes()[step.row] as char;
            let after = trace.graphs.get(step.row + 1).unwrap_or(&trace.initial);
            scene_figure::num(vars, "index", (step.row + 1) as f64);
            scene_figure::text(vars, "base", &base.to_string());
            scene_figure::num(vars, "node", step.node as f64);
            scene_figure::num(vars, "from_node", step.from as f64);
            scene_figure::num(
                vars,
                "edge_weight",
                f64::from(after.weight(step.from, step.node)),
            );
        } else if tick < last {
            let shown = trace.revealed_consensus(tick);
            if let Some(step) = shown
                .checked_sub(1)
                .and_then(|index| trace.consensus_steps.get(index))
            {
                let graph = trace.graphs.last().expect("a trace always has a graph");
                let base = graph.base(step.node).map_or('-', char::from);
                scene_figure::num(vars, "node", step.node as f64);
                scene_figure::text(vars, "base", &base.to_string());
                scene_figure::num(vars, "from_node", step.from.unwrap_or(0) as f64);
                scene_figure::num(vars, "edge_weight", f64::from(step.weight));
                scene_figure::num(vars, "score", f64::from(step.score));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::copy;
    use crate::figure_check::{labels_of, number_of, rows_of, vars_at};
    use crate::scene::Driver;
    use crate::scene::Phase;
    use helixplay_core::poa::EXAMPLES;

    fn state(index: usize) -> State {
        State::at(index)
    }

    fn number(vars: &Vars, name: &str) -> f64 {
        match vars.get(name) {
            Some(Var::Num(value)) => *value,
            other => panic!("`{name}` is {other:?}, not a number"),
        }
    }

    /// The shell's claims: every tick lands in a stage the file has a line for,
    /// and the drawing compiles.
    #[test]
    fn the_shell_holds() {
        crate::figure_check::audit::<Poa>();
    }

    /// The counter's word is the old screen's: fill, trace, write, consensus.
    #[test]
    fn the_phases_run_fill_trace_write_consensus() {
        let trace = &EXAMPLES[0].trace();
        let fill = trace.cells.len();
        let walk = trace.walk.len();
        let last = trace.timeline_len() - 1;
        assert_eq!(Poa::phase(trace, 0), Phase::Fill);
        assert_eq!(Poa::phase(trace, fill), Phase::Fill);
        assert_eq!(Poa::phase(trace, fill + 1), Phase::Trace);
        assert_eq!(Poa::phase(trace, fill + walk), Phase::Trace);
        assert_eq!(Poa::phase(trace, fill + walk + 1), Phase::Insert);
        assert_eq!(Poa::phase(trace, last), Phase::Consensus);
    }

    /// The stage names follow the tick: a question, the cells, the traceback,
    /// the write-back, the scoring, and the closing line.
    #[test]
    fn every_tick_lands_in_a_stage_the_copy_file_has() {
        for index in 0..Poa::examples().len() {
            let story = state(index);
            let trace = &story.trace;
            let fill = trace.cells.len();
            let walk = trace.walk.len();
            let writes = trace.inserts.len();
            let base = fill + walk;
            let last = trace.timeline_len() - 1;
            assert_eq!(Poa::stage(trace, 0), Some("ask"));
            assert_eq!(Poa::stage(trace, last), Some("done"));
            for tick in 1..last {
                let stage = Poa::stage(trace, tick).expect("every tick has a stage");
                assert!(
                    copy::lookup(DIR, &format!("say.{stage}"), Lang::Zh).is_some(),
                    "tick {tick} names `{stage}`, which the file does not"
                );
                let want = if tick <= fill {
                    Phase::Fill
                } else if tick <= base {
                    Phase::Trace
                } else if tick <= base + writes {
                    Phase::Insert
                } else {
                    Phase::Consensus
                };
                assert_eq!(Poa::phase(trace, tick), want, "tick {tick}");
            }
        }
    }

    /// The table fills one cell a tick, the borders from the first frame, and
    /// the number under the cursor is the grid's own.
    #[test]
    fn the_table_fills_one_cell_a_tick() {
        let story = state(0);
        let trace = &story.trace;
        let first = rows_of(&vars_at(&story, 0), "cells");
        let second = rows_of(&vars_at(&story, 1), "cells");
        assert_eq!(first.len(), trace.rows + trace.cols() - 1);
        assert_eq!(second.len(), first.len() + 1);
        let cursor = second
            .iter()
            .find(|cell| number_of(cell, "cursor") > 0.0)
            .expect("the second tick draws the cell it filled");
        let row = number_of(cursor, "row") as usize;
        let col = number_of(cursor, "col") as usize;
        assert_eq!(number_of(cursor, "value") as i32, trace.value(row, col));
    }

    /// The graph on screen is the snapshot of the tick, and once the write-back
    /// starts the table is gone.
    #[test]
    fn the_graph_grows_as_the_read_is_written_back() {
        let story = state(0);
        let trace = &story.trace;
        let first = vars_at(&story, 1);
        assert_eq!(number(&first, "wide"), 0.0);
        assert_eq!(rows_of(&first, "nodes").len(), trace.topo_at(1).len());
        assert_eq!(
            rows_of(&first, "edges").len(),
            trace.graph_at(1).edges().len()
        );
        assert_eq!(rows_of(&first, "head_cols").len(), trace.cols());
        let last = story.timeline_len() - 1;
        let final_vars = vars_at(&story, last);
        assert_eq!(number(&final_vars, "wide"), 1.0);
        assert!(rows_of(&final_vars, "cells").is_empty());
        assert!(rows_of(&final_vars, "head_rows").is_empty());
        assert_eq!(
            rows_of(&final_vars, "nodes").len(),
            trace.graphs.last().unwrap().node_count()
        );
    }

    /// The panel keeps four rows, and its last row reads the consensus weight
    /// the walk has collected — not zero once the answer is in.
    #[test]
    fn the_panel_counts_ties_and_weight() {
        let story = state(0);
        let first = story.stats(0, Lang::En);
        assert_eq!(first.len(), 4);
        assert_eq!(
            number(&vars_at(&story, 0), "ties"),
            story.trace.optimal as f64
        );
        let last = story.timeline_len() - 1;
        let weight = story
            .trace
            .consensus_steps
            .last()
            .map_or(0, |step| step.score);
        assert_ne!(weight, 0);
        assert_eq!(number(&vars_at(&story, last), "weight"), f64::from(weight));
        assert_ne!(
            first[3].split_whitespace().last(),
            story.stats(last, Lang::En)[3].split_whitespace().last()
        );
    }

    /// Both specimens name themselves from the copy file, and the closing line
    /// carries the consensus the trace found — different for the two reads.
    #[test]
    fn the_last_frame_names_the_consensus() {
        let mut nodes = Vec::new();
        for index in 0..Poa::examples().len() {
            let story = state(index);
            for lang in [Lang::Zh, Lang::En] {
                assert!(!Poa::name(story.example(), lang).trim().is_empty());
            }
            let last = story.timeline_len() - 1;
            let still = Poa::still(&story, last, Lang::Zh);
            let consensus = story.trace.consensus_string();
            assert!(
                labels_of(&still)
                    .iter()
                    .any(|line| line.contains(&consensus)),
                "{index}: the closing line does not name {consensus}"
            );
            nodes.push(rows_of(&vars_at(&story, last), "nodes").len());
        }
        assert_ne!(nodes[0], nodes[1], "both reads end with the same graph");
    }
}
