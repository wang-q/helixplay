//! Linkage disequilibrium: four haplotype cells, the residual independence
//! leaves behind, and the ceiling that residual is measured against.
//!
//! The table on the left is one population cut by two loci, counted in four
//! cells. `D` is what the product of the two allele frequencies does not
//! explain; `r^2` scales it so it reads as a squared correlation. The curve on
//! the right is the largest `r^2` those two frequencies could ever carry, and
//! the dot sits where this table lands on it. The third dataset lands on the
//! ceiling at 0.643: one cell is empty, `D` is maxed out, and 0.643 is all the
//! room there is.
//!
//! The picture - the four cells, the subtraction, the two readings, the curve
//! in a hundred and twenty pieces, the dot and the tick - is
//! `assets/scenes/ld/figure.hxs`, whole. The file places its own columns out of
//! the page's slots, so this scene hands over no coordinate: what leaves here is
//! the run (which cells are on screen, the four shares, the two edges, both ends
//! of every curve segment, where the dot and the tick sit) and the words each
//! tick says.
//!
//! A cell's count and share are one line of the copy file, not a string built
//! here: `cell.line: {count:0}   {share:.3}` is where the two spaces between
//! them live. The same is true of every reading - the worked subtraction, `D`,
//! `r^2`, the ceiling, the arithmetic at the foot - so a digit that changes
//! changes in the file, and the scene is left with the numbers.
//!
//! The stage a tick is in is not a counter: the note beside the ceiling is four
//! sentences (how many cells are empty, and whether this table is at the top),
//! and the ending has its own line for each of the two cases. Naming the case
//! puts the choice in the file; `stage.phase` folds the thirteen back into four.

use bevy::prelude::*;
use helixplay_core::ld::{self, HAPLOTYPES, Stage};
use helixsvg::{Record, Var, Vars};

use crate::copy;
use crate::ink;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Story};

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Ld,
    name: Phrase::asset(DIR, "name"),
    subtitle: Phrase::asset(DIR, "subtitle"),
    tagline: Phrase::asset(DIR, "tagline"),
    template: PAGE,
    category: Category::Population,
    aliases: &[
        "ld",
        "linkage-disequilibrium",
        "disequilibrium",
        "haplotype",
    ],
    // Empty: the paragraphs are `handout.1`.. in the copy file, and
    // `Scene::handout` reads them from there.
    handout: &[],
};

/// This screen's copy and figure directory, `assets/scenes/ld/`.
const DIR: &str = "ld";

/// The table, the subtraction it feeds, the ratio and the curve that ratio is
/// plotted on: one chain read left to right, not a table with a panel beside
/// it. One column, and the three lines under it are the template's own - a
/// `Figure` keeps no room for them, and this screen has all three.
const PAGE: Template = Template::FigureCaption;

/// Pieces the curve is drawn in. The ceiling is smooth, so a segment every
/// percent of the axis is well under a pixel at the plot's width.
const SEGMENTS: usize = 120;

/// Marks the drawing on this screen.
pub struct Ld;

/// The open specimen and its run.
pub type State = Story<Ld>;

impl Model for Ld {
    type Trace = ld::Trace;
    type Example = &'static ld::Example;
    type Plan = Frame;

    const SCENE: Scene = Scene::Ld;
    const TEMPLATE: Template = PAGE;
    /// The whole screen is `assets/scenes/ld/figure.hxs`, so nothing is painted
    /// here.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Ld));
    /// The words are files too: the script, the readings, the statistics panel's
    /// four rows, the specimens' own questions.
    const ASSETS: Option<&'static str> = Some(DIR);

    fn trace(example: &'static Self::Example) -> ld::Trace {
        ld::trace(example)
    }

    /// The figure places its own columns; the page is all this screen asks the
    /// window for.
    fn plan(frame: &Frame, _example: &Self::Example, _trace: &ld::Trace) -> Frame {
        *frame
    }

    fn timeline_len(trace: &ld::Trace) -> usize {
        trace.timeline_len()
    }

    const SPEED: f32 = 2.0;

    /// Which case `tick` fell into, as the script's own `say.<stage>` key.
    ///
    /// The ceiling's note is not one sentence: it counts the empty cells (none,
    /// one, many) and says something else entirely when the table is below its
    /// ceiling. The ending repeats that count, because the note is still on
    /// screen at the end. Naming the case puts the choice in the file.
    fn stage(trace: &ld::Trace, tick: usize) -> Option<&'static str> {
        Some(match trace.stage(tick) {
            Stage::Ask => "ask",
            Stage::Table => "table",
            Stage::Edges => "edges",
            Stage::Residual => "residual",
            Stage::Ratio => "ratio",
            Stage::Ceiling => ceiling_stage(trace.example, false),
            Stage::Report => ceiling_stage(trace.example, true),
        })
    }

    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        fill(story, tick, lang, vars);
    }
}

/// The stage name the ceiling's act takes: four cases, because the note counts
/// the empty cells and says something else when this table is below its top.
///
/// The ending repeats the count - the note is still on screen then - so the two
/// acts share one function rather than one copying the other's match.
fn ceiling_stage(example: &ld::Example, report: bool) -> &'static str {
    if !example.at_ceiling() {
        return if report {
            "report.below"
        } else {
            "ceiling.below"
        };
    }
    match (report, empty_cells(example)) {
        (false, 0) => "ceiling.empty.none",
        (false, 1) => "ceiling.empty.one",
        (false, _) => "ceiling.empty.many",
        (true, 0) => "report.at.none",
        (true, 1) => "report.at.one",
        (true, _) => "report.at.many",
    }
}

/// How many cells this table leaves empty.
fn empty_cells(example: &ld::Example) -> usize {
    example.counts.iter().filter(|count| **count == 0).count()
}

/// `p_A q_A p_B q_B`, the denominator both `r^2` and its ceiling divide by.
fn product(example: &ld::Example) -> f64 {
    let (first, second) = (example.first(), example.second());
    first * (1.0 - first) * second * (1.0 - second)
}

/// The extreme `D` this table's frequencies permit, signed like the residual.
fn bound(example: &ld::Example) -> f64 {
    let (first, second) = (example.first(), example.second());
    let above = (first * (1.0 - second)).min((1.0 - first) * second);
    let below = (first * second).min((1.0 - first) * (1.0 - second));
    if example.residual() < 0.0 {
        -below
    } else {
        above
    }
}

/// Every value this screen spells, in one bag.
///
/// Read by the sentences the shell says and by the figure, which is compiled
/// against this same bag: a `{ratio:.3}` in a line and the dot on the curve are
/// one number under two spellings. What the drawing gets is its *data* - one
/// record per cell, the hundred and twenty curve segments, where the dot and the
/// tick sit - and no coordinate: where they sit is the figure's.
fn fill(story: &Story<Ld>, tick: usize, lang: Lang, vars: &mut Vars) {
    let example = story.example();
    let trace = &story.trace;
    let shown = |holds: bool| if holds { 1.0 } else { 0.0 };

    // The four shares, by cell, and the two edges: the sentences name them one at
    // a time (`AB {both}，Ab {firstOnly}…`), so no list is joined here.
    scene_figure::num(vars, "both", example.frequency(ld::BOTH));
    scene_figure::num(vars, "firstOnly", example.frequency(ld::FIRST_ONLY));
    scene_figure::num(vars, "secondOnly", example.frequency(ld::SECOND_ONLY));
    scene_figure::num(vars, "neither", example.frequency(ld::NEITHER));
    scene_figure::num(vars, "first", example.first());
    scene_figure::num(vars, "second", example.second());

    // The readings. `ratio` and `ceiling` are the numbers the drawing needs for
    // the dot and the tick; `*_text` are the same two as the column prints them,
    // blank until the act that computes them.
    scene_figure::num(vars, "expected", example.expected());
    scene_figure::num(vars, "residual", example.residual());
    scene_figure::num(vars, "ratio", example.r2().unwrap_or(0.0));
    scene_figure::num(vars, "ceiling", example.ceiling().unwrap_or(1.0));
    scene_figure::num(vars, "bound", bound(example));
    scene_figure::num(vars, "empty", empty_cells(example) as f64);
    scene_figure::num(vars, "square", example.residual() * example.residual());
    scene_figure::num(vars, "product", product(example));

    // The specimen's own question: a line of the copy file keyed by its id.
    let question = copy::say_case(DIR, "question", example.id, lang, vars);
    scene_figure::text(vars, "question", &question);

    // The labels that never move. The two with spaces in them are shipped as
    // lines rather than as `$copy:` words: the figure splits a word on spaces.
    for key in ["table_note", "formula", "formula_head", "point_note"] {
        let line = copy::say(DIR, key, lang, vars);
        scene_figure::text(vars, key, &line);
    }

    // The letters over the columns and beside the rows.
    vars.insert(
        "columns".to_owned(),
        Var::Texts(vec!["B".to_owned(), "b".to_owned()]),
    );
    vars.insert(
        "rows".to_owned(),
        Var::Texts(vec!["A".to_owned(), "a".to_owned()]),
    );

    // One record per cell: where it sits and the line it prints. The line is the
    // copy file's - two spaces between the count and the share - and it is blank
    // before the table is read, which is zero wide, so the cell keeps its centre.
    let mut cells = Vec::with_capacity(HAPLOTYPES);
    for cell in 0..HAPLOTYPES {
        scene_figure::num(vars, "count", f64::from(example.counts[cell]));
        scene_figure::num(vars, "share", example.frequency(cell));
        let line = if trace.cells_shown(tick) {
            copy::say(DIR, "cell.line", lang, vars)
        } else {
            String::new()
        };
        cells.push(record([
            ("col", Var::Num((cell % 2) as f64)),
            ("row", Var::Num((cell / 2) as f64)),
            ("line", Var::Text(line)),
        ]));
    }
    vars.insert("cells".to_owned(), Var::Records(cells));

    // The two edges, and the subtraction: `= 0.500 - 0.250`, then `D = +0.250`.
    scene_figure::num(vars, "value", example.first());
    scene_figure::text(
        vars,
        "edge_a",
        &if trace.edges_shown(tick) {
            copy::say(DIR, "edge_a.line", lang, vars)
        } else {
            String::new()
        },
    );
    scene_figure::num(vars, "value", example.second());
    scene_figure::text(
        vars,
        "edge_b",
        &if trace.edges_shown(tick) {
            copy::say(DIR, "edge_b.line", lang, vars)
        } else {
            String::new()
        },
    );
    let worked = if trace.residual_shown(tick) {
        copy::say(DIR, "worked.line", lang, vars)
    } else {
        String::new()
    };
    scene_figure::text(vars, "worked", &worked);
    let residual = if trace.residual_shown(tick) {
        copy::say(DIR, "residual.line", lang, vars)
    } else {
        String::new()
    };
    scene_figure::text(vars, "residual_text", &residual);

    // The two readings on the right. The ceiling is warm when this table has run
    // out of room, secondary otherwise.
    let ratio = if trace.ratio_shown(tick) {
        copy::say(DIR, "ratio.value", lang, vars)
    } else {
        String::new()
    };
    scene_figure::text(vars, "ratio_text", &ratio);
    let ceiling = if trace.ceiling_shown(tick) {
        copy::say(DIR, "ceiling.value", lang, vars)
    } else {
        String::new()
    };
    scene_figure::text(vars, "ceiling_text", &ceiling);
    let ceiling_ink = if trace.ceiling_shown(tick) && example.at_ceiling() {
        crate::theme::WARM
    } else {
        crate::theme::TEXT_SECONDARY
    };
    vars.insert("ceiling_ink".to_owned(), Var::Word(ink::hex(ceiling_ink)));

    // The curve: a hundred and twenty segments, each with its two ends in `p_B`
    // and `r^2`. A segment with an end the ceiling leaves undefined is dropped -
    // a fixed locus has no curve, and no cell would have been negative anyway.
    let first = example.first();
    let mut curve = Vec::with_capacity(SEGMENTS);
    for step in 0..SEGMENTS {
        let from = step as f64 / SEGMENTS as f64;
        let to = (step + 1) as f64 / SEGMENTS as f64;
        let (Some(fa), Some(fb)) = (ld::ceiling(first, from), ld::ceiling(first, to))
        else {
            continue;
        };
        curve.push(record([
            ("from", Var::Num(from)),
            ("to", Var::Num(to)),
            ("fa", Var::Num(fa)),
            ("fb", Var::Num(fb)),
        ]));
    }
    vars.insert("curve".to_owned(), Var::Records(curve));

    // The curve is the ceiling's own product, so it stays a faint backdrop until
    // the act that explains it (LESSONS §52). Two inks, one statement.
    let curve_ink = if trace.ceiling_shown(tick) {
        crate::theme::ACCENT.with_alpha(0.55)
    } else {
        crate::theme::ACCENT.with_alpha(0.16)
    };
    vars.insert("curve_ink".to_owned(), Var::Word(ink::hex(curve_ink)));

    // The dot and the tick that says what it was measured against. Both are on
    // the same column - this table's `p_B` - and only appear once the number
    // behind them exists.
    vars.insert(
        "dot_has".to_owned(),
        Var::Num(shown(trace.ratio_shown(tick))),
    );
    vars.insert(
        "ceiling_has".to_owned(),
        Var::Num(shown(trace.ceiling_shown(tick))),
    );

    // The three footer lines. A tick may have none of them: the arithmetic is
    // blank until the ratio exists, the note until the ceiling does, the closing
    // only on the last tick. A missing slot is a blank line rather than a panic.
    scene_figure::text(vars, "strip", &part(story, tick, "strip", lang, vars));
    scene_figure::text(vars, "note", &part(story, tick, "note", lang, vars));
    scene_figure::text(vars, "closing", &part(story, tick, "closing", lang, vars));
}

/// One named part of this tick's line, or the empty string when the tick's slot
/// leaves it out.
fn part(story: &Story<Ld>, tick: usize, name: &str, lang: Lang, vars: &Vars) -> String {
    let Some(stage) = Ld::stage(&story.trace, tick) else {
        return String::new();
    };
    copy::fields(DIR, &format!("say.{stage}"))
        .into_iter()
        .find(|(slot, _)| *slot == name)
        .map(|(_, key)| copy::say(DIR, key, lang, vars))
        .unwrap_or_default()
}

/// One record: a row of values that belong to the same thing.
fn record<const N: usize>(pairs: [(&str, Var); N]) -> Record {
    pairs
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use helixplay_core::ld::EXAMPLES;

    use crate::cli::Options;
    use crate::scene::Driver;
    use crate::scene_reel::Still;

    fn state(index: usize) -> State {
        let mut state = State::new(&Options::default());
        state.index = index;
        state.rebuild();
        state
    }

    /// One tick's numbers, without the page, the panels or the words: what `ld`
    /// itself puts in the bag.
    fn bag(state: &State, tick: usize, lang: Lang) -> Vars {
        let mut vars = Vars::new();
        Ld::facts(state, tick, lang, &mut vars);
        vars
    }

    /// A line the bag holds, as the figure would print it.
    fn text(vars: &Vars, name: &str) -> String {
        match vars.get(name) {
            Some(Var::Text(text)) | Some(Var::Word(text)) => text.clone(),
            other => panic!("`{name}` is {other:?}, not a line"),
        }
    }

    /// The four cells' lines, in reading order.
    fn cell_lines(vars: &Vars) -> Vec<String> {
        match vars.get("cells") {
            Some(Var::Records(rows)) => rows
                .iter()
                .map(|row| match row.get("line") {
                    Some(Var::Text(text)) => text.clone(),
                    other => panic!("a cell's line is {other:?}"),
                })
                .collect(),
            other => panic!("`cells` is {other:?}, not records"),
        }
    }

    #[test]
    fn the_cells_wait_for_the_table() {
        let state = state(0);
        assert!(
            cell_lines(&bag(&state, 0, Lang::Zh))
                .iter()
                .all(|line| line.is_empty())
        );
        let rows = cell_lines(&bag(&state, 1, Lang::Zh));
        assert_eq!(rows[0], "50   0.500");
        assert_eq!(rows[2], "0   0.000");
    }

    #[test]
    fn the_edges_wait_for_their_own_act() {
        let state = state(2);
        assert_eq!(text(&bag(&state, 1, Lang::Zh), "edge_a"), "");
        assert_eq!(text(&bag(&state, 2, Lang::Zh), "edge_a"), "p_A 0.600");
        assert_eq!(text(&bag(&state, 2, Lang::Zh), "edge_b"), "p_B 0.300");
    }

    #[test]
    fn the_residual_waits_for_the_subtraction() {
        let state = state(2);
        assert_eq!(text(&bag(&state, 2, Lang::Zh), "worked"), "");
        assert_eq!(text(&bag(&state, 2, Lang::Zh), "residual_text"), "");
        assert_eq!(text(&bag(&state, 3, Lang::Zh), "worked"), "= 0.000 - 0.180");
        assert_eq!(
            text(&bag(&state, 3, Lang::Zh), "residual_text"),
            "D = -0.180"
        );
    }

    #[test]
    fn the_ratio_waits_for_the_division() {
        let state = state(2);
        assert_eq!(text(&bag(&state, 3, Lang::Zh), "ratio_text"), "");
        assert_eq!(text(&bag(&state, 4, Lang::Zh), "ratio_text"), "0.643");
    }

    /// §51/§52: nothing computed later may be on screen earlier.
    #[test]
    fn no_share_is_shown_before_its_act() {
        for index in 0..EXAMPLES.len() {
            let state = state(index);
            for tick in 0..state.trace.timeline_len() {
                let vars = bag(&state, tick, Lang::Zh);
                if !state.trace.ratio_shown(tick) {
                    assert_eq!(
                        text(&vars, "ratio_text"),
                        "",
                        "example {index} tick {tick}"
                    );
                    assert_eq!(text(&vars, "strip"), "", "example {index} tick {tick}");
                }
                if !state.trace.ceiling_shown(tick) {
                    assert_eq!(
                        text(&vars, "ceiling_text"),
                        "",
                        "example {index} tick {tick}"
                    );
                    assert_eq!(text(&vars, "note"), "", "example {index} tick {tick}");
                }
            }
        }
    }

    #[test]
    fn the_third_table_says_it_is_full_not_average() {
        let state = state(2);
        let note = text(&bag(&state, 5, Lang::Zh), "note");
        assert!(note.contains("满格"), "{note}");
        let last = state.trace.timeline_len() - 1;
        let report = state.narration(last, Lang::Zh);
        assert!(report.contains("满格"), "{report}");
    }

    /// The empty-cell count is part of the claim, so it has to match the table.
    #[test]
    fn the_note_counts_the_empty_cells_it_has() {
        let block = text(&bag(&state(0), 5, Lang::Zh), "note");
        assert!(block.contains("2 格是空的"), "{block}");
        let capped = text(&bag(&state(2), 5, Lang::Zh), "note");
        assert!(capped.contains("AB 一格是空的"), "{capped}");
        for example in EXAMPLES {
            if example.at_ceiling() {
                assert!(
                    empty_cells(example) > 0,
                    "{} is at its ceiling with no empty cell",
                    example.id
                );
            }
        }
    }

    #[test]
    fn the_block_lands_on_the_ceiling_too() {
        let state = state(0);
        assert_eq!(text(&bag(&state, 4, Lang::Zh), "ratio_text"), "1.000");
        assert_eq!(text(&bag(&state, 5, Lang::Zh), "ceiling_text"), "1.000");
        assert!(state.example().at_ceiling());
    }

    #[test]
    fn the_independent_table_is_not_at_its_ceiling() {
        let state = state(1);
        assert_eq!(text(&bag(&state, 4, Lang::Zh), "ratio_text"), "0.000");
        assert_eq!(text(&bag(&state, 5, Lang::Zh), "ceiling_text"), "1.000");
        assert!(!state.example().at_ceiling());
    }

    #[test]
    fn the_arithmetic_line_reproduces_the_ratio() {
        for index in 0..EXAMPLES.len() {
            let state = state(index);
            let vars = bag(&state, 4, Lang::Zh);
            let line = text(&vars, "strip");
            assert!(
                line.ends_with(&text(&vars, "ratio_text")),
                "example {index}: {line}"
            );
        }
    }

    #[test]
    fn every_line_is_empty_until_its_stage() {
        let state = state(0);
        assert_eq!(text(&bag(&state, 0, Lang::Zh), "note"), "");
        assert_eq!(text(&bag(&state, 0, Lang::Zh), "closing"), "");
        let last = state.trace.timeline_len() - 1;
        assert_eq!(text(&bag(&state, last - 1, Lang::Zh), "closing"), "");
        assert!(!text(&bag(&state, last, Lang::Zh), "closing").is_empty());
    }

    /// Every tick says something and has four rows in the panel. The ending's
    /// `-` rows are a value of the panel, not a missing line.
    #[test]
    fn every_tick_has_a_narration_and_a_panel_row() {
        for (index, example) in EXAMPLES.iter().enumerate() {
            let state = state(index);
            for tick in 0..state.trace.timeline_len() {
                for lang in [Lang::Zh, Lang::En] {
                    assert!(
                        !state.narration(tick, lang).trim().is_empty(),
                        "{}: narration {tick} in {lang:?}",
                        example.id
                    );
                    let rows = state.stats(tick, lang);
                    assert_eq!(rows.len(), 4, "{}: panel {tick}", example.id);
                    assert!(
                        rows.iter().all(|row| !row.trim().is_empty()),
                        "{}: panel {tick} has a blank row",
                        example.id
                    );
                }
            }
        }
    }

    /// The dot is the table's own `r^2` at its own `p_B`, so it has to sit on the
    /// curve and inside the plot - never above the ceiling it was measured
    /// against.
    #[test]
    fn the_dot_sits_on_the_curve_it_belongs_to() {
        for example in EXAMPLES {
            let second = example.second();
            let ratio = example.r2().expect("ratio");
            let ceiling = example.ceiling().expect("ceiling");
            assert!((0.0..=1.0).contains(&second), "{}", example.id);
            assert!(ratio <= ceiling + 1e-9, "{} sits above its top", example.id);
            assert!((0.0..=1.0).contains(&ceiling), "{}", example.id);
        }
    }

    /// A still of the last tick is the whole screen: the cells, both readings,
    /// the curve in a hundred and twenty pieces and the three footer lines.
    #[test]
    fn the_picture_is_one_file() {
        let state = state(2);
        let last = state.trace.timeline_len() - 1;
        let still = Still::of(scene_figure::compile(
            DIR,
            &Ld::vars(&state, last, Lang::Zh),
        ));
        assert!(still.labels.len() > 20, "{}", still.labels.len());
        // The hundred and twenty segments, plus the axis, the column and the
        // tick: a screen that drew its curve as one line would have four.
        let segments = still
            .items
            .iter()
            .filter(|item| matches!(item, helixsvg::Item::Line { .. }))
            .count();
        assert!(segments > 120, "{segments}");
    }

    /// A footer line may not run off the page. The note is the longest sentence
    /// on screen, and the page's right edge is what it has to clear.
    #[test]
    fn the_longest_line_stays_inside_the_page() {
        let page_right = 770.0;
        for (index, example) in EXAMPLES.iter().enumerate() {
            let state = state(index);
            let last = state.trace.timeline_len() - 1;
            for lang in [Lang::Zh, Lang::En] {
                let still =
                    Still::of(scene_figure::compile(DIR, &Ld::vars(&state, last, lang)));
                for label in &still.labels {
                    let width =
                        crate::textgfx::width(&label.text, label.face, label.size);
                    let right = match label.anchor {
                        helixsvg::Anchor::West => label.at.x + width,
                        helixsvg::Anchor::Center => label.at.x + width * 0.5,
                        helixsvg::Anchor::East => label.at.x,
                    };
                    assert!(
                        right <= page_right,
                        "{} ({lang:?}): `{}` ends at {right:.1}",
                        example.id,
                        label.text
                    );
                }
            }
        }
    }

    /// The stage names carry the case, and every one of them is a row the file
    /// writes: a name with no `say.` line would panic at the second tick.
    #[test]
    fn every_stage_name_is_a_row_of_the_script() {
        for index in 0..EXAMPLES.len() {
            let state = state(index);
            for tick in 0..state.trace.timeline_len() {
                let stage = Ld::stage(&state.trace, tick).expect("a stage");
                copy::fields(DIR, &format!("say.{stage}"));
                assert!(matches!(Ld::phase(&state.trace, tick), _));
            }
        }
        assert_eq!(Ld::stage(&state(2).trace, 5), Some("ceiling.empty.one"));
        assert_eq!(Ld::stage(&state(1).trace, 5), Some("ceiling.below"));
        assert_eq!(Ld::stage(&state(2).trace, 6), Some("report.at.one"));
    }
}
