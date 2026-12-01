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
use bevy::sprite::Anchor;
use helixplay_core::bwt::{self, Index, Search};

use crate::cli::Options;
use crate::loc::{Lang, Loc, Phrase};
use crate::playback::Playback;
use crate::scene::{
    BOTTOM_GUTTER, BuildCtx, Demo, Driver, Meta, Phase, Scene, TOP_GUTTER, ViewMarker,
};
use crate::theme;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Bwt,
    name: Phrase::new("BWT 与区间", "BWT band"),
    subtitle: Phrase::new(
        "Burrows–Wheeler · 一个字母一次缩窄",
        "Burrows–Wheeler · one letter at a time",
    ),
    tagline: Phrase::new(
        "数出现次数，可以一次都不读原文",
        "Occurrences counted without reading the text",
    ),
    sheet: crate::layout::Sheet::Board,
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
    "问：GATTA 在这 12 个字母里出现两次——不逐位比原文，靠什么数出来？",
    "Q: GATTA occurs twice in these 12 letters. How is it counted without comparing the text?",
);
const HANDOUT_1: Phrase = Phrase::new(
    "把一条序列定位到基因组上，要么逐位比，要么先建索引。k 元组索引按 k 元组建表：一格一个 k-mer，能查的长度被 k 定死，表本身又是第二份数据。",
    "Locating a sequence on a genome is either a scan or an index. A k-mer index keeps one entry per k-mer: the length that can be looked up is fixed by k, and the table is a second copy of the data.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "换个做法：把原文的每种轮转排好序，只留最后一列。排好的行按前缀成段，于是「出现几次」变成「这段有多宽」。",
    "Instead, write out every rotation, sort them, keep the last column. Sorted rows group by prefix, so occurrences become the width of one band.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "模式从右往左读，一个字母切一次区间：数末列里「到上界有几个它、到下界有几个它」，两个数就是新上下界。全程不读原文，这一列还能反推原文。",
    "Read the pattern right to left; each letter cuts the band: count it above the band's two edges in the last column, and those counts become the new edges. The text is never read - the column rebuilds it.",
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

/// Vertical centre the square is built around.
const BOARD_Y: f32 = 64.0;
/// Distance from the square to the panel.
const PANEL_GAP: f32 = 64.0;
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
    /// Fits the square into the left half of the window, sentinel included.
    pub fn compute(window: Vec2, rows: usize) -> Self {
        let avail_w = (window.x * 0.46).max(280.0);
        let avail_h = (window.y - TOP_GUTTER - BOTTOM_GUTTER).max(220.0);
        let span = rows as f32 + 2.0;
        let cell = (avail_w / span).min(avail_h / span).clamp(12.0, 40.0);
        let height = cell * rows as f32;
        Self {
            cell,
            text: (cell * 0.44).clamp(9.0, 17.0),
            left: -window.x * 0.5 + 132.0,
            top: BOARD_Y + height * 0.5,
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

    /// Centre of panel line `slot`.
    pub fn slot_center(&self, slot: usize) -> Vec2 {
        Vec2::new(self.panel_x(), self.top - SLOT_DROP[slot] * self.cell)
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
        let board = Board::compute(window, square.len());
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
        self.board = Board::compute(self.window, self.square.len());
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
        self.board = Board::compute(self.window, self.square.len());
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
    let mono = ctx.mono;
    let font = ctx.font;
    let commands = &mut *ctx.commands;
    let size = Vec2::splat(board.cell * INSET);
    let last = rows - 1;

    for row in 0..rows {
        for col in 0..rows {
            let center = board.cell_center(row, col);
            commands.spawn((
                Sprite::from_color(IDLE, size),
                Transform::from_xyz(center.x, center.y, 0.0),
                Shape::Cell { row, col },
                ViewMarker::Bwt,
            ));
            commands.spawn((
                Text2d::new((state.square.cell(row, col) as char).to_string()),
                TextFont {
                    font: mono.clone().into(),
                    font_size: board.text.into(),
                    ..default()
                },
                TextColor(theme::TEXT),
                Transform::from_xyz(center.x, center.y, 1.0),
                Part::Letter { row, col },
                ViewMarker::Bwt,
            ));
        }
        let label = board.row_label(row);
        commands.spawn((
            Text2d::new(row.to_string()),
            TextFont {
                font: mono.clone().into(),
                font_size: (board.text * 0.78).into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Transform::from_xyz(label.x, label.y, 1.0),
            ViewMarker::Bwt,
        ));
        // Where this rotation starts in the text: the row number is an index
        // into the square, which is not the same thing as a position.
        let start = board.start_label(row);
        commands.spawn((
            Text2d::new(state.square.row(row).to_string()),
            TextFont {
                font: mono.clone().into(),
                font_size: (board.text * 0.72).into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Transform::from_xyz(start.x, start.y, 1.0),
            Part::Start { row },
            ViewMarker::Bwt,
        ));
        // A hit marks the row whose rotation starts at that position.
        let gutter = Vec2::new(board.left - board.cell * 0.34, label.y);
        commands.spawn((
            Sprite::from_color(theme::WARM, Vec2::new(3.0, board.cell * 0.7)),
            Transform::from_xyz(gutter.x, gutter.y, 0.5),
            Shape::Hit { row },
            Visibility::Hidden,
            ViewMarker::Bwt,
        ));
    }

    // Headers: `L` over the last column, and the caption under the square.
    let head = Vec2::new(board.cell_center(0, last).x, board.top + board.cell * 0.55);
    commands.spawn((
        Text2d::new(LAST_COLUMN.get(ctx.lang)),
        TextFont {
            font: font.clone().into(),
            font_size: (board.text * 0.80).into(),
            ..default()
        },
        TextColor(theme::ACCENT),
        Anchor::BOTTOM_CENTER,
        Transform::from_xyz(head.x, head.y, 1.0),
        ViewMarker::Bwt,
    ));
    let caption = Vec2::new(
        board.left + board.cell * rows as f32 * 0.5,
        board.top - board.cell * rows as f32 - board.cell * 0.7,
    );
    commands.spawn((
        Text2d::new(CAPTION.get(ctx.lang)),
        TextFont {
            font: font.clone().into(),
            font_size: (board.text * 0.85).into(),
            ..default()
        },
        TextColor(theme::TEXT_DIM),
        Anchor::TOP_CENTER,
        Transform::from_xyz(caption.x, caption.y, 1.0),
        ViewMarker::Bwt,
    ));

    // The pattern row, and the sentence saying which end is read first.
    let pattern = Vec2::new(board.panel_x(), board.top - board.cell * 0.5);
    commands.spawn((
        Text2d::new(PATTERN.get(ctx.lang)),
        TextFont {
            font: font.clone().into(),
            font_size: (board.text * 1.1).into(),
            ..default()
        },
        TextColor(theme::TEXT_SECONDARY),
        Anchor::CENTER_LEFT,
        Transform::from_xyz(pattern.x, pattern.y, 1.0),
        ViewMarker::Bwt,
    ));
    for index in 0..state.search.pattern().len() {
        let at = board.pattern_cell(index, state.search.pattern().len());
        commands.spawn((
            Text2d::new((state.search.pattern()[index] as char).to_string()),
            TextFont {
                font: mono.clone().into(),
                font_size: (board.text * 1.5).into(),
                ..default()
            },
            TextColor(theme::TEXT_SECONDARY),
            Transform::from_xyz(at.x, at.y, 1.0),
            Part::Pattern { index },
            ViewMarker::Bwt,
        ));
    }
    commands.spawn((
        Sprite::from_color(theme::ACCENT, Vec2::new(board.cell * 0.72, 2.0)),
        Transform::from_xyz(0.0, 0.0, 1.5),
        Shape::Under,
        Visibility::Hidden,
        ViewMarker::Bwt,
    ));
    let hint = Vec2::new(board.panel_x(), board.top - board.cell * 1.35);
    commands.spawn((
        Text2d::new(READ_BACKWARDS.get(ctx.lang)),
        TextFont {
            font: font.clone().into(),
            font_size: (board.text * 0.85).into(),
            ..default()
        },
        TextColor(theme::TEXT_DIM),
        Anchor::CENTER_LEFT,
        Transform::from_xyz(hint.x, hint.y, 1.0),
        ViewMarker::Bwt,
    ));

    for slot in 0..PANEL_SLOTS {
        let at = board.slot_center(slot);
        commands.spawn((
            Text2d::new(""),
            TextFont {
                font: font.clone().into(),
                font_size: (board.text * if slot == 0 { 1.25 } else { 1.0 }).into(),
                ..default()
            },
            TextColor(theme::TEXT),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(at.x, at.y, 1.0),
            Part::Line { slot },
            ViewMarker::Bwt,
        ));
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
                transform.translation.x = center.x;
                transform.translation.y = center.y;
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
                transform.translation.x = at.x;
                transform.translation.y = at.y;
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
                transform.translation.x = at.x;
                transform.translation.y = at.y;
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
                let at = board.slot_center(slot);
                transform.translation.x = at.x;
                transform.translation.y = at.y;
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
