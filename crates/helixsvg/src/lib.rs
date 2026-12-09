//! A small declarative figure language: DSL → IR → SVG.
//!
//! Standalone on purpose — it knows nothing about Bevy, this repository or its
//! scenarios, so the same crate serves any project that wants vector figures
//! with real math typesetting. Coordinates are logical pixels with **y pointing
//! up**, so a figure reads the same way it is laid out in world space; the one
//! flip to SVG's y-down lives in [`svg`].
//!
//! Command line: `hxs`. Spec: `docs/HELIXSVG.md`. Renderer: `helixplay-app`.

pub mod calc;
pub mod font;
pub mod geom;
pub mod ir;
pub mod math;
pub mod newick;
pub mod palette;
pub mod parse;
pub mod svg;
pub mod tree;
pub mod vars;

mod compile;

pub use compile::{KEY_NAMES, compile, compile_with, figure_of};
pub use font::{Face, text_width};
pub use ir::{
    Anchor, Arrow, Bounds, Cap, Figure, Item, MathBox, MathStyle, P, Rgba, Style,
};
pub use parse::{Diag, STATEMENTS};
pub use vars::{Record, Var, Vars, interpolate, printed, record, spell};
