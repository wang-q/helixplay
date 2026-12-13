//! Small parsimony: the tree votes, one column at a time.
//!
//! The tree is given, never built: four leaves, two inner nodes, a root. For
//! each column the reader watches the letters move up as sets and come back
//! down as single letters, paying a change wherever two sibling sets share
//! nothing. That is the whole algorithm, and the panel keeps a second tally
//! beside the real one — what counting the letters would have charged — so the
//! gap between the two rules is on screen rather than in a footnote.
//!
//! The picture is `assets/scenes/fitch/figure.hxs`, the words are its copy
//! files, and this file hands over the seven node records and the one tick's
//! numbers. No coordinate is computed here.

use helixlang::{Record, Var, Vars, record};
use helixplay_core::fitch::{self, DOWN, LEAVES, NODES, ROOT, Stage};

use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// Directory under `assets/scenes/` that holds this screen's figure and words.
const DIR: &str = "fitch";

/// One picture, all the way down: the tree is the whole answer.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Fitch, Category::Phylogeny, PAGE);

/// The parsimony screen.
pub struct Fitch;

/// One specimen, its run, and the page its figure is drawn on.
pub type State = Story<Fitch>;

impl Model for Fitch {
    type Trace = fitch::Trace;
    type Example = fitch::Example;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Fitch;
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Fitch));
    /// Seven node values, three node names and four species names, plus one
    /// brace on either side of each inner value — twenty runs on every tick.
    const POOL: Pool = Pool::Pinned(20);
    /// Six ticks a column, and each one is one node's worth of reading.
    const SPEED: f32 = 2.0;

    runs!(|example| fitch::trace(example), |trace| trace
        .timeline_len());

    /// The stage names the case the data fell in: which node pays on the way
    /// up, and whether its letter survives on the way down.
    fn stage(trace: &fitch::Trace, tick: usize) -> Option<&'static str> {
        Some(match trace.stage_at(tick.min(trace.timeline_len() - 1)) {
            Stage::Ask => "ask",
            Stage::Up { column, node } => {
                if trace.column(column).paid[node] {
                    "up.paid"
                } else {
                    "up.kept"
                }
            }
            Stage::Down { column, node } => {
                let column = trace.column(column);
                let last = trace.progress_at(tick).down == DOWN.len();
                if node == ROOT {
                    "down.root"
                } else if column.fixed[ROOT] == column.fixed[node] {
                    if last { "down.keep.last" } else { "down.keep" }
                } else if last {
                    "down.change.last"
                } else {
                    "down.change"
                }
            }
            Stage::Done => "done",
        })
    }

    /// The seven nodes as records (one per node, `{u,d}` together), the panel's
    /// numbers, and the words the data picked for this tick's sentence.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let tick = tick.min(trace.timeline_len() - 1);
        let progress = trace.progress_at(tick);
        let column = trace.column(progress.column);
        let symbols = trace.symbols(progress.column);
        let example = story.example();

        for (name, value) in [
            ("index", (progress.column + 1) as f64),
            ("count", trace.columns() as f64),
            ("cost", column.cost as f64),
            ("score", trace.score_upto(tick) as f64),
            ("naive", trace.naive_upto(tick) as f64),
            ("total", trace.total() as f64),
            ("naive_total", trace.naive_total() as f64),
        ] {
            scene_figure::num(vars, name, value);
        }

        let mut nodes: Vec<Record> = Vec::with_capacity(NODES);
        // The loop covers internal nodes too; `symbols` only holds the leaves.
        #[allow(clippy::needless_range_loop)]
        for node in 0..NODES {
            let leaf = node < LEAVES;
            let parent = parent_of(node);
            let has_set = progress.has_set(node);
            let has_letter = progress.has_letter(node);
            let working = progress.working(node);
            let set = if !leaf && has_set {
                set_text(&column.sets[node])
            } else {
                String::new()
            };
            let chosen = if !leaf && has_letter {
                letter_text(column.fixed[node])
            } else {
                String::new()
            };
            let set_shown = !leaf && has_set && !has_letter;
            let value = if leaf {
                letter_text(Some(symbols[node]))
            } else if has_letter {
                chosen.clone()
            } else if has_set {
                set_body(&column.sets[node])
            } else {
                String::new()
            };
            let name = if leaf {
                taxon(example, node, lang).to_owned()
            } else {
                node_name(node, lang).to_owned()
            };
            let hue = if leaf {
                base_hue(symbols[node])
            } else {
                "text"
            };
            let parent_set = parent.is_some_and(|up| progress.has_set(up));
            let changed =
                parent.is_some_and(|up| progress.has_letter(up)) && column.changed[node];
            nodes.push(record([
                ("node", Var::Num(node as f64)),
                ("name", Var::Text(name)),
                ("value", Var::Text(value)),
                ("set", Var::Text(set)),
                ("chosen", Var::Text(chosen)),
                ("set_shown", scene_figure::flag(set_shown)),
                ("hue", Var::Word(hue.to_owned())),
                ("leaf", scene_figure::flag(leaf)),
                ("has_set", scene_figure::flag(has_set)),
                ("has_letter", scene_figure::flag(has_letter)),
                ("working", scene_figure::flag(working)),
                ("paid", scene_figure::flag(column.paid[node])),
                ("parent_set", scene_figure::flag(parent_set)),
                ("changed", scene_figure::flag(changed)),
            ]));
        }
        vars.insert("nodes".to_owned(), Var::Records(nodes));

        let (who, children, set, chosen, parent) = match trace.stage_at(tick) {
            Stage::Ask => {
                let children =
                    child_list(example, trace, 0, &[0, 1, 2, 3], "child", lang, vars);
                (
                    String::new(),
                    children,
                    String::new(),
                    String::new(),
                    String::new(),
                )
            }
            Stage::Up { column, node } => {
                let children = child_list(
                    example,
                    trace,
                    column,
                    &children_of(node),
                    "pair",
                    lang,
                    vars,
                );
                (
                    node_name(node, lang).to_owned(),
                    children,
                    set_text(&trace.column(column).sets[node]),
                    String::new(),
                    String::new(),
                )
            }
            Stage::Down { column, node } => {
                let column = trace.column(column);
                let children = if node == ROOT {
                    String::new()
                } else {
                    child_list(
                        example,
                        trace,
                        progress.column,
                        &children_of(node),
                        "pair",
                        lang,
                        vars,
                    )
                };
                let parent = if node == ROOT {
                    String::new()
                } else {
                    letter_text(column.fixed[ROOT])
                };
                (
                    node_name(node, lang).to_owned(),
                    children,
                    set_text(&column.sets[node]),
                    letter_text(column.fixed[node]),
                    parent,
                )
            }
            Stage::Done => (
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
            ),
        };
        scene_figure::text(vars, "who", &who);
        scene_figure::text(vars, "children", &children);
        scene_figure::text(vars, "set", &set);
        scene_figure::text(vars, "chosen", &chosen);
        scene_figure::text(vars, "parent", &parent);
    }
}

/// One node's parent; the root has none.
fn parent_of(node: usize) -> Option<usize> {
    match node {
        0 | 1 => Some(4),
        2 | 3 => Some(5),
        4 | 5 => Some(ROOT),
        _ => None,
    }
}

/// An inner node's two children, left then right.
fn children_of(node: usize) -> [usize; 2] {
    match node {
        4 => [0, 1],
        5 => [2, 3],
        _ => [4, 5],
    }
}

/// An inner node's name in `lang`.
fn node_name(node: usize, lang: Lang) -> &'static str {
    let key = match node {
        4 => "node.left",
        5 => "node.right",
        _ => "node.root",
    };
    copy::lookup(DIR, key, lang)
        .unwrap_or_else(|| panic!("assets/scenes/{DIR}/copy.zh.txt: no `{key}`"))
}

/// A leaf's species name in `lang`.
fn taxon(example: &fitch::Example, leaf: usize, lang: Lang) -> &'static str {
    let (zh, en) = example.taxa[leaf];
    match lang {
        Lang::Zh => zh,
        Lang::En => en,
    }
}

/// A base's palette name, matching the codon wheel.
fn base_hue(letter: u8) -> &'static str {
    match letter {
        b'T' | b'U' => "base_u",
        b'C' => "base_c",
        b'A' => "base_a",
        b'G' => "base_g",
        _ => "text_secondary",
    }
}

/// A set printed as `{A,G}`, sorted the way the core keeps it.
fn set_text(letters: &[u8]) -> String {
    format!("{{{}}}", set_body(letters))
}

/// The same set without the braces, for the box that draws them itself.
fn set_body(letters: &[u8]) -> String {
    let mut text = String::new();
    for (index, letter) in letters.iter().enumerate() {
        if index > 0 {
            text.push(',');
        }
        text.push(*letter as char);
    }
    text
}

/// One optional letter as a string, empty when it has not been chosen yet.
fn letter_text(letter: Option<u8>) -> String {
    letter
        .map(|byte| (byte as char).to_string())
        .unwrap_or_default()
}

/// The children of `node` with their letters, glued by the copy file's two
/// templates.
fn child_list(
    example: &fitch::Example,
    trace: &fitch::Trace,
    column: usize,
    nodes: &[usize],
    stem: &str,
    lang: Lang,
    vars: &mut Vars,
) -> String {
    let symbols = trace.symbols(column);
    let scored = trace.column(column);
    copy::chain(
        DIR,
        stem,
        lang,
        nodes.len(),
        |index, vars| {
            let child = nodes[index];
            let (name, letter) = if child < LEAVES {
                (
                    taxon(example, child, lang).to_owned(),
                    letter_text(Some(symbols[child])),
                )
            } else {
                (
                    node_name(child, lang).to_owned(),
                    letter_text(scored.sets[child].first().copied()),
                )
            };
            vars.insert("name".to_owned(), Var::Text(name));
            vars.insert("letter".to_owned(), Var::Text(letter));
        },
        vars,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::figure_check;
    use crate::scene::{Driver, Phase};

    /// The shell's claims: every tick lands in a stage the file has a line for,
    /// the panel and the narration fill, and the drawing compiles.
    #[test]
    fn the_shell_checks_the_figure_and_its_words() {
        figure_check::audit::<Fitch>();
    }

    /// The first tick asks, the last one reports, and the counter's phase is
    /// rise while the sets climb and fall while the letters come down.
    #[test]
    fn the_stage_names_the_case_the_data_fell_in() {
        let story = State::at(0);
        assert_eq!(Fitch::stage(&story.trace, 0), Some("ask"));
        assert_eq!(Fitch::stage(&story.trace, 1), Some("up.kept"));
        assert_eq!(Fitch::stage(&story.trace, 8), Some("up.paid"));
        assert_eq!(Fitch::stage(&story.trace, 4), Some("down.root"));
        assert_eq!(Fitch::stage(&story.trace, 6), Some("down.keep.last"));
        assert_eq!(Fitch::stage(&story.trace, 30), Some("down.change.last"));
        assert_eq!(Fitch::stage(&story.trace, 37), Some("done"));
        assert_eq!(story.phase(1), Phase::Rise);
        assert_eq!(story.phase(4), Phase::Fall);
        assert_eq!(story.phase(37), Phase::Fall);
    }

    /// Two columns worked by hand: `A G G A` has no shared letter under either
    /// inner node, so both pay and the root keeps the union; `A A G G` keeps
    /// one letter on each side and the split is paid for at the root.
    #[test]
    fn a_column_shows_the_intersection_or_the_union_it_paid_for() {
        let story = State::at(0);
        let column = figure_check::rows_of(&figure_check::vars_at(&story, 15), "nodes");
        assert_eq!(figure_check::word_of(&column[4], "set"), "{A,G}");
        assert_eq!(figure_check::word_of(&column[5], "set"), "{A,G}");
        assert_eq!(figure_check::number_of(&column[4], "paid"), 1.0);
        assert_eq!(figure_check::number_of(&column[5], "paid"), 1.0);
        assert_eq!(figure_check::number_of(&column[ROOT], "paid"), 0.0);

        let column = figure_check::rows_of(&figure_check::vars_at(&story, 27), "nodes");
        assert_eq!(figure_check::word_of(&column[4], "set"), "{A}");
        assert_eq!(figure_check::word_of(&column[5], "set"), "{G}");
        assert_eq!(figure_check::word_of(&column[ROOT], "set"), "{A,G}");
        assert_eq!(figure_check::number_of(&column[ROOT], "paid"), 1.0);
    }

    /// Every column's cost is the number of branches that actually changed by
    /// the time its downward pass is done.
    #[test]
    fn every_column_pays_the_changes_the_downward_pass_found() {
        let story = State::at(0);
        for column in 0..story.trace.columns() {
            let tick = 1 + column * 6 + 5;
            let nodes =
                figure_check::rows_of(&figure_check::vars_at(&story, tick), "nodes");
            let changed = nodes
                .iter()
                .filter(|node| figure_check::number_of(node, "changed") > 0.0)
                .count();
            assert_eq!(
                changed,
                story.trace.column(column).cost,
                "column {}",
                column + 1
            );
        }
    }

    /// The panel keeps its four rows, and the last tick prints the two tallies
    /// from the same bag the sentences read.
    #[test]
    fn the_panel_keeps_four_rows_through_the_walk() {
        let story = State::at(0);
        let last = story.timeline_len() - 1;
        assert_eq!(Fitch::stats(&story, 0, Lang::Zh).len(), 4);
        let rows = Fitch::stats(&story, last, Lang::Zh);
        assert_eq!(rows.len(), 4);
        let vars = figure_check::vars_at(&story, last);
        assert_eq!(rows[1], copy::say(DIR, "stat.cost.line", Lang::Zh, &vars));
        assert_eq!(rows[2], copy::say(DIR, "stat.total.line", Lang::Zh, &vars));
        assert_eq!(rows[3], copy::say(DIR, "stat.naive.line", Lang::Zh, &vars));
    }

    /// The drawing is a function of the tick and of the specimen: a set appears
    /// over the leaves, and another specimen starts with other letters.
    #[test]
    fn the_picture_changes_with_the_tick_and_the_specimen() {
        let story = State::at(0);
        let ask = Fitch::still(&story, 0, Lang::Zh);
        let climb = Fitch::still(&story, 1, Lang::Zh);
        assert_ne!(
            figure_check::labels_of(&ask),
            figure_check::labels_of(&climb)
        );

        let other = State::at(1);
        let other_ask = Fitch::still(&other, 0, Lang::Zh);
        assert_ne!(
            figure_check::labels_of(&ask),
            figure_check::labels_of(&other_ask)
        );
    }
}
