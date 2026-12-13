//! Sequencing by hybridization: a spectrum of reads walked back into a genome.
//!
//! The one screen in here whose subject is a graph rather than a table or a
//! tree. Two graphs can be drawn from the same pile of reads, and one of the
//! bar's buttons switches between them:
//!
//! * **reads as edges** — each read runs between the `(l-1)`-mer it starts with
//!   and the one it ends with, so the genome is a walk crossing every edge once
//!   (Euler, linear). This is the default picture.
//! * **reads as vertices** — each read is a node of its own and an overlap is
//!   an arc between two reads, so the same genome is a path through every
//!   vertex once (Hamiltonian, NP-hard). This is the obvious graph, and the
//!   reason the other one exists.
//!
//! Either way the nodes sit on one line in the order the walk first meets them:
//! forward arcs bow above it, the ones that double back bow below, and the
//! assembled string grows along the bottom.
//!
//! The third button stops asking about the walk and asks about the shape. It
//! presses the same Euler graph flat: every stretch the walk has no choice
//! about becomes one straight ridge, only the junctions keep a box, and a
//! junction that splits and rejoins shows its two sides bowing apart. The
//! picture then says what an assembler actually hands back — five contigs, not
//! one genome — and where the answers stop being forced.
//!
//! **The picture and the words are files** (2026-12-14). `figure.hxs` owns the
//! pitch of the node line, the bows above and below it, the box of a node, the
//! loop of a self-edge, the string row and the caption; the two `copy.*.txt`
//! files own every sentence — the opening, the per-step line, the closing
//! line, the panel rows and the three buttons. What is left here is one tick's
//! facts: which slot a node sits in, which slot an arc runs between, how far
//! along its ridge a read sits, and which marks are already crossed. No number
//! here is a coordinate and no colour is spelled here.

use helixlang::{Record, Var, Vars, record};
use helixplay_core::sbh::{self, SbhTrace};

use crate::cli::Options;
use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{Category, Knob, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// This screen's copy and figure directory, `assets/scenes/sbh/`.
const DIR: &str = "sbh";

/// One line of boxes with arcs above it and the assembled string under them:
/// one picture, no footer of its own, so the canvas is the whole room.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Sbh, Category::Mapping, PAGE);

/// The button that swaps which walk is on screen.
const WALKS: Phrase = Phrase::asset(DIR, "knob.walks");
/// The button that says what a read is in the picture.
const VERTEX: Phrase = Phrase::asset(DIR, "knob.vertex");
/// The button that presses the graph flat.
const DRAWING: Phrase = Phrase::asset(DIR, "knob.drawing");

/// The shortest-superstring screen.
pub struct Sbh;

/// The open specimen, its run, and the page its figure is drawn on.
pub type State = Story<Sbh>;

/// Which graph is on screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View {
    /// Reads are edges, `(l-1)`-mers are vertices: the Euler picture.
    #[default]
    Edges,
    /// Reads are vertices, overlaps are edges: the Hamiltonian picture.
    Vertices,
    /// The same Euler graph, pressed flat: forced runs become one ridge line
    /// and only the junctions keep a box.
    Skeleton,
}

impl View {
    /// Whether the vertices in the picture are `(l-1)`-mers rather than reads.
    fn reads_are_edges(self) -> bool {
        !matches!(self, View::Vertices)
    }

    /// Switches what a read is, dropping the skeleton if it is on: the flat
    /// picture only exists for the Euler graph.
    fn flip_points(self) -> Self {
        match self {
            View::Edges | View::Skeleton => View::Vertices,
            View::Vertices => View::Edges,
        }
    }

    /// Presses the Euler graph flat, or lets it back out.
    fn flip_skeleton(self) -> Self {
        match self {
            View::Skeleton => View::Edges,
            _ => View::Skeleton,
        }
    }
}

/// One specimen's run and the picture the reader asked for.
///
/// The view is the reader's, like a knob setting: a switch of specimen keeps it
/// (`retrace`), and only `E` starts a new run.
pub struct Run {
    /// The walk this screen replays.
    pub trace: SbhTrace,
    /// Which graph the walk is drawn on.
    pub view: View,
}

impl Model for Sbh {
    type Trace = Run;
    type Example = sbh::SbhExample;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Sbh;
    /// The whole screen is `assets/scenes/sbh/figure.hxs`, so nothing is
    /// painted here.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Sbh));
    /// The assembled string arrives one base per tick, and it is the only list
    /// that grows: the nodes, the arcs and the flat picture's read labels are
    /// fixed for a specimen, so the pool is `Grows` rather than `Same`.
    const POOL: Pool = Pool::Grows;

    runs!(
        |example| Run {
            trace: example.trace(),
            view: View::Edges,
        },
        |run| run.trace.timeline_len()
    );

    /// A switch of specimen keeps the picture: which graph is drawn is the
    /// reader's choice, not the specimen's.
    fn retrace(example: &'static Self::Example, previous: &Self::Trace) -> Self::Trace {
        Run {
            trace: example.trace(),
            view: previous.view,
        }
    }

    /// `--view` opens on its own picture; the bar's buttons own it from there.
    fn open(story: &mut Story<Self>, options: &Options) {
        story.trace.view = match options.view.as_deref() {
            Some("vertices" | "points" | "tsp" | "ssp") => View::Vertices,
            Some("skeleton" | "runs" | "contigs") => View::Skeleton,
            _ => View::Edges,
        };
    }

    /// The stage is what the eye is following: the opening question (which
    /// picture it asks about), one crossed edge, or the closing line — and on
    /// the flat picture the run replaces the edge as the unit of the sentence.
    fn stage(trace: &Self::Trace, tick: usize) -> Option<&'static str> {
        let last = trace.trace.timeline_len().saturating_sub(1);
        if tick == 0 {
            return Some(match trace.view {
                View::Edges => "open",
                View::Vertices => "open.points",
                View::Skeleton => "open.runs",
            });
        }
        if tick >= last {
            return Some(match trace.view {
                View::Skeleton => "close.run",
                _ if trace.trace.paths().len() > 1 => "close.many",
                _ => "close.one",
            });
        }
        Some(match trace.view {
            View::Skeleton => "step.run",
            _ => "step",
        })
    }

    /// One tick's facts: the two tables of marks, the string so far, and the
    /// sentences the data picks.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let view = story.trace.view;
        let trace = &story.trace.trace;
        let last = trace.timeline_len().saturating_sub(1);
        let tick = tick.min(last);
        let picture = Picture::build(trace, view);
        let walked = picture.walked_at(tick);
        let current_arc = picture.arc_at(tick);
        let current_node = picture.node_at(tick);
        let text = trace.string_at(tick);
        let finished = trace.string_of(trace.walk());
        let junctions = trace.junctions().iter().filter(|flag| **flag).count();
        let arcs_n = match view {
            View::Vertices => picture.arc_count(),
            _ => trace.edges().len(),
        };

        let mut used = vec![false; picture.arc_count()];
        for arc in &picture.walk[..walked] {
            used[*arc] = true;
        }
        let state = |index: usize| {
            if current_arc == Some(index) {
                2.0
            } else if used[index] {
                1.0
            } else {
                0.0
            }
        };

        scene_figure::num(vars, "nodes_n", picture.node_count() as f64);
        scene_figure::num(vars, "arcs_n", arcs_n as f64);
        scene_figure::num(vars, "reads_n", trace.reads().len() as f64);
        scene_figure::num(vars, "walked", walked as f64);
        scene_figure::num(vars, "bases", text.chars().count() as f64);
        scene_figure::num(vars, "string_len", finished.chars().count() as f64);
        scene_figure::num(vars, "walks", trace.paths().len() as f64);
        scene_figure::num(vars, "walk", (trace.chosen() + 1) as f64);
        scene_figure::num(vars, "runs", trace.contigs() as f64);
        scene_figure::num(vars, "junctions", junctions as f64);
        vars.insert("started".to_owned(), scene_figure::flag(!text.is_empty()));
        vars.insert(
            "skeleton".to_owned(),
            scene_figure::flag(view == View::Skeleton),
        );

        let nodes: Vec<Record> = (0..picture.node_count())
            .map(|node| {
                record([
                    ("slot", Var::Num(picture.slots[node] as f64)),
                    ("label", Var::Text(picture.nodes[node].clone())),
                    ("boxed", scene_figure::flag(picture.boxed[node])),
                    ("current", scene_figure::flag(current_node == Some(node))),
                ])
            })
            .collect();
        vars.insert("nodes".to_owned(), Var::Records(nodes));

        let mut arcs = Vec::new();
        let mut loops = Vec::new();
        match view {
            View::Skeleton => {
                for run in trace.unitigs() {
                    let head = run[0];
                    let tail = *run.last().unwrap();
                    let from = trace.edges()[head].from;
                    let to = trace.edges()[tail].to;
                    arcs.push(record([
                        ("from", Var::Num(picture.slots[from] as f64)),
                        ("to", Var::Num(picture.slots[to] as f64)),
                        ("label", Var::Text(trace.read(head).to_owned())),
                        ("state", Var::Num(state(head))),
                        ("kind", Var::Num(f64::from(picture.kinds[head]))),
                        ("box_from", scene_figure::flag(picture.boxed[from])),
                        ("box_to", scene_figure::flag(picture.boxed[to])),
                    ]));
                }
            }
            View::Edges | View::Vertices => {
                for (index, arc) in picture.arcs.iter().enumerate() {
                    if arc.from == arc.to {
                        // No chord to bow: the drawing keeps a small circle on
                        // the node instead.
                        loops.push(record([
                            ("slot", Var::Num(picture.slots[arc.from] as f64)),
                            ("label", Var::Text(arc.label.clone())),
                            ("state", Var::Num(state(index))),
                        ]));
                        continue;
                    }
                    arcs.push(record([
                        ("from", Var::Num(picture.slots[arc.from] as f64)),
                        ("to", Var::Num(picture.slots[arc.to] as f64)),
                        ("label", Var::Text(arc.label.clone())),
                        ("state", Var::Num(state(index))),
                        ("kind", Var::Num(0.0)),
                        ("box_from", scene_figure::flag(picture.boxed[arc.from])),
                        ("box_to", scene_figure::flag(picture.boxed[arc.to])),
                    ]));
                }
            }
        }
        vars.insert("arcs".to_owned(), Var::Records(arcs));
        vars.insert("loops".to_owned(), Var::Records(loops));

        let mut reads = Vec::new();
        if view == View::Skeleton {
            for run in trace.unitigs() {
                let count = run.len();
                let from = trace.edges()[run[0]].from;
                let to = trace.edges()[*run.last().unwrap()].to;
                let kind = f64::from(picture.kinds[run[0]]);
                for (step, edge) in run.iter().enumerate() {
                    reads.push(record([
                        ("label", Var::Text(trace.read(*edge).to_owned())),
                        ("state", Var::Num(state(*edge))),
                        ("kind", Var::Num(kind)),
                        ("from", Var::Num(picture.slots[from] as f64)),
                        ("to", Var::Num(picture.slots[to] as f64)),
                        ("step", Var::Num(step as f64)),
                        ("steps", Var::Num(count as f64)),
                        ("box_from", scene_figure::flag(picture.boxed[from])),
                        ("box_to", scene_figure::flag(picture.boxed[to])),
                    ]));
                }
            }
        }
        vars.insert("reads".to_owned(), Var::Records(reads));

        let chars: Vec<Record> = text
            .chars()
            .enumerate()
            .map(|(slot, letter)| {
                record([
                    ("slot", Var::Num(slot as f64)),
                    ("letter", Var::Text(letter.to_string())),
                    (
                        "latest",
                        scene_figure::flag(slot + 1 == text.chars().count()),
                    ),
                ])
            })
            .collect();
        vars.insert("chars".to_owned(), Var::Records(chars));

        if let Some(edge) = trace.edge_at(tick) {
            let from = trace.node(trace.edges()[edge].from);
            let to = trace.node(trace.edges()[edge].to);
            let base = to.chars().next_back().map(String::from).unwrap_or_default();
            scene_figure::text(vars, "read", trace.read(edge));
            scene_figure::text(vars, "from", from);
            scene_figure::text(vars, "to", to);
            scene_figure::text(vars, "base", &base);
            scene_figure::num(
                vars,
                "run",
                run_of(trace, edge).map_or(0.0, |run| (run + 1) as f64),
            );
            let step_key = if tick == 1 { "step.first" } else { "step.next" };
            let step = copy::say(DIR, step_key, lang, vars);
            scene_figure::text(vars, "step", &step);
            let body_key = match view {
                View::Skeleton if tick == 1 => "body.first.run",
                View::Skeleton => "body.next.run",
                _ if tick == 1 => "body.first",
                _ => "body.next",
            };
            let body = copy::say(DIR, body_key, lang, vars);
            scene_figure::text(vars, "body", &body);
        }
        scene_figure::text(vars, "assembled", &text);
        if tick == last && tick > 0 {
            let done_key = match view {
                View::Skeleton => "done.runs",
                _ if trace.paths().len() > 1 => "done.many",
                _ => "done.one",
            };
            let done = copy::say(DIR, done_key, lang, vars);
            scene_figure::text(vars, "done", &done);
        }
    }

    /// The three buttons: the walk, what a read is, and how flat to press the
    /// graph.
    fn knobs(story: &Story<Self>, lang: Lang) -> Vec<Knob> {
        let trace = &story.trace.trace;
        let paths = trace.paths().len();
        let walks = if paths <= 1 {
            // Nothing to switch to: the button reads grey rather than doing
            // the same thing twice.
            Knob::stuck(WALKS, copy::say(DIR, "knob.only", lang, &Vars::new()))
        } else {
            let mut vars = Vars::new();
            scene_figure::num(&mut vars, "walk", (trace.chosen() + 1) as f64);
            scene_figure::num(&mut vars, "walks", paths as f64);
            Knob::new(WALKS, copy::say(DIR, "knob.walks.value", lang, &vars))
        };
        let vertex = if story.trace.view.reads_are_edges() {
            "knob.vertex.edges"
        } else {
            "knob.vertex.points"
        };
        let drawing = if story.trace.view == View::Skeleton {
            "knob.drawing.runs"
        } else {
            "knob.drawing.whole"
        };
        vec![
            walks,
            Knob::new(VERTEX, copy::sentence(DIR, vertex, lang)),
            Knob::new(DRAWING, copy::sentence(DIR, drawing, lang)),
        ]
    }

    /// First button walks the graph the other way round; second swaps which
    /// thing is a vertex; third presses the graph flat.
    fn turn(story: &mut Story<Self>, index: usize) {
        match index {
            0 if story.trace.trace.paths().len() > 1 => {
                let next = story.trace.trace.chosen() + 1;
                story.trace.trace.choose(next);
            }
            1 => story.trace.view = story.trace.view.flip_points(),
            2 => story.trace.view = story.trace.view.flip_skeleton(),
            _ => {}
        }
    }
}

/// One arc of the drawn graph: where it leaves, where it lands, what it says.
struct Arc {
    from: usize,
    to: usize,
    label: String,
}

/// What is drawn: node labels, arcs, where each node sits, and the arc order
/// the walk crosses them in. Both views fill this in, so the facts below never
/// ask which one it is looking at.
struct Picture {
    nodes: Vec<String>,
    arcs: Vec<Arc>,
    /// Graph node id -> position on the line.
    slots: Vec<usize>,
    /// Arc indices in the order the replay crosses them.
    walk: Vec<usize>,
    /// Nodes the picture keeps a box around. Every node in the two full
    /// pictures; only the junctions once the graph is pressed flat.
    boxed: Vec<bool>,
    /// How the arc bows, as a class the figure turns into pixels: `0` flat,
    /// `1` up, `2` down, `3` a run that doubles back.
    kinds: Vec<u8>,
}

impl Picture {
    /// Builds the picture for `view` out of the same trace.
    fn build(trace: &SbhTrace, view: View) -> Self {
        let (nodes, arcs, walk): (Vec<String>, Vec<Arc>, Vec<usize>) = match view {
            View::Edges | View::Skeleton => {
                let nodes = trace.nodes().to_vec();
                let arcs = trace
                    .edges()
                    .iter()
                    .enumerate()
                    .map(|(index, edge)| Arc {
                        from: edge.from,
                        to: edge.to,
                        label: trace.read(index).to_owned(),
                    })
                    .collect();
                (nodes, arcs, trace.walk().to_vec())
            }
            View::Vertices => {
                let nodes = trace.reads().to_vec();
                let pairs = trace.overlaps();
                let arcs = pairs
                    .iter()
                    .map(|(earlier, later)| Arc {
                        from: *earlier,
                        to: *later,
                        // Two reads overlap on exactly the bases the Euler
                        // edge would have crossed: the shared `(l-1)`-mer.
                        label: trace.node(trace.edges()[*earlier].to).to_owned(),
                    })
                    .collect();
                let walk = trace
                    .walk()
                    .windows(2)
                    .filter_map(|step| {
                        pairs.iter().position(|pair| *pair == (step[0], step[1]))
                    })
                    .collect();
                (nodes, arcs, walk)
            }
        };
        let slots = visit_order(&arcs, &walk, nodes.len());
        let boxed = match view {
            View::Skeleton => trace.junctions(),
            _ => vec![true; nodes.len()],
        };
        let kinds = match view {
            View::Skeleton => skeleton_kinds(trace, &slots),
            _ => vec![0; arcs.len()],
        };
        Self {
            nodes,
            arcs,
            slots,
            walk,
            boxed,
            kinds,
        }
    }

    /// Nodes in the picture.
    fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Arcs in the picture.
    fn arc_count(&self) -> usize {
        self.arcs.len()
    }

    /// Arcs crossed by `tick`; the vertex picture has one arc fewer than it
    /// has reads, so the last tick simply has nothing left to cross.
    fn walked_at(&self, tick: usize) -> usize {
        tick.min(self.walk.len())
    }

    /// The arc crossed at `tick`; `None` at tick 0 and once the walk is done.
    fn arc_at(&self, tick: usize) -> Option<usize> {
        self.walk.get(tick.checked_sub(1)?).copied()
    }

    /// Where the walk stands at `tick`: the node it has just arrived at.
    fn node_at(&self, tick: usize) -> Option<usize> {
        match self.walked_at(tick) {
            0 => self.walk.first().map(|arc| self.arcs[*arc].from),
            walked => self.walk.get(walked - 1).map(|arc| self.arcs[*arc].to),
        }
    }
}

/// Numbers the nodes in the order the walk first meets them: the walk then runs
/// left to right, and every arc that doubles back stands out below.
fn visit_order(arcs: &[Arc], walk: &[usize], nodes: usize) -> Vec<usize> {
    let mut slots = vec![usize::MAX; nodes];
    let mut next = 0;
    for arc in walk {
        let arc = &arcs[*arc];
        for node in [arc.from, arc.to] {
            if slots[node] == usize::MAX {
                slots[node] = next;
                next += 1;
            }
        }
    }
    for slot in &mut slots {
        if *slot == usize::MAX {
            *slot = next;
            next += 1;
        }
    }
    slots
}

/// Marks every read that sits inside a bubble; everything else is a stretch of
/// ridge the walk has no choice about, or a run that doubles back and needs
/// room of its own.
fn skeleton_kinds(trace: &SbhTrace, slots: &[usize]) -> Vec<u8> {
    let runs = trace.unitigs();
    let bubbles = trace.bubbles();
    let mut kinds = vec![0; trace.edges().len()];
    for (index, run) in runs.iter().enumerate() {
        let from = trace.edges()[run[0]].from;
        let to = trace.edges()[*run.last().unwrap()].to;
        let side = bubbles
            .iter()
            .find_map(|bubble| bubble.sides.iter().position(|side| *side == index));
        let kind = match side {
            Some(side) if side % 2 == 0 => 1,
            Some(_) => 2,
            None if slots[from] > slots[to] => 3,
            None => 0,
        };
        for edge in run {
            kinds[*edge] = kind;
        }
    }
    kinds
}

/// Which run the walk meets first, second, ...: `edge`'s number in that order,
/// counted from 0. Numbering by the walk keeps the picture's runs in the order
/// the reader meets them, not in edge order.
fn run_of(trace: &SbhTrace, edge: usize) -> Option<usize> {
    let runs = trace.unitigs();
    let walk = trace.walk();
    let mut order: Vec<(usize, usize)> = runs
        .iter()
        .enumerate()
        .map(|(index, run)| {
            let first = walk
                .iter()
                .position(|step| run.contains(step))
                .unwrap_or(usize::MAX);
            (first, index)
        })
        .collect();
    order.sort_unstable();
    let here = runs.iter().position(|run| run.contains(&edge))?;
    order.iter().position(|(_, index)| *index == here)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::figure_check;
    use crate::scene::Driver;

    #[test]
    fn the_shell_checks_the_figure_and_its_words() {
        figure_check::audit::<Sbh>();
    }

    /// The order the walk meets them is a permutation of the slots, on every
    /// picture and every specimen.
    #[test]
    fn the_walk_line_orders_every_node_once() {
        for index in 0..sbh::EXAMPLES.len() {
            for view in [View::Edges, View::Vertices, View::Skeleton] {
                let mut story = Story::<Sbh>::at(index);
                story.trace.view = view;
                let vars = Sbh::bag(&story, 0, Lang::Zh);
                let nodes = figure_check::rows_of(&vars, "nodes");
                let mut slots: Vec<usize> = nodes
                    .iter()
                    .map(|row| figure_check::number_of(row, "slot") as usize)
                    .collect();
                slots.sort_unstable();
                assert_eq!(
                    slots,
                    (0..nodes.len()).collect::<Vec<_>>(),
                    "{} {view:?} left a node without a slot",
                    sbh::EXAMPLES[index].id
                );
            }
        }
    }

    /// The opening line is the picture's own question, and a switch of picture
    /// switches it.
    #[test]
    fn the_caption_opens_with_the_question() {
        let mut story = Story::<Sbh>::at(0);
        assert_eq!(
            Sbh::narration(&story, 0, Lang::Zh),
            copy::say(DIR, "nar.open", Lang::Zh, &Vars::new())
        );
        Sbh::turn(&mut story, 1);
        assert_eq!(
            Sbh::narration(&story, 0, Lang::Zh),
            copy::say(DIR, "nar.open.points", Lang::Zh, &Vars::new())
        );
        Sbh::turn(&mut story, 1);
        Sbh::turn(&mut story, 2);
        assert_eq!(
            Sbh::narration(&story, 0, Lang::Zh),
            copy::say(DIR, "nar.open.runs", Lang::Zh, &Vars::new())
        );
    }

    /// The last line names the string the walk assembled, in both languages.
    #[test]
    fn the_last_line_names_the_assembled_string() {
        for index in 0..sbh::EXAMPLES.len() {
            let story = Story::<Sbh>::at(index);
            let last = story.timeline_len() - 1;
            let text = story.trace.trace.string_at(last);
            assert!(!text.is_empty());
            for lang in [Lang::Zh, Lang::En] {
                let said = Sbh::narration(&story, last, lang);
                assert!(said.contains(&text), "{index} {lang:?}: {said}");
            }
        }
    }

    /// The walk button says which of how many walks is on screen, and greys out
    /// on a spectrum that has only one.
    #[test]
    fn the_ambiguous_example_offers_the_other_walk() {
        let story = Story::<Sbh>::at(2);
        let knobs = Sbh::knobs(&story, Lang::Zh);
        assert!(knobs[0].live);
        let mut vars = Vars::new();
        scene_figure::num(&mut vars, "walk", 1.0);
        scene_figure::num(&mut vars, "walks", 2.0);
        assert_eq!(
            knobs[0].value,
            copy::say(DIR, "knob.walks.value", Lang::Zh, &vars)
        );

        let unique = Story::<Sbh>::at(1);
        let knobs = Sbh::knobs(&unique, Lang::Zh);
        assert!(!knobs[0].live);
        assert_eq!(
            knobs[0].value,
            copy::say(DIR, "knob.only", Lang::Zh, &Vars::new())
        );
    }

    /// The walk button swaps the walk and keeps the clock, and wraps back.
    #[test]
    fn the_walk_button_swaps_the_walk_and_keeps_the_same_ticks() {
        let mut story = Story::<Sbh>::at(2);
        let len = story.timeline_len();
        let first = Sbh::narration(&story, len - 1, Lang::Zh);
        Sbh::turn(&mut story, 0);
        assert_eq!(story.timeline_len(), len);
        let second = Sbh::narration(&story, len - 1, Lang::Zh);
        assert_ne!(first, second, "the button changed nothing");
        Sbh::turn(&mut story, 0);
        assert_eq!(Sbh::narration(&story, len - 1, Lang::Zh), first);
    }

    /// The second button is the whole point of the lecture's "obvious wrong
    /// move": the same reads, drawn with reads as vertices, and one arc fewer
    /// than there are reads.
    #[test]
    fn the_view_button_swaps_what_a_read_is() {
        let mut story = Story::<Sbh>::at(0);
        assert_eq!(
            Sbh::knobs(&story, Lang::Zh)[1].value,
            copy::sentence(DIR, "knob.vertex.edges", Lang::Zh)
        );
        Sbh::turn(&mut story, 1);
        assert_eq!(
            Sbh::knobs(&story, Lang::Zh)[1].value,
            copy::sentence(DIR, "knob.vertex.points", Lang::Zh)
        );
        let vars = Sbh::bag(&story, 0, Lang::Zh);
        let nodes = figure_check::rows_of(&vars, "nodes");
        let arcs = figure_check::rows_of(&vars, "arcs");
        let trace = &story.trace.trace;
        assert_eq!(nodes.len(), trace.reads().len());
        assert_eq!(arcs.len(), trace.overlaps().len());
        assert_eq!(arcs.len(), trace.reads().len() - 1);
    }

    /// `--view vertices` is only a starting position: the button still works.
    #[test]
    fn the_view_flag_opens_on_the_vertex_picture() {
        let mut story = Story::<Sbh>::new(&Options {
            view: Some("vertices".to_owned()),
            ..Default::default()
        });
        assert_eq!(
            Sbh::knobs(&story, Lang::Zh)[1].value,
            copy::sentence(DIR, "knob.vertex.points", Lang::Zh)
        );
        Sbh::turn(&mut story, 1);
        assert_eq!(
            Sbh::knobs(&story, Lang::Zh)[1].value,
            copy::sentence(DIR, "knob.vertex.edges", Lang::Zh)
        );
    }

    /// The vertex picture walks the same reads in the same order: the arcs are
    /// overlaps, and the nodes they join are the reads themselves.
    #[test]
    fn the_vertex_picture_walks_the_same_reads_in_the_same_order() {
        let mut story = Story::<Sbh>::at(2);
        story.trace.view = View::Vertices;
        let trace = &story.trace.trace;
        let picture = Picture::build(trace, View::Vertices);
        let reads: Vec<&str> =
            trace.walk().iter().map(|edge| trace.read(*edge)).collect();
        let mut walked = vec![picture.arcs[picture.walk[0]].from];
        for arc in &picture.walk {
            walked.push(picture.arcs[*arc].to);
        }
        let labels: Vec<&str> = walked
            .iter()
            .map(|node| picture.nodes[*node].as_str())
            .collect();
        assert_eq!(labels, reads);
    }

    /// The panel has the rows the old screen printed, and both pictures fit the
    /// block the HUD reserves.
    #[test]
    fn the_stat_panel_holds_a_full_block() {
        let mut story = Story::<Sbh>::at(0);
        for view in [View::Edges, View::Vertices, View::Skeleton] {
            story.trace.view = view;
            for tick in [0, story.timeline_len() / 2, story.timeline_len() - 1] {
                let stats = Sbh::stats(&story, tick, Lang::Zh);
                assert!(!stats.is_empty(), "{view:?} {tick} has no rows");
                assert!(stats.len() <= crate::hud::STAT_LINES);
                assert!(stats.iter().all(|row| !row.trim().is_empty()));
            }
        }
    }

    /// The flat picture keeps every node and every read, but only the junctions
    /// keep a box.
    #[test]
    fn the_skeleton_boxes_only_the_junctions() {
        let mut story = Story::<Sbh>::at(2);
        story.trace.view = View::Skeleton;
        let vars = Sbh::bag(&story, 0, Lang::Zh);
        let boxed = figure_check::rows_of(&vars, "nodes")
            .iter()
            .filter(|row| figure_check::number_of(row, "boxed") > 0.0)
            .count();
        assert_eq!(boxed, 2);
        assert_eq!(
            boxed,
            story.trace.trace.junctions().iter().filter(|f| **f).count()
        );

        let mut chain = Story::<Sbh>::at(0);
        chain.trace.view = View::Skeleton;
        let vars = Sbh::bag(&chain, 0, Lang::Zh);
        let boxed = figure_check::rows_of(&vars, "nodes")
            .iter()
            .filter(|row| figure_check::number_of(row, "boxed") > 0.0)
            .count();
        assert_eq!(boxed, 0, "a straight chain has no junction to box");
    }

    /// One bubble, two sides: the reads on one side are class 1, the other
    /// class 2, and the two run lines share their ends with opposite bows.
    #[test]
    fn the_skeleton_marks_the_two_sides_of_a_bubble() {
        let mut story = Story::<Sbh>::at(2);
        story.trace.view = View::Skeleton;
        let trace = &story.trace.trace;
        let vars = Sbh::bag(&story, 0, Lang::Zh);
        let reads = figure_check::rows_of(&vars, "reads");
        let runs = trace.unitigs();
        let bubble = &trace.bubbles()[0];
        let count = |kind: f64| {
            reads
                .iter()
                .filter(|row| figure_check::number_of(row, "kind") == kind)
                .count()
        };
        assert_eq!(count(1.0), runs[bubble.sides[0]].len());
        assert_eq!(count(2.0), runs[bubble.sides[1]].len());
        assert_eq!(
            count(0.0) + count(3.0),
            reads.len() - runs[bubble.sides[0]].len() - runs[bubble.sides[1]].len()
        );
        assert!(count(3.0) >= 1, "a run doubles back under the line");

        // Reads are spread along their run rather than piled on its apex.
        for row in &reads {
            let step = figure_check::number_of(row, "step");
            let steps = figure_check::number_of(row, "steps");
            assert!(steps >= 1.0);
            assert!(step >= 0.0 && step < steps, "{step} of {steps}");
        }

        // One line per run, and the bubble's two sides leave and arrive
        // together from opposite directions.
        let lines = figure_check::rows_of(&vars, "arcs");
        assert_eq!(lines.len(), trace.contigs());
        let sides: Vec<&Record> = lines
            .iter()
            .filter(|line| {
                let kind = figure_check::number_of(line, "kind");
                kind == 1.0 || kind == 2.0
            })
            .collect();
        assert_eq!(sides.len(), 2);
        assert_eq!(
            figure_check::number_of(sides[0], "from"),
            figure_check::number_of(sides[1], "from")
        );
        assert_eq!(
            figure_check::number_of(sides[0], "to"),
            figure_check::number_of(sides[1], "to")
        );
    }

    /// The third button is about the shape, not the walk: the clock stays put
    /// and the closing line counts the runs and the junctions.
    #[test]
    fn the_drawing_button_presses_the_graph_flat() {
        let mut story = Story::<Sbh>::at(2);
        assert_eq!(
            Sbh::knobs(&story, Lang::Zh)[2].value,
            copy::sentence(DIR, "knob.drawing.whole", Lang::Zh)
        );
        let len = story.timeline_len();
        Sbh::turn(&mut story, 2);
        assert_eq!(
            Sbh::knobs(&story, Lang::Zh)[2].value,
            copy::sentence(DIR, "knob.drawing.runs", Lang::Zh)
        );
        assert_eq!(story.timeline_len(), len, "the picture changed the clock");
        let last = len - 1;
        assert_eq!(Sbh::stage(&story.trace, last), Some("close.run"));
        let vars = Sbh::vars(&story, last, Lang::Zh);
        assert_eq!(
            Sbh::narration(&story, last, Lang::Zh),
            copy::say(DIR, "nar.close.run", Lang::Zh, &vars)
        );
        let rows = Sbh::stats(&story, last, Lang::Zh);
        assert!(rows.contains(&copy::say(DIR, "stat.runs", Lang::Zh, &vars)));
        assert!(rows.contains(&copy::say(DIR, "stat.junctions", Lang::Zh, &vars)));
    }

    /// The flat picture only exists for the Euler graph, so asking for reads as
    /// vertices has to let it go rather than draw a skeleton out of overlaps.
    #[test]
    fn the_vertex_button_leaves_the_skeleton() {
        let mut story = Story::<Sbh>::at(2);
        Sbh::turn(&mut story, 2);
        assert_eq!(
            Sbh::knobs(&story, Lang::Zh)[2].value,
            copy::sentence(DIR, "knob.drawing.runs", Lang::Zh)
        );
        Sbh::turn(&mut story, 1);
        assert_eq!(
            Sbh::knobs(&story, Lang::Zh)[1].value,
            copy::sentence(DIR, "knob.vertex.points", Lang::Zh)
        );
        assert_eq!(
            Sbh::knobs(&story, Lang::Zh)[2].value,
            copy::sentence(DIR, "knob.drawing.whole", Lang::Zh)
        );
        Sbh::turn(&mut story, 2);
        assert_eq!(
            Sbh::knobs(&story, Lang::Zh)[1].value,
            copy::sentence(DIR, "knob.vertex.edges", Lang::Zh)
        );
        assert_eq!(
            Sbh::knobs(&story, Lang::Zh)[2].value,
            copy::sentence(DIR, "knob.drawing.runs", Lang::Zh)
        );
    }

    /// On the flat picture the sentence counts the run, because that is what
    /// the eye can follow.
    #[test]
    fn the_skeleton_names_the_run_each_read_falls_in() {
        let mut story = Story::<Sbh>::at(2);
        Sbh::turn(&mut story, 2);
        assert_eq!(Sbh::stage(&story.trace, 1), Some("step.run"));
        let vars = Sbh::vars(&story, 1, Lang::Zh);
        match vars.get("run") {
            Some(Var::Num(run)) => assert_eq!(*run, 1.0),
            other => panic!("`run` is {other:?}, not a number"),
        }
        assert_eq!(
            Sbh::narration(&story, 1, Lang::Zh),
            copy::say(DIR, "nar.step", Lang::Zh, &vars)
        );
    }

    /// The flat panel counts runs and junctions, and the chain has one run and
    /// no junction at all.
    #[test]
    fn the_skeleton_panel_reports_runs_and_junctions() {
        let mut many = Story::<Sbh>::at(2);
        many.trace.view = View::Skeleton;
        assert_eq!(many.trace.trace.contigs(), 5);
        let vars = Sbh::vars(&many, 0, Lang::Zh);
        let rows = Sbh::stats(&many, 0, Lang::Zh);
        assert!(rows.contains(&copy::say(DIR, "stat.runs", Lang::Zh, &vars)));
        assert!(rows.contains(&copy::say(DIR, "stat.junctions", Lang::Zh, &vars)));

        let mut chain = Story::<Sbh>::at(0);
        chain.trace.view = View::Skeleton;
        assert_eq!(chain.trace.trace.contigs(), 1);
        let vars = Sbh::vars(&chain, 0, Lang::Zh);
        let rows = Sbh::stats(&chain, 0, Lang::Zh);
        assert!(rows.contains(&copy::say(DIR, "stat.runs", Lang::Zh, &vars)));
        assert!(rows.contains(&copy::say(DIR, "stat.junctions", Lang::Zh, &vars)));
    }

    /// `--view skeleton` is a starting position, like `--view vertices`.
    #[test]
    fn the_view_flag_opens_on_the_skeleton() {
        let mut story = Story::<Sbh>::new(&Options {
            view: Some("skeleton".to_owned()),
            ..Default::default()
        });
        assert_eq!(
            Sbh::knobs(&story, Lang::Zh)[2].value,
            copy::sentence(DIR, "knob.drawing.runs", Lang::Zh)
        );
        Sbh::turn(&mut story, 2);
        assert_eq!(
            Sbh::knobs(&story, Lang::Zh)[2].value,
            copy::sentence(DIR, "knob.drawing.whole", Lang::Zh)
        );
    }

    /// The picture is a function of the tick, the specimen and the two buttons:
    /// each moves the labels the figure draws.
    #[test]
    fn the_picture_changes_with_the_walk_the_specimen_and_the_buttons() {
        let chain = Story::<Sbh>::at(0);
        let first = Sbh::still(&chain, 0, Lang::Zh);
        let last = Sbh::still(&chain, chain.timeline_len() - 1, Lang::Zh);
        assert_ne!(
            figure_check::labels_of(&first),
            figure_check::labels_of(&last),
            "the string did not grow"
        );

        let other = Story::<Sbh>::at(1);
        let swapped = Sbh::still(&other, other.timeline_len() - 1, Lang::Zh);
        assert_ne!(
            figure_check::labels_of(&last),
            figure_check::labels_of(&swapped),
            "another specimen drew the same page"
        );

        let mut flat = Story::<Sbh>::at(2);
        let points = Sbh::still(&flat, 0, Lang::Zh);
        Sbh::turn(&mut flat, 1);
        let vertices = Sbh::still(&flat, 0, Lang::Zh);
        assert_ne!(
            figure_check::labels_of(&points),
            figure_check::labels_of(&vertices)
        );
        Sbh::turn(&mut flat, 2);
        let skeleton = Sbh::still(&flat, 0, Lang::Zh);
        assert_ne!(
            figure_check::labels_of(&vertices),
            figure_check::labels_of(&skeleton)
        );
    }
}
