//! Dynamic programming: the smallest alignment table, read cell by cell.
//!
//! Same recurrence as the alignment scene with unit costs, on a table small
//! enough to read at a glance. This is where the three ideas behind the
//! recurrence are named: the state, the move, and the order.

use bevy::prelude::*;
use helixplay_core::dp::{EXAMPLES, trace};

use crate::cli::Options;
use crate::loc::{Lang, Phrase};
use crate::scene::table::{self, Table};
use crate::scene::{BuildCtx, Driver, Meta, Phase, Scene};

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Dp,
    name: Phrase::new("动态规划", "Dynamic programming"),
    subtitle: Phrase::new("动态规划 · 逐格递推", "Dynamic programming · cell by cell"),
    tagline: Phrase::new(
        "重叠子问题只解一次，每格由三个邻居决定",
        "Overlapping subproblems solved once, each cell from three neighbours",
    ),
    template: crate::layout::Template::Figure,
    category: crate::scene::Category::Pairwise,
    aliases: &["dp", "dynamic", "dynamic-programming"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// What a cell means.
const STATE: Phrase = Phrase::new("状态", "state");
/// Final distance.
const DISTANCE: Phrase = Phrase::new("距离", "distance");
/// The state, named. The question comes first: a reader who does not know what
/// the screen is for will not care what D[i][j] is called.
const IDEA_STATE: Phrase = Phrase::new(
    "两条序列改到一样最少几步？状态 D[i][j] 是 A 前 i 个与 B 前 j 个的最小代价",
    "The fewest edits between two sequences? State D[i][j] is the cost for the first i of A against the first j of B",
);
/// The three candidates.
const IDEA_MOVE: Phrase = Phrase::new(
    "转移：上、左、对角三选一，取最小",
    "transition: take the smallest of up, left and diagonal",
);
/// Why the table can be filled at all.
const IDEA_ORDER: Phrase = Phrase::new(
    "顺序：三个邻居先算好，这一格才有得算",
    "order: the three neighbours are known before this cell",
);
/// Where the answer sits.
const IDEA_ANSWER: Phrase = Phrase::new(
    "答案在右下角，路径靠回溯读出来",
    "the answer sits in the corner; backtracking recovers the path",
);

const HANDOUT_1: Phrase = Phrase::new(
    "把 ABBA 改成 ACA 最少需几步？5 行 4 列，首行与首列为空串：行为 A 的前 i 个字符，列为 B 的前 j 个字符。",
    "How many edits turn ABBA into ACA? Five rows and four columns, both starting from the empty string: rows are the first i letters of A, columns the first j of B.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "D[i][j] = min(上 + 1, 左 + 1, 对角 + 0 或 + 1)，分别对应删除、插入、保留或替换。",
    "D[i][j] = min(above + 1, left + 1, diagonal + 0 or + 1): delete, insert, keep or substitute.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "当前格带描边，并有指向三个候选格的连线。按 → 前进一格：先读旁白给出的三个候选值，判断本格取自哪一格；右下角为总答案，回溯线经过的格即操作序列。",
    "The current cell is outlined and linked to its three candidates. Press → once: read the three values in the caption and see which one the cell takes. The bottom-right corner holds the answer, and the traceback is the edit script.",
);

/// Dynamic-programming state: which example and its table.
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
        Scene::Dp
    }

    fn speed(&self) -> f32 {
        // Twelve cells and a traceback: half a second per cell reads as a table
        // filling rather than a table appearing.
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
        let (cell, value) = match trace.steps.get(tick) {
            Some(step) => (
                format!("D[{}][{}]", step.row, step.col),
                trace.cost(step.row, step.col),
            ),
            None => (
                format!("D[{}][{}]", trace.rows - 1, trace.cols - 1),
                trace.best_cost(),
            ),
        };
        [
            STATE.get(lang).to_owned(),
            format!("{cell} = {value}"),
            if tick + 1 >= fill {
                format!("{} {}", DISTANCE.get(lang), trace.best_cost())
            } else {
                format!("{} —", DISTANCE.get(lang))
            },
            format!(
                "{} {}/{}",
                table::FILLED.get(lang),
                (tick + 1).min(fill),
                fill
            ),
        ]
        .to_vec()
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let body = table::line(&self.table, tick, lang);
        let idea = match tick {
            0 => Some(IDEA_STATE),
            1 => Some(IDEA_MOVE),
            2 => Some(IDEA_ORDER),
            _ if tick + 1 == self.table.trace.fill_steps() => Some(IDEA_ANSWER),
            _ => None,
        };
        match idea {
            Some(idea) => format!("{}   {body}", idea.get(lang)),
            None => body,
        }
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
    fn the_panel_counts_the_filled_cells() {
        let demo = Demo::new(&Options {
            scene: Some("dp".to_owned()),
            ..Default::default()
        });
        let first = demo.stats(0, Lang::En);
        assert_eq!(first[0], "state");
        assert!(first[3].starts_with("filled 1/"), "{}", first[3]);
        let last = demo.stats(demo.timeline_len() - 1, Lang::En);
        assert!(last[2].starts_with("distance "), "{}", last[2]);
    }

    #[test]
    fn the_first_steps_name_the_state_and_walk_the_table() {
        let demo = Demo::new(&Options {
            scene: Some("dp".to_owned()),
            ..Default::default()
        });
        let first = demo.narration(0, Lang::Zh);
        assert!(first.contains("状态"), "{first}");
        // Step 4 is the left border of row 1, step 5 the first interior cell.
        let middle = demo.narration(5, Lang::Zh);
        assert!(middle.contains("D[1][1]"), "{middle}");
        assert!(middle.contains("→"), "{middle}");
        let last = demo.narration(demo.timeline_len() - 1, Lang::Zh);
        assert!(last.contains("最优编辑序列"), "{last}");
    }
}
