//! RNA folding: how one sequence pairs with itself, drawn as arcs.
//!
//! Every other table in this viewer is read row by row. This one is read by
//! increasing span, and the answer is not a number in a corner but a set of
//! arcs over the letters. The screen shows the two branches of the recurrence
//! as geometry: either base `j` is boxed (it stays unpaired) or an arc runs
//! from some `k` to `j`. The candidates are dashed, the winner is solid.

use bevy::prelude::*;
use helixplay_core::rna::{
    self, MIN_LOOP, Objective, PairRule, RnaCandidate, RnaMove, RnaTrace, Scoring,
    energy,
};

use crate::cli::Options;
use crate::layout::{Frame, Slot, Template};
use crate::loc::{Lang, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Demo, Driver, Knob, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;
use helixlang::Anchor;

/// A base row with the arcs over it, and the three readings are the frame's
/// three footer lines.
const PAGE: Template = Template::FigureCaption;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Rna,
    name: Phrase::new("RNA 二级结构", "RNA folding"),
    subtitle: Phrase::new(
        "RNA 二级结构 · 弧线不许相交",
        "RNA folding · no crossing arcs",
    ),
    tagline: Phrase::new(
        "一条序列自己配自己：最多几对，或者最省多少能量",
        "The most pairs one sequence can form with itself, or the lowest energy",
    ),
    template: PAGE,
    category: crate::scene::Category::Multiple,
    aliases: &["rna", "fold", "folding", "nussinov", "structure", "energy"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3, HANDOUT_4],
};

/// What the recurrence is optimizing.
const GOAL: Phrase = Phrase::new("目标", "goal");
/// The two objectives, as the statistics panel names them.
const GOAL_PAIRS: Phrase = Phrase::new("数对", "pairs");
const GOAL_ENERGY: Phrase = Phrase::new("能量", "energy");
/// Loop rule reminder.
const LOOP: Phrase = Phrase::new("最小环", "min loop");
/// Cell counter.
const FILLED: Phrase = Phrase::new("已填", "filled");
/// Bases the traceback has decided.
const SETTLED: Phrase = Phrase::new("已定碱基", "settled");

/// The question, asked before any motion: counting.
const OPENING_PAIRS: Phrase = Phrase::new(
    "这条 RNA 自己会折成什么样？答案是配成最多对，且弧线不许相交",
    "How does this RNA fold? The most pairs, with no arcs crossing",
);
/// The question again, this time with a price on every pair.
const OPENING_ENERGY: Phrase = Phrase::new(
    "同一个问题，但每对都有价：GC -3、AU -2、GU -1，哪种配法能量最低？",
    "The same question with a price per pair, GC -3, AU -2, GU -1: which pairing has the lowest energy?",
);
/// The whole sequence is solved by counting.
const TOTAL_PAIRS: Phrase = Phrase::new(
    "整条序列最多这么多对；右下角之外没有别的格子，E(0,n-1) 就是答案",
    "That is the most pairs the whole sequence allows; E(0, n-1) is the answer",
);
/// The whole sequence is solved by pricing.
const TOTAL_ENERGY: Phrase = Phrase::new(
    "整条序列最低就是这个能量，越负越稳；E(0,n-1) 就是答案",
    "That is the lowest energy the sequence allows, and lower is steadier; E(0, n-1) is the answer",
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
    "一条 RNA 会自身折叠：配对的碱基连成弧线，弧线不得相交。最直接的做法是从两端向中间配对，遇到不能配对的碱基即停止，右端往往还有一大段未被考虑。",
    "An RNA folds on itself: paired bases form arcs, and the arcs may not cross. The direct approach pairs from both ends inwards and stops at the first base that will not pair, leaving a long stretch on the right unexamined.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "E(i,j) 表示 i 到 j 之间最多能配成多少对：若 j 不配对，取 E(i,j-1)；若 j 与某个 k 配对，取 E(i,k-1) + 1 + E(k+1,j-1)。按区间长度由小到大填表。",
    "E(i,j) is the most pairs between i and j: if j is unpaired, E(i,j-1); if j pairs with some k, E(i,k-1) + 1 + E(k+1,j-1). Fill the table by increasing interval length.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "按 → 逐步查看：虚线为本次考虑过的每个 k，实线为选中的 k；方框表示 j 不参与配对。本模型要求环内至少 4 个碱基，故 GGGAAAUCCC 只能配成 3 对，而非 4 对。",
    "Step with → to see each k considered as a dashed arc and the chosen one solid; a box means j stays unpaired. This model needs at least four bases in a loop, so GGGAAAUCCC forms three pairs, not four.",
);
const HANDOUT_4: Phrase = Phrase::new(
    "控制条切换计分方式：数对只计配成几对；能量按 GC -3、AU -2、GU -1 求和取最小值。GGCAAAAGCCUUUU 数对得 4 对（含 G-U），能量只得 3 对 GC，-9 优于 -6。",
    "The dial switches the objective: maximise pairs, or minimise energy with GC -3, AU -2 and GU -1. GGCAAAAGCCUUUU gives 4 pairs by count, G-U included, but 3 G-C pairs by energy, where -9 beats -6.",
);

/// The scoring table, as the statistics panel names it.
fn goal_label(scoring: Scoring, lang: Lang) -> String {
    match scoring.objective {
        Objective::Pairs => {
            format!("{} · {}", GOAL_PAIRS.get(lang), scoring.rule.label())
        }
        // The three numbers are spelled out in the branch lines, where a pair
        // is actually weighed; the panel only has to name the unit.
        Objective::Energy => format!("{} · kcal/mol", GOAL_ENERGY.get(lang)),
    }
}

/// Folding state: which example, which scoring table, and the trace they make.
pub struct State {
    index: usize,
    scoring: Scoring,
    trace: RnaTrace,
    layout: RnaLayout,
    revision: u64,
}

impl State {
    /// Builds the first example with the middle goal: pairs under the wobble
    /// rule. The bar's goal button walks the three from there (`--turn 0`
    /// reaches energy), which is why the goal is not a flag of its own.
    pub fn new(_options: &Options) -> Self {
        let scoring = Scoring {
            rule: PairRule::Wobble,
            objective: Objective::Pairs,
        };
        Self {
            index: 0,
            scoring,
            trace: rna::EXAMPLES[0].trace(scoring),
            layout: RnaLayout::default(),
            revision: 0,
        }
    }

    /// Current example.
    fn example(&self) -> &'static rna::RnaExample {
        &rna::EXAMPLES[self.index]
    }

    /// Re-folds after the example or the scoring table changed.
    fn refold(&mut self) {
        self.trace = self.example().trace(self.scoring);
        self.revision += 1;
    }

    /// Tick clamped to the current trace, so a shorter fold cannot leave the
    /// replay past its end after the button refolds the example.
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
            // Traceback: the root cell already holds the answer, whether that
            // answer is a pair count or an energy.
            None => format!(
                "E(0,{}) = {}",
                self.trace.len().saturating_sub(1),
                self.trace.total()
            ),
        };
        [
            format!("{} {}", GOAL.get(lang), goal_label(self.scoring, lang)),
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
        let pricing = self.scoring.objective == Objective::Energy;
        let body = if finished {
            // The whole sequence is solved: the answer is the widest stretch.
            format!(
                "E({},{}) = {}",
                0,
                self.trace.len().saturating_sub(1),
                self.trace.total()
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
            if pricing {
                OPENING_ENERGY.get(lang)
            } else {
                OPENING_PAIRS.get(lang)
            }
        } else if finished {
            if pricing {
                TOTAL_ENERGY.get(lang)
            } else {
                TOTAL_PAIRS.get(lang)
            }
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

    fn example_count(&self) -> usize {
        rna::EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % rna::EXAMPLES.len();
        self.refold();
    }

    fn knobs(&self, lang: Lang) -> Vec<Knob> {
        vec![Knob::new(GOAL, goal_label(self.scoring, lang))]
    }

    fn turn(&mut self, index: usize) {
        if index != 0 {
            return;
        }
        self.scoring = self.scoring.next();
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
        self.layout = RnaLayout::compute(&Frame::of(ctx.window, PAGE), self.trace.len());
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
/// Room left above the tallest arc, and above and below the whole picture.
const PICTURE_PAD: f32 = 16.0;
/// How far under the row the numbering sits.
const INDEX_DROP: f32 = 58.0;
/// Gap between the letters and the bracket that marks the cell.
const BRACKET_DROP: f32 = 30.0;
/// Length of a bracket's end ticks.
const BRACKET_TICK: f32 = 12.0;
/// Smallest arc the row will squeeze itself to allow.
const MIN_ARC: f32 = 80.0;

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
    /// Tallest an arc may stand on this screen.
    pub arc_cap: f32,
    /// Baseline of the verdict line: the frame's first footer line.
    pub verdict_y: f32,
    /// Baseline of the first branch line.
    pub branch_y: f32,
    /// Baseline step between the two branch lines.
    pub branch_step: f32,
    /// X both readings start at.
    pub read_x: f32,
}

impl Default for RnaLayout {
    fn default() -> Self {
        Self::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE), 10)
    }
}

impl RnaLayout {
    /// Centres a row of `len` bases between the heading and the readings.
    ///
    /// The readings used to sit at `-104 / -142 / -176`, heights this scene
    /// picked alone; they are the same three lines every screen has, so they
    /// move to `foot.strip` / `foot.note` / `foot.closing`. The row then has to
    /// fit between the heading and that first line, which is one free number:
    /// how tall the arcs may stand.
    pub fn compute(frame: &Frame, len: usize) -> Self {
        let stage = frame.main;
        let span = (stage.width() * 0.7).max(240.0);
        let advance = (span / len.max(1) as f32).min(MAX_ADVANCE);
        let text = (advance * 0.58).clamp(12.0, 26.0);

        let band_top = frame.head - PICTURE_PAD;
        let band_bottom = frame.foot.strip + PICTURE_PAD;
        let below = INDEX_DROP + text * 0.46 * 0.5;
        let letters = text * 0.9;
        let room = (band_top - band_bottom - below - letters).max(MIN_ARC);
        // Tall enough for the widest arc this sequence can form, and no taller
        // than the band allows.
        let wanted = Self::arc_height(len.saturating_sub(1).max(MIN_LOOP + 1));
        let arc_cap = wanted.min(room).max(MIN_ARC);
        // Arcs shorter than the band allows leave the picture floating at the
        // top; give the spare room back to both ends.
        let slack = ((room - arc_cap) * 0.5).max(0.0);
        let lane_y = band_top - letters - arc_cap - slack;

        Self {
            advance,
            text,
            first_x: stage.center().x - (len.max(1) as f32 - 1.0) * advance * 0.5,
            lane_y,
            index_y: lane_y - INDEX_DROP,
            arc_cap,
            verdict_y: frame.foot.strip,
            branch_y: frame.foot.note,
            branch_step: frame.foot.note - frame.foot.closing,
            read_x: frame.left(),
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

    /// The bracket marking the cell being solved, under the row.
    pub fn bracket_y(&self) -> f32 {
        self.lane_y - BRACKET_DROP
    }

    /// How tall an arc spanning `span` bases stands, before this screen's cap.
    ///
    /// Nested arcs have shorter spans, so a taller span always draws outside a
    /// shorter one and two arcs of one stem never sit on the same line.
    pub fn arc_height(span: usize) -> f32 {
        (24.0 + span as f32 * 20.0).min(300.0)
    }

    /// How tall it actually stands here.
    pub fn arc_reach(&self, span: usize) -> f32 {
        Self::arc_height(span).min(self.arc_cap)
    }

    /// Size of the 0-based numbering.
    pub fn number_size(&self) -> f32 {
        self.text * 0.46
    }

    /// Size of the verdict line.
    pub fn read_size(&self) -> f32 {
        (self.text * 0.52).clamp(12.0, 18.0)
    }

    /// Size of the two branch lines.
    pub fn branch_size(&self) -> f32 {
        (self.text * 0.46).clamp(11.0, 16.0)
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

/// Spawns the letters, the numbering and the three readings.
fn render(ctx: &mut BuildCtx, trace: &RnaTrace, layout: RnaLayout) {
    for index in 0..trace.len() {
        let pos = layout.base_pos(index);
        Run::new("", Face::Mono, layout.text, base_color(trace.bases[index])).draw(
            ctx,
            Vec2::new(
                pos.x,
                textgfx::baseline_of_middle(pos.y, Face::Mono, layout.text),
            ),
            Anchor::Center,
            (Part::Base { index }, ViewMarker::Rna),
        );
        Run::new("", Face::Mono, layout.number_size(), theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(
                pos.x,
                textgfx::baseline_of_middle(
                    layout.index_y,
                    Face::Mono,
                    layout.number_size(),
                ),
            ),
            Anchor::Center,
            (Part::Number { index }, ViewMarker::Rna),
        );
    }

    // The readings start at the frame's left edge, not at the row's first base:
    // a line of prose anchored to the row runs off the window once the sequence
    // is short, and two screens' captions would not line up.
    Run::new("", Face::Ui, layout.read_size(), theme::TEXT_SECONDARY).draw(
        ctx,
        Vec2::new(layout.read_x, layout.verdict_y),
        Anchor::West,
        (Part::Verdict, ViewMarker::Rna),
    );

    // The two branches of the recurrence, under the verdict. Ui, not mono:
    // these lines mix prose with indices, and mono carries no hanzi.
    for slot in 0..2 {
        Run::new("", Face::Ui, layout.branch_size(), theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(
                layout.read_x,
                layout.branch_y - slot as f32 * layout.branch_step,
            ),
            Anchor::West,
            (Part::Branch { slot }, ViewMarker::Rna),
        );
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
    mut parts: Query<(&Part, &mut Text2d, &mut TextColor, &mut Transform)>,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let trace = &state.trace;
    let scoring = trace.scoring;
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
        let bracket_y = layout.bracket_y();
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
                Vec2::new(edge, bracket_y + BRACKET_TICK),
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
            let height = layout.arc_reach(step.j - k);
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
            .map_or(0, |candidate| candidate.value);
        // The two branch lines are prose with indices in them, so they are
        // built per language rather than stored as one phrase with holes.
        branches[0] = match lang {
            Lang::Zh => format!("j 不配：E({},{}) = {skip}", step.i, step.j - 1),
            Lang::En => format!("j unpaired: E({},{}) = {skip}", step.i, step.j - 1),
        };
        // The best pair branch under the current table, which is the largest
        // value when counting and the smallest when pricing.
        let best_pair = step
            .candidates
            .iter()
            .filter(|candidate| matches!(candidate.choice, RnaMove::Pair(_)))
            .fold(None, |best: Option<&RnaCandidate>, candidate| match best {
                Some(best) if !scoring.beats(candidate.value, best.value) => Some(best),
                _ => Some(candidate),
            });
        match best_pair {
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
                // `+ 1` when counting, the pair's own price when pricing. A
                // negative price is bracketed so the line still reads as a sum.
                let term = match scoring.objective {
                    Objective::Pairs => "+ 1".to_owned(),
                    Objective::Energy => {
                        format!("+ ({})", energy(trace.bases[k], trace.bases[step.j]))
                    }
                };
                let (i, j, value) = (k + 1, step.j - 1, candidate.value);
                branches[1] = match lang {
                    Lang::Zh => format!(
                        "k={k} 配给 j：{left_term} {term} + E({i},{j}) = {left} {term} + {right} = {value}"
                    ),
                    Lang::En => format!(
                        "k={k} pairs with j: {left_term} {term} + E({i},{j}) = {left} {term} + {right} = {value}"
                    ),
                };
            }
            None => {
                branches[1] = match lang {
                    Lang::Zh => format!("没有 k 能配给 j={}", step.j),
                    Lang::En => format!("no k can pair with j={}", step.j),
                };
            }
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
                layout.arc_reach(pair.1 - pair.0),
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
        // Traceback: the verdict is the running total against the answer, the
        // two lines name the pair the newest step produced and how many bases
        // are settled. Under pricing the running total is what the arcs so far
        // are worth, which is why it climbs towards zero.
        let folded = trace
            .trace
            .iter()
            .filter(|step| matches!(step, rna::TraceStep::Paired(_, _)))
            .count();
        caption = format!("{} {}/{folded}", GOAL_PAIRS.get(lang), pairs.len());
        if scoring.objective == Objective::Energy {
            // The pairs are the progress; the running price is what they are
            // worth so far, and it only ever grows towards the answer.
            let running: i32 = pairs
                .iter()
                .map(|(left, right)| energy(trace.bases[*left], trace.bases[*right]))
                .sum();
            caption.push_str(&format!(" · {} {running}", GOAL_ENERGY.get(lang)));
        }
        branches[0] = match current {
            Some((left, right)) => {
                let price = match scoring.objective {
                    Objective::Pairs => String::new(),
                    Objective::Energy => {
                        format!("  ({})", energy(trace.bases[left], trace.bases[right]))
                    }
                };
                format!(
                    "({left}, {right})  {} - {}{price}",
                    trace.bases[left], trace.bases[right]
                )
            }
            None => String::new(),
        };
        branches[1] = format!(
            "{} {}",
            SETTLED.get(lang),
            settled.iter().filter(|done| **done).count()
        );
        winner = 0;
    }

    for (part, mut text, mut color, mut transform) in &mut parts {
        match *part {
            Part::Branch { slot } => {
                if text.0 != branches[slot] {
                    text.0 = branches[slot].clone();
                }
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    Vec2::new(
                        layout.read_x,
                        layout.branch_y - slot as f32 * layout.branch_step,
                    ),
                    Anchor::West,
                    layout.branch_size(),
                );
                color.0 = if slot == winner {
                    theme::WARM
                } else {
                    theme::TEXT_DIM
                };
            }
            Part::Base { index } => {
                let letter = trace.bases[index].to_string();
                if text.0 != letter {
                    text.0 = letter;
                }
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
                let number = index.to_string();
                if text.0 != number {
                    text.0 = number;
                }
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
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    Vec2::new(layout.read_x, layout.verdict_y),
                    Anchor::West,
                    layout.read_size(),
                );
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
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        for len in [10usize, 16, 40] {
            let layout = RnaLayout::compute(&frame, len);
            let first = layout.base_pos(0).x - layout.advance * 0.5;
            let last = layout.base_pos(len - 1).x + layout.advance * 0.5;
            assert!(first >= frame.main.min.x, "{len} runs off the left");
            assert!(last <= frame.main.max.x, "{len} runs off the right");
            assert!((first + last).abs() < 0.5, "{len} is not centred");
            // The arcs and the numbering both stay between the heading and the
            // first footer line.
            let top = layout.arc_base_y() + layout.arc_reach(len - 1);
            assert!(top < frame.head, "{len}: the tallest arc hits the head");
            let bottom = layout.index_y - layout.number_size() * 0.5;
            assert!(
                bottom > frame.foot.strip,
                "{len}: the numbering reaches the verdict"
            );
            // The three readings are the frame's three footer lines.
            assert!((layout.verdict_y - frame.foot.strip).abs() < 1e-4);
            assert!((layout.branch_y - frame.foot.note).abs() < 1e-4);
            assert!(
                (layout.branch_y - layout.branch_step - frame.foot.closing).abs() < 1e-4
            );
            assert!((layout.read_x - frame.left()).abs() < 1e-4);
            // A picture that does not need the whole band gets the spare room
            // split evenly, so the arcs are not pinned to the heading.
            if layout.arc_cap < 300.0 {
                let band_top = frame.head - PICTURE_PAD;
                let band_bottom = frame.foot.strip + PICTURE_PAD;
                let over = band_top - top;
                let under = bottom - band_bottom;
                assert!(
                    (over - under).abs() < 0.5,
                    "{len}: {over} over, {under} under"
                );
            }
            assert!(layout.arc_cap >= MIN_ARC);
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
        // On a screen too short for the widest arc, the cap holds and nesting
        // survives: a wider span still draws outside a narrower one.
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let tight = RnaLayout::compute(&frame, 40);
        for span in MIN_LOOP..30usize {
            assert!(tight.arc_reach(span) <= tight.arc_reach(span + 1));
        }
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
        assert_eq!(first[0], "goal pairs · AU GC GU");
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
    fn the_m_key_cycles_three_tables_and_comes_home() {
        let mut demo = Demo::new(&Options {
            scene: Some("rna".to_owned()),
            example: Some("rna-wobble".to_owned()),
            ..Default::default()
        });
        let counted = demo.stats(demo.timeline_len() - 1, Lang::En)[1].clone();
        let revision = demo.current().revision();

        demo.turn(0);
        assert!(demo.current().revision() > revision, "no refold on M");
        assert_eq!(demo.stats(0, Lang::En)[0], "goal energy · kcal/mol");
        let priced = demo.stats(demo.timeline_len() - 1, Lang::En)[1].clone();
        assert_ne!(counted, priced, "pricing did not change the answer");

        // Two more presses: back through the strict table and home.
        demo.turn(0);
        assert_eq!(demo.stats(0, Lang::En)[0], "goal pairs · AU GC");
        demo.turn(0);
        assert_eq!(demo.stats(0, Lang::En)[0], "goal pairs · AU GC GU");
        assert_eq!(
            demo.stats(demo.timeline_len() - 1, Lang::En)[1],
            counted,
            "the cycle does not close on the same answer"
        );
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
