//! Coverage: how much of a genome a sequencing run actually looked at.
//!
//! The picture, the three footer lines and every word are
//! `assets/scenes/cover/`; the shell reads the page's slots, the stage's
//! sentence and the statistics panel. What remains here is the run's arithmetic
//! at a tick: one record per base, per read and per ruler mark.

use helixlang::{Record, Var, Vars, record};
use helixplay_core::cover::{self, Stage};

use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_figure::flag;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// This screen's copy and figure directory, `assets/scenes/cover/`.
const DIR: &str = "cover";

/// One picture above the three footer lines.
const PAGE: Template = Template::FigureCaption;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Cover, Category::Survey, PAGE);

/// What this screen offers and how it says it.
pub struct Cover;

/// The open specimen and its run.
pub type State = Story<Cover>;

impl Model for Cover {
    type Trace = cover::Trace;
    type Example = &'static cover::Example;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Cover;
    /// Every mark is `assets/scenes/cover/figure.hxs`.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Cover));
    /// The ruler has one label per ten bases, so a specimen's pool is fixed.
    const POOL: Pool = Pool::Same;
    /// One read lands per tick; the strips are read as a sweep.
    const SPEED: f32 = 2.0;

    runs!(|example| cover::trace(example), |trace| trace
        .timeline_len());

    /// The question, a read landing, or the count after the last one.
    fn stage(trace: &cover::Trace, tick: usize) -> Option<&'static str> {
        Some(match trace.stage(tick) {
            Stage::Ask => "ask",
            Stage::Land => "land",
            Stage::Report => "report",
        })
    }

    /// This tick's numbers, one record per base, per read and per ruler mark,
    /// and the two sentences the data picks (which bases were missed, and the
    /// closing line once the run is counted).
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let example = story.example();
        let step = trace.step(tick);
        let stage = trace.stage(tick);
        let genome = example.genome;
        let read_len = example.read_len;
        let total = example.reads();
        let landed = step.landed.unwrap_or(0);

        for (name, value) in [
            ("genome", genome as f64),
            ("read_len", read_len as f64),
            ("total", total as f64),
            ("volume", (total * read_len) as f64),
            ("fold", example.depth()),
            ("reads", step.reads as f64),
            ("depth", step.depth()),
            ("covered", step.covered() as f64),
            ("holes", step.holes() as f64),
            ("share", step.covered() as f64 / genome as f64 * 100.0),
            ("model", step.seen_share() * 100.0),
            ("land_no", step.reads as f64),
            ("land_from", landed as f64),
            ("land_to", (landed + read_len) as f64),
        ] {
            scene_figure::num(vars, name, value);
        }

        let bases: Vec<Record> = (0..genome)
            .map(|index| {
                record([
                    ("index", Var::Num(index as f64)),
                    ("depth", Var::Num(f64::from(step.coverage[index]))),
                ])
            })
            .collect();
        vars.insert("bases".to_owned(), Var::Records(bases));

        // One strip per read: where it landed, how long it is, whether it is
        // down yet, and whether it is the one this tick added.
        let strips: Vec<Record> = example
            .starts
            .iter()
            .enumerate()
            .map(|(index, &start)| {
                record([
                    ("start", Var::Num(start as f64)),
                    ("len", Var::Num(read_len as f64)),
                    ("shown", flag(index < step.reads)),
                    (
                        "newest",
                        flag(index + 1 == step.reads && step.landed.is_some()),
                    ),
                ])
            })
            .collect();
        vars.insert("strips".to_owned(), Var::Records(strips));

        let marks: Vec<Record> = (0..genome)
            .step_by(10)
            .map(|index| record([("index", Var::Num(index as f64))]))
            .collect();
        vars.insert("marks".to_owned(), Var::Records(marks));

        // The note is a judgement over the data: nothing has landed, every base
        // was read, or the gaps are listed by the copy file's two templates.
        let note = match stage {
            Stage::Ask => copy::sentence(DIR, "note.ask", lang).to_owned(),
            _ => {
                let gaps = step.gaps();
                if gaps.is_empty() {
                    copy::sentence(DIR, "note.full", lang).to_owned()
                } else {
                    let spans = copy::chain(
                        DIR,
                        "gaps",
                        lang,
                        gaps.len(),
                        |index, vars| {
                            scene_figure::num(vars, "from", gaps[index].0 as f64);
                            scene_figure::num(
                                vars,
                                "to",
                                (gaps[index].0 + gaps[index].1) as f64,
                            );
                        },
                        vars,
                    );
                    scene_figure::text(vars, "spans", &spans);
                    copy::say(DIR, "note.gaps", lang, vars)
                }
            }
        };
        scene_figure::text(vars, "note", &note);

        // The closing line is printed on every tick; before the count it is
        // zero wide.
        let closing = if stage == Stage::Report {
            copy::sentence(DIR, "closing", lang).to_owned()
        } else {
            String::new()
        };
        scene_figure::text(vars, "closing", &closing);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::figure_check::{labels_of, number_of, rows_of};
    use crate::scene::Driver;

    /// The shell's claims: every tick lands in a stage the file has a line for,
    /// and the drawing compiles.
    #[test]
    fn the_shell_holds() {
        crate::figure_check::audit::<Cover>();
    }

    /// Four rows, and the counts the screen is about: one base never read, the
    /// sequencing volume spread three deep.
    #[test]
    fn the_panel_counts_reads_bases_and_holes() {
        let story = State::at(1);
        let last = story.timeline_len() - 1;
        let rows = story.stats(last, Lang::Zh);
        assert_eq!(rows.len(), 4);
        let vars = Cover::vars(&story, last, Lang::Zh);
        assert_eq!(number_of(&vars, "reads"), 18.0);
        assert_eq!(number_of(&vars, "total"), 18.0);
        assert_eq!(number_of(&vars, "covered"), 35.0);
        assert_eq!(number_of(&vars, "holes"), 1.0);
        assert!((number_of(&vars, "depth") - 3.0).abs() < 1e-9);
        let strips = rows_of(&vars, "strips");
        assert_eq!(strips.len(), 18);
        assert!(
            strips.iter().all(|row| number_of(row, "shown") > 0.0),
            "every read is down at the count"
        );
        let bases = rows_of(&vars, "bases");
        assert_eq!(bases.len(), 36);
        assert_eq!(
            bases
                .iter()
                .filter(|row| number_of(row, "depth") > 0.0)
                .count(),
            35
        );
    }

    /// Two ticks are two pictures: the arithmetic line and the note change.
    #[test]
    fn the_picture_moves_with_the_tick() {
        let story = State::at(0);
        let last = story.timeline_len() - 1;
        let words = |tick: usize| labels_of(&Cover::still(&story, tick, Lang::Zh));
        assert_ne!(words(0), words(1));
        assert_ne!(words(1), words(last));
        assert_eq!(words(0).len(), words(last).len(), "the pool is fixed");
    }
}
