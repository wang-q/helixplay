//! The formula side of the crate: what `math` hands to a renderer.
//!
//! The SVG writer takes the engine's own document, but a screen has to place
//! each glyph itself — so the same layout pass also has to come out as a flat
//! list of pieces with positions. These tests pin that list: which pieces, where,
//! how big, and which face.

use helixsvg::MathStyle;
use helixsvg::ir::{MathPart, Rgba};
use helixsvg::math;

const INK: Rgba = Rgba::rgb(1.0, 1.0, 1.0);

fn glyphs(parts: &[MathPart]) -> Vec<(char, f32, f32, f32)> {
    parts
        .iter()
        .filter_map(|part| match part {
            MathPart::Glyph { at, size, ch, .. } => Some((*ch, at.x, at.y, *size)),
            _ => None,
        })
        .collect()
}

#[test]
fn subscripts_shrink_and_stay_on_the_baseline() {
    let set = math::typeset("F_{ST}", 20.0, INK, MathStyle::Display).expect("typeset");
    let g = glyphs(&set.parts);
    assert_eq!(g.len(), 3, "{g:?}");

    let (base, base_x, base_y, base_size) = g[0];
    assert_eq!(base, 'F');
    assert_eq!((base_x, base_y), (0.0, 0.0), "第一个字形就在基线上");
    assert!((base_size - 20.0).abs() < 1e-3);

    for (ch, x, y, size) in &g[1..] {
        assert!(*size < base_size, "{ch} 应当是小号");
        assert!((*size / base_size - 0.7).abs() < 0.01, "{ch}: {size}");
        // A subscript drops below the baseline, but not by a whole line.
        assert!(*y < 0.0 && *y > -base_size * 0.5, "{ch} 下标落在 {y}");
        assert!(*x > base_x, "{ch} 应当排在后边");
    }
}

#[test]
fn a_fraction_has_a_bar_and_two_halves() {
    let set = math::typeset(r"\frac{Var(p)}{2}", 20.0, INK, MathStyle::Display)
        .expect("typeset");
    let bars: Vec<_> = set
        .parts
        .iter()
        .filter_map(|part| match part {
            MathPart::Rule {
                at,
                width,
                thickness,
                ..
            } => Some((at.x, at.y, *width, *thickness)),
            _ => None,
        })
        .collect();
    assert_eq!(bars.len(), 1, "一条分式线");
    let (x, y, width, thickness) = bars[0];
    assert!(thickness > 0.0 && thickness < 2.0, "线粗 {thickness}");
    assert!(width > 0.0);

    // Numerator above the bar, denominator below it: that is the whole point of
    // returning a baseline and not a box.
    let g = glyphs(&set.parts);
    let above = g.iter().filter(|(_, _, gy, _)| *gy > y).count();
    let below = g.iter().filter(|(_, _, gy, _)| *gy < y).count();
    assert!(above >= 3, "分子 {} 个字形", above);
    assert!(below >= 1, "分母 {} 个字形", below);
    assert!(x >= 0.0 && x + width <= set.metrics.width + 1.0, "线不出盒");
}

#[test]
fn pieces_stay_inside_the_measured_box() {
    let size = 18.0;
    for latex in [
        r"F_{ST} = \frac{Var(p)}{\bar p\,\bar q}",
        r"d_N/d_S",
        r"10^{-50}",
        r"\Sigma m^{2}",
    ] {
        let set = math::typeset(latex, size, INK, MathStyle::Display).expect(latex);
        assert!(set.metrics.width > 0.0 && set.metrics.ascent > 0.0);
        for part in &set.parts {
            let MathPart::Glyph { at, .. } = part else {
                continue;
            };
            assert!(at.x >= -0.5, "{latex}: 字形跑到左边 {}", at.x);
            assert!(
                at.x <= set.metrics.width + 0.5,
                "{latex}: 字形跑出右边 {} > {}",
                at.x,
                set.metrics.width
            );
            assert!(at.y <= set.metrics.ascent + 1.0, "{latex}: 高出盒子");
            assert!(at.y >= -set.metrics.descent - 1.0, "{latex}: 低过盒子");
        }
    }
}

#[test]
fn variables_are_italic_and_operators_are_not() {
    // The reason formulas cannot be set in the UI font: `Var` is upright, the
    // `p` inside it is not, and `=` is neither.
    let set = math::typeset(r"\mathrm{Var}(p) = 1", 18.0, INK, MathStyle::Display)
        .expect("typeset");
    let faces: Vec<(char, String)> = set
        .parts
        .iter()
        .filter_map(|part| match part {
            MathPart::Glyph { face, ch, .. } => Some((*ch, face.clone())),
            _ => None,
        })
        .collect();
    let face_of = |target: char| {
        faces
            .iter()
            .find(|(ch, _)| *ch == target)
            .map(|(_, face)| face.clone())
            .unwrap_or_default()
    };
    assert!(face_of('V').contains("Regular"), "正体: {}", face_of('V'));
    assert!(face_of('p').contains("Italic"), "斜体: {}", face_of('p'));
    assert!(face_of('=').contains("Regular"), "符号: {}", face_of('='));
}

#[test]
fn every_face_has_an_embedded_file() {
    // The renderer asks for a face by the name the engine prints; if the name
    // and the file ever drift apart the glyphs would silently fall back.
    for face in [
        "Main-Regular",
        "Math-Italic",
        "Size4-Regular",
        "AMS-Regular",
    ] {
        let file = math::ttf_file(face).unwrap_or_else(|| panic!("{face} 没有文件"));
        assert!(file.starts_with("KaTeX_"), "{file}");
        let bytes = math::font_bytes(face).expect("bytes");
        assert!(bytes.len() > 1024, "{face} 只有 {} 字节", bytes.len());
    }
    assert!(
        math::ttf_file("Cjk-Regular").is_none(),
        "没有内嵌的中文字面"
    );
}

#[test]
fn a_part_can_be_an_outline() {
    // Braces really are outlines — 400-odd path commands of them — so the piece
    // list has to carry that shape even though most formulas never need it.
    let set = math::typeset(r"\overbrace{1+2}", 18.0, INK, MathStyle::Display)
        .expect("typeset");
    let paths = set
        .parts
        .iter()
        .filter(|part| matches!(part, MathPart::Path { .. }))
        .count();
    assert_eq!(paths, 1, "上花括号是一条轮廓");
}

#[test]
fn a_radical_is_a_glyph_and_a_rule() {
    // Worth pinning: `\sqrt` is *not* an outline, so a renderer with no path
    // filler still draws it. The overbar is a rule, which is the only extra.
    let set =
        math::typeset(r"\sqrt{2}", 18.0, INK, MathStyle::Display).expect("typeset");
    let g = glyphs(&set.parts);
    assert!(g.iter().any(|(ch, _, _, _)| *ch == '√'), "根号字形: {g:?}");
    let bars = set
        .parts
        .iter()
        .filter(|part| matches!(part, MathPart::Rule { .. }))
        .count();
    assert_eq!(bars, 1, "根号上的横线");
}

#[test]
fn a_stretchy_delimiter_picks_a_bigger_face() {
    let set = math::typeset(r"\left(\frac{1}{2}\right)", 18.0, INK, MathStyle::Display)
        .expect("typeset");
    let faces: Vec<String> = set
        .parts
        .iter()
        .filter_map(|part| match part {
            MathPart::Glyph { face, .. } => Some(face.clone()),
            _ => None,
        })
        .collect();
    assert!(
        faces.iter().any(|f| f.starts_with("Size")),
        "伸缩括号应当来自 Size 字面: {faces:?}"
    );
    assert!(faces.iter().any(|f| f == "Main-Regular"), "数字还是正体");
}

#[test]
fn the_box_outside_is_still_the_figures_business() {
    for bad in [r"\color{red} x", r"\Huge x", r"\text{x}"] {
        let err = math::typeset(bad, 12.0, INK, MathStyle::Display).expect_err(bad);
        assert!(err.contains("公式"), "{bad}: {err}");
    }
}

/// The measured box of the first (and only) formula a source compiles to.
fn boxed(src: &str) -> helixsvg::MathBox {
    let figure = helixsvg::compile(src).unwrap_or_else(|d| panic!("{src}: {d:?}"));
    match figure.items.first() {
        Some(helixsvg::Item::Math { metrics, .. }) => *metrics,
        other => panic!("expected one formula, got {other:?}"),
    }
}

#[test]
fn a_sum_stacks_its_limits_only_when_it_stands_alone() {
    // Display style puts the limits over and under the operator; text style
    // pushes them to its right. So the standing formula is taller and the
    // inline one is wider — the same formula, two shapes.
    let display = boxed(r#"math (0, 0) "\sum_{i=1}^{n} x_{i}" size=20;"#);
    let inline = boxed(r#"math (0, 0) "\sum_{i=1}^{n} x_{i}" inline size=20;"#);
    assert!(
        display.ascent > inline.ascent + 2.0,
        "display {} vs inline {}",
        display.ascent,
        inline.ascent
    );
    assert!(
        display.width < inline.width - 1.0,
        "display {} vs inline {}",
        display.width,
        inline.width
    );
}

#[test]
fn a_fraction_is_full_size_when_display_and_cramped_when_inline() {
    let display = boxed(r#"math (0, 0) "\frac{a}{b}" size=20;"#);
    let inline = boxed(r#"math (0, 0) "\frac{a}{b}" inline size=20;"#);
    assert!(
        display.ascent > inline.ascent + 1.0,
        "display {} vs inline {}",
        display.ascent,
        inline.ascent
    );
    assert!(
        display.descent > inline.descent + 1.0,
        "display {} vs inline {}",
        display.descent,
        inline.descent
    );
}

#[test]
fn a_formula_stands_alone_unless_it_asks_for_inline() {
    // The default is display, which is the opposite of TeX's own default: a
    // figure has no prose line to sit inside.
    let plain = boxed(r#"math (0, 0) "\sum_{i=1}^{n} x_{i}";"#);
    let explicit = boxed(r#"math (0, 0) "\sum_{i=1}^{n} x_{i}" display;"#);
    assert!((plain.ascent - explicit.ascent).abs() < 1e-6);
    assert!((plain.descent - explicit.descent).abs() < 1e-6);
    assert!((plain.width - explicit.width).abs() < 1e-6);
    let inline = boxed(r#"math (0, 0) "\sum_{i=1}^{n} x_{i}" inline;"#);
    assert!(plain.ascent > inline.ascent + 2.0);
}

#[test]
fn inline_and_display_together_are_named() {
    let diags =
        helixsvg::compile(r#"math (0, 0) "x" inline display;"#).expect_err("both");
    assert!(
        diags.iter().any(|d| d.msg.contains("只能写一个")),
        "{diags:?}"
    );
}

#[test]
fn a_flag_with_a_value_is_not_a_key() {
    let diags = helixsvg::compile(r#"math (0, 0) "x" inline=true;"#).expect_err("value");
    assert!(diags.iter().any(|d| d.msg.contains("裸标志")), "{diags:?}");
}

#[test]
fn each_face_states_its_own_baseline() {
    // `hhea`, in em. Two faces, two different numbers — which is the whole
    // reason one `BASELINE_EM` for the family was wrong: an italic variable and
    // a roman digit do not sit on the same line when they share it.
    let (ascent, descent) =
        helixsvg::math::vertical("Main-Regular").expect("Main-Regular");
    assert!((ascent - 0.903).abs() < 1e-4, "{ascent}");
    assert!((descent - 0.272).abs() < 1e-4, "{descent}");
    let (ascent, descent) =
        helixsvg::math::vertical("Math-Italic").expect("Math-Italic");
    assert!((ascent - 0.717).abs() < 1e-4, "{ascent}");
    assert!((descent - 0.218).abs() < 1e-4, "{descent}");
    // A name with no embedded file has no metrics, and says so rather than
    // borrowing another face's.
    assert!(helixsvg::math::vertical("Cjk-Regular").is_none());
}
