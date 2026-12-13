//! k-mer seeding: find the few places worth aligning, then align there.
//!
//! The screen is two strips of letters and an index beside them. Every window
//! of the read is looked up in the index: a hit marks the target, a miss is
//! skipped. Behind the strips the panel puts the probes spent against the cells
//! a full table would need — that comparison is the reason the index exists,
//! and it only holds while a probe is a hash lookup rather than a walk along
//! the target.
//!
//! No window reads the one before it, so there is no clock: all the windows are
//! marked on the only frame, and the legend says what a mark means. The picture,
//! its layout included, is `assets/scenes/kmer/figure.hxs`; this file hands over
//! the letters, the hit flags and the index, and nothing that is a coordinate.

use helixlang::{Record, Var, Vars, record};
use helixplay_core::kmer::{KmerExample, KmerTrace};

use crate::cli::Options;
use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{Category, Knob, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// Directory under `assets/scenes/` that holds this screen's figure and words.
const DIR: &str = "kmer";

/// Two strips and the index they are looked up in: one figure in two columns,
/// with no footer under it, so it may use the canvas.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Kmer, Category::Pairwise, PAGE);

/// The one dial: window length, with its tolerance when there is one.
const KNOB: Phrase = Phrase::asset(DIR, "knob.k");

/// The seeding screen.
pub struct Kmer;

/// One specimen, its run, and the page its figure is drawn on.
pub type State = Story<Kmer>;

impl Model for Kmer {
    type Trace = KmerTrace;
    type Example = KmerExample;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Kmer;
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Kmer));
    const POOL: Pool = Pool::Same;

    runs!(|example| example.trace(), |_trace| 1);

    /// The stage is the reading the data came to: strict seeds, or a pass that
    /// also accepts a window one letter off.
    fn stage(trace: &Self::Trace, _tick: usize) -> Option<&'static str> {
        Some(if trace.mismatches == 0 {
            "result.exact"
        } else {
            "result.tolerant"
        })
    }

    /// `--k` opens on a window length of its own; the tolerance stays the
    /// specimen's. The bar's button owns both dials from the first press.
    fn open(story: &mut Story<Self>, options: &Options) {
        let Some(k) = options.k else {
            return;
        };
        let mut params = story.trace.params();
        params.k = k;
        story.trace = story.example().trace_with(params);
    }

    /// A switch of specimen keeps the window length: the dial's setting is the
    /// reader's, not the specimen's, and `--k` stays in force the same way.
    fn retrace(example: &'static Self::Example, previous: &Self::Trace) -> Self::Trace {
        let mut params = example.params();
        params.k = previous.k;
        example.trace_with(params)
    }

    /// The bar says where the dial stands now, with the tolerance when there is
    /// one.
    fn knobs(story: &Story<Self>, lang: Lang) -> Vec<Knob> {
        let trace = &story.trace;
        let mut vars = Vars::new();
        scene_figure::num(&mut vars, "k", trace.k as f64);
        let key = if trace.params().is_exact() {
            "knob.value.exact"
        } else {
            "knob.value.tolerant"
        };
        vec![Knob::new(KNOB, copy::say(DIR, key, lang, &vars))]
    }

    /// Pressing the dial walks the four settings, one dial at a time.
    fn turn(story: &mut Story<Self>, index: usize) {
        if index != 0 {
            return;
        }
        let params = story.trace.params().next();
        let example = story.example();
        story.trace = example.trace_with(params);
    }

    /// The bag the figure and the panel share: the two strips, one mark per
    /// window, the index rows, and the numbers each sentence spells.
    fn facts(story: &Story<Self>, _tick: usize, _lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let exact = trace.exact_covered();
        let near = trace.near_covered();
        let covers = |spans: &[(usize, usize)], pos: usize| {
            spans.iter().any(|(start, end)| pos >= *start && pos < *end)
        };

        let target: Vec<Record> = trace
            .target
            .residues()
            .iter()
            .enumerate()
            .map(|(pos, residue)| {
                let hit = covers(&exact, pos);
                let off = covers(&near, pos);
                record([
                    ("pos", Var::Num(pos as f64)),
                    ("letter", Var::Text((*residue as char).to_string())),
                    ("exact", scene_figure::flag(hit)),
                    ("near", scene_figure::flag(off)),
                    ("covered", scene_figure::flag(hit || off)),
                ])
            })
            .collect();
        vars.insert("target".to_owned(), Var::Records(target));

        let query: Vec<Record> = trace
            .query
            .residues()
            .iter()
            .enumerate()
            .map(|(pos, residue)| {
                record([
                    ("pos", Var::Num(pos as f64)),
                    ("letter", Var::Text((*residue as char).to_string())),
                ])
            })
            .collect();
        vars.insert("query".to_owned(), Var::Records(query));

        let marks: Vec<Record> = trace
            .probes
            .iter()
            .enumerate()
            .map(|(pos, probe)| {
                let hit = probe.is_hit();
                record([
                    ("pos", Var::Num(pos as f64)),
                    ("exact", scene_figure::flag(hit)),
                    ("near", scene_figure::flag(!hit && !probe.near.is_empty())),
                ])
            })
            .collect();
        vars.insert("marks".to_owned(), Var::Records(marks));

        let index: Vec<Record> = trace
            .index
            .iter()
            .zip(&trace.counts)
            .enumerate()
            .map(|(row, (kmer, count))| {
                record([
                    ("row", Var::Num(row as f64)),
                    ("kmer", Var::Text(kmer.to_string())),
                    ("count", Var::Num(*count as f64)),
                ])
            })
            .collect();
        vars.insert("index".to_owned(), Var::Records(index));

        scene_figure::num(vars, "k", trace.k as f64);
        scene_figure::num(vars, "target_n", trace.target.len() as f64);
        scene_figure::num(vars, "query_n", trace.query.len() as f64);
        scene_figure::num(vars, "windows", trace.window_count() as f64);
        scene_figure::num(vars, "index_n", trace.index.len() as f64);
        scene_figure::num(vars, "hits", trace.hits() as f64);
        scene_figure::num(vars, "seeds", trace.seed_count() as f64);
        scene_figure::num(vars, "extra", (trace.seed_count() - trace.hits()) as f64);
        scene_figure::num(vars, "lookups", trace.lookups() as f64);
        scene_figure::num(vars, "cells", trace.cells() as f64);
        scene_figure::text(vars, "target_name", trace.target.name());
        scene_figure::text(vars, "query_name", trace.query.name());
        scene_figure::word(
            vars,
            "legend_key",
            if trace.mismatches == 0 {
                "legend.seed.exact"
            } else {
                "legend.seed.tolerant"
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::figure_check;

    #[test]
    fn the_shell_checks_the_figure_and_its_words() {
        figure_check::audit::<Kmer>();
    }

    /// The panel has one row per reading the old screen printed, and the cost
    /// row is the file's own sentence with this run's numbers in it.
    #[test]
    fn the_panel_counts_the_windows_and_seeds_the_run_paid_for() {
        let story = Story::<Kmer>::at(0);
        assert_eq!(Kmer::stage(&story.trace, 0), Some("result.exact"));
        let vars = figure_check::vars_at(&story, 0);

        let marks = figure_check::rows_of(&vars, "marks");
        assert_eq!(marks.len(), story.trace.window_count());
        let index = figure_check::rows_of(&vars, "index");
        assert_eq!(index.len(), story.trace.index.len());
        assert_eq!(
            figure_check::number_of(&index[0], "count"),
            story.trace.counts[0] as f64
        );

        let rows = Kmer::stats(&story, 0, Lang::En);
        assert_eq!(rows.len(), 5);
        assert_eq!(rows[4], copy::say(DIR, "stat.cost.line", Lang::En, &vars));
    }

    /// One tick, so the picture changes with the reading rather than with the
    /// clock: a tolerant pass inks a rescued window differently and says a
    /// different legend line.
    #[test]
    fn the_picture_changes_with_the_setting() {
        let strict = Kmer::still(&Story::<Kmer>::at(0), 0, Lang::Zh);
        let sloppy = Kmer::still(&Story::<Kmer>::at(1), 0, Lang::Zh);
        assert_ne!(
            figure_check::labels_of(&strict),
            figure_check::labels_of(&sloppy)
        );

        let mut turned = Story::<Kmer>::at(0);
        Kmer::turn(&mut turned, 0);
        assert_eq!(Kmer::stage(&turned.trace, 0), Some("result.tolerant"));
        let drawn = Kmer::still(&turned, 0, Lang::Zh);
        assert_ne!(
            figure_check::labels_of(&strict),
            figure_check::labels_of(&drawn)
        );
    }

    /// The button walks the four settings in order, and `--k` opens the dial on
    /// the command line's value without touching the tolerance.
    #[test]
    fn the_dial_walks_one_setting_at_a_time() {
        let mut story = Story::<Kmer>::at(0);
        for (k, mismatches) in [(4, 0), (4, 1), (5, 0), (3, 0), (4, 0)] {
            assert_eq!((story.trace.k, story.trace.mismatches), (k, mismatches));
            Kmer::turn(&mut story, 0);
        }
        assert!(!Kmer::knobs(&story, Lang::En)[0].value.trim().is_empty());

        let long = Story::<Kmer>::new(&Options {
            k: Some(5),
            ..Default::default()
        });
        assert_eq!((long.trace.k, long.trace.mismatches), (5, 0));
    }
}
