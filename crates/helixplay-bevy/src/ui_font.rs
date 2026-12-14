//! The face words are measured in.
//!
//! The subset is the same bytes the renderer draws with. A run placed by
//! arithmetic — a label beside a bar, a name under a cell — has to be measured
//! in that face, or the box it is given and the box it is drawn in disagree.

use std::sync::OnceLock;

use bevy::prelude::{Font, Handle, Resource};

/// The embedded subset, also loaded as a Bevy `Font` at startup.
pub const BYTES: &[u8] = include_bytes!("../../../assets/fonts/NotoSansSC-subset.ttf");

/// Embedded fonts: proportional for prose, monospaced for residues and numbers.
#[derive(Resource, Clone)]
pub struct UiFont {
    /// Handle to the subset font built by `tools/make_font_subset.py`.
    pub text: Handle<Font>,
    /// Bevy's built-in Fira Mono subset, the default handle. Every printable
    /// ASCII character is 600 units wide, so letters in a column line up and a
    /// `-` occupies as much room as an `A`. Only for pure-ASCII content: it has
    /// no CJK glyphs.
    pub mono: Handle<Font>,
}

/// The same bytes as a measuring face, parsed once.
pub fn face() -> &'static helixlang::Font {
    static FONT: OnceLock<helixlang::Font> = OnceLock::new();
    FONT.get_or_init(|| {
        helixlang::Font::from_bytes(BYTES).expect("the bundled subset is a font")
    })
}
