//! Hardy-Weinberg: three genotype tables at the same allele frequency, one
//! shared expected row, and a deficit that has two explanations.
//!
//! The table on the left is three populations, each measured against what
//! `p^2 : 2pq : q^2` predicts for its own allele frequency, and the last column
//! is how far short the heterozygotes fall. The panel on the right opens the
//! third row: two subpopulations, each in perfect equilibrium on its own, whose
//! merge is short by exactly what the merge of their frequencies predicts. The
//! second dataset runs the same table the other way, with heterozygotes in
//! surplus.
//!
//! **The drawing and the words are files** (2026-12-07). `figure.hxs` owns the
//! column edges, the row pitch, the rail's two steps and the three footer
//! baselines; the two `copy.*.txt` files own every sentence and which stage
//! says it. What is left here is one tick's arithmetic: which rows have been
//! read, the subpopulations opened so far, and the numbers the sentences read.

use helixplay_core::hwe::{self, Example, GENOTYPES, HETERO, Stage};
use helixsvg::{Record, Var, Vars};

use crate::copy;
use crate::ink;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_script;
use crate::scene_story::{Model, Story};
use crate::theme;

/// The table on the left, the row it opens up in the right column.
const PAGE: Template = Template::TableSidebar;

/// Where this screen's words and its drawing live.
const DIR: &str = "hwe";

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Hwe,
    name: Phrase::asset(DIR, "name"),
    subtitle: Phrase::asset(DIR, "subtitle"),
    tagline: Phrase::asset(DIR, "tagline"),
    template: PAGE,
    category: Category::Variation,
    aliases: &["hwe", "hardy-weinberg", "wahlund", "inbreeding"],
    // Empty: `handout.1`.. in the copy file, read by `Scene::handout`.
    handout: &[],
};

/// What this screen offers and how it says it.
///
/// The walk — which dataset is open, its run, its board, the rebuild after a
/// switch — belongs to [`Story`]. This type holds only what is `hwe`'s own: the
/// three tables, the two sentences per tick, and the ink of a deficit.
pub struct Hwe;

/// The open specimen and its run.
pub type State = Story<Hwe>;

impl Model for Hwe {
    type Trace = hwe::Trace;
    type Example = Example;
    type Plan = Frame;

    const SCENE: Scene = Scene::Hwe;
    const TEMPLATE: Template = PAGE;
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Hwe));
    const ASSETS: Option<&'static str> = Some(DIR);
    /// Two states a second: a row at a time reads faster than a walk.
    const SPEED: f32 = 2.0;

    fn trace(example: &'static Self::Example) -> hwe::Trace {
        hwe::trace(example)
    }

    /// The page is the plan: the table, the rail and the three footer lines are
    /// placed by the file's own `let`s, which read the page's slots.
    fn plan(frame: &Frame, _example: &Self::Example, _trace: &hwe::Trace) -> Frame {
        *frame
    }

    fn timeline_len(trace: &hwe::Trace) -> usize {
        trace.timeline_len()
    }

    /// Five acts, and the cases inside them that the words turn on: a deficit
    /// is short, over or exactly zero, and a run either has two subpopulations
    /// to open or it does not.
    ///
    /// The stage names carry the case because the sentence table is per stage,
    /// and "short" and "over" are different sentences about different rows, not
    /// one sentence with a sign.
    fn stage(trace: &hwe::Trace, tick: usize) -> Option<&'static str> {
        let step = trace.step(tick);
        Some(match step.stage {
            Stage::Ask => "ask",
            Stage::Expect => "expect",
            Stage::Deviate => {
                let row = &trace.example.rows[step.row.unwrap_or(0)];
                match row.deficit() {
                    short if short > 0 => "deviate.short",
                    over if over < 0 => "deviate.over",
                    _ => "deviate.even",
                }
            }
            Stage::Split => match step.part {
                Some(0) | None => "split.first",
                Some(_) => "split.second",
            },
            Stage::Report => match trace.merged() {
                Some(_) => "report.merged",
                None => "report.excess",
            },
        })
    }

    /// One tick's facts: the three names, the cells read so far, the shared
    /// expectation, the deficits, the subpopulations opened, and the numbers
    /// the sentences read.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let example = trace.example;
        let rows = &example.rows;
        let step = trace.step(tick);
        let read = trace.rows_read(tick);
        let open = trace.parts_open(tick);
        let merged = trace.merged();

        // The two counts the page's own arithmetic needs: how many rows the
        // table has, and how many subpopulations the rail opens into.
        scene_figure::num(vars, "rows", rows.len() as f64);
        scene_figure::num(vars, "parts", parts_of(trace) as f64);

        // The three names, in the table and in the sentences: one record per
        // population, plus the plain name the closing line spells out.
        let pops: Vec<Record> = rows
            .iter()
            .enumerate()
            .map(|(index, population)| {
                let mut record = Record::new();
                record.insert("index".to_owned(), Var::Num(index as f64));
                record.insert(
                    "name".to_owned(),
                    Var::Text(name_of(population, lang).to_owned()),
                );
                record
            })
            .collect();
        vars.insert("pops".to_owned(), Var::Records(pops));
        for (index, population) in rows.iter().enumerate() {
            scene_figure::text(vars, &format!("pop{index}"), name_of(population, lang));
        }

        // Three tables, one face each: the counts a row has been read for, the
        // expectation that arrives once for all of them, and how far short each
        // falls. A row that has not been read yet is not in the table — zero
        // items, not an empty string, so nothing is drawn for it.
        let mut cells = Vec::new();
        let mut wants = Vec::new();
        let mut gaps = Vec::new();
        for (index, population) in rows.iter().enumerate() {
            if index < read {
                for slot in 0..GENOTYPES {
                    let mut record = Record::new();
                    record.insert("row".to_owned(), Var::Num(index as f64));
                    record.insert("slot".to_owned(), Var::Num(slot as f64));
                    record.insert(
                        "value".to_owned(),
                        Var::Num(f64::from(population.counts[slot])),
                    );
                    cells.push(record);
                }
                let mut record = Record::new();
                record.insert("row".to_owned(), Var::Num(index as f64));
                record.insert(
                    "value".to_owned(),
                    Var::Num(thousandths(population.deficit())),
                );
                // A row exactly on the line is not a finding: it keeps the
                // table's ink, and only a real gap turns warm.
                record.insert(
                    "ink".to_owned(),
                    Var::Word(ink::hex(if population.deficit() == 0 {
                        theme::TEXT
                    } else {
                        theme::WARM
                    })),
                );
                gaps.push(record);
            }
            if trace.has_expectation(tick) {
                let mut record = Record::new();
                record.insert("row".to_owned(), Var::Num(index as f64));
                record.insert(
                    "value".to_owned(),
                    Var::Num(population.expected_hetero() as f64),
                );
                wants.push(record);
            }
        }
        vars.insert("cells".to_owned(), Var::Records(cells));
        vars.insert("wants".to_owned(), Var::Records(wants));
        vars.insert("gaps".to_owned(), Var::Records(gaps));

        // The band under the row being read: one row, or none.
        let cursor: Vec<Record> = match (step.stage, step.row) {
            (Stage::Deviate, Some(row)) => {
                let mut record = Record::new();
                record.insert("row".to_owned(), Var::Num(row as f64));
                vec![record]
            }
            _ => Vec::new(),
        };
        vars.insert("cursor".to_owned(), Var::Records(cursor));

        // The rail's own two lines are there from the first tick of a dataset
        // that has a merge — whether a row has been opened yet is the parts'
        // business, not the heading's. A dataset with nothing to split keeps the
        // table empty and both lines vanish with it.
        let split: Vec<Record> = match merged {
            Some(_) => {
                let mut record = Record::new();
                record.insert(
                    "title".to_owned(),
                    Var::Text(
                        scene_script::sentence(DIR, "split.title", lang).to_owned(),
                    ),
                );
                record.insert(
                    "note".to_owned(),
                    Var::Text(
                        scene_script::sentence(DIR, "split.note", lang).to_owned(),
                    ),
                );
                vec![record]
            }
            None => Vec::new(),
        };
        vars.insert("split".to_owned(), Var::Records(split));

        // One heading and one row of counts per subpopulation opened so far.
        let segments = merged
            .and_then(|population| population.parts)
            .unwrap_or_default();
        let mut heads = Vec::new();
        let mut part_cells = Vec::new();
        for (index, counts) in segments.iter().enumerate() {
            if index >= open {
                break;
            }
            let part = index + 1;
            let owner = hwe::Population {
                zh: "",
                en: "",
                counts: *counts,
                parts: None,
            };
            // The heading names its own frequency, so the bag holds this
            // segment's numbers while its line is filled.
            scene_figure::num(vars, "part", part as f64);
            scene_figure::num(vars, "pfreq", thousandths(owner.frequency() as i32));
            let mut record = Record::new();
            record.insert("part".to_owned(), Var::Num(part as f64));
            record.insert(
                "head".to_owned(),
                Var::Text(copy::say(DIR, "part.head", lang, vars)),
            );
            heads.push(record);
            for (slot, value) in counts.iter().enumerate() {
                let mut record = Record::new();
                record.insert("part".to_owned(), Var::Num(part as f64));
                record.insert("slot".to_owned(), Var::Num(slot as f64));
                record.insert("value".to_owned(), Var::Num(f64::from(*value)));
                part_cells.push(record);
            }
        }
        vars.insert("parts_open".to_owned(), Var::Records(heads));
        vars.insert("part_cells".to_owned(), Var::Records(part_cells));

        // What the lines said out loud read: which subpopulation this tick
        // opened, its three counts, and the reference row every one of them is
        // measured against.
        scene_figure::num(vars, "part", step.part.map_or(0, |part| part + 1) as f64);
        let opened = merged
            .and_then(|population| population.parts)
            .map_or([0; GENOTYPES], |parts| parts[step.part.unwrap_or(0)]);
        for (slot, value) in opened.iter().enumerate() {
            scene_figure::num(
                vars,
                &format!("p{}", ["a", "b", "c"][slot]),
                f64::from(*value),
            );
        }

        let reference = trace.reference();
        scene_figure::num(vars, "people", f64::from(reference.individuals()));
        scene_figure::num(vars, "want_ref", reference.expected_hetero() as f64);
        scene_figure::num(vars, "freq", thousandths(reference.frequency() as i32));

        // The line under the table: one frequency for all three, or one each.
        // Which of the two it is, is the data's — so the file has both, and the
        // scene says which one this dataset falls in.
        let shared = if trace.has_expectation(tick) {
            let first = rows[0].frequency();
            let want = rows[0].expected();
            scene_figure::num(vars, "w0", want[0] as f64);
            scene_figure::num(vars, "w1", want[1] as f64);
            scene_figure::num(vars, "w2", want[2] as f64);
            for (index, population) in rows.iter().enumerate() {
                scene_figure::num(
                    vars,
                    &format!("f{index}"),
                    thousandths(population.frequency() as i32),
                );
            }
            let same = rows.iter().all(|row| row.frequency() == first);
            let key = if same { "shared.same" } else { "shared.each" };
            copy::say(DIR, key, lang, vars)
        } else {
            String::new()
        };
        scene_figure::text(vars, "shared", &shared);

        // The reading ticks' numbers: the field just read, and the percentage
        // its deficit makes — the sign is the stage's, so the percentage is not.
        if let Some(row) = step.row {
            let population = &rows[row];
            scene_figure::text(vars, "pop", name_of(population, lang));
            scene_figure::num(vars, "seen", f64::from(population.counts[HETERO]));
            scene_figure::num(vars, "want", population.expected_hetero() as f64);
            scene_figure::num(
                vars,
                "pct",
                f64::from(population.deficit().unsigned_abs()) / 10.0,
            );
        }

        // The close's numbers: the merge's gap and the share between the
        // subpopulations, or — for the surplus dataset — how far the last two
        // rows run over.
        if let Some(population) = merged {
            scene_figure::num(vars, "mgap", thousandths(population.deficit()));
            let between = population.between().unwrap_or(0);
            scene_figure::num(vars, "between", thousandths(between as i32));
        }
        scene_figure::num(vars, "gap1", thousandths(rows[1].deficit()));
        scene_figure::num(vars, "over1", thousandths(-rows[1].deficit()));
        let over2 = rows[2].counts[HETERO] as i64 - rows[2].expected_hetero() as i64;
        scene_figure::num(vars, "over2", over2 as f64);

        // The panel's third row reads one row, not a count of rows: the one the
        // walk has just finished. Before any is read it has no value at all.
        if read > 0 {
            scene_figure::num(vars, "off", thousandths(rows[read - 1].deficit()));
        }

        // The specimen's own question, keyed by its id.
        let question = copy::case(DIR, "question", example.id, lang);
        scene_figure::text(vars, "question", question);

        // The three footer lines exist only on the ticks their stage names. A
        // stage that names none leaves the slot blank — an empty string is zero
        // wide, so the left edge does not move.
        let stage = Self::stage(trace, tick).unwrap_or("");
        for slot in ["strip", "note", "closing"] {
            let said = scene_script::optional(DIR, stage, slot)
                .map(|key| copy::say(DIR, key, lang, vars))
                .unwrap_or_default();
            scene_figure::text(vars, slot, &said);
        }
    }

    /// The statistics panel, with the one row that is the specimen's rather
    /// than the tick's: a dataset that never had two subpopulations has no
    /// between-part share to print, at any tick, so its panel says so in words.
    fn stats(story: &Story<Self>, tick: usize, lang: Lang) -> Vec<String> {
        let Some(stage) = Self::stage(&story.trace, tick) else {
            return Vec::new();
        };
        let mut vars = Vars::new();
        Self::facts(story, tick, lang, &mut vars);
        let key = scene_script::part(DIR, stage, "stat");
        let key = match story.trace.merged() {
            Some(_) => key.to_owned(),
            None => format!("{key}.plain"),
        };
        scene_script::stat_rows(DIR, &key, lang, &vars)
    }
}

/// How many subpopulations the split panel opens the last row into, if any.
fn parts_of(trace: &hwe::Trace) -> usize {
    trace
        .merged()
        .map_or(0, |merged| merged.parts.map_or(0, |parts| parts.len()))
}

/// A population's name in `lang`.
fn name_of(population: &hwe::Population, lang: Lang) -> &'static str {
    match lang {
        Lang::Zh => population.zh,
        Lang::En => population.en,
    }
}

/// A coefficient in thousandths as the number the language prints: `fixed=3`
/// writes `0.375`, and prints the minus sign only where there is one.
fn thousandths(value: i32) -> f64 {
    f64::from(value) / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    use helixplay_core::hwe::EXAMPLES;

    use crate::cli::Options;
    use crate::scene::{Driver, Phase};

    fn state(index: usize) -> State {
        let mut state = State::new(&Options::default());
        state.index = index;
        state.rebuild();
        state
    }

    fn vars_at(state: &State, tick: usize) -> Vars {
        Hwe::vars(state, tick, Lang::Zh)
    }

    fn records(vars: &Vars, name: &str) -> Vec<Record> {
        match vars.get(name) {
            Some(Var::Records(rows)) => rows.clone(),
            _ => panic!("the bag has no `{name}`"),
        }
    }

    fn number(record: &Record, key: &str) -> f64 {
        match record.get(key) {
            Some(Var::Num(value)) => *value,
            _ => panic!("record has no `{key}`"),
        }
    }

    fn word(record: &Record, key: &str) -> String {
        match record.get(key) {
            Some(Var::Word(value)) => value.clone(),
            _ => panic!("record has no `{key}`"),
        }
    }

    fn text(record: &Record, key: &str) -> String {
        match record.get(key) {
            Some(Var::Text(value)) => value.clone(),
            _ => panic!("record has no `{key}`"),
        }
    }

    #[test]
    fn the_counts_wait_for_their_row() {
        let state = state(0);
        let before = vars_at(&state, 1);
        assert!(records(&before, "cells").is_empty());

        let first = vars_at(&state, 2);
        let cells = records(&first, "cells");
        assert_eq!(cells.len(), GENOTYPES);
        assert_eq!(number(&cells[0], "value"), 72.0);
        assert_eq!(number(&cells[HETERO], "value"), 96.0);

        let all = vars_at(&state, 4);
        let cells = records(&all, "cells");
        assert_eq!(cells.len(), GENOTYPES * 3);
        assert_eq!(number(&cells[6], "value"), 90.0);
        assert_eq!(number(&cells[8], "value"), 50.0);
    }

    #[test]
    fn the_expectation_arrives_once_and_serves_every_row() {
        let state = state(0);
        assert!(records(&vars_at(&state, 0), "wants").is_empty());
        let wants = records(&vars_at(&state, 1), "wants");
        assert_eq!(wants.len(), 3);
        for row in &wants {
            assert_eq!(number(row, "value"), 96.0);
        }
    }

    #[test]
    fn the_deficits_arrive_one_row_at_a_time() {
        let state = state(0);
        let first = vars_at(&state, 2);
        let gaps = records(&first, "gaps");
        assert_eq!(gaps.len(), 1);
        assert_eq!(number(&gaps[0], "value"), 0.0);
        // A row exactly on the line is not a finding, so it keeps the table's
        // ink; the second row's half is what turns warm.
        let warm = ink::hex(theme::WARM);
        assert_ne!(word(&gaps[0], "ink"), warm);

        let third = records(&vars_at(&state, 4), "gaps");
        assert_eq!(third.len(), 3);
        assert_eq!(number(&third[1], "value"), 0.5);
        assert_eq!(number(&third[2], "value"), 0.375);
        assert_eq!(word(&third[1], "ink"), warm);
    }

    #[test]
    fn the_split_panel_opens_one_part_at_a_time() {
        let state = state(0);
        assert!(records(&vars_at(&state, 4), "parts_open").is_empty());
        let one = records(&vars_at(&state, 5), "parts_open");
        assert_eq!(one.len(), 1);
        assert!(text(&one[0], "head").contains("0.900"));
        let two = records(&vars_at(&state, 6), "parts_open");
        assert_eq!(two.len(), 2);
        assert!(text(&two[1], "head").contains("0.300"));

        let cells = records(&vars_at(&state, 6), "part_cells");
        assert_eq!(cells.len(), GENOTYPES * 2);
        assert_eq!(number(&cells[1], "value"), 18.0);
        assert_eq!(number(&cells[4], "value"), 42.0);
    }

    #[test]
    fn the_rail_is_there_from_the_first_tick_of_a_dataset_that_has_one() {
        let merged = state(0);
        for tick in [0, 2, 7] {
            assert_eq!(records(&vars_at(&merged, tick), "split").len(), 1);
        }
        assert!(records(&vars_at(&state(1), 0), "split").is_empty());
    }

    #[test]
    fn the_strip_waits_for_both_halves() {
        // The first split tick names no strip at all; the second one does.
        assert!(scene_script::optional(DIR, "split.first", "strip").is_none());
        assert!(scene_script::optional(DIR, "split.second", "strip").is_some());
        let state = state(0);
        let first = vars_at(&state, 5);
        assert_eq!(text_of(&first, "strip"), "");
        let second = vars_at(&state, 6);
        let strip = text_of(&second, "strip");
        assert!(strip.contains("0.375"), "{strip}");
    }

    #[test]
    fn the_shared_line_follows_the_frequencies_it_has() {
        let merged = state(0);
        assert_eq!(text_of(&vars_at(&merged, 0), "shared"), "");
        let shared = text_of(&vars_at(&merged, 1), "shared");
        assert!(shared.contains("0.600"), "{shared}");
        assert!(shared.contains("72 : 96 : 32"), "{shared}");
        // Everyone heterozygous drags p to 0.500, so the three rows no longer
        // share one expectation and the line has to say so.
        let excess = state(1);
        let shared = text_of(&vars_at(&excess, 1), "shared");
        assert!(shared.contains("0.500"), "{shared}");
        assert!(!shared.contains("72 : 96 : 32"), "{shared}");
    }

    #[test]
    fn a_row_with_its_own_frequency_gets_its_own_expectation() {
        let excess = state(1);
        let wants = records(&vars_at(&excess, 1), "wants");
        assert_eq!(number(&wants[0], "value"), 96.0);
        // Everyone heterozygous puts p at 0.5, so this row expects 100 - and its
        // deficit has to be read against that, not against the 96 above.
        assert_eq!(number(&wants[2], "value"), 100.0);
        let gaps = records(&vars_at(&excess, 4), "gaps");
        assert_eq!(number(&gaps[2], "value"), -1.0);
    }

    #[test]
    fn the_second_example_has_no_split_panel() {
        let excess = state(1);
        let last = excess.timeline_len() - 1;
        let vars = vars_at(&excess, last);
        assert!(records(&vars, "split").is_empty());
        assert!(records(&vars, "parts_open").is_empty());
        assert_eq!(text_of(&vars, "strip"), "");
        assert!(text_of(&vars, "note").contains("方向"));
    }

    #[test]
    fn the_panel_reports_one_row_signed_not_a_count() {
        let merged = state(0);
        assert!(merged.stats(0, Lang::Zh)[2].ends_with('-'));
        assert_eq!(merged.stats(2, Lang::Zh)[2], "偏离 0.000");
        assert_eq!(merged.stats(4, Lang::Zh)[2], "偏离 0.375");
        // A surplus reads negative instead of being clamped away.
        assert_eq!(state(1).stats(3, Lang::Zh)[2], "偏离 -0.250");
    }

    #[test]
    fn the_panel_says_so_when_there_are_no_subpopulations() {
        let excess = state(1);
        let rows = excess.stats(3, Lang::Zh);
        assert_eq!(rows.len(), 4);
        assert!(rows[3].ends_with('-'), "{}", rows[3]);
        // A dataset with a merge prints the share instead of a dash.
        assert!(state(0).stats(3, Lang::Zh)[3].contains("0.375"));
    }

    #[test]
    fn the_closing_line_follows_the_story_the_data_has() {
        let merged = state(0);
        let last = merged.timeline_len() - 1;
        let line = text_of(&vars_at(&merged, last), "closing");
        assert!(line.contains("亚群"), "{line}");
        let excess = state(1);
        let last = excess.timeline_len() - 1;
        let line = text_of(&vars_at(&excess, last), "closing");
        assert!(line.contains("多出"), "{line}");
        assert!(!line.contains("亚群"), "{line}");
    }

    #[test]
    fn the_report_tick_has_the_three_lines() {
        let state = state(0);
        let last = state.timeline_len() - 1;
        assert_eq!(text_of(&vars_at(&state, last - 1), "closing"), "");
        assert_eq!(text_of(&vars_at(&state, last - 1), "note"), "");
        assert!(!text_of(&vars_at(&state, last), "closing").is_empty());
        assert!(!text_of(&vars_at(&state, last), "note").is_empty());
    }

    #[test]
    fn the_report_does_not_repeat_the_closing_line() {
        let state = state(0);
        let last = state.timeline_len() - 1;
        let said = Hwe::narration(&state, last, Lang::Zh);
        assert_ne!(said, text_of(&vars_at(&state, last), "closing"));
    }

    #[test]
    fn the_phases_follow_the_acts() {
        let state = state(0);
        assert_eq!(state.phase(0), Phase::Test);
        assert_eq!(state.phase(1), Phase::Count);
        assert_eq!(state.phase(2), Phase::Ratio);
        assert_eq!(state.phase(5), Phase::Classify);
        assert_eq!(state.phase(state.timeline_len() - 1), Phase::Test);
    }

    /// Every tick of every specimen compiles in both languages: a `$copy:` or
    /// `$say:` name the file does not carry is a build error, not a blank line
    /// someone notices a week later.
    #[test]
    fn every_tick_of_both_specimens_compiles() {
        for (index, _) in EXAMPLES.iter().enumerate() {
            let state = state(index);
            for tick in 0..state.timeline_len() {
                for lang in [Lang::Zh, Lang::En] {
                    let vars = Hwe::vars(&state, tick, lang);
                    let figure = scene_figure::compile(DIR, &vars);
                    assert!(!figure.items.is_empty(), "tick {tick} has no marks");
                }
            }
        }
    }

    fn text_of(vars: &Vars, name: &str) -> String {
        match vars.get(name) {
            Some(Var::Text(value)) => value.clone(),
            Some(other) => panic!("`{name}` is not a line: {other:?}"),
            None => panic!("the bag has no `{name}`"),
        }
    }
}
