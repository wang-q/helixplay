//! A shared motif: which window in each sequence lines up best.
//!
//! No recurrence and no pruning: the screen walks every combination of windows
//! in odometer order, scores the profile each one forms, and keeps the best.
//! The clock is that walk, one combination per step, because seeing the score
//! climb and then stop is the lesson — brute force works here only because the
//! numbers are tiny, and the number of combinations is what lecture 8 spends a
//! tree pruning.

use bevy::prelude::*;
use helixlang::Anchor;

use helixplay_core::motif::{BASES, EXAMPLES, Example, MotifTrace};

use crate::cli::Options;
use crate::layout::{Frame, Slot, Template};
use crate::loc::{Lang, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// Sequences over a table over a shelf of bars: one column of ink, so a stage.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Motif,
    name: Phrase::new("共同 motif", "Shared motif"),
    subtitle: Phrase::new(
        "模式发现 · 模式与位置都不知道",
        "Motif · neither pattern nor place",
    ),
    tagline: Phrase::new(
        "每条序列各取一段窗口，比谁拼出来的表最整齐",
        "One window per sequence: which combination fits best",
    ),
    template: PAGE,
    category: crate::scene::Category::Multiple,
    aliases: &["motif", "pattern", "pwm"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

const HANDOUT_1: Phrase = Phrase::new(
    "受同一个开关控制的一组基因，启动子上藏着一小段相似的序列，即结合位点；它在每条序列上位置不同，也不完全一样。要找的就是它：长 l，每条取一个窗口，位置与图案都未知，只能枚举所有组合。",
    "A set of genes under one switch hides a similar short stretch in each promoter, the binding site; it sits at a different place in every sequence and is not quite identical. That is what we want: length l, one window per sequence, positions and pattern both unknown, so every combination is tried.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "每一步把窗口叠成一张表，各列最大频数之和为得分：三条完全一致得 12，差一个字母得 11。每列的频数与距离之和恒为 3，故得分最高即与所有窗口距离最小的那条串。",
    "Each step stacks the windows into a table and sums the largest count in each column: three agreeing give 12, one mismatch gives 11. Count plus distance is always 3 per column, so the top score is the string closest to all windows.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "窗口按里程表方式从左向右进位，64 种组合逐一走完。图中标出的是末步选中的三个起点；三条序列中 motif 是否落在同一位置，可直接看出。",
    "The windows advance like an odometer, through all 64 combinations. The three starts marked at the end are the ones selected; whether the motif sits at the same offset in all three sequences can be read off directly.",
);

const OPENING: Phrase = Phrase::new(
    "每条序列各取一段，哪一组窗口彼此最像？",
    "One window per sequence: which set of windows is most alike?",
);
const WALKING: Phrase = Phrase::new("起点", "starts");
const SCORE: Phrase = Phrase::new("分", "score");
const SO_FAR: Phrase = Phrase::new("目前最高", "best so far");
const ANSWER: Phrase = Phrase::new("最优在起点", "the best starts at");
const COLUMN_OFF: Phrase = Phrase::new(
    "有一列只有两条一致，所以到不了满分",
    "one column agrees on only two, so it falls short",
);

/// Sequence rows and their cells.
const ROW_STEP: f32 = 76.0;
/// Gap between two cells in a row.
const GAP: f32 = 3.0;
/// Space between the sequences and the profile table.
const BLOCK_GAP: f32 = 38.0;
/// Header row over the profile columns.
const HEADER: f32 = 26.0;
/// Profile cell height and row step.
const PROF_H: f32 = 40.0;
const PROF_STEP: f32 = 46.0;
/// Space under the table for the score line.
const SCORE_BAND: f32 = 44.0;
/// Band between the table and the score line: one bar per column, height is
/// that column's contribution to the score. Wide enough that the bars read as
/// a chart under the table rather than as one more row of cells.
const BAR_BAND: f32 = 46.0;
/// Tallest a column bar can stand.
const BAR_MAX: f32 = 26.0;
/// Clearance between the score line and the foot of the bars.
const BAR_FLOOR: f32 = 18.0;
/// Fraction of a profile column the bar takes up.
const BAR_SHARE: f32 = 0.5;

/// Where everything sits for the current window.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    /// Size of a sequence cell.
    pub cell: Vec2,
    /// Vertical step between sequence rows.
    pub row: f32,
    /// Centre of the first cell of the first row.
    pub first: Vec2,
    /// Centre of the profile's top-left cell.
    pub profile: Vec2,
    /// Size of one profile cell.
    pub profile_cell: Vec2,
    /// Horizontal step between profile columns.
    pub profile_col: f32,
    /// Vertical step between profile rows.
    pub profile_row: f32,
    /// Centre of the score line.
    pub score: Vec2,
    /// Width of one column bar.
    pub bar_width: f32,
    /// Y the bars stand on.
    pub bar_base: f32,
    /// Font size of a sequence letter.
    pub letter: f32,
    /// Font size of a profile count.
    pub digit: f32,
}

impl Layout {
    /// Stacks `rows` sequences of `width` letters over a table `length` wide.
    ///
    /// The stack is 560-odd pixels tall -- three rows, the table, the bar band
    /// and the score -- so it measures the canvas rather than the stage: the
    /// stage has given the footer its share and could not hold it.
    pub fn compute(frame: &Frame, rows: usize, width: usize, length: usize) -> Self {
        let canvas = frame.main;
        let span = (canvas.width() - 280.0).max(240.0);
        let seats = width.max(1) as f32;
        let cell_w = ((span - (seats - 1.0) * GAP) / seats).clamp(26.0, 68.0);
        let cell = Vec2::new(cell_w, cell_w * 0.92);
        let block = rows as f32 * ROW_STEP
            + BLOCK_GAP
            + HEADER
            + BASES.len() as f32 * PROF_STEP
            + BAR_BAND
            + SCORE_BAND;
        let top = canvas.center().y + block * 0.5;
        let run = width.max(1) as f32 * cell_w + (width.max(1) - 1) as f32 * GAP;
        let first = Vec2::new(-run * 0.5 + cell_w * 0.5, top - cell.y * 0.5);
        let table_top = top - rows as f32 * ROW_STEP - BLOCK_GAP - HEADER - PROF_H * 0.5;
        let profile = Vec2::new(
            -(length as f32 * PROF_STEP) * 0.5 + PROF_STEP * 0.5,
            table_top,
        );
        let score =
            Vec2::new(0.0, table_top - BASES.len() as f32 * PROF_STEP - BAR_BAND);
        Self {
            cell,
            row: ROW_STEP,
            first,
            profile,
            profile_cell: Vec2::new(PROF_STEP - 6.0, PROF_H),
            profile_col: PROF_STEP,
            profile_row: PROF_STEP,
            score,
            bar_width: (PROF_STEP - 6.0) * BAR_SHARE,
            bar_base: score.y + BAR_FLOOR,
            letter: (cell_w * 0.38).clamp(13.0, 26.0),
            digit: (PROF_STEP * 0.34).clamp(11.0, 19.0),
        }
    }

    /// Foot of the bar under `column`, in the strip between table and score.
    pub fn bar_at(&self, column: usize) -> Vec2 {
        Vec2::new(self.profile_cell_at(0, column).x, self.bar_base)
    }

    /// Centre of the cell at `slot` of sequence `row`.
    pub fn base_cell(&self, row: usize, slot: usize) -> Vec2 {
        self.first
            + Vec2::new(slot as f32 * (self.cell.x + GAP), -(row as f32) * self.row)
    }

    /// Centre of the profile cell at `column` of base `base`.
    pub fn profile_cell_at(&self, base: usize, column: usize) -> Vec2 {
        self.profile
            + Vec2::new(
                column as f32 * self.profile_col,
                -(base as f32) * self.profile_row,
            )
    }

    /// Centre of the column header above `column`.
    pub fn header_at(&self, column: usize) -> Vec2 {
        self.profile
            + Vec2::new(
                column as f32 * self.profile_col,
                self.profile_cell.y * 0.5 + HEADER * 0.6,
            )
    }

    /// Where the row label of `base` sits, left of the table.
    pub fn row_label_at(&self, base: usize) -> Vec2 {
        let cell = self.profile_cell_at(base, 0);
        Vec2::new(cell.x - self.profile_cell.x * 0.5 - 18.0, cell.y)
    }
}

/// A filled rectangle: a sequence cell or a profile count.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plate {
    /// Cell at `slot` of sequence `row`.
    Sequence {
        /// Sequence index.
        row: usize,
        /// Position in the sequence.
        slot: usize,
    },
    /// Count of `base` in `column`.
    Profile {
        /// Base index, in [`BASES`] order.
        base: usize,
        /// Position inside the window.
        column: usize,
    },
    /// Bar under the table standing for `column`'s contribution to the score.
    Column {
        /// Position inside the window.
        column: usize,
    },
}

/// A text line the clock rewrites.
///
/// The letters, the headers and the names never change once the screen is
/// built, so they carry no marker: a `Part` here means "the sync system owns
/// this line".
#[derive(Component)]
pub enum Part {
    /// The count inside a profile cell.
    Count {
        /// Base index.
        base: usize,
        /// Position inside the window.
        column: usize,
    },
    /// The score line under the table.
    Score,
}

/// One example being searched, plus where it is drawn.
pub struct State {
    trace: MotifTrace,
    example: Example,
    layout: Layout,
    revision: u64,
}

impl State {
    /// Opens the example asked for on the command line, else the first.
    pub fn new(options: &Options) -> Self {
        let example = options
            .example
            .as_deref()
            .and_then(|id| EXAMPLES.iter().find(|entry| entry.id == id).copied())
            .unwrap_or(EXAMPLES[0]);
        Self {
            trace: Example::trace(&example),
            example,
            layout: Layout::compute(
                &Frame::of(Vec2::new(1600.0, 900.0), PAGE),
                example.sequences.len(),
                example.sequences.first().map_or(0, |row| row.len()),
                example.length,
            ),
            revision: 0,
        }
    }

    /// Clamps a tick to the trace.
    fn clamp(&self, tick: usize) -> usize {
        tick.min(self.trace.timeline_len() - 1)
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Motif
    }

    fn speed(&self) -> f32 {
        // One state is one more window scored against the profile: sixty-odd
        // of them at half a second each is a scan, not a slideshow.
        2.0
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn phase(&self, _tick: usize) -> Phase {
        Phase::Search
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let trace = &self.trace;
        let tick = self.clamp(tick);
        let dash = "—";
        let running = match trace.best_by(tick) {
            Some(index) => trace.score(index).to_string(),
            None => dash.to_owned(),
        };
        let current = match trace.index_at(tick) {
            Some(index) => trace.score(index).to_string(),
            None => dash.to_owned(),
        };
        vec![
            format!(
                "{} {} · {} {}",
                COUNT_ROWS.get(lang),
                trace.rows().len(),
                COUNT_LEN.get(lang),
                trace.rows().first().map_or(0, Vec::len)
            ),
            format!(
                "{} {} · {} {}",
                COUNT_WINDOWS.get(lang),
                trace.windows(),
                COUNT_COMBOS.get(lang),
                trace.count()
            ),
            format!("{} {current}", SCORE_HERE.get(lang)),
            format!("{} {running}", SCORE_BEST.get(lang)),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let trace = &self.trace;
        let tick = self.clamp(tick);
        if tick == 0 {
            let combos = format!(
                "{} {}^{} = {}",
                COUNT_COMBOS.get(lang),
                trace.windows(),
                trace.rows().len(),
                trace.count()
            );
            return format!("{}\n{combos}", OPENING.get(lang));
        }
        let Some(index) = trace.index_at(tick) else {
            return OPENING.get(lang).to_owned();
        };
        let starts: Vec<String> =
            trace.starts(index).iter().map(usize::to_string).collect();
        let score = trace.score(index);
        if trace.is_final(tick) {
            let full = trace.rows().len() * trace.length();
            let tail = if score < full {
                COLUMN_OFF.get(lang)
            } else {
                ""
            };
            return format!(
                "{} ({}) · {} {score}/{full}  {tail}",
                ANSWER.get(lang),
                starts.join(" "),
                SCORE.get(lang)
            );
        }
        let running = trace.best_by(tick).map_or(0, |best| trace.score(best));
        format!(
            "{} ({}) · {} {score} · {} {running}",
            WALKING.get(lang),
            starts.join(" "),
            SCORE.get(lang),
            SO_FAR.get(lang)
        )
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
            self.trace.rows().len(),
            self.trace.rows().first().map_or(0, Vec::len),
            self.trace.length(),
        );
        render(ctx, self.layout, &self.trace);
        self.revision += 1;
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl State {
    /// Switches examples, rebuilding the search.
    fn set_example(&mut self, example: Example) {
        if example.id == self.example.id {
            return;
        }
        self.example = example;
        self.trace = Example::trace(&example);
        self.revision += 1;
    }
}

/// Stats labels kept next to the code that prints them.
const COUNT_ROWS: Phrase = Phrase::new("序列", "sequences");
const COUNT_LEN: Phrase = Phrase::new("长度", "length");
const COUNT_WINDOWS: Phrase = Phrase::new("窗口", "windows");
const COUNT_COMBOS: Phrase = Phrase::new("组合", "combinations");
const SCORE_HERE: Phrase = Phrase::new("当前", "now");
const SCORE_BEST: Phrase = Phrase::new("最优", "best");

/// Which face a label is set in.
fn face(mono: bool) -> Face {
    if mono { Face::Mono } else { Face::Ui }
}

/// The baseline of a line given by its vertical middle.
fn line(at: Vec2, mono: bool, size: f32) -> Vec2 {
    Vec2::new(at.x, textgfx::baseline_of_middle(at.y, face(mono), size))
}

/// Spawns one line the sync system fills in later.
fn spawn_text(
    ctx: &mut BuildCtx,
    mono: bool,
    size: f32,
    color: Color,
    anchor: Anchor,
    at: Vec2,
    part: Part,
) {
    Run::new("", face(mono), size, color).draw(
        ctx,
        line(at, mono, size),
        anchor,
        (part, ViewMarker::Motif),
    );
}

/// Spawns a label the sync system never touches.
fn spawn_label(
    ctx: &mut BuildCtx,
    body: &str,
    mono: bool,
    size: f32,
    color: Color,
    anchor: Anchor,
    at: Vec2,
) {
    Run::new(body, face(mono), size, color).draw(
        ctx,
        line(at, mono, size),
        anchor,
        ViewMarker::Motif,
    );
}

/// Spawns the plates, the letters and the table frame.
fn render(ctx: &mut BuildCtx, layout: Layout, trace: &MotifTrace) {
    for row in 0..trace.rows().len() {
        let at = layout.base_cell(row, 0);
        spawn_label(
            ctx,
            &format!("s{}", row + 1),
            true,
            14.0,
            theme::TEXT_DIM,
            Anchor::East,
            Vec2::new(at.x - layout.cell.x * 0.5 - 12.0, at.y),
        );
        for slot in 0..trace.rows()[row].len() {
            let at = layout.base_cell(row, slot);
            ctx.commands.spawn((
                Sprite::from_color(theme::NEUTRAL, layout.cell),
                Transform::from_xyz(at.x, at.y, 0.0),
                Plate::Sequence { row, slot },
                ViewMarker::Motif,
            ));
            spawn_label(
                ctx,
                &String::from(trace.rows()[row][slot] as char),
                true,
                layout.letter,
                theme::TEXT,
                Anchor::Center,
                at,
            );
        }
    }
    for column in 0..trace.length() {
        spawn_label(
            ctx,
            &(column + 1).to_string(),
            true,
            13.0,
            theme::TEXT_DIM,
            Anchor::Center,
            layout.header_at(column),
        );
    }
    for (base, letter) in BASES.iter().enumerate() {
        spawn_label(
            ctx,
            &String::from(*letter as char),
            true,
            layout.digit,
            theme::TEXT_SECONDARY,
            Anchor::East,
            layout.row_label_at(base),
        );
        for column in 0..trace.length() {
            let at = layout.profile_cell_at(base, column);
            ctx.commands.spawn((
                Sprite::from_color(theme::NEUTRAL, layout.profile_cell),
                Transform::from_xyz(at.x, at.y, 0.0),
                Plate::Profile { base, column },
                ViewMarker::Motif,
            ));
            spawn_text(
                ctx,
                true,
                layout.digit,
                theme::TEXT_DIM,
                Anchor::Center,
                at,
                Part::Count { base, column },
            );
        }
    }
    // The score is the sum of the per-column maxima, so it gets the picture a
    // sum deserves: one bar per column, standing on a shelf, the bars adding
    // up to the number printed underneath. WebLogo's grammar -- a column of ink
    // per position -- in our own units: the count, not bits.
    let span = trace.length() as f32 * layout.profile_col;
    let shelf = layout.bar_at(0).x
        + (trace.length().saturating_sub(1)) as f32 * layout.profile_col * 0.5;
    ctx.commands.spawn((
        Sprite::from_color(theme::TEXT_DIM.with_alpha(0.3), Vec2::new(span, 1.2)),
        Transform::from_xyz(shelf, layout.bar_base, 0.0),
        ViewMarker::Motif,
    ));
    for column in 0..trace.length() {
        let at = layout.bar_at(column);
        ctx.commands.spawn((
            Sprite::from_color(theme::WARM, Vec2::new(layout.bar_width, 2.0)),
            Transform::from_xyz(at.x, at.y + 1.0, 0.5),
            Plate::Column { column },
            ViewMarker::Motif,
        ));
    }
    spawn_text(
        ctx,
        false,
        22.0,
        theme::TEXT,
        Anchor::Center,
        layout.score,
        Part::Score,
    );
}

/// Repaints the window highlight, the table and the score line.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<crate::loc::Loc>,
    // Both queries write `Transform`, so they must be disjoint: a plate is
    // never a text line and a text line is never a plate.
    mut plates: Query<(&Plate, &mut Sprite, &mut Transform), Without<Part>>,
    mut parts: Query<
        (&Part, &mut Text2d, &mut TextColor, &mut Transform),
        Without<Plate>,
    >,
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

    let trace = &state.trace;
    let layout = state.layout;
    let index = trace.index_at(tick);
    let starts = index.map(|index| trace.starts(index)).unwrap_or_default();
    let profile = index.map(|index| trace.profile(index)).unwrap_or_default();
    let best = trace.best_by(tick);
    let settled = trace.is_final(tick);

    for (plate, mut sprite, mut transform) in &mut plates {
        if let Plate::Column { column } = plate {
            let tallest = profile
                .get(*column)
                .map_or(0, |row| row.iter().copied().max().unwrap_or(0));
            let rows = trace.rows().len().max(1) as f32;
            let height = (BAR_MAX * tallest as f32 / rows).max(2.0);
            sprite.custom_size = Some(Vec2::new(layout.bar_width, height));
            transform.translation.y = layout.bar_base + height * 0.5;
            sprite.color = if tallest as f32 >= rows {
                theme::MATCH
            } else if tallest > 0 {
                theme::WARM
            } else {
                theme::TEXT_DIM.with_alpha(0.35)
            };
            continue;
        }
        sprite.color = match plate {
            Plate::Sequence { row, slot } => {
                let inside = starts.get(*row).is_some_and(|start| {
                    *slot >= *start && *slot < *start + trace.length()
                });
                let champion = settled
                    && starts.get(*row).is_some_and(|start| {
                        *slot >= *start && *slot < *start + trace.length()
                    });
                if champion {
                    theme::mix(theme::BG, theme::MATCH, 0.34)
                } else if inside {
                    theme::mix(theme::BG, theme::WARM, 0.26)
                } else {
                    theme::mix(theme::BG, theme::NEUTRAL, 0.75)
                }
            }
            Plate::Profile { base, column } => {
                let count = profile
                    .get(*column)
                    .and_then(|row| row.get(*base))
                    .copied()
                    .unwrap_or(0);
                let top = profile.get(*column).is_some_and(|row| {
                    row.iter().copied().max() == Some(count) && count > 0
                });
                if top {
                    theme::mix(theme::BG, theme::WARM, 0.30)
                } else if count > 0 {
                    theme::mix(theme::BG, theme::NEUTRAL, 0.9)
                } else {
                    theme::mix(theme::BG, theme::NEUTRAL, 0.45)
                }
            }
            // Handled above, before the colour match: a bar needs its size and
            // its y as well as its colour.
            Plate::Column { .. } => Color::NONE,
        };
    }

    for (part, mut text, mut color, mut transform) in &mut parts {
        match part {
            // Every label but these two is placed once, at build time: the
            // table does not move, and a mono digit is the same width whatever
            // it says.
            Part::Count { base, column } => {
                let count = profile
                    .get(*column)
                    .and_then(|row| row.get(*base))
                    .copied()
                    .unwrap_or(0);
                let label = count.to_string();
                if text.0 != label {
                    text.0 = label;
                }
                let top = profile.get(*column).is_some_and(|row| {
                    row.iter().copied().max() == Some(count) && count > 0
                });
                *color = TextColor(if top {
                    theme::TEXT
                } else if count > 0 {
                    theme::TEXT_SECONDARY
                } else {
                    theme::TEXT_DIM
                });
            }
            Part::Score => {
                let label = match index {
                    Some(index) => {
                        let score = trace.score(index);
                        match loc.lang {
                            Lang::Zh => format!("{score} {}", SCORE.get(loc.lang)),
                            Lang::En => format!("{} {score}", SCORE.get(loc.lang)),
                        }
                    }
                    None => String::new(),
                };
                if text.0 != label {
                    text.0 = label;
                }
                // Born empty, so its width decides its left edge: the score is
                // centred under the table every frame.
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    line(layout.score, false, 22.0),
                    Anchor::Center,
                    22.0,
                );
                *color = TextColor(if settled && best == index {
                    theme::MATCH
                } else {
                    theme::TEXT
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use helixplay_core::motif::base_index;

    fn frame() -> Frame {
        Frame::of(Vec2::new(1600.0, 900.0), PAGE)
    }

    fn layout() -> Layout {
        Layout::compute(&frame(), 3, 7, 4)
    }

    #[test]
    fn sequence_cells_do_not_overlap() {
        let layout = layout();
        let mut seen = Vec::new();
        for row in 0..3 {
            for slot in 0..7 {
                seen.push(layout.base_cell(row, slot));
            }
        }
        assert_eq!(seen.len(), 21);
        for (index, point) in seen.iter().enumerate() {
            assert!(
                !seen[index + 1..].contains(point),
                "two cells share {point:?}"
            );
        }
    }

    #[test]
    fn the_table_sits_under_the_sequences() {
        let layout = layout();
        let lowest = layout.base_cell(2, 0).y - layout.cell.y * 0.5;
        let highest = layout.header_at(0).y;
        assert!(
            highest < lowest,
            "table {highest} is not below the rows {lowest}"
        );
        assert!(layout.score.y < layout.profile_cell_at(3, 0).y);
        assert!(layout.score.y > frame().main.min.y + SCORE_BAND * 0.5);
    }

    #[test]
    fn the_table_is_centred_on_the_sequences() {
        let layout = layout();
        let left = layout.base_cell(0, 0).x - layout.cell.x * 0.5;
        let right = layout.base_cell(0, 6).x + layout.cell.x * 0.5;
        assert!((left + right).abs() < 0.01);
        let table_left =
            layout.profile_cell_at(0, 0).x - layout.profile_cell.x * 0.5 - 30.0;
        let table_right = layout.profile_cell_at(0, 3).x + layout.profile_cell.x * 0.5;
        assert!((table_left + table_right).abs() < 40.0);
    }

    #[test]
    fn the_grid_fits_the_window() {
        let layout = layout();
        let left = layout.base_cell(0, 0).x - layout.cell.x * 0.5;
        let right = layout.base_cell(0, 6).x + layout.cell.x * 0.5;
        assert!(left > -800.0 && right < 800.0);
        let top = layout.base_cell(0, 0).y + layout.cell.y * 0.5;
        assert!(top < frame().main.max.y);
    }

    /// The stack of three rows, a table and a shelf of bars is 560-odd pixels
    /// tall: taller than the stage, so it measures the canvas and sits in the
    /// middle of it rather than hanging off one end.
    #[test]
    fn the_stack_is_centred_in_the_canvas() {
        let frame = frame();
        let layout = layout();
        let top = layout.base_cell(0, 0).y + layout.cell.y * 0.5;
        let bottom = layout.score.y - SCORE_BAND * 0.5;
        assert!(top <= frame.main.max.y, "the first row crosses the head");
        assert!(
            bottom >= frame.main.min.y,
            "the score line leaves the canvas"
        );
        let middle = (top + bottom) * 0.5;
        assert!(
            (middle - frame.main.center().y).abs() < 30.0,
            "stack centre {middle} is not the canvas centre {}",
            frame.main.center().y
        );
    }

    #[test]
    fn the_bars_sit_between_the_table_and_the_score() {
        let layout = layout();
        let table_bottom = layout.profile_cell_at(3, 0).y - layout.profile_cell.y * 0.5;
        assert!(
            layout.bar_base + BAR_MAX < table_bottom,
            "the tallest bar reaches into the table"
        );
        assert!(
            layout.bar_base > layout.score.y + 8.0,
            "the bars stand on the score line"
        );
        assert!(layout.score.y > frame().main.min.y);
    }

    #[test]
    fn the_bars_add_up_to_the_score() {
        for id in ["motif-clean", "motif-noisy"] {
            let mut state = State::new(&Options::default());
            assert!(state.select_example(id));
            let index = state.trace.index_at(state.timeline_len() - 1).unwrap();
            let sum: usize = state
                .trace
                .profile(index)
                .iter()
                .map(|row| row.iter().copied().max().unwrap_or(0))
                .sum();
            assert_eq!(sum, state.trace.score(index), "{id}");
        }
    }

    #[test]
    fn the_steps_run_from_question_to_answer() {
        let state = State::new(&Options::default());
        let trace = &state.trace;
        assert_eq!(state.timeline_len(), trace.count() + 2);
        for tick in 0..state.timeline_len() {
            assert!(!state.narration(tick, Lang::Zh).is_empty());
            assert!(!state.narration(tick, Lang::En).is_empty());
            assert_eq!(state.stats(tick, Lang::Zh).len(), 4);
        }
    }

    #[test]
    fn both_examples_are_selectable() {
        let mut state = State::new(&Options::default());
        assert_eq!(state.example.id, "motif-clean");
        assert!(state.select_example("motif-noisy"));
        assert_eq!(state.trace.best_score(), 11);
        assert!(!state.select_example("nope"));
        state.next_example();
        assert_eq!(state.example.id, "motif-clean");
    }

    #[test]
    fn the_answer_marks_three_different_windows() {
        let state = State::new(&Options::default());
        let last = state.timeline_len() - 1;
        assert!(state.trace.is_final(last));
        let starts = state.trace.starts(state.trace.index_at(last).unwrap());
        assert_eq!(starts, vec![0, 1, 2]);
    }

    #[test]
    fn a_letter_is_read_off_the_sequence_it_belongs_to() {
        let state = State::new(&Options::default());
        let rows = state.trace.rows();
        assert_eq!(rows.len(), 3);
        assert_eq!(base_index(rows[0][0]), Some(0), "A");
        assert_eq!(base_index(rows[0][1]), Some(3), "T");
    }
}
