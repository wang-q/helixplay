//! The substitution matrix: a 21×21 grid of scores, and one alignment read
//! off it column by column.
//!
//! The screen exists to answer a question the `+1/-1` table cannot: why is
//! `R→K` cheap and `R→W` catastrophic? The grid is the answer, as data. On the
//! right, a finished alignment goes back through the grid, and the running
//! total is the sum of the cells it touches.
//!
//! Every column is an independent lookup, so the sum is on screen at once: the
//! cells the alignment used are framed together, each column's score sits under
//! it, and the two totals are compared. A clock here would only count five
//! numbers that add up the same way in any order.

use bevy::prelude::*;
use helixlang::Anchor;
use helixplay_core::codon::AminoAcid;
use helixplay_core::matrix::{
    self, GAP_INDEX, MatrixTrace, PAM250, RESIDUES, Substitution, Verdict,
};

use crate::cli::Options;
use crate::layout::{Frame, Slot, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{
    BuildCtx, Category, Demo, Driver, Knob, Meta, Phase, Scene, ViewMarker,
};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// The grid is 23 cells tall and takes the screen's whole height; the readout
/// beside it is what five of those cells are worth. One picture with its
/// figures, not a table and a panel, so a stage.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Matrix,
    name: Phrase::new("打分矩阵", "Substitution matrix"),
    subtitle: Phrase::new(
        "打分矩阵 · 一格一个数",
        "Substitution matrix · a score per cell",
    ),
    tagline: Phrase::new(
        "替换的代价由统计得到：R/K 得正分，C/W 得负分",
        "Substitution costs are counted: R/K scores positive, C/W negative",
    ),
    template: PAGE,
    category: Category::Pairwise,
    aliases: &["matrix", "pam", "pam250", "substitution"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// Ledger labels.
const LOOKUP: Phrase = Phrase::new("查表", "look up");
const SAME_RESIDUE: Phrase = Phrase::new("相同", "same");
const KEPT: Phrase = Phrase::new("同类替换", "same family");
const BROKEN: Phrase = Phrase::new("跨类替换", "across families");
const A_GAP: Phrase = Phrase::new("空位", "a gap");
const TOTAL: Phrase = Phrase::new("累计", "total");
const FLAT: Phrase = Phrase::new("统一打分", "flat scoring");
const FLAT_GIVES: Phrase = Phrase::new("统一打分只给", "flat scoring gives");

/// Statistics panel labels.
const TABLE: Phrase = Phrase::new("价目表", "table");
const COLUMNS: Phrase = Phrase::new("列数", "columns");

/// Sits above the strip: what the columns below it are doing.
const PROMPT: Phrase = Phrase::new(
    "每一列，去左边查一个格子",
    "every column reads one cell on the left",
);

/// Closing line under the ledger.
const CAPTION: Phrase = Phrase::new(
    "这条比对是表挑出来的；怎么填表是比对那一节的事",
    "the table chose this alignment; filling the grid is the align screen's job",
);

const HANDOUT_1: Phrase = Phrase::new(
    "同一条比对，也可以一律记相同 +1、不同 -1。但 R 换成 K 时两者都是碱性氨基酸，蛋白功能往往不受影响；换成 W 则多半失活。打分表把这一事实写成数字：R/K 为 +3，C/W 为 -8。",
    "Score the same alignment with +1 for identical and -1 for different, reading the letters alone. R to K swaps one basic residue for another and the protein usually still works; R to W usually does not. A scoring matrix writes that down: R/K is +3, C/W is -8.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "只看相同与不同会出错：它把这里的比对记为 -3 分，而打分表给出 14 分。差别全在不同但同类的格子上，统一打分把这类替换一并罚了。",
    "Looking only at identical versus different goes wrong: it scores this alignment at -3, where the matrix gives 14. The difference lies in the cells for different-but-similar pairs, which a flat score punishes alike.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "同一张网格：最后一行与最后一列是空位，对角线恒为该行最大值。比对一节每格都查一次表，总分即这些格子之和。表中的数由统计得到，方法见下一节。",
    "The same grid: the last row and column are gaps, and the diagonal is always the largest entry in its row. Every cell of an alignment looks the table up once, and the score is their sum. The numbers are counted, not chosen; how, on the next screen.",
);

/// Which peptide pair is open, read off which price list.
pub struct State {
    index: usize,
    table: &'static Substitution,
    trace: MatrixTrace,
    layout: MatrixLayout,
    revision: u64,
}

impl State {
    /// Builds the first pair for the command line.
    pub fn new(_options: &Options) -> Self {
        // One binding for the price list: the trace and the grid must never
        // disagree about which table is open.
        let table = &PAM250;
        let trace = matrix::EXAMPLES[0].trace(table);
        let window = Vec2::new(1600.0, 900.0);
        let layout =
            MatrixLayout::compute(&Frame::of(window, PAGE), trace.lookups.len());
        Self {
            index: 0,
            table,
            trace,
            layout,
            revision: 0,
        }
    }

    /// Current pair.
    fn example(&self) -> &'static matrix::MatrixExample {
        &matrix::EXAMPLES[self.index]
    }

    /// Re-reads the table after the pair or the price list changed.
    fn reread(&mut self) {
        self.trace = self.example().trace(self.table);
        self.revision += 1;
    }

    /// Name of the open price list.
    fn table_name(&self, lang: Lang) -> &'static str {
        let (zh, en) = self.table.name;
        match lang {
            Lang::Zh => zh,
            Lang::En => en,
        }
    }
}

/// The residue on one side of a column, `-` for a gap.
fn letter(residue: Option<AminoAcid>) -> char {
    residue.map_or('-', |acid| acid.code())
}

/// How many columns fell into each kind of verdict, most telling first.
///
/// One column at a time this would be a caption that changes; counted, it is a
/// statement about the whole alignment, which is what a still frame can carry.
fn tally(trace: &MatrixTrace, lang: Lang) -> String {
    let mut same = 0;
    let mut kept = 0;
    let mut broken = 0;
    let mut gap = 0;
    for lookup in &trace.lookups {
        match lookup.verdict {
            Verdict::Same => same += 1,
            Verdict::Conservative => kept += 1,
            Verdict::Radical => broken += 1,
            Verdict::Gap => gap += 1,
        }
    }
    [
        (same, SAME_RESIDUE),
        (kept, KEPT),
        (broken, BROKEN),
        (gap, A_GAP),
    ]
    .iter()
    .filter(|(count, _)| *count > 0)
    .map(|(count, phrase)| format!("{} {count}", phrase.get(lang)))
    .collect::<Vec<_>>()
    .join(" · ")
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Matrix
    }

    fn timeline_len(&self) -> usize {
        1
    }

    fn phase(&self, _tick: usize) -> Phase {
        Phase::Scan
    }

    fn stats(&self, _tick: usize, lang: Lang) -> Vec<String> {
        vec![
            format!("{} {}", TABLE.get(lang), self.table_name(lang)),
            format!("{} {}", COLUMNS.get(lang), self.trace.columns()),
            format!("{} {}", TOTAL.get(lang), self.trace.total),
            format!("{} {:+}", FLAT.get(lang), self.trace.naive),
        ]
    }

    /// The whole sum in one line: every column's score, the total, and what
    /// flat scoring would have made of the same alignment.
    fn narration(&self, _tick: usize, lang: Lang) -> String {
        let trace = &self.trace;
        let list = trace
            .lookups
            .iter()
            .map(|lookup| signed(lookup.score))
            .collect::<Vec<_>>()
            .join(" ");
        let head = format!("{} {list} = {}", LOOKUP.get(lang), trace.total);
        if trace.naive == trace.total {
            head
        } else {
            format!("{head}；{} {}", FLAT_GIVES.get(lang), signed(trace.naive))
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
        matrix::EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % matrix::EXAMPLES.len();
        self.reread();
    }

    fn knobs(&self, lang: Lang) -> Vec<Knob> {
        let value = if std::ptr::eq(self.table, &PAM250) {
            "PAM250".to_owned()
        } else {
            FLAT.get(lang).to_owned()
        };
        vec![Knob::new(TABLE, value)]
    }

    /// The flat rule is not the absence of a table: it is the table that throws
    /// every chemical difference away.
    fn turn(&mut self, index: usize) {
        if index != 0 {
            return;
        }
        self.table = if std::ptr::eq(self.table, &PAM250) {
            &matrix::FLAT
        } else {
            &PAM250
        };
        self.reread();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = matrix::EXAMPLES.iter().position(|entry| entry.id == id)
        else {
            return false;
        };
        self.index = index;
        self.reread();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.layout = MatrixLayout::compute(
            &Frame::of(ctx.window, PAGE),
            self.trace.lookups.len(),
        );
        render(ctx, &self.trace, self.table, self.layout);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Score with an explicit sign, so a zero still reads as a number.
fn signed(value: i32) -> String {
    format!("{value:+}")
}

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

/// Cells across the block: twenty residues plus the gap, plus a header row and
/// a header column.
const BLOCK: usize = GAP_INDEX + 2;

/// Grid index of the gap row and column: one past the residue headers.
const GAP_CELL: usize = GAP_INDEX + 1;

/// Geometry of the score grid and of the readout beside it.
#[derive(Clone, Copy, Debug)]
pub struct MatrixLayout {
    /// Edge length of one cell.
    pub cell: f32,
    /// Font size of a cell value.
    pub text: f32,
    /// Font size of a residue in the header.
    pub head_text: f32,
    /// Top-left corner of the block, headers included.
    pub origin: Vec2,
    /// Left edge of the readout column.
    pub panel_x: f32,
    /// Horizontal step between alignment columns.
    pub strip_step: f32,
    /// Baseline of the first strip row; the second sits `STRIP_ROW` below it.
    pub strip_y: f32,
    /// Centre of the score row under the strip.
    pub score_y: f32,
    /// Baseline of the pair and its score.
    pub read_y: f32,
    /// Baseline of the verdict sentence.
    pub verdict_y: f32,
    /// Baseline of the rule above the strip.
    pub rule_y: f32,
    /// Width of that rule: the strip's own span.
    pub rule_width: f32,
    /// Baseline of the running total.
    pub total_y: f32,
    /// Baseline of the flat-scoring comparison.
    pub flat_y: f32,
    /// Baseline of the closing caption.
    pub caption_y: f32,
}

/// Vertical step between the two rows of the alignment strip.
const STRIP_ROW: f32 = 32.0;
/// Vertical step between a strip row and the scores under it.
const STRIP_SCORE: f32 = 62.0;
/// Gutter left of the strip, holding the `A` / `B` tags.
const STRIP_TAG: f32 = 40.0;
/// Step between two alignment columns.
const STRIP_STEP: f32 = 52.0;
/// Clear space between the grid and the readout column.
const PANEL_GAP: f32 = 38.0;

impl MatrixLayout {
    /// Fits the grid down the canvas and stacks the readout beside it.
    ///
    /// Twenty-three rows of cells is more than the stage holds, so the grid
    /// takes the canvas: the top of the grid is the top of the picture and the
    /// numbers run to within a cell of the bottom. The readout is a short
    /// stack of lines, so it is centred on the canvas's middle rather than
    /// stretched beside a grid three times its height; its three lines at the
    /// foot take the frame's, where every other screen puts them.
    pub fn compute(frame: &Frame, columns: usize) -> Self {
        let canvas = frame.main;
        let cell = ((canvas.height() - 18.0) / BLOCK as f32).clamp(12.0, 26.0);
        let origin = Vec2::new(frame.left(), canvas.max.y - 9.0);
        let panel_x = origin.x + BLOCK as f32 * cell + PANEL_GAP;
        let middle = canvas.center().y;
        let score_y = middle - 10.0;
        let strip_y = score_y + STRIP_SCORE;
        let rule_width = STRIP_TAG + STRIP_STEP * columns as f32;
        Self {
            cell,
            text: (cell * 0.40).clamp(9.0, 14.0),
            head_text: (cell * 0.46).clamp(10.0, 16.0),
            origin,
            panel_x,
            strip_step: STRIP_STEP,
            strip_y,
            score_y,
            read_y: strip_y + 124.0,
            verdict_y: strip_y + 84.0,
            rule_y: strip_y + 46.0,
            rule_width,
            total_y: frame.foot.strip,
            flat_y: frame.foot.note,
            caption_y: frame.foot.closing,
        }
    }

    /// Centre of a block cell; `(0, 0)` is the blank corner.
    pub fn cell_center(&self, row: usize, col: usize) -> Vec2 {
        Vec2::new(
            self.origin.x + (col as f32 + 0.5) * self.cell,
            self.origin.y - (row as f32 + 0.5) * self.cell,
        )
    }

    /// Centre of alignment column `index` of the strip.
    pub fn strip_x(&self, index: usize) -> f32 {
        self.panel_x + STRIP_TAG + self.strip_step * (index as f32 + 0.5)
    }
}

/// A ledger text: the readout, a strip glyph or a total.
#[derive(Component)]
pub enum Part {
    /// What the columns below are doing.
    Prompt,
    /// How the columns split between the four kinds of verdict.
    Verdict,
    /// Residue `index` of the alignment; `line` 0 is the first peptide.
    Strip {
        /// Column in the alignment.
        index: usize,
        /// 0 or 1.
        line: usize,
    },
    /// Score under alignment column `index`.
    ColumnScore {
        /// Column in the alignment.
        index: usize,
    },
    /// Running total.
    Total,
    /// What flat scoring would give the same alignment.
    Flat,
    /// Residue letter on the gap row or column of the header.
    Header {
        /// `true` for the top row, `false` for the left column.
        col_side: bool,
        /// Index into `RESIDUES`, or [`GAP_INDEX`].
        index: usize,
    },
}

/// One edge of the warm frame around a cell the alignment reads.
#[derive(Component)]
pub struct Edge {
    /// Which lookup, index into `trace.lookups`.
    lookup: usize,
    /// `0` top, `1` bottom, `2` left, `3` right.
    side: u8,
}

/// Cell fill for a gap entry, darker than any residue pair.
const GAP_CELL_FILL: Color = Color::srgb(0.045, 0.055, 0.072);

/// Spawns the grid, the cursor frame and the readout.
fn render(
    ctx: &mut BuildCtx,
    trace: &MatrixTrace,
    table: &Substitution,
    layout: MatrixLayout,
) {
    let (high, low) = table.extremes();
    let size = Vec2::splat(layout.cell * 0.94);
    let text_size = layout.text;
    let head_size = layout.head_text;

    // Header row: the twenty residues, then the gap. Header column likewise.
    for index in 0..=matrix::GAP_INDEX {
        let label = match RESIDUES.get(index) {
            Some(acid) => acid.code().to_string(),
            None => "-".to_owned(),
        };
        for (col_side, row, col) in [(true, 0, index + 1), (false, index + 1, 0)] {
            let center = layout.cell_center(row, col);
            Run::new(&label, Face::Mono, head_size, theme::ACCENT).draw(
                ctx,
                Vec2::new(
                    center.x,
                    textgfx::baseline_of_middle(center.y, Face::Mono, head_size),
                ),
                Anchor::Center,
                (Part::Header { col_side, index }, ViewMarker::Matrix),
            );
        }
    }

    // Score cells: the top-left corner stays empty, everything else is a pair.
    for row in 1..BLOCK {
        for col in 1..BLOCK {
            let center = layout.cell_center(row, col);
            let value = table.at(row - 1, col - 1);
            let span = if value >= 0 { high } else { low.abs() };
            let fill = if row == GAP_CELL || col == GAP_CELL {
                GAP_CELL_FILL
            } else {
                theme::score_color(value, span)
            };
            ctx.commands.spawn((
                Sprite::from_color(fill, size),
                Transform::from_xyz(center.x, center.y, 0.0),
                ViewMarker::Matrix,
            ));
            Run::new(
                &value.to_string(),
                Face::Mono,
                text_size,
                if value >= 0 {
                    theme::TEXT
                } else {
                    theme::TEXT_DIM
                },
            )
            .draw(
                ctx,
                Vec2::new(
                    center.x,
                    textgfx::baseline_of_middle(center.y, Face::Mono, text_size),
                ),
                Anchor::Center,
                ViewMarker::Matrix,
            );
        }
    }

    // Every cell the alignment reads gets a warm frame at once: the five cells
    // are the whole story, and a cursor that walked them one at a time would
    // say nothing the set does not.
    for lookup in 0..trace.lookups.len() {
        for side in 0..4u8 {
            ctx.commands.spawn((
                Sprite::from_color(theme::WARM, Vec2::splat(2.0)),
                Transform::from_xyz(0.0, 0.0, 2.0),
                Edge { lookup, side },
                ViewMarker::Matrix,
            ));
        }
    }

    // A hairline between the readout and the strip: the lines above it are
    // "which cell", everything below is "what it is worth". It spans exactly
    // the strip, so its right end says how many columns there are.
    ctx.commands.spawn((
        Sprite::from_color(theme::GLASS_BORDER, Vec2::new(layout.rule_width, 1.0)),
        Transform::from_xyz(
            layout.panel_x + layout.rule_width * 0.5,
            layout.rule_y,
            1.0,
        ),
        ViewMarker::Matrix,
    ));

    // The alignment, two rows of residues with one score under each column.
    for (index, lookup) in trace.lookups.iter().enumerate() {
        for line in 0..2usize {
            let residue = if line == 0 { lookup.a } else { lookup.b };
            let at = Vec2::new(
                layout.strip_x(index),
                layout.strip_y - line as f32 * STRIP_ROW,
            );
            Run::new(
                &letter(residue).to_string(),
                Face::Mono,
                20.0,
                theme::TEXT_DIM,
            )
            .draw(
                ctx,
                Vec2::new(at.x, textgfx::baseline_of_middle(at.y, Face::Mono, 20.0)),
                Anchor::Center,
                (Part::Strip { index, line }, ViewMarker::Matrix),
            );
        }
        Run::new("", Face::Mono, 13.0, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(
                layout.strip_x(index),
                textgfx::baseline_of_middle(layout.score_y, Face::Mono, 13.0),
            ),
            Anchor::Center,
            (Part::ColumnScore { index }, ViewMarker::Matrix),
        );
    }

    // `A` and `B` name the two peptides, as the result rows do on the align
    // screen.
    for line in 0..2usize {
        let middle = layout.strip_y - line as f32 * STRIP_ROW;
        Run::new(
            if line == 0 { "A" } else { "B" },
            Face::Mono,
            13.0,
            theme::TEXT_DIM,
        )
        .draw(
            ctx,
            Vec2::new(
                layout.panel_x + 8.0,
                textgfx::baseline_of_middle(middle, Face::Mono, 13.0),
            ),
            Anchor::West,
            ViewMarker::Matrix,
        );
    }

    let readout = [
        (Part::Prompt, layout.read_y, 16.0, theme::TEXT_DIM),
        (Part::Verdict, layout.verdict_y, 15.0, theme::TEXT_SECONDARY),
        (Part::Total, layout.total_y, 20.0, theme::TEXT),
        (Part::Flat, layout.flat_y, 14.0, theme::TEXT_DIM),
    ];
    for (part, y, size, color) in readout {
        Run::new("", Face::Ui, size, color).draw(
            ctx,
            Vec2::new(
                layout.panel_x,
                textgfx::baseline_of_middle(y, Face::Ui, size),
            ),
            Anchor::West,
            (part, ViewMarker::Matrix),
        );
    }

    Run::new(CAPTION.get(ctx.lang), Face::Ui, 13.0, theme::TEXT_DIM).draw(
        ctx,
        Vec2::new(
            layout.panel_x,
            textgfx::baseline_of_middle(layout.caption_y, Face::Ui, 13.0),
        ),
        Anchor::West,
        ViewMarker::Matrix,
    );
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Repaints the cell frames, the header highlight and the ledger.
pub fn sync(
    demo: Res<Demo>,
    loc: Res<crate::loc::Loc>,
    mut edges: Query<(&Edge, &mut Sprite, &mut Transform), Without<Part>>,
    mut parts: Query<
        (&Part, &mut Text2d, &mut TextColor, &mut Transform),
        Without<Edge>,
    >,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let trace = &state.trace;
    let layout = state.layout;
    let lang = loc.lang;

    // Each cell the alignment used keeps its frame; nothing else is framed, so
    // the five frames are the set of lookups rather than a cursor on one.
    for (edge, mut sprite, mut transform) in &mut edges {
        let Some(lookup) = trace.lookups.get(edge.lookup) else {
            sprite.color = Color::NONE;
            continue;
        };
        let center = layout.cell_center(lookup.row + 1, lookup.col + 1);
        let half = (layout.cell * 0.94 + 4.0) * 0.5;
        let (dx, dy, size) = match edge.side {
            0 => (0.0, half, Vec2::new(half * 2.0, 2.0)),
            1 => (0.0, -half, Vec2::new(half * 2.0, 2.0)),
            2 => (-half, 0.0, Vec2::new(2.0, half * 2.0)),
            _ => (half, 0.0, Vec2::new(2.0, half * 2.0)),
        };
        transform.translation.x = center.x + dx;
        transform.translation.y = center.y + dy;
        sprite.custom_size = Some(size);
        sprite.color = theme::WARM;
    }

    // A header is lit when any column read it: the row and the column of every
    // lookup stay readable from either edge.
    for (part, mut text, mut color, mut transform) in &mut parts {
        match *part {
            Part::Header { col_side, index } => {
                let lit = trace.lookups.iter().any(|lookup| {
                    if col_side {
                        index == lookup.col
                    } else {
                        index == lookup.row
                    }
                });
                let tone = if lit { theme::WARM } else { theme::ACCENT };
                if color.0 != tone {
                    color.0 = tone;
                }
            }
            Part::Prompt => paint(&mut text, PROMPT.get(lang)),
            Part::Verdict => paint(&mut text, &tally(trace, lang)),
            Part::Strip { index, line } => {
                let Some(lookup) = trace.lookups.get(index) else {
                    continue;
                };
                let residue = if line == 0 { lookup.a } else { lookup.b };
                paint(&mut text, &letter(residue).to_string());
                let tone = if residue.is_none() {
                    theme::TEXT_DIM
                } else {
                    theme::TEXT
                };
                if color.0 != tone {
                    color.0 = tone;
                }
            }
            Part::ColumnScore { index } => {
                let Some(lookup) = trace.lookups.get(index) else {
                    continue;
                };
                paint(&mut text, &signed(lookup.score));
                let tone = if lookup.score < 0 {
                    theme::MISS
                } else {
                    theme::TEXT_SECONDARY
                };
                if color.0 != tone {
                    color.0 = tone;
                }
                // Born empty, so its width decides its left edge: the score is
                // centred under its column every frame.
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(
                        layout.strip_x(index),
                        textgfx::baseline_of_middle(layout.score_y, Face::Mono, 13.0),
                    ),
                    Anchor::Center,
                    13.0,
                );
            }
            Part::Total => {
                paint(&mut text, &format!("{} {}", TOTAL.get(lang), trace.total))
            }
            Part::Flat => {
                paint(&mut text, &format!("{} {:+}", FLAT.get(lang), trace.naive))
            }
        }
    }
}

/// Writes a line only when it changed, so the text system is not woken for a
/// line that stayed the same.
fn paint(text: &mut Text2d, line: &str) {
    if text.0 != line {
        text.0 = line.to_owned();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demo() -> Demo {
        Demo::new(&Options {
            scene: Some("matrix".to_owned()),
            ..Default::default()
        })
    }

    fn frame() -> Frame {
        Frame::of(Vec2::new(1600.0, 900.0), PAGE)
    }

    #[test]
    fn the_grid_uses_the_canvas_top_to_bottom() {
        let frame = frame();
        let layout = MatrixLayout::compute(&frame, 5);
        let top = layout.origin.y;
        let bottom = top - BLOCK as f32 * layout.cell;
        assert!((top - (frame.main.max.y - 9.0)).abs() < 1e-4, "{top}");
        assert!(bottom >= frame.main.min.y, "{bottom}");
        assert!((layout.origin.x - frame.left()).abs() < 1e-4);
        // The readout starts past the block, and its middle sits on the
        // canvas's middle rather than being stretched beside a taller grid.
        assert!(layout.panel_x > layout.origin.x + BLOCK as f32 * layout.cell);
        assert!((layout.score_y - (frame.main.center().y - 10.0)).abs() < 1e-4);
        assert!(layout.read_y < frame.main.max.y, "{}", layout.read_y);
    }

    #[test]
    fn the_strip_stays_clear_of_the_statistics_panel() {
        let widest = matrix::EXAMPLES
            .iter()
            .map(|entry| entry.trace(&PAM250).lookups.len())
            .max()
            .unwrap();
        let layout = MatrixLayout::compute(&frame(), widest);
        let right = layout.strip_x(widest - 1) + layout.strip_step * 0.5;
        assert!(right < 470.0, "the strip runs under the stat panel");
        assert!(layout.strip_x(0) > layout.origin.x + BLOCK as f32 * layout.cell);
        // The rule spans the strip and stops at its right edge.
        assert!((layout.panel_x + layout.rule_width - right).abs() < 1e-4);
    }

    #[test]
    fn the_three_lines_under_the_readout_sit_on_the_frame_footer() {
        let frame = frame();
        let layout = MatrixLayout::compute(&frame, 5);
        // No band on this page, on purpose: twenty-three rows of cells need the
        // whole height, and a band would squeeze the cells to fifteen pixels.
        // The three rows are therefore the picture's own, laid at the heights
        // every other screen's band uses so the set reads as one book
        // (`LESSONS.md` §213).
        assert!(!frame.has_foot());
        assert!((layout.total_y - frame.foot.strip).abs() < 1e-4);
        assert!((layout.flat_y - frame.foot.note).abs() < 1e-4);
        assert!((layout.caption_y - frame.foot.closing).abs() < 1e-4);
        // And the strip's scores clear the total below them.
        assert!(layout.score_y > layout.total_y + 30.0);
    }

    #[test]
    fn the_cursor_never_leaves_the_block() {
        let demo = demo();
        let Some(state) = demo.driver::<State>() else {
            panic!("the matrix scene is not loaded");
        };
        for lookup in &state.trace.lookups {
            assert!(lookup.row <= GAP_INDEX, "row out of range");
            assert!(lookup.col <= GAP_INDEX, "col out of range");
            assert_eq!(lookup.score, matrix::PAM250.at(lookup.row, lookup.col));
        }
    }

    #[test]
    fn a_gap_is_read_from_the_last_row_and_pays_the_gap_price() {
        let trace = matrix::EXAMPLES[1].trace(&PAM250);
        let gaps = trace
            .lookups
            .iter()
            .filter(|lookup| lookup.verdict == Verdict::Gap)
            .count();
        assert_eq!(gaps, 1, "the short peptide should cost exactly one gap");
        for lookup in &trace.lookups {
            if lookup.verdict == Verdict::Gap {
                assert_eq!(lookup.score, PAM250.gap);
                assert!(lookup.row == GAP_INDEX || lookup.col == GAP_INDEX);
            }
        }
    }

    #[test]
    fn the_line_adds_every_column_up_and_ends_on_the_comparison() {
        let demo = demo();
        assert_eq!(demo.timeline_len(), 1, "the sum has no clock");
        let zh = demo.narration(0, Lang::Zh);
        assert!(zh.contains("+3 +3 -4 +0 +12 = 14"), "{zh}");
        assert!(zh.contains("统一打分只给 -3"), "{zh}");
        let en = demo.narration(0, Lang::En);
        assert!(en.contains("= 14"), "{en}");
        assert!(en.contains(FLAT_GIVES.en()), "{en}");
        assert_eq!(demo.narration(9, Lang::Zh), zh, "the line does not move");
    }

    #[test]
    fn the_line_lists_one_score_per_column() {
        let demo = demo();
        let Some(state) = demo.driver::<State>() else {
            panic!("the matrix scene is not loaded");
        };
        let scores = state
            .trace
            .lookups
            .iter()
            .map(|lookup| signed(lookup.score))
            .collect::<Vec<_>>()
            .join(" ");
        for lang in [Lang::Zh, Lang::En] {
            assert!(demo.narration(0, lang).contains(&scores), "{lang:?}");
        }
        // The sum of those numbers is the total, so the line cannot drift.
        let sum: i32 = state.trace.lookups.iter().map(|lookup| lookup.score).sum();
        assert_eq!(sum, state.trace.total);
    }

    #[test]
    fn the_verdict_line_counts_every_kind_of_column() {
        let demo = demo();
        let Some(state) = demo.driver::<State>() else {
            panic!("the matrix scene is not loaded");
        };
        let columns = state.trace.lookups.len();
        for lang in [Lang::Zh, Lang::En] {
            let line = tally(&state.trace, lang);
            let counted: usize = line
                .split(" · ")
                .filter_map(|part| part.rsplit(' ').next())
                .filter_map(|count| count.parse::<usize>().ok())
                .sum();
            assert_eq!(counted, columns, "{lang:?} lost a column: {line}");
        }
    }

    #[test]
    fn the_stat_panel_stays_inside_its_twelve_lines() {
        let demo = demo();
        for lang in [Lang::Zh, Lang::En] {
            let stats = demo.stats(0, lang);
            assert_eq!(stats.len(), 4);
            assert!(stats.len() <= crate::hud::STAT_LINES);
            assert!(stats.iter().all(|row| !row.trim().is_empty()));
        }
    }

    #[test]
    fn switching_pairs_re_reads_the_table() {
        let mut demo = demo();
        let first = demo.narration(0, Lang::Zh);
        demo.next_example();
        assert_ne!(
            demo.narration(0, Lang::Zh),
            first,
            "the toggle changed nothing"
        );
        demo.next_example();
        assert_eq!(
            demo.narration(0, Lang::Zh),
            first,
            "the cycle did not come back"
        );
    }

    #[test]
    fn the_price_list_toggle_changes_the_score() {
        let mut demo = demo();
        let Some(state) = demo.driver::<State>() else {
            panic!("the matrix scene is not loaded");
        };
        assert_eq!(state.table.name.0, "PAM250");
        let pam = state.trace.total;
        let revision = demo.current().revision();
        demo.turn(0);
        let Some(state) = demo.driver::<State>() else {
            panic!("the matrix scene is not loaded");
        };
        assert_eq!(state.table.name.1, matrix::FLAT.name.1);
        // Under the flat table the total is the `+1/-1` score by construction.
        assert_eq!(state.trace.total, state.trace.naive);
        assert_ne!(state.trace.total, pam, "the price list made no difference");
        assert_ne!(
            demo.current().revision(),
            revision,
            "no rebuild was asked for"
        );
    }
}
