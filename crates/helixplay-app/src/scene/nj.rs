//! Neighbour joining: the matrix that decided each join, and the tree it builds.
//!
//! The left panel is the distance matrix of the round that decided the join,
//! shown as a lower triangle with each row's sum beside it — Q is a function of
//! those sums, so the numbers that decide are on screen. The right panel is a
//! phylogram: leaves end at different distances from the root, which is exactly
//! what UPGMA's equal-rate assumption forbids.
//!
//! The drawing is `assets/scenes/nj/figure.hxs`: the cell's width, the gutter,
//! the tree's two ends, the leaf pitch and every ink a mark can take. What
//! arrives from here is the tick's data — each matrix cell's two indices and its
//! distance, each row's name and sum, each leaf's slot and depth, each branch's
//! two ends — so the file lays out the picture and this file only walks the run.

use helixlang::{Var, Vars, record};
#[cfg(test)]
use helixplay_core::nj::EXAMPLES;
use helixplay_core::nj::{NjExample, NjTrace};
use helixplay_core::tree::DistanceModel;

use crate::cli::Options;
use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{Category, Knob, Meta, Scene, ViewMarker};
use crate::scene_figure;
#[cfg(test)]
use crate::scene_specimen::Specimen;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// This screen's copy and drawing directory, `assets/scenes/nj/`.
const DIR: &str = "nj";

/// One distance matrix and the tree beside it.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Nj, Category::Phylogeny, PAGE);

/// Bar knob: which distance the matrix holds.
const DISTANCE: Phrase = Phrase::asset(DIR, "knob.distance");

/// Neighbour joining: the same distances, a tree whose branches differ.
pub struct Nj;

/// The open specimen and its run.
pub type State = Story<Nj>;

impl Model for Nj {
    type Trace = NjTrace;
    type Example = NjExample;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Nj;
    /// The whole picture is the file.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Nj));
    /// The matrix shrinks by a row each round and is gone at the end, so the
    /// list of runs is the walk's rather than a fixed length.
    const POOL: Pool = Pool::Grows;
    /// Four merges and a distance matrix rewritten under them: two seconds each,
    /// or the matrix looks like it jumped.
    const SPEED: f32 = 0.5;

    runs!(|example| example.trace(DistanceModel::P), |trace| trace
        .timeline_len());

    /// The distance model is a reading, not a sample: a reader who switched it
    /// keeps it when `E` brings the next specimen up.
    fn retrace(example: &'static Self::Example, previous: &Self::Trace) -> Self::Trace {
        example.trace(previous.model)
    }

    /// The question, one tick per join while it happens, then the finished tree.
    fn stage(trace: &NjTrace, tick: usize) -> Option<&'static str> {
        let tick = tick.min(trace.timeline_len() - 1);
        Some(if tick == 0 {
            "ask"
        } else if tick > trace.merge_count() {
            "done"
        } else {
            "merge"
        })
    }

    /// One tick's numbers: the round's matrix and row sums, the join being
    /// explained, and how much of the tree is already drawn.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let taxa = trace.leaves.len();
        let merges = trace.merge_count();
        let last = trace.timeline_len().saturating_sub(1);
        let tick = tick.min(last);
        let joined = trace.joined_at(tick);
        let shown = tick <= merges;
        let current = (1..=merges)
            .contains(&tick)
            .then(|| trace.steps[tick - 1].node);
        let step = joined.checked_sub(1).map(|index| &trace.steps[index]);

        scene_figure::num(vars, "taxa", taxa as f64);
        scene_figure::num(vars, "merges", merges as f64);
        scene_figure::num(vars, "joined", joined as f64);
        scene_figure::num(vars, "shown", u8::from(shown) as f64);
        scene_figure::num(vars, "alone", u8::from(!shown) as f64);
        scene_figure::num(vars, "max_depth", f64::from(trace.max_depth));
        scene_figure::num(vars, "q", step.map_or(0.0, |step| f64::from(step.q)));
        scene_figure::num(
            vars,
            "distance",
            step.map_or(0.0, |step| f64::from(step.distance)),
        );
        scene_figure::num(
            vars,
            "left_limb",
            step.map_or(0.0, |step| f64::from(step.left_limb.max(0.0))),
        );
        scene_figure::num(
            vars,
            "right_limb",
            step.map_or(0.0, |step| f64::from(step.right_limb.max(0.0))),
        );

        // The model's name is the copy file's, so the panel and the button print
        // one spelling.
        let model = match trace.model {
            DistanceModel::P => "model.p",
            DistanceModel::JukesCantor => "model.jc",
        };
        scene_figure::text(vars, "model", copy::sentence(DIR, model, lang));

        // The matrix: one record per lower-triangle cell, and one per row with
        // its label and sum. At the last tick both runs are empty, which is how
        // the file is told to step aside.
        let mut cells = Vec::new();
        let mut rows = Vec::new();
        let mut round = 0;
        if shown {
            let (active, matrix) = trace.matrix_at(tick);
            round = active.len();
            let pair = (1..=merges).contains(&tick).then(|| {
                let step = &trace.steps[tick - 1];
                let at = |node: usize| active.iter().position(|entry| *entry == node);
                (at(step.left), at(step.right))
            });
            let on_pair = |row: usize, col: usize| {
                matches!(pair, Some((Some(left), Some(right))) if
                    (row == left && col == right) || (row == right && col == left))
            };
            for row in 1..round {
                for col in 0..row {
                    cells.push(record([
                        ("row", Var::Num(row as f64)),
                        ("col", Var::Num(col as f64)),
                        ("value", Var::Num(f64::from(matrix[row * round + col]))),
                        ("pair", scene_figure::flag(on_pair(row, col))),
                    ]));
                }
            }
            for row in 0..round {
                let node = active[row];
                let sum: f32 = (0..round)
                    .filter(|col| *col != row)
                    .map(|col| matrix[row * round + col])
                    .sum();
                rows.push(record([
                    ("row", Var::Num(row as f64)),
                    ("label", Var::Text(cluster_label(trace, node))),
                    ("leaf", scene_figure::flag(trace.nodes[node].leaf.is_some())),
                    ("sum", Var::Num(f64::from(sum))),
                ]));
            }
        }
        scene_figure::num(vars, "round_n", round as f64);
        vars.insert("cells".to_owned(), Var::Records(cells));
        vars.insert("rows".to_owned(), Var::Records(rows));

        // The tree so far. Leaf slots are the input order; a join sits midway
        // between its children, so every branch is two numbers and a slot.
        let visible = trace.visible_nodes(joined);
        let mut linked = vec![false; taxa];
        let mut y = vec![0.0f64; trace.nodes.len()];
        for (leaf, slot) in y.iter_mut().take(taxa).enumerate() {
            *slot = leaf as f64;
        }
        for node in taxa..visible {
            if let (Some(left), Some(right)) =
                (trace.nodes[node].left, trace.nodes[node].right)
            {
                y[node] = (y[left] + y[right]) * 0.5;
                for child in [left, right] {
                    if child < taxa {
                        linked[child] = true;
                    }
                }
            }
        }

        let leaves: Vec<_> = (0..taxa)
            .map(|leaf| {
                record([
                    ("slot", Var::Num(leaf as f64)),
                    ("depth", Var::Num(f64::from(trace.nodes[leaf].depth))),
                    ("name", Var::Text(trace.leaves[leaf].clone())),
                    ("linked", scene_figure::flag(linked[leaf])),
                ])
            })
            .collect();
        vars.insert("leaves".to_owned(), Var::Records(leaves));

        let mut edges = Vec::new();
        let mut spines = Vec::new();
        for node in taxa..visible {
            let (Some(left), Some(right)) =
                (trace.nodes[node].left, trace.nodes[node].right)
            else {
                continue;
            };
            let live = current == Some(node);
            spines.push(record([
                ("depth", Var::Num(f64::from(trace.nodes[node].depth))),
                ("y1", Var::Num(y[left])),
                ("y2", Var::Num(y[right])),
                ("live", scene_figure::flag(live)),
            ]));
            for child in [left, right] {
                edges.push(record([
                    ("depth_from", Var::Num(f64::from(trace.nodes[node].depth))),
                    ("depth_to", Var::Num(f64::from(trace.nodes[child].depth))),
                    ("y", Var::Num(y[child])),
                    ("live", scene_figure::flag(live)),
                ]));
            }
        }
        vars.insert("edges".to_owned(), Var::Records(edges));
        vars.insert("spines".to_owned(), Var::Records(spines));

        // The two sides of the join, named for the narration sentence.
        if let Some(step) = step {
            let left = side_name(trace, step.left, lang, vars);
            scene_figure::text(vars, "left", &left);
            let right = side_name(trace, step.right, lang, vars);
            scene_figure::text(vars, "right", &right);
        }
    }

    /// One button: the distance the matrix is read under.
    fn knobs(story: &Story<Self>, lang: Lang) -> Vec<Knob> {
        let model = match story.trace.model {
            DistanceModel::P => "model.p",
            DistanceModel::JukesCantor => "model.jc",
        };
        vec![Knob::new(
            DISTANCE,
            copy::say(DIR, model, lang, &Vars::new()),
        )]
    }

    /// The other distance model, and a rebuild of the same specimens under it.
    fn turn(story: &mut Story<Self>, index: usize) {
        if index != 0 {
            return;
        }
        let model = match story.trace.model {
            DistanceModel::P => DistanceModel::JukesCantor,
            DistanceModel::JukesCantor => DistanceModel::P,
        };
        story.trace = story.example().trace(model);
    }

    /// `--distance jc` opens on the corrected reading.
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
        if story.trace.model != model {
            story.trace = story.example().trace(model);
        }
    }
}

/// Name of one side of a join: the taxon, or every taxon in the cluster.
fn side_name(trace: &NjTrace, node: usize, lang: Lang, vars: &mut Vars) -> String {
    if trace.nodes[node].leaf.is_some() {
        return cluster_label(trace, node);
    }
    let names = trace
        .descendants(node)
        .into_iter()
        .map(|leaf| Var::Text(trace.leaves[leaf].clone()));
    copy::chain_of(DIR, "join", "item", lang, names, vars)
}

/// Label for a cluster row: the taxon itself, or its first member plus an
/// ellipsis, which tells two same-sized clusters apart.
fn cluster_label(trace: &NjTrace, node: usize) -> String {
    match trace.nodes[node].leaf {
        Some(leaf) => trace.leaves[leaf].clone(),
        None => format!("{}…", trace.leaves[trace.descendants(node)[0]]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::cli::Options;
    use crate::figure_check::{labels_of, number_of, rows_of, word_of};
    use crate::scene::Driver;

    fn state() -> State {
        State::new(&Options::default())
    }

    /// The shell's claims: every tick lands in a stage the file has a line for,
    /// the drawing compiles, and the pool may change length.
    #[test]
    fn the_shell_holds() {
        crate::figure_check::audit::<Nj>();
    }

    /// Four panel rows on every tick, in both languages, and each says the
    /// file's own line for the reading it is.
    #[test]
    fn four_rows_of_panel_on_every_tick() {
        let state = state();
        for tick in 0..state.timeline_len() {
            for lang in [Lang::Zh, Lang::En] {
                let rows = state.stats(tick, lang);
                assert_eq!(rows.len(), 4, "tick {tick}: {rows:?}");
                assert!(rows.iter().all(|row| !row.trim().is_empty()), "tick {tick}");
                assert!(
                    !state.narration(tick, lang).trim().is_empty(),
                    "tick {tick}"
                );
            }
        }

        let vars = Nj::vars(&state, 0, Lang::Zh);
        assert_eq!(
            state.stats(0, Lang::Zh)[0],
            copy::say(DIR, "stat.model.line", Lang::Zh, &vars)
        );
        assert_eq!(
            state.stats(0, Lang::Zh)[1],
            copy::say(DIR, "stat.q.none", Lang::Zh, &vars)
        );
        let vars = Nj::vars(&state, 1, Lang::Zh);
        assert_eq!(
            state.stats(1, Lang::Zh)[1],
            copy::say(DIR, "stat.q.line", Lang::Zh, &vars)
        );
        assert_eq!(
            state.stats(1, Lang::Zh)[2],
            copy::say(DIR, "stat.limbs.line", Lang::Zh, &vars)
        );
    }

    /// The matrix the tick shows is the round that decided that join: one row
    /// fewer each time, the values and sums the run's own, and gone at the end.
    #[test]
    fn the_matrix_shrinks_by_one_row_a_round() {
        let state = state();
        let trace = &state.trace;
        let taxa = trace.leaves.len();
        let merges = trace.merge_count();
        for tick in 0..=merges {
            let vars = Nj::bag(&state, tick, Lang::Zh);
            let round = number_of(&vars, "round_n") as usize;
            // The tick shows the matrix that *decided* its join: the first
            // join still reads the full table, and the next tick is one shorter.
            let expected = if tick == 0 { taxa } else { taxa + 1 - tick };
            assert_eq!(round, expected, "tick {tick}");
            let (active, matrix) = trace.matrix_at(tick);
            assert_eq!(active.len(), round);

            let cells = rows_of(&vars, "cells");
            assert_eq!(cells.len(), round * round.saturating_sub(1) / 2);
            for cell in &cells {
                let row = number_of(cell, "row") as usize;
                let col = number_of(cell, "col") as usize;
                assert!(col < row && row < round, "({row}, {col}) in {round}");
                let want = f64::from(matrix[row * round + col]);
                assert!((number_of(cell, "value") - want).abs() < 1e-6);
            }

            let rows = rows_of(&vars, "rows");
            assert_eq!(rows.len(), round);
            for row in &rows {
                let at = number_of(row, "row") as usize;
                let sum: f32 = (0..round)
                    .filter(|col| *col != at)
                    .map(|col| matrix[at * round + col])
                    .sum();
                assert!((number_of(row, "sum") - f64::from(sum)).abs() < 1e-5);
            }
        }

        let last = Nj::bag(&state, merges + 1, Lang::Zh);
        assert_eq!(number_of(&last, "round_n"), 0.0);
        assert_eq!(number_of(&last, "shown"), 0.0);
        assert_eq!(number_of(&last, "alone"), 1.0);
        assert!(rows_of(&last, "cells").is_empty());
        assert!(rows_of(&last, "rows").is_empty());
    }

    /// The tree's joins arrive in the run's order; the join being explained is
    /// the only lit one; every leaf keeps its slot and depth.
    #[test]
    fn the_tree_grows_one_join_a_tick() {
        let state = state();
        let trace = &state.trace;
        let taxa = trace.leaves.len();
        let merges = trace.merge_count();
        for tick in 0..trace.timeline_len() {
            let vars = Nj::bag(&state, tick, Lang::Zh);
            let joined = number_of(&vars, "joined") as usize;
            let visible = trace.visible_nodes(joined);
            let spines = rows_of(&vars, "spines");
            let edges = rows_of(&vars, "edges");
            assert_eq!(spines.len(), visible - taxa, "tick {tick}");
            assert_eq!(edges.len(), 2 * (visible - taxa), "tick {tick}");

            for (offset, spine) in spines.iter().enumerate() {
                let node = taxa + offset;
                assert!(
                    (number_of(spine, "depth") - f64::from(trace.nodes[node].depth))
                        .abs()
                        < 1e-6
                );
                let lit =
                    tick >= 1 && tick <= merges && trace.steps[tick - 1].node == node;
                assert_eq!(number_of(spine, "live"), f64::from(u8::from(lit)));
            }

            let leaves = rows_of(&vars, "leaves");
            assert_eq!(leaves.len(), taxa);
            for (slot, leaf) in leaves.iter().enumerate() {
                assert_eq!(number_of(leaf, "slot") as usize, slot);
                assert_eq!(word_of(leaf, "name"), trace.leaves[slot]);
                let depth = f64::from(trace.nodes[slot].depth);
                assert!((number_of(leaf, "depth") - depth).abs() < 1e-6);
            }
        }
    }

    /// The last tick loses the matrix and the tree takes the room: fewer runs,
    /// and every leaf name still present.
    #[test]
    fn the_matrix_goes_and_the_tree_takes_the_width() {
        let state = state();
        let first = labels_of(&Nj::still(&state, 0, Lang::Zh));
        let last = labels_of(&Nj::still(&state, state.timeline_len() - 1, Lang::Zh));
        assert!(first.len() > last.len(), "{} {}", first.len(), last.len());
        for leaf in &state.trace.leaves {
            assert!(first.contains(leaf), "{leaf} at tick zero");
            assert!(last.contains(leaf), "{leaf} at the last tick");
        }
        let alone = Nj::bag(&state, state.timeline_len() - 1, Lang::Zh);
        assert_eq!(number_of(&alone, "alone"), 1.0);
    }

    /// The button flips the distance model and rebuilds the same run under it;
    /// `--distance jc` opens on the corrected reading.
    #[test]
    fn the_distance_dial_rebuilds_the_tree() {
        let mut state = state();
        assert_eq!(state.trace.model, DistanceModel::P);
        let before = state.trace.steps[0].left_limb;
        assert_eq!(state.knobs(Lang::Zh).len(), 1);
        state.turn(0);
        assert_eq!(state.trace.model, DistanceModel::JukesCantor);
        assert!((before - state.trace.steps[0].left_limb).abs() > 1e-6);
        assert_eq!(
            state.knobs(Lang::Zh)[0].value,
            copy::say(DIR, "model.jc", Lang::Zh, &Vars::new())
        );
        state.turn(0);
        assert_eq!(state.trace.model, DistanceModel::P);

        let opened = State::new(&Options {
            distance: Some("jc".to_owned()),
            ..Default::default()
        });
        assert_eq!(opened.trace.model, DistanceModel::JukesCantor);
    }

    /// The script: the question first, one line per join, then the finished
    /// tree. No two waits say the same sentence, because the data differs.
    #[test]
    fn the_script_asks_joins_then_stops() {
        let state = state();
        let trace = &state.trace;
        let merges = trace.merge_count();
        assert_eq!(Nj::stage(trace, 0), Some("ask"));
        for tick in 1..=merges {
            assert_eq!(Nj::stage(trace, tick), Some("merge"));
        }
        assert_eq!(Nj::stage(trace, merges + 1), Some("done"));

        let vars = Nj::vars(&state, 0, Lang::Zh);
        assert_eq!(
            state.narration(0, Lang::Zh),
            copy::say(DIR, "nar.ask", Lang::Zh, &vars)
        );
        assert_ne!(state.narration(1, Lang::Zh), state.narration(2, Lang::Zh));
        assert_ne!(
            state.narration(merges, Lang::Zh),
            state.narration(merges + 1, Lang::Zh)
        );
    }

    /// The two specimens name themselves and ask their own question in both
    /// languages; the names and the questions are the copy file's.
    #[test]
    fn every_specimen_names_itself_and_asks_its_question() {
        for example in <NjExample as Specimen>::all() {
            for lang in [Lang::Zh, Lang::En] {
                assert!(!example.name(lang).trim().is_empty(), "{}", example.id);
                let key = format!("question.{}", example.id);
                let asked = copy::lookup(DIR, &key, lang)
                    .unwrap_or_else(|| panic!("{key} in {lang:?}"));
                assert!(!asked.trim().is_empty(), "{} in {lang:?}", example.id);
            }
        }
    }

    /// Two clusters of the same size are named differently, or the matrix's two
    /// "six leaves" rows read as the same row.
    #[test]
    fn two_clusters_of_the_same_size_are_named_differently() {
        let entry = helixplay_core::nj::example("nj-strains").expect("built-in example");
        let trace = entry.trace(DistanceModel::P);
        let first = trace.steps[0].node;
        let second = trace.steps[1].node;
        assert_eq!(cluster_label(&trace, first), "st-03…");
        assert_eq!(cluster_label(&trace, second), "st-05…");
    }

    /// Every value is five characters at three places, which is the width the
    /// figure sizes a cell's number against.
    #[test]
    fn every_distance_writes_three_places_inside_a_cell() {
        for entry in EXAMPLES {
            for model in [DistanceModel::P, DistanceModel::JukesCantor] {
                let trace = entry.trace(model);
                for step in &trace.steps {
                    for value in &step.matrix {
                        let text = format!("{value:.3}");
                        assert_eq!(text.chars().count(), 5, "{text} in {}", entry.id);
                    }
                }
            }
        }
    }
}
