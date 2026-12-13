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
use helixlang::ir::Anchor;

use crate::scene::BuildCtx;

/// Bevy's default line box, in em (`TextFont::line_height`).
const LINE_HEIGHT: f32 = 1.2;

/// Which face a run is set in.
///
/// Only the two the app embeds: the UI face for words, the mono face for
/// residues and numbers. A KaTeX face is not in this list — a formula is not
/// text, and `mathgfx` places its glyphs from the engine's own layout.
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
    /// layout has already measured it as a serif — the width travels on the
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
    fn handle(self, ctx: &BuildCtx) -> Handle<Font> {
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

/// Half the drop from a run's ascent to its descent, in pixels.
///
/// The midpoint of a run's box sits this far above its baseline, so a label
/// centred on a row is this far off the row's line. A figure that centres a
/// word on a line does the arithmetic from `$ui_half` / `$mono_half`; this is
/// the same number for the screens that still place a `Text2d` by hand, and it
/// comes from the same table ([`helixlang::font::Face::half`]).
pub fn half(face: Face, size: f32) -> f32 {
    face.measured().half(crate::ui_font::face()) * size
}

/// Baseline of a run whose box is centred on `middle`.
///
/// The box reaches `ascent` above the baseline and `descent` below it, so the
/// baseline is `(ascent − descent) / 2` under the middle. This is what lets a
/// label and a smaller value share a line: give both the same baseline instead
/// of the same centre and the row stops wobbling.
pub fn baseline_of_middle(middle: f32, face: Face, size: f32) -> f32 {
    middle - half(face, size)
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
        ctx: &mut BuildCtx,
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

/// Moves a run drawn by [`Run::draw`] so it lands on `at` again.
///
/// A scene that rewrites a label every tick needs this: the entity exists, only
/// its text and its point change. Going through the same `origin` keeps the
/// first frame and every later one on the same arithmetic.
pub fn place(
    transform: &mut Transform,
    text: &str,
    face: Face,
    at: Vec2,
    anchor: Anchor,
    size: f32,
) {
    let corner = origin(text, face, at, anchor, size);
    transform.translation.x = corner.x;
    transform.translation.y = corner.y;
}

/// Places a run, and turns it when `rotate` is not zero.
///
/// The sprite is anchored by its top-left corner, so a turn about the middle of
/// the box moves that corner: the corner is walked around the pivot and the
/// entity's rotation set, which is the only way a `TOP_LEFT` sprite turns in
/// place rather than about its corner. Unlike [`place`], this always writes the
/// rotation — a player that shows one turning label after an upright one has to
/// put it back.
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
    fn a_smaller_run_sits_lower_in_the_same_box() {
        // The reason a row needs a shared baseline: 19 px of UI text has its
        // middle 0.4 em above the baseline, 15 px of mono only 0.335 em, so
        // centring both would tilt the row by 2.6 px.
        let row = 100.0;
        let label = baseline_of_middle(row, Face::Ui, 19.0);
        let value = baseline_of_middle(row, Face::Mono, 15.0);
        assert!((label - 92.4).abs() < 1e-3, "{label}");
        assert!((value - 94.98).abs() < 1e-2, "{value}");
        // Sharing the label's baseline instead puts the smaller run's middle
        // 2.6 px *below* the row — the digits sit in the line, not on it.
        let shared = label + 0.335 * 15.0;
        assert!((shared - 97.43).abs() < 1e-2, "{shared}");
        assert!(shared < row, "{shared}");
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

    #[test]
    fn place_agrees_with_the_first_frame() {
        let mut transform = Transform::from_xyz(0.0, 0.0, 1.0);
        let at = Vec2::new(12.0, 34.0);
        place(&mut transform, "Homo", Face::Ui, at, Anchor::East, 12.5);
        let expected = origin("Homo", Face::Ui, at, Anchor::East, 12.5);
        assert!((transform.translation.x - expected.x).abs() < 1e-6);
        assert!((transform.translation.y - expected.y).abs() < 1e-6);
        // And the east edge is where it was asked for.
        assert!(
            (transform.translation.x + width("Homo", Face::Ui, 12.5) - at.x).abs()
                < 1e-4
        );
    }
}
