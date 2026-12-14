//! Text on screen: where a run sits inside the box Bevy lays it into.
//!
//! `Text2d` anchors a *box*, `1.2 em` tall, and the glyphs sit inside it
//! according to the face's own ascent and descent. The asset exposes neither
//! number, so a scene that says "put this here" is really choosing one of nine
//! box anchors and hoping the line lands where it meant. Two runs on one line
//! then drift apart as soon as they differ in size: a matrix cell set at 15 px
//! beside a row label at 19 px has its baseline 2.6 px higher, which is visible
//! as a row that does not sit still.
//!
//! This module is the single place that knows the rule, and it works in the
//! same frame the IR writes down — [`helixlang::Item::Text`] is a baseline point
//! plus a horizontal edge — so a label here and a label in the SVG preview are
//! placed by the same arithmetic:
//!
//! ```text
//! baseline = ascent + (1.2 − ascent − descent) / 2   below the top of the box
//! ```
//!
//! Both faces agree on one number for free: the box is `1.2 em` and ascent plus
//! descent is not, so the baseline sits at a different height in each. That is
//! the whole reason [`Face`] exists here rather than a single constant.

use bevy::prelude::*;
use bevy::sprite::Anchor as SpriteAnchor;
use helixlang::Bounds;
use helixlang::ir::Anchor;

use crate::Ctx;

/// Bevy's default line box, in em (`TextFont::line_height`).
const LINE_HEIGHT: f32 = 1.2;

/// Which face a run is set in.
///
/// Only the two the app embeds: the UI face for words, the mono face for
/// residues and numbers. A formula is not text and is not drawn by the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    /// The embedded Noto Sans SC subset, the bytes the renderer draws with.
    Ui,
    /// Bevy's embedded Fira Mono subset.
    Mono,
}

impl Face {
    /// The face to draw an IR face with.
    ///
    /// The app embeds no serif, so a `Serif` run is set in the UI face. The
    /// figure has already measured it as a serif — the width travels on the
    /// label's `text_length` — so only the drawn face differs; the positions do
    /// not move.
    pub fn of(face: helixlang::Face) -> Self {
        match face {
            helixlang::Face::Ui | helixlang::Face::Serif => Face::Ui,
            helixlang::Face::Mono => Face::Mono,
        }
    }

    /// The figure crate's face for this one.
    ///
    /// One table answers for both halves — the app draws with the subset, and
    /// the SVG preview asks for the family it was cut from — so a run measured
    /// here and the same run measured by `helixlang` cannot disagree. This is
    /// the whole of the app's opinion about a face's numbers.
    fn measured(self) -> helixlang::font::Face {
        match self {
            Face::Ui => helixlang::font::Face::Ui,
            Face::Mono => helixlang::font::Face::Mono,
        }
    }

    /// Ascent above the baseline, in em.
    fn ascent(self) -> f32 {
        self.measured().ascent(crate::ui_font::face())
    }

    /// Descent below the baseline, in em.
    fn descent(self) -> f32 {
        self.measured().descent(crate::ui_font::face())
    }

    /// Advance width of one character, in em.
    fn advance(self, ch: char) -> f32 {
        self.measured().advance(crate::ui_font::face(), ch)
    }

    /// The handle the store holds for this face.
    fn handle(self, ctx: &Ctx) -> Handle<Font> {
        match self {
            Face::Ui => ctx.font.clone(),
            Face::Mono => ctx.mono.clone(),
        }
    }
}

/// Distance from the top of a `Text2d` box down to its baseline, in em.
pub fn baseline(face: Face, size: f32) -> f32 {
    (face.ascent() + (LINE_HEIGHT - face.ascent() - face.descent()) * 0.5) * size
}

/// Width of a run, in logical pixels: the sum of advances, no kerning.
pub fn width(text: &str, face: Face, size: f32) -> f32 {
    text.chars().map(|ch| face.advance(ch)).sum::<f32>() * size
}

/// Top-left corner of a box whose baseline is `at` and whose `anchor` edge is
/// `at.x`.
///
/// A `TOP_LEFT` sprite is placed by its top-left corner, so the baseline has to
/// be walked back up by [`baseline`]; and the horizontal edge has to be walked
/// back by the measured width. Everything else in this module goes through
/// here.
pub fn origin(text: &str, face: Face, at: Vec2, anchor: Anchor, size: f32) -> Vec2 {
    let shift = match anchor {
        Anchor::West => 0.0,
        Anchor::Center => width(text, face, size) * 0.5,
        Anchor::East => width(text, face, size),
    };
    // The box hangs *down* from its top edge, so the top sits a baseline above
    // the point we were asked to put the baseline on.
    Vec2::new(at.x - shift, at.y + baseline(face, size))
}

/// The part of a run a rectangular window lets through, if any.
///
/// `Text2d` has no scissor, so a clipped run is cut in *text*: the first stretch
/// of characters whose glyphs all lie inside the window is drawn where it was
/// already sitting. A run the window misses vertically is dropped, and a turned
/// run — whose box is not axis-aligned — is drawn whole when any of it is in.
pub fn clipped(
    text: &str,
    face: Face,
    size: f32,
    at: Vec2,
    anchor: Anchor,
    rotate: f32,
    win: Bounds,
) -> Option<(String, Vec2, Anchor)> {
    let run = width(text, face, size);
    let shift = match anchor {
        Anchor::West => 0.0,
        Anchor::Center => run * 0.5,
        Anchor::East => run,
    };
    let left = at.x - shift;
    let top = at.y + baseline(face, size);
    let bottom = top - LINE_HEIGHT * size;
    if bottom > win.max.y
        || top < win.min.y
        || left > win.max.x
        || left + run < win.min.x
    {
        return None;
    }
    if rotate != 0.0 {
        return Some((text.to_owned(), at, anchor));
    }
    let mut x = left;
    let mut start: Option<(usize, f32)> = None;
    let mut end = 0usize;
    let mut inside_before = false;
    for (i, ch) in text.chars().enumerate() {
        let advance = face.advance(ch) * size;
        let inside = x >= win.min.x - 0.01 && x + advance <= win.max.x + 0.01;
        if inside {
            if start.is_none() {
                start = Some((i, x));
            }
            end = i + 1;
            inside_before = true;
        } else if inside_before {
            break;
        }
        x += advance;
    }
    let (from, kept_at) = start?;
    if end <= from {
        return None;
    }
    let kept: String = text.chars().skip(from).take(end - from).collect();
    Some((kept, Vec2::new(kept_at, at.y), Anchor::West))
}

/// A run of text: what it says, and how it is set.
///
/// Grouped because a call site that names the face, the size and the colour
/// separately reads as eight positional arguments, and the compiler will not
/// notice when two of them swap.
#[derive(Clone, Copy, Debug)]
pub struct Run<'a> {
    /// The string.
    pub text: &'a str,
    /// The face it is set in.
    pub face: Face,
    /// Font size in logical pixels.
    pub size: f32,
    /// Colour.
    pub color: Color,
    /// How far the run is turned, in degrees counter-clockwise, about the
    /// middle of its own box. `0.0` for an upright run.
    pub rotate: f32,
}

impl<'a> Run<'a> {
    /// A run in `face` at `size`, in `color`.
    pub fn new(text: &'a str, face: Face, size: f32, color: Color) -> Self {
        Self {
            text,
            face,
            size,
            color,
            rotate: 0.0,
        }
    }

    /// The same run, turned by `degrees` about the middle of its box.
    ///
    /// A turned run turns **in place**: the middle of its box stays where the
    /// baseline asked for it, which is what a label reading along a radius
    /// wants and what the figure's `rotate=` says (`docs/HELIXLANG.md` §2.12).
    pub fn turned(mut self, degrees: f32) -> Self {
        self.rotate = degrees;
        self
    }

    /// Draws the run with its baseline at `at` and its `anchor` edge at `at.x`.
    ///
    /// `extra` is whatever the entity needs for its own bookkeeping — a scene's
    /// `Part` marker, its `ViewMarker`, or nothing at all (`()`).
    pub fn draw<B: Bundle>(
        &self,
        ctx: &mut Ctx,
        at: Vec2,
        anchor: Anchor,
        extra: B,
    ) -> Entity {
        let mut transform = Transform::from_xyz(0.0, 0.0, 1.0);
        pose(
            &mut transform,
            self.text,
            self.face,
            at,
            anchor,
            self.size,
            self.rotate,
        );
        ctx.commands
            .spawn((
                Text2d::new(self.text),
                TextFont {
                    font: self.face.handle(ctx).into(),
                    font_size: self.size.into(),
                    ..default()
                },
                TextColor(self.color),
                SpriteAnchor::TOP_LEFT,
                transform,
                extra,
            ))
            .id()
    }
}

/// Places a run, and turns it when `rotate` is not zero.
///
/// The sprite is anchored by its top-left corner, so a turn about the middle of
/// the box moves that corner: the corner is walked around the pivot and the
/// entity's rotation set, which is the only way a `TOP_LEFT` sprite turns in
/// place rather than about its corner. A player that shows one turning label
/// after an upright one has to put the rotation back.
#[allow(clippy::too_many_arguments)]
pub fn pose(
    transform: &mut Transform,
    text: &str,
    face: Face,
    at: Vec2,
    anchor: Anchor,
    size: f32,
    rotate: f32,
) {
    let corner = origin(text, face, at, anchor, size);
    if rotate == 0.0 {
        transform.translation.x = corner.x;
        transform.translation.y = corner.y;
        transform.rotation = Quat::IDENTITY;
        return;
    }
    // The pivot: half a box right of the corner, half a box down from it.
    let pivot = Vec2::new(
        corner.x + width(text, face, size) * 0.5,
        corner.y - LINE_HEIGHT * size * 0.5,
    );
    let turn = Quat::from_rotation_z(rotate.to_radians());
    let offset = corner - pivot;
    let swung = turn * Vec3::new(offset.x, offset.y, 0.0);
    transform.translation.x = pivot.x + swung.x;
    transform.translation.y = pivot.y + swung.y;
    transform.rotation = turn;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_face_states_its_own_baseline() {
        // From the top of a 1.2 em box. The UI face's ascent and descent add up
        // to exactly the line box, so its baseline is the top of the em square;
        // Fira Mono reaches 1.2 em as well, one hundredth higher up.
        assert!((baseline(Face::Ui, 20.0) - 20.0).abs() < 1e-4);
        assert!((baseline(Face::Mono, 20.0) - 18.7).abs() < 1e-3);
        // A pixel of text size moves the baseline by a pixel.
        assert!((baseline(Face::Mono, 10.0) - 9.35).abs() < 1e-3);
    }

    #[test]
    fn mono_counts_six_tenths_a_character() {
        // Which is what makes `0.125` three ems wide, cell after cell.
        assert!((width("0.125", Face::Mono, 10.0) - 30.0).abs() < 1e-4);
        assert!((width("ab", Face::Mono, 20.0) - 24.0).abs() < 1e-4);
        assert_eq!(width("", Face::Mono, 12.0), 0.0);
    }

    #[test]
    fn a_centre_anchor_puts_the_run_s_middle_on_the_point() {
        let text = "0.125";
        let at = Vec2::new(100.0, -20.0);
        let left = origin(text, Face::Mono, at, Anchor::West, 10.0);
        let middle = origin(text, Face::Mono, at, Anchor::Center, 10.0);
        let right = origin(text, Face::Mono, at, Anchor::East, 10.0);
        assert!((left.x - middle.x - 15.0).abs() < 1e-4);
        assert!((left.x - right.x - 30.0).abs() < 1e-4);
        // The centre anchor puts the run's middle — not its left edge — on the
        // point it was given.
        assert!((middle.x + width(text, Face::Mono, 10.0) * 0.5 - at.x).abs() < 1e-4);
        // Vertically the anchor does nothing: the baseline stays the baseline.
        assert!((left.y - middle.y).abs() < 1e-6);
        assert!((left.y - (at.y + baseline(Face::Mono, 10.0))).abs() < 1e-4);
    }

    /// A run is cut to the characters a window holds, and a run the window
    /// misses is dropped rather than drawn past it.
    #[test]
    fn a_clipped_run_keeps_only_what_its_window_holds() {
        let win = |x0: f32, x1: f32| Bounds {
            min: helixlang::P::new(x0, -50.0),
            max: helixlang::P::new(x1, 50.0),
        };
        let size = 10.0;
        let at = Vec2::new(0.0, 0.0);
        // Six-pixel characters: "abcdef" is 36 wide.
        let (text, edge, anchor) = clipped(
            "abcdef",
            Face::Mono,
            size,
            at,
            Anchor::West,
            0.0,
            win(0.0, 12.0),
        )
        .expect("two characters fit");
        assert_eq!(text, "ab");
        assert_eq!(edge, Vec2::new(0.0, 0.0));
        assert_eq!(anchor, Anchor::West);
        // A window that starts mid-run keeps what follows, where it sat.
        let (text, edge, _) = clipped(
            "abcdef",
            Face::Mono,
            size,
            at,
            Anchor::West,
            0.0,
            win(6.0, 18.0),
        )
        .expect("two characters fit");
        assert_eq!(text, "bc");
        assert_eq!(edge.x, 6.0);
        assert!(
            clipped(
                "abcdef",
                Face::Mono,
                size,
                at,
                Anchor::West,
                0.0,
                win(100.0, 200.0)
            )
            .is_none()
        );
        let below = Bounds {
            min: helixlang::P::new(0.0, -50.0),
            max: helixlang::P::new(100.0, -40.0),
        };
        assert!(
            clipped("abcdef", Face::Mono, size, at, Anchor::West, 0.0, below).is_none()
        );
    }
}
