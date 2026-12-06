//! Linkage: three loci on one chromosome, a hundred gametes, and the arithmetic
//! that stops two recombination fractions from being added.
//!
//! The top half is the chromosome: two intervals, and one diamond per crossover
//! in ten gametes, so the section that recombines more often carries more
//! diamonds. Under it sit the four gamete classes, each drawn as two segments -
//! the left interval and the right one - coloured wherever a crossover fell.
//!
//! The right half is the derivation, one line per tick: the two fractions, the
//! sum that exceeds one half, the outer count with the doubles taken out twice,
//! the same answer through Haldane's map, and the LOD that says whether the
//! sample is worth those decimals.
//!
//! The picture is `assets/scenes/linkage/figure.hxs`, whole: where the
//! chromosome starts and ends, where the derivation column begins, how tall a
//! row is. The file reads those out of the page's slots itself, so this scene
//! hands over no coordinate - only the run (which classes are counted, which
//! interval is being estimated, how many diamonds each interval carries and
//! where they sit, which lines of the derivation have arrived, what each one
//! says).
//!
//! Every line of the derivation is a sentence of the copy file, holes and all:
//! `step.0: 区间一的重组率 = ({recom_first:0} + {doubles:0}) / {total:0} = …`.
//! Which sentence a line gets is the data's business, and only one of them
//! forks - the sum either clears one half or it does not, and the wording that
//! works for 0.600 would be a lie at 0.200. So the stage carries the case
//! (`report.over` / `report.under`), and `stage.phase` folds the nine names
//! back into four phases.
//!
//! A line that has not arrived yet is not a blank line: the step list is a run
//! of records, and a run with three entries draws three lines. That is why
//! `step_key` exists at all - the picture counts its own lines.

use bevy::prelude::*;
use helixplay_core::linkage::{self, BOTH, FIRST_ONLY, SECOND_ONLY, Stage};
use helixsvg::{Record, Var, Vars};

use crate::copy;
use crate::ink;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Story};
use crate::theme;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Linkage,
    name: Phrase::asset(DIR, "name"),
    subtitle: Phrase::asset(DIR, "subtitle"),
    tagline: Phrase::asset(DIR, "tagline"),
    template: PAGE,
    category: Category::Population,
    aliases: &["linkage", "recombination", "haldane", "lod", "chiasma"],
    // Empty: the paragraphs are `handout.1`.. in the copy file, and
    // `Scene::handout` reads them from there.
    handout: &[],
};

/// This screen's copy and figure directory, `assets/scenes/linkage/`.
const DIR: &str = "linkage";

/// The chromosome and its classes on the left, the derivation on the right, and
/// the template's own three footer lines under both. A `Figure` keeps no room
/// for those lines, and this screen has all three.
const PAGE: Template = Template::FigureCaption;

/// The four classes, in the order the counts land: the copy file's keys.
const CLASS_KEYS: [&str; 4] = [
    "class.parental",
    "class.first",
    "class.second",
    "class.both",
];

/// Marks the drawing on this screen.
pub struct Linkage;

/// The open specimen and its run.
pub type State = Story<Linkage>;

impl Model for Linkage {
    type Trace = linkage::Trace;
    type Example = &'static linkage::Example;
    type Plan = Frame;

    const SCENE: Scene = Scene::Linkage;
    const TEMPLATE: Template = PAGE;
    /// The whole screen is `assets/scenes/linkage/figure.hxs`, so nothing is
    /// painted here.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Linkage));
    /// The words are files too: the stage's line, the six steps, the statistics
    /// panel's four rows, the specimens' own questions.
    const ASSETS: Option<&'static str> = Some(DIR);

    fn trace(example: &'static Self::Example) -> linkage::Trace {
        linkage::trace(example)
    }

    /// The figure places its own columns; the page is all this screen asks the
    /// window for.
    fn plan(frame: &Frame, _example: &Self::Example, _trace: &linkage::Trace) -> Frame {
        *frame
    }

    fn timeline_len(trace: &linkage::Trace) -> usize {
        trace.timeline_len()
    }

    const SPEED: f32 = 2.0;

    /// Which case `tick` fell into, as the script's own `say.<stage>` key.
    ///
    /// Three of the estimates and the two conversions each say something else,
    /// so they are three names and two names; the ending forks once, on whether
    /// the naive sum clears one half. Naming the case puts the choice in the
    /// file - the scene only decides which case this is.
    fn stage(trace: &linkage::Trace, tick: usize) -> Option<&'static str> {
        Some(match trace.stage(tick) {
            Stage::Ask => "ask",
            Stage::Count => "count",
            Stage::Estimate => match trace.step(tick).estimate.unwrap_or(2) {
                0 => "estimate.first",
                1 => "estimate.second",
                _ => "estimate.pair",
            },
            Stage::Convert => match trace.step(tick).convert.unwrap_or(1) {
                0 => "convert.map",
                _ => "convert.lod",
            },
            Stage::Report => {
                if trace.naive() > 0.5 {
                    "report.over"
                } else {
                    "report.under"
                }
            }
        })
    }

    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        fill(story, tick, lang, vars);
    }
}

/// A static line of this screen's copy file.
fn word(dir: &str, key: &str, lang: Lang) -> String {
    copy::lookup(dir, key, lang)
        .unwrap_or_else(|| panic!("assets/scenes/{dir}/copy.zh.txt: no `{key}`"))
        .to_owned()
}

/// How far the derivation has got: one step per revealed line.
fn progress(trace: &linkage::Trace, tick: usize) -> usize {
    match trace.stage(tick) {
        Stage::Ask | Stage::Count => 0,
        Stage::Estimate => 1 + trace.step(tick).estimate.unwrap_or(0),
        Stage::Convert => 4 + trace.step(tick).convert.unwrap_or(0),
        Stage::Report => 6,
    }
}

/// The copy key of one line of the derivation.
///
/// Only the third line forks, and it forks on the data rather than on the tick:
/// a sum over one half is one sentence, a sum under it another.
fn step_key(trace: &linkage::Trace, line: usize) -> &'static str {
    match line {
        0 => "step.0",
        1 => "step.1",
        2 if trace.naive() > 0.5 => "step.2.over",
        2 => "step.2.under",
        3 => "step.3",
        4 => "step.4",
        _ => "step.5",
    }
}

/// How many diamonds an interval of `theta` carries: one per ten gametes.
fn marks(theta: f64) -> usize {
    ((theta * 10.0).round() as usize).clamp(1, 9)
}

/// One named part of this tick's line, or the empty string when the tick's slot
/// leaves it out.
fn part(
    story: &Story<Linkage>,
    tick: usize,
    name: &str,
    lang: Lang,
    vars: &Vars,
) -> String {
    let Some(stage) = Linkage::stage(&story.trace, tick) else {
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

/// Every value this screen spells, in one bag.
///
/// Read by the sentences the shell says and by the figure, which is compiled
/// against this same bag: a `{theta_first:.3}` in a line and the `0.300` in the
/// derivation are one number under one spelling. What the drawing gets is its
/// data - the four classes with their inks, the eight segments, the diamonds,
/// the lines that have arrived - and no coordinate.
fn fill(story: &Story<Linkage>, tick: usize, lang: Lang, vars: &mut Vars) {
    let example = *story.example();
    let trace = &story.trace;
    let step = trace.step(tick);
    let total = example.total();
    let class = step.class;

    // The numbers the sentences and the steps read.
    scene_figure::num(vars, "total", f64::from(total));
    scene_figure::num(vars, "theta_first", trace.theta_first());
    scene_figure::num(vars, "theta_second", trace.theta_second());
    scene_figure::num(vars, "naive", trace.naive());
    scene_figure::num(vars, "theta_outer", trace.theta_outer());
    scene_figure::num(vars, "recom_first", f64::from(trace.recombinant_first()));
    scene_figure::num(vars, "recom_second", f64::from(trace.recombinant_second()));
    scene_figure::num(vars, "recom_outer", f64::from(trace.recombinant_outer()));
    scene_figure::num(vars, "first_only", f64::from(trace.class(FIRST_ONLY)));
    scene_figure::num(vars, "second_only", f64::from(trace.class(SECOND_ONLY)));
    scene_figure::num(vars, "doubles", f64::from(trace.class(BOTH)));
    scene_figure::num(
        vars,
        "distance_first",
        linkage::Trace::distance(trace.theta_first()),
    );
    scene_figure::num(
        vars,
        "distance_second",
        linkage::Trace::distance(trace.theta_second()),
    );
    scene_figure::num(vars, "distance_sum", trace.distance_sum());
    scene_figure::num(vars, "theta_mapped", trace.theta_mapped());
    scene_figure::num(vars, "lod", trace.lod());
    scene_figure::num(vars, "gap", trace.naive() - trace.theta_outer());
    scene_figure::num(
        vars,
        "class_count",
        f64::from(class.map_or(example.classes[0], |index| example.classes[index])),
    );

    // The specimen's own question, and the class under the cursor: lines of the
    // copy file keyed by an id, read through the same bag.
    let question = copy::say_case(DIR, "question", example.id, lang, vars);
    scene_figure::text(vars, "question", &question);
    let class_name =
        class.map_or_else(String::new, |index| word(DIR, CLASS_KEYS[index], lang));
    scene_figure::text(vars, "class_name", &class_name);

    // The two headings. They have spaces in them, so they are lines rather than
    // `$copy:` words - the figure splits a word on spaces.
    for (name, key) in [("head_line", "head"), ("step_head", "step_head")] {
        let line = word(DIR, key, lang);
        scene_figure::text(vars, name, &line);
    }

    // The three locus letters and the two interval names.
    vars.insert(
        "loci".to_owned(),
        Var::Texts(vec!["A".to_owned(), "B".to_owned(), "C".to_owned()]),
    );
    vars.insert(
        "intervals".to_owned(),
        Var::Texts(vec![
            word(DIR, "interval.1", lang),
            word(DIR, "interval.2", lang),
        ]),
    );

    // One record per class: its name, its count (blank until counted), and the
    // two inks - the row under the cursor is the bright one.
    let mut classes = Vec::with_capacity(4);
    for (index, key) in CLASS_KEYS.iter().enumerate() {
        let counted = step.counted > index;
        let name_ink = if class == Some(index) {
            theme::TEXT
        } else if counted {
            theme::TEXT_SECONDARY
        } else {
            theme::TEXT_DIM
        };
        let count_ink = if class == Some(index) {
            theme::TEXT
        } else {
            theme::TEXT_SECONDARY
        };
        classes.push(record([
            ("name", Var::Text(word(DIR, key, lang))),
            (
                "count",
                Var::Text(if counted {
                    example.classes[index].to_string()
                } else {
                    String::new()
                }),
            ),
            ("name_ink", Var::Word(ink::hex(name_ink))),
            ("count_ink", Var::Word(ink::hex(count_ink))),
        ]));
    }
    vars.insert("classes".to_owned(), Var::Records(classes));

    // One record per segment of a gamete glyph: which class, which interval,
    // which ink. A class not yet counted is barely there; a counted one is warm
    // where its crossover fell and grey where it did not.
    let mut segments = Vec::with_capacity(8);
    for index in 0..4 {
        let counted = step.counted > index;
        for interval in 0..2 {
            let lit = matches!(
                (index, interval),
                (FIRST_ONLY, 0) | (SECOND_ONLY, 1) | (BOTH, _)
            );
            let colour = if !counted {
                theme::GAP.with_alpha(0.18)
            } else if lit {
                theme::WARM
            } else {
                theme::GAP.with_alpha(0.55)
            };
            segments.push(record([
                ("class", Var::Num(index as f64)),
                ("interval", Var::Num(interval as f64)),
                ("ink", Var::Word(ink::hex(colour))),
            ]));
        }
    }
    vars.insert("segments".to_owned(), Var::Records(segments));

    // The interval being estimated, or the whole pair while the map is walked:
    // one faint band per side, present only when that side is the subject.
    let mut stretches = Vec::with_capacity(2);
    for side in 0..2 {
        let on = step.estimate == Some(side) || step.convert.is_some();
        stretches.push(record([
            ("side", Var::Num(side as f64)),
            ("has", Var::Num(if on { 1.0 } else { 0.0 })),
        ]));
    }
    vars.insert("stretches".to_owned(), Var::Records(stretches));

    // The diamonds: one per crossover in ten gametes, spread across its
    // interval. The interval being estimated carries them warm.
    let mut diamonds = Vec::new();
    for interval in 0..2 {
        let theta = if interval == 0 {
            trace.theta_first()
        } else {
            trace.theta_second()
        };
        let count = marks(theta);
        let colour = if step.estimate == Some(interval) {
            theme::WARM
        } else {
            theme::WARM.with_alpha(0.45)
        };
        for mark in 0..count {
            let at = interval as f64 + (mark as f64 + 0.5) / count as f64;
            diamonds.push(record([
                ("at", Var::Num(at)),
                ("ink", Var::Word(ink::hex(colour))),
            ]));
        }
    }
    vars.insert("marks".to_owned(), Var::Records(diamonds));

    // The derivation: only the lines that have arrived. The line being worked
    // on is the bright one, and Haldane's line keeps the accent.
    let shown = progress(trace, tick);
    let mut steps = Vec::with_capacity(shown);
    for line in 0..shown {
        let text = copy::say(DIR, step_key(trace, line), lang, vars);
        let current = match (trace.stage(tick), step.estimate, step.convert) {
            (Stage::Estimate, Some(which), _) => line == which,
            (Stage::Convert, _, Some(0)) => line == 4,
            (Stage::Convert, _, Some(1)) => line == 5,
            _ => false,
        };
        let colour = if current {
            theme::TEXT
        } else if line == 4 {
            theme::ACCENT
        } else {
            theme::TEXT_SECONDARY
        };
        steps.push(record([
            ("text", Var::Text(text)),
            ("ink", Var::Word(ink::hex(colour))),
        ]));
    }
    vars.insert("steps".to_owned(), Var::Records(steps));

    // The band over the class under the cursor, and whether there is one.
    vars.insert(
        "cursor_row".to_owned(),
        Var::Num(class.map_or(0.0, |index| index as f64)),
    );
    vars.insert(
        "cursor_has".to_owned(),
        Var::Num(if class.is_some() { 1.0 } else { 0.0 }),
    );

    // The three footer lines. A tick may have none of them: the closing only
    // appears on the last tick, the rest every tick. A missing slot is a blank
    // line rather than a panic.
    scene_figure::text(vars, "strip", &part(story, tick, "strip", lang, vars));
    scene_figure::text(vars, "note", &part(story, tick, "note", lang, vars));
    scene_figure::text(vars, "closing", &part(story, tick, "closing", lang, vars));
}

#[cfg(test)]
mod tests {
    use super::*;
    use helixplay_core::linkage::EXAMPLES;

    use crate::cli::Options;
    use crate::scene::Driver;
    use crate::scene_reel::Still;

    fn state(index: usize) -> State {
        let mut state = State::new(&Options::default());
        state.index = index;
        state.rebuild();
        state
    }

    /// One tick's numbers, without the page, the panels or the words: what
    /// `linkage` itself puts in the bag.
    fn bag(state: &State, tick: usize, lang: Lang) -> Vars {
        let mut vars = Vars::new();
        Linkage::facts(state, tick, lang, &mut vars);
        vars
    }

    /// A line the bag holds, as the figure would print it.
    fn text(vars: &Vars, name: &str) -> String {
        match vars.get(name) {
            Some(Var::Text(text)) | Some(Var::Word(text)) => text.clone(),
            other => panic!("`{name}` is {other:?}, not a line"),
        }
    }

    /// The derivation's lines, in reading order.
    fn steps(vars: &Vars) -> Vec<String> {
        match vars.get("steps") {
            Some(Var::Records(rows)) => rows
                .iter()
                .map(|row| match row.get("text") {
                    Some(Var::Text(text)) => text.clone(),
                    other => panic!("a step is {other:?}"),
                })
                .collect(),
            other => panic!("`steps` is {other:?}, not records"),
        }
    }

    /// This tick's whole figure: the page's slots, the words and the drawing,
    /// compiled exactly as the screen compiles it.
    fn figure(state: &State, tick: usize, lang: Lang) -> helixsvg::Figure {
        scene_figure::compile(DIR, &Linkage::vars(state, tick, lang))
    }

    #[test]
    fn the_derivation_arrives_one_line_at_a_time() {
        let state = state(0);
        assert!(steps(&bag(&state, 0, Lang::Zh)).is_empty());
        assert!(steps(&bag(&state, 4, Lang::Zh)).is_empty());
        assert_eq!(steps(&bag(&state, 5, Lang::Zh)).len(), 1);
        assert!(steps(&bag(&state, 5, Lang::Zh))[0].contains("0.300"));
        // The second line and the impossible sum arrive together.
        let two = steps(&bag(&state, 6, Lang::Zh));
        assert_eq!(two.len(), 2);
        assert!(two[1].contains("0.300"));
        let three = steps(&bag(&state, 7, Lang::Zh));
        assert_eq!(three.len(), 3);
        assert!(three[2].contains("0.600"));
        let four = steps(&bag(&state, 8, Lang::Zh));
        assert_eq!(four.len(), 4);
        assert!(four[3].contains("0.420"));
        let five = steps(&bag(&state, 9, Lang::Zh));
        assert!(five[4].contains("0.916"));
        let six = steps(&bag(&state, 10, Lang::Zh));
        assert_eq!(six.len(), 6);
        assert!(six[5].contains("3.57"));
    }

    #[test]
    fn every_tick_has_a_line_a_note_and_a_narration() {
        for (index, example) in EXAMPLES.iter().enumerate() {
            let state = state(index);
            for tick in 0..state.trace.timeline_len() {
                for lang in [Lang::Zh, Lang::En] {
                    assert!(
                        !state.narration(tick, lang).trim().is_empty(),
                        "{}: narration {tick} in {lang:?}",
                        example.id
                    );
                    let vars = bag(&state, tick, lang);
                    assert!(
                        !text(&vars, "strip").trim().is_empty(),
                        "{}: strip {tick} in {lang:?}",
                        example.id
                    );
                    assert!(
                        !text(&vars, "note").trim().is_empty(),
                        "{}: note {tick} in {lang:?}",
                        example.id
                    );
                }
            }
        }
    }

    #[test]
    fn the_closing_line_carries_both_answers() {
        let state = state(0);
        let last = state.trace.timeline_len() - 1;
        let closing = text(&bag(&state, last, Lang::Zh), "closing");
        assert!(closing.contains("0.600"), "{closing}");
        assert!(closing.contains("0.420"), "{closing}");
        assert!(closing.contains("3.57"), "{closing}");
    }

    #[test]
    fn the_cursor_walks_the_four_classes_then_leaves_the_rows() {
        let state = state(0);
        let trace = &state.trace;
        assert_eq!(trace.step(1).class, Some(0));
        assert_eq!(trace.step(4).class, Some(3));
        assert_eq!(trace.step(5).class, None);
    }

    #[test]
    fn the_phases_follow_the_acts() {
        let state = state(0);
        assert_eq!(state.phase(0), crate::scene::Phase::Test);
        assert_eq!(state.phase(1), crate::scene::Phase::Count);
        assert_eq!(state.phase(5), crate::scene::Phase::Ratio);
        assert_eq!(state.phase(8), crate::scene::Phase::Convert);
        assert_eq!(state.phase(10), crate::scene::Phase::Test);
    }

    #[test]
    fn the_statistics_carry_both_fractions_and_the_lod() {
        let state = state(0);
        let rows = state.stats(0, Lang::Zh);
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0], "配子 100");
        assert_eq!(rows[1], "区间一 0.300");
        assert_eq!(rows[2], "区间二 0.300");
        assert_eq!(rows[3], "LOD 3.57");
    }

    #[test]
    fn the_diamonds_follow_the_recombination_fraction() {
        assert_eq!(marks(0.30), 3);
        assert_eq!(marks(0.10), 1);
        assert_eq!(marks(0.0), 1);
        assert_eq!(marks(0.95), 9);
    }

    #[test]
    fn the_close_case_never_calls_the_sum_impossible() {
        // 0.200 is a perfectly good probability, so the wording that works for
        // 0.600 would be a lie here - the sum is wrong, not impossible.
        let state = state(1);
        let last = state.trace.timeline_len() - 1;
        let closing = text(&bag(&state, last, Lang::Zh), "closing");
        assert!(!closing.contains("不可能"), "{closing}");
        assert!(closing.contains("0.180"), "{closing}");
        let line = &steps(&bag(&state, 7, Lang::Zh))[2];
        assert!(!line.contains("越过 1/2"), "{line}");
        assert!(line.contains("0.200"), "{line}");
    }

    /// The two pictures must agree: drop a vertical from either end of the
    /// chromosome and it has to land on the matching end of a gamete glyph, and
    /// the seam between the two intervals has to be the same seam. Both numbers
    /// come back from the figure, so there is no second copy to drift.
    #[test]
    fn the_bar_covers_exactly_the_two_segments_of_a_glyph() {
        let state = state(0);
        let figure = figure(&state, 0, Lang::Zh);
        let left = figure.number("glyph_left").expect("glyph_left");
        let right = figure.number("glyph_right").expect("glyph_right");
        let width = figure.number("glyph_width").expect("glyph_width");
        assert!((right - (left + width * 2.0)).abs() < 1e-3);
        // The middle locus sits on the seam between the two glyph segments.
        let middle = left + width;
        assert!(middle > left && middle < right);
    }

    /// The arithmetic is the block that cannot be squeezed, so its longest line
    /// decides the split. Measured in both languages: the English
    /// `A-C counted directly = ...` is the widest.
    #[test]
    fn the_derivation_fits_inside_the_stage() {
        for index in 0..EXAMPLES.len() {
            let state = state(index);
            let last = state.trace.timeline_len() - 1;
            let figure = figure(&state, last, Lang::Zh);
            let step_x = figure.number("step_x").expect("step_x") as f32;
            let widest = [Lang::Zh, Lang::En]
                .into_iter()
                .flat_map(|lang| {
                    steps(&bag(&state, last, lang))
                        .into_iter()
                        .map(move |line| {
                            crate::textgfx::width(&line, crate::textgfx::Face::Ui, 20.0)
                        })
                })
                .fold(0.0_f32, f32::max);
            assert!(
                step_x + widest <= 770.0,
                "example {index}: widest line {widest} ends at {}",
                step_x + widest
            );
        }
    }

    /// The widest class name still ends before the first glyph segment.
    ///
    /// The page's left edge is the caller's number, not a `let` of the page, so
    /// it does not come back through `lets` - the -770 below is what 1600 wide
    /// puts it at, and the assertion on `page_left` pins that distinction.
    #[test]
    fn the_classes_clear_the_glyphs() {
        let state = state(0);
        let figure = figure(&state, 0, Lang::Zh);
        let left = figure.number("glyph_left").expect("glyph_left") as f32;
        let widest = CLASS_KEYS
            .iter()
            .flat_map(|key| [Lang::Zh, Lang::En].map(|lang| word(DIR, key, lang)))
            .map(|name| crate::textgfx::width(&name, crate::textgfx::Face::Ui, 15.0))
            .fold(0.0_f32, f32::max);
        assert!(
            figure.number("page_left").is_none(),
            "a page slot travels, it is not the page's own let"
        );
        assert!(left > -770.0 + widest + 12.0, "{widest}");
    }

    /// A still of the last tick is the whole screen: three loci, eight segments,
    /// the diamonds and six lines of derivation.
    #[test]
    fn the_picture_is_one_file() {
        let state = state(0);
        let last = state.trace.timeline_len() - 1;
        let still = Still::of(scene_figure::compile(
            DIR,
            &Linkage::vars(&state, last, Lang::Zh),
        ));
        assert!(still.labels.len() > 20, "{}", still.labels.len());
        let bars = still
            .items
            .iter()
            .filter(|item| matches!(item, helixsvg::Item::Rect { .. }))
            .count();
        // Eight segments, the chromosome bar, the cursor band and the two
        // stretches: a screen that drew its classes as one block would have one.
        assert!(bars >= 8, "{bars}");
        let lines = still
            .items
            .iter()
            .filter(|item| matches!(item, helixsvg::Item::Line { .. }))
            .count();
        // Three locus ticks and six diamonds (three per interval).
        assert!(lines >= 9, "{lines}");
    }

    /// No line may run off the page: the note is the longest sentence on screen
    /// and the page's right edge is what it has to clear.
    #[test]
    fn the_longest_line_stays_inside_the_page() {
        let page_right = 770.0;
        for (index, example) in EXAMPLES.iter().enumerate() {
            let state = state(index);
            for tick in 0..state.trace.timeline_len() {
                for lang in [Lang::Zh, Lang::En] {
                    let still = Still::of(scene_figure::compile(
                        DIR,
                        &Linkage::vars(&state, tick, lang),
                    ));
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
                            "{} ({lang:?}) tick {tick}: `{}` ends at {right:.1}",
                            example.id,
                            label.text
                        );
                    }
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
                let stage = Linkage::stage(&state.trace, tick).expect("a stage");
                copy::fields(DIR, &format!("say.{stage}"));
                assert!(matches!(Linkage::phase(&state.trace, tick), _));
            }
        }
        assert_eq!(Linkage::stage(&state(0).trace, 5), Some("estimate.first"));
        assert_eq!(Linkage::stage(&state(0).trace, 7), Some("estimate.pair"));
        assert_eq!(Linkage::stage(&state(0).trace, 10), Some("report.over"));
        assert_eq!(Linkage::stage(&state(1).trace, 10), Some("report.under"));
    }
}
