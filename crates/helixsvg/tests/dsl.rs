//! Parser, styles and the IR contract, all without a GPU.

use helixsvg::{Anchor, Item, P, compile};

fn ok(src: &str) -> helixsvg::Figure {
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

fn err(src: &str) -> String {
    match compile(src) {
        Ok(_) => panic!("这份源码应该报错：{src}"),
        Err(diags) => diags
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

#[test]
fn a_named_point_can_be_used_before_it_is_written() {
    let fig = ok("line (a) (10, 0) stroke=text;\npoint (0, 0) name=a;");
    let Item::Line { pts, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(pts[0], P::new(0.0, 0.0));
    assert_eq!(fig.names["a"], P::new(0.0, 0.0));
}

#[test]
fn statement_keys_beat_the_referenced_style() {
    let fig = ok("style b = stroke=accent width=4;\nline (0,0) (10,0) style=b width=2;");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.width, 2.0);
    assert!(style.stroke.is_some(), "样式里的 stroke 应该留住");
}

#[test]
fn a_style_chain_resolves_outside_in() {
    let fig = ok(
        "style base = stroke=warm width=3;\nstyle thick = style=base width=5;\n\
         line (0,0) (10,0) style=thick;",
    );
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.width, 5.0);
    assert_eq!(style.stroke, Some(helixsvg::palette::get("warm").unwrap()));
}

#[test]
fn group_rotation_turns_a_horizontal_line_vertical() {
    let fig = ok("group at=(0,0) rotate=90 { line (0,0) (10,0) stroke=text; }");
    let Item::Line { pts, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert!((pts[1].x - 0.0).abs() < 1e-3, "转 90 度后 x 应该回到 0");
    assert!((pts[1].y - 10.0).abs() < 1e-3, "转 90 度后 y 应该是 10");
}

#[test]
fn group_scale_scales_the_stroke_too() {
    let fig = ok("group scale=2 { line (0,0) (10,0) stroke=text width=1; }");
    let Item::Line { pts, style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(pts[1].x, 20.0);
    assert_eq!(style.width, 1.0, "线宽不该被 group 缩放带走");
}

#[test]
fn unknown_key_names_the_nearest_one() {
    let message = err("line (0,0) (1,1) widht=2;");
    assert!(message.contains("widht"), "报错里要有那个键：{message}");
    assert!(message.contains("width"), "要给出建议：{message}");
}

#[test]
fn an_unknown_statement_is_rejected() {
    let message = err("lin (0,0) (1,1);");
    assert!(message.contains("line"), "要建议 `line`：{message}");
}

#[test]
fn dash_takes_a_pair() {
    let fig = ok("line (0,0) (10,0) stroke=text dash=4,2;");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.dash, Some((4.0, 2.0)));
}

#[test]
fn hex_colours_survive_the_round_trip() {
    let fig = ok("line (0,0) (10,0) stroke=#ff8000;");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.stroke.unwrap().hex(), "#ff8000");
}

#[test]
fn comments_do_not_eat_colours() {
    let fig = ok("// 注释\nline (0,0) (10,0) stroke=#00ff00; // 尾注释");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.stroke.unwrap().hex(), "#00ff00");
}

#[test]
fn text_is_anchored_on_its_baseline() {
    let fig = ok("text (100, 50) \"abc\" size=10 anchor=e;");
    assert!(
        fig.bounds.max.x <= 100.0 + 1e-3,
        "anchor=e 时右端不该越过 100"
    );
    assert!(fig.bounds.max.y > 50.0, "写字要往上长");
    assert!(fig.bounds.min.y < 50.0, "也要有一点下伸");
}

#[test]
fn a_formula_is_measured_by_the_engine() {
    let fig = ok("math (0, 0) \"F_{ST} = \\frac{Var(p)}{\\bar p \\bar q}\" size=20;");
    let Item::Math {
        metrics, anchor, ..
    } = &fig.items[0]
    else {
        panic!("第一个图元应该是公式");
    };
    assert_eq!(*anchor, Anchor::West);
    assert!(metrics.width > 20.0, "分式不可能比字号还窄");
    assert!(metrics.ascent > 10.0, "基线以上要有一截");
    assert!(metrics.descent > 0.0, "分母要到基线以下");
    assert!(fig.bounds.max.y > 10.0);
    assert!(fig.bounds.min.y < 0.0);
}

#[test]
fn the_box_does_not_accept_colour_or_size_commands() {
    let message = err("math (0, 0) \"\\color{red} x\";");
    assert!(message.contains("\\color"), "{message}");
    let message = err("math (0, 0) \"\\Huge x\";");
    assert!(message.contains("\\Huge"), "{message}");
    let message = err("math (0, 0) \"a \\\\ b\";");
    assert!(message.contains("换行"), "{message}");
}

#[test]
fn a_bad_formula_points_at_the_statement() {
    let message = err("math (0, 0) \"\\frac{1}\";");
    assert!(message.contains("公式"), "{message}");
}

#[test]
fn a_open_line_has_no_fill() {
    let fig = ok("line (0,0) (10,0) stroke=text;");
    let Item::Line { style, closed, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert!(!closed);
    assert!(style.fill.is_none());
}

#[test]
fn bend_lifts_the_midpoint_off_the_chord() {
    let fig = ok("bend (0,0) (100,0) lift=30 stroke=text;");
    let Item::Curve { c1, c2, .. } = &fig.items[0] else {
        panic!("bend 应该变成一条三次曲线");
    };
    assert!(c1.y > 10.0 && c2.y > 10.0, "控制点要抬到弦上方");
    assert!(fig.bounds.max.y > 25.0, "弧顶应该接近 lift");
}

#[test]
fn a_real_key_in_the_wrong_statement_is_not_a_typo() {
    // `color` exists -- for text and math -- but a line takes `stroke`. Saying
    // "unknown key `color`, did you mean `color`?" was the hint pointing at the
    // word itself; the two cases have to be told apart.
    let diags =
        helixsvg::compile("line (0, 0) (10, 10) color=accent;").expect_err("color");
    let msg = &diags[0].msg;
    assert!(msg.contains("不能用在这条语句上"), "{msg}");
    assert!(!msg.contains("是不是"), "{msg}");

    let diags =
        helixsvg::compile("line (0, 0) (10, 10) strok=accent;").expect_err("typo");
    let msg = &diags[0].msg;
    assert!(msg.contains("是不是 `stroke`"), "{msg}");
}
