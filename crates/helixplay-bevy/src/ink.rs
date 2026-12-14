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
//! A fill that is not one colour is sampled at the vertices ([`Wash`]): exact
//! for a linear ramp, and close enough for the radial ones once a triangle is
//! cut small. A pattern is the one paint a vertex mesh cannot show — it needs a
//! texture — and is flattened to its ink. A `Clip` is a rectangular cut: its
//! window is applied to every triangle ([`Verts::clip`]), and a window that is
//! not a rectangle is refused by the content shell rather than approximated.
//! Arrow tips are the one place the mesh still reads geometry from the library:
//! the compiler pulls each end back by the ink its tips cover, so [`tips`] is
//! asked to hang them where the path used to end.
//!
//! Colours arrive as sRGB and are converted to linear once, at the vertex.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use bevy::prelude::*;
use helixlang::{
    Arrow, Bounds, Cap, Fading, Item, P, Paint, Rgba, Seg, Style, Subpath, Tip, TipFill,
    TipKind, geom,
    ir::{Dash, FillRule, Join},
    tips,
};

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
/// How long a triangle may get before a non-linear paint is sampled again
/// across it. A radial ramp is curved, so its colour across one flat triangle
/// is a chord of that curve; at this length the error is under a pixel.
const TRI_EDGE: f32 = 24.0;
/// How many times that cut may be repeated. Four is 256 pieces of a triangle,
/// which covers a full-page shape without turning one ramp into a fan of
/// thousands.
const TRI_DEPTH: u32 = 4;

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
#[cfg(test)]
pub fn stroke(color: Color, width: f32) -> Style {
    Style {
        stroke: Some(tone(color)),
        width,
        ..Style::default()
    }
}

/// A filled style, in the theme's colours.
#[cfg(test)]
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
#[cfg(test)]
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

/// What a mark paints with, as a function of the point being inked.
///
/// A mesh carries one colour per vertex and nothing else, so a paint is read at
/// every vertex and left to the rasteriser in between. A linear ramp is exact
/// that way — both are linear in position — and a radial one is cut into small
/// triangles first ([`TRI_EDGE`]). A `fading` multiplies the alpha the same
/// way, and a `double` stroke is two washes over one path.
#[derive(Clone, Copy)]
struct Wash {
    /// What fills (or strokes) the shape. `Solid` for a stroke.
    paint: Paint,
    /// The shape's own box: what a paint is measured across.
    area: Bounds,
    /// The shape's ink box, grown by half a line width when it is stroked:
    /// what a fading is fitted over.
    ink: Bounds,
    /// A ramp the whole mark thins out along.
    fading: Option<Fading>,
}

impl Wash {
    /// One colour, everywhere — a stroke, or a test's fill.
    fn flat(color: Rgba) -> Self {
        Self {
            paint: Paint::Solid(color),
            area: Bounds::ORIGIN,
            ink: Bounds::ORIGIN,
            fading: None,
        }
    }

    /// A fill, measured across `area` and faded over `ink`.
    fn fill(paint: Paint, area: Bounds, ink: Bounds, fading: Option<Fading>) -> Self {
        Self {
            paint,
            area,
            ink,
            fading,
        }
    }

    /// A stroke colour, faded over `ink`.
    fn solid(color: Rgba, area: Bounds, ink: Bounds, fading: Option<Fading>) -> Self {
        Self::fill(Paint::Solid(color), area, ink, fading)
    }

    /// Whether every point of the mark is the same colour, which is the case
    /// that needs no sampling.
    fn uniform(self) -> bool {
        matches!(self.paint, Paint::Solid(_)) && self.fading.is_none()
    }

    /// That one colour, for the uniform case.
    fn plain(self) -> Rgba {
        match self.paint {
            Paint::Solid(color) => color,
            other => other.at(0.5),
        }
    }

    /// Whether a colour sampled at the corners is exact: false for the paints
    /// that curve, which are cut into smaller triangles first.
    fn curves(self) -> bool {
        matches!(
            self.paint,
            Paint::Radial { .. } | Paint::Ball(_) | Paint::Fade(_)
        ) || matches!(
            self.fading,
            Some(Fading::Circle { .. } | Fading::Ring { .. })
        )
    }

    /// The colour at `p`.
    fn at(self, p: P) -> Rgba {
        let mut color = paint_at(self.paint, self.area, p);
        if let Some(fade) = self.fading {
            let alpha = fade_at(fade, self.ink, p);
            color = Rgba::with_alpha(color.r, color.g, color.b, color.a * alpha);
        }
        color
    }
}

// ---------------------------------------------------------------------------
// Paint arithmetic
// ---------------------------------------------------------------------------

/// A box's width and height, floored so a straight edge still has an axis to
/// run a ramp along — the same floor the SVG writer puts on a fading's box.
fn extent(b: Bounds) -> (f32, f32) {
    ((b.max.x - b.min.x).max(0.2), (b.max.y - b.min.y).max(0.2))
}

/// The middle of a box.
fn middle(b: Bounds) -> (f32, f32) {
    ((b.min.x + b.max.x) * 0.5, (b.min.y + b.max.y) * 0.5)
}

/// Straight-line mix, the same one SVG interpolates a gradient in.
fn mix(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let t = t.clamp(0.0, 1.0);
    Rgba::with_alpha(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

/// How far `p` sits along the box's diagonal ramp: 0 at the middle, 1 on the
/// edge midpoints, more than 1 in a corner.
fn radial_t(p: P, area: Bounds) -> f32 {
    let (w, h) = extent(area);
    let (cx, cy) = middle(area);
    let (u, v) = ((p.x - cx) / (w * 0.5), (p.y - cy) / (h * 0.5));
    (u * u + v * v).sqrt()
}

/// One colour of a [`Paint`] at a point, over the box it is measured across.
fn paint_at(paint: Paint, area: Bounds, p: P) -> Rgba {
    let (w, h) = extent(area);
    let (cx, cy) = middle(area);
    match paint {
        Paint::Solid(color) => color,
        // The writer's ramp runs along `(sin, cos)` in its y-down frame, from
        // the shape's top to its bottom; this frame's y points up.
        Paint::Shade { top, bottom, angle } => {
            let (sin, cos) = angle.to_radians().sin_cos();
            let reach = 0.5 * (sin.abs() + cos.abs());
            let (hx, hy) = (reach * sin * w, -reach * cos * h);
            let denom = hx * hx + hy * hy;
            if denom < 1e-9 {
                return top;
            }
            let t = 0.5 + ((p.x - cx) * hx + (p.y - cy) * hy) / denom;
            mix(top, bottom, t)
        }
        Paint::Radial { center, edge } => mix(center, edge, radial_t(p, area)),
        // The ball's light sits a fifth of the half-box up and to the left, and
        // its ramp runs out from there over twice the half-box — PGF's 50bp
        // radius on a 25bp half-width (`tikz.code.tex:639-645`).
        Paint::Ball(color) => {
            let (u, v) = ((p.x - cx) / (w * 0.5), (p.y - cy) / (h * 0.5));
            let (du, dv) = (u + 0.4, v - 0.4);
            ball_stops(color, (du * du + dv * dv).sqrt() / 2.0)
        }
        Paint::Pattern { tile, color } => tile.backdrop().unwrap_or(color),
        Paint::Fade(color) => {
            let t = radial_t(p, area);
            let alpha = ((1.0 - t) / (1.0 - FADE_SOLID)).clamp(0.0, 1.0);
            Rgba::with_alpha(color.r, color.g, color.b, color.a * alpha)
        }
    }
}

/// A ball's five declared stops, interpolated at `t` of its radius.
///
/// PGF mixes the colour 85 parts to white at the light, 25 at the next stop,
/// then 30, 50 and 100 to black (`tikz.code.tex:639-645`).
fn ball_stops(color: Rgba, t: f32) -> Rgba {
    let toward = |other: [f32; 3], share: f32| {
        Rgba::with_alpha(
            color.r + (other[0] - color.r) * share,
            color.g + (other[1] - color.g) * share,
            color.b + (other[2] - color.b) * share,
            color.a,
        )
    };
    let stops = [
        (0.0, toward([1.0, 1.0, 1.0], 0.85)),
        (0.18, toward([1.0, 1.0, 1.0], 0.25)),
        (0.36, toward([0.0, 0.0, 0.0], 0.30)),
        (0.5, toward([0.0, 0.0, 0.0], 0.50)),
        (1.0, toward([0.0, 0.0, 0.0], 1.00)),
    ];
    let t = t.clamp(0.0, 1.0);
    for pair in stops.windows(2) {
        let (at0, c0) = pair[0];
        let (at1, c1) = pair[1];
        if t <= at1 {
            let span = at1 - at0;
            return if span <= 0.0 {
                c1
            } else {
                mix(c0, c1, (t - at0) / span)
            };
        }
    }
    stops[stops.len() - 1].1
}

/// How much of a [`Paint::Fade`]'s box is solid before it starts to thin out:
/// `circle with fuzzy edge 15 percent` (`libraries/pgflibraryfadings.code.tex`).
const FADE_SOLID: f32 = 0.85;

/// The alpha a fading leaves at `p`: opaque at the far side of the ramp, gone
/// at the near one.
fn fade_at(fade: Fading, area: Bounds, p: P) -> f32 {
    let (w, h) = extent(area);
    let (cx, cy) = middle(area);
    match fade {
        Fading::Side { side, angle } => {
            let (dx, dy) = side.toward();
            let (sin, cos) = angle.to_radians().sin_cos();
            // The ramp turns counter-clockwise in the figure's own frame.
            let (ux, uy) = (dx * cos - dy * sin, dx * sin + dy * cos);
            let (hx, hy) = (0.5 * w * ux, 0.5 * h * uy);
            let denom = hx * hx + hy * hy;
            if denom < 1e-9 {
                return 0.5;
            }
            let t = 0.5 + ((p.x - cx) * hx + (p.y - cy) * hy) / denom;
            (1.0 - t).clamp(0.0, 1.0)
        }
        Fading::Circle { solid } => {
            let r = radial_t(p, area);
            ((1.0 - r) / (1.0 - solid).max(1e-6)).clamp(0.0, 1.0)
        }
        Fading::Ring { solid } => {
            let r = radial_t(p, area);
            let full = 0.5 * (solid + 1.0);
            if r <= solid {
                0.0
            } else if r <= full {
                (r - solid) / (full - solid).max(1e-6)
            } else {
                ((1.0 - r) / (1.0 - full).max(1e-6)).clamp(0.0, 1.0)
            }
        }
    }
}

/// The box a paint is measured across: every sampled point of the shape.
fn bounds_of(pts: &[P]) -> Bounds {
    let mut bounds = Bounds::ORIGIN;
    let mut first = true;
    for p in pts {
        if first {
            bounds = Bounds::point(*p);
            first = false;
        } else {
            bounds.include(*p);
        }
    }
    bounds
}

/// The box a fading is fitted over: the geometry's, grown by half the pen when
/// the item is stroked, as the SVG writer fits it.
fn ink_box(style: &Style, area: Bounds) -> Bounds {
    if style.stroke.is_some() {
        area.grow(style.width.max(0.0) * 0.5)
    } else {
        area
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
    /// The window every triangle is cut to, if the item sits inside a `clip`.
    clip: Option<Bounds>,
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

    /// One triangle of a mark: cut to the window, sampled from the wash, and
    /// cut into smaller pieces when the paint curves across it.
    fn area(&mut self, a: P, b: P, c: P, wash: Wash) {
        let Some(win) = self.clip else {
            return self.subdiv(a, b, c, wash, 0);
        };
        let poly = clip_polygon(&[a, b, c], win);
        if poly.len() < 3 {
            return;
        }
        for piece in 1..poly.len() - 1 {
            self.subdiv(poly[0], poly[piece], poly[piece + 1], wash, 0);
        }
    }

    /// Divides a triangle whose wash curves until its pieces are short enough
    /// to read as the ramp they stand for.
    fn subdiv(&mut self, a: P, b: P, c: P, wash: Wash, depth: u32) {
        if wash.curves() && depth < TRI_DEPTH && longest(a, b, c) > TRI_EDGE {
            let ab = mid(a, b);
            let bc = mid(b, c);
            let ca = mid(c, a);
            self.subdiv(a, ab, ca, wash, depth + 1);
            self.subdiv(ab, b, bc, wash, depth + 1);
            self.subdiv(ca, bc, c, wash, depth + 1);
            self.subdiv(ab, bc, ca, wash, depth + 1);
            return;
        }
        let (ia, ib, ic) = (
            self.push(a, wash.at(a)),
            self.push(b, wash.at(b)),
            self.push(c, wash.at(c)),
        );
        self.tri(ia, ib, ic);
    }

    /// Four points in order around the quad.
    fn quad(&mut self, pts: [P; 4], wash: Wash) {
        if wash.uniform() && self.clip.is_none() {
            let color = wash.plain();
            let i: Vec<u32> = pts.iter().map(|p| self.push(*p, color)).collect();
            self.tri(i[0], i[1], i[2]);
            self.tri(i[0], i[2], i[3]);
            return;
        }
        self.area(pts[0], pts[1], pts[2], wash);
        self.area(pts[0], pts[2], pts[3], wash);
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
        Item::Path { subpaths, style } => path_item(v, subpaths, style),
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
            let mut all = outside.clone();
            all.extend_from_slice(&inside);
            let area = bounds_of(&all);
            let ink = ink_box(style, area);
            if let Some(fill) = style.fill {
                strip(
                    v,
                    &outside,
                    &inside,
                    Wash::fill(fill, area, ink, style.fading),
                );
            }
            if let Some(color) = style.stroke {
                let mut outline = outside;
                outline.extend(inside.iter().rev().copied());
                strokes(
                    v,
                    &outline,
                    true,
                    style,
                    Wash::solid(color, area, ink, style.fading),
                );
            }
        }
        Item::Rect {
            min,
            max,
            radius,
            style,
        } => {
            let pts = rect_points(*min, *max, *radius);
            let area = bounds_of(&pts);
            let ink = ink_box(style, area);
            if let Some(fill) = style.fill {
                polygon(v, &pts, Wash::fill(fill, area, ink, style.fading));
            }
            if let Some(color) = style.stroke {
                strokes(
                    v,
                    &pts,
                    true,
                    style,
                    Wash::solid(color, area, ink, style.fading),
                );
            }
        }
        Item::Circle { center, r, style } => {
            let pts = circle_points(*center, *r, CIRCLE_STEPS);
            let area = bounds_of(&pts);
            let ink = ink_box(style, area);
            if let Some(fill) = style.fill {
                polygon(v, &pts, Wash::fill(fill, area, ink, style.fading));
            }
            if let Some(color) = style.stroke {
                let wash = Wash::solid(color, area, ink, style.fading);
                // A ring is a band rather than a path, so it is drawn twice for
                // a doubled stroke instead of going through `strokes`.
                match style.double {
                    None => ring(v, &pts, wash, style.width),
                    Some(core) => {
                        let core_w = style.core.unwrap_or(style.width);
                        ring(v, &pts, wash, style.width * 2.0 + core_w);
                        ring(
                            v,
                            &pts,
                            Wash::solid(core, area, ink, style.fading),
                            core_w,
                        );
                    }
                }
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
                .map(|paint| paint_at(paint, Bounds::point(*pos), *pos))
                .or(style.stroke)
                .unwrap_or(Rgba::rgb(0.45, 0.85, 1.0));
            polygon(v, &circle_points(*pos, DOT_RADIUS, 12), Wash::flat(color));
        }
        // No geometry: the text pipeline owns glyphs, and a formula has no
        // outline in the IR yet (see the module note).
        Item::Text { .. } | Item::Math { .. } | Item::Point { dot: false, .. } => {}
        // A rectangular window is a cut on every triangle; any other region is
        // drawn whole rather than guessed at, and the content shell refuses one
        // (`figure_check::reject_stand_ins`).
        Item::Clip { region, items } => {
            let saved = v.clip;
            if let Some(window) = rect_of(region) {
                v.clip = Some(match saved {
                    Some(outer) => intersect(outer, window),
                    None => window,
                });
            }
            for item in items {
                draw(v, item);
            }
            v.clip = saved;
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
    let area = bounds_of(&pts);
    let ink = ink_box(style, area);
    if let Some(fill) = style.fill
        && (fills_open || shape.closed)
    {
        let wash = Wash::fill(fill, area, ink, style.fading);
        if style.fillrule == FillRule::EvenOdd {
            even_odd(v, std::slice::from_ref(&pts), wash);
        } else {
            polygon(v, &pts, wash);
        }
    }
    if let Some(color) = style.stroke {
        strokes(
            v,
            &pts,
            shape.closed,
            style,
            Wash::solid(color, area, ink, style.fading),
        );
    }
    tips(v, &shape, style);
}

/// One item that is several subpaths: the pen lifts between them, and the fill
/// still counts the whole as one face, which is what `paths` asks for.
fn path_item(v: &mut Verts, subpaths: &[Subpath], style: &Style) {
    let runs: Vec<Vec<P>> = subpaths.iter().map(sample_sub).collect();
    let mut all = Vec::new();
    for run in &runs {
        all.extend_from_slice(run);
    }
    let area = bounds_of(&all);
    let ink = ink_box(style, area);
    if let Some(fill) = style.fill {
        let wash = Wash::fill(fill, area, ink, style.fading);
        if style.fillrule == FillRule::EvenOdd {
            even_odd(v, &runs, wash);
        } else {
            // Under the non-zero rule the pieces are drawn one at a time, which
            // is their union wherever they do not overlap.
            for run in &runs {
                polygon(v, run, wash);
            }
        }
    }
    if let Some(color) = style.stroke {
        let wash = Wash::solid(color, area, ink, style.fading);
        for (sub, run) in subpaths.iter().zip(&runs) {
            strokes(v, run, sub.closed, style, wash);
        }
    }
}

/// Fills a polygon by fanning from its first point. Rectangles, rounded
/// rectangles, circles and filled arcs — an arc plus its chord — are convex, so
/// the fan is exact. The one shape that is not convex has a branch of its own:
/// [`Item::Wedge`].
fn polygon(v: &mut Verts, pts: &[P], wash: Wash) {
    if pts.len() < 3 {
        return;
    }
    if wash.uniform() && v.clip.is_none() {
        let color = wash.plain();
        let first = v.push(pts[0], color);
        let mut prev = v.push(pts[1], color);
        for p in &pts[2..] {
            let next = v.push(*p, color);
            v.tri(first, prev, next);
            prev = next;
        }
        return;
    }
    let mut prev = pts[1];
    for p in &pts[2..] {
        v.area(pts[0], prev, *p, wash);
        prev = *p;
    }
}

/// Fills the band between two polylines of equal length: one quad per pair of
/// steps. This is how an annular sector is triangulated without a general
/// polygon triangulator — the shape is a strip, so it needs none.
fn strip(v: &mut Verts, outside: &[P], inside: &[P], wash: Wash) {
    for pair in 0..outside.len().saturating_sub(1) {
        let (o0, o1) = (outside[pair], outside[pair + 1]);
        let (i0, i1) = (inside[pair], inside[pair + 1]);
        v.quad([o0, o1, i1, i0], wash);
    }
}

/// Fills one face by the even-odd rule, as SVG does for `fill-rule="evenodd"`.
///
/// A mesh draws triangles and has no rule of its own, so the rule is evaluated
/// here: the face is walked in one-pixel rows, every boundary crossing counted,
/// and the inside of alternate pairs inked. Rows are finer than a drawn edge
/// needs, which is what lets a hole come out as a hole.
fn even_odd(v: &mut Verts, runs: &[Vec<P>], wash: Wash) {
    let mut low = f32::MAX;
    let mut high = f32::MIN;
    for run in runs {
        for p in run {
            low = low.min(p.y);
            high = high.max(p.y);
        }
    }
    if high <= low || !high.is_finite() || !low.is_finite() {
        return;
    }
    let rows = ((high - low).ceil() as usize).clamp(1, 4096);
    let step = (high - low) / rows as f32;
    for row in 0..rows {
        let y = low + (row as f32 + 0.5) * step;
        let mut xs: Vec<f32> = Vec::new();
        for run in runs {
            let n = run.len();
            for i in 0..n {
                let a = run[i];
                let b = run[(i + 1) % n];
                if (a.y <= y) == (b.y <= y) {
                    continue;
                }
                let t = (y - a.y) / (b.y - a.y);
                xs.push(a.x + (b.x - a.x) * t);
            }
        }
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        for pair in xs.chunks_exact(2) {
            let (x0, x1) = (pair[0], pair[1]);
            if x1 - x0 > 1e-4 {
                v.quad(
                    [
                        P::new(x0, y - step * 0.5),
                        P::new(x1, y - step * 0.5),
                        P::new(x1, y + step * 0.5),
                        P::new(x0, y + step * 0.5),
                    ],
                    wash,
                );
            }
        }
    }
}

/// Strokes a polyline: one quad per segment, a wedge or disc at every corner,
/// and a cap on each free end.
fn path(v: &mut Verts, pts: &[P], closed: bool, wash: Wash, style: &Style) {
    let width = style.width.max(0.3);
    let runs = match style.dash {
        Some(dash) => chop(pts, closed, dash),
        None => vec![pts.to_vec()],
    };
    // A dashed path has free ends even when the path closes: each dash is its
    // own run, and only an undashed closing walks back to its first point.
    let round_trip = closed && style.dash.is_none();
    for run in &runs {
        let mut walk = run.clone();
        if round_trip && walk.len() > 1 {
            walk.push(walk[0]);
        }
        if !round_trip {
            walk = stretch(&walk, width, style.cap);
        }
        for pair in walk.windows(2) {
            segment(v, pair[0], pair[1], wash, width);
        }
        if !round_trip && style.cap == Cap::Round {
            for end in [run.first(), run.last()].into_iter().flatten() {
                polygon(v, &circle_points(*end, width * 0.5, 12), wash);
            }
        }
        joints(v, run, round_trip, wash, style, width);
    }
}

/// Strokes a line through every style's second pass when it is doubled.
///
/// TikZ's `double` draws the same path twice: first at `2 * width + core` in
/// the line's own colour, then at the core's width in the second colour, which
/// leaves one line width of border on each side (`svg.rs::put`).
fn strokes(v: &mut Verts, pts: &[P], closed: bool, style: &Style, wash: Wash) {
    let Some(core) = style.double else {
        return path(v, pts, closed, wash, style);
    };
    let core_w = style.core.unwrap_or(style.width);
    let mut border = *style;
    border.width = style.width * 2.0 + core_w;
    path(v, pts, closed, wash, &border);
    let mut hollow = *style;
    hollow.width = core_w;
    path(
        v,
        pts,
        closed,
        Wash::solid(core, wash.area, wash.ink, wash.fading),
        &hollow,
    );
}

/// Fills the corner between two segment quads: the miter's spike, a bevelled
/// flat, or a disc, as `join=` asks. A spike longer than `miterlimit` line
/// widths is bevelled, which is SVG's ceiling too.
fn joints(
    v: &mut Verts,
    run: &[P],
    closed: bool,
    wash: Wash,
    style: &Style,
    width: f32,
) {
    let n = run.len();
    if n < 3 {
        return;
    }
    let half = width * 0.5;
    let dir = |a: P, b: P| {
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let len = (dx * dx + dy * dy).sqrt();
        if len < 1e-6 {
            None
        } else {
            Some(P::new(dx / len, dy / len))
        }
    };
    let count = if closed { n } else { n - 2 };
    for k in 0..count {
        let i = if closed { k } else { k + 1 };
        let Some(incoming) = dir(run[(i + n - 1) % n], run[i]) else {
            continue;
        };
        let Some(outgoing) = dir(run[i], run[(i + 1) % n]) else {
            continue;
        };
        corner(v, run[i], incoming, outgoing, half, wash, style);
    }
}

/// One corner, from the outer edges of the two segments that meet at `p`.
fn corner(v: &mut Verts, p: P, d1: P, d2: P, half: f32, wash: Wash, style: &Style) {
    let cross = d1.x * d2.y - d1.y * d2.x;
    if cross.abs() < 1e-6 {
        return;
    }
    // The bend's outside is the side the path turns away from: a left turn
    // leaves the notch on its right.
    let side = if cross > 0.0 { -1.0 } else { 1.0 };
    let outer = |d: P| P::new(-d.y * side * half, d.x * side * half);
    let (n1, n2) = (outer(d1), outer(d2));
    let a = P::new(p.x + n1.x, p.y + n1.y);
    let b = P::new(p.x + n2.x, p.y + n2.y);
    match style.join {
        Join::Bevel => v.area(p, a, b, wash),
        Join::Round => {
            let from = n1.y.atan2(n1.x).to_degrees();
            let mut turn = n2.y.atan2(n2.x).to_degrees() - from;
            while turn > 180.0 {
                turn -= 360.0;
            }
            while turn < -180.0 {
                turn += 360.0;
            }
            let arc = arc_points(p, half, from, turn);
            for pair in arc.windows(2) {
                v.area(p, pair[0], pair[1], wash);
            }
        }
        Join::Miter => {
            // Where the two outer edges would cross: `p + n1 + t·d1`.
            let (rx, ry) = (n2.x - n1.x, n2.y - n1.y);
            let t = (rx * d2.y - ry * d2.x) / cross;
            let spike = P::new(p.x + n1.x + d1.x * t, p.y + n1.y + d1.y * t);
            let reach = (spike.x - p.x).hypot(spike.y - p.y);
            if reach / (2.0 * half) > style.miterlimit {
                v.area(p, a, b, wash);
                return;
            }
            v.area(p, a, spike, wash);
            v.area(p, spike, b, wash);
        }
    }
}

/// Extends a run's two free ends by half the pen, which is `cap=rect` — SVG's
/// `square`. The middle of each end is what moves; the width does not.
fn stretch(pts: &[P], width: f32, cap: Cap) -> Vec<P> {
    if cap != Cap::Rect || pts.len() < 2 {
        return pts.to_vec();
    }
    let mut out = pts.to_vec();
    let n = out.len();
    let end = |a: P, b: P| {
        let (dx, dy) = (a.x - b.x, a.y - b.y);
        let len = (dx * dx + dy * dy).sqrt();
        if len < 1e-6 {
            a
        } else {
            P::new(a.x + dx / len * width * 0.5, a.y + dy / len * width * 0.5)
        }
    };
    let first = end(out[0], out[1]);
    let last = end(out[n - 1], out[n - 2]);
    out[0] = first;
    out[n - 1] = last;
    out
}

/// A clip window as a box, when it is one: a rectangle. Other regions are not
/// guessed at.
fn rect_of(item: &Item) -> Option<Bounds> {
    match item {
        Item::Rect { min, max, .. } => Some(Bounds {
            min: P::new(min.x.min(max.x), min.y.min(max.y)),
            max: P::new(min.x.max(max.x), min.y.max(max.y)),
        }),
        _ => None,
    }
}

/// The overlap of two windows.
fn intersect(a: Bounds, b: Bounds) -> Bounds {
    Bounds {
        min: P::new(a.min.x.max(b.min.x), a.min.y.max(b.min.y)),
        max: P::new(a.max.x.min(b.max.x), a.max.y.min(b.max.y)),
    }
}

/// Cuts a convex polygon (a triangle) to a window: Sutherland–Hodgman, one
/// half-plane per side. The result is convex, so it can be fanned again.
fn clip_polygon(poly: &[P], win: Bounds) -> Vec<P> {
    let mut out = poly.to_vec();
    out = half(&out, |p| p.x >= win.min.x, |a, b| meet_x(a, b, win.min.x));
    out = half(&out, |p| p.x <= win.max.x, |a, b| meet_x(a, b, win.max.x));
    out = half(&out, |p| p.y >= win.min.y, |a, b| meet_y(a, b, win.min.y));
    out = half(&out, |p| p.y <= win.max.y, |a, b| meet_y(a, b, win.max.y));
    out
}

/// One side of that walk: keep the inside points and the crossings.
fn half(poly: &[P], inside: impl Fn(P) -> bool, meet: impl Fn(P, P) -> P) -> Vec<P> {
    let mut out = Vec::with_capacity(poly.len() + 1);
    let n = poly.len();
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        let (ia, ib) = (inside(a), inside(b));
        if ia {
            out.push(a);
        }
        if ia != ib {
            out.push(meet(a, b));
        }
    }
    out
}

/// Where the segment `a`–`b` crosses the vertical line `x`.
fn meet_x(a: P, b: P, x: f32) -> P {
    let t = (x - a.x) / (b.x - a.x);
    P::new(x, a.y + (b.y - a.y) * t)
}

/// Where it crosses the horizontal line `y`.
fn meet_y(a: P, b: P, y: f32) -> P {
    let t = (y - a.y) / (b.y - a.y);
    P::new(a.x + (b.x - a.x) * t, y)
}

/// The midpoint of two points.
fn mid(a: P, b: P) -> P {
    P::new((a.x + b.x) * 0.5, (a.y + b.y) * 0.5)
}

/// The longest edge of a triangle.
fn longest(a: P, b: P, c: P) -> f32 {
    let ab = (b.x - a.x).hypot(b.y - a.y);
    let bc = (c.x - b.x).hypot(c.y - b.y);
    let ca = (a.x - c.x).hypot(a.y - c.y);
    ab.max(bc).max(ca)
}

/// One subpath of an [`Item::Path`] as a polyline, its start included.
fn sample_sub(sub: &Subpath) -> Vec<P> {
    let mut pts = vec![sub.start];
    let mut cur = sub.start;
    for seg in &sub.segs {
        match *seg {
            Seg::Line(to) => {
                pts.push(to);
                cur = to;
            }
            Seg::Curve { c1, c2, to } => {
                pts.extend(flatten(cur, c1, c2, to).into_iter().skip(1));
                cur = to;
            }
        }
    }
    pts
}

/// One straight piece of a stroke, as a quad of `width` centred on the segment.
fn segment(v: &mut Verts, a: P, b: P, wash: Wash, width: f32) {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len = (dx * dx + dy * dy).sqrt();
    if len < 1e-4 {
        // A degenerate segment would produce a zero-area quad; a dot is what
        // the caller meant.
        polygon(v, &circle_points(a, width * 0.5, 10), wash);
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
        wash,
    );
}

/// Strokes a closed point ring as a band between `r - w/2` and `r + w/2`.
fn ring(v: &mut Verts, pts: &[P], wash: Wash, width: f32) {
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
            wash,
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
            polygon(v, pts, Wash::flat(color));
        }
    }
    if let Some(pen) = tips::pen(tip, style) {
        let color = tip
            .ink
            .or(style.stroke)
            .or_else(|| style.fill.map(|paint| paint.at(0.5)))
            .unwrap_or(Rgba::rgb(0.0, 0.0, 0.0));
        let mut pen_style = *style;
        pen_style.width = pen;
        pen_style.dash = None;
        pen_style.cap = if tip.cap_round { Cap::Round } else { Cap::Butt };
        for (pts, closed) in &pieces {
            path(v, pts, *closed, Wash::flat(color), &pen_style);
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
        TipFill::Ink => tip
            .ink
            .or(style.stroke)
            .or_else(|| style.fill.map(|paint| paint.at(0.5))),
        TipFill::Path => style.fill.map(|paint| paint.at(0.5)).or(style.stroke),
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
    use helixlang::{Bounds, Figure};

    fn mesh(figure: &Figure) -> Mesh {
        mesh_of(&figure.items)
    }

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

    fn indices_of(mesh: &Mesh) -> Vec<u32> {
        match mesh.indices() {
            Some(Indices::U32(list)) => list.clone(),
            _ => Vec::new(),
        }
    }

    fn colors(mesh: &Mesh) -> Vec<[f32; 4]> {
        match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
            Some(bevy::mesh::VertexAttributeValues::Float32x4(list)) => list.clone(),
            _ => Vec::new(),
        }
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

    /// A clip is a cut, not a hint: every vertex of what it holds lands inside
    /// the window, and the part of a mark that hangs out is gone.
    #[test]
    fn a_clip_cuts_the_items_it_holds() {
        let fig = figure(vec![Item::Clip {
            region: Box::new(Item::Rect {
                min: P::new(0.0, 0.0),
                max: P::new(5.0, 10.0),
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
        let mesh = mesh(&fig);
        let points = positions(&mesh);
        assert!(!points.is_empty(), "the visible half is still ink");
        assert!(
            points.iter().all(|p| p[0] <= 5.0 + 1e-3),
            "a vertex escaped the window: {points:?}"
        );
        assert!(
            points.iter().any(|p| (p[0] - 5.0).abs() < 1e-3),
            "the cut edge is missing: {points:?}"
        );
    }

    /// A linear ramp is read at the vertices, and black-to-white down a box is
    /// two different colours at its two ends.
    #[test]
    fn a_gradient_is_sampled_at_the_vertices() {
        let fig = figure(vec![Item::Rect {
            min: P::new(0.0, 0.0),
            max: P::new(40.0, 20.0),
            radius: 0.0,
            style: Style {
                fill: Some(Paint::Shade {
                    top: Rgba::rgb(0.0, 0.0, 0.0),
                    bottom: Rgba::rgb(1.0, 1.0, 1.0),
                    angle: 0.0,
                }),
                ..Style::default()
            },
        }]);
        let colors = colors(&mesh(&fig));
        let lowest = colors.iter().map(|c| c[0]).fold(f32::MAX, f32::min);
        let highest = colors.iter().map(|c| c[0]).fold(f32::MIN, f32::max);
        assert!(lowest < 0.01, "the top of the ramp is not black: {lowest}");
        assert!(highest > 0.9, "the bottom is not white: {highest}");
    }

    /// `cap=rect` carries the line half a pen past each end, which is what
    /// makes two abutting strokes look like one.
    #[test]
    fn a_rect_cap_reaches_half_a_width_past_the_end() {
        let fig = figure(vec![Item::Line {
            pts: vec![P::new(0.0, 0.0), P::new(20.0, 0.0)],
            closed: false,
            style: Style {
                cap: Cap::Rect,
                ..stroke(Color::WHITE, 4.0)
            },
        }]);
        let xs: Vec<f32> = positions(&mesh(&fig)).iter().map(|p| p[0]).collect();
        let low = xs.iter().copied().fold(f32::MAX, f32::min);
        let high = xs.iter().copied().fold(f32::MIN, f32::max);
        assert!((low + 2.0).abs() < 1e-3, "start at {low}, wanted -2");
        assert!((high - 22.0).abs() < 1e-3, "end at {high}, wanted 22");
    }

    /// A corner is filled, not left with the notch two separate quads make.
    #[test]
    fn a_join_fills_the_corner() {
        let fig = figure(vec![Item::Line {
            pts: vec![P::new(0.0, 0.0), P::new(20.0, 0.0), P::new(20.0, 20.0)],
            closed: false,
            style: stroke(Color::WHITE, 4.0),
        }]);
        let points = positions(&mesh(&fig));
        assert!(
            points.len() > 8,
            "two quads alone leave a notch: {points:?}"
        );
        // The miter's spike reaches the outside corner of a left turn, which
        // is down and to the right of the vertex.
        assert!(
            points
                .iter()
                .any(|p| (p[0] - 22.0).abs() < 1e-3 && (p[1] + 2.0).abs() < 1e-3),
            "no miter point: {points:?}"
        );
    }

    /// A doubled stroke is two passes: the border at the full width, the core
    /// narrower and in its own colour.
    #[test]
    fn a_doubled_stroke_inks_both_passes() {
        let fig = figure(vec![Item::Line {
            pts: vec![P::new(0.0, 0.0), P::new(20.0, 0.0)],
            closed: false,
            style: Style {
                double: Some(Rgba::rgb(0.0, 0.0, 1.0)),
                stroke: Some(Rgba::rgb(1.0, 0.0, 0.0)),
                width: 2.0,
                ..Style::default()
            },
        }]);
        let colors = colors(&mesh(&fig));
        assert!(colors.iter().any(|c| c[0] > 0.9 && c[2] < 0.1), "no border");
        assert!(colors.iter().any(|c| c[2] > 0.9 && c[0] < 0.1), "no core");
    }

    /// `evenodd` counts every boundary, so an inner square punched out of an
    /// outer one leaves the hole empty: the ink's area is the difference.
    #[test]
    fn an_even_odd_fill_leaves_its_hole_empty() {
        let square = |min: f32, max: f32| {
            helixlang::Subpath::new(
                P::new(min, min),
                vec![
                    Seg::Line(P::new(max, min)),
                    Seg::Line(P::new(max, max)),
                    Seg::Line(P::new(min, max)),
                ],
                true,
            )
        };
        let fig = figure(vec![Item::Path {
            subpaths: vec![square(0.0, 10.0), square(4.0, 6.0)],
            style: Style {
                fill: Some(Paint::Solid(Rgba::rgb(1.0, 1.0, 1.0))),
                fillrule: FillRule::EvenOdd,
                ..Style::default()
            },
        }]);
        let mesh = mesh(&fig);
        let points = positions(&mesh);
        let area: f32 = indices_of(&mesh)
            .chunks_exact(3)
            .map(|t| {
                let a = points[t[0] as usize];
                let b = points[t[1] as usize];
                let c = points[t[2] as usize];
                ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs()
                    * 0.5
            })
            .sum();
        assert!((area - 96.0).abs() < 1.0, "area {area}, wanted 96");
    }

    /// A fading is the item thinning out: the side it names is gone, the far
    /// side keeps its ink.
    #[test]
    fn a_fading_thins_towards_its_side() {
        let fade = Fading::Side {
            side: helixlang::Side::South,
            angle: 0.0,
        };
        let fig = figure(vec![Item::Rect {
            min: P::new(0.0, 0.0),
            max: P::new(20.0, 20.0),
            radius: 0.0,
            style: Style {
                fill: Some(Paint::Solid(Rgba::rgb(1.0, 1.0, 1.0))),
                fading: Some(fade),
                ..Style::default()
            },
        }]);
        let mesh = mesh(&fig);
        let points = positions(&mesh);
        let colors = colors(&mesh);
        let at = |y: f32| {
            points
                .iter()
                .zip(&colors)
                .find(|(p, _)| (p[1] - y).abs() < 1e-3)
                .map(|(_, c)| c[3])
        };
        assert!(at(20.0).is_some_and(|a| a > 0.99), "top edge is not opaque");
        assert!(at(0.0).is_some_and(|a| a < 0.01), "bottom edge is not gone");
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
