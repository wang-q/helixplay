//! Substitution matrices: the PAM250 table drawn as a 22×22 grid of scores,
//! with one peptide pair's columns read off it.
//!
//! The grid's cell size, the strip below the readout, the three foot heights and
//! every number's place are `assets/scenes/matrix/figure.hxs`; the words are
//! `copy.zh.txt` and `copy.en.txt` beside it. This file keeps only the
//! arithmetic: one record per grid cell, one per aligned column, the totals, and
//! the tally of verdicts.
//!
//! The screen has no clock — every column is an independent lookup — so its run
//! is one picture. The only state that moves is which price list the grid is
//! read under: `PAM250`, or the flat `+1/-1` rule that throws the chemistry away.

use helixlang::{Var, Vars, record};
use helixplay_core::codon::AminoAcid;
use helixplay_core::matrix::{
    self, GAP_INDEX, MatrixTrace, PAM250, RESIDUES, Substitution, Verdict,
};

use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{Category, Knob, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// This screen's words and drawing.
const DIR: &str = "matrix";

/// The whole page: the grid is 22 cells tall (a header row, the twenty residues
/// and the gap), and a footer band would squeeze it. The closing line is drawn
/// by the figure instead of on the band (`Template::Figure` emits no `$foot_*`,
/// `LESSONS.md` §213).
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Matrix, Category::Pairwise, PAGE);

/// The one dial: which price list the grid is read under.
const KNOB: Phrase = Phrase::asset(DIR, "knob.table");

/// The substitution table screen.
pub struct Matrix;

/// The open specimen read off one price list.
pub struct Run {
    /// The cells the alignment touched, and the two totals.
    trace: MatrixTrace,
    /// The price list the grid and the run were read from.
    table: &'static Substitution,
}

/// The open specimen and its run.
pub type State = Story<Matrix>;

impl Model for Matrix {
    type Trace = Run;
    type Example = matrix::MatrixExample;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Matrix;
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Matrix));
    /// One tick, and the same grid on it for both languages: the run of text
    /// runs is a fixed list (cells, headers, columns, readout).
    const POOL: Pool = Pool::Same;

    runs!(
        |example| Run {
            trace: example.trace(&PAM250),
            table: &PAM250,
        },
        |_trace| 1
    );

    /// A switch of specimen keeps the price list: the dial is the reader's, not
    /// the pair's.
    fn retrace(example: &'static Self::Example, previous: &Self::Trace) -> Self::Trace {
        Run {
            trace: example.trace(previous.table),
            table: previous.table,
        }
    }

    /// The data picks the stage: under the flat rule the two scoring schemes
    /// give the same total, so there is no comparison to print.
    fn stage(trace: &Run, _tick: usize) -> Option<&'static str> {
        Some(if trace.trace.naive == trace.trace.total {
            "read.flat"
        } else {
            "read"
        })
    }

    fn facts(story: &Story<Self>, _tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace.trace;
        let table = story.trace.table;

        // The grid is the whole block: a header row and column, twenty
        // residues, and the gap. The file lays it out from this count alone.
        let block = GAP_INDEX + 2;
        let (high, low) = table.extremes();
        scene_figure::num(vars, "block", block as f64);
        scene_figure::num(vars, "columns", trace.columns() as f64);
        scene_figure::num(vars, "total", f64::from(trace.total));
        scene_figure::num(vars, "naive", f64::from(trace.naive));
        scene_figure::num(vars, "span_pos", f64::from(high));
        scene_figure::num(vars, "span_neg", f64::from(-low));
        scene_figure::text(vars, "table_name", table_name(table, lang));

        let mut cells = Vec::with_capacity((block - 1) * (block - 1));
        for row in 1..block {
            for col in 1..block {
                cells.push(record([
                    ("row", Var::Num(row as f64)),
                    ("col", Var::Num(col as f64)),
                    ("value", Var::Num(f64::from(table.at(row - 1, col - 1)))),
                    (
                        "gap",
                        scene_figure::flag(row == block - 1 || col == block - 1),
                    ),
                ]));
            }
        }
        vars.insert("cells".to_owned(), Var::Records(cells));

        let mut heads = Vec::with_capacity(2 * (GAP_INDEX + 1));
        for index in 0..=GAP_INDEX {
            let letter = RESIDUES
                .get(index)
                .map_or_else(|| "-".to_owned(), |acid| acid.code().to_string());
            let lit_row = trace.lookups.iter().any(|lookup| lookup.row == index);
            let lit_col = trace.lookups.iter().any(|lookup| lookup.col == index);
            // Top row: the second residue of every pair; left column: the
            // first. A header is lit when this run read its row or column.
            heads.push(record([
                ("row", Var::Num(0.0)),
                ("col", Var::Num((index + 1) as f64)),
                ("letter", Var::Text(letter.clone())),
                ("lit", scene_figure::flag(lit_col)),
            ]));
            heads.push(record([
                ("row", Var::Num((index + 1) as f64)),
                ("col", Var::Num(0.0)),
                ("letter", Var::Text(letter)),
                ("lit", scene_figure::flag(lit_row)),
            ]));
        }
        vars.insert("heads".to_owned(), Var::Records(heads));

        let mut lookups = Vec::with_capacity(trace.lookups.len());
        let mut frames = Vec::with_capacity(trace.lookups.len());
        for (index, lookup) in trace.lookups.iter().enumerate() {
            let (a, a_gap) = residue(lookup.a);
            let (b, b_gap) = residue(lookup.b);
            lookups.push(record([
                ("index", Var::Num(index as f64)),
                ("a", Var::Text(a)),
                ("b", Var::Text(b)),
                ("score", Var::Num(f64::from(lookup.score))),
                ("a_gap", scene_figure::flag(a_gap)),
                ("b_gap", scene_figure::flag(b_gap)),
                ("neg", scene_figure::flag(lookup.score < 0)),
            ]));
            // The grid cell this column read, shifted past the header row and
            // column.
            frames.push(record([
                ("row", Var::Num((lookup.row + 1) as f64)),
                ("col", Var::Num((lookup.col + 1) as f64)),
            ]));
        }
        vars.insert("lookups".to_owned(), Var::Records(lookups));
        vars.insert("frames".to_owned(), Var::Records(frames));

        // The four verdicts, counted. Only the kinds that occurred are named;
        // the sentence that glues them is the copy file's two templates.
        let mut same = 0usize;
        let mut kept = 0usize;
        let mut broken = 0usize;
        let mut gap = 0usize;
        for lookup in &trace.lookups {
            match lookup.verdict {
                Verdict::Same => same += 1,
                Verdict::Conservative => kept += 1,
                Verdict::Radical => broken += 1,
                Verdict::Gap => gap += 1,
            }
        }
        let tally: Vec<(usize, &'static str)> = [
            (same, "verdict.same"),
            (kept, "verdict.kept"),
            (broken, "verdict.broken"),
            (gap, "verdict.gap"),
        ]
        .into_iter()
        .filter(|(count, _)| *count > 0)
        .collect();
        let tally = copy::chain(
            DIR,
            "verdict",
            lang,
            tally.len(),
            |index, bag| {
                bag.insert(
                    "label".to_owned(),
                    Var::Text(copy::sentence(DIR, tally[index].1, lang).to_owned()),
                );
                bag.insert("count".to_owned(), Var::Num(tally[index].0 as f64));
            },
            vars,
        );
        scene_figure::text(vars, "verdict", &tally);

        // The values the narration lists, one per column.
        let scores = trace
            .lookups
            .iter()
            .map(|lookup| Var::Num(f64::from(lookup.score)));
        let list = copy::chain_of(DIR, "lookup", "score", lang, scores, vars);
        scene_figure::text(vars, "list", &list);
    }

    fn knobs(story: &Story<Self>, lang: Lang) -> Vec<Knob> {
        vec![Knob::new(
            KNOB,
            table_name(story.trace.table, lang).to_owned(),
        )]
    }

    fn turn(story: &mut Story<Self>, index: usize) {
        if index != 0 {
            return;
        }
        let table = if std::ptr::eq(story.trace.table, &PAM250) {
            &matrix::FLAT
        } else {
            &PAM250
        };
        let example = story.example();
        story.trace = Run {
            trace: example.trace(table),
            table,
        };
    }
}

/// The open price list's name, as the control bar and the panel print it.
fn table_name(table: &'static Substitution, lang: Lang) -> &'static str {
    if std::ptr::eq(table, &PAM250) {
        "PAM250"
    } else {
        copy::sentence(DIR, "value.flat", lang)
    }
}

/// One side of an aligned column, `-` for a gap.
fn residue(residue: Option<AminoAcid>) -> (String, bool) {
    match residue {
        Some(acid) => (acid.code().to_string(), false),
        None => ("-".to_owned(), true),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Options;
    use crate::figure_check::{
        labels_of, number_of, rows_of, text_of, vars_at, word_of,
    };
    use crate::scene::{Driver, Phase};

    /// Everything the shell can say about a screen of files: the headings are
    /// keys, every tick lands in a stage, the drawing compiles, and the pool of
    /// text runs is the same on both languages.
    #[test]
    fn the_shell_holds() {
        crate::figure_check::audit::<Matrix>();
    }

    /// No footer band, on purpose: twenty-two rows of cells need the whole
    /// height, and a band would take a sixth of the grid. The three lines that
    /// would sit on the band are the picture's own, drawn from the page's bottom
    /// edge by `figure.hxs`; this file never measures `foot.*`, which a
    /// `Template::Figure` page does not emit (`LESSONS.md` §213).
    #[test]
    fn the_grid_takes_the_whole_height_because_there_is_no_band() {
        let frame = Frame::of(bevy::prelude::Vec2::new(1600.0, 900.0), PAGE);
        assert!(!frame.has_foot(), "a band would take the grid's room");
        assert!(frame.main.max.y - frame.main.min.y > 640.0);
    }

    /// The grid is the whole table: a cell per pair, the gap row and column
    /// flagged, and twenty-one names on each header side.
    #[test]
    fn the_grid_holds_every_cell_of_the_table() {
        let story = Story::<Matrix>::new(&Options::default());
        let vars = vars_at(&story, 0);
        let block = GAP_INDEX + 1;
        let cells = rows_of(&vars, "cells");
        assert_eq!(cells.len(), block * block);

        let arg = matrix::index_of(AminoAcid::Arg).expect("Arg is a residue");
        let lys = matrix::index_of(AminoAcid::Lys).expect("Lys is a residue");
        let cell = cells
            .iter()
            .find(|cell| {
                number_of(cell, "row") == (arg + 1) as f64
                    && number_of(cell, "col") == (lys + 1) as f64
            })
            .expect("the Arg–Lys cell");
        assert_eq!(number_of(cell, "value"), f64::from(PAM250.at(arg, lys)));
        assert_eq!(number_of(cell, "gap"), 0.0);

        // Everything on the last row or column is the gap price, and nothing
        // else is.
        for cell in &cells {
            let row = number_of(cell, "row") as usize;
            let col = number_of(cell, "col") as usize;
            let on_gap_line = row == block || col == block;
            assert_eq!(number_of(cell, "gap"), f64::from(u8::from(on_gap_line)));
            assert_eq!(
                number_of(cell, "value"),
                f64::from(PAM250.at(row - 1, col - 1))
            );
        }
        assert_eq!(rows_of(&vars, "heads").len(), 2 * (GAP_INDEX + 1));
        assert_eq!(number_of(&vars, "span_pos"), f64::from(PAM250.extremes().0));
        assert_eq!(
            number_of(&vars, "span_neg"),
            f64::from(-PAM250.extremes().1)
        );
    }

    /// One record per aligned column: both residues, the score, and the grid
    /// cell the frame is drawn on.
    #[test]
    fn the_strip_reads_one_cell_per_column() {
        let story = Story::<Matrix>::new(&Options::default());
        let vars = vars_at(&story, 0);
        let lookups = rows_of(&vars, "lookups");
        assert_eq!(lookups.len(), story.trace.trace.columns());
        assert_eq!(rows_of(&vars, "frames").len(), lookups.len());
        assert_eq!(number_of(&vars, "columns"), lookups.len() as f64);

        let mut sum = 0.0;
        for (index, lookup) in lookups.iter().enumerate() {
            let source = &story.trace.trace.lookups[index];
            assert_eq!(number_of(lookup, "index"), index as f64);
            assert_eq!(number_of(lookup, "score"), f64::from(source.score));
            assert_eq!(
                number_of(lookup, "neg"),
                f64::from(u8::from(source.score < 0))
            );
            assert_eq!(word_of(lookup, "a"), residue(source.a).0);
            assert_eq!(word_of(lookup, "b"), residue(source.b).0);
            sum += number_of(lookup, "score");
        }
        assert_eq!(number_of(&vars, "total"), sum);
    }

    /// The short peptide reads the gap row and column once, and pays the gap
    /// price for it.
    #[test]
    fn the_short_peptide_reads_the_gap_line_once() {
        let story = Story::<Matrix>::at(1);
        let vars = vars_at(&story, 0);
        let lookups = rows_of(&vars, "lookups");
        let frames = rows_of(&vars, "frames");
        let mut gaps = 0;
        for (lookup, frame) in lookups.iter().zip(&frames) {
            let is_gap =
                number_of(lookup, "a_gap") > 0.0 || number_of(lookup, "b_gap") > 0.0;
            let on_gap_line = number_of(frame, "row") == (GAP_INDEX + 1) as f64
                || number_of(frame, "col") == (GAP_INDEX + 1) as f64;
            assert_eq!(is_gap, on_gap_line, "frame {frame:?}");
            if is_gap {
                gaps += 1;
                assert_eq!(number_of(lookup, "score"), f64::from(PAM250.gap));
            }
        }
        assert_eq!(gaps, 1, "the short peptide costs exactly one gap");
        assert_eq!(
            number_of(&vars, "total"),
            f64::from(story.trace.trace.total)
        );
    }

    /// The narration names one signed score per column and the total, and it
    /// does not move with the tick because the sum has no clock.
    #[test]
    fn the_line_lists_one_score_per_column() {
        let story = Story::<Matrix>::new(&Options::default());
        for lang in [Lang::Zh, Lang::En] {
            let line = story.narration(0, lang);
            for lookup in &story.trace.trace.lookups {
                let written = helixlang::printed(f64::from(lookup.score), "tally");
                assert!(line.contains(&written), "{lang:?}: {line} misses {written}");
            }
            assert!(
                line.contains(&format!("{}", story.trace.trace.total)),
                "{lang:?}: {line} misses the total"
            );
            assert_eq!(story.narration(7, lang), line, "{lang:?} moved");
        }
    }

    /// The price-list dial flips the grid, the sentence and the picture: the
    /// flat rule knows nothing about chemistry.
    #[test]
    fn the_price_list_changes_the_grid_and_the_picture() {
        let mut story = Story::<Matrix>::new(&Options::default());
        assert_eq!(Matrix::stage(&story.trace, 0), Some("read"));
        let table = labels_of(&Matrix::still(&story, 0, Lang::Zh));
        let total = story.trace.trace.total;

        story.turn(0);
        assert_eq!(Matrix::stage(&story.trace, 0), Some("read.flat"));
        assert_eq!(story.trace.trace.total, story.trace.trace.naive);
        assert_ne!(story.trace.trace.total, total);
        let flat = labels_of(&Matrix::still(&story, 0, Lang::Zh));
        assert_ne!(table, flat, "the grid did not change with the price list");
        // The other stage is a real script line too: it says the sum once.
        assert!(!story.narration(0, Lang::Zh).is_empty());
        assert_eq!(story.stats(0, Lang::Zh).len(), 4);
        assert_eq!(
            story.knobs(Lang::Zh)[0].value,
            table_name(&matrix::FLAT, Lang::Zh).to_owned()
        );

        story.turn(0);
        assert_eq!(story.trace.trace.total, total, "the dial did not come back");
        assert_eq!(story.stats(0, Lang::Zh).len(), 4);
    }

    /// The panel is four rows: the open table, the columns, the total, and what
    /// the flat rule would have said.
    #[test]
    fn the_panel_reports_the_table_columns_and_both_totals() {
        let story = Story::<Matrix>::new(&Options::default());
        let rows = story.stats(0, Lang::Zh);
        assert_eq!(rows.len(), 4);
        assert!(rows[0].contains(table_name(&PAM250, Lang::Zh)));
        assert!(rows[1].contains(&story.trace.trace.columns().to_string()));
        assert!(rows[2].contains(&format!("{}", story.trace.trace.total)));
        let flat = helixlang::printed(f64::from(story.trace.trace.naive), "tally");
        assert!(rows[3].contains(&flat), "{rows:?}");
        assert_eq!(story.stats(999, Lang::Zh), rows);

        // The figure reads the copy file's templates too, and fills their holes
        // from the same bag: a brace left on the page means one was missed.
        let labels = labels_of(&Matrix::still(&story, 0, Lang::Zh));
        assert!(
            labels
                .iter()
                .any(|label| label.contains(&story.trace.trace.total.to_string())),
            "the total is not on the page"
        );
        assert!(
            !labels.iter().any(|label| label.contains('{')),
            "an unfilled hole: {labels:?}"
        );
    }

    /// The tally counts the verdicts of this run, not a fixed four.
    #[test]
    fn the_tally_counts_what_the_run_found() {
        let story = Story::<Matrix>::new(&Options::default());
        let vars = vars_at(&story, 0);
        let tally = text_of(&vars, "verdict");
        let mut found: usize = 0;
        for verdict in [
            Verdict::Same,
            Verdict::Conservative,
            Verdict::Radical,
            Verdict::Gap,
        ] {
            let count = story
                .trace
                .trace
                .lookups
                .iter()
                .filter(|lookup| lookup.verdict == verdict)
                .count();
            if count > 0 {
                found += 1;
                assert!(
                    tally.contains(&count.to_string()),
                    "{tally:?} misses {count}"
                );
            }
        }
        // One item per verdict that occurred, glued by the file's separator.
        assert_eq!(tally.matches('·').count(), found.saturating_sub(1));
        assert!(!tally.is_empty());
    }

    /// This screen has one phase: reading the table.
    #[test]
    fn the_phase_is_reading_the_table() {
        let story = Story::<Matrix>::new(&Options::default());
        assert_eq!(story.phase(0), Phase::Scan);
        assert_eq!(story.phase(999), Phase::Scan);
    }

    /// The handout is the file's three paragraphs.
    #[test]
    fn the_handout_is_the_files_three_paragraphs() {
        assert_eq!(META.scene.handout().len(), 3);
    }
}
