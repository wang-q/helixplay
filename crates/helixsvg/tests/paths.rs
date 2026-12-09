//! Names on paths, and the text that hangs off them.
//!
//! `(name, t)` is the arc-length parameter of the named path (`docs/HELIXSVG.md`
//! §3.1), and `sloped` / `above=` / `below=` are the path speaking about the run
//! placed on it. The rest is diagnostics: a name that is not there, a `t` outside
//! `0..=1`, and the two keys that make no sense off a path.

use helixsvg::{Diag, Item, P, compile};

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

fn text(fig: &helixsvg::Figure) -> (P, f32) {
    let Some(Item::Text { pos, rotate, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Text { .. }))
    else {
        panic!("图里应该有一句字");
    };
    (*pos, *rotate)
}

fn close(a: f32, b: f32, tol: f32) -> bool {
    (a - b).abs() <= tol
}

/// The middle of a symmetric `bend` is half way along and one `lift` up: the
/// quadratic reaches half its control height, and a cubic built from it the
/// same, so `(hb, 0.5)` lands on the crown.
#[test]
fn a_point_half_way_along_a_bend_is_its_crown() {
    let fig = compile_ok("bend (0, 0) (100, 0) lift=20 name=hb; text (hb, 0.5) \"A\";");
    let (pos, rotate) = text(&fig);
    assert!(close(pos.x, 50.0, 0.5), "{pos:?}");
    assert!(close(pos.y, 20.0, 0.5), "{pos:?}");
    assert_eq!(rotate, 0.0);
}

/// `t` walks the arc, not the parameter, so a two-segment `line` puts `0.5` on
/// the corner rather than half way along the first segment.
#[test]
fn t_is_the_arc_length_not_the_point_index() {
    let fig =
        compile_ok("line (0, 0) (10, 0) (10, 10) name=elbow;\ntext (elbow, 0.5) \"x\";");
    let (pos, _) = text(&fig);
    assert!(close(pos.x, 10.0, 0.01), "{pos:?}");
    assert!(close(pos.y, 0.0, 0.01), "{pos:?}");
}

/// `sloped` takes the angle of the tangent, in degrees counter-clockwise, the
/// same convention as `rotate=`.
#[test]
fn sloped_takes_its_angle_from_the_tangent() {
    let fig =
        compile_ok("line (0, 0) (100, 100) name=up;\ntext (up, 0.5) \"x\" sloped;");
    let (_, rotate) = text(&fig);
    assert!(close(rotate, 45.0, 0.01), "{rotate}");
}

/// `above=` moves the run along the normal to the left of travel, which is up
/// for a stroke that runs to the right; `below=` is the other side.
#[test]
fn above_and_below_move_along_the_normal() {
    let up = compile_ok("line (0, 0) (100, 0) name=l;\ntext (l, 0.5) \"x\" above=10;");
    let (pos, _) = text(&up);
    assert!(close(pos.y, 10.0, 0.01), "{pos:?}");

    let down = compile_ok("line (0, 0) (100, 0) name=l;\ntext (l, 0.5) \"x\" below=10;");
    let (pos, _) = text(&down);
    assert!(close(pos.y, -10.0, 0.01), "{pos:?}");
}

/// A run is allowed to come before the path it hangs on, like a point before
/// the `point` that defines it.
#[test]
fn a_run_may_name_a_path_written_below_it() {
    let fig = compile_ok("text (hb, 0.5) \"A\";\nbend (0, 0) (100, 0) lift=20 name=hb;");
    let (pos, _) = text(&fig);
    assert!(close(pos.x, 50.0, 0.5), "{pos:?}");
}

#[test]
fn a_t_outside_the_path_is_refused() {
    for bad in ["1.5", "-0.2"] {
        let src = format!("line (0, 0) (10, 0) name=l;\ntext (l, {bad}) \"x\";");
        let d = diags(&src);
        assert!(d[0].msg.contains("0 与 1"), "{}", d[0]);
        assert_eq!(d[0].line, 2, "报在用到 `t` 的那一句");
    }
}

#[test]
fn a_path_that_is_not_there_is_refused() {
    let d = diags("text (nope, 0.5) \"x\";");
    assert!(d[0].msg.contains("没有叫 `nope` 的路径"), "{}", d[0]);
}

#[test]
fn sloped_off_a_path_is_refused() {
    let d = diags("text (10, 20) \"x\" sloped;");
    assert!(d[0].msg.contains("要配 `(路径名, t)` 坐标"), "{}", d[0]);
}

#[test]
fn sloped_and_rotate_are_one_angle_and_not_two() {
    let d = diags("line (0, 0) (10, 0) name=l;\ntext (l, 0.5) \"x\" sloped rotate=30;");
    assert!(d[0].msg.contains("只能写一个"), "{}", d[0]);
}

#[test]
fn above_and_below_are_one_side_and_not_two() {
    let d = diags("line (0, 0) (10, 0) name=l;\ntext (l, 0.5) \"x\" above=4 below=4;");
    assert!(d[0].msg.contains("只能写一个"), "{}", d[0]);
}

/// A name marks a stroke with two ends: a rectangle has a path but no end to
/// walk from, and a closed line is the same shape said in one statement.
#[test]
fn a_closed_shape_cannot_take_a_name() {
    let d = diags("rect (0, 0) (10, 10) name=r;");
    assert!(d[0].msg.contains("不能用在这条语句上"), "{}", d[0]);

    let d = diags("line (0, 0) (10, 0) (0, 10) close name=l;");
    assert!(d[0].msg.contains("取不了名字"), "{}", d[0]);
}

/// A path with no length has no `t`: `0.5` of nothing is nowhere.
#[test]
fn a_zero_length_path_has_no_t() {
    let d = diags("line (5, 5) (5, 5) name=z;\ntext (z, 0.5) \"x\";");
    assert!(d[0].msg.contains("没有长度"), "{}", d[0]);
}

/// The two tables are separate: a `point` name does not name a path, and a path
/// name does not name a point.
/// A `point` may sit on a path as well, and the chain may run backwards like
/// any other: the point above, the path below.
#[test]
fn a_point_may_sit_on_a_path_written_below_it() {
    // A half turn, not a full one: a full turn has no single `A` and is refused
    // (`docs/HELIXSVG.md` §10.1); a ring is a `circle`, which takes no name.
    let fig = compile_ok(
        "point (arc, 0.5) name=middle;\ntext (middle) \"q\";\narc center=(0, 0) r=20 from=0 to=180 name=arc;",
    );
    let (pos, _) = text(&fig);
    // Halfway along a half turn is the top of the circle.
    assert!(close(pos.x, 0.0, 0.01), "{pos:?}");
    assert!(close(pos.y, 20.0, 0.01), "{pos:?}");
}

#[test]
fn points_and_paths_are_two_tables() {
    let d = diags("point (1, 1) name=p;\ntext (p, 0.5) \"x\";");
    assert!(d[0].msg.contains("没有叫 `p` 的路径"), "{}", d[0]);

    let d = diags("line (0, 0) (10, 0) name=l;\ntext (l) \"x\";");
    assert!(d[0].msg.contains("没有叫 `l` 的点"), "{}", d[0]);
}
