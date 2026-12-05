//! Seed and extend: the dot matrix behind a database search.
//!
//! The screen never fills a table. One sequence runs down, the other across,
//! and a dot marks every place a short exact match starts. The dots that share
//! a diagonal are one similar stretch; the diagonals long enough to bother with
//! are extended past a couple of mismatches, and that is the answer a full
//! alignment would have taken far longer to reach.

use bevy::prelude::*;
use helixsvg::Anchor;

use helixplay_core::dotplot::{EXAMPLES, Example, MIN_SPAN, Params};

use crate::cli::Options;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Demo, Driver, Knob, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// One matrix with its two axes, and one line under it: a stage.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::DotPlot,
    name: Phrase::new("点阵与种子", "Dot matrix and seeds"),
    subtitle: Phrase::new(
        "种子延伸 · 对角线即相似段",
        "Seed and extend · diagonals first",
    ),
    tagline: Phrase::new(
        "两条序列当坐标轴，点连成线的地方才值得比",
        "Two sequences as axes: the dots that line up are worth aligning",
    ),
    template: PAGE,
    category: crate::scene::Category::Pairwise,
    aliases: &["dotplot", "dot", "seed", "seeds", "blast"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3, HANDOUT_4],
};

const HANDOUT_1: Phrase = Phrase::new(
    "全表 320 格，而库中有数十亿碱基，不可能把每条序列都排满。把两条序列作为两个坐标轴，短串相同处打点；点连成的对角线才是相似的区域。",
    "The full table has 320 cells, a library has billions of bases, and no one aligns every pair. Put the two sequences on the axes and dot each matching short word: the diagonals that form are where the similarity is.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "最直接的做法只认完全一致的长串，错一个字母即中断，一条对角线因此断成数截。每截足够长才保留，再向两侧延伸并允许少量错配，数截即可接回一段。",
    "The direct version keeps only exactly matching runs, so one wrong letter breaks a diagonal into pieces. Pieces long enough survive, are extended outwards allowing a few mismatches, and several pieces rejoin into one segment.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "种子可以有多长？允许 k 个错配时，把长 n 的串切成 k+1 段，k 个错配最多破坏 k 段，故至少一段完全正确：l <= n/(k+1)。",
    "How long can a seed be? With k mismatches allowed, cut a window of length n into k+1 pieces; k mismatches spoil at most k of them, so one is exact: l <= n/(k+1).",
);
const HANDOUT_4: Phrase = Phrase::new(
    "把种子长度由 1 增到 3，点数由八十降到十几个，结论不变。BLAST 默认 11 个字母；这里用 1 才看得见点。长种子减少查找次数，也漏掉较短的相似段。",
    "Raising the seed from one letter to three cuts the dots from eighty to a dozen and leaves the answer alone. BLAST uses eleven by default; one is used here so that dots are visible. Long seeds search faster and miss shorter similarities.",
);

/// Bar knob: the seed length.
const SEED_LABEL: Phrase = Phrase::new("种子", "seed");

const OPENING: Phrase = Phrase::new(
    "二十乘十六的表可以排满，几十亿条怎么排？点阵把两条序列当轴，一致处打点",
    "A 20 by 16 table can be filled; billions of pairs cannot. The dot plot puts the sequences on the axes and dots the matches, so how is a real search done?",
);
const SCAN_ROW: Phrase = Phrase::new("行", "row");
const SCAN_HITS: Phrase = Phrase::new("点", "dots");
const FILTER: Phrase = Phrase::new("段", "runs");
const PAIR: Phrase = Phrase::new("成对", "pair");
const CELLS: Phrase = Phrase::new("格", "cells");
const SCORE: Phrase = Phrase::new("分", "score");
const BEST: Phrase = Phrase::new("最好的一段", "the best stretch");

/// Space between two cells, so a dot reads as a dot.
const GAP: f32 = 3.0;
/// Room above the matrix for the target's letters.
const AXIS_BAND: f32 = 30.0;
/// Space left of the matrix for the query's letters.
const GUTTER: f32 = 60.0;
/// Band under the matrix for the caption. The matrix reaches the bottom of the
/// canvas, so this line stays inside the picture rather than on a footer the
/// picture would have to leave room for.
const CAPTION_BAND: f32 = 48.0;

/// Where everything sits for the current example.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    /// Size of one cell.
    pub cell: Vec2,
    /// Cell plus the gap between cells.
    pub step: f32,
    /// Centre of the cell at row 0, column 0.
    pub first: Vec2,
    /// Font size of a residue.
    pub letter: f32,
    /// Baseline of the caption line, at the page's left edge.
    pub caption: Vec2,
}

impl Default for Layout {
    fn default() -> Self {
        Self::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE), 20, 16)
    }
}

impl Layout {
    /// Fits `rows` query bases against `columns` target bases.
    ///
    /// The matrix is a picture whose height the rows set, so it takes the
    /// canvas: the stage proper would leave it a third of the page too short
    /// for the twenty rows the examples have.
    pub fn compute(frame: &Frame, rows: usize, columns: usize) -> Self {
        let canvas = frame.main;
        let rows = rows.max(1) as f32;
        let columns = columns.max(1) as f32;
        let vertical = (canvas.height() - AXIS_BAND - CAPTION_BAND) / rows;
        let horizontal = (canvas.width() - GUTTER) / columns;
        let step = vertical.min(horizontal).clamp(9.0, 32.0);
        let cell = Vec2::splat(step - GAP);
        let width = columns * step - GAP;
        let height = rows * step - GAP;
        let first = Vec2::new(
            canvas.center().x - width * 0.5 + cell.x * 0.5,
            canvas.min.y + CAPTION_BAND + height - cell.y * 0.5,
        );
        Self {
            cell,
            step,
            first,
            letter: (cell.x * 0.62).clamp(9.0, 20.0),
            caption: Vec2::new(
                first.x - cell.x * 0.5,
                canvas.min.y + CAPTION_BAND * 0.5,
            ),
        }
    }

    /// Centre of the cell at `row`, `column`.
    pub fn cell_at(&self, row: usize, column: usize) -> Vec2 {
        self.first + Vec2::new(column as f32 * self.step, -(row as f32) * self.step)
    }

    /// Where the query letter of `row` sits, left of the matrix.
    pub fn query_label(&self, row: usize) -> Vec2 {
        let at = self.cell_at(row, 0);
        Vec2::new(at.x - self.cell.x * 0.5 - 14.0, at.y)
    }

    /// Where the target letter of `column` sits, above the matrix.
    pub fn target_label(&self, column: usize) -> Vec2 {
        let at = self.cell_at(0, column);
        Vec2::new(at.x, at.y + self.cell.y * 0.5 + 15.0)
    }
}

/// What a cell is showing right now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Look {
    /// Nothing has landed here.
    Empty,
    /// A seed, before the filter ran.
    Dot,
    /// A seed on a run long enough to extend.
    Kept,
    /// A seed on a run the filter dropped.
    Dropped,
    /// A base of a high-scoring pair, and whether the two agree.
    Pair { agree: bool, best: bool },
}

/// One cell of the matrix.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    /// Query row.
    pub row: usize,
    /// Target column.
    pub column: usize,
}

/// A text line belonging to the matrix.
#[derive(Component)]
pub enum Part {
    /// The query letter of a row.
    Query(usize),
    /// The target letter of a column.
    Target(usize),
    /// The line under the matrix.
    Caption,
}

/// One example at one seed length.
pub struct State {
    trace: helixplay_core::dotplot::DotTrace,
    example: Example,
    params: Params,
    layout: Layout,
    revision: u64,
}

impl State {
    /// Opens the example and seed length asked for, else the first of both.
    pub fn new(options: &Options) -> Self {
        let example = options
            .example
            .as_deref()
            .and_then(|id| EXAMPLES.iter().find(|entry| entry.id == id).copied())
            .unwrap_or(EXAMPLES[0]);
        let params = Params::default();
        Self {
            trace: example.trace(params),
            example,
            params,
            layout: Layout::default(),
            revision: 0,
        }
    }

    /// Clamps a tick to the trace.
    fn clamp(&self, tick: usize) -> usize {
        tick.min(self.trace.timeline_len() - 1)
    }

    /// How `(row, column)` should be painted at `tick`.
    fn look(&self, row: usize, column: usize, tick: usize) -> Look {
        let trace = &self.trace;
        let shown = trace.hsps_shown(tick);
        let mut hit: Option<(bool, bool)> = None;
        for (index, hsp) in trace.hsps().iter().enumerate().take(shown) {
            let Some((at, agree)) = trace.hsp_cell(hsp, row) else {
                continue;
            };
            if at != column {
                continue;
            }
            // Pairs can overlap, so the answer has to win the cell outright
            // rather than lose it to whichever pair was drawn first.
            let best = trace.is_final(tick) && index == trace.best();
            if best {
                hit = Some((agree, true));
                break;
            }
            if hit.is_none() {
                hit = Some((agree, false));
            }
        }
        if let Some((agree, best)) = hit {
            return Look::Pair { agree, best };
        }
        if row >= trace.rows_shown(tick) || !trace.is_seed(row, column) {
            return Look::Empty;
        }
        if !trace.runs_shown(tick) {
            return Look::Dot;
        }
        let kept = trace.kept().iter().any(|index| {
            let run = trace.runs()[*index];
            run.rows(trace.k()).contains(&row) && run.column(row) == column as isize
        });
        if kept { Look::Kept } else { Look::Dropped }
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::DotPlot
    }

    fn speed(&self) -> f32 {
        // One state is one diagonal being swept: half a second each is a scan.
        2.0
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn phase(&self, tick: usize) -> Phase {
        match self.trace.stage_at(self.clamp(tick)) {
            helixplay_core::dotplot::Stage::Scan(_) => Phase::Scan,
            _ => Phase::Search,
        }
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let trace = &self.trace;
        let tick = self.clamp(tick);
        let rows = trace.query().len().saturating_sub(trace.k()) + 1;
        vec![
            format!(
                "{} {} × {}",
                AXES.get(lang),
                trace.query().len(),
                trace.target().len()
            ),
            format!(
                "{} k{} · {} {}",
                SEED.get(lang),
                trace.k(),
                SCAN_HITS.get(lang),
                trace.seeds().len()
            ),
            format!(
                "{} {} · {} {}",
                trace.runs().len(),
                FILTER.get(lang),
                LONG_ENOUGH.get(lang),
                trace.kept().len()
            ),
            format!(
                "{} {}/{} · {} {}",
                PAIR.get(lang),
                trace.hsps_shown(tick),
                trace.hsps().len(),
                SCORE.get(lang),
                trace.best_score()
            ),
            format!("{} {}/{}", SCAN_ROW.get(lang), trace.rows_shown(tick), rows),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let trace = &self.trace;
        let tick = self.clamp(tick);
        match trace.stage_at(tick) {
            helixplay_core::dotplot::Stage::Ask => format!(
                "{}\n{} {} {}",
                OPENING.get(lang),
                trace.cells(),
                CELLS.get(lang),
                FULL.get(lang)
            ),
            helixplay_core::dotplot::Stage::Scan(row) => {
                let hits = trace.seeds_in(row).len();
                let columns: Vec<String> = trace
                    .seeds_in(row)
                    .iter()
                    .take(5)
                    .map(|column| (column + 1).to_string())
                    .collect();
                let tail = if columns.is_empty() {
                    String::new()
                } else {
                    format!(" · {} {}", COLUMN.get(lang), columns.join(" "))
                };
                format!(
                    "{} {} · {} {hits}{tail}",
                    SCAN_ROW.get(lang),
                    row + 1,
                    SCAN_HITS.get(lang)
                )
            }
            helixplay_core::dotplot::Stage::Filter => format!(
                "{} {} · {} {} · {} {MIN_SPAN}",
                trace.runs().len(),
                FILTER.get(lang),
                DROPPED.get(lang),
                trace.runs().len() - trace.kept().len(),
                FLOOR.get(lang)
            ),
            helixplay_core::dotplot::Stage::Extend(index) => {
                match trace.hsps().get(index) {
                    Some(hsp) => format!(
                        "{} {} · {} {} · {} {} · {}",
                        PAIR.get(lang),
                        trace.hsps_shown(tick),
                        hsp.len(),
                        SPLICED.get(lang),
                        hsp.mismatches,
                        MISMATCHES.get(lang),
                        scored(hsp.score(), lang)
                    ),
                    None => OPENING.get(lang).to_owned(),
                }
            }
            helixplay_core::dotplot::Stage::Verdict => {
                match trace.hsps().get(trace.best()) {
                    Some(hsp) => {
                        format!("{} · {}", BEST.get(lang), scored(hsp.score(), lang))
                    }
                    None => OPENING.get(lang).to_owned(),
                }
            }
        }
    }

    fn example_name(&self, lang: Lang) -> String {
        match lang {
            Lang::Zh => self.example.zh.to_owned(),
            Lang::En => self.example.en.to_owned(),
        }
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    fn example_count(&self) -> usize {
        EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        EXAMPLES
            .iter()
            .position(|entry| entry.id == self.example.id)
            .unwrap_or(0)
    }

    fn next_example(&mut self) {
        let index = EXAMPLES
            .iter()
            .position(|entry| entry.id == self.example.id)
            .unwrap_or(0);
        self.set_example(EXAMPLES[(index + 1) % EXAMPLES.len()]);
    }

    fn knobs(&self, _lang: Lang) -> Vec<Knob> {
        vec![Knob::new(SEED_LABEL, self.params.k.to_string())]
    }

    /// Longer seeds: fewer dots, and only the long diagonals survive.
    fn turn(&mut self, index: usize) {
        if index != 0 {
            return;
        }
        self.params = self.params.next();
        self.trace = self.example.trace(self.params);
        self.revision += 1;
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(example) = EXAMPLES.iter().find(|entry| entry.id == id).copied() else {
            return false;
        };
        self.set_example(example);
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.layout = Layout::compute(
            &Frame::of(ctx.window, PAGE),
            self.trace.query().len(),
            self.trace.target().len(),
        );
        render(ctx, self.layout, &self.trace);
        self.revision += 1;
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl State {
    /// Switches examples, keeping the seed length.
    fn set_example(&mut self, example: Example) {
        if example.id == self.example.id {
            return;
        }
        self.example = example;
        self.trace = example.trace(self.params);
        self.revision += 1;
    }
}

/// Stats and narration words kept next to the code that prints them.
const AXES: Phrase = Phrase::new("轴", "axes");
const SEED: Phrase = Phrase::new("种子", "seed");

const LONG_ENOUGH: Phrase = Phrase::new("够长", "long enough");
const FULL: Phrase = Phrase::new("格要全算", "cells to fill");
const DROPPED: Phrase = Phrase::new("丢", "drop");
const FLOOR: Phrase = Phrase::new("门槛", "floor");
const SPLICED: Phrase = Phrase::new("格", "bases");
const COLUMN: Phrase = Phrase::new("列", "col");
const KEPT: Phrase = Phrase::new("够长", "kept");
const MISMATCHES: Phrase = Phrase::new("错配", "mismatches");

/// A score in the order its language writes it: `9 分` but `score 9`.
fn scored(score: i32, lang: Lang) -> String {
    match lang {
        Lang::Zh => format!("{score} {}", SCORE.get(lang)),
        Lang::En => format!("{} {score}", SCORE.get(lang)),
    }
}

/// Font size of the caption line under the matrix.
const CAPTION_TEXT: f32 = 16.0;

/// The baseline of a letter whose ink is centred on `at`.
fn letter_line(at: Vec2, size: f32) -> Vec2 {
    Vec2::new(at.x, textgfx::baseline_of_middle(at.y, Face::Mono, size))
}

/// Spawns the matrix, its two axes and the caption.
fn render(
    ctx: &mut BuildCtx,
    layout: Layout,
    trace: &helixplay_core::dotplot::DotTrace,
) {
    for row in 0..trace.query().len() {
        let at = layout.query_label(row);
        Run::new(
            &String::from(trace.query()[row] as char),
            Face::Mono,
            layout.letter,
            theme::TEXT_DIM,
        )
        .draw(
            ctx,
            letter_line(at, layout.letter),
            Anchor::East,
            (Part::Query(row), ViewMarker::DotPlot),
        );
        for column in 0..trace.target().len() {
            let at = layout.cell_at(row, column);
            ctx.commands.spawn((
                Sprite::from_color(theme::NEUTRAL, layout.cell),
                Transform::from_xyz(at.x, at.y, 0.0),
                Cell { row, column },
                ViewMarker::DotPlot,
            ));
        }
    }
    for column in 0..trace.target().len() {
        let at = layout.target_label(column);
        Run::new(
            &String::from(trace.target()[column] as char),
            Face::Mono,
            layout.letter,
            theme::TEXT_DIM,
        )
        .draw(
            ctx,
            letter_line(at, layout.letter),
            Anchor::Center,
            (Part::Target(column), ViewMarker::DotPlot),
        );
    }
    Run::new("", Face::Ui, CAPTION_TEXT, theme::TEXT_SECONDARY).draw(
        ctx,
        layout.caption,
        Anchor::West,
        (Part::Caption, ViewMarker::DotPlot),
    );
}

/// Repaints the dots, the pair bands and the caption.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<crate::loc::Loc>,
    mut cells: Query<(&Cell, &mut Sprite)>,
    mut parts: Query<(&Part, &mut Text2d, &mut TextColor, &mut Transform)>,
    mut frame: Local<Option<(usize, u64, Lang)>>,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let tick = state.clamp(playback.tick());
    let key = (tick, state.revision, loc.lang);
    if *frame == Some(key) {
        return;
    }
    *frame = Some(key);

    for (cell, mut sprite) in &mut cells {
        sprite.color = paint(state.look(cell.row, cell.column, tick));
    }

    let caption = caption(state, tick, loc.lang);
    let layout = state.layout;
    for (part, mut text, mut color, mut transform) in &mut parts {
        match part {
            Part::Query(row) => {
                let at = layout.query_label(*row);
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    letter_line(at, layout.letter),
                    Anchor::East,
                    layout.letter,
                );
            }
            Part::Target(column) => {
                let at = layout.target_label(*column);
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    letter_line(at, layout.letter),
                    Anchor::Center,
                    layout.letter,
                );
            }
            Part::Caption => {
                if text.0 != caption {
                    text.0 = caption.clone();
                }
                *color = TextColor(if state.trace.is_final(tick) {
                    theme::MATCH
                } else {
                    theme::TEXT_SECONDARY
                });
            }
        }
    }
}

/// Colour of one cell in one look.
fn paint(look: Look) -> Color {
    match look {
        Look::Empty => theme::mix(theme::BG, theme::NEUTRAL, 0.38),
        Look::Dot => theme::mix(theme::BG, theme::ACCENT, 0.60),
        Look::Dropped => theme::mix(theme::BG, theme::ACCENT, 0.20),
        Look::Kept => theme::mix(theme::BG, theme::WARM, 0.55),
        Look::Pair {
            agree: true,
            best: false,
        } => theme::mix(theme::BG, theme::MATCH, 0.55),
        Look::Pair {
            agree: true,
            best: true,
        } => theme::mix(theme::BG, theme::MATCH, 0.85),
        Look::Pair { agree: false, .. } => theme::mix(theme::BG, theme::MISS, 0.62),
    }
}

/// The line under the matrix: what the tick just did, in numbers.
fn caption(state: &State, tick: usize, lang: Lang) -> String {
    use helixplay_core::dotplot::Stage;
    let trace = &state.trace;
    match trace.stage_at(tick) {
        Stage::Ask => format!("{} {}", trace.cells(), CELLS.get(lang)),
        Stage::Scan(row) => format!(
            "{} {} · {} {}",
            SCAN_ROW.get(lang),
            row + 1,
            SCAN_HITS.get(lang),
            trace.seeds_in(row).len()
        ),
        Stage::Filter => format!(
            "{} {} · {} {}",
            trace.runs().len(),
            FILTER.get(lang),
            KEPT.get(lang),
            trace.kept().len()
        ),
        Stage::Extend(index) => match trace.hsps().get(index) {
            Some(hsp) => format!(
                "HSP {} · {}/{} · {}",
                index + 1,
                hsp.matches,
                hsp.len(),
                scored(hsp.score(), lang)
            ),
            None => String::new(),
        },
        Stage::Verdict => match trace.hsps().get(trace.best()) {
            Some(hsp) => format!(
                "{} · {}/{} · {}",
                BEST.get(lang),
                hsp.matches,
                hsp.len(),
                scored(hsp.score(), lang)
            ),
            None => String::new(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout() -> Layout {
        Layout::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE), 20, 16)
    }

    #[test]
    fn cells_do_not_overlap_and_read_top_down() {
        let layout = layout();
        let mut seen = Vec::new();
        for row in 0..20 {
            for column in 0..16 {
                seen.push(layout.cell_at(row, column));
            }
        }
        assert_eq!(seen.len(), 320);
        for (index, point) in seen.iter().enumerate() {
            assert!(!seen[index + 1..].contains(point), "{point:?} twice");
        }
        assert!(layout.cell_at(1, 0).y < layout.cell_at(0, 0).y);
        assert!(layout.cell_at(0, 1).x > layout.cell_at(0, 0).x);
    }

    #[test]
    fn the_matrix_stays_clear_of_the_panels() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let layout = Layout::compute(&frame, 20, 16);
        let left = layout.cell_at(0, 0).x - layout.cell.x * 0.5;
        let right = layout.cell_at(0, 15).x + layout.cell.x * 0.5;
        let top = layout.cell_at(0, 0).y + layout.cell.y * 0.5;
        let bottom = layout.cell_at(19, 0).y - layout.cell.y * 0.5;
        assert!(right < 520.0, "matrix runs under the statistics panel");
        assert!(left > frame.left());
        assert!(top + AXIS_BAND <= frame.main.max.y + 1.0);
        assert!(bottom >= frame.main.min.y);
        assert!(layout.caption.y < bottom);
    }

    #[test]
    fn the_axes_sit_outside_the_matrix() {
        let layout = layout();
        assert!(layout.query_label(0).x < layout.cell_at(0, 0).x - layout.cell.x * 0.5);
        assert!(layout.target_label(0).y > layout.cell_at(0, 0).y + layout.cell.y * 0.5);
    }

    #[test]
    fn every_tick_says_something_in_both_languages() {
        let state = State::new(&Options::default());
        for tick in 0..state.timeline_len() {
            assert!(!state.narration(tick, Lang::Zh).is_empty(), "{tick}");
            assert!(!state.narration(tick, Lang::En).is_empty(), "{tick}");
            assert_eq!(state.stats(tick, Lang::Zh).len(), 5);
        }
    }

    #[test]
    fn the_opening_asks_and_the_last_tick_answers() {
        let state = State::new(&Options::default());
        assert!(state.narration(0, Lang::Zh).contains('？'));
        assert!(state.narration(0, Lang::En).contains('?'));
        assert!(state.trace.is_final(state.timeline_len() - 1));
    }

    #[test]
    fn m_walks_the_seed_length_and_keeps_the_answer() {
        let mut state = State::new(&Options::default());
        assert_eq!(state.trace.k(), 1);
        assert_eq!(state.trace.seeds().len(), 80);
        state.turn(0);
        assert_eq!(state.trace.k(), 2);
        assert_eq!(state.trace.best_score(), 9);
        state.turn(0);
        assert_eq!(state.trace.k(), 3);
        state.turn(0);
        assert_eq!(state.trace.k(), 1);
        assert!(state.timeline_len() > 1);
    }

    #[test]
    fn both_examples_are_selectable() {
        let mut state = State::new(&Options::default());
        assert_eq!(state.example.id, "seed-hsp");
        assert!(state.select_example("seed-repeat"));
        assert_eq!(state.trace.hsps().len(), 4);
        assert!(!state.select_example("nope"));
        state.next_example();
        assert_eq!(state.example.id, "seed-hsp");
    }

    #[test]
    fn a_cell_only_shows_a_dot_after_its_row_is_scanned() {
        let state = State::new(&Options::default());
        let tick = 1;
        for row in 0..state.trace.query().len() {
            for column in 0..state.trace.target().len() {
                if !state.trace.is_seed(row, column) {
                    continue;
                }
                let look = state.look(row, column, tick);
                if row < state.trace.rows_shown(tick) {
                    assert_eq!(look, Look::Dot, "row {row} col {column}");
                } else {
                    assert_eq!(look, Look::Empty, "row {row} col {column}");
                }
            }
        }
    }

    #[test]
    fn the_best_pair_is_the_one_that_stays_lit() {
        let state = State::new(&Options::default());
        let last = state.timeline_len() - 1;
        let best = &state.trace.hsps()[state.trace.best()];
        let (column, agree) = state.trace.hsp_cell(best, best.from).unwrap();
        assert_eq!(
            state.look(best.from, column, last),
            Look::Pair { agree, best: true }
        );
    }
}
