//! The templates every scene is set on.
//!
//! A scene used to place its table, plot and footers at numbers it chose alone.
//! Fifteen screens ended up with the same three footer lines at -60 / -126 /
//! -190, -70 / -130 / -194, -68 / -132 / -196 ..., and left edges of -770,
//! -756, -752 and -656. Six pixels of disagreement is exactly what the eye
//! reads as "this slide moved" when you step between scenes.
//!
//! So the frame is decided once, here: the margins, the heading's baseline,
//! the three footer lines (anchored to the bottom and built upwards), the
//! split, the gap between columns. A scene still decides how its content sits
//! *inside* those slots — a table has rows, a tree has branches, which number
//! goes to the right — but where a slot is, and how wide, is not its business.
//!
//! This is the vocabulary the rest of the trade uses, and using it is what the
//! names below are for. A deck calls the arrangement of one slide a **slide
//! layout** and the boxes inside it **placeholders** — "predefined arrangements
//! … placeholder boxes give you places to plug your content into". A design
//! system calls the arrangement a **template** and the screen that fills it a
//! **page**, which is exactly this file and one scene. A GUI toolkit calls the
//! thing that hands out slots a **layout manager**, and names what it replaces:
//! *absolute positioning* (hard-coded coordinates — still `ld`'s `x = -240`)
//! and *manual layout* (the scene computing its own proportions — still
//! `phred`'s old `width() * 0.42`). The layer used to be called a "sheet",
//! which names the paper rather than the arrangement; that is why it read as
//! empty space and was rebuilt once (`LESSONS.md` §109, §110).
//!
//! Two properties are left to the template, and they are independent: whether it
//! keeps a band at the bottom for the three footer lines, and whether the body
//! is one slot or a wide slot plus a narrow column beside it. That is four
//! templates, not two.
//!
//! It used to be two with a hole in the middle. `Stage` did not say whether it
//! kept a footer, so each scene chose for itself between `canvas` (down to the
//! bottom of the safe area) and `stage` (stopping above the arithmetic line) —
//! the same screen could be laid out either way, and three lessons were spent
//! on deciding which (§85, §88, §103 of `LESSONS.md`). The horizontal version
//! of the hole was the readings rail: it existed only on the right and only
//! with a footer; `phred` wanted a column beside a footerless picture and cut
//! it itself, from `canvas.width() * 0.42`.
//!
//! So the axis is named: [`Template::Figure`] / [`Template::FigureCaption`] for
//! "one slot, without / with the footer band", [`Template::TableSidebar`] /
//! [`Template::FigureSidebar`] for "wide slot plus column, with / without". The
//! body arrives as one rectangle instead of two for the same reason the axis is
//! named: with both `canvas` and `stage` in hand, nothing stopped a scene from
//! reaching for the other one.
//!
//! A column on the *left* is not a template. `codon` tried it and the wheel —
//! a circle, which fits its slot instead of filling it — drifted up into the
//! statistics panel. One shape with a client beats two without.
//!
//! The margins do not scale with the window: a wider window gives the picture
//! more room, not bigger type, because the HUD is drawn in fixed pixels and a
//! slide whose words grew while its transport bar did not would look like two
//! layers of a different size. Type moves in five discrete rungs (`Steps`)
//! rather than growing by a fraction: a taller window lets a screenshot-style
//! slide climb one step.

use bevy::math::Vec2;
use bevy::prelude::Resource;
use helixlang::{Bounds, P};

/// Whether the frame is drawn over the scene, from `--outline`.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Outline(pub bool);

/// Distance from the window edge to the content, left and right.
const MARGIN_X: f32 = 30.0;
/// Reserved at the top for the title block and the statistics panel.
const MARGIN_TOP: f32 = 120.0;
/// Reserved at the bottom for the narration line.
///
/// The transport bar used to sit there too. It moved into the corner panel, so
/// this is more than the sentence alone needs; the value is left alone rather
/// than re-flowing fifty-one screens for a few pixels of air.
const MARGIN_BOTTOM: f32 = 104.0;
/// Baseline of the first heading, below the top of the safe area.
const HEAD_INSET: f32 = 36.0;
/// Baseline of the closing line, above the bottom of the safe area.
const FOOT_INSET: f32 = 150.0;
/// Distance from one footer line to the next.
const FOOT_PITCH: f32 = 64.0;
/// Gap between the body and the first footer line.
const FOOT_GAP: f32 = 28.0;
/// Gap between the body and the column beside it.
const RAIL_GAP: f32 = 40.0;
/// Narrowest a column may get before the template stops splitting.
const MIN_COLUMN: f32 = 280.0;
/// Inset of a footerless picture from the top and bottom of the safe area, so
/// it does not touch the very edge of what it is allowed to use. The sides are
/// not inset: the left edge is where the heading starts. A template that keeps a
/// footer band skips the pad — its body already stops at the arithmetic line.
const CANVAS_PAD: f32 = 16.0;
/// Width the statistics panel keeps in the top-right corner of the safe area.
///
/// The panel is 270 px wide (230 minimum plus its padding) and sits 34 px from
/// the right edge, while the safe area already stops `MARGIN_X` from it, so
/// 274 px of the safe area's right side is behind glass. A heading long enough
/// to reach the corner has to stop at `heading_right`.
const STATS_RESERVE: f32 = 274.0;

/// Which of the four templates a scene is set on.
///
/// Chosen per scene and written in its `META`, not inferred from the content:
/// a screen that is actually a table but happens to have one number per row
/// would be misread by any rule we could write. The two axes are independent,
/// which is why there are four and not two plus a special case:
///
/// | footer band | one slot        | wide slot + column |
/// | ----------- | --------------- | ------------------ |
/// | no          | `Figure`        | `FigureSidebar`    |
/// | yes         | `FigureCaption` | `TableSidebar`     |
///
/// The names come from the slide-layout gallery rather than from the shape of
/// the page: `Figure` is PowerPoint's Blank / Title Only with a picture in it,
/// `FigureCaption` is its Picture with Caption, `TableSidebar` its Content with
/// Caption, and the two `…Sidebar` names say what the narrow column is a
/// sidebar *to*. Naming the contents instead of the silhouette matters — the
/// old names were `Stage`, `StageFoot`, `Board` and `StageRail`, and a `Board`
/// could be a whiteboard, a circuit board or a cutting board; nothing about it
/// said "a table with its readings beside it" (`LESSONS.md` §110).
///
/// The list is short on purpose: a template with no scene on it is not a
/// reservation, it is a default nobody maintains. Add one when a screen needs
/// it, not before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Template {
    /// One picture, all the way down. No footer: the picture is the whole
    /// answer and the words are the HUD's business.
    Figure,
    /// One picture above the three footer lines — arithmetic, qualification,
    /// closing sentence. The picture stops where the words start.
    FigureCaption,
    /// A wide table on the left, a narrow column of readings on the right,
    /// three footer lines under both. The left column takes 72 %: a table
    /// loses a column before it loses a row.
    TableSidebar,
    /// A picture with a column of words or readings beside it, no footer band:
    /// the figure says it, the column annotates it. Two thirds to the picture.
    FigureSidebar,
}

impl Template {
    /// Whether the template keeps a band at the bottom for three lines.
    ///
    /// When it does, `main` stops above the arithmetic line; when it does not,
    /// `main` runs to the bottom of the safe area.
    pub fn reserves_foot(self) -> bool {
        matches!(self, Template::FigureCaption | Template::TableSidebar)
    }

    /// Left and right shares of the body, or `None` for one slot.
    fn columns(self) -> Option<(f32, f32)> {
        match self {
            Template::Figure | Template::FigureCaption => None,
            Template::TableSidebar => Some((0.72, 0.28)),
            Template::FigureSidebar => Some((2.0 / 3.0, 1.0 / 3.0)),
        }
    }
}

/// The five type steps, in logical pixels, as the slides set them.
///
/// The ratios are 6.32 / 5.25 / 4.41 / 4.01 / 2.94 % of the frame height,
/// measured from the slides this course actually uses (`docs/LAYOUT.md` §0).
/// A 1600×900 window gives 57 / 47 / 40 / 36 / 26, a 1920×1080 one 68 / 57 /
/// 48 / 43 / 32. Only these five values may be used: a screen that computes
/// `cell * 0.3` at the call site is how the fifty-one screens drifted apart in
/// the first place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Steps {
    /// Chapter title — one line and nothing else.
    pub title: f32,
    /// The screen's heading: a merge caption, the question the screen asks.
    pub head: f32,
    /// Body: values inside cells, residues, tree leaves, narration.
    pub body: f32,
    /// Secondary: row and column labels, arithmetic lines, captions.
    pub label: f32,
    /// Instrument readings: statistics panel, transport bar, hint line.
    pub readout: f32,
}

impl Steps {
    /// The ladder for a window `height` logical pixels tall.
    pub fn of(height: f32) -> Self {
        Self {
            title: (height * 0.0632).round(),
            head: (height * 0.0525).round(),
            body: (height * 0.0441).round(),
            label: (height * 0.0401).round(),
            readout: (height * 0.0294).round(),
        }
    }

    /// The same ladder one rung down.
    ///
    /// Used when the body does not fit the frame: the body becomes a label and
    /// the heading becomes the body, so a screen still keeps three distinct
    /// sizes instead of inventing a fourth one between rungs.
    pub fn down(self) -> Self {
        Self {
            title: self.head,
            head: self.body,
            body: self.label,
            label: self.readout,
            readout: self.readout,
        }
    }
}

/// The three lines under the body, each given by its baseline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foot {
    /// The arithmetic, right under the picture.
    pub strip: f32,
    /// One line of qualification.
    pub note: f32,
    /// The closing sentence.
    pub closing: f32,
}

/// One screen's slots, in world coordinates.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    /// Which template this frame was cut from.
    pub template: Template,
    /// Everything the scene may draw in: inside the margins, clear of the HUD.
    pub safe: Bounds,
    /// Baseline of the first heading.
    pub head: f32,
    /// The picture or the table — the only body slot there is. Stops above the
    /// footer when the template keeps one, runs to the bottom when it does not.
    pub main: Bounds,
    /// The narrow column, right of [`Frame::main`]. `None` for a one-slot
    /// template, and for a window too narrow to split.
    pub rail: Option<Bounds>,
    /// The three baselines the template keeps room for.
    pub foot: Foot,
}

/// A box from two corners, ordered low-to-high.
///
/// Two corners can arrive swapped when the window is smaller than the margins
/// it is measured against (a body that would start above the safe area's top).
/// Bevy's `Rect::new` ordered them this way and the tests lean on it, so a slot
/// is never handed out with `min` above `max`.
fn bounds(x0: f32, y0: f32, x1: f32, y1: f32) -> Bounds {
    Bounds {
        min: P::new(x0.min(x1), y0.min(y1)),
        max: P::new(x0.max(x1), y0.max(y1)),
    }
}

impl Frame {
    /// Cuts `window` into the slots `template` calls for.
    ///
    /// The host's window size arrives as a [`Vec2`]; the frame itself holds the
    /// neutral [`P`], so a content screen reads the same slots whether they came
    /// from a window or a test fixture ([`Frame::of_size`]).
    pub fn of(window: Vec2, template: Template) -> Self {
        Self::of_size(P::new(window.x, window.y), template)
    }

    /// Cuts a window given as a neutral [`P`] into the slots `template` calls
    /// for. A window too small to hold the margins still has to yield a positive
    /// area: every consumer divides by these widths.
    pub fn of_size(window: P, template: Template) -> Self {
        let half = P::new(window.x * 0.5, window.y * 0.5);
        let min = P::new(-half.x + MARGIN_X, -half.y + MARGIN_BOTTOM);
        let max = P::new(half.x - MARGIN_X, half.y - MARGIN_TOP);
        let w = (max.x - min.x).max(1.0);
        let h = (max.y - min.y).max(1.0);
        let safe = bounds(min.x, min.y, min.x + w, min.y + h);

        // The footer is anchored to the bottom of the safe area and built
        // upwards, so a scene that writes more under its picture never has to
        // move the picture to make room.
        let closing = safe.min.y + FOOT_INSET;
        let note = closing + FOOT_PITCH;
        let strip = note + FOOT_PITCH;
        let foot = Foot {
            strip,
            note,
            closing,
        };

        // One body, cut once. A footerless picture is kept off the top and
        // bottom edges of the safe area, but not off its sides: the left edge
        // is where the heading starts, and a picture that began 16 px in would
        // read as a different margin. A template with a footer band takes the full
        // height above the arithmetic line instead.
        let body = if template.reserves_foot() {
            bounds(safe.min.x, strip + FOOT_GAP, safe.max.x, safe.max.y)
        } else {
            bounds(
                safe.min.x,
                safe.min.y + CANVAS_PAD,
                safe.max.x,
                safe.max.y - CANVAS_PAD,
            )
        };

        let (main, rail) = match template.columns() {
            None => (body, None),
            Some((left_share, _)) => {
                let width = body.max.x - body.min.x;
                let left = width * left_share;
                let right = width - left - RAIL_GAP;
                // Below the width where either column can hold its content,
                // the template becomes a single column. Squeezing a table into
                // 200 px hides the very thing the split was for.
                if right < MIN_COLUMN || left < MIN_COLUMN {
                    (body, None)
                } else {
                    (
                        bounds(body.min.x, body.min.y, body.min.x + left, body.max.y),
                        Some(bounds(
                            body.max.x - right,
                            body.min.y,
                            body.max.x,
                            body.max.y,
                        )),
                    )
                }
            }
        };

        Self {
            template,
            safe,
            head: safe.max.y - HEAD_INSET,
            main,
            rail,
            foot,
        }
    }

    /// Left edge of the content.
    pub fn left(&self) -> f32 {
        self.safe.min.x
    }

    /// Whether this template keeps the three footer lines.
    pub fn has_foot(&self) -> bool {
        self.template.reserves_foot()
    }

    /// Right edge a heading may reach without sliding under the statistics
    /// panel.
    ///
    /// A heading sits on `head`, which is inside the vertical band the panel
    /// occupies, so "inside the safe area" is not enough: a long caption on a
    /// 1600-pixel window ran straight into the glass.
    pub fn heading_right(&self) -> f32 {
        self.safe.max.x - STATS_RESERVE
    }
}

/// The three readings a screen takes off a slot: how wide it is, how tall, and
/// where its middle is.
///
/// `helixlang::Bounds` carries the corners; these are the same phrases the
/// fifty-one screens already say (`main.width()`, `canvas.center().y`), kept in
/// one place rather than re-derived inline at every call site. A slot is stored
/// as the neutral [`Bounds`] — no Bevy type — and this is only how a screen
/// reads it.
pub trait Slot {
    /// Width, `max.x − min.x`.
    fn width(&self) -> f32;
    /// Height, `max.y − min.y`.
    fn height(&self) -> f32;
    /// The middle of the box.
    fn center(&self) -> Vec2;
}

impl Slot for Bounds {
    fn width(&self) -> f32 {
        self.max.x - self.min.x
    }

    fn height(&self) -> f32 {
        self.max.y - self.min.y
    }

    fn center(&self) -> Vec2 {
        Vec2::new(
            (self.min.x + self.max.x) * 0.5,
            (self.min.y + self.max.y) * 0.5,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window() -> Vec2 {
        Vec2::new(1600.0, 900.0)
    }

    fn width(rect: Bounds) -> f32 {
        rect.max.x - rect.min.x
    }

    fn height(rect: Bounds) -> f32 {
        rect.max.y - rect.min.y
    }

    /// Every template shares one left edge, one heading, one footer seat.
    ///
    /// This is the invariant stepping between screens is built on: the first
    /// character of the heading lands on the same x on all fifty-one screens,
    /// so a reader's eye does not have to find it again.
    #[test]
    fn every_template_shares_one_left_edge_one_heading_one_footer() {
        let reference = Frame::of(window(), Template::Figure);
        for template in [
            Template::Figure,
            Template::FigureCaption,
            Template::TableSidebar,
            Template::FigureSidebar,
        ] {
            let frame = Frame::of(window(), template);
            assert!(
                (frame.left() - reference.left()).abs() < 1e-4,
                "{template:?}"
            );
            assert!(
                (frame.safe.max.x - reference.safe.max.x).abs() < 1e-4,
                "{template:?}"
            );
            assert_eq!(frame.foot, reference.foot, "{template:?}");
            assert!((frame.head - reference.head).abs() < 1e-4, "{template:?}");
        }
        // The numbers themselves, so a change to a margin is a failing test
        // rather than forty screens quietly moving by four pixels.
        assert!(
            (reference.left() + 770.0).abs() < 1e-4,
            "{}",
            reference.left()
        );
        assert!(
            (reference.safe.max.x - 770.0).abs() < 1e-4,
            "{}",
            reference.safe.max.x
        );
        assert!((reference.head - 294.0).abs() < 1e-4, "{}", reference.head);
        assert!(
            (reference.foot.strip + 68.0).abs() < 1e-4,
            "{}",
            reference.foot.strip
        );
        assert!(
            (reference.foot.note + 132.0).abs() < 1e-4,
            "{}",
            reference.foot.note
        );
        assert!(
            (reference.foot.closing + 196.0).abs() < 1e-4,
            "{}",
            reference.foot.closing
        );
    }

    /// A template that keeps a footer stops its picture above the first line; one
    /// that does not runs the picture to the bottom.
    #[test]
    fn the_picture_stops_where_the_words_start_only_when_the_template_says_so() {
        let open = Frame::of(window(), Template::Figure);
        assert!((open.main.min.y - (open.safe.min.y + CANVAS_PAD)).abs() < 1e-4);
        assert!((open.main.max.y - (open.safe.max.y - CANVAS_PAD)).abs() < 1e-4);
        assert!(!open.has_foot());

        let closed = Frame::of(window(), Template::FigureCaption);
        assert!((closed.main.min.y - (closed.foot.strip + FOOT_GAP)).abs() < 1e-4);
        assert_eq!(closed.main.max.y, closed.safe.max.y);
        assert!(closed.has_foot());
        // The band the footer takes is real: the picture loses it.
        assert!(height(closed.main) < height(open.main));
    }

    /// The split templates hand out two slots with a gap between them, wide one
    /// first: the rail is always the right.
    #[test]
    fn a_split_template_hands_out_two_slots() {
        let split = Frame::of(window(), Template::FigureSidebar);
        let rail = split.rail.expect("a picture-and-rail has a column");
        assert!(rail.min.x > split.main.max.x, "the column is on the right");
        assert!((rail.min.x - split.main.max.x - RAIL_GAP).abs() < 1e-4);
        assert_eq!(rail.max.x, split.safe.max.x);
        assert_eq!(rail.min.y, split.main.min.y);
        assert_eq!(rail.max.y, split.main.max.y);
        // Two thirds to the picture, a third to the column, minus the gap.
        assert!(
            (width(split.main) / (width(split.main) + width(rail)) - 2.0 / 3.0).abs()
                < 0.02
        );
    }

    /// A table keeps more than two thirds: the rail is for readings, not a
    /// second table, and a table loses a column before it loses a row.
    #[test]
    fn a_table_keeps_seventy_two_percent() {
        let frame = Frame::of(window(), Template::TableSidebar);
        let rail = frame.rail.expect("a table-and-rail has a column");
        assert!(
            (width(frame.main) - 1540.0 * 0.72).abs() < 1e-3,
            "{}",
            width(frame.main)
        );
        assert_eq!(rail.min.y, frame.main.min.y);
        assert_eq!(rail.max.x, frame.safe.max.x);
        assert!(frame.has_foot());
        assert!((frame.main.min.y - (frame.foot.strip + FOOT_GAP)).abs() < 1e-4);
    }

    /// A window too narrow for two columns drops the column instead of
    /// squeezing both.
    #[test]
    fn a_narrow_window_drops_the_rail_instead_of_squeezing_it() {
        for template in [Template::TableSidebar, Template::FigureSidebar] {
            let frame = Frame::of(Vec2::new(700.0, 600.0), template);
            assert!(frame.rail.is_none(), "{template:?}");
            assert_eq!(frame.main.min.x, frame.main.min.x.min(frame.main.max.x));
        }
    }

    #[test]
    fn a_window_smaller_than_its_margins_still_has_an_area() {
        let frame = Frame::of(Vec2::new(80.0, 60.0), Template::TableSidebar);
        assert!(width(frame.safe) >= 1.0);
        assert!(height(frame.safe) >= 1.0);
        assert!(height(frame.main) > 0.0);
    }

    /// A wider window widens the picture, never the type.
    #[test]
    fn a_wide_window_widens_the_picture_not_the_type() {
        let small = Frame::of(Vec2::new(1200.0, 700.0), Template::TableSidebar);
        let large = Frame::of(Vec2::new(2000.0, 1200.0), Template::TableSidebar);
        assert!(width(large.main) > width(small.main));
        // The footer moves with the window's bottom edge, the head with its
        // top; neither is a fraction of the height. A taller window pushes the
        // closing line *down*, which is a smaller y.
        assert!((small.foot.closing - large.foot.closing - 250.0).abs() < 1e-4);
        assert!((large.head - small.head - 250.0).abs() < 1e-4);
    }

    #[test]
    fn the_ladder_lands_on_the_slides_five_sizes() {
        let laptop = Steps::of(900.0);
        assert_eq!(
            laptop,
            Steps {
                title: 57.0,
                head: 47.0,
                body: 40.0,
                label: 36.0,
                readout: 26.0,
            }
        );
        // The same rack one resolution up: pixels change, the layout does not.
        let projector = Steps::of(1080.0);
        assert_eq!(
            projector,
            Steps {
                title: 68.0,
                head: 57.0,
                body: 48.0,
                label: 43.0,
                readout: 32.0,
            }
        );
        // Body is 4.41 % of the height at both sizes, which is what makes the
        // two resolutions the same slide.
        assert!((laptop.body / 900.0 - 12.0 / 272.13).abs() < 1e-3);
        assert!((projector.body / 1080.0 - 12.0 / 272.13).abs() < 1e-3);
        assert!(laptop.title > laptop.head && laptop.head > laptop.body);
        assert!(laptop.body > laptop.label && laptop.label > laptop.readout);
    }

    #[test]
    fn one_rung_down_keeps_three_distinct_sizes() {
        let down = Steps::of(900.0).down();
        assert_eq!((down.head, down.body, down.label), (40.0, 36.0, 26.0));
        assert!(down.head > down.body && down.body > down.label);
    }

    #[test]
    fn a_heading_stops_before_the_statistics_panel() {
        let laptop = Frame::of(window(), Template::Figure);
        assert!((laptop.heading_right() - 496.0).abs() < 1e-4);
        // The panel is anchored to the window's right edge, so the room it
        // takes from the safe area is the same at either resolution.
        let projector = Frame::of(Vec2::new(1920.0, 1080.0), Template::Figure);
        assert!((projector.heading_right() - 656.0).abs() < 1e-4);
        assert!(
            (laptop.safe.max.x
                - laptop.heading_right()
                - (projector.safe.max.x - projector.heading_right()))
            .abs()
                < 1e-4
        );
        assert!(laptop.heading_right() > laptop.left());
    }
}
