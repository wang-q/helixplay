//! The geometry every backend reads: segments, length, arc length, ends.
//!
//! The numbers here are the acceptance criteria of `docs/HELIXSVG.md` §3.1:
//! a quarter arc is `πr/2`, a cubic is measured against a 256-sample walk, a
//! rounded rectangle loses `8r` and gains `2πr`, and a zero-length segment in
//! the middle of a path does not kill the path.

use helixsvg::geom::{self, Path, Seg};
use helixsvg::ir::{Item, P, Style};
use std::f32::consts::FRAC_1_SQRT_2;

const TOL: f32 = 1e-3;

fn close(a: f32, b: f32, tol: f32) -> bool {
    (a - b).abs() <= tol
}

fn close_p(a: P, b: P, tol: f32) -> bool {
    close(a.x, b.x, tol) && close(a.y, b.y, tol)
}

fn line(pts: &[(f32, f32)], closed: bool) -> Item {
    Item::Line {
        pts: pts.iter().map(|&(x, y)| P::new(x, y)).collect(),
        closed,
        style: Style::default(),
    }
}

fn curve(p0: (f32, f32), c1: (f32, f32), c2: (f32, f32), p3: (f32, f32)) -> Item {
    Item::Curve {
        p0: P::new(p0.0, p0.1),
        c1: P::new(c1.0, c1.1),
        c2: P::new(c2.0, c2.1),
        p3: P::new(p3.0, p3.1),
        style: Style::default(),
    }
}

fn arc(center: (f32, f32), r: f32, from: f32, to: f32) -> Item {
    Item::Arc {
        center: P::new(center.0, center.1),
        r,
        from,
        to,
        style: Style::default(),
    }
}

fn wedge(center: (f32, f32), inner: f32, outer: f32, from: f32, to: f32) -> Item {
    Item::Wedge {
        center: P::new(center.0, center.1),
        inner,
        outer,
        from,
        to,
        style: Style::default(),
    }
}

fn rect(min: (f32, f32), max: (f32, f32), radius: f32) -> Item {
    Item::Rect {
        min: P::new(min.0, min.1),
        max: P::new(max.0, max.1),
        radius,
        style: Style::default(),
    }
}

fn circle(center: (f32, f32), r: f32) -> Item {
    Item::Circle {
        center: P::new(center.0, center.1),
        r,
        style: Style::default(),
    }
}

fn path(item: &Item) -> Path {
    geom::resolve(item).expect("a shape resolves")
}

fn hit(p: &Path, t: f32) -> geom::Hit {
    geom::at(p, t).expect("the path has a point")
}

/// The point and tangent halfway along a cubic, by a 256-step walk. This is the
/// baseline `at` is measured against.
fn walk_curve(p0: P, c1: P, c2: P, p3: P) -> (P, (f32, f32)) {
    const STEPS: usize = 256;
    let at = |u: f32| {
        let v = 1.0 - u;
        let (a, b, c, d) = (v * v * v, 3.0 * v * v * u, 3.0 * v * u * u, u * u * u);
        P::new(
            a * p0.x + b * c1.x + c * c2.x + d * p3.x,
            a * p0.y + b * c1.y + c * c2.y + d * p3.y,
        )
    };
    let pts: Vec<P> = (0..=STEPS).map(|i| at(i as f32 / STEPS as f32)).collect();
    let cum: Vec<f32> = pts
        .windows(2)
        .scan(0.0, |acc, w| {
            *acc += (w[1].x - w[0].x).hypot(w[1].y - w[0].y);
            Some(*acc)
        })
        .collect();
    let half = cum[cum.len() - 1] * 0.5;
    // `cum[i]` is the length up to `pts[i + 1]`; `cum[i - 1]` the length before
    // `pts[i]`, which is where a zero basis starts.
    let i = cum.iter().position(|&c| c >= half).unwrap_or(STEPS - 1);
    let (a, b) = (pts[i], pts[i + 1]);
    let before = if i > 0 { cum[i - 1] } else { 0.0 };
    let span = cum[i] - before;
    let f = if span > 0.0 {
        ((half - before) / span).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let p = P::new(a.x + (b.x - a.x) * f, a.y + (b.y - a.y) * f);
    let len = (b.x - a.x).hypot(b.y - a.y).max(1e-6);
    (p, ((b.x - a.x) / len, (b.y - a.y) / len))
}

fn walk_length(p0: P, c1: P, c2: P, p3: P) -> f32 {
    let mut total = 0.0;
    let mut prev = p0;
    for i in 1..=256 {
        let u = i as f32 / 256.0;
        let v = 1.0 - u;
        let (a, b, c, d) = (v * v * v, 3.0 * v * v * u, 3.0 * v * u * u, u * u * u);
        let p = P::new(
            a * p0.x + b * c1.x + c * c2.x + d * p3.x,
            a * p0.y + b * c1.y + c * c2.y + d * p3.y,
        );
        total += (p.x - prev.x).hypot(p.y - prev.y);
        prev = p;
    }
    total
}

#[test]
fn a_quarter_arc_is_pi_r_over_two_and_starts_at_angle_zero() {
    let p = path(&arc((0.0, 0.0), 100.0, 0.0, 90.0));
    let want = std::f32::consts::FRAC_PI_2 * 100.0;
    assert!((geom::length(&p) - want).abs() / want < TOL);
    assert!(close_p(hit(&p, 0.0).p, P::new(100.0, 0.0), 1e-3));
    assert!(close_p(hit(&p, 1.0).p, P::new(0.0, 100.0), 1e-3));
    // Halfway is 45°, and the tangent there is (−sin 45°, cos 45°).
    let h = hit(&p, 0.5);
    assert!(close_p(h.p, P::new(70.710_68, 70.710_68), 1e-2));
    assert!(close(h.tangent.0, -std::f32::consts::FRAC_1_SQRT_2, 1e-3));
    assert!(close(h.tangent.1, std::f32::consts::FRAC_1_SQRT_2, 1e-3));
}

#[test]
fn an_arc_with_to_below_from_folds_to_the_writer_s_sweep() {
    // `svg.rs` adds 360 to a negative span: 270 → 0 is a quarter turn, not
    // three quarters the other way.
    let p = path(&arc((0.0, 0.0), 100.0, 270.0, 0.0));
    match p.segs[0] {
        Seg::Arc { from, sweep, .. } => {
            assert!(close(from, 270.0, 1e-4));
            assert!(close(sweep, 90.0, 1e-4));
        }
        _ => panic!("an arc resolves to one Arc segment"),
    }
    let want = std::f32::consts::FRAC_PI_2 * 100.0;
    assert!((geom::length(&p) - want).abs() / want < TOL);
    let h = hit(&p, 0.5);
    assert!(close_p(h.p, P::new(70.710_68, -70.710_68), 1e-2));
}

#[test]
fn a_zero_span_arc_has_no_length_and_no_points() {
    let p = path(&arc((0.0, 0.0), 100.0, 12.0, 12.0));
    assert!(geom::length(&p) <= 0.0);
    assert!(geom::at(&p, 0.0).is_none());
    assert!(geom::at(&p, 0.5).is_none());
    assert!(geom::arrow_ends(&p).is_none());
}

#[test]
fn a_wedge_is_outer_arc_edge_inner_arc_and_closes_at_from() {
    let p = path(&wedge((0.0, 0.0), 50.0, 100.0, 350.0, 10.0));
    assert_eq!(p.segs.len(), 3, "the `from` edge belongs to `closed`");
    assert!(p.closed);
    match p.segs[0] {
        Seg::Arc { from, sweep, r, .. } => {
            assert!(close(from, 350.0, 1e-4));
            assert!(close(sweep, 20.0, 1e-4));
            assert!(close(r, 100.0, 1e-4));
        }
        _ => panic!("outer arc first"),
    }
    assert!(matches!(p.segs[1], Seg::Line { .. }));
    match p.segs[2] {
        // The inner arc starts at `to` and runs back, or the outline would
        // leave the ring on the wrong side.
        Seg::Arc { from, sweep, r, .. } => {
            assert!(close(from, 10.0, 1e-4));
            assert!(close(sweep, -20.0, 1e-4));
            assert!(close(r, 50.0, 1e-4));
        }
        _ => panic!("inner arc last"),
    }
    let twenty = 20.0_f32.to_radians();
    let want = 100.0 * twenty + 50.0 + 50.0 * twenty + 50.0;
    assert!(close(geom::length(&p), want, 0.02));
}

#[test]
fn a_wedge_with_no_inner_radius_still_has_a_length() {
    let p = path(&wedge((0.0, 0.0), 0.0, 100.0, 350.0, 10.0));
    assert_eq!(p.segs.len(), 3);
    let twenty = 20.0_f32.to_radians();
    // Outer arc, the `to` edge (a full radius), a zero-length inner arc, and
    // the `from` edge another full radius.
    let want = 100.0 * twenty + 100.0 + 100.0;
    assert!(close(geom::length(&p), want, 0.02));
    assert!(geom::at(&p, 0.5).is_some());
}

#[test]
fn a_cubic_matches_a_256_step_walk() {
    // The `bend` of `figures/primer.hxs`: (88, 20) → (200, 20), lift 24.
    let p0 = P::new(88.0, 20.0);
    let c1 = P::new(125.333_33, 52.0);
    let c2 = P::new(162.666_67, 52.0);
    let p3 = P::new(200.0, 20.0);
    let p = path(&curve(
        (p0.x, p0.y),
        (c1.x, c1.y),
        (c2.x, c2.y),
        (p3.x, p3.y),
    ));

    let want_len = walk_length(p0, c1, c2, p3);
    assert!((geom::length(&p) - want_len).abs() / want_len < TOL);

    let (want_p, want_t) = walk_curve(p0, c1, c2, p3);
    let h = hit(&p, 0.5);
    assert!(
        close_p(h.p, want_p, 0.5),
        "position off by more than half a pixel"
    );
    let dot = (h.tangent.0 * want_t.0 + h.tangent.1 * want_t.1).clamp(-1.0, 1.0);
    assert!(
        dot.acos().to_degrees() <= 0.5,
        "tangent off by more than half a degree"
    );
}

#[test]
fn the_primer_bend_leaves_at_forty_degrees() {
    let p = path(&curve(
        (88.0, 20.0),
        (125.333_33, 52.0),
        (162.666_67, 52.0),
        (200.0, 20.0),
    ));
    let ends = geom::arrow_ends(&p).expect("an open curve has two ends");
    let end = ends.end;
    let angle = end.dir.1.atan2(end.dir.0).to_degrees();
    assert!(close(angle, -40.60, 0.05), "got {angle}");
    assert!(close_p(end.tip, P::new(200.0, 20.0), 1e-3));
}

#[test]
fn a_square_rectangle_is_three_segments_and_a_closing_edge() {
    let p = path(&rect((0.0, 0.0), (100.0, 50.0), 0.0));
    assert_eq!(p.segs.len(), 3, "the fourth edge is the closing one");
    assert!(p.closed);
    assert!(close(geom::length(&p), 300.0, TOL));
    assert!(close_p(hit(&p, 0.0).p, P::new(0.0, 0.0), 1e-3));
    assert!(close_p(hit(&p, 0.5).p, P::new(100.0, 50.0), 1e-2));
    assert!(close_p(hit(&p, 1.0).p, P::new(0.0, 0.0), 1e-3));
}

#[test]
fn a_rounded_rectangle_loses_eight_r_and_gains_two_pi_r() {
    let p = path(&rect((0.0, 0.0), (100.0, 50.0), 10.0));
    assert_eq!(p.segs.len(), 7, "four corner arcs and three straight runs");
    assert!(p.closed);
    let want = 300.0 - 80.0 + 2.0 * std::f32::consts::PI * 10.0;
    assert!(close(geom::length(&p), want, 0.02));
    assert!(close_p(hit(&p, 0.0).p, P::new(90.0, 0.0), 1e-3));

    // A radius larger than half the short side is clamped to it.
    let p = path(&rect((0.0, 0.0), (100.0, 50.0), 1000.0));
    let want = 300.0 - 8.0 * 25.0 + 2.0 * std::f32::consts::PI * 25.0;
    assert!(close(geom::length(&p), want, 0.02));
}

#[test]
fn a_circle_starts_on_the_right_and_its_far_end_is_its_start() {
    let p = path(&circle((10.0, 20.0), 30.0));
    assert!(p.closed);
    assert_eq!(p.segs.len(), 1);
    assert!(close(geom::length(&p), std::f32::consts::TAU * 30.0, 0.02));
    assert!(close_p(hit(&p, 0.0).p, P::new(40.0, 20.0), 1e-3));
    assert!(close_p(hit(&p, 0.25).p, P::new(10.0, 50.0), 1e-2));
    let far = hit(&p, 1.0).p;
    let start = hit(&p, 0.0).p;
    assert!(close_p(far, start, TOL));
}

#[test]
fn a_closed_square_wraps_at_one() {
    let p = path(&line(
        &[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)],
        true,
    ));
    assert_eq!(p.segs.len(), 3);
    assert!(close(geom::length(&p), 40.0, TOL));
    assert!(close_p(hit(&p, 0.5).p, P::new(10.0, 10.0), 1e-3));
    assert!(close_p(hit(&p, 1.0).p, P::new(0.0, 0.0), 1e-3));
}

#[test]
fn a_zero_length_segment_in_the_middle_is_skipped() {
    let p = path(&line(&[(0.0, 0.0), (0.0, 0.0), (5.0, 0.0)], false));
    assert!(close(geom::length(&p), 5.0, TOL));
    assert!(close_p(hit(&p, 0.5).p, P::new(2.5, 0.0), 1e-3));
}

#[test]
fn a_path_with_no_length_has_no_points_and_no_ends() {
    let empty = path(&line(&[], false));
    assert!(geom::length(&empty) <= 0.0);
    assert!(geom::at(&empty, 0.0).is_none());
    assert!(geom::arrow_ends(&empty).is_none());

    let dot = path(&line(&[(1.0, 1.0), (1.0, 1.0)], false));
    assert!(geom::length(&dot) <= 0.0);
    assert!(geom::at(&dot, 0.5).is_none());
    assert!(geom::arrow_ends(&dot).is_none());
}

#[test]
fn at_clamps_out_of_range_fractions() {
    let p = path(&line(&[(0.0, 0.0), (10.0, 0.0)], false));
    assert!(close_p(hit(&p, -1.0).p, P::new(0.0, 0.0), TOL));
    assert!(close_p(hit(&p, 2.0).p, P::new(10.0, 0.0), TOL));
}

#[test]
fn arrow_ends_point_out_of_the_path() {
    let line_path = path(&line(&[(0.0, 0.0), (10.0, 0.0)], false));
    let ends = geom::arrow_ends(&line_path).expect("two ends");
    let start = ends.start;
    let end = ends.end;
    assert!(close_p(start.tip, P::new(0.0, 0.0), TOL));
    assert!(close_p(end.tip, P::new(10.0, 0.0), TOL));
    assert!(close(start.dir.0, -1.0, TOL) && close(start.dir.1, 0.0, TOL));
    assert!(close(end.dir.0, 1.0, TOL) && close(end.dir.1, 0.0, TOL));

    // On a quarter arc the two tangents are perpendicular: only a straight
    // path has opposite ends.
    let arc_path = path(&arc((0.0, 0.0), 100.0, 0.0, 90.0));
    let ends = geom::arrow_ends(&arc_path).expect("two ends");
    let start = ends.start;
    assert!(close(start.dir.0, 0.0, TOL) && close(start.dir.1, -1.0, TOL));

    // Coincident ends on an open path still give both: the count of heads is
    // the style's business, not this layer's.
    let loop_path = path(&line(&[(0.0, 0.0), (5.0, 5.0), (0.0, 0.0)], false));
    let ends = geom::arrow_ends(&loop_path).expect("two ends");
    assert!(close_p(ends.start.tip, ends.end.tip, TOL));

    assert!(
        geom::arrow_ends(&path(&circle((0.0, 0.0), 10.0))).is_none(),
        "a closed path has no ends"
    );
    assert!(geom::arrow_ends(&path(&rect((0.0, 0.0), (10.0, 10.0), 3.0))).is_none());
}

/// A cubic that leaves `p0` in no particular direction (`c1 == p0`) and returns
/// to it (`p3 == p0`) has no first derivative and no chord at that end. The
/// heading is still the term that carries it, `c2 - c1`; `at` used to answer
/// `(0, 0)`, which put a degenerate head on the paper and a zero angle on
/// `sloped`. The other end is only half blind: its chord or its derivative is
/// non-zero, so one such curve can lose at most one end.
#[test]
fn a_looping_curve_keeps_a_heading_where_the_chord_is_gone() {
    let cases = [
        // `c1 == p0` and `p3 == p0`: the heading is `c2 - c1` = (+1, +1).
        (
            curve((0.0, 0.0), (0.0, 0.0), (100.0, 100.0), (0.0, 0.0)),
            0.0,
            1.0,
        ),
        // `c2 == p3` and `p0 == p3`: the same term, so the heading is (−1, −1).
        (
            curve((0.0, 0.0), (100.0, 100.0), (0.0, 0.0), (0.0, 0.0)),
            1.0,
            -1.0,
        ),
    ];
    for (item, t, sign) in cases {
        let p = path(&item);
        assert!(geom::length(&p) > 0.0, "t={t}: a loop has length");
        let tangent = hit(&p, t).tangent;
        let len = tangent.0.hypot(tangent.1);
        assert!(close(len, 1.0, 1e-4), "t={t}: not unit: {tangent:?}");
        assert!(
            close(tangent.0 * sign, FRAC_1_SQRT_2, 1e-3),
            "t={t}: {tangent:?}"
        );
        assert!(
            close(tangent.1 * sign, FRAC_1_SQRT_2, 1e-3),
            "t={t}: {tangent:?}"
        );
    }
}

#[test]
fn points_and_text_have_no_path() {
    assert!(
        geom::resolve(&Item::Text {
            pos: P::new(0.0, 0.0),
            anchor: helixsvg::Anchor::West,
            text: "x".into(),
            size: 12.0,
            color: helixsvg::Rgba::rgb(1.0, 1.0, 1.0),
            face: helixsvg::Face::Ui,
            rotate: 0.0,
        })
        .is_none()
    );
    assert!(
        geom::resolve(&Item::Point {
            pos: P::new(0.0, 0.0),
            name: String::new(),
            dot: true,
            style: Style::default(),
        })
        .is_none()
    );
}

/// A head shape has two numbers, and both backends read the same two: the
/// length follows the stroke width, the half width is one constant. `0.45` in
/// the SVG writer and `0.42` on screen used to be two answers to one question.
#[test]
fn a_head_is_sized_by_the_stroke_and_has_one_half_width() {
    assert_eq!(geom::head_len(1.0), 8.0);
    assert_eq!(geom::head_len(3.0), 12.0);
    assert!((geom::ARROW_HEAD_HALF - 0.42).abs() < 1e-6);
}
