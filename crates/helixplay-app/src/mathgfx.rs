//! Typeset formulas on screen.
//!
//! The formula is laid out by `helixsvg` (which owns the LaTeX bridge) and
//! arrives as [`MathPart`]s in the formula's own frame: glyphs by their
//! baseline, rules by their centre line, boxes and outlines in place. This
//! module only decides *where* each piece lands and which Bevy feature draws
//! it: a `Text2d` per glyph (the text pipeline shapes and antialiases it), and
//! one vertex-coloured mesh for everything that is not a glyph.
//!
//! Placement is by the formula's **box**, not by its baseline: a ledger row is
//! one line of text with a centred value beside it, and a fraction's
//! denominator hangs below the baseline, so a baseline-placed formula would sit
//! high on the row. The box's middle is computed from the formula's own ascent
//! and descent — see `baseline_of` — so a tall formula and a short one both land
//! on the row without a constant being tuned for either.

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
                (helixsvg::math::font_bytes(name), baseline_em(name))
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
    let (ascent, descent) = helixsvg::math::vertical(face)?;
    Some(ascent + (LINE_HEIGHT - ascent - descent) * 0.5)
}

/// Draws a formula with the middle of its box at `at`.
///
/// The LaTeX goes through `helixsvg` rather than being placed here, so a scene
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

/// Baseline for a formula whose box is centred on `centre`.
///
/// The box reaches `ascent` above the baseline and `descent` below it, so its
/// middle is `(ascent - descent) / 2` above the baseline. This is why a fraction
/// and a lone `\varphi` can share a row without either being special-cased: the
/// offset is a property of the formula, not a number tuned against the text.
fn baseline_of(centre: f32, metrics: &helixsvg::MathBox) -> f32 {
    centre - (metrics.ascent - metrics.descent) * 0.5
}

fn lay_out(ctx: &mut BuildCtx, src: &str, at: Vec2, marker: ViewMarker) {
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
        let base = baseline_of(at.y + pos.y, metrics);
        place(ctx, parts, Vec2::new(west, base), marker);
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

    fn box_of(ascent: f32, descent: f32) -> helixsvg::MathBox {
        helixsvg::MathBox {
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
    fn a_centred_formula_keeps_its_own_middle_on_the_row() {
        // A plain symbol: the middle of its box is the row's middle.
        let m = box_of(8.0, 2.0);
        let base = baseline_of(100.0, &m);
        assert!((base + (m.ascent - m.descent) * 0.5 - 100.0).abs() < 1e-4);
        // A fraction: twice the descent, so the baseline moves up by the extra
        // half — not by a constant that had to be re-tuned for it.
        let deep = box_of(8.0, 8.0);
        assert!((baseline_of(100.0, &deep) - 100.0).abs() < 1e-4);
        // And the plain symbol's baseline lands three pixels below the row,
        // which is what a hand-tuned em offset used to have to guess.
        assert!((base - 97.0).abs() < 1e-4, "{base}");
    }
}
