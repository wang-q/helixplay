//! Haplotype phasing: which copy of the chromosome each allele belongs to.
//!
//! Every site here shows two alleles, and nothing on screen says which allele
//! came from which parent. Reads are the only evidence: a read across two sites
//! says whether they carry the same allele, and a chain of such statements ties
//! a run of sites into one phase block. Two blocks with no read across the gap
//! between them have no knowable order - that is the whole reason short reads
//! leave a genome in pieces.
//!
//! The screen therefore draws what the reads say, not what the truth is: the
//! two haplotype rows fill in left to right as blocks resolve, a conflicting
//! read turns red and stays out, and the block strips underneath show how far
//! each run of sites reaches.

use bevy::prelude::*;
use helixlang::Anchor;
use helixplay_core::phase::{self, Example, PhaseTrace};

use crate::cli::Options;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Loc, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Category, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// The site axis on the left, the block list it produces on the right. One
/// picture across the canvas, and no footer of its own.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Phase,
    name: Phrase::new("单倍型定相", "Haplotype phasing"),
    subtitle: Phrase::new("read 连起位点", "Reads tie sites together"),
    tagline: Phrase::new(
        "定相块能连多长，取决于 read 跨多远",
        "A block reaches as far as the reads do",
    ),
    template: PAGE,
    category: Category::Variation,
    aliases: &["phase", "phasing", "haplotype", "diploid", "whatshap"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// Row labels.
const FIRST_COPY: &str = "H0";
const SECOND_COPY: &str = "H1";
/// Heading over the block list.
const BLOCKS: Phrase = Phrase::new("定相块", "blocks");
/// Stats labels.
const SITES: Phrase = Phrase::new("位点", "sites");
const READS: Phrase = Phrase::new("read", "reads");
const BLOCK_COUNT: Phrase = Phrase::new("块", "blocks");
const CONFLICTS: Phrase = Phrase::new("冲突", "conflicts");
/// Word for the strip under the axes when nothing is joined yet.
const NOTHING_YET: Phrase = Phrase::new("还没连", "nothing joined");

const HANDOUT_1: Phrase = Phrase::new(
    "二倍体每个位点有两份碱基，一份来自父方、一份来自母方。测序只能读出这两份是什么，读不出哪两份在同一条染色体上——而「两个突变是在同一条，还是分在两条」常常正是要问的。",
    "A diploid site carries two bases, one from each parent. Sequencing reports what the two are, but not which copies share a chromosome — and whether two variants sit on the same copy or on different ones is often exactly the question.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "read 是唯一的线索：一条 read 跨过两个杂合位点，就说清了这两处碱基的相——落在同一条上叫同相，分在两条上叫反相。沿这些关系一路连下去，一串位点就成了一个定相块。",
    "The only clue is the read: one read spanning two heterozygous sites says how their bases are phased — same copy is in phase, different copies are in anti-phase. Chaining such relations ties a run of sites into one phased block.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "没有 read 跨越的位置，两个块之间的先后无法确定——短读只能拼出碎块。若一条 read 与其余 read 矛盾，图中会标出，而不强行合并。",
    "Where no read spans the gap, the order of two blocks is undetermined, and short reads yield only fragments. A read contradicting the others is marked rather than merged by force.",
);

/// A rectangle whose width or colour the replay changes.
#[derive(Component)]
pub enum Shape {
    /// Background of one allele cell on a haplotype row.
    Cell { site: usize, copy: u8 },
    /// The strip under the axes showing one block's reach.
    Band { block: usize },
    /// The line of one read, from its first site to its last.
    Wire { read: usize },
    /// One allele a read saw, drawn as a small square on its line.
    Dot { read: usize },
}

/// A piece of text the replay rewrites.
#[derive(Component)]
pub enum Part {
    /// The allele printed in one haplotype cell.
    Allele { site: usize, copy: u8 },
    /// The allele printed on one read's square.
    ReadBase { read: usize, site: usize },
    /// One row of the block list.
    Block { block: usize },
    /// The word shown before any read has joined anything.
    Empty,
}

/// Geometry of the two haplotype rows, the read lines and the block list.
#[derive(Clone, Copy)]
pub struct Board {
    /// Centre of the first site column.
    pub column_left: f32,
    /// Distance between site columns.
    pub column_gap: f32,
    /// Size of one allele cell.
    pub cell: Vec2,
    /// Centre of each haplotype row.
    pub hap_y: [f32; 2],
    /// Height of the thin axis under the rows.
    pub axis_y: f32,
    /// Baseline of the site names.
    pub name_line: f32,
    /// Baseline of the base positions.
    pub pos_line: f32,
    /// Height of the block strips.
    pub band_y: f32,
    /// Centre of the first read line.
    pub read_top: f32,
    /// Distance between read lines.
    pub read_gap: f32,
    /// Left edge of the row labels.
    pub label_x: f32,
    /// Left edge of the block list.
    pub list_x: f32,
    /// Baseline of the block list heading.
    pub list_head: f32,
    /// Distance between block list rows.
    pub list_gap: f32,
    /// Font size for residues.
    pub number: f32,
    /// Font size for labels and the list.
    pub text: f32,
    /// Font size for site names and positions.
    pub small: f32,
}

/// Width the block list is given on the right, from the canvas edge.
const LIST_W: f32 = 250.0;
/// Left edge of the row labels, from the canvas's left edge.
const LABEL_INSET: f32 = 96.0;
/// Gap between a row label and the first site column.
const FIRST_COLUMN: f32 = 74.0;

impl Board {
    /// Lays the site axis out across the canvas and the block list down its
    /// right edge.
    ///
    /// This screen writes nothing under its picture, so the rows take the whole
    /// canvas rather than stopping at the footer's first line — the seven read
    /// lines alone need more than the stage's height.
    pub fn compute(frame: &Frame, sites: usize, reads: usize) -> Self {
        let canvas = frame.main;
        let head = frame.head;

        let label_x = canvas.min.x + LABEL_INSET;
        let column_left = label_x + FIRST_COLUMN;
        let list_x = canvas.max.x - LIST_W;
        // The axis fills the room between the label column and the list: a site
        // is a dot on a genome, so the gap between two of them is drawing, not
        // decoration, and the reads below are read against it.
        let room = (list_x - 40.0 - (column_left - 36.0)).max(120.0);
        let column_gap = (room / (sites.max(2) - 1) as f32).clamp(90.0, 170.0);
        let cell = Vec2::new((column_gap * 0.5).clamp(64.0, 110.0), 34.0);

        let hap_y = [head, head - 48.0];
        let axis_y = head - 90.0;
        let name_line = axis_y - 30.0;
        let pos_line = name_line - 22.0;
        let band_y = pos_line - 30.0;
        let read_top = band_y - 46.0;
        // Seven reads fill the canvas; three spread out over it. A long read is
        // a line, not a chip, so spacing them apart keeps every one its own
        // statement — cramming them into the top third would not.
        let read_gap = if reads > 1 {
            ((read_top - (canvas.min.y + 60.0)) / (reads - 1) as f32).clamp(36.0, 150.0)
        } else {
            0.0
        };

        Self {
            column_left,
            column_gap,
            cell,
            hap_y,
            axis_y,
            name_line,
            pos_line,
            band_y,
            read_top,
            read_gap,
            label_x,
            list_x,
            list_head: read_top + 34.0,
            list_gap: 38.0,
            number: 17.0,
            text: 15.0,
            small: 12.0,
        }
    }

    /// Centre of one site column.
    pub fn column_x(&self, site: usize) -> f32 {
        self.column_left + site as f32 * self.column_gap
    }

    /// Centre of one read line.
    pub fn read_y(&self, read: usize) -> f32 {
        self.read_top - read as f32 * self.read_gap
    }

    /// Baseline of one read line, shared by its label and the bases it saw.
    pub fn read_line(&self, read: usize) -> f32 {
        textgfx::baseline_of_middle(self.read_y(read), Face::Mono, self.small * 1.1)
    }

    /// Baseline of one row of the block list.
    pub fn list_line(&self, row: usize) -> f32 {
        let middle = self.read_top - row as f32 * self.list_gap;
        textgfx::baseline_of_middle(middle, Face::Ui, self.text * 0.95)
    }

    /// Baseline of the block list heading.
    pub fn list_head_line(&self) -> f32 {
        textgfx::baseline_of_middle(self.list_head, Face::Ui, self.text * 0.85)
    }

    /// Baseline of the word printed in a haplotype cell.
    pub fn allele_line(&self, copy: usize) -> f32 {
        textgfx::baseline_of_middle(self.hap_y[copy], Face::Mono, self.number)
    }
}

/// Which example is on screen and what its reads say.
pub struct State {
    index: usize,
    trace: PhaseTrace,
    board: Board,
    window: Vec2,
    revision: u64,
}

impl State {
    /// Opens on the first example, no read taken in yet.
    pub fn new(_options: &Options) -> Self {
        let index = 0;
        let trace = phase::trace(phase::EXAMPLES[index]);
        let window = Vec2::new(1600.0, 900.0);
        let example = phase::EXAMPLES[index];
        let board = Board::compute(
            &Frame::of(window, PAGE),
            example.sites.len(),
            example.reads.len(),
        );
        Self {
            index,
            trace,
            board,
            window,
            revision: 0,
        }
    }

    /// Current example.
    fn example(&self) -> &'static Example {
        phase::EXAMPLES[self.index]
    }

    /// Rebuilds the run after the example changed.
    fn rebuild(&mut self) {
        self.trace = phase::trace(self.example());
        let example = self.example();
        self.board = Board::compute(
            &Frame::of(self.window, PAGE),
            example.sites.len(),
            example.reads.len(),
        );
        self.revision += 1;
    }

    /// How many reads have been taken in by `tick`.
    fn taken(&self, tick: usize) -> usize {
        tick.min(self.example().reads.len())
    }
}

/// The colour a copy is drawn in: cool for the first, warm for the second.
fn copy_color(copy: u8) -> Color {
    if copy == 0 {
        theme::ACCENT
    } else {
        theme::WARM
    }
}

/// The colour of one block's strip.
fn block_color(block: usize) -> Color {
    theme::CLUSTER_COLORS[block % theme::CLUSTER_COLORS.len()]
}

/// True once the replay has taken one read in.
fn joined(tick: usize, read: usize) -> bool {
    tick > read
}

/// The copy a read came from, once its block has an orientation.
fn copy_of(
    trace: &PhaseTrace,
    example: &Example,
    read: usize,
    tick: usize,
) -> Option<u8> {
    let entry = &example.reads[read];
    let allele = trace.step(tick).alleles[entry.from]?;
    Some(allele ^ entry.bits[0])
}

/// `v2–v3`, the span a read covers, as printed in the narration.
fn span_text(read: &phase::Read) -> String {
    format!("v{}–v{}", read.from, read.to)
}

/// The alleles a read saw, e.g. `GAA`.
fn seen_text(example: &Example, read: usize) -> String {
    let entry = &example.reads[read];
    entry
        .bits
        .iter()
        .enumerate()
        .map(|(offset, bit)| example.base(entry.from + offset, *bit))
        .collect()
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Phase
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn phase(&self, _tick: usize) -> Phase {
        Phase::Link
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let example = self.example();
        let step = self.trace.step(tick);
        vec![
            format!("{} {}", SITES.get(lang), example.sites.len()),
            format!(
                "{} {}/{}",
                READS.get(lang),
                self.taken(tick),
                example.reads.len()
            ),
            format!("{} {}", BLOCK_COUNT.get(lang), step.blocks),
            format!("{} {}", CONFLICTS.get(lang), step.conflicts),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let example = self.example();
        let trace = &self.trace;
        if tick == 0 {
            return example.question.to_owned();
        }
        let last = trace.timeline_len() - 1;
        if tick == last {
            return closing_line(trace, lang);
        }
        let read = trace.step(tick).read.expect("a middle tick has a read");
        let span = span_text(&example.reads[read]);
        let seen = seen_text(example, read);
        let step = trace.step(tick);
        let before = trace.step(tick - 1);
        let id = example.reads[read].id;
        let edge = &example.reads[read];
        // A read that stays inside one block can still push that block's edge
        // further along; only then is it worth a different line.
        let grew = (edge.from..=edge.to).any(|site| before.block[site].is_none());
        match lang {
            Lang::Zh => {
                if step.conflict {
                    format!(
                        "{id} 跨 {span}，读到 {seen}：与前面说反了——这条不并，记一次冲突。"
                    )
                } else if step.blocks > before.blocks {
                    format!("{id} 跨 {span}，读到 {seen}：连出一个新块。")
                } else if step.blocks < before.blocks {
                    format!("{id} 跨 {span}，读到 {seen}：把两块接成一块。")
                } else if grew {
                    format!(
                        "{id} 跨 {span}，读到 {seen}：接在已连的那一截后面，块又长了一点。"
                    )
                } else {
                    format!("{id} 跨 {span}，读到 {seen}：与已连好的一致，没有新东西。")
                }
            }
            Lang::En => {
                if step.conflict {
                    format!(
                        "{id} spans {span} and reads {seen}: the opposite of what an earlier read said - not joined, one conflict."
                    )
                } else if step.blocks > before.blocks {
                    format!(
                        "{id} spans {span} and reads {seen}: another block starts here."
                    )
                } else if step.blocks < before.blocks {
                    format!(
                        "{id} spans {span} and reads {seen}: it joins two blocks into one."
                    )
                } else if grew {
                    format!(
                        "{id} spans {span} and reads {seen}: it extends the block already there."
                    )
                } else {
                    format!(
                        "{id} spans {span} and reads {seen}: consistent with what was already joined, nothing new."
                    )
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
        phase::EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % phase::EXAMPLES.len();
        self.rebuild();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = phase::EXAMPLES.iter().position(|entry| entry.id == id) else {
            return false;
        };
        self.index = index;
        self.rebuild();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.window = ctx.window;
        let example = self.example();
        self.board = Board::compute(
            &Frame::of(self.window, PAGE),
            example.sites.len(),
            example.reads.len(),
        );
        draw(ctx, self);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// The closing line: how far the blocks reach, and whether a read disagreed.
fn closing_line(trace: &PhaseTrace, lang: Lang) -> String {
    let last = trace.timeline_len() - 1;
    let step = trace.step(last);
    let spans: Vec<String> = (0..step.blocks)
        .filter_map(|block| step.range(block))
        .map(|(from, to)| format!("v{from}–v{to}"))
        .collect();
    let separator = if lang == Lang::Zh { "，" } else { ", " };
    let list = spans.join(separator);
    match lang {
        Lang::Zh => {
            let mut line = if step.blocks == 1 {
                format!(
                    "连成 1 块：{}。每条 read 都接得上，整段可以一起定相。",
                    list
                )
            } else {
                format!(
                    "连成 {} 块：{}。块之间没有 read 跨过，先后无从知道——短读只能拼出碎块。",
                    step.blocks, list
                )
            };
            if step.conflicts > 0 {
                line.push_str(&format!(
                    " 另有 {} 条 read 与别人说反，没并进去。",
                    step.conflicts
                ));
            }
            line
        }
        Lang::En => {
            let mut line = if step.blocks == 1 {
                format!(
                    "one block: {list}. Every read reaches the next one, so the whole stretch phases together."
                )
            } else {
                format!(
                    "{} blocks: {list}. No read crosses the gaps, so their order is unknowable - short reads leave pieces.",
                    step.blocks
                )
            };
            if step.conflicts > 0 {
                let noun = if step.conflicts == 1 { "read" } else { "reads" };
                line.push_str(&format!(
                    " {} {noun} disagreed with the rest and stayed out.",
                    step.conflicts
                ));
            }
            line
        }
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Spawns the two haplotype rows, the axes, the read lines and the block list.
fn draw(ctx: &mut BuildCtx, state: &State) {
    let board = state.board;
    let example = state.example();
    let lang = ctx.lang;
    let sites = example.sites.len();

    // Haplotype row labels.
    for (copy, label) in [FIRST_COPY, SECOND_COPY].into_iter().enumerate() {
        Run::new(label, Face::Mono, board.text * 1.05, copy_color(copy as u8)).draw(
            ctx,
            Vec2::new(board.label_x, board.allele_line(copy)),
            Anchor::West,
            ViewMarker::Phase,
        );
    }

    // One cell per allele, with its base underneath the replay's control.
    for copy in 0..2u8 {
        for site in 0..sites {
            ctx.commands.spawn((
                Sprite {
                    color: theme::NEUTRAL,
                    custom_size: Some(board.cell),
                    ..default()
                },
                Transform::from_xyz(
                    board.column_x(site),
                    board.hap_y[copy as usize],
                    1.0,
                ),
                Shape::Cell { site, copy },
                ViewMarker::Phase,
            ));
            Run::new("?", Face::Mono, board.number, theme::TEXT_DIM).draw(
                ctx,
                Vec2::new(board.column_x(site), board.allele_line(copy as usize)),
                Anchor::Center,
                (Part::Allele { site, copy }, ViewMarker::Phase),
            );
        }
    }

    // The thin axis every site hangs from, with its name and position.
    let left = board.column_x(0) - board.column_gap * 0.42;
    let right = board.column_x(sites - 1) + board.column_gap * 0.42;
    ctx.commands.spawn((
        Sprite {
            color: theme::TEXT_DIM.with_alpha(0.35),
            custom_size: Some(Vec2::new(right - left, 1.5)),
            ..default()
        },
        Transform::from_xyz((left + right) * 0.5, board.axis_y, 0.5),
        ViewMarker::Phase,
    ));
    for site in 0..sites {
        let x = board.column_x(site);
        Run::new(
            &format!("v{site}"),
            Face::Mono,
            board.small,
            theme::TEXT_SECONDARY,
        )
        .draw(
            ctx,
            Vec2::new(x, board.name_line),
            Anchor::Center,
            ViewMarker::Phase,
        );
        Run::new(
            &example.sites[site].pos.to_string(),
            Face::Mono,
            board.small * 0.9,
            theme::TEXT_DIM,
        )
        .draw(
            ctx,
            Vec2::new(x, board.pos_line),
            Anchor::Center,
            ViewMarker::Phase,
        );
    }

    // Block strips: one per site at most, hidden until a block exists.
    for block in 0..sites {
        ctx.commands.spawn((
            Sprite {
                color: Color::NONE,
                custom_size: Some(Vec2::ZERO),
                ..default()
            },
            Transform::from_xyz(0.0, board.band_y, 0.5),
            Shape::Band { block },
            ViewMarker::Phase,
        ));
    }

    // One line per read: a label, a wire, and a square at every site it saw.
    for (read, entry) in example.reads.iter().enumerate() {
        let y = board.read_y(read);
        let line = board.read_line(read);
        Run::new(
            entry.id,
            Face::Mono,
            board.small * 1.05,
            theme::TEXT_SECONDARY,
        )
        .draw(
            ctx,
            Vec2::new(board.label_x, line),
            Anchor::West,
            ViewMarker::Phase,
        );
        let from = board.column_x(entry.from);
        let to = board.column_x(entry.to);
        ctx.commands.spawn((
            Sprite {
                color: theme::TEXT_DIM.with_alpha(0.18),
                custom_size: Some(Vec2::new(to - from, 2.0)),
                ..default()
            },
            Transform::from_xyz((from + to) * 0.5, y, 1.0),
            Shape::Wire { read },
            ViewMarker::Phase,
        ));
        for site in entry.from..=entry.to {
            ctx.commands.spawn((
                Sprite {
                    color: theme::NEUTRAL,
                    custom_size: Some(Vec2::new(26.0, 26.0)),
                    ..default()
                },
                Transform::from_xyz(board.column_x(site), y, 2.0),
                Shape::Dot { read },
                ViewMarker::Phase,
            ));
            Run::new("", Face::Mono, board.small * 1.1, theme::TEXT_DIM).draw(
                ctx,
                Vec2::new(board.column_x(site), line),
                Anchor::Center,
                (Part::ReadBase { read, site }, ViewMarker::Phase),
            );
        }
    }

    // Block list, down the right edge.
    Run::new(
        BLOCKS.get(lang),
        Face::Ui,
        board.text * 0.85,
        theme::TEXT_DIM,
    )
    .draw(
        ctx,
        Vec2::new(board.list_x, board.list_head_line()),
        Anchor::West,
        ViewMarker::Phase,
    );
    for block in 0..sites {
        Run::new("", Face::Ui, board.text * 0.95, theme::TEXT_SECONDARY).draw(
            ctx,
            Vec2::new(board.list_x, board.list_line(block)),
            Anchor::West,
            (Part::Block { block }, ViewMarker::Phase),
        );
    }
    Run::new(
        NOTHING_YET.get(lang),
        Face::Ui,
        board.text * 0.9,
        theme::TEXT_DIM,
    )
    .draw(
        ctx,
        Vec2::new(board.list_x, board.list_line(0)),
        Anchor::West,
        (Part::Empty, ViewMarker::Phase),
    );
}

/// Repaints the cells, the read lines and the block list for this tick.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<Loc>,
    mut shapes: Query<(&Shape, &mut Sprite, &mut Transform)>,
    mut parts: Query<
        (&Part, &mut Text2d, &mut TextColor, &mut Transform),
        Without<Shape>,
    >,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let board = state.board;
    let tick = playback.tick();
    let trace = &state.trace;
    let example = state.example();
    let lang = loc.lang;
    let step = trace.step(tick);

    for (shape, mut sprite, mut transform) in &mut shapes {
        match *shape {
            Shape::Cell { site, copy } => {
                sprite.color = if step.alleles[site].is_some() {
                    copy_color(copy).with_alpha(0.30)
                } else {
                    theme::NEUTRAL
                };
            }
            Shape::Band { block } => {
                let span = if block < step.blocks {
                    step.range(block)
                } else {
                    None
                };
                match span {
                    Some((from, to)) => {
                        let left = board.column_x(from) - board.column_gap * 0.34;
                        let right = board.column_x(to) + board.column_gap * 0.34;
                        sprite.color = block_color(block).with_alpha(0.72);
                        sprite.custom_size = Some(Vec2::new(right - left, 12.0));
                        transform.translation.x = (left + right) * 0.5;
                    }
                    None => {
                        sprite.color = Color::NONE;
                        sprite.custom_size = Some(Vec2::ZERO);
                    }
                }
            }
            Shape::Wire { read } => {
                let entry = &example.reads[read];
                sprite.color = if !joined(tick, read) {
                    theme::TEXT_DIM.with_alpha(0.12)
                } else if trace.step(read + 1).conflict {
                    theme::MISS.with_alpha(0.85)
                } else {
                    match copy_of(trace, example, read, tick) {
                        Some(copy) => copy_color(copy).with_alpha(0.75),
                        None => theme::TEXT_DIM,
                    }
                };
                let from = board.column_x(entry.from);
                let to = board.column_x(entry.to);
                sprite.custom_size = Some(Vec2::new(to - from, 2.0));
                transform.translation.x = (from + to) * 0.5;
            }
            Shape::Dot { read } => {
                sprite.color = if !joined(tick, read) {
                    theme::NEUTRAL.with_alpha(0.35)
                } else if trace.step(read + 1).conflict {
                    theme::MISS
                } else {
                    match copy_of(trace, example, read, tick) {
                        Some(copy) => copy_color(copy),
                        None => theme::NEUTRAL,
                    }
                };
            }
        }
    }

    for (part, mut text, mut color, mut transform) in &mut parts {
        match *part {
            Part::Allele { site, copy } => {
                let wanted = match step.alleles[site] {
                    Some(allele) if allele == copy => {
                        example.sites[site].first.to_string()
                    }
                    Some(_) => example.sites[site].second.to_string(),
                    None => "?".to_owned(),
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = if step.alleles[site].is_some() {
                    theme::BG
                } else {
                    theme::TEXT_DIM
                };
                // The cell starts as `?` and every allele is one character, so
                // the run does not move — but it is centred, and the rule is
                // that a centred run is put back once it is written.
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(board.column_x(site), board.allele_line(copy as usize)),
                    Anchor::Center,
                    board.number,
                );
            }
            Part::ReadBase { read, site } => {
                let entry = &example.reads[read];
                let offset = site - entry.from;
                let base = example.base(site, entry.bits[offset]).to_string();
                if text.0 != base {
                    text.0 = base;
                }
                color.0 = if !joined(tick, read) {
                    theme::TEXT_DIM.with_alpha(0.35)
                } else {
                    theme::BG
                };
                // This one does start empty: an unwritten run measures zero
                // wide, so a centred one would sit half a letter to the right.
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(board.column_x(site), board.read_line(read)),
                    Anchor::Center,
                    board.small * 1.1,
                );
            }
            Part::Block { block } => {
                let wanted = if block < step.blocks {
                    match step.range(block) {
                        Some((from, to)) => {
                            let count = step.width(block);
                            match lang {
                                Lang::Zh => format!(
                                    "块 {}  v{from}–v{to}  {count} 个位点",
                                    block + 1
                                ),
                                Lang::En => {
                                    format!(
                                        "block {}  v{from}–v{to}  {count} sites",
                                        block + 1
                                    )
                                }
                            }
                        }
                        None => String::new(),
                    }
                } else {
                    String::new()
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = block_color(block);
            }
            Part::Empty => {
                let wanted = if tick == 0 {
                    NOTHING_YET.get(lang).to_owned()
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Demo;

    fn demo() -> Demo {
        Demo::new(&Options {
            scene: Some("phase".to_owned()),
            ..Default::default()
        })
    }

    fn frame() -> Frame {
        Frame::of(Vec2::new(1600.0, 900.0), PAGE)
    }

    fn board(example: &Example) -> Board {
        Board::compute(&frame(), example.sites.len(), example.reads.len())
    }

    #[test]
    fn the_axis_stops_before_the_block_list() {
        for example in phase::EXAMPLES {
            let board = board(example);
            let sites = example.sites.len();
            let last = board.column_x(sites - 1) + board.cell.x * 0.5;
            assert!(last < board.list_x - 20.0, "{}: {last}", example.id);
            // And the axis starts inside the canvas, clear of its labels.
            assert!(board.column_x(0) - board.cell.x * 0.5 > board.label_x);
        }
    }

    #[test]
    fn every_row_hangs_inside_the_canvas() {
        let canvas = frame().main;
        for example in phase::EXAMPLES {
            let board = board(example);
            // The haplotype cells, the axis and the strips are a fixed block at
            // the top: they must all sit under the frame's heading.
            assert!(board.hap_y[0] + board.cell.y * 0.5 < frame().head + 20.0);
            assert!(board.band_y > board.read_top);
            assert!(board.band_y < canvas.max.y);
            // The read lines and the list run down to the canvas's bottom edge.
            let last = example.reads.len() - 1;
            assert!(
                board.read_y(last) - 13.0 > canvas.min.y,
                "{}: {}",
                example.id,
                board.read_y(last)
            );
            let rows = example.sites.len();
            assert!(
                board.list_line(rows - 1) > canvas.min.y,
                "{}: {}",
                example.id,
                board.list_line(rows - 1)
            );
        }
    }

    #[test]
    fn the_screen_opens_with_sites_and_no_reads() {
        let demo = demo();
        assert_eq!(demo.stats(0, Lang::Zh)[0], "位点 7");
        assert_eq!(demo.stats(0, Lang::Zh)[1], "read 0/7");
        assert_eq!(demo.stats(0, Lang::Zh)[2], "块 0");
        assert!(demo.narration(0, Lang::Zh).contains('？'));
        assert_eq!(demo.knobs(Lang::Zh).len(), 0, "no knobs on this screen");
    }

    #[test]
    fn the_first_read_starts_a_block() {
        let demo = demo();
        let line = demo.narration(1, Lang::Zh);
        assert!(line.contains("R1"), "{line}");
        assert!(line.contains("v0–v1"), "{line}");
        assert!(line.contains("AA"), "{line}");
        assert!(line.contains("新块"), "{line}");
        assert_eq!(demo.stats(1, Lang::Zh)[2], "块 1");
    }

    #[test]
    fn a_read_that_disagrees_is_reported() {
        let demo = demo();
        let line = demo.narration(7, Lang::Zh);
        assert!(line.contains("R7"), "{line}");
        assert!(line.contains("说反"), "{line}");
        assert_eq!(demo.stats(7, Lang::Zh)[3], "冲突 1");
    }

    #[test]
    fn a_read_that_only_extends_the_block_says_so() {
        let demo = demo();
        let line = demo.narration(4, Lang::Zh);
        assert!(line.contains("R4"), "{line}");
        assert!(line.contains("长了一点"), "{line}");
        let line = demo.narration(6, Lang::Zh);
        assert!(line.contains("R6"), "{line}");
        assert!(line.contains("没有新东西"), "{line}");
    }

    #[test]
    fn the_closing_line_names_both_blocks() {
        let demo = demo();
        let line = demo.narration(8, Lang::Zh);
        assert!(line.contains("连成 2 块"), "{line}");
        let english = demo.narration(8, Lang::En);
        assert!(english.contains("1 read disagreed"), "{english}");
        assert!(line.contains("v0–v4"), "{line}");
        assert!(line.contains("v5–v6"), "{line}");
    }

    #[test]
    fn a_long_read_run_is_one_block() {
        let demo = Demo::new(&Options {
            scene: Some("phase".to_owned()),
            example: Some("phase-long-read".to_owned()),
            ..Default::default()
        });
        assert_eq!(demo.timeline_len(), 5);
        let line = demo.narration(4, Lang::Zh);
        assert!(line.contains("连成 1 块"), "{line}");
        assert!(line.contains("v0–v5"), "{line}");
    }

    #[test]
    fn every_tick_has_something_to_say() {
        let demo = demo();
        for tick in 0..demo.timeline_len() {
            let line = demo.narration(tick, Lang::Zh);
            assert!(!line.is_empty(), "tick {tick}");
            assert!(!demo.narration(tick, Lang::En).is_empty(), "tick {tick}");
        }
    }
}
