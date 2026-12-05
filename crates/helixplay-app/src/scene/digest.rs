//! Restriction mapping from a partial digest: the one search tree in here.
//!
//! Every other scene fills a table or merges a tree, and the answer is waiting
//! in a corner. This one walks a search. A site is proposed, and either every
//! distance it owes is still in the multiset (so it stays) or one is missing (so
//! the branch dies and the walk backs out). The screen is built to make those
//! two moves visible: each owed distance is a bracket over the number line, and
//! the fragment chips underneath lose the lengths a bracket just consumed.

use bevy::prelude::*;
use helixplay_core::digest::{self, DigestTrace, StepKind};
use helixsvg::Anchor;

use crate::cli::Options;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Category, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// The strand in the wide slot, the verdicts under it.
const PAGE: Template = Template::FigureCaption;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Digest,
    name: Phrase::new("部分酶切图谱", "Partial digest"),
    subtitle: Phrase::new(
        "部分酶切 · 从片段长度倒推切点",
        "Partial digest · lengths back to sites",
    ),
    tagline: Phrase::new(
        "由片段长度集合反推切点位置",
        "Recovering cut sites from a set of fragment lengths",
    ),
    template: PAGE,
    category: Category::Mapping,
    aliases: &["digest", "partial", "mapping", "restriction"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// The question, asked before any motion.
const OPENING: Phrase = Phrase::new(
    "胶上只剩片段长度，切点怎么反推？最长的一条是整条链，两端由此已知",
    "Only fragment lengths remain: how are the cut sites recovered? The longest fragment is the whole chain, so both ends are known",
);
/// A site went in.
const PLACE: Phrase = Phrase::new(
    "放上这个位点：它欠的每个长度都还在集合里，量过就划掉",
    "the site goes in: every distance it owes is still in the multiset",
);
/// A site was rejected.
const PRUNE: Phrase = Phrase::new(
    "剪掉这一支：它要的长度不在集合里，继续放也不可能成立",
    "Prune this branch: a length it needs is missing, so no continuation can work",
);
/// The multiset emptied.
const ACCEPT: Phrase = Phrase::new(
    "集合空了：这一组位点正好量出全部片段，记下来再退回去",
    "the multiset is empty: this set reproduces every fragment, so record it and back out",
);
/// A site was taken back out.
const UNDO: Phrase = Phrase::new(
    "撤掉这个位点，它量过的长度还回集合，换另一个候选",
    "take the site back out, return its distances, and try the other candidate",
);
/// Every branch is done.
const DONE: Phrase = Phrase::new(
    "所有分支走完；镜像也算一组，所以至少两组",
    "every branch is done; a mirror image counts too, so expect at least two",
);

/// Strand length label.
const STRAND: Phrase = Phrase::new("链长", "length");
/// Sites on the strand.
const SITES: Phrase = Phrase::new("位点", "sites");
/// Fragment lengths left.
const REMAIN: Phrase = Phrase::new("还剩", "left");
/// Branches cut.
const CUT: Phrase = Phrase::new("砍掉", "pruned");
/// Reconstructions found.
const ANSWERS: Phrase = Phrase::new("答案", "answers");

/// Caption word: a site was placed.
const PUT: Phrase = Phrase::new("放", "place");
/// Caption word: this one owes these lengths.
const OWES: Phrase = Phrase::new("欠", "owed");
/// Caption word: a candidate was tried.
const TRY: Phrase = Phrase::new("试", "try");
/// Caption word: the multiset lacks this length.
const MISSING: Phrase = Phrase::new("缺", "missing");
/// Caption word: the branch is dead.
const CUT_OFF: Phrase = Phrase::new("砍掉", "cut");
/// Caption word: the set measures out.
const MEASURES: Phrase = Phrase::new("量得通", "measures out");
/// Caption word: these lengths go back into the pool.
const GIVE_BACK: Phrase = Phrase::new("还", "returns");

/// Caption word: a site was taken back.
const TAKE_BACK: Phrase = Phrase::new("撤", "undo");
/// Caption: the next length to look at.
const NEXT: Phrase = Phrase::new("下一个", "next");
/// Caption: nothing left to place.
const EMPTY: Phrase = Phrase::new("集合已空", "multiset empty");

const HANDOUT_1: Phrase = Phrase::new(
    "部分酶切只让一部分位点被切开，电泳因此给出所有两两距离，却不同时给出对应关系。把最长片段当作相邻两点的间距是错误的：最长的那条是整条链。",
    "Partial digestion cuts only some sites, so the gel gives every pairwise distance but not which pair is which. Reading the longest fragment as the spacing between adjacent sites is wrong: the longest fragment is the whole chain.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "最长片段为整条链，两端已知。此后每步取剩余集合中的最大长度 y：该片段到左端或到右端恰为 y，只有两种可能；它所需的其余距离必须仍在集合中，缺一条则该分支不可行。",
    "The longest fragment is the chain, so both ends are known. Each step then takes the largest remaining length y: it lies y from the left end or y from the right, two possibilities only, and every distance it implies must still be in the set or the branch is dead.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "按 → 逐步进行：先放 5；再试 4，其所需的 1 不在集合中，立即剪除；改放 2 后集合吻合。集合中缺失的长度以红色短标记出，表示该分支到此为止。",
    "Step through with →: place 5, try 4, whose implied 1 is missing from the set and is pruned at once, then place 2 and the set agrees. A length missing from the set is marked in red: that branch ends here.",
);

/// Search state: which example, its trace, and where everything goes.
pub struct State {
    index: usize,
    trace: DigestTrace,
    layout: DigestLayout,
    revision: u64,
}

impl State {
    /// Builds the first example for the command line.
    pub fn new(_options: &Options) -> Self {
        Self {
            index: 0,
            trace: digest::EXAMPLES[0].trace(),
            layout: DigestLayout::default(),
            revision: 0,
        }
    }

    /// Current example.
    fn example(&self) -> &'static digest::DigestExample {
        &digest::EXAMPLES[self.index]
    }

    /// Re-runs the search after the example changed.
    fn research(&mut self) {
        self.trace = self.example().trace();
        self.revision += 1;
    }

    /// Tick clamped to the trace, so a shorter example cannot leave the replay
    /// past its end after `E`.
    fn clamp(&self, tick: usize) -> usize {
        tick.min(self.trace.timeline_len().saturating_sub(1))
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Digest
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn phase(&self, tick: usize) -> Phase {
        let _ = tick;
        Phase::Search
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let tick = self.clamp(tick);
        vec![
            format!("{} {}", STRAND.get(lang), self.trace.width),
            format!(
                "{} {}/{}",
                SITES.get(lang),
                self.trace.points_at(tick).len(),
                self.trace.site_count()
            ),
            format!(
                "{} {}",
                REMAIN.get(lang),
                self.trace.remaining_at(tick).len()
            ),
            format!("{} {}", CUT.get(lang), self.trace.pruned_at(tick)),
            format!(
                "{} {}/{}",
                ANSWERS.get(lang),
                self.trace.found_at(tick),
                self.trace.solutions().len()
            ),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let tick = self.clamp(tick);
        let last = self.trace.timeline_len().saturating_sub(1);
        let body = match self.trace.step_at(tick) {
            None => OPENING.get(lang).to_owned(),
            Some(step) => match step.kind {
                StepKind::Place => format!(
                    "{}   {} {}",
                    PLACE.get(lang),
                    step.at.unwrap_or(0),
                    numbers(&step.taken)
                ),
                StepKind::Prune => {
                    let unpaid = step.unpaid.expect("a prune always blames a site");
                    format!(
                        "{}   {}→{} = {}",
                        PRUNE.get(lang),
                        step.at.unwrap_or(0),
                        step.points[unpaid.point],
                        unpaid.distance
                    )
                }
                StepKind::Accept => {
                    format!("{}   {{{}}}", ACCEPT.get(lang), numbers(&step.points))
                }
                StepKind::Undo => {
                    format!("{}   {}", UNDO.get(lang), step.at.unwrap_or(0))
                }
            },
        };
        if tick == last {
            format!("{body}   {}", DONE.get(lang))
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
        digest::EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % digest::EXAMPLES.len();
        self.research();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = digest::EXAMPLES.iter().position(|entry| entry.id == id)
        else {
            return false;
        };
        self.index = index;
        self.research();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.layout = DigestLayout::compute(
            &Frame::of(ctx.window, PAGE),
            self.trace.width,
            self.trace.fragments.len(),
            self.trace.site_count(),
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

/// Geometry of the number line, the brackets over it and the chip row under it.
#[derive(Clone, Copy, Debug)]
pub struct DigestLayout {
    /// X of site 0.
    pub origin_x: f32,
    /// World units per length unit.
    pub scale: f32,
    /// Y of the number line.
    pub line_y: f32,
    /// Y of a site label, above the line.
    pub label_y: f32,
    /// Y of the first bracket.
    pub bar_y: f32,
    /// Vertical step between brackets.
    pub bar_step: f32,
    /// Size of one chip.
    pub chip: Vec2,
    /// Horizontal step between chips.
    pub chip_step: f32,
    /// X of the first chip's centre.
    pub chip_x: f32,
    /// Y of the chip row.
    pub chip_y: f32,
    /// Y of the first caption line.
    pub caption_y: f32,
    /// Vertical step between caption lines.
    pub caption_step: f32,
    /// Font size of the numbers.
    pub text: f32,
}

impl Default for DigestLayout {
    fn default() -> Self {
        Self::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE), 10, 10, 4)
    }
}

impl DigestLayout {
    /// Spans the strand across the stage and stacks the readings around it.
    ///
    /// This screen does have something under the picture: the verdict on the
    /// move and the running count, which are the two footer lines every other
    /// screen writes there. So the picture takes the stage and the numbers stop
    /// above the first of those lines.
    pub fn compute(frame: &Frame, width: u32, chips: usize, sites: usize) -> Self {
        let stage = frame.main;
        let left = frame.left() + 64.0;
        let right = (stage.max.x - 64.0).max(left + 200.0);
        let span = right - left;
        let scale = span / width.max(1) as f32;
        // The missing length gets a slot past the last chip, so the row is
        // measured with one extra slot rather than discovered to overflow.
        let slot_step = (span / (chips + 1).max(2) as f32).min(66.0);
        let chip_w = (slot_step - 8.0).clamp(24.0, 58.0);
        let row = chips.max(1) as f32 * slot_step + chip_w;
        let centre = (left + right) * 0.5;
        // The stack is chip row, number line, and one bracket per site above
        // it. It is centred in the stage as a block, but the *line* is what
        // stays put: the block height depends on how many sites the answer has,
        // not on how many brackets this particular tick draws.
        let above = 52.0 + sites.saturating_sub(2) as f32 * 26.0 + 20.0;
        let below = 84.0;
        let slack = (stage.height() - above - below).max(0.0);
        let line_y = (stage.min.y + below + slack * 0.5).min(stage.max.y - above);
        let chip_y = line_y - 52.0;
        Self {
            origin_x: left,
            scale,
            line_y,
            label_y: line_y + 26.0,
            bar_y: line_y + 52.0,
            bar_step: 26.0,
            chip: Vec2::new(chip_w, 32.0),
            chip_step: slot_step,
            chip_x: centre - row * 0.5 + chip_w * 0.5,
            chip_y,
            caption_y: frame.foot.strip,
            // The two lines sit at the frame's first two footers: the verdict
            // right under the picture, the running count under that.
            caption_step: frame.foot.strip - frame.foot.note,
            text: (scale * 0.2).clamp(12.0, 22.0),
        }
    }

    /// X of a point `value` units along the strand.
    pub fn x_of(&self, value: u32) -> f32 {
        self.origin_x + value as f32 * self.scale
    }

    /// Centre of chip `index`.
    pub fn chip_pos(&self, index: usize) -> Vec2 {
        Vec2::new(self.chip_x + index as f32 * self.chip_step, self.chip_y)
    }
}

/// A site number, a bracket length, a chip, or a caption line.
#[derive(Component)]
pub enum Part {
    /// Label of site `index` of the current set, above the line.
    Site {
        /// Position in the sorted site list.
        index: usize,
    },
    /// Length of bracket `index`.
    Bar {
        /// Position in the sorted site list.
        index: usize,
    },
    /// Number above the candidate site, when it is not on the strand yet.
    Candidate,
    /// Fragment length `index` of the current multiset.
    Chip {
        /// Position in the sorted multiset.
        index: usize,
    },
    /// The length the multiset is missing, drawn past the last chip.
    Gap,
    /// Caption line `slot`.
    Caption {
        /// 0 is the verdict, 1 the running state.
        slot: usize,
    },
}

/// Spawns the site labels, the bracket lengths, the chips and the captions.
fn render(ctx: &mut BuildCtx, trace: &DigestTrace, layout: DigestLayout) {
    let site_size = layout.text;
    let bar_size = (layout.text * 0.72).clamp(10.0, 15.0);
    let chip_size = (layout.text * 0.78).clamp(11.0, 17.0);
    let caption_size = (layout.text * 0.68).clamp(12.0, 18.0);

    for index in 0..trace.site_count() {
        Run::new("", Face::Mono, site_size, theme::TEXT_SECONDARY).draw(
            ctx,
            Vec2::new(
                0.0,
                textgfx::baseline_of_middle(layout.label_y, Face::Mono, site_size),
            ),
            Anchor::Center,
            (Part::Site { index }, ViewMarker::Digest),
        );
        Run::new("", Face::Mono, bar_size, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(
                0.0,
                textgfx::baseline_of_middle(
                    layout.bar_y + index as f32 * layout.bar_step + 10.0,
                    Face::Mono,
                    bar_size,
                ),
            ),
            Anchor::West,
            (Part::Bar { index }, ViewMarker::Digest),
        );
    }

    Run::new("", Face::Mono, site_size, theme::WARM).draw(
        ctx,
        Vec2::new(
            0.0,
            textgfx::baseline_of_middle(layout.label_y, Face::Mono, site_size),
        ),
        Anchor::Center,
        (Part::Candidate, ViewMarker::Digest),
    );

    for index in 0..trace.fragments.len() {
        let pos = layout.chip_pos(index);
        Run::new("", Face::Mono, chip_size, theme::TEXT_SECONDARY).draw(
            ctx,
            Vec2::new(
                pos.x,
                textgfx::baseline_of_middle(layout.chip_y, Face::Mono, chip_size),
            ),
            Anchor::Center,
            (Part::Chip { index }, ViewMarker::Digest),
        );
    }

    // `缺 1` is Chinese in the mono face, which has no CJK: the label is set in
    // the UI face and sits above the slot, where the slot is too narrow to hold
    // it (LESSONS §86).
    Run::new("", Face::Ui, chip_size * 0.9, theme::MISS).draw(
        ctx,
        Vec2::new(0.0, layout.chip_y + 28.0),
        Anchor::East,
        (Part::Gap, ViewMarker::Digest),
    );

    for slot in 0..2 {
        let colour = if slot == 0 {
            theme::TEXT_SECONDARY
        } else {
            theme::TEXT_DIM
        };
        Run::new("", Face::Ui, caption_size, colour).draw(
            ctx,
            Vec2::new(
                layout.origin_x,
                layout.caption_y - slot as f32 * layout.caption_step,
            ),
            Anchor::West,
            (Part::Caption { slot }, ViewMarker::Digest),
        );
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Joins numbers for a caption line.
fn numbers(values: &[u32]) -> String {
    values
        .iter()
        .map(|value| value.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Draws a horizontal bracket, dashed when the branch never reached it.
fn bracket(gizmos: &mut Gizmos, from: f32, to: f32, y: f32, color: Color, dashed: bool) {
    let (start, end) = (from.min(to), from.max(to));
    let mut x = start;
    while x < end {
        let stop = if dashed { (x + 6.0).min(end) } else { end };
        gizmos.line_2d(Vec2::new(x, y), Vec2::new(stop, y), color);
        x += 11.0;
    }
    // Both ends get a cap, so a bracket one unit wide still reads as a bracket.
    for edge in [start, end] {
        gizmos.line_2d(Vec2::new(edge, y - 5.0), Vec2::new(edge, y + 5.0), color);
    }
}

/// Repaints the strand, the brackets, the chips and the captions for `tick`.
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
    let points = trace.points_at(tick);
    let remaining = trace.remaining_at(tick);
    let step = trace.step_at(tick);

    // The strand, end to end.
    let line_y = layout.line_y;
    gizmos.line_2d(
        Vec2::new(layout.x_of(0), line_y),
        Vec2::new(layout.x_of(trace.width), line_y),
        theme::TEXT_DIM,
    );

    // What this step owes, one bracket per site already on the strand. A prune
    // draws the check stopping at the first unpaid distance: the brackets
    // before it were payable, the ones after it were never reached.
    let mut bars: Vec<(f32, f32, u32, Color, bool)> = Vec::new();
    let mut caption = [String::new(), String::new()];
    if let Some(step) = step {
        match step.kind {
            StepKind::Place | StepKind::Prune | StepKind::Undo => {
                let at = step.at.unwrap_or(0);
                let stop = step.unpaid.map(|unpaid| unpaid.point);
                for (index, site) in points.iter().enumerate() {
                    let distance = at.abs_diff(*site);
                    if distance == 0 {
                        continue;
                    }
                    let (color, dashed) = match (step.kind, stop) {
                        (StepKind::Prune, Some(stop)) if index == stop => {
                            (theme::MISS, true)
                        }
                        (StepKind::Prune, Some(stop)) if index > stop => {
                            (theme::GAP, true)
                        }
                        (StepKind::Undo, _) => (theme::GAP, true),
                        _ => (theme::ACCENT, false),
                    };
                    bars.push((
                        layout.x_of(at),
                        layout.x_of(*site),
                        distance,
                        color,
                        dashed,
                    ));
                }
            }
            StepKind::Accept => {}
        }

        caption[0] = match step.kind {
            StepKind::Place => format!(
                "{} {} · {} {}",
                PUT.get(lang),
                step.at.unwrap_or(0),
                OWES.get(lang),
                numbers(&step.taken)
            ),
            StepKind::Prune => {
                let unpaid = step.unpaid.expect("a prune always blames a site");
                format!(
                    "{} {} · {} {} · {}",
                    TRY.get(lang),
                    step.at.unwrap_or(0),
                    MISSING.get(lang),
                    unpaid.distance,
                    CUT_OFF.get(lang)
                )
            }
            StepKind::Accept => {
                format!("{{{}}} · {}", numbers(&step.points), MEASURES.get(lang))
            }
            StepKind::Undo => format!(
                "{} {} · {} {}",
                TAKE_BACK.get(lang),
                step.at.unwrap_or(0),
                GIVE_BACK.get(lang),
                numbers(&step.taken)
            ),
        };
    }
    for (index, (from, to, _, color, dashed)) in bars.iter().enumerate() {
        let y = layout.bar_y + index as f32 * layout.bar_step;
        bracket(&mut gizmos, *from, *to, y, *color, *dashed);
    }

    caption[1] = match remaining.last() {
        Some(next) => format!(
            "{} {} · {} {next}",
            REMAIN.get(lang),
            remaining.len(),
            NEXT.get(lang)
        ),
        None => format!("{} {} · {}", REMAIN.get(lang), 0, EMPTY.get(lang)),
    };

    // Sites: a tick, a foot on the line, and the number above it.
    for value in points {
        let x = layout.x_of(*value);
        let newest = step.map(|step| step.kind) == Some(StepKind::Place)
            && step.and_then(|step| step.at) == Some(*value);
        let color = if newest { theme::ACCENT } else { theme::MATCH };
        gizmos.line_2d(Vec2::new(x, line_y), Vec2::new(x, line_y + 14.0), color);
        gizmos.circle_2d(Vec2::new(x, line_y), 4.0, color);
    }

    // The candidate, when it is not on the strand: dashed, so it never reads as
    // a site that is already part of the answer.
    let candidate = step
        .and_then(|step| step.at)
        .filter(|at| !points.contains(at));
    if let Some(at) = candidate {
        let x = layout.x_of(at);
        let color = match step.map(|step| step.kind) {
            Some(StepKind::Prune) => theme::MISS,
            _ => theme::GAP,
        };
        gizmos.line_2d(Vec2::new(x, line_y), Vec2::new(x, line_y + 7.0), color);
        gizmos.line_2d(
            Vec2::new(x, line_y + 11.0),
            Vec2::new(x, line_y + 18.0),
            color,
        );
    }

    // The multiset, as a fixed row of chips: a length that has been paid for is
    // struck off rather than removed, so the row never slides under the reader.
    // The missing length gets an empty red slot past the last chip.
    let mut pool = remaining.to_vec();
    let mut spent = vec![false; trace.fragments.len()];
    for (index, value) in trace.fragments.iter().enumerate() {
        match pool.iter().position(|left| left == value) {
            Some(found) => {
                pool.remove(found);
            }
            None => spent[index] = true,
        }
    }
    for (index, gone) in spent.iter().enumerate() {
        if *gone {
            continue;
        }
        gizmos.rect_2d(layout.chip_pos(index), layout.chip, theme::GAP);
    }
    let gap_slot = if let Some(unpaid) = step.and_then(|step| step.unpaid) {
        let pos = layout.chip_pos(trace.fragments.len());
        gizmos.rect_2d(pos, layout.chip, theme::MISS);
        Some((pos, unpaid.distance))
    } else {
        None
    };

    // Lengths this step handed back to the multiset, so their chips light up.
    let mut given_back = step.map(|step| step.taken.clone()).unwrap_or_default();
    let site_size = layout.text;
    let bar_size = (layout.text * 0.72).clamp(10.0, 15.0);
    let chip_size = (layout.text * 0.78).clamp(11.0, 17.0);

    for (part, mut text, mut color, mut transform) in &mut parts {
        match *part {
            Part::Site { index } => {
                let value = points.get(index).copied();
                let line = value.map_or_else(String::new, |value| value.to_string());
                if text.0 != line {
                    text.0 = line.clone();
                }
                if let Some(value) = value {
                    textgfx::place(
                        &mut transform,
                        &line,
                        Face::Mono,
                        Vec2::new(
                            layout.x_of(value),
                            textgfx::baseline_of_middle(
                                layout.label_y,
                                Face::Mono,
                                site_size,
                            ),
                        ),
                        Anchor::Center,
                        site_size,
                    );
                }
                color.0 = if step.map(|step| step.kind) == Some(StepKind::Place)
                    && step.and_then(|step| step.at) == value
                {
                    theme::ACCENT
                } else {
                    theme::TEXT_SECONDARY
                };
            }
            Part::Bar { index } => {
                let bar = bars.get(index);
                let line = bar.map_or_else(String::new, |bar| bar.2.to_string());
                if text.0 != line {
                    text.0 = line.clone();
                }
                if let Some((from, to, _, color_of, _)) = bar {
                    // Hug the left end of the bracket: every length then starts
                    // at the same column, so a stack of five stays readable.
                    textgfx::place(
                        &mut transform,
                        &line,
                        Face::Mono,
                        Vec2::new(
                            from.min(*to) + 5.0,
                            textgfx::baseline_of_middle(
                                layout.bar_y + index as f32 * layout.bar_step + 10.0,
                                Face::Mono,
                                bar_size,
                            ),
                        ),
                        Anchor::West,
                        bar_size,
                    );
                    color.0 = *color_of;
                }
            }
            Part::Candidate => {
                let line = candidate.map_or_else(String::new, |at| at.to_string());
                if text.0 != line {
                    text.0 = line.clone();
                }
                if let Some(at) = candidate {
                    textgfx::place(
                        &mut transform,
                        &line,
                        Face::Mono,
                        Vec2::new(
                            layout.x_of(at),
                            textgfx::baseline_of_middle(
                                layout.label_y,
                                Face::Mono,
                                site_size,
                            ),
                        ),
                        Anchor::Center,
                        site_size,
                    );
                }
            }
            Part::Chip { index } => {
                let value = trace.fragments.get(index).copied();
                let line = value.map_or_else(String::new, |value| value.to_string());
                if text.0 != line {
                    text.0 = line;
                }
                // An undo hands lengths back, so those chips light up; a
                // placement has already struck its chips off.
                let lit = match value {
                    Some(value) => {
                        match given_back.iter().position(|taken| *taken == value) {
                            Some(found) => {
                                given_back.remove(found);
                                true
                            }
                            None => false,
                        }
                    }
                    None => false,
                };
                color.0 = if lit {
                    theme::ACCENT
                } else if spent.get(index).copied().unwrap_or(true) {
                    theme::TEXT_DIM
                } else {
                    theme::TEXT_SECONDARY
                };
            }
            Part::Gap => {
                let line = gap_slot.map_or_else(String::new, |(_, distance)| {
                    format!("{} {distance}", MISSING.get(lang))
                });
                if text.0 != line {
                    text.0 = line.clone();
                }
                if let Some((pos, _)) = gap_slot {
                    textgfx::place(
                        &mut transform,
                        &line,
                        Face::Ui,
                        Vec2::new(pos.x + layout.chip.x * 0.5, layout.chip_y + 28.0),
                        Anchor::East,
                        chip_size * 0.9,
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
            scene: Some("digest".to_owned()),
            ..Default::default()
        })
    }

    #[test]
    fn the_strand_spans_the_window_without_touching_the_edges() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        for width in [6u32, 11, 20] {
            let layout = DigestLayout::compute(&frame, width, 10, 4);
            assert_eq!(layout.x_of(0), layout.origin_x);
            let right = layout.x_of(width);
            assert!(right > layout.x_of(0), "width {width} runs backwards");
            assert!(
                right <= frame.main.max.x,
                "width {width} runs off the stage: {right}"
            );
            assert!(layout.x_of(1) > layout.x_of(0));
        }
    }

    #[test]
    fn every_chip_slot_stays_inside_the_window() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        for entry in digest::EXAMPLES {
            let layout = DigestLayout::compute(&frame, 20, entry.fragments.len(), 4);
            let last = layout.chip_pos(entry.fragments.len());
            assert!(
                last.x + layout.chip.x * 0.5 <= frame.main.max.x,
                "{} runs off the right edge",
                entry.id
            );
            assert!(
                layout.chip_pos(0).x - layout.chip.x * 0.5 >= frame.left(),
                "{} runs off the left edge",
                entry.id
            );
        }
    }

    #[test]
    fn the_verdict_and_the_count_are_the_frame_s_footer() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let layout = DigestLayout::compute(&frame, 10, 10, 4);
        assert!((layout.caption_y - frame.foot.strip).abs() < 1e-4);
        assert!((layout.caption_y - layout.caption_step - frame.foot.note).abs() < 1e-4);
        // The chips and their brackets all sit above the verdict.
        assert!(layout.chip_y - layout.chip.y * 0.5 > layout.caption_y + 12.0);
        assert!(layout.bar_y > layout.line_y);
        assert!(layout.line_y > layout.chip_y);
    }

    #[test]
    fn the_caption_opens_with_the_question_and_ends_on_every_branch() {
        let demo = demo();
        assert!(demo.narration(0, Lang::Zh).contains('？'));
        assert!(demo.narration(0, Lang::En).contains('?'));
        let last = demo.narration(demo.timeline_len() - 1, Lang::Zh);
        assert!(last.contains('组'), "{last}");
        assert!(
            demo.narration(demo.timeline_len() - 1, Lang::En)
                .contains("mirror")
        );
    }

    #[test]
    fn a_prune_names_the_site_it_could_not_reach() {
        let demo = demo();
        let Some(state) = demo.driver::<State>() else {
            panic!("the digest scene is not loaded");
        };
        let mut prunes = 0;
        for tick in 1..demo.timeline_len() {
            let Some(step) = state.trace.step_at(tick) else {
                continue;
            };
            if step.kind != StepKind::Prune {
                continue;
            }
            prunes += 1;
            let unpaid = step.unpaid.expect("a prune always blames a site");
            for lang in [Lang::Zh, Lang::En] {
                let line = demo.narration(tick, lang);
                assert!(
                    line.contains(&unpaid.distance.to_string()),
                    "{lang:?} lost the missing length: {line}"
                );
            }
        }
        assert!(prunes > 0, "the first example should cut a branch");
    }

    #[test]
    fn the_stat_panel_holds_a_full_block() {
        let demo = demo();
        for tick in [0, demo.timeline_len() / 2, demo.timeline_len() - 1] {
            let stats = demo.stats(tick, Lang::Zh);
            assert!(!stats.is_empty());
            assert!(
                stats.len() <= crate::hud::STAT_LINES,
                "{} rows do not fit the panel",
                stats.len()
            );
            assert!(stats.iter().all(|row| !row.trim().is_empty()));
        }
    }

    #[test]
    fn the_search_opens_on_the_two_ends() {
        let demo = demo();
        let Some(state) = demo.driver::<State>() else {
            panic!("the digest scene is not loaded");
        };
        let points = state.trace.points_at(0);
        assert_eq!(points.len(), 2, "tick 0 should be the strand's two ends");
        assert_eq!(points[0], 0);
        assert_eq!(*points.last().unwrap(), state.trace.width);
    }
}
