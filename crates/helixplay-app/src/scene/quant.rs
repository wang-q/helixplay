//! Transcript quantification: two unknowns, solved by turns.
//!
//! The reads are on the table, but they do not say which isoform they came
//! from: one that falls inside a shared exon fits every isoform carrying that
//! exon. Counting such a read for each candidate inflates the totals, and
//! throwing it away loses reads. The abundances are unknown for the same
//! reason - you cannot count the reads before you know the abundances, and you
//! cannot know the abundances before the reads are counted.
//!
//! So the screen does what the tools do: start from equal abundances, split
//! every read in proportion, count the split, repeat. The split is on the left
//! (a fraction per read per isoform), the counts on the right (a bar per
//! isoform) - and a reader can check one frame against the next: the numbers in
//! a row, times the copies, add up to the bars above.
//!
//! The first pass from equal abundances is the even split, which is the answer
//! that looks reasonable and is wrong: it never comes back to notice that the
//! isoform with more unique reads should claim more of the shared ones.
//! Iterating is the whole lesson.

use bevy::prelude::*;
use helixlang::Anchor;
use helixplay_core::quant::{self, Example, QuantTrace};

use crate::cli::Options;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Loc, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// The table and the bars share one column: the bars are what the table feeds.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Quant,
    name: Phrase::new("转录本定量", "Transcript abundance"),
    subtitle: Phrase::new("read 分给转录本", "Reads split across isoforms"),
    tagline: Phrase::new(
        "不知道谁多，就一轮轮把份额挪过去",
        "Split, count, repeat until the split stops moving",
    ),
    template: PAGE,
    category: crate::scene::Category::Probability,
    aliases: &["quant", "em", "abundance", "rnaseq", "rsem"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// Table column heads.
const POSITION: Phrase = Phrase::new("read 位置", "read");
const COPIES: Phrase = Phrase::new("条数", "copies");
const FITS: Phrase = Phrase::new("可解释", "fits");
/// Word for the row of totals.
const TOTAL: Phrase = Phrase::new("合计", "expected");
/// Caption under the table.
const TABLE_CAPTION: Phrase = Phrase::new(
    "格子是这条 read 分给该转录本的比例",
    "each cell is the fraction of that read credited to the isoform",
);
/// Caption under the bars.
const BAR_CAPTION: Phrase = Phrase::new(
    "条上的数是这个转录本的丰度，条的长度就按它画",
    "the number on a bar is that isoform's abundance, and the bar is drawn to it",
);
/// The even split, shown once there is something to compare it with.
const NAIVE: Phrase = Phrase::new("平均分", "even split");
/// Stats labels.
const READS: Phrase = Phrase::new("read", "reads");
const ROUND: Phrase = Phrase::new("轮", "round");
const CHANGE: Phrase = Phrase::new("变化", "moved");
const MOVING: Phrase = Phrase::new("还在动", "still moving");
const SETTLED: Phrase = Phrase::new("已经不动了", "stopped");
const NOT_YET: Phrase = Phrase::new("还没分", "not split yet");
const START: Phrase = Phrase::new("开始", "start");

const HANDOUT_1: Phrase = Phrase::new(
    "二代测序只给出短 read，不给出这条 read 来自哪个转录本。落在共享外显子上的 read，对所有包含该外显子的转录本都成立。",
    "Short-read sequencing gives reads, not the isoform each read came from. A read inside a shared exon is consistent with every isoform that contains that exon.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "两个未知量互相制约：不知丰度则无法分配 read，不知 read 归属则无法估计丰度。做法是交替进行——按当前丰度把每条 read 分配下去，再按分配结果重算丰度（EM 算法）。",
    "Two unknowns constrain each other: without abundances the reads cannot be assigned, and without assignments the abundances cannot be estimated. The method alternates: allocate every read under the current abundances, then re-estimate the abundances from the allocation.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "第一轮从三条等量出发，得到的是平均分配：看似合理，但它不会把共享的 read 转给独有外显子更多的转录本。此后每轮只移动少量份额，直至不再变化。",
    "Starting from three equal isoforms gives an even split, which looks reasonable and never moves a shared read towards the isoform with more unique exons. Later rounds move small shares until nothing changes.",
);

/// A bar or a cell the replay repaints.
#[derive(Component)]
pub enum Shape {
    /// The abundance bar of one isoform.
    Bar { isoform: usize },
    /// Background of that bar's track.
    Track,
}

/// A piece of text the replay rewrites.
#[derive(Component)]
pub enum Part {
    /// One cell of the split table.
    Share { read: usize, isoform: usize },
    /// Expected reads from one isoform, on the totals row.
    Expected { isoform: usize },
    /// Abundance printed after the bar.
    Abundance { isoform: usize },
    /// The even split, for comparison.
    Naive,
}

/// Geometry of the table and the three bars.
#[derive(Clone, Copy)]
pub struct Board {
    /// Left edge of the read table.
    pub table_left: f32,
    /// Centre of the first table row.
    pub table_top: f32,
    /// Distance between table rows.
    pub row_gap: f32,
    /// Column centres: position, copies, fits, then one per isoform.
    pub columns: [f32; 3],
    /// First isoform column centre.
    pub first_isoform: f32,
    /// Distance between isoform columns.
    pub isoform_gap: f32,
    /// Left edge of the bars and the exon strips.
    pub bar_left: f32,
    /// Width of a bar at abundance 1.
    pub bar_width: f32,
    /// Pixels per base on an exon strip.
    pub unit: f32,
    /// Centre of each isoform's bar.
    pub bars: [f32; 3],
    /// Height of a bar.
    pub bar_height: f32,
    /// Font size for numbers.
    pub number: f32,
    /// Font size for headings and captions.
    pub text: f32,
}

impl Board {
    /// Places the table down the left of the stage and the bars to its right.
    ///
    /// The old numbers were a fixed frame: the rows ran 64 px apart, which put
    /// the table's own caption 182 px below the safe area, and the bars reached
    /// 22 px past the stage. Now the rows are spaced to fit the stage, and the
    /// bars take whatever width is left once their label and their number have
    /// room.
    pub fn compute(frame: &Frame) -> Self {
        // This screen writes nothing under the picture, so its table and bars
        // take the whole canvas rather than stopping at the footer's line.
        let canvas = frame.main;
        let table_left = canvas.min.x;
        // The column heads are the screen's first line: they sit on the
        // frame's heading baseline like every other screen's.
        let table_top = frame.head - 34.0;
        let bar_left = table_left + 670.0;
        Self {
            table_left,
            table_top,
            row_gap: 64.0,
            columns: [table_left + 20.0, table_left + 170.0, table_left + 260.0],
            first_isoform: table_left + 380.0,
            isoform_gap: 100.0,
            bar_left,
            bar_width: (canvas.max.x - bar_left - 90.0).max(120.0),
            unit: 6.2,
            bars: [table_top - 50.0, table_top - 164.0, table_top - 278.0],
            bar_height: 28.0,
            number: 16.0,
            text: 15.0,
        }
    }

    /// Baseline of the table's column heads.
    pub fn head_line(&self) -> f32 {
        textgfx::baseline_of_middle(self.table_top + 34.0, Face::Ui, self.text * 0.85)
    }

    /// Baseline of table row `row`, shared by its label, its copies and its fits.
    pub fn row_line(&self, row: usize) -> f32 {
        textgfx::baseline_of_middle(self.row_y(row), Face::Mono, self.number)
    }

    /// Baseline of the totals row.
    pub fn total_line(&self) -> f32 {
        textgfx::baseline_of_middle(self.total_y(), Face::Mono, self.number * 0.85)
    }

    /// Baseline of the caption under the table.
    pub fn caption_line(&self) -> f32 {
        textgfx::baseline_of_middle(self.total_y() - 34.0, Face::Ui, self.text * 0.85)
    }

    /// Baseline of an isoform's row on the right: its label and its abundance.
    pub fn bar_line(&self, isoform: usize) -> f32 {
        textgfx::baseline_of_middle(self.bars[isoform], Face::Mono, self.text * 1.05)
    }

    /// Baseline of the exon names on the strip above a bar.
    pub fn exon_line(&self, isoform: usize) -> f32 {
        textgfx::baseline_of_middle(
            self.bars[isoform] + 32.0,
            Face::Mono,
            self.text * 0.72,
        )
    }

    /// Baseline of the two lines under the last bar.
    pub fn under_bar_line(&self, which: usize) -> f32 {
        let middle = self.bars[2] - 52.0 - which as f32 * 30.0;
        textgfx::baseline_of_middle(middle, Face::Ui, self.text * 0.85)
    }

    /// Centre of table row `row`.
    pub fn row_y(&self, row: usize) -> f32 {
        self.table_top - row as f32 * self.row_gap
    }

    /// Centre of the totals row, below the reads.
    pub fn total_y(&self) -> f32 {
        self.table_top - 6.0 * self.row_gap - 8.0
    }

    /// Centre of isoform column `isoform`.
    pub fn isoform_x(&self, isoform: usize) -> f32 {
        self.first_isoform + isoform as f32 * self.isoform_gap
    }

    /// Width in pixels of `bases` on an exon strip.
    pub fn exon_width(&self, bases: usize) -> f32 {
        bases as f32 * self.unit
    }
}

/// Which example is on screen and what its run says.
pub struct State {
    index: usize,
    trace: QuantTrace,
    board: Board,
    window: Vec2,
    revision: u64,
}

impl State {
    /// Opens on the first example, nothing split yet.
    pub fn new(_options: &Options) -> Self {
        let index = 0;
        let trace = quant::trace(&quant::EXAMPLES[index]);
        let window = Vec2::new(1600.0, 900.0);
        let board = Board::compute(&Frame::of(window, PAGE));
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
        &quant::EXAMPLES[self.index]
    }

    /// Rebuilds the run after the example changed.
    fn rebuild(&mut self) {
        self.trace = quant::trace(self.example());
        self.board = Board::compute(&Frame::of(self.window, PAGE));
        self.revision += 1;
    }

    /// Fraction of `read` credited to `isoform` at `tick`; blank before the
    /// first round, and for an isoform that cannot explain the read.
    fn share_text(&self, tick: usize, read: usize, isoform: usize) -> String {
        if tick == 0 {
            return String::new();
        }
        let share = self.trace.round(tick).share[read][isoform];
        if share == 0.0 {
            String::new()
        } else {
            format!("{share:.2}")
        }
    }

    /// Abundance of `isoform` at `tick`, two decimals.
    fn abundance(&self, tick: usize, isoform: usize) -> String {
        format!("{:.2}", self.trace.round(tick).theta[isoform])
    }
}

/// The colour an isoform is drawn in: the same three the bars use.
fn isoform_color(isoform: usize) -> Color {
    match isoform {
        0 => theme::GROUP_NONPOLAR,
        1 => theme::GROUP_POLAR,
        _ => theme::GROUP_BASIC,
    }
}

/// `A 0.33 → 0.42`: where an isoform stood, and where this round put it.
fn move_text(
    trace: &QuantTrace,
    example: &Example,
    tick: usize,
    isoform: usize,
) -> String {
    format!(
        "{} {:.2} → {:.2}",
        example.isoforms[isoform].id,
        trace.round(tick - 1).theta[isoform],
        trace.round(tick).theta[isoform]
    )
}

/// The isoform that moved most this round.
fn biggest_move(trace: &QuantTrace, tick: usize) -> usize {
    (0..trace.round(tick).theta.len())
        .max_by(|&left, &right| {
            let step = |isoform: usize| {
                (trace.round(tick).theta[isoform] - trace.round(tick - 1).theta[isoform])
                    .abs()
            };
            step(left).total_cmp(&step(right))
        })
        .unwrap_or(0)
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Quant
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn phase(&self, _tick: usize) -> Phase {
        Phase::Estimate
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let trace = &self.trace;
        let last = trace.timeline_len() - 1;
        let rounds = last;
        vec![
            format!("{} {}", READS.get(lang), trace.total()),
            if tick == 0 {
                START.get(lang).to_owned()
            } else {
                format!("{} {tick} / {rounds}", ROUND.get(lang))
            },
            if tick == 0 {
                format!("{} —", CHANGE.get(lang))
            } else {
                format!("{} {:.3}", CHANGE.get(lang), trace.round(tick).delta)
            },
            if tick == 0 {
                NOT_YET.get(lang).to_owned()
            } else if trace.round(tick).settled {
                SETTLED.get(lang).to_owned()
            } else {
                MOVING.get(lang).to_owned()
            },
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        if tick == 0 {
            return self.example().question.to_owned();
        }
        let trace = &self.trace;
        let example = self.example();
        let round = trace.round(tick);
        let moved = move_text(trace, example, tick, biggest_move(trace, tick));
        if round.settled {
            return settled_line(trace, example, lang);
        }
        match lang {
            Lang::Zh => {
                if tick == 1 {
                    format!(
                        "第 1 轮：三条一样多，每条 read 平均分给能解释它的转录本，再数一遍——{moved}。这一步就是平均分。"
                    )
                } else {
                    let counts: Vec<String> = (0..example.isoforms.len())
                        .map(|isoform| {
                            format!(
                                "{} {:.1}",
                                example.isoforms[isoform].id,
                                trace.round(tick).theta[isoform] * trace.total() as f64
                            )
                        })
                        .collect();
                    format!(
                        "第 {tick} 轮：拿上一轮的丰度再分一遍、再数一遍，数出 {} 条——{moved}。",
                        counts.join("、")
                    )
                }
            }
            Lang::En => {
                if tick == 1 {
                    format!(
                        "round 1: all three start equal, so every read is split evenly among the isoforms that fit it, then counted - {moved}. That is the even split."
                    )
                } else {
                    let counts: Vec<String> = (0..example.isoforms.len())
                        .map(|isoform| {
                            format!(
                                "{} {:.1}",
                                example.isoforms[isoform].id,
                                trace.round(tick).theta[isoform] * trace.total() as f64
                            )
                        })
                        .collect();
                    format!(
                        "round {tick}: split again by the abundances from the round before and count - {} reads; {moved}.",
                        counts.join(", ")
                    )
                }
            }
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
        quant::EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % quant::EXAMPLES.len();
        self.rebuild();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = quant::EXAMPLES.iter().position(|entry| entry.id == id) else {
            return false;
        };
        self.index = index;
        self.rebuild();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.window = ctx.window;
        self.board = Board::compute(&Frame::of(self.window, PAGE));
        draw(ctx, self);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// The closing line: where the run stopped, and what the even split said.
fn settled_line(trace: &QuantTrace, example: &Example, lang: Lang) -> String {
    let last = trace.timeline_len() - 1;
    let theta = &trace.round(last).theta;
    let list: Vec<String> = (0..theta.len())
        .map(|isoform| format!("{} {:.2}", example.isoforms[isoform].id, theta[isoform]))
        .collect();
    let naive: Vec<String> = trace
        .naive()
        .iter()
        .enumerate()
        .map(|(isoform, value)| format!("{} {value:.2}", example.isoforms[isoform].id))
        .collect();
    let moved = trace.round(last).delta;
    // With no shared read the even split is already the answer, and saying it
    // "did not come back" would be a claim about a correction that never had
    // anything to correct.
    let apart = trace
        .naive()
        .iter()
        .zip(theta)
        .map(|(even, now)| (even - now).abs())
        .fold(0.0_f64, f64::max);
    if apart < 0.01 {
        return match lang {
            Lang::Zh => format!(
                "{} 轮后不动了：{}。没有共享 read 时平均分本来就是答案，这里只是把它算了出来。",
                last,
                list.join("、")
            ),
            Lang::En => format!(
                "settled after {last} rounds: {}. No read is shared, so the even split was the answer all along; this only computed it.",
                list.join(", ")
            ),
        };
    }
    match lang {
        Lang::Zh => format!(
            "{} 轮后不动了（这一轮只挪 {moved:.3}）：{}。平均分给的还是 {}——共享 read 挪给独有 read 多的那一个了。",
            last,
            list.join("、"),
            naive.join("、")
        ),
        Lang::En => format!(
            "settled after {last} rounds (the last one moved only {moved:.3}): {}. The even split still said {} - the shared reads went where the unique ones were.",
            list.join(", "),
            naive.join(", ")
        ),
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Spawns the table, the exon strips and one bar per isoform.
fn draw(ctx: &mut BuildCtx, state: &State) {
    let board = state.board;
    let trace = &state.trace;
    let example = state.example();
    let lang = ctx.lang;

    // Column heads. The isoform ids over the share columns are on the same
    // line, so they take this baseline rather than their own middle.
    let line = board.head_line();
    let heads = [
        (POSITION.get(lang), board.columns[0], Anchor::West),
        (COPIES.get(lang), board.columns[1], Anchor::Center),
        (FITS.get(lang), board.columns[2], Anchor::Center),
    ];
    for (text, x, anchor) in heads {
        Run::new(text, Face::Ui, board.text * 0.85, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(x, line),
            anchor,
            ViewMarker::Quant,
        );
    }
    for isoform in 0..example.isoforms.len() {
        Run::new(
            example.isoforms[isoform].id,
            Face::Mono,
            board.text * 0.95,
            isoform_color(isoform),
        )
        .draw(
            ctx,
            Vec2::new(board.isoform_x(isoform), line),
            Anchor::Center,
            ViewMarker::Quant,
        );
    }

    // One row per distinct read: its label, its copies, its fits, and the
    // share it hands to each isoform.
    for (read, reading) in trace.readings().iter().enumerate() {
        let y = board.row_y(read);
        let line = board.row_line(read);
        Run::new(
            reading.label,
            Face::Mono,
            board.number * 0.9,
            theme::TEXT_SECONDARY,
        )
        .draw(
            ctx,
            Vec2::new(board.columns[0], line),
            Anchor::West,
            ViewMarker::Quant,
        );
        Run::new(
            &format!("x{}", reading.count),
            Face::Mono,
            board.number * 0.85,
            theme::TEXT_DIM,
        )
        .draw(
            ctx,
            Vec2::new(board.columns[1], line),
            Anchor::Center,
            ViewMarker::Quant,
        );
        let fits: String = reading
            .fits
            .iter()
            .map(|&isoform| example.isoforms[isoform].id)
            .collect();
        Run::new(&fits, Face::Mono, board.number * 0.85, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(board.columns[2], line),
            Anchor::Center,
            ViewMarker::Quant,
        );
        for isoform in 0..example.isoforms.len() {
            Run::new("", Face::Mono, board.number, isoform_color(isoform)).draw(
                ctx,
                Vec2::new(board.isoform_x(isoform), line),
                Anchor::Center,
                (Part::Share { read, isoform }, ViewMarker::Quant),
            );
        }
        let _ = y;
    }

    // Totals: the reads sequenced, and the reads credited to each isoform.
    let y = board.total_y();
    let line = board.total_line();
    Run::new(
        TOTAL.get(lang),
        Face::Ui,
        board.text * 0.9,
        theme::TEXT_SECONDARY,
    )
    .draw(
        ctx,
        Vec2::new(board.columns[0], line),
        Anchor::West,
        ViewMarker::Quant,
    );
    Run::new(
        &format!("{}", trace.total()),
        Face::Mono,
        board.number * 0.85,
        theme::TEXT_DIM,
    )
    .draw(
        ctx,
        Vec2::new(board.columns[1], line),
        Anchor::Center,
        ViewMarker::Quant,
    );
    for isoform in 0..example.isoforms.len() {
        Run::new("", Face::Mono, board.number * 0.85, isoform_color(isoform)).draw(
            ctx,
            Vec2::new(board.isoform_x(isoform), line),
            Anchor::Center,
            (Part::Expected { isoform }, ViewMarker::Quant),
        );
    }
    Run::new(
        TABLE_CAPTION.get(lang),
        Face::Ui,
        board.text * 0.85,
        theme::TEXT_DIM,
    )
    .draw(
        ctx,
        Vec2::new(board.table_left, board.caption_line()),
        Anchor::West,
        ViewMarker::Quant,
    );
    let _ = y;

    // One row per isoform: the exons it keeps, its track and its bar.
    for (isoform, spec) in example.isoforms.iter().enumerate() {
        let base = board.bars[isoform];
        let color = isoform_color(isoform);
        Run::new(spec.id, Face::Mono, board.text * 1.05, color).draw(
            ctx,
            Vec2::new(board.bar_left - 14.0, board.bar_line(isoform)),
            Anchor::East,
            ViewMarker::Quant,
        );
        let mut x = board.bar_left;
        for &exon in spec.exons {
            let width = board.exon_width(example.exons[exon].seq.len());
            ctx.commands.spawn((
                Sprite::from_color(
                    theme::mix(theme::BG, color, 0.34),
                    Vec2::new(width - 2.0, 13.0),
                ),
                Transform::from_xyz(x + width * 0.5, base + 32.0, 0.4),
                ViewMarker::Quant,
            ));
            Run::new(
                example.exons[exon].label,
                Face::Mono,
                board.text * 0.72,
                theme::mix(theme::TEXT_SECONDARY, theme::TEXT_DIM, 0.4),
            )
            .draw(
                ctx,
                Vec2::new(x + width * 0.5, board.exon_line(isoform)),
                Anchor::Center,
                ViewMarker::Quant,
            );
            x += width;
        }
        ctx.commands.spawn((
            Sprite::from_color(
                theme::mix(theme::BG, theme::TEXT_DIM, 0.16),
                Vec2::new(board.bar_width, board.bar_height),
            ),
            Transform::from_xyz(board.bar_left + board.bar_width * 0.5, base, 0.2),
            Shape::Track,
            ViewMarker::Quant,
        ));
        ctx.commands.spawn((
            Sprite::from_color(theme::mix(theme::BG, color, 0.85), Vec2::ZERO),
            Transform::from_xyz(board.bar_left, base, 0.3),
            Shape::Bar { isoform },
            ViewMarker::Quant,
        ));
        Run::new("", Face::Mono, board.number * 0.9, color).draw(
            ctx,
            Vec2::new(
                board.bar_left + board.bar_width + 10.0,
                board.bar_line(isoform),
            ),
            Anchor::West,
            (Part::Abundance { isoform }, ViewMarker::Quant),
        );
    }
    Run::new(
        BAR_CAPTION.get(lang),
        Face::Ui,
        board.text * 0.85,
        theme::TEXT_DIM,
    )
    .draw(
        ctx,
        Vec2::new(board.bar_left, board.under_bar_line(0)),
        Anchor::West,
        ViewMarker::Quant,
    );
    Run::new("", Face::Ui, board.text * 0.85, theme::TEXT_SECONDARY).draw(
        ctx,
        Vec2::new(board.bar_left, board.under_bar_line(1)),
        Anchor::West,
        (Part::Naive, ViewMarker::Quant),
    );
}

/// Repaints the cells and the bars for the current tick.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<Loc>,
    mut shapes: Query<(&Shape, &mut Sprite, &mut Transform)>,
    mut parts: Query<(&Part, &mut Text2d, &mut Transform), Without<Shape>>,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let board = state.board;
    let tick = playback.tick();
    let trace = &state.trace;
    let example = state.example();
    let lang = loc.lang;

    for (shape, mut sprite, mut transform) in &mut shapes {
        match *shape {
            Shape::Bar { isoform } => {
                let theta = trace.round(tick).theta[isoform];
                let width = (board.bar_width as f64 * theta).max(1.0) as f32;
                sprite.custom_size = Some(Vec2::new(width, board.bar_height));
                transform.translation.x = board.bar_left + width * 0.5;
            }
            Shape::Track => {
                transform.translation.x = board.bar_left + board.bar_width * 0.5;
            }
        }
    }

    for (part, mut text, mut transform) in &mut parts {
        match *part {
            Part::Share { read, isoform } => {
                let wanted = state.share_text(tick, read, isoform);
                if text.0 != wanted {
                    text.0 = wanted;
                }
                // A share starts as an empty run; a centred one would sit half
                // a number to the right once it is filled in.
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(board.isoform_x(isoform), board.row_line(read)),
                    Anchor::Center,
                    board.number,
                );
            }
            Part::Expected { isoform } => {
                // Nothing has been handed out on the opening frame, so the row
                // stays empty until there is a split to sum.
                let wanted = if tick == 0 {
                    String::new()
                } else {
                    format!("{:.1}", trace.expected(tick, isoform))
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(board.isoform_x(isoform), board.total_line()),
                    Anchor::Center,
                    board.number * 0.85,
                );
            }
            Part::Abundance { isoform } => {
                let wanted = state.abundance(tick, isoform);
                if text.0 != wanted {
                    text.0 = wanted;
                }
                // Sit the number just past the end of the bar, so a short bar
                // cannot be read as a long one with its label inside.
                let width = board.bar_width * trace.round(tick).theta[isoform] as f32;
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(
                        board.bar_left + width.max(1.0) + 10.0,
                        board.bar_line(isoform),
                    ),
                    Anchor::West,
                    board.number * 0.9,
                );
            }
            Part::Naive => {
                let wanted = if tick == 0 {
                    String::new()
                } else {
                    let list: Vec<String> = trace
                        .naive()
                        .iter()
                        .enumerate()
                        .map(|(isoform, value)| {
                            format!("{} {value:.2}", example.isoforms[isoform].id)
                        })
                        .collect();
                    format!("{}：{}", NAIVE.get(lang), list.join(" · "))
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    Vec2::new(board.bar_left, board.under_bar_line(1)),
                    Anchor::West,
                    board.text * 0.85,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Demo;

    fn demo() -> Demo {
        Demo::new(&Options {
            scene: Some("quant".to_owned()),
            ..Default::default()
        })
    }

    #[test]
    fn the_screen_opens_with_reads_and_no_split() {
        let demo = demo();
        assert_eq!(demo.stats(0, Lang::Zh)[0], "read 12");
        assert_eq!(demo.stats(0, Lang::Zh)[1], "开始");
        assert!(demo.narration(0, Lang::Zh).contains('？'));
        assert_eq!(demo.knobs(Lang::Zh).len(), 0, "no knobs on this screen");
    }

    #[test]
    fn the_first_round_is_named_as_the_even_split() {
        let demo = demo();
        let line = demo.narration(1, Lang::Zh);
        assert!(line.contains("平均分"), "{line}");
        assert!(line.contains("A 0.33 → 0.42"), "{line}");
    }

    #[test]
    fn a_later_round_says_where_the_split_came_from() {
        let demo = demo();
        let line = demo.narration(3, Lang::Zh);
        assert!(line.contains("第 3 轮"), "{line}");
        assert!(line.contains("再分一遍"), "{line}");
        assert!(line.contains("→"), "{line}");
    }

    #[test]
    fn the_closing_line_compares_the_run_with_the_even_split() {
        let demo = demo();
        let end = demo.timeline_len() - 1;
        let line = demo.narration(end, Lang::Zh);
        assert!(line.contains("平均分"), "{line}");
        assert!(line.contains("A 0.53"), "{line}");
        assert_eq!(demo.stats(end, Lang::Zh)[3], "已经不动了");
    }

    #[test]
    fn the_run_stops_moving_before_the_last_tick() {
        let demo = demo();
        let end = demo.timeline_len() - 1;
        assert_eq!(demo.stats(end, Lang::Zh)[1], format!("轮 {end} / {end}"));
        assert_ne!(demo.stats(1, Lang::Zh)[3], "已经不动了");
    }

    #[test]
    fn a_run_without_ambiguous_reads_is_just_counting() {
        let demo = Demo::new(&Options {
            scene: Some("quant".to_owned()),
            example: Some("quant-clean".to_owned()),
            ..Default::default()
        });
        assert_eq!(demo.timeline_len(), 3);
        let line = demo.narration(1, Lang::Zh);
        assert!(line.contains("A 0.33 → 0.50"), "{line}");
        assert_eq!(demo.stats(1, Lang::Zh)[0], "read 6");
    }

    /// With nothing shared, the even split is the answer; the closing line must
    /// not claim the run corrected it.
    #[test]
    fn a_clean_run_says_the_even_split_was_already_right() {
        let demo = Demo::new(&Options {
            scene: Some("quant".to_owned()),
            example: Some("quant-clean".to_owned()),
            ..Default::default()
        });
        let end = demo.timeline_len() - 1;
        let line = demo.narration(end, Lang::Zh);
        assert!(line.contains("没有共享 read"), "{line}");
        assert!(!line.contains("挪给"), "{line}");
    }
}
