//! The three layouts every scene is cut from.
//!
//! A scene used to place its table, plot and footers at numbers it chose alone.
//! Fifteen screens ended up with the same three footer lines at -60 / -126 /
//! -190, -70 / -130 / -194, -68 / -132 / -196 ..., and left edges of -770,
//! -756, -752 and -656. Six pixels of disagreement is exactly what the eye
//! reads as "this slide moved" when you step between scenes.
//!
//! So the frame is decided once, here. A scene still decides how its content
//! sits *inside* the frame — a table has rows, a tree has branches — but where
//! the frame starts, where its first heading is, where the footer's three lines
//! fall and how wide the main column is are properties of the sheet, not of the
//! scene.
//!
//! Nothing here scales with the window. A wider window gives the picture more
//! room, not bigger type: the HUD is drawn in fixed pixels, and a slide whose
//! words grew while its transport bar did not would look like two layers of a
//! different size.

use bevy::math::{Rect, Vec2};
use bevy::prelude::Resource;

/// Whether the frame is drawn over the scene, from `--outline`.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Outline(pub bool);

/// Distance from the window edge to the content, left and right.
const MARGIN_X: f32 = 30.0;
/// Reserved at the top for the title block and the statistics panel.
const MARGIN_TOP: f32 = 120.0;
/// Reserved at the bottom for the narration line and the transport bar.
const MARGIN_BOTTOM: f32 = 104.0;
/// Baseline of the first heading, below the top of the safe area.
const HEAD_INSET: f32 = 36.0;
/// Baseline of the closing line, above the bottom of the safe area.
const FOOT_INSET: f32 = 150.0;
/// Distance from one footer line to the next.
const FOOT_PITCH: f32 = 64.0;
/// Gap between the stage and the first footer line.
const FOOT_GAP: f32 = 28.0;
/// Gap between the stage and the rail.
const RAIL_GAP: f32 = 40.0;
/// Narrowest a column may get before the sheet stops splitting.
const MIN_COLUMN: f32 = 280.0;
/// Inset of the canvas from the safe area, so a picture does not touch the
/// very edge of what it is allowed to use.
const CANVAS_PAD: f32 = 16.0;

/// Which of the two sheets a scene is set on.
///
/// Chosen per scene and written in its `META`, not inferred from the content:
/// a screen that is actually a table but happens to have one number per row
/// would be misread by any rule we could write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sheet {
    /// One picture across the whole width, with the footer under it.
    Stage,
    /// A wide left column and a narrow right one — a table and what it feeds.
    Board,
}

impl Sheet {
    /// Fraction of the safe width given to the left column, or `None` for one.
    fn left_fraction(self) -> Option<f32> {
        match self {
            Sheet::Stage => None,
            Sheet::Board => Some(0.72),
        }
    }
}

/// The three lines under the stage, each given by its baseline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foot {
    /// The arithmetic, right under the stage.
    pub strip: f32,
    /// One line of qualification.
    pub note: f32,
    /// The closing sentence.
    pub closing: f32,
}

/// One screen's regions, in world coordinates.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    /// Everything the scene may draw in: inside the margins, clear of the HUD.
    pub safe: Rect,
    /// The whole drawing area, top to bottom. A `Stage` scene uses this: its
    /// picture has no footer to leave room for.
    pub canvas: Rect,
    /// Baseline of the first heading.
    pub head: f32,
    /// The main picture or table, stopping above the footer.
    pub stage: Rect,
    /// The right column, when the sheet has one.
    pub rail: Option<Rect>,
    /// The three footers.
    pub foot: Foot,
}

impl Frame {
    /// Cuts `window` into the regions `sheet` calls for.
    pub fn of(window: Vec2, sheet: Sheet) -> Self {
        let half = window * 0.5;
        let min = Vec2::new(-half.x + MARGIN_X, -half.y + MARGIN_BOTTOM);
        let max = Vec2::new(half.x - MARGIN_X, half.y - MARGIN_TOP);
        // A window too small to hold the margins still has to yield a positive
        // area: every consumer divides by these widths.
        let w = (max.x - min.x).max(1.0);
        let h = (max.y - min.y).max(1.0);
        let safe = Rect::new(min.x, min.y, min.x + w, min.y + h);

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

        let canvas = Rect::new(
            safe.min.x,
            safe.min.y + CANVAS_PAD,
            safe.max.x,
            safe.max.y - CANVAS_PAD,
        );
        let head = safe.max.y - HEAD_INSET;
        let stage_top = safe.max.y;
        let stage_bottom = (strip + FOOT_GAP).min(stage_top - 1.0);

        let (stage, rail) = match sheet.left_fraction() {
            None => (
                Rect::new(safe.min.x, stage_bottom, safe.max.x, stage_top),
                None,
            ),
            Some(fraction) => {
                let left = w * fraction;
                let right = w - left - RAIL_GAP;
                // Below the width where either column can hold its content,
                // the sheet becomes a single column. Squeezing a table into
                // 200 px hides the very thing the split was for.
                if right < MIN_COLUMN || left < MIN_COLUMN {
                    (
                        Rect::new(safe.min.x, stage_bottom, safe.max.x, stage_top),
                        None,
                    )
                } else {
                    (
                        Rect::new(
                            safe.min.x,
                            stage_bottom,
                            safe.min.x + left,
                            stage_top,
                        ),
                        Some(Rect::new(
                            safe.max.x - right,
                            stage_bottom,
                            safe.max.x,
                            stage_top,
                        )),
                    )
                }
            }
        };

        Self {
            safe,
            canvas,
            head,
            stage,
            rail,
            foot,
        }
    }

    /// Left edge of the content.
    pub fn left(&self) -> f32 {
        self.safe.min.x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window() -> Vec2 {
        Vec2::new(1600.0, 900.0)
    }

    #[test]
    fn both_sheets_share_one_left_edge_and_one_footer() {
        let stage = Frame::of(window(), Sheet::Stage);
        let board = Frame::of(window(), Sheet::Board);
        {
            let frame = board;
            assert!((frame.left() - stage.left()).abs() < 1e-4);
            assert!((frame.safe.max.x - stage.safe.max.x).abs() < 1e-4);
            assert_eq!(frame.foot, stage.foot);
            assert!((frame.head - stage.head).abs() < 1e-4);
        }
        // The numbers themselves, so a change to a margin is a failing test
        // rather than forty screens quietly moving by four pixels.
        assert!((stage.left() + 770.0).abs() < 1e-4, "{}", stage.left());
        assert!(
            (stage.safe.max.x - 770.0).abs() < 1e-4,
            "{}",
            stage.safe.max.x
        );
        assert!((stage.head - 294.0).abs() < 1e-4, "{}", stage.head);
        assert!(
            (stage.foot.strip + 68.0).abs() < 1e-4,
            "{}",
            stage.foot.strip
        );
        assert!(
            (stage.foot.note + 132.0).abs() < 1e-4,
            "{}",
            stage.foot.note
        );
        assert!(
            (stage.foot.closing + 196.0).abs() < 1e-4,
            "{}",
            stage.foot.closing
        );
    }

    #[test]
    fn the_canvas_uses_the_full_height_the_stage_stops_at_the_footer() {
        let frame = Frame::of(window(), Sheet::Board);
        assert!((frame.canvas.max.y - frame.safe.max.y + CANVAS_PAD).abs() < 1e-4);
        assert!((frame.canvas.min.y - frame.safe.min.y - CANVAS_PAD).abs() < 1e-4);
        assert!((frame.stage.min.y - (frame.foot.strip + FOOT_GAP)).abs() < 1e-4);
        // The canvas is the taller of the two: a Stage scene draws into it.
        assert!(frame.canvas.height() > frame.stage.height());
    }

    #[test]
    fn the_stage_stops_above_the_first_footer_line() {
        for sheet in [Sheet::Stage, Sheet::Board] {
            let frame = Frame::of(window(), sheet);
            assert_eq!(frame.stage.max.y, frame.safe.max.y);
            assert!((frame.stage.min.y - (frame.foot.strip + FOOT_GAP)).abs() < 1e-4);
            assert!(frame.stage.height() > 0.0);
        }
    }

    #[test]
    fn the_rail_keeps_its_gap_and_reaches_the_same_bottom() {
        let frame = Frame::of(window(), Sheet::Board);
        let rail = frame.rail.expect("a board has a right column");
        assert!((rail.min.x - frame.stage.max.x - RAIL_GAP).abs() < 1e-4);
        assert_eq!(rail.max.x, frame.safe.max.x);
        assert_eq!(rail.min.y, frame.stage.min.y);
        assert_eq!(rail.max.y, frame.stage.max.y);
    }

    #[test]
    fn a_wide_window_widens_the_picture_not_the_type() {
        let small = Frame::of(Vec2::new(1200.0, 700.0), Sheet::Board);
        let large = Frame::of(Vec2::new(2000.0, 1200.0), Sheet::Board);
        assert!(large.stage.width() > small.stage.width());
        // The footer moves with the window's bottom edge, the head with its
        // top; neither is a fraction of the height. A taller window pushes the
        // closing line *down*, which is a smaller y.
        assert!((small.foot.closing - large.foot.closing - 250.0).abs() < 1e-4);
        assert!((large.head - small.head - 250.0).abs() < 1e-4);
    }

    #[test]
    fn a_narrow_window_drops_the_rail_instead_of_squeezing_it() {
        let frame = Frame::of(Vec2::new(700.0, 600.0), Sheet::Board);
        assert!(frame.rail.is_none());
        assert_eq!(frame.stage.min.x, frame.safe.min.x);
        assert_eq!(frame.stage.max.x, frame.safe.max.x);
    }

    #[test]
    fn a_window_smaller_than_its_margins_still_has_an_area() {
        let frame = Frame::of(Vec2::new(80.0, 60.0), Sheet::Board);
        assert!(frame.safe.width() >= 1.0);
        assert!(frame.safe.height() >= 1.0);
        assert!(frame.stage.height() > 0.0);
    }
}
