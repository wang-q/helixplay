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
    category: crate::scene::Category::Alignment,
    aliases: &["align", "alignment", "nw", "sw"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3, HANDOUT_4],
};

/// Global alignment.
const GLOBAL: Phrase = Phrase::new("全局 NW", "global NW");
/// Local alignment.
const LOCAL: Phrase = Phrase::new("局部 SW", "local SW");
/// Best score so far during the fill.
const RUNNING_BEST: Phrase = Phrase::new("当前最高", "best so far");
/// Nothing to align.
const NO_ALIGNMENT: Phrase =
    Phrase::new("没有可比的相似片段", "no similar segment found");

const HANDOUT_1: Phrase = Phrase::new(
    "把「代价最小」换成「得分最大」：相同 +1，错配和空位各 −1。问题从改几次变成怎么排最好。",
    "Swap cheapest for best score: +1 for a match, −1 for a mismatch or gap. The question turns from how many edits into what the best arrangement is.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "S[i][j] = max( 上 −1, 左 −1, 对角 +1 或 −1 )：和上一屏同一套路，只是取最小换成了取最大。",
    "S[i][j] = max(above −1, left −1, diagonal +1 or −1): the same shape as the last screen, with max in place of min.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "全局比对读右下角；局部比对允许任意格从 0 重来，所以能从中间起头，答案取全表最高分——两者常常不在同一格。",
    "Global alignment reads the bottom-right cell; local alignment may restart from 0 anywhere, so it can begin mid-sequence and its answer is the best cell anywhere — the two are often in different places.",
);
const HANDOUT_4: Phrase = Phrase::new(
    "格子颜色只看好坏：青绿正分，暗红负分。按 M 切到局部，先猜最高分会落在哪一段，再按 → 走完核对。",
    "Cell colour is only good or bad: teal positive, dark red negative. Press M for local, guess where the best score lands, then press → to the end.",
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
        self.mode = match self.mode {
            AlignMode::Global => AlignMode::Local,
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

    #[test]
    fn the_panel_starts_neutral_and_ends_complete() {
        let demo = Demo::new(&Options::default());
        let first = demo.stats(0, Lang::Zh);
        assert_eq!(first[0], "全局 NW");
        assert!(first[2].contains('—'));
        let last = demo.stats(demo.timeline_len() - 1, Lang::Zh);
        assert!(last[2].contains('%'));
        assert!(last[3].contains('·'));
    }

    #[test]
    fn the_narration_reads_the_cell_as_a_score() {
        let demo = Demo::new(&Options::default());
        let line = demo.narration(2, Lang::Zh);
        assert!(line.contains("D[0][2]"), "{line}");
        assert!(line.contains("得分 -2"), "{line}");
    }

    #[test]
    fn the_mode_key_flips_the_recurrence() {
        let mut demo = Demo::new(&Options::default());
        demo.toggle_parameter();
        assert!(demo.stats(0, Lang::Zh)[0].contains("局部"));
    }
}
