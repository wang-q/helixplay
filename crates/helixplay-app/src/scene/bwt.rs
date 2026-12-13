//! Burrows–Wheeler: counting a pattern without reading the text.
//!
//! The square on the left is the text written out as every rotation of itself
//! and sorted. Sorting puts every prefix in one contiguous band of rows, so the
//! answer to "how many times does GATTA occur" is the width of a band. The last
//! column (`L`) is the whole index: the pattern is read right to left, and each
//! letter cuts the band using two counts taken from that column. The text is
//! never compared against — that is the point of the screen, and the reason it
//! sits next to `kmer`, which needs a second table to answer a narrower
//! question.

use bevy::prelude::*;
use helixlang::Anchor;
use helixplay_core::bwt::{self, Index, Search};

use crate::cli::Options;
use crate::layout::{Frame, Slot, Template};
use crate::loc::{Lang, Loc, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// The square and the band it feeds, as one figure: they belong side by side,
/// so the template has no rail to pull them apart.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Bwt,
    name: Phrase::new("BWT 与区间", "BWT band"),
    subtitle: Phrase::new(
        "Burrows–Wheeler · 一个字母一次缩窄",
        "Burrows–Wheeler · one letter at a time",
    ),
    tagline: Phrase::new(
        "出现次数即区间宽度，全程不必读原文",
        "An occurrence count is an interval width, read without touching the text",
    ),
    template: PAGE,
    category: crate::scene::Category::Pairwise,
    aliases: &["bwt", "fm", "fm-index", "burrows-wheeler"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// Label over the pattern row.
const PATTERN: Phrase = Phrase::new("模式", "pattern");
/// Label over the last column.
const LAST_COLUMN: Phrase = Phrase::new("末列 = 索引", "last column = index");
/// The band, in the panel.
const BAND: Phrase = Phrase::new("候选区间", "band");
/// Unit after a row count.
const ROW_UNIT: Phrase = Phrase::new("行", "rows");
/// The sentence saying which way the pattern is read.
const READ_BACKWARDS: Phrase = Phrase::new(
    "从右往左读，一次一个字母",
    "read right to left, one letter per step",
);
/// Caption under the square.
const CAPTION: Phrase = Phrase::new(
    "左：这一行从原文第几个字母开始 · 排好序后同一前缀的行挨在一起",
    "left gutter: where the row starts - rows sharing a prefix stay together",
);
/// Stats labels.
const ROWS: Phrase = Phrase::new("行数", "rows");
const READ: Phrase = Phrase::new("已读", "read");
const HITS: Phrase = Phrase::new("命中", "hits");
const TIMES: Phrase = Phrase::new("次", "times");

/// The question the screen answers, said before any letter is read.
const OPENING: Phrase = Phrase::new(
    "GATTA 在这 12 个字母里出现两次；不逐位读原文，怎么数出来？",
    "GATTA occurs twice in these twelve letters; how is it counted without reading the text?",
);
const HANDOUT_1: Phrase = Phrase::new(
    "把一条序列定位到基因组上，可以逐位比较，也可以先建索引。k-mer 索引按 k-mer 建表：一个 k-mer 一格，可查长度由 k 固定，索引本身又是第二份数据。",
    "Locating a sequence in a genome can be done by comparing base by base, or by building an index first. A k-mer index has one entry per k-mer: the searchable length is fixed by k, and the index is a second copy of the data.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "BWT 换一种索引：把原文的所有轮转排序，只保留最后一列。排序后前缀相同的行相邻，于是出现几次变成区间有多宽。",
    "The BWT is another index: sort every rotation of the text and keep only the last column. Rows with a common prefix end up adjacent, so how often something occurs becomes how wide an interval is.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "模式从右向左读，每读一个字母缩窄一次区间：以末列中小于该字母的字符数为起点，加上区间内该字母此前出现的次数，得到新的上下界。全程不访问原文；逆变换可由这一列还原原文。",
    "The pattern is read right to left and each letter narrows the interval: the count of smaller letters in the last column, plus that letter's occurrences inside the old interval, gives the new bounds. The text itself is never touched, and the same column can be inverted back to it.",
);

/// Marks one cell of the square.
#[derive(Component)]
pub enum Shape {
    /// Background of the cell at `(row, col)`.
    Cell { row: usize, col: usize },
    /// Gutter marker for a row whose rotation starts at a hit.
    Hit { row: usize },
    /// Bar under the pattern letter being read.
    Under,
}

/// A text element the replay updates.
#[derive(Component)]
pub enum Part {
    /// Letter inside a cell.
    Letter { row: usize, col: usize },
    /// One letter of the pattern row.
    Pattern { index: usize },
    /// Start position of the rotation on `row`.
    Start { row: usize },
    /// One line of the side panel; `slot` counts from the top.
    Line { slot: usize },
}

/// Lines the panel can hold.
pub const PANEL_SLOTS: usize = 5;

/// Distance from the square to the panel.
const PANEL_GAP: f32 = 64.0;
/// Width the panel is allowed, measured from its longest line.
const PANEL_W: f32 = 340.0;

/// Where each panel line sits, measured in cells down from the square's top.
const SLOT_DROP: [f32; PANEL_SLOTS] = [2.9, 4.3, 5.2, 6.9, 8.0];
/// Cell inset, so the square reads as a grid.
const INSET: f32 = 0.94;
/// Fill of a cell nothing is known about yet.
const IDLE: Color = Color::srgb(0.055, 0.070, 0.095);

/// Geometry of the square and the panel beside it.
#[derive(Clone, Copy)]
pub struct Board {
    /// Edge length of one cell.
    pub cell: f32,
    /// Font size for cell letters.
    pub text: f32,
    /// Left edge of the square.
    pub left: f32,
    /// Top edge of the square.
    pub top: f32,
    /// Rows and columns: the text plus the sentinel.
    pub rows: usize,
}

impl Board {
    /// Fits the square and its panel into the canvas, as one figure.
    ///
    /// This screen writes nothing on the footer, so the square may run from the
    /// frame's heading down to the canvas's bottom edge. Two number columns sit
    /// left of it — the rotation's start position and the row number — so the
    /// figure is indented by both. What is left over is split evenly: a square
    /// this size with a legend glued to one side cannot fill the width, and
    /// pinning it to the left edge would leave one huge empty margin instead of
    /// two small ones.
    pub fn compute(frame: &Frame, rows: usize) -> Self {
        let canvas = frame.main;
        let span = rows as f32;
        // Two label columns to the left, and a cell of air under the square for
        // its caption.
        let per_cell_h = ((frame.head - 24.0) - (canvas.min.y + 70.0)) / span;
        let cell = per_cell_h.clamp(12.0, 40.0);
        let height = cell * span;
        let indent = cell * 2.1;
        let figure = indent + height + PANEL_GAP + PANEL_W;
        Self {
            cell,
            text: (cell * 0.44).clamp(9.0, 17.0),
            left: canvas.center().x - figure * 0.5 + indent,
            top: frame.head - 24.0,
            rows,
        }
    }

    /// Centre of the cell at `(row, col)`.
    pub fn cell_center(&self, row: usize, col: usize) -> Vec2 {
        Vec2::new(
            self.left + (col as f32 + 0.5) * self.cell,
            self.top - (row as f32 + 0.5) * self.cell,
        )
    }

    /// Centre of the row number left of `row`.
    pub fn row_label(&self, row: usize) -> Vec2 {
        Vec2::new(
            self.left - self.cell * 0.92,
            self.top - (row as f32 + 0.5) * self.cell,
        )
    }

    /// Centre of the start-position label, left of the row number.
    pub fn start_label(&self, row: usize) -> Vec2 {
        Vec2::new(
            self.left - self.cell * 1.75,
            self.top - (row as f32 + 0.5) * self.cell,
        )
    }

    /// Left edge of the panel.
    pub fn panel_x(&self) -> f32 {
        self.left + self.cell * self.rows as f32 + PANEL_GAP
    }

    /// Baseline of the pattern row: the label and the letters share it, so the
    /// tall letters set the line rather than the small word beside them.
    pub fn pattern_line(&self) -> f32 {
        textgfx::baseline_of_middle(
            self.top - self.cell * 0.5,
            Face::Mono,
            self.text * 1.5,
        )
    }

    /// Baseline of the sentence under the pattern row.
    pub fn hint_line(&self) -> f32 {
        textgfx::baseline_of_middle(
            self.top - self.cell * 1.35,
            Face::Ui,
            self.text * 0.85,
        )
    }

    /// Baseline of the heading over the last column, just above the square.
    pub fn last_column_line(&self) -> f32 {
        self.top + self.cell * 0.34
    }

    /// Baseline of the caption under the square.
    pub fn caption_line(&self) -> f32 {
        let top = self.top - self.cell * self.rows as f32 - self.cell * 0.7;
        top - textgfx::baseline(Face::Ui, self.text * 0.85)
    }

    /// Font size of one panel line: the band width is the headline.
    pub fn slot_size(&self, slot: usize) -> f32 {
        self.text * if slot == 0 { 1.25 } else { 1.0 }
    }

    /// Baseline of panel line `slot`.
    pub fn slot_line(&self, slot: usize) -> f32 {
        let middle = self.top - SLOT_DROP[slot] * self.cell;
        textgfx::baseline_of_middle(middle, Face::Ui, self.slot_size(slot))
    }

    /// Centre of pattern letter `index` of `total`, in reading order left to
    /// right; the rightmost letter is the one read first.
    pub fn pattern_cell(&self, index: usize, total: usize) -> Vec2 {
        let step = self.cell * 0.78;
        let start = self.panel_x() + 84.0 + step * 0.5;
        Vec2::new(
            start + index.min(total.saturating_sub(1)) as f32 * step,
            self.top - self.cell * 0.5,
        )
    }
}

/// Which example is on screen and what its index says.
pub struct State {
    index: usize,
    square: Index,
    search: Search,
    board: Board,
    window: Vec2,
    revision: u64,
}

impl State {
    /// Opens on the first example, unanswered.
    pub fn new(_options: &Options) -> Self {
        let index = 0;
        let entry = &bwt::EXAMPLES[index];
        let square = Index::build(entry.text);
        let search = square.search(entry.pattern);
        let window = Vec2::new(1600.0, 900.0);
        let board = Board::compute(&Frame::of(window, PAGE), square.len());
        Self {
            index,
            square,
            search,
            board,
            window,
            revision: 0,
        }
    }

    /// Current example.
    fn example(&self) -> &'static bwt::Example {
        &bwt::EXAMPLES[self.index]
    }

    /// Rebuilds the square after the example changed.
    fn rebuild(&mut self) {
        let entry = self.example();
        self.square = Index::build(entry.text);
        self.search = self.square.search(entry.pattern);
        self.board = Board::compute(&Frame::of(self.window, PAGE), self.square.len());
        self.revision += 1;
    }

    /// Panel lines for `tick`: the band, the two counts, then the answer.
    pub fn panel(&self, tick: usize, lang: Lang) -> Vec<String> {
        let search = &self.search;
        let (top, bottom) = search.band(tick);
        let mut lines = Vec::with_capacity(PANEL_SLOTS);
        lines.push(band_line(top, bottom, bottom - top, lang));
        let step = tick.checked_sub(1).and_then(|at| search.steps().get(at));
        match step {
            Some(step) => {
                let ch = step.ch as char;
                lines.push(occ_line(ch, step.from.0, step.lo, lang));
                lines.push(occ_line(ch, step.from.1, step.hi, lang));
            }
            None => {
                lines.push(String::new());
                lines.push(String::new());
            }
        }
        if search.is_answered(tick) {
            lines.push(answer_line(&pattern_text(search), search.count(), lang));
            lines.push(positions_line(search.hits(), lang));
        } else if let Some(step) = step {
            // The new band, said as an arrow so it reads as a consequence of
            // the two counts above it rather than as a second label.
            lines.push(format!(
                "→ [{}, {}) · {} {}",
                step.to.0,
                step.to.1,
                step.to.1 - step.to.0,
                ROW_UNIT.get(lang)
            ));
            lines.push(String::new());
        } else {
            lines.push(String::new());
            lines.push(String::new());
        }
        lines
    }
}

/// The pattern as a string, for the panel and the narration.
fn pattern_text(search: &Search) -> String {
    search.pattern().iter().map(|&b| b as char).collect()
}

/// "GATTA occurs 2 times": the payoff line.
fn answer_line(pattern: &str, count: usize, lang: Lang) -> String {
    match lang {
        Lang::Zh => format!("{pattern} 出现 {count} 次"),
        Lang::En => format!("{pattern} occurs {count} times"),
    }
}

/// The band and its width.
fn band_line(top: usize, bottom: usize, width: usize, lang: Lang) -> String {
    format!(
        "{} [{top}, {bottom}) · {width} {}",
        BAND.get(lang),
        ROW_UNIT.get(lang)
    )
}

/// "A appears 5 times in the last column above row 0".
fn occ_line(ch: char, upto: usize, count: usize, lang: Lang) -> String {
    match lang {
        Lang::Zh => format!("末列第 {upto} 行以上有 {count} 个 {ch}"),
        Lang::En => format!("{count} x {ch} above row {upto} in the last column"),
    }
}

/// The hit positions, as a list.
fn positions_line(hits: &[usize], lang: Lang) -> String {
    let list = hits
        .iter()
        .map(|hit| hit.to_string())
        .collect::<Vec<_>>()
        .join(if lang == Lang::Zh { "、" } else { ", " });
    match lang {
        Lang::Zh => format!("位置 {list}"),
        Lang::En => format!("at {list}"),
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Bwt
    }

    fn speed(&self) -> f32 {
        // One letter per beat, and each beat is one sentence: the default.
        1.0
    }

    fn timeline_len(&self) -> usize {
        self.search.timeline_len()
    }

    fn phase(&self, _tick: usize) -> Phase {
        Phase::Narrow
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let read = self.search.read(tick);
        let total = self.search.pattern().len();
        let (top, bottom) = self.search.band(tick);
        let mut lines = vec![
            format!("{} {}", ROWS.get(lang), self.square.len()),
            format!("{} {read} / {total}", READ.get(lang)),
            format!("{} {} {}", BAND.get(lang), bottom - top, ROW_UNIT.get(lang)),
        ];
        if self.search.is_answered(tick) {
            lines.push(format!(
                "{} {} {}",
                HITS.get(lang),
                self.search.count(),
                TIMES.get(lang)
            ));
        }
        lines
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        if tick == 0 {
            return OPENING.get(lang).to_owned();
        }
        let search = &self.search;
        if search.is_answered(tick) {
            let answer = answer_line(&pattern_text(search), search.count(), lang);
            let places = positions_line(search.hits(), lang);
            return match lang {
                Lang::Zh => {
                    format!("{answer}，{places}。全程没读过原文，只用最后一列。")
                }
                Lang::En => format!(
                    "{answer}; {places}. The text was never read - only the last column."
                ),
            };
        }
        let step = search.steps()[tick - 1];
        let from_right = search.pattern().len() - tick + 1;
        match lang {
            Lang::Zh => format!(
                "第 {from_right} 个字母（从右数）是 {}：末列第 {} 行以上有 {} 个、第 {} 行以上有 {} 个 → 候选缩成 {} 行",
                step.ch as char,
                step.from.0,
                step.lo,
                step.from.1,
                step.hi,
                step.to.1 - step.to.0
            ),
            Lang::En => format!(
                "letter {from_right} from the right is {}: {} above row {} and {} above row {} in the last column -> the band narrows to {} rows",
                step.ch as char,
                step.lo,
                step.from.0,
                step.hi,
                step.from.1,
                step.to.1 - step.to.0
            ),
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
        bwt::EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % bwt::EXAMPLES.len();
        self.rebuild();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = bwt::EXAMPLES.iter().position(|entry| entry.id == id) else {
            return false;
        };
        self.index = index;
        self.rebuild();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.window = ctx.window;
        self.board = Board::compute(&Frame::of(self.window, PAGE), self.square.len());
        draw(ctx, self);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Spawns the square, the pattern row and the panel's empty lines.
fn draw(ctx: &mut BuildCtx, state: &State) {
    let board = state.board;
    let rows = board.rows;
    let size = Vec2::splat(board.cell * INSET);
    let last = rows - 1;

    for row in 0..rows {
        for col in 0..rows {
            let center = board.cell_center(row, col);
            ctx.commands.spawn((
                Sprite::from_color(IDLE, size),
                Transform::from_xyz(center.x, center.y, 0.0),
                Shape::Cell { row, col },
                ViewMarker::Bwt,
            ));
            Run::new(
                &(state.square.cell(row, col) as char).to_string(),
                Face::Mono,
                board.text,
                theme::TEXT,
            )
            .draw(
                ctx,
                center,
                Anchor::Center,
                (Part::Letter { row, col }, ViewMarker::Bwt),
            );
        }
        let label = board.row_label(row);
        Run::new(
            &row.to_string(),
            Face::Mono,
            board.text * 0.78,
            theme::TEXT_DIM,
        )
        .draw(ctx, label, Anchor::Center, ViewMarker::Bwt);
        // Where this rotation starts in the text: the row number is an index
        // into the square, which is not the same thing as a position.
        let start = board.start_label(row);
        Run::new(
            &state.square.row(row).to_string(),
            Face::Mono,
            board.text * 0.72,
            theme::TEXT_DIM,
        )
        .draw(
            ctx,
            start,
            Anchor::Center,
            (Part::Start { row }, ViewMarker::Bwt),
        );
        // A hit marks the row whose rotation starts at that position.
        let gutter = Vec2::new(board.left - board.cell * 0.34, label.y);
        ctx.commands.spawn((
            Sprite::from_color(theme::WARM, Vec2::new(3.0, board.cell * 0.7)),
            Transform::from_xyz(gutter.x, gutter.y, 0.5),
            Shape::Hit { row },
            Visibility::Hidden,
            ViewMarker::Bwt,
        ));
    }

    // Headers: `L` over the last column, and the caption under the square.
    Run::new(
        LAST_COLUMN.get(ctx.lang),
        Face::Ui,
        board.text * 0.80,
        theme::ACCENT,
    )
    .draw(
        ctx,
        Vec2::new(board.cell_center(0, last).x, board.last_column_line()),
        Anchor::Center,
        ViewMarker::Bwt,
    );
    Run::new(
        CAPTION.get(ctx.lang),
        Face::Ui,
        board.text * 0.85,
        theme::TEXT_DIM,
    )
    .draw(
        ctx,
        Vec2::new(
            board.left + board.cell * rows as f32 * 0.5,
            board.caption_line(),
        ),
        Anchor::Center,
        ViewMarker::Bwt,
    );

    // The pattern row, and the sentence saying which end is read first.
    Run::new(
        PATTERN.get(ctx.lang),
        Face::Ui,
        board.text * 1.1,
        theme::TEXT_SECONDARY,
    )
    .draw(
        ctx,
        Vec2::new(board.panel_x(), board.pattern_line()),
        Anchor::West,
        ViewMarker::Bwt,
    );
    for index in 0..state.search.pattern().len() {
        let at = board.pattern_cell(index, state.search.pattern().len());
        Run::new(
            &(state.search.pattern()[index] as char).to_string(),
            Face::Mono,
            board.text * 1.5,
            theme::TEXT_SECONDARY,
        )
        .draw(
            ctx,
            Vec2::new(at.x, board.pattern_line()),
            Anchor::Center,
            (Part::Pattern { index }, ViewMarker::Bwt),
        );
    }
    ctx.commands.spawn((
        Sprite::from_color(theme::ACCENT, Vec2::new(board.cell * 0.72, 2.0)),
        Transform::from_xyz(0.0, 0.0, 1.5),
        Shape::Under,
        Visibility::Hidden,
        ViewMarker::Bwt,
    ));
    Run::new(
        READ_BACKWARDS.get(ctx.lang),
        Face::Ui,
        board.text * 0.85,
        theme::TEXT_DIM,
    )
    .draw(
        ctx,
        Vec2::new(board.panel_x(), board.hint_line()),
        Anchor::West,
        ViewMarker::Bwt,
    );

    for slot in 0..PANEL_SLOTS {
        Run::new("", Face::Ui, board.slot_size(slot), theme::TEXT).draw(
            ctx,
            Vec2::new(board.panel_x(), board.slot_line(slot)),
            Anchor::West,
            (Part::Line { slot }, ViewMarker::Bwt),
        );
    }
}

/// Repaints the square and the panel for the current tick.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<Loc>,
    mut shapes: Query<(&Shape, &mut Sprite, &mut Transform, &mut Visibility)>,
    mut parts: Query<
        (&Part, &mut Text2d, &mut TextColor, &mut Transform),
        Without<Shape>,
    >,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let lang = loc.lang;
    let board = state.board;
    let search = &state.search;
    let square = &state.square;
    let tick = playback.tick();
    let (top, bottom) = search.band(tick);
    let read = search.read(tick);
    let answered = search.is_answered(tick);
    let current = search.reading(tick);
    let last = square.len() - 1;
    let hit_rows: Vec<usize> = if answered {
        search
            .hits()
            .iter()
            .map(|&hit| square.row_of(hit))
            .collect()
    } else {
        Vec::new()
    };

    for (shape, mut sprite, mut transform, mut visibility) in &mut shapes {
        match *shape {
            Shape::Cell { row, col } => {
                let banded = read > 0 && row >= top && row < bottom;
                let hit = hit_rows.contains(&row);
                let counting = current.is_some_and(|ch| {
                    col == last && square.last()[row] == ch && row < bottom
                });
                sprite.color = if hit {
                    theme::mix(IDLE, theme::WARM, 0.42)
                } else if banded {
                    theme::mix(IDLE, theme::POSITIVE, 0.55)
                } else if counting {
                    theme::mix(IDLE, theme::WARM, 0.28)
                } else if col == last {
                    theme::mix(IDLE, theme::ACCENT, 0.10)
                } else {
                    IDLE
                };
                let center = board.cell_center(row, col);
                transform.translation.x = center.x;
                transform.translation.y = center.y;
            }
            Shape::Hit { row } => {
                let at = board.row_label(row);
                transform.translation.x = board.left - board.cell * 0.34;
                transform.translation.y = at.y;
                *visibility = if hit_rows.contains(&row) {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
            }
            Shape::Under => {
                let width = search.pattern().len();
                let at = board.pattern_cell(width.saturating_sub(read), width);
                transform.translation.x = at.x;
                transform.translation.y = at.y - board.cell * 0.72;
                *visibility = if read > 0 && read <= width && !answered {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
            }
        }
    }

    let lines = state.panel(tick, lang);
    for (part, mut text, mut color, mut transform) in &mut parts {
        match *part {
            Part::Letter { row, col } => {
                let banded = read > 0 && row >= top && row < bottom;
                let hit = hit_rows.contains(&row);
                let is_last = col == last;
                let tone = if hit {
                    theme::TEXT
                } else if is_last {
                    theme::ACCENT
                } else if banded {
                    theme::TEXT
                } else {
                    theme::TEXT_SECONDARY
                };
                if color.0 != tone {
                    color.0 = tone;
                }
                let center = board.cell_center(row, col);
                textgfx::place(
                    &mut transform,
                    &(square.cell(row, col) as char).to_string(),
                    Face::Mono,
                    center,
                    Anchor::Center,
                    board.text,
                );
            }
            Part::Pattern { index } => {
                let total = search.pattern().len();
                // Reading order counts from the right end: the last letter of
                // the pattern is the first one read.
                let order = total - index;
                let tone = if answered || order < read {
                    theme::TEXT_DIM
                } else if order == read {
                    theme::ACCENT
                } else {
                    theme::TEXT
                };
                if color.0 != tone {
                    color.0 = tone;
                }
                let at = board.pattern_cell(index, total);
                textgfx::place(
                    &mut transform,
                    &(search.pattern()[index] as char).to_string(),
                    Face::Mono,
                    Vec2::new(at.x, board.pattern_line()),
                    Anchor::Center,
                    board.text * 1.5,
                );
            }
            Part::Start { row } => {
                let tone = if hit_rows.contains(&row) {
                    theme::WARM
                } else {
                    theme::TEXT_DIM
                };
                if color.0 != tone {
                    color.0 = tone;
                }
                let at = board.start_label(row);
                textgfx::place(
                    &mut transform,
                    &square.row(row).to_string(),
                    Face::Mono,
                    at,
                    Anchor::Center,
                    board.text * 0.72,
                );
            }
            Part::Line { slot } => {
                let wanted = lines.get(slot).cloned().unwrap_or_default();
                if text.0 != wanted {
                    text.0 = wanted;
                }
                let tone = if slot == 0 {
                    theme::WARM
                } else if slot == 3 && answered {
                    theme::MATCH
                } else {
                    theme::TEXT_SECONDARY
                };
                if color.0 != tone {
                    color.0 = tone;
                }
                // The line starts empty and a wide one is the point of the
                // screen, so it is put back after every write.
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    Vec2::new(board.panel_x(), board.slot_line(slot)),
                    Anchor::West,
                    board.slot_size(slot),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Demo;

    fn demo() -> Demo {
        Demo::new(&Options {
            scene: Some("bwt".to_owned()),
            ..Default::default()
        })
    }

    #[test]
    fn the_square_and_its_panel_fit_the_canvas() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let board = Board::compute(&frame, 13);
        let canvas = frame.main;
        // Two number columns left of the square, then the square, then the
        // panel: the whole figure has to sit inside the canvas.
        assert!(
            board.left - board.cell * 2.1 > canvas.min.x,
            "{}",
            board.left
        );
        assert!(
            board.panel_x() + PANEL_W <= canvas.max.x,
            "{}",
            board.panel_x()
        );
        // The heading over the last column stays under the safe area's top, and
        // the caption under the square above the canvas's bottom.
        assert!(board.last_column_line() < frame.safe.max.y);
        assert!(board.caption_line() > canvas.min.y);
        // The square's own bottom edge is above the caption.
        let bottom = board.top - board.cell * 13.0;
        assert!(bottom > board.caption_line(), "{bottom}");
        // The figure is centred: the two margins are within a cell of each
        // other, which is what stops a 13-row square from hugging one side.
        let left_gap = board.left - board.cell * 2.1 - canvas.min.x;
        let right_gap = canvas.max.x - (board.panel_x() + PANEL_W);
        assert!(
            (left_gap - right_gap).abs() < board.cell,
            "{left_gap} {right_gap}"
        );
    }

    #[test]
    fn the_screen_opens_on_the_first_example_unanswered() {
        let demo = demo();
        let stats = demo.stats(0, Lang::Zh);
        assert_eq!(stats[1], "已读 0 / 5");
        assert!(demo.narration(0, Lang::Zh).contains('？'));
        assert_eq!(demo.knobs(Lang::Zh).len(), 0, "no knobs on this screen");
    }

    #[test]
    fn the_panel_quotes_the_counts_the_index_gave() {
        let demo = demo();
        let state = demo.driver::<State>().expect("bwt state");
        // Third letter read is the second `T` of GATTA: two of them above row
        // 9, four above row 11, so the band becomes [11, 13).
        let lines = state.panel(3, Lang::Zh);
        assert!(lines[1].contains("第 9 行以上有 2 个 T"), "{lines:?}");
        assert!(lines[2].contains("第 11 行以上有 4 个 T"), "{lines:?}");
        assert!(lines[0].contains("[11, 13)"), "{lines:?}");
        assert!(lines[3].starts_with('→'), "{lines:?}");
    }

    #[test]
    fn the_last_tick_reads_out_both_hits() {
        let demo = demo();
        let stats = demo.stats(demo.timeline_len() - 1, Lang::Zh);
        assert_eq!(stats[3], "命中 2 次");
        let line = demo.narration(demo.timeline_len() - 1, Lang::Zh);
        assert!(line.contains("位置 0、7"), "{line}");
    }

    #[test]
    fn the_second_example_finds_three_starts() {
        let demo = Demo::new(&Options {
            scene: Some("bwt".to_owned()),
            example: Some("bwt-three-atg".to_owned()),
            ..Default::default()
        });
        let end = demo.timeline_len() - 1;
        assert_eq!(demo.stats(end, Lang::Zh)[3], "命中 3 次");
        assert!(demo.narration(end, Lang::Zh).contains("位置 0、4、8"));
    }
}
