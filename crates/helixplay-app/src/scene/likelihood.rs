//! Scoring a tree: partial likelihoods climbing to the root, one site at a time.
//!
//! The four tree screens before this one build a tree (`tree`, `nj`), walk it
//! (`fitch`) or gather it (`cluster`). This one takes the tree as given and
//! prices the data on it: with these branch lengths, how probable is this
//! column? The picture therefore shows one pairing at a time with its branch
//! classes drawn in - thick for the taxa that walk fast, thin for the ones that
//! do not - and two numbers at every internal node: how alike its two tips are
//! if the ancestor there reads 0, and if it reads 1.
//!
//! The ledger keeps both pairings side by side so the tie that counting cannot
//! break and the gap that likelihood can are visible in the same table.

use std::any::Any;

use bevy::prelude::*;
use helixlang::Anchor;
use helixplay_core::likelihood::{self, Example, Stage, TOPOLOGIES, Trace};

use crate::cli::Options;
use crate::layout::{Frame, Slot, Template};
use crate::loc::{Lang, Loc, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Category, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// The two group nodes and the root, after the four taxa.
const GROUPS: usize = 4;
/// Index of the root in the layout arrays.
const ROOT: usize = 6;
/// How many nodes the picture has: four tips, two group nodes, one root.
const NODES: usize = 7;

/// The tree on the stage, the ledger in the rail.
const PAGE: Template = Template::TableSidebar;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Likelihood,
    name: Phrase::new("最大似然", "Maximum likelihood"),
    subtitle: Phrase::new("最大似然 · 八个位点两种分组", "eight sites, two pairings"),
    tagline: Phrase::new(
        "数变更看不见枝长，似然看得见",
        "counting cannot see a branch length; likelihood can",
    ),
    template: PAGE,
    category: Category::Phylogeny,
    aliases: &["likelihood", "ml", "felsenstein", "pruning"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// Heading over the tree.
const TREE_HEAD: Phrase = Phrase::new("正在打分的树", "the tree being scored");
/// Heading over the ledger.
const LEDGER_HEAD: Phrase = Phrase::new("每个位点的账", "the ledger, site by site");
/// What the two numbers at an internal node mean.
const LEGEND: Phrase = Phrase::new(
    "内部节点两个数：祖先取 0 / 取 1 时，下面两条叶子有多像",
    "two numbers per internal node: how alike its two tips are if the ancestor reads 0 / 1",
);
/// Column headings over the ledger, left to right.
const COLUMNS: [Phrase; 6] = [
    Phrase::new("位点", "site"),
    Phrase::new("取值", "states"),
    Phrase::new("变更", "chg"),
    Phrase::new("似然", "logL"),
    Phrase::new("变更", "chg"),
    Phrase::new("似然", "logL"),
];
/// Label on the totals row. ASCII on purpose: the rows are set in the mono
/// font, which has no CJK glyphs.
const TOTAL_LABEL: &str = "sum";

const HANDOUT_1: Phrase = Phrase::new(
    "前面几节或建树、或数改变次数，都把每次改变记为同一代价。本节为一棵给定的树打分：枝长固定，观测到这份数据的概率有多大。",
    "Earlier sections built trees or counted changes, charging every change the same. This one scores a given tree: with branch lengths fixed, how likely is the data?",
);
const HANDOUT_2: Phrase = Phrase::new(
    "算法只有一句：每个内部节点保留两个数——该节点取 0 或取 1 时，其下子树的似然。每条枝按长度折成替换概率，父节点把子节点的两个数加权相加；根节点按先验取平均，即得该位点的概率。",
    "The algorithm is one sentence: every internal node keeps two numbers, the likelihood below it given state 0 or 1. Each branch turns its length into substitution probabilities, a parent weights its children's numbers by them, and the root averages over states by prior: the probability of the site.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "数改变次数只比较个数，两边相同则无法区分；似然按枝长计代价，长枝上的改变更可能发生。样例中两边都数出 12 处改变，似然相差 0.676 nat；把枝长抹平后差值恰为 0。",
    "Counting changes compares totals and cannot separate two trees with the same count; likelihood charges by branch length, where changes on long branches are cheaper. Both trees here need 12 changes and differ by 0.676 nats; flatten the branch lengths and the difference is exactly zero.",
);

/// Geometry of the tree, the ledger and the bills.
#[derive(Clone, Copy)]
pub struct Board {
    /// Horizontal centre of the tree.
    pub center_x: f32,
    /// Width the four tips spread over.
    pub span: f32,
    /// Height of the tips.
    pub tip_y: f32,
    /// Height of the two group nodes.
    pub join_y: f32,
    /// Height of the root.
    pub root_y: f32,
    /// Left edge of the ledger.
    pub panel_x: f32,
    /// Baseline of both headings.
    pub title_line: f32,
    /// Baseline of the legend under the tree heading.
    pub legend_line: f32,
    /// Baseline of the two pairing names over the ledger.
    pub name_line: f32,
    /// Baseline of the column headings.
    pub col_line: f32,
    /// Baseline of the first ledger row.
    pub row_top: f32,
    /// Distance between ledger rows.
    pub row_gap: f32,
    /// Baseline of the totals row.
    pub sum_line: f32,
    /// Baseline of the bill.
    pub bill_line: f32,
    /// Baseline of the line under it.
    pub note_line: f32,
    /// Baseline of the verdict.
    pub closing_line: f32,
    /// Left edge of every full-width line.
    pub label_x: f32,
    /// Font size for the tip letters.
    pub number: f32,
    /// Font size for prose.
    pub text: f32,
}

impl Board {
    /// Places the tree on the stage, the ledger in the rail and the three
    /// lines on the frame's footer.
    pub fn compute(frame: &Frame, sites: usize) -> Self {
        let stage = frame.main;
        let rail = frame.rail.unwrap_or(stage);
        let title_line = frame.head;
        let row_top = title_line - 76.0;
        let row_gap = 30.0;
        Self {
            center_x: (stage.min.x + stage.max.x) / 2.0,
            // Two thirds of the stage: a wider tree flattens its branches
            // until the two pairings stop looking like two pairings.
            span: stage.width() * 0.62,
            tip_y: -6.0,
            join_y: 112.0,
            root_y: 238.0,
            panel_x: rail.min.x,
            title_line,
            legend_line: title_line - 26.0,
            name_line: title_line - 26.0,
            col_line: title_line - 48.0,
            row_top,
            row_gap,
            // The totals row stands a little clear of the rows it adds up.
            sum_line: row_top - row_gap * sites as f32 - 8.0,
            bill_line: frame.foot.strip,
            note_line: frame.foot.note,
            closing_line: frame.foot.closing,
            label_x: frame.left(),
            number: 16.0,
            text: 15.0,
        }
    }

    /// Centre of the tip in `slot`, counting from the left.
    pub fn tip_x(&self, slot: usize) -> f32 {
        self.center_x - self.span / 2.0 + slot as f32 * (self.span / 3.0)
    }

    /// Left edge of column `column` of the ledger, in pixels. The row strings
    /// put the six fields at these character offsets, and the mono advance is
    /// six tenths of an em — the same number the format string is built on.
    pub fn column_x(&self, column: usize) -> f32 {
        const OFFSET: [f32; 6] = [0.0, 5.0, 12.0, 17.0, 26.0, 31.0];
        self.panel_x + OFFSET[column] * textgfx::width("0", Face::Mono, self.text)
    }

    /// Baseline of the letter under a tip.
    pub fn tip_line(&self) -> f32 {
        self.tip_y - 24.0
    }

    /// Baseline of the two partials beside a group node.
    pub fn partial_line(&self) -> f32 {
        textgfx::baseline_of_middle(self.join_y, Face::Mono, self.text * 0.87)
    }

    /// Baseline of the probability printed beside the root.
    pub fn root_line(&self) -> f32 {
        textgfx::baseline_of_middle(self.root_y, Face::Mono, self.number)
    }
}

/// Which example is on screen.
pub struct State {
    index: usize,
    trace: Trace,
    board: Board,
    window: Vec2,
    revision: u64,
    spots: [[Vec2; NODES]; 2],
}

impl State {
    /// Opens on the uneven example with nothing scored.
    pub fn new(_options: &Options) -> Self {
        let index = 0;
        let trace = likelihood::trace(&likelihood::EXAMPLES[index]);
        let window = Vec2::new(1600.0, 900.0);
        let board = Board::compute(&Frame::of(window, PAGE), trace.sites());
        let spots = layout(board);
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
        &likelihood::EXAMPLES[self.index]
    }

    /// Rebuilds the run after the example changed.
    fn rebuild(&mut self) {
        self.trace = likelihood::trace(self.example());
        self.board = Board::compute(&Frame::of(self.window, PAGE), self.trace.sites());
        self.spots = layout(self.board);
        self.revision += 1;
    }
}

/// Where every node sits, for both pairings.
///
/// The tips keep the order they appear in inside their pairing, so `((A,C),(B,D))`
/// reads `A C B D` from the left: the two taxa that suddenly sit together are
/// the ones that moved.
fn layout(board: Board) -> [[Vec2; NODES]; 2] {
    let mut spots = [[Vec2::ZERO; NODES]; 2];
    for (index, topology) in TOPOLOGIES.iter().enumerate() {
        let order = [
            topology.groups[0].0,
            topology.groups[0].1,
            topology.groups[1].0,
            topology.groups[1].1,
        ];
        for (slot, &taxon) in order.iter().enumerate() {
            spots[index][taxon] = Vec2::new(board.tip_x(slot), board.tip_y);
        }
        for (group, &(left, right)) in topology.groups.iter().enumerate() {
            let x = (spots[index][left].x + spots[index][right].x) / 2.0;
            spots[index][GROUPS + group] = Vec2::new(x, board.join_y);
        }
        spots[index][ROOT] = Vec2::new(board.center_x, board.root_y);
    }
    spots
}

/// The group a taxon belongs to in `topology`.
fn group_of(topology: usize, taxon: usize) -> usize {
    TOPOLOGIES[topology]
        .groups
        .iter()
        .position(|&(left, right)| left == taxon || right == taxon)
        .expect("every taxon sits in one of the two groups")
}

/// The tick at which `site` is scored on `topology`.
fn tick_of(trace: &Trace, site: usize, topology: usize) -> usize {
    1 + topology * trace.sites() + site
}

/// Backgrounds the sync system recolours or repositions.
#[derive(Component, Clone, Copy)]
pub enum Shape {
    /// A terminal branch, thick when its taxon walks fast.
    Stem { taxon: usize },
    /// The branch from a group node up to the root.
    Arm { group: usize },
    /// A square standing for a tip, a group node, or the root.
    Dot { node: usize },
}

/// Texts the sync system rewrites.
#[derive(Component, Clone, Copy)]
pub enum Part {
    /// The letter of one taxon and its state at the site on screen.
    Tip { taxon: usize },
    /// The two partials at one internal node.
    Partial { group: usize },
    /// The probability of the site at the root.
    Root,
    /// One row of the ledger.
    Row { site: usize },
    /// The totals row.
    Total,
    /// The two bills.
    Bill,
    /// The line under them.
    Note,
    /// The verdict, once both passes are done.
    Closing,
}

fn draw(ctx: &mut BuildCtx, state: &State) {
    let board = state.board;
    let trace = &state.trace;
    let lang = ctx.lang;

    // Headings, the legend under the tree, and the two pairing names.
    for (x, y, phrase, size) in [
        (board.label_x, board.title_line, TREE_HEAD, board.text),
        (board.panel_x, board.title_line, LEDGER_HEAD, board.text),
        (board.label_x, board.legend_line, LEGEND, board.text * 0.87),
    ] {
        Run::new(phrase.get(lang), Face::Ui, size, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(x, y),
            Anchor::West,
            ViewMarker::Likelihood,
        );
    }
    for (index, topology) in TOPOLOGIES.iter().enumerate() {
        Run::new(
            topology.zh,
            Face::Mono,
            board.text * 0.93,
            theme::TEXT_SECONDARY,
        )
        .draw(
            ctx,
            Vec2::new(board.column_x(2 + 2 * index), board.name_line),
            Anchor::West,
            ViewMarker::Likelihood,
        );
    }
    for (column, phrase) in COLUMNS.iter().enumerate() {
        Run::new(
            phrase.get(lang),
            Face::Ui,
            board.text * 0.87,
            theme::TEXT_DIM,
        )
        .draw(
            ctx,
            Vec2::new(board.column_x(column), board.col_line),
            Anchor::West,
            ViewMarker::Likelihood,
        );
    }

    // Edges first, then the dots on top of them.
    for (topology, spots) in state.spots.iter().enumerate() {
        for taxon in 0..4 {
            let from = spots[taxon];
            let to = spots[GROUPS + group_of(topology, taxon)];
            ctx.commands.spawn((
                edge(from, to, 1.5),
                Shape::Stem { taxon },
                ViewMarker::Likelihood,
            ));
        }
        for group in 0..2 {
            let from = spots[GROUPS + group];
            let to = spots[ROOT];
            ctx.commands.spawn((
                edge(from, to, 1.5),
                Shape::Arm { group },
                ViewMarker::Likelihood,
            ));
        }
    }
    for node in 0..NODES {
        ctx.commands.spawn((
            Sprite {
                color: theme::NEUTRAL,
                custom_size: Some(Vec2::splat(if node < GROUPS { 8.0 } else { 10.0 })),
                ..default()
            },
            Transform::from_xyz(state.spots[0][node].x, state.spots[0][node].y, 1.0),
            Shape::Dot { node },
            ViewMarker::Likelihood,
        ));
    }

    // A letter under every tip, the partials beside the group nodes, the
    // result beside the root.
    for taxon in 0..4 {
        Run::new("", Face::Mono, board.number, theme::TEXT_SECONDARY).draw(
            ctx,
            Vec2::new(state.spots[0][taxon].x, board.tip_line()),
            Anchor::Center,
            (Part::Tip { taxon }, ViewMarker::Likelihood),
        );
    }
    for group in 0..2 {
        // Outside the V of its two stems, so neither the stems nor the arm to
        // the root run through the numbers.
        let node = state.spots[0][GROUPS + group];
        let (anchor, shift) = if group == 0 {
            (Anchor::East, -12.0)
        } else {
            (Anchor::West, 12.0)
        };
        Run::new("", Face::Mono, board.text * 0.87, theme::TEXT_SECONDARY).draw(
            ctx,
            Vec2::new(node.x + shift, board.partial_line()),
            anchor,
            (Part::Partial { group }, ViewMarker::Likelihood),
        );
    }
    Run::new("", Face::Mono, board.number, theme::WARM).draw(
        ctx,
        Vec2::new(board.center_x + 14.0, board.root_line()),
        Anchor::West,
        (Part::Root, ViewMarker::Likelihood),
    );

    // The ledger: one row per site, then the totals.
    for site in 0..trace.sites() {
        Run::new("", Face::Mono, board.text, theme::TEXT_SECONDARY).draw(
            ctx,
            Vec2::new(board.panel_x, board.row_top - site as f32 * board.row_gap),
            Anchor::West,
            (Part::Row { site }, ViewMarker::Likelihood),
        );
    }
    Run::new("", Face::Mono, board.text, theme::TEXT_DIM).draw(
        ctx,
        Vec2::new(board.panel_x, board.sum_line),
        Anchor::West,
        (Part::Total, ViewMarker::Likelihood),
    );

    // The bill, the line under it, and the verdict.
    for (y, part, size) in [
        (board.bill_line, Part::Bill, board.text),
        (board.note_line, Part::Note, board.text * 0.93),
        (board.closing_line, Part::Closing, board.text * 0.93),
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
            (part, ViewMarker::Likelihood),
        );
    }
}

/// A line between two points, `thick` pixels wide.
fn edge(from: Vec2, to: Vec2, thick: f32) -> (Sprite, Transform) {
    let span = to - from;
    let length = span.length().max(1.0);
    let angle = span.y.atan2(span.x);
    (
        Sprite {
            color: theme::NEUTRAL,
            custom_size: Some(Vec2::new(length, thick)),
            ..default()
        },
        Transform::from_xyz((from.x + to.x) / 2.0, (from.y + to.y) / 2.0, 0.5)
            .with_rotation(Quat::from_rotation_z(angle)),
    )
}

/// The states of one site as `0101`.
fn states_text(states: [u8; 4]) -> String {
    states
        .iter()
        .map(|state| char::from(b'0' + state))
        .collect()
}

/// How many sites of `topology` the replay has reached by `tick`: the first
/// pairing owns ticks `1..=sites`, the second the ones after it.
fn scored(trace: &Trace, tick: usize, topology: usize) -> usize {
    tick.saturating_sub(topology * trace.sites())
        .min(trace.sites())
}

/// One row of the ledger: both pairings, each cell filled when its tick comes.
fn row_text(trace: &Trace, tick: usize, site: usize) -> String {
    let mut cells: [String; 4] = core::array::from_fn(|_| String::from("-"));
    for topology in 0..2 {
        if tick >= tick_of(trace, site, topology) {
            cells[2 * topology] = trace.score(site, topology).parsimony.to_string();
            cells[2 * topology + 1] = likelihood::nats(trace.site_log(site, topology));
        }
    }
    format!(
        "{:<4} {:<6} {:>4} {:>8} {:>4} {:>8}",
        site + 1,
        states_text(trace.states(site)),
        cells[0],
        cells[1],
        cells[2],
        cells[3]
    )
}

/// The totals row, which fills in one column pair at a time.
fn total_text(trace: &Trace, tick: usize) -> String {
    let mut cells: [String; 4] = core::array::from_fn(|_| String::from("-"));
    for topology in 0..2 {
        if scored(trace, tick, topology) == trace.sites() {
            cells[2 * topology] = trace.changes(topology).to_string();
            cells[2 * topology + 1] = likelihood::nats(trace.total(topology));
        }
    }
    format!(
        "{:<11} {:>4} {:>8} {:>4} {:>8}",
        TOTAL_LABEL, cells[0], cells[1], cells[2], cells[3]
    )
}

/// Recolours the tree and rewrites the ledger as the replay climbs.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<Loc>,
    mut shapes: Query<(&Shape, &mut Sprite, &mut Transform), Without<Part>>,
    mut parts: Query<
        (&Part, &mut Text2d, &mut TextColor, &mut Transform),
        Without<Shape>,
    >,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let tick = playback.tick();
    let trace = &state.trace;
    let board = state.board;
    let step = trace.step(tick);
    let example = trace.example;
    let lang = loc.lang;
    // The picture follows the pairing being scored and stays on the first one
    // for the verdict, where both columns are in the ledger anyway.
    let shown = step.topology.unwrap_or(0);
    let spots = &state.spots[shown];
    let site = step.site.min(trace.sites() - 1);
    let score = trace.score(site, shown);

    for (shape, mut sprite, mut transform) in &mut shapes {
        match *shape {
            Shape::Stem { taxon } => {
                let from = spots[taxon];
                let to = spots[GROUPS + group_of(shown, taxon)];
                let thick = if example.long[taxon] { 3.5 } else { 1.5 };
                place(&mut sprite, &mut transform, from, to, thick);
                sprite.color = if step.stage == Stage::Ask {
                    theme::GAP.with_alpha(0.30)
                } else if example.long[taxon] {
                    theme::WARM.with_alpha(0.85)
                } else {
                    theme::GAP.with_alpha(0.75)
                };
            }
            Shape::Arm { group } => {
                let from = spots[GROUPS + group];
                let to = spots[ROOT];
                place(&mut sprite, &mut transform, from, to, 1.5);
                sprite.color = if step.stage == Stage::Score {
                    theme::ACCENT.with_alpha(0.75)
                } else {
                    theme::GAP.with_alpha(0.55)
                };
            }
            Shape::Dot { node } => {
                let spot = spots[node];
                transform.translation.x = spot.x;
                transform.translation.y = spot.y;
                sprite.color = if node < GROUPS {
                    theme::TEXT_SECONDARY
                } else if node == ROOT {
                    theme::WARM
                } else if step.stage == Stage::Score {
                    theme::ACCENT
                } else {
                    theme::TEXT_DIM
                };
            }
        }
    }

    for (part, mut text, mut color, mut transform) in &mut parts {
        match *part {
            Part::Tip { taxon } => {
                let spot = spots[taxon];
                let wanted = if step.stage == Stage::Ask {
                    likelihood::TAXA[taxon].to_owned()
                } else {
                    format!("{} {}", likelihood::TAXA[taxon], trace.states(site)[taxon])
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = theme::TEXT_SECONDARY;
                // Centred under a tip that moves between pairings: the run
                // grows from one letter to three, so re-seat it.
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(spot.x, board.tip_line()),
                    Anchor::Center,
                    board.number,
                );
            }
            Part::Partial { group } => {
                let spot = spots[GROUPS + group];
                let (anchor, shift) = if group == 0 {
                    (Anchor::East, -12.0)
                } else {
                    (Anchor::West, 12.0)
                };
                let wanted = if step.stage == Stage::Ask {
                    String::new()
                } else {
                    format!(
                        "{:.3} / {:.3}",
                        score.partial[group][0], score.partial[group][1]
                    )
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = theme::TEXT_DIM;
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(spot.x + shift, board.partial_line()),
                    anchor,
                    board.text * 0.87,
                );
            }
            Part::Root => {
                let wanted = if step.stage == Stage::Ask {
                    String::new()
                } else {
                    format!("P = {:.4}", score.likelihood)
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Row { site } => {
                let wanted = row_text(trace, tick, site);
                if text.0 != wanted {
                    text.0 = wanted;
                }
                let current = step.stage == Stage::Score && site == step.site;
                color.0 = if current {
                    theme::ACCENT
                } else {
                    theme::TEXT_SECONDARY
                };
            }
            Part::Total => {
                let wanted = total_text(trace, tick);
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = if step.stage == Stage::Report {
                    theme::TEXT
                } else {
                    theme::TEXT_DIM
                };
            }
            Part::Bill => {
                let wanted = bill_text(trace, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Note => {
                let wanted = note_text(example, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Closing => {
                let wanted = if step.stage == Stage::Report {
                    closing_text(trace, lang)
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

/// Moves a sprite onto the line between two points.
fn place(
    sprite: &mut Sprite,
    transform: &mut Transform,
    from: Vec2,
    to: Vec2,
    thick: f32,
) {
    let span = to - from;
    let length = span.length().max(1.0);
    sprite.custom_size = Some(Vec2::new(length, thick));
    transform.translation.x = (from.x + to.x) / 2.0;
    transform.translation.y = (from.y + to.y) / 2.0;
    transform.rotation = Quat::from_rotation_z(span.y.atan2(span.x));
}

/// The two totals, side by side.
fn bill_text(trace: &Trace, lang: Lang) -> String {
    let (left, right) = (0, 1);
    match lang {
        Lang::Zh => format!(
            "变更数 {} 处 对 {} 处　似然 {} 对 {}",
            trace.changes(left),
            trace.changes(right),
            likelihood::nats(trace.total(left)),
            likelihood::nats(trace.total(right))
        ),
        Lang::En => format!(
            "{} changes against {}; log-likelihood {} against {}",
            trace.changes(left),
            trace.changes(right),
            likelihood::nats(trace.total(left)),
            likelihood::nats(trace.total(right))
        ),
    }
}

/// The sentence under the bill: what a change costs on this tree.
fn note_text(example: &Example, lang: Lang) -> String {
    match (example.uneven(), lang) {
        (true, Lang::Zh) => {
            "一次变更不是一个价：长枝上同则 3/4，短枝上同则 7/8".to_owned()
        }
        (true, Lang::En) => {
            "a change is not one price: long branches stay 3/4, short ones 7/8"
                .to_owned()
        }
        (false, Lang::Zh) => {
            "每条枝一样长：换一种分组，只是把同样的叶子重新配对".to_owned()
        }
        (false, Lang::En) => {
            "every branch the same length: regrouping only re-pairs the same four tips"
                .to_owned()
        }
    }
}

/// The line that only appears once both passes are done.
fn closing_text(trace: &Trace, lang: Lang) -> String {
    let (left, right) = (0, 1);
    let winner = match trace.likelihood_verdict() {
        Some(0) => TOPOLOGIES[0].zh,
        _ => TOPOLOGIES[1].zh,
    };
    let level = trace.gap() == 0;
    match lang {
        Lang::Zh => {
            if level {
                format!(
                    "枝长一抹平，似然差正好 0（变更数 {} 对 {}）：那点差额整份来自枝长",
                    trace.changes(left),
                    trace.changes(right)
                )
            } else {
                format!(
                    "变更数 {} 对 {} 分不出来；似然差 {} 纳特，{winner} 更可能",
                    trace.changes(left),
                    trace.changes(right),
                    trace.gap_text()
                )
            }
        }
        Lang::En => {
            if level {
                format!(
                    "with even branches the likelihoods match to the thousandth ({} changes either way), so the whole gap came from the lengths",
                    trace.changes(left)
                )
            } else {
                format!(
                    "counting levels at {} changes either way; likelihood is {} nats apart, in favour of {winner}",
                    trace.changes(left),
                    trace.gap_text()
                )
            }
        }
    }
}

/// One line of commentary for the tick being shown.
fn narrate(trace: &Trace, tick: usize, lang: Lang) -> String {
    let step = trace.step(tick);
    let example = trace.example;
    match step.stage {
        Stage::Ask => match lang {
            Lang::Zh => example.question.to_owned(),
            Lang::En => example.question_en.to_owned(),
        },
        Stage::Score => {
            let topology = step.topology.unwrap_or(0);
            let site = step.site.min(trace.sites() - 1);
            let score = trace.score(site, topology);
            let states = states_text(trace.states(site));
            match lang {
                Lang::Zh => format!(
                    "第 {} 个位点 {}：{} 上 {} 处变更，概率 {:.4}，对数 {}，累计 {}",
                    site + 1,
                    states,
                    TOPOLOGIES[topology].zh,
                    score.parsimony,
                    score.likelihood,
                    likelihood::nats(trace.site_log(site, topology)),
                    likelihood::nats(step.running[topology])
                ),
                Lang::En => format!(
                    "site {} {}: {} changes on {}, probability {:.4}, log {}, so far {}",
                    site + 1,
                    states,
                    score.parsimony,
                    TOPOLOGIES[topology].zh,
                    score.likelihood,
                    likelihood::nats(trace.site_log(site, topology)),
                    likelihood::nats(step.running[topology])
                ),
            }
        }
        Stage::Report => {
            let (left, right) = (0, 1);
            if trace.gap() == 0 {
                match lang {
                    Lang::Zh => format!(
                        "位点一个没改，两边还是 {} 处变更，而似然差正好 0：那点差额整份来自枝长",
                        trace.changes(left)
                    ),
                    Lang::En => format!(
                        "same sites, still {} changes either way, and now the gap is exactly zero: the difference came from the lengths",
                        trace.changes(left)
                    ),
                }
            } else {
                match lang {
                    Lang::Zh => format!(
                        "两棵树都数出 {} 处变更，似然却是 {} 对 {}：差 {} 纳特",
                        trace.changes(left),
                        likelihood::nats(trace.total(left)),
                        likelihood::nats(trace.total(right)),
                        trace.gap_text()
                    ),
                    Lang::En => format!(
                        "both pairings need {} changes, but the likelihoods are {} against {}: {} nats apart",
                        trace.changes(left),
                        likelihood::nats(trace.total(left)),
                        likelihood::nats(trace.total(right)),
                        trace.gap_text()
                    ),
                }
            }
        }
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Likelihood
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn speed(&self) -> f32 {
        2.0
    }

    fn phase(&self, tick: usize) -> Phase {
        match self.trace.step(tick).stage {
            Stage::Ask | Stage::Score => Phase::Rise,
            Stage::Report => Phase::Score,
        }
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let step = self.trace.step(tick);
        let topology = step.topology.unwrap_or(0);
        let site = step.site.min(self.trace.sites() - 1);
        let label = |zh: &'static str, en: &'static str| match lang {
            Lang::Zh => zh,
            Lang::En => en,
        };
        let (here, running) = if step.stage == Stage::Ask {
            ("-".to_owned(), "-".to_owned())
        } else {
            (
                likelihood::nats(self.trace.site_log(site, topology)),
                likelihood::nats(step.running[topology]),
            )
        };
        vec![
            format!(
                "{} {}/{}",
                label("位点", "site"),
                site + 1,
                self.trace.sites()
            ),
            format!("{} {}", label("分组", "pairing"), TOPOLOGIES[topology].zh),
            format!("{} {here}", label("这一位", "here")),
            format!("{} {running}", label("累计", "so far")),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        narrate(&self.trace, tick, lang)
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
        likelihood::EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % likelihood::EXAMPLES.len();
        self.rebuild();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = likelihood::EXAMPLES.iter().position(|entry| entry.id == id)
        else {
            return false;
        };
        self.index = index;
        self.rebuild();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.window = ctx.window;
        self.board = Board::compute(&Frame::of(ctx.window, PAGE), self.trace.sites());
        self.spots = layout(self.board);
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
    fn the_pairing_on_screen_decides_which_tips_sit_together() {
        let state = state(0);
        let board = state.board;
        // ((A,B),(C,D)) reads A B C D from the left.
        assert!((state.spots[0][0].x - board.tip_x(0)).abs() < 0.01);
        assert!((state.spots[0][1].x - board.tip_x(1)).abs() < 0.01);
        // ((A,C),(B,D)) reads A C B D: C has moved next to A.
        assert!((state.spots[1][0].x - board.tip_x(0)).abs() < 0.01);
        assert!((state.spots[1][2].x - board.tip_x(1)).abs() < 0.01);
        // Each group node sits over the middle of its two tips, the root above
        // them both.
        for (topology, pairing) in TOPOLOGIES.iter().enumerate() {
            for (group, &(left, right)) in pairing.groups.iter().enumerate() {
                let node = state.spots[topology][GROUPS + group];
                let middle = (state.spots[topology][left].x
                    + state.spots[topology][right].x)
                    / 2.0;
                assert!((node.x - middle).abs() < 0.01);
                assert!(node.y > board.tip_y && node.y < board.root_y);
            }
        }
    }

    #[test]
    fn the_ledger_fills_one_column_pair_at_a_time() {
        let state = state(0);
        let trace = &state.trace;
        // Before anything is scored every cell is a dash.
        let blank = row_text(trace, 0, 0);
        assert_eq!(blank.matches('-').count(), 4, "{blank}");
        // The first tick fills the first pairing only.
        let first = row_text(trace, 1, 0);
        assert!(first.contains("1010"), "{first}");
        assert!(first.contains("-3.626"), "{first}");
        assert_eq!(first.matches('-').count(), 3, "{first}");
        // By the end both columns carry numbers.
        let last = tick_of(trace, trace.sites() - 1, 1);
        let done = row_text(trace, last, 0);
        assert!(done.contains("-2.669"), "{done}");
        assert_eq!(done.matches('-').count(), 2, "{done}");
    }

    #[test]
    fn the_totals_row_only_shows_a_column_once_that_pass_is_done() {
        let state = state(0);
        let trace = &state.trace;
        let half = total_text(trace, trace.sites());
        assert!(half.contains("-25.548"), "{half}");
        assert_eq!(half.matches('-').count(), 3, "{half}");
        let whole = total_text(trace, trace.timeline_len() - 1);
        assert!(whole.contains("12"), "{whole}");
        assert!(whole.contains("-25.548"), "{whole}");
        assert!(whole.contains("-26.224"), "{whole}");
    }

    #[test]
    fn the_bill_separates_the_count_from_the_likelihood() {
        let state = state(0);
        let bill = bill_text(&state.trace, Lang::Zh);
        assert!(bill.contains("12 处 对 12 处"), "{bill}");
        assert!(bill.contains("-25.548"), "{bill}");
        assert!(bill.contains("-26.224"), "{bill}");
    }

    #[test]
    fn the_verdict_says_what_breaks_the_tie() {
        let state = state(0);
        let closing = closing_text(&state.trace, Lang::Zh);
        assert!(closing.contains("0.676"), "{closing}");
        assert!(closing.contains("((A,B),(C,D))"), "{closing}");
        let even = self::state(1);
        let level = closing_text(&even.trace, Lang::Zh);
        assert!(level.contains("正好 0"), "{level}");
    }

    #[test]
    fn every_tick_has_a_line_in_both_languages() {
        for index in 0..likelihood::EXAMPLES.len() {
            let state = state(index);
            for tick in 0..state.trace.timeline_len() {
                for lang in [Lang::Zh, Lang::En] {
                    let line = narrate(&state.trace, tick, lang);
                    assert!(!line.trim().is_empty(), "{index} tick {tick} in {lang:?}");
                }
            }
        }
    }

    #[test]
    fn the_statistics_count_the_sites_and_the_running_total() {
        let state = state(0);
        let rows = state.stats(state.trace.timeline_len() - 1, Lang::Zh);
        assert_eq!(rows.len(), 4);
        assert!(rows[0].contains("8/8"), "{}", rows[0]);
        assert!(rows[1].contains("((A,B),(C,D))"), "{}", rows[1]);
        assert!(rows[3].contains("-25.548"), "{}", rows[3]);
        // Nothing is claimed before the first site.
        let opening = state.stats(0, Lang::Zh);
        assert!(opening[2].ends_with('-'), "{}", opening[2]);
    }

    #[test]
    fn the_phases_walk_up_the_tree_then_report() {
        let state = state(0);
        assert_eq!(state.phase(0), Phase::Rise);
        assert_eq!(state.phase(1), Phase::Rise);
        assert_eq!(state.phase(state.timeline_len() - 1), Phase::Score);
    }

    #[test]
    fn the_tree_and_the_ledger_keep_to_their_columns() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let board = Board::compute(&frame, 8);
        // Heading first, then the legend, then the tree: the legend explains
        // the two numbers at the join, so it sits above the root, not below
        // the tips where it would land on the bill.
        assert!((board.title_line - frame.head).abs() < 1e-4);
        assert!(board.legend_line < board.title_line);
        assert!(board.root_line() < board.legend_line);
        assert!(board.root_y > board.join_y);
        assert!(board.join_y > board.tip_y);
        // The tip letters clear the bill, and the bill is the frame's own.
        assert!(board.tip_y - board.tip_line() > 12.0);
        assert!(board.tip_line() - board.bill_line > 12.0);
        assert!((board.bill_line - frame.foot.strip).abs() < 1e-4);
        assert!((board.closing_line - frame.foot.closing).abs() < 1e-4);
        // Four tips inside the stage, the ledger inside the rail.
        assert!(board.tip_x(0) > frame.main.min.x);
        assert!(board.tip_x(3) < frame.main.max.x);
        let rail = frame.rail.expect("a board has a rail");
        assert_eq!(board.panel_x, rail.min.x);
        let sum = textgfx::width("00000000", Face::Mono, board.text);
        assert!(
            board.column_x(5) + sum < rail.max.x,
            "the last column runs past the rail"
        );
        // Rows, then the total, both above the bottom of the rail.
        assert!(board.row_top - board.row_gap * 7.0 > board.sum_line);
        assert!(board.sum_line > rail.min.y);
    }
}
