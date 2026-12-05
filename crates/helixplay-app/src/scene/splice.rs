//! Spliced alignment: the cDNA read back onto the genome it came from.
//!
//! The same table as the other alignment screens, with a fourth move: between a
//! `GT` and an `AG` the path may jump, and that jump pays one fixed fee however
//! many letters it skips. The bar's button walks two models over one pair of
//! sequences — plain (gaps priced per column, which answers with a single exon)
//! and splice (the jump, which finds both). `GT` and `AG` are coloured in the
//! header at all times: without them this is just a second alignment table.

use bevy::prelude::*;
use helixplay_core::splice::{self, Model, SpliceTrace};

use crate::cli::Options;
use crate::loc::{Lang, Phrase};
use crate::playback::Playback;
use crate::scene::table::{self, AlignLayout};
use crate::scene::{BuildCtx, Demo, Driver, Knob, Meta, Phase, Scene, ViewMarker};
use crate::theme;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Splice,
    name: Phrase::new("剪接联配", "Spliced alignment"),
    subtitle: Phrase::new("剪接联配 · 逐格回放", "Spliced alignment · cell by cell"),
    tagline: Phrase::new(
        "内含子不是空位：GT 到 AG 才是路",
        "An intron is a jump between GT and AG, not a gap",
    ),
    template: crate::layout::Template::Figure,
    category: crate::scene::Category::Pairwise,
    aliases: &["splice", "intron", "exon"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// Bar knob: which moves the table offers.
const MODEL_LABEL: Phrase = Phrase::new("模型", "model");
/// Gaps priced per column, no jump.
const PLAIN: Phrase = Phrase::new("普通比对", "plain");
/// The same moves plus the splice.
const SPLICE: Phrase = Phrase::new("剪接", "splice");
/// Best score so far during the fill.
const RUNNING_BEST: Phrase = Phrase::new("当前最高", "best so far");
/// Final score.
const SCORE: Phrase = Phrase::new("得分", "score");
/// cDNA letters the path accounts for.
const COVER: Phrase = Phrase::new("cDNA 覆盖", "cDNA covered");
/// Splices taken.
const JUMPS: Phrase = Phrase::new("剪接", "splices");
/// Genome letters the splices skipped.
const SKIPPED: Phrase = Phrase::new("跳过", "skipped");
/// Unit after a letter count.
const LETTERS: Phrase = Phrase::new("字母", "letters");
/// Unit after a splice count.
const TIMES: Phrase = Phrase::new("次", "times");
/// The question the screen answers, said before any cell is filled.
const OPENING: Phrase = Phrase::new(
    "cDNA 里两段外显子相邻，基因组里却隔着一整段内含子：什么动作能跨过去？",
    "Two exons adjacent in the cDNA sit an intron apart in the genome: what move crosses it?",
);
/// Border cells of a local table.
const START: Phrase =
    Phrase::new("起点：还没开始比，0 分", "start: nothing aligned yet, 0");
/// Fill-phase directions.
const DIAG: Phrase = Phrase::new("对角", "diag");
const UP: Phrase = Phrase::new("上", "up");
const LEFT: Phrase = Phrase::new("左", "left");
const JUMP: Phrase = Phrase::new("跳", "jump");
/// Why a candidate won.
const SAME: Phrase = Phrase::new("相同", "same");
const SUB: Phrase = Phrase::new("错配", "mismatch");
const GAP_COL: Phrase = Phrase::new("空位", "gap");
const SPLICE_SITE: Phrase = Phrase::new("GT→AG，付 1", "GT→AG, pays 1");
const RESTART: Phrase = Phrase::new("重启", "restart");
/// Traceback phrases.
const BACK: Phrase = Phrase::new("回溯", "backtrack");
/// Closing sentences for the two models: the plain one names the button that
/// fixes it, because the failure is the lesson.
const DONE_PLAIN: Phrase = Phrase::new(
    "停在这里：第二段外显子没被比上。把「模型」按到剪接，再跑一次",
    "it stops here: the second exon was never aligned. Press the model button to splice and run it again",
);
const DONE_SPLICE: Phrase = Phrase::new(
    "一次剪接把两段外显子接回 cDNA：16 个字母全找回来了",
    "one splice joins both exons: all 16 letters are back on the cDNA",
);

const HANDOUT_1: Phrase = Phrase::new(
    "基因在基因组中被内含子分隔，转录后拼接为 cDNA。把 cDNA 比对回基因组，才能确定外显子的位置——注释与剪接位点变异的判读都由此开始。",
    "A gene is interrupted by introns and spliced into cDNA after transcription. Aligning that cDNA back to the genome is how exon boundaries are located, and where annotation and splice-site variant calling begin.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "普通比对按列计算空位罚分。内含子按长度计罚，实际长度可达数千碱基，因此局部比对往往只报告最长的一段外显子，其余外显子要另列；BLAST 的最高分命中通常只是一段，不是整个基因。",
    "Ordinary alignment charges gaps by the column, and an intron can be thousands of bases long, so local alignment usually reports the longest exon alone and leaves the rest to separate hits. BLAST's best hit is usually a segment, not a gene.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "剪接联配多一种步骤：由 GT 直接跳到 AG，只付一次固定罚分，与中间长度无关。约束来自序列本身，不来自打分表。控制条的模型在两幕之间切换。",
    "Splice alignment adds one move: jump from GT to AG for a single fixed cost, whatever lies between. The constraint comes from the sequence, not from the matrix. The dial switches between the two models.",
);

/// Which example and model are on screen.
pub struct State {
    index: usize,
    model: Model,
    trace: SpliceTrace,
    layout: AlignLayout,
    window: Vec2,
    revision: u64,
}

impl State {
    /// Opens on the plain model: the wrong answer first, the fix one press away.
    pub fn new(_options: &Options) -> Self {
        let index = 0;
        let model = Model::Plain;
        let trace = splice::trace(&splice::EXAMPLES[index], model);
        let window = Vec2::new(1600.0, 900.0);
        let layout =
            AlignLayout::compute(&table::frame_of(window), trace.rows, trace.cols);
        Self {
            index,
            model,
            trace,
            layout,
            window,
            revision: 0,
        }
    }

    /// Current example.
    fn example(&self) -> &'static splice::Example {
        &splice::EXAMPLES[self.index]
    }

    /// Rebuilds the table after the example or the model changed.
    fn rebuild(&mut self) {
        self.trace = splice::trace(self.example(), self.model);
        self.layout = AlignLayout::compute(
            &table::frame_of(self.window),
            self.trace.rows,
            self.trace.cols,
        );
        self.revision += 1;
    }

    /// cDNA letters and splices the revealed path accounts for.
    fn revealed(&self, tick: usize) -> (usize, usize, usize) {
        let columns = &self.trace.columns[..self.trace.revealed_columns(tick)];
        let covered = columns.iter().filter(|c| c.cdna.is_some()).count();
        let jumps = columns.iter().filter(|c| c.is_jump()).count();
        let skipped: usize = columns
            .iter()
            .filter(|c| c.is_jump())
            .map(|c| c.jump - 4)
            .sum();
        (covered, jumps, skipped)
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Splice
    }

    fn speed(&self) -> f32 {
        // One cell is one number in a grid that is already on screen: the same
        // tempo the wavefront screen uses.
        4.0
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn phase(&self, tick: usize) -> Phase {
        if tick < self.trace.fill_steps() {
            Phase::Fill
        } else {
            Phase::Trace
        }
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let model = match self.model {
            Model::Plain => PLAIN.get(lang).to_owned(),
            Model::Splice => SPLICE.get(lang).to_owned(),
        };
        let (label, score) = if tick < self.trace.fill_steps() {
            (RUNNING_BEST.get(lang), self.trace.running_best(tick))
        } else {
            (SCORE.get(lang), self.trace.best_score)
        };
        let (covered, jumps, skipped) = self.revealed(tick);
        let total = self.trace.cdna.len();
        let mut lines = vec![
            model,
            format!("{label} {score}"),
            format!("{} {covered} / {total}", COVER.get(lang)),
        ];
        if jumps == 0 {
            lines.push(format!("{} 0 {}", JUMPS.get(lang), TIMES.get(lang)));
        } else {
            lines.push(format!(
                "{} {jumps} {} · {} {skipped} {}",
                JUMPS.get(lang),
                TIMES.get(lang),
                SKIPPED.get(lang),
                LETTERS.get(lang)
            ));
        }
        lines
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        if tick == 0 {
            return OPENING.get(lang).to_owned();
        }
        let trace = &self.trace;
        let fill = trace.fill_steps();
        if tick + 1 >= trace.timeline_len() {
            return match self.model {
                Model::Plain => DONE_PLAIN.get(lang),
                Model::Splice => DONE_SPLICE.get(lang),
            }
            .to_owned();
        }
        if tick < fill {
            return fill_line(trace, tick, lang);
        }
        back_line(trace, tick, lang)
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
        splice::EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % splice::EXAMPLES.len();
        self.rebuild();
    }

    fn knobs(&self, lang: Lang) -> Vec<Knob> {
        let value = match self.model {
            Model::Plain => PLAIN.get(lang),
            Model::Splice => SPLICE.get(lang),
        };
        vec![Knob::new(MODEL_LABEL, value)]
    }

    fn turn(&mut self, index: usize) {
        if index != 0 {
            return;
        }
        self.model = self.model.next();
        self.rebuild();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = splice::EXAMPLES.iter().position(|entry| entry.id == id)
        else {
            return false;
        };
        self.index = index;
        self.rebuild();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.window = ctx.window;
        self.layout = AlignLayout::compute(
            &table::frame_of(self.window),
            self.trace.rows,
            self.trace.cols,
        );
        draw(ctx, self);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// One line of commentary while the table fills.
fn fill_line(trace: &SpliceTrace, tick: usize, lang: Lang) -> String {
    let Some(step) = trace.steps.get(tick) else {
        return String::new();
    };
    let cell = format!("D[{}][{}]", step.row, step.col);
    if step.from == splice::Move::Border {
        return format!("{cell}  {}", START.get(lang));
    }
    let jump = match step.jump {
        Some((_, value)) => {
            format!(" · {} {value}（{}）", JUMP.get(lang), SPLICE_SITE.get(lang))
        }
        None => String::new(),
    };
    // The winning move, said once: a jump names what it skipped instead of
    // repeating the site it already listed as a candidate.
    let reason = match step.from {
        splice::Move::Jump(start) => format!(
            "{} {} {}",
            SKIPPED.get(lang),
            step.col - start - 4,
            LETTERS.get(lang)
        ),
        from => reason_of(trace, from, step.row, step.col)
            .get(lang)
            .to_owned(),
    };
    let direction = match step.from {
        splice::Move::Diag => DIAG,
        splice::Move::Jump(_) => JUMP,
        splice::Move::Up => UP,
        splice::Move::Left => LEFT,
        splice::Move::Border | splice::Move::Zero => START,
    };
    format!(
        "{cell}  {} {} · {} {} · {} {}{jump}  →  {} {}（{}）",
        DIAG.get(lang),
        step.diag,
        UP.get(lang),
        step.up,
        LEFT.get(lang),
        step.left,
        direction.get(lang),
        step.value,
        reason,
    )
}

/// One line of commentary while the traceback walks.
fn back_line(trace: &SpliceTrace, tick: usize, lang: Lang) -> String {
    let Some(&(row, col)) = trace.revealed_path(tick).last() else {
        return String::new();
    };
    let cell = format!("D[{row}][{col}]");
    let back = BACK.get(lang);
    match trace.from_of(row, col) {
        splice::Move::Jump(start) => format!(
            "{back} {cell}  ← {}（{}，{} {} {}）",
            JUMP.get(lang),
            SPLICE_SITE.get(lang),
            SKIPPED.get(lang),
            col - start - 4,
            LETTERS.get(lang)
        ),
        from => format!(
            "{back} {cell}  ← {}（{}）",
            direction_of(from).get(lang),
            reason_of(trace, from, row, col).get(lang)
        ),
    }
}

/// Which candidate moved the path into a cell.
fn direction_of(from: splice::Move) -> Phrase {
    match from {
        splice::Move::Diag | splice::Move::Border | splice::Move::Zero => DIAG,
        splice::Move::Jump(_) => JUMP,
        splice::Move::Up => UP,
        splice::Move::Left => LEFT,
    }
}

/// What the move into a cell did.
fn reason_of(trace: &SpliceTrace, from: splice::Move, row: usize, col: usize) -> Phrase {
    match from {
        splice::Move::Diag => {
            if trace.cdna.residue(row - 1) == trace.genome.residue(col - 1) {
                SAME
            } else {
                SUB
            }
        }
        splice::Move::Jump(_) => SPLICE_SITE,
        splice::Move::Up | splice::Move::Left => GAP_COL,
        splice::Move::Zero => RESTART,
        splice::Move::Border => START,
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// A drawable rectangle: a score cell, or one edge of the cursor frame.
#[derive(Component)]
pub enum Shape {
    /// Score cell at `(row, col)`.
    Cell { row: usize, col: usize },
    /// Cursor frame edge: 0 top, 1 bottom, 2 left, 3 right.
    Edge(u8),
}

/// A text element that follows the replay.
#[derive(Component)]
pub enum Part {
    /// Number inside a score cell.
    CellText { row: usize, col: usize },
    /// One residue of the result; `line` 0 is the cDNA, 1 the genome.
    Glyph { index: usize, line: usize },
    /// `c` or `g` in the gutter, naming which row is which.
    RowTag { line: usize },
}

/// Shadow of cells the fill has not reached.
const UNFILLED: Color = Color::srgb(0.045, 0.055, 0.072);
/// Cell fill inset, so the grid reads as a grid.
const INSET: f32 = 0.92;
/// How far below a row's centre the splice line runs, so it clears the numbers.
const JUMP_DROP: f32 = 0.46;
/// Faint colour for the candidates that lost.
const LOSER: Color = Color::srgba(0.45, 0.85, 1.0, 0.16);

/// Largest positive and negative magnitude, used to colour cells by sign.
fn spans(trace: &SpliceTrace) -> (i32, i32) {
    let mut positive = 1;
    let mut negative = 1;
    for step in &trace.steps {
        positive = positive.max(step.value);
        negative = negative.max(-step.value);
    }
    (positive, negative)
}

/// Header tone for genome column `col` (1-based): the two site pairs are warm,
/// the intron between them is dim, exons keep the accent.
fn header_tone(trace: &SpliceTrace, col: usize) -> Color {
    let index = col - 1;
    for site in &trace.sites {
        if index == site.start
            || index == site.start + 1
            || index == site.end
            || index == site.end + 1
        {
            return theme::WARM;
        }
        if index > site.start && index < site.end + 2 {
            return theme::TEXT_DIM;
        }
    }
    theme::ACCENT
}

/// Spawns every entity of the table.
fn draw(ctx: &mut BuildCtx, state: &State) {
    let trace = &state.trace;
    let layout = state.layout;
    let mono = ctx.mono;
    let commands = &mut *ctx.commands;
    let size = Vec2::splat(layout.cell * INSET);

    for row in 0..layout.rows {
        for col in 0..layout.cols {
            let center = layout.cell_center(row, col);
            commands.spawn((
                Sprite::from_color(UNFILLED, size),
                Transform::from_xyz(center.x, center.y, 0.0),
                Shape::Cell { row, col },
                ViewMarker::Splice,
            ));
            commands.spawn((
                Text2d::new(""),
                TextFont {
                    font: mono.clone().into(),
                    font_size: layout.text.into(),
                    ..default()
                },
                TextColor(theme::TEXT),
                Transform::from_xyz(center.x, center.y, 1.0),
                Part::CellText { row, col },
                ViewMarker::Splice,
            ));
        }
    }

    // Both headers count from the empty prefix; the corner carries the `-` the
    // result rows use for a gap.
    let corner = layout.col_label(0);
    commands.spawn((
        Text2d::new("-"),
        TextFont {
            font: mono.clone().into(),
            font_size: (layout.text * 1.05).into(),
            ..default()
        },
        TextColor(theme::TEXT_DIM),
        Transform::from_xyz(corner.x, corner.y, 1.0),
        ViewMarker::Splice,
    ));

    for col in 1..layout.cols {
        let label = layout.col_label(col);
        commands.spawn((
            Text2d::new((trace.genome.residue(col - 1) as char).to_string()),
            TextFont {
                font: mono.clone().into(),
                font_size: (layout.text * 1.05).into(),
                ..default()
            },
            TextColor(header_tone(trace, col)),
            Transform::from_xyz(label.x, label.y, 1.0),
            ViewMarker::Splice,
        ));
    }
    for row in 1..layout.rows {
        let label = layout.row_label(row);
        commands.spawn((
            Text2d::new((trace.cdna.residue(row - 1) as char).to_string()),
            TextFont {
                font: mono.clone().into(),
                font_size: (layout.text * 1.05).into(),
                ..default()
            },
            TextColor(theme::ACCENT),
            Transform::from_xyz(label.x, label.y, 1.0),
            ViewMarker::Splice,
        ));
    }

    for side in 0..4u8 {
        commands.spawn((
            Sprite::from_color(theme::ACCENT, Vec2::splat(2.0)),
            Transform::from_xyz(0.0, 0.0, 2.0),
            Shape::Edge(side),
            ViewMarker::Splice,
        ));
    }

    for index in 0..trace.columns.len() {
        for line in 0..2usize {
            commands.spawn((
                Text2d::new(""),
                TextFont {
                    font: mono.clone().into(),
                    font_size: (layout.text * 1.15).into(),
                    ..default()
                },
                TextColor(theme::TEXT),
                Transform::from_xyz(0.0, 0.0, 1.0),
                Part::Glyph { index, line },
                Visibility::Hidden,
                ViewMarker::Splice,
            ));
        }
    }
    for line in 0..2usize {
        commands.spawn((
            Text2d::new(if line == 0 { "c" } else { "g" }),
            TextFont {
                font: mono.clone().into(),
                font_size: (layout.text * 0.85).into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Transform::from_xyz(0.0, 0.0, 1.0),
            Part::RowTag { line },
            Visibility::Hidden,
            ViewMarker::Splice,
        ));
    }
}

/// Points of the splice line: out of the starting cell, along the bottom edge
/// of its row, and back up into the landing cell.
fn jump_points(layout: &AlignLayout, row: usize, from: usize, to: usize) -> [Vec2; 4] {
    let start = layout.cell_center(row, from);
    let end = layout.cell_center(row, to);
    let low = start.y - layout.cell * JUMP_DROP;
    [start, Vec2::new(start.x, low), Vec2::new(end.x, low), end]
}

/// Repaints cells, cursor, path and result rows for the current tick.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    mut gizmos: Gizmos,
    mut shapes: Query<(&Shape, &mut Sprite, &mut Transform)>,
    mut parts: Query<
        (
            &Part,
            &mut Text2d,
            &mut TextColor,
            &mut Transform,
            &mut Visibility,
        ),
        Without<Shape>,
    >,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let trace = &state.trace;
    let layout = state.layout;
    let tick = playback.tick();
    let fill = trace.fill_steps();
    let (positive, negative) = spans(trace);
    let shown = trace.revealed_columns(tick);
    let current = if tick < fill {
        trace.cell_of(tick)
    } else {
        trace.revealed_path(tick).last().copied()
    };

    for (shape, mut sprite, mut transform) in &mut shapes {
        match *shape {
            Shape::Cell { row, col } => {
                sprite.color = if trace.step_of(row, col) <= tick {
                    let value = trace.value(row, col);
                    theme::score_color(
                        value,
                        if value >= 0 { positive } else { negative },
                    )
                } else {
                    UNFILLED
                };
                let center = layout.cell_center(row, col);
                transform.translation.x = center.x;
                transform.translation.y = center.y;
            }
            Shape::Edge(side) => match current {
                Some((row, col)) => {
                    let center = layout.cell_center(row, col);
                    let half = (layout.cell * INSET + 5.0) * 0.5;
                    let (dx, dy, size) = match side {
                        0 => (0.0, half, Vec2::new(half * 2.0, 2.0)),
                        1 => (0.0, -half, Vec2::new(half * 2.0, 2.0)),
                        2 => (-half, 0.0, Vec2::new(2.0, half * 2.0)),
                        _ => (half, 0.0, Vec2::new(2.0, half * 2.0)),
                    };
                    transform.translation.x = center.x + dx;
                    transform.translation.y = center.y + dy;
                    sprite.custom_size = Some(size);
                    sprite.color = theme::ACCENT;
                }
                None => sprite.color = Color::NONE,
            },
        }
    }

    for (part, mut text, mut color, mut transform, mut visibility) in &mut parts {
        match *part {
            Part::CellText { row, col } => {
                let filled = trace.step_of(row, col) <= tick;
                let wanted = if filled {
                    trace.value(row, col).to_string()
                } else {
                    String::new()
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                // Cells the local floor keeps at zero are the table's blank
                // space, not results: dimming them keeps the path readable.
                let value = trace.value(row, col);
                let tone = if value > 0 {
                    theme::TEXT
                } else if value == 0 {
                    theme::TEXT_DIM
                } else {
                    theme::TEXT_SECONDARY
                };
                if color.0 != tone {
                    color.0 = tone;
                }
            }
            Part::Glyph { index, line } => {
                if index < shown {
                    let column = trace.columns[index];
                    let wanted = if column.is_jump() {
                        "..".to_owned()
                    } else if line == 0 {
                        column.cdna_char().to_string()
                    } else {
                        column.genome_char().to_string()
                    };
                    if text.0 != wanted {
                        text.0 = wanted;
                    }
                    color.0 = if column.is_jump() {
                        theme::WARM
                    } else if column.is_gap() {
                        theme::GAP
                    } else if column.is_match() {
                        theme::MATCH
                    } else {
                        theme::MISS
                    };
                    let total = trace.columns.len();
                    let pos = layout.result_cell(index, total, line);
                    transform.translation.x = pos.x;
                    transform.translation.y = pos.y;
                    *visibility = Visibility::Visible;
                } else {
                    *visibility = Visibility::Hidden;
                }
            }
            Part::RowTag { line } => {
                if shown > 0 {
                    let total = trace.columns.len();
                    let first = layout.result_cell(0, total, line);
                    transform.translation.x = first.x - layout.cell * 0.95;
                    transform.translation.y = first.y;
                    *visibility = Visibility::Visible;
                } else {
                    *visibility = Visibility::Hidden;
                }
            }
        }
    }

    // The intron: a bracket over the header, so the dim stretch between the
    // two warm pairs reads as one piece of skipped genome.
    for site in &trace.sites {
        let left = layout.cell_center(0, site.start);
        let right = layout.cell_center(0, site.end + 2);
        let y = layout.origin.y + 7.0;
        gizmos.line_2d(
            Vec2::new(left.x, y - 4.0),
            Vec2::new(left.x, y),
            theme::WARM,
        );
        gizmos.line_2d(Vec2::new(left.x, y), Vec2::new(right.x, y), theme::WARM);
        gizmos.line_2d(
            Vec2::new(right.x, y),
            Vec2::new(right.x, y - 4.0),
            theme::WARM,
        );
    }

    // Path down to the current cell. A splice leaves its row and runs along
    // the boundary under it, so the long line never crosses a number.
    let path = trace.revealed_path(tick);
    for pair in path.windows(2) {
        let (to, from) = (pair[1], pair[0]);
        if let splice::Move::Jump(start) = trace.from_of(to.0, to.1) {
            let points = jump_points(&layout, to.0, start, to.1);
            for leg in points.windows(2) {
                gizmos.line_2d(leg[0], leg[1], theme::WARM);
            }
        } else {
            gizmos.line_2d(
                layout.cell_center(from.0, from.1),
                layout.cell_center(to.0, to.1),
                theme::WARM,
            );
        }
    }
    if tick >= fill
        && let Some((row, col)) = current
    {
        gizmos
            .circle_2d(
                layout.cell_center(row, col),
                layout.cell * 0.34,
                theme::WARM,
            )
            .resolution(28);
    }

    // Candidates for the cell being filled: losers faint, the winner bright.
    if tick < fill && trace.steps[tick].from != splice::Move::Border {
        let step = &trace.steps[tick];
        let center = layout.cell_center(step.row, step.col);
        let routes = [
            (
                splice::Move::Diag,
                step.row.wrapping_sub(1),
                step.col.wrapping_sub(1),
            ),
            (splice::Move::Up, step.row.wrapping_sub(1), step.col),
            (splice::Move::Left, step.row, step.col.wrapping_sub(1)),
        ];
        for (kind, row, col) in routes {
            if row >= trace.rows || col >= trace.cols {
                continue;
            }
            let start = layout.cell_center(row, col);
            if step.from == kind {
                gizmos.arrow_2d(start, center, theme::ACCENT);
            } else {
                gizmos.line_2d(start, center, LOSER);
            }
        }
        if let Some((start, _)) = step.jump {
            let points = jump_points(&layout, step.row, start, step.col);
            let tone = if matches!(step.from, splice::Move::Jump(_)) {
                theme::ACCENT
            } else {
                LOSER
            };
            for leg in points.windows(2) {
                gizmos.line_2d(leg[0], leg[1], tone);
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
            scene: Some("splice".to_owned()),
            ..Default::default()
        })
    }

    fn last(demo: &Demo) -> Vec<String> {
        demo.stats(demo.timeline_len() - 1, Lang::Zh)
    }

    #[test]
    fn the_screen_opens_on_the_plain_model() {
        let demo = demo();
        let first = demo.stats(0, Lang::Zh);
        assert_eq!(first[0], "普通比对");
        assert_eq!(demo.knobs(Lang::Zh)[0].value, "普通比对");
    }

    #[test]
    fn the_button_adds_the_splice_and_the_second_exon() {
        let mut demo = demo();
        assert_eq!(last(&demo)[2], "cDNA 覆盖 9 / 16");
        demo.turn(0);
        assert_eq!(demo.knobs(Lang::Zh)[0].value, "剪接");
        let end = last(&demo);
        assert_eq!(end[2], "cDNA 覆盖 16 / 16");
        assert!(end[3].contains("剪接 1 次"), "{end:?}");
        assert!(end[3].contains("跳过 12 字母"), "{end:?}");
        demo.turn(0);
        assert_eq!(demo.knobs(Lang::Zh)[0].value, "普通比对");
    }

    #[test]
    fn the_narration_names_the_jump_when_it_happens() {
        let mut demo = demo();
        demo.turn(0);
        // The jump is the twenty-sixth path cell: nine pairs, the jump, then
        // the second exon.
        let tick = demo.timeline_len() - 1 - 7;
        let line = demo.narration(tick, Lang::Zh);
        assert!(line.contains("跳"), "{line}");
        assert!(line.contains("跳过 12"), "{line}");
    }

    #[test]
    fn the_closing_line_of_the_plain_model_points_at_the_button() {
        let demo = demo();
        let line = demo.narration(demo.timeline_len() - 1, Lang::Zh);
        assert!(line.contains("模型"), "{line}");
    }
}
