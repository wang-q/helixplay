//! What every figure screen owes its page, checked once.
//!
//! A screen whose drawing is `assets/scenes/<dir>/figure.hxs` does not write
//! its own drawing code, so it should not write its own page checks either.
//! Two invariants belong to the renderer rather than to the screen:
//!
//! - **every mark sits on the page it was given.** A figure places itself with
//!   `let`, from the slots the template handed it; one wrong `let` puts a row on
//!   the footer line, and that is the same mistake in every screen.
//! - **the text slots are the same list on every tick.** The reel's pool is
//!   indexed by position (`scene_reel::Slot`), so label *n* of one tick has to be
//!   the same statement as label *n* of the next. A run whose length leaks into
//!   the drawing shifts every label after it, silently, onto the wrong words.
//!
//! What stays in a scene's own test module is its arithmetic: a bar ending where
//! its frequency says, a card showing the row under the cursor. Those are the
//! screen's claims, not the template's.

use bevy::math::Vec2;
use helixsvg::{Item, P};

use crate::layout::Frame;
use crate::scene_reel::Still;

/// Every mark of every still inside `frame`'s safe area, give or take `slack`.
///
/// Slack is for the deliberate overhangs — a cursor band that runs a little past
/// the stage on both sides, a heading that starts four pixels left of the text
/// column — not for a relaxed check: a mark that lands on the footer line is a
/// hundred pixels out, and no slack worth the name would hide it.
pub fn marks_on_the_page(stills: &[Still], frame: &Frame, slack: f32) {
    let (min, max) = (frame.safe.min, frame.safe.max);
    for (tick, still) in stills.iter().enumerate() {
        for item in &still.items {
            match item {
                Item::Rect {
                    min: left,
                    max: right,
                    ..
                } => {
                    inside(*left, min, max, slack, tick);
                    inside(*right, min, max, slack, tick);
                }
                Item::Circle { center, r, .. } | Item::Arc { center, r, .. } => {
                    outside_by(center, *r, min, max, slack, tick);
                }
                Item::Wedge { center, outer, .. } => {
                    outside_by(center, *outer, min, max, slack, tick)
                }
                Item::Line { pts, .. } => {
                    for point in pts {
                        inside(*point, min, max, slack, tick);
                    }
                }
                Item::Curve { p0, c1, c2, p3, .. } => {
                    for point in [p0, c1, c2, p3] {
                        inside(*point, min, max, slack, tick);
                    }
                }
                Item::Math { pos, .. } | Item::Point { pos, .. } => {
                    inside(*pos, min, max, slack, tick);
                }
                // Text is not a mark: `Still::of` moves every run to `labels`,
                // and a run's width is the font's business, not the page's.
                Item::Text { .. } => {}
            }
        }
    }
}

/// A point has to be inside the page, grown by `slack`.
fn inside(point: P, min: Vec2, max: Vec2, slack: f32, tick: usize) {
    assert!(
        point.x >= min.x - slack
            && point.x <= max.x + slack
            && point.y >= min.y - slack
            && point.y <= max.y + slack,
        "tick {tick}: ({}, {}) is off the page [{}, {}]×[{}, {}] by more than {slack}",
        point.x,
        point.y,
        min.x,
        max.x,
        min.y,
        max.y
    );
}

/// A shape with a radius is inside when its box is: one centre and one width,
/// instead of four edges to keep in step.
fn outside_by(center: &P, r: f32, min: Vec2, max: Vec2, slack: f32, tick: usize) {
    let corner = P::new(center.x - r, center.y - r);
    let far = P::new(center.x + r, center.y + r);
    inside(corner, min, max, slack, tick);
    inside(far, min, max, slack, tick);
}

/// How many text runs every still carries — the length of the reel's pool.
///
/// The number is returned so a screen can pin what it expects; the check that
/// matters is that no tick disagrees with another.
pub fn slot_count(stills: &[Still]) -> usize {
    let mut counts = stills.iter().map(|still| still.labels.len());
    let first = counts.next().expect("a screen has at least one tick");
    for (tick, count) in stills.iter().map(|s| s.labels.len()).enumerate() {
        assert_eq!(
            count, first,
            "tick {tick} has {count} text slots; the pool is indexed by position"
        );
    }
    first
}
