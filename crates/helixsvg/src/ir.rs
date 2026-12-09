//! Figure IR: a flat list of items in absolute, y-up logical pixels.
//!
//! Everything the renderer and the SVG writer see goes through this module.
//! Nothing here knows about Bevy, about the DSL, or about LaTeX — a `Math`
//! item carries the source string only so the writer can ask the typesetter
//! for a second pass.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::font::{Face, Font};

/// A point in logical pixels, y up.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct P {
    /// Horizontal coordinate.
    pub x: f32,
    /// Vertical coordinate, pointing up.
    pub y: f32,
}

impl P {
    /// Builds a point.
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    /// Shifts the point by `(dx, dy)`.
    pub const fn shifted(self, dx: f32, dy: f32) -> Self {
        Self::new(self.x + dx, self.y + dy)
    }
}

/// An sRGB colour with straight alpha, all channels in `0..=1`.
///
/// The numbers mirror `helixplay-app`'s `theme.rs`; the crate boundary forbids
/// reaching into the app for them.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rgba {
    /// Red.
    pub r: f32,
    /// Green.
    pub g: f32,
    /// Blue.
    pub b: f32,
    /// Alpha, `1.0` for opaque.
    pub a: f32,
}

impl Rgba {
    /// Opaque colour from three channels.
    pub const fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    /// Colour from four channels.
    pub const fn with_alpha(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    /// `#rrggbb` when opaque, `#rrggbbaa` otherwise.
    pub fn hex(self) -> String {
        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        if self.a >= 1.0 {
            format!("#{:02x}{:02x}{:02x}", q(self.r), q(self.g), q(self.b))
        } else {
            format!(
                "#{:02x}{:02x}{:02x}{:02x}",
                q(self.r),
                q(self.g),
                q(self.b),
                q(self.a)
            )
        }
    }
}

/// Horizontal anchor of a text or math box. Vertical placement is always the
/// baseline: centring on the box would misalign formulas that have depth.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Anchor {
    /// Left edge sits on the given point.
    West,
    /// Box is centred on the given point.
    Center,
    /// Right edge sits on the given point.
    East,
}

/// Where an arrow head goes on a polyline.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arrow {
    /// No heads.
    No,
    /// Head at the first point.
    Start,
    /// Head at the last point.
    End,
    /// Heads at both ends.
    Both,
}

/// How the open ends of a stroke are closed off.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cap {
    /// Square end, stops exactly at the point.
    Butt,
    /// Half disc past the point.
    Round,
}

/// Style of a stroked or filled shape.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    /// Stroke colour, `None` for no outline.
    pub stroke: Option<Rgba>,
    /// Fill colour, `None` for an open shape.
    pub fill: Option<Rgba>,
    /// Stroke width in logical pixels.
    pub width: f32,
    /// Dash and gap lengths, `None` for a solid line.
    pub dash: Option<(f32, f32)>,
    /// Arrow heads.
    pub arrow: Arrow,
    /// End caps.
    pub cap: Cap,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            stroke: None,
            fill: None,
            width: 1.0,
            dash: None,
            arrow: Arrow::No,
            cap: Cap::Butt,
        }
    }
}

/// Which of TeX's two formula styles a formula is set in.
///
/// The symbols are the same size either way; what changes is the inside. In
/// `Inline`, a fraction's numerator and denominator drop a script level and a
/// `\sum`'s limits sit to the right of it — that is what keeps a formula from
/// growing sideways and vertically when it shares a line with prose. In
/// `Display`, they get the room TeX gives a formula that stands alone.
///
/// The default is `Display`, which is the opposite of TeX's own default and
/// deliberate: a figure has no lines of prose to sit inside, so a formula here
/// is almost always a thing standing on its own. `Inline` is for the case that
/// does look like a line — a label set beside a value, where the formula has to
/// keep the height of the text next to it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MathStyle {
    /// TeX's display style: full-size fractions, limits stacked over and under.
    #[default]
    Display,
    /// TeX's text style: smaller fractions, limits pushed to the side.
    Inline,
}

/// Metrics of a typeset formula, in logical pixels.
#[derive(Clone, Copy, Debug, Default)]
pub struct MathBox {
    /// Advance width from the left edge of the box.
    pub width: f32,
    /// Height above the baseline.
    pub ascent: f32,
    /// Depth below the baseline.
    pub descent: f32,
}

/// One segment of an outline, in the formula's own frame.
#[derive(Clone, Copy, Debug)]
pub enum PathCmd {
    /// Start a new contour.
    Move(P),
    /// Straight to.
    Line(P),
    /// Quadratic with the given control point.
    Quad(P, P),
    /// Cubic with two control points.
    Cubic(P, P, P),
    /// Close the contour back to its start.
    Close,
}

/// One drawing instruction of a typeset formula, relative to its baseline
/// origin (y up, logical pixels).
///
/// This is deliberately **not** a general path type: it is the closed set of
/// things a formula is made of. Anything else the typesetter produces is a
/// reason to extend this enum, not to widen [`Item`].
#[derive(Clone, Debug)]
pub enum MathPart {
    /// One glyph, placed by its own baseline origin.
    Glyph {
        /// Baseline origin of the glyph.
        at: P,
        /// Em size of the glyph: the formula's size times the script scale.
        size: f32,
        /// Face, as the typesetter names it (`Main-Regular`, `Math-Italic`, …).
        face: String,
        /// The character to draw from that face.
        ch: char,
        /// Colour.
        color: Rgba,
    },
    /// A horizontal rule (fraction bar, `\bar`), centred on `at.y`.
    Rule {
        /// Left end, on the rule's centre line.
        at: P,
        /// Length.
        width: f32,
        /// Thickness.
        thickness: f32,
        /// Colour.
        color: Rgba,
    },
    /// A filled box.
    Rect {
        /// Bottom-left corner.
        at: P,
        /// Width and height.
        size: P,
        /// Colour.
        color: Rgba,
    },
    /// An outline: radicals and stretchy delimiters.
    Path {
        /// Contours, in the formula's frame.
        cmds: Vec<PathCmd>,
        /// Fill the outline, or stroke it.
        fill: bool,
        /// Stroke width, used when `fill` is false.
        width: f32,
        /// Colour.
        color: Rgba,
    },
}

/// One drawing instruction.
#[derive(Clone, Debug)]
pub enum Item {
    /// Open or closed polyline.
    Line {
        /// Vertices in order.
        pts: Vec<P>,
        /// Whether the last point joins the first.
        closed: bool,
        /// Stroke and fill.
        style: Style,
    },
    /// Cubic Bézier from `p0` to `p3`.
    Curve {
        /// Start point.
        p0: P,
        /// First control point.
        c1: P,
        /// Second control point.
        c2: P,
        /// End point.
        p3: P,
        /// Stroke and fill.
        style: Style,
    },
    /// Circular arc, counter-clockwise from `from` to `to`.
    Arc {
        /// Centre.
        center: P,
        /// Radius.
        r: f32,
        /// Start angle in degrees.
        from: f32,
        /// End angle in degrees, folded to `from + span` with `span` in
        /// `0..360` — an arc never turns a full circle (see the compiler's
        /// `arc_span`), so one span describes it for every backend.
        to: f32,
        /// Stroke and fill.
        style: Style,
    },
    /// Annular sector: the ring between two radii, one arc to the other.
    ///
    /// Its own item rather than a closed `Line`, because the shape is **not**
    /// convex: a fan from one vertex fills the space between the two arcs,
    /// which is exactly the part that must stay empty. A wheel, a donut chart
    /// and a progress ring are all this shape.
    Wedge {
        /// Centre of both arcs.
        center: P,
        /// Inner radius.
        inner: f32,
        /// Outer radius.
        outer: f32,
        /// Start angle in degrees, counter-clockwise.
        from: f32,
        /// End angle in degrees, counter-clockwise, folded to `from + span`
        /// with `span` in `0..360`.
        to: f32,
        /// Stroke and fill. `fill` paints the ring, `stroke` its outline.
        style: Style,
    },
    /// Axis-aligned rectangle with an optional corner radius.
    Rect {
        /// Lower-left corner.
        min: P,
        /// Upper-right corner.
        max: P,
        /// Corner radius, `0.0` for square corners.
        radius: f32,
        /// Stroke and fill.
        style: Style,
    },
    /// Circle.
    Circle {
        /// Centre.
        center: P,
        /// Radius.
        r: f32,
        /// Stroke and fill.
        style: Style,
    },
    /// Run of text, set on its baseline.
    Text {
        /// Baseline point, on the anchor edge.
        pos: P,
        /// Which horizontal edge `pos` refers to.
        anchor: Anchor,
        /// The string.
        text: String,
        /// Font size in logical pixels.
        size: f32,
        /// Colour.
        color: Rgba,
        /// Which face the run is set in: prose, or the monospaced one for
        /// numbers and residues.
        face: Face,
        /// How far the run is turned, in degrees counter-clockwise, about the
        /// middle of its own box. `0.0` for an upright run, which is almost
        /// every run: this is for labels that read along a radius.
        rotate: f32,
    },
    /// Formula set by the math engine.
    ///
    /// `latex` is kept so the writer can ask the engine for the same box a
    /// second time; `metrics` is what the layout pass already measured, so
    /// nothing downstream has to typeset anything to place the box; `parts`
    /// is the same formula broken into drawable pieces, for renderers that
    /// position each glyph themselves (and for lighting one of them up).
    Math {
        /// Baseline point, on the anchor edge.
        pos: P,
        /// Which horizontal edge `pos` refers to.
        anchor: Anchor,
        /// LaTeX source, handed over verbatim.
        latex: String,
        /// Font size in logical pixels.
        size: f32,
        /// Colour.
        color: Rgba,
        /// Display or inline.
        style: MathStyle,
        /// Measured box.
        metrics: MathBox,
        /// Drawable pieces, in the formula's own frame.
        parts: Vec<MathPart>,
    },
    /// Named position. Draws nothing unless `dot` is set.
    Point {
        /// Location.
        pos: P,
        /// Name, for later references.
        name: String,
        /// Draw a small disc at the point.
        dot: bool,
        /// Stroke and fill, used only when `dot` is set.
        style: Style,
    },
}

/// Axis-aligned bounds of everything visible.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    /// Lower-left corner.
    pub min: P,
    /// Upper-right corner.
    pub max: P,
}

impl Default for Bounds {
    fn default() -> Self {
        Self::ORIGIN
    }
}

impl Bounds {
    /// Bounds of a single point.
    pub const fn point(p: P) -> Self {
        Self { min: p, max: p }
    }

    /// Degenerate bounds at the origin, for `Figure::default`.
    pub const ORIGIN: Self = Self {
        min: P::new(0.0, 0.0),
        max: P::new(0.0, 0.0),
    };

    /// Grows the bounds so they contain `p`.
    pub fn include(&mut self, p: P) {
        self.min.x = self.min.x.min(p.x);
        self.min.y = self.min.y.min(p.y);
        self.max.x = self.max.x.max(p.x);
        self.max.y = self.max.y.max(p.y);
    }

    /// Width and height.
    pub fn size(&self) -> (f32, f32) {
        (self.max.x - self.min.x, self.max.y - self.min.y)
    }
}

/// A compiled figure.
#[derive(Clone, Debug)]
pub struct Figure {
    /// Drawing order: later items sit on top.
    pub items: Vec<Item>,
    /// Named points, kept for tests and for callers that need to line things up.
    pub names: BTreeMap<String, P>,
    /// Bounds of every visible item.
    pub bounds: Bounds,
    /// Where a new layer begins, as indices into `items`. Ascending, never 0.
    ///
    /// A layer is a stack of items that has to be drawn as a unit against
    /// everything outside it — a grid under the bars, a rule over them. The
    /// figure does not say at what depth each layer sits: that is the scene's
    /// knowledge, because it is the scene that knows what shares the screen
    /// with the drawing. Empty for a file that never says `layer`, which is
    /// almost every file.
    pub splits: Vec<usize>,
    /// The numbers the file defined for itself, by the name it gave them.
    ///
    /// `let ring0_in = $( 0.100 * $radius );` is a decision the *drawing* made:
    /// where a band starts, how tall a row is. A caller that has to agree with
    /// the picture — a hit test on a wheel, say — should ask the picture rather
    /// than keep a second copy of the number, so the table comes back with the
    /// figure. Only this file's own `let`s are here: the font's metrics and the
    /// caller's bag are not the page's, and a caller reading one back would be
    /// reading its own handwriting.
    pub lets: BTreeMap<String, crate::vars::Var>,
    /// The face every run in this figure was measured in.
    ///
    /// The bounds and any later width are read in it, so the drawing and its
    /// measurements never disagree about how wide a word is.
    pub font: Arc<Font>,
}

impl Default for Figure {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            names: BTreeMap::new(),
            bounds: Bounds::default(),
            splits: Vec::new(),
            lets: BTreeMap::new(),
            font: Font::builtin_arc(),
        }
    }
}

impl Figure {
    /// Wide and tall the figure is, in logical pixels.
    pub fn size(&self) -> (f32, f32) {
        self.bounds.size()
    }

    /// The number the file bound to `name` for itself, if it bound one.
    ///
    /// A caller that asks for a name the file never defined — or defined as a
    /// run of them, or as a word — gets `None` and has to decide what that
    /// means. It is deliberately not a panic and not a zero: a missing number
    /// is the caller's assumption being wrong, and only the caller can say
    /// whether that is a build bug or a state the screen may be in.
    pub fn number(&self, name: &str) -> Option<f64> {
        match self.lets.get(name) {
            Some(crate::vars::Var::Num(n)) => Some(*n),
            _ => None,
        }
    }

    /// The drawing cut into layers, back to front.
    ///
    /// One slice for a file with no `layer` statements, so a caller that does
    /// not care about layers can keep treating the figure as one stack.
    pub fn layers(&self) -> Vec<&[Item]> {
        let mut out = Vec::with_capacity(self.splits.len() + 1);
        let mut from = 0;
        for &at in &self.splits {
            out.push(&self.items[from..at]);
            from = at;
        }
        out.push(&self.items[from..]);
        out
    }
}
