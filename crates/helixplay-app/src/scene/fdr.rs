//! Multiple testing: twenty p-values, three rules, one list to hand in.
//!
//! The value screen asks whether one score survives the library it was found
//! in. This one asks the question a whole study has to answer: twenty genes,
//! one test each, and every p-value under five percent. Reporting all of them
//! reports whatever chance offered; dividing five percent by twenty reports
//! almost nothing. Benjamini and Hochberg drew a line that rises with the
//! rank, so a longer list is allowed to be a dirtier one: the top `k` rows are
//! kept up to the last rank that sits under `k * alpha / m`. At rank one that
//! line is the flat Bonferroni cutoff, at rank `m` it is alpha itself, and the
//! two flat rules the reader already knows are its two ends.
//!
//! The picture — the twenty rows, the log axis under them, the two flat
//! cutoffs, the rising line, the block that marks the rows the list keeps, and
//! the three lines at the foot — is `assets/scenes/fdr/figure.hxs`, whole. The
//! file places its own rows out of the page's slots, so nothing here hands over
//! a coordinate: what leaves this file is the batch (which test sits at which
//! rank, what p it carries, what ink the row is drawn in) and the run's own
//! arithmetic.
//!
//! One piece of arithmetic stays, and it is arithmetic rather than layout: the
//! **sort** (which test is at rank `k` before and after ordering). The log scale
//! is the figure's now — a p travels as itself and the file takes its `log10`
//! (§180). The words are the same directory's `copy.*.txt`, and so is
//! the script: which sentence a tick says is a stage name (`say.<stage>`), and
//! the two middle stages differ in one judgement — whether the rank under the
//! line passed — which the file cannot make and a sentence cannot spell.

use bevy::prelude::*;
use helixplay_core::fdr::{self, ALPHA, Rule, Stage};
use helixsvg::{Record, Var, Vars};

use crate::copy;
use crate::ink;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Story};
use crate::theme::{self, TEXT, TEXT_DIM, TEXT_SECONDARY};

/// The list, its axis and the answer column are one picture, so one template.
const PAGE: Template = Template::FigureCaption;

/// Where this screen's words and its drawing live.
const DIR: &str = "fdr";

/// Left edge of the log axis, as a power of ten. The figure prints the decades.
const LOG_MIN: f64 = -4.0;
/// Right edge of the log axis, as a power of ten.
const LOG_MAX: f64 = 0.0;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Fdr,
    name: Phrase::asset(DIR, "name"),
    subtitle: Phrase::asset(DIR, "subtitle"),
    tagline: Phrase::asset(DIR, "tagline"),
    template: PAGE,
    category: Category::Probability,
    aliases: &[
        "fdr",
        "bh",
        "benjamini",
        "false-discovery",
        "multiplicity",
        "pvalue",
        "p-values",
    ],
    handout: &[],
};

/// What this screen offers and how it says it.
///
/// The walk — which batch is open, its run, the rebuild after a switch — belongs
/// to [`Story`]; this type holds what is `fdr`'s own: the numbers each tick's
/// sentences and marks talk about.
pub struct Fdr;

/// The open specimen and its run.
pub type State = Story<Fdr>;

impl Model for Fdr {
    type Trace = fdr::Trace;
    type Example = &'static fdr::Example;
    type Plan = Frame;

    const SCENE: Scene = Scene::Fdr;
    const TEMPLATE: Template = PAGE;
    /// The whole screen is `assets/scenes/fdr/figure.hxs`.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Fdr));
    /// The words are files too: the script, the statistics list, the specimen's
    /// own name and question. The shell reads them.
    const ASSETS: Option<&'static str> = Some(DIR);
    /// Two ranks a second: the walk is twenty ticks of one comparison.
    const SPEED: f32 = 2.0;

    fn trace(example: &'static Self::Example) -> fdr::Trace {
        fdr::trace(example)
    }

    /// The figure places its own rows and axis; the page is all this screen asks
    /// the window for.
    fn plan(frame: &Frame, _example: &Self::Example, _trace: &fdr::Trace) -> Frame {
        *frame
    }

    fn timeline_len(trace: &fdr::Trace) -> usize {
        trace.timeline_len()
    }

    /// What this tick's line is about, as the script's own `say.<stage>` key.
    ///
    /// Four acts, and the walk splits in two: the rank under the line either
    /// passed it or did not, and a sentence cannot choose between two endings.
    fn stage(trace: &fdr::Trace, tick: usize) -> Option<&'static str> {
        Some(match trace.stage(tick) {
            Stage::Ask => "ask",
            Stage::Sort => "sort",
            Stage::Walk if trace.step(tick).passes => "walk.pass",
            Stage::Walk => "walk.over",
            Stage::Report => "report",
        })
    }

    /// The run's numbers and the lists its figure repeats over.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        fill(story, tick, lang, vars);
    }
}

/// Which test a row holds at this tick.
///
/// Before the sort the rows are the measurement sheet, in the order the tests
/// came back; after it, row one is the smallest p. The ids changing places is
/// the sort, so a reader sees that ordering the rows did not change a number.
fn test_at(trace: &fdr::Trace, stage: Stage, rank: usize) -> &fdr::Test {
    match stage {
        Stage::Ask => &trace.example.tests[rank - 1],
        _ => trace.test_at(rank),
    }
}

/// A line's ink: one name per colour, the way the figure spells it.
fn word(color: Color) -> Var {
    Var::Word(ink::hex(color))
}

/// Every value this screen spells, in one bag.
///
/// One bag for the sentences the shell says and for the figure, which is
/// compiled against this same bag: a `{rank}` in a line and `$rows:rank` beside
/// a dot are one number under two spellings.
fn fill(story: &Story<Fdr>, tick: usize, lang: Lang, vars: &mut Vars) {
    let trace = &story.trace;
    let example = story.example();
    let step = trace.step(tick);
    let stage = trace.stage(tick);
    let count = trace.count();

    // The batch, and the three lines the axis is read against. `rate` and `flat`
    // are p-values; how many places they print is the figure's `format=p`, so
    // they travel as numbers (§179). The axis's two ends are numbers too: where
    // a p sits between them is `log10`'s, and the figure has it (§180).
    scene_figure::num(vars, "count", count as f64);
    scene_figure::num(vars, "rate", ALPHA);
    scene_figure::num(vars, "flat", trace.bonferroni());
    scene_figure::num(vars, "kept", step.best as f64);
    scene_figure::num(vars, "log_min", LOG_MIN);
    scene_figure::num(vars, "log_span", LOG_MAX - LOG_MIN);

    // What the three rules each keep, and what they cost: the report's numbers.
    let plain = trace.verdict(Rule::Plain);
    let flat = trace.verdict(Rule::Bonferroni);
    let rising = trace.verdict(Rule::Benjamini);
    for (name, value) in [
        ("plain_kept", plain.kept),
        ("flat_kept", flat.kept),
        ("rising_kept", rising.kept),
        ("plain_false", plain.false_discoveries),
        ("flat_missed", flat.missed),
        ("rising_missed", rising.missed),
        ("extra", plain.kept - rising.kept),
    ] {
        scene_figure::num(vars, name, value as f64);
    }

    // The rank under the line, and the two ends of the sorted sheet. The p and
    // the cutoff are numbers; the figure writes them at four places.
    scene_figure::num(vars, "rank", step.examined as f64);
    let now = trace.test_at(step.examined.max(1).min(count));
    scene_figure::text(vars, "id", now.id);
    scene_figure::num(vars, "p", now.p);
    scene_figure::num(vars, "cutoff", step.cutoff);
    let first = trace.test_at(1);
    let last = trace.test_at(count);
    scene_figure::text(vars, "first_id", first.id);
    scene_figure::num(vars, "first_p", first.p);
    scene_figure::text(vars, "last_id", last.id);
    scene_figure::num(vars, "last_p", last.p);

    // The specimen's own question, keyed by its id and quoted whole by
    // `nar.ask` — a sentence quoting a sentence.
    let question = copy::case(DIR, "question", example.id, lang);
    scene_figure::text(vars, "question", question);

    // 图的数据：二十行、每一行的四个字与三样颜色、轴上的点、斜线的两端、
    // 两块底。图放在哪里由它自己算，这里只说它们是什么。
    let rows: Vec<Record> = (1..=count)
        .map(|rank| row(trace, stage, step, rank, lang))
        .collect();
    vars.insert("rows".to_owned(), Var::Records(rows));

    // The rising line, one segment per pair of neighbouring ranks: it starts on
    // the flat cutoff and ends on alpha, which is why the two dotted lines are
    // its two ends rather than two other rules. A segment carries the two
    // cutoffs; where they fall on the axis is the figure's logarithm.
    let risers: Vec<Record> = (1..count)
        .map(|rank| {
            [
                ("r1", Var::Num(rank as f64)),
                ("c1", Var::Num(trace.cutoff_at(rank))),
                ("r2", Var::Num((rank + 1) as f64)),
                ("c2", Var::Num(trace.cutoff_at(rank + 1))),
            ]
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value))
            .collect()
        })
        .collect();
    vars.insert("risers".to_owned(), Var::Records(risers));

    // The two bands: the block over the rows the list keeps, and the band over
    // the rank being tried. Which of them is drawn is a judgement, so it is an
    // opacity here: zero is "not on this tick" in a language without conditions.
    let kept = step.best;
    scene_figure::num(vars, "kept_alpha", if kept == 0 { 0.0 } else { 0.07 });
    scene_figure::num(
        vars,
        "cursor",
        if stage == Stage::Walk {
            step.examined as f64
        } else {
            0.0
        },
    );
    scene_figure::num(
        vars,
        "cursor_alpha",
        if stage == Stage::Walk { 0.9 } else { 0.0 },
    );

    // The closing line: the accounting's verdict, and only then.
    let case = if example.real() == 0 { "none" } else { "some" };
    let closing = if stage == Stage::Report {
        copy::say_case(DIR, "closing", case, lang, vars)
    } else {
        String::new()
    };
    scene_figure::text(vars, "closing", &closing);
}

/// One row of the list: its rank, its test, its p, where the dot sits, the
/// ground truth once the report is in, and the four inks they are drawn in.
///
/// The inks are the run's judgement, and every one of them is a case the copy
/// file does not see: the row under the line is the reading colour, the rows the
/// list keeps are the accent, a real row the list dropped is warm, and a false
/// discovery is red. They arrive as `#rrggbb` because a figure can name a
/// palette colour but cannot choose between four.
fn row(
    trace: &fdr::Trace,
    stage: Stage,
    step: &fdr::Step,
    rank: usize,
    lang: Lang,
) -> Record {
    let test = test_at(trace, stage, rank);
    let inside = rank <= step.best;
    let examined = stage == Stage::Walk && rank == step.examined;
    let rank_ink = if examined {
        TEXT
    } else if inside {
        theme::ACCENT
    } else {
        TEXT_DIM
    };
    let id_ink = if examined {
        TEXT
    } else if inside && stage != Stage::Ask {
        TEXT_SECONDARY
    } else {
        TEXT_DIM
    };
    let p_ink = if examined { theme::WARM } else { TEXT_DIM };
    let dot_ink = match stage {
        Stage::Ask | Stage::Sort => TEXT_SECONDARY,
        Stage::Walk if inside => theme::ACCENT,
        Stage::Walk => TEXT_DIM,
        Stage::Report => match (inside, test.real) {
            // Kept and real: the list earned this row.
            (true, true) => theme::MATCH,
            // Kept and noise: the false discovery, in red.
            (true, false) => theme::MISS,
            // Real and dropped: what the list left out.
            (false, true) => theme::WARM,
            (false, false) => TEXT_DIM,
        },
    };
    let truth = if stage == Stage::Report {
        copy::case(DIR, "truth", if test.real { "real" } else { "null" }, lang)
    } else {
        ""
    };
    let truth_ink = if stage == Stage::Report && test.real {
        theme::MATCH
    } else {
        theme::MISS
    };
    [
        ("rank", Var::Num(rank as f64)),
        ("id", Var::Text(test.id.to_owned())),
        ("p", Var::Num(test.p)),
        ("rank_ink", word(rank_ink)),
        ("id_ink", word(id_ink)),
        ("p_ink", word(p_ink)),
        ("dot_ink", word(dot_ink)),
        ("truth", Var::Text(truth.to_owned())),
        ("truth_ink", word(truth_ink)),
    ]
    .into_iter()
    .map(|(name, value)| (name.to_owned(), value))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::cli::Options;
    use crate::scene::Driver;
    use crate::scene_phase::Phase;
    use crate::scene_reel::Still;
    use crate::scene_script;

    /// Every stage the script can reach, as `say.<stage>` names them.
    const STAGES: [&str; 5] = ["ask", "sort", "walk.pass", "walk.over", "report"];

    /// One specimen open, its run built.
    fn state_for(id: &str) -> State {
        let mut state = State::new(&Options::default());
        assert!(state.select_example(id), "{id}");
        state
    }

    /// One tick's whole picture, exactly as the viewer's default paint makes it.
    fn still(state: &State, tick: usize, lang: Lang) -> Still {
        Still::of(scene_figure::compile(DIR, &Fdr::vars(state, tick, lang)))
    }

    /// Every word on a still, in drawing order.
    fn words(still: &Still) -> Vec<String> {
        still
            .labels
            .iter()
            .map(|label| label.text.clone())
            .collect()
    }

    #[test]
    fn the_rows_hold_the_batch_then_the_sorted_batch() {
        let state = state_for("fdr-panel");
        let trace = &state.trace;
        // The measurement sheet keeps the order the tests came back in.
        assert_eq!(
            test_at(trace, Stage::Ask, 1).id,
            fdr::EXAMPLES[0].tests[0].id
        );
        // After the sort row one is the smallest p, whatever its id was.
        assert_eq!(test_at(trace, Stage::Sort, 1).id, "G01");
        assert_eq!(test_at(trace, Stage::Sort, 20).id, "G06");
    }

    #[test]
    fn sorting_moves_the_dots_but_not_the_p_values() {
        let state = state_for("fdr-panel");
        let trace = &state.trace;
        let mut before: Vec<f64> = (1..=trace.count())
            .map(|rank| test_at(trace, Stage::Ask, rank).p)
            .collect();
        let mut after: Vec<f64> = (1..=trace.count())
            .map(|rank| test_at(trace, Stage::Sort, rank).p)
            .collect();
        before.sort_by(f64::total_cmp);
        after.sort_by(f64::total_cmp);
        assert_eq!(before, after, "the same twenty p-values, in another order");
    }

    /// 轴上的二十个点：小 p 在左，大 p 在右，一行一个。
    ///
    /// The position used to be `axis_fraction`, the one logarithm the scene
    /// owned; the file does it now, so the test asks the drawing (§180).
    #[test]
    fn the_axis_puts_small_p_on_the_left() {
        let state = state_for("fdr-panel");
        // Tick one is the sorted sheet: rank one carries the smallest p.
        let figure = scene_figure::compile(DIR, &Fdr::vars(&state, 1, Lang::Zh));
        let mut dots: Vec<(f32, f32)> = figure
            .items
            .iter()
            .filter_map(|item| match item {
                // The dots are the only eight-pixel squares; the two bands are
                // the width of the plot.
                helixsvg::Item::Rect { min, max, .. }
                    if (max.x - min.x - 8.0).abs() < 0.01 =>
                {
                    Some(((min.x + max.x) * 0.5, (min.y + max.y) * 0.5))
                }
                _ => None,
            })
            .collect();
        assert_eq!(dots.len(), state.trace.count(), "one dot per row");
        // Rows run top to bottom, and the sorted p-values run small to large:
        // the dots must keep that order left to right.
        dots.sort_by(|a, b| b.1.total_cmp(&a.1));
        for pair in dots.windows(2) {
            assert!(
                pair[1].0 >= pair[0].0 - 0.01,
                "a dot at {} sits left of one at {}",
                pair[1].0,
                pair[0].0
            );
        }
    }

    /// The whole table — rows, dots, cutoffs, rising line, the three foot lines
    /// — is `assets/scenes/fdr/figure.hxs`, and this is the contract between the
    /// two halves: the file asks for names, the scene supplies them.
    #[test]
    fn the_whole_list_is_a_figure_the_scene_can_fill() {
        let state = state_for("fdr-panel");
        for lang in [Lang::Zh, Lang::En] {
            let figure = scene_figure::compile(DIR, &Fdr::vars(&state, 0, lang));
            let texts: Vec<&str> = figure
                .items
                .iter()
                .filter_map(|item| match item {
                    helixsvg::Item::Text { text, .. } => Some(text.as_str()),
                    _ => None,
                })
                .collect();
            // The measurement sheet, in the order the tests came back.
            assert!(texts.contains(&"G01"), "{texts:?}");
            assert!(texts.contains(&"G20"), "{texts:?}");
            // The four column headings, and the ruler's five decades.
            for key in ["rank_head", "test_head", "p_head", "truth_head"] {
                let word = copy::lookup(DIR, key, lang).expect("a key the figure reads");
                assert!(texts.contains(&word), "{key} in {lang:?}: {texts:?}");
            }
            for decade in ["1e-4", "1e-3", "1e-2", "1e-1", "1e0"] {
                assert!(texts.contains(&decade), "{decade} missing: {texts:?}");
            }
            // The two cutoffs, named where they cross the axis: 0.05 and its
            // twentieth, printed at four places by `format=p`.
            assert!(texts.contains(&"0.0025"), "flat cutoff: {texts:?}");
            assert!(texts.contains(&"0.05"), "alpha");
            // Twenty dots, and the two bands behind them.
            let rects = figure
                .items
                .iter()
                .filter(|item| matches!(item, helixsvg::Item::Rect { .. }))
                .count();
            assert_eq!(rects, state.trace.count() + 2, "{lang:?}");
            // One segment fewer than there are rows: the line joins neighbours.
            let lines = figure
                .items
                .iter()
                .filter(|item| matches!(item, helixsvg::Item::Line { .. }))
                .count();
            assert_eq!(lines, (state.trace.count() - 1) + 2 * state.trace.count());
        }
    }

    /// The last line is the answer, so it is not on screen before the report.
    #[test]
    fn the_closing_line_waits_for_the_report() {
        let state = state_for("fdr-panel");
        let last = state.timeline_len() - 1;
        for tick in 0..last {
            let words = words(&still(&state, tick, Lang::Zh));
            assert!(
                !words.iter().any(|word| word.contains("斜线收下")),
                "tick {tick} prints the verdict early"
            );
        }
        let words = words(&still(&state, last, Lang::Zh));
        assert!(
            words.iter().any(|word| word.contains("斜线收下")),
            "{words:?}"
        );
    }

    /// Every sentence this screen can say, on every tick, in both languages.
    ///
    /// A coverage test, not a spelling test: a template with a hole the bag
    /// never fills panics in `copy::say`, and the figure panics on a name it was
    /// not given — both would otherwise be a blank line on one tick.
    #[test]
    fn every_sentence_renders_on_every_tick() {
        for example in fdr::EXAMPLES {
            let state = state_for(example.id);
            for tick in 0..state.timeline_len() {
                for lang in [Lang::Zh, Lang::En] {
                    let rows = Fdr::stats(&state, tick, lang);
                    assert_eq!(rows.len(), 4, "{}: {tick} in {lang:?}", example.id);
                    assert!(
                        rows.iter().all(|row| !row.trim().is_empty()),
                        "{}: a blank row at {tick} in {lang:?}",
                        example.id
                    );
                    assert!(
                        !Fdr::narration(&state, tick, lang).trim().is_empty(),
                        "{}: a blank line at {tick} in {lang:?}",
                        example.id
                    );
                    // The picture carries the two foot lines, so compiling it is
                    // the check that they are there, with their holes filled: one
                    // word per column heading, ruler mark, row cell and foot line,
                    // and nothing blank in the band under the list.
                    let still = still(&state, tick, lang);
                    let words = words(&still);
                    assert_eq!(
                        words.len(),
                        15 + 4 * example.count(),
                        "{} at {tick} in {lang:?}",
                        example.id
                    );
                    let foot = &words[words.len() - 3..];
                    assert!(
                        !foot[0].trim().is_empty() && !foot[1].trim().is_empty(),
                        "{}: a blank foot line at {tick} in {lang:?}",
                        example.id
                    );
                }
            }
        }
    }

    /// The stage is what the tick did, and the walk's two endings are two
    /// sentences: a rank under the line and a rank over it say different things.
    #[test]
    fn the_stage_is_what_the_tick_did() {
        let state = state_for("fdr-panel");
        let stage = |tick: usize| Fdr::stage(&state.trace, tick);
        assert_eq!(stage(0), Some("ask"));
        assert_eq!(stage(1), Some("sort"));
        let mut passed = 0;
        let mut over = 0;
        for tick in 2..state.timeline_len() - 1 {
            match stage(tick) {
                Some("walk.pass") => passed += 1,
                Some("walk.over") => over += 1,
                other => panic!("tick {tick}: {other:?}"),
            }
        }
        assert!(passed > 0, "no rank ever sits under the line");
        assert!(over > 0, "every rank passes: nothing to choose between");
        assert_eq!(stage(state.timeline_len() - 1), Some("report"));
    }

    /// Every stage names a line, a list and a phase; the phase table is the
    /// copy file's, so a typo there is a missing phase rather than a wrong one.
    #[test]
    fn every_stage_names_a_line_and_a_phase() {
        for stage in STAGES {
            for lang in [Lang::Zh, Lang::En] {
                for part in ["nar", "strip", "note"] {
                    let key = scene_script::part(DIR, stage, part);
                    assert!(
                        copy::lookup(DIR, key, lang).is_some(),
                        "say.{stage}: `{part}={key}` is not a line in {lang:?}"
                    );
                }
                let stat = scene_script::part(DIR, stage, "stat");
                assert_eq!(copy::items(DIR, stat).len(), 4, "{stage}");
            }
            copy::phase(DIR, stage);
        }
    }

    /// The statistics count the batch and the list; the list's size is the run's
    /// judgement, so it moves with the walk.
    #[test]
    fn the_statistics_count_the_batch_and_the_list() {
        let state = state_for("fdr-panel");
        let rows = Fdr::stats(&state, 0, Lang::Zh);
        assert_eq!(rows[0], "检验 20");
        assert_eq!(rows[1], "每次 0.05");
        assert_eq!(rows[2], "平线 0.0025");
        assert_eq!(rows[3], "收下 0/20");
        let end = Fdr::stats(&state, state.timeline_len() - 1, Lang::Zh);
        assert_eq!(end[3], "收下 6/20");
        assert_eq!(Fdr::stats(&state, 0, Lang::En)[3], "kept 0/20");
    }

    /// The phases follow the stages, and the two middle ones share a phase.
    #[test]
    fn the_phases_follow_the_stages() {
        let state = state_for("fdr-panel");
        assert_eq!(state.phase(0), Phase::Order);
        assert_eq!(state.phase(1), Phase::Order);
        assert_eq!(state.phase(2), Phase::Test);
        assert_eq!(state.phase(state.timeline_len() - 1), Phase::Test);
    }

    /// A specimen's name and question are the copy file's, keyed by its id.
    #[test]
    fn every_specimen_is_named_and_asked_by_the_copy_file() {
        for example in fdr::EXAMPLES {
            for lang in [Lang::Zh, Lang::En] {
                assert!(
                    !Fdr::name(example, lang).trim().is_empty(),
                    "{}",
                    example.id
                );
                assert!(
                    !copy::case(DIR, "question", example.id, lang)
                        .trim()
                        .is_empty(),
                    "{} in {lang:?}",
                    example.id
                );
            }
        }
        assert_eq!(Fdr::name(&fdr::EXAMPLES[0], Lang::Zh), "八个真变");
        assert_eq!(Fdr::name(&fdr::EXAMPLES[1], Lang::En), "nothing happened");
    }

    /// The two batches say different things at the end: one has real changes to
    /// keep, the other has nothing and says so.
    #[test]
    fn the_two_batches_say_different_things_at_the_end() {
        let first = state_for("fdr-panel");
        let second = state_for("fdr-null");
        let one = closing(&first);
        let two = closing(&second);
        assert_ne!(one, two);
        assert!(two.contains("一个基因都没变"), "{two}");
        assert!(one.contains("斜线收下"), "{one}");
    }

    /// The closing line the last tick of a run draws: the last word of the file.
    fn closing(state: &State) -> String {
        let last = state.timeline_len() - 1;
        let figure = scene_figure::compile(DIR, &Fdr::vars(state, last, Lang::Zh));
        figure
            .items
            .iter()
            .filter_map(|item| match item {
                helixsvg::Item::Text { text, .. } => Some(text.clone()),
                _ => None,
            })
            .next_back()
            .unwrap_or_default()
    }

    /// A tick moves the picture, and the same tick twice is the same picture.
    #[test]
    fn a_tick_moves_the_picture() {
        let state = state_for("fdr-panel");
        let end = state.timeline_len() - 1;
        assert_ne!(
            words(&still(&state, 0, Lang::Zh)),
            words(&still(&state, end, Lang::Zh))
        );
        assert_eq!(
            words(&still(&state, 0, Lang::Zh)),
            words(&still(&state, 0, Lang::Zh))
        );
    }

    /// The scene's fixed words are the copy file's, and the handout is three
    /// paragraphs long.
    #[test]
    fn every_string_this_scene_asks_for_is_in_its_files() {
        for phrase in [META.name, META.subtitle, META.tagline] {
            assert!(phrase.is_asset(), "fdr's copy lives in assets/scenes/fdr");
            for lang in [Lang::Zh, Lang::En] {
                assert!(phrase.resolved(lang).is_some(), "a key is missing");
            }
        }
        let handout = crate::copy::handout(Scene::Fdr).expect("fdr is registered");
        assert_eq!(handout.len(), 3, "three paragraphs");
    }

    /// The screen's own heading is one word of the file, with no hole in it.
    #[test]
    fn the_heading_and_the_truth_words_are_the_file_s() {
        for lang in [Lang::Zh, Lang::En] {
            for key in ["heading", "truth.real", "truth.null"] {
                assert!(copy::lookup(DIR, key, lang).is_some(), "{key} in {lang:?}");
            }
        }
        assert_eq!(copy::case(DIR, "truth", "real", Lang::Zh), "真");
        assert_eq!(copy::case(DIR, "truth", "null", Lang::En), "null");
    }
}
