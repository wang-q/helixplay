//! Typeset formulas on screen.
//!
//! The formula is laid out by `helixsvg` (which owns the LaTeX bridge) and
//! arrives as [`MathPart`]s in the formula's own frame: glyphs by their
//! baseline, rules by their centre line, boxes and outlines in place. This
//! module only decides *where* each piece lands and which Bevy feature draws
//! it: a `Text2d` per glyph (the text pipeline shapes and antialiases it), and
//! one vertex-coloured mesh for everything that is not a glyph.
//!
//! Placement is by **baseline**, not by box centre: a fraction's denominator
//! hangs below the line, and centring the box would put the formula half a line
//! out of step with the text beside it.

use std::collections::HashMap;

use bevy::mesh::Mesh2d;
use bevy::prelude::*;
use bevy::sprite::Anchor as SpriteAnchor;
use bevy::sprite_render::{ColorMaterial, MeshMaterial2d};
use helixsvg::ir::{Anchor, Figure, Item, MathPart, P, Style};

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

/// Distance from the top of a `Text2d` box down to its baseline, in em.
///
/// Bevy lays a single line into a box `1.2 ×` the font size and puts the
/// baseline a little above the bottom of that box; both numbers come from the
/// font's own vertical metrics, which the font asset exposes nowhere. Measured
/// on the real pipeline: a lone `F` at 50 px in `Math-Italic` (flat foot, so its
/// ink bottom *is* the baseline) sits 104 physical px below the box top at DPR
/// 1.75, in a box 106 physical px tall — `104 / 1.75 / 50 = 1.19`. Every KaTeX
/// face shares those vertical metrics, so one number covers them all; a second
/// font family would need its own row (and the probe is three lines long).
const BASELINE_EM: f32 = 1.19;

/// How far above its baseline the visual centre of a line sits, in em.
///
/// Only needed while `text` is still box-centred and `math` is baseline-placed:
/// a label set beside a centred value needs its baseline this much below the
/// row's centre line. Goes away when text moves to baseline anchoring too.
pub const ROW_CENTRE_EM: f32 = 0.34;

/// Handles to the KaTeX faces, registered once at startup.
#[derive(Resource, Default)]
pub struct MathFonts {
    faces: HashMap<&'static str, Handle<Font>>,
}

impl MathFonts {
    /// Loads every face into the font store.
    pub fn load(fonts: &mut Assets<Font>) -> Self {
        let mut faces = HashMap::new();
        for face in FACES {
            let Some(bytes) = helixsvg::math::font_bytes(face) else {
                continue;
            };
            faces.insert(face, fonts.add(Font::from_bytes(bytes)));
        }
        Self { faces }
    }

    /// The face to draw with: the one asked for, or the main text face.
    pub fn handle(&self, face: &str) -> Option<Handle<Font>> {
        self.faces
            .get(face)
            .or_else(|| self.faces.get("Main-Regular"))
            .cloned()
    }
}

/// Draws a formula written in the figure language.
///
/// `src` is one `math` statement with its coordinates around the origin, e.g.
/// `math (0, 0) "F_{ST}" size=12 color=text_dim;`. Compiling it here keeps the
/// scene's authoring surface the same as the preview's: whatever `hxs` can turn
/// into an SVG, a scene can put on screen.
pub fn draw(ctx: &mut BuildCtx, src: &str, at: Vec2, marker: ViewMarker) {
    let figure = match helixsvg::compile(src) {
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
        let west = at.x + pos.x
            - match anchor {
                Anchor::West => 0.0,
                Anchor::Center => metrics.width * 0.5,
                Anchor::East => metrics.width,
            };
        place(ctx, parts, Vec2::new(west, at.y + pos.y), marker);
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
                face,
                ch,
                color,
            } => {
                let Some(font) = ctx.math.handle(face) else {
                    continue;
                };
                ctx.commands.spawn((
                    Text2d::new(ch.to_string()),
                    TextFont {
                        font: font.into(),
                        font_size: (*size).into(),
                        ..default()
                    },
                    TextColor(tint(*color)),
                    SpriteAnchor::TOP_LEFT,
                    Transform::from_xyz(
                        origin.x + spot.x,
                        origin.y + spot.y + BASELINE_EM * size,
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
                        fill: Some(*color),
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
                        fill: Some(*color),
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
fn tint(c: helixsvg::ir::Rgba) -> Color {
    Color::srgba(c.r, c.g, c.b, c.a)
}

/// One formula at a point, in a theme colour.
///
/// The colour goes through the DSL as `#rrggbb`, so the theme stays the only
/// place colours are written down; only a `math` statement's *placement* is
/// decided here.
pub fn label(
    ctx: &mut BuildCtx,
    latex: &str,
    at: Vec2,
    size: f32,
    color: Color,
    marker: ViewMarker,
) {
    let srgba = color.to_srgba();
    let hex = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    let src = format!(
        "math (0, 0) \"{latex}\" size={size} color=#{:02x}{:02x}{:02x};",
        hex(srgba.red),
        hex(srgba.green),
        hex(srgba.blue)
    );
    draw(ctx, &src, at, marker);
}
