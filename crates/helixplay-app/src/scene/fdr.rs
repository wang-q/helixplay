//! Multiple testing: twenty p-values, three rules, one list to hand in.
//!
//! The value screen asks whether one score survives the library it was found
//! in. This one asks the question a whole study has to answer: twenty genes,
//! one test each, and every p-value under five percent. Reporting all of them
//! reports whatever chance offered; dividing five percent by twenty reports
//! almost nothing. Benjamini and Hochberg drew a line that rises with the
//! rank, so a longer list is allowed to be a dirtier one: the top `k` rows are
//! kept up to the last rank that sits under `k * alpha / m`. At rank one that
//! line is the flat Bonferroni cutoff, at rank `m` it is alpha itself, and the
//! two flat rules the reader already knows are its two ends.
//!
//! Twenty rows, one dot each on a log axis, two dotted verticals and one rising
//! line. Only the report fills in the truth column: printing it earlier would
//! answer the question before the reader has asked it.

use std::any::Any;

use bevy::prelude::*;
use helixplay_core::fdr::{self, ALPHA, Example, Rule, Stage};
use helixsvg::Anchor;

use crate::cli::Options;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Loc, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Category, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// The list, its axis and the answer column are one picture, so one template.
const PAGE: Template = Template::FigureCaption;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Fdr,
    name: Phrase::new("多重检验", "Multiple testing"),
    subtitle: Phrase::new("一张报告单上有几个是假的", "how much of a list is wrong"),
    tagline: Phrase::new(
        "0.05 管的是每一次检验，不是这张单子",
        "five percent is a promise per test, not per list",
    ),
    template: PAGE,
    category: Category::Probability,
    aliases: &[
        "fdr",
        "bh",
        "benjamini",
        "false-discovery",
        "multiplicity",
        "pvalue",
        "p-values",
    ],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// Left edge of the log axis, as a power of ten.
const LOG_MIN: f64 = -4.0;
/// Right edge of the log axis, as a power of ten.
const LOG_MAX: f64 = 0.0;

/// Column headings over the rows.
const RANK_HEAD: Phrase = Phrase::new("名次", "rank");
const TEST_HEAD: Phrase = Phrase::new("检验", "test");
const P_HEAD: Phrase = Phrase::new("p", "p");
const TRUTH_HEAD: Phrase = Phrase::new("真假", "truth");

/// Statistics panel labels.
const BATCH: Phrase = Phrase::new("检验", "tests");
const RATE: Phrase = Phrase::new("每次", "per test");
const FLAT: Phrase = Phrase::new("平线", "flat");
const KEPT: Phrase = Phrase::new("收下", "kept");

const HANDOUT_1: Phrase = Phrase::new(
    "上一节问的是一个分数可不可信。一项研究要同时检验两万个基因：即使它们全都真的无差异，各按 0.05 判断也会报出一千个「显著」。0.05 管的是每一次检验，管不了整张报告单。",
    "The last section asked whether one score is trustworthy. A study tests twenty thousand genes: even if none of them differ, judging each at 0.05 reports a thousand. 0.05 governs each test, not the whole report.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "两种现成做法都不理想：按 0.05 直接截取，二十个里混入两个假阳性；按 Bonferroni 除以检验数，只保留 2 个，漏掉 6 个真阳性。前者过松，后者过严。",
    "Both ready-made answers fall short: cutting at 0.05 keeps two false positives among twenty, while dividing by the test count keeps 2 and loses 6 true ones. One is too loose, the other too strict.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "BH 换一个问法：不看每一次，而看收下的这一批里假的至多占几成。把 p 从小到大排，第 k 名跟 k*0.05/20 比，取最后一个越线的名次截断——按此收下，假的比例平均不超过 5%。",
    "BH asks a different question: not about each test, but about the share of false ones among those accepted. Sort the p values; compare the k-th with k*0.05/20; cut after the last rank above the line. What is kept then holds false findings at 5% on average.",
);

/// Geometry of the twenty rows and the axis.
#[derive(Clone, Copy)]
pub struct Board {
    /// Left edge of the rank column.
    pub rank_x: f32,
    /// Left edge of the test id.
    pub id_x: f32,
    /// Right edge shared by the p-value column.
    pub p_x: f32,
    /// Centre of the truth column, on the frame's right edge.
    pub truth_x: f32,
    /// Where `p = 1e-4` sits.
    pub plot_left: f32,
    /// Where `p = 1` sits.
    pub plot_right: f32,
    /// Baseline of the screen's own heading.
    pub title_line: f32,
    /// Baseline of the column headings and the log ruler.
    pub head_line: f32,
    /// Baseline of the two cutoffs named on the axis, above the ruler.
    pub cutoff_line: f32,
    /// Centre of the first row.
    pub top_y: f32,
    /// Distance between rows.
    pub row_gap: f32,
    /// Baseline of the arithmetic line.
    pub strip_line: f32,
    /// Baseline of the line under it.
    pub note_line: f32,
    /// Baseline of the closing line.
    pub closing_line: f32,
    /// Font size for ids, p-values and the truth column.
    pub text: f32,
    /// Font size for the rank and the ruler.
    pub small: f32,
}

impl Board {
    /// Places the list and its axis on the stage, the three lines on the
    /// frame's footer.
    ///
    /// One template, not two: the dots and the truth column are two more columns
    /// of the same twenty rows, read left to right, so the axis takes every
    /// pixel between the p column and the answer. Twenty rows is what decides
    /// the pitch — the list is given the stage's whole height and the rows are
    /// spread over it.
    pub fn compute(frame: &Frame, count: usize) -> Self {
        let stage = frame.main;
        let title_line = frame.head;
        let head_line = title_line - 28.0;
        let top_y = head_line - 24.0;
        // The last row stops a clear line above the arithmetic: at 12 px of
        // type on a 15 px pitch, anything closer reads as one more row.
        let bottom = frame.foot.strip + 32.0;
        let row_gap = if count > 1 {
            ((top_y - bottom) / (count - 1) as f32).clamp(12.0, 21.0)
        } else {
            0.0
        };
        let truth_x = frame.safe.max.x - 26.0;
        let plot_left = stage.min.x + 156.0;
        Self {
            rank_x: stage.min.x,
            id_x: stage.min.x + 54.0,
            p_x: plot_left - 16.0,
            truth_x,
            plot_left,
            plot_right: truth_x - 96.0,
            title_line,
            head_line,
            cutoff_line: head_line + 16.0,
            top_y,
            row_gap,
            strip_line: frame.foot.strip,
            note_line: frame.foot.note,
            closing_line: frame.foot.closing,
            text: 12.0,
            small: 11.0,
        }
    }

    /// Centre of a row, counting ranks from one.
    pub fn row_y(&self, rank: usize) -> f32 {
        self.top_y - (rank - 1) as f32 * self.row_gap
    }

    /// Baseline of a row, shared by its rank, id, p and truth cell.
    pub fn row_line(&self, rank: usize) -> f32 {
        textgfx::baseline_of_middle(self.row_y(rank), Face::Mono, self.text)
    }

    /// Where a p-value sits on the log axis.
    pub fn x_of(&self, p: f64) -> f32 {
        let log = p.clamp(10f64.powi(LOG_MIN as i32), 1.0).log10();
        let t = ((log - LOG_MIN) / (LOG_MAX - LOG_MIN)) as f32;
        self.plot_left + t * (self.plot_right - self.plot_left)
    }
}

/// Which example is on screen and what the walk has made of it.
pub struct State {
    index: usize,
    trace: fdr::Trace,
    board: Board,
    window: Vec2,
    revision: u64,
}

impl State {
    /// Opens on the batch with eight real changes and nothing sorted yet.
    pub fn new(_options: &Options) -> Self {
        let index = 0;
        let trace = fdr::trace(fdr::EXAMPLES[index]);
        let window = Vec2::new(1600.0, 900.0);
        let board = Board::compute(&Frame::of(window, PAGE), trace.count());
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
        fdr::EXAMPLES[self.index]
    }

    /// Rebuilds the run after the example changed.
    fn rebuild(&mut self) {
        self.trace = fdr::trace(self.example());
        self.board = Board::compute(&Frame::of(self.window, PAGE), self.trace.count());
        self.revision += 1;
    }
}

/// Which test a row holds at this tick.
///
/// Before the sort the rows are the measurement sheet, in the order the tests
/// came back; after it, row one is the smallest p. The ids changing places is
/// the sort, so a reader sees that ordering the rows did not change a number.
fn test_at(trace: &fdr::Trace, stage: Stage, rank: usize) -> &fdr::Test {
    match stage {
        Stage::Ask => &trace.example.tests[rank - 1],
        _ => trace.test_at(rank),
    }
}

/// Where a row's dot sits at this tick.
fn dot_x(board: &Board, trace: &fdr::Trace, stage: Stage, rank: usize) -> f32 {
    board.x_of(test_at(trace, stage, rank).p)
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Fdr
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn speed(&self) -> f32 {
        2.0
    }

    fn phase(&self, tick: usize) -> Phase {
        match self.trace.stage(tick) {
            Stage::Ask | Stage::Sort => Phase::Order,
            Stage::Walk | Stage::Report => Phase::Test,
        }
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let step = self.trace.step(tick);
        vec![
            format!("{} {}", BATCH.get(lang), self.trace.count()),
            format!("{} {}", RATE.get(lang), fdr::show_p(ALPHA)),
            format!(
                "{} {}",
                FLAT.get(lang),
                fdr::show_p(self.trace.bonferroni())
            ),
            format!("{} {}/{}", KEPT.get(lang), step.best, self.trace.count()),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let trace = &self.trace;
        let step = trace.step(tick);
        let stage = trace.stage(tick);
        let example = self.example();
        match stage {
            Stage::Ask => match lang {
                Lang::Zh => example.question.to_owned(),
                Lang::En => example.question_en.to_owned(),
            },
            Stage::Sort => {
                let first = trace.test_at(1);
                let last = trace.test_at(trace.count());
                match lang {
                    Lang::Zh => format!(
                        "排序不改 p，只改名次：第 1 名 {} 的 p 是 {}，末名 {} 是 {}。",
                        first.id,
                        fdr::show_p(first.p),
                        last.id,
                        fdr::show_p(last.p)
                    ),
                    Lang::En => format!(
                        "sorting changes no p, only the rank: {} leads with {}, {} ends at {}.",
                        first.id,
                        fdr::show_p(first.p),
                        last.id,
                        fdr::show_p(last.p)
                    ),
                }
            }
            Stage::Walk => {
                let rank = step.examined;
                let test = trace.test_at(rank);
                let verdict = if step.passes {
                    match lang {
                        Lang::Zh => "过了",
                        Lang::En => "under",
                    }
                } else {
                    match lang {
                        Lang::Zh => "没过",
                        Lang::En => "over",
                    }
                };
                match lang {
                    Lang::Zh => format!(
                        "第 {} 名 {} 的 p 是 {}，线在这一名是 {}——{verdict}，收下的还是前 {} 名。",
                        rank,
                        test.id,
                        fdr::show_p(test.p),
                        fdr::show_p(step.cutoff),
                        step.best
                    ),
                    Lang::En => format!(
                        "rank {} {} holds {}, the line sits at {} - {verdict}, so the top {} stay.",
                        rank,
                        test.id,
                        fdr::show_p(test.p),
                        fdr::show_p(step.cutoff),
                        step.best
                    ),
                }
            }
            Stage::Report => {
                let plain = trace.verdict(Rule::Plain);
                let flat = trace.verdict(Rule::Bonferroni);
                let rising = trace.verdict(Rule::Benjamini);
                match lang {
                    Lang::Zh => format!(
                        "三张单子：不校正 {} 个、平线 {} 个、斜线 {} 个；真假两列已经填上。",
                        plain.kept, flat.kept, rising.kept
                    ),
                    Lang::En => format!(
                        "three lists: {} plain, {} under the flat line, {} under the rising one; the truth column is filled in.",
                        plain.kept, flat.kept, rising.kept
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
        fdr::EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % fdr::EXAMPLES.len();
        self.rebuild();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = fdr::EXAMPLES.iter().position(|entry| entry.id == id) else {
            return false;
        };
        self.index = index;
        self.rebuild();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.window = ctx.window;
        self.board = Board::compute(&Frame::of(ctx.window, PAGE), self.trace.count());
        draw(ctx, self);
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// The arithmetic of the rank under the line.
fn strip_text(trace: &fdr::Trace, step: &fdr::Step, stage: Stage, lang: Lang) -> String {
    match stage {
        Stage::Ask => match lang {
            Lang::Zh => "二十次检验，二十个 p——单看任何一个，0.05 都像个法子".to_owned(),
            Lang::En => {
                "twenty tests, twenty p-values - one at a time, 0.05 looks reasonable"
                    .to_owned()
            }
        },
        Stage::Sort => {
            let count = trace.count();
            match lang {
                Lang::Zh => {
                    format!("按 p 排好：第 1 到第 {count} 名，点全部落进一条斜带")
                }
                Lang::En => format!(
                    "sorted by p: ranks 1 to {count}, the dots fall in a rising band"
                ),
            }
        }
        Stage::Walk => {
            let rank = step.examined;
            match lang {
                Lang::Zh => format!(
                    "第 {rank} 名：{} × {} / {} = {}",
                    rank,
                    fdr::show_p(ALPHA),
                    trace.count(),
                    fdr::show_p(step.cutoff)
                ),
                Lang::En => format!(
                    "rank {rank}: {rank} × {} / {} = {}",
                    fdr::show_p(ALPHA),
                    trace.count(),
                    fdr::show_p(step.cutoff)
                ),
            }
        }
        Stage::Report => {
            let plain = trace.verdict(Rule::Plain);
            let flat = trace.verdict(Rule::Bonferroni);
            let rising = trace.verdict(Rule::Benjamini);
            match lang {
                Lang::Zh => format!(
                    "不校正 {} 个（假 {}）· 平线 {} 个（漏 {}）· 斜线 {} 个（漏 {}）",
                    plain.kept,
                    plain.false_discoveries,
                    flat.kept,
                    flat.missed,
                    rising.kept,
                    rising.missed
                ),
                Lang::En => format!(
                    "plain {} ({} false) · flat {} ({} missed) · rising {} ({} missed)",
                    plain.kept,
                    plain.false_discoveries,
                    flat.kept,
                    flat.missed,
                    rising.kept,
                    rising.missed
                ),
            }
        }
    }
}

/// The one thing worth saying under the arithmetic.
fn note_text(trace: &fdr::Trace, stage: Stage, lang: Lang) -> String {
    match stage {
        Stage::Ask => match lang {
            Lang::Zh => "横轴是 p，从 1e-4 到 1（对数）；两条竖线是现成的门槛，那条斜线是待检验的阈值".to_owned(),
            Lang::En => "the axis is p, 1e-4 to 1, on a log scale; the two dotted verticals are the rules already on the shelf, the rising line is the threshold being tried".to_owned(),
        },
        Stage::Sort => match lang {
            Lang::Zh => format!(
                "左竖线是 {} 除以 {}：一个假的都不许；右竖线是 {}：每次查都可能错",
                fdr::show_p(ALPHA),
                trace.count(),
                fdr::show_p(ALPHA)
            ),
            Lang::En => format!(
                "the left vertical is {} over {} - no false hit at all; the right one is {} - every test may be wrong",
                fdr::show_p(ALPHA),
                trace.count(),
                fdr::show_p(ALPHA)
            ),
        },
        Stage::Walk => match lang {
            Lang::Zh => "收的是第 1 到第 k 名，一段前缀——不是所有越线的点".to_owned(),
            Lang::En => "what is kept is the top k rows, a prefix - not every dot left of the line"
                .to_owned(),
        },
        Stage::Report => match lang {
            Lang::Zh => "三条线是三个问题：每次多容易错 / 一个都不许错 / 单子里假货占几成".to_owned(),
            Lang::En => "three lines, three questions: how often one test errs, whether any may err, what share of the list errs"
                .to_owned(),
        },
    }
}

/// The last line: what the three lists cost each other. Empty until the report.
fn closing_line(
    trace: &fdr::Trace,
    example: &Example,
    stage: Stage,
    lang: Lang,
) -> String {
    if stage != Stage::Report {
        return String::new();
    }
    let plain = trace.verdict(Rule::Plain);
    let rising = trace.verdict(Rule::Benjamini);
    if example.real() == 0 {
        return match lang {
            Lang::Zh => format!(
                "这一次一个基因都没变：{} 还是报出 {} 个，全是假的；两条门槛线一个也不收。",
                fdr::show_p(ALPHA),
                plain.kept
            ),
            Lang::En => format!(
                "nothing changed this time: {} still hands back {} row{}, all of them false; the two lines keep none.",
                fdr::show_p(ALPHA),
                plain.kept,
                if plain.kept == 1 { "" } else { "s" }
            ),
        };
    }
    let extra = plain.kept - rising.kept;
    match lang {
        Lang::Zh => format!(
            "斜线收下 {} 个，全是真变，代价是漏掉 {} 个；{} 那张单子多收 {} 个，其中 {} 个什么也不是。",
            rising.kept,
            rising.missed,
            fdr::show_p(ALPHA),
            extra,
            plain.false_discoveries
        ),
        Lang::En => format!(
            "the rising line keeps {}, all real, at the price of {} left out; the {} list has {} more, {} of them nothing at all.",
            rising.kept,
            rising.missed,
            fdr::show_p(ALPHA),
            extra,
            plain.false_discoveries
        ),
    }
}

/// Backgrounds and markers the sync system moves or recolours.
#[derive(Component, Clone, Copy)]
pub enum Shape {
    /// The marker of one row, placed at its p-value.
    Dot { rank: usize },
    /// The horizontal band over the rank under the line.
    Cursor,
    /// The block behind the rows the list keeps.
    Kept,
}

/// Texts the sync system rewrites.
#[derive(Component, Clone, Copy)]
pub enum Part {
    /// The row number.
    Rank { rank: usize },
    /// The test id in that row.
    Id { rank: usize },
    /// Its p-value.
    P { rank: usize },
    /// Ground truth, filled in only by the report.
    Truth { rank: usize },
    /// A line of arithmetic.
    Strip,
    /// The rule in one sentence.
    Note,
    /// The verdict, only after everything is counted.
    Closing,
}

fn draw(ctx: &mut BuildCtx, state: &State) {
    let board = state.board;
    let trace = &state.trace;
    let lang = ctx.lang;
    let count = trace.count();

    // Panel heading and column headings.
    Run::new(
        match lang {
            Lang::Zh => "二十个检验，按 p 排队",
            Lang::En => "twenty tests, queued by p",
        },
        Face::Ui,
        board.text * 1.15,
        theme::TEXT_DIM,
    )
    .draw(
        ctx,
        Vec2::new(board.rank_x, board.title_line),
        Anchor::West,
        ViewMarker::Fdr,
    );
    for (x, phrase, anchor) in [
        (board.rank_x, RANK_HEAD, Anchor::West),
        (board.id_x, TEST_HEAD, Anchor::West),
        (board.p_x, P_HEAD, Anchor::East),
        (board.truth_x, TRUTH_HEAD, Anchor::Center),
    ] {
        Run::new(phrase.get(lang), Face::Ui, board.small, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(x, board.head_line),
            anchor,
            ViewMarker::Fdr,
        );
    }

    // The log ruler: one label per decade, plus the two flat cutoffs where
    // they cross the axis. The cutoffs are the rules the reader brings with
    // them, so they are named on the axis and dotted down the rows.
    for power in 0..=4 {
        let value = 10f64.powi(LOG_MIN as i32 + power);
        let label = format!("1e{}", LOG_MIN as i32 + power);
        Run::new(
            &label,
            Face::Mono,
            board.small,
            theme::TEXT_DIM.with_alpha(0.8),
        )
        .draw(
            ctx,
            Vec2::new(board.x_of(value), board.head_line),
            // The first decade sits against the p column, so it grows to the
            // right instead of running back over the last p-value.
            if power == 0 {
                Anchor::West
            } else {
                Anchor::Center
            },
            ViewMarker::Fdr,
        );
    }
    for (value, color) in [(trace.bonferroni(), theme::WARM), (ALPHA, theme::MISS)] {
        let label = fdr::show_p(value);
        Run::new(&label, Face::Mono, board.small, color).draw(
            ctx,
            Vec2::new(board.x_of(value), board.cutoff_line),
            Anchor::Center,
            ViewMarker::Fdr,
        );
        for rank in 1..=count {
            ctx.commands.spawn((
                Sprite {
                    color,
                    custom_size: Some(Vec2::new(1.6, board.row_gap * 0.52)),
                    ..default()
                },
                Transform::from_xyz(board.x_of(value), board.row_y(rank), 0.8),
                ViewMarker::Fdr,
            ));
        }
    }

    // The rising line, one segment per pair of neighbouring ranks. It starts
    // on the flat cutoff and ends on alpha, which is why the two dotted lines
    // are its two ends rather than two other rules.
    for rank in 1..count {
        let a = Vec2::new(board.x_of(trace.cutoff_at(rank)), board.row_y(rank));
        let b = Vec2::new(board.x_of(trace.cutoff_at(rank + 1)), board.row_y(rank + 1));
        let length = a.distance(b);
        let angle = (b.y - a.y).atan2(b.x - a.x);
        ctx.commands.spawn((
            Sprite {
                color: theme::ACCENT,
                custom_size: Some(Vec2::new(length + 1.2, 1.8)),
                ..default()
            },
            Transform::from_xyz((a.x + b.x) / 2.0, (a.y + b.y) / 2.0, 0.9)
                .with_rotation(Quat::from_rotation_z(angle)),
            ViewMarker::Fdr,
        ));
    }

    // The block behind the kept rows, and the band over the rank being tried.
    // Both start on the first row and are moved by `sync`.
    let band = board.plot_right - board.plot_left + 28.0;
    for (shape, z) in [(Shape::Kept, 0.35), (Shape::Cursor, 0.5)] {
        ctx.commands.spawn((
            Sprite {
                color: Color::NONE,
                custom_size: Some(Vec2::new(band, board.row_gap)),
                ..default()
            },
            Transform::from_xyz(
                (board.plot_left + board.plot_right) / 2.0,
                board.row_y(1),
                z,
            ),
            shape,
            ViewMarker::Fdr,
        ));
    }

    // The twenty rows: rank, id, p, marker, truth. One baseline per row, so
    // the rank at 11 px and the values at 12 px sit on the same line.
    for rank in 1..=count {
        let y = board.row_y(rank);
        let line = board.row_line(rank);
        Run::new(&rank.to_string(), Face::Mono, board.small, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(board.rank_x, line),
            Anchor::West,
            (Part::Rank { rank }, ViewMarker::Fdr),
        );
        Run::new("", Face::Mono, board.text, theme::TEXT_SECONDARY).draw(
            ctx,
            Vec2::new(board.id_x, line),
            Anchor::West,
            (Part::Id { rank }, ViewMarker::Fdr),
        );
        Run::new("", Face::Mono, board.text, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(board.p_x, line),
            Anchor::East,
            (Part::P { rank }, ViewMarker::Fdr),
        );
        ctx.commands.spawn((
            Sprite {
                color: theme::TEXT_SECONDARY,
                custom_size: Some(Vec2::new(8.0, 8.0)),
                ..default()
            },
            Transform::from_xyz(board.plot_left, y, 1.2),
            Shape::Dot { rank },
            ViewMarker::Fdr,
        ));
        Run::new("", Face::Ui, board.text, theme::TEXT_SECONDARY).draw(
            ctx,
            Vec2::new(board.truth_x, line),
            Anchor::Center,
            (Part::Truth { rank }, ViewMarker::Fdr),
        );
    }

    // The arithmetic line, its note, and the closing line, on the frame's own
    // footer so they sit where every other screen puts them.
    for (part, y, size, color) in [
        (
            Part::Strip,
            board.strip_line,
            board.text * 1.08,
            theme::TEXT_SECONDARY,
        ),
        (Part::Note, board.note_line, board.text, theme::TEXT_DIM),
        (
            Part::Closing,
            board.closing_line,
            board.text,
            theme::TEXT_DIM,
        ),
    ] {
        Run::new("", Face::Ui, size, color).draw(
            ctx,
            Vec2::new(board.rank_x, y),
            Anchor::West,
            (part, ViewMarker::Fdr),
        );
    }
}

/// Moves the markers and fills the rows as the replay advances.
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
    let step = trace.step(tick);
    let stage = trace.stage(tick);
    let lang = loc.lang;

    for (shape, mut sprite, mut transform) in &mut shapes {
        match *shape {
            Shape::Dot { rank } => {
                transform.translation.x = dot_x(&board, trace, stage, rank);
                let inside = rank <= step.best;
                sprite.color = match stage {
                    Stage::Ask | Stage::Sort => theme::TEXT_SECONDARY,
                    Stage::Walk => {
                        if inside {
                            theme::ACCENT
                        } else {
                            theme::TEXT_DIM
                        }
                    }
                    Stage::Report => {
                        let test = trace.test_at(rank);
                        match (inside, test.real) {
                            // Kept and real: the list earned this row.
                            (true, true) => theme::MATCH,
                            // Kept and noise: the false discovery, in red.
                            (true, false) => theme::MISS,
                            // Real and dropped: what the list left out.
                            (false, true) => theme::WARM,
                            (false, false) => theme::TEXT_DIM,
                        }
                    }
                };
            }
            Shape::Cursor => {
                if stage == Stage::Walk {
                    transform.translation.y = board.row_y(step.examined);
                    sprite.color = theme::NEUTRAL.with_alpha(0.9);
                } else {
                    sprite.color = Color::NONE;
                }
            }
            Shape::Kept => {
                let kept = step.best;
                if kept == 0 {
                    sprite.color = Color::NONE;
                } else {
                    transform.translation.y =
                        board.row_y(kept) + (kept as f32 - 1.0) * board.row_gap / 2.0;
                    sprite.custom_size = Some(Vec2::new(
                        board.plot_right - board.plot_left + 28.0,
                        board.row_gap * kept as f32,
                    ));
                    sprite.color = theme::ACCENT.with_alpha(0.07);
                }
            }
        }
    }

    for (part, mut text, mut color, mut transform) in &mut parts {
        match *part {
            Part::Rank { rank } => {
                color.0 = if stage == Stage::Walk && rank == step.examined {
                    theme::TEXT
                } else if rank <= step.best {
                    theme::ACCENT
                } else {
                    theme::TEXT_DIM
                };
            }
            Part::Id { rank } => {
                let wanted = test_at(trace, stage, rank).id.to_owned();
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = if stage == Stage::Walk && rank == step.examined {
                    theme::TEXT
                } else if rank <= step.best && stage != Stage::Ask {
                    theme::TEXT_SECONDARY
                } else {
                    theme::TEXT_DIM
                };
            }
            Part::P { rank } => {
                let wanted = fdr::show_p(test_at(trace, stage, rank).p);
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = if stage == Stage::Walk && rank == step.examined {
                    theme::WARM
                } else {
                    theme::TEXT_DIM
                };
                // Right-aligned and born empty: an empty run measures zero
                // wide, so a filled one would hang out past its column. Put it
                // back on its edge every time it holds digits.
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(board.p_x, board.row_line(rank)),
                    Anchor::East,
                    board.text,
                );
            }
            Part::Truth { rank } => {
                let wanted = if stage == Stage::Report {
                    let real = trace.test_at(rank).real;
                    match (real, lang) {
                        (true, Lang::Zh) => "真".to_owned(),
                        (true, Lang::En) => "real".to_owned(),
                        (false, Lang::Zh) => "假".to_owned(),
                        (false, Lang::En) => "null".to_owned(),
                    }
                } else {
                    String::new()
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = if stage == Stage::Report && trace.test_at(rank).real {
                    theme::MATCH
                } else {
                    theme::MISS
                };
                // Centred, and empty until the report: same reason as the p
                // column, in the other direction.
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    Vec2::new(board.truth_x, board.row_line(rank)),
                    Anchor::Center,
                    board.text,
                );
            }
            Part::Strip => {
                let wanted = strip_text(trace, step, stage, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Note => {
                let wanted = note_text(trace, stage, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Closing => {
                let wanted = closing_line(trace, state.example(), stage, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use helixplay_core::fdr::EXAMPLES;

    fn state(index: usize) -> State {
        let mut state = State::new(&Options::default());
        state.index = index;
        state.rebuild();
        state
    }

    #[test]
    fn the_rows_hold_the_batch_then_the_sorted_batch() {
        let state = state(0);
        let trace = &state.trace;
        // The measurement sheet keeps the order the tests came back in.
        assert_eq!(test_at(trace, Stage::Ask, 1).id, EXAMPLES[0].tests[0].id);
        // After the sort row one is the smallest p, whatever its id was.
        assert_eq!(test_at(trace, Stage::Sort, 1).id, "G01");
        assert_eq!(test_at(trace, Stage::Sort, 20).id, "G06");
    }

    #[test]
    fn sorting_moves_the_dots_but_not_the_p_values() {
        let state = state(0);
        let board = state.board;
        let trace = &state.trace;
        let mut before: Vec<f32> = (1..=trace.count())
            .map(|rank| dot_x(&board, trace, Stage::Ask, rank))
            .collect();
        let mut after: Vec<f32> = (1..=trace.count())
            .map(|rank| dot_x(&board, trace, Stage::Sort, rank))
            .collect();
        before.sort_by(|a, b| a.partial_cmp(b).expect("a number"));
        after.sort_by(|a, b| a.partial_cmp(b).expect("a number"));
        assert_eq!(before, after, "the same twenty dots, in another order");
        // And sorted, they run left to right with the rows.
        for rank in 2..=trace.count() {
            assert!(
                dot_x(&board, trace, Stage::Sort, rank)
                    > dot_x(&board, trace, Stage::Sort, rank - 1)
            );
        }
    }

    #[test]
    fn every_tick_has_a_line_and_a_note() {
        for (index, _example) in EXAMPLES.iter().enumerate() {
            let state = state(index);
            for tick in 0..state.trace.timeline_len() {
                let step = state.trace.step(tick);
                let stage = state.trace.stage(tick);
                for lang in [Lang::Zh, Lang::En] {
                    let line = state.narration(tick, lang);
                    assert!(!line.trim().is_empty(), "{tick} in {lang:?} is empty");
                    assert!(
                        !strip_text(&state.trace, step, stage, lang)
                            .trim()
                            .is_empty(),
                        "strip {tick} in {lang:?}"
                    );
                    assert!(
                        !note_text(&state.trace, stage, lang).trim().is_empty(),
                        "note {tick} in {lang:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_closing_line_waits_for_the_report() {
        let state = state(0);
        for tick in 0..state.trace.timeline_len() - 1 {
            let stage = state.trace.stage(tick);
            assert!(
                closing_line(&state.trace, EXAMPLES[0], stage, Lang::Zh).is_empty(),
                "tick {tick} prints the verdict early"
            );
        }
        let last = state.trace.timeline_len() - 1;
        let closing =
            closing_line(&state.trace, EXAMPLES[0], state.trace.stage(last), Lang::Zh);
        assert!(closing.contains("斜线"), "{closing}");
    }

    #[test]
    fn the_two_batches_say_different_things_at_the_end() {
        let first = state(0);
        let second = state(1);
        let last = first.trace.timeline_len() - 1;
        let one =
            closing_line(&first.trace, EXAMPLES[0], first.trace.stage(last), Lang::Zh);
        let two = closing_line(
            &second.trace,
            EXAMPLES[1],
            second.trace.stage(last),
            Lang::Zh,
        );
        assert_ne!(one, two);
        assert!(two.contains("一个基因都没变"), "{two}");
    }

    #[test]
    fn the_phases_follow_the_stages() {
        let state = state(0);
        let count = EXAMPLES[0].count();
        assert_eq!(state.phase(0), Phase::Order);
        assert_eq!(state.phase(1), Phase::Order);
        assert_eq!(state.phase(2), Phase::Test);
        assert_eq!(state.phase(count + 2), Phase::Test);
    }

    #[test]
    fn the_statistics_count_the_batch_and_the_list() {
        let state = state(0);
        let rows = state.stats(0, Lang::Zh);
        assert_eq!(rows.len(), 4);
        assert!(rows[0].contains("20"), "{}", rows[0]);
        assert!(rows[1].contains("0.05"), "{}", rows[1]);
        assert_eq!(rows[2], "平线 0.0025");
        assert_eq!(rows[3], "收下 0/20");
        let end = state.stats(state.trace.timeline_len() - 1, Lang::Zh);
        assert_eq!(end[3], "收下 6/20");
    }

    #[test]
    fn the_axis_puts_small_p_on_the_left() {
        let board = Board::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE), 20);
        assert!((board.x_of(1e-4) - board.plot_left).abs() < 0.01);
        assert!((board.x_of(1.0) - board.plot_right).abs() < 0.01);
        assert!(board.x_of(0.0025) < board.x_of(0.05));
        // A p-value smaller than the axis floor clamps instead of running off.
        assert!((board.x_of(1e-9) - board.plot_left).abs() < 0.01);
    }

    #[test]
    fn the_rows_and_the_three_lines_do_not_collide() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let board = Board::compute(&frame, 20);
        // The heading is the frame's first line, the columns are under it.
        assert!((board.title_line - frame.head).abs() < 1e-4);
        assert!(board.head_line < board.title_line);
        // The cutoffs are named above the ruler they belong to, not on it.
        assert!(board.cutoff_line > board.head_line);
        assert!(board.row_y(1) < board.head_line);
        // Twenty rows down to the frame's first footer line, every one of them
        // above it: the last row's box must clear the arithmetic.
        assert!(board.row_y(20) < board.row_y(1));
        assert!(
            board.row_line(20) - board.text > board.strip_line,
            "the last row ({}) runs into the strip ({})",
            board.row_line(20),
            board.strip_line
        );
        assert!(board.strip_line > board.note_line);
        assert!(board.note_line > board.closing_line);
        assert!((board.closing_line - frame.foot.closing).abs() < 1e-4);
        // The list starts on the frame's left edge and the answer column ends
        // near its right one, with the axis taking what is between them.
        assert!((board.rank_x - frame.left()).abs() < 1e-4);
        assert!(frame.safe.max.x - board.truth_x < 40.0);
        assert!(board.plot_right < board.truth_x);
        assert!(board.plot_left > board.p_x);
        assert!(board.plot_left < board.plot_right);
    }
}
