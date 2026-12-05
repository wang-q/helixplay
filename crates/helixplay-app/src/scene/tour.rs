//! Manhattan tourist: the richest path across a weighted grid.
//!
//! A tourist walks from the top-left corner to the bottom-right one, moving
//! only east and south, and collects the weight of every street segment used.
//! The trace comes from `helixplay_core::tour`; this file replays it, explains
//! each vertex, and draws the grid.

use bevy::prelude::*;
use helixplay_core::tour::{EXAMPLES, TourFrom, TourTrace};
use helixsvg::Anchor;

use crate::cli::Options;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// The grid is the picture: it takes the whole canvas.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Tour,
    name: Phrase::new("曼哈顿游客", "Manhattan tourist"),
    subtitle: Phrase::new("曼哈顿游客 · 取最大", "Manhattan tourist · max path"),
    tagline: Phrase::new(
        "网格上的最长路：贪心只比较相邻一步",
        "Longest path on a grid: greedy compares one step at a time",
    ),
    template: crate::layout::Template::Figure,
    category: crate::scene::Category::Basics,
    aliases: &["tour", "mtp", "manhattan"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// Grid size row.
const GRID: Phrase = Phrase::new("网格", "grid");
/// Optimal total.
const BEST: Phrase = Phrase::new("最优", "best");
/// Largest-edge-first total.
const GREEDY: Phrase = Phrase::new("贪心", "greedy");
/// How much of the grid is filled.
const FILLED: Phrase = Phrase::new("已填", "filled");
/// Candidate from above.
const UP: Phrase = Phrase::new("上", "up");
/// Candidate from the left.
const LEFT: Phrase = Phrase::new("左", "left");
/// Traceback marker.
const BACK: Phrase = Phrase::new("回溯", "backtrack");
/// The source vertex.
const START: Phrase = Phrase::new(
    "起点：0 分，从这里只能向东或向南",
    "source: zero points; from here only east or south",
);
/// The question the screen answers, said before any vertex is scored.
const OPENING: Phrase = Phrase::new(
    "每个路口最多能捡多少？只取决于上方与左方两个来源",
    "The most collectable at each corner? It depends only on the two neighbours above and left",
);
/// Closing sentence.
const DONE: Phrase = Phrase::new(
    "回到起点：这条路线拿到的景点最多",
    "back at the source: this route collects the most attractions",
);

const HANDOUT_1: Phrase = Phrase::new(
    "从左上走到右下，只允许向东或向南。格中的数不是最短距离，而是到达该格时最多能取得多少：S[i][j] = max(上邻 + 南向街道, 左邻 + 东向街道)。",
    "Walk from the top left to the bottom right, east or south only. The number in a cell is not a shortest distance but the most that can be collected on the way: S[i][j] = max(above + south street, left + east street).",
);
const HANDOUT_2: Phrase = Phrase::new(
    "暖色实线为回溯得到的最优路径，红色虚线为贪心路径——每步只选当前较大的街道。贪心在起点取得 8 分，此后无法再取得下方的两个 5。",
    "The warm line is the traceback of the optimum; the red dashed line is greedy, which takes the larger street at each step. Greedy collects 8 at the start and never reaches the two 5s below.",
);

/// Where the same grid shows up again, so three screens read as one idea.
const HANDOUT_3: Phrase = Phrase::new(
    "这张网格在后续出现两次：编辑距离与序列比对把边上的数字换成 +1 或 -1，网格与走法不变。",
    "The same grid returns twice: edit distance and alignment replace the street numbers with +1 and -1, and the grid and the walks are unchanged.",
);

/// Tourist state: which grid, its trace, and where the grid sits.
pub struct State {
    index: usize,
    trace: TourTrace,
    layout: TourLayout,
    revision: u64,
}

impl State {
    /// Builds the first example for the command line.
    pub fn new(_options: &Options) -> Self {
        Self {
            index: 0,
            trace: EXAMPLES[0].trace(),
            layout: TourLayout::default(),
            revision: 0,
        }
    }

    /// Current example.
    fn example(&self) -> &'static helixplay_core::tour::TourExample {
        &EXAMPLES[self.index]
    }

    /// Rebuilds the trace after the example changed.
    fn rebuild(&mut self) {
        self.trace = self.example().trace();
        self.revision += 1;
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Tour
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
        let trace = &self.trace;
        let fill = trace.fill_steps();
        let (row, col) = if tick < fill {
            trace.cell_of(tick).unwrap_or((0, 0))
        } else {
            (trace.rows - 1, trace.cols - 1)
        };
        vec![
            format!("{} {}×{}", GRID.get(lang), trace.rows, trace.cols),
            format!("S[{row}][{col}] = {}", trace.value(row, col)),
            format!("{} {}", BEST.get(lang), trace.best_score),
            format!("{} {}", GREEDY.get(lang), trace.greedy_score),
            format!("{} {}/{}", FILLED.get(lang), (tick + 1).min(fill), fill),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let trace = &self.trace;
        let fill = trace.fill_steps();
        if tick < fill {
            if tick == 0 {
                return OPENING.get(lang).to_owned();
            }
            let Some(step) = trace.steps.get(tick) else {
                return String::new();
            };
            let mut options = Vec::new();
            if let Some(up) = step.up {
                let edge = trace.south[(step.row - 1) * trace.cols + step.col];
                options.push(format!("{} {}+{}={up}", UP.get(lang), up - edge, edge));
            }
            if let Some(left) = step.left {
                let edge = trace.east[step.row * (trace.cols - 1) + step.col - 1];
                options.push(format!(
                    "{} {}+{}={left}",
                    LEFT.get(lang),
                    left - edge,
                    edge
                ));
            }
            let direction = match step.from {
                TourFrom::Up => UP.get(lang),
                TourFrom::Left => LEFT.get(lang),
                TourFrom::Start => START.get(lang),
            };
            return format!(
                "S[{}][{}]  max({}) = {}（{}）",
                step.row,
                step.col,
                options.join(" · "),
                step.value,
                direction
            );
        }
        if tick + 1 >= trace.timeline_len() {
            return format!(
                "{}   {} {} · {} {}",
                DONE.get(lang),
                BEST.get(lang),
                trace.best_score,
                GREEDY.get(lang),
                trace.greedy_score
            );
        }
        let revealed = trace.revealed_path(tick);
        let Some(&(row, col)) = revealed.last() else {
            return String::new();
        };
        match trace.from_of(row, col) {
            TourFrom::Start => {
                format!("{}  ({row},{col})  {}", BACK.get(lang), START.get(lang))
            }
            TourFrom::Up => format!(
                "{}  ({row},{col})  ← {}（+{}）",
                BACK.get(lang),
                UP.get(lang),
                trace.value(row, col) - trace.value(row - 1, col)
            ),
            TourFrom::Left => format!(
                "{}  ({row},{col})  ← {}（+{}）",
                BACK.get(lang),
                LEFT.get(lang),
                trace.value(row, col) - trace.value(row, col - 1)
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
        self.layout = TourLayout::compute(
            &Frame::of(ctx.window, PAGE),
            self.trace.rows,
            self.trace.cols,
        );
        render(ctx, &self.trace, self.layout);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Geometry of the tourist scene: a grid of vertices joined by streets.
#[derive(Clone, Copy, Debug)]
pub struct TourLayout {
    /// Distance between neighbouring vertices.
    pub step: f32,
    /// Centre of the source vertex.
    pub source: Vec2,
}

impl Default for TourLayout {
    fn default() -> Self {
        Self::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE), 3, 3)
    }
}

impl TourLayout {
    /// Centres the grid in the frame's canvas.
    ///
    /// `step` is capped by the canvas — width as well as height, with room under
    /// the last row for its street weights — so the whole grid stays inside it.
    pub fn compute(frame: &Frame, rows: usize, cols: usize) -> Self {
        let canvas = frame.main;
        let rows = rows.max(1);
        let cols = cols.max(1);
        let step = (canvas.width() / (cols - 1).max(1) as f32)
            .min(canvas.height() / ((rows - 1) as f32 + 0.36))
            .clamp(64.0, 200.0);
        let grid_h = step * (rows - 1) as f32;
        Self {
            step,
            source: Vec2::new(
                canvas.center().x - step * (cols - 1) as f32 * 0.5,
                canvas.center().y + grid_h * 0.5,
            ),
        }
    }

    /// Size of the score written inside a vertex box.
    pub fn score_text(&self) -> f32 {
        (self.vertex_size() * 0.38).clamp(10.0, 17.0)
    }

    /// Size of a street weight.
    pub fn label_text(&self) -> f32 {
        (self.step * 0.12).clamp(9.0, 13.0)
    }

    /// Baseline of the score in vertex `(row, col)`.
    pub fn score_line(&self, row: usize, col: usize) -> f32 {
        textgfx::baseline_of_middle(
            self.vertex(row, col).y,
            Face::Mono,
            self.score_text(),
        )
    }

    /// Centre of vertex `(row, col)`.
    pub fn vertex(&self, row: usize, col: usize) -> Vec2 {
        Vec2::new(
            self.source.x + col as f32 * self.step,
            self.source.y - row as f32 * self.step,
        )
    }

    /// Side length of the score box at a vertex.
    pub fn vertex_size(&self) -> f32 {
        (self.step * 0.34).clamp(26.0, 56.0)
    }

    /// Where the weight of the eastbound street out of `(row, col)` sits.
    pub fn east_label(&self, row: usize, col: usize) -> Vec2 {
        let from = self.vertex(row, col);
        Vec2::new(from.x + self.step * 0.5, from.y + self.step * 0.11)
    }

    /// Where the weight of the southbound street out of `(row, col)` sits.
    pub fn south_label(&self, row: usize, col: usize) -> Vec2 {
        let from = self.vertex(row, col);
        Vec2::new(from.x + self.step * 0.11, from.y - self.step * 0.5)
    }
}

/// A vertex box.
#[derive(Component)]
pub enum Shape {
    /// Score box at `(row, col)`.
    Vertex(usize, usize),
}

/// A text element of the tourist scene.
#[derive(Component, Clone, Copy)]
pub enum Part {
    /// Score written into a vertex.
    Score(usize, usize),
    /// Weight of the eastbound street out of `(row, col)`.
    East(usize, usize),
    /// Weight of the southbound street out of `(row, col)`.
    South(usize, usize),
}

/// Colour of a vertex the fill phase has not reached.
const UNFILLED: Color = Color::srgb(0.045, 0.055, 0.072);
/// Faint colour for the candidates that lost.
const LOSER: Color = Color::srgba(0.45, 0.85, 1.0, 0.16);
/// Faint colour for the greedy route, drawn as dashes for comparison.
const GREEDY_ROUTE: Color = Color::srgb(1.0, 0.36, 0.30);
/// Street colour under the boxes.
const STREET: Color = Color::srgba(0.50, 0.55, 0.65, 0.28);

/// Spawns every entity of the tourist scene.
///
/// Street weights hang off the middle of a street, score boxes are centred on
/// their vertex; both are placed by a baseline, so a weight and a score at
/// different sizes still sit on the line they were given.
fn render(ctx: &mut BuildCtx, trace: &TourTrace, layout: TourLayout) {
    let box_size = layout.vertex_size();
    let score_font = layout.score_text();
    let label_font = layout.label_text();

    for row in 0..trace.rows {
        for col in 0..trace.cols.saturating_sub(1) {
            let from = layout.vertex(row, col);
            ctx.commands.spawn((
                Sprite::from_color(STREET, Vec2::new(layout.step, 2.0)),
                Transform::from_xyz(from.x + layout.step * 0.5, from.y, 0.0),
                ViewMarker::Tour,
            ));
            let at = layout.east_label(row, col);
            Run::new(
                &trace.east[row * (trace.cols - 1) + col].to_string(),
                Face::Mono,
                label_font,
                theme::TEXT_DIM,
            )
            .draw(
                ctx,
                Vec2::new(
                    at.x,
                    textgfx::baseline_of_middle(at.y, Face::Mono, label_font),
                ),
                Anchor::Center,
                (Part::East(row, col), ViewMarker::Tour),
            );
        }
    }
    for row in 0..trace.rows.saturating_sub(1) {
        for col in 0..trace.cols {
            let from = layout.vertex(row, col);
            ctx.commands.spawn((
                Sprite::from_color(STREET, Vec2::new(2.0, layout.step)),
                Transform::from_xyz(from.x, from.y - layout.step * 0.5, 0.0),
                ViewMarker::Tour,
            ));
            let at = layout.south_label(row, col);
            Run::new(
                &trace.south[row * trace.cols + col].to_string(),
                Face::Mono,
                label_font,
                theme::TEXT_DIM,
            )
            .draw(
                ctx,
                Vec2::new(
                    at.x,
                    textgfx::baseline_of_middle(at.y, Face::Mono, label_font),
                ),
                Anchor::Center,
                (Part::South(row, col), ViewMarker::Tour),
            );
        }
    }

    for row in 0..trace.rows {
        for col in 0..trace.cols {
            let center = layout.vertex(row, col);
            ctx.commands.spawn((
                Sprite::from_color(UNFILLED, Vec2::splat(box_size)),
                Transform::from_xyz(center.x, center.y, 1.0),
                Shape::Vertex(row, col),
                ViewMarker::Tour,
            ));
            Run::new("", Face::Mono, score_font, theme::TEXT).draw(
                ctx,
                Vec2::new(center.x, layout.score_line(row, col)),
                Anchor::Center,
                (Part::Score(row, col), ViewMarker::Tour),
            );
        }
    }
}

/// Repaints scores, highlights the chosen street and draws both routes.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    mut gizmos: Gizmos,
    mut shapes: Query<(&Shape, &mut Sprite)>,
    mut parts: Query<(&Part, &mut Text2d, &mut TextColor, &mut Transform)>,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let trace = &state.trace;
    let layout = state.layout;
    let tick = playback.tick();
    let fill = trace.fill_steps();
    let span = trace.best_score.max(1);
    let active_step = if tick < fill {
        trace.steps.get(tick)
    } else {
        None
    };
    let revealed = trace.revealed_path(tick);
    let current = if tick < fill {
        trace.cell_of(tick)
    } else {
        revealed.last().copied()
    };

    for (shape, mut sprite) in &mut shapes {
        let Shape::Vertex(row, col) = *shape;
        let filled = trace.step_of(row, col) <= tick;
        sprite.color = if filled {
            theme::score_color(trace.value(row, col), span)
        } else {
            UNFILLED
        };
    }

    for (part, mut text, mut color, mut transform) in &mut parts {
        match *part {
            Part::Score(row, col) => {
                let filled = trace.step_of(row, col) <= tick;
                let wanted = if filled {
                    trace.value(row, col).to_string()
                } else {
                    String::new()
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                // A score starts as an empty run, which measures zero wide; the
                // centre has to be recomputed once the number is in.
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(layout.vertex(row, col).x, layout.score_line(row, col)),
                    Anchor::Center,
                    layout.score_text(),
                );
                let tone = if !filled {
                    theme::TEXT_DIM
                } else if Some((row, col)) == current {
                    theme::WARM
                } else {
                    theme::TEXT
                };
                if color.0 != tone {
                    color.0 = tone;
                }
            }
            Part::East(row, col) | Part::South(row, col) => {
                let weight = match *part {
                    Part::East(row, col) => trace.east[row * (trace.cols - 1) + col],
                    _ => trace.south[row * trace.cols + col],
                };
                let chosen = match (active_step, *part) {
                    (Some(step), Part::East(row, col)) => {
                        step.from == TourFrom::Left
                            && step.row == row
                            && step.col == col + 1
                    }
                    (Some(step), Part::South(row, col)) => {
                        step.from == TourFrom::Up
                            && step.row == row + 1
                            && step.col == col
                    }
                    _ => false,
                };
                let tone = if chosen {
                    theme::WARM
                } else if weight < 0 {
                    theme::MISS
                } else {
                    theme::TEXT_DIM
                };
                if color.0 != tone {
                    color.0 = tone;
                }
            }
        }
    }

    // Greedy first, so the optimal route is drawn on top of it. The greedy
    // route is dashed: where both routes share a street the solid line wins,
    // and the dashes say "the walk the greedy tourist would have taken".
    if tick >= fill {
        for pair in trace.greedy.windows(2) {
            let from = layout.vertex(pair[0].0, pair[0].1);
            let to = layout.vertex(pair[1].0, pair[1].1);
            for dash in 0..3 {
                let start = from.lerp(to, dash as f32 * 0.32);
                let end = from.lerp(to, dash as f32 * 0.32 + 0.18);
                gizmos.line_2d(start, end, GREEDY_ROUTE);
            }
        }
        for pair in revealed.windows(2) {
            gizmos.line_2d(
                layout.vertex(pair[0].0, pair[0].1),
                layout.vertex(pair[1].0, pair[1].1),
                theme::WARM,
            );
        }
    }

    // The two candidates of the vertex being filled: the loser stays faint,
    // the winner becomes an arrowhead.
    if tick < fill
        && let Some(step) = active_step
    {
        let center = layout.vertex(step.row, step.col);
        if step.up.is_some() {
            let start = layout.vertex(step.row - 1, step.col);
            if step.from == TourFrom::Up {
                gizmos.arrow_2d(start, center, theme::ACCENT);
            } else {
                gizmos.line_2d(start, center, LOSER);
            }
        }
        if step.left.is_some() {
            let start = layout.vertex(step.row, step.col - 1);
            if step.from == TourFrom::Left {
                gizmos.arrow_2d(start, center, theme::ACCENT);
            } else {
                gizmos.line_2d(start, center, LOSER);
            }
        }
    }

    if let Some((row, col)) = current {
        gizmos
            .circle_2d(
                layout.vertex(row, col),
                layout.vertex_size() * 0.62,
                theme::WARM,
            )
            .resolution(24);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Options;

    fn demo() -> Demo {
        Demo::new(&Options {
            scene: Some("tour".to_owned()),
            ..Default::default()
        })
    }

    #[test]
    fn the_panel_compares_the_optimum_with_greedy() {
        let demo = demo();
        let lines = demo.stats(0, Lang::En);
        assert_eq!(lines.len(), 5);
        assert_eq!(lines[0], "grid 3×3");
        assert_eq!(lines[2], "best 10");
        assert_eq!(lines[3], "greedy 8");
        assert_eq!(lines[4], "filled 1/9");
    }

    #[test]
    fn the_line_shows_both_streets_and_the_final_comparison() {
        let demo = demo();
        assert_eq!(demo.narration(0, Lang::Zh), OPENING.zh());
        // Vertex (1,1): from above 8-6=2, from the left 0+5=5.
        let fill = demo.narration(4, Lang::Zh);
        assert!(fill.contains("S[1][1]"), "{fill}");
        assert!(fill.contains('5'), "{fill}");
        let last = demo.narration(demo.timeline_len() - 1, Lang::Zh);
        assert!(last.contains("最优 10"), "{last}");
        assert!(last.contains("贪心 8"), "{last}");
    }

    fn frame() -> Frame {
        Frame::of(Vec2::new(1600.0, 900.0), PAGE)
    }

    #[test]
    fn the_grid_stays_inside_the_canvas() {
        let frame = frame();
        for (rows, cols) in [(3, 3), (4, 3)] {
            let layout = TourLayout::compute(&frame, rows, cols);
            let half = layout.vertex_size() * 0.5;
            let top = layout.vertex(0, 0).y + half;
            let bottom = layout.vertex(rows - 1, cols - 1).y - half;
            let left = layout.vertex(0, 0).x - half;
            let right = layout.vertex(0, cols - 1).x + half;
            let case = format!("{rows}x{cols}");
            assert!(top <= frame.main.max.y, "{case} top {top}");
            assert!(bottom >= frame.main.min.y, "{case} bottom {bottom}");
            assert!(left >= frame.main.min.x, "{case} left {left}");
            assert!(right <= frame.main.max.x, "{case} right {right}");
            assert!(layout.step >= 64.0, "{case} step {}", layout.step);
        }
    }

    #[test]
    fn street_labels_sit_between_their_vertices() {
        let layout = TourLayout::compute(&frame(), 3, 3);
        let east = layout.east_label(0, 0);
        assert!(east.x > layout.vertex(0, 0).x);
        assert!(east.x < layout.vertex(0, 1).x);
        let south = layout.south_label(0, 0);
        assert!(south.y < layout.vertex(0, 0).y);
        assert!(south.y > layout.vertex(1, 0).y);
    }
}
