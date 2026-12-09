//! Scoring-based sequence alignment: the table read as a score.
//!
//! Same grid as the edit-distance scene, with a match earning and a mismatch
//! or gap paying. The recurrence is the parameter the reader can flip: global
//! Needleman-Wunsch, or local Smith-Waterman, which may restart from zero
//! anywhere and whose answer is the best cell anywhere in the table. The bar's
//! second button walks the price lists: per column, a steep opening, then a
//! cheaper one, which is where two short gaps start to beat one long gap again.
//!
//! The picture is `edit`'s and the grid's numbers are [`crate::scene_grid`]'s.
//! What is here is what the two readings add: the panel's five rows (which
//! reading, the score, identity, the three kinds, the runs), the two openings,
//! and — under affine prices — which of the M/X/Y tables won a cell.
//!
//! Two knobs, and neither is part of the specimen: the mode and the price list
//! outlive `E`, which is what [`Model::retrace`] is for.

use helixlang::Vars;
use helixplay_core::align::{
    AlignMode, AlignTrace, EXAMPLES, GapCost, PairExample, StepFrom,
};
use helixplay_core::score::Scoring;

use crate::cli::Options;
use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::edit::DIR as FIGURE;
use crate::scene::{Category, Knob, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_grid;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// This screen's copy directory, `assets/scenes/align/`.
const DIR: &str = "align";

/// A full-width grid with a footer band under it.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Align, Category::Pairwise, PAGE);

/// Bar knob: how much of the two ends the alignment has to use.
const MODE_LABEL: Phrase = Phrase::asset(DIR, "knob.mode");
/// Bar knob: what one gap costs.
const GAPS_LABEL: Phrase = Phrase::asset(DIR, "knob.gaps");

/// What this screen offers and how it says it.
pub struct Align;

/// The open specimen and its run.
pub type State = Story<Align>;

impl Model for Align {
    type Trace = AlignTrace;
    type Example = PairExample;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Align;
    /// `edit`'s drawing: the same grid, read as a score instead of a count.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((FIGURE, ViewMarker::Table));

    /// Its own words, though: two readings' worth of sentences and a five-row
    /// panel, in `assets/scenes/align/copy.*.txt`.
    const ASSETS: Option<&'static str> = Some(DIR);

    /// A label is indexed by position, so the list may not change length.
    const POOL: Pool = Pool::Same;

    /// Same grid as `edit`, same tempo: the reader is watching the recurrence
    /// sweep the table, not reading one cell.
    const SPEED: f32 = 2.0;

    /// The alignment screen has five specimens of its own, so the list is this
    /// screen's rather than the type's.
    fn examples() -> &'static [Self::Example] {
        EXAMPLES
    }

    /// The line under the title, from this screen's file.
    ///
    /// `PairExample` is three screens' specimen, and its own `Specimen` impl
    /// reads `edit`'s file — the one that moved first. A screen whose words are
    /// its own reads its own `example.<id>` keys instead.
    fn name(example: &Self::Example, lang: Lang) -> &'static str {
        copy::case(DIR, "example", Self::id(example), lang)
    }

    // The opening reading: global, per column, unit scores — the screen the
    // handout argues from. `--mode` and the bar's first button move it.
    runs!(
        |example| example.trace_with(
            AlignMode::Global,
            Scoring::default(),
            GapCost::Linear
        ),
        |trace| trace.timeline_len()
    );

    /// The mode and the price list are readings, not samples: a reader who chose
    /// "local" keeps reading locally when `E` brings the next pair up.
    fn retrace(example: &'static Self::Example, previous: &Self::Trace) -> Self::Trace {
        example.trace_with(previous.mode, previous.scoring, previous.gaps)
    }

    /// `--mode` names the recurrence to open with. It runs before the command
    /// line's `--example`, and [`Model::retrace`] carries it across that.
    fn open(story: &mut Story<Self>, options: &Options) {
        let mode = mode_of(options.mode.as_deref());
        let scoring = story.trace.scoring;
        let gaps = story.trace.gaps;
        let example = story.example();
        story.trace = example.trace_with(mode, scoring, gaps);
    }

    /// Which sentence this tick says.
    ///
    /// Three things pick it, and the copy file is the only place that says what
    /// each one means: the phase (a cell being filled, a cell being walked back,
    /// the closing line), the price list (per column names the three candidates,
    /// affine names the table that won), and — for the panel — whether the table
    /// is full yet. The first traceback tick is its own case because the panel's
    /// second row still reads "best so far" until one cell of the path is drawn.
    fn stage(trace: &AlignTrace, tick: usize) -> Option<&'static str> {
        let fill = trace.fill_steps();
        let last = trace.timeline_len().saturating_sub(1);
        let affine = trace.gaps.is_affine();

        if tick == 0 {
            return Some(if affine { "ask.affine" } else { "ask" });
        }
        if tick >= last {
            let empty = trace.columns.is_empty();
            return Some(match (affine, empty) {
                (false, false) => "done",
                (false, true) => "done.empty",
                (true, false) => "done.affine",
                (true, true) => "done.affine.empty",
            });
        }
        if tick < fill {
            // A border cell computes nothing, and which field says so depends on
            // the price list: per column writes the three candidates, affine
            // writes the three tables. Under affine every step's `candidates` is
            // empty, so asking the wrong field would make the whole table read
            // as border.
            let border = trace.steps.get(tick).is_none_or(|step| {
                if affine {
                    step.affine.is_none()
                } else {
                    step.candidates.is_none()
                }
            });
            return Some(match (affine, border) {
                (false, true) => "fill.border",
                (false, false) => "fill.cell",
                (true, true) => "fill.border.affine",
                (true, false) => "fill.cell.affine",
            });
        }
        // Walking the path back. The first such tick is the one the panel has
        // not switched yet; under affine prices every step is one stage because
        // which table won is a word the bag carries, not a sentence shape.
        let first = tick == fill;
        if affine {
            return Some(if first {
                "back.first.affine"
            } else {
                "back.affine"
            });
        }
        let from = trace
            .path
            .get(tick - fill)
            .map(|&(row, col)| trace.from_of(row, col));
        Some(match (first, from) {
            (true, Some(StepFrom::Border)) => "back.first.border",
            (true, Some(StepFrom::Zero)) => "back.first.zero",
            (true, _) => "back.first.walk",
            (false, Some(StepFrom::Border)) => "back.border",
            (false, Some(StepFrom::Zero)) => "back.zero",
            (false, _) => "back.walk",
        })
    }

    /// The panel's numbers, on top of the grid's, plus the two words the affine
    /// sentences quote.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        scene_grid::facts(trace, tick, lang, DIR, vars);

        let fill = trace.fill_steps();
        scene_figure::text(
            vars,
            "mode",
            copy::case(DIR, "mode", mode_key(trace.mode), lang),
        );
        scene_grid::word(vars, DIR, lang, "score_word", "score");

        // The second row: the best score so far while the table fills, then the
        // score of the alignment that was found.
        let best = if tick < fill {
            trace.running_best(tick)
        } else {
            trace.best_score
        };
        scene_figure::num(vars, "best", f64::from(best));
        scene_figure::num(vars, "score", f64::from(trace.best_score));
        scene_figure::num(vars, "identity", f64::from(trace.stats.identity()) * 100.0);
        scene_figure::num(vars, "columns", trace.stats.columns as f64);
        scene_figure::num(vars, "matches", trace.stats.matches as f64);
        scene_figure::num(vars, "mismatches", trace.stats.mismatches as f64);
        scene_figure::num(vars, "gaps", trace.stats.gaps as f64);
        scene_figure::num(vars, "runs", trace.stats.gap_runs as f64);
        if let GapCost::Affine { open, extend } = trace.gaps {
            scene_figure::num(vars, "open", f64::from(-open));
            scene_figure::num(vars, "extend", f64::from(-extend));
        }

        // Under affine prices the sentences quote the table that won and whether
        // the cell opened a run — two sentences chosen by the run, written in the
        // file. Nothing else on this screen needs them.
        if !trace.gaps.is_affine() {
            return;
        }
        if tick < fill {
            let step = trace.steps.get(tick);
            if let Some(numbers) = step.and_then(|step| step.affine) {
                scene_figure::num(vars, "m", f64::from(numbers.m));
                scene_figure::num(vars, "x", f64::from(numbers.x));
                scene_figure::num(vars, "y", f64::from(numbers.y));
                if let Some(step) = step {
                    scene_figure::text(
                        vars,
                        "pick",
                        copy::case(DIR, "pick", picked(step.from, numbers.opened), lang),
                    );
                }
            }
        } else if let Some(&(row, col)) = trace.revealed_path(tick).last() {
            let step = &trace.steps[trace.step_of(row, col)];
            let phrase = match step.affine {
                // A border cell is a gap all the way in: it names the border
                // rather than a table, the same word the fill line uses.
                None => copy::case(DIR, "word", "border", lang),
                Some(numbers) => {
                    copy::case(DIR, "phrase", picked(step.from, numbers.opened), lang)
                }
            };
            scene_figure::text(vars, "phrase", phrase);
        }
    }

    /// The two buttons: the recurrence, and the price list.
    fn knobs(story: &Story<Self>, lang: Lang) -> Vec<Knob> {
        let trace = &story.trace;
        let mode = copy::case(DIR, "mode", mode_key(trace.mode), lang);
        let gaps = match trace.gaps {
            GapCost::Linear => copy::case(DIR, "knob.gaps", "linear", lang).to_owned(),
            GapCost::Affine { open, extend } => {
                let mut one = Vars::new();
                scene_figure::num(&mut one, "open", f64::from(-open));
                scene_figure::num(&mut one, "extend", f64::from(-extend));
                copy::say(DIR, "knob.gaps.affine", lang, &one)
            }
        };
        vec![Knob::new(MODE_LABEL, mode), Knob::new(GAPS_LABEL, gaps)]
    }

    /// Loosen the requirement one step at a time — global, then prefix (the ends
    /// may go unused), then local (the starts may go unused too) — or walk the
    /// three price lists.
    fn turn(story: &mut Story<Self>, index: usize) {
        let mode = story.trace.mode;
        let gaps = story.trace.gaps;
        let scoring = story.trace.scoring;
        let (mode, gaps) = match index {
            0 => (looser(mode), gaps),
            1 => (mode, gaps.next()),
            _ => return,
        };
        let example = story.example();
        story.trace = example.trace_with(mode, scoring, gaps);
    }
}

/// The recurrence the command line asked for; global when it asked nothing this
/// screen answers to.
fn mode_of(value: Option<&str>) -> AlignMode {
    match value.map(str::to_ascii_lowercase).as_deref() {
        Some("local") | Some("sw") => AlignMode::Local,
        Some("prefix") | Some("semi") | Some("glocal") => AlignMode::Prefix,
        _ => AlignMode::Global,
    }
}

/// One step looser: the ends may go unused, then the starts too.
fn looser(mode: AlignMode) -> AlignMode {
    match mode {
        AlignMode::Global => AlignMode::Prefix,
        AlignMode::Prefix => AlignMode::Local,
        AlignMode::Local => AlignMode::Global,
    }
}

/// The copy file's word for a recurrence.
fn mode_key(mode: AlignMode) -> &'static str {
    match mode {
        AlignMode::Global => "global",
        AlignMode::Prefix => "prefix",
        AlignMode::Local => "local",
    }
}

/// Which table won a cell, as the copy file's case name.
///
/// A cell being filled and a cell being walked back ask the same five cases:
/// the three tables, and for the two gap tables whether this column opened the
/// run or merely lengthened it. The two sentences differ only in what they say
/// about that (`取 X，空位从这里开` against `← 上（这一段空位的第一格，付开启）`),
/// so the choice is one function and the wording is the file's.
fn picked(from: StepFrom, opened: bool) -> &'static str {
    match (from, opened) {
        (StepFrom::Up, true) => "x.open",
        (StepFrom::Up, false) => "x.extend",
        (StepFrom::Left, true) => "y.open",
        (StepFrom::Left, false) => "y.extend",
        _ => "m",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::figure_check::number_of;
    use crate::scene::Driver;

    /// The shell's claims: every tick lands in a stage the file has a line for,
    /// and the drawing compiles.
    #[test]
    fn the_shell_holds() {
        crate::figure_check::audit::<Align>();
    }

    fn state() -> State {
        State::new(&Options::default())
    }

    /// Four rows: which reading, the score, identity, and what it counted. The
    /// identity is a dash until the path has been walked, and the last row
    /// counts the three kinds apart only then.
    #[test]
    fn the_panel_starts_neutral_and_ends_complete() {
        let state = state();
        let first = state.stats(0, Lang::Zh);
        assert_eq!(first.len(), 4);
        assert_eq!(first[0], "全局比对");
        assert!(first[2].contains('—'), "{first:?}");
        let vars = Align::vars(&state, 0, Lang::Zh);
        assert_eq!(
            number_of(&vars, "best"),
            f64::from(state.trace.running_best(0))
        );
        let last = state.timeline_len() - 1;
        let rows = state.stats(last, Lang::Zh);
        assert_eq!(rows.len(), 4);
        assert!(rows[2].contains('%'), "{rows:?}");
        assert!(rows[3].contains('·'), "{rows:?}");
    }

    /// The second row says "best so far" while the table fills and "score" once
    /// the path starts; that is one tick's difference, so it is a stage of its
    /// own rather than a row that changes mid-sentence.
    #[test]
    fn the_first_traceback_tick_still_reads_best_so_far() {
        let state = state();
        let fill = state.trace.fill_steps();
        assert!(
            Align::stage(&state.trace, fill)
                .unwrap()
                .starts_with("back.first.")
        );
        assert!(
            Align::stage(&state.trace, fill + 1)
                .unwrap()
                .starts_with("back.")
        );
        assert!(
            !Align::stage(&state.trace, fill + 1)
                .unwrap()
                .contains("first")
        );
        assert!(state.stats(fill, Lang::Zh)[2].contains('—'));
        assert!(state.stats(fill + 1, Lang::Zh)[2].contains('%'));
    }

    /// The line names the cell by its two indices and the score under it.
    #[test]
    fn the_narration_reads_the_cell_as_a_score() {
        let state = state();
        let line = state.narration(2, Lang::Zh);
        assert!(line.contains("D[0][2]"), "{line}");
        assert!(line.contains("得分 -2"), "{line}");
    }

    #[test]
    fn the_mode_button_walks_from_global_to_local() {
        let mut state = state();
        state.turn(0);
        assert!(state.stats(0, Lang::Zh)[0].contains("前缀"));
        state.turn(0);
        assert!(state.stats(0, Lang::Zh)[0].contains("局部"));
        state.turn(0);
        assert!(state.stats(0, Lang::Zh)[0].contains("全局"));
    }

    #[test]
    fn the_gap_button_walks_the_three_price_lists() {
        let mut state = state();
        let last = state.timeline_len() - 1;
        let linear = state.stats(last, Lang::Zh);
        assert_eq!(linear.len(), 4);
        assert!(!linear[0].contains("仿射"));
        state.turn(1);
        let steep = state.stats(last, Lang::Zh);
        assert!(steep[0].contains("仿射"), "{steep:?}");
        assert_eq!(steep.len(), 5);
        assert!(steep[4].contains('段'), "{steep:?}");
        assert!(steep[4].contains("开 3 续 1"), "{steep:?}");
        state.turn(1);
        let cheap = state.stats(last, Lang::Zh);
        assert!(cheap[0].contains("仿射"), "{cheap:?}");
        assert!(cheap[4].contains("开 2 续 1"), "{cheap:?}");
        state.turn(1);
        assert!(!state.stats(0, Lang::Zh)[0].contains("仿射"));
    }

    #[test]
    fn the_affine_narration_names_the_three_tables() {
        let mut state = state();
        state.turn(1);
        // Step 9 is the first interior cell of the default example: the border
        // steps carry no table values.
        let line = state.narration(9, Lang::Zh);
        assert!(line.contains("M="), "{line}");
        assert!(line.contains("X="), "{line}");
        assert!(line.contains("Y="), "{line}");
    }

    /// The merge is the price's doing, not the pair's: `dna-indel` has two
    /// deletions, which one steep opening pays for as one run.
    #[test]
    fn the_affine_example_merges_the_two_deletions_then_splits_them_again() {
        let mut state = State::at(2);
        assert_eq!(Align::id(state.example()), "dna-indel");
        assert_eq!(state.trace.stats.gap_runs, 2);
        state.turn(1);
        let last = state.timeline_len() - 1;
        assert_eq!(state.trace.stats.gap_runs, 1);
        assert!(state.stats(last, Lang::Zh)[4].contains("空位 1"));
        // The cheaper opening makes the same pair split again: the merge was
        // the price's doing.
        state.turn(1);
        let last = state.timeline_len() - 1;
        assert_eq!(state.trace.stats.gap_runs, 2);
        assert!(state.stats(last, Lang::Zh)[4].contains("空位 2"));
    }

    /// Two knobs, neither of them part of the specimen: stepping to the next
    /// pair keeps the reading the reader chose.
    #[test]
    fn the_reading_survives_the_next_specimen() {
        let mut state = state();
        state.turn(0);
        state.turn(0);
        state.turn(1);
        assert_eq!(state.trace.mode, AlignMode::Local);
        assert!(state.trace.gaps.is_affine());
        state.next_example();
        assert_eq!(state.trace.mode, AlignMode::Local);
        assert!(state.trace.gaps.is_affine());
        // The mode is the trace's, so the panel and the button agree with it.
        assert!(state.stats(0, Lang::Zh)[0].contains("局部"));
        assert!(state.knobs(Lang::Zh)[1].value.contains("开 3 续 1"));
    }

    /// `--mode` names the recurrence to open with, and the command line applies
    /// `--example` after it: the reading has to survive that door too.
    #[test]
    fn the_command_line_opens_in_the_mode_it_was_given() {
        let mut state = State::new(&Options {
            mode: Some("local".to_owned()),
            ..Default::default()
        });
        assert_eq!(state.trace.mode, AlignMode::Local);
        // The order the player applies them in: the mode at startup, then the
        // specimen the command line named.
        assert!(state.select_example("dna-local"));
        assert_eq!(state.trace.mode, AlignMode::Local);
        assert!(state.stats(0, Lang::Zh)[0].contains("局部"));
    }

    /// Every sentence this screen says is in its file, in both languages.
    #[test]
    fn every_string_this_scene_asks_for_is_in_its_files() {
        let words = ["up", "left", "diag", "back", "border", "restart", "score"];
        let reasons = ["same", "sub", "del", "ins", "restart", "border"];
        let modes = ["global", "prefix", "local"];
        let picks = ["m", "x.open", "x.extend", "y.open", "y.extend"];
        for lang in [Lang::Zh, Lang::En] {
            for key in words {
                assert!(
                    !copy::case(DIR, "word", key, lang).trim().is_empty(),
                    "{key}"
                );
            }
            for key in reasons {
                assert!(
                    !copy::case(DIR, "reason", key, lang).trim().is_empty(),
                    "{key}"
                );
            }
            for key in modes {
                assert!(
                    !copy::case(DIR, "mode", key, lang).trim().is_empty(),
                    "{key}"
                );
            }
            for key in picks {
                assert!(
                    !copy::case(DIR, "pick", key, lang).trim().is_empty(),
                    "{key}"
                );
                assert!(
                    !copy::case(DIR, "phrase", key, lang).trim().is_empty(),
                    "{key}"
                );
            }
            assert!(
                !copy::case(DIR, "knob.gaps", "linear", lang)
                    .trim()
                    .is_empty()
            );
        }
        assert_eq!(META.scene.handout().len(), 4);
        assert_eq!(Align::examples().len(), 5);
        // The five specimens are the type's list, so their names are this
        // screen's keys — one per id.
        for example in Align::examples() {
            assert!(!Align::id(example).is_empty());
            for lang in [Lang::Zh, Lang::En] {
                assert!(!Align::name(example, lang).trim().is_empty());
            }
        }
    }
}
