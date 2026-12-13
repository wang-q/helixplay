//! Wavefront alignment: the edit graph walked by edit count.
//!
//! The edit screen fills the table row by row; this one fills it by diagonal,
//! one wave per edit. Wave `d` holds every diagonal that can be reached with
//! `d` edits, and each diagonal keeps only its furthest point - the head. A
//! match costs nothing, so a head slides along its diagonal until the next
//! difference; that slide is the short 45-degree stroke.

use bevy::prelude::*;

use helixlang::Anchor;
use helixplay_core::wave::{EXAMPLES, Move, Stage, Trace};

use crate::cli::Options;
use crate::layout::{Frame, Slot, Template};
use crate::loc::{Lang, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// An edit graph and the column that reads it, as one block on the stage.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Wave,
    name: Phrase::new("波前", "Wavefront"),
    subtitle: Phrase::new("按编辑次数走 · 不比填到第几行", "By edit count, not rows"),
    tagline: Phrase::new(
        "同一张表，只碰付得起的那几格",
        "The same table, only the cells you can afford",
    ),
    template: PAGE,
    category: crate::scene::Category::Pairwise,
    aliases: &["wave", "wavefront", "wfa", "myers", "editgraph"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3, HANDOUT_4],
};

const HANDOUT_1: Phrase = Phrase::new(
    "两个各含三十亿碱基的基因组，差别只占很小一部分；可比对表是长乘宽，10^18 格，逐格填内存先耗尽。真正走得通的路，只占表中很窄的一条。",
    "Two genomes of three billion bases each differ in only a small part, yet the table is length times width, 10^18 cells; filling it cell by cell runs out of memory first. The path that works is only a narrow strip of that table.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "退一步按行填写：第 i 行只依赖第 i-1 行，内存能省到两行，可要填的格数仍是长乘宽。",
    "Backing off to row by row saves memory — row i needs only row i-1 — but the number of cells filled is still length times width.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "波前法换一条轴：不按填到第几行，而按已付几次编辑推进。差 d 个编辑，路径最多离开主对角线 d 格，第 d 波只碰 −d 到 +d 那几条对角线；每条只留走得最远的一点，匹配段直接滑过。",
    "The wavefront changes axis: it advances by edits already paid, not by row filled. With d edits apart, an optimal path strays at most d cells from the diagonal, so wave d touches only the diagonals between −d and +d, one furthest point each; matches cost nothing and are slid along.",
);
const HANDOUT_4: Phrase = Phrase::new(
    "两条序列相差 5 个编辑时，这里只访问 36 格，而表中已有 306 格；相差 100 个编辑时，访问格数与表的大小相比可以忽略。",
    "With five edits between the sequences this screen touches 36 cells out of 306; with a hundred edits, the number touched is negligible against the size of the table.",
);

const OPENING: Phrase = Phrase::new(
    "同一张表，换一种填法：要付几次编辑，格数能少多少？",
    "Same table, another fill order: fewer cells, how many edits?",
);
const ASK: Phrase = Phrase::new("这一波付了几次编辑？", "how many edits so far?");
const WAVES: Phrase = Phrase::new("波次", "wave");
const DIAGONALS: Phrase = Phrase::new("条对角线", "diagonals");
const SEEN: Phrase = Phrase::new("已看", "seen");
const POINTS: Phrase = Phrase::new("格", "cells");
const FAR: Phrase = Phrase::new("最远", "furthest");
const DISTANCE: Phrase = Phrase::new("编辑距离", "distance");
const STRANDS: Phrase = Phrase::new("两条序列", "strands");
const QUERY_AXIS: Phrase = Phrase::new("query", "query");
const TARGET_AXIS: Phrase = Phrase::new("target", "target");
const WATCH: Phrase = Phrase::new(
    "亮格 = 这一波，暗格 = 走过，越早越暗",
    "bright = this wave, dim = earlier, dimmer = older",
);
const SOURCES: Phrase = Phrase::new(
    "三个来源：换一格、删一格、插一格",
    "three sources: swap, delete, insert",
);
const ANSWER: Phrase = Phrase::new("看到底了", "the walk is over");
const LEGEND: Phrase = Phrase::new(
    "绿 = 匹配段，橙 = 一次编辑",
    "green = matches, amber = one edit",
);
const WHOLE: Phrase = Phrase::new(
    "整条路径只穿过这张表的一小条",
    "the whole path crosses one thin band",
);
const DASH_MARK: &str = "—";

/// Cap on how wide one cell may grow.
const CELL_MAX: f32 = 36.0;
/// Smallest cell that still reads at a narrow window.
const CELL_MIN: f32 = 15.0;
/// Room to the left of the grid for the target letters.
const LABEL_PAD: f32 = 42.0;
/// Room under the grid for the query letters.
const AXIS_PAD: f32 = 34.0;
/// Room over the grid for the target axis name.
const TARGET_PAD: f32 = 30.0;
/// Gap between the grid and the right-hand column.
const COLUMN_GAP: f32 = 56.0;
/// Width the right-hand column is given when the block is centred.
const COLUMN_WIDTH: f32 = 250.0;
/// Vertical positions inside the right-hand column, from its heading down.
const ROW: [f32; 4] = [70.0, 28.0, -8.0, -44.0];
/// Gap between the last number and the first line of prose.
const NOTE_GAP: f32 = 46.0;
/// Step between the two lines of prose.
const NOTE_STEP: f32 = 26.0;
/// How far the column's own centre sits above the grid's, so the six lines
/// straddle the middle of the picture instead of hanging off its top.
const COLUMN_LIFT: f32 = 23.0;
/// Size of the heading and of the three lines of numbers.
const ROW_SIZE: f32 = 15.0;
/// Size of the last number and of the two lines of prose.
const NOTE_SIZE: f32 = 13.0;
/// Size of a base and of an axis name.
const LABEL_SIZE: f32 = 12.0;

/// Where the grid, its labels and the column sit for one window size.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    origin: Vec2,
    cell: f32,
    column: f32,
    column_y: f32,
}

impl Default for Layout {
    fn default() -> Self {
        Self::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE), 12, 10)
    }
}

impl Layout {
    /// Centres the grid plus the column inside the canvas.
    ///
    /// The grid is one picture with a column beside it, so the two are measured
    /// and centred as one block (a table and its ledger are a single object on
    /// the slide, not two things pinned to opposite edges).
    pub fn compute(frame: &Frame, columns: u32, rows: u32) -> Self {
        // No footer of its own: the readings are in the column, so the picture
        // may use the whole canvas rather than stopping above an empty strip.
        let stage = frame.main;
        let cell = ((stage.height() - AXIS_PAD - TARGET_PAD - 16.0)
            / rows.max(1) as f32)
            .min(
                (stage.width() - LABEL_PAD - COLUMN_GAP - COLUMN_WIDTH)
                    / columns.max(1) as f32,
            )
            .clamp(CELL_MIN, CELL_MAX);
        let width = columns as f32 * cell;
        let block = width + LABEL_PAD + COLUMN_GAP + COLUMN_WIDTH;
        let left = stage.center().x - block * 0.5 + LABEL_PAD;
        let origin = Vec2::new(left, stage.min.y + AXIS_PAD);
        Self {
            origin,
            cell,
            column: origin.x + width + COLUMN_GAP,
            column_y: origin.y + rows as f32 * cell * 0.5 + COLUMN_LIFT,
        }
    }

    /// Screen position of grid node `(q, t)`; the origin is the bottom left.
    pub fn at(&self, q: u32, t: u32) -> Vec2 {
        self.origin + Vec2::new(q as f32 * self.cell, t as f32 * self.cell)
    }

    /// Where a query letter hangs, just under its column.
    pub fn query_letter(&self, q: u32) -> Vec2 {
        self.at(q, 0) + Vec2::new(0.0, -15.0)
    }

    /// Where a target letter sits, just left of its row.
    pub fn target_letter(&self, t: u32) -> Vec2 {
        self.at(0, t) + Vec2::new(-15.0, 0.0)
    }

    /// Right end of the query axis, past the last base.
    pub fn query_name(&self, columns: u32) -> Vec2 {
        self.at(columns, 0) + Vec2::new(14.0, -30.0)
    }

    /// Top end of the target axis, above the last base.
    pub fn target_name(&self, rows: u32) -> Vec2 {
        self.at(0, rows) + Vec2::new(-30.0, 18.0)
    }

    /// Left edge and middle of line `slot` of the column, from the top.
    pub fn column_line(&self, slot: usize) -> Vec2 {
        let y = if slot < 4 {
            self.column_y + ROW[slot]
        } else {
            self.column_y + ROW[3] - NOTE_GAP - (slot - 4) as f32 * NOTE_STEP
        };
        Vec2::new(self.column, y)
    }

    /// Font size of line `slot` of the column.
    pub fn column_size(slot: usize) -> f32 {
        if slot >= 3 { NOTE_SIZE } else { ROW_SIZE }
    }
}

/// One cell a wave has reached: the head's furthest point, drawn as a tile.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    /// Wave the head belongs to.
    pub wave: usize,
    /// Index inside that wave, in diagonal order.
    pub index: usize,
}

/// One run of the optimal path, drawn only on the last tick.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PathMark(pub usize);

/// A text node the scene rewrites as the replay moves.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// Heading of the right-hand column.
    Heading,
    /// One line of numbers: 0 diagonals, 1 furthest head, 2 new points.
    Row(usize),
    /// One line of prose, top to bottom.
    Note(usize),
    /// Query axis name.
    QueryAxis,
    /// Target axis name.
    TargetAxis,
}

/// The open example, at whatever tick the transport is on.
pub struct State {
    trace: Trace,
    layout: Layout,
    revision: u64,
}

impl State {
    /// Opens the example asked for, else the first one.
    pub fn new(options: &Options) -> Self {
        let example = options
            .example
            .as_deref()
            .and_then(|id| EXAMPLES.iter().find(|entry| entry.id == id))
            .unwrap_or(&EXAMPLES[0]);
        Self {
            trace: example.trace(),
            layout: Layout::default(),
            revision: 0,
        }
    }

    /// Clamps a tick to the trace.
    fn clamp(&self, tick: usize) -> usize {
        tick.min(self.trace.timeline_len() - 1)
    }

    /// Number of columns in the grid: one per query base.
    fn columns(&self) -> u32 {
        self.trace.query().len() as u32
    }

    /// Number of rows in the grid: one per target base.
    fn rows(&self) -> u32 {
        self.trace.target().len() as u32
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Wave
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn phase(&self, tick: usize) -> Phase {
        match self.trace.stage_at(self.clamp(tick)) {
            Stage::Verdict => Phase::Trace,
            Stage::Wave(_) => Phase::Wave,
        }
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let tick = self.clamp(tick);
        let d = self.trace.wave_at(tick);
        let last = self.trace.distance();
        let distance = if self.trace.is_final(tick) {
            last.to_string()
        } else {
            DASH_MARK.to_owned()
        };
        vec![
            format!("{} {} × {}", STRANDS.get(lang), self.columns(), self.rows()),
            format!("{} {distance}", DISTANCE.get(lang)),
            format!("{} {d} / {last}", WAVES.get(lang)),
            format!(
                "{} {} {}",
                SEEN.get(lang),
                self.trace.points_at(tick),
                POINTS.get(lang)
            ),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let trace = &self.trace;
        let tick = self.clamp(tick);
        match trace.stage_at(tick) {
            Stage::Wave(0) => format!("{} {}", OPENING.get(lang), ASK.get(lang)),
            Stage::Wave(d) => {
                let wave = &trace.waves()[d];
                let far = wave
                    .heads
                    .iter()
                    .max_by_key(|head| head.x + head.y)
                    .expect("a wave always has a head");
                match lang {
                    Lang::Zh => format!(
                        "第 {d} 波 · {} {} · {} q{} t{}",
                        wave.heads.len(),
                        DIAGONALS.get(lang),
                        FAR.get(lang),
                        far.x,
                        far.y
                    ),
                    Lang::En => format!(
                        "wave {d} · {} {} · {} q{} t{}",
                        wave.heads.len(),
                        DIAGONALS.get(lang),
                        FAR.get(lang),
                        far.x,
                        far.y
                    ),
                }
            }
            Stage::Verdict => match lang {
                Lang::Zh => format!(
                    "{} = {} · 只碰 {} {}，表有 {} 格",
                    DISTANCE.get(lang),
                    trace.distance(),
                    trace.points(trace.distance()),
                    POINTS.get(lang),
                    trace.cells()
                ),
                Lang::En => format!(
                    "{} = {} · {} {} touched, {} cells in the table",
                    DISTANCE.get(lang),
                    trace.distance(),
                    trace.points(trace.distance()),
                    POINTS.get(lang),
                    trace.cells()
                ),
            },
        }
    }

    fn example_name(&self, lang: Lang) -> String {
        match lang {
            Lang::Zh => EXAMPLES[0].zh.to_owned(),
            Lang::En => EXAMPLES[0].en.to_owned(),
        }
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    fn next_example(&mut self) {}

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.layout =
            Layout::compute(&Frame::of(ctx.window, PAGE), self.columns(), self.rows());
        render(ctx, self.layout, &self.trace);
        self.revision += 1;
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Spawns the grid, the heads, the path and the column.
fn render(ctx: &mut BuildCtx, layout: Layout, trace: &Trace) {
    let lang = ctx.lang;
    let (columns, rows) = (trace.query().len() as u32, trace.target().len() as u32);

    // Cells of the edit graph, barely visible: the heads are the subject.
    let faint = theme::mix(theme::BG, theme::TEXT_DIM, 0.10);
    for q in 0..=columns {
        let (from, to) = (layout.at(q, 0), layout.at(q, rows));
        spawn_bar(ctx, from, to, 1.0, faint, -3.0);
    }
    for t in 0..=rows {
        let (from, to) = (layout.at(0, t), layout.at(columns, t));
        spawn_bar(ctx, from, to, 1.0, faint, -3.0);
    }

    // The two axes.
    for (from, to) in [
        (layout.at(0, 0), layout.at(columns, 0)),
        (layout.at(0, 0), layout.at(0, rows)),
    ] {
        spawn_bar(ctx, from, to, 1.4, theme::TEXT_DIM, -2.0);
    }

    // The strands themselves, one letter per cell, coloured by base.
    for (index, base) in trace.query().iter().enumerate() {
        spawn_base(ctx, *base, layout.query_letter(index as u32));
    }
    for (index, base) in trace.target().iter().enumerate() {
        spawn_base(ctx, *base, layout.target_letter(index as u32));
    }

    // The two axis names: the query one starts at the end of its axis, the
    // target one stands over the top of its own.
    for (at, phrase, anchor, part) in [
        (
            layout.query_name(columns),
            QUERY_AXIS,
            Anchor::West,
            Part::QueryAxis,
        ),
        (
            layout.target_name(rows),
            TARGET_AXIS,
            Anchor::Center,
            Part::TargetAxis,
        ),
    ] {
        Run::new(phrase.get(lang), Face::Mono, LABEL_SIZE, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(
                at.x,
                textgfx::baseline_of_middle(at.y, Face::Mono, LABEL_SIZE),
            ),
            anchor,
            (part, ViewMarker::Wave),
        );
    }

    // One tile per head, sitting in its cell of the table. The sync pass
    // colours them by wave, so the screen shows exactly which cells the walk
    // has touched - a thin band of a much larger table.
    let tile = (layout.cell - 3.0).max(6.0);
    for (d, wave) in trace.waves().iter().enumerate() {
        for (index, head) in wave.heads.iter().enumerate() {
            let centre = layout.at(head.x, head.y) - Vec2::splat(layout.cell * 0.5);
            ctx.commands.spawn((
                Sprite::from_color(Color::NONE, Vec2::splat(tile)),
                Transform::from_xyz(centre.x, centre.y, 0.4),
                Cell { wave: d, index },
                ViewMarker::Wave,
            ));
        }
    }

    // The optimal path, drawn only on the last tick.
    for (index, segment) in trace.path().iter().enumerate() {
        let from = layout.at(segment.from.0, segment.from.1);
        let to = layout.at(segment.to.0, segment.to.1);
        let thick = if segment.kind == Move::Snake {
            3.4
        } else {
            4.6
        };
        let (sprite, transform) = bar_bundle(from, to, thick, Color::NONE, 1.8);
        ctx.commands
            .spawn((sprite, transform, PathMark(index), ViewMarker::Wave));
    }

    // The right-hand column: heading, three lines of numbers, two of prose.
    for (slot, part) in [
        (0usize, Part::Heading),
        (1, Part::Row(0)),
        (2, Part::Row(1)),
        (3, Part::Row(2)),
        (4, Part::Note(0)),
        (5, Part::Note(1)),
    ] {
        let at = layout.column_line(slot);
        let size = Layout::column_size(slot);
        Run::new(
            "",
            Face::Ui,
            size,
            if slot > 3 {
                theme::TEXT_DIM
            } else {
                theme::TEXT_SECONDARY
            },
        )
        .draw(
            ctx,
            Vec2::new(at.x, textgfx::baseline_of_middle(at.y, Face::Ui, size)),
            Anchor::West,
            (part, ViewMarker::Wave),
        );
    }
}

/// Builds the bundle for one straight run between two grid nodes.
fn bar_bundle(
    from: Vec2,
    to: Vec2,
    thick: f32,
    colour: Color,
    z: f32,
) -> (Sprite, Transform) {
    let delta = to - from;
    let length = delta.length().max(0.1);
    (
        Sprite::from_color(colour, Vec2::new(length, thick)),
        Transform::from_xyz((from.x + to.x) * 0.5, (from.y + to.y) * 0.5, z)
            .with_rotation(Quat::from_rotation_z(delta.y.atan2(delta.x))),
    )
}

/// Spawns one straight run and tags it when asked.
fn spawn_bar(
    ctx: &mut BuildCtx,
    from: Vec2,
    to: Vec2,
    thick: f32,
    colour: Color,
    z: f32,
) {
    let (sprite, transform) = bar_bundle(from, to, thick, colour, z);
    ctx.commands.spawn((sprite, transform, ViewMarker::Wave));
}

/// Spawns one base of a strand, in the colour the wheel gives it.
fn spawn_base(ctx: &mut BuildCtx, base: u8, at: Vec2) {
    let letter = (base as char).to_string();
    Run::new(&letter, Face::Mono, LABEL_SIZE, base_colour(base)).draw(
        ctx,
        Vec2::new(
            at.x,
            textgfx::baseline_of_middle(at.y, Face::Mono, LABEL_SIZE),
        ),
        Anchor::Center,
        ViewMarker::Wave,
    );
}

/// Opacity of a wave that the walk has already left, `age` waves back.
///
/// The trail fades with distance instead of sitting at one alpha: a flat tint
/// turns every touched cell into a single slab, and the slab no longer says
/// which way the band is growing. WFA's own figure colours cells by score for
/// the same reason — the gradient is the direction.
fn trail_alpha(age: usize) -> f32 {
    // 0.30 at the leading edge, about 0.09 five waves back: enough to keep the
    // trail visible, dim enough that the current wave still owns the eye.
    0.30 * 0.74_f32.powi(age as i32) + 0.03
}

/// Colour of one base, matching the wheel and the dot screens.
fn base_colour(base: u8) -> Color {
    match base {
        b'T' | b'U' => theme::BASE_COLORS[0],
        b'C' => theme::BASE_COLORS[1],
        b'A' => theme::BASE_COLORS[2],
        _ => theme::BASE_COLORS[3],
    }
}

/// Repaints the heads, the path and the column for the current tick.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<crate::loc::Loc>,
    mut cells: Query<(&Cell, &mut Sprite), Without<PathMark>>,
    mut marks: Query<(&PathMark, &mut Sprite), Without<Cell>>,
    mut parts: Query<
        (&Part, &mut Text2d, &mut TextColor, &mut Transform),
        Without<Cell>,
    >,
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

    let stage = state.trace.stage_at(tick);
    let shown = match stage {
        Stage::Wave(d) => d,
        Stage::Verdict => usize::MAX,
    };
    let final_tick = state.trace.is_final(tick);

    for (cell, mut sprite) in &mut cells {
        let current = !final_tick && cell.wave == shown;
        sprite.color = if final_tick {
            theme::ACCENT.with_alpha(0.12)
        } else if current {
            theme::WARM.with_alpha(0.72)
        } else if cell.wave < shown {
            theme::ACCENT.with_alpha(trail_alpha(shown - cell.wave))
        } else {
            Color::NONE
        };
    }

    for (mark, mut sprite) in &mut marks {
        sprite.color = if final_tick {
            match state.trace.path().get(mark.0).map(|s| s.kind) {
                Some(Move::Snake) => theme::MATCH,
                Some(_) => theme::WARM,
                None => Color::NONE,
            }
        } else {
            Color::NONE
        };
    }

    let rows = numbers(state, tick, loc.lang);
    let notes = prose(loc.lang, final_tick);

    for (part, mut text, mut color, mut transform) in &mut parts {
        match part {
            Part::Heading => {
                let line = match stage {
                    Stage::Wave(0) => OPENING.get(loc.lang).to_owned(),
                    Stage::Wave(d) => format!("{} {d}", WAVES.get(loc.lang)),
                    Stage::Verdict => ANSWER.get(loc.lang).to_owned(),
                };
                set_text(&mut text, line);
                *color = TextColor(theme::TEXT_SECONDARY);
            }
            Part::Row(index) => match rows.get(*index) {
                Some((line, tone)) => {
                    set_text(&mut text, line.clone());
                    *color = TextColor(*tone);
                }
                None => set_text(&mut text, String::new()),
            },
            Part::Note(index) => match notes.get(*index) {
                Some(line) => {
                    set_text(&mut text, line.clone());
                    *color = TextColor(theme::TEXT_DIM);
                }
                None => set_text(&mut text, String::new()),
            },
            Part::QueryAxis | Part::TargetAxis => {
                let (at, anchor) = if matches!(part, Part::QueryAxis) {
                    (state.layout.query_name(state.columns()), Anchor::West)
                } else {
                    (state.layout.target_name(state.rows()), Anchor::Center)
                };
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(
                        at.x,
                        textgfx::baseline_of_middle(at.y, Face::Mono, LABEL_SIZE),
                    ),
                    anchor,
                    LABEL_SIZE,
                );
            }
        }
    }
}

/// Writes a line only when it changed, so Bevy does not re-layout every frame.
fn set_text(text: &mut Text2d, line: String) {
    if text.0 != line {
        text.0 = line;
    }
}

/// The three lines of numbers under the heading.
fn numbers(state: &State, tick: usize, lang: Lang) -> Vec<(String, Color)> {
    let trace = &state.trace;
    if trace.is_final(tick) {
        return summary(trace, lang);
    }
    let d = trace.wave_at(tick);
    let wave = &trace.waves()[d];
    let far = wave
        .heads
        .iter()
        .max_by_key(|head| head.x + head.y)
        .expect("a wave always has a head");
    let before = if d == 0 { 0 } else { trace.points(d - 1) };
    let fresh = trace.points(d) - before;
    match lang {
        Lang::Zh => vec![
            (
                format!(
                    "{} {} · k {} … {}",
                    wave.heads.len(),
                    DIAGONALS.get(lang),
                    -(d as i32),
                    d
                ),
                theme::ACCENT,
            ),
            (
                format!("{} q{} t{}", FAR.get(lang), far.x, far.y),
                theme::TEXT_SECONDARY,
            ),
            (
                format!("这一波 +{fresh} {}", POINTS.get(lang)),
                theme::TEXT_DIM,
            ),
        ],
        Lang::En => vec![
            (
                format!(
                    "{} {} · k {} … {}",
                    wave.heads.len(),
                    DIAGONALS.get(lang),
                    -(d as i32),
                    d
                ),
                theme::ACCENT,
            ),
            (
                format!("{} q{} t{}", FAR.get(lang), far.x, far.y),
                theme::TEXT_SECONDARY,
            ),
            (
                format!("+{fresh} {} this wave", POINTS.get(lang)),
                theme::TEXT_DIM,
            ),
        ],
    }
}

/// What the last tick puts in place of the wave's numbers.
fn summary(trace: &Trace, lang: Lang) -> Vec<(String, Color)> {
    let edits = trace.path().iter().filter(|s| s.is_edit()).count();
    let matched: u32 = trace
        .path()
        .iter()
        .filter(|s| s.kind == Move::Snake)
        .map(|s| s.len())
        .sum();
    let runs = trace.path().len();
    match lang {
        Lang::Zh => vec![
            (format!("{edits} 次编辑"), theme::WARM),
            (format!("{matched} 格匹配"), theme::MATCH),
            (format!("{runs} 段路径"), theme::TEXT_DIM),
        ],
        Lang::En => vec![
            (format!("{edits} edits"), theme::WARM),
            (format!("{matched} matched bases"), theme::MATCH),
            (format!("{runs} runs"), theme::TEXT_DIM),
        ],
    }
}

/// The two lines of prose under the numbers.
fn prose(lang: Lang, final_tick: bool) -> Vec<String> {
    if final_tick {
        return vec![LEGEND.get(lang).to_owned(), WHOLE.get(lang).to_owned()];
    }
    vec![WATCH.get(lang).to_owned(), SOURCES.get(lang).to_owned()]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> State {
        State::new(&Options::default())
    }

    #[test]
    fn the_trail_dims_with_age() {
        let mut previous = trail_alpha(1);
        for age in 2..8 {
            let alpha = trail_alpha(age);
            assert!(alpha < previous, "age {age} is not dimmer");
            previous = alpha;
        }
        // The current wave is drawn warm and opaque; the trail never competes.
        assert!(trail_alpha(1) < 0.72);
        assert!(trail_alpha(7) > 0.05, "the trail must stay visible");
    }

    #[test]
    fn the_grid_stays_inside_the_window() {
        for window in [
            Vec2::new(1600.0, 900.0),
            Vec2::new(1280.0, 800.0),
            Vec2::new(1024.0, 720.0),
        ] {
            let frame = Frame::of(window, PAGE);
            let canvas = frame.main;
            let layout = Layout::compute(&frame, 16, 17);
            // The graph's two far corners, with the letters and the axis names
            // that hang outside them.
            let corner = layout.at(16, 17);
            assert!(
                layout.origin.x - LABEL_PAD * 0.5 >= canvas.min.x,
                "{window:?}"
            );
            assert!(layout.origin.y - AXIS_PAD >= canvas.min.y, "{window:?}");
            assert!(corner.y + TARGET_PAD * 0.6 <= canvas.max.y, "{window:?}");
            assert!(layout.column + COLUMN_WIDTH <= canvas.max.x, "{window:?}");
            // The grid and the column are centred as one block.
            let left = layout.origin.x - LABEL_PAD;
            let right = layout.column + COLUMN_WIDTH;
            assert!((left + right).abs() < 1.0, "{window:?}: off centre");
            // The column's six lines straddle the grid's middle.
            let top = layout.at(0, 17).y;
            let middle = (top + layout.at(0, 0).y) * 0.5;
            let lines = (layout.column_line(0).y + layout.column_line(5).y) * 0.5;
            assert!((lines - middle).abs() < 6.0, "{window:?}: column adrift");
        }
    }

    #[test]
    fn the_plot_runs_up_and_right() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let layout = Layout::compute(&frame, 16, 17);
        assert!(layout.at(1, 0).x > layout.at(0, 0).x);
        assert_eq!(layout.at(1, 0).y, layout.at(0, 0).y);
        assert!(layout.at(0, 1).y > layout.at(0, 0).y);
        assert_eq!(layout.at(0, 1).x, layout.at(0, 0).x);
    }

    #[test]
    fn the_column_clears_the_grid() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let layout = Layout::compute(&frame, 16, 17);
        assert!(layout.column > layout.at(16, 0).x);
        assert!(layout.column - layout.at(16, 0).x <= COLUMN_GAP + 1.0);
    }

    #[test]
    fn the_timeline_covers_every_wave() {
        let state = state();
        assert_eq!(state.timeline_len(), state.trace.waves().len() + 1);
        assert!(state.replayable());
    }

    #[test]
    fn the_first_tick_asks_the_question() {
        let state = state();
        let line = state.narration(0, Lang::Zh);
        assert!(line.contains("填法"), "{line}");
        assert!(line.contains("几次编辑"), "{line}");
    }

    #[test]
    fn the_last_tick_reports_both_counts() {
        let state = state();
        let tick = state.timeline_len() - 1;
        let zh = state.narration(tick, Lang::Zh);
        assert!(zh.contains("36"), "{zh}");
        assert!(zh.contains("306"), "{zh}");
        let en = state.narration(tick, Lang::En);
        assert!(en.contains("36") && en.contains("306"), "{en}");
    }

    #[test]
    fn every_tick_has_something_to_say() {
        let state = state();
        for tick in 0..state.timeline_len() {
            for lang in [Lang::Zh, Lang::En] {
                let line = state.narration(tick, lang);
                assert!(!line.trim().is_empty(), "tick {tick} in {lang:?}");
                assert!(line.chars().count() < 90, "tick {tick}: {line}");
            }
        }
    }

    #[test]
    fn the_stats_grow_with_the_walk() {
        let state = state();
        let first = state.stats(0, Lang::Zh);
        assert_eq!(first.len(), 4);
        assert!(first[0].contains("16 × 17"), "{}", first[0]);
        assert!(first[3].contains("1 "), "{}", first[3]);
        let last = state.stats(state.timeline_len() - 1, Lang::Zh);
        assert!(last[1].contains('5'), "{}", last[1]);
        assert!(last[3].contains("36"), "{}", last[3]);
    }

    #[test]
    fn the_distance_is_blank_until_the_walk_ends() {
        let state = state();
        assert!(state.stats(1, Lang::Zh)[1].contains(DASH_MARK));
        assert!(state.stats(state.timeline_len() - 1, Lang::Zh)[1].contains('5'));
    }

    #[test]
    fn the_heads_come_from_the_trace() {
        let state = state();
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let layout = Layout::compute(&frame, 16, 17);
        for wave in state.trace.waves() {
            for head in &wave.heads {
                let at = layout.at(head.x, head.y);
                assert!(at.x >= layout.origin.x - 1.0);
                assert!(at.y >= layout.origin.y - 1.0);
            }
        }
    }

    #[test]
    fn the_path_only_shows_on_the_last_tick() {
        let state = state();
        assert!(state.trace.is_final(state.timeline_len() - 1));
        assert!(!state.trace.is_final(state.timeline_len() - 2));
        assert!(!state.trace.path().is_empty());
    }

    #[test]
    fn the_last_tick_counts_the_path() {
        let state = state();
        let tick = state.timeline_len() - 1;
        let rows = numbers(&state, tick, Lang::Zh);
        assert!(rows[0].0.contains('5'), "{}", rows[0].0);
        assert!(rows[1].0.contains("13"), "{}", rows[1].0);
        assert!(rows[2].0.contains('9'), "{}", rows[2].0);
        let mid = numbers(&state, 2, Lang::Zh);
        assert!(mid[0].0.contains("对角线"), "{}", mid[0].0);
    }

    #[test]
    fn the_example_name_is_bilingual() {
        let state = state();
        assert_eq!(state.example_name(Lang::Zh), EXAMPLES[0].zh);
        assert_eq!(state.example_name(Lang::En), EXAMPLES[0].en);
    }
}
