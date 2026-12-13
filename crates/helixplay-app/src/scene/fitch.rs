//! Small parsimony: the tree votes, one column at a time.
//!
//! The tree is given, never built: four leaves, two inner nodes, a root. For
//! each column the reader watches the letters move up as sets and come back
//! down as single letters, paying a change wherever two sibling sets share
//! nothing. That is the whole algorithm, and the panel keeps a second tally
//! beside the real one — what counting the letters would have charged — so the
//! gap between the two rules is on screen rather than in a footnote.

use bevy::prelude::*;
use helixlang::Anchor;

use helixplay_core::fitch::{self, DOWN, LEAVES, NODES, ROOT, Stage, Trace, trace};

use crate::cli::Options;
use crate::layout::Slot;
use crate::loc::{Lang, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Fitch,
    name: Phrase::new("最大简约", "Maximum parsimony"),
    subtitle: Phrase::new("最大简约 · 逐列求最少变更", "Parsimony · column by column"),
    tagline: Phrase::new(
        "树给定，每一列各算一次最少变更",
        "A given tree, and every column scored on its own",
    ),
    template: crate::layout::Template::Figure,
    category: crate::scene::Category::Phylogeny,
    aliases: &["fitch", "parsimony", "cladogram"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

const HANDOUT_1: Phrase = Phrase::new(
    "建树还有另一半：前两节把两条序列压缩成一个距离，本节不用距离，而是逐列判断该列支持哪个内部节点的赋值。两种方法可能给出不同的树。",
    "Building a tree has another half: the previous sections compressed two sequences into one distance, while this one uses no distance and lets each column vote on the states at internal nodes. The two methods can disagree about the tree.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "逐列数种类是最直接的做法：数一列中有几种字母再减一。A G G A 只有两种，据此认为需一次改变；但两个 A 分居两侧，各自都要从 G 变来，实际需两次。",
    "The direct algorithm counts the distinct letters in a column and subtracts one. A G G A has two, suggesting one change; but the two As sit on opposite sides and each must change from G, so two changes are needed.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "自下而上：两子节点有共同字母则取交集，无则取并集并计一次改变。自上而下：根从集合中任选一个字母，子节点优先取父节点的字母，取不到则该枝发生一次替换。",
    "Bottom-up: if the two children share a letter take the intersection, otherwise take the union and count one change. Top-down: pick a letter for the root, give each child its parent's letter where possible, and charge a substitution where it is not.",
);

const OPENING: Phrase = Phrase::new(
    "四个字母，先数有几种，再判断这一列最少要改几次。",
    "Four letters: count the kinds, then decide the fewest changes this column needs.",
);
const COLUMN: Phrase = Phrase::new("列", "column");
const COST: Phrase = Phrase::new("本列", "this column");
const TOTAL: Phrase = Phrase::new("累计", "total");
const NAIVE: Phrase = Phrase::new("数种类", "counting");
const CHANGES: Phrase = Phrase::new("次", "changes");
const LEFT: Phrase = Phrase::new("左枝", "left");
const RIGHT: Phrase = Phrase::new("右枝", "right");
const ROOT_NAME: Phrase = Phrase::new("根", "root");
const DASH: &str = "—";
const HANDOUT_WHY: Phrase = Phrase::new(
    "两次数出来的答案只差在夹心列上，差别来自树的形状。",
    "the two tallies differ only on the sandwich columns, which is the tree speaking",
);

/// Box size for an inner node, wide enough for `{A,G}`.
const INNER_BOX: Vec2 = Vec2::new(112.0, 58.0);
/// Box size for a leaf: one letter.
const LEAF_BOX: Vec2 = Vec2::new(66.0, 50.0);
/// Space the inner names keep from their box.
const NAME_GAP: f32 = 8.0;
/// Gap between a leaf box and its species name below it.
const TAXON_GAP: f32 = 30.0;

/// Size of a species name under a leaf.
const TAXON_TEXT: f32 = 15.0;

/// Where the tree sits for one window size.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    /// Horizontal position of each leaf.
    pub leaf_x: [f32; LEAVES],
    /// Centre of the leaves.
    pub leaf_y: f32,
    /// Centre of the two inner nodes.
    pub inner_y: f32,
    /// Centre of the root.
    pub root_y: f32,
}

impl Default for Layout {
    fn default() -> Self {
        Self::compute(&crate::layout::Frame::of(
            Vec2::new(1600.0, 900.0),
            crate::layout::Template::Figure,
        ))
    }
}

impl Layout {
    /// Spreads the leaves across the canvas and stacks three levels above them.
    ///
    /// The tree grows upward from the leaves, so the leaves are placed first
    /// and the two levels are drawn on top. Their pitch is what the canvas has
    /// room for — capped, because a very tall window would otherwise pull the
    /// three levels so far apart that the branches stop reading as one tree.
    pub fn compute(frame: &crate::layout::Frame) -> Self {
        let canvas = frame.main;
        let pitch = ((canvas.height() - 110.0) * 0.5).clamp(110.0, 218.0);
        let half = (canvas.width() * 0.5 - 100.0).clamp(240.0, 440.0);
        let step = half * 2.0 / (LEAVES as f32 - 1.0);
        // Centre the whole tree, not the boxes: the root's name above and the
        // species names below are what the eye reads as the two ends, and they
        // are not the same depth.
        let above = INNER_BOX.y * 0.5 + NAME_GAP;
        // Below the box: the gap, then the whole one-line block the name sits
        // in (0.6 em either side of its middle), not just its baseline.
        let below = LEAF_BOX.y * 0.5 + TAXON_GAP + TAXON_TEXT * 0.6;
        let leaf_y = canvas.center().y - pitch - (above - below) * 0.5;
        Self {
            leaf_x: std::array::from_fn(|index| -half + step * index as f32),
            leaf_y,
            inner_y: leaf_y + pitch,
            root_y: leaf_y + 2.0 * pitch,
        }
    }

    /// Centre of a node.
    pub fn node(&self, node: usize) -> Vec2 {
        match node {
            0..=3 => Vec2::new(self.leaf_x[node], self.leaf_y),
            4 => Vec2::new((self.leaf_x[0] + self.leaf_x[1]) * 0.5, self.inner_y),
            5 => Vec2::new((self.leaf_x[2] + self.leaf_x[3]) * 0.5, self.inner_y),
            _ => Vec2::new(0.0, self.root_y),
        }
    }

    /// Box size a node gets.
    pub fn box_size(node: usize) -> Vec2 {
        if node < LEAVES { LEAF_BOX } else { INNER_BOX }
    }

    /// Half height of a node's box, used where the branches stop.
    pub fn box_half(node: usize) -> f32 {
        Self::box_size(node).y * 0.5
    }

    /// Size of the letters inside a node's box.
    pub fn value_text(node: usize) -> f32 {
        if node < LEAVES { 26.0 } else { 24.0 }
    }

    /// Baseline of those letters: the box is the cell, and a set `{A,G}` and a
    /// single letter have to sit on the same line in it.
    pub fn value_line(&self, node: usize) -> f32 {
        textgfx::baseline_of_middle(
            self.node(node).y,
            Face::Mono,
            Self::value_text(node),
        )
    }

    /// Baseline of a name written beside a box, on the same line as its set.
    pub fn name_line(&self, node: usize) -> f32 {
        self.value_line(node)
    }

    /// Baseline of the species name under a leaf box.
    pub fn taxon_line(&self, leaf: usize) -> f32 {
        textgfx::baseline_of_middle(
            self.node(leaf).y - Self::box_half(leaf) - TAXON_GAP,
            Face::Ui,
            TAXON_TEXT,
        )
    }
}

/// One paintable rectangle of the tree.
#[derive(Component)]
pub enum Paint {
    /// The box behind a node's letters.
    Box(usize),
    /// One straight run of the branch below `node`; a branch has two, the
    /// drop and the reach into the parent.
    Edge(usize),
}

/// One text of the tree.
#[derive(Component)]
pub enum Label {
    /// Set or letter inside an inner node.
    Node(usize),
    /// Current column's letter inside a leaf.
    Leaf(usize),
}

/// Fitch state: which example, its trace, and where the tree is drawn.
pub struct State {
    index: usize,
    trace: Trace,
    layout: Layout,
    revision: u64,
}

impl State {
    /// Builds the first example.
    pub fn new(_options: &Options) -> Self {
        let index = 0;
        Self {
            index,
            trace: trace(&fitch::EXAMPLES[index]),
            layout: Layout::default(),
            revision: 0,
        }
    }

    /// Current example.
    fn example(&self) -> &'static fitch::Example {
        &fitch::EXAMPLES[self.index]
    }

    /// Rebuilds the trace after the example changed.
    fn rebuild(&mut self) {
        self.trace = trace(self.example());
        self.revision += 1;
    }

    /// Keeps the tick inside the replay.
    fn clamp(&self, tick: usize) -> usize {
        tick.min(self.timeline_len() - 1)
    }

    /// Names the two inner nodes and the root, for the commentary.
    fn node_name(&self, node: usize, lang: Lang) -> String {
        match node {
            4 => LEFT.get(lang).to_owned(),
            5 => RIGHT.get(lang).to_owned(),
            _ => ROOT_NAME.get(lang).to_owned(),
        }
    }

    /// Species name at a leaf.
    fn taxon(&self, leaf: usize, lang: Lang) -> &'static str {
        let (zh, en) = self.example().taxa[leaf];
        match lang {
            Lang::Zh => zh,
            Lang::En => en,
        }
    }

    /// `人=A、黑猩猩=G` — the two children of an inner node with their letters.
    fn children_line(&self, column: usize, node: usize, lang: Lang) -> String {
        let symbols = self.trace.symbols(column);
        let pair = match node {
            4 => (0, 1),
            5 => (2, 3),
            _ => (4, 5),
        };
        let name = |index: usize| -> String {
            if index < LEAVES {
                self.taxon(index, lang).to_owned()
            } else {
                self.node_name(index, lang)
            }
        };
        let letter = |index: usize| -> char {
            if index < LEAVES {
                symbols[index] as char
            } else {
                // The child's set, shown as letters when it holds one.
                let set = &self.trace.column(column).sets[index];
                set.first().map(|byte| *byte as char).unwrap_or('?')
            }
        };
        match lang {
            Lang::Zh => format!(
                "{}={}、{}={}",
                name(pair.0),
                letter(pair.0),
                name(pair.1),
                letter(pair.1)
            ),
            Lang::En => format!(
                "{}={}, {}={}",
                name(pair.0),
                letter(pair.0),
                name(pair.1),
                letter(pair.1)
            ),
        }
    }

    /// Set as `{A,G}`, sorted, the way the screen prints it.
    fn set_text(letters: &[u8]) -> String {
        let body: Vec<String> = letters
            .iter()
            .map(|byte| (*byte as char).to_string())
            .collect();
        format!("{{{}}}", body.join(","))
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Fitch
    }

    fn speed(&self) -> f32 {
        // Six ticks a column, and each one is one node's worth of reading.
        2.0
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn phase(&self, tick: usize) -> Phase {
        match self.trace.stage_at(self.clamp(tick)) {
            Stage::Up { .. } | Stage::Ask => Phase::Rise,
            Stage::Down { .. } => Phase::Fall,
            Stage::Done => Phase::Fall,
        }
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let tick = self.clamp(tick);
        let progress = self.trace.progress_at(tick);
        let done = progress.down == DOWN.len();
        let column = self.trace.column(progress.column);
        vec![
            format!(
                "{} {}/{}",
                COLUMN.get(lang),
                progress.column + 1,
                self.trace.columns()
            ),
            if done {
                format!("{} {} {}", COST.get(lang), column.cost, CHANGES.get(lang))
            } else {
                format!("{} {DASH}", COST.get(lang))
            },
            format!(
                "{} {} {}",
                TOTAL.get(lang),
                self.trace.score_upto(tick),
                CHANGES.get(lang)
            ),
            format!("{} {}", NAIVE.get(lang), self.trace.naive_upto(tick)),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let trace = &self.trace;
        let tick = self.clamp(tick);
        match trace.stage_at(tick) {
            Stage::Ask => {
                let symbols = trace.symbols(0);
                let names: Vec<String> = (0..LEAVES)
                    .map(|leaf| {
                        format!("{}{}", self.taxon(leaf, lang), symbols[leaf] as char)
                    })
                    .collect();
                match lang {
                    Lang::Zh => {
                        format!("第 1 列：{}。{}", names.join("、"), OPENING.get(lang))
                    }
                    Lang::En => {
                        format!("column 1: {}. {}", names.join(", "), OPENING.get(lang))
                    }
                }
            }
            Stage::Up { column, node } => {
                let scored = trace.column(column);
                let who = self.node_name(node, lang);
                let children = self.children_line(column, node, lang);
                let paid = scored.paid[node];
                let set = Self::set_text(&scored.sets[node]);
                match (lang, paid) {
                    (Lang::Zh, true) => format!(
                        "上行 {who}：{children}，没有共同字母，取并集 {set}，付 1 次"
                    ),
                    (Lang::En, true) => format!(
                        "up {who}: {children}, nothing in common, so the union {set}, one change paid"
                    ),
                    (Lang::Zh, false) => {
                        format!("上行 {who}：{children}，取交集 {set}，不付")
                    }
                    (Lang::En, false) => {
                        format!(
                            "up {who}: {children}, the intersection {set}, nothing paid"
                        )
                    }
                }
            }
            Stage::Down { column, node } => {
                let scored = trace.column(column);
                let who = self.node_name(node, lang);
                let set = Self::set_text(&scored.sets[node]);
                let chosen = scored.fixed[node].unwrap_or(b'?') as char;
                match node {
                    ROOT => match lang {
                        Lang::Zh => format!("下行 {who}：从 {set} 里挑 {chosen}"),
                        Lang::En => format!("down {who}: pick {chosen} out of {set}"),
                    },
                    _ => {
                        let parent = scored.fixed[ROOT].unwrap_or(b'?') as char;
                        let same = scored.fixed[ROOT] == scored.fixed[node];
                        let children = self.children_line(column, node, lang);
                        match (lang, same) {
                            (Lang::Zh, true) => format!(
                                "下行 {who}：父是 {parent}，集合里有，取 {chosen}；{children} 各有归属"
                            ),
                            (Lang::Zh, false) => format!(
                                "下行 {who}：父是 {parent}，集合里没有，取 {chosen}——这条枝改一次"
                            ),
                            (Lang::En, true) => format!(
                                "down {who}: the parent is {parent}, the set has it, keep {chosen}"
                            ),
                            (Lang::En, false) => format!(
                                "down {who}: the parent is {parent}, the set lacks it, take {chosen} - one change on this branch"
                            ),
                        }
                    }
                }
            }
            Stage::Done => {
                let total = trace.total();
                let naive = trace.naive_total();
                match lang {
                    Lang::Zh => format!(
                        "{} 列合计 {total} 次替换；数种类法只要 {naive} 次——{HANDOUT_WHY}",
                        trace.columns(),
                        HANDOUT_WHY = HANDOUT_WHY.get(lang)
                    ),
                    Lang::En => format!(
                        "{} columns cost {total} changes; counting letters asks only {naive} - {}",
                        trace.columns(),
                        HANDOUT_WHY.get(lang)
                    ),
                }
            }
        }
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
        fitch::EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % fitch::EXAMPLES.len();
        self.rebuild();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = fitch::EXAMPLES.iter().position(|entry| entry.id == id) else {
            return false;
        };
        self.index = index;
        self.rebuild();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.layout = Layout::compute(&crate::layout::Frame::of(
            ctx.window,
            crate::layout::Template::Figure,
        ));
        render(ctx, self.layout, self.example());
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Spawns the boxes, the branches, the names and the letters.
fn render(ctx: &mut BuildCtx, layout: Layout, example: &fitch::Example) {
    let lang = ctx.lang;

    // Branches first, so a box always covers their ends.
    for node in 0..NODES {
        let from = layout.node(node);
        let parent = layout.node(parent_of(node));
        // The reach sits under the parent's box, not through it: a line drawn
        // at the box centre would show through the letter.
        let reach_y = parent.y - Layout::box_half(parent_of(node));
        let top = from.y + Layout::box_half(node);
        let drop = (reach_y - top).max(1.0);
        ctx.commands.spawn((
            Sprite::from_color(theme::GAP.with_alpha(0.45), Vec2::new(2.0, drop)),
            Transform::from_xyz(from.x, top + drop * 0.5, 0.1),
            Paint::Edge(node),
            ViewMarker::Fitch,
        ));
        let reach = parent.x - from.x;
        if reach.abs() > 0.5 {
            ctx.commands.spawn((
                Sprite::from_color(
                    theme::GAP.with_alpha(0.45),
                    Vec2::new(reach.abs(), 2.0),
                ),
                Transform::from_xyz(from.x + reach * 0.5, reach_y, 0.1),
                Paint::Edge(node),
                ViewMarker::Fitch,
            ));
        }
    }

    for node in 0..NODES {
        let at = layout.node(node);
        let size = Layout::box_size(node);
        ctx.commands.spawn((
            Sprite::from_color(Color::NONE, size),
            Transform::from_xyz(at.x, at.y, 0.3),
            Paint::Box(node),
            ViewMarker::Fitch,
        ));
        let inner = node >= LEAVES;
        Run::new("", Face::Mono, Layout::value_text(node), theme::TEXT).draw(
            ctx,
            Vec2::new(at.x, layout.value_line(node)),
            Anchor::Center,
            (
                if inner {
                    Label::Node(node)
                } else {
                    Label::Leaf(node)
                },
                ViewMarker::Fitch,
            ),
        );
        if inner {
            // To the left of the box: the branch above it runs straight
            // through the middle, and a centred name would be cut in two. The
            // name shares the set's baseline, so the pair reads as one line
            // even though one is set two steps smaller.
            Run::new(name_of(node, lang), Face::Ui, 13.0, theme::TEXT_DIM).draw(
                ctx,
                Vec2::new(at.x - size.x * 0.5 - NAME_GAP, layout.name_line(node)),
                Anchor::East,
                ViewMarker::Fitch,
            );
        } else {
            let (zh, en) = example.taxa[node];
            Run::new(
                match lang {
                    Lang::Zh => zh,
                    Lang::En => en,
                },
                Face::Ui,
                TAXON_TEXT,
                theme::TEXT_SECONDARY,
            )
            .draw(
                ctx,
                Vec2::new(at.x, layout.taxon_line(node)),
                Anchor::Center,
                ViewMarker::Fitch,
            );
        }
    }
}

/// Index of a node's parent; the root is its own parent only in the loop above,
/// where it never appears.
fn parent_of(node: usize) -> usize {
    match node {
        0 | 1 => 4,
        2 | 3 => 5,
        _ => ROOT,
    }
}

/// Name printed above an inner node.
fn name_of(node: usize, lang: Lang) -> &'static str {
    match node {
        4 => LEFT.get(lang),
        5 => RIGHT.get(lang),
        _ => ROOT_NAME.get(lang),
    }
}

/// Colour of one base, matching the codon wheel.
fn base_colour(letter: u8) -> Color {
    match letter {
        b'T' | b'U' => theme::BASE_COLORS[0],
        b'C' => theme::BASE_COLORS[1],
        b'A' => theme::BASE_COLORS[2],
        b'G' => theme::BASE_COLORS[3],
        _ => theme::TEXT_SECONDARY,
    }
}

/// Repaints the boxes, branches and letters for the current tick.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<crate::loc::Loc>,
    mut paints: Query<(&Paint, &mut Sprite)>,
    mut labels: Query<(&Label, &mut Text2d, &mut TextColor, &mut Transform)>,
    mut frame: Local<Option<(usize, u64, Lang)>>,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let tick = state.clamp(playback.tick());
    let key = (tick, state.revision, loc.lang);
    if *frame == Some(key) {
        return;
    }
    *frame = Some(key);

    let trace = &state.trace;
    let progress = trace.progress_at(tick);
    let column = trace.column(progress.column);
    let symbols = trace.symbols(progress.column);

    for (paint, mut sprite) in &mut paints {
        match paint {
            Paint::Box(node) => {
                sprite.color = match *node {
                    node if node < LEAVES => {
                        // The leaves always show their letter; the box only
                        // lights up for the column being scored.
                        Color::srgba(1.0, 1.0, 1.0, 0.05)
                    }
                    node => {
                        if progress.working(node) {
                            Color::srgba(1.0, 1.0, 1.0, 0.16)
                        } else if progress.has_set(node) {
                            if column.paid[node] {
                                theme::WARM.with_alpha(0.16)
                            } else {
                                Color::srgba(1.0, 1.0, 1.0, 0.05)
                            }
                        } else {
                            Color::NONE
                        }
                    }
                };
            }
            Paint::Edge(node) => {
                let parent = parent_of(*node);
                let parent_set = if parent == ROOT {
                    progress.has_set(ROOT)
                } else {
                    progress.has_set(parent)
                };
                let settled = progress.has_letter(parent);
                let changed = settled && column.changed[*node];
                sprite.color = if changed {
                    theme::MISS.with_alpha(0.9)
                } else if parent_set {
                    theme::GAP.with_alpha(0.55)
                } else {
                    theme::GAP.with_alpha(0.30)
                };
            }
        }
    }

    for (label, mut text, mut colour, mut transform) in &mut labels {
        match label {
            Label::Node(node) => {
                let line = if progress.has_letter(*node) {
                    column.fixed[*node]
                        .map(|letter| (letter as char).to_string())
                        .unwrap_or_default()
                } else if progress.has_set(*node) {
                    State::set_text(&column.sets[*node])
                } else {
                    String::new()
                };
                if text.0 != line {
                    text.0 = line;
                }
                // A set collapses to one letter as the column settles, and an
                // empty run measures zero wide: the centre has to be asked for
                // again after the string changes.
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(
                        state.layout.node(*node).x,
                        state.layout.value_line(*node),
                    ),
                    Anchor::Center,
                    Layout::value_text(*node),
                );
                *colour = TextColor(if progress.has_letter(*node) {
                    if column.paid[*node] {
                        theme::WARM
                    } else {
                        theme::TEXT
                    }
                } else {
                    theme::TEXT_DIM
                });
            }
            Label::Leaf(leaf) => {
                let letter = symbols[*leaf] as char;
                let line = letter.to_string();
                if text.0 != line {
                    text.0 = line;
                }
                // The letter changes when the example does, and a run placed
                // while it was empty would sit half a glyph to the right.
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(
                        state.layout.node(*leaf).x,
                        state.layout.value_line(*leaf),
                    ),
                    Anchor::Center,
                    Layout::value_text(*leaf),
                );
                *colour = TextColor(base_colour(symbols[*leaf]));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Options;

    fn demo(scene: Option<&str>) -> Demo {
        Demo::new(&Options {
            scene: scene.map(str::to_owned),
            ..Default::default()
        })
    }

    #[test]
    fn the_screen_opens_on_the_primates() {
        let demo = demo(Some("fitch"));
        assert_eq!(demo.scene(), Scene::Fitch);
        assert_eq!(demo.timeline_len(), 38);
        assert!(demo.subtitle(Lang::Zh).contains("灵长类"));
    }

    #[test]
    fn the_first_tick_asks_before_anything_is_filled() {
        let demo = demo(Some("fitch"));
        let text = demo.narration(0, Lang::Zh);
        assert!(text.contains("第 1 列"), "{text}");
        assert!(text.contains("最少要改几次"), "{text}");
        let stats = demo.stats(0, Lang::Zh);
        assert_eq!(stats[0], "列 1/6");
        assert!(stats[1].ends_with('—'), "{}", stats[1]);
    }

    #[test]
    fn the_upward_pass_names_the_pair_and_what_it_paid() {
        let demo = demo(Some("fitch"));
        // Tick 8 finishes the right inner node of column 2 (A A A G): its two
        // children share nothing, so the union is printed.
        let text = demo.narration(8, Lang::Zh);
        assert!(text.contains("右枝"), "{text}");
        assert!(text.contains("{A,G}"), "{text}");
        assert!(text.contains("付 1 次"), "{text}");
    }

    #[test]
    fn the_downward_pass_says_which_branch_pays() {
        let demo = demo(Some("fitch"));
        // Tick 4 is the root of the first column picking a letter.
        let root = demo.narration(4, Lang::Zh);
        assert!(root.contains("下行"), "{root}");
        assert!(root.contains("根"), "{root}");
    }

    #[test]
    fn the_last_tick_puts_the_two_tallies_side_by_side() {
        let demo = demo(Some("fitch"));
        let text = demo.narration(37, Lang::Zh);
        assert!(text.contains("7"), "{text}");
        assert!(text.contains("5"), "{text}");
        let stats = demo.stats(37, Lang::Zh);
        assert_eq!(stats[1], "本列 2 次");
        assert_eq!(stats[2], "累计 7 次");
        assert_eq!(stats[3], "数种类 5");
    }

    #[test]
    fn the_second_example_is_the_four_letter_column() {
        let demo = Demo::new(&Options {
            example: Some("fitch-four".to_owned()),
            ..Default::default()
        });
        assert_eq!(demo.scene(), Scene::Fitch);
        assert!(demo.subtitle(Lang::Zh).contains("四个字母"));
    }

    /// The tree has to stay inside the canvas it was given.
    #[test]
    fn the_tree_fits_its_frame() {
        let frame = crate::layout::Frame::of(
            Vec2::new(1600.0, 900.0),
            crate::layout::Template::Figure,
        );
        let layout = Layout::compute(&frame);
        for node in 0..NODES {
            let at = layout.node(node);
            let size = Layout::box_size(node);
            assert!(at.x + size.x * 0.5 < frame.main.max.x, "{node}: {at:?}");
            assert!(at.x - size.x * 0.5 > frame.main.min.x, "{node}: {at:?}");
        }
        assert!(layout.root_y + INNER_BOX.y * 0.5 + NAME_GAP + 4.0 < frame.main.max.y);
        assert!(layout.leaf_y - LEAF_BOX.y * 0.5 - TAXON_GAP > frame.main.min.y);
        assert!(layout.root_y > layout.inner_y);
        assert!(layout.inner_y > layout.leaf_y);
    }

    /// The same tree on a small window: the levels close up rather than the
    /// leaves falling through the bottom edge.
    #[test]
    fn a_small_window_shortens_the_tree() {
        let big = Layout::compute(&crate::layout::Frame::of(
            Vec2::new(1600.0, 900.0),
            crate::layout::Template::Figure,
        ));
        let frame = crate::layout::Frame::of(
            Vec2::new(1100.0, 620.0),
            crate::layout::Template::Figure,
        );
        let small = Layout::compute(&frame);
        assert!(small.root_y - small.leaf_y < big.root_y - big.leaf_y);
        // And still fits: the levels close up rather than the leaves falling
        // through the bottom edge.
        assert!(small.leaf_y - LEAF_BOX.y * 0.5 - TAXON_GAP > frame.main.min.y);
        assert!(small.root_y + INNER_BOX.y * 0.5 + NAME_GAP < frame.main.max.y);
    }

    #[test]
    fn the_root_sits_between_its_two_children() {
        let layout = Layout::compute(&crate::layout::Frame::of(
            Vec2::new(1600.0, 900.0),
            crate::layout::Template::Figure,
        ));
        let left = layout.node(4).x;
        let right = layout.node(5).x;
        assert!((layout.node(ROOT).x - (left + right) * 0.5).abs() < 0.01);
    }
}
