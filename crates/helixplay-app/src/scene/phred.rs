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
use bevy::sprite::Anchor;
use helixplay_core::phred::{self, BASES, Example, Step, Trace};

use crate::cli::Options;
use crate::loc::{Lang, Loc, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Category, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::theme;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Phred,
    name: Phrase::new("碱基质量", "Base quality"),
    subtitle: Phrase::new("字母后面还有一个分", "Every base carries a score"),
    tagline: Phrase::new("一条 Q30 顶得住两条 Q10", "One Q30 outweighs two Q10s"),
    sheet: crate::layout::Sheet::Board,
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
    "条长是这一列判给该碱基的概率，四条加起来是一",
    "a bar is the share of belief that base holds; the four add up to one",
);
const CALL_CAPTION: Phrase = Phrase::new(
    "格子下沿那条短横越长，这条 read 越确定；共识行与参考不同的那一格是候选变异",
    "a longer underline is a surer read; a consensus letter that differs from the reference is a variant candidate",
);

const HANDOUT_1: Phrase = Phrase::new(
    "测序仪不只给字母，还给每个字母一个分：Q30 是千分之一的错率，Q10 是十分之一。前面每一屏都把字母当成事实，这一屏先把「有多确定」摆出来。",
    "A sequencer prints a score beside every base: Q30 means one error in a thousand, Q10 one in ten. Every screen before this one took the letters as facts; this one starts with how sure they are.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "最省事的错办法是数票：两条说 A、一条说 G，就选 A。可错率是相乘的——说中的留下 1 减错率，说错的三个平分，几条乘下来，票多的不一定赢。",
    "The obvious shortcut is a vote: two reads say A, one says G, so take A. But error rates multiply - the called base keeps 1 minus the error and the other three split it - so the side with fewer votes can still win.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "还是那张堆叠：read 一行、位点一列。`phase` 那一屏只读字母，这一屏还读字母后面的数。两条 Q10 对一条 Q30，猜猜这一格判成谁、又有多可信？",
    "Same stack as the phasing screen: reads in rows, sites in columns. That one reads the letters alone; this one reads the number behind them. Two Q10 calls against one Q30 - which base wins, and how sure is it?",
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
    /// Height of the position numbers.
    pub pos_y: f32,
    /// Height of the reference row.
    pub ref_y: f32,
    /// Centre of the first read row.
    pub read_top: f32,
    /// Distance between read rows.
    pub read_gap: f32,
    /// Height of the consensus row.
    pub consensus_y: f32,
    /// Left edge of the belief bars.
    pub panel_left: f32,
    /// Right edge of the base labels, left of the bars.
    pub bar_label_x: f32,
    /// Width of a bar at probability one.
    pub bar_width: f32,
    /// Centre height of the four bars.
    pub bars: [f32; 4],
    /// Height of a bar.
    pub bar_height: f32,
    /// Centre of the panel heading.
    pub heading_y: f32,
    /// Centre of the verdict.
    pub verdict_y: f32,
    /// Centre of the error rate under the verdict.
    pub quality_y: f32,
    /// Centre of the vote line.
    pub vote_y: f32,
    /// Centre of the comparison line.
    pub note_y: f32,
    /// Font size for residues and bars.
    pub number: f32,
    /// Font size for labels and captions.
    pub text: f32,
    /// Font size for positions and scores.
    pub small: f32,
}

impl Board {
    /// Fits the pileup and the panel into the window, clear of the stats panel.
    pub fn compute(_window: Vec2) -> Self {
        Self {
            label_x: -694.0,
            column_left: -640.0,
            column_gap: 100.0,
            cell: Vec2::new(92.0, 36.0),
            pos_y: 280.0,
            ref_y: 250.0,
            read_top: 220.0,
            read_gap: 58.0,
            consensus_y: -126.0,
            panel_left: -140.0,
            bar_label_x: -156.0,
            bar_width: 400.0,
            bars: [192.0, 146.0, 100.0, 54.0],
            bar_height: 24.0,
            heading_y: 280.0,
            verdict_y: 252.0,
            quality_y: 226.0,
            vote_y: 8.0,
            note_y: -26.0,
            number: 17.0,
            text: 15.0,
            small: 12.0,
        }
    }

    /// Centre of one site column.
    pub fn column_x(&self, site: usize) -> f32 {
        self.column_left + site as f32 * self.column_gap
    }

    /// Centre of one read row.
    pub fn read_y(&self, read: usize) -> f32 {
        self.read_top - read as f32 * self.read_gap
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
        let board = Board::compute(window);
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
        self.board = Board::compute(self.window);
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
        self.board = Board::compute(self.window);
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
    let font = ctx.font;
    let mono = ctx.mono;
    let commands = &mut *ctx.commands;
    let example = state.example();
    let lang = ctx.lang;
    let sites = example.sites.len();
    let focal = example.focal;

    // Position numbers and the reference row: what the reads are being
    // compared against.
    for site in 0..sites {
        let x = board.column_x(site);
        commands.spawn((
            Text2d::new(example.sites[site].pos.to_string()),
            TextFont {
                font: mono.clone().into(),
                font_size: board.small.into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Anchor::CENTER,
            Transform::from_xyz(x, board.pos_y, 1.0),
            ViewMarker::Phred,
        ));
        commands.spawn((
            Text2d::new(example.sites[site].reference.to_string()),
            TextFont {
                font: mono.clone().into(),
                font_size: board.small.into(),
                ..default()
            },
            TextColor(theme::TEXT_SECONDARY),
            Anchor::CENTER,
            Transform::from_xyz(x, board.ref_y, 1.0),
            ViewMarker::Phred,
        ));
    }
    commands.spawn((
        Text2d::new(REFERENCE.get(lang)),
        TextFont {
            font: font.clone().into(),
            font_size: (board.text * 0.75).into(),
            ..default()
        },
        TextColor(theme::TEXT_DIM),
        Anchor::CENTER_RIGHT,
        Transform::from_xyz(board.label_x, board.ref_y, 1.0),
        ViewMarker::Phred,
    ));

    // One row per read: its label, a cell per site it covers, and the score
    // printed inside that cell.
    for (read, entry) in example.reads.iter().enumerate() {
        let y = board.read_y(read);
        commands.spawn((
            Text2d::new(entry.id),
            TextFont {
                font: mono.clone().into(),
                font_size: (board.small * 1.1).into(),
                ..default()
            },
            TextColor(theme::TEXT_SECONDARY),
            Anchor::CENTER_RIGHT,
            Transform::from_xyz(board.label_x, y, 1.0),
            ViewMarker::Phred,
        ));
        for site in entry.from..=entry.to {
            let x = board.column_x(site);
            commands.spawn((
                Sprite {
                    color: theme::NEUTRAL,
                    custom_size: Some(board.cell),
                    ..default()
                },
                Transform::from_xyz(x, y, 1.0),
                Shape::Cell { read, site },
                ViewMarker::Phred,
            ));
            commands.spawn((
                Text2d::new(String::new()),
                TextFont {
                    font: mono.clone().into(),
                    font_size: board.number.into(),
                    ..default()
                },
                TextColor(theme::TEXT),
                Anchor::CENTER,
                Transform::from_xyz(x - 18.0, y, 2.0),
                Part::CellBase { read, site },
                ViewMarker::Phred,
            ));
            commands.spawn((
                Text2d::new(String::new()),
                TextFont {
                    font: mono.clone().into(),
                    font_size: (board.small * 0.9).into(),
                    ..default()
                },
                TextColor(theme::TEXT_DIM),
                Anchor::CENTER,
                Transform::from_xyz(x + 24.0, y, 2.0),
                Part::CellQ { read, site },
                ViewMarker::Phred,
            ));
            commands.spawn((
                Sprite {
                    color: Color::NONE,
                    custom_size: Some(Vec2::ZERO),
                    ..default()
                },
                Transform::from_xyz(x, y - 15.0, 2.0),
                Shape::Gauge { read, site },
                ViewMarker::Phred,
            ));
        }
    }

    // A hairline, then the consensus row.
    let left = board.column_x(0) - board.column_gap * 0.45;
    let right = board.column_x(sites - 1) + board.column_gap * 0.45;
    commands.spawn((
        Sprite {
            color: theme::TEXT_DIM.with_alpha(0.30),
            custom_size: Some(Vec2::new(right - left, 1.5)),
            ..default()
        },
        Transform::from_xyz((left + right) * 0.5, board.consensus_y + 28.0, 0.5),
        ViewMarker::Phred,
    ));
    commands.spawn((
        Text2d::new(CONSENSUS.get(lang)),
        TextFont {
            font: font.clone().into(),
            font_size: (board.text * 0.85).into(),
            ..default()
        },
        TextColor(theme::TEXT_DIM),
        Anchor::CENTER_RIGHT,
        Transform::from_xyz(board.label_x, board.consensus_y, 1.0),
        ViewMarker::Phred,
    ));
    for site in 0..sites {
        let x = board.column_x(site);
        commands.spawn((
            Text2d::new("?"),
            TextFont {
                font: mono.clone().into(),
                font_size: (board.number * 1.15).into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Anchor::CENTER,
            Transform::from_xyz(x, board.consensus_y, 1.0),
            Part::Consensus { site },
            ViewMarker::Phred,
        ));
        commands.spawn((
            Sprite {
                color: Color::NONE,
                custom_size: Some(Vec2::new(58.0, 3.0)),
                ..default()
            },
            Transform::from_xyz(x, board.consensus_y - 22.0, 1.0),
            Shape::Variant { site },
            ViewMarker::Phred,
        ));
    }
    commands.spawn((
        Text2d::new(CALL_CAPTION.get(lang)),
        TextFont {
            font: font.clone().into(),
            font_size: (board.text * 0.8).into(),
            ..default()
        },
        TextColor(theme::TEXT_DIM),
        Anchor::CENTER_LEFT,
        Transform::from_xyz(board.label_x, board.consensus_y - 62.0, 1.0),
        ViewMarker::Phred,
    ));

    // The panel: what is believed at the disputed site, and what a vote says.
    commands.spawn((
        Text2d::new(match lang {
            Lang::Zh => format!(
                "第 {} 位 · 参考 {}",
                example.sites[focal].pos, example.sites[focal].reference
            ),
            Lang::En => format!(
                "site {} · reference {}",
                example.sites[focal].pos, example.sites[focal].reference
            ),
        }),
        TextFont {
            font: font.clone().into(),
            font_size: (board.text * 0.9).into(),
            ..default()
        },
        TextColor(theme::TEXT_DIM),
        Anchor::CENTER_LEFT,
        Transform::from_xyz(board.panel_left, board.heading_y, 1.0),
        ViewMarker::Phred,
    ));
    commands.spawn((
        Text2d::new(String::new()),
        TextFont {
            font: font.clone().into(),
            font_size: 24.0.into(),
            ..default()
        },
        TextColor(theme::TEXT),
        Anchor::CENTER_LEFT,
        Transform::from_xyz(board.panel_left, board.verdict_y, 1.0),
        Part::Verdict,
        ViewMarker::Phred,
    ));
    commands.spawn((
        Text2d::new(String::new()),
        TextFont {
            font: font.clone().into(),
            font_size: (board.small * 1.05).into(),
            ..default()
        },
        TextColor(theme::TEXT_SECONDARY),
        Anchor::CENTER_LEFT,
        Transform::from_xyz(board.panel_left, board.quality_y, 1.0),
        Part::Quality,
        ViewMarker::Phred,
    ));

    // Four bars, one per base, with their tracks behind them.
    for (base, label) in BASES.iter().enumerate() {
        let y = board.bars[base];
        commands.spawn((
            Text2d::new(label.to_string()),
            TextFont {
                font: mono.clone().into(),
                font_size: (board.number * 1.05).into(),
                ..default()
            },
            TextColor(base_color(*label)),
            Anchor::CENTER_RIGHT,
            Transform::from_xyz(board.bar_label_x, y, 1.0),
            ViewMarker::Phred,
        ));
        commands.spawn((
            Sprite::from_color(
                theme::mix(theme::BG, theme::TEXT_DIM, 0.16),
                Vec2::new(board.bar_width, board.bar_height),
            ),
            Transform::from_xyz(board.panel_left + board.bar_width * 0.5, y, 0.2),
            ViewMarker::Phred,
        ));
        commands.spawn((
            Sprite::from_color(
                theme::mix(theme::BG, base_color(*label), 0.85),
                Vec2::ZERO,
            ),
            Transform::from_xyz(board.panel_left, y, 0.3),
            Shape::Bar { base },
            ViewMarker::Phred,
        ));
        commands.spawn((
            Text2d::new(String::new()),
            TextFont {
                font: mono.clone().into(),
                font_size: (board.number * 0.9).into(),
                ..default()
            },
            TextColor(theme::TEXT_SECONDARY),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(board.panel_left + board.bar_width + 12.0, y, 1.0),
            Part::BarValue { base },
            ViewMarker::Phred,
        ));
    }
    commands.spawn((
        Text2d::new(BAR_CAPTION.get(lang)),
        TextFont {
            font: font.clone().into(),
            font_size: (board.text * 0.8).into(),
            ..default()
        },
        TextColor(theme::TEXT_DIM),
        Anchor::CENTER_LEFT,
        Transform::from_xyz(board.panel_left, board.note_y - 40.0, 1.0),
        ViewMarker::Phred,
    ));

    commands.spawn((
        Text2d::new(String::new()),
        TextFont {
            font: font.clone().into(),
            font_size: (board.text * 0.95).into(),
            ..default()
        },
        TextColor(theme::TEXT_SECONDARY),
        Anchor::CENTER_LEFT,
        Transform::from_xyz(board.panel_left, board.vote_y, 1.0),
        Part::Votes,
        ViewMarker::Phred,
    ));
    commands.spawn((
        Text2d::new(String::new()),
        TextFont {
            font: font.clone().into(),
            font_size: (board.text * 0.95).into(),
            ..default()
        },
        TextColor(theme::WARM),
        Anchor::CENTER_LEFT,
        Transform::from_xyz(board.panel_left, board.note_y, 1.0),
        Part::Note,
        ViewMarker::Phred,
    ));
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
                sprite.custom_size = Some(Vec2::new(78.0 * share, 2.5));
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

    for (part, mut text, mut color, _transform) in &mut parts {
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
