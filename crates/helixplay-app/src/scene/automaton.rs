//! Six patterns, one pass: the automaton drawn as a tree with failure links.
//!
//! The left side is the text, one base per column; above it the trie grows one
//! character per tick, then the failure links are threaded in breadth first
//! order, then the text is read once. Whatever the machine is sitting in is
//! highlighted, and every time a state carries an output the pattern lights up
//! in the list on the right.
//!
//! The two counters at the bottom are the point of the screen: the obvious
//! method compares characters once per start position per pattern, while the
//! machine reads each base once and hops along failure links. Both numbers are
//! counted, not estimated - the core computes them from the same trace.

use std::any::Any;

use bevy::prelude::*;
use helixlang::Anchor;
use helixplay_core::automaton::{self, Example, Stage, Trace};

use crate::cli::Options;
use crate::layout::{Frame, Slot, Template};
use crate::loc::{Lang, Loc, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Category, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// The trie and the text on the left, the list of patterns in the rail, the
/// two bills under both: a board.
const PAGE: Template = Template::TableSidebar;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Automaton,
    name: Phrase::new("多模式匹配", "Multi-pattern search"),
    subtitle: Phrase::new("六个模式 · 一趟扫完", "six patterns, one reading"),
    tagline: Phrase::new(
        "共同前缀并成一棵树，失败指针省掉重扫",
        "share the prefixes, link the failures",
    ),
    template: PAGE,
    category: Category::Pairwise,
    aliases: &["automaton", "aho-corasick", "trie", "multi-pattern"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// Heading over the trie.
const TRIE_HEAD: Phrase = Phrase::new("模式树", "the trie");
/// Heading over the pattern list.
const LIST_HEAD: Phrase = Phrase::new("找什么", "what it looks for");
/// Heading over the text row.
const TEXT_HEAD: Phrase = Phrase::new("读的这条", "the text");
/// Statistics panel labels.
const EDGES: Phrase = Phrase::new("边", "edges");
const LINKS: Phrase = Phrase::new("失败指针", "failure links");
const READ: Phrase = Phrase::new("读入", "read");
const HITS: Phrase = Phrase::new("命中", "hits");

const HANDOUT_1: Phrase = Phrase::new(
    "前面几节每次只查一个模式：k-mer 表查一个 k-mer，BWT 查一个模式。同时查 m 个模式就要扫描 m 遍。Aho-Corasick 自动机把模式集合建成一棵 trie，共同前缀只存一份。",
    "Earlier screens look for one pattern at a time: a k-mer table for one k-mer, the BWT for one pattern. Searching m patterns takes m passes. The Aho-Corasick automaton stores the pattern set as a trie, so a shared prefix is held once.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "只有 trie 还不够：读到不匹配就得退回根重来。给每个节点补一条失败指针：去掉已读字母的开头几个，剩下的可能仍是某条模式的开头，取最长的指过去——读 ATTA 落在 TA，再读 C 即报出 TAC。",
    "A trie alone is not enough: a mismatch sends the scan back to the root. Each node gets a failure link: drop a few leading letters of what has been read, and the rest may still open some pattern; the longest such tail is the target — after ATTA the scan sits at TA, and one more C reports TAC.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "文本只扫一遍，跳转次数与模式个数无关：这里的六个模式朴素比较 161 次，自动机用 19 个字符加 9 次跳转。代价付在建树上，与文本长度无关。",
    "The text is scanned once and the number of jumps does not grow with the pattern count: six patterns cost 161 naive comparisons here, while the automaton reads 19 characters and makes 9 jumps. That cost is paid when the trie is built, not when the text is read.",
);

/// Geometry of the trie, the text row and the two bills.
#[derive(Clone, Copy)]
pub struct Board {
    /// Horizontal centre of the whole figure.
    pub center_x: f32,
    /// Width the trie's leaves spread over.
    pub span: f32,
    /// Height of the root.
    pub top_y: f32,
    /// Distance between levels.
    pub level_gap: f32,
    /// Height of the text row.
    pub text_y: f32,
    /// Distance between text letters.
    pub text_step: f32,
    /// Left edge of the pattern list.
    pub list_x: f32,
    /// Height of the list heading.
    pub list_top: f32,
    /// Distance between list rows.
    pub list_gap: f32,
    /// Height of the two bills.
    pub bill_y: f32,
    /// Height of the line under them.
    pub note_y: f32,
    /// Height of the closing line.
    pub closing_y: f32,
    /// Left edge of every full-width line.
    pub label_x: f32,
    /// Font size for bases.
    pub number: f32,
    /// Font size for labels.
    pub text: f32,
}

impl Board {
    /// Places the trie, the text, the list and the bills on the frame.
    ///
    /// The trie and the text are one figure and share the stage; the list of
    /// patterns is a column of its own, so it goes in the rail; the two bills
    /// and the sentence under them take the frame's footer, exactly as on the
    /// other board (`coalescent`).
    pub fn compute(frame: &Frame, max_depth: usize, text_len: usize) -> Self {
        let stage = frame.main;
        let rail = frame.rail.unwrap_or(stage);
        let top_y = frame.head - 34.0;
        let text_y = stage.min.y + 44.0;
        // As deep as the deepest pattern, in the room between the root and the
        // text row: a fixed 60 px step would push a six-letter pattern through
        // the letters.
        let level_gap =
            ((top_y - text_y - 44.0) / max_depth.max(1) as f32).clamp(30.0, 60.0);
        let inner = (stage.width() - 120.0).max(200.0);
        Self {
            center_x: (stage.min.x + stage.max.x) * 0.5,
            span: inner.min(660.0),
            top_y,
            level_gap,
            text_y,
            text_step: (inner / text_len.max(2).saturating_sub(1) as f32).min(34.0),
            list_x: rail.min.x,
            list_top: frame.head - 34.0,
            list_gap: 44.0,
            bill_y: frame.foot.strip,
            note_y: frame.foot.note,
            closing_y: frame.foot.closing,
            label_x: frame.left(),
            number: 18.0,
            text: 15.0,
        }
    }

    /// Centre of the leaf in `slot` of `slots`, spread around `center_x`.
    pub fn leaf_x(&self, slot: usize, slots: usize) -> f32 {
        if slots <= 1 {
            return self.center_x;
        }
        let step = self.span / (slots - 1) as f32;
        self.center_x - self.span / 2.0 + slot as f32 * step
    }

    /// Height of one level of the trie.
    pub fn level_y(&self, depth: usize) -> f32 {
        self.top_y - depth as f32 * self.level_gap
    }

    /// Centre of one text letter, the row centred on the figure.
    pub fn text_x(&self, index: usize, count: usize) -> f32 {
        if count <= 1 {
            return self.center_x;
        }
        let width = (count - 1) as f32 * self.text_step;
        self.center_x - width / 2.0 + index as f32 * self.text_step
    }
}

/// Which example is on screen and where its trie sits.
pub struct State {
    index: usize,
    trace: Trace,
    board: Board,
    window: Vec2,
    revision: u64,
    spots: Vec<Vec2>,
}

impl State {
    /// Opens on the text with nothing built yet.
    pub fn new(_options: &Options) -> Self {
        let index = 0;
        let trace = automaton::trace(&automaton::EXAMPLES[index]);
        let window = Vec2::new(1600.0, 900.0);
        let board = board_for(window, &trace);
        let spots = layout(&trace, board);
        Self {
            index,
            trace,
            board,
            window,
            revision: 0,
            spots,
        }
    }

    /// Current example.
    fn example(&self) -> &'static Example {
        &automaton::EXAMPLES[self.index]
    }

    /// Rebuilds the run after the example changed.
    fn rebuild(&mut self) {
        self.trace = automaton::trace(self.example());
        self.board = board_for(self.window, &self.trace);
        self.spots = layout(&self.trace, self.board);
        self.revision += 1;
    }
}

/// Where every node of the trie sits: leaves share the width, parents average
/// their children, depth decides the height.
fn layout(trace: &Trace, board: Board) -> Vec<Vec2> {
    let mut spots = vec![Vec2::ZERO; trace.nodes().len()];
    let leaves = trace
        .nodes()
        .iter()
        .filter(|node| node.children.is_empty())
        .count()
        .max(1);
    let mut slot = 0;
    if !trace.nodes().is_empty() {
        place(trace, 0, board, &mut slot, leaves, &mut spots);
    }
    spots
}

/// Places one node and everything under it, returning its x.
fn place(
    trace: &Trace,
    node: usize,
    board: Board,
    slot: &mut usize,
    leaves: usize,
    spots: &mut Vec<Vec2>,
) -> f32 {
    let children = &trace.nodes()[node].children;
    let y = board.level_y(trace.nodes()[node].depth);
    let x = if children.is_empty() {
        let x = board.leaf_x(*slot, leaves);
        *slot += 1;
        x
    } else {
        let mut total = 0.0;
        for &(_, child) in children {
            total += place(trace, child, board, slot, leaves, spots);
        }
        total / children.len() as f32
    };
    spots[node] = Vec2::new(x, y);
    x
}

/// Builds the board for `trace` in `window`.
///
/// The deepest node sets the level step and the text's length sets the letter
/// pitch, so both are read off the trace: a fixed 60 px step would push a
/// six-letter pattern through the letters, and a fixed 34 px pitch would run a
/// long text past the rail.
fn board_for(window: Vec2, trace: &Trace) -> Board {
    let depth = trace
        .nodes()
        .iter()
        .map(|node| node.depth)
        .max()
        .unwrap_or(1);
    Board::compute(&Frame::of(window, PAGE), depth, trace.text().len())
}

/// Backgrounds the sync system recolours or resizes.
#[derive(Component, Clone, Copy)]
pub enum Shape {
    /// One edge of the trie.
    Edge { node: usize },
    /// One failure link, drawn only while it is being set or used.
    Fail { node: usize },
    /// The square standing for one node.
    Node { node: usize },
    /// The band behind the base being read.
    Cursor,
    /// The tick under a base where a pattern ends.
    Hit { end: usize },
}

/// Texts the sync system rewrites.
#[derive(Component, Clone, Copy)]
pub enum Part {
    /// The letter on the edge leading into a node.
    EdgeLetter { node: usize },
    /// One base of the text.
    Letter { index: usize },
    /// One pattern in the list.
    Name { pattern: usize },
    /// How many times it has been reported.
    Count { pattern: usize },
    /// The two bills.
    Bill,
    /// The line under them.
    Note,
    /// The line that only appears once the text is read.
    Closing,
}

fn draw(ctx: &mut BuildCtx, state: &State) {
    let board = state.board;
    let trace = &state.trace;
    let lang = ctx.lang;
    let example = state.example();

    // The two headings that name a column of the figure, both on the head
    // line. The trie's is centred over its root: the tree spreads both ways
    // from there, so an edge would pick one side at random - and the left edge
    // is where the text row already starts.
    for (x, anchor, phrase) in [
        (board.center_x, Anchor::Center, TRIE_HEAD),
        (board.list_x, Anchor::West, LIST_HEAD),
    ] {
        Run::new(phrase.get(lang), Face::Ui, board.text, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(x, board.list_top + 34.0),
            anchor,
            ViewMarker::Automaton,
        );
    }
    // The text row gets its label beside it rather than on the head line: a
    // trie six levels deep reaches down to 44 px above the letters, so a
    // heading there would sit on the leaves - and on the head line it lands
    // within a letter of the trie's own, printing both words on top of each
    // other.
    Run::new(TEXT_HEAD.get(lang), Face::Ui, board.text, theme::TEXT_DIM).draw(
        ctx,
        Vec2::new(
            board.label_x,
            textgfx::baseline_of_middle(board.text_y, Face::Ui, board.text),
        ),
        Anchor::West,
        ViewMarker::Automaton,
    );

    // Edges first, so the squares sit on top of them.
    for (node, node_data) in trace.nodes().iter().enumerate() {
        if node == 0 {
            continue;
        }
        let from = state.spots[node_data.parent.unwrap_or(0)];
        let to = state.spots[node];
        ctx.commands.spawn((
            Sprite {
                color: theme::NEUTRAL,
                custom_size: Some(Vec2::new(from.distance(to), 1.6)),
                ..default()
            },
            Transform::from_xyz((from.x + to.x) / 2.0, (from.y + to.y) / 2.0, 0.6)
                .with_rotation(Quat::from_rotation_z(
                    (to.y - from.y).atan2(to.x - from.x),
                )),
            Shape::Edge { node },
            ViewMarker::Automaton,
        ));
        Run::new(
            &node_data.letter.to_string(),
            Face::Mono,
            board.text * 0.87,
            theme::TEXT_SECONDARY,
        )
        .draw(
            ctx,
            Vec2::new(
                (from.x + to.x) / 2.0 + 12.0,
                textgfx::baseline_of_middle(
                    (from.y + to.y) / 2.0,
                    Face::Mono,
                    board.text * 0.87,
                ),
            ),
            Anchor::Center,
            (Part::EdgeLetter { node }, ViewMarker::Automaton),
        );
    }

    // Failure links, one thin line each; the sync system decides which ones show.
    for (node, node_data) in trace.nodes().iter().enumerate() {
        let Some(target) = node_data.fail else {
            continue;
        };
        if node == 0 || target == 0 {
            continue;
        }
        let from = state.spots[node];
        let to = state.spots[target];
        ctx.commands.spawn((
            Sprite {
                color: Color::NONE,
                custom_size: Some(Vec2::new(from.distance(to), 1.4)),
                ..default()
            },
            Transform::from_xyz((from.x + to.x) / 2.0, (from.y + to.y) / 2.0, 0.8)
                .with_rotation(Quat::from_rotation_z(
                    (to.y - from.y).atan2(to.x - from.x),
                )),
            Shape::Fail { node },
            ViewMarker::Automaton,
        ));
    }

    // The nodes themselves.
    for (node, spot) in state.spots.iter().enumerate() {
        ctx.commands.spawn((
            Sprite {
                color: theme::NEUTRAL,
                custom_size: Some(Vec2::splat(if node == 0 { 24.0 } else { 20.0 })),
                ..default()
            },
            Transform::from_xyz(spot.x, spot.y, 1.0),
            Shape::Node { node },
            ViewMarker::Automaton,
        ));
    }

    // The text, one base per column, with a tick under every base a pattern
    // ends on.
    let count = trace.text().len();
    for (index, letter) in trace.text().iter().enumerate() {
        let x = board.text_x(index, count);
        Run::new(
            &letter.to_string(),
            Face::Mono,
            board.number,
            theme::TEXT_DIM,
        )
        .draw(
            ctx,
            Vec2::new(
                x,
                textgfx::baseline_of_middle(board.text_y, Face::Mono, board.number),
            ),
            Anchor::Center,
            (Part::Letter { index }, ViewMarker::Automaton),
        );
        ctx.commands.spawn((
            Sprite {
                color: Color::NONE,
                custom_size: Some(Vec2::new(6.0, 9.0)),
                ..default()
            },
            Transform::from_xyz(x, board.text_y - 24.0, 0.8),
            Shape::Hit { end: index },
            ViewMarker::Automaton,
        ));
    }
    ctx.commands.spawn((
        Sprite {
            color: Color::NONE,
            custom_size: Some(Vec2::new(board.text_step - 6.0, 34.0)),
            ..default()
        },
        Transform::from_xyz(board.text_x(0, count), board.text_y + 2.0, 0.4),
        Shape::Cursor,
        ViewMarker::Automaton,
    ));

    // The pattern list.
    for (index, pattern) in example.patterns.iter().enumerate() {
        let y = board.list_top - index as f32 * board.list_gap;
        Run::new(pattern, Face::Mono, board.number, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(
                board.list_x,
                textgfx::baseline_of_middle(y, Face::Mono, board.number),
            ),
            Anchor::West,
            (Part::Name { pattern: index }, ViewMarker::Automaton),
        );
        Run::new("", Face::Mono, board.text, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(
                board.list_x + 150.0,
                textgfx::baseline_of_middle(y, Face::Mono, board.text),
            ),
            Anchor::West,
            (Part::Count { pattern: index }, ViewMarker::Automaton),
        );
    }

    // The two bills, the line under them, and the closing line.
    for (y, part, size) in [
        (board.bill_y, Part::Bill, board.text),
        (board.note_y, Part::Note, board.text * 0.93),
        (board.closing_y, Part::Closing, board.text * 0.93),
    ] {
        let color = if matches!(part, Part::Bill) {
            theme::TEXT_SECONDARY
        } else {
            theme::TEXT_DIM
        };
        Run::new("", Face::Ui, size, color).draw(
            ctx,
            Vec2::new(board.label_x, y),
            Anchor::West,
            (part, ViewMarker::Automaton),
        );
    }
}

/// Recolours the trie and rewrites every number as the replay advances.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<Loc>,
    mut shapes: Query<(&Shape, &mut Sprite, &mut Transform)>,
    mut parts: Query<(&Part, &mut Text2d, &mut TextColor), Without<Shape>>,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let board = state.board;
    let tick = playback.tick();
    let trace = &state.trace;
    let step = trace.step(tick);
    let example = state.example();
    let lang = loc.lang;

    for (shape, mut sprite, mut transform) in &mut shapes {
        match *shape {
            Shape::Edge { node } => {
                sprite.color = if trace.appears(tick, node) {
                    theme::NEUTRAL
                } else {
                    Color::NONE
                };
            }
            Shape::Fail { node } => {
                let linking =
                    step.stage == Stage::Link && node == trace.links()[step.linked - 1];
                let using = matches!(step.stage, Stage::Scan | Stage::Report)
                    && trace.state(tick) == Some(node);
                let linked = trace.linked(tick, node);
                // The finished machine keeps every link on screen, faintly, so
                // the last frame shows what was built; while scanning, only the
                // one the cursor is standing on is lit.
                sprite.color = if linking || using {
                    theme::WARM
                } else if linked && step.stage == Stage::Link {
                    theme::WARM.with_alpha(0.12)
                } else if linked && step.stage == Stage::Report {
                    theme::WARM.with_alpha(0.30)
                } else {
                    Color::NONE
                };
            }
            Shape::Node { node } => {
                if !trace.appears(tick, node) {
                    sprite.color = Color::NONE;
                } else {
                    let current = matches!(step.stage, Stage::Scan | Stage::Report)
                        && trace.state(tick) == Some(node);
                    let newest = step.stage == Stage::Build && node == step.edges;
                    let links_here = step.stage == Stage::Link
                        && step.linked > 0
                        && node == trace.links()[step.linked - 1];
                    sprite.color = if current || newest || links_here {
                        theme::ACCENT
                    } else if trace.nodes()[node].is_output() {
                        theme::WARM.with_alpha(0.65)
                    } else {
                        theme::NEUTRAL
                    };
                }
            }
            Shape::Cursor => {
                if step.stage == Stage::Scan || step.stage == Stage::Report {
                    let index = step.scanned.saturating_sub(1);
                    transform.translation.x = board.text_x(index, trace.text().len());
                    sprite.color = theme::ACCENT.with_alpha(0.10);
                } else {
                    sprite.color = Color::NONE;
                }
            }
            Shape::Hit { end } => {
                let found = trace.hits_until(tick).any(|hit| hit.end == end);
                sprite.color = if found {
                    theme::ACCENT.with_alpha(0.8)
                } else {
                    Color::NONE
                };
            }
        }
    }

    for (part, mut text, mut color) in &mut parts {
        match *part {
            Part::EdgeLetter { node } => {
                color.0 = if trace.appears(tick, node) {
                    theme::TEXT_SECONDARY
                } else {
                    Color::NONE
                };
            }
            Part::Letter { index } => {
                let read = step.stage == Stage::Scan || step.stage == Stage::Report;
                color.0 = if read && index + 1 < step.scanned {
                    theme::TEXT
                } else if read && index + 1 == step.scanned {
                    theme::ACCENT
                } else {
                    theme::TEXT_DIM
                };
            }
            Part::Name { pattern } => {
                let found = trace.count_until(pattern, tick) > 0;
                color.0 = if found {
                    theme::ACCENT
                } else {
                    theme::TEXT_DIM
                };
            }
            Part::Count { pattern } => {
                let count = trace.count_until(pattern, tick);
                let wanted = if count == 0 {
                    String::new()
                } else {
                    format!("x{count}")
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = theme::WARM;
            }
            Part::Bill => {
                let wanted = bill_text(trace, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Note => {
                let wanted = note_text(lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Closing => {
                let wanted = if step.stage == Stage::Report {
                    closing_text(trace, example, lang)
                } else {
                    String::new()
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
        }
    }
}

/// The two counters, side by side.
fn bill_text(trace: &Trace, lang: Lang) -> String {
    match lang {
        Lang::Zh => format!(
            "朴素法 {} 次字符比较 · 自动机 {} 个碱基 + {} 次跳转 = {} 步",
            trace.naive_comparisons(),
            trace.text().len(),
            trace.follows(),
            trace.machine_steps()
        ),
        Lang::En => format!(
            "obvious method {} character comparisons; automaton {} bases + {} hops = {} steps",
            trace.naive_comparisons(),
            trace.text().len(),
            trace.follows(),
            trace.machine_steps()
        ),
    }
}

/// The sentence under the bill: what the failure link is.
fn note_text(lang: Lang) -> String {
    match lang {
        Lang::Zh => "跳转不是回根：失败指针指向「还是某个模式前缀的那条最长后缀」".to_owned(),
        Lang::En => "a failure link is not a restart: it points at the longest suffix that is still a prefix".to_owned(),
    }
}

/// The line that only appears once the text is read.
fn closing_text(trace: &Trace, example: &Example, lang: Lang) -> String {
    let hits = trace.hits().len();
    match lang {
        Lang::Zh => format!(
            "{} 个模式、{} 个碱基：一遍扫完只用 {} 步，{} 次出现一次不漏",
            example.patterns.len(),
            trace.text().len(),
            trace.machine_steps(),
            hits
        ),
        Lang::En => format!(
            "{} patterns over {} bases: {} steps, all {} occurrences",
            example.patterns.len(),
            trace.text().len(),
            trace.machine_steps(),
            hits
        ),
    }
}

/// One line of commentary for the tick being shown.
fn narrate(trace: &Trace, example: &Example, tick: usize, lang: Lang) -> String {
    let step = trace.step(tick);
    match step.stage {
        Stage::Ask => match lang {
            Lang::Zh => example.question.to_owned(),
            Lang::En => example.question_en.to_owned(),
        },
        Stage::Build => {
            let node = step.edges;
            let above = trace.path(trace.nodes()[node].parent.unwrap_or(0));
            let letter = trace.nodes()[node].letter;
            let path = trace.path(node);
            match lang {
                Lang::Zh => format!(
                    "第 {} 条边：在{}后面接 {letter}，{path} 这条路径现在有了",
                    step.edges,
                    if above.is_empty() {
                        "根".to_owned()
                    } else {
                        format!(" {above} ")
                    }
                ),
                Lang::En => format!(
                    "edge {}: {letter} after {}, so the path {path} exists",
                    step.edges,
                    if above.is_empty() {
                        "the root"
                    } else {
                        above.as_str()
                    }
                ),
            }
        }
        Stage::Link => {
            let node = trace.links()[step.linked - 1];
            let path = trace.path(node);
            let fail = trace.fail(node).unwrap_or(0);
            let target = trace.path(fail);
            // A node carries more than its own pattern only when its failure
            // chain ends on another one: that inheritance is the sentence.
            let carries = trace.nodes()[node].outputs.len() > 1;
            match lang {
                Lang::Zh => format!(
                    "给 {path} 补失败指针：落到 {}（最长后缀）。{}",
                    if target.is_empty() {
                        "根".to_owned()
                    } else {
                        target.clone()
                    },
                    if carries {
                        "它因此也带上了那条模式"
                    } else {
                        ""
                    }
                ),
                Lang::En => format!(
                    "link {path} to {} - the longest suffix that is a prefix{}",
                    if target.is_empty() {
                        "the root"
                    } else {
                        target.as_str()
                    },
                    if carries {
                        "; it now carries that pattern too"
                    } else {
                        ""
                    }
                ),
            }
        }
        Stage::Scan => {
            let base = trace.text()[step.scanned - 1];
            let path = trace.path(step.state);
            let here: Vec<&str> = trace
                .hits_until(tick)
                .filter(|hit| hit.tick == tick)
                .map(|hit| example.patterns[hit.pattern])
                .collect();
            let state = if path.is_empty() {
                "根"
            } else {
                path.as_str()
            };
            match lang {
                Lang::Zh => format!(
                    "第 {} 个碱基 {base}：机器停在{state}{}",
                    step.scanned,
                    if here.is_empty() {
                        String::new()
                    } else {
                        format!("，报出 {}", here.join(" 与 "))
                    }
                ),
                Lang::En => format!(
                    "base {} {base}: the machine sits on {state}{}",
                    step.scanned,
                    if here.is_empty() {
                        String::new()
                    } else {
                        format!(", reporting {}", here.join(" and "))
                    }
                ),
            }
        }
        Stage::Report => match lang {
            Lang::Zh => format!(
                "{} 个模式一共被报出 {} 次；朴素法比了 {} 次字符，自动机只读 {} 个碱基",
                example.patterns.len(),
                trace.hits().len(),
                trace.naive_comparisons(),
                trace.text().len()
            ),
            Lang::En => format!(
                "{} patterns, {} occurrences; {} character comparisons the obvious way, {} bases read by the machine",
                example.patterns.len(),
                trace.hits().len(),
                trace.naive_comparisons(),
                trace.text().len()
            ),
        },
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Automaton
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn speed(&self) -> f32 {
        2.0
    }

    fn phase(&self, tick: usize) -> Phase {
        match self.trace.step(tick).stage {
            Stage::Ask | Stage::Build => Phase::Build,
            Stage::Link => Phase::Link,
            Stage::Scan | Stage::Report => Phase::Scan,
        }
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let step = self.trace.step(tick);
        let last = self.trace.step(self.trace.timeline_len() - 1);
        vec![
            format!("{} {}/{}", EDGES.get(lang), step.edges, last.edges),
            format!("{} {}/{}", LINKS.get(lang), step.linked, last.linked),
            format!(
                "{} {}/{}",
                READ.get(lang),
                step.scanned,
                self.trace.text().len()
            ),
            format!(
                "{} {}/{}",
                HITS.get(lang),
                self.trace.hits_until(tick).count(),
                self.trace.hits().len()
            ),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        narrate(&self.trace, self.example(), tick, lang)
    }

    fn example_name(&self, lang: Lang) -> String {
        match lang {
            Lang::Zh => self.example().zh.to_owned(),
            Lang::En => self.example().en.to_owned(),
        }
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    fn example_count(&self) -> usize {
        automaton::EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % automaton::EXAMPLES.len();
        self.rebuild();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = automaton::EXAMPLES.iter().position(|entry| entry.id == id)
        else {
            return false;
        };
        self.index = index;
        self.rebuild();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.window = ctx.window;
        self.board = board_for(ctx.window, &self.trace);
        self.spots = layout(&self.trace, self.board);
        draw(ctx, self);
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(index: usize) -> State {
        let mut state = State::new(&Options::default());
        state.index = index;
        state.rebuild();
        state
    }

    #[test]
    fn the_trie_sits_under_its_parents() {
        let state = state(0);
        let board = state.board;
        // The root is at the top, four leaves at the bottom, and a parent sits
        // between its children.
        assert!((state.spots[0].y - board.top_y).abs() < 0.01);
        for node in 0..state.spots.len() {
            if let Some(parent) = state.trace.nodes()[node].parent {
                assert!(state.spots[node].y < state.spots[parent].y);
                assert!(
                    (state.spots[parent].x - state.spots[node].x).abs() < board.span
                );
            }
        }
    }

    #[test]
    fn every_tick_has_a_line_in_both_languages() {
        for index in 0..automaton::EXAMPLES.len() {
            let state = state(index);
            for tick in 0..state.trace.timeline_len() {
                for lang in [Lang::Zh, Lang::En] {
                    let line = narrate(&state.trace, state.example(), tick, lang);
                    assert!(!line.trim().is_empty(), "{index} tick {tick} in {lang:?}");
                }
            }
        }
    }

    #[test]
    fn the_last_frame_counts_every_occurrence() {
        let state = state(0);
        let tick = state.trace.timeline_len() - 1;
        let closing = closing_text(&state.trace, state.example(), Lang::Zh);
        assert!(closing.contains("16"), "{closing}");
        // The bill names both counters, and the machine's is the smaller one.
        let bill = bill_text(&state.trace, Lang::Zh);
        assert!(bill.contains("161"), "{bill}");
        assert!(bill.contains("28"), "{bill}");
        let _ = tick;
    }

    #[test]
    fn the_state_path_names_the_node_the_machine_sits_in() {
        let state = state(0);
        // After the third base of `GATTACA` the machine sits in `GAT`.
        let path = |tick| {
            state
                .trace
                .state(tick)
                .map_or_else(String::new, |node| state.trace.path(node))
        };
        assert_eq!(path(31), "GAT");
        // After the fifth it has hopped to `ATTA`.
        assert_eq!(path(33), "ATTA");
        // Before the scan starts it sits nowhere.
        assert!(path(0).is_empty());
    }

    #[test]
    fn the_statistics_carry_all_four_counts() {
        let state = state(0);
        let rows = state.stats(state.trace.timeline_len() - 1, Lang::Zh);
        assert_eq!(rows.len(), 4);
        assert!(rows[0].contains("14/14"), "{}", rows[0]);
        assert!(rows[1].contains("14/14"), "{}", rows[1]);
        assert!(rows[2].contains("19/19"), "{}", rows[2]);
        assert!(rows[3].contains("16/16"), "{}", rows[3]);
    }

    #[test]
    fn the_phases_follow_the_stages() {
        let state = state(0);
        let edges = 14;
        let links = 14;
        assert_eq!(state.phase(0), Phase::Build);
        assert_eq!(state.phase(edges), Phase::Build);
        assert_eq!(state.phase(edges + 1), Phase::Link);
        assert_eq!(state.phase(edges + links + 1), Phase::Scan);
    }
}
