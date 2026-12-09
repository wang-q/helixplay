//! Where an arrow may go, and which way it points.
//!
//! The diagnostics half is the rule in `docs/HELIXSVG.md` §3.1: an `arrow`
//! on a shape with no ends, or on a path with no length, is an error instead of
//! being accepted and silently dropped.

use helixsvg::{Diag, compile};

/// The tip-to-base direction of every arrow head in a document, in SVG
/// coordinates (y down). A head is the one path that closes with `Z`.
fn head_vectors(svg: &str) -> Vec<(f32, f32)> {
    svg.lines()
        .filter(|line| line.starts_with("<path") && line.contains(" Z\""))
        .map(|line| {
            let d = line
                .split("d=\"")
                .nth(1)
                .expect("a path has d")
                .split('"')
                .next()
                .expect("d is quoted");
            let nums: Vec<f32> = d
                .split(|c: char| !c.is_ascii_digit() && c != '-' && c != '.')
                .filter(|s| !s.is_empty())
                .map(|s| s.parse().expect("a number"))
                .collect();
            let (tip, left, right) =
                ((nums[0], nums[1]), (nums[2], nums[3]), (nums[4], nums[5]));
            let base = ((left.0 + right.0) * 0.5, (left.1 + right.1) * 0.5);
            let (dx, dy) = (tip.0 - base.0, tip.1 - base.1);
            let len = dx.hypot(dy);
            (dx / len, dy / len)
        })
        .collect()
}

fn compile_ok(src: &str) -> helixsvg::Figure {
    match compile(src) {
        Ok(figure) => figure,
        Err(diags) => panic!(
            "{}",
            diags
                .iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        ),
    }
}

fn diags(src: &str) -> Vec<Diag> {
    match compile(src) {
        Ok(_) => panic!("这份源码应该报错：{src}"),
        Err(diags) => diags,
    }
}

fn ok(src: &str) {
    if let Err(diags) = compile(src) {
        panic!(
            "{}",
            diags
                .iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        );
    }
}

#[test]
fn a_closed_shape_has_no_ends_to_hang_an_arrow_on() {
    for (src, shape) in [
        ("rect (0, 0) (10, 10) arrow=end;", "`rect`"),
        ("circle (5, 5) r=5 arrow=end;", "`circle`"),
        (
            "wedge center=(0, 0) inner=4 outer=8 from=0 to=90 arrow=end;",
            "`wedge`",
        ),
        ("point (1, 1) name=p dot arrow=end;", "`point`"),
        ("text (0, 0) \"x\" arrow=end;", "`text`"),
        ("math (0, 0) \"x^2\" arrow=end;", "`math`"),
        ("tree (0, 0) \"(A,B);\" depth=100 arrow=end;", "`tree`"),
        (
            "line (0, 0) (10, 0) (10, 10) close arrow=end;",
            "闭合的 `line`",
        ),
    ] {
        let d = diags(src);
        assert_eq!(d.len(), 1, "{src} → {d:?}");
        assert!(d[0].msg.contains(shape), "{src} → {}", d[0].msg);
        assert!(d[0].msg.contains("没有端点"), "{src} → {}", d[0].msg);
        assert_eq!(d[0].line, 1, "{src} should be reported on its own line");
    }
}

#[test]
fn an_arrow_inherited_from_a_style_is_still_reported() {
    let d = diags("style f = arrow=end;\nrect (0, 0) (10, 10) style=f;");
    assert_eq!(d.len(), 1, "{d:?}");
    assert!(d[0].msg.contains("`rect`"), "{}", d[0].msg);
    assert_eq!(
        d[0].line, 2,
        "the arrow arrives from the style, the shape is here"
    );
}

#[test]
fn an_arrow_on_a_path_with_no_length_is_reported() {
    for src in [
        "line (0, 0) (0, 0) arrow=end;",
        "arc center=(0, 0) r=10 from=0 to=0 arrow=end;",
        "curve (0, 0) (0, 0) (0, 0) (0, 0) arrow=end;",
        "bend (0, 0) (0, 0) lift=20 arrow=end;",
    ] {
        let d = diags(src);
        assert_eq!(d.len(), 1, "{src} → {d:?}");
        assert!(d[0].msg.contains("没有长度"), "{src} → {}", d[0].msg);
    }
}

#[test]
fn an_arrow_needs_a_stroke_to_sit_on() {
    let d = diags("line (0, 0) (10, 0) arrow=end;");
    assert_eq!(d.len(), 1, "{d:?}");
    assert!(d[0].msg.contains("stroke"), "{}", d[0]);
}

#[test]
fn arrows_on_open_paths_are_accepted() {
    ok("line (0, 0) (10, 0) arrow=end stroke=text;");
    ok("line (0, 0) (10, 0) (0, 0) arrow=both stroke=text;");
    ok("curve (0, 0) (3, 3) (7, 3) (10, 0) arrow=end stroke=text;");
    ok("arc center=(0, 0) r=10 from=0 to=90 arrow=end stroke=text;");
    ok("bend (0, 0) (10, 0) lift=4 arrow=both stroke=text;");
    // A loop with no chord is not the zero-length case either: only its start
    // is blind, and `at` still has a heading there.
    ok("curve (0, 0) (0, 0) (100, 100) (0, 0) arrow=both stroke=text;");
}

/// A cubic with `c1 == p0` and `p3 == p0` has length but no first derivative at
/// its start. The head must point along `c2 - c1`; before that it collapsed onto
/// its own tip, which `head_vectors` would divide by zero on.
#[test]
fn a_looping_curve_head_does_not_collapse() {
    let svg = helixsvg::svg::to_svg(&compile_ok(
        "curve (0, 0) (0, 0) (100, 100) (0, 0) arrow=both stroke=text;",
    ));
    let heads = head_vectors(&svg);
    assert_eq!(heads.len(), 2, "{svg}");
    for h in &heads {
        assert!(
            h.0.is_finite() && h.1.is_finite(),
            "collapsed head: {h:?}\n{svg}"
        );
        assert!((h.0.hypot(h.1) - 1.0).abs() < 1e-4, "not unit: {h:?}");
    }
}

#[test]
fn a_curve_arrow_follows_the_tangent_and_lands_on_the_flipped_side() {
    // `bend` (0,0) → (10,0), lift 4: the end tangent is (3.33, −5.33), 58° below
    // the chord. In SVG that is down-right, not the chord's straight right.
    let svg = helixsvg::svg::to_svg(&compile_ok(
        "bend (0, 0) (10, 0) lift=4 arrow=end stroke=text;",
    ));
    let heads = head_vectors(&svg);
    assert_eq!(heads.len(), 1, "one head, got {heads:?}\n{svg}");
    assert!((heads[0].0 - 0.53).abs() < 0.01, "x {:?}", heads[0]);
    assert!((heads[0].1 - 0.848).abs() < 0.01, "y {:?}", heads[0]);
}

#[test]
fn an_arc_gets_a_head_along_its_end_tangent() {
    let svg = helixsvg::svg::to_svg(&compile_ok(
        "arc center=(0, 0) r=10 from=0 to=90 arrow=end stroke=text;",
    ));
    let heads = head_vectors(&svg);
    assert_eq!(heads.len(), 1, "an arc used to get no head at all\n{svg}");
    // At 90° the tangent is (−1, 0): straight left, in both channels.
    assert!((heads[0].0 + 1.0).abs() < 0.01, "{:?}", heads[0]);
    assert!(heads[0].1.abs() < 0.01, "{:?}", heads[0]);
}

#[test]
fn both_ends_of_a_line_get_a_head() {
    let svg = helixsvg::svg::to_svg(&compile_ok(
        "line (0, 0) (10, 0) arrow=both stroke=text;",
    ));
    assert_eq!(head_vectors(&svg).len(), 2);
}

/// Filling closes the ends with the chord, and a closed shape has no ends to
/// aim a head at — the same line as an arrow on a `rect` (docs, §10.3).
#[test]
fn an_arc_cannot_be_filled_and_arrowed() {
    let d =
        diags("arc center=(0, 0) r=10 from=0 to=90 fill=accent arrow=end stroke=text;");
    assert_eq!(d.len(), 1, "{d:?}");
    assert!(
        d[0].msg.contains("`fill`") && d[0].msg.contains("`arrow`"),
        "{}",
        d[0]
    );
    // Either one alone is fine: a filled arc is a segment, a stroked one is a
    // line with two ends.
    ok("arc center=(0, 0) r=10 from=0 to=90 fill=accent;");
    ok("arc center=(0, 0) r=10 from=0 to=90 arrow=end stroke=text;");
}
