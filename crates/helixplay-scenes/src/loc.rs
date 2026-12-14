//! Language and the two primitives every scene writes against.
//!
//! Scene copy lives with its scene: either as consts in `scene/<name>.rs`, or —
//! for a scene whose copy has moved — as `key: text` lines in
//! `assets/scenes/<name>/copy.{zh,en}.txt`, reached through [`Phrase::asset`]
//! and [`crate::copy`]. The interface strings themselves (help card, gallery,
//! transport bar) are the host's, so they are not here.

/// UI language.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lang {
    /// Simplified Chinese.
    #[default]
    Zh,
    /// English.
    En,
}

/// One string in both languages.
///
/// A scene's copy is edited without touching Rust: [`Phrase::asset`] names a key
/// in `assets/scenes/<dir>/copy.{zh,en}.txt`, and [`get`](Phrase::get) is the
/// only way to reach the text. A key missing from either file is a panic with
/// the path and the line in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Phrase {
    dir: &'static str,
    key: &'static str,
}

impl Phrase {
    /// Builds a phrase that reads `key` from `assets/scenes/<dir>/copy.*.txt`.
    pub const fn asset(dir: &'static str, key: &'static str) -> Self {
        assert!(!dir.is_empty(), "a phrase needs a directory");
        assert!(!key.is_empty(), "a phrase needs a key");
        Self { dir, key }
    }

    /// The text in `lang`.
    ///
    /// Panics when the key the files do not carry: a missing paragraph on
    /// screen is worse than a stop with the file name.
    pub fn get(&self, lang: Lang) -> &'static str {
        self.resolved(lang).unwrap_or_else(|| {
            panic!(
                "assets/scenes/{}/copy.{}.txt has no `{}`",
                self.dir,
                match lang {
                    Lang::Zh => "zh",
                    Lang::En => "en",
                },
                self.key
            )
        })
    }

    /// The text in `lang`, or `None` when the file does not carry the key.
    pub fn resolved(&self, lang: Lang) -> Option<&'static str> {
        crate::copy::lookup(self.dir, self.key, lang)
    }

    /// The Chinese text, for the tests that compare against a literal.
    #[cfg(test)]
    pub fn zh(&self) -> &'static str {
        self.get(Lang::Zh)
    }

    /// The English text, for the tests that compare against a literal.
    #[cfg(test)]
    pub fn en(&self) -> &'static str {
        self.get(Lang::En)
    }

    /// The directory this phrase reads from.
    ///
    /// The screen's own name is the phrase every screen has, so its directory
    /// is the directory: that is how `--scene`'s spellings are looked up
    /// (`copy::answers_to`) without a `Meta` field repeating the path.
    pub const fn asset_dir(&self) -> Option<&'static str> {
        Some(self.dir)
    }
}
