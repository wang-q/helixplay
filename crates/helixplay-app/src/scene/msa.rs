//! Multiple alignment: several sequences spliced into one block.
//!
//! The three scenes before this one fill a table for two sequences. Here the
//! table has a row per sequence, and the work is the merge: the closest two
//! blocks are aligned, and the result then counts as one block that is aligned
//! against the next. The last phase reads the finished block back one column at
//! a time, because only columns where all rows agree can be compared.

use bevy::prelude::*;
use helixplay_core::msa::{EXAMPLES, MsaTrace};
use helixsvg::Anchor;

use crate::cli::Options;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// One block of letters and the mark row under it: a stage.
const PAGE: Template = Template::Figure;

/// Width reserved at the right for the statistics panel: a twelve-column block
/// would otherwise run under it.
const PANEL_CLEARANCE: f32 = 300.0;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Msa,
    name: Phrase::new("多序列比对", "Multiple alignment"),
    subtitle: Phrase::new(
        "多序列比对 · 一次并两块",
        "Multiple alignment · two blocks at a time",
    ),
    tagline: Phrase::new(
        "已并好的一块按整体参与下一次比对",
        "A finished block is aligned as a whole, not row by row",
    ),
    template: PAGE,
    category: crate::scene::Category::Multiple,
    aliases: &["msa", "multiple", "multi"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// Row count label.
const SEQUENCES: Phrase = Phrase::new("序列", "sequences");
/// How many merges are done.
const MERGED: Phrase = Phrase::new("已并", "merged");
/// Block width label.
const COLUMNS: Phrase = Phrase::new("列数", "columns");
/// Columns where every row agrees.
const CONSERVED: Phrase = Phrase::new("保守列", "conserved");
/// Label on the mark row under the block.
const MARKS: Phrase = Phrase::new("保守", "same");

/// The question, asked before the first merge.
const OPENING: Phrase = Phrase::new(
    "几条序列怎么排成一张表？先并最像的两块，再把已并好的块当作整体继续并",
    "How do several sequences become one table? Merge the closest pair, then treat the merged block as a whole",
);
/// Closing sentence once every column has been read.
const DONE: Phrase = Phrase::new(
    "全同的列可直接横向比较；其余列要先分清是替换还是空位，再逐行看",
    "identical columns compare directly across rows; elsewhere tell substitution from gap before reading down",
);

const HANDOUT_1: Phrase = Phrase::new(
    "两条序列的比对只需一张表；四、五条要排在一起时，难点不在打分而在列：一条序列插入一个空位，其余各行都须在同一位置插入，否则其后的列全部错位。",
    "Aligning two sequences needs one table; four or five together are hard not because of scoring but because of columns. Insert a gap in one sequence and every other row needs one at the same place, or everything after it shifts.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "做法分两步：先由两两得分构造一棵引导树，其拓扑决定合并顺序；再按该顺序两两合并。空位一旦放下就不再改动，已合并的块作为整体参与下一次比对。",
    "Two steps: build a guide tree from pairwise scores, whose topology fixes the order of merges; then merge in that order. Once a gap is placed it is never moved, and each finished block enters the next alignment as a whole.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "末行的星号标记完全保守的列：该列所有行字母相同才标出。这些列才是各行可以直接对齐比较的位置。",
    "The asterisks in the last row mark fully conserved columns, where every row holds the same letter. Those are the columns the rows can be compared at directly.",
);

/// Multiple-alignment state: which example, its trace, and where the block sits.
pub struct State {
    index: usize,
    trace: MsaTrace,
    layout: MsaLayout,
    window: Vec2,
    revision: u64,
}

impl State {
    /// Builds the first example for the command line.
    pub fn new(_options: &Options) -> Self {
        let trace = EXAMPLES[0].trace(Default::default());
        let window = Vec2::new(1600.0, 900.0);
        let layout = MsaLayout::compute(
            &Frame::of(window, PAGE),
            trace.names.len(),
            trace.columns,
        );
        Self {
            index: 0,
            trace,
            layout,
            window,
            revision: 0,
        }
    }

    /// Current example.
    fn example(&self) -> &'static helixplay_core::msa::MsaExample {
        &EXAMPLES[self.index]
    }

    /// Rebuilds the trace after the example changed.
    fn rebuild(&mut self) {
        self.trace = self.example().trace(Default::default());
        self.layout = MsaLayout::compute(
            &Frame::of(self.window, PAGE),
            self.trace.names.len(),
            self.trace.columns,
        );
        self.revision += 1;
    }

    /// Width of the block at `tick`; unmerged rows are still raw.
    fn width_at(&self, tick: usize) -> usize {
        self.trace
            .rows_at(tick)
            .iter()
            .map(|row| row.len())
            .max()
            .unwrap_or(0)
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Msa
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn phase(&self, tick: usize) -> Phase {
        if tick <= self.trace.merge_steps() {
            Phase::Merge
        } else {
            Phase::Scan
        }
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let trace = &self.trace;
        let merges = trace.merge_steps();
        let lit = trace.revealed_columns(tick);
        let conserved = trace.conserved[..lit].iter().filter(|same| **same).count();
        vec![
            format!("{} {}", SEQUENCES.get(lang), trace.names.len()),
            format!("{} {}/{}", MERGED.get(lang), tick.min(merges), merges),
            format!("{} {}", COLUMNS.get(lang), self.width_at(tick)),
            format!("{} {}/{}", CONSERVED.get(lang), conserved, lit),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let trace = &self.trace;
        let merges = trace.merge_steps();
        if tick == 0 {
            return OPENING.get(lang).to_owned();
        }
        if tick <= merges {
            return merge_line(trace, tick - 1, lang);
        }
        let column = trace.revealed_columns(tick).saturating_sub(1);
        if tick + 1 == trace.timeline_len() {
            return format!(
                "{}：{} 列里 {} 列全同",
                DONE.get(lang),
                trace.columns,
                trace.conserved_count()
            );
        }
        column_line(trace, column, lang)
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
        self.window = ctx.window;
        self.layout = MsaLayout::compute(
            &Frame::of(ctx.window, PAGE),
            self.trace.names.len(),
            self.trace.columns,
        );
        render(ctx, self.layout);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Sentence for one merge.
fn merge_line(trace: &MsaTrace, index: usize, lang: Lang) -> String {
    let step = &trace.steps[index];
    let left = block_label(trace, &step.left, lang);
    let right = block_label(trace, &step.right, lang);
    match lang {
        Lang::Zh => format!(
            "并 {} 与 {}：SP 得分 {}，表宽 {} 列",
            left,
            right,
            step.score,
            step.width()
        ),
        Lang::En => format!(
            "merge {} with {}: SP score {}, block {} wide",
            left,
            right,
            step.score,
            step.width()
        ),
    }
}

/// Names of a block: one sequence, a pair, or "first 等 n 条".
fn block_label(trace: &MsaTrace, members: &[usize], lang: Lang) -> String {
    let first = trace.names[members[0]].clone();
    match (members.len(), lang) {
        (1, _) => first,
        (2, _) => format!("{} + {}", first, trace.names[members[1]]),
        (count, Lang::Zh) => format!("{} 等 {} 条", first, count),
        (count, Lang::En) => format!("{} +{}", first, count - 1),
    }
}

/// Sentence for one column being read back.
fn column_line(trace: &MsaTrace, column: usize, lang: Lang) -> String {
    let covered = trace.covered.get(column).copied().unwrap_or(0);
    let residues: String = trace
        .rows
        .iter()
        .map(|row| row.as_bytes().get(column).copied().unwrap_or(b'-') as char)
        .collect();
    match lang {
        Lang::Zh if trace.conserved[column] => {
            format!("第 {} 列：{} —— {} 条全同", column + 1, residues, covered)
        }
        Lang::Zh => format!(
            "第 {} 列：{} —— {} 条里 {} 条相同",
            column + 1,
            residues,
            trace.names.len(),
            covered
        ),
        Lang::En if trace.conserved[column] => format!(
            "column {}: {} — all {} agree",
            column + 1,
            residues,
            covered
        ),
        Lang::En => format!(
            "column {}: {} — {} of {} agree",
            column + 1,
            residues,
            covered,
            trace.names.len()
        ),
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Space left of the block for the row names.
const GUTTER: f32 = 118.0;

/// Geometry of the block: a cell per residue, names in the gutter.
#[derive(Clone, Copy, Debug)]
pub struct MsaLayout {
    /// Edge length of one residue cell.
    pub cell: f32,
    /// Font size inside a cell.
    pub text: f32,
    /// Left edge of column 0.
    pub left: f32,
    /// Top edge of row 0.
    pub top: f32,
    /// Cells down.
    pub rows: usize,
    /// Cells across.
    pub cols: usize,
}

impl Default for MsaLayout {
    fn default() -> Self {
        Self::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE), 3, 12)
    }
}

impl MsaLayout {
    /// Fits the block into the canvas, leaving a row under it for the marks.
    ///
    /// The block is the picture, so it takes the canvas rather than the stage.
    /// It stays centred on the page; the width it may take is bounded by what
    /// is left of the statistics panel, and that bound is what stops a wide
    /// block from running under it.
    pub fn compute(frame: &Frame, rows: usize, cols: usize) -> Self {
        let canvas = frame.main;
        // Half the page, less the column the statistics panel keeps: the block
        // is centred, so this is how far its edge may reach.
        let half = (frame.safe.max.x - PANEL_CLEARANCE).max(120.0);
        let avail_w = (2.0 * half).max(120.0);
        let avail_h = canvas.height().max(120.0);
        let cell = (avail_w / cols.max(1) as f32)
            .min(avail_h / (rows as f32 + 2.0))
            .clamp(16.0, 80.0);
        let block_w = cols.max(1) as f32 * cell;
        // Block plus its mark row, centred in the canvas, so a four-row scene
        // does not float near the top. The mark row is drawn at `rows + 0.6`
        // cells (see `mark_pos`), so anything taller than that is empty space
        // the block pays for by moving up.
        let group_h = (rows.max(1) as f32 + 0.7) * cell;
        Self {
            cell,
            text: (cell * 0.50).clamp(9.0, 26.0),
            left: canvas.center().x - block_w * 0.5,
            top: canvas.center().y + group_h * 0.5,
            rows: rows.max(1),
            cols: cols.max(1),
        }
    }

    /// Font size of a row name.
    pub fn name_size(&self) -> f32 {
        self.text * 0.85
    }

    /// Font size of a conservation mark.
    pub fn mark_size(&self) -> f32 {
        self.text * 0.9
    }

    /// Centre of the cell at `(row, col)`.
    pub fn cell_center(&self, row: usize, col: usize) -> Vec2 {
        Vec2::new(
            self.left + (col as f32 + 0.5) * self.cell,
            self.top - (row as f32 + 0.5) * self.cell,
        )
    }

    /// Left edge of the name of `row`.
    pub fn name_pos(&self, row: usize) -> Vec2 {
        Vec2::new(self.left - GUTTER + 8.0, self.cell_center(row, 0).y)
    }

    /// Centre of the conservation mark under `col`.
    pub fn mark_pos(&self, col: usize) -> Vec2 {
        Vec2::new(
            self.left + (col as f32 + 0.5) * self.cell,
            self.top - (self.rows as f32 + 0.6) * self.cell,
        )
    }
}

/// Background of cell `(row, col)`; separate from [`Part`] because it carries
/// no text and the repaint systems must not fight over the same query.
#[derive(Component)]
pub struct Cell {
    /// Row of the cell.
    pub row: usize,
    /// Column of the cell.
    pub col: usize,
}

/// A residue, a row name, or a column mark.
#[derive(Component)]
pub enum Part {
    /// Residue at `(row, col)`.
    Glyph { row: usize, col: usize },
    /// Row name in the gutter.
    Name { row: usize },
    /// Conservation mark under column `col`.
    Mark { col: usize },
}

/// Block fill, so the merged rows read as one shape.
const CELL: Color = Color::srgba(0.075, 0.095, 0.130, 0.85);

/// The baseline of a run whose ink is centred on `at`.
fn centred(at: Vec2, face: Face, size: f32) -> Vec2 {
    Vec2::new(at.x, textgfx::baseline_of_middle(at.y, face, size))
}

/// Spawns the block, the names, the mark row and the sweep bar.
fn render(ctx: &mut BuildCtx, layout: MsaLayout) {
    let size = Vec2::splat(layout.cell * 0.92);
    for row in 0..layout.rows {
        for col in 0..layout.cols {
            let center = layout.cell_center(row, col);
            ctx.commands.spawn((
                Sprite::from_color(CELL, size),
                Transform::from_xyz(center.x, center.y, 0.0),
                Visibility::Hidden,
                Cell { row, col },
                ViewMarker::Msa,
            ));
            Run::new("", Face::Mono, layout.text, theme::TEXT).draw(
                ctx,
                centred(center, Face::Mono, layout.text),
                Anchor::Center,
                (Part::Glyph { row, col }, ViewMarker::Msa),
            );
        }
        let name = layout.name_pos(row);
        let name_size = layout.name_size();
        Run::new("", Face::Mono, name_size, theme::TEXT_SECONDARY).draw(
            ctx,
            centred(name, Face::Mono, name_size),
            Anchor::West,
            (Part::Name { row }, ViewMarker::Msa),
        );
    }

    for col in 0..layout.cols {
        let pos = layout.mark_pos(col);
        let mark_size = layout.mark_size();
        Run::new("", Face::Ui, mark_size, theme::MATCH).draw(
            ctx,
            centred(pos, Face::Ui, mark_size),
            Anchor::Center,
            (Part::Mark { col }, ViewMarker::Msa),
        );
    }

    // Name the mark row once, in the gutter it belongs to.
    let marks = layout.mark_pos(0);
    let name_size = layout.name_size();
    Run::new(MARKS.get(ctx.lang), Face::Ui, name_size, theme::TEXT_DIM).draw(
        ctx,
        centred(
            Vec2::new(marks.x - GUTTER + 8.0, marks.y),
            Face::Ui,
            name_size,
        ),
        Anchor::West,
        ViewMarker::Msa,
    );
}

/// Repaints the block for the current tick.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    mut gizmos: Gizmos,
    mut cells: Query<(&Cell, &mut Transform, &mut Visibility), Without<Part>>,
    mut parts: Query<
        (&Part, &mut Text2d, &mut TextColor, &mut Transform),
        Without<Cell>,
    >,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let trace = &state.trace;
    let layout = state.layout;
    let tick = playback.tick();
    let rows = trace.rows_at(tick);
    let merges = trace.merge_steps();
    let lit = trace.revealed_columns(tick);
    let merged = trace.merged_rows(tick);
    let newest = (1..=merges).contains(&tick).then(|| &trace.steps[tick - 1]);

    for (cell, mut transform, mut visibility) in &mut cells {
        // Only rows the block has reached get a cell; an unmerged row still
        // shows its raw letters, so giving it a background would claim an
        // alignment it does not have yet.
        let placed = merged.get(cell.row).copied().unwrap_or(false)
            && rows.get(cell.row).is_some_and(|row| cell.col < row.len());
        *visibility = if placed {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        let center = layout.cell_center(cell.row, cell.col);
        transform.translation.x = center.x;
        transform.translation.y = center.y;
    }

    for (part, mut text, mut color, mut transform) in &mut parts {
        match *part {
            Part::Glyph { row, col } => {
                let residue = rows
                    .get(row)
                    .and_then(|row| row.as_bytes().get(col))
                    .copied();
                let wanted =
                    residue.map(|r| (r as char).to_string()).unwrap_or_default();
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = match residue {
                    None => theme::TEXT,
                    Some(_) if !merged.get(row).copied().unwrap_or(false) => {
                        theme::TEXT_DIM
                    }
                    Some(b'-') => theme::GAP,
                    Some(_) if col < lit && trace.conserved[col] => theme::MATCH,
                    Some(_) => theme::TEXT,
                };
                let center = layout.cell_center(row, col);
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    centred(center, Face::Mono, layout.text),
                    Anchor::Center,
                    layout.text,
                );
            }
            Part::Name { row } => {
                let wanted = trace.names.get(row).cloned().unwrap_or_default();
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = if newest.is_some_and(|step| step.contains(row)) {
                    theme::WARM
                } else if merged.get(row).copied().unwrap_or(false) {
                    theme::TEXT_SECONDARY
                } else {
                    theme::TEXT_DIM
                };
                let pos = layout.name_pos(row);
                let size = layout.name_size();
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    centred(pos, Face::Mono, size),
                    Anchor::West,
                    size,
                );
            }
            Part::Mark { col } => {
                let shown = col < lit;
                let wanted = if !shown {
                    String::new()
                } else if trace.conserved[col] {
                    "*".to_owned()
                } else {
                    "\u{00b7}".to_owned()
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = if shown && trace.conserved[col] {
                    theme::MATCH
                } else {
                    theme::TEXT_DIM
                };
                let pos = layout.mark_pos(col);
                let size = layout.mark_size();
                // The mark is `*` or a middle dot: the mono face has
                // neither, so this row is set in the UI face.
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    centred(pos, Face::Ui, size),
                    Anchor::Center,
                    size,
                );
            }
        }
    }

    // The column being read gets a frame rather than a fill: a translucent bar
    // over the letters hides the very residues it points at.
    if let Some(col) = lit.checked_sub(1).filter(|_| tick > merges) {
        let top = layout.cell_center(0, col);
        let center = Vec2::new(
            top.x,
            top.y - (layout.rows as f32 - 1.0) * layout.cell * 0.5,
        );
        let size =
            Vec2::new(layout.cell * 0.94, layout.rows as f32 * layout.cell * 0.94);
        gizmos.rect_2d(center, size, theme::WARM);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_block_fits_the_window() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let layout = MsaLayout::compute(&frame, 4, 14);
        let right = layout.left + layout.cols as f32 * layout.cell;
        let bottom = layout.top - layout.rows as f32 * layout.cell;
        assert!(right - layout.left + GUTTER <= frame.safe.width());
        assert!(
            right <= frame.safe.max.x - PANEL_CLEARANCE + 0.5,
            "the block runs under the statistics panel"
        );
        assert!(layout.name_pos(0).x >= frame.left());
        assert!(layout.cell >= 16.0);
        assert!(layout.mark_pos(0).y < bottom);
        assert!(layout.name_pos(0).x < layout.left);
    }

    /// The block and its mark row are centred in the canvas. Modelling the mark
    /// row taller than it is drawn would push the whole block up by half a cell.
    #[test]
    fn the_block_sits_centred_in_the_canvas() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let middle = frame.main.center().y;
        for rows in [3, 4, 5] {
            let layout = MsaLayout::compute(&frame, rows, 11);
            let centre = (layout.top + layout.mark_pos(0).y) * 0.5;
            assert!(
                (centre - middle).abs() < layout.cell * 0.15,
                "rows {rows}: group centre {centre} vs canvas centre {middle}"
            );
        }
    }

    #[test]
    fn columns_stay_in_order_and_rows_go_down() {
        let layout =
            MsaLayout::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE), 4, 12);
        assert!(layout.cell_center(0, 1).x > layout.cell_center(0, 0).x);
        assert!(layout.cell_center(1, 0).y < layout.cell_center(0, 0).y);
        assert!((layout.mark_pos(3).y - (layout.top - 4.6 * layout.cell)).abs() < 1e-3);
    }

    #[test]
    fn the_panel_counts_merges_and_conserved_columns() {
        let demo = Demo::new(&Options {
            scene: Some("msa".to_owned()),
            ..Default::default()
        });
        let first = demo.stats(0, Lang::En);
        assert_eq!(first[0], "sequences 4");
        assert_eq!(first[1], "merged 0/3");
        // Nothing is read before the block is complete.
        assert!(first[3].ends_with("0/0"), "{}", first[3]);

        let last = demo.stats(demo.timeline_len() - 1, Lang::En);
        assert_eq!(last[1], "merged 3/3");
        assert!(last[3].starts_with("conserved "), "{}", last[3]);
        assert!(!last[3].ends_with("0/0"), "{}", last[3]);
    }

    #[test]
    fn the_caption_merges_then_reads_columns() {
        let demo = Demo::new(&Options {
            scene: Some("msa".to_owned()),
            ..Default::default()
        });
        let first = demo.narration(0, Lang::Zh);
        assert!(first.contains('？'), "{first}");
        let merged = demo.narration(1, Lang::Zh);
        assert!(merged.contains("并 "), "{merged}");
        assert!(merged.contains("SP"), "{merged}");
        let reading = demo.narration(4, Lang::Zh);
        assert!(reading.contains("第 1 列"), "{reading}");
    }
}
