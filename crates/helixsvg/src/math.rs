//! Bridge to the LaTeX engine.
//!
//! This is the only place that knows the engine exists. Everything above it
//! speaks in `MathBox` and logical pixels; swapping the engine means rewriting
//! this file and nothing else.
//!
//! Coordinate trap: the engine lays out in em units with **y pointing down** and
//! the baseline at `y = height`. That flip is done here, once, and has nothing
//! to do with the flip the SVG writer does for the whole figure.

use ratex_types::MathStyle as Engine;

use crate::ir::{MathBox, MathPart, MathStyle, P, PathCmd, Rgba};

/// A typeset formula, ready to be dropped into an SVG document.
pub struct Fragment {
    /// Inner markup: paths, text and rules, in the fragment's own viewport.
    pub body: String,
    /// `viewBox` of that viewport, copied from the engine's own document.
    pub view_box: String,
    /// Viewport width in logical pixels.
    pub width: f32,
    /// Viewport height in logical pixels.
    pub height: f32,
    /// Distance from the top of the viewport down to the baseline.
    pub ascent: f32,
}

/// A formula laid out once: what it measures, and what it is made of.
#[derive(Debug)]
pub struct Typeset {
    /// Measured box, in logical pixels.
    pub metrics: MathBox,
    /// Drawable pieces, in the formula's own frame.
    pub parts: Vec<MathPart>,
}

fn box_of(
    latex: &str,
    ink: Rgba,
    style: MathStyle,
) -> Result<ratex_layout::LayoutBox, String> {
    check(latex)?;
    let nodes = ratex_parser::parse(latex).map_err(|e| format!("{e:?}"))?;
    // The engine's `Text` is TeX's text style, which is the one an inline
    // formula gets. Spelling the mapping here rather than re-exporting the
    // engine's enum keeps the rest of the crate from learning eight style names
    // it never uses.
    let engine = match style {
        MathStyle::Display => Engine::Display,
        MathStyle::Inline => Engine::Text,
    };
    let opts = ratex_layout::LayoutOptions::default()
        .with_style(engine)
        .with_color(ratex_types::Color::new(ink.r, ink.g, ink.b, ink.a));
    Ok(ratex_layout::layout(&nodes, &opts))
}

/// Commands that would reach outside the box: colour, size and page-break
/// control belong to the figure, not to the formula.
const FORBIDDEN: [&str; 12] = [
    "\\color",
    "\\text",
    "\\textbf",
    "\\huge",
    "\\Huge",
    "\\LARGE",
    "\\Large",
    "\\large",
    "\\small",
    "\\footnotesize",
    "\\scriptsize",
    "\\tiny",
];

fn check(latex: &str) -> Result<(), String> {
    for word in FORBIDDEN {
        if let Some(at) = latex.find(word) {
            let after = latex[at + word.len()..].chars().next();
            if after.is_some_and(|c| c.is_alphabetic()) {
                continue;
            }
            return Err(format!(
                "不许在公式里用 `{word}`，它改的是盒子外的东西（颜色用 `color=`，字号用 `size=`）"
            ));
        }
    }
    if latex.contains("\\\\") {
        return Err("公式里不许换行；要两行就写两条 `math`".to_string());
    }
    Ok(())
}

/// Measures a formula and cuts it into drawable pieces.
///
/// One parse and one layout pass, so the box and the pieces can never disagree.
pub fn typeset(
    latex: &str,
    size: f32,
    ink: Rgba,
    style: MathStyle,
) -> Result<Typeset, String> {
    let b = box_of(latex, ink, style)?;
    let list = ratex_layout::to_display_list(&b);
    // The engine works in em, y down, with the top of the box at y = 0. Our
    // frame is y up with the origin on the baseline.
    let asc = list.height as f32;
    let px = |v: f64| v as f32 * size;
    let up = |v: f64| (asc - v as f32) * size;
    let mut parts = Vec::with_capacity(list.items.len());
    for item in &list.items {
        parts.push(match item {
            ratex_types::display_item::DisplayItem::GlyphPath {
                x,
                y,
                scale,
                font,
                char_code,
                color,
            } => MathPart::Glyph {
                at: P::new(px(*x), up(*y)),
                size: px(*scale),
                face: font.clone(),
                ch: glyph_char(font, *char_code),
                color: rgba(*color),
            },
            ratex_types::display_item::DisplayItem::Line {
                x,
                y,
                width,
                thickness,
                color,
                ..
            } => MathPart::Rule {
                at: P::new(px(*x), up(*y)),
                width: px(*width),
                thickness: px(*thickness),
                color: rgba(*color),
            },
            ratex_types::display_item::DisplayItem::Rect {
                x,
                y,
                width,
                height,
                color,
            } => MathPart::Rect {
                // Bottom-left: `y` is the top edge, `height` grows downward.
                at: P::new(px(*x), up(*y + *height)),
                size: P::new(px(*width), px(*height)),
                color: rgba(*color),
            },
            ratex_types::display_item::DisplayItem::Path {
                x,
                y,
                commands,
                fill,
                color,
            } => {
                // Path coordinates are relative to `(x, y)`, all in em.
                let tx = *x;
                let ty = *y;
                let at = |qx: f64, qy: f64| P::new(px(tx + qx), up(ty + qy));
                let mut cmds = Vec::with_capacity(commands.len());
                for cmd in commands {
                    cmds.push(match *cmd {
                        ratex_types::path_command::PathCommand::MoveTo { x, y } => {
                            PathCmd::Move(at(x, y))
                        }
                        ratex_types::path_command::PathCommand::LineTo { x, y } => {
                            PathCmd::Line(at(x, y))
                        }
                        ratex_types::path_command::PathCommand::QuadTo {
                            x1,
                            y1,
                            x,
                            y,
                        } => PathCmd::Quad(at(x1, y1), at(x, y)),
                        ratex_types::path_command::PathCommand::CubicTo {
                            x1,
                            y1,
                            x2,
                            y2,
                            x,
                            y,
                        } => PathCmd::Cubic(at(x1, y1), at(x2, y2), at(x, y)),
                        ratex_types::path_command::PathCommand::Close => PathCmd::Close,
                    });
                }
                MathPart::Path {
                    cmds,
                    fill: *fill,
                    width: size * 0.04,
                    color: rgba(*color),
                }
            }
        });
    }
    Ok(Typeset {
        metrics: MathBox {
            width: list.width as f32 * size,
            ascent: list.height as f32 * size,
            descent: list.depth as f32 * size,
        },
        parts,
    })
}

/// Typesets a formula into an SVG fragment.
pub fn fragment(
    latex: &str,
    size: f32,
    ink: Rgba,
    style: MathStyle,
) -> Result<Fragment, String> {
    let b = box_of(latex, ink, style)?;
    let list = ratex_layout::to_display_list(&b);
    let opts = ratex_svg::SvgOptions {
        font_size: f64::from(size),
        // No padding: the caller positions the fragment by its baseline, and
        // padding would shift it by an amount nobody can see in the numbers.
        padding: 0.0,
        stroke_width: 1.0,
        embed_glyphs: true,
        font_dir: String::new(),
    };
    let doc = ratex_svg::render_to_svg(&list, &opts);
    let Some(open_at) = doc.find("<svg") else {
        return Err("公式排版没有产出 SVG".to_string());
    };
    let Some(close_at) = doc[open_at..].find('>').map(|i| open_at + i) else {
        return Err("公式 SVG 的开标签没有收尾".to_string());
    };
    let open = &doc[open_at..=close_at];
    let Some(body_at) = doc.rfind("</svg>") else {
        return Err("公式 SVG 没有收尾".to_string());
    };
    let width = attr(open, "width").unwrap_or(b.width as f32 * size);
    let height = attr(open, "height").unwrap_or((b.height + b.depth) as f32 * size);
    let view_box =
        attr_str(open, "viewBox").unwrap_or_else(|| format!("0 0 {width} {height}"));
    Ok(Fragment {
        body: doc[close_at + 1..body_at].to_string(),
        view_box,
        width,
        height,
        ascent: b.height as f32 * size,
    })
}

fn attr(tag: &str, name: &str) -> Option<f32> {
    attr_str(tag, name)?.parse().ok()
}

fn attr_str(tag: &str, name: &str) -> Option<String> {
    let needle = format!("{name}=\"");
    let start = tag.find(&needle)? + needle.len();
    let rest = &tag[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn rgba(c: ratex_types::Color) -> Rgba {
    Rgba::with_alpha(c.r, c.g, c.b, c.a)
}

/// The character a `(face, code)` pair actually names.
///
/// The typesetter's codes are mostly Unicode, but the math alphanumerics
/// (script, double-struck, …) are private codes that only mean something to a
/// particular face, so the mapping has to come from the engine.
fn glyph_char(face: &str, code: u32) -> char {
    let id = ratex_font::FontId::parse(face).unwrap_or(ratex_font::FontId::MainRegular);
    ratex_font::katex_ttf_glyph_char(id, code)
}

/// KaTeX file that carries a face, as the typesetter names it.
///
/// `Main-Regular` → `KaTeX_Main-Regular.ttf`. Names the engine invents
/// (`Cjk-Regular`, system fallbacks) have no embedded file, and return `None`.
pub fn ttf_file(face: &str) -> Option<String> {
    let id = ratex_font::FontId::parse(face)?;
    let name = format!("KaTeX_{}.ttf", id.as_str());
    ratex_katex_fonts::ttf_bytes(&name).map(|_| name)
}

/// Bytes of a face's font file, for a renderer that draws the glyphs itself.
pub fn font_bytes(face: &str) -> Option<Vec<u8>> {
    let name = ttf_file(face)?;
    ratex_katex_fonts::ttf_bytes(&name).map(std::borrow::Cow::into_owned)
}

/// A face's own vertical metrics, in em: `(ascent, descent)`.
///
/// Read from the file's `head` and `hhea` tables, because those are the numbers
/// a text pipeline uses to put a baseline into a line box. They differ from face
/// to face: `Main-Regular` is 0.903 / 0.272, `Math-Italic` 0.717 / 0.218. One
/// number for all of them — which is what a renderer does by default — leaves
/// the italic variable of `\varphi + 1` a third of a glyph below the digit
/// beside it.
///
/// Plain `ttf` only: these files have no `ttcf` collection header.
pub fn vertical(face: &str) -> Option<(f32, f32)> {
    let bytes = font_bytes(face)?;
    let upm = f32::from(u16_at(table(&bytes, b"head")?, 18)?);
    let hhea = table(&bytes, b"hhea")?;
    let ascent = f32::from(i16_at(hhea, 4)?);
    let descent = f32::from(i16_at(hhea, 6)?);
    if upm <= 0.0 {
        return None;
    }
    Some((ascent / upm, -descent / upm))
}

/// Bytes of one table of an sfnt file.
fn table<'a>(font: &'a [u8], tag: &[u8; 4]) -> Option<&'a [u8]> {
    let count = u16_at(font, 4)? as usize;
    for i in 0..count {
        let record = 12 + i * 16;
        if font.get(record..record + 4)? == tag.as_slice() {
            let offset = u32_at(font, record + 8)? as usize;
            let length = u32_at(font, record + 12)? as usize;
            return font.get(offset..offset + length);
        }
    }
    None
}

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

fn i16_at(b: &[u8], at: usize) -> Option<i16> {
    Some(i16::from_be_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(b.get(at..at + 4)?.try_into().ok()?))
}
