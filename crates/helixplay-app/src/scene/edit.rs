//! Edit distance: the alignment table read as a count of edits.
//!
//! Unit cost for substitution, insertion and deletion, so the number in each
//! cell is literally "how many edits turn this prefix into that one". The
//! drawing and the sentence for each cell are shared with the other table
//! scenes; what is local here is the vocabulary of edits and the handout.

use bevy::prelude::*;
use helixplay_core::edit::{EXAMPLES, trace};

use crate::cli::Options;
use crate::loc::{Lang, Phrase};
use crate::scene::table::{self, Table};
use crate::scene::{BuildCtx, Driver, Meta, Phase, Scene};

/// What the gallery and the subtitle call this scene.
///
/// The words are in `assets/scenes/edit/copy.*.txt`, not here: the title, the
/// line under it, the labels the statistics panel prints and the handout are
/// what an author changes most, and none of them should need a Rust edit. The
/// keys are the ones in those two files.
pub static META: Meta = Meta {
    scene: Scene::Edit,
    name: Phrase::asset("edit", "name"),
    subtitle: Phrase::asset("edit", "subtitle"),
    tagline: Phrase::asset("edit", "tagline"),
    template: crate::layout::Template::Figure,
    category: crate::scene::Category::Pairwise,
    aliases: &["edit", "edit-distance", "levenshtein"],
    // Empty: the paragraphs are `handout.1`.. in the copy file, and
    // `Scene::handout` reads them from there.
    handout: &[],
};

/// The scheme, in two words.
const UNIT_COST: Phrase = Phrase::asset("edit", "unit");
/// Substitution tally.
const SUBSTITUTIONS: Phrase = Phrase::asset("edit", "substitutions");
/// Insertion tally.
const INSERTIONS: Phrase = Phrase::asset("edit", "insertions");
/// Deletion tally.
const DELETIONS: Phrase = Phrase::asset("edit", "deletions");
/// The question the screen answers, said before any cell is filled.
const OPENING: Phrase = Phrase::asset("edit", "opening");

/// Edit-distance state: which example and its table.
pub struct State {
    index: usize,
    table: Table,
    revision: u64,
}

impl State {
    /// Builds the first example for the command line.
    pub fn new(_options: &Options) -> Self {
        Self {
            index: 0,
            table: Table::new(trace(&EXAMPLES[0])),
            revision: 0,
        }
    }

    /// Current example.
    fn example(&self) -> &'static helixplay_core::align::PairExample {
        &EXAMPLES[self.index]
    }

    /// Rebuilds the table after the example changed.
    fn rebuild(&mut self) {
        self.table.reset(trace(self.example()));
        self.revision += 1;
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Edit
    }

    fn speed(&self) -> f32 {
        // A cell is worth half a second: the table is read as a sweep, and
        // the traceback that follows gets the same tempo.
        2.0
    }

    fn timeline_len(&self) -> usize {
        self.table.timeline_len()
    }

    fn phase(&self, tick: usize) -> Phase {
        if tick < self.table.trace.fill_steps() {
            Phase::Fill
        } else {
            Phase::Trace
        }
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let trace = &self.table.trace;
        let fill = trace.fill_steps();
        let done = tick + 1 >= fill;
        let cost = match trace.steps.get(tick.min(fill.saturating_sub(1))) {
            Some(step) if !done => trace.cost(step.row, step.col),
            _ => trace.best_cost(),
        };
        let (substitutions, deletions, insertions) = trace.edit_ops();
        let tally = if done {
            format!(
                "{} {} · {} {} · {} {}",
                SUBSTITUTIONS.get(lang),
                substitutions,
                DELETIONS.get(lang),
                deletions,
                INSERTIONS.get(lang),
                insertions
            )
        } else {
            format!("{} {}", table::COLUMNS.get(lang), trace.stats.columns)
        };
        [
            UNIT_COST.get(lang).to_owned(),
            format!("{} {cost}", table::COST.get(lang)),
            if done {
                format!(
                    "{} {:.0}%",
                    table::IDENTITY.get(lang),
                    trace.stats.identity() * 100.0
                )
            } else {
                format!("{} —", table::IDENTITY.get(lang))
            },
            tally,
        ]
        .to_vec()
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        if tick == 0 {
            return OPENING.get(lang).to_owned();
        }
        table::line(&self.table, tick, lang)
    }

    fn example_name(&self, lang: Lang) -> String {
        match lang {
            Lang::Zh => self.example().zh.to_owned(),
            Lang::En => self.example().en.to_owned(),
        }
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    fn example_count(&self) -> usize {
        EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % EXAMPLES.len();
        self.rebuild();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = EXAMPLES.iter().position(|entry| entry.id == id) else {
            return false;
        };
        self.index = index;
        self.rebuild();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.table.resize(ctx.window);
        table::render(ctx, &self.table);
    }

    fn table(&self) -> Option<&Table> {
        Some(&self.table)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Options;
    use crate::scene::Demo;

    #[test]
    fn the_panel_reports_the_cost_and_the_operations() {
        let demo = Demo::new(&Options {
            scene: Some("edit".to_owned()),
            ..Default::default()
        });
        let last = demo.stats(demo.timeline_len() - 1, Lang::Zh);
        assert_eq!(last[0], "单位代价");
        assert!(last[1].starts_with("代价 "), "{}", last[1]);
        assert!(last[3].contains('·'), "{}", last[3]);
    }

    /// The build cannot check an asset key the way `Phrase::new` checks a
    /// literal pair — a typo is not a compile error, it is a panic the first
    /// time the screen prints. So this walks every key the scene asks for,
    /// in both languages, which is the closest thing to that compile error.
    #[test]
    fn every_string_this_scene_asks_for_is_in_its_files() {
        let phrases = [
            META.name,
            META.subtitle,
            META.tagline,
            UNIT_COST,
            SUBSTITUTIONS,
            INSERTIONS,
            DELETIONS,
            OPENING,
        ];
        for phrase in phrases {
            assert!(phrase.is_asset(), "edit's copy lives in assets/scenes/edit");
            for lang in [Lang::Zh, Lang::En] {
                assert!(
                    phrase.resolved(lang).is_some(),
                    "a key in copy.{} is missing",
                    match lang {
                        Lang::Zh => "zh.txt",
                        Lang::En => "en.txt",
                    }
                );
            }
        }
        // The paragraphs are the files' own `handout.N` keys, so they cannot
        // dangle; what is worth pinning is that the count is the text's.
        assert_eq!(META.scene.handout().len(), 4);
    }

    #[test]
    fn the_narration_reads_the_cell_as_a_cost() {
        let demo = Demo::new(&Options {
            scene: Some("edit".to_owned()),
            ..Default::default()
        });
        let line = demo.narration(2, Lang::Zh);
        assert!(line.contains("D[0][2]"), "{line}");
        // Unit cost: the second border cell costs 2.
        assert!(line.contains("代价 2"), "{line}");
    }
}
