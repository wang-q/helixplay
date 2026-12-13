//! Wavefront alignment: the edit graph walked by edit count.
//!
//! The edit screen fills the table row by row; this one fills it by diagonal,
//! one wave per edit. Wave `d` holds every diagonal that can be reached with
//! `d` edits, and each diagonal keeps only its furthest point - the head. A
//! match costs nothing, so a head slides along its diagonal until the next
//! difference; that slide is the short 45-degree stroke.
//!
//! The picture - the grid, the two strands, one tile per head, the path, and
//! the right-hand column of readings - is `assets/scenes/wave/figure.hxs`,
//! whole. What leaves this file is one tick's data: how many cells the table
//! has, which wave is on screen, what each head's state is, and the numbers the
//! column, the panel and the narration spell. The words are the copy files
//! beside it, and `say.<stage>` decides which of them a stage prints.
//!
//! Three states a head can be in, and the figure picks the ink: the leading
//! edge of the current wave, a cell an earlier wave already walked (the trail,
//! which fades with age), and the whole band once the walk is over and the path
//! is drawn. No colour leaves this module.

use helixlang::{Record, Var, Vars, record};
use helixplay_core::wave::{self, Stage, Trace};

use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// This screen's copy and figure directory, `assets/scenes/wave/`.
const DIR: &str = "wave";

/// An edit graph and the column that reads it, as one block on the stage.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Wave, Category::Pairwise, PAGE);

/// The wavefront screen.
pub struct Wave;

/// The open specimen and its run.
pub type State = Story<Wave>;

impl Model for Wave {
    type Trace = Trace;
    type Example = wave::Example;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Wave;
    /// Every mark is `assets/scenes/wave/figure.hxs`.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Wave));
    /// The text pool is read by position; every tick draws the same number of
    /// runs - one letter per base of each strand, the two axis names, and the
    /// six lines of the right-hand column.
    const POOL: Pool = Pool::Same;

    runs!(|example| example.trace(), |trace| trace.timeline_len());

    /// Which line of the script this tick says: the opening question, one wave,
    /// or the verdict with the path drawn.
    fn stage(trace: &Trace, tick: usize) -> Option<&'static str> {
        Some(match trace.stage_at(tick) {
            Stage::Wave(0) => "ask",
            Stage::Wave(_) => "walk",
            Stage::Verdict => "final",
        })
    }

    /// One tick's data: the grid's size, the wave in hand, one record per head
    /// and per base, the path on the last tick, and the numbers the sentences
    /// read.
    fn facts(story: &Story<Self>, tick: usize, _lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let done = trace.is_final(tick);
        let shown = trace.wave_at(tick);
        let wave = &trace.waves()[shown];
        let far = wave
            .heads
            .iter()
            .max_by_key(|head| head.x + head.y)
            .expect("a wave always has a head");
        let before = if shown == 0 {
            0
        } else {
            trace.points(shown - 1)
        };

        for (name, value) in [
            ("cols", trace.query().len() as f64),
            ("rows", trace.target().len() as f64),
            ("distance", trace.distance() as f64),
            ("wave", shown as f64),
            ("lo", -(shown as f64)),
            ("points", trace.points_at(tick) as f64),
            ("cells", trace.cells() as f64),
            ("fresh", (trace.points(shown) - before) as f64),
            ("far_x", f64::from(far.x)),
            ("far_y", f64::from(far.y)),
            ("diagonals", wave.heads.len() as f64),
        ] {
            scene_figure::num(vars, name, value);
        }

        // The two tallies the closing column prints.
        let matched: u32 = trace
            .path()
            .iter()
            .filter(|segment| segment.kind == wave::Move::Snake)
            .map(|segment| segment.len())
            .sum();
        scene_figure::num(vars, "matched", f64::from(matched));
        scene_figure::num(vars, "runs", trace.path().len() as f64);
        vars.insert("done".to_owned(), scene_figure::flag(done));

        // Every head of every wave, with the state this tick gives it. The
        // trail's age is a number, so the figure can fade it in its own
        // statement; which ink that is, the figure says.
        let mut heads = Vec::new();
        for (d, wave) in trace.waves().iter().enumerate() {
            for head in &wave.heads {
                heads.push(record([
                    ("q", Var::Num(f64::from(head.x))),
                    ("t", Var::Num(f64::from(head.y))),
                    ("age", Var::Num(shown as f64 - d as f64)),
                    ("current", scene_figure::flag(!done && d == shown)),
                    ("past", scene_figure::flag(!done && d < shown)),
                    ("final", scene_figure::flag(done)),
                ]));
            }
        }
        vars.insert("heads".to_owned(), Var::Records(heads));

        // One strand per axis, each letter beside the cell it labels.
        let query: Vec<Record> = trace
            .query()
            .iter()
            .enumerate()
            .map(|(pos, base)| {
                record([
                    ("pos", Var::Num(pos as f64)),
                    ("letter", Var::Text((*base as char).to_string())),
                    ("base", Var::Word(base_name(*base).to_owned())),
                ])
            })
            .collect();
        vars.insert("query".to_owned(), Var::Records(query));

        let target: Vec<Record> = trace
            .target()
            .iter()
            .enumerate()
            .map(|(pos, base)| {
                record([
                    ("pos", Var::Num(pos as f64)),
                    ("letter", Var::Text((*base as char).to_string())),
                    ("base", Var::Word(base_name(*base).to_owned())),
                ])
            })
            .collect();
        vars.insert("target".to_owned(), Var::Records(target));

        // The optimal path, drawn only on the last tick: an empty list before
        // it, so no state has to be tested for on the page.
        let path: Vec<Record> = if done {
            trace
                .path()
                .iter()
                .map(|segment| {
                    record([
                        ("x1", Var::Num(f64::from(segment.from.0))),
                        ("y1", Var::Num(f64::from(segment.from.1))),
                        ("x2", Var::Num(f64::from(segment.to.0))),
                        ("y2", Var::Num(f64::from(segment.to.1))),
                        ("edit", scene_figure::flag(segment.is_edit())),
                    ])
                })
                .collect()
        } else {
            Vec::new()
        };
        vars.insert("path".to_owned(), Var::Records(path));
    }
}

/// The palette name of one base, in the order the wheel and the dot screens use.
fn base_name(base: u8) -> &'static str {
    match base {
        b'T' | b'U' => "base_u",
        b'C' => "base_c",
        b'A' => "base_a",
        _ => "base_g",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::figure_check::{labels_of, number_of, rows_of, vars_at, word_of};
    use crate::scene::Driver;
    use crate::scene_phase::Phase;
    use helixlang::Item;

    /// The shell's claims: every tick lands in a stage the file has a line for,
    /// and the drawing compiles.
    #[test]
    fn the_shell_checks_the_figure_and_its_words() {
        crate::figure_check::audit::<Wave>();
    }

    fn story() -> State {
        Story::<Wave>::at(0)
    }

    /// The opening tick asks, every wave after it has its own line, and the
    /// verdict is the last tick; the phases fold those into two.
    #[test]
    fn the_stages_run_ask_then_walk_then_final() {
        let story = story();
        let last = story.timeline_len() - 1;
        assert_eq!(Wave::stage(&story.trace, 0), Some("ask"));
        assert_eq!(Wave::stage(&story.trace, 1), Some("walk"));
        assert_eq!(Wave::stage(&story.trace, last), Some("final"));
        assert_eq!(story.phase(0), Phase::Wave);
        assert_eq!(story.phase(1), Phase::Wave);
        assert_eq!(story.phase(last), Phase::Trace);
    }

    /// One tile per head the walk touched, the newest wave current and the
    /// rest the trail, and the path drawn once the walk is over.
    #[test]
    fn the_heads_are_the_cells_the_walk_touched() {
        let story = story();
        let last = story.timeline_len() - 1;
        let vars = vars_at(&story, last);
        let heads = rows_of(&vars, "heads");
        assert_eq!(
            heads.len(),
            story.trace.points(story.trace.distance()),
            "one head per point of every wave"
        );
        assert!(
            heads.iter().all(|head| number_of(head, "final") == 1.0),
            "the verdict lights the whole band"
        );
        assert_eq!(
            rows_of(&vars, "path").len(),
            story.trace.path().len(),
            "the path is drawn on the last tick"
        );

        // On a wave tick the current wave is the only one marked current, and
        // every earlier head carries a positive age.
        let mid = vars_at(&story, 2);
        let heads = rows_of(&mid, "heads");
        let current: Vec<&Record> = heads
            .iter()
            .filter(|head| number_of(head, "current") > 0.0)
            .collect();
        assert_eq!(
            current.len(),
            story.trace.waves()[story.trace.wave_at(2)].heads.len()
        );
        assert!(
            heads
                .iter()
                .filter(|head| number_of(head, "past") > 0.0)
                .all(|head| number_of(head, "age") >= 1.0)
        );
    }

    /// Nothing is drawn under the grid until the walk has an answer.
    #[test]
    fn only_the_last_tick_draws_the_path() {
        let story = story();
        let last = story.timeline_len() - 1;
        for tick in 0..last {
            assert!(
                rows_of(&vars_at(&story, tick), "path").is_empty(),
                "a path at {tick}"
            );
        }
        assert!(!rows_of(&vars_at(&story, last), "path").is_empty());
        // Every edit costs one wave, so the path's edits are the distance the
        // closing column prints.
        let edits = rows_of(&vars_at(&story, last), "path")
            .iter()
            .filter(|segment| number_of(segment, "edit") > 0.0)
            .count();
        assert_eq!(edits, story.trace.distance());
    }

    /// The two strips are the strands themselves, one letter per cell.
    #[test]
    fn the_strips_are_the_strands() {
        let story = story();
        let vars = vars_at(&story, 0);
        let query = rows_of(&vars, "query");
        assert_eq!(query.len(), story.trace.query().len());
        for (row, &base) in query.iter().zip(story.trace.query()) {
            assert_eq!(word_of(row, "letter"), (base as char).to_string());
        }
        let target = rows_of(&vars, "target");
        assert_eq!(target.len(), story.trace.target().len());
        for (row, &base) in target.iter().zip(story.trace.target()) {
            assert_eq!(word_of(row, "letter"), (base as char).to_string());
        }
    }

    /// Four rows in the panel on every tick, as the old screen had.
    #[test]
    fn the_panel_keeps_four_rows() {
        let story = story();
        for tick in 0..story.timeline_len() {
            for lang in [Lang::Zh, Lang::En] {
                assert_eq!(story.stats(tick, lang).len(), 4, "tick {tick}");
            }
        }
    }

    /// The picture moves as the walk advances: the column's lines change, and
    /// more tiles are on the page.
    #[test]
    fn the_picture_moves_with_the_tick() {
        let story = story();
        let last = story.timeline_len() - 1;
        let first = Wave::still(&story, 0, Lang::Zh);
        let mid = Wave::still(&story, 1, Lang::Zh);
        let end = Wave::still(&story, last, Lang::Zh);
        assert_ne!(labels_of(&first), labels_of(&mid));
        assert_ne!(labels_of(&mid), labels_of(&end));
        // The path adds one line per run at the end; the grid's lines are the
        // same on every tick.
        let lines = |still: &crate::scene_reel::Still| {
            still
                .items
                .iter()
                .filter(|item| matches!(item, Item::Line { .. }))
                .count()
        };
        assert!(lines(&end) > lines(&mid));
    }
}
