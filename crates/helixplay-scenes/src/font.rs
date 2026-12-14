//! The face words are measured in.
//!
//! The subset is the same bytes the renderer draws with. A run placed by
//! arithmetic — a label beside a bar, a name under a cell — has to be measured
//! in that face, or the box it is given and the box it is drawn in disagree.
//! The figure language measures with it too, so the content layer owns the
//! bytes: the back end embeds the same file to build its `Font` handle.

use std::sync::OnceLock;

/// The embedded subset, also loaded as a Bevy `Font` by the host.
pub const BYTES: &[u8] = include_bytes!("../../../assets/fonts/NotoSansSC-subset.ttf");

/// The same bytes as a measuring face, parsed once.
pub fn face() -> &'static helixlang::Font {
    static FONT: OnceLock<helixlang::Font> = OnceLock::new();
    FONT.get_or_init(|| {
        helixlang::Font::from_bytes(BYTES).expect("the bundled subset is a font")
    })
}
