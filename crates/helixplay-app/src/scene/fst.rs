//! Population differentiation: one species split into two samples, twelve loci,
//! and the share of the diversity the split accounts for.
//!
//! The previous three screening screens all read one number off one batch. This
//! one puts a *ceiling* under the number. Nei's `Gst` is `(Ht - Hs) / Ht`: the
//! diversity the split explains over the diversity there is. Two samples at 0.8
//! and 0.4 differ by 0.4 and still keep 0.40 of 0.48 of their diversity inside,
//! so the ratio is 0.14 — a small number that is, on this data, a third of the
//! 0.43 that the same `Hs` allows. Reading 0.14 on a fixed scale says "almost no
//! structure"; reading it against its ceiling says "a third of the way up".
//!
//! Two columns of bars, one per sample, joined row by row. The row's gap is
//! printed from the first tick because it is data; the share of the ceiling only
//! appears at the end because it is the answer.

use std::any::Any;

use bevy::prelude::*;
use bevy::sprite::Anchor;
use helixplay_core::fst::{self, Example, Stage, Summary, Verdict};

use crate::cli::Options;
use crate::loc::{Lang, Loc, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Category, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::theme;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Fst,
    name: Phrase::new("群体分化", "Population structure"),
    subtitle: Phrase::new("同一个物种分成两群，差了多少", "one species split in two"),
    tagline: Phrase::new(
        "差多少要跟自己的上限比，不是跟 1 比",
        "the ratio has a ceiling, and it is not one",
    ),
    sheet: crate::layout::Sheet::Board,
    category: Category::Population,
    aliases: &["fst", "gst", "differentiation", "population"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3, HANDOUT_4],
};

/// Column headings over the two samples.
const SAMPLE_ONE: Phrase = Phrase::new("群体一", "sample 1");
const SAMPLE_TWO: Phrase = Phrase::new("群体二", "sample 2");
const GAP_HEAD: Phrase = Phrase::new("差", "gap");
const SPLIT_HEAD: Phrase = Phrase::new("归给分化", "split");

/// Card and ledger labels.
const CARD_P1: Phrase = Phrase::new("群体一 p", "p, sample 1");
const CARD_P2: Phrase = Phrase::new("群体二 p", "p, sample 2");
const CARD_GAP: Phrase = Phrase::new("频率差", "gap");
const CARD_HS: Phrase = Phrase::new("Hs 群内", "Hs inside");
const CARD_HT: Phrase = Phrase::new("Ht 合计", "Ht pooled");
const CARD_BETWEEN: Phrase = Phrase::new("Ht − Hs", "Ht - Hs");
const LEDGER_HEAD: Phrase = Phrase::new("账本", "tally");
const LEDGER_BETWEEN: Phrase = Phrase::new("Σ(Ht − Hs)", "sum(Ht - Hs)");
const LEDGER_POOLED: Phrase = Phrase::new("Σ Ht", "sum Ht");

/// Statistics panel labels.
const STAT_LOCI: Phrase = Phrase::new("位点", "loci");
const STAT_EACH: Phrase = Phrase::new("每群", "each");
const STAT_GAP: Phrase = Phrase::new("平均差", "mean gap");
const STAT_RATIO: Phrase = Phrase::new("Gst", "Gst");
const STAT_COUNTED: Phrase = Phrase::new("已数", "counted");

const HANDOUT_1: Phrase = Phrase::new(
    "前面四十屏都在比序列、数测序、算分数。这一屏问的是另一件事：同一个物种分成两群，群与群之间到底差了多少，这点差算大还是小。",
    "The last forty screens compared sequences, counted runs and scored tests. This one asks something else: one species sits in two samples, and how much of its variation do the two samples have to be apart to explain?",
);
const HANDOUT_2: Phrase = Phrase::new(
    "显而易见的办法是看频率差：一个位点 8:2 对 4:6，差了 0.4。可两边内部都还杂着，这点差只吃掉了全体多样性的一小口——差的不是频率，是多样性。",
    "The obvious measure is the frequency gap: a locus at 8:2 against one at 4:6 differs by 0.4. But both samples are still mixed inside, so that difference eats only a mouthful of the whole. What is measured is diversity, not frequency.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "把两群合起来算一个 Ht，分开算平均的 Hs，(Ht−Hs)/Ht 就是靠'分成两群'解释的那一份。十二个位点逐个数，分子分母各自累加，最后一除。",
    "Pool the two samples for Ht, average them apart for Hs, and (Ht - Hs) / Ht is the part that only exists because the samples are apart. Twelve loci, one at a time, numerator and denominator each added up, divided at the end.",
);
const HANDOUT_4: Phrase = Phrase::new(
    "猜一猜：这个比值最大能到多少？不是 1——两群内部都还有多样性时，顶只有 (1−Hs)/(1+Hs)。所以 0.14 也可能是'已经走完三分之一'。",
    "Guess how large the ratio can get. Not one: while both samples still hold diversity the ceiling is only (1 - Hs) / (1 + Hs). So 0.14 can also mean a third of the way up.",
);

/// Geometry of the two columns of bars, the card and the lines under them.
#[derive(Clone, Copy)]
pub struct Board {
    /// Left edge of the locus label.
    pub label_x: f32,
    /// Left edge of the first sample's bar.
    pub bar1_x: f32,
    /// Left edge of the second sample's bar.
    pub bar2_x: f32,
    /// Length of a bar at frequency one.
    pub bar_width: f32,
    /// Right edge of the gap column.
    pub gap_x: f32,
    /// Right edge of the split column.
    pub split_x: f32,
    /// Height of the panel heading.
    pub head_y: f32,
    /// Height of the column headings and the frequency ruler.
    pub axis_y: f32,
    /// Centre of the first row.
    pub top_y: f32,
    /// Distance between rows.
    pub row_gap: f32,
    /// Height of the card heading.
    pub card_head_y: f32,
    /// Left edge of the card's labels and the right edge of their values.
    pub card_label_x: f32,
    /// Right edge of the first value column.
    pub card_value_x: f32,
    /// Left edge of the second label column.
    pub card_label2_x: f32,
    /// Right edge of the second value column.
    pub card_value2_x: f32,
    /// Height of the first row of numbers.
    pub card_row_y: f32,
    /// Distance between the number rows.
    pub card_row_gap: f32,
    /// Height of the ledger heading.
    pub ledger_head_y: f32,
    /// Height of the ledger's two totals.
    pub ledger_row_y: f32,
    /// Height of the counted line.
    pub count_y: f32,
    /// Height of the division line.
    pub strip_y: f32,
    /// Height of the line under it.
    pub note_y: f32,
    /// Height of the closing line.
    pub closing_y: f32,
    /// Font size for values and labels.
    pub text: f32,
    /// Font size for the headings and the ruler.
    pub small: f32,
}

impl Board {
    /// Places the two columns, the card and the lines under them.
    pub fn compute(_window: Vec2) -> Self {
        Self {
            label_x: -770.0,
            bar1_x: -712.0,
            bar2_x: -286.0,
            bar_width: 200.0,
            gap_x: 46.0,
            split_x: 176.0,
            head_y: 330.0,
            axis_y: 308.0,
            top_y: 254.0,
            row_gap: 26.0,
            card_head_y: 262.0,
            card_label_x: 210.0,
            card_value_x: 500.0,
            card_label2_x: 560.0,
            card_value2_x: 780.0,
            card_row_y: 200.0,
            card_row_gap: 28.0,
            ledger_head_y: 62.0,
            ledger_row_y: 26.0,
            count_y: -40.0,
            strip_y: -130.0,
            note_y: -170.0,
            closing_y: -212.0,
            text: 20.0,
            small: 15.0,
        }
    }

    /// Centre of a row, counting loci from one.
    pub fn row_y(&self, index: usize) -> f32 {
        self.top_y - (index - 1) as f32 * self.row_gap
    }

    /// Right end of a bar at `frequency`.
    pub fn bar_end(&self, sample: usize, frequency: f64) -> f32 {
        let base = if sample == 0 {
            self.bar1_x
        } else {
            self.bar2_x
        };
        base + self.bar_width * frequency as f32
    }
}

/// Which example is on screen and what the walk has made of it.
pub struct State {
    index: usize,
    trace: fst::Trace,
    board: Board,
    window: Vec2,
    revision: u64,
}

impl State {
    /// Opens on the two samples with most of their diversity still inside.
    pub fn new(_options: &Options) -> Self {
        let index = 0;
        let trace = fst::trace(fst::EXAMPLES[index]);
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
        fst::EXAMPLES[self.index]
    }

    /// Rebuilds the run after the example changed.
    fn rebuild(&mut self) {
        self.trace = fst::trace(self.example());
        self.board = Board::compute(self.window);
        self.revision += 1;
    }
}

/// The locus the card describes: the cursor, or the last one once the walk has
/// finished. The division and the report belong to no single row, so the card
/// keeps the last row rather than going blank in front of the reader.
fn card_locus(trace: &fst::Trace, tick: usize) -> Option<usize> {
    let step = trace.step(tick);
    step.locus.or(match step.stage {
        Stage::Sum | Stage::Report => Some(trace.count() - 1),
        _ => None,
    })
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Fst
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn speed(&self) -> f32 {
        2.0
    }

    fn phase(&self, tick: usize) -> Phase {
        match self.trace.stage(tick) {
            Stage::Ask | Stage::Report => Phase::Test,
            Stage::Walk => Phase::Tally,
            Stage::Sum => Phase::Ratio,
        }
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let step = self.trace.step(tick);
        let summary = self.trace.summary();
        let last = match self.trace.stage(tick) {
            Stage::Ask | Stage::Walk => format!(
                "{} {}/{}",
                STAT_COUNTED.get(lang),
                step.walked,
                self.trace.count()
            ),
            Stage::Sum | Stage::Report => {
                format!("{} {}", STAT_RATIO.get(lang), fst::show(summary.fst()))
            }
        };
        vec![
            format!("{} {}", STAT_LOCI.get(lang), self.trace.count()),
            format!("{} {}", STAT_EACH.get(lang), fst::SAMPLE),
            format!("{} {}", STAT_GAP.get(lang), fst::show(summary.gap)),
            last,
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let trace = &self.trace;
        let step = trace.step(tick);
        let stage = trace.stage(tick);
        let summary = trace.summary();
        let example = self.example();
        match stage {
            Stage::Ask => match lang {
                Lang::Zh => example.question.to_owned(),
                Lang::En => example.question_en.to_owned(),
            },
            Stage::Walk => {
                let index = step.locus.unwrap_or(0);
                let locus = trace.locus(index);
                match lang {
                    Lang::Zh => format!(
                        "第 {} 个位点：两群 {} 和 {}，各自还剩 Hs {}，合起来 Ht {}——差值 {} 归给\"分成两群\"。",
                        index + 1,
                        fst::show(locus.p1()),
                        fst::show(locus.p2()),
                        fst::show(locus.within()),
                        fst::show(locus.pooled()),
                        fst::show(locus.between())
                    ),
                    Lang::En => format!(
                        "locus {}: the samples sit at {} and {}, keep Hs {} inside, and pool to Ht {} - the difference, {}, is what the split explains.",
                        index + 1,
                        fst::show(locus.p1()),
                        fst::show(locus.p2()),
                        fst::show(locus.within()),
                        fst::show(locus.pooled()),
                        fst::show(locus.between())
                    ),
                }
            }
            Stage::Sum => match lang {
                Lang::Zh => format!(
                    "{} 个位点加起来：分子 {}，分母 {}，除下来 {}。",
                    trace.count(),
                    fst::show(step.between),
                    fst::show(step.pooled),
                    fst::show(summary.fst())
                ),
                Lang::En => format!(
                    "{} loci add up to {} over {}: the ratio is {}.",
                    trace.count(),
                    fst::show(step.between),
                    fst::show(step.pooled),
                    fst::show(summary.fst())
                ),
            },
            Stage::Report => match lang {
                Lang::Zh => format!(
                    "{} 已经走到上限 {} 的 {:.0}%；只看平均频率差 {} 会读反。",
                    fst::show(summary.fst()),
                    fst::show(summary.ceiling()),
                    100.0 * summary.share(),
                    fst::show(summary.gap)
                ),
                Lang::En => format!(
                    "{} is {:.0}% of the {} its own diversity allows; the mean gap of {} would read the other way.",
                    fst::show(summary.fst()),
                    100.0 * summary.share(),
                    fst::show(summary.ceiling()),
                    fst::show(summary.gap)
                ),
            },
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
        self.index = (self.index + 1) % fst::EXAMPLES.len();
        self.rebuild();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = fst::EXAMPLES.iter().position(|entry| entry.id == id) else {
            return false;
        };
        self.index = index;
        self.rebuild();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.window = ctx.window;
        self.board = Board::compute(ctx.window);
        draw(ctx, self);
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// The card's heading: which locus is under it, or that nothing is yet.
fn card_head(trace: &fst::Trace, tick: usize, lang: Lang) -> String {
    let stage = trace.stage(tick);
    match card_locus(trace, tick) {
        None => match lang {
            Lang::Zh => "还没开始数".to_owned(),
            Lang::En => "nothing counted yet".to_owned(),
        },
        Some(index) => match stage {
            Stage::Sum | Stage::Report => match lang {
                Lang::Zh => format!("{} 个位点都数完了", trace.count()),
                Lang::En => format!("all {} loci counted", trace.count()),
            },
            _ => match lang {
                Lang::Zh => format!("第 {} 个位点，共 {}", index + 1, trace.count()),
                Lang::En => format!("locus {} of {}", index + 1, trace.count()),
            },
        },
    }
}

/// The six numbers the card carries, empty while there is no locus to show.
fn card_values(trace: &fst::Trace, tick: usize) -> [String; 6] {
    let Some(index) = card_locus(trace, tick) else {
        return Default::default();
    };
    let locus = trace.locus(index);
    [
        fst::show(locus.p1()),
        fst::show(locus.p2()),
        fst::show(locus.gap()),
        fst::show(locus.within()),
        fst::show(locus.pooled()),
        fst::show(locus.between()),
    ]
}

/// The arithmetic under the rows: what this locus adds, then the division.
fn strip_text(trace: &fst::Trace, tick: usize, lang: Lang) -> String {
    let step = trace.step(tick);
    let summary = trace.summary();
    match step.stage {
        Stage::Ask => match lang {
            Lang::Zh => "十二个位点、每群十条等位：先把数据摆出来".to_owned(),
            Lang::En => "twelve loci, ten alleles a side: first the data".to_owned(),
        },
        Stage::Walk => {
            let index = step.locus.unwrap_or(0);
            let locus = trace.locus(index);
            match lang {
                Lang::Zh => format!(
                    "第 {} 位点：Ht {} − Hs {} = {}，累到 {}",
                    index + 1,
                    fst::show(locus.pooled()),
                    fst::show(locus.within()),
                    fst::show(locus.between()),
                    fst::show(step.between)
                ),
                Lang::En => format!(
                    "locus {}: Ht {} - Hs {} = {}, running total {}",
                    index + 1,
                    fst::show(locus.pooled()),
                    fst::show(locus.within()),
                    fst::show(locus.between()),
                    fst::show(step.between)
                ),
            }
        }
        Stage::Sum => match lang {
            Lang::Zh => format!(
                "Σ(Ht − Hs) {} ÷ Σ Ht {} = {}",
                fst::show(step.between),
                fst::show(step.pooled),
                fst::show(summary.fst())
            ),
            Lang::En => format!(
                "sum(Ht - Hs) {} / sum Ht {} = {}",
                fst::show(step.between),
                fst::show(step.pooled),
                fst::show(summary.fst())
            ),
        },
        Stage::Report => match lang {
            Lang::Zh => format!(
                "上限 (1 − {}) / (1 + {}) = {}，已经走到 {:.0}%",
                fst::show(summary.within),
                fst::show(summary.within),
                fst::show(summary.ceiling()),
                100.0 * summary.share()
            ),
            Lang::En => format!(
                "ceiling (1 - {}) / (1 + {}) = {}, so {:.0}% of it is used",
                fst::show(summary.within),
                fst::show(summary.within),
                fst::show(summary.ceiling()),
                100.0 * summary.share()
            ),
        },
    }
}

/// The one thing worth saying under the arithmetic.
fn note_text(trace: &fst::Trace, tick: usize, lang: Lang) -> String {
    let stage = trace.stage(tick);
    match stage {
        Stage::Ask => match lang {
            Lang::Zh => "两条横条的右端是频率；中间那条斜线是两群的差——先看它，别急着下结论".to_owned(),
            Lang::En => "each bar ends at its frequency; the diagonal joins the same locus across samples - read it before deciding".to_owned(),
        },
        Stage::Walk => match lang {
            Lang::Zh => "同一位点两个样本：各自还剩 Hs，合起来是 Ht；差值才是\"分成两群\"解释的那一份".to_owned(),
            Lang::En => "one locus, two samples: Hs is what each keeps inside, Ht what the pool holds; the difference is what the split explains".to_owned(),
        },
        Stage::Sum => match lang {
            Lang::Zh => "Gst 是分子分母各自累加再相除，不是把十二个位点的比值平均".to_owned(),
            Lang::En => "Gst adds numerators and denominators apart and divides once, not as a mean of twelve per-locus ratios".to_owned(),
        },
        Stage::Report => match lang {
            Lang::Zh => "刻度是固定的，顶不是：同样的比值，换个 Hs 就是另一个意思".to_owned(),
            Lang::En => "the scale is fixed, the ceiling is not: the same ratio means something else at another Hs".to_owned(),
        },
    }
}

/// What the ratio is worth, in one sentence about this dataset.
fn verdict_text(summary: &Summary, lang: Lang) -> String {
    match (summary.verdict(), lang) {
        (Verdict::Open, Lang::Zh) => "几乎没有分化：这一批位点把两群当成一群".to_owned(),
        (Verdict::Open, Lang::En) => {
            "almost no structure: these loci treat the two samples as one".to_owned()
        }
        (Verdict::Partly, Lang::Zh) => {
            "有一部分分化，多样性的大头还在群体内部".to_owned()
        }
        (Verdict::Partly, Lang::En) => {
            "some structure, with most of the diversity still inside".to_owned()
        }
        (Verdict::Mostly, Lang::Zh) => {
            "上限的大部分都用上了：两群已经分得很开".to_owned()
        }
        (Verdict::Mostly, Lang::En) => {
            "most of the ceiling is used: the samples have parted".to_owned()
        }
        (Verdict::Split, Lang::Zh) => "两边一个等位也不共享：分化到顶".to_owned(),
        (Verdict::Split, Lang::En) => {
            "no allele is shared: the split is complete".to_owned()
        }
    }
}

/// The last line: what the frequency gap would have said instead. Empty until
/// the report, because until then there is nothing to compare.
fn closing_line(trace: &fst::Trace, lang: Lang) -> String {
    let summary = trace.summary();
    if summary.within <= 0.0 {
        return match lang {
            Lang::Zh => format!(
                "两边各自固定，Hs 归零，顶自然就是 1，Gst 直接到 {}：只有在这种极端上，平均差 {} 与比值才说同一句话。",
                fst::show(summary.fst()),
                fst::show(summary.gap)
            ),
            Lang::En => format!(
                "both samples are fixed, Hs falls to zero, the ceiling becomes one and Gst reaches {}: only at this extreme do the gap of {} and the ratio agree.",
                fst::show(summary.fst()),
                fst::show(summary.gap)
            ),
        };
    }
    match lang {
        Lang::Zh => format!(
            "平均频率差 {}，读起来是\"差了不少\"；Gst 只有 {}，可它的顶也只有 {}——已经走到 {:.0}%。{}",
            fst::show(summary.gap),
            fst::show(summary.fst()),
            fst::show(summary.ceiling()),
            100.0 * summary.share(),
            verdict_text(summary, lang)
        ),
        Lang::En => format!(
            "The mean gap of {} reads as a lot; Gst is only {}, but its ceiling is only {} - {:.0}% of it is used. {}",
            fst::show(summary.gap),
            fst::show(summary.fst()),
            fst::show(summary.ceiling()),
            100.0 * summary.share(),
            verdict_text(summary, lang)
        ),
    }
}

/// Bars and markers the sync system moves or recolours.
#[derive(Component, Clone, Copy)]
pub enum Shape {
    /// The filled part of one sample's bar.
    Fill { row: usize, sample: usize },
    /// The diagonal joining the two samples of one locus.
    Link { row: usize },
    /// The band over the locus under the cursor.
    Cursor,
}

/// Texts the sync system rewrites.
#[derive(Component, Clone, Copy)]
pub enum Part {
    /// The locus label at the left of a row.
    Label { row: usize },
    /// The gap printed for a row.
    Gap { row: usize },
    /// What that row added to the numerator.
    Split { row: usize },
    /// The card's heading.
    CardHead,
    /// The first value column: the two frequencies and their gap.
    CardP1,
    /// Frequency of the second sample.
    CardP2,
    /// Their distance.
    CardGap,
    /// Mean heterozygosity inside.
    CardHs,
    /// Pooled heterozygosity.
    CardHt,
    /// What the split accounts for.
    CardBetween,
    /// The ledger's first total.
    LedgerBetween,
    /// The ledger's second total.
    LedgerPooled,
    /// How many loci are counted.
    Counted,
    /// The division.
    Strip,
    /// The sentence under it.
    Note,
    /// The verdict, only after everything is counted.
    Closing,
}

fn draw(ctx: &mut BuildCtx, state: &State) {
    let board = state.board;
    let font = ctx.font;
    let mono = ctx.mono;
    let lang = ctx.lang;
    let commands = &mut *ctx.commands;
    let count = state.trace.count();

    // Heading and the two column headings.
    commands.spawn((
        Text2d::new(match lang {
            Lang::Zh => "同一个物种，两群，十二个位点",
            Lang::En => "one species, two samples, twelve loci",
        }),
        TextFont {
            font: font.clone().into(),
            font_size: (board.text * 1.15).into(),
            ..default()
        },
        TextColor(theme::TEXT_DIM),
        Anchor::CENTER_LEFT,
        Transform::from_xyz(board.label_x - 4.0, board.head_y, 1.0),
        ViewMarker::Fst,
    ));
    for (x, phrase) in [(board.bar1_x, SAMPLE_ONE), (board.bar2_x, SAMPLE_TWO)] {
        commands.spawn((
            Text2d::new(phrase.get(lang)),
            TextFont {
                font: font.clone().into(),
                font_size: board.small.into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(x, board.axis_y, 1.0),
            ViewMarker::Fst,
        ));
    }
    for (x, phrase, anchor) in [
        (board.gap_x, GAP_HEAD, Anchor::CENTER_RIGHT),
        (board.split_x, SPLIT_HEAD, Anchor::CENTER_RIGHT),
    ] {
        commands.spawn((
            Text2d::new(phrase.get(lang)),
            TextFont {
                font: font.clone().into(),
                font_size: board.small.into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            anchor,
            Transform::from_xyz(x, board.axis_y, 1.0),
            ViewMarker::Fst,
        ));
    }

    // The frequency ruler under each column: zero, half, one.
    for base in [board.bar1_x, board.bar2_x] {
        for (fraction, anchor) in [
            (0.0, Anchor::CENTER_LEFT),
            (0.5, Anchor::CENTER),
            (1.0, Anchor::CENTER_RIGHT),
        ] {
            commands.spawn((
                Text2d::new(format!("{fraction:.1}")),
                TextFont {
                    font: mono.clone().into(),
                    font_size: (board.small * 0.8).into(),
                    ..default()
                },
                TextColor(theme::TEXT_DIM.with_alpha(0.75)),
                anchor,
                Transform::from_xyz(
                    base + board.bar_width * fraction as f32,
                    board.axis_y - 19.0,
                    1.0,
                ),
                ViewMarker::Fst,
            ));
        }
    }

    // The rows: label, two tracks, two fills, the diagonal, and two numbers.
    for row in 1..=count {
        let y = board.row_y(row);
        commands.spawn((
            Text2d::new(format!("L{row:02}")),
            TextFont {
                font: mono.clone().into(),
                font_size: board.small.into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(board.label_x, y, 1.0),
            Part::Label { row },
            ViewMarker::Fst,
        ));
        for (sample, base) in [(0, board.bar1_x), (1, board.bar2_x)] {
            let lift = if sample == 0 { 5.0 } else { -5.0 };
            commands.spawn((
                Sprite {
                    color: theme::TRACK,
                    custom_size: Some(Vec2::new(board.bar_width, 10.0)),
                    ..default()
                },
                Transform::from_xyz(base + board.bar_width / 2.0, y + lift, 0.6),
                ViewMarker::Fst,
            ));
            commands.spawn((
                Sprite {
                    color: theme::GAP.with_alpha(0.55),
                    custom_size: Some(Vec2::new(1.0, 10.0)),
                    ..default()
                },
                Transform::from_xyz(base + 0.5, y + lift, 1.1),
                Shape::Fill { row, sample },
                ViewMarker::Fst,
            ));
        }
        commands.spawn((
            Sprite {
                color: Color::NONE,
                custom_size: Some(Vec2::new(1.0, 1.8)),
                ..default()
            },
            Transform::from_xyz(board.bar1_x, y, 1.2),
            Shape::Link { row },
            ViewMarker::Fst,
        ));
        commands.spawn((
            Text2d::new(String::new()),
            TextFont {
                font: mono.clone().into(),
                font_size: board.small.into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Anchor::CENTER_RIGHT,
            Transform::from_xyz(board.gap_x, y, 1.0),
            Part::Gap { row },
            ViewMarker::Fst,
        ));
        commands.spawn((
            Text2d::new(String::new()),
            TextFont {
                font: mono.clone().into(),
                font_size: board.small.into(),
                ..default()
            },
            TextColor(theme::ACCENT.with_alpha(0.85)),
            Anchor::CENTER_RIGHT,
            Transform::from_xyz(board.split_x, y, 1.0),
            Part::Split { row },
            ViewMarker::Fst,
        ));
    }

    // The band over the locus under the cursor.
    commands.spawn((
        Sprite {
            color: Color::NONE,
            custom_size: Some(Vec2::new(
                board.split_x - board.label_x + 26.0,
                board.row_gap,
            )),
            ..default()
        },
        Transform::from_xyz(
            (board.label_x + board.split_x) / 2.0 - 12.0,
            board.row_y(1),
            0.4,
        ),
        Shape::Cursor,
        ViewMarker::Fst,
    ));

    // The card: heading, six labelled numbers.
    commands.spawn((
        Text2d::new(String::new()),
        TextFont {
            font: font.clone().into(),
            font_size: (board.text * 0.9).into(),
            ..default()
        },
        TextColor(theme::TEXT_SECONDARY),
        Anchor::CENTER_LEFT,
        Transform::from_xyz(board.card_label_x, board.card_head_y, 1.0),
        Part::CardHead,
        ViewMarker::Fst,
    ));
    let labels = [
        (
            CARD_P1,
            board.card_label_x,
            board.card_value_x,
            Part::CardP1,
        ),
        (
            CARD_P2,
            board.card_label_x,
            board.card_value_x,
            Part::CardP2,
        ),
        (
            CARD_GAP,
            board.card_label_x,
            board.card_value_x,
            Part::CardGap,
        ),
        (
            CARD_HS,
            board.card_label2_x,
            board.card_value2_x,
            Part::CardHs,
        ),
        (
            CARD_HT,
            board.card_label2_x,
            board.card_value2_x,
            Part::CardHt,
        ),
        (
            CARD_BETWEEN,
            board.card_label2_x,
            board.card_value2_x,
            Part::CardBetween,
        ),
    ];
    for (index, (phrase, label_x, value_x, part)) in labels.into_iter().enumerate() {
        let column = index % 3;
        let y = board.card_row_y - column as f32 * board.card_row_gap;
        commands.spawn((
            Text2d::new(phrase.get(lang)),
            TextFont {
                font: font.clone().into(),
                font_size: board.small.into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(label_x, y, 1.0),
            ViewMarker::Fst,
        ));
        commands.spawn((
            Text2d::new(String::new()),
            TextFont {
                font: mono.clone().into(),
                font_size: board.text.into(),
                ..default()
            },
            TextColor(theme::TEXT_SECONDARY),
            Anchor::CENTER_RIGHT,
            Transform::from_xyz(value_x, y, 1.0),
            part,
            ViewMarker::Fst,
        ));
    }

    // The ledger: two totals and how many loci are in them.
    commands.spawn((
        Text2d::new(LEDGER_HEAD.get(lang)),
        TextFont {
            font: font.clone().into(),
            font_size: (board.text * 0.9).into(),
            ..default()
        },
        TextColor(theme::TEXT_DIM),
        Anchor::CENTER_LEFT,
        Transform::from_xyz(board.card_label_x, board.ledger_head_y, 1.0),
        ViewMarker::Fst,
    ));
    for (index, (phrase, part)) in [
        (LEDGER_BETWEEN, Part::LedgerBetween),
        (LEDGER_POOLED, Part::LedgerPooled),
    ]
    .into_iter()
    .enumerate()
    {
        let y = board.ledger_row_y - index as f32 * 30.0;
        commands.spawn((
            Text2d::new(phrase.get(lang)),
            TextFont {
                font: font.clone().into(),
                font_size: board.small.into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(board.card_label_x, y, 1.0),
            ViewMarker::Fst,
        ));
        commands.spawn((
            Text2d::new(String::new()),
            TextFont {
                font: mono.clone().into(),
                font_size: board.text.into(),
                ..default()
            },
            TextColor(theme::TEXT),
            Anchor::CENTER_RIGHT,
            Transform::from_xyz(board.card_value_x, y, 1.0),
            part,
            ViewMarker::Fst,
        ));
    }
    commands.spawn((
        Text2d::new(String::new()),
        TextFont {
            font: font.clone().into(),
            font_size: board.small.into(),
            ..default()
        },
        TextColor(theme::TEXT_DIM),
        Anchor::CENTER_LEFT,
        Transform::from_xyz(board.card_label_x, board.count_y, 1.0),
        Part::Counted,
        ViewMarker::Fst,
    ));

    // The division, its note, and the closing line.
    for (part, y, size, color) in [
        (
            Part::Strip,
            board.strip_y,
            board.text * 1.08,
            theme::TEXT_SECONDARY,
        ),
        (Part::Note, board.note_y, board.text, theme::TEXT_DIM),
        (Part::Closing, board.closing_y, board.text, theme::TEXT_DIM),
    ] {
        commands.spawn((
            Text2d::new(String::new()),
            TextFont {
                font: font.clone().into(),
                font_size: size.into(),
                ..default()
            },
            TextColor(color),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(board.label_x - 4.0, y, 1.0),
            part,
            ViewMarker::Fst,
        ));
    }
}

/// Grows the bars, moves the diagonals and fills the card as the replay runs.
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
    let lang = loc.lang;

    for (shape, mut sprite, mut transform) in &mut shapes {
        match *shape {
            Shape::Fill { row, sample } => {
                let locus = trace.locus(row - 1);
                let frequency = if sample == 0 { locus.p1() } else { locus.p2() };
                let width = (board.bar_width * frequency as f32).max(1.0);
                sprite.custom_size = Some(Vec2::new(width, 10.0));
                let base = if sample == 0 {
                    board.bar1_x
                } else {
                    board.bar2_x
                };
                transform.translation.x = base + width / 2.0;
                let walked = row <= step.walked;
                sprite.color = if walked {
                    if sample == 0 {
                        theme::ACCENT
                    } else {
                        theme::WARM
                    }
                } else {
                    theme::GAP.with_alpha(0.55)
                };
            }
            Shape::Link { row } => {
                let locus = trace.locus(row - 1);
                let a = Vec2::new(board.bar_end(0, locus.p1()), board.row_y(row) + 5.0);
                let b = Vec2::new(board.bar_end(1, locus.p2()), board.row_y(row) - 5.0);
                let length = a.distance(b);
                let angle = (b.y - a.y).atan2(b.x - a.x);
                transform.translation =
                    Vec3::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0, 1.2);
                transform.rotation = Quat::from_rotation_z(angle);
                sprite.custom_size = Some(Vec2::new(length, 1.8));
                sprite.color = if row <= step.walked {
                    theme::GAP
                } else {
                    theme::GAP.with_alpha(0.35)
                };
            }
            Shape::Cursor => {
                if let Some(index) = step.locus {
                    transform.translation.y = board.row_y(index + 1);
                    sprite.color = theme::ACCENT.with_alpha(0.09);
                } else {
                    sprite.color = Color::NONE;
                }
            }
        }
    }

    let values = card_values(trace, tick);
    for (part, mut text, mut color) in &mut parts {
        match *part {
            Part::Label { row } => {
                color.0 = if step.locus == Some(row - 1) {
                    theme::TEXT
                } else if row <= step.walked {
                    theme::TEXT_SECONDARY
                } else {
                    theme::TEXT_DIM
                };
            }
            Part::Gap { row } => {
                let wanted = fst::show(trace.locus(row - 1).gap());
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = if step.locus == Some(row - 1) {
                    theme::TEXT
                } else {
                    theme::TEXT_DIM
                };
            }
            Part::Split { row } => {
                let wanted = if row <= step.walked {
                    format!("+{}", fst::show(trace.locus(row - 1).between()))
                } else {
                    String::new()
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = if step.locus == Some(row - 1) {
                    theme::ACCENT
                } else {
                    theme::ACCENT.with_alpha(0.7)
                };
            }
            Part::CardHead => {
                let wanted = card_head(trace, tick, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::CardP1 => set_value(&mut text.0, &values[0]),
            Part::CardP2 => set_value(&mut text.0, &values[1]),
            Part::CardGap => {
                set_value(&mut text.0, &values[2]);
                color.0 = theme::TEXT;
            }
            Part::CardHs => set_value(&mut text.0, &values[3]),
            Part::CardHt => set_value(&mut text.0, &values[4]),
            Part::CardBetween => {
                set_value(&mut text.0, &values[5]);
                color.0 = theme::ACCENT;
            }
            Part::LedgerBetween => {
                set_value(&mut text.0, &fst::show(step.between));
                color.0 = theme::ACCENT;
            }
            Part::LedgerPooled => set_value(&mut text.0, &fst::show(step.pooled)),
            Part::Counted => {
                let wanted = format!(
                    "{} {}/{}",
                    STAT_COUNTED.get(lang),
                    step.walked,
                    trace.count()
                );
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Strip => {
                let wanted = strip_text(trace, tick, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Note => {
                let wanted = note_text(trace, tick, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Closing => {
                let wanted = if stage == Stage::Report {
                    closing_line(trace, lang)
                } else {
                    String::new()
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = if stage == Stage::Report {
                    theme::TEXT_SECONDARY
                } else {
                    theme::TEXT_DIM
                };
            }
        }
    }
}

/// Writes `value` into `slot` only when it changed, so the text layout is not
/// rebuilt on every tick.
fn set_value(slot: &mut String, value: &str) {
    if slot != value {
        slot.clear();
        slot.push_str(value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use helixplay_core::fst::EXAMPLES;

    fn state(index: usize) -> State {
        let mut state = State::new(&Options::default());
        state.index = index;
        state.rebuild();
        state
    }

    #[test]
    fn the_card_follows_the_cursor_and_keeps_the_last_locus() {
        let state = state(0);
        let trace = &state.trace;
        assert_eq!(card_locus(trace, 0), None);
        assert_eq!(card_locus(trace, 3), Some(2));
        assert_eq!(card_locus(trace, 12), Some(11));
        // The division and the report belong to no row, so the card keeps the
        // last one instead of going blank under the reader's eyes.
        assert_eq!(card_locus(trace, 13), Some(11));
        assert_eq!(card_locus(trace, 14), Some(11));
        let values = card_values(trace, 3);
        assert_eq!(values[0], "0.7");
        assert_eq!(values[1], "0.4");
        assert_eq!(values[3], "0.45");
        assert_eq!(card_values(trace, 0)[0], "");
    }

    #[test]
    fn the_card_heading_says_where_the_walk_is() {
        let state = state(0);
        let trace = &state.trace;
        assert_eq!(card_head(trace, 0, Lang::Zh), "还没开始数");
        assert!(card_head(trace, 1, Lang::Zh).contains("第 1 个位点"));
        assert!(card_head(trace, 13, Lang::Zh).contains("12 个位点都数完了"));
    }

    #[test]
    fn every_tick_has_a_line_and_a_note() {
        for (index, example) in EXAMPLES.iter().enumerate() {
            let state = state(index);
            for tick in 0..state.trace.timeline_len() {
                for lang in [Lang::Zh, Lang::En] {
                    assert!(
                        !state.narration(tick, lang).trim().is_empty(),
                        "{}: narration {tick} in {lang:?}",
                        example.id
                    );
                    assert!(
                        !strip_text(&state.trace, tick, lang).trim().is_empty(),
                        "{}: strip {tick} in {lang:?}",
                        example.id
                    );
                    assert!(
                        !note_text(&state.trace, tick, lang).trim().is_empty(),
                        "{}: note {tick} in {lang:?}",
                        example.id
                    );
                    assert!(
                        !card_head(&state.trace, tick, lang).trim().is_empty(),
                        "{}: card head {tick} in {lang:?}",
                        example.id
                    );
                }
            }
        }
    }

    #[test]
    fn the_closing_line_waits_for_the_report() {
        let state = state(0);
        let last = state.trace.timeline_len() - 1;
        for tick in 0..last {
            let stage = state.trace.stage(tick);
            assert_ne!(stage, Stage::Report);
        }
        let closing = closing_line(&state.trace, Lang::Zh);
        assert!(closing.contains("0.14"), "{closing}");
        assert!(closing.contains("0.43"), "{closing}");
        assert!(closing.contains("34%"), "{closing}");
    }

    #[test]
    fn the_two_datasets_end_differently() {
        let first = closing_line(&state(0).trace, Lang::Zh);
        let second = closing_line(&state(1).trace, Lang::Zh);
        assert_ne!(first, second);
        assert!(second.contains("各自固定"), "{second}");
        assert!(second.contains("平均差 1.0"), "{second}");
    }

    #[test]
    fn the_phases_follow_the_stages() {
        let state = state(0);
        assert_eq!(state.phase(0), Phase::Test);
        assert_eq!(state.phase(1), Phase::Tally);
        assert_eq!(state.phase(12), Phase::Tally);
        assert_eq!(state.phase(13), Phase::Ratio);
        assert_eq!(state.phase(14), Phase::Test);
    }

    #[test]
    fn the_statistics_count_loci_and_the_ratio() {
        let state = state(0);
        let rows = state.stats(0, Lang::Zh);
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0], "位点 12");
        assert_eq!(rows[1], "每群 10");
        assert_eq!(rows[2], "平均差 0.35");
        assert_eq!(rows[3], "已数 0/12");
        let end = state.stats(14, Lang::Zh);
        assert_eq!(end[3], "Gst 0.14");
    }

    #[test]
    fn the_bands_sit_on_their_rows() {
        let board = Board::compute(Vec2::new(1600.0, 900.0));
        assert!(board.row_y(1) > board.row_y(2));
        assert!((board.row_y(1) - board.top_y).abs() < 1e-6);
        // A bar at frequency one ends exactly at the track's end.
        assert!((board.bar_end(0, 1.0) - (board.bar1_x + board.bar_width)).abs() < 1e-6);
        assert!((board.bar_end(1, 0.0) - board.bar2_x).abs() < 1e-6);
    }

    #[test]
    fn the_rows_are_all_inside_the_frame() {
        let board = Board::compute(Vec2::new(1600.0, 900.0));
        // The last row sits above the division line, and the first below the
        // column headings.
        assert!(board.row_y(12) > board.strip_y);
        assert!(board.row_y(1) < board.axis_y);
        assert!(board.row_y(12) - board.row_gap / 2.0 > board.note_y);
    }
}
