//! The alignment table, shared by the two scenes that draw one in Rust.
//!
//! DP and scoring alignment differ in what a cell *means* and which numbers the
//! panel shows; the grid, the cursor, the traceback line and the result rows
//! are the same. That shared drawing — and the vocabulary it needs — lives
//! here; each scene keeps its own statistics, handout and parameters.
//!
//! Edit distance draws the same grid, but from `assets/scenes/edit/figure.hxs`:
//! it reads two things from here (the cell colours' span and the unfilled
//! shadow) rather than the renderer, so an empty cell is still one definition.

use bevy::prelude::*;
use helixplay_core::align::{AlignTrace, StepFrom};
use helixsvg::Anchor;

use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Demo, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// All four scenes that draw a table fill the width: the grid is the picture.
const PAGE: Template = Template::Figure;

/// The frame a table scene is set on, at `window`.
pub fn frame_of(window: Vec2) -> Frame {
    Frame::of(window, PAGE)
}

/// The table one scene is showing: its trace and where it sits.
pub struct Table {
    /// Filled table plus the traced path.
    pub trace: AlignTrace,
    /// Grid geometry for the current window.
    pub layout: AlignLayout,
    /// The regions the grid was fitted into.
    pub frame: Frame,
}

impl Table {
    /// Builds a table for `trace` in a default window.
    pub fn new(trace: AlignTrace) -> Self {
        let frame = frame_of(Vec2::new(1600.0, 900.0));
        let layout = AlignLayout::compute(&frame, trace.rows, trace.cols);
        Self {
            trace,
            layout,
            frame,
        }
    }

    /// Fits the table to a new window.
    pub fn resize(&mut self, window: Vec2) {
        self.frame = frame_of(window);
        self.layout =
            AlignLayout::compute(&self.frame, self.trace.rows, self.trace.cols);
    }

    /// Number of replayable states: fill, then traceback.
    pub fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    /// Replaces the trace (an example or a parameter changed).
    pub fn reset(&mut self, trace: AlignTrace) {
        self.trace = trace;
        self.layout =
            AlignLayout::compute(&self.frame, self.trace.rows, self.trace.cols);
    }
}

/// Cell value label: a cost under the unit-cost scheme, a score otherwise.
pub const COST: Phrase = Phrase::new("代价", "cost");
/// Cell value label for scoring alignment.
pub const SCORE: Phrase = Phrase::new("得分", "score");
/// Identity percentage.
pub const IDENTITY: Phrase = Phrase::new("一致度", "identity");
/// Matched columns.
pub const MATCHES: Phrase = Phrase::new("匹配", "matches");
/// Mismatched columns.
pub const MISMATCHES: Phrase = Phrase::new("错配", "mismatches");
/// Columns with a gap.
pub const GAPS: Phrase = Phrase::new("空位", "gaps");
/// Number of alignment columns.
pub const COLUMNS: Phrase = Phrase::new("列数", "columns");
/// How much of the table is filled.
pub const FILLED: Phrase = Phrase::new("已填", "filled");
/// Candidate from above.
const UP: Phrase = Phrase::new("上", "up");
/// Candidate from the left.
const LEFT: Phrase = Phrase::new("左", "left");
/// Candidate on the diagonal.
const DIAG: Phrase = Phrase::new("对角", "diag");
/// A residue paired with the same residue.
const SAME: Phrase = Phrase::new("相同", "same");
/// A local alignment restart.
const RESTART: Phrase = Phrase::new("重启", "restart");
/// A substitution.
const SUB: Phrase = Phrase::new("替换", "replace");
/// An insertion.
const INS: Phrase = Phrase::new("插入", "insert");
/// A deletion.
const DEL: Phrase = Phrase::new("删除", "delete");
/// The zero-padded border.
pub const BORDER: Phrase = Phrase::new("边界：一路空位", "border: gaps all the way");
/// Traceback marker.
pub const BACK: Phrase = Phrase::new("回溯", "backtrack");
/// Closing sentence for edit-distance scenes.
const DONE_EDIT: Phrase = Phrase::new(
    "回到起点：这条路径就是最优编辑序列",
    "back at the origin: this path is the best edit script",
);
/// Closing sentence for scoring alignment.
const DONE_ALIGN: Phrase = Phrase::new(
    "回到起点：这条路径就是最优比对",
    "back at the origin: this path is the best alignment",
);

/// Builds a table and draws it.
pub fn render(ctx: &mut BuildCtx, table: &Table) {
    draw(ctx, &table.trace, table.layout);
}

/// One line of commentary for the table at `tick`; empty when there is none.
pub fn line(table: &Table, tick: usize, lang: Lang) -> String {
    let trace = &table.trace;
    if trace.fill_steps() == 0 {
        return String::new();
    }
    if tick + 1 >= trace.timeline_len() {
        done(trace).get(lang).to_owned()
    } else if tick < trace.fill_steps() {
        fill_line(trace, tick, lang)
    } else {
        back_line(trace, tick, lang)
    }
}

/// Closing sentence matching the scoring scheme.
fn done(trace: &AlignTrace) -> Phrase {
    if trace.is_edit() {
        DONE_EDIT
    } else {
        DONE_ALIGN
    }
}

/// Sign that turns a stored value into the number the reader should see: costs
/// under the unit-cost scheme, scores otherwise.
fn shown(trace: &AlignTrace, value: i32) -> i32 {
    if trace.is_edit() { -value } else { value }
}

/// Word for the number in a cell.
fn value_label(trace: &AlignTrace, lang: Lang) -> &'static str {
    if trace.is_edit() {
        COST.get(lang)
    } else {
        SCORE.get(lang)
    }
}

/// Sentence for a cell the fill phase is writing.
fn fill_line(trace: &AlignTrace, tick: usize, lang: Lang) -> String {
    let Some(step) = trace.steps.get(tick) else {
        return String::new();
    };
    let cell = format!("D[{}][{}]", step.row, step.col);
    match step.candidates {
        None => format!(
            "{cell}  {} {} {}",
            BORDER.get(lang),
            value_label(trace, lang),
            shown(trace, step.value)
        ),
        Some([diag, up, left]) => {
            let direction = match step.from {
                StepFrom::Diag => DIAG,
                StepFrom::Up => UP,
                _ => LEFT,
            };
            let reason = reason_of(trace, step.from, step.row, step.col);
            format!(
                "{cell}  {} {} · {} {} · {} {}  →  {} {}（{}）",
                UP.get(lang),
                shown(trace, up),
                LEFT.get(lang),
                shown(trace, left),
                DIAG.get(lang),
                shown(trace, diag),
                direction.get(lang),
                shown(trace, step.value),
                reason.get(lang),
            )
        }
    }
}

/// Sentence for a cell the traceback is walking.
fn back_line(trace: &AlignTrace, tick: usize, lang: Lang) -> String {
    let Some(&(row, col)) = trace.revealed_path(tick).last() else {
        return String::new();
    };
    let cell = format!("D[{row}][{col}]");
    let back = BACK.get(lang);
    match trace.from_of(row, col) {
        StepFrom::Border => format!(
            "{back} {cell}  {} {} {}",
            BORDER.get(lang),
            value_label(trace, lang),
            shown(trace, trace.value(row, col))
        ),
        StepFrom::Zero => format!("{back} {cell}  {}", RESTART.get(lang)),
        from => format!(
            "{back} {cell}  ← {}（{}）",
            direction_of(from).get(lang),
            reason_of(trace, from, row, col).get(lang)
        ),
    }
}

/// Direction label matching a `StepFrom`.
fn direction_of(from: StepFrom) -> Phrase {
    match from {
        StepFrom::Diag | StepFrom::Zero | StepFrom::Border => DIAG,
        StepFrom::Up => UP,
        StepFrom::Left => LEFT,
    }
}

/// What the step cost or earned, in words.
fn reason_of(trace: &AlignTrace, from: StepFrom, row: usize, col: usize) -> Phrase {
    match from {
        StepFrom::Diag => {
            if trace.a.residue(row - 1) == trace.b.residue(col - 1) {
                SAME
            } else {
                SUB
            }
        }
        // From above: a residue of the first sequence paired with nothing.
        StepFrom::Up => DEL,
        StepFrom::Left => INS,
        StepFrom::Zero => RESTART,
        StepFrom::Border => BORDER,
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Room left under the grid for the two result rows, plus the gap above them.
const RESULT_ROOM: f32 = 96.0;

/// Baseline of the top result row, above the bottom of the canvas.
const RESULT_INSET: f32 = 62.0;

/// Vertical step between the two result rows; the match bar sits at half of it.
const RESULT_STEP: f32 = 27.0;

/// Geometry of the alignment grid.
#[derive(Clone, Copy, Debug)]
pub struct AlignLayout {
    /// Edge length of one cell.
    pub cell: f32,
    /// Font size for cell contents and residues.
    pub text: f32,
    /// Top-left corner of the whole block, headers included.
    pub origin: Vec2,
    /// Baseline of the top result row.
    pub result_top: f32,
    /// Table height in cells, `a.len() + 1`.
    pub rows: usize,
    /// Table width in cells, `b.len() + 1`.
    pub cols: usize,
}

impl Default for AlignLayout {
    fn default() -> Self {
        Self::compute(&frame_of(Vec2::new(1600.0, 900.0)), 2, 2)
    }
}

impl AlignLayout {
    /// Fits the block into the frame's canvas, keeping room for the two result
    /// rows underneath.
    ///
    /// The grid is centred in what is left above those rows rather than in the
    /// whole screen: a short table then sits in the middle of its own space
    /// instead of hugging the heading, and the results keep one height on every
    /// table scene.
    pub fn compute(frame: &Frame, rows: usize, cols: usize) -> Self {
        let canvas = frame.main;
        let avail_w = canvas.width().max(120.0);
        let avail_h = (canvas.height() - RESULT_ROOM).max(120.0);
        let cell = (avail_w / (cols as f32 + 2.0))
            .min(avail_h / (rows as f32 + 2.0))
            .clamp(20.0, 110.0);
        let block_w = (cols as f32 + 1.0) * cell;
        let block_h = (rows as f32 + 1.0) * cell;
        let mid = (canvas.min.y + RESULT_ROOM + canvas.max.y) * 0.5;
        Self {
            cell,
            text: (cell * 0.40).clamp(10.0, 18.0),
            origin: Vec2::new(canvas.center().x - block_w * 0.5, mid + block_h * 0.5),
            result_top: canvas.min.y + RESULT_INSET,
            rows,
            cols,
        }
    }

    /// Baseline of a run centred in the band whose middle is `middle`.
    fn line(&self, middle: f32, face: Face, size: f32) -> f32 {
        textgfx::baseline_of_middle(middle, face, size)
    }

    /// Baseline of the number inside cell `(row, col)`.
    pub fn cell_baseline(&self, row: usize, col: usize) -> f32 {
        self.line(self.cell_center(row, col).y, Face::Mono, self.text)
    }

    /// Centre of a table cell; `(0, 0)` is the corner border cell.
    pub fn cell_center(&self, row: usize, col: usize) -> Vec2 {
        Vec2::new(
            self.origin.x + (col as f32 + 1.5) * self.cell,
            self.origin.y - (row as f32 + 1.5) * self.cell,
        )
    }

    /// Centre of the residue label above table column `col`.
    pub fn col_label(&self, col: usize) -> Vec2 {
        Vec2::new(
            self.origin.x + (col as f32 + 1.5) * self.cell,
            self.origin.y - 0.5 * self.cell,
        )
    }

    /// Centre of the residue label left of table row `row`.
    pub fn row_label(&self, row: usize) -> Vec2 {
        Vec2::new(
            self.origin.x + 0.5 * self.cell,
            self.origin.y - (row as f32 + 1.5) * self.cell,
        )
    }

    /// Baseline of glyph `index` of `total` in the aligned result; `line` 0 is
    /// the top row. The rows are centred under the table, so they stay readable
    /// when the alignment is wider than the table.
    pub fn result_cell(&self, index: usize, total: usize, line: usize) -> Vec2 {
        // Centre on the data columns, not on the block: the row-label gutter
        // would otherwise pull the result rows left of the numbers they belong to.
        let block_center = self.origin.x + (self.cols as f32 + 2.0) * self.cell * 0.5;
        let width = total.max(1) as f32 * self.cell;
        let start = block_center - width * 0.5 + self.cell * 0.5;
        Vec2::new(
            start + index as f32 * self.cell,
            self.result_top - line as f32 * RESULT_STEP,
        )
    }
}

/// A drawable rectangle: a score cell, one edge of the cursor frame, or a path dot.
#[derive(Component)]
pub enum Shape {
    /// Score cell at `(row, col)`.
    Cell { row: usize, col: usize },
    /// Cursor frame edge: 0 top, 1 bottom, 2 left, 3 right.
    Edge(u8),
}

/// A text element: a cell value, a header residue, or one glyph of the result.
#[derive(Component)]
pub enum Part {
    /// Number inside a score cell.
    CellText { row: usize, col: usize },
    /// Residue letter in a header; `col_side` marks the top row.
    Header { col_side: bool, index: usize },
    /// The `-` at the top-left corner: names the empty prefix both headers
    /// are counted from.
    Corner,
    /// One residue of the aligned result; `index` counts alignment columns.
    Glyph { index: usize, line: usize },
    /// `|` under a result column whose two residues agree.
    Bar { index: usize },
    /// `A` or `B` in the gutter, naming which sequence a result row is.
    RowTag { line: usize },
}

/// Shadow colour of cells the fill phase has not reached yet.
///
/// Also the background `edit` hands its figure for an empty cell: the two
/// screens read the same grid, so the colour has one definition here.
pub const UNFILLED: Color = Color::srgb(0.045, 0.055, 0.072);
/// Cell fill inset, so the grid reads as a grid.
const INSET: f32 = 0.92;
/// Faint colour for the candidates that lost.
const LOSER: Color = Color::srgba(0.45, 0.85, 1.0, 0.16);

/// Largest positive and largest negative magnitude in the table, used to
/// normalize cell colours in each direction separately.
///
/// Public because `edit` mixes the same colours for the figure it hands over:
/// the grid's ink is the table's, not that screen's.
pub fn spans(trace: &AlignTrace) -> (i32, i32) {
    let mut positive = 1;
    let mut negative = 1;
    for step in &trace.steps {
        positive = positive.max(step.value);
        negative = negative.max(-step.value);
    }
    (positive, negative)
}

/// Spawns every entity of the table.
///
/// The whole table is monospaced: a `-1` next to a `0` has to read as one
/// column, and a gap has to occupy the same cell as a residue. Every run is
/// placed by a baseline — the numbers in a row share the line the row was
/// given, so a header at a different size does not tilt the row it names.
fn draw(ctx: &mut BuildCtx, trace: &AlignTrace, layout: AlignLayout) {
    let size = Vec2::splat(layout.cell * INSET);
    let head = layout.text * 1.05;

    for row in 0..layout.rows {
        for col in 0..layout.cols {
            let center = layout.cell_center(row, col);
            ctx.commands.spawn((
                Sprite::from_color(UNFILLED, size),
                Transform::from_xyz(center.x, center.y, 0.0),
                Shape::Cell { row, col },
                ViewMarker::Table,
            ));
            Run::new("", Face::Mono, layout.text, theme::TEXT).draw(
                ctx,
                Vec2::new(center.x, layout.cell_baseline(row, col)),
                Anchor::Center,
                (Part::CellText { row, col }, ViewMarker::Table),
            );
        }
    }

    // Both headers count from the empty prefix, so the corner carries the same
    // `-` the result rows use; textbooks write the headers as `-ABBA`.
    let corner = layout.col_label(0);
    Run::new("-", Face::Mono, head, theme::TEXT_DIM).draw(
        ctx,
        Vec2::new(corner.x, layout.line(corner.y, Face::Mono, head)),
        Anchor::Center,
        (Part::Corner, ViewMarker::Table),
    );

    for col in 1..layout.cols {
        let label = layout.col_label(col);
        Run::new(
            &(trace.b.residue(col - 1) as char).to_string(),
            Face::Mono,
            head,
            theme::ACCENT,
        )
        .draw(
            ctx,
            Vec2::new(label.x, layout.line(label.y, Face::Mono, head)),
            Anchor::Center,
            (
                Part::Header {
                    col_side: true,
                    index: col,
                },
                ViewMarker::Table,
            ),
        );
    }
    for row in 1..layout.rows {
        let label = layout.row_label(row);
        Run::new(
            &(trace.a.residue(row - 1) as char).to_string(),
            Face::Mono,
            head,
            theme::ACCENT,
        )
        .draw(
            ctx,
            Vec2::new(label.x, layout.line(label.y, Face::Mono, head)),
            Anchor::Center,
            (
                Part::Header {
                    col_side: false,
                    index: row,
                },
                ViewMarker::Table,
            ),
        );
    }

    for side in 0..4u8 {
        ctx.commands.spawn((
            Sprite::from_color(theme::ACCENT, Vec2::splat(2.0)),
            Transform::from_xyz(0.0, 0.0, 2.0),
            Shape::Edge(side),
            ViewMarker::Table,
        ));
    }

    for index in 0..trace.columns.len() {
        for line in 0..2usize {
            Run::new("", Face::Mono, layout.text * 1.15, theme::TEXT).draw(
                ctx,
                Vec2::ZERO,
                Anchor::Center,
                (
                    Part::Glyph { index, line },
                    Visibility::Hidden,
                    ViewMarker::Table,
                ),
            );
        }
        // The match bar sits between the two rows, the way textbooks draw it:
        // same size class as the row tags, so it reads as a mark, not a letter.
        Run::new("|", Face::Mono, layout.text * 0.55, theme::TEXT_DIM).draw(
            ctx,
            Vec2::ZERO,
            Anchor::Center,
            (Part::Bar { index }, Visibility::Hidden, ViewMarker::Table),
        );
    }

    // The result rows are the two sequences; without a letter the reader
    // cannot tell which line came from which side of the table.
    for line in 0..2usize {
        Run::new(
            if line == 0 { "A" } else { "B" },
            Face::Mono,
            layout.text * 0.85,
            theme::TEXT_DIM,
        )
        .draw(
            ctx,
            Vec2::ZERO,
            Anchor::Center,
            (Part::RowTag { line }, Visibility::Hidden, ViewMarker::Table),
        );
    }
}

/// Repaints cells, headers, cursor and result rows for the current tick.
///
/// Runs every frame: colours are cheap and text is only rewritten when the
/// string actually changes, so a paused view costs almost nothing.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    mut gizmos: Gizmos,
    mut shapes: Query<(&Shape, &mut Sprite, &mut Transform)>,
    mut parts: Query<
        (
            &Part,
            &mut Text2d,
            &mut TextColor,
            &mut Transform,
            &mut Visibility,
        ),
        Without<Shape>,
    >,
) {
    let Some(table) = demo.table() else {
        return;
    };
    let trace = &table.trace;
    let layout = table.layout;
    let tick = playback.tick();
    let fill_steps = trace.fill_steps();
    let (positive, negative) = spans(trace);
    let shown_columns = trace.revealed_columns(tick);
    let current = if tick < fill_steps {
        trace.cell_of(tick)
    } else {
        trace.path.get(tick - fill_steps).copied()
    };

    for (shape, mut sprite, mut transform) in &mut shapes {
        match *shape {
            Shape::Cell { row, col } => {
                sprite.color = if trace.step_of(row, col) <= tick {
                    let value = trace.value(row, col);
                    let span = if value >= 0 { positive } else { negative };
                    theme::score_color(value, span)
                } else {
                    UNFILLED
                };
                let center = layout.cell_center(row, col);
                transform.translation.x = center.x;
                transform.translation.y = center.y;
            }
            Shape::Edge(side) => match current {
                Some((row, col)) => {
                    let center = layout.cell_center(row, col);
                    let half = (layout.cell * INSET + 5.0) * 0.5;
                    let (dx, dy, size) = match side {
                        0 => (0.0, half, Vec2::new(half * 2.0, 2.0)),
                        1 => (0.0, -half, Vec2::new(half * 2.0, 2.0)),
                        2 => (-half, 0.0, Vec2::new(2.0, half * 2.0)),
                        _ => (half, 0.0, Vec2::new(2.0, half * 2.0)),
                    };
                    transform.translation.x = center.x + dx;
                    transform.translation.y = center.y + dy;
                    sprite.custom_size = Some(size);
                    sprite.color = theme::ACCENT;
                }
                None => sprite.color = Color::NONE,
            },
        }
    }

    for (part, mut text, mut color, mut transform, mut visibility) in &mut parts {
        match *part {
            Part::CellText { row, col } => {
                let filled = trace.step_of(row, col) <= tick;
                // Cost scenes store the score negated, so the reader sees costs.
                let shown = if trace.is_edit() {
                    trace.cost(row, col)
                } else {
                    trace.value(row, col)
                };
                let wanted = if filled {
                    shown.to_string()
                } else {
                    String::new()
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                // The string decides the width, so the centre has to be
                // recomputed after the text changes — an empty run measures
                // zero and would sit a run's width off.
                let at = Vec2::new(
                    layout.cell_center(row, col).x,
                    layout.cell_baseline(row, col),
                );
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    at,
                    Anchor::Center,
                    layout.text,
                );
                let tone = if !filled || trace.value(row, col) >= 0 {
                    theme::TEXT
                } else {
                    theme::TEXT_DIM
                };
                if color.0 != tone {
                    color.0 = tone;
                }
            }
            Part::Header { col_side, index } => {
                let highlight = match current {
                    Some((row, col)) => {
                        if col_side {
                            index == col
                        } else {
                            index == row
                        }
                    }
                    None => false,
                };
                let tone = if highlight {
                    theme::WARM
                } else {
                    theme::ACCENT
                };
                if color.0 != tone {
                    color.0 = tone;
                }
            }
            Part::Glyph { index, line } => {
                if index < shown_columns {
                    let column = trace.columns[index];
                    let wanted = if line == 0 {
                        column.a_char().to_string()
                    } else {
                        column.b_char().to_string()
                    };
                    if text.0 != wanted {
                        text.0 = wanted;
                    }
                    color.0 = if column.is_gap() {
                        theme::GAP
                    } else if column.is_match() {
                        theme::MATCH
                    } else {
                        theme::MISS
                    };
                    let total = trace.columns.len();
                    let pos = layout.result_cell(index, total, line);
                    textgfx::place(
                        &mut transform,
                        &text.0,
                        Face::Mono,
                        pos,
                        Anchor::Center,
                        layout.text * 1.15,
                    );
                    *visibility = Visibility::Visible;
                } else {
                    *visibility = Visibility::Hidden;
                }
            }
            Part::Bar { index } => {
                if index < shown_columns && trace.columns[index].is_match() {
                    let total = trace.columns.len();
                    let upper = layout.result_cell(index, total, 0);
                    let at = Vec2::new(upper.x, upper.y - RESULT_STEP * 0.5);
                    textgfx::place(
                        &mut transform,
                        &text.0,
                        Face::Mono,
                        at,
                        Anchor::Center,
                        layout.text * 0.55,
                    );
                    *visibility = Visibility::Visible;
                } else {
                    *visibility = Visibility::Hidden;
                }
            }
            Part::Corner => {}
            Part::RowTag { line } => {
                if shown_columns > 0 {
                    let total = trace.columns.len();
                    let first = layout.result_cell(0, total, line);
                    let at = Vec2::new(first.x - layout.cell * 0.95, first.y);
                    textgfx::place(
                        &mut transform,
                        &text.0,
                        Face::Mono,
                        at,
                        Anchor::Center,
                        layout.text * 0.85,
                    );
                    *visibility = Visibility::Visible;
                } else {
                    *visibility = Visibility::Hidden;
                }
            }
        }
    }

    // Traceback path as one polyline, so the numbers underneath stay readable.
    for pair in trace.revealed_path(tick).windows(2) {
        let from = layout.cell_center(pair[0].0, pair[0].1);
        let to = layout.cell_center(pair[1].0, pair[1].1);
        gizmos.line_2d(from, to, theme::WARM);
    }
    // Only while walking back: during the fill the frame already marks the cell
    // and a ring would sit on top of the number being explained.
    if tick >= fill_steps
        && let Some((row, col)) = current
    {
        gizmos
            .circle_2d(
                layout.cell_center(row, col),
                layout.cell * 0.34,
                theme::WARM,
            )
            .resolution(28);
    }

    // Candidates for the cell being filled: the loser routes stay faint, the
    // chosen one gets an arrowhead so the recurrence is readable at a glance.
    if tick < fill_steps {
        let step = &trace.steps[tick];
        let center = layout.cell_center(step.row, step.col);
        let routes = [
            (
                StepFrom::Diag,
                step.row.wrapping_sub(1),
                step.col.wrapping_sub(1),
            ),
            (StepFrom::Up, step.row.wrapping_sub(1), step.col),
            (StepFrom::Left, step.row, step.col.wrapping_sub(1)),
        ];
        for (kind, row, col) in routes {
            if row >= trace.rows || col >= trace.cols {
                continue;
            }
            let start = layout.cell_center(row, col);
            if step.from == kind {
                gizmos.arrow_2d(start, center, theme::ACCENT);
            } else if step.candidates.is_some() {
                gizmos.line_2d(start, center, LOSER);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(window: Vec2) -> Frame {
        frame_of(window)
    }

    #[test]
    fn cells_are_a_uniform_grid() {
        let layout = AlignLayout::compute(&frame(Vec2::new(1600.0, 900.0)), 8, 9);
        let a = layout.cell_center(2, 3);
        let b = layout.cell_center(2, 4);
        let c = layout.cell_center(3, 3);
        assert!((b.x - a.x - layout.cell).abs() < 1e-4);
        assert!((a.y - c.y - layout.cell).abs() < 1e-4);
        assert!((a.y - b.y).abs() < 1e-4);
    }

    #[test]
    fn the_header_row_sits_above_the_table() {
        let layout = AlignLayout::compute(&frame(Vec2::new(1200.0, 800.0)), 6, 7);
        assert!(layout.col_label(1).y > layout.cell_center(0, 1).y);
        assert!(layout.row_label(1).x < layout.cell_center(1, 0).x);
    }

    #[test]
    fn a_bigger_grid_still_fits_the_window() {
        let window = Vec2::new(900.0, 600.0);
        let frame = frame(window);
        let layout = AlignLayout::compute(&frame, 24, 24);
        let block_w = (layout.cols as f32 + 1.0) * layout.cell;
        let block_bottom = layout.origin.y - (layout.rows as f32 + 1.0) * layout.cell;
        assert!(block_w <= frame.main.width());
        assert!(layout.cell >= 20.0);
        assert!(block_bottom > -window.y * 0.5);
    }

    #[test]
    fn result_rows_stay_below_the_block_and_above_the_transport_bar() {
        let frame = frame(Vec2::new(1600.0, 900.0));
        let layout = AlignLayout::compute(&frame, 8, 9);
        let block_bottom = layout.origin.y - (layout.rows as f32 + 1.0) * layout.cell;
        let top = layout.result_cell(1, 8, 0);
        let bottom = layout.result_cell(1, 8, 1);
        assert!(top.y > bottom.y);
        assert!(top.y < block_bottom);
        assert!(bottom.y > frame.main.min.y);
    }

    #[test]
    fn the_result_rows_land_at_one_height_whatever_the_table_size() {
        // The rows are the answer, not part of the grid: a 4x5 table and a
        // 24x24 one put them on the same line, so stepping between the table
        // scenes does not move the output down.
        let frame = frame(Vec2::new(1600.0, 900.0));
        let small = AlignLayout::compute(&frame, 4, 5);
        let large = AlignLayout::compute(&frame, 24, 24);
        assert!((small.result_top - large.result_top).abs() < 1e-4);
        assert!((small.result_top - (frame.main.min.y + RESULT_INSET)).abs() < 1e-4);
    }

    #[test]
    fn one_row_puts_its_numbers_on_one_line() {
        // The number in a cell is centred in its band by its baseline, not its
        // box: every column in a row then lands on the same line.
        let layout = AlignLayout::compute(&frame(Vec2::new(1600.0, 900.0)), 8, 9);
        let first = layout.cell_baseline(2, 1);
        for col in 2..layout.cols {
            assert!((layout.cell_baseline(2, col) - first).abs() < 1e-4);
        }
        // And it is the baseline of the band, not its middle: Fira Mono reaches
        // 0.935 em up and 0.265 down, so the line sits 0.335 em above the middle.
        let middle = layout.cell_center(2, 1).y;
        assert!((first - (middle - 0.335 * layout.text)).abs() < 1e-3);
    }

    #[test]
    fn a_table_carries_one_state_per_cell_plus_the_path() {
        let table = Table::new(helixplay_core::edit::trace(
            &helixplay_core::edit::EXAMPLES[0],
        ));
        assert_eq!(
            table.timeline_len(),
            table.trace.fill_steps() + table.trace.path.len()
        );
    }
}
