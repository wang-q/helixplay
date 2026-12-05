//! Coin change: the fewest coins for every amount up to a target.
//!
//! This scene owns its examples, its live statistics, its narration line, its
//! handout and its drawing. The recurrence itself is `helixplay_core::change`;
//! nothing here computes the answer, it only replays it.

use bevy::prelude::*;
use helixplay_core::change::{CoinExample, CoinTrace, EXAMPLES};

use helixsvg::Anchor;

use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{BuildCtx, Meta, Phase, Scene, ViewMarker};
use crate::scene_reel::{self, Still};
use crate::scene_story::{Model, Story};
use crate::textgfx::{self, Face};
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

/// What this screen offers and how it says it.
///
/// The walk — which example is open, its run, its layout, the rebuild after a
/// switch — belongs to [`Story`]. This type holds only what `change` is: the
/// coin sets, the two sentences per tick, and the drawing.
pub struct Change;

/// The open specimen and its run.
pub type State = Story<Change>;

impl Model for Change {
    type Trace = CoinTrace;
    type Example = CoinExample;
    type Plan = ChangeLayout;

    const SCENE: Scene = Scene::Change;
    const TEMPLATE: Template = PAGE;

    fn examples() -> &'static [Self::Example] {
        EXAMPLES
    }

    fn id(example: &Self::Example) -> &'static str {
        example.id
    }

    fn name(example: &Self::Example, lang: Lang) -> &'static str {
        match lang {
            Lang::Zh => example.zh,
            Lang::En => example.en,
        }
    }

    fn trace(example: &'static Self::Example) -> CoinTrace {
        example.trace()
    }

    /// One cell per amount, zero through the target: the count is the run's.
    fn plan(frame: &Frame, _example: &Self::Example, trace: &CoinTrace) -> ChangeLayout {
        ChangeLayout::compute(frame, trace.target as usize + 1)
    }

    fn timeline_len(trace: &CoinTrace) -> usize {
        trace.timeline_len()
    }

    fn phase(trace: &CoinTrace, tick: usize) -> Phase {
        if tick < trace.fill_steps() {
            Phase::Fill
        } else {
            Phase::Trace
        }
    }

    fn stats(story: &Story<Self>, tick: usize, lang: Lang) -> Vec<String> {
        let trace = &story.trace;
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

    fn narration(story: &Story<Self>, tick: usize, lang: Lang) -> String {
        let trace = &story.trace;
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

    fn paint(ctx: &mut BuildCtx, story: &Story<Self>) {
        let lang = ctx.lang;
        let stills = (0..story.trace.timeline_len())
            .map(|tick| still(&story.trace, story.plan, tick, lang))
            .collect();
        scene_reel::mount(ctx, stills, ViewMarker::Change);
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
/// Weight of the traceback ladder. The gizmo lines it replaces were drawn at
/// this width; keeping the number keeps the ladder's weight.
const LADDER: f32 = 2.5;

/// Everything tick `tick` puts on the screen, drawn in one pass.
///
/// Three marks fill a cell — the amount in its top strip, the count in the
/// middle, the coin it used in the corner — so each is placed by the baseline
/// of its own strip rather than by the middle of its box.
fn still(trace: &CoinTrace, layout: ChangeLayout, tick: usize, lang: Lang) -> Still {
    let fill = trace.fill_steps();
    let target = trace.target;
    let current = tick.min(target as usize) as u32;
    let span = trace.best_of(target).unwrap_or(1).max(1);
    let revealed = trace.revealed_count(tick);
    let remaining = trace.remaining(tick);
    let mut still = Still::default();

    // The boxes carry three unlabelled marks; this line is their legend.
    still.text(
        CAPTION.get(lang),
        Face::Ui,
        CAPTION_TEXT,
        theme::TEXT_SECONDARY,
        Vec2::new(layout.center, layout.caption_line()),
        Anchor::Center,
    );

    for index in 0..layout.count {
        let amount = index as u32;
        let known = amount <= current;
        let center = layout.cell_center(index);
        let mut color = if !known {
            UNFILLED
        } else {
            match trace.best_of(amount) {
                // Fewer coins is better: cheap amounts lean teal.
                Some(count) => {
                    theme::score_color(span.saturating_sub(count) as i32, span as i32)
                }
                None => theme::NEUTRAL,
            }
        };
        // The amount being decided gets a warm wash, the traceback frontier a
        // brighter one; both are read off the tick, not stored.
        if tick < fill && amount == current {
            color = theme::mix(color, theme::WARM, 0.55);
        } else if tick >= fill && amount == remaining && revealed > 0 {
            color = theme::mix(color, theme::WARM, 0.35);
        }
        still.rect(center, layout.cell * INSET, 0.0, color);

        still.text(
            index.to_string(),
            Face::Mono,
            layout.amount_text(),
            if known {
                theme::TEXT_SECONDARY
            } else {
                theme::TEXT_DIM
            },
            Vec2::new(center.x, layout.amount_line(index)),
            Anchor::Center,
        );

        let best = match (known, trace.best_of(amount)) {
            (false, _) => String::new(),
            (true, Some(count)) => count.to_string(),
            (true, None) => "\u{2014}".to_owned(),
        };
        still.text(
            best,
            Face::Mono,
            layout.best_text(),
            if !known {
                theme::TEXT_DIM
            } else if amount == remaining && tick >= fill {
                theme::WARM
            } else {
                theme::TEXT
            },
            Vec2::new(center.x, layout.best_line(index)),
            Anchor::Center,
        );

        let coin = trace.choice.get(index).copied().unwrap_or(0);
        let badge = if known && coin > 0 {
            if tick < fill {
                format!("+{coin}")
            } else {
                coin.to_string()
            }
        } else {
            String::new()
        };
        still.text(
            badge,
            Face::Mono,
            layout.badge_text(),
            theme::WARM,
            Vec2::new(layout.coin_badge(index).x, layout.badge_line(index)),
            Anchor::Center,
        );
    }

    // Every coin revealed by the traceback is a ring in the tray, with its value
    // inside, so the pile reads as "these coins pay the amount" rather than a
    // list of numbers.
    let total = trace.path.len();
    for index in 0..total {
        if index >= revealed {
            continue;
        }
        let center = layout.tray_coin(index, total);
        let last = index + 1 == revealed;
        still.ring(
            center,
            layout.coin_radius,
            LADDER,
            if last { theme::WARM } else { theme::ACCENT },
        );
        still.text(
            trace.path[index].to_string(),
            Face::Mono,
            layout.badge_text(),
            if last { theme::WARM } else { theme::TEXT },
            Vec2::new(center.x, layout.tray_line(index, total)),
            Anchor::Center,
        );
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
                still.line(Vec2::new(from.x, base), Vec2::new(from.x, y), LADDER, stem);
                still.line(Vec2::new(to.x, base), Vec2::new(to.x, y), LADDER, stem);
                if chosen {
                    still.arrow(Vec2::new(from.x, y), Vec2::new(to.x, y), LADDER, color);
                } else {
                    still.line(Vec2::new(from.x, y), Vec2::new(to.x, y), LADDER, color);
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
            still.line(Vec2::new(from.x, base), Vec2::new(from.x, y), LADDER, stem);
            still.line(Vec2::new(to.x, base), Vec2::new(to.x, y), LADDER, stem);
            still.arrow(Vec2::new(from.x, y), Vec2::new(to.x, y), LADDER, color);
            left = left.saturating_sub(coin);
        }
    }

    still
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::cli::Options;
    use crate::scene::Demo;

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

    fn stills(example: Option<&str>) -> (Vec<Still>, ChangeLayout) {
        let demo = demo(example);
        let story = demo.driver::<State>().expect("the demo opens change");
        let layout = story.plan;
        let stills = (0..story.trace.timeline_len())
            .map(|tick| still(&story.trace, layout, tick, Lang::Zh))
            .collect();
        (stills, layout)
    }

    /// Every tick is drawn whole: no still may borrow a box from the one before
    /// it, because the player only ever shows one.
    #[test]
    fn every_still_draws_the_whole_row_of_boxes() {
        let (stills, layout) = stills(None);
        assert!(stills.len() > 1);
        for (tick, still) in stills.iter().enumerate() {
            let boxes = still
                .items
                .iter()
                .filter(|item| matches!(item, helixsvg::Item::Rect { .. }))
                .count();
            assert_eq!(boxes, layout.count, "tick {tick}");
            // Three marks per box, plus the legend above the row.
            assert!(
                still.labels.len() > layout.count * 3,
                "tick {tick}: {} labels",
                still.labels.len()
            );
        }
    }

    /// The tray is the traceback's, so it starts empty and ends with one coin
    /// per path step — and the rings and the numbers agree on the count.
    #[test]
    fn the_tray_fills_as_the_traceback_walks() {
        let demo = demo(None);
        let story = demo.driver::<State>().expect("the demo opens change");
        let layout = story.plan;
        let rings = |tick: usize| {
            let still = still(&story.trace, layout, tick, Lang::Zh);
            let drawn = still
                .items
                .iter()
                .filter(|item| matches!(item, helixsvg::Item::Circle { .. }))
                .count();
            (drawn, still)
        };
        assert_eq!(rings(0).0, 0);
        let last = story.trace.timeline_len() - 1;
        let (count, still) = rings(last);
        assert_eq!(count, story.trace.path.len());
        // Each ring's value is written inside it, so the tray has that many
        // numbers on the last tick.
        let written = still
            .labels
            .iter()
            .filter(|label| label.text.chars().all(|c| c.is_ascii_digit()))
            .count();
        assert!(written >= story.trace.path.len());
    }

    /// Two ticks in a row are two pictures: a still that ignored its tick would
    /// draw the same one all the way through.
    #[test]
    fn the_picture_moves_with_the_tick() {
        let (stills, _) = stills(None);
        let words = |still: &Still| -> Vec<String> {
            still
                .labels
                .iter()
                .map(|label| label.text.clone())
                .collect()
        };
        assert_ne!(words(&stills[1]), words(&stills[2]));
        assert_ne!(words(&stills[0]), words(&stills[stills.len() - 1]));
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
