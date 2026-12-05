//! Coin change: the fewest coins for every amount up to a target.
//!
//! This scene owns its examples, its live statistics, its narration line, its
//! handout and its drawing. The recurrence itself is `helixplay_core::change`;
//! nothing here computes the answer, it only replays it.

use bevy::prelude::*;
use helixplay_core::change::{CoinTrace, EXAMPLES};

use helixsvg::Anchor;

use crate::cli::Options;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// The amount line and the tray fill the width; the caption rides above them.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Change,
    name: Phrase::new("找零问题", "Coin change"),
    subtitle: Phrase::new("找零问题 · 逐金额递推", "Coin change · amount by amount"),
    tagline: Phrase::new(
        "每个金额只算一次：一维动态规划",
        "Every amount is solved once: dynamic programming on a line",
    ),
    template: crate::layout::Template::Figure,
    category: crate::scene::Category::Basics,
    aliases: &["change", "coins", "coin-change"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3, HANDOUT_4],
};

/// The denominations on the table.
const COINS: Phrase = Phrase::new("面额", "denominations");
/// Amount under the cursor.
const AMOUNT: Phrase = Phrase::new("金额", "amount");
/// Amount still to be paid during the traceback.
const REMAINING: Phrase = Phrase::new("待凑", "left to pay");
/// The value of f(n): fewest coins for this amount.
const BEST: Phrase = Phrase::new("最优", "best");
/// Largest-coin-first count.
const GREEDY: Phrase = Phrase::new("贪心", "greedy");
/// How much of the row is filled.
const COMPUTED: Phrase = Phrase::new("已填", "filled");
/// Start of the traceback.
const BACK: Phrase = Phrase::new("回溯", "backtrack");
/// The three marks inside a box, named once above the row.
const CAPTION: Phrase = Phrase::new(
    "每格左上角是金额 n，中间是 f(n)，右下 +c 是最后用掉的那枚硬币",
    "left corner: amount n · centre: f(n) · +c: the coin used last",
);

/// The question the screen answers, said before any box is filled.
const OPENING: Phrase = Phrase::new(
    "每个金额的最少硬币数怎么求？从 0 开始逐格求 f(n)",
    "How many coins for every amount? Fill f(n) from zero upwards",
);
/// Which coin the winning candidate used.
const USE: Phrase = Phrase::new("用", "use");
/// Closing sentence.
const DONE: Phrase = Phrase::new(
    "回溯到 0，这条路径即用硬币最少的方案",
    "back at zero: this path is a fewest-coin solution",
);

const HANDOUT_1: Phrase = Phrase::new(
    "面额 1、3、5 不限量，凑出 10 最少几枚？f(n) 是凑出 n 的最少硬币数，方框是金额 0 到 10，f(n) = min{ f(n-c) + 1 }。",
    "Denominations 1, 3 and 5, unlimited supply: fewest coins for 10? f(n) is the fewest coins for n, the boxes are amounts 0 to 10, and f(n) = min{ f(n-c) + 1 }.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "格内是 f(n)，右下 +c 是最后用的那枚。面额 1、3、5 时贪心也只要 2 枚；1/3/4 凑 6 的样例中，贪心取 4+1+1 共 3 枚，最优解 3+3 为 2 枚。",
    "The cell holds f(n); +c in the corner is the coin used last. With 1, 3 and 5 greedy also needs two. In the 1, 3 and 4 to 6 example, greedy takes 4+1+1 for three coins while 3+3 takes two.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "若直接递归、不保存中间结果，同一个金额会在不同分支中被反复求解；存入表中，每个金额只算一次，时间由指数降为线性。",
    "Plain recursion keeps no results: the same amount is solved again in every branch that reaches it. With a table each amount is solved once, and the running time drops from exponential to linear.",
);
const HANDOUT_4: Phrase = Phrase::new(
    "这是动态规划最小的一维例子：状态只有一个（金额），转移只有加法。后面几节的比对表把状态换成一对前缀、代价换成得分，方法不变。",
    "This is the smallest one-dimensional case: one state, the amount, and one operation, add. The alignment tables on later screens take a pair of prefixes as the state and a score as the cost; the method is the same.",
);

/// Coin-change state: which example, its trace, and where the line sits.
pub struct State {
    index: usize,
    trace: CoinTrace,
    layout: ChangeLayout,
    revision: u64,
}

impl State {
    /// Builds the first example for the command line.
    pub fn new(_options: &Options) -> Self {
        Self {
            index: 0,
            trace: EXAMPLES[0].trace(),
            layout: ChangeLayout::default(),
            revision: 0,
        }
    }

    /// Current example.
    fn example(&self) -> &'static helixplay_core::change::CoinExample {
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
        Scene::Change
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
        let amount = tick.min(trace.target as usize) as u32;
        let coins = trace
            .denominations
            .iter()
            .map(|coin| coin.to_string())
            .collect::<Vec<_>>()
            .join(" / ");
        let fewest = if tick < fill {
            trace.best_of(amount)
        } else {
            trace.best_of(trace.target)
        };
        let fewest = match fewest {
            Some(count) => count.to_string(),
            None => "—".to_owned(),
        };
        let greedy = match trace.greedy_count() {
            Some(count) => count.to_string(),
            None => "—".to_owned(),
        };
        let position = if tick < fill {
            format!("{} {}", AMOUNT.get(lang), amount)
        } else {
            format!("{} {}", REMAINING.get(lang), trace.remaining(tick))
        };
        vec![
            format!("{} {coins}", COINS.get(lang)),
            position,
            format!("{} {fewest}", BEST.get(lang)),
            format!("{} {greedy}", GREEDY.get(lang)),
            format!(
                "{} {}/{}",
                COMPUTED.get(lang),
                (amount as usize + 1).min(fill),
                fill
            ),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let trace = &self.trace;
        let fill = trace.fill_steps();
        if tick < fill {
            if tick == 0 {
                return OPENING.get(lang).to_owned();
            }
            let Some(step) = trace.steps.get(tick - 1) else {
                return String::new();
            };
            if step.candidates.is_empty() {
                return format!("{} {}  —", AMOUNT.get(lang), step.amount);
            }
            let options = step
                .candidates
                .iter()
                .map(|(coin, count)| format!("{coin}: {}+1", count - 1))
                .collect::<Vec<_>>()
                .join(" · ");
            return format!(
                "{} {}  min({options}) = {}（{} {}）",
                AMOUNT.get(lang),
                step.amount,
                step.best,
                USE.get(lang),
                step.coin
            );
        }
        if tick + 1 >= trace.timeline_len() {
            return DONE.get(lang).to_owned();
        }
        let revealed = trace.revealed_count(tick);
        let Some(&coin) = revealed.checked_sub(1).and_then(|i| trace.path.get(i)) else {
            return String::new();
        };
        let left = trace.remaining(tick);
        format!(
            "{}  {} {}  ← {} {}，{} {}",
            BACK.get(lang),
            AMOUNT.get(lang),
            left + coin,
            USE.get(lang),
            coin,
            REMAINING.get(lang),
            left
        )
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
        let count = self.trace.target as usize + 1;
        self.layout = ChangeLayout::compute(&Frame::of(ctx.window, PAGE), count);
        render(ctx, &self.trace, self.layout);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Geometry of the coin-change scene: a line of amounts and a coin tray.
#[derive(Clone, Copy, Debug)]
pub struct ChangeLayout {
    /// Width and height of one amount cell.
    pub cell: Vec2,
    /// Horizontal gap between cells.
    pub gap: f32,
    /// Centre of the first amount cell.
    pub origin: Vec2,
    /// Cells per row; the examples fit on one row, longer runs wrap.
    pub per_row: usize,
    /// Number of amounts, including zero.
    pub count: usize,
    /// Vertical centre of the coin tray.
    pub tray_y: f32,
    /// Radius of a coin in the tray.
    pub coin_radius: f32,
    /// Horizontal distance between coin centres.
    pub coin_spacing: f32,
    /// Centre of the canvas: the caption is one line about the whole row, so it
    /// is centred on the screen, not on the first cell.
    pub center: f32,
}

impl Default for ChangeLayout {
    fn default() -> Self {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        Self::compute(&frame, 11)
    }
}

impl ChangeLayout {
    /// Fits the amount line into the frame's canvas, leaving room for the
    /// caption above it and the coin tray under it.
    ///
    /// Line, ladder and tray are laid out as one block and centred in what the
    /// canvas has left, so a tall window does not push the line against the
    /// top.
    pub fn compute(frame: &Frame, count: usize) -> Self {
        let canvas = frame.main;
        let count = count.max(1);
        let avail_w = canvas.width().max(120.0);
        let gap = 10.0;
        let min_w = 56.0;
        let max_w = 118.0;
        let fit = ((avail_w + gap) / (min_w + gap)).floor() as usize;
        let rows = count.div_ceil(fit.max(1));
        let per_row = count.div_ceil(rows).max(1);
        let cell_w = ((avail_w - gap * (per_row - 1) as f32) / per_row as f32)
            .clamp(min_w, max_w);
        let cell_h = (canvas.height() * 0.15).clamp(64.0, 88.0);
        let total_w = per_row as f32 * cell_w + (per_row - 1) as f32 * gap;

        let coin_radius = 20.0;
        let coin_spacing = 52.0;
        let tray_gap = 64.0;
        let line_h = rows as f32 * (cell_h + 18.0);
        let block_h = line_h + tray_gap + coin_radius * 2.0;
        let mid = canvas.min.y + (canvas.height() - CAPTION_ROOM) * 0.5;
        let top = mid + block_h * 0.5;

        Self {
            cell: Vec2::new(cell_w, cell_h),
            gap,
            origin: Vec2::new(
                canvas.center().x - total_w * 0.5 + cell_w * 0.5,
                top - cell_h * 0.5,
            ),
            per_row,
            count,
            tray_y: top - line_h - tray_gap - coin_radius,
            coin_radius,
            coin_spacing,
            center: canvas.center().x,
        }
    }

    /// Bottom edge of the amount line, where the traceback ladder starts.
    pub fn line_bottom(&self) -> f32 {
        self.origin.y - self.cell.y * 0.5
    }

    /// Centre of amount cell `index`.
    pub fn cell_center(&self, index: usize) -> Vec2 {
        let row = index / self.per_row;
        let col = index % self.per_row;
        Vec2::new(
            self.origin.x + col as f32 * (self.cell.x + self.gap),
            self.origin.y - row as f32 * (self.cell.y + 18.0),
        )
    }

    /// Centre of the coin badge inside amount cell `index`.
    pub fn coin_badge(&self, index: usize) -> Vec2 {
        let center = self.cell_center(index);
        Vec2::new(center.x + self.cell.x * 0.30, center.y - self.cell.y * 0.30)
    }

    /// Centre of tray coin `index`, laid out symmetrically about the middle.
    pub fn tray_coin(&self, index: usize, total: usize) -> Vec2 {
        let total = total.max(1);
        let width = (total - 1) as f32 * self.coin_spacing;
        Vec2::new(-width * 0.5 + index as f32 * self.coin_spacing, self.tray_y)
    }

    /// Size of the amount number in a cell's top strip.
    pub fn amount_text(&self) -> f32 {
        (self.cell.y * 0.16).clamp(9.0, 11.0)
    }

    /// Size of the optimal count, the number the cell is about.
    pub fn best_text(&self) -> f32 {
        (self.cell.y * 0.36).clamp(16.0, 24.0)
    }

    /// Size of the coin badge and of the tray's numbers.
    pub fn badge_text(&self) -> f32 {
        (self.cell.y * 0.17).clamp(9.0, 12.0)
    }

    /// Baseline of amount cell `index`'s small number.
    pub fn amount_line(&self, index: usize) -> f32 {
        let center = self.cell_center(index);
        textgfx::baseline_of_middle(
            center.y + self.cell.y * 0.34,
            Face::Mono,
            self.amount_text(),
        )
    }

    /// Baseline of the optimal count in amount cell `index`.
    pub fn best_line(&self, index: usize) -> f32 {
        let center = self.cell_center(index);
        textgfx::baseline_of_middle(center.y - 2.0, Face::Mono, self.best_text())
    }

    /// Baseline of the coin badge in amount cell `index`.
    pub fn badge_line(&self, index: usize) -> f32 {
        textgfx::baseline_of_middle(
            self.coin_badge(index).y,
            Face::Mono,
            self.badge_text(),
        )
    }

    /// Baseline of tray coin `index`.
    pub fn tray_line(&self, index: usize, total: usize) -> f32 {
        textgfx::baseline_of_middle(
            self.tray_coin(index, total).y,
            Face::Mono,
            self.badge_text(),
        )
    }

    /// Baseline of the caption that names the three unlabelled marks.
    pub fn caption_line(&self) -> f32 {
        let middle = self.origin.y + self.cell.y * 0.5 + 26.0;
        textgfx::baseline_of_middle(middle, Face::Ui, CAPTION_TEXT)
    }
}

/// Amount cell.
#[derive(Component)]
pub enum Shape {
    /// Cell holding amount `index`.
    Cell(usize),
}

/// A text element of the coin scene.
#[derive(Component)]
pub enum Part {
    /// Amount number above its cell.
    Amount(usize),
    /// Fewest coins for that amount, or a dash when unreachable.
    Best(usize),
    /// Coin the recurrence picked, in the corner of the cell.
    Coin(usize),
    /// One coin of the traceback, laid out in the tray.
    Tray(usize),
}

/// Room above the amount line for the caption that names the three marks.
const CAPTION_ROOM: f32 = 40.0;
/// Size of that caption.
const CAPTION_TEXT: f32 = 11.5;

/// Colour of an amount the fill phase has not reached.
const UNFILLED: Color = Color::srgb(0.045, 0.055, 0.072);
/// Cell fill inset, so the line reads as a line of boxes.
const INSET: f32 = 0.92;
/// Faint colour for the candidates that lost.
const LOSER: Color = Color::srgba(0.45, 0.85, 1.0, 0.16);

/// Spawns every entity of the coin-change scene.
///
/// Three marks fill a cell — the amount in its top strip, the count in the
/// middle, the coin it used in the corner — so each is placed by the baseline
/// of its own strip rather than by the middle of its box.
fn render(ctx: &mut BuildCtx, trace: &CoinTrace, layout: ChangeLayout) {
    // The boxes carry three unlabelled marks; this line is their legend.
    Run::new(
        CAPTION.get(ctx.lang),
        Face::Ui,
        CAPTION_TEXT,
        theme::TEXT_SECONDARY,
    )
    .draw(
        ctx,
        Vec2::new(layout.center, layout.caption_line()),
        Anchor::Center,
        ViewMarker::Change,
    );

    let size = layout.cell * INSET;
    for index in 0..layout.count {
        let center = layout.cell_center(index);
        ctx.commands.spawn((
            Sprite::from_color(UNFILLED, size),
            Transform::from_xyz(center.x, center.y, 0.0),
            Shape::Cell(index),
            ViewMarker::Change,
        ));
        Run::new(
            &index.to_string(),
            Face::Mono,
            layout.amount_text(),
            theme::TEXT_DIM,
        )
        .draw(
            ctx,
            Vec2::new(center.x, layout.amount_line(index)),
            Anchor::Center,
            (Part::Amount(index), ViewMarker::Change),
        );
        Run::new("", Face::Mono, layout.best_text(), theme::TEXT).draw(
            ctx,
            Vec2::new(center.x, layout.best_line(index)),
            Anchor::Center,
            (Part::Best(index), ViewMarker::Change),
        );
        Run::new("", Face::Mono, layout.badge_text(), theme::WARM).draw(
            ctx,
            Vec2::new(layout.coin_badge(index).x, layout.badge_line(index)),
            Anchor::Center,
            (Part::Coin(index), ViewMarker::Change),
        );
    }

    for index in 0..trace.path.len() {
        Run::new("", Face::Mono, layout.badge_text(), theme::TEXT).draw(
            ctx,
            Vec2::new(
                layout.tray_coin(index, trace.path.len()).x,
                layout.tray_line(index, trace.path.len()),
            ),
            Anchor::Center,
            (Part::Tray(index), ViewMarker::Change),
        );
    }
}

/// Repaints the amount line and the coin tray for the current tick.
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
    let target = trace.target;
    let current = tick.min(target as usize) as u32;
    let span = trace.best_of(target).unwrap_or(1).max(1);
    let revealed = trace.revealed_count(tick);
    let remaining = trace.remaining(tick);

    for (shape, mut sprite, mut transform) in &mut shapes {
        let Shape::Cell(index) = *shape;
        let amount = index as u32;
        let known = amount <= current;
        let value = trace.best_of(amount);
        let center = layout.cell_center(index);
        transform.translation.x = center.x;
        transform.translation.y = center.y;
        sprite.color = if !known {
            UNFILLED
        } else {
            match value {
                Some(count) => {
                    // Fewer coins is better: cheap amounts lean teal.
                    theme::score_color(span.saturating_sub(count) as i32, span as i32)
                }
                None => theme::NEUTRAL,
            }
        };
        // The amount being decided gets a warm wash, the traceback frontier a
        // brighter one; both are read off the tick, not stored.
        if tick < fill && amount == current {
            sprite.color = theme::mix(sprite.color, theme::WARM, 0.55);
        } else if tick >= fill && amount == remaining && revealed > 0 {
            sprite.color = theme::mix(sprite.color, theme::WARM, 0.35);
        }
    }

    for (part, mut text, mut color, mut transform, mut visibility) in &mut parts {
        match *part {
            Part::Amount(index) => {
                let known = index as u32 <= current;
                color.0 = if known {
                    theme::TEXT_SECONDARY
                } else {
                    theme::TEXT_DIM
                };
            }
            Part::Best(index) => {
                let amount = index as u32;
                let known = amount <= current;
                let wanted = if !known {
                    String::new()
                } else {
                    match trace.best_of(amount) {
                        Some(count) => count.to_string(),
                        None => "—".to_owned(),
                    }
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                let at = Vec2::new(layout.cell_center(index).x, layout.best_line(index));
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    at,
                    Anchor::Center,
                    layout.best_text(),
                );
                let tone = if !known {
                    theme::TEXT_DIM
                } else if amount == remaining && tick >= fill {
                    theme::WARM
                } else {
                    theme::TEXT
                };
                if color.0 != tone {
                    color.0 = tone;
                }
            }
            Part::Coin(index) => {
                let amount = index as u32;
                let known = amount <= current;
                let coin = trace.choice.get(index).copied().unwrap_or(0);
                let wanted = if known && coin > 0 && tick < fill {
                    format!("+{coin}")
                } else if known && coin > 0 {
                    format!("{coin}")
                } else {
                    String::new()
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                let at = Vec2::new(layout.coin_badge(index).x, layout.badge_line(index));
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    at,
                    Anchor::Center,
                    layout.badge_text(),
                );
            }
            Part::Tray(index) => {
                let total = trace.path.len();
                if index < revealed {
                    let coin = trace.path[index];
                    let wanted = coin.to_string();
                    if text.0 != wanted {
                        text.0 = wanted;
                    }
                    let at = Vec2::new(
                        layout.tray_coin(index, total).x,
                        layout.tray_line(index, total),
                    );
                    textgfx::place(
                        &mut transform,
                        &text.0,
                        Face::Mono,
                        at,
                        Anchor::Center,
                        layout.badge_text(),
                    );
                    color.0 = if index + 1 == revealed {
                        theme::WARM
                    } else {
                        theme::TEXT
                    };
                    *visibility = Visibility::Visible;
                } else {
                    *visibility = Visibility::Hidden;
                }
            }
        }
    }

    // Every coin revealed by the traceback is a ring in the tray, so the pile
    // reads as "these coins pay the amount" rather than a list of numbers.
    for (index, _) in trace.path.iter().enumerate().take(revealed) {
        let center = layout.tray_coin(index, trace.path.len());
        let color = if index + 1 == revealed {
            theme::WARM
        } else {
            theme::ACCENT
        };
        gizmos
            .circle_2d(center, layout.coin_radius, color)
            .resolution(24);
    }

    // Below the line is always "this amount is built from a smaller one": the
    // candidates while the amount is being solved, the chosen coins while the
    // traceback walks back. Either way the numbers above stay readable.
    let base = layout.line_bottom();
    // `tick == 0` has only amount 0 on screen, so there is no step to draw yet;
    // without this guard the first frame shows amount 1's ladder before amount 1
    // is solved.
    if tick < fill && tick > 0 {
        if let Some(step) = trace.steps.get(tick - 1)
            && step.amount > 0
        {
            let from = layout.cell_center(step.amount as usize);
            for (index, &(coin, _)) in step.candidates.iter().enumerate() {
                let to = layout.cell_center((step.amount - coin) as usize);
                let y = base - 16.0 - index as f32 * 14.0;
                let chosen = coin == step.coin;
                let (color, stem) = if chosen {
                    (theme::ACCENT, theme::ACCENT.with_alpha(0.55))
                } else {
                    (LOSER, LOSER.with_alpha(0.10))
                };
                gizmos.line_2d(Vec2::new(from.x, base), Vec2::new(from.x, y), stem);
                gizmos.line_2d(Vec2::new(to.x, base), Vec2::new(to.x, y), stem);
                if chosen {
                    gizmos
                        .arrow_2d(Vec2::new(from.x, y), Vec2::new(to.x, y), color)
                        .with_tip_length(8.0);
                } else {
                    gizmos.line_2d(Vec2::new(from.x, y), Vec2::new(to.x, y), color);
                }
            }
        }
    } else {
        let mut left = target;
        for (index, &coin) in trace.path[..revealed].iter().enumerate() {
            let from = layout.cell_center(left as usize);
            let to = layout.cell_center(left.saturating_sub(coin) as usize);
            let y = base - 16.0 - index as f32 * 16.0;
            let color = if index + 1 == revealed {
                theme::WARM
            } else {
                theme::ACCENT
            };
            let stem = color.with_alpha(0.45);
            gizmos.line_2d(Vec2::new(from.x, base), Vec2::new(from.x, y), stem);
            gizmos.line_2d(Vec2::new(to.x, base), Vec2::new(to.x, y), stem);
            gizmos
                .arrow_2d(Vec2::new(from.x, y), Vec2::new(to.x, y), color)
                .with_tip_length(8.0);
            left = left.saturating_sub(coin);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Options;

    fn demo(example: Option<&str>) -> Demo {
        Demo::new(&Options {
            scene: Some("change".to_owned()),
            example: example.map(str::to_owned),
            ..Default::default()
        })
    }

    #[test]
    fn the_panel_compares_the_optimum_with_greedy() {
        let demo = demo(Some("change-greedy"));
        let lines = demo.stats(demo.timeline_len() - 1, Lang::Zh);
        assert_eq!(lines.len(), 5);
        assert_eq!(lines[0], "面额 1 / 3 / 4");
        assert_eq!(lines[2], "最优 2");
        assert_eq!(lines[3], "贪心 3");
    }

    #[test]
    fn the_line_lists_every_candidate_and_the_chosen_coin() {
        let demo = demo(None);
        assert_eq!(demo.narration(0, Lang::Zh), OPENING.zh());
        // Amount 5 with 1/3/5: every candidate is listed, and the single coin
        // wins outright.
        let fill = demo.narration(5, Lang::Zh);
        assert!(fill.contains("金额 5"), "{fill}");
        assert!(fill.contains("5: 0+1"), "{fill}");
        assert!(fill.contains("（用 5）"), "{fill}");
        // Amount 7 ties at three coins; the first denomination wins the tie.
        let tied = demo.narration(7, Lang::Zh);
        assert!(tied.contains("= 3"), "{tied}");
        assert!(tied.contains("（用 1）"), "{tied}");
        assert_eq!(demo.narration(demo.timeline_len() - 1, Lang::Zh), DONE.zh());
    }

    fn frame(window: Vec2) -> Frame {
        Frame::of(window, PAGE)
    }

    #[test]
    fn the_amount_line_stays_on_one_row() {
        let frame = frame(Vec2::new(1600.0, 900.0));
        let layout = ChangeLayout::compute(&frame, 11);
        assert_eq!(layout.per_row, 11);
        let first = layout.cell_center(0);
        let last = layout.cell_center(10);
        assert!(last.x - first.x > 0.0);
        assert!(
            last.x + layout.cell.x * 0.5 <= frame.main.max.x,
            "{frame:?}"
        );
    }

    #[test]
    fn the_coin_tray_sits_below_the_line_and_above_the_narrator() {
        let frame = frame(Vec2::new(1600.0, 900.0));
        let layout = ChangeLayout::compute(&frame, 11);
        let lowest = layout.cell_center(0).y - layout.cell.y * 0.5;
        assert!(layout.tray_y < lowest, "{frame:?}");
        assert!(
            layout.tray_y - layout.coin_radius > frame.main.min.y,
            "{frame:?}"
        );
        // The caption needs its room above the line, and the whole block has to
        // stay inside the canvas.
        let caption = layout.caption_line();
        assert!(caption < frame.main.max.y, "{caption}");
        assert!(caption > layout.cell_center(0).y + layout.cell.y * 0.5);
    }
}
