//! Scene copy that lives in `assets/scenes/`, not in the Rust file.
//!
//! A scene's prose is the part an author edits most and a programmer touches
//! least: the title, the line under it, the opening question, the labels the
//! statistics panel prints, and the handout paragraphs. Keeping it in the
//! scene's `.rs` file means every wording change is a Rust edit, a rebuild and
//! a diff mixed into the drawing code.
//!
//! One directory per scene, two files with the same keys:
//!
//! ```text
//! assets/scenes/edit/copy.zh.txt
//! assets/scenes/edit/copy.en.txt
//! ```
//!
//! Each file is a list of `key: text` lines, one per key, `#` for comments.
//! `handout.1`, `handout.2`, … are the handout's paragraphs in reading order;
//! everything else is a phrase the scene asks for by name. The two files must
//! carry the same keys, because a [`Phrase`] answers in whichever language is
//! current — a key on one side only is a blank on screen.
//!
//! # Sentences with holes in them
//!
//! A line may also be a **sentence**: the same `key: text`, with `{name}` holes
//! that [`say`] fills from the tick's own numbers. That is where a screen's
//! narration lives — `第 {index} 个位点：两群 {p1} 和 {p2}，各自还剩 Hs {hs}` —
//! because the wording is what an author edits and the numbers are what the
//! walk computed. The file carries the sentence, the scene carries the values.
//!
//! The holes are the whole mechanism, and deliberately: no conditionals, no
//! loops, no format specifiers. A sentence that needs to say different things
//! on different data gets two keys and the scene picks one — the choice is
//! arithmetic and stays in Rust. A value that needs rounding is rounded before
//! it is handed over, so the screen shows one number and not two spellings of
//! it.
//!
//! The files are embedded with `include_str!`, the same way the residue
//! pictures under `assets/amino-acids/` are: the desktop build and the browser
//! build then read exactly the same bytes, and no scene needs a file handle.
//! Editing a line still needs a rebuild — that is the price of one binary,
//! not a decision about where the text lives.
//!
//! **`tools/make_font_subset.py` reads these files too.** The embedded font is
//! cut down to the characters the sources use, and a character missing from it
//! is skipped silently when the text is drawn, so a paragraph added here without
//! rerunning that script shows up as gaps rather than an error.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use crate::loc::{Lang, Phrase};
use crate::scene::Scene;

/// One scene whose copy lives under `assets/scenes/`.
struct Source {
    /// The scene it belongs to, so [`handout`] can find it by name.
    scene: Scene,
    /// Directory under `assets/scenes/`.
    dir: &'static str,
    /// Chinese copy, embedded.
    zh: &'static str,
    /// English copy, embedded.
    en: &'static str,
}

/// Every scene that has moved out of its Rust file. Adding a row is the whole
/// cost of moving the next one; the scene then asks for
/// `Phrase::asset(dir, "name")` instead of writing the words.
static SOURCES: [Source; 5] = [
    Source {
        scene: Scene::Edit,
        dir: "edit",
        zh: include_str!("../../../assets/scenes/edit/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/edit/copy.en.txt"),
    },
    Source {
        scene: Scene::Evalue,
        dir: "evalue",
        zh: include_str!("../../../assets/scenes/evalue/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/evalue/copy.en.txt"),
    },
    Source {
        scene: Scene::Fst,
        dir: "fst",
        zh: include_str!("../../../assets/scenes/fst/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/fst/copy.en.txt"),
    },
    Source {
        scene: Scene::Phred,
        dir: "phred",
        zh: include_str!("../../../assets/scenes/phred/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/phred/copy.en.txt"),
    },
    Source {
        scene: Scene::Spectrum,
        dir: "spectrum",
        zh: include_str!("../../../assets/scenes/spectrum/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/spectrum/copy.en.txt"),
    },
];

/// The two files of one scene, already split into keys.
struct Table {
    /// Chinese entries.
    zh: BTreeMap<&'static str, Entry>,
    /// English entries, same keys.
    en: BTreeMap<&'static str, Entry>,
}

/// One line of a copy file: what it says and where it is.
///
/// The line is kept for [`say`], which can only find a hole it was not given
/// at the moment it renders a sentence; a panic that names the file and the
/// line is the difference between a one-minute fix and a hunt.
struct Entry {
    /// Line number in the file, counting from one.
    line: usize,
    /// The text, borrowed from the embedded file.
    text: &'static str,
}

/// Parses every registered file once, on the first lookup.
fn tables() -> &'static BTreeMap<&'static str, Table> {
    static TABLES: OnceLock<BTreeMap<&'static str, Table>> = OnceLock::new();
    TABLES.get_or_init(|| {
        SOURCES
            .iter()
            .map(|source| {
                (
                    source.dir,
                    Table {
                        zh: parse(source.dir, source.zh, Lang::Zh),
                        en: parse(source.dir, source.en, Lang::En),
                    },
                )
            })
            .collect()
    })
}

/// `assets/scenes/<dir>/copy.<lang>.txt`, for the messages.
fn path(dir: &str, lang: Lang) -> String {
    let suffix = match lang {
        Lang::Zh => "zh",
        Lang::En => "en",
    };
    format!("assets/scenes/{dir}/copy.{suffix}.txt")
}

/// Reads one file into `key -> entry`.
///
/// Keys and values are borrowed from the embedded file, so every string a
/// scene prints is `&'static str` all the way to the text stack.
fn parse(dir: &str, source: &'static str, lang: Lang) -> BTreeMap<&'static str, Entry> {
    let file = path(dir, lang);
    let mut map = BTreeMap::new();
    for (index, raw) in source.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, text)) = line.split_once(':') else {
            panic!(
                "{file}:{}: a copy line reads `key: text`, got {line:?}",
                index + 1
            );
        };
        let key = key.trim();
        let text = text.trim();
        assert!(!key.is_empty(), "{file}:{}: empty key", index + 1);
        assert!(
            !text.is_empty(),
            "{file}:{}: `{key}` has no text",
            index + 1
        );
        let entry = Entry {
            line: index + 1,
            text,
        };
        if map.insert(key, entry).is_some() {
            panic!("{file}:{}: `{key}` appears twice", index + 1);
        }
    }
    map
}

/// The text `key` in `dir`, in `lang`, or `None` when it is not there.
pub fn lookup(dir: &str, key: &str, lang: Lang) -> Option<&'static str> {
    let table = tables().get(dir)?;
    let entries = match lang {
        Lang::Zh => &table.zh,
        Lang::En => &table.en,
    };
    entries.get(key).map(|entry| entry.text)
}

/// The values a sentence's holes are filled with.
///
/// Built by chaining [`with`](Fill::with), so a call reads like the sentence it
/// feeds: `say("fst", "nar.walk", lang, &Fill::new().with("index", 1).with("p1", "0.8"))`.
#[derive(Default)]
pub struct Fill<'a> {
    /// Name and already-spelled value, in the order they were given.
    pairs: Vec<(&'a str, String)>,
}

impl<'a> Fill<'a> {
    /// No values yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Gives `{name}` this value.
    ///
    /// The value is spelled by the caller: a number is rounded where it is
    /// computed, so the sentence and the drawing print the same digits.
    pub fn with(mut self, name: &'a str, value: impl std::fmt::Display) -> Self {
        self.pairs.push((name, value.to_string()));
        self
    }

    /// The value for `name`, when it was given.
    fn get(&self, name: &str) -> Option<&str> {
        self.pairs
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value.as_str())
    }
}

/// The sentence `key` in `dir`, in `lang`, with its holes filled.
///
/// Panics — with the file, the line and the key — when the line is missing, a
/// hole is unclosed, or a hole was not given a value. A sentence that renders
/// wrong is worse than a stop that points at the line.
pub fn say(dir: &str, key: &str, lang: Lang, fill: &Fill<'_>) -> String {
    let file = path(dir, lang);
    let table = tables()
        .get(dir)
        .unwrap_or_else(|| panic!("{file} is not registered as a scene source"));
    let entries = match lang {
        Lang::Zh => &table.zh,
        Lang::En => &table.en,
    };
    let entry = entries
        .get(key)
        .unwrap_or_else(|| panic!("{file} has no `{key}`"));
    render(entry.text, &file, entry.line, key, fill)
}

/// Substitutes every `{name}` in one sentence, with the position to name when
/// a hole cannot be filled.
fn render(text: &str, file: &str, line: usize, key: &str, fill: &Fill<'_>) -> String {
    let mut out = String::with_capacity(text.len() + 32);
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            panic!("{file}:{line}: `{key}` has a `{{` with no `}}`");
        };
        let name = &after[..close];
        match fill.get(name) {
            Some(value) => out.push_str(value),
            None => panic!(
                "{file}:{line}: `{key}` asks for `{{{name}}}` and was not given it"
            ),
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    out
}

/// The handout of `scene`, when its copy lives in assets.
///
/// Paragraphs are the `handout.N` keys in numeric order, so an author adds,
/// removes or reorders prose without telling the code: the count the handout
/// card shows is read from the files, not declared next to it.
pub fn handout(scene: Scene) -> Option<Vec<Phrase>> {
    let source = SOURCES.iter().find(|source| source.scene == scene)?;
    let table = tables().get(source.dir)?;
    let mut keys: Vec<(usize, &'static str)> = table
        .zh
        .keys()
        .filter_map(|key| {
            let number = key.strip_prefix("handout.")?;
            Some((
                number.parse().unwrap_or_else(|_| {
                    panic!(
                        "{}: `{key}` needs a paragraph number",
                        path(source.dir, Lang::Zh)
                    )
                }),
                *key,
            ))
        })
        .collect();
    keys.sort_unstable();
    Some(
        keys.into_iter()
            .map(|(_, key)| Phrase::asset(source.dir, key))
            .collect(),
    )
}

/// Everything wrong with the registered files.
///
/// Test-only: the build cannot see it, and a screen that panics on a missing
/// key is the runtime half of the same check.
///
/// The one thing a language-neutral type cannot check by itself: whether both
/// files carry the same keys. Reported instead of asserted so the test names
/// every missing entry in one run.
#[cfg(test)]
pub fn problems() -> Vec<String> {
    let mut problems = Vec::new();
    for source in &SOURCES {
        let zh = parse(source.dir, source.zh, Lang::Zh);
        let en = parse(source.dir, source.en, Lang::En);
        for key in zh.keys() {
            if !en.contains_key(key) {
                problems.push(format!(
                    "{}: `{key}` is missing ({} has it)",
                    path(source.dir, Lang::En),
                    path(source.dir, Lang::Zh)
                ));
            }
        }
        for key in en.keys() {
            if !zh.contains_key(key) {
                problems.push(format!(
                    "{}: `{key}` is missing ({} has it)",
                    path(source.dir, Lang::Zh),
                    path(source.dir, Lang::En)
                ));
            }
        }
        let numbers: Vec<usize> = zh
            .keys()
            .filter_map(|key| key.strip_prefix("handout."))
            .filter_map(|number| number.parse().ok())
            .collect();
        // A gap means a paragraph was deleted and the rest left alone: the
        // card would show three paragraphs where the author wrote four.
        if numbers
            .iter()
            .enumerate()
            .any(|(index, number)| index + 1 != *number)
        {
            problems.push(format!(
                "{}: handout paragraphs must run 1..=n, got {numbers:?}",
                path(source.dir, Lang::Zh)
            ));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_registered_pair_carries_the_same_keys() {
        assert_eq!(problems(), Vec::<String>::new());
    }

    #[test]
    fn the_parser_reads_keys_comments_and_blank_lines() {
        let table = parse(
            "sample",
            "# a comment\n\nname: 名字\nsubtitle: 副标题\n",
            Lang::Zh,
        );
        assert_eq!(table.len(), 2);
        assert_eq!(table.get("name").map(|entry| entry.text), Some("名字"));
    }

    #[test]
    #[should_panic(expected = "has no text")]
    fn an_empty_value_is_refused() {
        parse("sample", "name:\n", Lang::Zh);
    }

    #[test]
    fn a_sentence_is_filled_from_the_values_it_was_given() {
        let fill = Fill::new()
            .with("index", 3)
            .with("ht", "0.48")
            .with("hs", "0.4")
            .with("gap", "0.08")
            .with("running", "0.16")
            .with("extra", "unused");
        assert_eq!(
            say("fst", "strip.walk", Lang::Zh, &fill),
            "第 3 位点：Ht 0.48 − Hs 0.4 = 0.08，累到 0.16"
        );
    }

    #[test]
    #[should_panic(expected = "asks for `{ht}`")]
    fn a_hole_with_no_value_stops_at_the_line_that_asks_for_it() {
        let fill = Fill::new().with("index", 3);
        say("fst", "strip.walk", Lang::Zh, &fill);
    }

    #[test]
    #[should_panic(expected = "has a `{` with no `}`")]
    fn an_unclosed_hole_is_refused_rather_than_printed() {
        render("a {x", "sample.zh.txt", 4, "k", &Fill::new());
    }

    #[test]
    fn a_line_with_no_holes_is_the_text_it_was() {
        assert_eq!(
            render("没有洞的句子。", "f", 1, "k", &Fill::new()),
            "没有洞的句子。"
        );
    }

    #[test]
    fn a_registered_scene_reads_its_title_from_the_file() {
        let title = lookup("edit", "name", Lang::Zh);
        assert_eq!(title, Some("编辑距离"));
        assert_eq!(lookup("edit", "name", Lang::En), Some("Edit distance"));
    }

    #[test]
    fn an_unknown_key_is_none_rather_than_a_guess() {
        assert_eq!(lookup("edit", "no.such.key", Lang::Zh), None);
        assert_eq!(lookup("no-such-scene", "name", Lang::Zh), None);
    }

    #[test]
    fn the_handout_comes_back_in_reading_order() {
        let paragraphs = handout(Scene::Edit).expect("edit is registered");
        assert_eq!(paragraphs.len(), 4);
        assert!(paragraphs.iter().all(Phrase::is_asset));
        assert!(paragraphs[0].zh().starts_with("同一个问题"));
    }
}
