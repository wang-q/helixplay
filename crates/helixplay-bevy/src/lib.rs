//! HelixPlay's Bevy back end: neutral figures to meshes and sprites.
//!
//! The content layer never imports Bevy. It hands over a `helixlang::Figure`
//! and the numbers a run produced; this crate inks the result.

pub mod ink;
