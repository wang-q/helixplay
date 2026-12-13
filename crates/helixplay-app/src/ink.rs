//! Draws a `helixlang` figure into the world as one vertex-coloured mesh.
//!
//! A figure is a fixed list of items, so the cheapest shape is one buffer per
//! figure and one draw call: no per-line entity, no per-line transform, and
//! nothing to spawn or despawn when the drawing changes. A tree that grows a
//! branch replaces the mesh asset; the entity stays.
//!
//! Text is deliberately *not* in the mesh — glyphs come from the text pipeline,
//! and putting them in a mesh would mean carrying a font rasteriser here. A
//! figure's `Text` and `Math` items are skipped by [`mesh`]; scenes that want
//! labels spawn `Text2d` themselves, which is what every scene already does.
//!
//! Two things a flat vertex mesh cannot say are flattened, not dropped: a fill
//! that is not one colour (a shade, a radial ramp, a ball, a pattern, a fade)
//! is drawn in the colour it shows at its middle ([`flat`]), and a `Clip` is
//! drawn as its items with its window ignored. Arrow tips are the one place the
//! mesh still reads geometry from the library: the compiler pulls each end back
//! by the ink its tips cover, so [`tips`] is asked to hang them where the path
//! used to end.
//!
//! Colours arrive as sRGB and are converted to linear once, at the vertex.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use bevy::prelude::*;
use helixlang::{
    Arrow, Cap, Figure, Item, P, Paint, Rgba, Style, Tip, TipFill, TipKind, geom,
    ir::Dash, tips,
};

use crate::textgfx::Face;

/// A cubic Bézier is cut into this many straight pieces. Twelve is enough at
/// the widths we draw: the error at a 200 px chord is under a tenth of a pixel.
const CURVE_STEPS: usize = 12;
/// An arc is cut at one piece per this many degrees.
const ARC_STEP_DEGREES: f32 = 4.0;
/// Segments in a full circle.
const CIRCLE_STEPS: usize = 40;
/// Radius of a named point's dot. Same number as the SVG writer's `<circle r>`,
/// so a figure looks the same in the browser and on the glass.
const DOT_RADIUS: f32 = 2.0;

/// Builds the mesh for a figure, in the figure's own coordinates.
pub fn mesh(figure: &Figure) -> Mesh {
    mesh_of(&figure.items)
}

/// The same, for one layer of a figure: a slice of its drawing order.
///
/// A file that names layers is inked once per layer, because a mesh carries a
/// single depth and the whole point of a layer is to sit at its own.
pub fn mesh_of(items: &[Item]) -> Mesh {
    let mut verts = Verts::default();
    for item in items {
        draw(&mut verts, item);
    }
    verts.into_mesh()
}

/// Points the entity's mesh at `figure`, reusing the asset when there is one.
///
/// The handle changes only on the first call; after that the existing mesh is
/// overwritten in place, so a per-tick figure does not leave a trail of assets
/// behind it.
pub fn repaint(meshes: &mut Assets<Mesh>, handle: &mut Handle<Mesh>, figure: &Figure) {
    repaint_of(meshes, handle, &figure.items);
}

/// Overwrites the asset behind `handle` with `items`, or makes one if the
/// handle has nothing behind it yet.
pub fn repaint_of(meshes: &mut Assets<Mesh>, handle: &mut Handle<Mesh>, items: &[Item]) {
    repaint_built(meshes, handle, mesh_of(items));
}

/// The same, for a mesh the caller already built.
///
/// A caller that has to look at the mesh first — a layer that may hold nothing
/// but labels builds an empty one, and an empty mesh is not worth an asset —
/// should not have to build it twice.
pub fn repaint_built(meshes: &mut Assets<Mesh>, handle: &mut Handle<Mesh>, built: Mesh) {
    if let Some(mut slot) = meshes.get_mut(&*handle) {
        *slot = built;
        return;
    }
    *handle = meshes.add(built);
}

/// A stroked style, in the theme's colours.
pub fn stroke(color: Color, width: f32) -> Style {
    Style {
        stroke: Some(tone(color)),
        width,
        ..Style::default()
    }
}

/// A filled style, in the theme's colours.
pub fn fill(color: Color) -> Style {
    Style {
        fill: Some(Paint::Solid(tone(color))),
        ..Style::default()
    }
}

/// The IR's colour type, from a theme colour.
///
/// The two are the same numbers by construction (`helixlang::palette` mirrors
/// `theme.rs`); going through Bevy's own conversion keeps one of them honest
/// instead of duplicating the sRGB→linear curve here.
pub fn tone(color: Color) -> Rgba {
    let c = color.to_srgba();
    Rgba::with_alpha(c.red, c.green, c.blue, c.alpha)
}

/// A theme colour from the IR's.
///
/// The other half of [`tone`]: a figure compiled from a file carries colours as
/// the IR spells them, and anything that reads one back — the still a reel
/// plays, a label the SVG writer prints — needs them in the app's type.
pub fn paint(color: Rgba) -> Color {
    Color::srgba(color.r, color.g, color.b, color.a)
}

/// The IR's face from the app's.
pub fn ir_face(face: Face) -> helixlang::Face {
    match face {
        Face::Ui => helixlang::Face::Ui,
        Face::Mono => helixlang::Face::Mono,
    }
}

/// The app's face from the IR's.
pub fn face(face: helixlang::Face) -> Face {
    match face {
        helixlang::Face::Ui => Face::Ui,
        helixlang::Face::Mono => Face::Mono,
        // The app embeds no serif face. A serif run keeps the positions its
        // layout measured — that is what `text_length` is for — and is drawn
        // in the UI face rather than not at all.
        helixlang::Face::Serif => Face::Ui,
    }
}

/// The one colour a paint shows halfway across.
///
/// A mesh carries one colour per vertex and nothing else, so a ramp, a ball, a
/// pattern or a fade is flattened here rather than lost: the middle is the
/// colour such a shape reads as at a glance. A solid is itself, which is every
/// fill this project's figures write.
fn flat(paint: Paint) -> Rgba {
    paint.at(0.5)
}

// ---------------------------------------------------------------------------
// Vertex buffer
// ---------------------------------------------------------------------------

#[derive(Default)]
struct Verts {
    pos: Vec<[f32; 3]>,
    col: Vec<[f32; 4]>,
    idx: Vec<u32>,
}

impl Verts {
    fn push(&mut self, p: P, color: Rgba) -> u32 {
        let index = self.pos.len() as u32;
        self.pos.push([p.x, p.y, 0.0]);
        let linear = Color::srgba(color.r, color.g, color.b, color.a).to_linear();
        self.col.push(linear.to_f32_array());
        index
    }

    fn tri(&mut self, a: u32, b: u32, c: u32) {
        self.idx.extend_from_slice(&[a, b, c]);
    }

    /// Four points in order around the quad.
    fn quad(&mut self, pts: [P; 4], color: Rgba) {
        let i: Vec<u32> = pts.iter().map(|p| self.push(*p, color)).collect();
        self.tri(i[0], i[1], i[2]);
        self.tri(i[0], i[2], i[3]);
    }

    fn into_mesh(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.pos);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.col);
        mesh.insert_indices(Indices::U32(self.idx));
        mesh
    }
}

// ---------------------------------------------------------------------------
// Items
// ---------------------------------------------------------------------------

fn draw(v: &mut Verts, item: &Item) {
    match item {
        Item::Line { style, .. } => shape(v, item, style, false),
        // A curve or an arc is filled with the chord between its ends, as SVG
        // fills it: the region needs no closing statement in the figure.
        Item::Curve { style, .. } | Item::Arc { style, .. } => {
            shape(v, item, style, true)
        }
        Item::Ellipse { style, .. } => shape(v, item, style, false),
        // A path of several subpaths is inked one subpath at a time: a single
        // fan across all of them would bridge the gap the pen lifts over.
        Item::Path { subpaths, style } if subpaths.len() == 1 => {
            shape(v, item, style, false)
        }
        Item::Path { subpaths, style } => {
            for sub in subpaths {
                let one = Item::Path {
                    subpaths: vec![sub.clone()],
                    style: *style,
                };
                shape(v, &one, style, false);
            }
        }
        Item::Wedge {
            center,
            inner,
            outer,
            from,
            to,
            style,
        } => {
            // Two polylines, one per arc, zipped into quads. A fan from either
            // end would fill the hole in the middle, which is the one part of
            // this shape that must stay empty. Both arcs are sampled along the
            // same sweep, so index `i` of each is the same ray: that is also
            // what makes the strip valid. The span is signed — a negative one
            // runs clockwise — and `to` is already `from + span`.
            let span = to - from;
            let outside = arc_points(*center, *outer, *from, span);
            let inside = arc_points(*center, *inner, *from, span);
            if let Some(fill) = style.fill {
                strip(v, &outside, &inside, flat(fill));
            }
            if let Some(color) = style.stroke {
                let mut outline = outside;
                outline.extend(inside.iter().rev().copied());
                path(v, &outline, true, color, style);
            }
        }
        Item::Rect {
            min,
            max,
            radius,
            style,
        } => {
            let pts = rect_points(*min, *max, *radius);
            if let Some(fill) = style.fill {
                polygon(v, &pts, flat(fill));
            }
            if let Some(color) = style.stroke {
                path(v, &pts, true, color, style);
            }
        }
        Item::Circle { center, r, style } => {
            let pts = circle_points(*center, *r, CIRCLE_STEPS);
            if let Some(fill) = style.fill {
                polygon(v, &pts, flat(fill));
            }
            if let Some(color) = style.stroke {
                ring(v, &pts, color, style.width);
            }
        }
        Item::Point {
            pos,
            dot: true,
            style,
            ..
        } => {
            let color = style
                .fill
                .map(flat)
                .or(style.stroke)
                .unwrap_or(Rgba::rgb(0.45, 0.85, 1.0));
            polygon(v, &circle_points(*pos, DOT_RADIUS, 12), color);
        }
        // No geometry: the text pipeline owns glyphs, and a formula has no
        // outline in the IR yet (see the module note).
        Item::Text { .. } | Item::Math { .. } | Item::Point { dot: false, .. } => {}
        // A mesh has no mask. The window a `clip` describes is dropped and its
        // items are drawn whole: showing too much is closer to the figure than
        // showing a hole where the content is.
        Item::Clip { items, .. } => {
            for item in items {
                draw(v, item);
            }
        }
    }
}

/// Fills and strokes one resolvable item, tips included.
///
/// `fills_open` says an open path is still a region — true for the two shapes
/// whose fill closes with the chord, false where a fill means `closed`.
fn shape(v: &mut Verts, item: &Item, style: &Style, fills_open: bool) {
    let Some(shape) = geom::resolve(item) else {
        return;
    };
    let pts = sample(&shape);
    if let Some(fill) = style.fill
        && (fills_open || shape.closed)
    {
        polygon(v, &pts, flat(fill));
    }
    if let Some(color) = style.stroke {
        path(v, &pts, shape.closed, color, style);
    }
    tips(v, &shape, style);
}

/// Fills a polygon by fanning from its first point. Rectangles, rounded
/// rectangles, circles and filled arcs — an arc plus its chord — are convex, so
/// the fan is exact. The one shape that is not convex has a branch of its own:
/// [`Item::Wedge`].
fn polygon(v: &mut Verts, pts: &[P], color: Rgba) {
    if pts.len() < 3 {
        return;
    }
    let first = v.push(pts[0], color);
    let mut prev = v.push(pts[1], color);
    for p in &pts[2..] {
        let next = v.push(*p, color);
        v.tri(first, prev, next);
        prev = next;
    }
}

/// Fills the band between two polylines of equal length: one quad per pair of
/// steps. This is how an annular sector is triangulated without a general
/// polygon triangulator — the shape is a strip, so it needs none.
fn strip(v: &mut Verts, outside: &[P], inside: &[P], color: Rgba) {
    for pair in 0..outside.len().saturating_sub(1) {
        let (o0, o1) = (outside[pair], outside[pair + 1]);
        let (i0, i1) = (inside[pair], inside[pair + 1]);
        let a = v.push(o0, color);
        let b = v.push(o1, color);
        let c = v.push(i1, color);
        let d = v.push(i0, color);
        v.tri(a, b, c);
        v.tri(a, c, d);
    }
}

/// Strokes a polyline: one quad per segment, plus round caps on the free ends.
fn path(v: &mut Verts, pts: &[P], closed: bool, color: Rgba, style: &Style) {
    let width = style.width.max(0.3);
    let runs = match style.dash {
        Some(dash) => chop(pts, closed, dash),
        None => {
            let mut one = pts.to_vec();
            if closed && one.len() > 1 {
                one.push(one[0]);
            }
            vec![one]
        }
    };
    for run in &runs {
        for pair in run.windows(2) {
            segment(v, pair[0], pair[1], color, width);
        }
        if matches!(style.cap, Cap::Round) && !closed {
            for end in [run.first(), run.last()].into_iter().flatten() {
                polygon(v, &circle_points(*end, width * 0.5, 12), color);
            }
        }
    }
}

/// One straight piece of a stroke, as a quad of `width` centred on the segment.
fn segment(v: &mut Verts, a: P, b: P, color: Rgba, width: f32) {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len = (dx * dx + dy * dy).sqrt();
    if len < 1e-4 {
        // A degenerate segment would produce a zero-area quad; a dot is what
        // the caller meant.
        polygon(v, &circle_points(a, width * 0.5, 10), color);
        return;
    }
    let (nx, ny) = (-dy / len * width * 0.5, dx / len * width * 0.5);
    v.quad(
        [
            P::new(a.x + nx, a.y + ny),
            P::new(b.x + nx, b.y + ny),
            P::new(b.x - nx, b.y - ny),
            P::new(a.x - nx, a.y - ny),
        ],
        color,
    );
}

/// Strokes a closed point ring as a band between `r - w/2` and `r + w/2`.
fn ring(v: &mut Verts, pts: &[P], color: Rgba, width: f32) {
    let half = width.max(0.3) * 0.5;
    let n = pts.len();
    for i in 0..n {
        let a = pts[i];
        let b = pts[(i + 1) % n];
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let len = (dx * dx + dy * dy).sqrt().max(1e-4);
        let (nx, ny) = (-dy / len * half, dx / len * half);
        v.quad(
            [
                P::new(a.x + nx, a.y + ny),
                P::new(b.x + nx, b.y + ny),
                P::new(b.x - nx, b.y - ny),
                P::new(a.x - nx, a.y - ny),
            ],
            color,
        );
    }
}

/// Cuts a polyline into dashes. The parts are lengths in logical pixels,
/// alternating drawn and empty, and the pattern repeats; a walk that starts and
/// ends exactly on a boundary yields one fewer run.
fn chop(pts: &[P], closed: bool, dash: Dash) -> Vec<Vec<P>> {
    // `Dash` keeps an even number of parts and refuses an empty list, so the
    // alternation below never meets two drawn runs in a row.
    let parts: Vec<f32> = dash.parts().iter().map(|part| part.max(0.1)).collect();
    let mut walk = pts.to_vec();
    if closed && walk.len() > 1 {
        walk.push(walk[0]);
    }
    let mut runs = Vec::new();
    let mut current: Vec<P> = Vec::new();
    let mut drawing = true;
    let mut at = 0;
    let mut left = parts[0];
    for pair in walk.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let len = (dx * dx + dy * dy).sqrt();
        if len < 1e-6 {
            continue;
        }
        let (ux, uy) = (dx / len, dy / len);
        let mut walked = 0.0;
        while walked < len - 1e-6 {
            let step = left.min(len - walked);
            let from = P::new(a.x + ux * walked, a.y + uy * walked);
            let to = P::new(a.x + ux * (walked + step), a.y + uy * (walked + step));
            if drawing {
                if current.is_empty() {
                    current.push(from);
                }
                current.push(to);
            }
            walked += step;
            left -= step;
            if left <= 1e-6 {
                if drawing && current.len() > 1 {
                    runs.push(std::mem::take(&mut current));
                } else {
                    current.clear();
                }
                drawing = !drawing;
                at = (at + 1) % parts.len();
                left = parts[at];
            }
        }
    }
    if current.len() > 1 {
        runs.push(current);
    }
    runs
}

/// Arrow tips, aimed and seated by the same layer the SVG writer reads.
///
/// The compiler pulls each end of a path back by the ink its tips cover, so a
/// tip has to be put back where the path *used to* end: [`tips::shortening`]
/// is that distance and [`tips::seats`] hangs the whole stack from it. Screen
/// coordinates are the IR's own (y up): nothing is flipped here.
fn tips(v: &mut Verts, path: &geom::Path, style: &Style) {
    if matches!(style.arrow, Arrow::No) {
        return;
    }
    let total = geom::length(path);
    if !style.heads_drawn(total) {
        return;
    }
    let Some(ends) = geom::arrow_ends(path) else {
        return;
    };
    let (start, end) = if total > 0.0 {
        tips::shortening(&style.heads, style.arrow, style.width)
    } else {
        (0.0, 0.0)
    };
    if matches!(style.arrow, Arrow::End | Arrow::Both) {
        stack(v, path, ends.end, Arrow::End, end, style);
    }
    if matches!(style.arrow, Arrow::Start | Arrow::Both) {
        stack(v, path, ends.start, Arrow::Start, start, style);
    }
}

/// One end's tips, outermost first.
fn stack(
    v: &mut Verts,
    path: &geom::Path,
    end: geom::End,
    which: Arrow,
    cut: f32,
    style: &Style,
) {
    for (tip, seat) in tips::seats(path, end, which, cut, style) {
        draw_tip(v, &tip, seat, style);
    }
}

/// One tip: its outline filled and its pen drawn, if it has either.
fn draw_tip(v: &mut Verts, tip: &Tip, seat: tips::Seat, style: &Style) {
    if tip.kind == TipKind::Space {
        return;
    }
    let pieces = pieces(&tips::placed(tip, seat, style));
    if pieces.is_empty() {
        return;
    }
    if tips::solid(tip)
        && let Some(color) = tip_colour(tip, style)
    {
        for (pts, _) in &pieces {
            polygon(v, pts, color);
        }
    }
    if let Some(pen) = tips::pen(tip, style) {
        let color = tip
            .ink
            .or(style.stroke)
            .or_else(|| style.fill.map(flat))
            .unwrap_or(Rgba::rgb(0.0, 0.0, 0.0));
        let mut pen_style = *style;
        pen_style.width = pen;
        pen_style.dash = None;
        pen_style.cap = if tip.cap_round { Cap::Round } else { Cap::Butt };
        for (pts, closed) in &pieces {
            path(v, pts, *closed, color, &pen_style);
        }
    }
}

/// A tip's commands as polylines: each `Move` starts a piece, `Close` marks it
/// closed, and a cubic is cut into the same pieces the strokes use.
fn pieces(cmds: &[tips::Placed]) -> Vec<(Vec<P>, bool)> {
    let mut out: Vec<(Vec<P>, bool)> = Vec::new();
    for cmd in cmds {
        match *cmd {
            tips::Placed::Move(p) => out.push((vec![p], false)),
            tips::Placed::Line(p) => {
                if let Some(current) = out.last_mut() {
                    current.0.push(p);
                }
            }
            tips::Placed::Curve(c1, c2, to) => {
                if let Some(current) = out.last_mut() {
                    let from = current.0.last().copied().unwrap_or(c1);
                    current
                        .0
                        .extend(flatten(from, c1, c2, to).into_iter().skip(1));
                }
            }
            tips::Placed::Close => {
                if let Some(current) = out.last_mut() {
                    current.1 = true;
                }
            }
        }
    }
    out
}

/// What fills a tip: its own colour, the path's stroke, or the path's fill.
fn tip_colour(tip: &Tip, style: &Style) -> Option<Rgba> {
    match tip.fill {
        TipFill::Open => None,
        TipFill::Colour(color) => Some(color),
        TipFill::Ink => tip.ink.or(style.stroke).or_else(|| style.fill.map(flat)),
        TipFill::Path => style.fill.map(flat).or(style.stroke),
    }
}

// ---------------------------------------------------------------------------
// Shape sampling
// ---------------------------------------------------------------------------

/// The polyline a path is drawn as: each segment sampled at the constants
/// above, with the joint between two segments written once.
fn sample(path: &geom::Path) -> Vec<P> {
    let mut pts: Vec<P> = Vec::new();
    for seg in &path.segs {
        let mut piece = match *seg {
            geom::Seg::Line { a, b } => vec![a, b],
            geom::Seg::Cubic { p0, c1, c2, p3 } => flatten(p0, c1, c2, p3),
            geom::Seg::Arc {
                center,
                r,
                from,
                sweep,
            } => arc_points(center, r, from, sweep),
        };
        if let Some(last) = pts.last().copied()
            && piece.first() == Some(&last)
        {
            piece.remove(0);
        }
        pts.extend(piece);
    }
    pts
}

/// Samples a cubic Bézier, endpoints included.
fn flatten(p0: P, c1: P, c2: P, p3: P) -> Vec<P> {
    (0..=CURVE_STEPS)
        .map(|step| {
            let t = step as f32 / CURVE_STEPS as f32;
            let u = 1.0 - t;
            let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
            P::new(
                a * p0.x + b * c1.x + c * c2.x + d * p3.x,
                a * p0.y + b * c1.y + c * c2.y + d * p3.y,
            )
        })
        .collect()
}

/// Samples an arc through `sweep` degrees from `from`; a negative sweep goes
/// clockwise. One piece per [`ARC_STEP_DEGREES`].
fn arc_points(center: P, r: f32, from: f32, sweep: f32) -> Vec<P> {
    let turn = sweep.abs().max(ARC_STEP_DEGREES);
    let steps = ((turn / ARC_STEP_DEGREES).ceil() as usize).clamp(2, 512);
    (0..=steps)
        .map(|step| {
            let angle = (from + sweep * (step as f32 / steps as f32)).to_radians();
            P::new(center.x + r * angle.cos(), center.y + r * angle.sin())
        })
        .collect()
}

/// Samples a circle, counter-clockwise from angle zero.
fn circle_points(center: P, r: f32, steps: usize) -> Vec<P> {
    (0..steps)
        .map(|step| {
            let angle = std::f32::consts::TAU * step as f32 / steps as f32;
            P::new(center.x + r * angle.cos(), center.y + r * angle.sin())
        })
        .collect()
}

/// Corner points of a rectangle, rounded when `radius > 0`.
fn rect_points(min: P, max: P, radius: f32) -> Vec<P> {
    let r = radius
        .min((max.x - min.x).abs() * 0.5)
        .min((max.y - min.y).abs() * 0.5);
    if r <= 0.0 {
        return vec![min, P::new(max.x, min.y), max, P::new(min.x, max.y)];
    }
    // Four quarter arcs plus the straight runs between them, in one walk.
    let corners = [
        (P::new(max.x - r, min.y + r), 270.0f32),
        (P::new(max.x - r, max.y - r), 0.0),
        (P::new(min.x + r, max.y - r), 90.0),
        (P::new(min.x + r, min.y + r), 180.0),
    ];
    let mut pts = Vec::with_capacity(4 * 8 + 4);
    for (center, start) in corners {
        pts.extend(arc_points(center, r, start, 90.0));
    }
    pts
}

#[cfg(test)]
mod tests {
    use super::*;
    use helixlang::Bounds;

    fn figure(items: Vec<Item>) -> Figure {
        Figure {
            items,
            names: Default::default(),
            bounds: Bounds::ORIGIN,
            splits: Vec::new(),
            lets: Default::default(),
            font: std::sync::Arc::new(helixlang::Font::builtin().clone()),
        }
    }

    fn positions(mesh: &Mesh) -> Vec<[f32; 3]> {
        match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(bevy::mesh::VertexAttributeValues::Float32x3(points)) => points.clone(),
            _ => Vec::new(),
        }
    }

    fn indices(mesh: &Mesh) -> usize {
        mesh.indices().map_or(0, |i| i.len())
    }

    #[test]
    fn one_segment_is_a_quad() {
        let fig = figure(vec![Item::Line {
            pts: vec![P::new(0.0, 0.0), P::new(10.0, 0.0)],
            closed: false,
            style: stroke(Color::WHITE, 1.0),
        }]);
        let mesh = mesh(&fig);
        assert_eq!(positions(&mesh).len(), 4);
        assert_eq!(indices(&mesh), 6);
        // The quad straddles the segment by half the width on each side.
        let ys: Vec<f32> = positions(&mesh).iter().map(|p| p[1]).collect();
        assert!(ys.iter().all(|y| (y.abs() - 0.5).abs() < 1e-6), "{ys:?}");
    }

    /// The band between two arcs is filled by zipping them, not by fanning from
    /// a corner: a fan would paint the hole in the middle, and the hole is the
    /// whole point of a ring. The centre must therefore not appear at all.
    #[test]
    fn a_wedge_is_a_strip_with_no_vertex_at_its_centre() {
        let fig = figure(vec![Item::Wedge {
            center: P::new(100.0, 100.0),
            inner: 20.0,
            outer: 40.0,
            from: 0.0,
            to: 90.0,
            style: fill(Color::WHITE),
        }]);
        let mesh = mesh(&fig);
        let points = positions(&mesh);
        assert!(!points.is_empty(), "填充要有顶点");
        assert!(
            points
                .iter()
                .all(|p| (p[0] - 100.0).hypot(p[1] - 100.0) >= 20.0 - 1e-3),
            "没有顶点落在内圈里面（扇开就会有）"
        );
        // Every vertex sits on one of the two radii, never between them.
        for p in &points {
            let r = (p[0] - 100.0).hypot(p[1] - 100.0);
            assert!(
                (r - 20.0).abs() < 1e-3 || (r - 40.0).abs() < 1e-3,
                "半径 {r} 不在两条弧上"
            );
        }
        // Two triangles per pair of arc samples.
        let steps = arc_points(P::new(100.0, 100.0), 40.0, 0.0, 90.0).len() - 1;
        assert_eq!(indices(&mesh), steps * 6);
    }

    /// A filled arc is a circular segment — the chord between its ends closes
    /// it, as it does in SVG. It used to have the centre stuck in front of the
    /// samples, which painted a sector the SVG writer never drew.
    #[test]
    fn a_filled_arc_is_a_segment_not_a_sector() {
        let fig = figure(vec![Item::Arc {
            center: P::new(0.0, 0.0),
            r: 10.0,
            from: 0.0,
            to: 180.0,
            style: fill(Color::WHITE),
        }]);
        let mesh = mesh(&fig);
        let points = positions(&mesh);
        assert!(!points.is_empty(), "填充要有顶点");
        for p in &points {
            let r = p[0].hypot(p[1]);
            assert!(
                (r - 10.0).abs() < 1e-3,
                "顶点 {p:?} 不在弧上（在圆心上就是扇形）"
            );
        }
        // The chord is the closing edge: a fan from the first sample follows the
        // arc, so every triangle has both other corners on the far side of the
        // start point, never at the centre.
        // A fan over the samples: `n - 2` triangles for `n` points.
        let pts = arc_points(P::new(0.0, 0.0), 10.0, 0.0, 180.0);
        assert_eq!(indices(&mesh), (pts.len() - 2) * 3, "一个三角形三个下标");
    }

    #[test]
    fn an_empty_figure_makes_an_empty_mesh() {
        let mesh = mesh(&Figure::default());
        assert_eq!(indices(&mesh), 0);
        assert!(positions(&mesh).is_empty());
    }

    #[test]
    fn text_and_math_leave_no_geometry() {
        let fig = figure(vec![
            Item::Text {
                pos: P::new(0.0, 0.0),
                anchor: helixlang::Anchor::West,
                text: "Homo".to_string(),
                size: 12.0,
                color: Rgba::rgb(1.0, 1.0, 1.0),
                face: helixlang::Face::Ui,
                cut: helixlang::Cut::Plain,
                rotate: 0.0,
                text_length: None,
            },
            Item::Math {
                pos: P::new(0.0, 0.0),
                anchor: helixlang::Anchor::West,
                latex: "F_{ST}".to_string(),
                size: 22.0,
                color: Rgba::rgb(1.0, 1.0, 1.0),
                style: helixlang::MathStyle::Display,
                metrics: helixlang::MathBox::default(),
                parts: Vec::new(),
            },
        ]);
        assert_eq!(indices(&mesh(&fig)), 0);
    }

    #[test]
    fn a_circle_stays_inside_its_radius() {
        let fig = figure(vec![Item::Circle {
            center: P::new(4.0, -2.0),
            r: 10.0,
            style: fill(Color::WHITE),
        }]);
        let mesh = mesh(&fig);
        for p in positions(&mesh) {
            let (dx, dy) = (p[0] - 4.0, p[1] + 2.0);
            assert!((dx * dx + dy * dy).sqrt() <= 10.0 + 1e-4, "{p:?}");
        }
    }

    #[test]
    fn a_dashed_line_leaves_gaps() {
        let fig = figure(vec![Item::Line {
            pts: vec![P::new(0.0, 0.0), P::new(100.0, 0.0)],
            closed: false,
            style: Style {
                dash: Some(Dash::of(&[10.0, 10.0]).expect("two parts")),
                ..stroke(Color::WHITE, 2.0)
            },
        }]);
        let mesh = mesh(&fig);
        // Five dashes on 100 px of line, each a quad.
        assert_eq!(indices(&mesh), 5 * 6);
    }

    /// A pattern of more than two parts is walked part by part, not read as
    /// one drawn run and one gap: `dash=12,4,2,4` is a dash-dot.
    #[test]
    fn a_three_part_pattern_is_walked_part_by_part() {
        let fig = figure(vec![Item::Line {
            pts: vec![P::new(0.0, 0.0), P::new(60.0, 0.0)],
            closed: false,
            style: Style {
                dash: Some(Dash::of(&[10.0, 10.0, 10.0, 10.0]).expect("four parts")),
                ..stroke(Color::WHITE, 2.0)
            },
        }]);
        // Ten-pixel runs of ink and gaps alternating for 60 px: three runs.
        assert_eq!(indices(&mesh(&fig)), 3 * 6);
    }

    /// An ellipse is its own shape, not a circle with two radii: a point on it
    /// is inside its box and on its curve.
    #[test]
    fn an_ellipse_stays_inside_its_own_box() {
        let fig = figure(vec![Item::Ellipse {
            center: P::new(10.0, -4.0),
            rx: 20.0,
            ry: 6.0,
            style: fill(Color::WHITE),
        }]);
        let mesh = mesh(&fig);
        for p in positions(&mesh) {
            assert!((p[0] - 10.0).abs() <= 20.0 + 1e-3, "{p:?}");
            assert!((p[1] + 4.0).abs() <= 6.0 + 1e-3, "{p:?}");
        }
        // Something reached each of the four extremes.
        let xs: Vec<f32> = positions(&mesh).iter().map(|p| p[0]).collect();
        assert!(xs.iter().any(|x| (x - 30.0).abs() < 1e-3), "{xs:?}");
        assert!(xs.iter().any(|x| (x + 10.0).abs() < 1e-3), "{xs:?}");
    }

    /// A mesh has no mask, so a clip is flattened to its items rather than
    /// dropped: a picture that clips loses its window, not its content.
    #[test]
    fn a_clip_draws_the_items_it_holds() {
        let fig = figure(vec![Item::Clip {
            region: Box::new(Item::Rect {
                min: P::new(0.0, 0.0),
                max: P::new(10.0, 10.0),
                radius: 0.0,
                style: Style::default(),
            }),
            items: vec![Item::Rect {
                min: P::new(0.0, 0.0),
                max: P::new(10.0, 10.0),
                radius: 0.0,
                style: fill(Color::WHITE),
            }],
        }]);
        assert_eq!(indices(&mesh(&fig)), 2 * 3, "one quad, two triangles");
    }

    /// A paint that is not one colour is drawn in the colour it shows halfway:
    /// a ramp is flattened, not skipped.
    #[test]
    fn a_gradient_is_flattened_to_its_middle() {
        let ramp = Paint::Shade {
            top: Rgba::rgb(0.0, 0.0, 0.0),
            bottom: Rgba::rgb(1.0, 1.0, 1.0),
            angle: 0.0,
        };
        assert!((flat(ramp).r - 0.5).abs() < 1e-6, "{}", flat(ramp).r);
    }

    /// The compiler hands over a line already shortened by the ink its head
    /// covers, so the head is put back where the path used to end. For a filled
    /// tip that is where the head is one stroke wide — not its whole length,
    /// since the head hides the rest of the line itself.
    #[test]
    fn an_arrow_point_sits_where_the_path_used_to_end() {
        let style = Style {
            arrow: Arrow::End,
            ..stroke(Color::WHITE, 1.0)
        };
        let cut = tips::shortening(&style.heads, style.arrow, style.width).1;
        assert!(cut > 0.0, "a filled head makes room for its ink");
        // What the compiler would hand over: a line whose end is `cut` short.
        let fig = figure(vec![Item::Line {
            pts: vec![P::new(0.0, 0.0), P::new(40.0 - cut, 0.0)],
            closed: false,
            style,
        }]);
        let xs: Vec<f32> = positions(&mesh(&fig)).iter().map(|p| p[0]).collect();
        let far = xs.iter().copied().fold(f32::MIN, f32::max);
        assert!((far - 40.0).abs() < 1e-3, "arrow point at {far}, wanted 40");
    }

    /// The head of a curve is seated by [`tips`] — the same layer the SVG
    /// writer reads — and the `bend` of `figures/primer.hxs` ends 40.6° off its
    /// chord, so a head placed on the chord would sit somewhere else entirely.
    #[test]
    fn a_curve_head_sits_where_the_tip_layer_puts_it() {
        let style = Style {
            arrow: Arrow::End,
            ..stroke(Color::WHITE, 1.6)
        };
        let item = Item::Curve {
            p0: P::new(88.0, 20.0),
            c1: P::new(125.333_33, 52.0),
            c2: P::new(162.666_67, 52.0),
            p3: P::new(200.0, 20.0),
            style,
        };
        let shape = geom::resolve(&item).expect("a curve resolves");
        let end = geom::arrow_ends(&shape).expect("two ends").end;
        let cut = tips::shortening(&style.heads, style.arrow, style.width).1;
        let (_, seat) = tips::seats(&shape, end, Arrow::End, cut, &style)
            .into_iter()
            .next()
            .expect("one default tip");
        let pts = positions(&mesh(&figure(vec![item])));
        assert!(
            pts.iter()
                .any(|p| (p[0] - seat.at.x).hypot(p[1] - seat.at.y) < 1e-3),
            "no vertex at the seat {:?}",
            seat.at
        );
    }

    /// A cubic whose start has neither a derivative nor a chord (`c1 == p0`,
    /// `p3 == p0`) still gets a head that is a shape rather than a point: both
    /// ends have a direction, and both tips carry a triangle's width.
    #[test]
    fn a_looping_curve_head_is_not_collapsed() {
        let style = Style {
            arrow: Arrow::Both,
            ..stroke(Color::WHITE, 1.6)
        };
        let item = Item::Curve {
            p0: P::new(0.0, 0.0),
            c1: P::new(0.0, 0.0),
            c2: P::new(100.0, 100.0),
            p3: P::new(0.0, 0.0),
            style,
        };
        let path = geom::resolve(&item).expect("a curve resolves");
        let ends = geom::arrow_ends(&path).expect("two ends");
        let (start, end) = tips::shortening(&style.heads, style.arrow, style.width);
        for (end, which, cut) in [
            (ends.start, Arrow::Start, start),
            (ends.end, Arrow::End, end),
        ] {
            let (tip, seat) = tips::seats(&path, end, which, cut, &style)
                .into_iter()
                .next()
                .expect("one default tip");
            let drawn = pieces(&tips::placed(&tip, seat, &style));
            let pts = &drawn[0].0;
            // The outline starts at the tip; a head that collapsed onto it has
            // every other vertex in the same spot.
            let spread = pts
                .iter()
                .map(|p| (p.x - pts[0].x).hypot(p.y - pts[0].y))
                .fold(0.0, f32::max);
            assert!(spread > 1.0, "collapsed head: {pts:?}");
        }
    }

    #[test]
    fn theme_colours_go_through_srgb_to_linear() {
        let mid = tone(Color::srgb(0.5, 0.5, 0.5));
        assert!((mid.r - 0.5).abs() < 1e-6);
        let linear = Color::srgb(mid.r, mid.g, mid.b).to_linear();
        assert!((linear.red - 0.2140).abs() < 1e-3, "{}", linear.red);
    }
}
