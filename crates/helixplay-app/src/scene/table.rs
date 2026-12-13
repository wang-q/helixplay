//! The alignment grid's geometry, for the one screen that still draws one.
//!
//! Three screens read the same grid — `edit`, `dp`, `align` — and their grid is
//! `assets/scenes/edit/figure.hxs`: where a cell sits, how a header is placed
//! and where the two result rows go are the file's arithmetic, and the numbers
//! under them are [`crate::scene_grid`]'s. `splice` is the table screen left
//! that still spawns its cells itself, so the frame and the layout it measures
//! are here.

use bevy::prelude::*;

use crate::layout::{Frame, Slot, Template};

/// A table fills the width: the grid is the picture.
const PAGE: Template = Template::Figure;

/// The frame a table scene is set on, at `window`.
pub fn frame_of(window: Vec2) -> Frame {
    Frame::of(window, PAGE)
}

/// Room left under the grid for the two result rows, plus the gap above them.
const RESULT_ROOM: f32 = 96.0;

/// Baseline of the top result row, above the bottom of the canvas.
const RESULT_INSET: f32 = 62.0;

/// Vertical step between the two result rows; the match bar sits at half of it.
const RESULT_STEP: f32 = 27.0;

/// Geometry of the alignment grid.
#[derive(Clone, Copy, Debug)]
pub struct AlignLayout {
    /// Edge length of one cell.
    pub cell: f32,
    /// Font size for cell contents and residues.
    pub text: f32,
    /// Top-left corner of the whole block, headers included.
    pub origin: Vec2,
    /// Baseline of the top result row.
    pub result_top: f32,
    /// Table height in cells, `a.len() + 1`.
    pub rows: usize,
    /// Table width in cells, `b.len() + 1`.
    pub cols: usize,
}

impl Default for AlignLayout {
    fn default() -> Self {
        Self::compute(&frame_of(Vec2::new(1600.0, 900.0)), 2, 2)
    }
}

impl AlignLayout {
    /// Fits the block into the frame's canvas, keeping room for the two result
    /// rows underneath.
    ///
    /// The grid is centred in what is left above those rows rather than in the
    /// whole screen: a short table then sits in the middle of its own space
    /// instead of hugging the heading, and the results keep one height on every
    /// table scene.
    pub fn compute(frame: &Frame, rows: usize, cols: usize) -> Self {
        let canvas = frame.main;
        let avail_w = canvas.width().max(120.0);
        let avail_h = (canvas.height() - RESULT_ROOM).max(120.0);
        let cell = (avail_w / (cols as f32 + 2.0))
            .min(avail_h / (rows as f32 + 2.0))
            .clamp(20.0, 110.0);
        let block_w = (cols as f32 + 1.0) * cell;
        let block_h = (rows as f32 + 1.0) * cell;
        let mid = (canvas.min.y + RESULT_ROOM + canvas.max.y) * 0.5;
        Self {
            cell,
            text: (cell * 0.40).clamp(10.0, 18.0),
            origin: Vec2::new(canvas.center().x - block_w * 0.5, mid + block_h * 0.5),
            result_top: canvas.min.y + RESULT_INSET,
            rows,
            cols,
        }
    }

    /// Centre of a table cell; `(0, 0)` is the corner border cell.
    pub fn cell_center(&self, row: usize, col: usize) -> Vec2 {
        Vec2::new(
            self.origin.x + (col as f32 + 1.5) * self.cell,
            self.origin.y - (row as f32 + 1.5) * self.cell,
        )
    }

    /// Centre of the residue label above table column `col`.
    pub fn col_label(&self, col: usize) -> Vec2 {
        Vec2::new(
            self.origin.x + (col as f32 + 1.5) * self.cell,
            self.origin.y - 0.5 * self.cell,
        )
    }

    /// Centre of the residue label left of table row `row`.
    pub fn row_label(&self, row: usize) -> Vec2 {
        Vec2::new(
            self.origin.x + 0.5 * self.cell,
            self.origin.y - (row as f32 + 1.5) * self.cell,
        )
    }

    /// Baseline of glyph `index` of `total` in the aligned result; `line` 0 is
    /// the top row. The rows are centred under the table, so they stay readable
    /// when the alignment is wider than the table.
    pub fn result_cell(&self, index: usize, total: usize, line: usize) -> Vec2 {
        // Centre on the data columns, not on the block: the row-label gutter
        // would otherwise pull the result rows left of the numbers they belong to.
        let block_center = self.origin.x + (self.cols as f32 + 2.0) * self.cell * 0.5;
        let width = total.max(1) as f32 * self.cell;
        let start = block_center - width * 0.5 + self.cell * 0.5;
        Vec2::new(
            start + index as f32 * self.cell,
            self.result_top - line as f32 * RESULT_STEP,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(window: Vec2) -> Frame {
        frame_of(window)
    }

    #[test]
    fn cells_are_a_uniform_grid() {
        let layout = AlignLayout::compute(&frame(Vec2::new(1600.0, 900.0)), 8, 9);
        let a = layout.cell_center(2, 3);
        let b = layout.cell_center(2, 4);
        let c = layout.cell_center(3, 3);
        assert!((b.x - a.x - layout.cell).abs() < 1e-4);
        assert!((a.y - c.y - layout.cell).abs() < 1e-4);
        assert!((a.y - b.y).abs() < 1e-4);
    }

    #[test]
    fn the_header_row_sits_above_the_table() {
        let layout = AlignLayout::compute(&frame(Vec2::new(1200.0, 800.0)), 6, 7);
        assert!(layout.col_label(1).y > layout.cell_center(0, 1).y);
        assert!(layout.row_label(1).x < layout.cell_center(1, 0).x);
    }

    #[test]
    fn a_bigger_grid_still_fits_the_window() {
        let window = Vec2::new(900.0, 600.0);
        let frame = frame(window);
        let layout = AlignLayout::compute(&frame, 24, 24);
        let block_w = (layout.cols as f32 + 1.0) * layout.cell;
        let block_bottom = layout.origin.y - (layout.rows as f32 + 1.0) * layout.cell;
        assert!(block_w <= frame.main.width());
        assert!(layout.cell >= 20.0);
        assert!(block_bottom > -window.y * 0.5);
    }

    #[test]
    fn result_rows_stay_below_the_block_and_above_the_transport_bar() {
        let frame = frame(Vec2::new(1600.0, 900.0));
        let layout = AlignLayout::compute(&frame, 8, 9);
        let block_bottom = layout.origin.y - (layout.rows as f32 + 1.0) * layout.cell;
        let top = layout.result_cell(1, 8, 0);
        let bottom = layout.result_cell(1, 8, 1);
        assert!(top.y > bottom.y);
        assert!(top.y < block_bottom);
        assert!(bottom.y > frame.main.min.y);
    }

    #[test]
    fn the_result_rows_land_at_one_height_whatever_the_table_size() {
        // The rows are the answer, not part of the grid: a 4x5 table and a
        // 24x24 one put them on the same line, so stepping between the table
        // scenes does not move the output down.
        let frame = frame(Vec2::new(1600.0, 900.0));
        let small = AlignLayout::compute(&frame, 4, 5);
        let large = AlignLayout::compute(&frame, 24, 24);
        assert!((small.result_top - large.result_top).abs() < 1e-4);
        assert!((small.result_top - (frame.main.min.y + RESULT_INSET)).abs() < 1e-4);
    }
}
