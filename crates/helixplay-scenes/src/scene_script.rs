//! The files a screen is made of, and the little Rust still needed to read them.
//!
//! A screen whose words are `assets/scenes/<dir>/copy.*.txt` reads them the same
//! way every time: the whole file as one record (the figure says `$copy:heading`),
//! every stage's line as a table (`$says[$stage]:card`), the four sentences its
//! panel shows, and the panels it carries. None of that is any one screen's
//! business, so it lives here and [`crate::scene_story::Model`]'s defaults call
//! it. What stays in a screen is what only it knows: which stage a tick is in,
//! what the run's numbers came to, and the lists its figure repeats over.

use helixlang::{Record, Var, Vars};

use crate::copy;
use crate::loc::Lang;

/// One named part of a stage's line — `stat`, `nar`, `card`, `strip`, `note`.
///
/// A screen's parts are its own vocabulary, so the file hands out the pairs
/// (`copy::fields`) and this picks the one asked for, naming the line when it is
/// not there. Read by name, never by position: a part a screen does not print is
/// simply never asked for.
pub fn part(dir: &str, stage: &str, name: &str) -> &'static str {
    copy::field(dir, &format!("say.{stage}"), name)
}

/// The key of a named part, when the stage's line has one.
///
/// [`part`] answers a screen that always prints a slot; this answers one that
/// prints it every tick but whose stage only sometimes fills it (`hwe`'s three
/// footer lines). `None` means this tick has no such line, and the screen is
/// free to draw nothing there rather than invent a sentence — an empty string
/// is zero wide, which is exactly what a blank line is.
pub fn optional(dir: &str, stage: &str, name: &str) -> Option<&'static str> {
    copy::fields(dir, &format!("say.{stage}"))
        .into_iter()
        .find(|(part, _)| *part == name)
        .map(|(_, key)| key)
}

/// The panels a screen carries, in the order it draws them.
///
/// `panels: card | ledger` is the whole declaration: the shell lays each one out
/// (`scene_figure::panel`) and reads its rows, labels and inks from
/// `card.rows` / `ledger.rows`. Absent means a screen with no panels; a screen
/// that adds one edits a line here, not this shell.
pub fn panels(dir: &str) -> Vec<&'static str> {
    copy::lookup(dir, "panels", Lang::Zh)
        .map(|line| {
            line.split('|')
                .map(str::trim)
                .filter(|panel| !panel.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// The stage's line as one record, under the names the copy file already uses.
///
/// The figure says `$says[$stage]:card` — the script's own words — rather than
/// a slot name the shell invented and had to keep in step. The sentences keep
/// their `{…}` holes; the figure fills them from the same bag it draws from, so
/// a line that is said and a line that is drawn spell their numbers once.
///
/// Private: [`say_rows`] is what a screen sees, and it carries this row with
/// the stage's name beside it. One shape, one owner.
fn say_row(dir: &str, stage: &str, lang: Lang) -> Record {
    copy::fields(dir, &format!("say.{stage}"))
        .into_iter()
        .map(|(part, key)| {
            (
                part.to_owned(),
                Var::Text(copy::sentence(dir, key, lang).to_owned()),
            )
        })
        .collect()
}

/// Every stage's line, as a table the figure can read by the stage's own name.
///
/// [`say_row`] answers "this stage" — the shell had to be told which one. This
/// hands the drawing the whole script: one row per `say.<stage>`, each carrying
/// the stage's name in `key` and its parts beside it, so the file says
/// `$says[$stage]:strip` and picks its own line. The judgement (which stage a
/// tick is in) is still the scene's; which rows exist, and what each one says,
/// is the copy file's — the same split as every other table, with the choice
/// now drawn rather than assembled.
pub fn say_rows(dir: &str, lang: Lang) -> Vec<Record> {
    copy::lines(dir, lang)
        .into_iter()
        .filter_map(|(key, _)| key.strip_prefix("say."))
        .map(|stage| {
            let mut row = say_row(dir, stage, lang);
            row.insert("key".to_owned(), Var::Word(stage.to_owned()));
            row
        })
        .collect()
}

/// The rows of a screen's statistics panel, filled, in the order its file lists
/// them.
///
/// `stat.rows: stat.reads.line | stat.depth.line` is the whole declaration: the
/// line names the keys, each key is a sentence with its numbers as holes, and
/// this reads one row per key from the bag the screen already built. A screen
/// with no stages (`evalue`) asks for its panel the same way a scripted one
/// does, so the panel is not a thing a screen can get subtly wrong.
pub fn stat_rows(dir: &str, key: &str, lang: Lang, vars: &Vars) -> Vec<String> {
    copy::items(dir, key)
        .into_iter()
        .map(|row| copy::say(dir, row, lang, vars))
        .collect()
}
