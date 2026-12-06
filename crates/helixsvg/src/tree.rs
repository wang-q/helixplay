//! Tree layout: Newick in, branches and labels out.
//!
//! One layout, rectangular, with the two things a rectangular drawing can vary:
//! where each node's `x` comes from, and how far apart the tips sit.
//!
//! - [`Mode::Phylogram`] reads the branch lengths: `x` is the distance from the
//!   root, scaled so the deepest tip lands exactly `depth` to the right.
//! - [`Mode::Cladogram`] ignores lengths: every node sits at its depth count,
//!   evenly divided over `depth`. This is what the taxonomy screens draw, and
//!   it is also the fallback when every length is zero — a tree with no lengths
//!   means "these are the groups", not "everything happened at once".
//!
//! Tips are numbered top to bottom in the order the file writes them, so a
//! screenshot can be read against the source. Internal nodes sit at the midpoint
//! of their first and last child, which is what makes a rectangular tree look
//! like a tree and not like a bar chart.

use crate::font::Face;
use crate::ir::{Anchor, Item, P, Rgba, Style};
use crate::newick::Node;

/// Where a node's horizontal position comes from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// Branch lengths are drawn to scale.
    Phylogram,
    /// Every level gets the same width.
    Cladogram,
}

/// Everything the layout needs that is not the tree itself.
#[derive(Clone, Debug)]
pub struct Options {
    /// Vertical distance between neighbouring tips, in logical pixels.
    pub gap: f32,
    /// Root to deepest tip, horizontally.
    pub depth: f32,
    /// How `x` is computed.
    pub mode: Mode,
    /// Tip label size; `0.0` draws no labels.
    pub label: f32,
    /// Tip and support label colour.
    pub label_color: Rgba,
    /// Support label size; `0.0` draws none.
    pub support: f32,
    /// Branch style.
    pub branch: Style,
}

/// Gap between a tip and the start of its label, in ems of the label size.
const LABEL_GAP_EM: f32 = 0.6;

/// How far above the branch a support value sits, in ems of its size.
const SUPPORT_LIFT_EM: f32 = 0.45;

/// Gap between the parent's vertical and a support value, in pixels.
const SUPPORT_INSET: f32 = 4.0;

/// Lengths below this are treated as zero when deciding whether enough of the
/// tree carries lengths to be drawn as a phylogram.
const ZERO_LENGTH: f32 = 1e-6;

/// Lays a tree out with its root at the origin, tips centred on `y = 0`.
///
/// The caller offsets the result; nothing here knows about the window, the
/// theme, or the figure it will end up in.
pub fn draw(root: &Node, opt: &Options) -> Vec<Item> {
    let mut nodes = Vec::new();
    let tips = root.leaf_count().max(1);
    let mut cursor = (tips - 1) as f32 * opt.gap * 0.5;
    place(root, 0.0, 0, None, &mut cursor, opt.gap, &mut nodes);

    let reach = nodes.iter().map(|n| n.cum).fold(0.0f32, f32::max);
    let levels = nodes.iter().map(|n| n.level).max().unwrap_or(0);
    // A tree whose lengths are all zero has nothing to scale: draw it as a
    // cladogram rather than stacking every node on the root.
    let scaled = opt.mode == Mode::Phylogram && reach > ZERO_LENGTH;
    for node in &mut nodes {
        node.x = if scaled {
            node.cum / reach * opt.depth
        } else if levels == 0 {
            0.0
        } else {
            node.level as f32 / levels as f32 * opt.depth
        };
    }

    let mut items = Vec::new();
    for node in &nodes {
        if node.children.len() > 1 {
            let top = node
                .children
                .iter()
                .fold(f32::MIN, |m, &c| m.max(nodes[c].y));
            let bottom = node
                .children
                .iter()
                .fold(f32::MAX, |m, &c| m.min(nodes[c].y));
            items.push(Item::Line {
                pts: vec![P::new(node.x, bottom), P::new(node.x, top)],
                closed: false,
                style: opt.branch,
            });
        }
        for &child in &node.children {
            items.push(Item::Line {
                pts: vec![
                    P::new(node.x, nodes[child].y),
                    P::new(nodes[child].x, nodes[child].y),
                ],
                closed: false,
                style: opt.branch,
            });
        }
    }

    if opt.label > 0.0 {
        for node in &nodes {
            if !node.children.is_empty() || node.name.is_empty() {
                continue;
            }
            items.push(Item::Text {
                pos: P::new(node.x + opt.label * LABEL_GAP_EM, node.y),
                anchor: Anchor::West,
                text: node.name.clone(),
                size: opt.label,
                color: opt.label_color,
                face: Face::Ui,
                rotate: 0.0,
            });
        }
    }

    if opt.support > 0.0 {
        for node in &nodes {
            let Some(parent) = node.parent else {
                continue;
            };
            if node.children.is_empty() || node.name.is_empty() {
                continue;
            }
            items.push(Item::Text {
                pos: P::new(
                    nodes[parent].x + SUPPORT_INSET,
                    node.y + opt.support * SUPPORT_LIFT_EM,
                ),
                anchor: Anchor::West,
                text: node.name.clone(),
                size: opt.support,
                color: opt.label_color,
                face: Face::Ui,
                rotate: 0.0,
            });
        }
    }

    items
}

/// One node once it has a place.
struct Placed {
    x: f32,
    y: f32,
    cum: f32,
    level: usize,
    name: String,
    parent: Option<usize>,
    children: Vec<usize>,
}

/// Walks the tree, giving every leaf the next `y` and every internal node the
/// midpoint of its first and last child.
///
/// The midpoint of the *children* is not the midpoint of the clade's extreme
/// tips, and only the former keeps the incoming branch at the centre of the
/// vertical bar it meets. Building a `.hxs` from a lopsided tree is how the
/// difference shows: `(((A,B),C),D)` drifts off-centre, and a mean would drift
/// further still.
fn place(
    node: &Node,
    cum: f32,
    level: usize,
    parent: Option<usize>,
    cursor: &mut f32,
    gap: f32,
    nodes: &mut Vec<Placed>,
) -> usize {
    let index = nodes.len();
    // Reserve the slot first: a child's index must not shift when a sibling is
    // added later.
    nodes.push(Placed {
        x: 0.0,
        y: 0.0,
        cum,
        level,
        name: node.name.clone(),
        parent,
        children: Vec::new(),
    });

    if node.is_leaf() {
        nodes[index].y = *cursor;
        *cursor -= gap;
        return index;
    }

    let mut children = Vec::with_capacity(node.children.len());
    for child in &node.children {
        children.push(place(
            child,
            cum + child.length,
            level + 1,
            Some(index),
            cursor,
            gap,
            nodes,
        ));
    }
    // A node always has at least one child here, so both ends exist.
    let first = children[0];
    let last = children[children.len() - 1];
    nodes[index].y = (nodes[first].y + nodes[last].y) * 0.5;
    nodes[index].children = children;
    index
}
