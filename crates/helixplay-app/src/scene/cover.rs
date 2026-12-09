//! Coverage: how much of a genome a sequencing run actually looked at.
//!
//! Every sequencing screen before this one assumes the reads are already on
//! the bench. This one asks how many of them it takes: reads start at random
//! positions, so their starts overlap and leave holes, and the number of reads
//! over one base is Poisson with mean `c`. The share nobody read is `exp(-c)`,
//! which is why one fold coverage - a genome's worth of bases - still misses a
//! third of it, and why every project quotes a depth of thirty.

use std::any::Any;

use bevy::prelude::*;
use helixlang::Anchor;
use helixplay_core::cover::{self, Example, Stage, Step, Trace};

use crate::cli::Options;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Loc, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Category, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// Three bands stacked on one axis, three footer lines under them, nothing in
/// a rail: one picture across the canvas, and the page keeps the band under it
/// (`FigureCaption`). The bands are the picture; the three lines are the page's
/// footers, and the picture stops at `main`'s bottom edge instead of being
/// measured down to those baselines by hand (`LESSONS.md` §213).
const PAGE: Template = Template::FigureCaption;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Cover,
    name: Phrase::new("测序覆盖", "Coverage"),
    subtitle: Phrase::new("撒多少条才看得全", "how many reads see it all"),
    tagline: Phrase::new("1 倍测序只看到三分之二", "one fold sees only two thirds"),
    template: PAGE,
    category: Category::Survey,
    aliases: &["cover", "lander", "waterman", "sequencing", "shotgun"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// The three bands the screen is split into.
const READ_BAND: Phrase = Phrase::new("read", "read");
const GENOME_BAND: Phrase = Phrase::new("基因组", "genome");
const DEPTH_BAND: Phrase = Phrase::new("深度", "depth");

/// Statistics panel labels.
const READS: Phrase = Phrase::new("read", "reads");
const DEPTH: Phrase = Phrase::new("深度", "depth");
const COVERED: Phrase = Phrase::new("覆盖", "covered");
const UNSEEN: Phrase = Phrase::new("空洞", "unseen");

const HANDOUT_1: Phrase = Phrase::new(
    "前面各节假定 read 已经在手上。read 来自测序：基因组被随机打断成小段，读出一端的若干碱基。六条这样的小段合计等于基因组长度，即 1x 覆盖。",
    "Earlier screens assume the reads exist. Sequencing breaks the genome at random and reads a stretch from one end; six such reads whose lengths add up to the genome give 1x coverage.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "常见的错误是把平均覆盖度当作每个位置都读到了。起点是随机的，同一位置可能被多次覆盖，也可能一次也没有；覆盖数服从泊松分布。1x 深度下约 37% 的位置一次也未读到。",
    "The usual error takes average coverage to mean every position was read. Starts are random, so a position may be covered many times or never; the count is Poisson. At 1x, about 37% of the genome is not read at all.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "需要多深？3x 缺失 5%，5x 缺失 0.7%，8 到 10x 才稳定。项目里常报的 30x 即令 e 的负 c 次方小到可以忽略的深度。",
    "How deep is enough? 3x misses 5%, 5x misses 0.7%, and 8 to 10x is steady. The 30x a project reports is simply the depth at which e to the minus c is negligible.",
);

/// Width of the column of band names, and the gap it keeps to the row.
const LABEL_GUTTER: f32 = 56.0;
const LABEL_GAP: f32 = 16.0;

/// Geometry of the three bands.
#[derive(Clone, Copy)]
pub struct Board {
    /// Centre of the first base.
    pub base_left: f32,
    /// Distance between bases.
    pub step: f32,
    /// Height of the genome row.
    pub base_y: f32,
    /// Size of one base block.
    pub base: Vec2,
    /// Top of the depth bars.
    pub bar_top: f32,
    /// Width of one depth bar.
    pub bar_width: f32,
    /// Height of one read of depth.
    pub unit: f32,
    /// Height of the first read strip.
    pub read_bottom: f32,
    /// Distance between read strips.
    pub read_gap: f32,
    /// Thickness of one read strip.
    pub read_height: f32,
    /// Height of the ruler under the bars.
    pub mark_y: f32,
    /// Height of the heading over everything.
    pub heading_y: f32,
    /// Height of the arithmetic line.
    pub strip_y: f32,
    /// Height of the line under it.
    pub note_y: f32,
    /// Height of the closing line.
    pub closing_y: f32,
    /// Font size for the labels.
    pub text: f32,
    /// Font size for the ruler.
    pub small: f32,
}

impl Board {
    /// Places the three bands between the head line and the footer.
    ///
    /// The genome is the axis, so its pitch is whatever the canvas gives it:
    /// thirty-six bases across 1400 px rather than a fixed twenty, which is
    /// what left half the screen empty before. Everything below the reads -
    /// the row of bases, the bars, the ruler - hangs off the footer, so the
    /// two examples put them in the same place and `E` does not jump; only the
    /// read strips pack closer when there are eighteen of them.
    pub fn compute(frame: &Frame, reads: usize, genome: usize) -> Self {
        let genome = genome.max(1);
        // The band names sit in a gutter of their own, right against the row.
        // The row starts half a step left of its first base's centre, so the
        // gutter is measured to that edge - measuring to the centre leaves the
        // names touching the first block, which is what `genome` did.
        let row_left = frame.left() + LABEL_GUTTER + LABEL_GAP;
        let usable = (frame.main.max.x - row_left - 20.0).max(120.0);
        let step = usable / (genome as f32 + 0.5);
        let base_left = row_left + step * 0.5;
        let mark_y = frame.main.min.y + 16.0;
        let unit = 14.0;
        // Six units of depth plus the space the tallest bar needs above the
        // ruler: the deepest column of the three-fold run comes within 18 px of
        // the numbers, and it is the only bar that gets there.
        let bar_top = mark_y + 6.0 * unit + 18.0;
        let base_y = bar_top + 16.0;
        let read_bottom = base_y + 26.0;
        // The read band takes what is left under the head line; its pitch is
        // the only thing that changes with the number of reads.
        let room = (frame.head - 30.0 - read_bottom).max(40.0);
        let read_gap = (room / (reads.max(2) - 1) as f32).clamp(8.0, 34.0);
        Self {
            base_left,
            step,
            base_y,
            base: Vec2::new((step * 0.85).min(34.0), 20.0),
            bar_top,
            bar_width: (step * 0.70).min(28.0),
            unit,
            read_bottom,
            read_gap,
            read_height: (read_gap * 0.5).clamp(4.0, 10.0),
            mark_y,
            heading_y: frame.head,
            strip_y: frame.foot.strip,
            note_y: frame.foot.note,
            closing_y: frame.foot.closing,
            text: 15.0,
            small: 12.0,
        }
    }

    /// Where the band names are right-aligned, in the gutter.
    pub fn label_x(&self) -> f32 {
        self.base_left - self.step * 0.5 - LABEL_GAP
    }

    /// Centre of one base.
    pub fn base_x(&self, index: usize) -> f32 {
        self.base_left + index as f32 * self.step
    }

    /// Height of one read strip.
    pub fn read_y(&self, index: usize) -> f32 {
        self.read_bottom + index as f32 * self.read_gap
    }
}

/// Which run is on screen and what it covered.
pub struct State {
    index: usize,
    trace: Trace,
    board: Board,
    window: Vec2,
    revision: u64,
}

impl State {
    /// Opens on the run that misses a third of the genome.
    pub fn new(_options: &Options) -> Self {
        let index = 0;
        let trace = cover::trace(cover::EXAMPLES[index]);
        let window = Vec2::new(1600.0, 900.0);
        let example = cover::EXAMPLES[index];
        let board =
            Board::compute(&Frame::of(window, PAGE), example.reads(), example.genome);
        Self {
            index,
            trace,
            board,
            window,
            revision: 0,
        }
    }

    /// Current example.
    fn example(&self) -> &'static Example {
        cover::EXAMPLES[self.index]
    }

    /// Rebuilds the run after the example changed.
    fn rebuild(&mut self) {
        self.trace = cover::trace(self.example());
        let example = self.example();
        self.board = Board::compute(
            &Frame::of(self.window, PAGE),
            example.reads(),
            example.genome,
        );
        self.revision += 1;
    }
}

/// `12..20`, a run of bases, the way the copy writes it.
fn span(start: usize, len: usize) -> String {
    format!("{start}..{}", start + len)
}

/// `12..20 and 32..36`, or the good news when there is nothing to report.
fn gap_speech(step: &Step, stage: Stage, lang: Lang) -> String {
    if stage == Stage::Ask {
        return match lang {
            Lang::Zh => "还没有一条 read 落地，每一处都还没读过".to_owned(),
            Lang::En => "no read has landed yet, so nothing has been read".to_owned(),
        };
    }
    let gaps = step.gaps();
    if gaps.is_empty() {
        return match lang {
            Lang::Zh => "每一处都至少读到一次".to_owned(),
            Lang::En => "every base was read at least once".to_owned(),
        };
    }
    let list: Vec<String> = gaps.iter().map(|(start, len)| span(*start, *len)).collect();
    match lang {
        Lang::Zh => format!("{} 一次也没读到", list.join("、")),
        Lang::En => format!("{} were never read", list.join(" and ")),
    }
}

/// The arithmetic line: what this tick added, in numbers.
fn strip_text(step: &Step, example: &Example, stage: Stage, lang: Lang) -> String {
    let depth = step.depth();
    match stage {
        Stage::Ask => match lang {
            Lang::Zh => format!(
                "{} 条 × {} 个碱基 = {} 个碱基，正好是这条基因组的 {:.0} 倍",
                example.reads(),
                example.read_len,
                example.reads() * example.read_len,
                example.depth()
            ),
            Lang::En => format!(
                "{} reads x {} bases = {} bases, exactly {:.0} copy of this genome",
                example.reads(),
                example.read_len,
                example.reads() * example.read_len,
                example.depth()
            ),
        },
        Stage::Land => match (step.landed, lang) {
            (Some(start), Lang::Zh) => format!(
                "第 {} 条落在 {}；已撒 {} 条，深度 {:.2} 倍",
                step.reads,
                span(start, example.read_len),
                step.reads,
                depth
            ),
            (Some(start), Lang::En) => format!(
                "read {} landed on {}; {} down, depth {:.2}",
                step.reads,
                span(start, example.read_len),
                step.reads,
                depth
            ),
            (None, _) => String::new(),
        },
        Stage::Report => match lang {
            Lang::Zh => format!(
                "覆盖 {}/{} = {:.1}%，随机模型 {:.1}%",
                step.covered(),
                example.genome,
                step.covered() as f64 / example.genome as f64 * 100.0,
                step.seen_share() * 100.0
            ),
            Lang::En => format!(
                "covered {}/{} = {:.1}%, random model {:.1}%",
                step.covered(),
                example.genome,
                step.covered() as f64 / example.genome as f64 * 100.0,
                step.seen_share() * 100.0
            ),
        },
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Cover
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn speed(&self) -> f32 {
        2.0
    }

    fn phase(&self, tick: usize) -> Phase {
        match self.trace.stage(tick) {
            Stage::Report => Phase::Seen,
            _ => Phase::Spread,
        }
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let step = self.trace.step(tick);
        let example = self.example();
        vec![
            format!("{} {}/{}", READS.get(lang), step.reads, example.reads()),
            format!("{} {:.2}", DEPTH.get(lang), step.depth()),
            format!(
                "{} {}/{}",
                COVERED.get(lang),
                step.covered(),
                example.genome
            ),
            format!("{} {}", UNSEEN.get(lang), step.holes()),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let step = self.trace.step(tick);
        let example = self.example();
        match self.trace.stage(tick) {
            Stage::Ask => match lang {
                Lang::Zh => example.question.to_owned(),
                Lang::En => example.question_en.to_owned(),
            },
            Stage::Land => match lang {
                Lang::Zh => format!(
                    "已盖 {}/{}，还有 {} 个碱基一次也没读到",
                    step.covered(),
                    example.genome,
                    step.holes()
                ),
                Lang::En => format!(
                    "{} of {} bases seen, {} still untouched",
                    step.covered(),
                    example.genome,
                    step.holes()
                ),
            },
            Stage::Report => match lang {
                Lang::Zh => "起点是随机的：挤在一起的地方重叠，空出来的地方就一直空着".to_owned(),
                Lang::En => "starts are random: the bunched ones overlap, and the gaps stay empty"
                    .to_owned(),
            },
        }
    }

    fn example_name(&self, lang: Lang) -> String {
        let example = self.example();
        match lang {
            Lang::Zh => example.zh.to_owned(),
            Lang::En => example.en.to_owned(),
        }
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    fn example_count(&self) -> usize {
        cover::EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % cover::EXAMPLES.len();
        self.rebuild();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = cover::EXAMPLES.iter().position(|entry| entry.id == id) else {
            return false;
        };
        self.index = index;
        self.rebuild();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.window = ctx.window;
        let example = self.example();
        self.board = Board::compute(
            &Frame::of(ctx.window, PAGE),
            example.reads(),
            example.genome,
        );
        draw(ctx, self);
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// The last line: what the gap count says that the depth does not.
fn closing_line(step: &Step, lang: Lang) -> String {
    match lang {
        Lang::Zh => format!(
            "深度是平均，覆盖是每一处：{} 倍不是一遍",
            step.depth().round() as i64
        ),
        Lang::En => format!(
            "depth is an average, coverage is every base: {} fold is not one pass",
            step.depth().round() as i64
        ),
    }
}

/// What a base block looks like, so the sync system can tell them apart.
#[derive(Component, Clone, Copy)]
pub enum Shape {
    /// One base of the genome.
    Base { index: usize },
    /// The depth bar under one base.
    Bar { index: usize },
    /// One read, drawn where it landed.
    Read { index: usize },
}

/// Texts the sync system rewrites.
#[derive(Component, Clone, Copy)]
pub enum Part {
    /// The line over the three bands, naming the run.
    Heading,
    /// The arithmetic line.
    Strip,
    /// The note under it: which bases were missed.
    Note,
    /// The line that only appears once the run is counted.
    Closing,
}

fn draw(ctx: &mut BuildCtx, state: &State) {
    let board = state.board;
    let example = state.example();
    let lang = ctx.lang;

    // The heading over everything, on the frame's head line.
    Run::new("", Face::Ui, board.text, theme::TEXT_SECONDARY).draw(
        ctx,
        Vec2::new(board.label_x(), board.heading_y),
        Anchor::West,
        (Part::Heading, ViewMarker::Cover),
    );

    // Band labels down the left edge: the read band at its middle, the genome
    // row on its own line, the depth band just under the row - one unit down,
    // so the name never floats away from the bars it is naming.
    for (y, phrase) in [
        (
            board.read_bottom + (example.reads() as f32 - 1.0) * board.read_gap * 0.5,
            READ_BAND,
        ),
        (board.base_y, GENOME_BAND),
        (board.bar_top - board.unit * 0.6, DEPTH_BAND),
    ] {
        Run::new(phrase.get(lang), Face::Ui, board.small, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(
                board.label_x(),
                textgfx::baseline_of_middle(y, Face::Ui, board.small),
            ),
            Anchor::East,
            ViewMarker::Cover,
        );
    }

    // One block per base, one bar under it, one strip per read.
    for index in 0..example.genome {
        ctx.commands.spawn((
            Sprite {
                color: theme::NEUTRAL,
                custom_size: Some(board.base),
                ..default()
            },
            Transform::from_xyz(board.base_x(index), board.base_y, 0.5),
            Shape::Base { index },
            ViewMarker::Cover,
        ));
        ctx.commands.spawn((
            Sprite {
                color: Color::NONE,
                custom_size: Some(Vec2::new(board.bar_width, 0.0)),
                ..default()
            },
            Transform::from_xyz(board.base_x(index), board.bar_top, 0.5),
            Shape::Bar { index },
            ViewMarker::Cover,
        ));
    }
    for index in (0..example.genome).step_by(10) {
        Run::new(&index.to_string(), Face::Mono, board.small, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(board.base_x(index), board.mark_y),
            Anchor::Center,
            ViewMarker::Cover,
        );
    }
    for index in 0..example.reads() {
        let start = example.starts[index];
        let last = start + example.read_len - 1;
        let centre = (board.base_x(start) + board.base_x(last)) * 0.5;
        let width = example.read_len as f32 * board.step - 4.0;
        ctx.commands.spawn((
            Sprite {
                color: Color::NONE,
                custom_size: Some(Vec2::new(width, board.read_height)),
                ..default()
            },
            Transform::from_xyz(centre, board.read_y(index), 0.8),
            Shape::Read { index },
            ViewMarker::Cover,
        ));
    }

    // The arithmetic line, the note, and the closing line: the frame's three
    // footers, so they stand at the same height as on every other screen.
    for (y, part, size, color) in [
        (
            board.strip_y,
            Part::Strip,
            board.text,
            theme::TEXT_SECONDARY,
        ),
        (board.note_y, Part::Note, board.text * 0.93, theme::TEXT_DIM),
        (
            board.closing_y,
            Part::Closing,
            board.text * 0.93,
            theme::TEXT_DIM,
        ),
    ] {
        Run::new("", Face::Ui, size, color).draw(
            ctx,
            Vec2::new(board.label_x(), y),
            Anchor::West,
            (part, ViewMarker::Cover),
        );
    }
}

/// Recolours the bases and rewrites the numbers as the replay advances.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<Loc>,
    mut shapes: Query<(&Shape, &mut Sprite, &mut Transform)>,
    mut parts: Query<(&Part, &mut Text2d, &mut TextColor), Without<Shape>>,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let board = state.board;
    let tick = playback.tick();
    let trace = &state.trace;
    let step = trace.step(tick);
    let stage = trace.stage(tick);
    let example = state.example();
    let lang = loc.lang;

    for (shape, mut sprite, mut transform) in &mut shapes {
        match *shape {
            Shape::Base { index } => {
                sprite.color = if step.coverage[index] == 0 {
                    theme::MISS.with_alpha(0.55)
                } else {
                    theme::TEXT_DIM.with_alpha(0.20)
                };
            }
            Shape::Bar { index } => {
                let depth = step.coverage[index] as f32;
                let height = depth * board.unit;
                sprite.custom_size = Some(Vec2::new(board.bar_width, height));
                transform.translation.y = board.bar_top - height * 0.5;
                sprite.color = if depth == 0.0 {
                    Color::NONE
                } else {
                    theme::ACCENT.with_alpha(0.35 + 0.11 * depth.min(6.0))
                };
            }
            Shape::Read { index } => {
                // The strips arrive one per tick; the newest one is warm so a
                // reader can tell which read just landed.
                sprite.color = if index + 1 > step.reads {
                    Color::NONE
                } else if index + 1 == step.reads && step.landed.is_some() {
                    theme::WARM.with_alpha(0.85)
                } else {
                    theme::ACCENT.with_alpha(0.28)
                };
            }
        }
    }

    for (part, mut text, mut color) in &mut parts {
        let wanted = match *part {
            Part::Heading => match lang {
                Lang::Zh => format!(
                    "{} 个碱基的基因组，{} 条 read，每条 {} 个碱基",
                    example.genome,
                    example.reads(),
                    example.read_len
                ),
                Lang::En => format!(
                    "a genome of {} bases, {} reads of {}",
                    example.genome,
                    example.reads(),
                    example.read_len
                ),
            },
            Part::Strip => strip_text(step, example, stage, lang),
            Part::Note => gap_speech(step, stage, lang),
            Part::Closing => match stage {
                // Printed from the first frame it would be the answer before
                // the question; it waits for the count.
                Stage::Report => closing_line(step, lang),
                _ => String::new(),
            },
        };
        if text.0 != wanted {
            text.0 = wanted;
        }
        if matches!(part, Part::Closing) {
            color.0 = if stage == Stage::Report {
                theme::TEXT_DIM
            } else {
                Color::NONE
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(index: usize) -> State {
        let mut state = State::new(&Options::default());
        state.index = index;
        state.rebuild();
        state
    }

    #[test]
    fn the_three_bands_fit_the_window() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let board = Board::compute(&frame, 6, 36);
        let last = board.base_x(35);
        assert!(
            last + board.step * 0.5 < frame.main.max.x,
            "{last} runs off"
        );
        assert!(
            board.base_x(0) > board.label_x(),
            "the row runs into its names"
        );
        assert!(board.label_x() >= frame.left());
        // The tallest bar the examples reach must stay clear of the ruler.
        let floor = board.bar_top - 6.0 * board.unit;
        assert!(floor > board.mark_y, "{floor} sits on the ruler");
        // The picture is `main` and the three lines are the page's footers: the
        // ruler hangs just over the slot's bottom edge, and the closing line
        // stands in the band, not in the picture (`LESSONS.md` §213).
        assert!(board.mark_y > frame.main.min.y, "{}", board.mark_y);
        assert!(frame.has_foot());
        assert!((board.closing_y - frame.foot.closing).abs() < 1e-4);
    }

    #[test]
    fn every_read_strip_sits_on_the_reads_it_covers() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let board = Board::compute(&frame, 6, 36);
        let example = cover::EXAMPLES[0];
        let start = example.starts[0];
        let last = start + example.read_len - 1;
        let centre = (board.base_x(start) + board.base_x(last)) * 0.5;
        let width = example.read_len as f32 * board.step - 4.0;
        // The strip covers its own bases and nothing else: two pixels in from
        // the first base's left edge, two short of the last one's right edge.
        let want_left = board.base_x(start) - board.step * 0.5;
        let want_right = board.base_x(last) + board.step * 0.5;
        assert!((centre - width * 0.5 - want_left - 2.0).abs() < 0.01);
        assert!((centre + width * 0.5 - (want_right - 2.0)).abs() < 0.01);
    }

    #[test]
    fn the_question_tick_says_nothing_was_seen() {
        let state = state(0);
        let line = state.narration(0, Lang::Zh);
        assert!(line.contains("1 倍"), "{line}");
        assert_eq!(state.phase(0), Phase::Spread);
    }

    #[test]
    fn the_last_tick_switches_phase_and_names_the_gaps() {
        let state = state(0);
        let last = state.trace.timeline_len() - 1;
        assert_eq!(state.phase(last), Phase::Seen);
        let note = gap_speech(state.trace.step(last), Stage::Report, Lang::Zh);
        assert!(note.contains("12..20"), "{note}");
        assert!(note.contains("32..36"), "{note}");
    }

    #[test]
    fn the_statistics_count_reads_bases_and_holes() {
        let state = state(1);
        let last = state.trace.timeline_len() - 1;
        let rows = state.stats(last, Lang::Zh);
        assert_eq!(rows.len(), 4);
        assert!(rows[0].contains("18/18"), "{:?}", rows);
        assert!(rows[1].contains("3.00"), "{:?}", rows);
        assert!(rows[2].contains("35/36"), "{:?}", rows);
        assert!(rows[3].contains('1'), "{:?}", rows);
    }

    #[test]
    fn every_tick_has_a_line_in_both_languages() {
        for index in 0..cover::EXAMPLES.len() {
            let state = state(index);
            for tick in 0..state.trace.timeline_len() {
                for lang in [Lang::Zh, Lang::En] {
                    assert!(
                        !state.narration(tick, lang).trim().is_empty(),
                        "{index}/{tick} in {lang:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_closing_line_quotes_the_depth_it_reached() {
        let state = state(0);
        let last = state.trace.timeline_len() - 1;
        let line = closing_line(state.trace.step(last), Lang::Zh);
        assert!(line.contains("1 倍"), "{line}");
    }
}
