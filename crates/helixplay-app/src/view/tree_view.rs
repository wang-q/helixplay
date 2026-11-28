//! Tree scene: distance matrix on the left, dendrogram on the right.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::demo::Demo;
use crate::loc::{Key, Loc};
use crate::playback::Playback;
use crate::theme;
use crate::view::layout::TreeLayout;
use crate::view::{TreeGeom, ViewMarker};

/// Largest distance in the initial matrix, used to normalize the heat map.
fn heat_span(demo: &Demo) -> f32 {
    demo.tree
        .initial
        .iter()
        .copied()
        .fold(0.0, f32::max)
        .max(1e-6)
}

/// A drawable rectangle: a matrix cell or a node dot.
#[derive(Component)]
pub enum Shape {
    /// Distance-matrix cell at `(row, col)`.
    Matrix { row: usize, col: usize },
    /// Dendrogram node, index into the arena.
    Node(usize),
}

/// A text element of the tree scene.
#[derive(Component)]
pub enum Part {
    /// Cluster name left of matrix row `index`.
    RowLabel(usize),
    /// Cluster name above matrix column `index`.
    ColLabel(usize),
    /// Taxon name under leaf `index`.
    LeafLabel(usize),
    /// One-line description of the current merge.
    Caption,
}

/// Numbers inside the matrix cells; disjoint from `Shape` and `Part`.
type NumbersQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static MatrixNumber,
        &'static mut Text2d,
        &'static mut Visibility,
    ),
    (Without<Shape>, Without<Part>),
>;

/// Returns the name shown for a cluster: the members when there are one or
/// two, otherwise the cluster size, so wide clusters stay inside the gutter.
pub(crate) fn cluster_name(
    trace: &helixplay_core::tree::TreeTrace,
    node: usize,
    loc: &Loc,
) -> String {
    let leaves = trace.descendants(node);
    if leaves.len() <= 2 {
        return leaves
            .iter()
            .map(|index| trace.leaves[*index].as_str())
            .collect::<Vec<_>>()
            .join("+");
    }
    format!("{} {}", leaves.len(), loc.text(Key::Taxa))
}

/// Column header variant: split a two-taxon cluster onto two lines so a wide
/// name cannot run into its neighbours.
fn column_label(
    trace: &helixplay_core::tree::TreeTrace,
    node: usize,
    loc: &Loc,
) -> String {
    let name = cluster_name(trace, node, loc);
    match name.split_once('+') {
        Some((left, right)) => format!("{left}+\n{right}"),
        None => name,
    }
}

/// Spawns every entity of the tree scene.
pub fn build(
    commands: &mut Commands,
    demo: &Demo,
    font: &Handle<Font>,
    layout: TreeLayout,
) {
    let trace = &demo.tree;
    let n = layout.n;
    let size = Vec2::splat(layout.cell * 0.9);

    for row in 0..n {
        for col in 0..n {
            let center = layout.matrix_cell(row, col);
            commands.spawn((
                Sprite::from_color(theme::COLD, size),
                Transform::from_xyz(center.x, center.y, 0.0),
                Shape::Matrix { row, col },
                ViewMarker::Tree,
            ));
            commands.spawn((
                Text2d::new(""),
                TextFont {
                    font: font.clone().into(),
                    font_size: (layout.cell * 0.30).clamp(9.0, 14.0).into(),
                    ..default()
                },
                TextColor(theme::TEXT),
                Transform::from_xyz(center.x, center.y, 1.0),
                MatrixNumber { row, col },
                ViewMarker::Tree,
            ));
        }
    }

    for index in 0..trace.nodes.len() {
        commands.spawn((
            Sprite::from_color(theme::ACCENT, Vec2::splat(9.0)),
            Transform::from_xyz(0.0, 0.0, 2.0),
            Shape::Node(index),
            ViewMarker::Tree,
        ));
    }

    for index in 0..n {
        let y = layout.matrix_cell(index, 0).y;
        commands.spawn((
            Text2d::new(""),
            TextFont {
                font: font.clone().into(),
                font_size: (layout.cell * 0.28).clamp(9.0, 13.0).into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Anchor::CENTER_RIGHT,
            Transform::from_xyz(layout.matrix_topleft.x - 10.0, y, 1.0),
            Part::RowLabel(index),
            ViewMarker::Tree,
        ));
        let x = layout.matrix_cell(0, index).x;
        commands.spawn((
            Text2d::new(""),
            TextFont {
                font: font.clone().into(),
                font_size: (layout.cell * 0.28).clamp(9.0, 13.0).into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Anchor::BOTTOM_CENTER,
            Transform::from_xyz(x, layout.matrix_topleft.y + 8.0, 1.0),
            Part::ColLabel(index),
            ViewMarker::Tree,
        ));
    }

    for index in 0..n {
        let x = layout.node_x(index as f32);
        commands.spawn((
            Text2d::new(trace.leaves[index].clone()),
            TextFont {
                font: font.clone().into(),
                font_size: 13.0.into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Anchor::TOP_CENTER,
            Transform::from_xyz(x, layout.bottom - 14.0, 1.0),
            Part::LeafLabel(index),
            ViewMarker::Tree,
        ));
    }

    commands.spawn((
        Text2d::new(""),
        TextFont {
            font: font.clone().into(),
            font_size: 14.0.into(),
            ..default()
        },
        TextColor(theme::WARM),
        Anchor::TOP_CENTER,
        Transform::from_xyz((layout.left + layout.right) * 0.5, layout.top + 26.0, 1.0),
        Part::Caption,
        ViewMarker::Tree,
    ));
}

/// Numbers inside the matrix cells; kept apart so their colour can differ.
#[derive(Component)]
pub struct MatrixNumber {
    row: usize,
    col: usize,
}

/// Repaints the matrix, the dendrogram and the labels for the current tick.
#[allow(clippy::too_many_arguments)]
pub fn sync(
    demo: Res<Demo>,
    geometry: Res<TreeGeom>,
    playback: Res<Playback>,
    loc: Res<Loc>,
    mut gizmos: Gizmos,
    mut shapes: Query<(&Shape, &mut Sprite, &mut Transform, &mut Visibility)>,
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
    mut numbers: NumbersQuery,
) {
    let trace = &demo.tree;
    let layout = geometry.layout;
    let tick = playback.tick().min(trace.merge_count());
    let span = heat_span(&demo);
    let step = trace.steps.get(tick);
    let active = step
        .map(|s| s.active.clone())
        .unwrap_or_else(|| vec![trace.root]);
    let matrix = step.map(|s| s.matrix.clone()).unwrap_or_else(|| vec![0.0]);
    let width = active.len();
    let pair = step.map(|s| {
        let left = s.active.iter().position(|node| *node == s.left);
        let right = s.active.iter().position(|node| *node == s.right);
        (left, right)
    });

    for (shape, mut sprite, mut transform, mut visibility) in &mut shapes {
        match *shape {
            Shape::Matrix { row, col } => {
                if row < width && col < width {
                    let value = matrix[row * width + col];
                    let base = theme::heat_color(value / span.max(1e-6));
                    let chosen = match pair {
                        Some((Some(left), Some(right))) => {
                            (row == left && col == right)
                                || (row == right && col == left)
                        }
                        _ => false,
                    };
                    sprite.color = if chosen {
                        theme::mix(base, theme::WARM, 0.85)
                    } else if row == col {
                        theme::COLD
                    } else {
                        base
                    };
                    *visibility = Visibility::Visible;
                    let center = layout.matrix_cell(row, col);
                    transform.translation.x = center.x;
                    transform.translation.y = center.y;
                } else {
                    *visibility = Visibility::Hidden;
                }
            }
            Shape::Node(index) => {
                let node = &trace.nodes[index];
                let visible = match node.leaf {
                    Some(_) => true,
                    None => node.born < tick,
                };
                if visible {
                    *visibility = Visibility::Visible;
                    let mean = mean_leaf(&demo, index);
                    transform.translation.x = layout.node_x(mean);
                    transform.translation.y = layout.node_y(node.height);
                    sprite.color = if node.born + 1 == tick && node.leaf.is_none() {
                        theme::WARM
                    } else if node.leaf.is_some() {
                        theme::TEXT_DIM
                    } else {
                        theme::ACCENT
                    };
                } else {
                    *visibility = Visibility::Hidden;
                }
            }
        }
    }

    // Branches, drawn straight from the arena.
    for index in 0..trace.nodes.len() {
        let node = &trace.nodes[index];
        if node.leaf.is_some() || node.born >= tick {
            continue;
        }
        let (Some(left), Some(right)) = (node.left, node.right) else {
            continue;
        };
        let color = if node.born + 1 == tick {
            theme::WARM
        } else {
            theme::ACCENT
        };
        let parent = Vec2::new(
            layout.node_x(mean_leaf(&demo, index)),
            layout.node_y(node.height),
        );
        for child in [left, right] {
            let child_pos = Vec2::new(
                layout.node_x(mean_leaf(&demo, child)),
                layout.node_y(trace.nodes[child].height),
            );
            gizmos.line_2d(
                Vec2::new(child_pos.x, child_pos.y),
                Vec2::new(child_pos.x, parent.y),
                color,
            );
            gizmos.line_2d(
                Vec2::new(child_pos.x, parent.y),
                Vec2::new(parent.x, parent.y),
                color,
            );
        }
    }

    let name_of = |node: usize| cluster_name(trace, node, &loc);
    for (part, mut text, mut color, mut transform, mut visibility) in &mut parts {
        match *part {
            Part::RowLabel(index) | Part::ColLabel(index) => {
                if index < width {
                    let wanted = match part {
                        Part::ColLabel(_) => column_label(trace, active[index], &loc),
                        _ => name_of(active[index]),
                    };
                    if text.0 != wanted {
                        text.0 = wanted;
                    }
                    let chosen = match pair {
                        Some((Some(left), Some(right))) => {
                            index == left || index == right
                        }
                        _ => false,
                    };
                    color.0 = if chosen { theme::WARM } else { theme::TEXT_DIM };
                    *visibility = Visibility::Visible;
                } else {
                    *visibility = Visibility::Hidden;
                }
            }
            Part::LeafLabel(index) => {
                let chosen = step
                    .map(|step| {
                        trace.descendants(step.left).contains(&index)
                            || trace.descendants(step.right).contains(&index)
                    })
                    .unwrap_or(false);
                let tone = if chosen { theme::WARM } else { theme::TEXT_DIM };
                if color.0 != tone {
                    color.0 = tone;
                }
                *visibility = Visibility::Visible;
            }
            Part::Caption => {
                let wanted = match step {
                    Some(step) => format!(
                        "{} {} + {}   d={:.3}   h={:.3}",
                        loc.text(Key::Merge),
                        name_of(step.left),
                        name_of(step.right),
                        step.distance,
                        step.height
                    ),
                    None => format!("{} {:.3}", loc.text(Key::Root), trace.max_height()),
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                let _ = &mut transform;
            }
        }
    }

    for (number, mut text, mut visibility) in &mut numbers {
        if number.row < width && number.col < width {
            let value = matrix[number.row * width + number.col];
            let wanted = format!("{value:.2}");
            if text.0 != wanted {
                text.0 = wanted;
            }
            *visibility = Visibility::Visible;
        } else {
            *visibility = Visibility::Hidden;
        }
    }
}

/// Mean leaf index below a node, the horizontal anchor of its branch.
fn mean_leaf(demo: &Demo, node: usize) -> f32 {
    let leaves = demo.tree.descendants(node);
    if leaves.is_empty() {
        return 0.0;
    }
    leaves.iter().sum::<usize>() as f32 / leaves.len() as f32
}
