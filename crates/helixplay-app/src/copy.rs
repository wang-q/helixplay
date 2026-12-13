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
//! loops. `{name}` is two places after the point, `{name:0}` a whole number,
//! `{name:3}` a finer reading, and a text value goes in as it stands — the same
//! spelling [`helixlang::interpolate`] gives a sentence that is *drawn*, because
//! both read one bag of values and print one set of digits. A sentence that
//! needs to say different things on different data gets two keys and the scene
//! picks one — the choice is a judgement and stays in Rust; when several lines
//! change with the same data ([`fields`]), the whole reading is written out as
//! one state line instead, and only the state's name is the scene's.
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
//!
//! # Panels
//!
//! A card in the rail has the same rows in the same order on every tick: which
//! rows it carries and which of them are emphasised is a decision about the
//! screen, not about the run. That is a line in the same file, read by
//! [`rows`]:
//!
//! ```text
//! card.rows: p1 | p2 | freq_gap = text | hs | ht | between = accent
//! ```
//!
//! `|` separates rows, `= ink` colours the row before it, and the name is both
//! the value the scene supplies and the label's key (`card.<name>`). A row
//! added here needs no Rust.
//!
//! A screen with more than one panel names them, in the order it draws them:
//!
//! ```text
//! panels: card | ledger
//! ```
//!
//! The shell lays each one out and reads its rows; a screen with no panel simply
//! leaves the line out (`scene_script::panels`).
//!
//! # The script
//!
//! A screen whose sentences follow its stages carries one line per stage, and
//! the shell reads them by name:
//!
//! ```text
//! say.walk: card=card.at | strip=strip.walk | note=note.walk | nar=nar.walk | stat=stat.rows
//! stage.phase: ask=test | walk=tally | sum=ratio | report=test
//! stat.rows: stat.loci.line | stat.gap.line | …
//! ```
//!
//! `say.<stage>` says which sentence this stage prints where ([`fields`]) — the
//! figure calls the same parts `$says[$stage]:card`, `$says[$stage]:strip`, naming
//! the row it reads itself; `stage.phase` says
//! which word the counter shows under the title ([`phase`]); and the list a
//! part names is the panel's four sentences ([`items`]). Together they are the
//! whole "which sentence is said now" table: a stage renamed in one file is
//! renamed in the picture and the panel at once, and no Rust decides which
//! sentence belongs to which stage.
//!
//! # Lines by state
//!
//! A group of lines that change together with the run — the right column's four,
//! plus the two fragments the panel quotes — is one line per state, in the same
//! shape as an ink list but with keys for values:
//!
//! ```text
//! answer.disagree: verdict=verdict.line | quality=quality.line | votes=vote.line
//!                  | note=note.disagree | belief=belief.some | result=result.some
//! ```
//!
//! The slot on the left is the name the figure reads (`$verdict`), the value is
//! the key that fills it. **A slot the state leaves out is that tick's blank**:
//! an omitted value is not an empty one — the parser refuses `quality=` — so a
//! reading that has nothing to say leaves the slot out, and the scene fills the
//! miss with an empty string, which prints zero wide. Which state a tick is in
//! is still the scene's judgement; which lines that state says is data.
//!
//! # Inks by state
//!
//! A row that changes state as the walk advances carries one line per state,
//! read by [`fields`]:
//!
//! ```text
//! ink.pending: bar1 = gap@0.55 | bar2 = gap@0.55 | link = gap@0.35 | …
//! ```
//!
//! Each entry is the field it colours and the colour, so the line says which
//! mark of the row is which — an ordered list of colours would leave that to
//! prose. Which state a row is in is still the scene's judgement; which ink
//! that state means is data.
//!
//! # Scripts
//!
//! Which of those lines a tick says is a list too — one line per stage, read by
//! [`fields`]:
//!
//! ```text
//! say.walk: card=card.at | strip=strip.walk | note=note.walk | nar=nar.walk | stat=stat.rows
//! ```
//!
//! The parts are named, not counted, so the scene asks for `card` and gets this
//! stage's card heading; a part it never prints is simply not in the line. What
//! stays in Rust is the one judgement the file cannot make: which stage this
//! tick is — and a stage may name the case the data fell in (`phred`: `ask`,
//! `miss`, `turn`, `call`, `close.vote`) rather than a step of the walk.
//!
//! # Names
//!
//! The one file in `assets/scenes/` that is not inside a directory: the
//! `--scene` spellings of every screen whose words are files, one line each,
//! `<dir>: word | word`. The directory's own name is implicit, and it is the
//! word a still's file name is built from ([`Meta::slug`](crate::scene::Meta)) —
//! so a screen that has moved here is named entirely by its directory, and a
//! screen still in Rust keeps `Meta.aliases` next to its own `Meta`.
//!
//! ```text
//! change: coins | coin-change
//! ```
//!
//! One spelling, one screen: two rows claiming the same word would make
//! `--scene` a choice, so the test reads the whole table at once.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use helixlang::{Record, Var, Vars, interpolate};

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
static SOURCES: [Source; 51] = [
    Source {
        scene: Scene::Reversal,
        dir: "reversal",
        zh: include_str!("../../../assets/scenes/reversal/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/reversal/copy.en.txt"),
    },
    Source {
        scene: Scene::Cover,
        dir: "cover",
        zh: include_str!("../../../assets/scenes/cover/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/cover/copy.en.txt"),
    },
    Source {
        scene: Scene::Splice,
        dir: "splice",
        zh: include_str!("../../../assets/scenes/splice/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/splice/copy.en.txt"),
    },
    Source {
        scene: Scene::Kmer,
        dir: "kmer",
        zh: include_str!("../../../assets/scenes/kmer/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/kmer/copy.en.txt"),
    },
    Source {
        scene: Scene::Tour,
        dir: "tour",
        zh: include_str!("../../../assets/scenes/tour/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/tour/copy.en.txt"),
    },
    Source {
        scene: Scene::Codon,
        dir: "codon",
        zh: include_str!("../../../assets/scenes/codon/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/codon/copy.en.txt"),
    },
    Source {
        scene: Scene::Dnds,
        dir: "dnds",
        zh: include_str!("../../../assets/scenes/dnds/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/dnds/copy.en.txt"),
    },
    Source {
        scene: Scene::Dp,
        dir: "dp",
        zh: include_str!("../../../assets/scenes/dp/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/dp/copy.en.txt"),
    },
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
        scene: Scene::Frames,
        dir: "frames",
        zh: include_str!("../../../assets/scenes/frames/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/frames/copy.en.txt"),
    },
    Source {
        scene: Scene::Magic,
        dir: "magic",
        zh: include_str!("../../../assets/scenes/magic/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/magic/copy.en.txt"),
    },
    Source {
        scene: Scene::Blosum,
        dir: "blosum",
        zh: include_str!("../../../assets/scenes/blosum/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/blosum/copy.en.txt"),
    },
    Source {
        scene: Scene::Hwe,
        dir: "hwe",
        zh: include_str!("../../../assets/scenes/hwe/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/hwe/copy.en.txt"),
    },
    Source {
        scene: Scene::Digest,
        dir: "digest",
        zh: include_str!("../../../assets/scenes/digest/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/digest/copy.en.txt"),
    },
    Source {
        scene: Scene::Profile,
        dir: "profile",
        zh: include_str!("../../../assets/scenes/profile/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/profile/copy.en.txt"),
    },
    Source {
        scene: Scene::Ld,
        dir: "ld",
        zh: include_str!("../../../assets/scenes/ld/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/ld/copy.en.txt"),
    },
    Source {
        scene: Scene::Lambda,
        dir: "lambda",
        zh: include_str!("../../../assets/scenes/lambda/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/lambda/copy.en.txt"),
    },
    Source {
        scene: Scene::Linkage,
        dir: "linkage",
        zh: include_str!("../../../assets/scenes/linkage/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/linkage/copy.en.txt"),
    },
    Source {
        scene: Scene::Fdr,
        dir: "fdr",
        zh: include_str!("../../../assets/scenes/fdr/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/fdr/copy.en.txt"),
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
    Source {
        scene: Scene::Microbe,
        dir: "microbe",
        zh: include_str!("../../../assets/scenes/microbe/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/microbe/copy.en.txt"),
    },
    Source {
        scene: Scene::Change,
        dir: "change",
        zh: include_str!("../../../assets/scenes/change/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/change/copy.en.txt"),
    },
    Source {
        scene: Scene::Net,
        dir: "net",
        zh: include_str!("../../../assets/scenes/net/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/net/copy.en.txt"),
    },
    Source {
        scene: Scene::Align,
        dir: "align",
        zh: include_str!("../../../assets/scenes/align/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/align/copy.en.txt"),
    },
    Source {
        scene: Scene::Msa,
        dir: "msa",
        zh: include_str!("../../../assets/scenes/msa/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/msa/copy.en.txt"),
    },
    Source {
        scene: Scene::DotPlot,
        dir: "dotplot",
        zh: include_str!("../../../assets/scenes/dotplot/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/dotplot/copy.en.txt"),
    },
    Source {
        scene: Scene::Hmm,
        dir: "hmm",
        zh: include_str!("../../../assets/scenes/hmm/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/hmm/copy.en.txt"),
    },
    Source {
        scene: Scene::Motif,
        dir: "motif",
        zh: include_str!("../../../assets/scenes/motif/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/motif/copy.en.txt"),
    },
    Source {
        scene: Scene::Bwt,
        dir: "bwt",
        zh: include_str!("../../../assets/scenes/bwt/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/bwt/copy.en.txt"),
    },
    Source {
        scene: Scene::Matrix,
        dir: "matrix",
        zh: include_str!("../../../assets/scenes/matrix/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/matrix/copy.en.txt"),
    },
    Source {
        scene: Scene::Wave,
        dir: "wave",
        zh: include_str!("../../../assets/scenes/wave/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/wave/copy.en.txt"),
    },
    Source {
        scene: Scene::Quant,
        dir: "quant",
        zh: include_str!("../../../assets/scenes/quant/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/quant/copy.en.txt"),
    },
    Source {
        scene: Scene::Phase,
        dir: "phase",
        zh: include_str!("../../../assets/scenes/phase/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/phase/copy.en.txt"),
    },
    Source {
        scene: Scene::Chain,
        dir: "chain",
        zh: include_str!("../../../assets/scenes/chain/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/chain/copy.en.txt"),
    },
    Source {
        scene: Scene::Tree,
        dir: "tree",
        zh: include_str!("../../../assets/scenes/tree/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/tree/copy.en.txt"),
    },
    Source {
        scene: Scene::Nj,
        dir: "nj",
        zh: include_str!("../../../assets/scenes/nj/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/nj/copy.en.txt"),
    },
    Source {
        scene: Scene::Fitch,
        dir: "fitch",
        zh: include_str!("../../../assets/scenes/fitch/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/fitch/copy.en.txt"),
    },
    Source {
        scene: Scene::Likelihood,
        dir: "likelihood",
        zh: include_str!("../../../assets/scenes/likelihood/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/likelihood/copy.en.txt"),
    },
    Source {
        scene: Scene::Coalescent,
        dir: "coalescent",
        zh: include_str!("../../../assets/scenes/coalescent/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/coalescent/copy.en.txt"),
    },
    Source {
        scene: Scene::Taxonomy,
        dir: "taxonomy",
        zh: include_str!("../../../assets/scenes/taxonomy/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/taxonomy/copy.en.txt"),
    },
    Source {
        scene: Scene::Sketch,
        dir: "sketch",
        zh: include_str!("../../../assets/scenes/sketch/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/sketch/copy.en.txt"),
    },
    Source {
        scene: Scene::Dispersion,
        dir: "dispersion",
        zh: include_str!("../../../assets/scenes/dispersion/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/dispersion/copy.en.txt"),
    },
    Source {
        scene: Scene::Automaton,
        dir: "automaton",
        zh: include_str!("../../../assets/scenes/automaton/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/automaton/copy.en.txt"),
    },
    Source {
        scene: Scene::Permutation,
        dir: "permutation",
        zh: include_str!("../../../assets/scenes/permutation/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/permutation/copy.en.txt"),
    },
    Source {
        scene: Scene::Poa,
        dir: "poa",
        zh: include_str!("../../../assets/scenes/poa/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/poa/copy.en.txt"),
    },
    Source {
        scene: Scene::Rna,
        dir: "rna",
        zh: include_str!("../../../assets/scenes/rna/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/rna/copy.en.txt"),
    },
    Source {
        scene: Scene::Sbh,
        dir: "sbh",
        zh: include_str!("../../../assets/scenes/sbh/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/sbh/copy.en.txt"),
    },
    Source {
        scene: Scene::Cluster,
        dir: "cluster",
        zh: include_str!("../../../assets/scenes/cluster/copy.zh.txt"),
        en: include_str!("../../../assets/scenes/cluster/copy.en.txt"),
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
        // The one space after the colon is the separator, and everything past it
        // is the value — including a second space, which is how a template says
        // it starts with one. A run of items glued into one line needs it: with
        // every leading space eaten, `· {base}` stuck to `A 2` reads `A 2· G 1`.
        // The end of the line is still trimmed, because an editor trims it
        // behind the author's back and a template should not depend on that.
        let text = text.strip_prefix(' ').unwrap_or(text).trim_end();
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

/// A sentence from `dir`, by its whole key, holes and all.
///
/// [`lookup`] answers `None` for a key that is not there, which is the right
/// answer for a line a screen may or may not carry (`cell.missing`); this is the
/// other case, where the line is part of the screen and its absence is a typo.
/// Panics naming the file and the key the screen asked for.
pub fn sentence(dir: &str, key: &str, lang: Lang) -> &'static str {
    lookup(dir, key, lang).unwrap_or_else(|| panic!("{}: no `{key}`", path(dir, lang)))
}

/// The sentence `family.<case>` in `dir`, in `lang`, holes and all.
///
/// A sentence with one reading per case the run can fall in — `verdict.open`,
/// `verdict.split` — is keyed by the case's own name, and the screen names the
/// family and the case it came to. The join lives here so that the naming rule
/// ("a family, a dot, the case") is written once, beside the files that follow
/// it, and no screen builds a key with `format!`.
///
/// Panics naming the file and the key it wanted: a family whose cases do not
/// cover the data is a missing line, not a blank one.
pub fn case(dir: &str, family: &str, case: &str, lang: Lang) -> &'static str {
    let key = key_of(family, case);
    sentence(dir, &key, lang)
}

/// The sentence `family.<case>` in `dir`, in `lang`, holes filled.
///
/// [`case`] is for a template a figure draws (the figure fills the holes when
/// it compiles); this is for one the screen *says* — a narration line, a
/// statistics row, a line of the rail. Both name a case the same way, so the
/// "family, dot, case" rule is written once for the two paths.
pub fn say_case(dir: &str, family: &str, case: &str, lang: Lang, vars: &Vars) -> String {
    let key = key_of(family, case);
    say(dir, &key, lang, vars)
}

/// The key a family's case lives under: `verdict.partly`.
///
/// A figure that reads the whole file by key (`$lines[$verdict_key]:text`) is
/// handed this, so the "a family, a dot, the case" rule stays written once —
/// in the place that owns the files, not in every screen that names a case.
pub fn key_of(family: &str, case: &str) -> String {
    format!("{family}.{case}")
}

/// A list of things printed as one line, from two templates.
///
/// A sentence has holes for numbers, not for a run of them: "1 / 3 / 5" or
/// "3: 1+1 · 5: 0+1" is a list, and what separates its items — an arrow, a
/// middle dot, three spaces — is punctuation, which belongs to the copy and not
/// to the screen that happens to walk the list. So the file ships two lines per
/// list, `<stem>.first` for the first item and `<stem>.next` for every item
/// after it (the separator lives at the head of the second template), and this
/// walks them.
///
/// `fill` puts one item's values into the bag — `vars` is the caller's, because
/// which bag a list is filled in is a decision the screen has already made: a
/// list read by the figure fills the tick's own bag ([`crate::scene_figure`]),
/// and one whose hole names would shadow a number the rest of the screen prints
/// (`phred`'s `{base}`) gets a bag of its own.
pub fn chain(
    dir: &str,
    stem: &str,
    lang: Lang,
    count: usize,
    mut fill: impl FnMut(usize, &mut Vars),
    vars: &mut Vars,
) -> String {
    let mut line = String::new();
    for index in 0..count {
        fill(index, vars);
        let key = format!("{stem}.{}", if index == 0 { "first" } else { "next" });
        line.push_str(&say(dir, &key, lang, vars));
    }
    line
}

/// [`chain`] for the common case: one value per item, under one name.
///
/// A list of lengths, of denominations, of pair names — most lists on these
/// screens differ from their neighbours in one number or one word, and the
/// templates read it under one hole (`{item:0}`, `{pair}`). Naming that hole
/// and handing the values over is the whole call; a list whose items are two
/// numbers (`{coin:0}: {rest:0}+1`) uses [`chain`] and fills the bag itself.
pub fn chain_of(
    dir: &str,
    stem: &str,
    hole: &str,
    lang: Lang,
    items: impl IntoIterator<Item = Var>,
    vars: &mut Vars,
) -> String {
    let items: Vec<Var> = items.into_iter().collect();
    chain(
        dir,
        stem,
        lang,
        items.len(),
        |index, vars| {
            vars.insert(hole.to_owned(), items[index].clone());
        },
        vars,
    )
}

/// How a panel row is inked, as the copy file spells it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    /// The quiet colour: a label that is there but is not the point.
    Secondary,
    /// The reading colour: the row that carries the answer.
    Text,
    /// The accent: the one row the eye should land on.
    Accent,
}

/// One row of a panel the copy file lays out, in order.
pub struct Row {
    /// The row's name. The scene turns it into a value and a label.
    pub key: &'static str,
    /// Which of the three inks it is drawn in.
    pub ink: Ink,
}

/// The rows `key` lists, in order, with their ink.
///
/// A panel's shape is a decision about the screen, not about the run: which
/// rows a card carries, and which of them are emphasised, is the same on every
/// tick. It therefore belongs in the copy file beside the labels rather than in
/// the scene:
///
/// ```text
/// card.rows: p1 | p2 | freq_gap = text | hs | ht | between = accent
/// ```
///
/// `|` separates rows. `= ink` colours the row before it, one of `secondary`
/// (the default), `text` or `accent`. The scene supplies a value for each name
/// and looks the label up as `card.<name>`, so adding a row is one line here —
/// the Rust never learns how many rows there are.
pub fn rows(dir: &str, key: &str) -> Vec<Row> {
    let file = format!("assets/scenes/{dir}/copy.zh.txt");
    let Some(line) = lookup(dir, key, Lang::Zh) else {
        panic!("{file}: no `{key}`");
    };
    line.split('|')
        .map(|item| {
            let (name, ink) = match item.split_once('=') {
                Some((name, ink)) => (name.trim(), ink.trim()),
                None => (item.trim(), ""),
            };
            let ink = match ink {
                "" | "secondary" => Ink::Secondary,
                "text" => Ink::Text,
                "accent" => Ink::Accent,
                other => panic!("{file}: `{key}`: unknown ink `{other}`"),
            };
            assert!(!name.is_empty(), "{file}: `{key}` has an empty row");
            Row { key: name, ink }
        })
        .collect()
}

/// The `|`-separated entries of `key`, trimmed, in order.
///
/// The plain list, for entries that are not panel rows: the four sentences a
/// statistics panel shows (`stat.rows: stat.loci.line | …`), or the six inks a
/// row state is drawn in (`ink.focus: accent | warm | …`). Entries are whatever
/// the line says — a key, a colour, a phrase. A panel that colours its rows is
/// the one place an `=` means something; that is [`rows`].
pub fn items(dir: &str, key: &str) -> Vec<&'static str> {
    let file = format!("assets/scenes/{dir}/copy.zh.txt");
    let Some(line) = lookup(dir, key, Lang::Zh) else {
        panic!("{file}: no `{key}`");
    };
    line.split('|')
        .map(|item| {
            let item = item.trim();
            assert!(!item.is_empty(), "{file}: `{key}` has an empty entry");
            item
        })
        .collect()
}

/// The `name = value` pairs `key` lists, in order.
///
/// The same `|`-separated line as [`rows`], for a list whose entries are
/// *named* rather than counted. A screen's script is one such line per stage:
///
/// ```text
/// say.walk: card=card.at | strip=strip.walk | note=note.walk | nar=nar.walk | stat=stat.rows
/// ```
///
/// The values are keys in the same file, so a scene reads this line to learn
/// which sentences a tick gets instead of carrying a `match` over its stages.
/// Read by name — never by position — so a part a screen does not print can be
/// left out, and a misspelt part fails at the line rather than printing a
/// blank screen. `=` is required here: a bare key in a script says nothing
/// about what it is.
pub fn fields(dir: &str, key: &str) -> Vec<(&'static str, &'static str)> {
    let file = format!("assets/scenes/{dir}/copy.zh.txt");
    let Some(line) = lookup(dir, key, Lang::Zh) else {
        panic!("{file}: no `{key}`");
    };
    let mut pairs: Vec<(&'static str, &'static str)> = Vec::new();
    for item in line.split('|') {
        let Some((name, value)) = item.split_once('=') else {
            panic!("{file}: `{key}`: `{}` is not `part=key`", item.trim());
        };
        let (name, value) = (name.trim(), value.trim());
        assert!(
            !name.is_empty() && !value.is_empty(),
            "{file}: `{key}`: `{}` has a side missing",
            item.trim()
        );
        if pairs.iter().any(|(seen, _)| *seen == name) {
            panic!("{file}: `{key}`: `{name}` appears twice");
        }
        pairs.push((name, value));
    }
    pairs
}

/// One named part of a script line, for a screen that asks by name.
///
/// A screen's five parts (`card`, `strip`, `note`, `nar`, `stat`) are its own
/// vocabulary, not the page's, so the page hands out the pairs ([`fields`]) and
/// the screen names the part it wants. Asking by name is what lets a struct of
/// fields disappear: a part the line leaves out is simply never asked for, and a
/// misspelt one is reported here, naming the file and the line.
pub fn field(dir: &str, key: &str, part: &str) -> &'static str {
    fields(dir, key)
        .into_iter()
        .find(|(name, _)| *name == part)
        .map(|(_, value)| value)
        .unwrap_or_else(|| {
            let file = format!("assets/scenes/{dir}/copy.zh.txt");
            panic!("{file}: `{key}` has no part `{part}`")
        })
}

/// The phase a stage belongs to, as the copy file spells it.
///
/// A screen whose phases follow its stages says so in one line —
/// `stage.phase: ask=test | walk=tally | sum=ratio | report=test` — and this is
/// the whole lookup. Which phase a stage is, is data like which sentence it
/// prints; the word is the one the HUD uses for the same tick
/// ([`crate::scene_phase::PHASES`]), so the script and the counter cannot
/// disagree about what the walk is doing.
pub fn phase(dir: &str, stage: &str) -> crate::scene_phase::Phase {
    let name = field(dir, "stage.phase", stage);
    crate::scene_phase::Phase::from_name(name).unwrap_or_else(|| {
        let file = format!("assets/scenes/{dir}/copy.zh.txt");
        panic!("{file}: `stage.phase` says `{stage}={name}`, and `{name}` is no phase")
    })
}

/// The whole copy file as one record, so a figure can read its own words.
///
/// The drawing already owns where every label sits; without this it still had
/// to be handed each static label as a variable (`text(..., "heading", ...)`
/// in Rust for a line the file could have looked up). A record makes the copy
/// file readable from the figure: `$copy:heading`, `$copy:head_gap`.
///
/// Keys are the file's own, with `.` written as `_` — `head.gap` is
/// `head_gap` — because a field name is an identifier. Values are sentence
/// templates; a figure that reads one gets its holes filled from the same bag
/// (a static line has none, which is why this works for the headings).
pub fn table(dir: &str, lang: Lang) -> Record {
    let file = path(dir, lang);
    let table = tables()
        .get(dir)
        .unwrap_or_else(|| panic!("{file} is not registered as a scene source"));
    let entries = match lang {
        Lang::Zh => &table.zh,
        Lang::En => &table.en,
    };
    entries
        .iter()
        .map(|(key, entry)| (key.replace('.', "_"), Var::Text(entry.text.to_string())))
        .collect()
}

/// Every `key: text` line of `dir`, in the file's own order.
///
/// The whole file as a list rather than as one record ([`table`]), for the two
/// things a list can do that a record cannot: be walked, and be read by a name
/// the drawing works out for itself. A screen that says "whichever stage this
/// is" wants the second — the stages are rows, and which row is the drawing's
/// question once the name travels as a word.
pub fn lines(dir: &str, lang: Lang) -> Vec<(&'static str, &'static str)> {
    let file = path(dir, lang);
    let table = tables()
        .get(dir)
        .unwrap_or_else(|| panic!("{file} is not registered as a scene source"));
    let entries = match lang {
        Lang::Zh => &table.zh,
        Lang::En => &table.en,
    };
    entries
        .iter()
        .map(|(key, entry)| (*key, entry.text))
        .collect()
}

/// The sentence `key` in `dir`, in `lang`, with its holes filled.
///
/// The values are the same bag a figure is compiled against, and the holes are
/// filled by the same pass ([`helixlang::interpolate`]): `{gap}` is a number two
/// places after the point, `{index:0}` a whole one, a text value as it stands.
/// A line that is *said* and a line that is *drawn* are therefore one sentence
/// with one spelling of its numbers.
///
/// Panics — with the file, the line and the key — when the line is missing, a
/// hole is unclosed, or a hole has no value. A sentence that renders wrong is
/// worse than a stop that points at the line.
pub fn say(dir: &str, key: &str, lang: Lang, vars: &Vars) -> String {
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
    interpolate(entry.text, vars)
        .unwrap_or_else(|why| panic!("{file}:{line}: `{key}` {why}", line = entry.line))
}

/// The `--scene` spellings of every screen of files, embedded.
///
/// `assets/scenes/aliases.txt` holds one line per directory,
/// `<dir>: word | word | …`, the directory's own name being implicit. A screen
/// whose words are files names itself there rather than in its `.rs` — its
/// [`Meta::aliases`](crate::scene::Meta) stays empty, the same way its
/// `handout` does — so adding a spelling is a line in the directory, not a
/// Rust edit. A screen still written in Rust keeps its spellings next to its
/// `Meta`, and the two never mix: a line in the table is a screen that has
/// nothing left to say in code.
static ALIASES: &str = include_str!("../../../assets/scenes/aliases.txt");

/// The word list of `dir` in that table, with the colon and comments gone.
fn alias_line(dir: &str) -> Option<&'static str> {
    ALIASES.lines().find_map(|line| {
        let line = line.split('#').next().unwrap_or_default().trim();
        let (name, words) = line.split_once(':')?;
        (name.trim() == dir).then_some(words)
    })
}

/// True when the screen in `dir` answers to the spelling `value`.
///
/// The directory name is always one of its spellings — `--scene change` needs
/// no line in the table — and the rest are the author's synonyms.
pub fn answers_to(dir: &str, value: &str) -> bool {
    dir == value
        || alias_line(dir)
            .is_some_and(|words| words.split('|').any(|word| word.trim() == value))
}

/// Every line of the table as `(dir, spellings)`, the directory name first.
///
/// Test-facing: the check that no spelling belongs to two screens needs the
/// whole table at once, and that is the shape it needs it in.
#[cfg(test)]
pub fn alias_rows() -> Vec<(&'static str, Vec<&'static str>)> {
    ALIASES
        .lines()
        .filter_map(|line| {
            let line = line.split('#').next().unwrap_or_default().trim();
            if line.is_empty() {
                return None;
            }
            let (name, words) = line
                .split_once(':')
                .unwrap_or_else(|| panic!("`{line}`: a line is `dir: word | word`"));
            let dir = name.trim();
            let mut all = vec![dir];
            all.extend(
                words
                    .split('|')
                    .map(str::trim)
                    .filter(|word| !word.is_empty()),
            );
            Some((dir, all))
        })
        .collect()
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
    use helixlang::Var;

    #[test]
    fn every_registered_pair_carries_the_same_keys() {
        assert_eq!(problems(), Vec::<String>::new());
    }

    /// The alias table is the `--scene` side of "the directory owns the
    /// screen": a line per directory, its own name implicit. Three things can
    /// go wrong with a table this small, and all three are silent on screen.
    #[test]
    fn every_screen_of_files_names_itself_in_the_alias_table() {
        for source in &SOURCES {
            assert!(
                alias_line(source.dir).is_some(),
                "{} 在 aliases.txt 里没有一行",
                source.dir
            );
            assert!(
                answers_to(source.dir, source.dir),
                "{} 答不了自己的目录名",
                source.dir
            );
        }
        let rows = alias_rows();
        for (dir, _) in &rows {
            assert!(
                SOURCES.iter().any(|source| source.dir == *dir),
                "aliases.txt 的 `{dir}` 不是 assets/scenes/ 里的一个目录"
            );
        }
        // One spelling, one screen: `--scene coins` must not be a choice.
        for (dir, words) in &rows {
            for word in words {
                let owners: Vec<&str> = rows
                    .iter()
                    .filter(|(_, theirs)| theirs.contains(word))
                    .map(|(name, _)| *name)
                    .collect();
                assert_eq!(owners, vec![*dir], "`{word}` 同时在 {owners:?} 里");
                assert_eq!(
                    *word,
                    word.to_ascii_lowercase(),
                    "`{word}` 要大写才能命中：`from_option` 先把输入折小写"
                );
            }
        }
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

    /// A list is one line: the first item's template, then every item after it
    /// — so the separator is written once, in the file, and never in Rust.
    #[test]
    fn a_list_is_glued_from_the_files_two_templates() {
        let mut vars = Vars::new();
        let line = chain(
            "digest",
            "taken",
            Lang::Zh,
            3,
            |index, vars| {
                vars.insert("item".to_owned(), Var::Num(index as f64));
            },
            &mut vars,
        );
        // `taken.first: {item:0}` and `taken.next: , {item:0}`.
        assert_eq!(line, "0, 1, 2");
        assert_eq!(
            chain("digest", "taken", Lang::Zh, 0, |_, _| {}, &mut vars),
            "",
            "an empty list is an empty line, not a stray separator"
        );
    }

    ///
    /// The rule exists for the templates that are glued together: `vote.next`
    /// has to begin with the space in front of its `·`, and a parser that trims
    /// the value eats it. The trailing end is trimmed either way.
    #[test]
    fn a_value_keeps_the_space_it_wrote_after_the_separator() {
        let table = parse(
            "sample",
            "one: {base}\ntwo:  · {base}\nthree:   {base}   \n",
            Lang::Zh,
        );
        assert_eq!(table.get("one").map(|entry| entry.text), Some("{base}"));
        assert_eq!(table.get("two").map(|entry| entry.text), Some(" · {base}"));
        assert_eq!(
            table.get("three").map(|entry| entry.text),
            Some("  {base}"),
            "everything past the separator is the author's, and the end of the \
             line is still trimmed"
        );
    }

    #[test]
    #[should_panic(expected = "has no text")]
    fn an_empty_value_is_refused() {
        parse("sample", "name:\n", Lang::Zh);
    }

    #[test]
    fn a_panel_row_list_is_read_in_order_with_its_ink() {
        let card = rows("fst", "card.rows");
        assert_eq!(card.len(), 6);
        assert_eq!(card[0].key, "p1");
        assert_eq!(card[1].ink, Ink::Secondary);
        assert_eq!(card[2].key, "freq_gap");
        assert_eq!(card[2].ink, Ink::Text);
        assert_eq!(card[5].ink, Ink::Accent);
        let ledger = rows("fst", "ledger.rows");
        assert_eq!(
            ledger.iter().map(|row| row.key).collect::<Vec<_>>(),
            ["total_between", "total_pooled"]
        );
        assert_eq!(ledger[1].ink, Ink::Text);
    }

    /// A stage's script is one line of `part=key`, read by name: the values are
    /// keys in the same file, and the parts are the screen's own vocabulary.
    #[test]
    fn a_script_line_is_read_by_part_name() {
        let walk = fields("fst", "say.walk");
        assert_eq!(walk.len(), 5);
        assert_eq!(walk[1], ("strip", "strip.walk"));
        assert_eq!(walk[4], ("stat", "stat.rows"));
        for (part, key) in fields("fst", "say.report") {
            assert!(
                lookup("fst", key, Lang::En).is_some(),
                "{part}: {key} is not a key"
            );
        }
    }

    #[test]
    fn a_sentence_is_filled_from_the_values_it_was_given() {
        let vars: Vars = [
            ("index", Var::Num(3.0)),
            ("ht", Var::Num(0.48)),
            ("hs", Var::Num(0.4)),
            ("between", Var::Num(0.08)),
            ("total_between", Var::Num(0.16)),
        ]
        .into_iter()
        .map(|(name, value)| (name.to_string(), value))
        .collect();
        assert_eq!(
            say("fst", "strip.walk", Lang::Zh, &vars),
            "第 3 位点：Ht 0.48 − Hs 0.4 = 0.08，累到 0.16"
        );
    }

    #[test]
    #[should_panic(expected = "要 `{ht}`")]
    fn a_hole_with_no_value_stops_at_the_line_that_asks_for_it() {
        let vars: Vars = [("index", Var::Num(3.0))]
            .into_iter()
            .map(|(name, value)| (name.to_string(), value))
            .collect();
        say("fst", "strip.walk", Lang::Zh, &vars);
    }

    #[test]
    fn an_unclosed_hole_is_refused_rather_than_printed() {
        let why = interpolate("a {x", &Vars::new()).expect_err("no closing brace");
        assert!(why.contains("没有关上"), "{why}");
    }

    #[test]
    fn a_line_with_no_holes_is_the_text_it_was() {
        assert_eq!(
            interpolate("没有洞的句子。", &Vars::new()).expect("nothing to fill"),
            "没有洞的句子。"
        );
    }

    /// The whole file is one record a figure can read, and the field name is
    /// the key with its dot written as an underscore — the one rule that lets
    /// `head.gap` be a field in a language whose names are identifiers.
    #[test]
    fn the_copy_table_reads_by_field_with_dots_written_as_underscores() {
        let table = table("fst", Lang::Zh);
        let text = |name: &str| match table.get(name) {
            Some(Var::Text(text)) => Some(text.as_str()),
            _ => None,
        };
        assert_eq!(text("heading"), lookup("fst", "heading", Lang::Zh));
        assert_eq!(text("head_gap"), lookup("fst", "head.gap", Lang::Zh));
        assert_eq!(text("sample_one"), lookup("fst", "sample.one", Lang::Zh));
        assert!(
            !table.contains_key("head.gap"),
            "a dot in a key is written as an underscore"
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
        assert!(paragraphs[0].zh().starts_with("同一个问题"));
    }
}
