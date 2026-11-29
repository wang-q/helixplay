//! The substitution matrix: a 21×21 grid of scores, and one alignment read
//! off it column by column.
//!
//! The screen exists to answer a question the `+1/-1` table cannot: why is
//! `R→K` cheap and `R→W` catastrophic? The grid is the answer, as data. On the
//! right, a finished alignment goes back through the grid one column at a time,
//! and the running total is the sum of the cells it touches.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use helixplay_core::codon::{AminoAcid, Group};
use helixplay_core::matrix::{
    self, GAP_INDEX, Lookup, MatrixTrace, PAM250, RESIDUES, Substitution, Verdict,
};

use crate::cli::Options;
use crate::loc::{Lang, Phrase};
use crate::playback::Playback;
use crate::scene::{
    BOTTOM_GUTTER, BuildCtx, Category, Demo, Driver, Knob, Meta, Phase, Scene,
    TOP_GUTTER, ViewMarker,
};
use crate::theme;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Matrix,
    name: Phrase::new("打分矩阵", "Substitution matrix"),
    subtitle: Phrase::new(
        "打分矩阵 · 一格一个数",
        "Substitution matrix · a score per cell",
    ),
    tagline: Phrase::new(
        "R 换 K 只掉一点分，换 W 就废了——表把这件事实写成数字",
        "R for K costs little, R for W costs everything: the table says how much",
    ),
    category: Category::Pairwise,
    aliases: &["matrix", "pam", "pam250", "blosum", "substitution"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// The question, asked before any motion.
const OPENING: Phrase = Phrase::new(
    "问：一列比对值多少分？「不同就扣 1」分不出 R 换 K 与 R 换 W 的差别。左边是二十种残基两两的分，右边这条比对逐列去查",
    "Q: what is one aligned column worth? Charging one for any difference cannot tell R→K from R→W. The grid holds every pair; the alignment reads it column by column",
);

/// Ledger labels.
const LOOKUP: Phrase = Phrase::new("查表", "look up");
const SAME_RESIDUE: Phrase = Phrase::new("同一个残基", "the same residue");
const KEPT: Phrase = Phrase::new("同类替换", "same family");
const BROKEN: Phrase = Phrase::new("跨类替换", "across families");
const A_GAP: Phrase = Phrase::new("空位 · 表里最后一行", "a gap · the table's last row");
const TOTAL: Phrase = Phrase::new("累计", "total");
const FLAT: Phrase = Phrase::new("统一打分", "flat scoring");
const ONLY: Phrase = Phrase::new("只有", "would give");

/// Statistics panel labels.
const TABLE: Phrase = Phrase::new("价目表", "table");
const COLUMNS: Phrase = Phrase::new("列数", "columns");
const READ: Phrase = Phrase::new("已查", "read");

/// Family names, the same four the genetic-code wheel colours by.
const NONPOLAR: Phrase = Phrase::new("非极性", "nonpolar");
const POLAR: Phrase = Phrase::new("极性", "polar");
const ACIDIC: Phrase = Phrase::new("酸性", "acidic");
const BASIC: Phrase = Phrase::new("碱性", "basic");

/// Closing line under the ledger.
/// Shown in the readout slot until the first column is read.
const PROMPT: Phrase = Phrase::new(
    "每一列，去左边查一个格子",
    "every column reads one cell on the left",
);

/// Closing line under the ledger.
const CAPTION: Phrase = Phrase::new(
    "这条比对是表挑出来的；怎么填表是比对屏的事",
    "the table chose this alignment; filling the grid is the align screen's job",
);

const HANDOUT_1: Phrase = Phrase::new(
    "同一条比对，统一打分只认「相同 +1、不同 -1」。可 R 换 K，两者都是碱性，蛋白照样干活；换成 W 就废了。表把它写成数字：R/K +3，C/W -8。",
    "Under flat scoring every difference costs the same. Yet R for K keeps the charge and the protein still works, while R for W breaks it. The table says how much: R/K +3, C/W -8.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "最省事的错办法：只看相同不同。它会把这屏那条比对记成 -3 分，而表给出 14 分——差别全在「不同但它们是一类」的格子上，统一打分把这类换法一并罚了。",
    "The obvious wrong move is to score equality alone. It rates this alignment -3 where the table gives 14; the difference sits in the cells that hold two different residues of one family, which flat scoring punishes anyway.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "同一张网格：最右一列是空位，对角线永远是这一行最大的数。比对屏里每个格子都从这里查一次，分就是这些格子加起来。表是数出来的，不是定出来的。",
    "One grid for everything: the last row and column hold the gap, and the diagonal is always the largest entry in its row. Every cell of the align screen's table reads one of these, and the score is their sum.",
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
        Self {
            index: 0,
            table,
            trace: matrix::EXAMPLES[0].trace(table),
            layout: MatrixLayout::default(),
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

    /// Tick clamped to the trace, so a shorter pair cannot leave the replay
    /// past its end after `E`.
    fn clamp(&self, tick: usize) -> usize {
        tick.min(self.trace.timeline_len().saturating_sub(1))
    }
}

/// The residue on one side of a column, `-` for a gap.
fn letter(residue: Option<AminoAcid>) -> char {
    residue.map_or('-', |acid| acid.code())
}

/// Family name of a residue, empty for a gap.
fn family(acid: Option<AminoAcid>, lang: Lang) -> &'static str {
    match acid.map(AminoAcid::group) {
        Some(Group::Nonpolar) => NONPOLAR.get(lang),
        Some(Group::Polar) => POLAR.get(lang),
        Some(Group::Acidic) => ACIDIC.get(lang),
        Some(Group::Basic) => BASIC.get(lang),
        _ => "",
    }
}

/// One sentence saying why the column scored what it did.
fn verdict_text(lookup: &Lookup, lang: Lang) -> String {
    match lookup.verdict {
        Verdict::Same => SAME_RESIDUE.get(lang).to_owned(),
        Verdict::Conservative => {
            format!("{} · {}", KEPT.get(lang), family(lookup.a, lang))
        }
        Verdict::Radical => format!(
            "{} · {}→{}",
            BROKEN.get(lang),
            family(lookup.a, lang),
            family(lookup.b, lang)
        ),
        Verdict::Gap => A_GAP.get(lang).to_owned(),
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Matrix
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn phase(&self, tick: usize) -> Phase {
        let _ = tick;
        Phase::Scan
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let tick = self.clamp(tick);
        vec![
            format!("{} {}", TABLE.get(lang), self.table_name(lang)),
            format!("{} {}", COLUMNS.get(lang), self.trace.lookups.len()),
            format!(
                "{} {}/{}",
                READ.get(lang),
                self.trace.read(tick),
                self.trace.lookups.len()
            ),
            format!("{} {}", TOTAL.get(lang), self.trace.running(tick)),
            format!("{} {:+}", FLAT.get(lang), self.trace.naive),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let tick = self.clamp(tick);
        let last = self.trace.timeline_len().saturating_sub(1);
        let mut line = match self.trace.current(tick) {
            None => OPENING.get(lang).to_owned(),
            Some(lookup) => format!(
                "{} {}/{}   {}   {}   {} {}",
                LOOKUP.get(lang),
                letter(lookup.a),
                letter(lookup.b),
                signed(lookup.score),
                verdict_text(lookup, lang),
                TOTAL.get(lang),
                lookup.running
            ),
        };
        if tick == last && tick > 0 && self.trace.naive != self.trace.total {
            line.push_str(&format!(
                "；{} {} {}",
                FLAT.get(lang),
                ONLY.get(lang),
                signed(self.trace.naive)
            ));
        }
        line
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
        self.layout = MatrixLayout::compute(ctx.window);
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

/// Width of the ledger column, in pixels.
const LEDGER_WIDTH: f32 = 430.0;

/// Geometry of the score grid and of the ledger beside it.
#[derive(Clone, Copy, Debug)]
pub struct MatrixLayout {
    /// Edge length of one cell.
    pub cell: f32,
    /// Font size of a cell value.
    pub text: f32,
    /// Top-left corner of the block, headers included.
    pub origin: Vec2,
    /// Left edge of the ledger column.
    pub panel_x: f32,
    /// Horizontal step between alignment columns.
    pub strip_step: f32,
    /// Y of the first strip row; the second sits `STRIP_ROW` below it.
    pub strip_y: f32,
    /// Y of the pair and its score.
    pub read_y: f32,
    /// Y of the verdict sentence.
    pub verdict_y: f32,
    /// Y of the rule above the strip.
    pub rule_y: f32,
    /// Y of the running total.
    pub total_y: f32,
    /// Y of the flat-scoring comparison.
    pub flat_y: f32,
    /// Y of the closing caption.
    pub caption_y: f32,
}

/// Vertical step between the two rows of the alignment strip.
const STRIP_ROW: f32 = 32.0;
/// Vertical step between a strip row and the scores under it.
const STRIP_SCORE: f32 = 62.0;
/// Gutter left of the strip, holding the `A` / `B` tags.
const STRIP_TAG: f32 = 40.0;

impl Default for MatrixLayout {
    fn default() -> Self {
        Self::compute(Vec2::new(1600.0, 900.0))
    }
}

impl MatrixLayout {
    /// Fits the grid between the gutters and stacks the ledger beside it.
    pub fn compute(window: Vec2) -> Self {
        let usable = (window.y - TOP_GUTTER - BOTTOM_GUTTER).max(220.0);
        let cell = ((usable - 18.0) / BLOCK as f32).clamp(12.0, 26.0);
        let origin =
            Vec2::new(-window.x * 0.5 + 28.0, window.y * 0.5 - TOP_GUTTER - 9.0);
        let panel_x = origin.x + BLOCK as f32 * cell + 42.0;
        let read_y = origin.y - 120.0;
        Self {
            cell,
            text: (cell * 0.40).clamp(9.0, 14.0),
            origin,
            panel_x,
            strip_step: 52.0,
            strip_y: read_y - 124.0,
            read_y,
            verdict_y: read_y - 40.0,
            rule_y: read_y - 78.0,
            total_y: read_y - 256.0,
            flat_y: read_y - 296.0,
            caption_y: read_y - 372.0,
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

    /// Right edge of the block, where the ledger starts.
    pub fn block_right(&self) -> f32 {
        self.origin.x + BLOCK as f32 * self.cell
    }
}

/// A ledger text: the readout, a strip glyph or a total.
#[derive(Component)]
pub enum Part {
    /// The pair being read, above its score.
    Pair,
    /// Hint standing in for the readout before the first column is read.
    Prompt,
    /// That column's score.
    Delta,
    /// Why it scored that.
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

/// One edge of the frame around the cell being read.
#[derive(Component)]
pub struct Edge(u8);

/// Cell fill for a gap entry, darker than any residue pair.
const GAP_CELL_FILL: Color = Color::srgb(0.045, 0.055, 0.072);

/// Spawns the grid, the cursor frame and the ledger.
fn render(
    ctx: &mut BuildCtx,
    trace: &MatrixTrace,
    table: &Substitution,
    layout: MatrixLayout,
) {
    let (high, low) = table.extremes();
    let size = Vec2::splat(layout.cell * 0.94);
    let header_text = (layout.cell * 0.46).clamp(10.0, 16.0);

    // Header row: the twenty residues, then the gap. Header column likewise.
    for index in 0..=matrix::GAP_INDEX {
        let label = match RESIDUES.get(index) {
            Some(acid) => acid.code().to_string(),
            None => "-".to_owned(),
        };
        for (col_side, row, col) in [(true, 0, index + 1), (false, index + 1, 0)] {
            let center = layout.cell_center(row, col);
            ctx.commands.spawn((
                Text2d::new(label.clone()),
                TextFont {
                    font: ctx.mono.clone().into(),
                    font_size: header_text.into(),
                    ..default()
                },
                TextColor(theme::ACCENT),
                Transform::from_xyz(center.x, center.y, 1.0),
                Part::Header { col_side, index },
                ViewMarker::Matrix,
            ));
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
            ctx.commands.spawn((
                Text2d::new(value.to_string()),
                TextFont {
                    font: ctx.mono.clone().into(),
                    font_size: layout.text.into(),
                    ..default()
                },
                TextColor(if value >= 0 {
                    theme::TEXT
                } else {
                    theme::TEXT_DIM
                }),
                Transform::from_xyz(center.x, center.y, 1.0),
                ViewMarker::Matrix,
            ));
        }
    }

    for side in 0..4u8 {
        ctx.commands.spawn((
            Sprite::from_color(theme::ACCENT, Vec2::splat(2.0)),
            Transform::from_xyz(0.0, 0.0, 2.0),
            Edge(side),
            ViewMarker::Matrix,
        ));
    }

    // A hairline between the readout and the strip: the top of the ledger is
    // "which cell", everything below it is "what it is worth". It starts just
    // past the grid, so it reads as belonging to the column, not the block.
    let rule_left = layout.block_right() + 6.0;
    let rule_width = layout.panel_x + LEDGER_WIDTH - rule_left;
    ctx.commands.spawn((
        Sprite::from_color(theme::GLASS_BORDER, Vec2::new(rule_width, 1.0)),
        Transform::from_xyz(rule_left + rule_width * 0.5, layout.rule_y, 1.0),
        ViewMarker::Matrix,
    ));

    // The alignment, two rows of residues with one score under each column.
    for (index, lookup) in trace.lookups.iter().enumerate() {
        for line in 0..2usize {
            let residue = if line == 0 { lookup.a } else { lookup.b };
            let y = layout.strip_y - line as f32 * STRIP_ROW;
            ctx.commands.spawn((
                Text2d::new(letter(residue).to_string()),
                TextFont {
                    font: ctx.mono.clone().into(),
                    font_size: 20.0.into(),
                    ..default()
                },
                TextColor(theme::TEXT_DIM),
                Transform::from_xyz(layout.strip_x(index), y, 1.0),
                Part::Strip { index, line },
                ViewMarker::Matrix,
            ));
        }
        ctx.commands.spawn((
            Text2d::new(""),
            TextFont {
                font: ctx.mono.clone().into(),
                font_size: 13.0.into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Transform::from_xyz(
                layout.strip_x(index),
                layout.strip_y - STRIP_SCORE,
                1.0,
            ),
            Part::ColumnScore { index },
            ViewMarker::Matrix,
        ));
    }

    // `A` and `B` name the two peptides, as the result rows do on the align
    // screen.
    for line in 0..2usize {
        ctx.commands.spawn((
            Text2d::new(if line == 0 { "A" } else { "B" }),
            TextFont {
                font: ctx.mono.clone().into(),
                font_size: 13.0.into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Transform::from_xyz(
                layout.panel_x + 8.0,
                layout.strip_y - line as f32 * STRIP_ROW,
                1.0,
            ),
            ViewMarker::Matrix,
        ));
    }

    let readout = [
        (Part::Pair, layout.read_y, 34.0, theme::TEXT, true),
        (Part::Prompt, layout.read_y, 16.0, theme::TEXT_DIM, false),
        (Part::Delta, layout.read_y, 34.0, theme::TEXT, true),
        (
            Part::Verdict,
            layout.verdict_y,
            15.0,
            theme::TEXT_SECONDARY,
            false,
        ),
        (Part::Total, layout.total_y, 20.0, theme::TEXT, false),
        (Part::Flat, layout.flat_y, 14.0, theme::TEXT_DIM, false),
    ];
    for (part, y, font_size, color, mono) in readout {
        // The score sits across the ledger from the pair it belongs to; the
        // two totals hug the left edge of the column.
        let x = match part {
            Part::Delta => layout.panel_x + 200.0,
            Part::Total | Part::Flat => layout.panel_x + 8.0,
            _ => layout.panel_x,
        };
        ctx.commands.spawn((
            Text2d::new(""),
            TextFont {
                font: if mono { ctx.mono } else { ctx.font }.clone().into(),
                font_size: font_size.into(),
                ..default()
            },
            TextColor(color),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(x, y, 1.0),
            part,
            ViewMarker::Matrix,
        ));
    }

    ctx.commands.spawn((
        Text2d::new(CAPTION.get(ctx.lang)),
        TextFont {
            font: ctx.font.clone().into(),
            font_size: 13.0.into(),
            ..default()
        },
        TextColor(theme::TEXT_DIM),
        Anchor::CENTER_LEFT,
        Transform::from_xyz(layout.panel_x, layout.caption_y, 1.0),
        ViewMarker::Matrix,
    ));
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Repaints the cursor frame, the header highlight and the ledger for `tick`.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<crate::loc::Loc>,
    mut edges: Query<(&Edge, &mut Sprite, &mut Transform)>,
    mut parts: Query<(&Part, &mut Text2d, &mut TextColor)>,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let trace = &state.trace;
    let layout = state.layout;
    let lang = loc.lang;
    let tick = state.clamp(playback.tick());
    let current = trace.current(tick);
    let read = trace.read(tick);

    // The cursor frames the cell being read; the headers light up with it so
    // the row and the column are readable from either edge.
    for (edge, mut sprite, mut transform) in &mut edges {
        match current {
            Some(lookup) => {
                let center = layout.cell_center(lookup.row + 1, lookup.col + 1);
                let half = (layout.cell * 0.94 + 4.0) * 0.5;
                let (dx, dy, size) = match edge.0 {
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
            None => sprite.color = Color::NONE,
        }
    }

    // A line under the column headers would be a fifth entity; the header
    // letters alone already mark the row and the column.
    for (part, mut text, mut color) in &mut parts {
        match *part {
            Part::Header { col_side, index } => {
                let lit = current.is_some_and(|lookup| {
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
            Part::Pair => {
                // The separator has to be ASCII: this text uses the
                // monospaced face, which has no middle dot.
                let line = current.map_or_else(String::new, |lookup| {
                    format!("{} / {}", letter(lookup.a), letter(lookup.b))
                });
                if text.0 != line {
                    text.0 = line;
                }
                color.0 = theme::TEXT;
            }
            Part::Prompt => {
                let line = if tick == 0 {
                    PROMPT.get(lang).to_owned()
                } else {
                    String::new()
                };
                if text.0 != line {
                    text.0 = line;
                }
            }
            Part::Delta => {
                let line =
                    current.map_or_else(String::new, |lookup| signed(lookup.score));
                if text.0 != line {
                    text.0 = line;
                }
                color.0 = match current {
                    Some(lookup) if lookup.score < 0 => theme::MISS,
                    Some(_) => theme::MATCH,
                    None => theme::TEXT,
                };
            }
            Part::Verdict => {
                let line = current
                    .map_or_else(String::new, |lookup| verdict_text(lookup, lang));
                if text.0 != line {
                    text.0 = line;
                }
            }
            Part::Strip { index, line } => {
                let Some(lookup) = trace.lookups.get(index) else {
                    continue;
                };
                let residue = if line == 0 { lookup.a } else { lookup.b };
                let wanted = letter(residue).to_string();
                if text.0 != wanted {
                    text.0 = wanted;
                }
                let tone = if index + 1 == read {
                    theme::WARM
                } else if index < read {
                    theme::TEXT
                } else {
                    theme::TEXT_DIM
                };
                if color.0 != tone {
                    color.0 = tone;
                }
            }
            Part::ColumnScore { index } => {
                let Some(lookup) = trace.lookups.get(index) else {
                    continue;
                };
                let line = if index < read {
                    signed(lookup.score)
                } else {
                    String::new()
                };
                if text.0 != line {
                    text.0 = line;
                }
                let tone = if lookup.score < 0 {
                    theme::MISS
                } else if index + 1 == read {
                    theme::WARM
                } else {
                    theme::TEXT_SECONDARY
                };
                if color.0 != tone {
                    color.0 = tone;
                }
            }
            Part::Total => {
                let line = format!("{} {}", TOTAL.get(lang), trace.running(tick));
                if text.0 != line {
                    text.0 = line;
                }
            }
            Part::Flat => {
                let line = format!("{} {:+}", FLAT.get(lang), trace.naive);
                if text.0 != line {
                    text.0 = line;
                }
            }
        }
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

    #[test]
    fn the_grid_fits_between_the_gutters() {
        let window = Vec2::new(1600.0, 900.0);
        let layout = MatrixLayout::compute(window);
        let top = layout.origin.y;
        let bottom = top - BLOCK as f32 * layout.cell;
        assert!(top <= window.y * 0.5 - TOP_GUTTER);
        assert!(bottom >= -window.y * 0.5 + BOTTOM_GUTTER);
        assert!(layout.origin.x >= -window.x * 0.5);
        assert!(layout.block_right() < 0.0, "the grid left the left half");
    }

    #[test]
    fn the_strip_stays_clear_of_the_statistics_panel() {
        let layout = MatrixLayout::compute(Vec2::new(1600.0, 900.0));
        let widest = matrix::EXAMPLES
            .iter()
            .map(|entry| entry.trace(&PAM250).lookups.len())
            .max()
            .unwrap();
        let right = layout.strip_x(widest - 1) + layout.strip_step * 0.5;
        assert!(right < 420.0, "the strip runs under the stat panel");
        assert!(layout.strip_x(0) > layout.block_right());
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
    fn the_ledger_opens_with_the_question_and_ends_on_the_comparison() {
        let demo = demo();
        assert!(demo.narration(0, Lang::Zh).contains('？'));
        assert!(demo.narration(0, Lang::En).contains('?'));
        let last = demo.timeline_len() - 1;
        assert!(demo.narration(last, Lang::Zh).contains(FLAT.zh));
        assert!(demo.narration(last, Lang::En).contains(FLAT.en));
    }

    #[test]
    fn every_tick_names_the_column_it_reads() {
        let demo = demo();
        let Some(state) = demo.driver::<State>() else {
            panic!("the matrix scene is not loaded");
        };
        for tick in 1..demo.timeline_len() {
            let lookup = state
                .trace
                .current(tick)
                .expect("every tick reads a column");
            for lang in [Lang::Zh, Lang::En] {
                let line = demo.narration(tick, lang);
                let pair = format!("{}/{}", letter(lookup.a), letter(lookup.b));
                assert!(line.contains(&pair), "{lang:?} lost the pair: {line}");
                assert!(
                    line.contains(&signed(lookup.score)),
                    "{lang:?} lost the score: {line}"
                );
            }
        }
    }

    #[test]
    fn the_stat_panel_stays_inside_its_twelve_lines() {
        let demo = demo();
        for tick in [0, demo.timeline_len() / 2, demo.timeline_len() - 1] {
            for lang in [Lang::Zh, Lang::En] {
                let stats = demo.stats(tick, lang);
                assert!(stats.len() <= crate::hud::STAT_LINES);
                assert!(stats.iter().all(|row| !row.trim().is_empty()));
            }
        }
    }

    #[test]
    fn switching_pairs_re_reads_the_table() {
        let mut demo = demo();
        let first = demo.timeline_len();
        demo.next_example();
        assert_ne!(demo.timeline_len(), first, "the toggle changed nothing");
        demo.next_example();
        assert_eq!(demo.timeline_len(), first, "the cycle did not come back");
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
