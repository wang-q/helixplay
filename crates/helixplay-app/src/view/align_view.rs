//! Alignment scene: the score table, its headers, the cursor and the result rows.
//!
//! Every entity carries a `Shape` or a `Part`, so the sync system needs exactly
//! two queries and Bevy never sees overlapping borrows.

use bevy::prelude::*;
use helixplay_core::align::{AlignTrace, StepFrom};

use crate::demo::Demo;
use crate::playback::Playback;
use crate::theme;
use crate::view::layout::AlignLayout;
use crate::view::{AlignGeom, ViewMarker};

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
    /// One residue of the aligned result; `index` counts alignment columns.
    Glyph { index: usize, line: usize },
}

/// Shadow colour of cells the fill phase has not reached yet.
const UNFILLED: Color = Color::srgb(0.045, 0.055, 0.072);
/// Cell fill inset, so the grid reads as a grid.
const INSET: f32 = 0.92;
/// Faint colour for the candidates that lost.
const LOSER: Color = Color::srgba(0.45, 0.85, 1.0, 0.16);

/// Largest positive and largest negative magnitude in the table, used to
/// normalize cell colours in each direction separately.
fn spans(trace: &AlignTrace) -> (i32, i32) {
    let mut positive = 1;
    let mut negative = 1;
    for step in &trace.steps {
        positive = positive.max(step.value);
        negative = negative.max(-step.value);
    }
    (positive, negative)
}

/// Spawns every entity of the alignment scene.
pub fn build(
    commands: &mut Commands,
    trace: &AlignTrace,
    font: &Handle<Font>,
    layout: AlignLayout,
) {
    let size = Vec2::splat(layout.cell * INSET);

    for row in 0..layout.rows {
        for col in 0..layout.cols {
            let center = layout.cell_center(row, col);
            commands.spawn((
                Sprite::from_color(UNFILLED, size),
                Transform::from_xyz(center.x, center.y, 0.0),
                Shape::Cell { row, col },
                ViewMarker::Table,
            ));
            commands.spawn((
                Text2d::new(""),
                TextFont {
                    font: font.clone().into(),
                    font_size: layout.text.into(),
                    ..default()
                },
                TextColor(theme::TEXT),
                Transform::from_xyz(center.x, center.y, 1.0),
                Part::CellText { row, col },
                ViewMarker::Table,
            ));
        }
    }

    for col in 1..layout.cols {
        let label = layout.col_label(col);
        commands.spawn((
            Text2d::new((trace.b.residue(col - 1) as char).to_string()),
            TextFont {
                font: font.clone().into(),
                font_size: (layout.text * 1.05).into(),
                ..default()
            },
            TextColor(theme::ACCENT),
            Transform::from_xyz(label.x, label.y, 1.0),
            Part::Header {
                col_side: true,
                index: col,
            },
            ViewMarker::Table,
        ));
    }
    for row in 1..layout.rows {
        let label = layout.row_label(row);
        commands.spawn((
            Text2d::new((trace.a.residue(row - 1) as char).to_string()),
            TextFont {
                font: font.clone().into(),
                font_size: (layout.text * 1.05).into(),
                ..default()
            },
            TextColor(theme::ACCENT),
            Transform::from_xyz(label.x, label.y, 1.0),
            Part::Header {
                col_side: false,
                index: row,
            },
            ViewMarker::Table,
        ));
    }

    for side in 0..4u8 {
        commands.spawn((
            Sprite::from_color(theme::ACCENT, Vec2::splat(2.0)),
            Transform::from_xyz(0.0, 0.0, 2.0),
            Shape::Edge(side),
            ViewMarker::Table,
        ));
    }

    for index in 0..trace.columns.len() {
        for line in 0..2usize {
            commands.spawn((
                Text2d::new(""),
                TextFont {
                    font: font.clone().into(),
                    font_size: (layout.text * 1.15).into(),
                    ..default()
                },
                TextColor(theme::TEXT),
                Transform::from_xyz(0.0, 0.0, 1.0),
                Part::Glyph { index, line },
                Visibility::Hidden,
                ViewMarker::Table,
            ));
        }
    }
}

/// Repaints cells, headers, cursor and result rows for the current tick.
///
/// Runs every frame: colours are cheap and text is only rewritten when the
/// string actually changes, so a paused view costs almost nothing.
pub fn sync(
    demo: Res<Demo>,
    geometry: Res<AlignGeom>,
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
    let Some(trace) = demo.table() else {
        return;
    };
    let layout = geometry.layout;
    let window = geometry.window;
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
                    let pos = layout.result_cell(index, total, line, window);
                    transform.translation.x = pos.x;
                    transform.translation.y = pos.y;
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
