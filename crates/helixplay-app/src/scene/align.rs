//! Scoring-based sequence alignment: the table read as a score.
//!
//! Same grid as the edit-distance scene, with a match earning and a mismatch
//! or gap paying. The recurrence is the parameter the reader can flip: global
//! Needleman-Wunsch, or local Smith-Waterman, which may restart from zero
//! anywhere and whose answer is the best cell anywhere in the table.

use bevy::prelude::*;
use helixplay_core::align::{AlignMode, EXAMPLES};
use helixplay_core::score::Scoring;

use crate::cli::Options;
use crate::loc::{Lang, Phrase};
use crate::scene::table::{self, Table};
use crate::scene::{BuildCtx, Driver, Meta, Phase, Scene};

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Align,
    name: Phrase::new("序列比对", "Sequence alignment"),
    subtitle: Phrase::new("序列比对 · 逐格回放", "Sequence alignment · cell by cell"),
    tagline: Phrase::new(
        "打分取代代价：匹配加分，错配与空位扣分",
        "Scores instead of costs: matches earn, mismatches pay",
    ),
    category: crate::scene::Category::Pairwise,
    aliases: &["align", "alignment", "nw", "sw"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3, HANDOUT_4],
};

/// Global alignment. The textbook names (Needleman-Wunsch, Smith-Waterman)
/// live in the handout; the panel says what the mode does, not who invented it.
const GLOBAL: Phrase = Phrase::new("全局比对", "global");
/// Prefix alignment: the middle step between global and local.
const PREFIX: Phrase = Phrase::new("前缀比对", "prefix");
/// Local alignment.
const LOCAL: Phrase = Phrase::new("局部比对", "local");
/// Best score so far during the fill.
const RUNNING_BEST: Phrase = Phrase::new("当前最高", "best so far");
/// Nothing to align.
const NO_ALIGNMENT: Phrase =
    Phrase::new("没有可比的相似片段", "no similar segment found");
/// The question the screen answers, said before any cell is filled. It does not
/// lean on the edit-distance screen: the gallery can open this one first.
const OPENING: Phrase = Phrase::new(
    "问：同一张表换个读法——相同 +1、错配和空位 −1，怎么排最好？",
    "Q: the same table read as a score — +1 a match, −1 a mismatch or gap. Which arrangement is best?",
);

const HANDOUT_1: Phrase = Phrase::new(
    "把「代价最小」换成「得分最大」：相同 +1，错配和空位各 −1。问题从改几次变成怎么排最好。",
    "Swap cheapest for best score: +1 for a match, −1 for a mismatch or gap. The question turns from how many edits into what the best arrangement is.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "S[i][j] = max( 上 −1, 左 −1, 对角 +1 或 −1 )。还是游客的网格：对角边把两个字母配成一对，横竖是空位；只是最小换成了最大。",
    "S[i][j] = max(above -1, left -1, diagonal +1 or -1). Still the tourist grid: a diagonal edge pairs two letters, a horizontal or vertical one is a gap - only min has become max.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "全局从头比到尾，端部空位也付钱；局部首行首列归零，任意格从 0 重来，答案取全表最高分——常不在右下角。回溯只画其中一条，等价路线可能不止一条。",
    "Global runs both strings end to end and pays for the end gaps too; local zeroes the first row and column, restarts from 0 anywhere, and takes the best cell - often not the corner. The traceback draws one path; others can tie.",
);
const HANDOUT_4: Phrase = Phrase::new(
    "格子颜色只看好坏：青绿正分，暗红负分。按 M 依次是全局、前缀、局部：前缀保留头部罚分，只让尾巴不同时用完。",
    "Cell colour is only good or bad: teal positive, dark red negative. M walks global, prefix, local: a prefix alignment keeps the opening penalty and only lets the tails go unused.",
);

/// Alignment state: which example, its table, and the recurrence in use.
pub struct State {
    index: usize,
    table: Table,
    mode: AlignMode,
    scoring: Scoring,
    revision: u64,
}

impl State {
    /// Builds the first example with the mode from the command line.
    pub fn new(options: &Options) -> Self {
        let mode = match options
            .mode
            .as_deref()
            .map(str::to_ascii_lowercase)
            .as_deref()
        {
            Some("local") | Some("sw") => AlignMode::Local,
            Some("prefix") | Some("semi") | Some("glocal") => AlignMode::Prefix,
            _ => AlignMode::Global,
        };
        let scoring = Scoring::default();
        Self {
            index: 0,
            table: Table::new(EXAMPLES[0].trace(mode, scoring)),
            mode,
            scoring,
            revision: 0,
        }
    }

    /// Current example.
    fn example(&self) -> &'static helixplay_core::align::PairExample {
        &EXAMPLES[self.index]
    }

    /// Rebuilds the table after the example or the mode changed.
    fn rebuild(&mut self) {
        self.table
            .reset(self.example().trace(self.mode, self.scoring));
        self.revision += 1;
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Align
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
        let revealed = trace.revealed_path(tick).len();
        let done = revealed > 1 || (tick + 1 >= self.timeline_len());
        let mode = match self.mode {
            AlignMode::Global => GLOBAL.get(lang),
            AlignMode::Prefix => PREFIX.get(lang),
            AlignMode::Local => LOCAL.get(lang),
        };
        let (label, score) = if tick < fill {
            (RUNNING_BEST.get(lang), trace.running_best(tick))
        } else {
            (table::SCORE.get(lang), trace.best_score)
        };
        let identity = if done {
            format!(
                "{} {:.0}%",
                table::IDENTITY.get(lang),
                trace.stats.identity() * 100.0
            )
        } else {
            format!("{} —", table::IDENTITY.get(lang))
        };
        let tally = if trace.columns.is_empty() {
            NO_ALIGNMENT.get(lang).to_owned()
        } else if done {
            format!(
                "{} {} · {} {} · {} {}",
                table::MATCHES.get(lang),
                trace.stats.matches,
                table::MISMATCHES.get(lang),
                trace.stats.mismatches,
                table::GAPS.get(lang),
                trace.stats.gaps
            )
        } else {
            format!("{} {}", table::COLUMNS.get(lang), trace.stats.columns)
        };
        [mode.to_owned(), format!("{label} {score}"), identity, tally].to_vec()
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

    fn toggle_parameter(&mut self) {
        // Loosen the requirement one step at a time: global, then prefix (the
        // ends may go unused), then local (the starts may go unused too).
        self.mode = match self.mode {
            AlignMode::Global => AlignMode::Prefix,
            AlignMode::Prefix => AlignMode::Local,
            AlignMode::Local => AlignMode::Global,
        };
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

    fn demo() -> Demo {
        Demo::new(&Options {
            scene: Some("align".to_owned()),
            ..Default::default()
        })
    }

    #[test]
    fn the_panel_starts_neutral_and_ends_complete() {
        let demo = demo();
        let first = demo.stats(0, Lang::Zh);
        assert_eq!(first[0], "全局比对");
        assert!(first[2].contains('—'));
        let last = demo.stats(demo.timeline_len() - 1, Lang::Zh);
        assert!(last[2].contains('%'));
        assert!(last[3].contains('·'));
    }

    #[test]
    fn the_narration_reads_the_cell_as_a_score() {
        let demo = demo();
        let line = demo.narration(2, Lang::Zh);
        assert!(line.contains("D[0][2]"), "{line}");
        assert!(line.contains("得分 -2"), "{line}");
    }

    #[test]
    fn the_mode_key_walks_from_global_to_local() {
        let mut demo = demo();
        demo.toggle_parameter();
        assert!(demo.stats(0, Lang::Zh)[0].contains("前缀"));
        demo.toggle_parameter();
        assert!(demo.stats(0, Lang::Zh)[0].contains("局部"));
        demo.toggle_parameter();
        assert!(demo.stats(0, Lang::Zh)[0].contains("全局"));
    }
}
