//! Burrows–Wheeler: counting a pattern without reading the text.
//!
//! The square on the left is the text written out as every rotation of itself
//! and sorted. Sorting puts every prefix in one contiguous band of rows, so the
//! answer to "how many times does GATTA occur" is the width of a band. The last
//! column (`L`) is the whole index: the pattern is read right to left, and each
//! letter cuts the band using two counts taken from that column. The text is
//! never compared against — that is the point of the screen, and the reason it
//! sits next to `kmer`, which needs a second table to answer a narrower
//! question.
//!
//! The drawing is `assets/scenes/bwt/figure.hxs`: the square, its two number
//! columns, the heading over the last column, the pattern row and the five-line
//! panel are all `let`s there. This file hands over one bag per tick — the
//! cells, the two gutters, the pattern letters and the numbers they print — and
//! the stage the run came to. No coordinate and no colour leaves Rust.

use helixlang::{Record, Var, Vars, record};
use helixplay_core::bwt::{self, Index, Search};

use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// Directory under `assets/scenes/` that holds this screen's figure and words.
const DIR: &str = "bwt";

/// The square and the band it feeds, as one figure: they belong side by side,
/// so the template has no rail to pull them apart.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Bwt, Category::Pairwise, PAGE);

/// The BWT screen.
pub struct Bwt;

/// One specimen, its run, and the page its figure is drawn on.
pub type State = Story<Bwt>;

impl Model for Bwt {
    type Trace = Search;
    type Example = bwt::Example;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Bwt;
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Bwt));
    /// Every tick draws the same runs: the five panel slots are always there
    /// (a blank one is set at size zero), and the square, the two gutters and
    /// the pattern row belong to the specimen.
    const POOL: Pool = Pool::Same;
    /// One letter per beat, and each beat is one sentence: the default, 1/s.
    const SPEED: f32 = 1.0;

    runs!(
        |example| Index::build(example.text).search(example.pattern),
        |trace| trace.timeline_len()
    );

    /// The run before a letter, one tick per letter, then the answer.
    fn stage(trace: &Self::Trace, tick: usize) -> Option<&'static str> {
        Some(if tick == 0 {
            "ask"
        } else if trace.is_answered(tick) {
            "close"
        } else {
            "read"
        })
    }

    /// The bag the figure and the sentences share: the square's cells, the row
    /// numbers and start positions beside it, the pattern letters, and the
    /// numbers each line spells. `ch` and `places` are the only words; every
    /// sentence is a template in the copy file.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let search = &story.trace;
        let square = Index::build(story.example().text);
        let tick = tick.min(search.timeline_len().saturating_sub(1));
        let (top, bottom) = search.band(tick);
        let read = search.read(tick);
        let answered = search.is_answered(tick);
        let current = search.reading(tick);
        let last = square.len().saturating_sub(1);
        let step = tick.checked_sub(1).and_then(|at| search.steps().get(at));
        let hits = search.hits();

        // A hit is a row of the square, and only once the answer is in: before
        // that no row is singled out and the gutter marks stay hidden.
        let hit_rows: Vec<usize> = if answered {
            hits.iter().map(|&hit| square.row_of(hit)).collect()
        } else {
            Vec::new()
        };

        let mut cells = Vec::with_capacity(square.len() * square.len());
        for row in 0..square.len() {
            for col in 0..square.len() {
                let counting = current.is_some_and(|ch| {
                    col == last && square.last()[row] == ch && row < bottom
                });
                cells.push(record([
                    ("row", Var::Num(row as f64)),
                    ("col", Var::Num(col as f64)),
                    (
                        "letter",
                        Var::Text((square.cell(row, col) as char).to_string()),
                    ),
                    ("last", scene_figure::flag(col == last)),
                    ("hit", scene_figure::flag(hit_rows.contains(&row))),
                    (
                        "banded",
                        scene_figure::flag(read > 0 && row >= top && row < bottom),
                    ),
                    ("counting", scene_figure::flag(counting)),
                ]));
            }
        }
        vars.insert("cells".to_owned(), Var::Records(cells));

        // The two number columns left of the square: this row's coordinate in
        // the square, and where its rotation starts in the text.
        let rows: Vec<Record> = (0..square.len())
            .map(|row| {
                record([
                    ("row", Var::Num(row as f64)),
                    ("start", Var::Num(square.row(row) as f64)),
                    ("hit", scene_figure::flag(hit_rows.contains(&row))),
                ])
            })
            .collect();
        vars.insert("rows".to_owned(), Var::Records(rows));

        let total = search.pattern().len();
        let pattern: String = search.pattern().iter().map(|&b| b as char).collect();
        let pat: Vec<Record> = search
            .pattern()
            .iter()
            .enumerate()
            .map(|(index, &letter)| {
                // Reading order counts from the right end: the last letter of
                // the pattern is the first one read.
                let order = total - index;
                record([
                    ("index", Var::Num(index as f64)),
                    ("letter", Var::Text((letter as char).to_string())),
                    ("current", scene_figure::flag(order == read && !answered)),
                    ("done", scene_figure::flag(answered || order < read)),
                ])
            })
            .collect();
        vars.insert("pat".to_owned(), Var::Records(pat));

        let reading = current.is_some();
        let (lo_at, lo_n, hi_at, hi_n, ch) = match step {
            Some(step) => (
                step.from.0,
                step.lo,
                step.from.1,
                step.hi,
                (step.ch as char).to_string(),
            ),
            None => (0, 0, 0, 0, String::new()),
        };
        for (name, value) in [
            ("n", square.len() as f64),
            ("read", read as f64),
            ("total", total as f64),
            ("top", top as f64),
            ("bottom", bottom as f64),
            ("width", (bottom - top) as f64),
            ("count", search.count() as f64),
            ("lo_at", lo_at as f64),
            ("lo_n", lo_n as f64),
            ("hi_at", hi_at as f64),
            ("hi_n", hi_n as f64),
            ("from_right", (total + 1).saturating_sub(tick) as f64),
            (
                "pat_current",
                if reading { (total - read) as f64 } else { 0.0 },
            ),
        ] {
            scene_figure::num(vars, name, value);
        }
        vars.insert("reading".to_owned(), scene_figure::flag(reading));
        vars.insert("answered".to_owned(), scene_figure::flag(answered));
        scene_figure::text(vars, "pattern", &pattern);
        scene_figure::text(vars, "ch", &ch);

        // The hit positions as one line; the separator and the label live in
        // the copy file, this only chooses the numbers. An unanswered run has
        // no list yet, and the line is hidden by the same flag as the panel.
        let places = if answered {
            copy::chain(
                DIR,
                "hit",
                lang,
                hits.len(),
                |index, bag| {
                    bag.insert("pos".to_owned(), Var::Num(hits[index] as f64));
                },
                vars,
            )
        } else {
            String::new()
        };
        scene_figure::text(vars, "places", &places);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::figure_check;
    use crate::scene::{Driver, Phase};

    fn story(index: usize) -> Story<Bwt> {
        Story::<Bwt>::at(index)
    }

    fn number(vars: &Vars, name: &str) -> f64 {
        match vars.get(name) {
            Some(Var::Num(value)) => *value,
            other => panic!("`{name}` is {other:?}, not a number"),
        }
    }

    #[test]
    fn the_shell_checks_the_figure_and_its_words() {
        figure_check::audit::<Bwt>();
    }

    #[test]
    fn the_square_carries_one_letter_per_cell_and_both_gutters() {
        let story = story(0);
        let square = Index::build(story.example().text);
        let vars = figure_check::vars_at(&story, 0);
        let n = square.len();
        assert_eq!(number(&vars, "n"), n as f64);

        let cells = figure_check::rows_of(&vars, "cells");
        assert_eq!(cells.len(), n * n);
        for (index, cell) in cells.iter().enumerate() {
            let row = index / n;
            let col = index % n;
            assert_eq!(figure_check::number_of(cell, "row"), row as f64);
            assert_eq!(figure_check::number_of(cell, "col"), col as f64);
            assert_eq!(
                figure_check::word_of(cell, "letter"),
                (square.cell(row, col) as char).to_string()
            );
            for flag in ["last", "hit", "banded", "counting"] {
                let value = figure_check::number_of(cell, flag);
                assert!(value == 0.0 || value == 1.0, "{flag} is {value}");
            }
        }

        let rows = figure_check::rows_of(&vars, "rows");
        assert_eq!(rows.len(), n);
        for (row, entry) in rows.iter().enumerate() {
            assert_eq!(figure_check::number_of(entry, "row"), row as f64);
            assert_eq!(
                figure_check::number_of(entry, "start"),
                square.row(row) as f64
            );
        }
    }

    #[test]
    fn the_band_and_the_panel_quote_the_index() {
        let story = story(0);
        let vars = figure_check::vars_at(&story, 3);
        assert_eq!(Bwt::stage(&story.trace, 3), Some("read"));
        let step = &story.trace.steps()[2];
        assert_eq!(number(&vars, "lo_at"), step.from.0 as f64);
        assert_eq!(number(&vars, "lo_n"), step.lo as f64);
        assert_eq!(number(&vars, "hi_at"), step.from.1 as f64);
        assert_eq!(number(&vars, "hi_n"), step.hi as f64);
        assert_eq!(number(&vars, "top"), step.to.0 as f64);
        assert_eq!(number(&vars, "bottom"), step.to.1 as f64);
        assert_eq!(number(&vars, "width"), (step.to.1 - step.to.0) as f64);
        assert_eq!(
            figure_check::text_of(&vars, "ch"),
            (step.ch as char).to_string()
        );
        assert_eq!(story.stats(3, Lang::Zh).len(), 3);
    }

    #[test]
    fn the_last_tick_counts_the_hits_and_names_where_they_start() {
        let story = story(0);
        let last = story.timeline_len() - 1;
        assert_eq!(Bwt::stage(&story.trace, last), Some("close"));
        let vars = figure_check::vars_at(&story, last);
        assert_eq!(number(&vars, "count"), story.trace.count() as f64);
        assert_eq!(number(&vars, "width"), story.trace.count() as f64);
        let places = figure_check::text_of(&vars, "places");
        for &hit in story.trace.hits() {
            assert!(places.contains(&hit.to_string()), "{places}");
        }
        assert!(
            story
                .narration(last, Lang::Zh)
                .contains(&story.trace.count().to_string())
        );
        assert_eq!(story.stats(last, Lang::Zh).len(), 4);
    }

    #[test]
    fn the_second_example_finds_three_starts() {
        let story = story(1);
        let last = story.timeline_len() - 1;
        let vars = figure_check::vars_at(&story, last);
        assert_eq!(number(&vars, "count"), 3.0);
        let places = figure_check::text_of(&vars, "places");
        for &hit in story.trace.hits() {
            assert!(places.contains(&hit.to_string()), "{places}");
        }
    }

    #[test]
    fn the_picture_changes_with_the_tick_but_not_its_pool() {
        let story = story(0);
        let n = Index::build(story.example().text).len();
        let first = Bwt::still(&story, 0, Lang::Zh);
        let last = Bwt::still(&story, story.timeline_len() - 1, Lang::Zh);
        assert_eq!(
            figure_check::texts_in(&first).len(),
            figure_check::texts_in(&last).len()
        );
        assert_ne!(
            figure_check::labels_of(&first),
            figure_check::labels_of(&last)
        );
        // One rectangle per cell, plus the gutter mark each row always carries.
        assert_eq!(figure_check::rects_of(&first).len(), n * n + n);
        assert_eq!(figure_check::rects_of(&last).len(), n * n + n);
    }

    #[test]
    fn every_tick_narrows_and_there_are_no_knobs() {
        let story = story(0);
        for tick in 0..story.timeline_len() {
            assert_eq!(story.phase(tick), Phase::Narrow);
        }
        assert_eq!(story.knobs(Lang::Zh).len(), 0);
        assert_eq!(story.speed(), 1.0);
    }
}
