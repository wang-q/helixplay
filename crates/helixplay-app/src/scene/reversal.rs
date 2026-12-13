//! Sorting by reversals: one row of blocks, flipped one span at a time.
//!
//! The screen is a single line of numbered blocks. A gap that is not an
//! adjacency is a breakpoint and gets a red tick; a flip is a bracket over the
//! span it turns around. What the reader is meant to catch is the counter under
//! the row: the greedy can spend three flips without removing a single
//! breakpoint, and the shortest sequence never does.

use bevy::prelude::*;
use helixlang::Anchor;
use helixplay_core::reversal::{self, ReversalTrace, Strategy};

use crate::cli::Options;
use crate::layout::{Frame, Slot, Template};
use crate::loc::{Lang, Phrase};
use crate::playback::Playback;
use crate::scene::{
    BuildCtx, Category, Demo, Driver, Knob, Meta, Phase, Scene, ViewMarker,
};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// A row of blocks with two readings under them: one picture across the canvas,
/// and the two readings are the frame's first two footer lines.
const PAGE: Template = Template::FigureCaption;

/// How far the bracket rises over the top edge of the row.
const BRACKET_RISE: f32 = 26.0;
/// Gap between the bracket and the `rho(i, j)` label standing on it.
const LABEL_PAD: f32 = 16.0;
/// Gap between the bottom edge of the row and the breakpoint ticks.
const TICK_DROP: f32 = 12.0;
/// Length of a breakpoint tick.
const TICK_TAIL: f32 = 14.0;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Reversal,
    name: Phrase::new("反转排序", "Sorting by reversals"),
    subtitle: Phrase::new(
        "反转排序 · 一次翻一段",
        "Sorting by reversals · one span at a time",
    ),
    tagline: Phrase::new(
        "把基因组翻回 1 2 3…，最少几步",
        "Flip a genome back to 1 2 3…: how few moves will do?",
    ),
    template: PAGE,
    category: Category::Mapping,
    aliases: &["reversal", "reversals", "rearrangement", "sorting"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// The question, asked before any motion.
const OPENING: Phrase = Phrase::new(
    "一次反转一段，最少几步排回 1 2 3…？逐位修常常不是最少",
    "One reversal flips one stretch: fewest steps back to 1 2 3 ...? Fixing block by block is rarely fewest",
);
/// One flip.
const FLIP: Phrase = Phrase::new("把这一段翻过来", "flip this span");
/// This flip spent a move without removing a breakpoint.
const WASTED: Phrase = Phrase::new(
    "这一步一个断点也没消掉",
    "this flip removed no breakpoint at all",
);
/// Done.
const SORTED: Phrase = Phrase::new(
    "排好了；同样这一行，换个翻法能少走几步",
    "sorted; the same row with other flips would have taken fewer moves",
);

/// The opening row.
const START: Phrase = Phrase::new("起点", "start");
/// Short "sorted" for the caption line.
const DONE_SHORT: Phrase = Phrase::new("排好了", "sorted");

/// Strategy label.
const MODE: Phrase = Phrase::new("翻法", "strategy");
/// Fix one block at a time.
const GREEDY: Phrase = Phrase::new("贪心", "greedy");
/// The fewest moves, found by search.
const OPTIMAL: Phrase = Phrase::new("最优", "shortest");
/// Moves taken.
const MOVES: Phrase = Phrase::new("步数", "moves");
/// Shortest possible.
const BEST: Phrase = Phrase::new("最优", "best");
/// Breakpoint count.
const BREAKS: Phrase = Phrase::new("断点", "breakpoints");
/// Blocks already home.
const HOME: Phrase = Phrase::new("就位", "in place");

const HANDOUT_1: Phrase = Phrase::new(
    "基因组可以写成一串编号。一次反转把其中一段整体倒置。问题是至少反转几次才能得到 1 2 3 …，而最直接的做法是逐个归位。",
    "A genome can be written as a list of numbers, and one reversal flips a stretch end for end. The question is how few reversals return it to 1 2 3 ..., and the direct approach fixes one block at a time.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "最直接的做法：把 1 翻到最前，再把 2 翻到第二位，依次归位。每步都正确，但 6 1 2 3 4 5 需要五步，而整体翻转两次只需两步。",
    "The direct approach brings 1 to the front, then 2 to the second place, and so on. Every step is legal, yet 6 1 2 3 4 5 takes five of them where two whole-list reversals take two.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "红线标出断点：相邻两块编号不相邻的位置。一次反转最多消除两个断点，故步数不少于断点数的一半。贪心的前三步一个断点也未消除，最优解每步消除两个。",
    "Red lines mark breakpoints, where adjacent blocks are not consecutive numbers. One reversal removes at most two, so the optimum is at least half the breakpoint count. Greedy removes none in its first three steps; the optimum removes two each time.",
);

/// Sorting state: which genome, which strategy, and the run they produce.
pub struct State {
    index: usize,
    strategy: Strategy,
    trace: ReversalTrace,
    layout: ReversalLayout,
    revision: u64,
}

impl State {
    /// Builds the first genome for the command line.
    pub fn new(_options: &Options) -> Self {
        let strategy = Strategy::Greedy;
        Self {
            index: 0,
            strategy,
            trace: reversal::EXAMPLES[0].trace(strategy),
            layout: ReversalLayout::default(),
            revision: 0,
        }
    }

    /// Current genome.
    fn example(&self) -> &'static reversal::ReversalExample {
        &reversal::EXAMPLES[self.index]
    }

    /// Re-runs the sort after the genome or the strategy changed.
    fn resort(&mut self) {
        self.trace = self.example().trace(self.strategy);
        self.revision += 1;
    }

    /// Tick clamped to the trace, so a shorter genome cannot leave the replay
    /// past its end after `E`.
    fn clamp(&self, tick: usize) -> usize {
        tick.min(self.trace.timeline_len().saturating_sub(1))
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Reversal
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn phase(&self, tick: usize) -> Phase {
        let _ = tick;
        Phase::Sort
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let tick = self.clamp(tick);
        let state = self.trace.state_at(tick);
        let home = state
            .iter()
            .enumerate()
            .filter(|(index, value)| **value as usize == index + 1)
            .count();
        vec![
            format!("{} {}", MODE.get(lang), self.strategy.label()),
            format!(
                "{} {}/{}",
                MOVES.get(lang),
                self.trace.moves_at(tick),
                self.trace.steps().len()
            ),
            format!("{} {}", BEST.get(lang), self.trace.optimal()),
            format!("{} {}", BREAKS.get(lang), reversal::breakpoints(state)),
            format!("{} {}/{}", HOME.get(lang), home, state.len()),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let tick = self.clamp(tick);
        let last = self.trace.timeline_len().saturating_sub(1);
        let body = match self.trace.step_at(tick) {
            None => {
                let state = self.trace.state_at(0);
                format!(
                    "{}   {:?}   {} {}",
                    OPENING.get(lang),
                    state,
                    BREAKS.get(lang),
                    reversal::breakpoints(state)
                )
            }
            Some(step) => {
                let mut line = format!(
                    "{}   rho({},{})   {} {} -> {}",
                    FLIP.get(lang),
                    step.from + 1,
                    step.to + 1,
                    BREAKS.get(lang),
                    step.breaks_before,
                    step.breaks_after
                );
                if step.breaks_after == step.breaks_before {
                    line.push_str("   ");
                    line.push_str(WASTED.get(lang));
                }
                line
            }
        };
        if tick == last {
            format!(
                "{body}   {}   {} {}/{}{}",
                SORTED.get(lang),
                MOVES.get(lang),
                self.trace.steps().len(),
                BEST.get(lang),
                self.trace.optimal()
            )
        } else {
            body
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
        reversal::EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % reversal::EXAMPLES.len();
        self.resort();
    }

    fn knobs(&self, lang: Lang) -> Vec<Knob> {
        let value = match self.strategy {
            Strategy::Greedy => GREEDY.get(lang),
            Strategy::Optimal => OPTIMAL.get(lang),
        };
        vec![Knob::new(MODE, value)]
    }

    fn turn(&mut self, index: usize) {
        if index != 0 {
            return;
        }
        self.strategy = self.strategy.toggled();
        self.resort();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = reversal::EXAMPLES.iter().position(|entry| entry.id == id)
        else {
            return false;
        };
        self.index = index;
        self.resort();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.layout = ReversalLayout::compute(
            &Frame::of(ctx.window, PAGE),
            self.trace.start.len(),
        );
        render(ctx, &self.trace, self.layout);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

/// Geometry of the block row, the breakpoint ticks and the captions.
#[derive(Clone, Copy, Debug)]
pub struct ReversalLayout {
    /// Horizontal step between block centres.
    pub step: f32,
    /// Size of one block.
    pub block: Vec2,
    /// X of the first block's centre.
    pub first_x: f32,
    /// Vertical centre of the row.
    pub lane_y: f32,
    /// Y of the caption lines.
    pub caption_y: f32,
    /// X the caption lines start at: the frame's own left edge.
    pub caption_x: f32,
    /// Vertical step between caption lines.
    pub caption_step: f32,
    /// Font size of a block number.
    pub text: f32,
}

impl Default for ReversalLayout {
    fn default() -> Self {
        Self::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE), 6)
    }
}

impl ReversalLayout {
    /// Centres `count` blocks and puts the readings on the frame's footer.
    ///
    /// The row is the whole picture, so it takes the stage' width; the two
    /// readings under it are the same two lines every screen has, which is why
    /// they move from the `-120` this scene used to pick on its own to
    /// `foot.strip` / `foot.note`.
    pub fn compute(frame: &Frame, count: usize) -> Self {
        let stage = frame.main;
        let span = (stage.width() * 0.72).clamp(360.0, 1080.0);
        let step = (span / count.max(1) as f32).min(150.0);
        let side = (step * 0.8).clamp(32.0, 120.0);
        let text = (side * 0.42).clamp(16.0, 34.0);
        let label = (text * 0.62).clamp(12.0, 18.0);
        // The row is not the picture: the bracket label stands `BRACKET_RISE`
        // above it and the tick tails hang `TICK_TAIL` below, and the two ends
        // are not the same length. Centre the thing that is actually drawn,
        // otherwise the empty band under the row is twice the one over it.
        //
        // The band it centres in is the heading to this screen's last footer
        // line, not the slot: the slot runs up to the top of the safe area, so
        // centring on it lifts the row and leaves the bottom half bare.
        let above = side * 0.5 + BRACKET_RISE + LABEL_PAD + label;
        let below = side * 0.5 + TICK_DROP + TICK_TAIL;
        let lane_y = (frame.head + frame.foot.note) * 0.5 + (below - above) * 0.5;
        Self {
            step,
            block: Vec2::splat(side),
            first_x: stage.center().x - (count.max(1) as f32 - 1.0) * step * 0.5,
            lane_y,
            caption_y: frame.foot.strip,
            caption_x: frame.left(),
            caption_step: frame.foot.strip - frame.foot.note,
            text,
        }
    }

    /// Centre of block `index`.
    pub fn block_pos(&self, index: usize) -> Vec2 {
        Vec2::new(self.first_x + index as f32 * self.step, self.lane_y)
    }

    /// Size of the bracket label and of the two readings.
    pub fn label_size(&self) -> f32 {
        (self.text * 0.62).clamp(12.0, 18.0)
    }

    /// Y of the bracket that marks a flip.
    pub fn bracket_y(&self) -> f32 {
        self.lane_y + self.block.y * 0.5 + BRACKET_RISE
    }

    /// Y of the breakpoint ticks, under the row.
    pub fn break_y(&self) -> f32 {
        self.lane_y - self.block.y * 0.5 - TICK_DROP
    }
}

/// A block number, the bracket label, or a caption line.
#[derive(Component)]
pub enum Part {
    /// Block `index` of the row.
    Block {
        /// Position in the row.
        index: usize,
    },
    /// The `rho(i, j)` label over the bracket.
    Bracket,
    /// Caption line `slot`.
    Caption {
        /// 0 is the move, 1 the counter.
        slot: usize,
    },
}

/// Spawns the block numbers, the bracket label and the captions.
fn render(ctx: &mut BuildCtx, trace: &ReversalTrace, layout: ReversalLayout) {
    for index in 0..trace.start.len() {
        let pos = layout.block_pos(index);
        Run::new("", Face::Mono, layout.text, theme::TEXT).draw(
            ctx,
            Vec2::new(
                pos.x,
                textgfx::baseline_of_middle(pos.y, Face::Mono, layout.text),
            ),
            Anchor::Center,
            (Part::Block { index }, ViewMarker::Reversal),
        );
    }

    Run::new("", Face::Mono, layout.label_size(), theme::WARM).draw(
        ctx,
        Vec2::new(0.0, layout.bracket_y() + LABEL_PAD),
        Anchor::Center,
        (Part::Bracket, ViewMarker::Reversal),
    );

    for slot in 0..2 {
        Run::new(
            "",
            Face::Ui,
            layout.label_size(),
            if slot == 0 {
                theme::TEXT_SECONDARY
            } else {
                theme::TEXT_DIM
            },
        )
        .draw(
            ctx,
            Vec2::new(
                layout.caption_x,
                layout.caption_y - slot as f32 * layout.caption_step,
            ),
            Anchor::West,
            (Part::Caption { slot }, ViewMarker::Reversal),
        );
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Repaints the row, the breakpoint ticks and the captions for `tick`.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<crate::loc::Loc>,
    mut gizmos: Gizmos,
    mut parts: Query<(&Part, &mut Text2d, &mut TextColor, &mut Transform)>,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let trace = &state.trace;
    let layout = state.layout;
    let lang = loc.lang;
    let tick = state.clamp(playback.tick());
    let blocks = trace.state_at(tick);
    let step = trace.step_at(tick);
    let gaps = reversal::gap_is_break(blocks);

    for (index, block) in blocks.iter().enumerate() {
        let pos = layout.block_pos(index);
        let in_span = step.is_some_and(|step| index >= step.from && index <= step.to);
        // One colour per state, outline and number alike: warm means the block
        // just moved, green means it is already in its own slot.
        let color = if in_span {
            theme::WARM
        } else if *block as usize == index + 1 {
            theme::MATCH
        } else {
            theme::TEXT_DIM
        };
        gizmos.rect_2d(pos, layout.block, color);
    }

    // Gap `index` sits before block `index`; the last gap sits after the row.
    // A broken gap gets a red tick, an adjacency a quiet connector.
    let break_y = layout.break_y();
    for (index, broken) in gaps.iter().enumerate() {
        let x = match index {
            0 => layout.block_pos(0).x - layout.step * 0.5,
            last if last >= blocks.len() => {
                layout.block_pos(blocks.len().saturating_sub(1)).x + layout.step * 0.5
            }
            between => {
                (layout.block_pos(between - 1).x + layout.block_pos(between).x) * 0.5
            }
        };
        if *broken {
            gizmos.line_2d(
                Vec2::new(x, break_y),
                Vec2::new(x, break_y - TICK_TAIL),
                theme::MISS,
            );
        } else {
            gizmos.line_2d(
                Vec2::new(x - layout.step * 0.2, layout.lane_y),
                Vec2::new(x + layout.step * 0.2, layout.lane_y),
                theme::MATCH,
            );
        }
    }

    // The flip, as a bracket over the span it turns around.
    let mut bracket = String::new();
    if let Some(step) = step {
        let from = layout.block_pos(step.from);
        let to = layout.block_pos(step.to);
        let y = layout.bracket_y();
        gizmos.line_2d(Vec2::new(from.x, y), Vec2::new(to.x, y), theme::WARM);
        for edge in [from.x, to.x] {
            gizmos.line_2d(Vec2::new(edge, y), Vec2::new(edge, y - 10.0), theme::WARM);
        }
        bracket = format!("rho({},{})", step.from + 1, step.to + 1);
    }

    // The counter line: what this move did to the breakpoint count.
    let last = trace.timeline_len().saturating_sub(1);
    let mut caption = [String::new(), String::new()];
    match step {
        Some(step) => {
            caption[0] = format!(
                "{} {}→{}",
                BREAKS.get(lang),
                step.breaks_before,
                step.breaks_after
            );
            caption[1] = if step.breaks_after == step.breaks_before {
                WASTED.get(lang).to_owned()
            } else {
                format!("{} {}..{}", FLIP.get(lang), step.from + 1, step.to + 1)
            };
        }
        None => {
            caption[0] = format!(
                "{} · {} {}",
                START.get(lang),
                BREAKS.get(lang),
                reversal::breakpoints(blocks)
            );
            caption[1] = format!("{} {}", BEST.get(lang), trace.optimal());
        }
    }
    if tick == last {
        caption[1] = format!(
            "{} · {} {} · {} {}",
            DONE_SHORT.get(lang),
            MOVES.get(lang),
            trace.steps().len(),
            BEST.get(lang),
            trace.optimal()
        );
    }

    for (part, mut text, mut color, mut transform) in &mut parts {
        match *part {
            Part::Block { index } => {
                let value = blocks.get(index).copied();
                let line = value.map_or_else(String::new, |value| value.to_string());
                if text.0 != line {
                    text.0 = line;
                }
                let pos = layout.block_pos(index);
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(
                        pos.x,
                        textgfx::baseline_of_middle(pos.y, Face::Mono, layout.text),
                    ),
                    Anchor::Center,
                    layout.text,
                );
                let in_span =
                    step.is_some_and(|step| index >= step.from && index <= step.to);
                color.0 = if in_span {
                    theme::WARM
                } else if value.is_some_and(|value| value as usize == index + 1) {
                    theme::MATCH
                } else {
                    theme::TEXT
                };
            }
            Part::Bracket => {
                if text.0 != bracket {
                    text.0 = bracket.clone();
                }
                if let Some(step) = step {
                    let from = layout.block_pos(step.from);
                    let to = layout.block_pos(step.to);
                    textgfx::place(
                        &mut transform,
                        &text.0,
                        Face::Mono,
                        Vec2::new((from.x + to.x) * 0.5, layout.bracket_y() + LABEL_PAD),
                        Anchor::Center,
                        layout.label_size(),
                    );
                }
            }
            Part::Caption { slot } => {
                let line = caption[slot].clone();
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
            scene: Some("reversal".to_owned()),
            ..Default::default()
        })
    }

    #[test]
    fn the_row_stays_inside_the_canvas() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        for count in [3usize, 6, 7, 9] {
            let layout = ReversalLayout::compute(&frame, count);
            let left = layout.block_pos(0).x - layout.block.x * 0.5;
            let right = layout.block_pos(count - 1).x + layout.block.x * 0.5;
            assert!(left >= frame.main.min.x, "{count} blocks run off the left");
            assert!(
                right <= frame.main.max.x,
                "{count} blocks run off the right"
            );
            assert!(layout.block.x > 0.0 && layout.block.y > 0.0);
            // The row is centred: its two ends mirror each other.
            assert!((left + right).abs() < 0.5, "{count} blocks are off centre");
            // The bracket and its label sit over the row, and the readings are
            // on the frame's footer, not under the row at a height of their own.
            let label = layout.bracket_y() + LABEL_PAD;
            assert!(label < frame.head, "{count} blocks: bracket under the head");
            assert!((layout.caption_y - frame.foot.strip).abs() < 1e-4);
            assert!(
                (layout.caption_y - layout.caption_step - frame.foot.note).abs() < 1e-4
            );
            // Both readings start on the frame's own left edge, so they line up
            // with every other screen's footer however many blocks there are.
            assert!((layout.caption_x - frame.left()).abs() < 1e-4);
            assert!(layout.break_y() > layout.caption_y);
        }
    }

    #[test]
    fn a_flip_always_names_a_span_inside_the_row() {
        for entry in reversal::EXAMPLES {
            for strategy in [Strategy::Greedy, Strategy::Optimal] {
                let trace = entry.trace(strategy);
                for step in trace.steps() {
                    assert!(step.from < step.to, "{} flipped a single block", entry.id);
                    assert!(
                        step.to < entry.blocks.len(),
                        "{} ran off the row",
                        entry.id
                    );
                }
            }
        }
    }

    #[test]
    fn the_caption_opens_with_the_question_and_ends_on_the_comparison() {
        let demo = demo();
        assert!(demo.narration(0, Lang::Zh).contains('？'));
        assert!(demo.narration(0, Lang::En).contains('?'));
        let last = demo.timeline_len() - 1;
        let zh = demo.narration(last, Lang::Zh);
        assert!(zh.contains('2'), "the optimum is missing: {zh}");
        assert!(demo.narration(last, Lang::En).contains("best"));
    }

    #[test]
    fn a_wasted_flip_is_called_out() {
        let demo = demo();
        let Some(state) = demo.driver::<State>() else {
            panic!("the reversal scene is not loaded");
        };
        let mut wasted = 0;
        for tick in 1..demo.timeline_len() {
            let Some(step) = state.trace.step_at(tick) else {
                continue;
            };
            if step.breaks_after != step.breaks_before {
                continue;
            }
            wasted += 1;
            for lang in [Lang::Zh, Lang::En] {
                let line = demo.narration(tick, lang);
                assert!(
                    line.contains(WASTED.get(lang)),
                    "{lang:?} did not flag the wasted flip: {line}"
                );
            }
        }
        assert_eq!(
            wasted, 3,
            "the greedy wastes three flips on the lecture row"
        );
    }

    #[test]
    fn the_stat_panel_holds_a_full_block() {
        let demo = demo();
        for tick in [0, demo.timeline_len() / 2, demo.timeline_len() - 1] {
            let stats = demo.stats(tick, Lang::Zh);
            assert!(stats.len() <= crate::hud::STAT_LINES);
            assert!(stats.iter().all(|row| !row.trim().is_empty()));
        }
    }

    #[test]
    fn the_strategy_toggle_keeps_the_replay_inside_its_own_trace() {
        let mut demo = demo();
        let mut previous = demo.timeline_len();
        for _ in 0..4 {
            demo.turn(0);
            let now = demo.timeline_len();
            assert!(now > 0);
            // Switching strategy re-runs the sort, so the number of states may
            // shrink; nothing outside the driver may retain the old tick.
            assert_ne!(now, previous, "the toggle changed nothing");
            previous = now;
        }
    }
}
