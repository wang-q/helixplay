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
//! Colours arrive as sRGB and are converted to linear once, at the vertex.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use bevy::prelude::*;
use helixlang::{Arrow, Cap, Figure, Item, P, Rgba, Style, geom};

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
        fill: Some(tone(color)),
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
    }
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
        Item::Line { closed, style, .. } => {
            let Some(shape) = geom::resolve(item) else {
                return;
            };
            let pts = sample(&shape);
            if *closed && let Some(fill) = style.fill {
                polygon(v, &pts, fill);
            }
            if let Some(color) = style.stroke {
                path(v, &pts, *closed, color, style);
            }
            heads(v, &shape, style);
        }
        Item::Curve { style, .. } => {
            let Some(shape) = geom::resolve(item) else {
                return;
            };
            let pts = sample(&shape);
            if let Some(fill) = style.fill {
                polygon(v, &pts, fill);
            }
            if let Some(color) = style.stroke {
                path(v, &pts, false, color, style);
            }
            heads(v, &shape, style);
        }
        Item::Arc { style, .. } => {
            let Some(shape) = geom::resolve(item) else {
                return;
            };
            let pts = sample(&shape);
            if let Some(fill) = style.fill {
                // The chord between the two ends closes it, as in SVG: the
                // region is a circular segment, which is convex, so the fan is
                // exact. A sector is a `wedge`.
                polygon(v, &pts, fill);
            }
            if let Some(color) = style.stroke {
                path(v, &pts, false, color, style);
            }
            heads(v, &shape, style);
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
            // what makes the strip valid.
            let span = (to - from).rem_euclid(360.0);
            let outside = arc_points(*center, *outer, *from, span);
            let inside = arc_points(*center, *inner, *from, span);
            if let Some(fill) = style.fill {
                strip(v, &outside, &inside, fill);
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
                polygon(v, &pts, fill);
            }
            if let Some(color) = style.stroke {
                path(v, &pts, true, color, style);
            }
        }
        Item::Circle { center, r, style } => {
            let pts = circle_points(*center, *r, CIRCLE_STEPS);
            if let Some(fill) = style.fill {
                polygon(v, &pts, fill);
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
                .or(style.stroke)
                .unwrap_or(Rgba::rgb(0.45, 0.85, 1.0));
            polygon(v, &circle_points(*pos, DOT_RADIUS, 12), color);
        }
        // No geometry: the text pipeline owns glyphs, and a formula has no
        // outline in the IR yet (see the module note).
        Item::Text { .. } | Item::Math { .. } | Item::Point { dot: false, .. } => {}
    }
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
        Some((on, off)) => chop(pts, closed, on, off),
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

/// Cuts a polyline into dashes. `on` and `off` are lengths in logical pixels;
/// a walk that starts and ends exactly on a dash boundary yields one fewer run.
fn chop(pts: &[P], closed: bool, on: f32, off: f32) -> Vec<Vec<P>> {
    let (on, off) = (on.max(0.1), off.max(0.1));
    let mut walk = pts.to_vec();
    if closed && walk.len() > 1 {
        walk.push(walk[0]);
    }
    let mut runs = Vec::new();
    let mut current: Vec<P> = Vec::new();
    let mut drawing = true;
    let mut left = on;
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
                left = if drawing { on } else { off };
            }
        }
    }
    if current.len() > 1 {
        runs.push(current);
    }
    runs
}

/// Arrow heads, aimed along the path's own tangent at each end.
///
/// The direction comes from [`geom`], the same layer the SVG writer reads, so
/// the two channels agree on where a head points. Screen coordinates are the
/// IR's own (y up): nothing is flipped here.
fn heads(v: &mut Verts, path: &geom::Path, style: &Style) {
    let Some(color) = style.stroke.or(style.fill) else {
        return;
    };
    let Some(ends) = geom::arrow_ends(path) else {
        return;
    };
    let size = geom::head_len(style.width);
    if matches!(style.arrow, Arrow::End | Arrow::Both) {
        v.triangle_head(ends.end.tip, base(ends.end, size), size, color);
    }
    if matches!(style.arrow, Arrow::Start | Arrow::Both) {
        v.triangle_head(ends.start.tip, base(ends.start, size), size, color);
    }
}

/// Where a head of this size starts, given its tip and the direction it points.
fn base(end: geom::End, size: f32) -> P {
    P::new(end.tip.x - end.dir.0 * size, end.tip.y - end.dir.1 * size)
}

impl Verts {
    /// A solid triangle pointing at `tip`, `size` long, aimed away from `from`.
    fn triangle_head(&mut self, tip: P, from: P, size: f32, color: Rgba) {
        let (dx, dy) = (tip.x - from.x, tip.y - from.y);
        let len = (dx * dx + dy * dy).sqrt();
        if len < 1e-4 {
            return;
        }
        let (ux, uy) = (dx / len, dy / len);
        let base = P::new(tip.x - ux * size, tip.y - uy * size);
        let half = size * geom::ARROW_HEAD_HALF;
        let i = [
            self.push(tip, color),
            self.push(P::new(base.x - uy * half, base.y + ux * half), color),
            self.push(P::new(base.x + uy * half, base.y - ux * half), color),
        ];
        self.tri(i[0], i[1], i[2]);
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
                rotate: 0.0,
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
                dash: Some((10.0, 10.0)),
                ..stroke(Color::WHITE, 2.0)
            },
        }]);
        let mesh = mesh(&fig);
        // Five dashes on 100 px of line, each a quad.
        assert_eq!(indices(&mesh), 5 * 6);
    }

    #[test]
    fn the_triangle_head_points_past_the_last_vertex() {
        let fig = figure(vec![Item::Line {
            pts: vec![P::new(0.0, 0.0), P::new(40.0, 0.0)],
            closed: false,
            style: Style {
                arrow: Arrow::End,
                ..stroke(Color::WHITE, 1.0)
            },
        }]);
        let mesh = mesh(&fig);
        let xs: Vec<f32> = positions(&mesh).iter().map(|p| p[0]).collect();
        assert!(xs.iter().any(|x| (*x - 40.0).abs() < 1e-6), "{xs:?}");
    }

    #[test]
    fn a_curve_head_points_where_the_geometry_says() {
        // The `bend` of `figures/primer.hxs`. Its end tangent is 40.6° off the
        // chord, which is the whole reason heads read `geom` now: the old
        // last-two-samples direction was 2.44° off and the SVG writer 40.6°.
        let item = Item::Curve {
            p0: P::new(88.0, 20.0),
            c1: P::new(125.333_33, 52.0),
            c2: P::new(162.666_67, 52.0),
            p3: P::new(200.0, 20.0),
            style: Style {
                arrow: Arrow::End,
                ..stroke(Color::WHITE, 1.6)
            },
        };
        let shape = geom::resolve(&item).expect("a curve resolves");
        let want = geom::arrow_ends(&shape).expect("two ends").end.dir;
        let pts = positions(&mesh(&figure(vec![item])));
        let n = pts.len();
        assert!(n >= 3, "a stroke and a head have vertices");
        let tip = P::new(pts[n - 3][0], pts[n - 3][1]);
        let (l, r) = (
            P::new(pts[n - 2][0], pts[n - 2][1]),
            P::new(pts[n - 1][0], pts[n - 1][1]),
        );
        // `triangle_head` pushes the tip first, then the two base corners.
        let mid = P::new((l.x + r.x) * 0.5, (l.y + r.y) * 0.5);
        let (dx, dy) = (tip.x - mid.x, tip.y - mid.y);
        let len = dx.hypot(dy);
        let dot = (dx / len) * want.0 + (dy / len) * want.1;
        assert!(dot > 0.999, "head direction {dot} vs tangent {want:?}");
    }

    /// A cubic whose start has neither a derivative nor a chord (`c1 == p0`,
    /// `p3 == p0`) still gets a head along `c2 - c1`. Before `geom` learned the
    /// next term, the head collapsed onto its own tip and drew nothing.
    #[test]
    fn a_looping_curve_head_is_not_collapsed() {
        let item = Item::Curve {
            p0: P::new(0.0, 0.0),
            c1: P::new(0.0, 0.0),
            c2: P::new(100.0, 100.0),
            p3: P::new(0.0, 0.0),
            style: Style {
                arrow: Arrow::Both,
                ..stroke(Color::WHITE, 1.6)
            },
        };
        let pts = positions(&mesh(&figure(vec![item])));
        assert!(pts.len() >= 6, "two heads have six vertices: {}", pts.len());
        for first in [pts.len() - 6, pts.len() - 3] {
            let tip = P::new(pts[first][0], pts[first][1]);
            let mid = P::new(
                (pts[first + 1][0] + pts[first + 2][0]) * 0.5,
                (pts[first + 1][1] + pts[first + 2][1]) * 0.5,
            );
            let len = (tip.x - mid.x).hypot(tip.y - mid.y);
            assert!(len > 1.0, "collapsed head: {tip:?} vs {mid:?}");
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
