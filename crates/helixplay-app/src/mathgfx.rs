//! Typeset formulas on screen.
//!
//! The formula is laid out by `helixlang` (which owns the LaTeX bridge) and
//! arrives as [`MathPart`]s in the formula's own frame: glyphs by their
//! baseline, rules by their centre line, boxes and outlines in place. This
//! module only decides *where* each piece lands and which Bevy feature draws
//! it: a `Text2d` per glyph (the text pipeline shapes and antialiases it), and
//! one vertex-coloured mesh for everything that is not a glyph.
//!
//! Placement is by the formula's **baseline**, the same point
//! [`helixlang::Item::Math`] carries and the same point `textgfx` puts a run on,
//! so a formula and the text beside it land on one line by construction. A tall
//! formula therefore hangs further above that line than a short one (a fraction
//! twice as far), which is what the engine already decided when it measured the
//! box — the scene only has to say where the line is.

use std::collections::HashMap;

use bevy::mesh::Mesh2d;
use bevy::prelude::*;
use bevy::sprite::Anchor as SpriteAnchor;
use bevy::sprite_render::{ColorMaterial, MeshMaterial2d};
use helixlang::ir::{Anchor, Figure, Item, MathPart, P, Paint, Style};

use crate::ink;
use crate::scene::{BuildCtx, ViewMarker};

/// Faces the engine can name, in the order they are registered.
///
/// Every one of these is a KaTeX face the preview also embeds, so the SVG
/// preview and the screen use the same letter shapes.
pub const FACES: [&str; 19] = [
    "Main-Regular",
    "Main-Bold",
    "Main-Italic",
    "Main-BoldItalic",
    "Math-Italic",
    "Math-BoldItalic",
    "AMS-Regular",
    "Caligraphic-Regular",
    "Fraktur-Regular",
    "Fraktur-Bold",
    "SansSerif-Regular",
    "SansSerif-Bold",
    "SansSerif-Italic",
    "Script-Regular",
    "Typewriter-Regular",
    "Size1-Regular",
    "Size2-Regular",
    "Size3-Regular",
    "Size4-Regular",
];

/// Bevy's default line box, in em (`TextFont::line_height`).
const LINE_HEIGHT: f32 = 1.2;

/// One KaTeX face, plus where its baseline sits inside a `Text2d` box.
struct Face {
    font: Handle<Font>,
    /// Baseline distance below the top of the box, in em.
    baseline: f32,
}

/// Handles to the KaTeX faces, registered once at startup.
#[derive(Resource, Default)]
pub struct MathFonts {
    faces: HashMap<&'static str, Face>,
}

impl MathFonts {
    /// Loads every face into the font store.
    pub fn load(fonts: &mut Assets<Font>) -> Self {
        let mut faces = HashMap::new();
        for name in FACES {
            let (Some(bytes), Some(baseline)) =
                (helixlang::math::font_bytes(name), baseline_em(name))
            else {
                continue;
            };
            faces.insert(
                name,
                Face {
                    font: fonts.add(Font::from_bytes(bytes)),
                    baseline,
                },
            );
        }
        Self { faces }
    }

    /// The face to draw with: the one asked for, or the main text face.
    fn face(&self, name: &str) -> Option<&Face> {
        self.faces
            .get(name)
            .or_else(|| self.faces.get("Main-Regular"))
    }
}

/// Distance from the top of a `Text2d` box down to its baseline, in em.
///
/// Bevy lays one line into a box [`LINE_HEIGHT`] times the font size and centres
/// the face's own ascent and descent inside it, so the baseline sits
/// `ascent + (LINE_HEIGHT − ascent − descent) / 2` below the top. Both numbers
/// are the file's `hhea` pair, and they differ from face to face: this puts
/// `Main-Regular` at 0.916 and `Math-Italic` at 0.850, which is why one constant
/// for the whole family is not enough — a fraction's numerals and the italic
/// variable in it would sit a third of a glyph apart.
///
/// Measured at 50 px with a lone `F` (flat foot, so its ink bottom *is* the
/// baseline): 0.914 / 0.846, the last digit being physical-pixel rounding. The
/// constant that used to stand here said 1.19 for every face, because the probe
/// added the whole glyph height instead of half of it — `PositionedGlyph
/// ::position` is the glyph's centre, not its top left.
fn baseline_em(face: &str) -> Option<f32> {
    let (ascent, descent) = helixlang::math::vertical(face)?;
    Some(ascent + (LINE_HEIGHT - ascent - descent) * 0.5)
}

/// Draws a formula with its baseline at `at`, on the `anchor` edge.
///
/// The LaTeX goes through `helixlang` rather than being placed here, so a scene
/// puts on screen exactly what `hxs` would draw on paper.
pub fn label(
    ctx: &mut BuildCtx,
    latex: &str,
    at: Vec2,
    size: f32,
    color: Color,
    marker: ViewMarker,
) {
    lay_out(ctx, &statement(latex, size, color), at, marker);
}

/// Where a formula's frame starts: its baseline point, walked back along the
/// anchor edge by the box's width.
///
/// Vertical is untouched — `pos` is a baseline, and `anchor` only says which
/// horizontal edge of the box sits on it. That is the IR's rule
/// (`svg.rs` writes the top at `-pos.y - ascent`), so the screen and the
/// preview agree on where a formula goes.
fn west_of(at: Vec2, pos: P, metrics: &helixlang::MathBox, anchor: Anchor) -> Vec2 {
    let shift = match anchor {
        Anchor::West => 0.0,
        Anchor::Center => metrics.width * 0.5,
        Anchor::East => metrics.width,
    };
    Vec2::new(at.x + pos.x - shift, at.y + pos.y)
}

fn lay_out(ctx: &mut BuildCtx, src: &str, at: Vec2, marker: ViewMarker) {
    let figure = match helixlang::compile_with_font(
        src,
        &helixlang::Vars::new(),
        crate::ui_font::face(),
    ) {
        Ok(figure) => figure,
        Err(diags) => {
            for diag in diags {
                warn!("公式没有建出来：{diag}");
            }
            return;
        }
    };
    for item in &figure.items {
        let Item::Math {
            pos,
            anchor,
            parts,
            metrics,
            ..
        } = item
        else {
            continue;
        };
        let west = west_of(at, *pos, metrics, *anchor);
        place(ctx, parts, west, marker);
    }
}

/// Draws one formula whose `parts` are already relative to `origin` on the
/// baseline.
fn place(ctx: &mut BuildCtx, parts: &[MathPart], origin: Vec2, marker: ViewMarker) {
    let mut shapes = Figure::default();
    // Formula coordinates are from the origin; the mesh wants world ones.
    let at = |dx: f32, dy: f32| P::new(origin.x + dx, origin.y + dy);
    for part in parts {
        match part {
            MathPart::Glyph {
                at: spot,
                size,
                face: name,
                ch,
                color,
            } => {
                let Some(face) = ctx.math.face(name) else {
                    continue;
                };
                ctx.commands.spawn((
                    Text2d::new(ch.to_string()),
                    TextFont {
                        font: face.font.clone().into(),
                        font_size: (*size).into(),
                        ..default()
                    },
                    TextColor(tint(*color)),
                    SpriteAnchor::TOP_LEFT,
                    Transform::from_xyz(
                        origin.x + spot.x,
                        origin.y + spot.y + face.baseline * size,
                        1.0,
                    ),
                    marker,
                ));
            }
            MathPart::Rule {
                at: spot,
                width,
                thickness,
                color,
            } => {
                let half = thickness * 0.5;
                shapes.items.push(Item::Rect {
                    min: at(spot.x, spot.y - half),
                    max: at(spot.x + width, spot.y + half),
                    radius: 0.0,
                    style: Style {
                        fill: Some(Paint::Solid(*color)),
                        ..Style::default()
                    },
                });
            }
            MathPart::Rect {
                at: spot,
                size,
                color,
            } => {
                shapes.items.push(Item::Rect {
                    min: at(spot.x, spot.y),
                    max: at(spot.x + size.x, spot.y + size.y),
                    radius: 0.0,
                    style: Style {
                        fill: Some(Paint::Solid(*color)),
                        ..Style::default()
                    },
                });
            }
            // Radicals and stretchy delimiters arrive as filled outlines.
            // Drawing them needs a fill that handles holes, which `ink` does not
            // have yet; leaving a hole in the formula is worse than saying so.
            MathPart::Path { .. } => {
                warn!("公式里的根号与伸缩括号还画不出来，这一段先空着");
            }
        }
    }
    if shapes.items.is_empty() {
        return;
    }
    let geometry = ctx.meshes.add(ink::mesh(&shapes));
    let material = ctx.materials.add(ColorMaterial::from_color(Color::WHITE));
    ctx.commands.spawn((
        Mesh2d(geometry),
        MeshMaterial2d(material),
        Transform::from_xyz(0.0, 0.0, 0.9),
        marker,
    ));
}

/// `Rgba` to a Bevy colour. The IR keeps colours in the same sRGB space the
/// theme uses, so this is the one place the two meet.
fn tint(c: helixlang::ir::Rgba) -> Color {
    Color::srgba(c.r, c.g, c.b, c.a)
}

/// One `math` statement around the origin, in the colour asked for.
///
/// The colour goes through the DSL as `#rrggbb`, so the theme stays the only
/// place colours are written down; only a `math` statement's *placement* is
/// decided here.
///
/// `inline` because every caller so far sets a formula beside a value on a row
/// of text, and a label has to keep that row's height. A scene that wants a
/// formula standing on its own passes its own `math` source to [`draw`].
fn statement(latex: &str, size: f32, color: Color) -> String {
    let srgba = color.to_srgba();
    let hex = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    format!(
        "math (0, 0) \"{latex}\" size={size} color=#{:02x}{:02x}{:02x} inline;",
        hex(srgba.red),
        hex(srgba.green),
        hex(srgba.blue)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn box_of(ascent: f32, descent: f32) -> helixlang::MathBox {
        helixlang::MathBox {
            width: 10.0,
            ascent,
            descent,
        }
    }

    #[test]
    fn two_faces_put_the_baseline_in_two_places() {
        let main = baseline_em("Main-Regular").expect("Main-Regular");
        let italic = baseline_em("Math-Italic").expect("Math-Italic");
        // Both sit a little above the bottom of the 1.2 em line box...
        assert!((0.8..1.0).contains(&main), "{main}");
        assert!((0.8..1.0).contains(&italic), "{italic}");
        // ...and far enough apart that one number cannot serve both.
        assert!((main - italic).abs() > 0.05, "{main} {italic}");
    }

    #[test]
    fn the_anchor_moves_the_box_sideways_and_leaves_the_baseline_alone() {
        let m = box_of(8.0, 2.0);
        let at = Vec2::new(100.0, 40.0);
        let west = west_of(at, P::new(3.0, 0.0), &m, Anchor::West);
        assert!((west.x - 103.0).abs() < 1e-4, "{west:?}");
        // Centre and east walk the frame back by half and all of the width, so
        // `pos` is the middle and the right edge of the box respectively.
        let centre = west_of(at, P::new(3.0, 0.0), &m, Anchor::Center);
        let east = west_of(at, P::new(3.0, 0.0), &m, Anchor::East);
        assert!((centre.x - (103.0 - 5.0)).abs() < 1e-4, "{centre:?}");
        assert!((east.x - (103.0 - 10.0)).abs() < 1e-4, "{east:?}");
        // Nothing the anchor does touches the height: every form sits on the
        // baseline it was given, whatever its descent.
        for anchor in [Anchor::West, Anchor::Center, Anchor::East] {
            let p = west_of(at, P::new(0.0, -2.0), &m, anchor);
            assert!((p.y - 38.0).abs() < 1e-4, "{p:?}");
        }
    }

    #[test]
    fn a_tall_formula_and_a_short_one_share_a_baseline() {
        // The engine already said how far each box reaches above the line; the
        // scene passes one baseline, so a fraction's denominator is the only
        // thing that moves. Two formulas of different ascent, same `at`.
        let at = Vec2::new(0.0, 100.0);
        let plain = box_of(8.0, 2.0);
        let deep = box_of(16.0, 8.0);
        assert_eq!(
            west_of(at, P::new(0.0, 0.0), &plain, Anchor::West).y,
            west_of(at, P::new(0.0, 0.0), &deep, Anchor::West).y
        );
    }
}
