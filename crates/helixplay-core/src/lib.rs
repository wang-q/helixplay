//! Rendering-independent algorithm core for the helixplay demos.
//!
//! Every algorithm here returns a *trace*: the ordered states the viewer
//! replays. Nothing in this crate knows about windows, fonts or frames, so the
//! demos stay testable on a machine without a GPU.

pub mod align;
pub mod amino;
pub mod codon;
pub mod library;
pub mod score;
pub mod seq;
pub mod tree;
