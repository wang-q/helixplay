//! Repeated samples: six genes, three replicates each, and what the repeats say
//! about how far apart two means have to be before the gap means anything.
//!
//! The left half is the table the bench produced: two conditions, three
//! library columns each. The right half plots every gene at its mean and its
//! variance on log axes, with the Poisson promise `V = m` drawn as a line. Every
//! gene sits above it - that vertical distance is what a Poisson test throws
//! away.
//!
//! The second pass draws the line that replaces `V = m`: `V = m + phi * m^2`,
//! one curve fitted from `sum(V - m)` over `sum(m^2)`. Genes stop carrying their
//! own variance and start borrowing the curve's, which is why four of them go
//! from "significant" to "not yet".
//!
//! The picture - the table, the scatter, the pooled curve, the ledger and every
//! word - is `assets/scenes/dispersion/figure.hxs` plus its `copy.*.txt`. What
//! stays here is the tick's data: one record per gene for the table, one per
//! gene for the scatter, the tallies the ledger prints, and the one judgement
//! the file cannot make - which stage this tick is in.

use helixlang::{Record, Var, Vars, record};
use helixplay_core::dispersion::{self, LINE, REPLICATES, Stage};

use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// This screen's copy and figure directory, `assets/scenes/dispersion/`.
const DIR: &str = "dispersion";

/// A wide table and a plot, a narrow ledger, and the three footer lines.
const PAGE: Template = Template::TableSidebar;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Dispersion, Category::Probability, PAGE);

/// What this screen offers and what its run means.
pub struct Dispersion;

/// The open specimen and its run.
pub type State = Story<Dispersion>;

impl Model for Dispersion {
    type Trace = dispersion::Trace;
    type Example = &'static dispersion::Example;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Dispersion;
    /// The whole screen is `assets/scenes/dispersion/figure.hxs`, so nothing is
    /// painted here.
    const FIGURE: Option<(&'static str, ViewMarker)> =
        Some((DIR, ViewMarker::Dispersion));
    /// Every tick draws the same gene rows, the same scatter and the same
    /// ledger; a specimen with four genes has fewer rows than one with six, but
    /// the count does not move within a run.
    const POOL: Pool = Pool::Same;
    /// One tick per gene per pass, each with a number to read.
    const SPEED: f32 = 2.0;

    runs!(|example| dispersion::trace(example), |trace| trace
        .timeline_len());

    /// Which pass this tick is in, as the copy file's `say.<stage>` key.
    fn stage(trace: &dispersion::Trace, tick: usize) -> Option<&'static str> {
        Some(match trace.stage(tick) {
            Stage::Ask => "ask",
            Stage::Measure => "measure",
            Stage::Shrink => "shrink",
            Stage::Report => "report",
        })
    }

    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        fill(story, tick, lang, vars);
    }
}

/// One tick's numbers, records and the sentence its data picks.
fn fill(story: &Story<Dispersion>, tick: usize, lang: Lang, vars: &mut Vars) {
    let trace = &story.trace;
    let step = trace.step(tick);
    let stage = trace.stage(tick);
    let count = trace.count();
    let phi = trace.phi();
    let index = step.gene.unwrap_or(0);
    let gene = trace.gene(index);

    // The height of the table and the shape of the run: counts, and the two
    // numbers the ledger and the footer quote.
    scene_figure::num(vars, "gene_count", count as f64);
    scene_figure::num(vars, "reps", REPLICATES as f64);
    scene_figure::num(vars, "line", LINE);
    scene_figure::num(vars, "pass_poisson", trace.passing_poisson() as f64);
    scene_figure::num(vars, "pass_pooled", trace.passing_pooled() as f64);
    scene_figure::num(vars, "phi", phi);
    scene_figure::num(vars, "bcv", trace.bcv());
    scene_figure::num(vars, "running", step.excess);
    scene_figure::num(vars, "square", step.square);
    // How much of the pooled curve the second pass has revealed, and whether
    // this is the final tick: both are the file's to draw.
    scene_figure::num(vars, "curve_reveal", step.shrunk as f64);
    vars.insert(
        "reported".to_owned(),
        scene_figure::flag(stage == Stage::Report),
    );

    // The gene under the cursor, named and measured: the sentences quote it,
    // and an opening or closing tick quotes the first gene's own numbers.
    scene_figure::text(vars, "gene", gene.name);
    scene_figure::num(vars, "mean_a", gene.mean_a());
    scene_figure::num(vars, "mean_b", gene.mean_b());
    scene_figure::num(vars, "mean", gene.mean());
    scene_figure::num(vars, "variance", gene.variance());
    scene_figure::num(vars, "spread", gene.variance().sqrt());
    scene_figure::num(vars, "excess", gene.excess());
    scene_figure::num(vars, "gap", gene.gap());
    scene_figure::num(vars, "error_poisson", gene.error_poisson());
    scene_figure::num(vars, "error_pooled", gene.error_pooled(phi));
    scene_figure::num(vars, "z_poisson", gene.z_poisson());
    scene_figure::num(vars, "z_pooled", gene.z_pooled(phi));

    // One record per gene for the table: its name, the six counts, and the
    // mean and variance once the walk has measured that row. A derived cell
    // that has not arrived is a blank run, which is zero wide.
    let genes: Vec<Record> = (0..count)
        .map(|index| {
            let gene = trace.gene(index);
            let measured = step.measured > index;
            let cell = |value: f64| {
                if measured {
                    Var::Num(value)
                } else {
                    Var::Text(String::new())
                }
            };
            record([
                ("name", Var::Text(gene.name.to_owned())),
                ("a1", Var::Num(f64::from(gene.a[0]))),
                ("a2", Var::Num(f64::from(gene.a[1]))),
                ("a3", Var::Num(f64::from(gene.a[2]))),
                ("b1", Var::Num(f64::from(gene.b[0]))),
                ("b2", Var::Num(f64::from(gene.b[1]))),
                ("b3", Var::Num(f64::from(gene.b[2]))),
                ("m", cell(gene.mean())),
                ("v", cell(gene.variance())),
                ("focus", scene_figure::flag(step.gene == Some(index))),
                ("measured", scene_figure::flag(measured)),
            ])
        })
        .collect();
    vars.insert("genes".to_owned(), Var::Records(genes));

    // One record per gene for the scatter: the two numbers that place the dot,
    // and the three states the statement inks it by.
    let dots: Vec<Record> = (0..count)
        .map(|index| {
            let gene = trace.gene(index);
            record([
                ("mean", Var::Num(gene.mean())),
                ("variance", Var::Num(gene.variance())),
                ("current", scene_figure::flag(step.gene == Some(index))),
                ("measured", scene_figure::flag(step.measured > index)),
            ])
        })
        .collect();
    vars.insert("dots".to_owned(), Var::Records(dots));

    // The band over the gene under the cursor: a table of one row, or no table
    // at all, which is how a statement goes unexpanded.
    let band: Vec<Record> = match step.gene {
        Some(index) => vec![record([("row", Var::Num((index + 1) as f64))])],
        None => Vec::new(),
    };
    vars.insert("band".to_owned(), Var::Records(band));

    // The closing sentence, on the last tick only: which of the two cases the
    // run came to is the data's, and the words are the file's. A tick that has
    // not finished says nothing, which is a blank run.
    let closing = if stage == Stage::Report {
        let case = if trace.phi_thousandths() == 0 {
            "zero"
        } else {
            "main"
        };
        copy::case(DIR, "closing", case, lang)
    } else {
        ""
    };
    scene_figure::text(vars, "closing", closing);
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::figure_check::{audit, labels_of, number_of, rows_of, text_of, word_of};
    use crate::scene::{Driver, Phase};

    /// The shell's claims: every tick lands in a stage the file has a line for,
    /// and the drawing compiles on every tick of every specimen.
    #[test]
    fn the_shell_holds() {
        audit::<Dispersion>();
    }

    /// A top-level number in the bag.
    fn number(vars: &Vars, name: &str) -> f64 {
        match vars.get(name) {
            Some(Var::Num(value)) => *value,
            other => panic!("`{name}` is {other:?}, not a number"),
        }
    }

    /// The table's six counts are the bench's, and its name is the gene's.
    #[test]
    fn the_gene_rows_carry_the_bench_counts() {
        let state = State::at(0);
        let rows = rows_of(&Dispersion::bag(&state, 0, Lang::Zh), "genes");
        assert_eq!(rows.len(), state.trace.count());
        for (row, gene) in rows.iter().zip(state.trace.example.genes) {
            assert_eq!(word_of(row, "name"), gene.name);
            for (slot, want) in gene.a.iter().enumerate() {
                assert_eq!(number_of(row, &format!("a{}", slot + 1)), f64::from(*want));
            }
            for (slot, want) in gene.b.iter().enumerate() {
                assert_eq!(number_of(row, &format!("b{}", slot + 1)), f64::from(*want));
            }
        }
    }

    /// The mean and the variance arrive with their gene: blank before the row
    /// is measured, then exactly the gene's own two numbers.
    #[test]
    fn the_mean_and_the_variance_arrive_with_their_gene() {
        let state = State::at(0);
        let opening = rows_of(&Dispersion::bag(&state, 0, Lang::Zh), "genes");
        for row in &opening {
            assert_eq!(word_of(row, "m"), "");
            assert_eq!(word_of(row, "v"), "");
        }
        for gene in 0..state.trace.count() {
            let tick = gene + 1;
            let rows = rows_of(&Dispersion::bag(&state, tick, Lang::Zh), "genes");
            assert_eq!(number_of(&rows[gene], "m"), state.trace.gene(gene).mean());
            assert_eq!(
                number_of(&rows[gene], "v"),
                state.trace.gene(gene).variance()
            );
            if gene + 1 < state.trace.count() {
                assert_eq!(word_of(&rows[gene + 1], "m"), "");
            }
        }
    }

    /// The scatter carries every gene's mean and variance, and every point sits
    /// on or above the Poisson promise `V = m`.
    #[test]
    fn the_dots_carry_every_mean_and_variance() {
        let state = State::at(0);
        let last = state.trace.timeline_len() - 1;
        let dots = rows_of(&Dispersion::bag(&state, last, Lang::Zh), "dots");
        assert_eq!(dots.len(), state.trace.count());
        for (row, gene) in dots.iter().zip(state.trace.example.genes) {
            assert_eq!(number_of(row, "mean"), gene.mean());
            assert_eq!(number_of(row, "variance"), gene.variance());
            assert!(number_of(row, "variance") >= number_of(row, "mean"));
        }
        // And the picture draws one circle per gene: the scatter is not empty
        // and not doubled.
        let still = Dispersion::still(&state, last, Lang::Zh);
        let circles = still
            .items
            .iter()
            .filter(|item| matches!(item, helixlang::Item::Circle { .. }))
            .count();
        assert_eq!(circles, state.trace.count());
    }

    /// The pooled dispersion is the two tallies divided once, and the verdict
    /// counts come from the same run.
    #[test]
    fn the_pooled_ratio_comes_from_the_tallies() {
        for index in 0..dispersion::EXAMPLES.len() {
            let state = State::at(index);
            let last = state.trace.timeline_len() - 1;
            let vars = Dispersion::bag(&state, last, Lang::Zh);
            let step = state.trace.step(last);
            assert!((number(&vars, "phi") - state.trace.phi()).abs() < 1e-12);
            assert!((number(&vars, "bcv") - state.trace.bcv()).abs() < 1e-12);
            assert_eq!(number(&vars, "running"), step.excess);
            assert_eq!(number(&vars, "square"), step.square);
            assert_eq!(
                number(&vars, "pass_poisson"),
                state.trace.passing_poisson() as f64
            );
            assert_eq!(
                number(&vars, "pass_pooled"),
                state.trace.passing_pooled() as f64
            );
        }
        // The wobbling dataset pools to 0.157, and its BCV is its square root.
        let repeats = State::at(0);
        let vars = Dispersion::bag(&repeats, 13, Lang::Zh);
        assert!((number(&vars, "phi") - 0.157).abs() < 0.001);
        assert!((number(&vars, "bcv") - number(&vars, "phi").sqrt()).abs() < 1e-12);
    }

    /// The stage is the pass, and the phase is the copy file's word for it.
    #[test]
    fn the_stage_follows_the_two_passes() {
        let state = State::at(0);
        assert_eq!(Dispersion::stage(&state.trace, 0), Some("ask"));
        assert_eq!(Dispersion::stage(&state.trace, 1), Some("measure"));
        assert_eq!(Dispersion::stage(&state.trace, 6), Some("measure"));
        assert_eq!(Dispersion::stage(&state.trace, 7), Some("shrink"));
        assert_eq!(Dispersion::stage(&state.trace, 12), Some("shrink"));
        assert_eq!(Dispersion::stage(&state.trace, 13), Some("report"));
        assert_eq!(state.phase(0), Phase::Test);
        assert_eq!(state.phase(1), Phase::Count);
        assert_eq!(state.phase(7), Phase::Pool);
        assert_eq!(state.phase(13), Phase::Test);
    }

    /// The panel has four rows at every tick, and they are the file's own
    /// sentences for this tick's bag.
    #[test]
    fn the_panel_has_four_rows_from_the_file() {
        let state = State::at(0);
        for tick in [0, state.trace.timeline_len() - 1] {
            let rows = state.stats(tick, Lang::Zh);
            assert_eq!(rows.len(), 4);
            assert!(rows.iter().all(|row| !row.trim().is_empty()));
        }
        let vars = Dispersion::vars(&state, 0, Lang::Zh);
        let want: Vec<String> = copy::items(DIR, "stat.rows")
            .into_iter()
            .map(|key| copy::say(DIR, key, Lang::Zh, &vars))
            .collect();
        assert_eq!(state.stats(0, Lang::Zh), want);
    }

    /// The closing sentence is blank until the last tick.
    #[test]
    fn the_closing_line_waits_for_the_report() {
        let state = State::at(0);
        let last = state.trace.timeline_len() - 1;
        assert_eq!(
            text_of(&Dispersion::bag(&state, 0, Lang::Zh), "closing"),
            ""
        );
        assert!(
            !text_of(&Dispersion::bag(&state, last, Lang::Zh), "closing")
                .trim()
                .is_empty()
        );
    }

    /// The picture moves with the tick and with the specimen.
    #[test]
    fn the_picture_changes_with_the_tick_and_the_specimen() {
        let state = State::at(0);
        let last = state.trace.timeline_len() - 1;
        let opening = labels_of(&Dispersion::still(&state, 0, Lang::Zh));
        let closing = labels_of(&Dispersion::still(&state, last, Lang::Zh));
        assert_ne!(opening, closing);
        let other = State::at(1);
        let other_last = other.trace.timeline_len() - 1;
        let other_labels = labels_of(&Dispersion::still(&other, other_last, Lang::Zh));
        assert_ne!(closing, other_labels);
    }

    /// Every specimen asks a question and has a name in both languages.
    #[test]
    fn every_specimen_asks_and_is_named() {
        for example in &dispersion::EXAMPLES {
            for lang in [Lang::Zh, Lang::En] {
                assert!(
                    !copy::case(DIR, "question", example.id, lang)
                        .trim()
                        .is_empty()
                );
                assert!(
                    !copy::case(DIR, "example", example.id, lang)
                        .trim()
                        .is_empty()
                );
            }
        }
    }
}
