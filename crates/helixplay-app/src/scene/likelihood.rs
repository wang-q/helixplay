//! Scoring a tree: partial likelihoods climbing to the root, one site at a time.
//!
//! The four tree screens before this one build a tree (`tree`, `nj`), walk it
//! (`fitch`) or gather it (`cluster`). This one takes the tree as given and
//! prices the data on it: with these branch lengths, how probable is this
//! column? The picture therefore shows one pairing at a time with its branch
//! classes drawn in - thick for the taxa that walk fast, thin for the ones that
//! do not - and two numbers at every internal node: how alike its two tips are
//! if the ancestor there reads 0, and if it reads 1.
//!
//! The ledger keeps both pairings side by side so the tie that counting cannot
//! break and the gap that likelihood can are visible in the same table.

use helixlang::{Record, Var, Vars, record};
use helixplay_core::likelihood::{self, Stage, TOPOLOGIES, Trace};

use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Story, plan_is_the_page, runs};

/// The directory the words and the drawing live in.
const DIR: &str = "likelihood";

/// The tree on the stage, the ledger in the rail.
const PAGE: Template = Template::TableSidebar;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Likelihood, Category::Phylogeny, PAGE);

/// Maximum-likelihood scoring of one tree against eight sites.
pub struct Likelihood;

/// One example, its run, and the page it is drawn on.
pub type State = Story<Likelihood>;

impl Model for Likelihood {
    type Trace = Trace;
    type Example = likelihood::Example;

    const SCENE: Scene = Scene::Likelihood;
    const FIGURE: Option<(&'static str, ViewMarker)> =
        Some((DIR, ViewMarker::Likelihood));
    /// Every tick carries the same list of runs: four tips, two groups, a root,
    /// eight ledger rows, a totals row and the three footer lines.
    const POOL: crate::scene_story::Pool = crate::scene_story::Pool::Same;
    /// Two sites a second: each tick is one row of the ledger.
    const SPEED: f32 = 2.0;

    plan_is_the_page!(Frame);
    runs!(|example| likelihood::trace(example), |trace| trace
        .timeline_len());

    /// Ask, the two scoring passes, then the bill. The report splits in two
    /// because its sentence is picked by the data, not by the tick.
    fn stage(trace: &Trace, tick: usize) -> Option<&'static str> {
        Some(match trace.step(tick).stage {
            Stage::Ask => "ask",
            Stage::Score => "score",
            Stage::Report if trace.gap() == 0 => "report.level",
            Stage::Report => "report.main",
        })
    }

    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let step = trace.step(tick);
        let sites = trace.sites();
        let shown = step.topology.unwrap_or(0);
        let site = step.site.min(sites - 1);
        let score = trace.score(site, shown);
        let ask = step.stage == Stage::Ask;
        let scoring = step.stage == Stage::Score;
        let report = step.stage == Stage::Report;
        let name = |index: usize| match lang {
            Lang::Zh => TOPOLOGIES[index].zh,
            Lang::En => TOPOLOGIES[index].en,
        };

        // Numbers as they are: the sentences and the statements say how many
        // places to print.
        scene_figure::num(vars, "site", (site + 1) as f64);
        scene_figure::num(vars, "sites", sites as f64);
        scene_figure::num(vars, "likelihood", score.likelihood);
        scene_figure::num(
            vars,
            "site_log",
            f64::from(trace.site_log(site, shown)) / 1000.0,
        );
        scene_figure::num(vars, "running", f64::from(step.running[shown]) / 1000.0);
        scene_figure::num(vars, "total0", f64::from(trace.total(0)) / 1000.0);
        scene_figure::num(vars, "total1", f64::from(trace.total(1)) / 1000.0);
        scene_figure::num(vars, "gap", f64::from(trace.gap().abs()) / 1000.0);
        scene_figure::num(
            vars,
            "changes",
            if report {
                trace.changes(0) as f64
            } else {
                score.parsimony as f64
            },
        );
        scene_figure::num(vars, "changes2", trace.changes(1) as f64);
        scene_figure::num(vars, "ask", if ask { 1.0 } else { 0.0 });
        scene_figure::num(vars, "scoring", if scoring { 1.0 } else { 0.0 });
        scene_figure::num(vars, "root_shown", if ask { 0.0 } else { 1.0 });
        scene_figure::num(vars, "reported", if report { 1.0 } else { 0.0 });

        // Names and states travel as data: the tip letters, the base digits,
        // the two pairings and the one being scored.
        scene_figure::text(vars, "pairing", name(shown));
        scene_figure::text(vars, "pairing0", name(0));
        scene_figure::text(vars, "pairing1", name(1));
        let winner = match trace.likelihood_verdict() {
            Some(0) => 0,
            _ => 1,
        };
        scene_figure::text(vars, "winner", name(winner));
        scene_figure::text(vars, "states", &states_text(trace.states(site)));

        // The two lines under the bill: the specimen picks one, the run picks
        // whether the verdict is a tie.
        let uneven = trace.example.uneven();
        scene_figure::text(
            vars,
            "note",
            copy::case(DIR, "note", if uneven { "uneven" } else { "level" }, lang),
        );
        let closing = if report && trace.gap() == 0 {
            copy::case(DIR, "closing", "level", lang)
        } else if report {
            copy::case(DIR, "closing", "main", lang)
        } else {
            ""
        };
        scene_figure::text(vars, "closing", closing);

        // One record per site: the ten cells hold "-" until their tick comes.
        let rows: Vec<Record> = (0..sites)
            .map(|row| {
                let cell = |topology: usize| tick >= 1 + topology * sites + row;
                let count = |topology: usize| {
                    if cell(topology) {
                        Var::Num(trace.score(row, topology).parsimony as f64)
                    } else {
                        Var::Text("-".to_owned())
                    }
                };
                let log = |topology: usize| {
                    if cell(topology) {
                        Var::Num(f64::from(trace.site_log(row, topology)) / 1000.0)
                    } else {
                        Var::Text("-".to_owned())
                    }
                };
                record([
                    ("site", Var::Num((row + 1) as f64)),
                    ("states", Var::Text(states_text(trace.states(row)))),
                    ("chg0", count(0)),
                    ("log0", log(0)),
                    ("chg1", count(1)),
                    ("log1", log(1)),
                    ("current", scene_figure::flag(scoring && row == step.site)),
                ])
            })
            .collect();
        vars.insert("rows".to_owned(), Var::Records(rows));

        // The totals fill one pairing at a time.
        let done = |topology: usize| tick >= (topology + 1) * sites;
        let total_cell = |topology: usize, count: bool| {
            if !done(topology) {
                Var::Text("-".to_owned())
            } else if count {
                Var::Num(trace.changes(topology) as f64)
            } else {
                Var::Num(f64::from(trace.total(topology)) / 1000.0)
            }
        };
        vars.insert(
            "total".to_owned(),
            Var::Record(record([
                ("chg0", total_cell(0, true)),
                ("log0", total_cell(0, false)),
                ("chg1", total_cell(1, true)),
                ("log1", total_cell(1, false)),
            ])),
        );

        // The tree of the pairing on screen: every tip's slot in that order,
        // the two group slots, and each tip's branch class and state. No
        // coordinate leaves the run: the file turns slots into pixels.
        let topology = &TOPOLOGIES[shown];
        let order = [
            topology.groups[0].0,
            topology.groups[0].1,
            topology.groups[1].0,
            topology.groups[1].1,
        ];
        let slot = |taxon: usize| {
            order
                .iter()
                .position(|entry| *entry == taxon)
                .expect("every taxon is one of the four tips") as f64
        };
        let group_of = |taxon: usize| {
            topology
                .groups
                .iter()
                .position(|(left, right)| *left == taxon || *right == taxon)
                .expect("every taxon sits in one of the two groups")
        };
        let group_slot = |group: usize| {
            (slot(topology.groups[group].0) + slot(topology.groups[group].1)) / 2.0
        };
        let tips: Vec<Record> = (0..4)
            .map(|taxon| {
                record([
                    ("slot", Var::Num(slot(taxon))),
                    ("group_slot", Var::Num(group_slot(group_of(taxon)))),
                    ("letter", Var::Text(likelihood::TAXA[taxon].to_owned())),
                    (
                        "state",
                        Var::Text(if ask {
                            String::new()
                        } else {
                            trace.states(site)[taxon].to_string()
                        }),
                    ),
                    ("long", scene_figure::flag(trace.example.long[taxon])),
                ])
            })
            .collect();
        vars.insert("tips".to_owned(), Var::Records(tips));

        let groups: Vec<Record> = (0..2)
            .map(|group| {
                let partial = (!ask).then(|| score.partial[group]);
                record([
                    ("row", Var::Num(group as f64)),
                    ("slot", Var::Num(group_slot(group))),
                    ("left", scene_figure::flag(group == 0)),
                    ("right", scene_figure::flag(group == 1)),
                    (
                        "p0",
                        partial.map_or_else(
                            || Var::Text(String::new()),
                            |values| Var::Num(values[0]),
                        ),
                    ),
                    (
                        "p1",
                        partial.map_or_else(
                            || Var::Text(String::new()),
                            |values| Var::Num(values[1]),
                        ),
                    ),
                ])
            })
            .collect();
        vars.insert("groups".to_owned(), Var::Records(groups));
    }
}

/// The states of one site as `0101`.
fn states_text(states: [u8; 4]) -> String {
    states
        .iter()
        .map(|state| char::from(b'0' + state))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::figure_check::{audit, labels_of, number_of, rows_of, vars_at};
    use crate::scene::Driver;

    #[test]
    fn the_shell_holds() {
        audit::<Likelihood>();
    }

    #[test]
    fn the_ledger_fills_one_pairing_at_a_time() {
        let story = State::at(0);
        let trace = &story.trace;
        let rows = rows_of(&vars_at(&story, 0), "rows");
        assert_eq!(rows.len(), trace.sites());
        assert_eq!(number_of(&rows[0], "site"), 1.0);
        assert!(matches!(rows[0].get("log0"), Some(Var::Text(_))));
        assert!(matches!(rows[0].get("log1"), Some(Var::Text(_))));

        // The first tick fills the first pairing only.
        let rows = rows_of(&vars_at(&story, 1), "rows");
        let want = f64::from(trace.site_log(0, 0)) / 1000.0;
        assert!((number_of(&rows[0], "log0") - want).abs() < 1e-9);
        assert!(matches!(rows[0].get("log1"), Some(Var::Text(_))));

        // By the end both columns carry numbers.
        let rows = rows_of(&vars_at(&story, trace.timeline_len() - 1), "rows");
        let want = f64::from(trace.site_log(0, 1)) / 1000.0;
        assert!((number_of(&rows[0], "log1") - want).abs() < 1e-9);
    }

    #[test]
    fn the_totals_appear_one_at_a_time_and_the_tie_breaks_by_likelihood() {
        let story = State::at(0);
        let trace = &story.trace;
        let total = |tick: usize| {
            let vars = vars_at(&story, tick);
            match vars.get("total") {
                Some(Var::Record(entry)) => entry.clone(),
                other => panic!("total is {other:?}"),
            }
        };

        let half = total(trace.sites());
        assert_eq!(number_of(&half, "chg0"), trace.changes(0) as f64);
        assert!(matches!(half.get("log1"), Some(Var::Text(_))));

        let whole = total(trace.timeline_len() - 1);
        assert!(
            (number_of(&whole, "log0") - f64::from(trace.total(0)) / 1000.0).abs()
                < 1e-9
        );
        assert!(
            (number_of(&whole, "log1") - f64::from(trace.total(1)) / 1000.0).abs()
                < 1e-9
        );
        // Both pairings need the same count; only the likelihood separates them.
        assert_eq!(number_of(&whole, "chg0"), number_of(&whole, "chg1"));
        assert_ne!(number_of(&whole, "log0"), number_of(&whole, "log1"));

        // The even specimen levels: same count, same likelihood.
        let even = State::at(1);
        let vars = vars_at(&even, even.trace.timeline_len() - 1);
        let Some(Var::Record(whole)) = vars.get("total") else {
            panic!("total is missing");
        };
        assert_eq!(number_of(whole, "chg0"), number_of(whole, "chg1"));
        assert_eq!(number_of(whole, "log0"), number_of(whole, "log1"));
    }

    #[test]
    fn the_phases_follow_the_stage_mapping() {
        let story = State::at(0);
        assert_eq!(Likelihood::stage(&story.trace, 0), Some("ask"));
        assert_eq!(Likelihood::stage(&story.trace, 1), Some("score"));
        let last = story.timeline_len() - 1;
        assert_eq!(Likelihood::stage(&story.trace, last), Some("report.main"));
        assert_eq!(story.phase(0), crate::scene::Phase::Rise);
        assert_eq!(story.phase(1), crate::scene::Phase::Rise);
        assert_eq!(story.phase(last), crate::scene::Phase::Score);

        let even = State::at(1);
        let last = even.timeline_len() - 1;
        assert_eq!(Likelihood::stage(&even.trace, last), Some("report.level"));
        assert_eq!(even.phase(last), crate::scene::Phase::Score);
    }

    #[test]
    fn the_panel_keeps_four_rows_at_every_tick() {
        let story = State::at(0);
        for tick in 0..story.timeline_len() {
            assert_eq!(story.stats(tick, Lang::En).len(), 4);
        }
    }

    #[test]
    fn the_picture_follows_the_pairing_and_the_specimen() {
        let story = State::at(0);
        let first = labels_of(&Likelihood::still(&story, 0, Lang::Zh));
        let scored = labels_of(&Likelihood::still(&story, 1, Lang::Zh));
        assert_ne!(first, scored, "the first site must arrive on screen");
        let second = labels_of(&Likelihood::still(&State::at(1), 0, Lang::Zh));
        assert_ne!(first, second, "the even specimen says something else");
        let across = labels_of(&Likelihood::still(
            &story,
            story.trace.sites() + 1,
            Lang::Zh,
        ));
        assert_ne!(scored, across, "the second pairing re-orders the tips");
    }
}
