//! Backend-neutral geometry for one path.
//!
//! An [`Item`] is the data; a [`Path`] is a derived view of it: segments, length,
//! and a point with a tangent at any fraction of the arc. The SVG writer, the
//! screen renderer and the future PDF writer all take their points and
//! directions from here instead of interpreting arcs and curves themselves.
//!
//! Everything is in source coordinates — y up, like the IR. A consumer that
//! flips the axis does so once, at its own boundary (`svg.rs`'s `head` is the
//! only flip for that channel); nothing here knows about the flip.

use crate::ir::{Item, P};

/// Samples used to measure a cubic Bézier and to invert its arc length.
const CUBIC_STEPS: usize = 64;

/// Step into a cubic whose first derivative is zero at the point asked about,
/// to read the heading of the term that carries it. Only a direction is wanted;
/// the step never enters length or position.
const CUBIC_PROBE: f32 = 0.01;

/// Half the width of an arrow head, as a fraction of its length.
///
/// A head shape has two numbers, this one and [`head_len`]; both backends read
/// them from here. `0.42` was the screen's value, the one looked at most often,
/// not a number either reference project dictates.
pub const ARROW_HEAD_HALF: f32 = 0.42;

/// How long an arrow head is on a stroke of this width: `6 + 2·width`, a little
/// longer than the stroke is wide so the head still reads on a thick line.
pub fn head_len(width: f32) -> f32 {
    6.0 + 2.0 * width
}

/// One segment of a path, in source coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seg {
    /// Straight from `a` to `b`.
    Line {
        /// Start.
        a: P,
        /// End.
        b: P,
    },
    /// Cubic Bézier from `p0` to `p3`.
    Cubic {
        /// Start.
        p0: P,
        /// First control point.
        c1: P,
        /// Second control point.
        c2: P,
        /// End.
        p3: P,
    },
    /// Circular arc, from `from` through `sweep` degrees. A positive sweep turns
    /// counter-clockwise, a negative one clockwise; a source `arc` statement
    /// always resolves to a non-negative sweep, only a `wedge`'s inner arc is
    /// negative.
    Arc {
        /// Centre.
        center: P,
        /// Radius.
        r: f32,
        /// Angle of the start point, in degrees.
        from: f32,
        /// Signed turn in degrees.
        sweep: f32,
    },
}

/// A path as segments, plus the one edge that closes it.
#[derive(Clone, Debug, PartialEq)]
pub struct Path {
    /// Segments in travel order.
    pub segs: Vec<Seg>,
    /// Whether there is one more implicit segment from the last point back to
    /// the first. A zero-length closing edge is skipped by [`at`].
    pub closed: bool,
}

/// A point on a path and the unit tangent there.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    /// The point.
    pub p: P,
    /// Unit tangent in the direction of travel.
    pub tangent: (f32, f32),
}

/// One end of an open path, ready for an arrow head.
///
/// Source coordinates, y up, like every point in the IR. The size of the head
/// is not here — it comes from the stroke width through [`head_len`], and the
/// half width is [`ARROW_HEAD_HALF`].
#[derive(Clone, Copy, Debug)]
pub struct End {
    /// The point the head points at.
    pub tip: P,
    /// Unit vector from the base of the head to its tip, pointing out of the
    /// path. `tip - dir * size` is the base of a head of that size.
    pub dir: (f32, f32),
}

/// Both ends of an open path. `arrow_ends` either gives both or neither: there
/// is no path with only one end, so neither field is optional.
#[derive(Clone, Copy, Debug)]
pub struct Ends {
    /// The start, pointing away from the path.
    pub start: End,
    /// The end, pointing away from the path.
    pub end: End,
}

/// Resolves an item into segments, or `None` for the items with no stroke
/// geometry (`point`, `text`, `math`).
///
/// The start of the returned path is its `t = 0`: for a rounded rectangle that
/// is `(max.x - r, min.y)`, for a square one `(min.x, min.y)`, for a circle
/// `(center.x + r, center.y)`. Labels placed along a path will depend on it.
pub fn resolve(item: &Item) -> Option<Path> {
    let path = match item {
        Item::Line { pts, closed, .. } => Path {
            segs: pts
                .windows(2)
                .map(|w| Seg::Line { a: w[0], b: w[1] })
                .collect(),
            closed: *closed,
        },
        Item::Curve { p0, c1, c2, p3, .. } => Path {
            segs: vec![Seg::Cubic {
                p0: *p0,
                c1: *c1,
                c2: *c2,
                p3: *p3,
            }],
            closed: false,
        },
        Item::Arc {
            center,
            r,
            from,
            to,
            ..
        } => Path {
            segs: vec![Seg::Arc {
                center: *center,
                r: *r,
                from: *from,
                sweep: sweep_of(*from, *to),
            }],
            closed: false,
        },
        // The outline is outer arc, the radial edge at `to`, the inner arc
        // running back, and the radial edge at `from` supplied by `closed`.
        Item::Wedge {
            center,
            inner,
            outer,
            from,
            to,
            ..
        } => {
            let span = (to - from).rem_euclid(360.0);
            Path {
                segs: vec![
                    Seg::Arc {
                        center: *center,
                        r: *outer,
                        from: *from,
                        sweep: span,
                    },
                    Seg::Line {
                        a: on_circle(*center, *outer, *from + span),
                        b: on_circle(*center, *inner, *to),
                    },
                    Seg::Arc {
                        center: *center,
                        r: *inner,
                        from: *to,
                        sweep: -span,
                    },
                ],
                closed: true,
            }
        }
        Item::Rect {
            min, max, radius, ..
        } => {
            // Same clamping and same walk as the renderer's `rect_points`, so
            // the two agree on every segment and on `t = 0`.
            let r = radius
                .min((max.x - min.x).abs() * 0.5)
                .min((max.y - min.y).abs() * 0.5);
            if r <= 0.0 {
                Path {
                    segs: vec![
                        Seg::Line {
                            a: *min,
                            b: P::new(max.x, min.y),
                        },
                        Seg::Line {
                            a: P::new(max.x, min.y),
                            b: *max,
                        },
                        Seg::Line {
                            a: *max,
                            b: P::new(min.x, max.y),
                        },
                    ],
                    closed: true,
                }
            } else {
                // Four quarter arcs joined by the three straight runs; the
                // bottom run is the closing edge.
                Path {
                    segs: vec![
                        Seg::Arc {
                            center: P::new(max.x - r, min.y + r),
                            r,
                            from: 270.0,
                            sweep: 90.0,
                        },
                        Seg::Line {
                            a: P::new(max.x, min.y + r),
                            b: P::new(max.x, max.y - r),
                        },
                        Seg::Arc {
                            center: P::new(max.x - r, max.y - r),
                            r,
                            from: 0.0,
                            sweep: 90.0,
                        },
                        Seg::Line {
                            a: P::new(max.x - r, max.y),
                            b: P::new(min.x + r, max.y),
                        },
                        Seg::Arc {
                            center: P::new(min.x + r, max.y - r),
                            r,
                            from: 90.0,
                            sweep: 90.0,
                        },
                        Seg::Line {
                            a: P::new(min.x, max.y - r),
                            b: P::new(min.x, min.y + r),
                        },
                        Seg::Arc {
                            center: P::new(min.x + r, min.y + r),
                            r,
                            from: 180.0,
                            sweep: 90.0,
                        },
                    ],
                    closed: true,
                }
            }
        }
        Item::Circle { center, r, .. } => Path {
            segs: vec![Seg::Arc {
                center: *center,
                r: *r,
                from: 0.0,
                sweep: 360.0,
            }],
            closed: true,
        },
        Item::Point { .. } | Item::Text { .. } | Item::Math { .. } => return None,
    };
    Some(path)
}

/// Total arc length, including the closing edge of a closed path.
pub fn length(path: &Path) -> f32 {
    let mut total: f32 = path.segs.iter().map(seg_length).sum();
    if path.closed
        && let (Some(last), Some(first)) = (path.segs.last(), path.segs.first())
    {
        total += dist(eval(last, 1.0).0, eval(first, 0.0).0);
    }
    total
}

/// Point and unit tangent at `t` in `0..=1` by arc length.
///
/// `t` is clamped to the ends. `None` only when the whole path has no length
/// (no segments, or every segment degenerate): a zero-length segment in the
/// middle is skipped, not fatal.
pub fn at(path: &Path, t: f32) -> Option<Hit> {
    let total = length(path);
    if total <= 0.0 {
        return None;
    }
    let t = t.clamp(0.0, 1.0);
    // The far end of a closed path is its start by definition; answer it
    // directly instead of letting the closing edge's float length decide.
    if path.closed && t >= 1.0 {
        return start_of(path);
    }
    let mut walked = t * total;
    for seg in &path.segs {
        let len = seg_length(seg);
        if len <= 0.0 {
            continue;
        }
        if walked <= len {
            let (p, tangent) = eval(seg, param_at(seg, walked / len));
            return Some(Hit { p, tangent });
        }
        walked -= len;
    }
    if path.closed {
        // What is left belongs to the closing edge.
        let Some(last) = path.segs.iter().rev().find(|s| seg_length(s) > 0.0) else {
            return start_of(path);
        };
        let first = start_of(path)?;
        let a = eval(last, 1.0).0;
        let chord = dist(a, first.p);
        if chord <= 0.0 {
            return Some(first);
        }
        let u = (walked / chord).clamp(0.0, 1.0);
        return Some(Hit {
            p: P::new(a.x + (first.p.x - a.x) * u, a.y + (first.p.y - a.y) * u),
            tangent: unit(first.p.x - a.x, first.p.y - a.y),
        });
    }
    // An open path ends at the far point of its last segment.
    let last = path.segs.iter().rev().find(|s| seg_length(s) > 0.0)?;
    let (p, tangent) = eval(last, 1.0);
    Some(Hit { p, tangent })
}

/// Both ends of an open path, pointing out of it.
///
/// `None` for a closed path, which has no ends, and for an open one with no
/// length: a head would have no direction to point in.
pub fn arrow_ends(path: &Path) -> Option<Ends> {
    if path.closed {
        return None;
    }
    let end = at(path, 1.0)?;
    let start = at(path, 0.0)?;
    Some(Ends {
        start: End {
            tip: start.p,
            dir: (-start.tangent.0, -start.tangent.1),
        },
        end: End {
            tip: end.p,
            dir: end.tangent,
        },
    })
}

/// The sweep the SVG writer gives an arc: a negative span is folded up to a
/// positive one, a zero span stays zero and a span beyond a full turn is kept.
fn sweep_of(from: f32, to: f32) -> f32 {
    let delta = to - from;
    if delta < 0.0 {
        delta + 360.0 * (-delta / 360.0).ceil()
    } else {
        delta
    }
}

/// The point at `degrees` on a circle.
fn on_circle(center: P, r: f32, degrees: f32) -> P {
    let a = degrees.to_radians();
    P::new(center.x + r * a.cos(), center.y + r * a.sin())
}

fn dist(a: P, b: P) -> f32 {
    (b.x - a.x).hypot(b.y - a.y)
}

/// A unit vector, or `(0, 0)` when the input has no direction.
fn unit(dx: f32, dy: f32) -> (f32, f32) {
    let len = dx.hypot(dy);
    if len < 1e-6 {
        (0.0, 0.0)
    } else {
        (dx / len, dy / len)
    }
}

fn start_of(path: &Path) -> Option<Hit> {
    let first = path.segs.iter().find(|s| seg_length(s) > 0.0)?;
    let (p, tangent) = eval(first, 0.0);
    Some(Hit { p, tangent })
}

fn seg_length(seg: &Seg) -> f32 {
    match *seg {
        Seg::Line { a, b } => dist(a, b),
        Seg::Arc { r, sweep, .. } => r.abs() * sweep.abs().to_radians(),
        Seg::Cubic { .. } => cubic_cumulative(seg).last().copied().unwrap_or(0.0),
    }
}

/// Point and unit tangent at parameter `u` in `0..=1` — the segment's own
/// parameter, not arc length.
fn eval(seg: &Seg, u: f32) -> (P, (f32, f32)) {
    match *seg {
        Seg::Line { a, b } => {
            let p = P::new(a.x + (b.x - a.x) * u, a.y + (b.y - a.y) * u);
            (p, unit(b.x - a.x, b.y - a.y))
        }
        Seg::Arc {
            center,
            r,
            from,
            sweep,
        } => {
            let a = (from + sweep * u).to_radians();
            let sign = sweep.signum();
            let p = P::new(center.x + r * a.cos(), center.y + r * a.sin());
            (p, unit(-a.sin() * sign, a.cos() * sign))
        }
        Seg::Cubic { p0, c1, c2, p3 } => {
            let v = 1.0 - u;
            let p = cubic_point(p0, c1, c2, p3, u);
            // 3·(1−u)²·(c1−p0) + 6·(1−u)·u·(c2−c1) + 3·u²·(p3−c2)
            let dx = 3.0 * v * v * (c1.x - p0.x)
                + 6.0 * v * u * (c2.x - c1.x)
                + 3.0 * u * u * (p3.x - c2.x);
            let dy = 3.0 * v * v * (c1.y - p0.y)
                + 6.0 * v * u * (c2.y - c1.y)
                + 3.0 * u * u * (p3.y - c2.y);
            let tangent = match unit(dx, dy) {
                (0.0, 0.0) => cubic_heading(p0, c1, c2, p3, u, p),
                t => t,
            };
            (p, tangent)
        }
    }
}

/// The heading at `u` of a cubic whose first derivative vanishes there.
///
/// A cubic that starts at `c1 == p0` (or ends at `c2 == p3`) has no first
/// derivative at that end: the heading is the one of the next term, `c2 - c1`.
/// Walking a little into the segment and looking back gives that limit, and it
/// also answers a cusp in the middle. The chord is the last resort for a curve
/// whose next term is zero too (`c1 == c2 == p0`); a path with no length never
/// gets here, because [`at`] answers `None` for it.
fn cubic_heading(p0: P, c1: P, c2: P, p3: P, u: f32, p: P) -> (f32, f32) {
    let probe = if u + CUBIC_PROBE <= 1.0 {
        u + CUBIC_PROBE
    } else {
        u - CUBIC_PROBE
    };
    let q = cubic_point(p0, c1, c2, p3, probe);
    let (dx, dy) = if probe > u {
        (q.x - p.x, q.y - p.y)
    } else {
        (p.x - q.x, p.y - q.y)
    };
    match unit(dx, dy) {
        (0.0, 0.0) => unit(p3.x - p0.x, p3.y - p0.y),
        t => t,
    }
}

fn cubic_point(p0: P, c1: P, c2: P, p3: P, u: f32) -> P {
    let v = 1.0 - u;
    let (a, b, c, d) = (v * v * v, 3.0 * v * v * u, 3.0 * v * u * u, u * u * u);
    P::new(
        a * p0.x + b * c1.x + c * c2.x + d * p3.x,
        a * p0.y + b * c1.y + c * c2.y + d * p3.y,
    )
}

/// Cumulative length at each of `CUBIC_STEPS + 1` samples; the last entry is
/// the whole segment.
fn cubic_cumulative(seg: &Seg) -> Vec<f32> {
    let Seg::Cubic { p0, c1, c2, p3 } = *seg else {
        return Vec::new();
    };
    let mut cum = Vec::with_capacity(CUBIC_STEPS + 1);
    let mut prev = p0;
    let mut total = 0.0;
    cum.push(0.0);
    for step in 1..=CUBIC_STEPS {
        let p = cubic_point(p0, c1, c2, p3, step as f32 / CUBIC_STEPS as f32);
        total += dist(prev, p);
        prev = p;
        cum.push(total);
    }
    cum
}

/// The segment parameter at arc-length fraction `s`, by inverting the
/// cumulative table.
fn param_at(seg: &Seg, s: f32) -> f32 {
    let s = s.clamp(0.0, 1.0);
    let Seg::Cubic { .. } = *seg else {
        return s;
    };
    let cum = cubic_cumulative(seg);
    let total = cum.last().copied().unwrap_or(0.0);
    if total <= 0.0 {
        return 0.0;
    }
    let target = s * total;
    for (i, pair) in cum.windows(2).enumerate() {
        if target <= pair[1] {
            let span = pair[1] - pair[0];
            let f = if span > 0.0 {
                (target - pair[0]) / span
            } else {
                0.0
            };
            return (i as f32 + f) / CUBIC_STEPS as f32;
        }
    }
    1.0
}
