//! SVG writer. One of two consumers of the IR; the other is the Bevy renderer.
//!
//! This is a *preview* channel: a figure written here is meant to be opened in a
//! browser or diffed in a test, not read back. Text goes out as `<text>` with a
//! system font stack, which the future SVG reader will not accept — that reader
//! only needs the path geometry of things we generate.

use crate::font::{Face, Font};
use crate::geom;
use crate::ir::{Anchor, Arrow, Cap, Figure, Item, P, Rgba, Style};
use crate::math;

const FONT_STACK: &str =
    "Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif";
/// The monospaced stack, matching the subset the app bundles (Fira Mono).
const MONO_STACK: &str = "Fira Mono, DejaVu Sans Mono, ui-monospace, monospace";

/// Writes a figure as an SVG document.
pub fn to_svg(fig: &Figure) -> String {
    let b = fig.bounds;
    let (w, h) = ((b.max.x - b.min.x).max(1.0), (b.max.y - b.min.y).max(1.0));
    let mut out = String::new();
    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{} {} {} {}\" width=\"{w}\" height=\"{h}\">\n",
        fmt(b.min.x),
        fmt(-b.max.y),
        fmt(w),
        fmt(h)
    ));
    for item in &fig.items {
        write_item(&mut out, item, &fig.font);
    }
    out.push_str("</svg>\n");
    out
}

/// Writes a figure into a page whose background is the palette's `bg`, so the
/// preview shows the same light-on-dark contrast the renderer will.
pub fn to_html(fig: &Figure, title: &str) -> String {
    let svg = to_svg(fig);
    let bg = crate::palette::get("bg")
        .unwrap_or(Rgba::rgb(0.0, 0.0, 0.0))
        .hex();
    format!(
        "<!doctype html>\n<meta charset=\"utf-8\">\n<title>{}</title>\n\
         <style>\n  body {{ margin: 0; background: {bg}; display: grid; place-items: center; min-height: 100vh; }}\n  \
         svg {{ max-width: 96vw; max-height: 96vh; }}\n</style>\n{svg}",
        escape(title)
    )
}

fn write_item(out: &mut String, item: &Item, font: &Font) {
    match item {
        Item::Line { pts, closed, style } => {
            if pts.len() < 2 {
                return;
            }
            let mut d = format!("M {} {}", fmt(pts[0].x), fmt(-pts[0].y));
            for p in &pts[1..] {
                d.push_str(&format!(" L {} {}", fmt(p.x), fmt(-p.y)));
            }
            if *closed {
                d.push_str(" Z");
            }
            out.push_str(&format!("<path d=\"{d}\" {}/>\n", paint(style)));
            arrows(out, item, style);
        }
        Item::Curve {
            p0,
            c1,
            c2,
            p3,
            style,
        } => {
            let d = format!(
                "M {} {} C {} {}, {} {}, {} {}",
                fmt(p0.x),
                fmt(-p0.y),
                fmt(c1.x),
                fmt(-c1.y),
                fmt(c2.x),
                fmt(-c2.y),
                fmt(p3.x),
                fmt(-p3.y)
            );
            out.push_str(&format!("<path d=\"{d}\" {}/>\n", paint(style)));
            arrows(out, item, style);
        }
        Item::Arc {
            center,
            r,
            from,
            to,
            style,
        } => {
            let mut delta = to - from;
            while delta < 0.0 {
                delta += 360.0;
            }
            let a0 = from.to_radians();
            let a1 = to.to_radians();
            let p0 = P::new(center.x + r * a0.cos(), center.y + r * a0.sin());
            let p1 = P::new(center.x + r * a1.cos(), center.y + r * a1.sin());
            let large = usize::from(delta > 180.0);
            let d = format!(
                "M {} {} A {} {} 0 {large} 0 {} {}",
                fmt(p0.x),
                fmt(-p0.y),
                fmt(*r),
                fmt(*r),
                fmt(p1.x),
                fmt(-p1.y)
            );
            out.push_str(&format!("<path d=\"{d}\" {}/>\n", paint(style)));
            // An arc used to get no head at all, while the screen drew one.
            arrows(out, item, style);
        }
        Item::Wedge {
            center,
            inner,
            outer,
            from,
            to,
            style,
        } => {
            let mut delta = to - from;
            while delta < 0.0 {
                delta += 360.0;
            }
            let large = usize::from(delta > 180.0);
            let at = |degrees: f32, r: f32| {
                let a = degrees.to_radians();
                (center.x + r * a.cos(), -(center.y + r * a.sin()))
            };
            let (ox0, oy0) = at(*from, *outer);
            let (ox1, oy1) = at(*to, *outer);
            let (ix0, iy0) = at(*from, *inner);
            let (ix1, iy1) = at(*to, *inner);
            // Two arcs of different radii, joined by the two radial edges. The
            // outer one runs with the angle (sweep 0, same as `Arc`); the inner
            // one runs back, so its sweep flips.
            let d = format!(
                "M {} {} A {r} {r} 0 {large} 0 {} {} L {} {} A {ri} {ri} 0 {large} 1 {} {} Z",
                fmt(ox0),
                fmt(oy0),
                fmt(ox1),
                fmt(oy1),
                fmt(ix1),
                fmt(iy1),
                fmt(ix0),
                fmt(iy0),
                r = fmt(*outer),
                ri = fmt(*inner)
            );
            out.push_str(&format!("<path d=\"{d}\" {}/>\n", paint(style)));
        }
        Item::Rect {
            min,
            max,
            radius,
            style,
        } => {
            out.push_str(&format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" {}/>\n",
                fmt(min.x),
                fmt(-max.y),
                fmt(max.x - min.x),
                fmt(max.y - min.y),
                fmt(*radius),
                paint(style)
            ));
        }
        Item::Circle { center, r, style } => {
            out.push_str(&format!(
                "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" {}/>\n",
                fmt(center.x),
                fmt(-center.y),
                fmt(*r),
                paint(style)
            ));
        }
        Item::Text {
            pos,
            anchor,
            text,
            size,
            color,
            face,
            rotate,
        } => {
            // 零号字就是不画：一句放不下的名字，图里把字号乘成 0（`net` 的条标签，
            // 宽要问字体才量得出来）。写一条看不见的元素没有意义——`size=0`
            // 因此是"这一句没有"，不是"这一句零号"。
            if *size <= 0.0 {
                return;
            }
            let stack = match face {
                Face::Ui => FONT_STACK,
                Face::Mono => MONO_STACK,
            };
            // A turned run is turned here, where the y axis flips: a
            // counter-clockwise angle in the figure is a clockwise one in SVG,
            // and the pivot is the middle of the run's own box — the same pivot
            // the renderer uses, so a preview and the screen agree.
            let turn = if *rotate == 0.0 {
                String::new()
            } else {
                let w = face.width(font, text, *size);
                let (x0, x1) = span(pos.x, w, *anchor);
                format!(
                    " transform=\"rotate({} {} {})\"",
                    fmt(-*rotate),
                    fmt((x0 + x1) * 0.5),
                    fmt(-(pos.y + face.half(font) * size))
                )
            };
            out.push_str(&format!(
                "<text x=\"{}\" y=\"{}\"{turn} font-family=\"{stack}\" font-size=\"{}\" fill=\"{}\" text-anchor=\"{}\">{}</text>\n",
                fmt(pos.x),
                fmt(-pos.y),
                fmt(*size),
                color.hex(),
                anchor_name(*anchor),
                escape(text)
            ));
        }
        Item::Math {
            pos,
            anchor,
            latex,
            size,
            color,
            style,
            metrics,
            ..
        } => {
            let Ok(frag) = math::fragment(latex, *size, *color, *style) else {
                return;
            };
            let x = match anchor {
                Anchor::West => pos.x,
                Anchor::Center => pos.x - metrics.width * 0.5,
                Anchor::East => pos.x - metrics.width,
            };
            out.push_str(&format!(
                "<svg x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" viewBox=\"{}\">{}</svg>\n",
                fmt(x),
                fmt(-pos.y - frag.ascent),
                fmt(frag.width),
                fmt(frag.height),
                frag.view_box,
                frag.body
            ));
        }
        Item::Point {
            pos,
            dot: true,
            style,
            ..
        } => {
            let ink = style
                .fill
                .or(style.stroke)
                .unwrap_or(Rgba::rgb(0.45, 0.85, 1.0));
            out.push_str(&format!(
                "<circle cx=\"{}\" cy=\"{}\" r=\"2\" fill=\"{}\"/>\n",
                fmt(pos.x),
                fmt(-pos.y),
                ink.hex()
            ));
        }
        Item::Point { .. } => {}
    }
}

/// Arrow heads, aimed along the path's own tangent at each end.
///
/// Directions come from [`geom`], so a curve's head follows the end tangent
/// instead of the chord. Both points handed to [`head`] are in source
/// coordinates, which is what it expects: it is the only place that flips `y`.
fn arrows(out: &mut String, item: &Item, style: &Style) {
    if matches!(style.arrow, Arrow::No) {
        return;
    }
    let Some(path) = geom::resolve(item) else {
        return;
    };
    let Some(ends) = geom::arrow_ends(&path) else {
        return;
    };
    let ink = style.stroke.unwrap_or(Rgba::rgb(0.45, 0.85, 1.0));
    let size = geom::head_len(style.width);
    if matches!(style.arrow, Arrow::End | Arrow::Both) {
        head(out, base(ends.end, size), ends.end.tip, size, ink);
    }
    if matches!(style.arrow, Arrow::Start | Arrow::Both) {
        head(out, base(ends.start, size), ends.start.tip, size, ink);
    }
}

/// Where a head of this size starts, given its tip and the direction it points.
fn base(end: geom::End, size: f32) -> P {
    P::new(end.tip.x - end.dir.0 * size, end.tip.y - end.dir.1 * size)
}

fn head(out: &mut String, from: P, tip: P, size: f32, ink: Rgba) {
    let dx = tip.x - from.x;
    let dy = tip.y - from.y;
    let len = (dx * dx + dy * dy).sqrt().max(1e-4);
    let (ux, uy) = (dx / len, dy / len);
    let (px, py) = (-uy, ux);
    let back = P::new(tip.x - ux * size, tip.y - uy * size);
    let half = size * geom::ARROW_HEAD_HALF;
    let left = P::new(back.x + px * half, back.y + py * half);
    let right = P::new(back.x - px * half, back.y - py * half);
    out.push_str(&format!(
        "<path d=\"M {} {} L {} {} L {} {} Z\" fill=\"{}\"/>\n",
        fmt(tip.x),
        fmt(-tip.y),
        fmt(left.x),
        fmt(-left.y),
        fmt(right.x),
        fmt(-right.y),
        ink.hex()
    ));
}

fn paint(style: &Style) -> String {
    let mut attrs = String::new();
    match style.fill {
        Some(c) => attrs.push_str(&format!("fill=\"{}\"", c.hex())),
        None => attrs.push_str("fill=\"none\""),
    }
    if let Some(c) = style.stroke {
        attrs.push_str(&format!(
            " stroke=\"{}\" stroke-width=\"{}\"",
            c.hex(),
            fmt(style.width)
        ));
        if let Some((a, b)) = style.dash {
            attrs.push_str(&format!(" stroke-dasharray=\"{} {}\"", fmt(a), fmt(b)));
        }
        if style.cap == Cap::Round {
            attrs.push_str(" stroke-linecap=\"round\" stroke-linejoin=\"round\"");
        }
    }
    attrs
}

fn anchor_name(anchor: Anchor) -> &'static str {
    match anchor {
        Anchor::West => "start",
        Anchor::Center => "middle",
        Anchor::East => "end",
    }
}

/// The run's left and right edge, given the point `x` its anchor edge sits on.
fn span(x: f32, w: f32, anchor: Anchor) -> (f32, f32) {
    match anchor {
        Anchor::West => (x, x + w),
        Anchor::Center => (x - w * 0.5, x + w * 0.5),
        Anchor::East => (x - w, x),
    }
}

fn fmt(v: f32) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
