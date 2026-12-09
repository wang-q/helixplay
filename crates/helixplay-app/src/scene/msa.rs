//! Multiple alignment: several sequences spliced into one block.
//!
//! The three scenes before this one fill a table for two sequences. Here the
//! table has a row per sequence, and the work is the merge: the closest two
//! blocks are aligned, and the result then counts as one block that is aligned
//! against the next. The last phase reads the finished block back one column at
//! a time, because only columns where all rows agree can be compared.
//!
//! **The picture and the words are files** (2026-12-09). `figure.hxs` owns the
//! block's pitch (a page width less the panel's column, a page height shared by
//! the rows), the name gutter, the mark row under the block and the frame that
//! reads one column; the two `copy.*.txt` files own every sentence, which stage
//! says it, and the four panel rows. What is left here is one tick's facts: what
//! each cell holds and how it is inked, which block a merge joined, and what one
//! column came to.

use helixlang::{Record, Var, Vars, record};
use helixplay_core::msa::{self, MsaTrace};
use helixplay_core::score::Scoring;

use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// This screen's copy and figure directory, `assets/scenes/msa/`.
const DIR: &str = "msa";

/// One block of letters and the mark row under it: a stage.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Msa, Category::Multiple, PAGE);

/// What this screen offers and how it says it.
///
/// The walk — which example is open, the rebuild after a switch — belongs to
/// [`Story`]. This type holds what `msa` is: the merges, the block they build,
/// and the columns read back from it.
pub struct Msa;

/// The open specimen and its run.
pub type State = Story<Msa>;

impl Model for Msa {
    type Trace = MsaTrace;
    type Example = msa::MsaExample;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Msa;
    /// The whole screen is `assets/scenes/msa/figure.hxs`, so nothing is painted
    /// here.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Msa));
    /// Every still of one specimen carries the same runs: a cell per (row, col)
    /// of the finished block, a name per row, a mark per column, and the gutter's
    /// one label — all of them drawn, blank where the block has not reached.
    const POOL: Pool = Pool::Same;

    runs!(|example| example.trace(Scoring::default()), |trace| trace
        .timeline_len());

    /// The stage the script is in.
    ///
    /// Four parts, one of which splits in two: reading a column back says
    /// something different when every row agrees, and *which* it says is the
    /// column's own business, so the sentence is chosen by a stage rather than
    /// bent inside one.
    fn stage(trace: &MsaTrace, tick: usize) -> Option<&'static str> {
        let last = trace.timeline_len().saturating_sub(1);
        Some(if tick == 0 {
            "ask"
        } else if tick >= last {
            "done"
        } else if tick <= trace.merge_steps() {
            "merge"
        } else {
            let column = trace.revealed_columns(tick).saturating_sub(1);
            match trace.conserved.get(column).copied() {
                Some(true) => "scan.same",
                _ => "scan.part",
            }
        })
    }

    /// One tick's facts: the block's cells, its names, its marks, the frame on
    /// the column being read, and the four panel rows.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let merges = trace.merge_steps();
        let rows = trace.rows_at(tick);
        let merged = trace.merged_rows(tick);
        let lit = trace.revealed_columns(tick);

        // The grid: a row per sequence, a column of the *finished* block. A row
        // no merge has reached is still its raw string, so it is shorter than
        // the block and its far cells stay blank.
        scene_figure::num(vars, "rows", trace.names.len() as f64);
        scene_figure::num(vars, "cols", trace.columns as f64);
        let mut cells = Vec::with_capacity(trace.names.len() * trace.columns);
        for (row, text) in rows.iter().enumerate() {
            let placed = merged.get(row).copied().unwrap_or(false);
            for col in 0..trace.columns {
                let residue = text.as_bytes().get(col).copied();
                cells.push(record([
                    ("row", Var::Num(row as f64)),
                    ("col", Var::Num(col as f64)),
                    (
                        "glyph",
                        Var::Text(
                            residue.map(|r| (r as char).to_string()).unwrap_or_default(),
                        ),
                    ),
                    // A cell exists once its row is in the block and the letter
                    // is there: a background under a raw row would claim an
                    // alignment it does not have yet.
                    ("filled", scene_figure::flag(placed && residue.is_some())),
                    ("dim", scene_figure::flag(!placed)),
                    ("gap", scene_figure::flag(residue == Some(b'-'))),
                    // Lit *and* conserved: the ink of a column read back.
                    (
                        "same",
                        scene_figure::flag(col < lit && trace.conserved[col]),
                    ),
                ]));
            }
        }
        vars.insert("cells".to_owned(), Var::Records(cells));

        // The row names: the two rows a merge just joined are warm, the rest of
        // the block is secondary, and a row no merge reached is dim.
        let newest = (1..=merges).contains(&tick).then(|| &trace.steps[tick - 1]);
        let names: Vec<Record> = trace
            .names
            .iter()
            .enumerate()
            .map(|(row, name)| {
                record([
                    ("row", Var::Num(row as f64)),
                    ("name", Var::Text(name.clone())),
                    (
                        "merged",
                        scene_figure::flag(merged.get(row).copied().unwrap_or(false)),
                    ),
                    (
                        "newest",
                        scene_figure::flag(
                            newest.is_some_and(|step| step.contains(row)),
                        ),
                    ),
                ])
            })
            .collect();
        vars.insert("names".to_owned(), Var::Records(names));

        // The mark row: a star where every row agrees, a middle dot where they
        // do not, and nothing in the columns the read-back has not reached.
        let marks: Vec<Record> = (0..trace.columns)
            .map(|col| {
                let shown = col < lit;
                let same = trace.conserved.get(col).copied().unwrap_or(false);
                record([
                    ("col", Var::Num(col as f64)),
                    (
                        "glyph",
                        Var::Text(match (shown, same) {
                            (false, _) => String::new(),
                            (true, true) => "*".to_owned(),
                            (true, false) => "\u{00b7}".to_owned(),
                        }),
                    ),
                    ("same", scene_figure::flag(shown && same)),
                ])
            })
            .collect();
        vars.insert("marks".to_owned(), Var::Records(marks));

        // The frame on the column being read: one record while the block is
        // read back, none while it is still being built.
        let sweep: Vec<Record> = lit
            .checked_sub(1)
            .filter(|_| tick > merges)
            .map(|col| record([("col", Var::Num(col as f64))]))
            .into_iter()
            .collect();
        vars.insert("sweep".to_owned(), Var::Records(sweep));

        // The panel: rows, merges done, the block's width now, and how many of
        // the columns read so far agree.
        scene_figure::num(vars, "sequences", trace.names.len() as f64);
        scene_figure::num(vars, "merged", tick.min(merges) as f64);
        scene_figure::num(vars, "merges", merges as f64);
        scene_figure::num(vars, "width", width_at(trace, tick) as f64);
        scene_figure::num(vars, "lit", lit as f64);
        let agreed = trace.conserved[..lit].iter().filter(|same| **same).count();
        scene_figure::num(vars, "conserved_lit", agreed as f64);

        // What the sentences quote. A merge names its two blocks and what the
        // join cost; a column read names the residues standing in it; the
        // closing line counts the whole block, not the part read so far.
        scene_figure::num(vars, "columns", trace.columns as f64);
        scene_figure::num(vars, "conserved", trace.conserved_count() as f64);
        scene_figure::num(vars, "count", trace.names.len() as f64);
        if let Some(step) = newest {
            scene_figure::text(vars, "left", &block_label(trace, &step.left, lang));
            scene_figure::text(vars, "right", &block_label(trace, &step.right, lang));
            scene_figure::num(vars, "score", f64::from(step.score));
        }
        if tick > merges && lit > 0 {
            let column = lit - 1;
            scene_figure::num(vars, "column", (column + 1) as f64);
            scene_figure::num(
                vars,
                "covered",
                trace.covered.get(column).copied().unwrap_or(0) as f64,
            );
            scene_figure::text(vars, "residues", &residues_at(trace, column));
        }
    }
}

/// Width of the block at `tick`; rows a merge has not reached are still raw, so
/// this is the widest row rather than the finished block's width.
fn width_at(trace: &MsaTrace, tick: usize) -> usize {
    trace
        .rows_at(tick)
        .iter()
        .map(|row| row.len())
        .max()
        .unwrap_or(0)
}

/// Every row's letter in `column`, top to bottom: the string a column read
/// shows. A row that does not reach the column stands as a gap, which is how the
/// block reads it too.
fn residues_at(trace: &MsaTrace, column: usize) -> String {
    trace
        .rows
        .iter()
        .map(|row| row.as_bytes().get(column).copied().unwrap_or(b'-') as char)
        .collect()
}

/// Names of a block: one sequence, a pair, or "the first of n".
///
/// The three shapes are in the copy file (`block.single` / `block.pair` /
/// `block.many`); this only says which one a block asks for.
fn block_label(trace: &MsaTrace, members: &[usize], lang: Lang) -> String {
    let mut one = Vars::new();
    scene_figure::text(
        &mut one,
        "first",
        trace.names.get(members[0]).map_or("", String::as_str),
    );
    match members.len() {
        1 => copy::say(DIR, "block.single", lang, &one),
        2 => {
            scene_figure::text(
                &mut one,
                "second",
                trace.names.get(members[1]).map_or("", String::as_str),
            );
            copy::say(DIR, "block.pair", lang, &one)
        }
        count => {
            // Two numbers for one sentence: `count` is how many sequences the
            // block holds, `more` how many came after the first. Chinese reads
            // the first, English the second.
            scene_figure::num(&mut one, "count", count as f64);
            scene_figure::num(&mut one, "more", (count - 1) as f64);
            copy::say(DIR, "block.many", lang, &one)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::scene::Driver;

    use helixplay_core::msa::EXAMPLES;

    fn state() -> State {
        State::new(&crate::cli::Options::default())
    }

    /// The shell's claims: every tick lands in a stage the file has a line for,
    /// and the drawing compiles.
    #[test]
    fn the_shell_holds() {
        crate::figure_check::audit::<Msa>();
    }

    /// Both specimens are the core's, so their names are their own fields.
    #[test]
    fn the_specimens_are_named_by_their_data() {
        assert_eq!(Msa::examples().len(), EXAMPLES.len());
        for example in Msa::examples() {
            assert!(!example.id.is_empty());
            for lang in [Lang::Zh, Lang::En] {
                assert!(!Msa::name(example, lang).trim().is_empty());
            }
        }
    }

    /// The panel counts the merges done, the width the block has reached, and
    /// the conserved share of what has been read.
    #[test]
    fn the_panel_counts_merges_width_and_conserved_columns() {
        let state = state();
        let first = state.stats(0, Lang::En);
        assert_eq!(first.len(), 4);
        assert_eq!(first[0], "sequences 4");
        assert_eq!(first[1], "merged 0/3");
        // Nothing is read before the block is complete.
        assert!(first[3].ends_with("0/0"), "{}", first[3]);

        let last = state.stats(state.timeline_len() - 1, Lang::En);
        assert_eq!(last[1], "merged 3/3");
        assert!(last[3].starts_with("conserved "), "{}", last[3]);
        assert!(!last[3].ends_with("0/0"), "{}", last[3]);
    }

    /// The script: a question, then one sentence per merge, then one per column,
    /// then the closing line.
    #[test]
    fn the_caption_merges_then_reads_columns() {
        let state = state();
        let first = state.narration(0, Lang::Zh);
        assert!(first.contains('？'), "{first}");
        let merged = state.narration(1, Lang::Zh);
        assert!(merged.contains("并 "), "{merged}");
        assert!(merged.contains("SP"), "{merged}");
        let reading = state.narration(4, Lang::Zh);
        assert!(reading.contains("第 1 列"), "{reading}");
        let last = state.narration(state.timeline_len() - 1, Lang::Zh);
        assert!(last.contains("列里"), "{last}");
    }

    /// The stages are the file's keys, and the last tick is the closing line on
    /// both specimens.
    #[test]
    fn every_tick_lands_in_one_of_five_stages() {
        for index in 0..Msa::examples().len() {
            let state = State::at(index);
            let last = state.timeline_len() - 1;
            assert_eq!(Msa::stage(&state.trace, 0), Some("ask"));
            assert_eq!(Msa::stage(&state.trace, last), Some("done"));
            for tick in 1..last {
                let stage = Msa::stage(&state.trace, tick).unwrap();
                assert!(
                    ["merge", "scan.same", "scan.part"].contains(&stage),
                    "{stage}"
                );
            }
        }
    }

    /// Reading a column back picks the sentence by the column, not by the tick:
    /// a fully conserved column and a mixed one are different keys.
    #[test]
    fn a_conserved_column_says_so() {
        let state = state();
        let merges = state.trace.merge_steps();
        let mut seen = (false, false);
        for tick in merges + 1..state.timeline_len() - 1 {
            let stage = Msa::stage(&state.trace, tick).unwrap();
            let line = state.narration(tick, Lang::Zh);
            match stage {
                "scan.same" => {
                    seen.0 = true;
                    assert!(line.contains("条全同"), "{line}");
                }
                _ => {
                    seen.1 = true;
                    assert!(line.contains("条里"), "{line}");
                }
            }
        }
        assert!(seen.0 && seen.1, "the specimen reads both kinds: {seen:?}");
    }
}
