//! Scoring-based sequence alignment: the table read as a score.
//!
//! Same grid as the edit-distance scene, with a match earning and a mismatch
//! or gap paying. The recurrence is the parameter the reader can flip: global
//! Needleman-Wunsch, or local Smith-Waterman, which may restart from zero
//! anywhere and whose answer is the best cell anywhere in the table. The bar's
//! second button walks the price lists: per column, a steep opening, then a
//! cheaper one, which is where two short gaps start to beat one long gap again.

use bevy::prelude::*;
use helixplay_core::align::{AlignMode, AlignTrace, EXAMPLES, GapCost, StepFrom};
use helixplay_core::score::Scoring;

use crate::cli::Options;
use crate::loc::{Lang, Phrase};
use crate::scene::table::{self, Table};
use crate::scene::{BuildCtx, Driver, Knob, Meta, Phase, Scene};

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Align,
    name: Phrase::new("序列比对", "Sequence alignment"),
    subtitle: Phrase::new("序列比对 · 逐格回放", "Sequence alignment · cell by cell"),
    tagline: Phrase::new(
        "匹配加正分，错配与空位扣分，总分最高的排法即最优比对",
        "Matches earn and mismatches or gaps pay; the highest total is the best alignment",
    ),
    template: crate::layout::Template::Figure,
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
/// Bar knob: how much of the two ends the alignment has to use.
const MODE_LABEL: Phrase = Phrase::new("模式", "mode");
/// Bar knob: what one gap costs.
const GAPS_LABEL: Phrase = Phrase::new("空位价目", "gap prices");
/// Every gap column priced on its own.
const PER_COLUMN: Phrase = Phrase::new("逐格", "per column");
/// Suffix on the mode line when runs are priced instead of columns.
const AFFINE: Phrase = Phrase::new("仿射", "affine");
/// Unit after the run count.
const RUNS: Phrase = Phrase::new("段", "runs");
/// Price of opening a gap run.
const OPEN: Phrase = Phrase::new("开", "open");
/// Price of extending a gap run.
const EXTEND: Phrase = Phrase::new("续", "extend");
/// Best score so far during the fill.
const RUNNING_BEST: Phrase = Phrase::new("当前最高", "best so far");
/// Nothing to align.
const NO_ALIGNMENT: Phrase =
    Phrase::new("没有可比的相似片段", "no similar segment found");
/// The question the screen answers, said before any cell is filled. It does not
/// lean on the edit-distance screen: the gallery can open this one first.
const OPENING: Phrase = Phrase::new(
    "同一张网格，读法换成打分：相同 +1，错配与空位 −1，总分最高的排法是什么？",
    "The same grid read as a score, +1 for a match and -1 for a mismatch or gap: which arrangement scores highest?",
);
/// The same question once runs are priced instead of columns. The price itself
/// is deliberately not in the sentence: the bar walks three price lists and
/// the panel's last row carries the numbers.
const OPENING_AFFINE: Phrase = Phrase::new(
    "仿射罚分：开一段空位付一笔，每延长一格再付一笔；两段各一格，还是并成一段？",
    "Affine gaps, one payment to open and another per extension: two gaps of one, or one gap of two?",
);
/// Winning-table phrases for the fill phase.
const PICK_M: Phrase = Phrase::new("取 M，配对", "M wins: residues pair up");
const PICK_X_OPEN: Phrase =
    Phrase::new("取 X，空位从这里开", "X wins: the run opens here");
const PICK_X_EXTEND: Phrase =
    Phrase::new("取 X，空位再延一格", "X wins: the run extends");
const PICK_Y_OPEN: Phrase =
    Phrase::new("取 Y，空位从这里开", "Y wins: the run opens here");
const PICK_Y_EXTEND: Phrase =
    Phrase::new("取 Y，空位再延一格", "Y wins: the run extends");
/// Traceback phrases: which way the path came and what that move cost.
const BACK_M: Phrase = Phrase::new("← 对角（配对）", "← diagonal (paired)");
const BACK_X_OPEN: Phrase = Phrase::new(
    "← 上（这一段空位的第一格，付开启）",
    "← up (first column of the run: pays the open)",
);
const BACK_X_EXTEND: Phrase = Phrase::new("← 上（只付延伸）", "← up (extend only)");
const BACK_Y_OPEN: Phrase = Phrase::new(
    "← 左（这一段空位的第一格，付开启）",
    "← left (first column of the run: pays the open)",
);
const BACK_Y_EXTEND: Phrase = Phrase::new("← 左（只付延伸）", "← left (extend only)");
/// Closing sentence under the affine model.
const AFFINE_DONE: Phrase = Phrase::new(
    "回到起点：这条路径就是仿射模型下的最优比对",
    "back at the origin: this path is the best alignment under the affine model",
);

const HANDOUT_1: Phrase = Phrase::new(
    "序列比对为两条序列的每种排法打分：相同记 +1，错配与空位各记 −1，取总分最高的排法。问题由改几次变为怎么排，替换分数取自打分矩阵，空位的罚分规则见空位罚分一节。",
    "Alignment scores every arrangement of two sequences: +1 for a match, -1 for a mismatch or a gap, and the arrangement with the highest total wins. The question changes from how many edits to how to line them up; substitution scores come from the scoring matrix, gap costs from the gap model.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "S[i][j] = max(上 −1, 左 −1, 对角 +1 或 −1)，与网格最长路是同一张表：对角步把两个字母配成一对，横竖步引入一个空位，只是求和改成了取最大。",
    "S[i][j] = max(above - 1, left - 1, diagonal +1 or -1): the same grid as the tourist problem, with a diagonal step pairing two letters, a horizontal or vertical step introducing a gap, and maximum in place of sum.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "边界决定比对类型：全局两端空位都计罚；半全局只罚一端，用于短片段贴长参考；局部首行首列置零，最高分可在任意位置，只报一段保守区。回溯给出一条最优路径；格子青绿为正分，暗红为负分。",
    "The boundaries define the variant: global charges gaps at both ends, semi-global at one end only, which places a short read on a long reference, and local zeroes the first row and column. Traceback returns one optimal path; cyan cells score positive, dark red negative.",
);
const HANDOUT_4: Phrase = Phrase::new(
    "空位罚分取仿射形式 G(l) = open + (l-1)*extend：开启付 open，延长付 extend。三档为线性、open 3/1、open 2/1；两处缺失在前者并成一段，后者拆成两段。",
    "Gaps are charged affine: G(l) = open + (l-1)*extend, one payment to open a run and a smaller one per base. The dial offers a linear cost, open 3 / extend 1 and open 2 / extend 1; two deletions merge in the first and split in the last.",
);

/// Alignment state: which example, its table, and the two parameters.
pub struct State {
    index: usize,
    table: Table,
    mode: AlignMode,
    scoring: Scoring,
    gaps: GapCost,
    revision: u64,
}

impl State {
    /// Builds the first example with the mode and gap model from the command
    /// line.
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
        // The price list starts at per-column and the bar's second button walks
        // it; `--affine` used to seed this, now `--turn 1` presses that button.
        let gaps = GapCost::Linear;
        Self {
            index: 0,
            table: Table::new(EXAMPLES[0].trace_with(mode, scoring, gaps)),
            mode,
            scoring,
            gaps,
            revision: 0,
        }
    }

    /// Current example.
    fn example(&self) -> &'static helixplay_core::align::PairExample {
        &EXAMPLES[self.index]
    }

    /// Rebuilds the table after the example, the mode or the gap model changed.
    fn rebuild(&mut self) {
        self.table.reset(
            self.example()
                .trace_with(self.mode, self.scoring, self.gaps),
        );
        self.revision += 1;
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Align
    }

    fn speed(&self) -> f32 {
        // Same grid as `edit`, same tempo: the reader is watching the
        // recurrence sweep the table, not reading one cell.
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
        let revealed = trace.revealed_path(tick).len();
        let done = revealed > 1 || (tick + 1 >= self.timeline_len());
        let mode = match self.mode {
            AlignMode::Global => GLOBAL.get(lang),
            AlignMode::Prefix => PREFIX.get(lang),
            AlignMode::Local => LOCAL.get(lang),
        };
        let mode = if self.gaps.is_affine() {
            format!("{mode} · {}", AFFINE.get(lang))
        } else {
            mode.to_owned()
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
        let mut lines = vec![mode, format!("{label} {score}"), identity, tally];
        if let GapCost::Affine { open, extend } = self.gaps {
            lines.push(format!(
                "{} {} {} · {} {} {} {}",
                table::GAPS.get(lang),
                trace.stats.gap_runs,
                RUNS.get(lang),
                OPEN.get(lang),
                -open,
                EXTEND.get(lang),
                -extend
            ));
        }
        lines
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        if tick == 0 {
            let opening = if self.gaps.is_affine() {
                OPENING_AFFINE
            } else {
                OPENING
            };
            return opening.get(lang).to_owned();
        }
        if self.gaps.is_affine() {
            affine_line(&self.table.trace, tick, lang)
        } else {
            table::line(&self.table, tick, lang)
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

    fn knobs(&self, lang: Lang) -> Vec<Knob> {
        let mode = match self.mode {
            AlignMode::Global => GLOBAL.get(lang),
            AlignMode::Prefix => PREFIX.get(lang),
            AlignMode::Local => LOCAL.get(lang),
        };
        let gaps = match self.gaps {
            GapCost::Linear => PER_COLUMN.get(lang).to_owned(),
            GapCost::Affine { open, extend } => format!(
                "{} {} {} {}",
                OPEN.get(lang),
                -open,
                EXTEND.get(lang),
                -extend
            ),
        };
        vec![Knob::new(MODE_LABEL, mode), Knob::new(GAPS_LABEL, gaps)]
    }

    /// Loosen the requirement one step at a time — global, then prefix (the
    /// ends may go unused), then local (the starts may go unused too) — or walk
    /// the three price lists.
    fn turn(&mut self, index: usize) {
        match index {
            0 => {
                self.mode = match self.mode {
                    AlignMode::Global => AlignMode::Prefix,
                    AlignMode::Prefix => AlignMode::Local,
                    AlignMode::Local => AlignMode::Global,
                };
            }
            1 => self.gaps = self.gaps.next(),
            _ => return,
        }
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

/// One line of commentary under the table when runs are priced.
///
/// The fill phase names all three tables and the winner; the traceback says
/// whether the gap cell under the cursor opened its run or merely lengthened
/// it, which is the whole difference from the linear model.
fn affine_line(trace: &AlignTrace, tick: usize, lang: Lang) -> String {
    let fill = trace.fill_steps();
    if trace.timeline_len() == 0 {
        return String::new();
    }
    if tick + 1 >= trace.timeline_len() {
        return AFFINE_DONE.get(lang).to_owned();
    }
    if tick < fill {
        let step = &trace.steps[tick];
        let cell = format!("D[{}][{}]", step.row, step.col);
        let Some(numbers) = step.affine else {
            return format!(
                "{cell} {} {} {}",
                table::BORDER.get(lang),
                table::SCORE.get(lang),
                step.value
            );
        };
        return format!(
            "{cell} M={} · X={} · Y={} → {}",
            numbers.m,
            numbers.x,
            numbers.y,
            pick_phrase(step.from, numbers.opened).get(lang)
        );
    }
    let Some(&(row, col)) = trace.revealed_path(tick).last() else {
        return String::new();
    };
    let cell = format!("D[{row}][{col}]");
    let back = table::BACK.get(lang);
    let step = &trace.steps[trace.step_of(row, col)];
    let Some(numbers) = step.affine else {
        return format!("{back} {cell} {}", table::BORDER.get(lang));
    };
    let phrase = match step.from {
        StepFrom::Up if numbers.opened => BACK_X_OPEN,
        StepFrom::Up => BACK_X_EXTEND,
        StepFrom::Left if numbers.opened => BACK_Y_OPEN,
        StepFrom::Left => BACK_Y_EXTEND,
        StepFrom::Diag | StepFrom::Zero | StepFrom::Border => BACK_M,
    };
    format!("{back} {cell} {}", phrase.get(lang))
}

/// Which table won and what that means in words.
fn pick_phrase(from: StepFrom, opened: bool) -> Phrase {
    match (from, opened) {
        (StepFrom::Up, true) => PICK_X_OPEN,
        (StepFrom::Up, false) => PICK_X_EXTEND,
        (StepFrom::Left, true) => PICK_Y_OPEN,
        (StepFrom::Left, false) => PICK_Y_EXTEND,
        _ => PICK_M,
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
    fn the_mode_button_walks_from_global_to_local() {
        let mut demo = demo();
        demo.turn(0);
        assert!(demo.stats(0, Lang::Zh)[0].contains("前缀"));
        demo.turn(0);
        assert!(demo.stats(0, Lang::Zh)[0].contains("局部"));
        demo.turn(0);
        assert!(demo.stats(0, Lang::Zh)[0].contains("全局"));
    }

    #[test]
    fn the_gap_button_walks_the_three_price_lists() {
        let mut demo = demo();
        let linear = demo.stats(demo.timeline_len() - 1, Lang::Zh);
        assert_eq!(linear.len(), 4);
        assert!(!linear[0].contains("仿射"));
        demo.turn(1);
        let steep = demo.stats(demo.timeline_len() - 1, Lang::Zh);
        assert!(steep[0].contains("仿射"), "{steep:?}");
        assert_eq!(steep.len(), 5);
        assert!(steep[4].contains('段'), "{steep:?}");
        assert!(steep[4].contains("开 3 续 1"), "{steep:?}");
        demo.turn(1);
        let cheap = demo.stats(demo.timeline_len() - 1, Lang::Zh);
        assert!(cheap[0].contains("仿射"), "{cheap:?}");
        assert!(cheap[4].contains("开 2 续 1"), "{cheap:?}");
        demo.turn(1);
        assert!(!demo.stats(0, Lang::Zh)[0].contains("仿射"));
    }

    #[test]
    fn the_affine_narration_names_the_three_tables() {
        let mut demo = demo();
        demo.turn(1);
        // Step 9 is the first interior cell of the default example: the border
        // steps carry no table values.
        let line = demo.narration(9, Lang::Zh);
        assert!(line.contains("M="), "{line}");
        assert!(line.contains("X="), "{line}");
        assert!(line.contains("Y="), "{line}");
    }

    #[test]
    fn the_affine_example_merges_the_two_deletions_then_splits_them_again() {
        let mut demo = Demo::new(&Options {
            scene: Some("align".to_owned()),
            example: Some("dna-indel".to_owned()),
            ..Default::default()
        });
        assert_eq!(demo.table().unwrap().trace.stats.gap_runs, 2);
        demo.turn(1);
        let last = demo.timeline_len() - 1;
        assert_eq!(demo.table().unwrap().trace.stats.gap_runs, 1);
        assert!(demo.stats(last, Lang::Zh)[4].contains("空位 1"));
        // The cheaper opening makes the same pair split again: the merge was
        // the price's doing.
        demo.turn(1);
        let last = demo.timeline_len() - 1;
        assert_eq!(demo.table().unwrap().trace.stats.gap_runs, 2);
        assert!(demo.stats(last, Lang::Zh)[4].contains("空位 2"));
    }
}
