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
pub static META: Meta = Meta {
    scene: Scene::Edit,
    name: Phrase::new("编辑距离", "Edit distance"),
    subtitle: Phrase::new("编辑距离 · 单位代价", "Edit distance · unit costs"),
    tagline: Phrase::new(
        "插入、删除、替换各记 1，右下角就是距离",
        "Insert, delete and replace cost 1; the corner is the distance",
    ),
    sheet: crate::layout::Sheet::Stage,
    category: crate::scene::Category::Pairwise,
    aliases: &["edit", "edit-distance", "levenshtein"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3, HANDOUT_4],
};

/// The scheme, in two words.
const UNIT_COST: Phrase = Phrase::new("单位代价", "unit cost");
/// Substitution tally.
const SUBSTITUTIONS: Phrase = Phrase::new("替换", "substitutions");
/// Insertion tally.
const INSERTIONS: Phrase = Phrase::new("插入", "insertions");
/// Deletion tally.
const DELETIONS: Phrase = Phrase::new("删除", "deletions");
/// The question the screen answers, said before any cell is filled.
const OPENING: Phrase = Phrase::new(
    "问：插入、删除、替换各算一步，最少改几步？格子里记的就是步数",
    "Q: insert, delete or substitute cost one step each — fewest steps? The boxes hold the counts",
);

const HANDOUT_1: Phrase = Phrase::new(
    "同一个问题换个读法：插入、删除、替换各记 1 步，两条序列最少改几步？这个数就是编辑距离。",
    "The same problem read another way: an insert, a delete or a substitution costs 1. Fewest edits between the sequences? That number is the edit distance.",
);
/// The obvious idea, and the shift that breaks it.
const HANDOUT_2: Phrase = Phrase::new(
    "逐位对比是最直觉的办法，但开头少一个字母就全错：ATATATAT 对 TATATATA 逐位差 8，允许错位后只差 2。",
    "Comparing letters in place is the obvious idea, but one missing letter at the front spoils all of it: ATATATAT against TATATATA differs in 8 positions, yet the edit distance is only 2.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "递推和上一屏同一条，只是每格读作改几次：斜着保留或替换，横竖插一个或删一个。先填哪一格无所谓，按行按列结果一样。",
    "Same recurrence as the last screen; each cell now counts edits: diagonal keeps or substitutes, horizontal and vertical insert or delete. Which cell you fill first does not matter - rows, columns or diagonals all end the same.",
);
const HANDOUT_4: Phrase = Phrase::new(
    "回溯完成后表下多出两行：排好的序列，空位画成 −。按空格播到底，先猜替换、删除各几次，再对右上角。",
    "After traceback two rows appear below: the aligned sequences, gaps as −. Play to the end with Space, guess the substitutions and deletions first, then check the corner.",
);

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
