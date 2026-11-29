//! RNA folding: how one sequence pairs with itself, drawn as arcs.
//!
//! Every other table in this viewer is read row by row. This one is read by
//! increasing span, and the answer is not a number in a corner but a set of
//! arcs over the letters. The screen shows the two branches of the recurrence
//! as geometry: either base `j` is boxed (it stays unpaired) or an arc runs
//! from some `k` to `j`. The candidates are dashed, the winner is solid.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use helixplay_core::rna::{self, MIN_LOOP, PairRule, RnaMove, RnaTrace};

use crate::cli::Options;
use crate::loc::{Lang, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::theme;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Rna,
    name: Phrase::new("RNA 二级结构", "RNA folding"),
    subtitle: Phrase::new(
        "RNA 二级结构 · 弧线不许相交",
        "RNA folding · no crossing arcs",
    ),
    tagline: Phrase::new(
        "一条序列自己配自己，最多能配几对",
        "The most base pairs one sequence can form with itself",
    ),
    category: crate::scene::Category::Structure,
    aliases: &["rna", "fold", "folding", "nussinov", "structure"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// Rule label.
const RULE: Phrase = Phrase::new("配对规则", "rule");
/// Loop rule reminder.
const LOOP: Phrase = Phrase::new("最小环", "min loop");
/// Pair count label.
const PAIRS: Phrase = Phrase::new("对数", "pairs");
/// Cell counter.
const FILLED: Phrase = Phrase::new("已填", "filled");
/// Bases the traceback has decided.
const SETTLED: Phrase = Phrase::new("已定碱基", "settled");

/// The question, asked before any motion.
const OPENING: Phrase = Phrase::new(
    "问：这条 RNA 自己会折成什么样？答案是最多能配成几对，而且弧线不许相交",
    "Q: what does this RNA fold into? The answer is the most pairs it can form, with no arcs crossing",
);
/// The whole sequence is solved.
const TOTAL: Phrase = Phrase::new(
    "整条序列最多这么多对；右下角之外没有别的格子，E(0,n-1) 就是答案",
    "That is the most pairs the whole sequence allows; E(0, n-1) is the answer",
);
/// `j` stays unpaired.
const SKIP_WINS: Phrase = Phrase::new(
    "这个 j 不配：答案直接照抄左边一格",
    "this j stays unpaired: the answer is copied from the cell to its left",
);
/// Some `k` pairs with `j`.
const PAIR_WINS: Phrase = Phrase::new(
    "某个 k 配给 j，剩下的分成左右两段各自算",
    "some k pairs with j, and the rest splits into a left and a right stretch",
);
/// Traceback reveals a pair.
const TRACE_PAIR: Phrase = Phrase::new(
    "回溯配成一对；左右两段分开继续往回收",
    "traceback finds a pair; the two stretches inside it are read separately",
);
/// Traceback skips a base.
const TRACE_SKIP: Phrase = Phrase::new(
    "这一位不配对，向左缩一格继续回溯",
    "this base is unpaired, so step one to the left",
);

const HANDOUT_1: Phrase = Phrase::new(
    "一条 RNA 会自己折起来：配上的碱基连成弧线，弧线不许相交。最省事的错办法是从两头往中间配，一遇到不配的碱基就停了——右手边还有一大段没看。",
    "An RNA folds on itself: paired bases are joined by arcs, and arcs may not cross. The obvious wrong move is to pair inwards from both ends and stop at the first mismatch, leaving half the sequence unread.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "E(i,j) 问 i 到 j 最多几对：j 不配就抄 E(i,j-1)，某个 k 配给 j 就是 E(i,k-1)+1+E(k+1,j-1)。按长度从小到大填。",
    "E(i,j) asks the most pairs inside i..j: either j is unpaired and the answer is E(i,j-1), or some k pairs with j for E(i,k-1)+1+E(k+1,j-1).",
);
const HANDOUT_3: Phrase = Phrase::new(
    "按 → 一格：虚线是这次考虑过的每个 k，实线是选中的那个；方框表示 j 干脆不配。环里至少留四个碱基，所以 GGGAAAUCCC 只能配三档，不是四档。",
    "Press → once: dashed arcs are every k considered, the solid arc is the winner, and a box means j stays unpaired. A hairpin keeps four bases in its loop, so GGGAAAUCCC gets three rungs, not four.",
);

/// Folding state: which example, which rule, and the trace they produce.
pub struct State {
    index: usize,
    rule: PairRule,
    trace: RnaTrace,
    layout: RnaLayout,
    revision: u64,
}

impl State {
    /// Builds the first example for the command line.
    pub fn new(_options: &Options) -> Self {
        let rule = PairRule::Wobble;
        Self {
            index: 0,
            rule,
            trace: rna::EXAMPLES[0].trace(rule),
            layout: RnaLayout::default(),
            revision: 0,
        }
    }

    /// Current example.
    fn example(&self) -> &'static rna::RnaExample {
        &rna::EXAMPLES[self.index]
    }

    /// Re-folds after the example or the rule changed.
    fn refold(&mut self) {
        self.trace = self.example().trace(self.rule);
        self.revision += 1;
    }

    /// Tick clamped to the current trace, so a shorter fold cannot leave the
    /// replay past its end after `M` refolds the example.
    fn clamp(&self, tick: usize) -> usize {
        tick.min(self.trace.timeline_len().saturating_sub(1))
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Rna
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn phase(&self, tick: usize) -> Phase {
        if self.clamp(tick) < self.trace.fill_steps() {
            Phase::Fill
        } else {
            Phase::Trace
        }
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let tick = self.clamp(tick);
        let step = self.trace.step_at(tick);
        let cell = match step {
            Some(step) => format!("E({},{}) = {}", step.i, step.j, step.best),
            None => format!("{} {}", PAIRS.get(lang), self.trace.total_pairs()),
        };
        [
            format!("{} {}", RULE.get(lang), self.rule.label()),
            cell,
            format!("{} {}", LOOP.get(lang), MIN_LOOP),
            format!(
                "{} {}/{}",
                FILLED.get(lang),
                self.trace.revealed_cells(tick),
                self.trace.steps.len()
            ),
        ]
        .to_vec()
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let tick = self.clamp(tick);
        let fill = self.trace.fill_steps();
        let last_fill = fill.saturating_sub(1);
        let finished = fill > 0 && tick == last_fill;
        let body = if finished {
            // The whole sequence is solved: the answer is the widest stretch.
            format!(
                "E({},{}) = {}",
                0,
                self.trace.len().saturating_sub(1),
                self.trace.total_pairs()
            )
        } else if let Some(step) = self.trace.step_at(tick) {
            let tail = match step.chosen {
                RnaMove::Skip => SKIP_WINS,
                RnaMove::Pair(_) => PAIR_WINS,
            };
            format!(
                "E({},{}) = {}   {}",
                step.i,
                step.j,
                step.best,
                tail.get(lang)
            )
        } else {
            let revealed = self.trace.revealed_steps(tick);
            match self.trace.trace.get(revealed.saturating_sub(1)) {
                Some(rna::TraceStep::Paired(left, right)) => format!(
                    "{}   {} ({}) + {} ({})",
                    TRACE_PAIR.get(lang),
                    left + 1,
                    self.trace.bases[*left],
                    right + 1,
                    self.trace.bases[*right]
                ),
                Some(rna::TraceStep::Unpaired(index)) => {
                    format!("{}   {}", TRACE_SKIP.get(lang), index + 1)
                }
                None => String::new(),
            }
        };
        let lead = if tick == 0 {
            OPENING.get(lang)
        } else if finished {
            TOTAL.get(lang)
        } else {
            ""
        };
        if lead.is_empty() {
            body
        } else {
            format!("{lead}   {body}")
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
        self.index = (self.index + 1) % rna::EXAMPLES.len();
        self.refold();
    }

    fn toggle_parameter(&mut self) {
        self.rule = self.rule.toggled();
        self.refold();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = rna::EXAMPLES.iter().position(|entry| entry.id == id) else {
            return false;
        };
        self.index = index;
        self.refold();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.layout = RnaLayout::compute(ctx.window, self.trace.len());
        render(ctx, &self.trace, self.layout);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

/// Widest step between two bases.
const MAX_ADVANCE: f32 = 64.0;
/// Line segments a dashed arc is cut into.
const ARC_STEPS: usize = 32;

/// Geometry of the base row, the bracket under it and the readings below.
#[derive(Clone, Copy, Debug)]
pub struct RnaLayout {
    /// Horizontal step between bases.
    pub advance: f32,
    /// Font size of the letters.
    pub text: f32,
    /// X of the centre of base 0.
    pub first_x: f32,
    /// Vertical centre of the base row.
    pub lane_y: f32,
    /// Vertical centre of the 0-based numbering.
    pub index_y: f32,
    /// Vertical centre of the verdict line.
    pub verdict_y: f32,
    /// Vertical centre of the first branch line.
    pub branch_y: f32,
    /// Vertical step between the two branch lines.
    pub branch_step: f32,
}

impl Default for RnaLayout {
    fn default() -> Self {
        Self::compute(Vec2::new(1600.0, 900.0), 10)
    }
}

impl RnaLayout {
    /// Centres a row of `len` bases and stacks the readings under it.
    pub fn compute(window: Vec2, len: usize) -> Self {
        let span = (window.x * 0.7).max(240.0);
        let advance = (span / len.max(1) as f32).min(MAX_ADVANCE);
        Self {
            advance,
            text: (advance * 0.58).clamp(12.0, 26.0),
            first_x: -(len.max(1) as f32 - 1.0) * advance * 0.5,
            // The block is centred between the title gutter and the transport
            // bar: the arcs grow upward from the row, so the row sits high.
            lane_y: 10.0,
            index_y: -56.0,
            verdict_y: -104.0,
            branch_y: -142.0,
            branch_step: 34.0,
        }
    }

    /// Centre of base `index`.
    pub fn base_pos(&self, index: usize) -> Vec2 {
        Vec2::new(self.first_x + index as f32 * self.advance, self.lane_y)
    }

    /// Where an arc starts and ends: just above the letters.
    pub fn arc_base_y(&self) -> f32 {
        self.lane_y + self.text * 0.9
    }

    /// How tall an arc spanning `span` bases stands.
    ///
    /// Nested arcs have shorter spans, so a taller span always draws outside a
    /// shorter one and two arcs of one stem never sit on the same line.
    pub fn arc_height(span: usize) -> f32 {
        (24.0 + span as f32 * 20.0).min(300.0)
    }
}

/// A letter, its index number, or one of the readings under the row.
#[derive(Component)]
pub enum Part {
    /// Base `index` of the row.
    Base {
        /// Position in the sequence.
        index: usize,
    },
    /// The 0-based number under base `index`.
    Number {
        /// Position in the sequence.
        index: usize,
    },
    /// The verdict line, naming the cell and its answer.
    Verdict,
    /// One branch of the recurrence: slot 0 is "j unpaired", slot 1 the pair.
    Branch {
        /// Which of the two lines.
        slot: usize,
    },
}

/// Base colour by identity, so a stem reads as a run of complementary pairs.
fn base_color(base: char) -> Color {
    match base {
        'U' => theme::BASE_COLORS[0],
        'C' => theme::BASE_COLORS[1],
        'A' => theme::BASE_COLORS[2],
        'G' => theme::BASE_COLORS[3],
        _ => theme::TEXT_SECONDARY,
    }
}

/// Spawns the letters, the numbering and the caption.
fn render(ctx: &mut BuildCtx, trace: &RnaTrace, layout: RnaLayout) {
    for index in 0..trace.len() {
        let pos = layout.base_pos(index);
        ctx.commands.spawn((
            Text2d::new(trace.bases[index].to_string()),
            TextFont {
                font: ctx.mono.clone().into(),
                font_size: layout.text.into(),
                ..default()
            },
            TextColor(base_color(trace.bases[index])),
            Transform::from_xyz(pos.x, pos.y, 1.0),
            Part::Base { index },
            ViewMarker::Rna,
        ));
        ctx.commands.spawn((
            Text2d::new(index.to_string()),
            TextFont {
                font: ctx.mono.clone().into(),
                font_size: (layout.text * 0.46).into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Transform::from_xyz(pos.x, layout.index_y, 1.0),
            Part::Number { index },
            ViewMarker::Rna,
        ));
    }

    ctx.commands.spawn((
        Text2d::new(""),
        TextFont {
            font: ctx.font.clone().into(),
            font_size: (layout.text * 0.52).clamp(12.0, 18.0).into(),
            ..default()
        },
        TextColor(theme::TEXT_SECONDARY),
        // Left-aligned from the row's first base: a centred line of prose runs
        // off the window edge once the sequence is short.
        Anchor::CENTER_LEFT,
        Transform::from_xyz(
            layout.first_x - layout.advance * 0.5,
            layout.verdict_y,
            1.0,
        ),
        Part::Verdict,
        ViewMarker::Rna,
    ));

    // The two branches of the recurrence, under the verdict. Text font, not
    // mono: these lines mix prose with indices, and mono carries no hanzi.
    for slot in 0..2 {
        ctx.commands.spawn((
            Text2d::new(""),
            TextFont {
                font: ctx.font.clone().into(),
                font_size: (layout.text * 0.46).clamp(11.0, 16.0).into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(
                layout.first_x - layout.advance * 0.5,
                layout.branch_y - slot as f32 * layout.branch_step,
                1.0,
            ),
            Part::Branch { slot },
            ViewMarker::Rna,
        ));
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Points of a half-ellipse from `left.x` to `right.x`, standing `height` up.
fn arc_points(left: Vec2, right: Vec2, height: f32) -> Vec<Vec2> {
    let mid = (left.x + right.x) * 0.5;
    let half = (right.x - left.x) * 0.5;
    (0..=ARC_STEPS)
        .map(|step| {
            let theta = std::f32::consts::PI * step as f32 / ARC_STEPS as f32;
            Vec2::new(mid - half * theta.cos(), left.y + height * theta.sin())
        })
        .collect()
}

/// A solid arc between two bases.
fn solid_arc(gizmos: &mut Gizmos, from: Vec2, to: Vec2, height: f32, color: Color) {
    gizmos.linestrip_2d(arc_points(from, to, height), color);
}

/// A dashed arc: every other segment is skipped.
///
/// Dash rather than a fainter line, because a 1 px line at low alpha is
/// invisible at the sizes this screen is read at.
fn dashed_arc(gizmos: &mut Gizmos, from: Vec2, to: Vec2, height: f32, color: Color) {
    let points = arc_points(from, to, height);
    for pair in points.chunks(2) {
        if let [start, end] = *pair {
            gizmos.line_2d(start, end, color);
        }
    }
}

/// Repaints the bracket, the candidate arcs and the caption for the `tick`.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<crate::loc::Loc>,
    mut gizmos: Gizmos,
    mut parts: Query<(&Part, &mut Text2d, &mut TextColor)>,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let trace = &state.trace;
    let layout = state.layout;
    let lang = loc.lang;
    let tick = state.clamp(playback.tick());
    let step = trace.step_at(tick);
    let revealed = trace.revealed_steps(tick);
    let pairs = trace.revealed_pairs(tick);
    let settled = trace.settled(tick);
    // The pair the newest traceback step produced, if it made one.
    let current = match trace.trace.get(revealed.saturating_sub(1)) {
        Some(rna::TraceStep::Paired(left, right)) => Some((*left, *right)),
        _ => None,
    };

    let mut caption = String::new();
    let mut branches = [String::new(), String::new()];
    let mut winner = 0usize;
    if let Some(step) = step {
        // The stretch this cell solves, marked under the row.
        let bracket_y = layout.lane_y - 30.0;
        let start = layout.base_pos(step.i);
        let stop = layout.base_pos(step.j);
        gizmos.line_2d(
            Vec2::new(start.x, bracket_y),
            Vec2::new(stop.x, bracket_y),
            theme::ACCENT,
        );
        for edge in [start.x, stop.x] {
            gizmos.line_2d(
                Vec2::new(edge, bracket_y),
                Vec2::new(edge, bracket_y + 12.0),
                theme::ACCENT,
            );
        }

        // Every pairable k is a dashed arc; the winner is the solid one.
        for candidate in &step.candidates {
            let RnaMove::Pair(k) = candidate.choice else {
                continue;
            };
            let from = Vec2::new(layout.base_pos(k).x, layout.arc_base_y());
            let to = Vec2::new(stop.x, layout.arc_base_y());
            let height = RnaLayout::arc_height(step.j - k);
            if candidate.choice == step.chosen {
                solid_arc(&mut gizmos, from, to, height, theme::WARM);
            } else {
                dashed_arc(&mut gizmos, from, to, height, theme::GAP);
            }
        }
        if step.chosen == RnaMove::Skip {
            // `j` is boxed: it stays unpaired inside this subproblem.
            gizmos.rect_2d(
                stop,
                Vec2::new((layout.advance * 0.92).max(18.0), layout.text * 1.3),
                theme::WARM,
            );
        }

        caption = format!("E({},{}) = {}", step.i, step.j, step.best);
        // The recurrence, spelled out: what `j` unpaired scores, and what the
        // best pair involving `j` scores. The winner is the warm line.
        let skip = step
            .candidates
            .first()
            .map_or(0, |candidate| candidate.count);
        branches[0] = format!("j 不配：E({},{}) = {skip}", step.i, step.j - 1);
        match step
            .candidates
            .iter()
            .filter(|candidate| matches!(candidate.choice, RnaMove::Pair(_)))
            .max_by_key(|candidate| candidate.count)
        {
            Some(candidate) => {
                let RnaMove::Pair(k) = candidate.choice else {
                    unreachable!("filtered to pair branches")
                };
                let left = if k > step.i {
                    trace.best_of(step.i, k - 1)
                } else {
                    0
                };
                let right = trace.best_of(k + 1, step.j - 1);
                // `k == i` leaves nothing to the left, so the left term is the
                // empty stretch rather than a cell that does not exist.
                let left_term = if k > step.i {
                    format!("E({},{})", step.i, k - 1)
                } else {
                    "0".to_owned()
                };
                branches[1] = format!(
                    "k={k} 配给 j：{left_term} + 1 + E({},{}) = {left} + 1 + {right} = {}",
                    k + 1,
                    step.j - 1,
                    candidate.count
                );
            }
            None => branches[1] = format!("没有 k 能配给 j={}", step.j),
        }
        winner = usize::from(step.chosen != RnaMove::Skip);
    } else {
        // Traceback: every settled pair is an arc, the newest one warm.
        for pair in &pairs {
            let from = layout.base_pos(pair.0);
            let to = layout.base_pos(pair.1);
            let color = if Some(*pair) == current {
                theme::WARM
            } else {
                theme::ACCENT
            };
            solid_arc(
                &mut gizmos,
                Vec2::new(from.x, layout.arc_base_y()),
                Vec2::new(to.x, layout.arc_base_y()),
                RnaLayout::arc_height(pair.1 - pair.0),
                color,
            );
        }
        // Settled and unpaired: a tick under the letter.
        for (index, done) in settled.iter().enumerate() {
            let paired = pairs.iter().any(|pair| pair.0 == index || pair.1 == index);
            if !*done || paired {
                continue;
            }
            let pos = layout.base_pos(index);
            gizmos.line_2d(
                Vec2::new(pos.x - 3.0, layout.index_y + 12.0),
                Vec2::new(pos.x + 3.0, layout.index_y + 12.0),
                theme::TEXT_DIM,
            );
        }
    }

    if caption.is_empty() {
        // Traceback: the verdict is the progress, the two lines name the pair
        // the newest step produced and how many bases are settled.
        caption = format!(
            "{} {}/{}",
            PAIRS.get(lang),
            pairs.len(),
            trace.total_pairs()
        );
        branches[0] = match current {
            Some((left, right)) => format!(
                "({left}, {right})  {} - {}",
                trace.bases[left], trace.bases[right]
            ),
            None => String::new(),
        };
        branches[1] = format!(
            "{} {}",
            SETTLED.get(lang),
            settled.iter().filter(|done| **done).count()
        );
        winner = 0;
    }

    for (part, mut text, mut color) in &mut parts {
        match *part {
            Part::Branch { slot } => {
                if text.0 != branches[slot] {
                    text.0 = branches[slot].clone();
                }
                color.0 = if slot == winner {
                    theme::WARM
                } else {
                    theme::TEXT_DIM
                };
            }
            Part::Base { index } => {
                // Inside the stretch being solved the letter keeps its own
                // colour; outside it the letter steps back.
                color.0 = if let Some(step) = step {
                    if index >= step.i && index <= step.j {
                        base_color(trace.bases[index])
                    } else {
                        theme::TEXT_DIM
                    }
                } else if current.is_some_and(|pair| pair.0 == index || pair.1 == index)
                {
                    theme::WARM
                } else if settled[index] {
                    base_color(trace.bases[index])
                } else {
                    theme::TEXT_DIM
                };
            }
            Part::Number { index } => {
                let marked = step.is_some_and(|step| index == step.i || index == step.j);
                color.0 = if marked {
                    theme::ACCENT
                } else {
                    theme::TEXT_DIM
                };
            }
            Part::Verdict => {
                if text.0 != caption {
                    text.0 = caption.clone();
                }
                color.0 = theme::TEXT_SECONDARY;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_row_stays_inside_the_window() {
        let window = Vec2::new(1600.0, 900.0);
        for len in [10usize, 16, 40] {
            let layout = RnaLayout::compute(window, len);
            let first = layout.base_pos(0).x;
            let last = layout.base_pos(len - 1).x;
            assert!(first > -window.x * 0.5, "{len} runs off the left");
            assert!(last < window.x * 0.5, "{len} runs off the right");
            assert!((first + last).abs() < 0.5, "{len} is not centred");
            assert!(layout.index_y < layout.lane_y);
            assert!(layout.verdict_y < layout.index_y);
        }
    }

    #[test]
    fn a_wider_span_always_draws_outside_a_narrower_one() {
        // Heights grow with the span so nested arcs never share a line, and
        // stop at 300 so a long stretch does not leave the window.
        for span in MIN_LOOP..12usize {
            assert!(
                RnaLayout::arc_height(span) < RnaLayout::arc_height(span + 1),
                "span {span} does not grow"
            );
        }
        assert_eq!(RnaLayout::arc_height(100), 300.0);
        // The narrowest legal arc still clears the letters.
        assert!(RnaLayout::arc_height(MIN_LOOP + 1) >= 80.0);
    }

    #[test]
    fn an_arc_starts_and_ends_on_its_two_bases() {
        let left = Vec2::new(-20.0, 0.0);
        let right = Vec2::new(60.0, 0.0);
        let points = arc_points(left, right, 40.0);
        assert_eq!(*points.first().unwrap(), left);
        assert!((points.last().unwrap().x - right.x).abs() < 0.01);
        assert!((points.last().unwrap().y - right.y).abs() < 0.01);
        let top = points
            .iter()
            .fold(f32::MIN, |best, point| best.max(point.y));
        assert!((top - 40.0).abs() < 0.5, "apex is {top}, not the height");
    }

    #[test]
    fn the_panel_names_the_cell_and_the_cells_filled() {
        let demo = Demo::new(&Options {
            scene: Some("rna".to_owned()),
            ..Default::default()
        });
        let first = demo.stats(0, Lang::En);
        assert_eq!(first[0], "rule AU GC GU");
        assert_eq!(first[1], "E(0,5) = 0");
        assert_eq!(first[2], "min loop 4");
        assert_eq!(first[3], "filled 1/15");
    }

    #[test]
    fn the_caption_opens_with_the_question_and_names_the_cell_it_fills() {
        let demo = Demo::new(&Options {
            scene: Some("rna".to_owned()),
            ..Default::default()
        });
        assert!(demo.narration(0, Lang::Zh).contains('？'));
        assert!(demo.narration(0, Lang::En).contains('?'));
        // Every fill tick names its own cell; the traceback names bases.
        for tick in 1..demo.timeline_len() {
            assert!(!demo.narration(tick, Lang::Zh).is_empty(), "tick {tick}");
        }
        assert!(
            demo.narration(0, Lang::En).contains("E(0,5)"),
            "tick 0 must name the cell it fills, not only ask the question"
        );
        assert!(demo.narration(1, Lang::En).contains("E(1,6)"));
        let last = demo.narration(demo.timeline_len() - 1, Lang::En);
        assert!(last.contains("traceback"), "{last}");
    }

    #[test]
    fn flipping_the_rule_changes_the_answer_and_rebuilds() {
        let mut demo = Demo::new(&Options {
            scene: Some("rna".to_owned()),
            example: Some("rna-wobble".to_owned()),
            ..Default::default()
        });
        let loose = demo.timeline_len();
        let revision = demo.current().revision();
        demo.toggle_parameter();
        assert!(demo.current().revision() > revision);
        assert_ne!(demo.timeline_len(), loose);
        assert_eq!(demo.stats(0, Lang::En)[0], "rule AU GC");
    }

    #[test]
    fn an_example_id_opens_its_own_fold() {
        let demo = Demo::new(&Options {
            example: Some("rna-split".to_owned()),
            ..Default::default()
        });
        assert_eq!(demo.scene(), Scene::Rna);
        assert!(demo.timeline_len() > 1);
        assert!(demo.subtitle(Lang::Zh).contains("独茎"));
    }
}
