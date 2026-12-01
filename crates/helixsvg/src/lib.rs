//! A small declarative figure language: DSL → IR → SVG.
//!
//! Standalone on purpose — it knows nothing about Bevy, this repository or its
//! scenarios, so the same crate serves any project that wants vector figures
//! with real math typesetting. Coordinates are logical pixels with **y pointing
//! up**, so a figure reads the same way it is laid out in world space; the one
//! flip to SVG's y-down lives in [`svg`].
//!
//! Command line: `hxs`. Spec: `docs/HELIXSVG.md`. Renderer: `helixplay-app`.

pub mod font;
pub mod ir;
pub mod math;
pub mod newick;
pub mod palette;
pub mod parse;
pub mod svg;
pub mod tree;

mod compile;

pub use compile::{KEY_NAMES, compile};
pub use font::text_width;
pub use ir::{
    Anchor, Arrow, Bounds, Cap, Figure, Item, MathBox, MathStyle, P, Rgba, Style,
};
pub use parse::{Diag, STATEMENTS};
