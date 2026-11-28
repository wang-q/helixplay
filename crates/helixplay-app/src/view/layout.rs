//! Pure layout math for the two scenes.
//!
//! World units are logical pixels with the origin at the window centre and
//! `+y` up, which is what the default `Camera2d` projection uses.

use bevy::prelude::*;

/// Height reserved at the top of the window for the title block.
pub const TOP_GUTTER: f32 = 110.0;
/// Height reserved at the bottom for the result rows, transport bar and hint.
pub const BOTTOM_GUTTER: f32 = 200.0;
/// Gap between the title block and the transport bar, in pixels.
const GRID_CENTER_Y: f32 = 40.0;

/// Geometry of the alignment grid.
#[derive(Clone, Copy, Debug)]
pub struct AlignLayout {
    /// Edge length of one cell.
    pub cell: f32,
    /// Font size for cell contents and residues.
    pub text: f32,
    /// Top-left corner of the whole block, headers included.
    pub origin: Vec2,
    /// Table height in cells, `a.len() + 1`.
    pub rows: usize,
    /// Table width in cells, `b.len() + 1`.
    pub cols: usize,
}

impl Default for AlignLayout {
    fn default() -> Self {
        Self::compute(Vec2::new(1600.0, 900.0), 2, 2)
    }
}

impl AlignLayout {
    /// Fits the block into the window, keeping the sequence headers visible.
    pub fn compute(window: Vec2, rows: usize, cols: usize) -> Self {
        let avail_w = (window.x - 180.0).max(120.0);
        let avail_h = (window.y - TOP_GUTTER - BOTTOM_GUTTER).max(120.0);
        let cell = (avail_w / (cols as f32 + 2.0))
            .min(avail_h / (rows as f32 + 2.0))
            .clamp(20.0, 110.0);
        let block_w = (cols as f32 + 1.0) * cell;
        let block_h = (rows as f32 + 1.0) * cell;
        Self {
            cell,
            text: (cell * 0.40).clamp(10.0, 18.0),
            origin: Vec2::new(-block_w * 0.5, GRID_CENTER_Y + block_h * 0.5),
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

    /// Centre of glyph `index` of `total` in the aligned result; `line` 0 is
    /// the top row. The rows are centred under the table, so they stay readable
    /// when the alignment is wider than the table.
    pub fn result_cell(
        &self,
        index: usize,
        total: usize,
        line: usize,
        window: Vec2,
    ) -> Vec2 {
        // Centre on the data columns, not on the block: the row-label gutter
        // would otherwise pull the result rows left of the numbers they belong to.
        let block_center = self.origin.x + (self.cols as f32 + 2.0) * self.cell * 0.5;
        let width = total.max(1) as f32 * self.cell;
        let start = block_center - width * 0.5 + self.cell * 0.5;
        Vec2::new(
            start + index as f32 * self.cell,
            -window.y * 0.5 + 158.0 - line as f32 * 27.0,
        )
    }
}

/// Geometry of the tree scene: matrix on the left, dendrogram on the right.
#[derive(Clone, Copy, Debug)]
pub struct TreeLayout {
    /// Edge length of one distance-matrix cell.
    pub cell: f32,
    /// Top-left corner of the matrix.
    pub matrix_topleft: Vec2,
    /// Left edge of the dendrogram.
    pub left: f32,
    /// Right edge of the dendrogram.
    pub right: f32,
    /// Baseline of the dendrogram, where leaves sit.
    pub bottom: f32,
    /// Top of the dendrogram, where the root sits.
    pub top: f32,
    /// Number of taxa.
    pub n: usize,
    /// Height that maps to `top`.
    pub max_height: f32,
}

impl Default for TreeLayout {
    fn default() -> Self {
        Self::compute(Vec2::new(1600.0, 900.0), 4, 1.0)
    }
}

impl TreeLayout {
    /// Fits the matrix and the dendrogram side by side.
    pub fn compute(window: Vec2, n: usize, max_height: f32) -> Self {
        let cell = ((window.x * 0.26) / n.max(1) as f32).clamp(26.0, 68.0);
        let block_h = cell * n as f32;
        // Centred vertically, so the matrix sits beside the dendrogram instead
        // of floating in a corner.
        let matrix_topleft = Vec2::new(-window.x * 0.5 + 130.0, block_h * 0.5);
        Self {
            cell,
            matrix_topleft,
            left: matrix_topleft.x + cell * n as f32 + 150.0,
            right: window.x * 0.5 - 120.0,
            bottom: -window.y * 0.5 + 200.0,
            top: window.y * 0.5 - 150.0,
            n,
            max_height: max_height.max(f32::EPSILON),
        }
    }

    /// Centre of matrix cell `(row, col)`.
    pub fn matrix_cell(&self, row: usize, col: usize) -> Vec2 {
        Vec2::new(
            self.matrix_topleft.x + (col as f32 + 0.5) * self.cell,
            self.matrix_topleft.y - (row as f32 + 0.5) * self.cell,
        )
    }

    /// Horizontal position of a node, given the mean index of its leaves.
    pub fn node_x(&self, leaf_mean: f32) -> f32 {
        if self.n <= 1 {
            return (self.left + self.right) * 0.5;
        }
        let t = leaf_mean / (self.n as f32 - 1.0);
        self.left + t * (self.right - self.left)
    }

    /// Vertical position of a node at `height`.
    pub fn node_y(&self, height: f32) -> f32 {
        let t = (height / self.max_height).clamp(0.0, 1.0);
        self.bottom + t * (self.top - self.bottom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_are_a_uniform_grid() {
        let layout = AlignLayout::compute(Vec2::new(1600.0, 900.0), 8, 9);
        let a = layout.cell_center(2, 3);
        let b = layout.cell_center(2, 4);
        let c = layout.cell_center(3, 3);
        assert!((b.x - a.x - layout.cell).abs() < 1e-4);
        assert!((a.y - c.y - layout.cell).abs() < 1e-4);
        assert!((a.y - b.y).abs() < 1e-4);
    }

    #[test]
    fn the_header_row_sits_above_the_table() {
        let layout = AlignLayout::compute(Vec2::new(1200.0, 800.0), 6, 7);
        assert!(layout.col_label(1).y > layout.cell_center(0, 1).y);
        assert!(layout.row_label(1).x < layout.cell_center(1, 0).x);
    }

    #[test]
    fn a_bigger_grid_still_fits_the_window() {
        let window = Vec2::new(900.0, 600.0);
        let layout = AlignLayout::compute(window, 24, 24);
        let block_w = (layout.cols as f32 + 1.0) * layout.cell;
        let block_bottom = layout.origin.y - (layout.rows as f32 + 1.0) * layout.cell;
        assert!(block_w <= window.x);
        assert!(layout.cell >= 20.0);
        assert!(block_bottom > -window.y * 0.5);
    }

    #[test]
    fn result_rows_stay_below_the_block_and_above_the_transport_bar() {
        let window = Vec2::new(1600.0, 900.0);
        let layout = AlignLayout::compute(window, 8, 9);
        let block_bottom = layout.origin.y - (layout.rows as f32 + 1.0) * layout.cell;
        let top = layout.result_cell(1, 8, 0, window);
        let bottom = layout.result_cell(1, 8, 1, window);
        assert!(top.y > bottom.y);
        assert!(top.y < block_bottom);
        assert!(bottom.y > -window.y * 0.5 + 100.0);
    }

    #[test]
    fn tree_axis_maps_leaves_and_root() {
        let layout = TreeLayout::compute(Vec2::new(1600.0, 900.0), 4, 0.5);
        assert!((layout.node_x(0.0) - layout.left).abs() < 1e-4);
        assert!((layout.node_x(3.0) - layout.right).abs() < 1e-4);
        assert!((layout.node_y(0.0) - layout.bottom).abs() < 1e-4);
        assert!((layout.node_y(0.5) - layout.top).abs() < 1e-4);
        assert!(layout.node_y(2.0) <= layout.top);
    }

    #[test]
    fn matrix_cells_do_not_overlap_the_tree() {
        let layout = TreeLayout::compute(Vec2::new(1600.0, 900.0), 6, 1.0);
        let last = layout.matrix_cell(0, 5);
        assert!(last.x + layout.cell * 0.5 <= layout.left);
    }
}
