//! HelixPlay's Bevy back end: neutral figures to meshes and sprites.
//!
//! The content layer never imports Bevy. It hands over a `helixlang::Figure`
//! and the numbers a run produced; this crate inks the result.

use bevy::prelude::*;

pub mod ink;
pub mod reel;
pub mod textgfx;
pub mod ui_font;

/// What one drawing pass borrows from the host.
///
/// The back end owns no entities and no resources: the host hands over the
/// stores and the fonts, and `ink` / `textgfx` fill them.
pub struct Ctx<'a, 'w, 's> {
    /// Entity commands owned by the rebuild system.
    pub commands: &'a mut Commands<'w, 's>,
    /// Embedded UI font.
    pub font: &'a Handle<Font>,
    /// Embedded monospaced font, for residues and numbers only.
    pub mono: &'a Handle<Font>,
    /// Mesh store for the marks.
    pub meshes: &'a mut Assets<Mesh>,
    /// Material store for the marks.
    pub materials: &'a mut Assets<ColorMaterial>,
}
