//! Base quality: how much a letter is worth.
//!
//! The pileup is the same shape the phasing screen uses - reads in rows, sites
//! in columns - but that screen reads the letters alone. Here every letter
//! carries the score the sequencer gave it, and the screen folds those scores
//! into a belief about one disputed site. Two weak votes for `A` lose to one
//! strong vote for `G`, and the written answer is a probability, not a count.
//!
//! The frame is meant to be checked, not admired: the four bars at the right
//! are the belief at the disputed site and sum to one, the vote line under them
//! is what counting would have said, and the two disagreeing is the whole
//! lesson.

use bevy::prelude::*;
use helixplay_core::phred::{self, BASES, Example, Step, Trace};
use helixsvg::Anchor;

use crate::cli::Options;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Loc, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Category, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// The pileup in the wide slot, the belief panel in the narrow one: the reads
/// are the evidence, the panel is what the evidence is worth. No footer band,
/// so the two columns take the whole body.
const PAGE: Template = Template::FigureSidebar;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Phred,
    name: Phrase::new("碱基质量", "Base quality"),
    subtitle: Phrase::new("每个字母后面还有一个分数", "Every base carries a score"),
    tagline: Phrase::new(
        "两条 Q10 的证据不及一条 Q30",
        "Two Q10s are worth less evidence than one Q30",
    ),
    template: PAGE,
    category: Category::Variation,
    aliases: &["phred", "quality", "consensus", "pileup", "baseq"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// Row label for the consensus line.
const CONSENSUS: Phrase = Phrase::new("共识", "consensus");
/// Stats and panel labels.
const READS: Phrase = Phrase::new("read", "reads");
const DEPTH: Phrase = Phrase::new("深度", "depth");
const EVIDENCE: Phrase = Phrase::new("证据", "belief");
const RESULT: Phrase = Phrase::new("结论", "call");
const CALLED: Phrase = Phrase::new("判成", "called");
const VOTE: Phrase = Phrase::new("数票", "votes");
const TIE: Phrase = Phrase::new("平", "tied");
const REFERENCE: Phrase = Phrase::new("参考", "reference");
const BAR_CAPTION: Phrase = Phrase::new(
    "色条长度是该 read 在这一列判给该碱基的概率，同一列四条相加为一",
    "a bar's length is the share of belief this read gives that base; the four add up to one",
);
const CALL_CAPTION: Phrase = Phrase::new(
    "格子下沿那条短横越长，这条 read 越确定；共识行与参考不同的那一格是候选变异",
    "a longer underline is a surer read; a consensus letter that differs from the reference is a variant candidate",
);

const HANDOUT_1: Phrase = Phrase::new(
    "测序仪不只给出碱基字母，还给出每个碱基的质量值：Q30 对应千分之一的错误率，Q10 对应十分之一。前面各节把字母当作事实，本节还要给出它有多确定。",
    "A sequencer reports not only bases but a quality for each: Q30 means one error in a thousand, Q10 one in ten. Earlier sections took the letters as fact; this one also states how certain they are.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "按票数判定会出错：两条 read 为 A、一条为 G 即判为 A。但错误率是相乘的：支持的碱基保留 1 减错误率，不支持的三者平分，几条相乘后票多者未必胜出。",
    "Counting votes goes wrong: two reads say A, one says G, so call A. But error probabilities multiply: the supported base keeps one minus its error rate, the other three share it, and after multiplying, the majority does not always win.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "仍是那张堆叠图：read 为行，位点为列。phase 一节只读字母，本节还读字母后的质量值。两条 Q10 对一条 Q30，可先判断该格判为哪个碱基、可信度多少，再与图对照。",
    "The same pileup, reads as rows and sites as columns. The phase screen read the letters; this one also reads the quality behind them. Two Q10 reads against one Q30: decide the call and its confidence, then check the figure.",
);

/// A rectangle the replay repaints.
#[derive(Component)]
pub enum Shape {
    /// Fill of one pileup cell.
    Cell { read: usize, site: usize },
    /// The quality underline at the bottom of that cell.
    Gauge { read: usize, site: usize },
    /// The bar showing one base's share of the belief.
    Bar { base: usize },
    /// The mark under a consensus letter that differs from the reference.
    Variant { site: usize },
}

/// A piece of text the replay rewrites.
#[derive(Component)]
pub enum Part {
    /// The base printed in one pileup cell.
    CellBase { read: usize, site: usize },
    /// The score printed beside it.
    CellQ { read: usize, site: usize },
    /// One letter of the consensus line.
    Consensus { site: usize },
    /// Share of belief printed after a bar.
    BarValue { base: usize },
    /// The headline: which base this site is called as.
    Verdict,
    /// The error rate that headline stands on.
    Quality,
    /// What counting the reads would have said.
    Votes,
    /// One line saying how the two answers compare.
    Note,
}

/// Geometry of the pileup and the belief panel.
#[derive(Clone, Copy)]
pub struct Board {
    /// Left edge of the read labels.
    pub label_x: f32,
    /// Centre of the first site column.
    pub column_left: f32,
    /// Distance between site columns.
    pub column_gap: f32,
    /// Size of one pileup cell.
    pub cell: Vec2,
    /// Baseline of the position numbers.
    pub pos_line: f32,
    /// Height of the reference row.
    pub ref_line: f32,
    /// Centre of the first read row.
    pub read_top: f32,
    /// Distance between read rows.
    pub read_gap: f32,
    /// Baseline of the consensus row.
    pub consensus_line: f32,
    /// Baseline of the caption under the consensus row.
    pub caption_line: f32,
    /// Left edge of the belief bars.
    pub panel_left: f32,
    /// Right edge of the base labels, left of the bars.
    pub bar_label_x: f32,
    /// Width of a bar at probability one.
    pub bar_width: f32,
    /// Height of a bar.
    pub bar_height: f32,
    /// Centre height of the four bars.
    pub bars: [f32; 4],
    /// Baseline of the panel heading.
    pub heading_line: f32,
    /// Baseline of the verdict.
    pub verdict_line: f32,
    /// Baseline of the error rate under the verdict.
    pub quality_line: f32,
    /// Baseline of the vote line.
    pub vote_line: f32,
    /// Baseline of the comparison line.
    pub note_line: f32,
    /// Baseline of the caption under the bars.
    pub bar_caption_line: f32,
    /// Font size for residues and bars.
    pub number: f32,
    /// Font size for labels and captions.
    pub text: f32,
    /// Font size for positions and scores.
    pub small: f32,
}

/// Narrowest a chip may get, and the widest the whole pileup is allowed to be.
/// A chip is a box around one letter and its score, so its width is a property
/// of the letter, not of the window.
const CELL_W: f32 = 100.0;
/// Gap between two chips on one row: enough that two neighbouring sites read as
/// two cells rather than one long box.
const CELL_GAP: f32 = 12.0;
/// Left edge of the read labels, from the canvas's left edge.
const LABEL_INSET: f32 = 96.0;
/// From a read row's middle down to the rule above the consensus row: half a
/// chip plus the gap that keeps the two from touching.
const CLEARANCE: f32 = 62.0;

impl Board {
    /// Places the pileup in the wide slot and the belief panel in the narrow
    /// one.
    ///
    /// This screen writes nothing under its picture — the closing sentence is
    /// the narration line, which the HUD draws outside the frame — so both
    /// slots take the whole body instead of stopping at the footer's first
    /// line. They start on the frame's heading and end on the slot's bottom
    /// edge together: that is what keeps the two halves from drifting apart
    /// when an example has three reads instead of six.
    pub fn compute(frame: &Frame, reads: usize) -> Self {
        let canvas = frame.main;
        let column = frame.rail.unwrap_or(frame.main);
        let head = frame.head;

        let label_x = canvas.min.x + LABEL_INSET;
        let column_left = label_x + 58.0;
        let ref_line = head - 28.0;
        // The rows hang off the reference line — they are what it heads — and
        // take the band's height between them, stopping a chip and a rule short
        // of the consensus row. Six reads land on that rule; three spread out
        // over the same band rather than leaving half the canvas empty.
        let band_top = ref_line - 34.0;
        let floor = canvas.min.y + 106.0;
        // Above this a pileup stops reading as a stack of reads and starts
        // reading as a list; a short example leaves the rest of the column
        // empty rather than throwing its three rows to the four corners.
        let read_gap = if reads > 1 {
            ((band_top - floor - CLEARANCE) / (reads - 1) as f32).clamp(40.0, 130.0)
        } else {
            0.0
        };
        let read_top = band_top;
        let last_read = band_top - read_gap * reads.saturating_sub(1) as f32;
        let consensus_line = (last_read - CLEARANCE).max(floor);
        let caption_line = consensus_line - 66.0;

        // The bars fill their own column: the base labels take the first 26 px
        // and `0.00` the last 70, so the track is whatever the column has left
        // rather than a share of the whole window.
        let bar_label_x = column.min.x;
        let panel_left = bar_label_x + 26.0;
        let bar_width = (column.width() - 26.0 - 70.0).max(80.0);
        let verdict_line = head - 36.0;
        let quality_line = verdict_line - 28.0;
        let vote_line = consensus_line + 34.0;
        let first_bar = quality_line - 62.0;
        let last_bar = vote_line + 70.0;
        let bar_gap = ((first_bar - last_bar) / 3.0).max(30.0);

        Self {
            label_x,
            column_left,
            column_gap: CELL_W + CELL_GAP,
            cell: Vec2::new(CELL_W, (read_gap * 0.62).clamp(30.0, 56.0)),
            pos_line: head,
            ref_line,
            read_top,
            read_gap,
            consensus_line,
            caption_line,
            panel_left,
            bar_label_x,
            bar_width,
            bar_height: 30.0,
            bars: [
                first_bar,
                first_bar - bar_gap,
                first_bar - 2.0 * bar_gap,
                first_bar - 3.0 * bar_gap,
            ],
            heading_line: head,
            verdict_line,
            quality_line,
            vote_line,
            note_line: consensus_line,
            bar_caption_line: caption_line,
            number: 17.0,
            text: 15.0,
            small: 12.0,
        }
    }

    /// Centre of one site column.
    pub fn column_x(&self, site: usize) -> f32 {
        self.column_left + site as f32 * self.column_gap
    }

    /// Centre of read row `read` — the middle of its chips.
    pub fn read_y(&self, read: usize) -> f32 {
        self.read_top - read as f32 * self.read_gap
    }

    /// Baseline of read row `read`, shared by its label, its base and its
    /// score: three sizes on one line, so one line has one baseline.
    pub fn read_line(&self, read: usize) -> f32 {
        textgfx::baseline_of_middle(self.read_y(read), Face::Mono, self.number)
    }

    /// Baseline of a bar's letter and its value.
    pub fn bar_line(&self, base: usize) -> f32 {
        textgfx::baseline_of_middle(self.bars[base], Face::Mono, self.number * 1.05)
    }

    /// Height of the quality underline inside a read's chip.
    pub fn gauge_y(&self, read: usize) -> f32 {
        self.read_y(read) - self.cell.y * 0.38
    }
}

/// Which example is on screen and what its reads say.
pub struct State {
    index: usize,
    trace: Trace,
    board: Board,
    window: Vec2,
    revision: u64,
}

impl State {
    /// Opens on the first example, no read folded in yet.
    pub fn new(_options: &Options) -> Self {
        let index = 0;
        let trace = phred::trace(phred::EXAMPLES[index]);
        let window = Vec2::new(1600.0, 900.0);
        let board =
            Board::compute(&Frame::of(window, PAGE), phred::EXAMPLES[index].reads.len());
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
        phred::EXAMPLES[self.index]
    }

    /// Rebuilds the run after the example changed.
    fn rebuild(&mut self) {
        self.trace = phred::trace(self.example());
        self.board =
            Board::compute(&Frame::of(self.window, PAGE), self.example().reads.len());
        self.revision += 1;
    }

    /// How many reads have been folded in by `tick`.
    fn taken(&self, tick: usize) -> usize {
        tick.min(self.example().reads.len())
    }
}

/// The colour a base is drawn in, the same four the rest of the app uses.
fn base_color(base: char) -> Color {
    match base {
        'A' => theme::BASE_COLORS[2],
        'C' => theme::BASE_COLORS[1],
        'G' => theme::BASE_COLORS[3],
        'T' | 'U' => theme::BASE_COLORS[0],
        _ => theme::TEXT_SECONDARY,
    }
}

/// True once the replay has folded one read in.
fn folded(tick: usize, read: usize) -> bool {
    tick > read
}

/// `41–43`, the span a read covers, as printed in the narration.
fn span_text(read: &phred::Read) -> String {
    format!("{}–{}", read.from, read.to)
}

/// Global position of a site, for the narration.
fn site_text(example: &Example, site: usize) -> String {
    format!("第 {} 位", example.sites[site].pos)
}

/// The belief at the focal site, as a short string: `G 0.80`, or `—`.
fn belief_text(step: &Step) -> String {
    match step.winner() {
        Some((base, chance)) => format!("{base} {chance:.2}"),
        None => "—".to_owned(),
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Phred
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn phase(&self, _tick: usize) -> Phase {
        Phase::Weigh
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let example = self.example();
        let step = self.trace.step(tick);
        let focal = example.focal;
        vec![
            format!(
                "{} {}/{}",
                READS.get(lang),
                self.taken(tick),
                example.reads.len()
            ),
            format!("{} {}", DEPTH.get(lang), step.coverage[focal]),
            format!("{} {}", EVIDENCE.get(lang), belief_text(step)),
            match step.winner() {
                Some((base, _)) => {
                    format!("{} {base} Q{:.0}", RESULT.get(lang), step.q())
                }
                None => format!("{} —", RESULT.get(lang)),
            },
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let example = self.example();
        let trace = &self.trace;
        if tick == 0 {
            return match lang {
                Lang::Zh => example.question.to_owned(),
                Lang::En => example.question_en.to_owned(),
            };
        }
        let last = trace.timeline_len() - 1;
        if tick == last {
            return closing_line(trace, example, lang);
        }
        let read = trace.step(tick).read.expect("a middle tick has a read");
        let entry = &example.reads[read];
        let step = trace.step(tick);
        let before = trace.step(tick - 1);
        let focal = example.focal;
        let place = site_text(example, focal);
        let now = belief_text(step);
        let id = entry.id;
        match (entry.from <= focal && focal <= entry.to, lang) {
            (false, Lang::Zh) => format!(
                "{id} 只覆盖 {}，没跨到{place}：那一格不动，还是 {now}。",
                span_text(entry)
            ),
            (false, Lang::En) => format!(
                "{id} covers {} only, short of the disputed site: that column does not move, still {now}.",
                span_text(entry)
            ),
            (true, lang) => {
                let call = example
                    .call(read, focal)
                    .expect("a read that covers the site has a call there");
                let changed = before.winner().map(|(base, _)| base)
                    != step.winner().map(|(base, _)| base);
                match (changed, lang) {
                    (true, Lang::Zh) => format!(
                        "{id} 在{place}读到 {}，Q{}——证据翻过来了：{now}。",
                        call.base, call.q
                    ),
                    (true, Lang::En) => format!(
                        "{id} calls {} at the disputed site with Q{} - the evidence turns over: {now}.",
                        call.base, call.q
                    ),
                    (false, Lang::Zh) => {
                        format!("{id} 在{place}读到 {}，Q{}：{now}。", call.base, call.q)
                    }
                    (false, Lang::En) => format!(
                        "{id} calls {} there with Q{}: {now}.",
                        call.base, call.q
                    ),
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
        phred::EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % phred::EXAMPLES.len();
        self.rebuild();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = phred::EXAMPLES.iter().position(|entry| entry.id == id) else {
            return false;
        };
        self.index = index;
        self.rebuild();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.window = ctx.window;
        self.board =
            Board::compute(&Frame::of(self.window, PAGE), self.example().reads.len());
        draw(ctx, self);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// The closing line: what the site is called as, and what counting said.
fn closing_line(trace: &Trace, example: &Example, lang: Lang) -> String {
    let last = trace.timeline_len() - 1;
    let step = trace.step(last);
    let focal = example.focal;
    let place = site_text(example, focal);
    let covered = step.coverage[focal];
    let reference = example.sites[focal].reference;
    let Some((winner, chance)) = step.winner() else {
        return match lang {
            Lang::Zh => format!("{place}没有 read 压过，什么也判不出来。"),
            Lang::En => "No read covers the disputed site, so there is nothing to call."
                .to_owned(),
        };
    };
    let error = 1.0 - chance;
    let q = step.q();
    if covered == 1 {
        return match lang {
            Lang::Zh => format!(
                "{place}只有一条 read 压过：判成 {winner}，错率 {error:.3}、也就是 Q{q:.0}——就是它自己的分，没有第二条来加固。参考是 {reference}。"
            ),
            Lang::En => format!(
                "One read covers the disputed site: it is called {winner} at Q{q:.0} - that read's own score, with nothing behind it. The reference has {reference}."
            ),
        };
    }
    match (step.disagrees(), lang) {
        (true, Lang::Zh) => {
            let vote = step.vote().expect("a disagreement has a vote");
            format!(
                "{place}判成 {winner}：错率 {error:.3}，也就是 Q{q:.0}。数票给的是 {vote}——它只数了条数，没问那几条 read 有多可信。参考是 {reference}。"
            )
        }
        (true, Lang::En) => {
            let vote = step.vote().expect("a disagreement has a vote");
            format!(
                "The site is called {winner} at Q{q:.0} (error {error:.3}). Counting votes says {vote}: it counted reads and never asked how sure they were. The reference has {reference}."
            )
        }
        (false, Lang::Zh) => format!(
            "{place}判成 {winner}，错率 {error:.3}、也就是 Q{q:.0}；数票也是 {winner}，这一次两者一致。"
        ),
        (false, Lang::En) => format!(
            "The site is called {winner} at Q{q:.0} (error {error:.3}) and the vote agrees; this time counting would have worked."
        ),
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Spawns the pileup, the consensus row and the belief panel.
fn draw(ctx: &mut BuildCtx, state: &State) {
    let board = state.board;
    let example = state.example();
    let lang = ctx.lang;
    let sites = example.sites.len();
    let focal = example.focal;

    // Position numbers and the reference row: what the reads are being
    // compared against.
    for site in 0..sites {
        let x = board.column_x(site);
        Run::new(
            &example.sites[site].pos.to_string(),
            Face::Mono,
            board.small,
            theme::TEXT_DIM,
        )
        .draw(
            ctx,
            Vec2::new(x, board.pos_line),
            Anchor::Center,
            ViewMarker::Phred,
        );
        Run::new(
            &example.sites[site].reference.to_string(),
            Face::Mono,
            board.small,
            theme::TEXT_SECONDARY,
        )
        .draw(
            ctx,
            Vec2::new(x, board.ref_line),
            Anchor::Center,
            ViewMarker::Phred,
        );
    }
    Run::new(
        REFERENCE.get(lang),
        Face::Ui,
        board.text * 0.75,
        theme::TEXT_DIM,
    )
    .draw(
        ctx,
        Vec2::new(board.label_x, board.ref_line),
        Anchor::East,
        ViewMarker::Phred,
    );

    // One row per read: its label, a cell per site it covers, and the score
    // printed inside that cell.
    for (read, entry) in example.reads.iter().enumerate() {
        let y = board.read_y(read);
        let line = board.read_line(read);
        Run::new(
            entry.id,
            Face::Mono,
            board.small * 1.1,
            theme::TEXT_SECONDARY,
        )
        .draw(
            ctx,
            Vec2::new(board.label_x, line),
            Anchor::East,
            ViewMarker::Phred,
        );
        for site in entry.from..=entry.to {
            let x = board.column_x(site);
            ctx.commands.spawn((
                Sprite {
                    color: theme::NEUTRAL,
                    custom_size: Some(board.cell),
                    ..default()
                },
                Transform::from_xyz(x, y, 1.0),
                Shape::Cell { read, site },
                ViewMarker::Phred,
            ));
            Run::new("", Face::Mono, board.number, theme::TEXT).draw(
                ctx,
                Vec2::new(x - 24.0, line),
                Anchor::Center,
                (Part::CellBase { read, site }, ViewMarker::Phred),
            );
            Run::new("", Face::Mono, board.small * 0.9, theme::TEXT_DIM).draw(
                ctx,
                Vec2::new(x + 22.0, line),
                Anchor::Center,
                (Part::CellQ { read, site }, ViewMarker::Phred),
            );
            ctx.commands.spawn((
                Sprite {
                    color: Color::NONE,
                    custom_size: Some(Vec2::ZERO),
                    ..default()
                },
                Transform::from_xyz(x, board.gauge_y(read), 2.0),
                Shape::Gauge { read, site },
                ViewMarker::Phred,
            ));
        }
    }

    // A hairline, then the consensus row.
    let left = board.column_x(0) - board.column_gap * 0.45;
    let right = board.column_x(sites - 1) + board.column_gap * 0.45;
    ctx.commands.spawn((
        Sprite {
            color: theme::TEXT_DIM.with_alpha(0.30),
            custom_size: Some(Vec2::new(right - left, 1.5)),
            ..default()
        },
        Transform::from_xyz((left + right) * 0.5, board.consensus_line + 30.0, 0.5),
        ViewMarker::Phred,
    ));
    Run::new(
        CONSENSUS.get(lang),
        Face::Ui,
        board.text * 0.85,
        theme::TEXT_DIM,
    )
    .draw(
        ctx,
        Vec2::new(board.label_x, board.consensus_line),
        Anchor::East,
        ViewMarker::Phred,
    );
    for site in 0..sites {
        let x = board.column_x(site);
        Run::new("?", Face::Mono, board.number * 1.15, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(x, board.consensus_line),
            Anchor::Center,
            (Part::Consensus { site }, ViewMarker::Phred),
        );
        ctx.commands.spawn((
            Sprite {
                color: Color::NONE,
                custom_size: Some(Vec2::new(board.cell.x * 0.55, 3.0)),
                ..default()
            },
            Transform::from_xyz(x, board.consensus_line - 22.0, 1.0),
            Shape::Variant { site },
            ViewMarker::Phred,
        ));
    }
    Run::new(
        CALL_CAPTION.get(lang),
        Face::Ui,
        board.text * 0.8,
        theme::TEXT_DIM,
    )
    .draw(
        ctx,
        Vec2::new(board.label_x, board.caption_line),
        Anchor::West,
        ViewMarker::Phred,
    );

    // The panel: what is believed at the disputed site, and what a vote says.
    Run::new(
        &match lang {
            Lang::Zh => format!(
                "第 {} 位 · 参考 {}",
                example.sites[focal].pos, example.sites[focal].reference
            ),
            Lang::En => format!(
                "site {} · reference {}",
                example.sites[focal].pos, example.sites[focal].reference
            ),
        },
        Face::Ui,
        board.text * 0.9,
        theme::TEXT_DIM,
    )
    .draw(
        ctx,
        Vec2::new(board.panel_left, board.heading_line),
        Anchor::West,
        ViewMarker::Phred,
    );
    Run::new("", Face::Ui, 24.0, theme::TEXT).draw(
        ctx,
        Vec2::new(board.panel_left, board.verdict_line),
        Anchor::West,
        (Part::Verdict, ViewMarker::Phred),
    );
    Run::new("", Face::Ui, board.small * 1.05, theme::TEXT_SECONDARY).draw(
        ctx,
        Vec2::new(board.panel_left, board.quality_line),
        Anchor::West,
        (Part::Quality, ViewMarker::Phred),
    );

    // Four bars, one per base, with their tracks behind them.
    for (base, label) in BASES.iter().enumerate() {
        let y = board.bars[base];
        let line = board.bar_line(base);
        Run::new(
            &label.to_string(),
            Face::Mono,
            board.number * 1.05,
            base_color(*label),
        )
        .draw(
            ctx,
            Vec2::new(board.bar_label_x, line),
            Anchor::East,
            ViewMarker::Phred,
        );
        ctx.commands.spawn((
            Sprite::from_color(
                theme::mix(theme::BG, theme::TEXT_DIM, 0.16),
                Vec2::new(board.bar_width, board.bar_height),
            ),
            Transform::from_xyz(board.panel_left + board.bar_width * 0.5, y, 0.2),
            ViewMarker::Phred,
        ));
        ctx.commands.spawn((
            Sprite::from_color(
                theme::mix(theme::BG, base_color(*label), 0.85),
                Vec2::ZERO,
            ),
            Transform::from_xyz(board.panel_left, y, 0.3),
            Shape::Bar { base },
            ViewMarker::Phred,
        ));
        Run::new("", Face::Mono, board.number * 0.9, theme::TEXT_SECONDARY).draw(
            ctx,
            Vec2::new(board.panel_left + board.bar_width + 12.0, line),
            Anchor::West,
            (Part::BarValue { base }, ViewMarker::Phred),
        );
    }
    Run::new(
        BAR_CAPTION.get(lang),
        Face::Ui,
        board.text * 0.8,
        theme::TEXT_DIM,
    )
    .draw(
        ctx,
        Vec2::new(board.panel_left, board.bar_caption_line),
        Anchor::West,
        ViewMarker::Phred,
    );

    Run::new("", Face::Ui, board.text * 0.95, theme::TEXT_SECONDARY).draw(
        ctx,
        Vec2::new(board.panel_left, board.vote_line),
        Anchor::West,
        (Part::Votes, ViewMarker::Phred),
    );
    Run::new("", Face::Ui, board.text * 0.95, theme::WARM).draw(
        ctx,
        Vec2::new(board.panel_left, board.note_line),
        Anchor::West,
        (Part::Note, ViewMarker::Phred),
    );
}

/// Repaints the cells, the consensus row and the belief panel for this tick.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<Loc>,
    mut shapes: Query<(&Shape, &mut Sprite, &mut Transform)>,
    mut parts: Query<
        (&Part, &mut Text2d, &mut TextColor, &mut Transform),
        Without<Shape>,
    >,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let board = state.board;
    let tick = playback.tick();
    let trace = &state.trace;
    let example = state.example();
    let lang = loc.lang;
    let step = trace.step(tick);

    for (shape, mut sprite, mut transform) in &mut shapes {
        match *shape {
            Shape::Cell { read, site } => {
                let call = example
                    .call(read, site)
                    .expect("a cell exists only where its read reaches");
                let color = base_color(call.base);
                sprite.color = if folded(tick, read) {
                    theme::mix(theme::BG, color, 0.30)
                } else {
                    theme::mix(theme::BG, color, 0.10)
                };
            }
            Shape::Gauge { read, site } => {
                let call = example
                    .call(read, site)
                    .expect("a gauge exists only where its read reaches");
                let share = (f32::from(call.q) / 40.0).clamp(0.08, 1.0);
                sprite.custom_size = Some(Vec2::new(board.cell.x * 0.82 * share, 2.5));
                sprite.color = if folded(tick, read) {
                    base_color(call.base)
                } else {
                    base_color(call.base).with_alpha(0.30)
                };
                transform.translation.x = board.column_x(site);
            }
            Shape::Bar { base } => {
                let chance = step.posterior[base];
                let width = (board.bar_width as f64 * chance) as f32;
                sprite.custom_size = Some(Vec2::new(width.max(0.0), board.bar_height));
                transform.translation.x = board.panel_left + width * 0.5;
            }
            Shape::Variant { site } => {
                let differs = match step.picks[site] {
                    Some(pick) => pick != example.sites[site].reference,
                    None => false,
                };
                sprite.color = if differs { theme::WARM } else { Color::NONE };
            }
        }
    }

    for (part, mut text, mut color, mut transform) in &mut parts {
        match *part {
            Part::CellBase { read, site } => {
                let call = example
                    .call(read, site)
                    .expect("a cell exists only where its read reaches");
                let wanted = call.base.to_string();
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = if folded(tick, read) {
                    theme::mix(base_color(call.base), theme::TEXT, 0.35)
                } else {
                    base_color(call.base).with_alpha(0.45)
                };
                // A cell starts as an empty run, and an empty run is zero wide:
                // a centred one has to be put back on its column once it holds
                // a letter.
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(board.column_x(site) - 24.0, board.read_line(read)),
                    Anchor::Center,
                    board.number,
                );
            }
            Part::CellQ { read, site } => {
                let call = example
                    .call(read, site)
                    .expect("a cell exists only where its read reaches");
                let wanted = f32::from(call.q).round().to_string();
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = if folded(tick, read) {
                    theme::TEXT_SECONDARY
                } else {
                    theme::TEXT_DIM.with_alpha(0.35)
                };
                // `9` and `30` are not the same width either.
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(board.column_x(site) + 22.0, board.read_line(read)),
                    Anchor::Center,
                    board.small * 0.9,
                );
            }
            Part::Consensus { site } => {
                let wanted = match step.picks[site] {
                    Some(pick) => pick.to_string(),
                    None => "?".to_owned(),
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = match step.picks[site] {
                    Some(pick) => base_color(pick),
                    None => theme::TEXT_DIM,
                };
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(board.column_x(site), board.consensus_line),
                    Anchor::Center,
                    board.number * 1.15,
                );
            }
            Part::BarValue { base } => {
                let wanted = format!("{:.2}", step.posterior[base]);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Verdict => {
                let wanted = match step.winner() {
                    Some((base, _)) => format!("{} {base}", CALLED.get(lang)),
                    None => format!("{} —", CALLED.get(lang)),
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Quality => {
                let wanted = match step.winner() {
                    Some((_, chance)) => {
                        let error = (1.0 - chance).max(0.0);
                        match lang {
                            Lang::Zh => format!("错率 {error:.3} · Q{:.0}", step.q()),
                            Lang::En => format!("error {error:.3} · Q{:.0}", step.q()),
                        }
                    }
                    None => String::new(),
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Votes => {
                let total: u32 = step.votes.iter().sum();
                let mut counts = Vec::new();
                for (base, count) in BASES.iter().zip(step.votes) {
                    if count > 0 {
                        counts.push(format!("{base} {count}"));
                    }
                }
                let answer = match step.vote() {
                    Some(base) => base.to_string(),
                    None => TIE.get(lang).to_owned(),
                };
                let wanted = if total == 0 {
                    format!("{} —", VOTE.get(lang))
                } else {
                    format!("{} {} → {answer}", VOTE.get(lang), counts.join(" · "))
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = if step.disagrees() {
                    theme::MISS
                } else {
                    theme::TEXT_SECONDARY
                };
            }
            Part::Note => {
                let wanted = match (step.vote(), step.winner(), step.disagrees()) {
                    (Some(vote), Some((winner, _)), true) => match lang {
                        Lang::Zh => {
                            format!("票多的是 {vote}，证据判的是 {winner}")
                        }
                        Lang::En => {
                            format!("the vote says {vote}, the evidence says {winner}")
                        }
                    },
                    (Some(_), Some(_), false) => match lang {
                        Lang::Zh => "这一次票数和证据一致".to_owned(),
                        Lang::En => "here the vote and the evidence agree".to_owned(),
                    },
                    _ => String::new(),
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = if step.disagrees() {
                    theme::WARM
                } else {
                    theme::TEXT_DIM
                };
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
            scene: Some("phred".to_owned()),
            ..Default::default()
        })
    }

    fn frame() -> Frame {
        Frame::of(Vec2::new(1600.0, 900.0), PAGE)
    }

    fn board(example: &Example) -> Board {
        Board::compute(&frame(), example.reads.len())
    }

    #[test]
    fn the_last_read_row_clears_the_rule_above_the_consensus() {
        // The first cut put the last row's middle on the consensus row's own
        // line: the chips and the letters printed on top of each other, which
        // is only visible in a screenshot. The rule under the grid sits 30 px
        // above the consensus baseline, so half a chip has to fit between them.
        for example in phred::EXAMPLES {
            let board = board(example);
            let last = board.read_y(example.reads.len() - 1);
            assert!(
                last - board.cell.y * 0.5 > board.consensus_line + 30.0,
                "{}: chip bottom {} vs rule {}",
                example.id,
                last - board.cell.y * 0.5,
                board.consensus_line + 30.0
            );
            // And the caption stays inside the canvas under it.
            assert!(board.caption_line > frame().main.min.y);
        }
    }

    #[test]
    fn a_short_example_keeps_its_rows_a_stack() {
        // Three reads must not be thrown to the four corners: the row gap is
        // capped, and what is left over stays empty at the bottom.
        let single = phred::EXAMPLES[1];
        let short = board(single);
        assert!(single.reads.len() < 5);
        assert!(short.read_gap <= 130.0, "{}", short.read_gap);
        assert!(short.consensus_line > frame().main.min.y + 110.0);
        // The six-read example does reach the bottom of the canvas.
        let long = board(phred::EXAMPLES[0]);
        assert!(long.read_gap < short.read_gap);
        assert!(long.consensus_line <= frame().main.min.y + 110.0);
    }

    #[test]
    fn the_bars_and_their_values_stay_inside_their_column() {
        let frame = frame();
        let board = board(phred::EXAMPLES[0]);
        let column = frame.rail.expect("the belief panel has its own column");
        assert!(board.panel_left > board.label_x);
        // `0.00` is the widest reading, printed just past the track.
        let values_end = board.panel_left
            + board.bar_width
            + 12.0
            + textgfx::width("0.00", Face::Mono, 15.3);
        assert!(values_end <= column.max.x, "{values_end}");
        // The pileup's last chip ends before the panel's letters begin.
        let sites = phred::EXAMPLES[0].sites.len();
        let last_chip = board.column_x(sites - 1) + board.cell.x * 0.5;
        assert!(last_chip < board.bar_label_x, "{last_chip}");
        assert!(last_chip <= frame.main.max.x, "{last_chip}");
    }

    #[test]
    fn the_screen_opens_with_the_reads_and_no_call() {
        let demo = demo();
        assert_eq!(demo.stats(0, Lang::Zh)[0], "read 0/6");
        assert_eq!(demo.stats(0, Lang::Zh)[1], "深度 0");
        assert_eq!(demo.stats(0, Lang::Zh)[2], "证据 —");
        assert_eq!(demo.stats(0, Lang::Zh)[3], "结论 —");
        assert!(demo.narration(0, Lang::Zh).contains('？'));
        assert_eq!(demo.knobs(Lang::Zh).len(), 0, "no knobs on this screen");
    }

    #[test]
    fn a_read_that_misses_the_site_leaves_it_alone() {
        let demo = demo();
        let line = demo.narration(1, Lang::Zh);
        assert!(line.contains("R1"), "{line}");
        assert!(line.contains("没跨到"), "{line}");
        assert_eq!(demo.stats(1, Lang::Zh)[1], "深度 0");
    }

    #[test]
    fn the_weak_reads_are_named_with_their_scores() {
        let demo = demo();
        let line = demo.narration(2, Lang::Zh);
        assert!(line.contains("R2"), "{line}");
        assert!(line.contains("A，Q10"), "{line}");
        assert_eq!(demo.stats(2, Lang::Zh)[1], "深度 1");
        assert_eq!(demo.stats(2, Lang::Zh)[3], "结论 A Q10");
    }

    #[test]
    fn the_strong_read_turns_the_site_over() {
        let demo = demo();
        let line = demo.narration(4, Lang::Zh);
        assert!(line.contains("R4"), "{line}");
        assert!(line.contains("G，Q30"), "{line}");
        assert!(line.contains("翻"), "{line}");
        assert_eq!(demo.stats(4, Lang::Zh)[2], "证据 G 0.80");
        assert_eq!(demo.stats(4, Lang::Zh)[3], "结论 G Q7");
    }

    #[test]
    fn the_closing_line_names_the_vote_that_lost() {
        let demo = demo();
        let end = demo.timeline_len() - 1;
        let line = demo.narration(end, Lang::Zh);
        assert!(line.contains("判成 G"), "{line}");
        assert!(line.contains("Q7"), "{line}");
        assert!(line.contains("数票给的是 A"), "{line}");
        let english = demo.narration(end, Lang::En);
        assert!(english.contains("Counting votes says A"), "{english}");
    }

    #[test]
    fn one_read_deep_answers_with_that_reads_score() {
        let demo = Demo::new(&Options {
            scene: Some("phred".to_owned()),
            example: Some("phred-single".to_owned()),
            ..Default::default()
        });
        let end = demo.timeline_len() - 1;
        let line = demo.narration(end, Lang::Zh);
        assert!(line.contains("只有一条 read"), "{line}");
        assert!(line.contains("Q30"), "{line}");
        assert_eq!(demo.stats(end, Lang::Zh)[1], "深度 1");
    }

    #[test]
    fn every_tick_has_something_to_say() {
        for entry in phred::EXAMPLES {
            let demo = Demo::new(&Options {
                scene: Some("phred".to_owned()),
                example: Some(entry.id.to_owned()),
                ..Default::default()
            });
            for tick in 0..demo.timeline_len() {
                assert!(
                    !demo.narration(tick, Lang::Zh).is_empty(),
                    "{} tick {tick}",
                    entry.id
                );
                assert!(
                    !demo.narration(tick, Lang::En).is_empty(),
                    "{} tick {tick}",
                    entry.id
                );
            }
        }
    }
}
