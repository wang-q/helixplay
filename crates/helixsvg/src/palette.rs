//! The names a figure may use for colours.
//!
//! These numbers mirror `helixplay-app/src/theme.rs`. Duplicating them keeps the
//! crate Bevy-free; `tests/palette.rs` in the app is the place to catch drift.

use crate::ir::Rgba;

/// Looks a palette name up.
pub fn get(name: &str) -> Option<Rgba> {
    let c = match name {
        "bg" => Rgba::rgb(0.016, 0.024, 0.039),
        "accent" => Rgba::rgb(0.45, 0.85, 1.0),
        "warm" => Rgba::rgb(1.0, 0.72, 0.38),
        "text" => Rgba::rgb(0.95, 0.97, 1.0),
        "text_secondary" => Rgba::rgb(0.72, 0.77, 0.86),
        "text_dim" => Rgba::rgb(0.50, 0.55, 0.65),
        "paper" => Rgba::with_alpha(0.93, 0.95, 0.97, 0.95),
        "match" => Rgba::rgb(0.42, 0.95, 0.68),
        "miss" => Rgba::rgb(1.0, 0.55, 0.45),
        "gap" => Rgba::rgb(0.52, 0.58, 0.70),
        "neutral" => Rgba::rgb(0.075, 0.095, 0.130),
        "positive" => Rgba::rgb(0.10, 0.50, 0.58),
        "negative" => Rgba::rgb(0.52, 0.20, 0.25),
        "cold" => Rgba::rgb(0.09, 0.13, 0.20),
        "hot" => Rgba::rgb(0.95, 0.58, 0.30),
        "track" => Rgba::with_alpha(0.45, 0.85, 1.0, 0.16),
        "border" => Rgba::with_alpha(0.7, 0.85, 1.0, 0.16),
        "none" => return None,
        _ => return None,
    };
    Some(c)
}

/// Every name `get` accepts, in the order `docs/HELIXSVG.md` lists them.
pub const NAMES: [&str; 18] = [
    "bg",
    "accent",
    "warm",
    "text",
    "text_secondary",
    "text_dim",
    "paper",
    "match",
    "miss",
    "gap",
    "neutral",
    "positive",
    "negative",
    "cold",
    "hot",
    "track",
    "border",
    "none",
];
