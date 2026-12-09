//! A face's own numbers: how wide each character is, and how far the ascent and
//! descent reach.
//!
//! The numbers come from the font bytes the caller hands in — `head` for the
//! units per em, `hhea` for the vertical metrics, `cmap`/`hmtx` for advances —
//! so a figure and the renderer that draws it are measured from the same file.
//! Before this the crate carried a generated table for the app's subset, which
//! only answered for that one face and only for the characters someone had
//! remembered to list.
//!
//! Nothing is summarised up front: a lookup parses the face and asks it. Parsing
//! is a zero-copy walk over the tables and the questions are binary searches, so
//! a compile that measures a few thousand characters is still cheaper than a
//! shaper. What is *not* here is kerning: widths are the sum of advances, while
//! both renderers shape and kern, so a run comes out a hair narrower than the
//! sum. The error is a few thousandths of an em per pair; carrying a shaper to
//! close it would be a much larger thing to maintain than the error is worth.
//!
//! A character the face has no glyph for is not an error. ASCII falls back to
//! [`ASCII_ADVANCE`], everything else to one em — the rule that holds for the
//! ideographs and full-width punctuation the app draws with. [`Font::measured`]
//! says which of the two happened.

use std::fmt;
use std::sync::{Arc, OnceLock};

use ttf_parser::Face as TtfFace;

/// Advance taken for an ASCII character the face has no glyph for, in em.
///
/// A Latin letter is a little over half an em; a face with no glyph for one is
/// being asked about text from somewhere else. Guessing narrow is the safe
/// direction: an ASCII run that comes out short leaves air, where the ideograph
/// default of 1 em would double it.
const ASCII_ADVANCE: f32 = 0.55;

/// The face a figure with no font of its own is measured in.
///
/// Printable ASCII, cut from the same Noto Sans SC the app loads. A CJK
/// character it does not have falls back to one em, which is that face's own
/// width for it, so the built-in face still answers correctly for Chinese text
/// in a `.hxs` rendered by `hxs` alone.
const BUILTIN: &[u8] = include_bytes!("../assets/fonts/NotoSansSC-ascii.ttf");

/// A face to measure text in: its bytes plus the vertical metrics.
///
/// Cloning shares the bytes; the three numbers are copied.
#[derive(Clone)]
pub struct Font {
    bytes: Arc<[u8]>,
    upm: f32,
    ascent: f32,
    descent: f32,
}

impl fmt::Debug for Font {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Font")
            .field("bytes", &self.bytes.len())
            .field("upm", &self.upm)
            .field("ascent", &self.ascent)
            .field("descent", &self.descent)
            .finish()
    }
}

impl Font {
    /// Reads a TrueType or OpenType face from `bytes`.
    ///
    /// The bytes are copied into a shared buffer; nothing else is parsed until
    /// a character is measured.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        let face = TtfFace::parse(bytes, 0).map_err(|error| error.to_string())?;
        let upm = f32::from(face.units_per_em());
        if upm <= 0.0 {
            return Err("the face has no units per em".to_string());
        }
        Ok(Self {
            bytes: Arc::from(bytes),
            upm,
            ascent: f32::from(face.ascender()) / upm,
            descent: -f32::from(face.descender()) / upm,
        })
    }

    /// The built-in face, for figures and tests that bring no font of their own.
    pub fn builtin() -> &'static Font {
        static FONT: OnceLock<Font> = OnceLock::new();
        FONT.get_or_init(|| {
            Font::from_bytes(BUILTIN)
                .expect("the built-in face is a valid TrueType font")
        })
    }

    /// [`Font::builtin`] as a shared handle, for a figure's default.
    pub(crate) fn builtin_arc() -> Arc<Font> {
        static FONT: OnceLock<Arc<Font>> = OnceLock::new();
        FONT.get_or_init(|| Arc::new(Font::builtin().clone()))
            .clone()
    }

    fn face(&self) -> Option<TtfFace<'_>> {
        TtfFace::parse(&self.bytes, 0).ok()
    }

    fn glyph_advance(&self, ch: char) -> Option<f32> {
        let face = self.face()?;
        glyph_advance(&face, self.upm, ch)
    }

    /// Advance width of one character, in em.
    ///
    /// The face's own number when it has a glyph; otherwise the ASCII guess or
    /// one em.
    pub fn advance(&self, ch: char) -> f32 {
        match self.glyph_advance(ch) {
            Some(advance) => advance,
            None if ch.is_ascii() => ASCII_ADVANCE,
            None => 1.0,
        }
    }

    /// Whether the face has a glyph for `ch`, so its advance is the font's own.
    ///
    /// A Chinese character is legitimately unmeasured — it uses the one-em
    /// default — so this says "the face has a glyph", not "the width is right".
    /// The figure tests use it to insist that every ASCII character in a `.hxs`
    /// is really in the face, because ASCII is the half that falls back to a
    /// guess.
    pub fn measured(&self, ch: char) -> bool {
        self.glyph_advance(ch).is_some()
    }

    /// How wide `text` is when it is set at `size`, in logical pixels.
    ///
    /// The sum of advances: no kerning.
    pub fn width(&self, text: &str, size: f32) -> f32 {
        let face = self.face();
        let em: f32 = text
            .chars()
            .map(|ch| {
                match face
                    .as_ref()
                    .and_then(|face| glyph_advance(face, self.upm, ch))
                {
                    Some(advance) => advance,
                    None if ch.is_ascii() => ASCII_ADVANCE,
                    None => 1.0,
                }
            })
            .sum();
        em * size
    }

    /// Distance from the baseline up to the top of the line, in em.
    pub fn ascent(&self) -> f32 {
        self.ascent
    }

    /// Distance from the baseline down to the bottom of the line, in em.
    pub fn descent(&self) -> f32 {
        self.descent
    }

    /// Half the drop from the ascent to the descent, in em.
    pub fn half(&self) -> f32 {
        (self.ascent - self.descent) * 0.5
    }
}

fn glyph_advance(face: &TtfFace<'_>, upm: f32, ch: char) -> Option<f32> {
    let id = face.glyph_index(ch)?;
    Some(f32::from(face.glyph_hor_advance(id)?) / upm)
}

/// Advance width of one character in the built-in face, in em.
pub fn advance(ch: char) -> f32 {
    Font::builtin().advance(ch)
}

/// Whether the built-in face has a glyph for `ch`.
pub fn measured(ch: char) -> bool {
    Font::builtin().measured(ch)
}

/// How wide a run is in the built-in face when it is set at `size`, in pixels.
pub fn text_width(text: &str, size: f32) -> f32 {
    Font::builtin().width(text, size)
}

/// Distance from the baseline up to the top of the line, in em.
pub fn ascent() -> f32 {
    Font::builtin().ascent()
}

/// Distance from the baseline down to the bottom of the line, in em.
pub fn descent() -> f32 {
    Font::builtin().descent()
}

/// The two faces a figure's text can be set in.
///
/// One is the UI face the caller brings; the other is the monospaced face the
/// app uses for residues, numbers and gene names, whose every glyph is the same
/// width — which is the only fact a figure needs about it. A figure that prints
/// `16` under a tick wants that second one: digits that do not wander when the
/// number changes are half of what an axis is.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Face {
    /// The UI face: prose, labels, names.
    #[default]
    Ui,
    /// The monospaced face: numbers, residues, ids.
    Mono,
}

impl Face {
    /// Advance of a full stop in this face, in em.
    ///
    /// Fira Mono's advance is 600/1000 em for every glyph it has, so one number
    /// answers for the whole face — no table, and nothing to regenerate when the
    /// subset changes.
    const MONO_ADVANCE: f32 = 0.600;
    /// Ascent of that face, from its `hhea`: 935/1000.
    const MONO_ASCENT: f32 = 0.935;
    /// Descent of that face, from its `hhea`: 265/1000.
    const MONO_DESCENT: f32 = 0.265;

    /// How wide `text` is at `size`, in logical pixels.
    pub fn width(self, font: &Font, text: &str, size: f32) -> f32 {
        match self {
            Face::Ui => font.width(text, size),
            Face::Mono => text.chars().count() as f32 * Self::MONO_ADVANCE * size,
        }
    }

    /// Advance of one character, in em.
    pub fn advance(self, font: &Font, ch: char) -> f32 {
        match self {
            Face::Ui => font.advance(ch),
            Face::Mono => Self::MONO_ADVANCE,
        }
    }

    /// Half the drop from the ascent to the descent, in em.
    ///
    /// How far the middle of a line sits above its baseline — the one number a
    /// drawing needs to put a word's centre on a line rather than guessing.
    /// `valign=middle` is this shift, and a figure that centres two runs of
    /// different sizes on one line asks for the number instead.
    pub fn half(self, font: &Font) -> f32 {
        (self.ascent(font) - self.descent(font)) * 0.5
    }

    /// Distance from the baseline up to the top of the line, in em.
    pub fn ascent(self, font: &Font) -> f32 {
        match self {
            Face::Ui => font.ascent(),
            Face::Mono => Self::MONO_ASCENT,
        }
    }

    /// Distance from the baseline down to the bottom of the line, in em.
    pub fn descent(self, font: &Font) -> f32 {
        match self {
            Face::Ui => font.descent(),
            Face::Mono => Self::MONO_DESCENT,
        }
    }
}
