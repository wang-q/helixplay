//! Scene drawings that live in `assets/scenes/`, not in the scene's Rust file.
//!
//! A scene's picture is two things at once: a drawing (what is where, in which
//! weight and colour, labelled with which words) and a set of numbers that the
//! run produces (where this axis stands in this window, what this language calls
//! it). The second part is the scene's job; the first is not, and keeping it in
//! Rust means every change to a margin, a tick row or a dashed rule is a
//! recompile and a diff in the middle of the drawing code.
//!
//! So a scene may ship one figure file:
//!
//! ```text
//! assets/scenes/evalue/figure.hxs
//! ```
//!
//! The scene compiles it against its own numbers ([`helixlang::Vars`]), inks the
//! result and lets the text items go through the text pipeline. What moves is
//! the *drawing*: what is drawn, in what order, in which colour and face, and
//! which words it carries. What stays is the *data*: every number in the file
//! arrives as a `$name`, and a scene that has a column of them hands over a run
//! instead of a loop (`docs/HELIXLANG.md` §2.9).
//!
//! A file may name layers (`layer 0; layer 1; …`). Each becomes its own mesh,
//! because a mesh has one depth and a rule that has to sit over the bars cannot
//! share theirs. The file says which marks belong together; the host's ink layer
//! lays them down in source order, because what the drawing shares the screen
//! with is the scene's knowledge and nobody else's.
//!
//! A figure that changes with the run — a bar chart whose bars follow a dial —
//! is not rewritten into Rust for it: the scene recompiles the file with fresh
//! numbers and hands the result to the host's ink layer. A label whose text is a
//! `$name` therefore changes by recompiling the file, exactly like a bar
//! whose length is one: the scene supplies the values, and the drawing says
//! where they sit. What a scene still places itself is the text it does not
//! want in the picture at all — a readout on a panel.
//!
//! A screen whose whole picture moves every tick can go further and hand every
//! compiled figure to the host's reel instead: the ink layer splits its runs
//! out of the marks, and the recompile leaves the frame loop entirely, because
//! the tick already picked the picture (`fst` does this). Then nobody has to
//! find a label again after a recompile, which is why there is no slot
//! bookkeeping here anymore.
//!
//! A screen that keeps readings beside its drawing — a card, a ledger — does not
//! build those either: [`panel`] reads the row list from the copy file and prints
//! the bag's number under each row's own name, so the scene says what the numbers
//! are and the page says how a panel is laid out and what a row is called.
//!
//! Files are embedded with `include_str!`, the same way the copy files under
//! `assets/scenes/<scene>/copy.*.txt` are: the desktop build and the browser
//! build then read exactly the same bytes. Editing a figure still needs a
//! rebuild — that is the price of one binary, not a decision about where the
//! drawing lives.
//!
//! **`tools/make_font_subset.py` reads these files too.** A character the
//! embedded font does not have is skipped silently when the text is drawn, so a
//! label added here without rerunning that script shows up as gaps.

use helixlang::{Figure, Record, Var, Vars};
use helixplay_core::codon::Group;

use crate::copy;
use crate::layout::Frame;
use crate::loc::Lang;

/// The page's numbers, under the names a figure lays itself out with.
///
/// A drawing that carries its own layout needs to know one thing about the
/// window: where the page put it. That is the slots, the heading line and — when
/// the template keeps a footer band — its three baselines: the same numbers for
/// every screen, so no scene has to compute them twice or spell them
/// differently.
///
/// A template without a footer band hands out no footer baselines. Those three
/// lines are then the picture's own, and a figure that reads `$foot_strip` on
/// such a page would be laying itself out against a band the page does not keep.
///
/// This is the seam between the two layers: `layout.rs` cuts the window into
/// slots, the figure fills them. What travels is the slot, never the picture —
/// a bar's width, a row's pitch and a card's rows all stay in the file, where
/// the arithmetic is one `let` away from the number they depend on.
pub fn page(frame: &Frame, vars: &mut Vars) {
    let rail = frame.rail.unwrap_or(frame.main);
    let mut put = |name: &str, value: f32| {
        vars.insert(name.to_owned(), Var::Num(f64::from(value)));
    };
    put("page_left", frame.main.min.x);
    put("page_bottom", frame.main.min.y);
    put("page_right", frame.main.max.x);
    put("page_top", frame.main.max.y);
    put("rail_left", rail.min.x);
    put("rail_bottom", rail.min.y);
    put("rail_right", rail.max.x);
    put("rail_top", rail.max.y);
    put("head", frame.head);
    if frame.has_foot() {
        put("foot_strip", frame.foot.strip);
        put("foot_note", frame.foot.note);
        put("foot_closing", frame.foot.closing);
    }
}

/// A number in the bag, under the name the figure spells it with.
///
/// Three kinds of value travel from a scene to a figure: a number the run
/// computed, a colour, a line of prose. Writing `Var::Num(...)` at every call
/// site is a scene spelling the language instead of its own data, so the two
/// that are a single word live here — a colour is written `Var::Word` where it
/// is mixed, because a colour is the one value that arrives as a literal the
/// figure language reads for itself (`accent@0.09`).
///
/// Takes `f32` or `f64`: a slot the page computed is `f32`, a reading the walk
/// computed is `f64`, and the value travels without being narrowed.
pub fn num(vars: &mut Vars, name: &str, value: impl Into<f64>) {
    vars.insert(name.to_owned(), Var::Num(value.into()));
}

/// A line of prose, holes and all. The holes are filled when the figure compiles,
/// from the same bag the drawing reads.
pub fn text(vars: &mut Vars, name: &str, value: &str) {
    vars.insert(name.to_owned(), Var::Text(value.to_owned()));
}

/// A word: a name the drawing reads a row by (`$lines[$verdict_key]`), not
/// prose it prints. The difference matters — text is quoted and interpolated,
/// a word is a bare name the language looks something up with.
pub fn word(vars: &mut Vars, name: &str, value: &str) {
    vars.insert(name.to_owned(), Var::Word(value.to_owned()));
}

/// A condition as the number the language compares against zero.
///
/// The language has no boolean: `pick( $cells:diff > 0, warm, text )` compares a
/// number, so what a scene knows as "true" travels as `1`. A scene that decides
/// *whether* is not deciding *what it looks like* — the ink is the statement's.
pub fn flag(holds: bool) -> Var {
    Var::Num(if holds { 1.0 } else { 0.0 })
}

/// The palette's name for a codon family's class colour.
///
/// The figure mixes the step in itself (`mix( 名字, lift, 档 * 0.12 )`); a scene
/// hands over the name and the number, never a colour.
pub fn group_name(group: Group) -> &'static str {
    match group {
        Group::Nonpolar => "group_nonpolar",
        Group::Polar => "group_polar",
        Group::Acidic => "group_acidic",
        Group::Basic => "group_basic",
        // A stop codon is drawn in the shared "this one does not match" red.
        Group::Stop => "miss",
    }
}

/// Which of its class's three steps a family sits on, wrapped: families hold
/// between one and nine members.
pub fn group_step(index: usize) -> f32 {
    (index % 3) as f32
}

/// A panel of readings: the copy file names the rows, the bag holds the values.
///
/// A card and a ledger are not drawings — none of their arithmetic is about the
/// picture. Each is a list of rows, and each row is a name: the copy file says
/// which rows there are, in what order, in what ink (`card.rows`), and that same
/// name is what the bag holds (`$card:p1` in the figure, `{p1}` in a sentence).
/// So a scene fills the bag and adds a line of prose; the panel prints itself.
///
/// The value travels as the number the bag holds, never as a string: how many
/// places a panel shows is the statement's (`decimals=`, see
/// `docs/HELIXLANG.md`), so one card can print shares to two places and counts
/// to none without this function knowing either.
pub fn panel(vars: &mut Vars, dir: &str, name: &str, lang: Lang) {
    let rows = copy::rows(dir, &format!("{name}.rows"));
    // The row count is the list's, not a second name: the figure says
    // `count( $card )` and reads the length off the column it was handed.
    let records: Vec<Record> = rows
        .iter()
        .map(|row| {
            let mut record = Record::new();
            record.insert(
                "label".to_owned(),
                Var::Text(row_label(dir, name, row.key, lang)),
            );
            record.insert("value".to_owned(), row_value(row.key, vars));
            record.insert("ink".to_owned(), Var::Word(ink_name(row.ink).to_owned()));
            record
        })
        .collect();
    vars.insert(name.to_owned(), Var::Records(records));
}

/// A panel row's label: `<panel>.<name>` in the copy file.
fn row_label(dir: &str, panel: &str, name: &str, lang: Lang) -> String {
    let key = format!("{panel}.{name}");
    copy::lookup(dir, &key, lang)
        .unwrap_or_else(|| panic!("assets/scenes/{dir}/copy.zh.txt: no `{key}`"))
        .to_owned()
}

/// One row's number: the bag's value under the row's own name.
///
/// A name the bag does not carry is a blank row: the card stays empty before the
/// walk starts instead of printing zeroes over rows that do not exist yet, and a
/// blank run is zero wide, which keeps the rail's right edge straight.
fn row_value(name: &str, vars: &Vars) -> Var {
    match vars.get(name) {
        Some(Var::Num(value)) => Var::Num(*value),
        Some(_) => panic!("`{name}` 不是数：面板的每一行只印数"),
        None => Var::Text(String::new()),
    }
}

/// The colour a copy row's ink names.
fn ink_name(ink: copy::Ink) -> &'static str {
    match ink {
        copy::Ink::Secondary => "text_secondary",
        copy::Ink::Text => "text",
        copy::Ink::Accent => "accent",
    }
}

/// One scene whose figure lives under `assets/scenes/`.
struct Source {
    /// Directory under `assets/scenes/`, which is also the scene's name.
    dir: &'static str,
    /// The figure source, embedded.
    src: &'static str,
}

/// Every scene that has moved its drawing out of Rust.
///
/// Adding a row is the whole cost of moving the next one; the scene then draws
/// through `scene_figure::compile` to the host's ink layer instead of spawning
/// its own shapes.
static SOURCES: [Source; 48] = [
    Source {
        dir: "reversal",
        src: include_str!("../../../assets/scenes/reversal/figure.hxs"),
    },
    Source {
        dir: "cover",
        src: include_str!("../../../assets/scenes/cover/figure.hxs"),
    },
    Source {
        dir: "splice",
        src: include_str!("../../../assets/scenes/splice/figure.hxs"),
    },
    Source {
        dir: "kmer",
        src: include_str!("../../../assets/scenes/kmer/figure.hxs"),
    },
    Source {
        dir: "tour",
        src: include_str!("../../../assets/scenes/tour/figure.hxs"),
    },
    Source {
        dir: "change",
        src: include_str!("../../../assets/scenes/change/figure.hxs"),
    },
    Source {
        dir: "dnds",
        src: include_str!("../../../assets/scenes/dnds/figure.hxs"),
    },
    Source {
        dir: "evalue",
        src: include_str!("../../../assets/scenes/evalue/figure.hxs"),
    },
    Source {
        dir: "fdr",
        src: include_str!("../../../assets/scenes/fdr/figure.hxs"),
    },
    Source {
        dir: "frames",
        src: include_str!("../../../assets/scenes/frames/figure.hxs"),
    },
    Source {
        dir: "magic",
        src: include_str!("../../../assets/scenes/magic/figure.hxs"),
    },
    Source {
        dir: "blosum",
        src: include_str!("../../../assets/scenes/blosum/figure.hxs"),
    },
    Source {
        dir: "ld",
        src: include_str!("../../../assets/scenes/ld/figure.hxs"),
    },
    Source {
        dir: "lambda",
        src: include_str!("../../../assets/scenes/lambda/figure.hxs"),
    },
    Source {
        dir: "spectrum",
        src: include_str!("../../../assets/scenes/spectrum/figure.hxs"),
    },
    Source {
        dir: "phred",
        src: include_str!("../../../assets/scenes/phred/figure.hxs"),
    },
    Source {
        dir: "codon",
        src: include_str!("../../../assets/scenes/codon/figure.hxs"),
    },
    Source {
        dir: "fst",
        src: include_str!("../../../assets/scenes/fst/figure.hxs"),
    },
    Source {
        dir: "edit",
        src: include_str!("../../../assets/scenes/edit/figure.hxs"),
    },
    Source {
        dir: "linkage",
        src: include_str!("../../../assets/scenes/linkage/figure.hxs"),
    },
    Source {
        dir: "hwe",
        src: include_str!("../../../assets/scenes/hwe/figure.hxs"),
    },
    Source {
        dir: "digest",
        src: include_str!("../../../assets/scenes/digest/figure.hxs"),
    },
    Source {
        dir: "profile",
        src: include_str!("../../../assets/scenes/profile/figure.hxs"),
    },
    Source {
        dir: "net",
        src: include_str!("../../../assets/scenes/net/figure.hxs"),
    },
    Source {
        dir: "msa",
        src: include_str!("../../../assets/scenes/msa/figure.hxs"),
    },
    Source {
        dir: "dotplot",
        src: include_str!("../../../assets/scenes/dotplot/figure.hxs"),
    },
    Source {
        dir: "hmm",
        src: include_str!("../../../assets/scenes/hmm/figure.hxs"),
    },
    Source {
        dir: "motif",
        src: include_str!("../../../assets/scenes/motif/figure.hxs"),
    },
    Source {
        dir: "bwt",
        src: include_str!("../../../assets/scenes/bwt/figure.hxs"),
    },
    Source {
        dir: "matrix",
        src: include_str!("../../../assets/scenes/matrix/figure.hxs"),
    },
    Source {
        dir: "wave",
        src: include_str!("../../../assets/scenes/wave/figure.hxs"),
    },
    Source {
        dir: "quant",
        src: include_str!("../../../assets/scenes/quant/figure.hxs"),
    },
    Source {
        dir: "phase",
        src: include_str!("../../../assets/scenes/phase/figure.hxs"),
    },
    Source {
        dir: "chain",
        src: include_str!("../../../assets/scenes/chain/figure.hxs"),
    },
    Source {
        dir: "tree",
        src: include_str!("../../../assets/scenes/tree/figure.hxs"),
    },
    Source {
        dir: "nj",
        src: include_str!("../../../assets/scenes/nj/figure.hxs"),
    },
    Source {
        dir: "fitch",
        src: include_str!("../../../assets/scenes/fitch/figure.hxs"),
    },
    Source {
        dir: "likelihood",
        src: include_str!("../../../assets/scenes/likelihood/figure.hxs"),
    },
    Source {
        dir: "coalescent",
        src: include_str!("../../../assets/scenes/coalescent/figure.hxs"),
    },
    Source {
        dir: "taxonomy",
        src: include_str!("../../../assets/scenes/taxonomy/figure.hxs"),
    },
    Source {
        dir: "sketch",
        src: include_str!("../../../assets/scenes/sketch/figure.hxs"),
    },
    Source {
        dir: "dispersion",
        src: include_str!("../../../assets/scenes/dispersion/figure.hxs"),
    },
    Source {
        dir: "automaton",
        src: include_str!("../../../assets/scenes/automaton/figure.hxs"),
    },
    Source {
        dir: "permutation",
        src: include_str!("../../../assets/scenes/permutation/figure.hxs"),
    },
    Source {
        dir: "poa",
        src: include_str!("../../../assets/scenes/poa/figure.hxs"),
    },
    Source {
        dir: "rna",
        src: include_str!("../../../assets/scenes/rna/figure.hxs"),
    },
    Source {
        dir: "sbh",
        src: include_str!("../../../assets/scenes/sbh/figure.hxs"),
    },
    Source {
        dir: "cluster",
        src: include_str!("../../../assets/scenes/cluster/figure.hxs"),
    },
];

/// `assets/scenes/<dir>/figure.hxs`, for the messages.
pub fn path(dir: &str) -> String {
    format!("assets/scenes/{dir}/figure.hxs")
}

/// The source of `dir`, when that scene has one.
pub fn source(dir: &str) -> Option<&'static str> {
    SOURCES
        .iter()
        .find(|source| source.dir == dir)
        .map(|source| source.src)
}

/// Compiles the figure of `dir` against `vars`.
///
/// A figure that does not compile is a bug in the build, not a state the screen
/// can show: the file ships inside the binary, so every error is one the author
/// could have seen before running it. The panic names the file and the line the
/// language points at.
pub fn compile(dir: &str, vars: &Vars) -> Figure {
    let src = source(dir).unwrap_or_else(|| panic!("没有 {} 这张图", path(dir)));
    match helixlang::compile_with_font(src, vars, helixplay_bevy::ui_font::face()) {
        Ok(figure) => figure,
        Err(diags) => {
            let lines: Vec<String> = diags
                .iter()
                .map(|diag| format!("{}:{diag}", path(dir)))
                .collect();
            panic!("{}", lines.join("\n"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scene_without_a_file_has_no_source() {
        assert!(source("no-such-scene").is_none());
        assert!(source("evalue").is_some());
        assert!(source("spectrum").is_some());
    }
}
