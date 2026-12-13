//! Hidden Markov model: the state you cannot see, guessed from the letters.
//!
//! Two states, one observation per column, and a table only two rows tall. The
//! scene is the smallest honest HMM: the reader watches evidence arrive one
//! symbol at a time, sees both hypotheses priced in the same column, and then
//! walks the arrows back to read the decoding.
//!
//! The timeline is columns, not cells. The two states in one column do not
//! depend on each other — each looks only at the column before it — so scoring
//! them on separate ticks would invent an order that is not in the algorithm.

use bevy::prelude::*;
use helixlang::Anchor;

use helixplay_core::hmm::{EXAMPLES, STATES, Stage, Trace, trace};

use crate::cli::Options;
use crate::layout::{Frame, Slot, Template};
use crate::loc::{Lang, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// One band of columns, one row per state: a single picture, so one template.
const PAGE: Template = Template::FigureCaption;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Hmm,
    name: Phrase::new("隐马尔可夫", "Hidden Markov"),
    subtitle: Phrase::new(
        "隐马尔可夫 · 看不见的状态",
        "HMM · the state you cannot see",
    ),
    tagline: Phrase::new(
        "看不见的状态，靠一串证据反推",
        "A hidden state, recovered from a run of evidence",
    ),
    template: PAGE,
    category: crate::scene::Category::Probability,
    aliases: &["hmm", "viterbi", "markov", "hidden-markov"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

const HANDOUT_1: Phrase = Phrase::new(
    "基因组没有标注，只有字母。判断某一段是否为 CpG 岛或基因，像只看点数、猜荷官何时换了灌铅骰子：先假定一组看不见的状态，再问这串字母最可能由哪条状态路径产生。",
    "A genome carries no annotation, only letters. Deciding whether a stretch is a CpG island or a gene is like watching dice rolls and guessing when the dealer switched to a loaded die: assume a set of hidden states and ask which state path most likely produced these letters.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "最直接的做法是计数：G 多则判为 GC 丰富区，CG 多则判为岛。但单个 G 说明不了什么，而状态转换要付代价；阈值法中没有这项代价，边界只能凭经验调整。",
    "The direct approach counts: many G means a GC-rich region, many CG an island. But a single G proves nothing, and switching state has a cost; a threshold has no such cost, so its boundary is set by hand.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "每列保存两个数：读到该位、分别以公平骰子或灌铅骰子结束的最优对数似然。取较大者并记录其来源；由末列回溯，箭头连成的路径即判定结果。数值越接近 0 越好。",
    "Each column keeps two numbers: the best log-likelihood of the prefix ending in the fair die or in the loaded die. Take the larger, record where it came from, and trace back from the last column; the arrows are the call. Values closer to zero are better.",
);

const OPENING_DICE: Phrase = Phrase::new(
    "只看到点数，哪几段换成了灌铅骰子？",
    "Only the rolls are visible: which stretches switched to the loaded die?",
);
const OPENING_CPG: Phrase = Phrase::new(
    "这一段里，岛的起点与终点在哪一格？",
    "Within this stretch, which cells mark the start and end of the island?",
);
const FAIR: Phrase = Phrase::new("公平", "fair");
const LOADED: Phrase = Phrase::new("灌铅", "loaded");
const SHORE: Phrase = Phrase::new("背景", "back");
const ISLAND: Phrase = Phrase::new("岛", "island");

const SYMBOLS: Phrase = Phrase::new("观测", "observations");
const READ: Phrase = Phrase::new("已读", "read");
const COLUMN: Phrase = Phrase::new("列", "column");
const SCORE: Phrase = Phrase::new("得分", "score");
const FROM: Phrase = Phrase::new("来自", "from");
const EITHER: Phrase = Phrase::new("起点各半", "either start");
const RAN: Phrase = Phrase::new("整条路：", "the whole path: ");
const LEGEND: Phrase = Phrase::new(
    "下面那条是判定：回溯时一列一列点亮",
    "the strip below is the verdict, lit column by column on the way back",
);
const DASH: &str = "—";

/// Room above the grid for the observation letters.
const LETTER_PAD: f32 = 26.0;
/// Gap between the two state rows.
const ROW_GAP: f32 = 8.0;
/// Gap between the second row and the verdict strip.
const STRIP_GAP: f32 = 38.0;
/// Height of the verdict strip.
const STRIP: f32 = 24.0;
/// Gap under the strip for the legend.
const LEGEND_GAP: f32 = 30.0;
/// Cap on one cell.
const CELL_MAX: f32 = 104.0;
/// Floor on one cell, so a long sequence still shows a grid.
const CELL_MIN: f32 = 22.0;
/// Space the grid must leave for the row labels.
const LABEL_PAD: f32 = 82.0;

/// Where the grid, its labels and the strip sit for one window size.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    origin: Vec2,
    cell: f32,
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            origin: Vec2::ZERO,
            cell: CELL_MAX,
        }
    }
}

impl Layout {
    /// Centres the band in the stage: letters, two rows, the verdict strip and
    /// its legend, all of it one block.
    ///
    /// The band is as tall as the cells are, and the cells are as wide as the
    /// stage allows, so a twelve-column example and a twenty-three-column one
    /// are the same picture at two densities — and neither one drifts up or
    /// down between examples.
    pub fn compute(frame: &Frame, columns: usize) -> Self {
        let columns = columns.max(1) as f32;
        let room = (frame.main.width() - LABEL_PAD).max(CELL_MIN);
        let cell = (room / columns).clamp(CELL_MIN, CELL_MAX);
        let block = LETTER_PAD + 2.0 * cell + ROW_GAP + STRIP_GAP + STRIP + LEGEND_GAP;
        let width = columns * cell;
        // Centred when the cells are capped and the band is narrower than the
        // stage; pushed off the left margin when a long sequence fills it, so
        // the row labels still have somewhere to hang.
        let left =
            frame.main.min.x + ((frame.main.width() - width) * 0.5).max(LABEL_PAD);
        let top = frame.main.max.y - (frame.main.height() - block).max(0.0) * 0.5;
        Self {
            origin: Vec2::new(left, top - LETTER_PAD),
            cell,
        }
    }

    /// Left edge of the grid.
    fn left(&self) -> f32 {
        self.origin.x
    }

    /// Centre of the cell at `column` and `state`.
    fn cell_center(&self, column: usize, state: usize) -> Vec2 {
        Vec2::new(
            self.origin.x + (column as f32 + 0.5) * self.cell,
            self.origin.y - state as f32 * (self.cell + ROW_GAP) - self.cell * 0.5,
        )
    }

    /// Where the observation letter of `column` hangs.
    fn letter(&self, column: usize) -> Vec2 {
        self.cell_center(column, 0) + Vec2::new(0.0, self.cell * 0.5 + 12.0)
    }

    /// Centre of the verdict square of `column`.
    fn spot(&self, column: usize) -> Vec2 {
        Vec2::new(
            self.origin.x + (column as f32 + 0.5) * self.cell,
            self.origin.y - 2.0 * self.cell - ROW_GAP - STRIP_GAP - STRIP * 0.5,
        )
    }
}

/// One scored cell: a state at one column.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    /// Column the cell belongs to.
    pub column: usize,
    /// Hidden state the cell prices.
    pub state: usize,
}

/// Number written in a cell.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct CellText {
    /// Column the number belongs to.
    pub column: usize,
    /// Hidden state the number prices.
    pub state: usize,
}

/// One observation letter above the grid.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct Letter(pub usize);

/// One square in the verdict strip.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct Spot(pub usize);

/// One of the four arrows into a column.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct Arrow {
    /// Column the arrow points into.
    pub column: usize,
    /// State it leaves.
    pub from: usize,
    /// State it enters.
    pub to: usize,
}

/// The open example, at whatever tick the transport is on.
pub struct State {
    index: usize,
    trace: Trace,
    layout: Layout,
    revision: u64,
}

impl State {
    /// Opens the example asked for, else the first one.
    pub fn new(options: &Options) -> Self {
        let index = options
            .example
            .as_deref()
            .and_then(|id| EXAMPLES.iter().position(|entry| entry.id == id))
            .unwrap_or(0);
        Self {
            index,
            trace: trace(&EXAMPLES[index]),
            layout: Layout::default(),
            revision: 0,
        }
    }

    /// Current example.
    fn example(&self) -> &'static helixplay_core::hmm::Example {
        &EXAMPLES[self.index]
    }

    /// Names of the two states in the active language.
    fn names(&self) -> [Phrase; 2] {
        if self.example().id == "hmm-casino" {
            [FAIR, LOADED]
        } else {
            [SHORE, ISLAND]
        }
    }

    /// Clamps a tick to the trace.
    fn clamp(&self, tick: usize) -> usize {
        tick.min(self.trace.timeline_len() - 1)
    }

    /// Rebuilds after the example changed.
    fn rebuild(&mut self) {
        self.trace = trace(self.example());
        self.revision += 1;
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Hmm
    }

    fn speed(&self) -> f32 {
        // One column is two numbers and one comparison: slower than a grid
        // cell, faster than a tree rearrangement.
        2.0
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn phase(&self, tick: usize) -> Phase {
        match self.trace.stage_at(self.clamp(tick)) {
            Stage::Back(_) | Stage::Done => Phase::Trace,
            Stage::Ask | Stage::Fill(_) => Phase::Fill,
        }
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let tick = self.clamp(tick);
        let filled = self.trace.filled(tick);
        let column = if filled == 0 {
            format!("{} 0", COLUMN.get(lang))
        } else {
            let index = filled - 1;
            format!(
                "{} {}  {:.1} / {:.1}",
                COLUMN.get(lang),
                index + 1,
                self.trace.delta(index, 0).unwrap_or(0.0),
                self.trace.delta(index, 1).unwrap_or(0.0)
            )
        };
        let score = if self.trace.is_final(tick) {
            format!("{:.1}", self.trace.score())
        } else {
            DASH.to_owned()
        };
        vec![
            format!("{} {}", SYMBOLS.get(lang), self.trace.columns()),
            format!("{} {filled}/{}", READ.get(lang), self.trace.columns()),
            column,
            format!("{} {score}", SCORE.get(lang)),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let trace = &self.trace;
        let tick = self.clamp(tick);
        let names = self.names();
        if trace.is_final(tick) {
            return format!("{}{}", RAN.get(lang), summary(trace, names, lang));
        }
        match trace.stage_at(tick) {
            Stage::Ask => {
                let opening = if self.example().id == "hmm-casino" {
                    OPENING_DICE
                } else {
                    OPENING_CPG
                };
                format!("{} {}", opening.get(lang), trace.example().question)
            }
            Stage::Fill(column) => {
                let symbol = trace.symbols()[column] as char;
                let (best, other) = (trace.best(column), 1 - trace.best(column));
                let best_line = |state: usize| {
                    let score = trace.delta(column, state).unwrap_or(0.0);
                    if column == 0 {
                        format!(
                            "{} {:.1}（{}）",
                            names[state].get(lang),
                            score,
                            EITHER.get(lang)
                        )
                    } else {
                        format!(
                            "{} {:.1}（{} {}）",
                            names[state].get(lang),
                            score,
                            FROM.get(lang),
                            names[trace.from(column, state)].get(lang)
                        )
                    }
                };
                match lang {
                    Lang::Zh => format!(
                        "第 {} 位 {symbol}：{}；{} → {}",
                        column + 1,
                        best_line(best),
                        best_line(other),
                        names[best].get(lang)
                    ),
                    Lang::En => format!(
                        "column {} {symbol}: {}; {} -> {}",
                        column + 1,
                        best_line(best),
                        best_line(other),
                        names[best].get(lang)
                    ),
                }
            }
            Stage::Back(column) => {
                let state = trace.path()[column];
                let source = if column == 0 {
                    EITHER.get(lang).to_owned()
                } else {
                    names[trace.path()[column - 1]].get(lang).to_owned()
                };
                match lang {
                    Lang::Zh => format!(
                        "回溯：第 {} 列判给 {}，来自 {}",
                        column + 1,
                        names[state].get(lang),
                        source
                    ),
                    Lang::En => format!(
                        "walk back: column {} goes to {}, from {}",
                        column + 1,
                        names[state].get(lang),
                        source
                    ),
                }
            }
            Stage::Done => format!("{}{}", RAN.get(lang), summary(trace, names, lang)),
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
        let frame = Frame::of(ctx.window, PAGE);
        self.layout = Layout::compute(&frame, self.trace.columns());
        render(ctx, self.layout, &self.trace, self.names());
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// One run of a state in the decoding: `公平 1–5`.
fn runs(trace: &Trace) -> Vec<(usize, usize, usize)> {
    let mut out: Vec<(usize, usize, usize)> = Vec::new();
    for (column, state) in trace.path().iter().enumerate() {
        match out.last_mut() {
            Some((held, _, length)) if *held == *state => *length += 1,
            _ => out.push((*state, column, 1)),
        }
    }
    out
}

/// The decoded path as one sentence.
fn summary(trace: &Trace, names: [Phrase; 2], lang: Lang) -> String {
    let runs = runs(trace);
    let parts: Vec<String> = runs
        .iter()
        .map(|(state, start, length)| {
            format!(
                "{} {}-{}",
                names[*state].get(lang),
                start + 1,
                start + length
            )
        })
        .collect();
    match lang {
        Lang::Zh => format!(
            "{}；{} {:.1}",
            parts.join("，"),
            SCORE.get(lang),
            trace.score()
        ),
        Lang::En => format!(
            "{}; {} {:.1}",
            parts.join(", "),
            SCORE.get(lang),
            trace.score()
        ),
    }
}

/// Spawns the grid, the letters, the arrows and the strip.
fn render(ctx: &mut BuildCtx, layout: Layout, trace: &Trace, names: [Phrase; 2]) {
    let lang = ctx.lang;
    let columns = trace.columns();
    let cell_font = (layout.cell * 0.22).clamp(11.0, 18.0);

    for (state, name) in names.iter().enumerate() {
        let middle = layout.cell_center(0, state).y;
        Run::new(name.get(lang), Face::Ui, 14.0, state_colour(state)).draw(
            ctx,
            Vec2::new(
                layout.left() - 14.0,
                textgfx::baseline_of_middle(middle, Face::Ui, 14.0),
            ),
            Anchor::East,
            ViewMarker::Hmm,
        );
    }

    for column in 0..columns {
        for state in 0..STATES {
            let at = layout.cell_center(column, state);
            ctx.commands.spawn((
                Sprite::from_color(Color::NONE, Vec2::splat(layout.cell - 14.0)),
                Transform::from_xyz(at.x, at.y, 0.4),
                Cell { column, state },
                ViewMarker::Hmm,
            ));
            Run::new("", Face::Mono, cell_font, theme::TEXT).draw(
                ctx,
                Vec2::new(
                    at.x,
                    textgfx::baseline_of_middle(at.y, Face::Mono, cell_font),
                ),
                Anchor::Center,
                (CellText { column, state }, ViewMarker::Hmm),
            );
        }

        let symbol = trace.symbols()[column] as char;
        let at = layout.letter(column);
        Run::new(
            &symbol.to_string(),
            Face::Mono,
            16.0,
            symbol_colour(trace.symbols()[column]),
        )
        .draw(
            ctx,
            Vec2::new(at.x, textgfx::baseline_of_middle(at.y, Face::Mono, 16.0)),
            Anchor::Center,
            (Letter(column), ViewMarker::Hmm),
        );

        let spot = layout.spot(column);
        let side = Vec2::new(layout.cell * 0.62, STRIP);
        ctx.commands.spawn((
            Sprite::from_color(Color::srgba(1.0, 1.0, 1.0, 0.06), side),
            Transform::from_xyz(spot.x, spot.y, 0.45),
            ViewMarker::Hmm,
        ));
        ctx.commands.spawn((
            Sprite::from_color(Color::NONE, side),
            Transform::from_xyz(spot.x, spot.y, 0.55),
            Spot(column),
            ViewMarker::Hmm,
        ));
    }

    // Four arrows into every column, from both states of the one before it.
    for column in 1..columns {
        for from in 0..STATES {
            for to in 0..STATES {
                let start = layout.cell_center(column - 1, from);
                let end = layout.cell_center(column, to);
                let delta = end - start;
                let unit = delta.normalize_or_zero();
                let trim = layout.cell * 0.42;
                let (sprite, transform) = bar_bundle(
                    start + unit * trim,
                    end - unit * trim,
                    2.0,
                    Color::NONE,
                    0.8,
                );
                ctx.commands.spawn((
                    sprite,
                    transform,
                    Arrow { column, from, to },
                    ViewMarker::Hmm,
                ));
            }
        }
    }

    let legend = layout.spot(0) - Vec2::new(layout.cell * 0.5, 26.0);
    Run::new(LEGEND.get(lang), Face::Ui, 12.5, theme::TEXT_DIM).draw(
        ctx,
        Vec2::new(
            legend.x,
            textgfx::baseline_of_middle(legend.y, Face::Ui, 12.5),
        ),
        Anchor::West,
        ViewMarker::Hmm,
    );
}

/// Builds the bundle for one straight run between two points.
fn bar_bundle(
    from: Vec2,
    to: Vec2,
    thick: f32,
    colour: Color,
    z: f32,
) -> (Sprite, Transform) {
    let delta = to - from;
    let length = delta.length().max(0.1);
    (
        Sprite::from_color(colour, Vec2::new(length, thick)),
        Transform::from_xyz((from.x + to.x) * 0.5, (from.y + to.y) * 0.5, z)
            .with_rotation(Quat::from_rotation_z(delta.y.atan2(delta.x))),
    )
}

/// Colour of a hidden state: blue for the first, amber for the second.
fn state_colour(state: usize) -> Color {
    if state == 0 {
        theme::ACCENT
    } else {
        theme::WARM
    }
}

/// Colour of one observation: bases keep the wheel's palette, faces stay grey.
fn symbol_colour(symbol: u8) -> Color {
    match symbol {
        b'T' | b'U' => theme::BASE_COLORS[0],
        b'C' => theme::BASE_COLORS[1],
        b'A' => theme::BASE_COLORS[2],
        b'G' => theme::BASE_COLORS[3],
        _ => theme::TEXT_SECONDARY,
    }
}

/// Repaints the cells, arrows, strip and letters for the current tick.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<crate::loc::Loc>,
    mut cells: Query<(&Cell, &mut Sprite), (Without<Arrow>, Without<Spot>)>,
    mut numbers: Query<
        (&CellText, &mut Text2d, &mut TextColor, &mut Transform),
        Without<Letter>,
    >,
    mut arrows: Query<(&Arrow, &mut Sprite), (Without<Cell>, Without<Spot>)>,
    mut spots: Query<(&Spot, &mut Sprite), (Without<Cell>, Without<Arrow>)>,
    mut letters: Query<(&Letter, &mut TextColor), Without<CellText>>,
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
    let stage = trace.stage_at(tick);
    let filled = trace.filled(tick);
    let current = match stage {
        Stage::Fill(column) => Some(column),
        _ => None,
    };
    let walked = match stage {
        Stage::Back(column) => Some(column),
        Stage::Done => Some(0),
        _ => None,
    };
    let final_tick = trace.is_final(tick);
    let path = trace.path();

    for (cell, mut sprite) in &mut cells {
        let value = if cell.column < filled {
            trace.delta(cell.column, cell.state)
        } else {
            None
        };
        sprite.color = match (value, current == Some(cell.column)) {
            (None, _) => Color::NONE,
            (Some(_), true) => Color::srgba(1.0, 1.0, 1.0, 0.10),
            (Some(_), false) => Color::srgba(1.0, 1.0, 1.0, 0.035),
        };
    }

    let cell_font = (state.layout.cell * 0.22).clamp(11.0, 18.0);
    for (cell, mut text, mut colour, mut transform) in &mut numbers {
        let line = if cell.column < filled {
            format!("{:.1}", trace.delta(cell.column, cell.state).unwrap_or(0.0))
        } else {
            String::new()
        };
        if text.0 != line {
            text.0 = line;
        }
        // Centred, and born empty: an empty run measures zero wide, so the
        // digits have to be put back on the cell's middle every time.
        let at = state.layout.cell_center(cell.column, cell.state);
        textgfx::place(
            &mut transform,
            &text.0,
            Face::Mono,
            Vec2::new(
                at.x,
                textgfx::baseline_of_middle(at.y, Face::Mono, cell_font),
            ),
            Anchor::Center,
            cell_font,
        );
        *colour = TextColor(
            if final_tick && path.get(cell.column) == Some(&cell.state) {
                state_colour(cell.state)
            } else if current == Some(cell.column) {
                theme::TEXT
            } else {
                theme::TEXT_DIM
            },
        );
    }

    for (arrow, mut sprite) in &mut arrows {
        let on_path = path.get(arrow.column) == Some(&arrow.to)
            && path.get(arrow.column - 1) == Some(&arrow.from);
        let walked_yet = walked.is_some_and(|from| arrow.column >= from);
        sprite.color = if walked_yet && on_path {
            theme::MATCH.with_alpha(0.85)
        } else if current == Some(arrow.column)
            && trace.from(arrow.column, arrow.to) == arrow.from
        {
            theme::TEXT.with_alpha(0.80)
        } else {
            Color::NONE
        };
    }

    for (spot, mut sprite) in &mut spots {
        let decided = walked.is_some_and(|from| spot.0 >= from);
        sprite.color = if decided {
            state_colour(path[spot.0]).with_alpha(0.9)
        } else {
            Color::NONE
        };
    }

    for (letter, mut colour) in &mut letters {
        *colour = TextColor(if current == Some(letter.0) {
            theme::TEXT
        } else if letter.0 < filled {
            symbol_colour(trace.symbols()[letter.0])
        } else {
            theme::TEXT_DIM
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Options;

    fn demo(scene: Option<&str>) -> Demo {
        Demo::new(&Options {
            scene: scene.map(str::to_owned),
            ..Default::default()
        })
    }

    #[test]
    fn the_screen_opens_on_the_dice() {
        let demo = demo(Some("hmm"));
        assert_eq!(demo.scene(), Scene::Hmm);
        assert_eq!(demo.timeline_len(), 25);
        assert!(demo.subtitle(Lang::Zh).contains("骰子"));
    }

    #[test]
    fn the_first_column_names_both_hypotheses_and_the_walk_back_names_the_judgement() {
        let demo = demo(Some("hmm"));
        let first = demo.narration(0, Lang::Zh);
        assert!(first.contains("换"), "{first}");

        let column = demo.narration(1, Lang::Zh);
        assert!(
            column.contains("公平") && column.contains("灌铅"),
            "{column}"
        );

        let back = demo.narration(13, Lang::Zh);
        assert!(back.contains("回溯"), "{back}");

        let last = demo.narration(24, Lang::Zh);
        assert!(last.contains("整条路"), "{last}");
    }

    #[test]
    fn the_panel_counts_columns_and_shows_the_score_only_when_the_walk_is_over() {
        let demo = demo(Some("hmm"));
        let first = demo.stats(0, Lang::Zh);
        assert_eq!(first[1], "已读 0/12");
        assert!(first[3].ends_with('—'), "{}", first[3]);

        let last = demo.stats(24, Lang::Zh);
        assert_eq!(last[1], "已读 12/12");
        assert!(last[3].starts_with("得分 "), "{}", last[3]);
        assert!(!last[3].contains('—'), "{}", last[3]);
    }

    #[test]
    fn the_second_example_is_the_island() {
        let demo = Demo::new(&Options {
            example: Some("hmm-cpg".to_owned()),
            ..Default::default()
        });
        assert_eq!(demo.scene(), Scene::Hmm);
        assert_eq!(demo.timeline_len(), 47);
        assert!(demo.subtitle(Lang::Zh).contains("CpG"));
        let last = demo.narration(46, Lang::Zh);
        assert!(last.contains("岛 9-18"), "{last}");
    }

    /// Every column has to stay inside the stage and clear of the footer, at
    /// both the narrowest and the widest example.
    #[test]
    fn the_band_fits_the_stage() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        for columns in [12, 23] {
            let layout = Layout::compute(&frame, columns);
            let last = layout.cell_center(columns - 1, 1);
            assert!(last.x < frame.main.max.x, "{columns}: {last:?}");
            assert!(layout.left() > frame.main.min.x, "{columns}");
            // The legend under the strip is the band's last line.
            assert!(layout.spot(0).y - 26.0 > frame.foot.strip, "{columns}");
            // The letters are the first, under the top of the safe area.
            assert!(layout.letter(0).y < frame.main.max.y, "{columns}");
            // The row label hangs to the left of the first cell, inside the
            // safe area and clear of the cell it names.
            let label = textgfx::width("公平", Face::Ui, 14.0);
            assert!(
                layout.left() - 14.0 - label > frame.safe.min.x,
                "{columns}: {}",
                layout.left()
            );
        }
        // Both examples put the band at the same height: the picture does not
        // jump when E is pressed.
        let twelve = Layout::compute(&frame, 12);
        let twenty_three = Layout::compute(&frame, 23);
        let mid = |layout: &Layout| (layout.letter(0).y + layout.spot(0).y) * 0.5;
        assert!((mid(&twelve) - mid(&twenty_three)).abs() < 40.0);
    }

    #[test]
    fn one_run_of_the_second_state_is_reported_with_one_based_bounds() {
        let trace = trace(&EXAMPLES[0]);
        let runs = runs(&trace);
        assert_eq!(runs, vec![(0, 0, 5), (1, 5, 7)]);
        let text = summary(&trace, [FAIR, LOADED], Lang::Zh);
        assert!(text.contains("公平 1-5"), "{text}");
        assert!(text.contains("灌铅 6-12"), "{text}");
    }
}
