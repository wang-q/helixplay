//! HelixPlay's content: what each screen shows and says, with no renderer.
//!
//! This crate is the half of the app that does not depend on Bevy. Each screen
//! computes its run, cuts its plan from a window, and hands over a whole
//! `helixlang::Figure` per tick; a back end inks that figure. Nothing here
//! knows a window, a GPU type or a command-line parser, so the same content can
//! be drawn by the viewer, written as SVG, or read by a test without a window.
//!
//! The registry ([`Catalog`]) owns one [`Screen`] per scene; the host asks it
//! which screen is open and what to draw. [`Meta`] is what the gallery needs
//! without building anything.

pub mod copy;
pub mod font;
pub mod layout;
pub mod loc;
pub mod scene;
pub mod scene_figure;
pub mod scene_grid;
pub mod scene_phase;
pub mod scene_script;
pub mod scene_specimen;
pub mod scene_spectrum;
pub mod scene_story;

#[cfg(test)]
pub mod figure_check;

pub use loc::{Lang, Phrase};
pub use scene::{Catalog, Category, Knob, META, Meta, Opening, Screen};
pub use scene_phase::Phase;
pub use scene_story::{Model, Pool, Story};

/// Rows the statistics panel reserves.
///
/// The shell draws exactly this many rows and hides the empty ones, so a screen
/// that prints fewer leaves no holes between panels.
pub const STAT_LINES: usize = 12;

/// Button slots the transport bar has.
///
/// A screen that declares more than this cannot show them, so the shell's bar
/// and the screen's list have to agree on the number.
pub const KNOBS_MAX: usize = 3;

/// Steps per second offered by the speed keys.
///
/// Every screen opens on one of these notches, never between two of them: the
/// player looks the current rate up in this table, and a speed that is not here
/// would jump to a default notch on the first press.
pub const SPEEDS: [f32; 5] = [0.5, 1.0, 2.0, 4.0, 8.0];

/// Opening rate for a screen that does not ask for its own.
///
/// One state per second: most screens spend a state on one thing — a cell, a
/// merge, a read — and a state that lands before its line is read teaches
/// nothing. The table screens open faster, because their states are a grid
/// being filled rather than a sentence being spoken.
pub const DEFAULT_SPEED: f32 = 1.0;
