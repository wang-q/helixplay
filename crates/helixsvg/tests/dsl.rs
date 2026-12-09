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

/// The diagnostics themselves, for the tests that assert on the line a mistake
/// is reported on rather than on its wording.
fn diags(src: &str) -> Vec<helixsvg::Diag> {
    match compile(src) {
        Ok(_) => panic!("这份源码应该报错：{src}"),
        Err(diags) => diags,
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
fn a_point_may_name_one_written_below_it() {
    let fig = ok("point (b) name=a;\npoint (4, 5) name=b;");
    assert_eq!(fig.names["a"], P::new(4.0, 5.0));
    assert_eq!(fig.names["b"], P::new(4.0, 5.0));
}

#[test]
fn a_chain_of_points_may_run_backwards() {
    let fig = ok("point (b) name=a;\npoint (c) name=b;\npoint (7, 8) name=c;");
    assert_eq!(fig.names["a"], P::new(7.0, 8.0));
    assert_eq!(fig.names["b"], P::new(7.0, 8.0));
    assert_eq!(fig.names["c"], P::new(7.0, 8.0));
}

#[test]
fn a_group_may_take_its_origin_from_a_chain_written_below_it() {
    let fig = ok("group at=(o) { rect (0,0) (10,10) stroke=text; }\n\
         point (p) name=o;\npoint (100, 50) name=p;");
    let Item::Rect { min, .. } = &fig.items[0] else {
        panic!("组里的矩形应该是第一个图元");
    };
    assert_eq!(*min, P::new(100.0, 50.0));
}

#[test]
fn a_cycle_of_points_is_reported_instead_of_looping() {
    let message = err("point (b) name=a;\npoint (a) name=b;");
    assert!(message.contains("没有叫"), "{message}");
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

/// A named ink can say "the same colour, fainter". The language does no
/// arithmetic on colours, so an opacity rides along as part of the literal
/// (`gap@0.55`); without it a figure that draws the same ink at two weights has
/// to ask the scene to mix both and hand them over as `#rrggbbaa`.
#[test]
fn a_named_ink_can_carry_its_opacity() {
    let fig = ok("line (0,0) (10,0) stroke=gap@0.55;");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    let ink = style.stroke.expect("线要有颜色");
    let gap = helixsvg::palette::get("gap").expect("`gap` 是名字");
    assert_eq!(
        (ink.r, ink.g, ink.b),
        (gap.r, gap.g, gap.b),
        "`@` 只改不透明度，色相不动"
    );
    assert!((ink.a - 0.55).abs() < 1e-6, "不透明度要照写的来");
}

#[test]
fn an_opacity_that_is_not_a_number_is_reported() {
    let message = err("line (0,0) (10,0) stroke=gap@1.2.3;");
    assert!(message.contains("不透明度"), "{message}");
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

#[test]
fn a_rect_in_a_turned_group_keeps_all_four_corners() {
    // The two corners written are *opposite* ones, so their min/max is not the
    // turned shape: a 28×28 square at 30° came out 10.25×38.25 — a rectangle
    // nobody drew, in both the SVG and the renderer.
    let fig = ok("group at=(0,0) rotate=30 { rect (-14,-14) (14,14) stroke=text; }");
    let Item::Line { pts, closed, .. } = &fig.items[0] else {
        panic!("转过的 rect 应该是一条闭合折线");
    };
    assert_eq!(pts.len(), 4);
    assert!(*closed, "四个角要收口");
    let width = fig.bounds.max.x - fig.bounds.min.x;
    let height = fig.bounds.max.y - fig.bounds.min.y;
    assert!(
        (width - height).abs() < 1e-3,
        "方块转过还是方的：{width}×{height}"
    );
    // 28·(cos30° + sin30°) ≈ 38.25, plus half the 1 px stroke on each side.
    let expected = 28.0 * (30f32.to_radians().cos() + 30f32.to_radians().sin()) + 1.0;
    assert!(
        (width - expected).abs() < 0.05,
        "外接盒应该是 {expected}：{width}"
    );
}

#[test]
fn a_radius_on_a_turned_rect_is_reported_not_dropped() {
    let message = err("group rotate=30 { rect (0,0) (10,10) radius=2 stroke=text; }");
    assert!(message.contains("圆角"), "不能悄悄把圆角丢了：{message}");
    let message =
        err("group rotate=30 { rect (a) (10,10) stroke=text; }\npoint (0,0) name=a;");
    assert!(message.contains("绝对坐标"), "{message}");
}

/// The annular sector is the one shape whose box must **not** contain its
/// centre: a ring on the right of the origin starts at `inner`, not at 0.
#[test]
fn a_wedges_box_holds_the_ring_and_not_the_hole() {
    let fig = ok("wedge center=(0, 0) inner=20 outer=40 from=0 to=90;");
    let b = fig.bounds;
    assert!((b.min.x - 0.0).abs() < 0.05, "左边是中心线：{}", b.min.x);
    assert!((b.max.x - 40.0).abs() < 0.05, "{}", b.max.x);
    assert!((b.max.y - 40.0).abs() < 0.05, "{}", b.max.y);
}

#[test]
fn a_wedge_needs_both_radii_in_order() {
    let msg = err("wedge center=(0, 0) inner=40 outer=20 from=0 to=90;");
    assert!(msg.contains("inner="), "{msg}");
    let msg = err("wedge center=(0, 0) inner=0 outer=20 from=0;");
    assert!(msg.contains("五个都写"), "{msg}");
}

/// One arc cannot close a ring, and a degenerate path is silently dropped by
/// the browser — so a full turn is refused at compile time instead.
#[test]
fn a_wedge_that_closes_on_itself_is_refused() {
    let msg = err("wedge center=(0, 0) inner=20 outer=40 from=0 to=360;");
    assert!(msg.contains("整圈用两块拼"), "{msg}");
    let msg = err("wedge center=(0, 0) inner=20 outer=40 from=90 to=90;");
    assert!(msg.contains("整圈用两块拼"), "{msg}");
}

/// One `A` cannot draw a full turn, let alone more: an arc whose ends coincide
/// is dropped whole by the browser (SVG 1.1 F.6.2). Refused at compile time,
/// with one sentence per overflow — `0 → 450` has nothing to do with a circle.
#[test]
fn an_arc_may_not_turn_a_full_circle_or_more() {
    for (src, want) in [
        ("arc center=(0, 0) r=10 from=0 to=360;", "整圈"),
        ("arc center=(0, 0) r=10 from=0 to=-360;", "整圈"),
        ("arc center=(0, 0) r=10 from=0 to=450;", "不足一圈"),
        ("arc center=(0, 0) r=10 from=0 to=-450;", "不足一圈"),
        (
            "wedge center=(0, 0) inner=20 outer=40 from=0 to=450;",
            "不足一圈",
        ),
    ] {
        let message = err(src);
        assert!(message.contains(want), "{src} → {message}");
    }
    // Within one turn either sign is fine: a negative difference is folded up.
    ok("arc center=(0, 0) r=10 from=0 to=-90;");
    ok("arc center=(0, 0) r=10 from=350 to=10;");
}

/// `to − from` may be negative; the turn is folded into `0..360` and the item
/// stores the folded end, so every consumer reads one span. `0 → −90` is 270°,
/// not a quarter turn the other way.
#[test]
fn an_arc_folds_its_turn_and_stores_the_folded_end() {
    let fig = ok("arc center=(0, 0) r=10 from=350 to=10;");
    let Item::Arc { from, to, .. } = fig.items[0] else {
        panic!("一个弧");
    };
    assert_eq!((from, to), (350.0, 370.0));

    let fig = ok("arc center=(0, 0) r=10 from=0 to=-90;");
    let Item::Arc { from, to, .. } = fig.items[0] else {
        panic!("一个弧");
    };
    assert_eq!((from, to), (0.0, 270.0));

    let fig = ok("wedge center=(0, 0) inner=20 outer=40 from=350 to=10;");
    let Item::Wedge { from, to, .. } = fig.items[0] else {
        panic!("一块扇形");
    };
    assert_eq!((from, to), (350.0, 370.0));
}

/// A layer is a cut in the drawing order, not a property of each item: the file
/// reads back to front, and `layers()` hands the caller the same three slices
/// at three depths.
#[test]
fn a_layer_cuts_the_drawing_where_the_file_says() {
    let fig = ok(
        "layer 0;\nline (0, 0) (10, 0);\nrect (0, 0) (10, 4);\nlayer 1;\nline (0, 2) (10, 2);\nlayer 2;\ncircle (2, 2) r=1;",
    );
    assert_eq!(fig.splits, vec![2, 3]);
    let layers = fig.layers();
    assert_eq!(layers.len(), 3);
    assert!(matches!(layers[0][1], Item::Rect { .. }));
    assert!(matches!(layers[1][0], Item::Line { .. }));
    assert!(matches!(layers[2][0], Item::Circle { .. }));
}

/// A file that never says `layer` is one stack, which is what every figure
/// written before the word existed is.
#[test]
fn a_figure_without_a_layer_is_one_stack() {
    let fig = ok("line (0, 0) (1, 0);\nline (0, 1) (1, 1);");
    assert!(fig.splits.is_empty());
    assert_eq!(fig.layers().len(), 1);
    assert_eq!(fig.layers()[0].len(), 2);
}

/// Numbers go up by one: a gap would leave a slice of the stack nobody named,
/// and the caller's list of depths would no longer line up with the file.
#[test]
fn a_layer_that_skips_a_number_is_refused() {
    let d = diags("line (0, 0) (1, 0);\nlayer 2;\ncircle (0, 0) r=1;");
    assert!(d[0].msg.contains("一个一个加"), "{}", d[0]);
    assert_eq!(d[0].line, 2, "报在 `layer` 这一句上");
}

/// A group is one stack inside one layer; cutting it would mean a group has two
/// depths, which a transform cannot express.
#[test]
fn a_layer_inside_a_group_is_refused() {
    let d = diags("group at=(0, 0) {\nlayer 1;\nline (0, 0) (1, 0);\n};");
    assert!(d[0].msg.contains("顶层"), "{}", d[0]);
    assert_eq!(d[0].line, 2, "报在 `layer` 这一句上，不是在组那一句");
}

/// An empty layer would be a depth the caller passes and nothing is drawn at,
/// which is a mistake in the file rather than a picture.
#[test]
fn an_empty_layer_is_refused() {
    let d = diags("line (0, 0) (1, 0);\nlayer 1;\nlayer 2;\ncircle (0, 0) r=1;");
    assert!(d[0].msg.contains("没有任何图元"), "{}", d[0]);
    assert_eq!(d[0].line, 3, "报在空的那一层之后的那句 `layer` 上");
}

/// A name that is nowhere defined is a mistake in the statement that asks for
/// the point, so the message points there and not at the top of the file.
#[test]
fn a_missing_point_name_is_reported_on_its_own_line() {
    let d = diags("line (0, 0) (1, 0);\nline (a) (1, 1) stroke=text;");
    assert_eq!(d[0].line, 2, "{}", d[0]);
    assert!(d[0].msg.contains("没有叫 `a` 的点"), "{}", d[0]);
}

/// The column counts characters, one per character, however long the token it
/// lands on: a word, a number and a string each used to advance the column by
/// one more than their length, so every diagnostic after them was off by the
/// number of tokens before it.
#[test]
fn a_column_counts_characters() {
    for (src, line, col) in [
        ("rect bogus=1 (0, 0) (10, 10);", 1, 6),
        ("circle (0, 0) r=5 bogus=1;", 1, 19),
        ("rect (0, 0) (10, 10) name=r;", 1, 22),
        ("line (0, 0) (10, 0) \"abc\" =1;", 1, 27),
        ("rect (0, 0) (10, 10) #zzz=1;", 1, 22),
        // The same on a later line: the column restarts at the newline.
        ("point (0, 0) name=a;\npoint (1, 1) name=b bogus=2;", 2, 21),
    ] {
        let d = diags(src);
        assert_eq!((d[0].line, d[0].col), (line, col), "{src} → {}", d[0]);
    }
}

// ---------------------------------------------------------------- 算术

use helixsvg::{Var, Vars, compile_with};

/// A `let` and a `$()` fold before parsing, so the parser only ever reads a
/// number — which is what keeps the IR, the diagnostics and the font subset
/// exactly where they were.
#[test]
fn a_let_folds_into_the_number_the_statement_writes() {
    let fig = ok("let bar = (100 - 20) / 2;\nrect (0, 0) ($( $bar ), 10) fill=gap;");
    let Item::Rect { max, .. } = &fig.items[0] else {
        panic!("应该是一个矩形");
    };
    assert_eq!(max.x, 40.0);
}

/// 一行一份：`let … for n` 是一串数，语句按它复制，`$i` 是这一份的号。
#[test]
fn a_run_of_rows_is_one_let_and_one_statement() {
    let fig = ok("let row = 100 - ( $i - 1 ) * 30 for 3;\n\
         rect (0, $row) (10, $( $row + 1 )) fill=gap;");
    let tops: Vec<f32> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Rect { min, .. } => Some(min.y),
            _ => None,
        })
        .collect();
    assert_eq!(tops, vec![100.0, 70.0, 40.0]);
}

/// 份数可以是调用方给的一个数——这是「十二行」写进文件的方式。
#[test]
fn the_number_of_copies_can_come_from_the_caller() {
    let mut vars = Vars::new();
    vars.insert("rows".to_string(), Var::Num(4.0));
    vars.insert(
        "names".to_string(),
        Var::Texts(
            ["L01", "L02", "L03", "L04"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        ),
    );
    let fig = compile_with(
        "let row = 400 - ( $i - 1 ) * 20 for $rows;\ntext (0, $row) $names size=12 valign=middle;",
        &vars,
    )
    .expect("应该编译得过");
    assert_eq!(fig.items.len(), 4);
}

/// 一列有几项，是这一列自己的事：`count( $列 )`。
///
/// 场景交了一列，就不该再交一次它的长度——两处说的同一个数，迟早有一处忘改，
/// 而图的错误是"画到数据外面去"。
#[test]
fn a_count_is_the_length_of_the_run_it_names() {
    let mut vars = Vars::new();
    vars.insert("tops".to_string(), Var::Nums(vec![100.0, 70.0, 40.0]));
    let fig = compile_with(
        "let n = count( $tops );\nlet row = $( $n * 10 ) for $n;\nrect (0, $row) (10, $( $row + 1 )) fill=gap;",
        &vars,
    )
    .expect("应该编译得过");
    assert_eq!(fig.items.len(), 3, "三行，与那一列一样长");
    // 第一个矩形画在 `$n * 10` 上——`count` 是 3，不是 30。
    let tops: Vec<f32> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Rect { min, .. } => Some(min.y),
            _ => None,
        })
        .collect();
    assert_eq!(tops.len(), 3);
}

/// 一列可以按其中一项重排，再一条条取回来——标签"由左到右"就是这件事。
#[test]
fn a_run_sorts_by_a_field_and_reads_back_row_by_row() {
    let mut vars = Vars::new();
    let row = |at: f64, name: &str| {
        let mut record = helixsvg::Record::new();
        record.insert("at".to_string(), Var::Num(at));
        record.insert("name".to_string(), Var::Text(name.to_string()));
        record
    };
    vars.insert(
        "rows".to_string(),
        Var::Records(vec![row(2.0, "c"), row(1.0, "a"), row(1.0, "b")]),
    );
    let fig = compile_with(
        "let ordered = sort( $rows, at );\n\
         let first = item( $ordered, 0 );\n\
         let second = item( $ordered, 1 );\n\
         let third = item( $ordered, 2 );\n\
         text (0, 0) $first:name;\n\
         text (0, 10) $second:name;\n\
         text (0, 20) $third:name;",
        &vars,
    )
    .expect("应该编译得过");
    let names: Vec<&str> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    // 并列的两条保持调用方给的次序（`a` 在 `b` 前）：排序是稳定的。
    assert_eq!(names, vec!["a", "b", "c"]);
}

/// `count` 只认整条右端是一列的名字；算式不收，也不会悄悄吞掉别的写法。
#[test]
fn a_count_of_an_expression_is_refused() {
    let mut vars = Vars::new();
    vars.insert("tops".to_string(), Var::Nums(vec![100.0, 70.0, 40.0]));
    let diags = compile_with("let n = count( $tops ) + 1;\ntext (0, 0) $n;", &vars)
        .expect_err("`+ 1` 不是一列的长度");
    assert!(
        diags.iter().any(|d| d.to_string().contains("count")),
        "诊断要点名 `count`：{diags:?}"
    );
}

/// 份数也可以直接写成一摞值：一列有几个，就复制几份。
///
/// 文件里已经有这一列时，再让场景另交一个「几项」是同一个数说两遍；`for` 收一摞
/// 值就是在说「一列一列地来」，和语句那边的规则是一样的。
#[test]
fn the_number_of_copies_can_be_a_run_itself() {
    let mut vars = Vars::new();
    vars.insert("tops".to_string(), Var::Nums(vec![100.0, 70.0, 40.0]));
    let fig = compile_with(
        "let row = $( $tops + 5 ) for $tops;\nrect (0, $row) (10, $( $row + 1 )) fill=gap;",
        &vars,
    )
    .expect("应该编译得过");
    let bottoms: Vec<f32> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Rect { max, .. } => Some(max.y),
            _ => None,
        })
        .collect();
    assert_eq!(bottoms, vec![106.0, 76.0, 46.0]);
}

/// 一页自己算出来的数能读回来：图有多高、带从哪儿起，是版面的决定，
/// 伸手去掏它的人（命中测试）不该另抄一份。
#[test]
fn a_compiled_figure_hands_back_the_numbers_it_defined() {
    let mut vars = Vars::new();
    vars.insert("radius".to_string(), Var::Num(200.0));
    let fig = compile_with(
        "let inner = $( 0.100 * $radius );\nlet outer = $( 0.245 * $radius );\n\
         let rows = $( $i * 10 ) for 4;\n\
         circle (0, 0) r=$outer fill=gap;",
        &vars,
    )
    .expect("应该编译得过");
    assert_eq!(fig.number("inner"), Some(20.0));
    assert_eq!(fig.number("outer"), Some(49.0));
    // 一摞数不是「一个数」，字也不是：问不到就得说没有。
    assert_eq!(fig.number("rows"), None, "a run is not a number");
    assert_eq!(fig.number("radius"), None, "the bag is not the page's");
    assert_eq!(fig.number("nothing"), None);
}

/// `$i` 在一份里就是这一份的号，从头数起是 1。
#[test]
fn the_copy_number_starts_at_one() {
    let fig = ok("let n = $i for 3;\nrect (0, $n) (1, $( $n + 100 )) fill=gap;");
    let bottoms: Vec<f32> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Rect { max, .. } => Some(max.y),
            _ => None,
        })
        .collect();
    assert_eq!(bottoms, vec![101.0, 102.0, 103.0]);
}

/// `valign=middle` 把一个点从基线挪到行心，用的是这一个字面的度量。
#[test]
fn valign_places_a_line_by_its_middle() {
    let fig = ok("text (0, 0) \"x\" size=10 valign=middle;");
    let Item::Text { pos, .. } = &fig.items[0] else {
        panic!("应该是一段文字");
    };
    let want = -(helixsvg::font::ascent() - helixsvg::font::descent()) * 0.5 * 10.0;
    assert!((pos.y - want).abs() < 1e-4, "{} vs {want}", pos.y);
}

/// 没写 `valign` 就还是基线：老图一个像素都不动。
#[test]
fn text_still_lands_on_its_baseline_by_default() {
    let fig = ok("text (0, 0) \"x\" size=10;");
    let Item::Text { pos, .. } = &fig.items[0] else {
        panic!("应该是一段文字");
    };
    assert_eq!(pos.y, 0.0);
    assert!(err("text (0, 0) \"x\" valign=center;").contains("`valign=center`"));
}

/// `rotate=` 把一段字在原地转过来：中轴是它自己那个盒子的中心，宽高跟着换。
#[test]
fn a_turned_run_turns_in_place() {
    let flat = ok("text (0, 0) \"abc\" size=10 mono anchor=c valign=middle;");
    let up = ok("text (0, 0) \"abc\" size=10 mono anchor=c valign=middle rotate=90;");
    let centre = |fig: &helixsvg::Figure| {
        P::new(
            (fig.bounds.min.x + fig.bounds.max.x) * 0.5,
            (fig.bounds.min.y + fig.bounds.max.y) * 0.5,
        )
    };
    let (a, b) = (centre(&flat), centre(&up));
    assert!(
        (a.x - b.x).abs() < 1e-3 && (a.y - b.y).abs() < 1e-3,
        "中点不动"
    );
    // 三个字母、字号 10：横着是 18 宽 12 高，竖起来正好换过来。
    let size = |fig: &helixsvg::Figure| {
        (
            fig.bounds.max.x - fig.bounds.min.x,
            fig.bounds.max.y - fig.bounds.min.y,
        )
    };
    let (fw, fh) = size(&flat);
    let (uw, uh) = size(&up);
    assert!((uw - fh).abs() < 1e-3, "{uw} vs {fh}");
    assert!((uh - fw).abs() < 1e-3, "{uh} vs {fw}");
}

/// 转向（含组转过来的）写进 IR；不写就是零，老图一个像素都不动。
#[test]
fn the_turn_is_carried_into_the_ir_and_composes_with_a_group() {
    let fig = ok("text (0, 0) \"x\" rotate=30;\ntext (0, 20) \"x\";");
    let turns: Vec<f32> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { rotate, .. } => Some(*rotate),
            _ => None,
        })
        .collect();
    assert_eq!(turns, vec![30.0, 0.0]);
    let grouped = ok("group rotate=30 {\n  text (0, 0) \"x\" rotate=10;\n}");
    let Item::Text { rotate, .. } = &grouped.items[0] else {
        panic!("应该是一段文字");
    };
    assert!((rotate - 40.0).abs() < 1e-4, "{rotate}");
}

/// 文字没有透明度：这个键会被当成样式收下，然后丢掉——句子编得出来，画面
/// 不动，作者对着一条本该消失的行看。淡写在颜色上，不出现就交空串。
#[test]
fn a_run_has_no_opacity() {
    let message = err("text (0, 0) \"x\" opacity=0;");
    assert!(message.contains("opacity"), "{message}");
    // 颜色上的 alpha 还是可以的：那是同一件事说得出的那个写法。
    ok("text (0, 0) \"x\" color=text_dim@0.4;");
    // 从样式继承来的也一样：解析器看不见它，编译这一遍要拦下。
    let message = err("style dim = opacity=0.4; text (0, 0) \"x\" style=dim;");
    assert!(message.contains("opacity"), "{message}");
    // 公式也没有这个键：它同样会收下一个不读的样式。
    let message = err("math (0, 0) \"x\" opacity=0.5;");
    assert!(message.contains("opacity"), "{message}");
}

/// 只属于文字的键，写在别处要报错；`rotate` 是其中之一。
#[test]
fn a_turn_is_not_a_key_of_a_line() {
    let message = err("line (0,0) (10,0) rotate=30;");
    assert!(message.contains("rotate"), "{message}");
}

/// 文字槽也收数：几位小数、补几位、前面加什么，都由这一句说，场景不必先把它拼成字。
#[test]
fn a_text_slot_prints_a_number_the_way_the_statement_says() {
    let fig = ok("text (0, 0) 0.083333 decimals=2;\n\
         text (0, 10) 1 decimals=0 pad=2 prefix=\"L\";\n\
         text (0, 20) 0.4 decimals=2 prefix=\"+\";\n\
         text (0, 30) 12;");
    let printed: Vec<&str> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    // 不写 `decimals` 就是两位，和句子里 `{name}` 的默认一致。
    assert_eq!(printed, vec!["0.08", "L01", "+0.4", "12.0"]);
}

/// 五种印法是场景里那五个格式化函数的搬运：同样的数印同样的字，画面才不会动。
#[test]
fn a_text_slot_prints_a_quantity_the_way_the_library_prints_it() {
    let fig = ok("text (0, 0) 0.05 format=p;\n\
         text (0, 10) 0.00002 format=p;\n\
         text (0, 20) 0.003361 format=sci;\n\
         text (0, 30) 0.00000112 format=sci;\n\
         text (0, 40) 1234567 format=si;\n\
         text (0, 50) 1500 format=si;\n\
         text (0, 60) 1500000000000 format=bases;\n\
         text (0, 70) 2000000000 format=bases;\n\
         text (0, 80) 6 format=plain;\n\
         text (0, 90) 32.5 format=plain;\n\
         text (0, 100) 0 format=plain;");
    let printed: Vec<&str> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    // 四位去零 / 小于 1e-4 走指数 / 期望次数 / 计数写短 / 碱基单位 / 卡片平写。
    assert_eq!(
        printed,
        vec![
            "0.05", "2e-5", "0.00336", "1.1e-6", "1.2M", "2k", "1.5 Tb", "2 Gb", "6",
            "32.5", "0"
        ]
    );
}

/// 印法自己定小数位，所以 `decimals=` 是冲突而不是覆盖；不认识的印法要点名。
#[test]
fn a_format_is_chosen_not_guessed() {
    let clash = err("text (0, 0) 0.05 format=p decimals=2;");
    assert!(clash.contains("decimals"), "{clash}");
    let unknown = err("text (0, 0) 0.05 format=percent;");
    assert!(unknown.contains("印法"), "{unknown}");
}

/// 一张表按概率加权相加出来的分数：四位够（`1/16` 是 `0.0625`），整整一格
/// 不该带 `.0`。两位会把它印成 `0.06`，`decimals=` 会把 `-1` 印成 `-1.0`——
/// 前一个是精度，后一个是小数位，两种都不是这个数的写法。
#[test]
fn a_sum_keeps_its_four_places_and_drops_a_whole_one() {
    let fig = ok("text (0, 0) 0.0625 format=num;\n\
         text (0, 10) -1 format=num;\n\
         text (0, 20) 0 format=num;\n\
         text (0, 30) 0.5 format=num;\n\
         text (0, 40) -0.1875 format=num;\n\
         text (0, 50) -0.000001 format=num;");
    let printed: Vec<&str> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    // 最后一项落在四位以内就是 `-0`，读成 `0`——与 `p` 的边界同一个。
    assert_eq!(printed, vec!["0.0625", "-1", "0", "0.5", "-0.1875", "0"]);
}

/// 差额的写法：三位、符号常在。`0.25` 是 `+0.250`，`0` 是 `+0.000`——这个数
/// "往哪边差"是它的一半意思，所以正号不是装饰。
#[test]
fn a_diff_keeps_its_sign() {
    let fig = ok("text (0, 0) 0.25 format=signed;\n\
         text (0, 10) -0.18 format=signed;\n\
         text (0, 20) 0 format=signed;\n\
         text (0, 30) 0.6432 format=signed;");
    let printed: Vec<&str> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(printed, vec!["+0.250", "-0.180", "+0.000", "+0.643"]);
}

/// 一个计数之差：整数、正号常在，零也带号——`lambda` 格子里的分数。
///
/// 与 `signed` 分开是因为它们不是同一类数：份额要三位小数（`+0.250`），
/// 计数没有小数位可留，`signed` 会把 `+1` 印成 `+1.000`。
#[test]
fn a_tally_keeps_its_sign_and_no_places() {
    let fig = ok("text (0, 0) 1 format=tally;\n\
         text (0, 10) -2 format=tally;\n\
         text (0, 20) 0 format=tally;\n\
         text (0, 30) 2.4 format=tally;");
    let printed: Vec<&str> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(printed, vec!["+1", "-2", "+0", "+2"]);
}

/// 表盘读数与数量读数要的是两件事：一个说"就印两位"，一个说"最多两位"。
/// `decimals=2` 下 0.4 是 `0.4`，`fixed=2` 下 0.4 是 `0.40`——账本那一列的
/// 两位数要对齐，靠的是后者。
#[test]
fn a_dial_keeps_its_places_and_a_quantity_drops_them() {
    let fig = ok("text (0, 0) 0.4 decimals=2;\n\
         text (0, 10) 0.4 fixed=2;\n\
         text (0, 20) 1 fixed=2;\n\
         text (0, 30) 0.4567 fixed=2;\n\
         text (0, 40) 12 fixed=0;");
    let printed: Vec<&str> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(printed, vec!["0.4", "0.40", "1.00", "0.46", "12"]);
}

/// 宽度与表盘也是同一件事的两个说法：都定小数位，一起写就说不清听谁的。
#[test]
fn a_width_is_a_dial_and_not_a_quantity() {
    let clash = err("text (0, 0) 0.05 fixed=2 decimals=2;");
    assert!(clash.contains("fixed"), "{clash}");
    let with_form = err("text (0, 0) 0.05 format=p fixed=2;");
    assert!(with_form.contains("fixed"), "{with_form}");
}

/// 一条 p 值轴、一条期望次数轴、一条深度轴都按十进位等距：位置要 `log10` 才成比例。
#[test]
fn logarithms_and_exponents_are_part_of_the_arithmetic() {
    let fig = ok("text (0, 0) $( log10(1000) ) decimals=0;\n\
         text (0, 10) $( log10(0.001) ) decimals=0;\n\
         text (0, 20) $( ln(exp(2)) ) decimals=0;\n\
         text (0, 30) $( exp(0) ) decimals=0;");
    let printed: Vec<&str> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(printed, vec!["3", "-3", "2", "1"]);
    // 对数只对正数：0 与负数报错，不返回一个读不出来的数。
    assert!(err("text (0, 0) $( ln(0) );").contains("ln"));
    assert!(err("text (0, 0) $( log10(-1) );").contains("log10"));
    assert!(err("text (0, 0) $( exp(1000) );").contains("exp"));
}

/// 一串数里有的行还是空：`""` 照旧，`decimals`/`prefix` 不会漏给编译器。
#[test]
fn a_text_slot_takes_a_string_and_consumes_the_number_keys() {
    let fig = ok("text (0, 0) \"\" decimals=2 prefix=\"+\";");
    let Item::Text { text, .. } = &fig.items[0] else {
        panic!("应该是一段文字");
    };
    assert_eq!(text, "");
}

/// 既没字也没数：说清楚这一句该写成什么。
#[test]
fn a_text_slot_needs_something_to_print() {
    let msg = err("text (0, 0) size=10;");
    assert!(msg.contains("`text` 写成"), "{msg}");
    let both = err("text (0, 0) \"a\" 1 decimals=0;");
    assert!(both.contains("`text` 写成"), "{both}");
}

/// `let` 不留给解析器，但行号要留住：错在第 4 行就得说第 4 行。
#[test]
fn a_definition_keeps_the_lines_under_it_where_they_were() {
    let msg = err("let a = 1;\nlet b = 2;\nlet c = 3;\ncircle (0, 0) r=1 missing=1;");
    assert!(msg.starts_with("4:"), "{msg}");
}

/// 名字只在这一张图里，错了要说清楚错在哪个名字。
#[test]
fn a_definition_is_checked_when_it_is_written() {
    assert!(err("let a = $nope + 1;").contains("`nope`"));
    assert!(err("let a = 1;\nlet a = 2;").contains("已经定过"));
    assert!(err("let i = 1;").contains("保留名"));
    assert!(err("let = 1;").contains("不是一个名字"));
    assert!(err("let a = 1 / 0;").contains("除以 0"));
    assert!(err("let a = 1 for -1;").contains("个数"));
}

/// 算式里只能有一个数：一串值要靠 `$i` 一份一份拿，不能整个进算式。
#[test]
fn an_expression_takes_one_number_and_not_a_column() {
    let mut vars = Vars::new();
    vars.insert("run".to_string(), Var::Nums(vec![1.0, 2.0]));
    let msg = match compile_with("let a = $run * 2;", &vars) {
        Ok(_) => panic!("应该报错"),
        Err(diags) => diags.iter().map(|d| d.to_string()).collect::<String>(),
    };
    assert!(msg.contains("一串值"), "{msg}");
}

/// 值位置上可以取一：`pick( 条件, 这一个, 那一个 )`。
///
/// 这是"图需要挑一个名字"的唯一写法，也是排序之外图里唯一还缺的东西
/// （`docs/LESSONS.md` §182）。条件是一条算式，所以 `>`、`&&` 都能写；
/// 两臂是名字，于是颜色不必先在场景里挑好再当一列交上来。
#[test]
fn a_value_can_be_chosen_between_two_names() {
    let fig = ok("rect (0, 0) (10, 10) fill=pick( 1 < 2, accent, gap );");
    let Item::Rect { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是矩形");
    };
    assert_eq!(
        style.fill,
        Some(helixsvg::palette::get("accent").expect("a colour"))
    );

    let fig = ok("rect (0, 0) (10, 10) fill=pick( 2 < 1, accent, gap );");
    let Item::Rect { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是矩形");
    };
    assert_eq!(
        style.fill,
        Some(helixsvg::palette::get("gap").expect("a colour"))
    );
}

/// 两臂里也能有 `$`，所以一条按行取色的语句不必先在场景里摊成两列。
#[test]
fn a_chosen_arm_is_spelled_like_any_other_name() {
    let mut vars = helixsvg::Vars::new();
    vars.insert(
        "rows".to_string(),
        helixsvg::Var::Records(vec![
            [("n".to_string(), helixsvg::Var::Num(1.0))]
                .into_iter()
                .collect(),
            [("n".to_string(), helixsvg::Var::Num(0.0))]
                .into_iter()
                .collect(),
        ]),
    );
    let figure = match helixsvg::compile_with(
        "rect (0, 0) (10, 10) fill=pick( $rows:n > 0.5, accent, gap );",
        &vars,
    ) {
        Ok(figure) => figure,
        Err(diags) => panic!(
            "{}",
            diags
                .iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        ),
    };
    let fills: Vec<String> = figure
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Rect { style, .. } => style.fill.map(|c| format!("{c:?}")),
            _ => None,
        })
        .collect();
    assert_eq!(fills.len(), 2, "one rect per row");
    assert_ne!(fills[0], fills[1], "the two rows take two colours");
}

/// 一条 `pick` 里再嵌一条：两个判断就是一个四选一。
#[test]
fn a_pick_can_be_an_arm_of_a_pick() {
    let fig = ok("rect (0, 0) (10, 10) fill=pick( 1, pick( 0, warm, match ), miss );");
    let Item::Rect { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是矩形");
    };
    assert_eq!(
        style.fill,
        Some(helixsvg::palette::get("match").expect("a colour"))
    );
}

/// `pick` 是个名字，不是算式里的函数：参数少一个就报错，报在它自己身上。
#[test]
fn a_pick_says_how_many_things_it_needs() {
    let message = err("rect (0, 0) (10, 10) fill=pick( 1, accent );");
    assert!(message.contains("三样"), "{message}");
    // 字符串里那个词还是字：`"pick( … )"` 不会被当成取一。
    let fig = ok("text (0, 0) \"pick( 1, accent )\" size=12 color=text;");
    let Item::Text { text, .. } = &fig.items[0] else {
        panic!("第一个图元应该是字");
    };
    assert_eq!(text, "pick( 1, accent )");
}

/// `pick` 取出的那个名字不带两边的空白——`… )@0.45` 紧跟着写的透明度还算数。
///
/// 名字后面写 `@` 是"这个名字淡一点"，而解析器只在数字紧跟词尾时把 `@` 粘上去；
/// 取一的某一臂一旦把 `)` 前的空格一起交出来，`accent @0.45` 就成了两个记号，
/// 报的是"不认识字符 @"。两臂都是名字，所以交出去之前先掐掉空白。
#[test]
fn a_picked_name_carries_no_blanks() {
    let figure = ok("rect (0, 0) (10, 10) fill=pick( 0, warm, accent )@0.45;");
    let Item::Rect { style, .. } = &figure.items[0] else {
        panic!("第一个图元应该是矩形");
    };
    let fill = style.fill.expect("a colour");
    assert!((fill.a - 0.45).abs() < 0.01, "{fill:?}");
}

/// 两个颜色按量调成一个：`mix( 甲, 乙, 量 )`。
///
/// 与场景里 `theme::mix` 同一个式子（sRGB 四通道线性插值，量夹在 0..1），
/// 出来是 `#rrggbbaa`。这是"一个颜色弱一点"的唯一写法，也是最后一样只写在
/// Rust 里的算术（`docs/LESSONS.md` §183）。
#[test]
fn a_colour_can_be_mixed_from_two() {
    let fig = ok("rect (0, 0) (10, 10) fill=mix( bg, accent, 0.5 );");
    let Item::Rect { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是矩形");
    };
    let bg = helixsvg::palette::get("bg").expect("a colour");
    let accent = helixsvg::palette::get("accent").expect("a colour");
    // 混出来的颜色写成 `#rrggbbaa`，所以它回来时是八个位一通道的那个数——
    // 这是搬图唯一有损的一步（`LESSONS.md` §139），差不超过一档。
    let near = |got: f32, want: f32| (got - want).abs() <= 1.0 / 255.0;
    let half = style.fill.expect("a colour");
    assert!(near(half.r, (bg.r + accent.r) / 2.0), "{}", half.r);
    assert!(near(half.g, (bg.g + accent.g) / 2.0), "{}", half.g);
    assert!(near(half.b, (bg.b + accent.b) / 2.0), "{}", half.b);
    assert_eq!(half.a, 1.0);
}

/// 量夹在 0..1：`mix(a, b, 2)` 就是 `b`，不是把两个通道推到界外。
#[test]
fn a_mix_amount_is_clamped() {
    let figure = |amount: &str| {
        let src = format!("rect (0, 0) (10, 10) fill=mix( bg, accent, {amount} );");
        match compile(&src) {
            Ok(figure) => match &figure.items[0] {
                Item::Rect { style, .. } => style.fill,
                _ => panic!("第一个图元应该是矩形"),
            },
            Err(diags) => panic!("{diags:?}"),
        }
    };
    assert_eq!(figure("2"), figure("1"));
    assert_eq!(figure("-1"), figure("0"));
}

/// 两臂与量都照常过一遍替换：一条按行取色的语句不必先摊成三列。
#[test]
fn a_mix_takes_its_amount_from_the_bag() {
    let mut vars = helixsvg::Vars::new();
    vars.insert(
        "rows".to_string(),
        helixsvg::Var::Records(vec![
            [("t".to_string(), helixsvg::Var::Num(0.0))]
                .into_iter()
                .collect(),
            [("t".to_string(), helixsvg::Var::Num(1.0))]
                .into_iter()
                .collect(),
        ]),
    );
    let figure = match helixsvg::compile_with(
        "rect (0, 0) (10, 10) fill=mix( bg, accent, $rows:t );",
        &vars,
    ) {
        Ok(figure) => figure,
        Err(diags) => panic!(
            "{}",
            diags
                .iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        ),
    };
    let fills: Vec<helixsvg::Rgba> = figure
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Rect { style, .. } => style.fill,
            _ => None,
        })
        .collect();
    assert_eq!(fills.len(), 2);
    // 两端就是两个本色，但都过了 `#rrggbbaa` 那一道（一档之内）。
    let near = |got: helixsvg::Rgba, want: helixsvg::Rgba| {
        (got.r - want.r).abs() <= 1.0 / 255.0
            && (got.g - want.g).abs() <= 1.0 / 255.0
            && (got.b - want.b).abs() <= 1.0 / 255.0
    };
    assert!(near(
        fills[0],
        helixsvg::palette::get("bg").expect("a colour")
    ));
    assert!(near(
        fills[1],
        helixsvg::palette::get("accent").expect("a colour")
    ));
}

/// 写错一个颜色名要说清楚是甲色还是乙色，缺参数也要说。
#[test]
fn a_mix_says_which_ink_it_cannot_read() {
    let message = err("rect (0, 0) (10, 10) fill=mix( bg, acent, 0.5 );");
    assert!(message.contains("乙色"), "{message}");
    assert!(message.contains("accent"), "{message}");
    let message = err("rect (0, 0) (10, 10) fill=mix( bg, accent );");
    assert!(message.contains("三个"), "{message}");
}

/// 零号字就是不画：`net` 用 `width()` 量出名字比条宽，把字号乘成 0。
#[test]
fn a_zero_size_text_is_not_written() {
    let fig = ok(
        "let wide = 0;\ntext (0, 0) \"A1 860\" size=$( 15 * $wide );\nrect (0, 0) (10, 10) fill=accent;",
    );
    assert_eq!(fig.items.len(), 2, "IR 里两条都在，宽为零而已");
    let svg = helixsvg::svg::to_svg(&fig);
    assert!(!svg.contains("<text"), "{svg}");
    assert!(svg.contains("<rect"), "别的照写：{svg}");

    let fig = ok("let wide = 1;\ntext (0, 0) \"A1 860\" size=$( 15 * $wide );");
    assert!(helixsvg::svg::to_svg(&fig).contains("font-size=\"15\""));
}
