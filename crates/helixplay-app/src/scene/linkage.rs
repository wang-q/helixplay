//! Linkage: three loci on one chromosome, a hundred gametes, and the arithmetic
//! that stops two recombination fractions from being added.
//!
//! The top half is the chromosome: two intervals, and one diamond per crossover
//! in ten gametes, so the section that recombines more often carries more
//! diamonds. Under it sit the four gamete classes, each drawn as two segments -
//! the left interval and the right one - coloured wherever a crossover fell.
//!
//! The right half is the derivation, one line per tick: the two fractions, the
//! sum that exceeds one half, the outer count with the doubles taken out twice,
//! the same answer through Haldane's map, and the LOD that says whether the
//! sample is worth those decimals.

use std::any::Any;

use bevy::prelude::*;
use bevy::sprite::Anchor;
use helixplay_core::linkage::{
    self, BOTH, Example, FIRST_ONLY, PARENTAL, SECOND_ONLY, Stage,
};

use crate::cli::Options;
use crate::loc::{Lang, Loc, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Category, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::theme;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Linkage,
    name: Phrase::new("连锁与重组", "Linkage"),
    subtitle: Phrase::new("两个位点之间隔多远", "how far apart two loci sit"),
    tagline: Phrase::new(
        "重组率不能相加，距离可以",
        "recombination fractions do not add up; distances do",
    ),
    sheet: crate::layout::Sheet::Stage,
    category: Category::Population,
    aliases: &["linkage", "recombination", "haldane", "lod", "chiasma"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// The four gamete classes, in the order the counts land.
const CLASS_NAMES: [Phrase; 4] = [
    Phrase::new("非重组", "parental"),
    Phrase::new("左段重组", "left only"),
    Phrase::new("右段重组", "right only"),
    Phrase::new("双交换", "both"),
];

/// Labels over the chromosome and the derivation.
const LOCUS_NAMES: [&str; 3] = ["A", "B", "C"];
const FIRST_INTERVAL: Phrase = Phrase::new("区间一", "interval 1");
const SECOND_INTERVAL: Phrase = Phrase::new("区间二", "interval 2");
const STEP_HEAD: Phrase = Phrase::new("算下来", "the arithmetic");
const STAT_GAMETES: Phrase = Phrase::new("配子", "gametes");

const HANDOUT_1: Phrase = Phrase::new(
    "同一条染色体上的两个位点，在减数分裂里会被拆开，拆开多少就是重组率。前面几屏量的是两群、两物种差多少，这一屏量同一条染色体上两个位置隔多远。",
    "Two loci on one chromosome come apart during meiosis, and how often they do is the recombination fraction. Earlier screens measured how far apart two species sit; this one measures the distance between two positions on one chromosome.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "显而易见：两段各 0.30，合起来 0.60。可重组率是概率，天花板是 1/2，0.60 不可能是它——两段里各有一次交叉时，两头的组合又回到原样了。",
    "The obvious sum: each interval recombines at 0.30, so the pair recombines at 0.60. But theta is a probability with a ceiling of one half, and 0.60 cannot be one: a crossover in each interval puts the two ends back where they started.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "扣掉双交换要扣两次：一次因为它在两段里各被数了一回，一次因为它把两头还原了。Haldane 把重组率换成平均交叉次数再相加，走回来是同一个 0.42。",
    "The doubles have to come out twice: once because each was counted in both intervals, once because a double restores the outer pair. Haldane turns theta into crossovers, adds those, and walks back to the same 0.42.",
);

/// Where the chromosome, the four rows and the derivation sit.
#[derive(Clone, Copy)]
pub struct Board {
    /// Left edge of the row labels and the heading.
    pub label_x: f32,
    /// Height of the heading.
    pub head_y: f32,
    /// Height of the chromosome bar.
    pub chrome_y: f32,
    /// Left end of the chromosome.
    pub chrome_left: f32,
    /// Right end of the chromosome.
    pub chrome_right: f32,
    /// Height of the locus letters.
    pub locus_y: f32,
    /// Height of the two interval labels.
    pub interval_y: f32,
    /// Left end of a gamete glyph.
    pub glyph_left: f32,
    /// Width of one interval of a gamete glyph.
    pub glyph_width: f32,
    /// Centre of the first gamete row.
    pub row_top: f32,
    /// Distance between rows.
    pub row_gap: f32,
    /// Right edge of the counts.
    pub count_x: f32,
    /// Left edge of the derivation.
    pub step_x: f32,
    /// Height of the derivation's first line.
    pub step_top: f32,
    /// Distance between derivation lines.
    pub step_gap: f32,
    /// Height of the commentary line.
    pub strip_y: f32,
    /// Height of the line under it.
    pub note_y: f32,
    /// Height of the closing line.
    pub closing_y: f32,
    /// Font size for values.
    pub text: f32,
    /// Font size for labels.
    pub small: f32,
}

impl Board {
    /// Places the chromosome, the rows and the lines under them.
    pub fn compute(_window: Vec2) -> Self {
        Self {
            label_x: -770.0,
            head_y: 330.0,
            chrome_y: 250.0,
            chrome_left: -760.0,
            chrome_right: -220.0,
            locus_y: 278.0,
            interval_y: 210.0,
            glyph_left: -660.0,
            glyph_width: 128.0,
            row_top: 142.0,
            row_gap: 50.0,
            count_x: -350.0,
            step_x: 20.0,
            step_top: 250.0,
            step_gap: 44.0,
            strip_y: -90.0,
            note_y: -150.0,
            closing_y: -215.0,
            text: 20.0,
            small: 15.0,
        }
    }

    /// Centre of a gamete row.
    pub fn row_y(&self, index: usize) -> f32 {
        self.row_top - index as f32 * self.row_gap
    }

    /// Centre of a locus on the chromosome.
    pub fn locus_x(&self, index: usize) -> f32 {
        let span = self.chrome_right - self.chrome_left;
        self.chrome_left + span * index as f32 / 2.0
    }

    /// Height of a derivation line.
    pub fn step_y(&self, line: usize) -> f32 {
        self.step_top - line as f32 * self.step_gap
    }

    /// Centre of the left end of interval `index` of a gamete glyph.
    pub fn segment_x(&self, index: usize) -> f32 {
        self.glyph_left + self.glyph_width * (index as f32 + 0.5)
    }
}

/// Which example is on screen and what the walk has made of it.
pub struct State {
    index: usize,
    trace: linkage::Trace,
    board: Board,
    window: Vec2,
    revision: u64,
}

impl State {
    /// Opens on the two intervals that add up to more than one half.
    pub fn new(_options: &Options) -> Self {
        let index = 0;
        let trace = linkage::trace(linkage::EXAMPLES[index]);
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
        linkage::EXAMPLES[self.index]
    }

    /// Rebuilds the run after the example changed.
    fn rebuild(&mut self) {
        self.trace = linkage::trace(self.example());
        self.board = Board::compute(self.window);
        self.revision += 1;
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Linkage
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
            Stage::Count => Phase::Count,
            Stage::Estimate => Phase::Ratio,
            Stage::Convert => Phase::Convert,
        }
    }

    fn stats(&self, _tick: usize, lang: Lang) -> Vec<String> {
        let trace = &self.trace;
        vec![
            format!("{} {}", STAT_GAMETES.get(lang), trace.example.total()),
            format!(
                "{} {}",
                Phrase::new("区间一", "first").get(lang),
                linkage::fixed(trace.theta_first())
            ),
            format!(
                "{} {}",
                Phrase::new("区间二", "second").get(lang),
                linkage::fixed(trace.theta_second())
            ),
            format!(
                "{} {}",
                Phrase::new("LOD", "LOD").get(lang),
                linkage::show(trace.lod())
            ),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let trace = &self.trace;
        let step = trace.step(tick);
        let example = self.example();
        match trace.stage(tick) {
            Stage::Ask => match lang {
                Lang::Zh => example.question.to_owned(),
                Lang::En => example.question_en.to_owned(),
            },
            Stage::Count => {
                let class = step.class.unwrap_or(0);
                match lang {
                    Lang::Zh => format!(
                        "{}：{} 个配子。两段里有没有交叉，决定这个配子落在哪一类。",
                        CLASS_NAMES[class].get(lang),
                        trace.class(class)
                    ),
                    Lang::En => format!(
                        "{}: {} gametes. Which intervals carry a crossover is what sorts a gamete into a class.",
                        CLASS_NAMES[class].get(lang),
                        trace.class(class)
                    ),
                }
            }
            Stage::Estimate => {
                let which = step.estimate.unwrap_or(0);
                match (which, lang) {
                    (0, Lang::Zh) => format!(
                        "区间一：单交换 {} 加上双交换 {}，一共 {}，除以 {} 是 {}。",
                        trace.class(FIRST_ONLY),
                        trace.class(BOTH),
                        trace.recombinant_first(),
                        trace.example.total(),
                        linkage::fixed(trace.theta_first())
                    ),
                    (0, Lang::En) => format!(
                        "interval one: {} singles plus {} doubles is {} of {}, so {}.",
                        trace.class(FIRST_ONLY),
                        trace.class(BOTH),
                        trace.recombinant_first(),
                        trace.example.total(),
                        linkage::fixed(trace.theta_first())
                    ),
                    (1, Lang::Zh) => format!(
                        "区间二同理，两段相加是 {}——按加法该得这个数，可重组率不是这么加的。",
                        linkage::fixed(trace.naive())
                    ),
                    (1, Lang::En) => format!(
                        "the same for interval two, and the sum is {} - which is what adding gives, but a recombination fraction is not added that way.",
                        linkage::fixed(trace.naive())
                    ),
                    (_, Lang::Zh) => format!(
                        "A–C 直接数：两段各脏一次的配子有 {} 个，重组率 {}，正好是两段之和减去两次双交换。",
                        trace.recombinant_outer(),
                        linkage::fixed(trace.theta_outer())
                    ),
                    (_, Lang::En) => format!(
                        "counting A-C directly: {} gametes differ in exactly one interval, so {} - the sum minus the doubles twice.",
                        trace.recombinant_outer(),
                        linkage::fixed(trace.theta_outer())
                    ),
                }
            }
            Stage::Convert => match step.convert.unwrap_or(0) {
                0 => match lang {
                    Lang::Zh => format!(
                        "换成平均交叉次数：两段各 {}，合起来 {}，再换回来还是 {}。",
                        linkage::fixed(linkage::Trace::distance(trace.theta_first())),
                        linkage::fixed(trace.distance_sum()),
                        linkage::fixed(trace.theta_mapped())
                    ),
                    Lang::En => format!(
                        "into crossovers: {} each, {} together, and back again to {}.",
                        linkage::fixed(linkage::Trace::distance(trace.theta_first())),
                        linkage::fixed(trace.distance_sum()),
                        linkage::fixed(trace.theta_mapped())
                    ),
                },
                _ => match lang {
                    Lang::Zh => format!(
                        "这份数据值多少：LOD {}，过 3 那条线，一个家系勉强够说连锁。",
                        linkage::show(trace.lod())
                    ),
                    Lang::En => format!(
                        "what the sample is worth: a LOD of {}, over the line at 3 - one family barely carries the claim.",
                        linkage::show(trace.lod())
                    ),
                },
            },
            Stage::Report => report_text(trace, lang),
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
        self.index = (self.index + 1) % linkage::EXAMPLES.len();
        self.rebuild();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = linkage::EXAMPLES.iter().position(|entry| entry.id == id)
        else {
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

/// How far the derivation has got: one step per revealed line.
fn progress(trace: &linkage::Trace, tick: usize) -> usize {
    match trace.stage(tick) {
        Stage::Ask | Stage::Count => 0,
        Stage::Estimate => 1 + trace.step(tick).estimate.unwrap_or(0),
        Stage::Convert => 4 + trace.step(tick).convert.unwrap_or(0),
        Stage::Report => 6,
    }
}

/// One line of the derivation, empty until its step arrives.
fn step_text(trace: &linkage::Trace, tick: usize, line: usize, lang: Lang) -> String {
    const NEEDED: [usize; 6] = [1, 2, 2, 3, 4, 5];
    if progress(trace, tick) < NEEDED[line] {
        return String::new();
    }
    let total = trace.example.total();
    let first = trace.recombinant_first();
    let second = trace.recombinant_second();
    let first_only = trace.class(FIRST_ONLY);
    let second_only = trace.class(SECOND_ONLY);
    let doubles = trace.class(BOTH);
    match (line, lang) {
        (0, Lang::Zh) => format!(
            "区间一的重组率 = ({first} + {doubles}) / {total} = {}",
            linkage::fixed(trace.theta_first())
        ),
        (0, Lang::En) => format!(
            "interval 1: ({first} + {doubles}) / {total} = {}",
            linkage::fixed(trace.theta_first())
        ),
        (1, Lang::Zh) => format!(
            "区间二的重组率 = ({second} + {doubles}) / {total} = {}",
            linkage::fixed(trace.theta_second())
        ),
        (1, Lang::En) => format!(
            "interval 2: ({second} + {doubles}) / {total} = {}",
            linkage::fixed(trace.theta_second())
        ),
        (2, Lang::Zh) if trace.naive() > 0.5 => format!(
            "两段相加 = {}，越过 1/2 的天花板",
            linkage::fixed(trace.naive())
        ),
        (2, Lang::En) if trace.naive() > 0.5 => format!(
            "adding them = {}, past the ceiling of one half",
            linkage::fixed(trace.naive())
        ),
        (2, Lang::Zh) => format!(
            "两段相加 = {}，没越过天花板，可加法本身就不对",
            linkage::fixed(trace.naive())
        ),
        (2, Lang::En) => format!(
            "adding them = {}, under the ceiling but still the wrong sum",
            linkage::fixed(trace.naive())
        ),
        (3, Lang::Zh) => format!(
            "A–C 直接数 = ({first_only} + {second_only}) / {total} = {}，即相加再减两次 {doubles}/{total}",
            linkage::fixed(trace.theta_outer())
        ),
        (3, Lang::En) => format!(
            "A-C counted directly = ({first_only} + {second_only}) / {total} = {}, the sum minus twice {doubles}/{total}",
            linkage::fixed(trace.theta_outer())
        ),
        (4, Lang::Zh) => format!(
            "Haldane {} + {} = {} 摩根，换回 {}",
            linkage::fixed(linkage::Trace::distance(trace.theta_first())),
            linkage::fixed(linkage::Trace::distance(trace.theta_second())),
            linkage::fixed(trace.distance_sum()),
            linkage::fixed(trace.theta_mapped())
        ),
        (4, Lang::En) => format!(
            "Haldane {} + {} = {} morgan, back to {}",
            linkage::fixed(linkage::Trace::distance(trace.theta_first())),
            linkage::fixed(linkage::Trace::distance(trace.theta_second())),
            linkage::fixed(trace.distance_sum()),
            linkage::fixed(trace.theta_mapped())
        ),
        (5, Lang::Zh) => {
            format!("LOD = {}（过 3 才算连锁）", linkage::show(trace.lod()))
        }
        (5, Lang::En) => format!("LOD = {} (3 is the line)", linkage::show(trace.lod())),
        _ => String::new(),
    }
}

/// The commentary under the derivation: why this step is the one it is.
fn strip_text(trace: &linkage::Trace, tick: usize, lang: Lang) -> String {
    match trace.stage(tick) {
        Stage::Ask => match lang {
            Lang::Zh => "三个位点、两个区间、一百个配子：先看它们怎么分类".to_owned(),
            Lang::En => "three loci, two intervals, a hundred gametes: first the classes".to_owned(),
        },
        Stage::Count => match lang {
            Lang::Zh => "哪一段里发生了交叉，这一段就算重组；两段都有的就是双交换".to_owned(),
            Lang::En => "a crossover in an interval makes that interval recombinant; both intervals makes it a double".to_owned(),
        },
        Stage::Estimate => match lang {
            Lang::Zh => "重组率是概率，天花板 1/2：到了 1/2 就与随便两个位点没有区别".to_owned(),
            Lang::En => "a recombination fraction has a ceiling of one half: there it is no better than two random loci".to_owned(),
        },
        Stage::Convert => match lang {
            Lang::Zh => "距离能加、重组率不能加，这是同一个事实的两面".to_owned(),
            Lang::En => "distances add and fractions do not: one fact seen from two sides".to_owned(),
        },
        Stage::Report => match lang {
            Lang::Zh => format!(
                "{} 与 {} 差的就是那 {} 个双交换：{:.3}",
                linkage::fixed(trace.naive()),
                linkage::fixed(trace.theta_outer()),
                trace.class(BOTH),
                trace.naive() - trace.theta_outer()
            ),
            Lang::En => format!(
                "the gap between {} and {} is exactly the {} doubles: {:.3}",
                linkage::fixed(trace.naive()),
                linkage::fixed(trace.theta_outer()),
                trace.class(BOTH),
                trace.naive() - trace.theta_outer()
            ),
        },
    }
}

/// The one thing worth saying under the commentary.
fn note_text(trace: &linkage::Trace, tick: usize, lang: Lang) -> String {
    match trace.stage(tick) {
        Stage::Ask => match lang {
            Lang::Zh => "两根染色体里的每一根都可能被拆开，拆在哪一段就是哪一段重组".to_owned(),
            Lang::En => "either chromosome may be cut, and where it is cut decides which interval recombines".to_owned(),
        },
        Stage::Count => match lang {
            Lang::Zh => "菱形是每十个配子里的交叉数，与左边那一列数对得上".to_owned(),
            Lang::En => "each diamond is a crossover per ten gametes, matching the column on the left".to_owned(),
        },
        Stage::Estimate => match lang {
            Lang::Zh => "双交换在两段里各被数了一次，所以它出现两次就要扣两次".to_owned(),
            Lang::En => "a double is counted once in each interval, so it comes out twice".to_owned(),
        },
        Stage::Convert => match lang {
            Lang::Zh => "无干扰假设下交叉按 Poisson 分布，映射函数才能写成一条对数".to_owned(),
            Lang::En => "without interference crossovers are Poisson, which is what makes the map a logarithm".to_owned(),
        },
        Stage::Report => match lang {
            Lang::Zh => "LOD 只问这份数据够不够说连锁；重组率越小，同样多配子读得越准".to_owned(),
            Lang::En => "the LOD asks whether this much data carries the claim; the smaller theta is, the sharper it reads".to_owned(),
        },
    }
}

/// What the report is about: one number was impossible, the other has two
/// routes to it.
fn report_text(trace: &linkage::Trace, lang: Lang) -> String {
    if trace.naive() > 0.5 {
        match lang {
            Lang::Zh => format!(
                "A–C 那个数，直接数与 Haldane 换算各给一次，都落在 {}；加起来得到的 {} 没人认。",
                linkage::fixed(trace.theta_mapped()),
                linkage::fixed(trace.naive())
            ),
            Lang::En => format!(
                "counting and Haldane's map both land on {}, while the sum of {} is a number no recombination fraction can take.",
                linkage::fixed(trace.theta_mapped()),
                linkage::fixed(trace.naive())
            ),
        }
    } else {
        match lang {
            Lang::Zh => format!(
                "加起来得 {}，直接数与 Haldane 换算都落在 {}——差的就是那 {} 个双交换。",
                linkage::fixed(trace.naive()),
                linkage::fixed(trace.theta_mapped()),
                trace.class(BOTH)
            ),
            Lang::En => format!(
                "the sum gives {}, while counting and Haldane's map both land on {} - the gap is exactly the {} doubles.",
                linkage::fixed(trace.naive()),
                linkage::fixed(trace.theta_mapped()),
                trace.class(BOTH)
            ),
        }
    }
}

/// The last line: the two answers, and which one is a fraction.
fn closing_text(trace: &linkage::Trace, lang: Lang) -> String {
    let naive_impossible = trace.naive() > 0.5;
    match (naive_impossible, lang) {
        (true, Lang::Zh) => format!(
            "两段各 {}，加起来 {} 不可能，A–C 是 {}；Haldane 走一趟也是 {}，LOD {}。",
            linkage::fixed(trace.theta_first()),
            linkage::fixed(trace.naive()),
            linkage::fixed(trace.theta_outer()),
            linkage::fixed(trace.theta_mapped()),
            linkage::show(trace.lod())
        ),
        (false, Lang::Zh) => format!(
            "两段各 {}，加起来 {} 比 A–C 的 {} 多算了双交换；Haldane 走一趟也是 {}，LOD {}。",
            linkage::fixed(trace.theta_first()),
            linkage::fixed(trace.naive()),
            linkage::fixed(trace.theta_outer()),
            linkage::fixed(trace.theta_mapped()),
            linkage::show(trace.lod())
        ),
        (true, Lang::En) => format!(
            "each interval sits at {}, their sum of {} is impossible, and A-C is {}; Haldane's route agrees at {}, with a LOD of {}.",
            linkage::fixed(trace.theta_first()),
            linkage::fixed(trace.naive()),
            linkage::fixed(trace.theta_outer()),
            linkage::fixed(trace.theta_mapped()),
            linkage::show(trace.lod())
        ),
        (false, Lang::En) => format!(
            "each interval sits at {}, and their sum of {} counts the doubles into {} twice; Haldane's route agrees at {}, with a LOD of {}.",
            linkage::fixed(trace.theta_first()),
            linkage::fixed(trace.naive()),
            linkage::fixed(trace.theta_outer()),
            linkage::fixed(trace.theta_mapped()),
            linkage::show(trace.lod())
        ),
    }
}

/// Bars and markers the sync system moves or recolours.
#[derive(Component, Clone, Copy)]
pub enum Shape {
    /// One interval of a gamete glyph.
    Segment { class: usize, interval: usize },
    /// One diamond on the chromosome: a crossover per ten gametes.
    Mark { interval: usize },
    /// The stretch of chromosome an estimate is about.
    Stretch { interval: usize },
    /// The band over the class under the cursor.
    Cursor,
}

/// Texts the sync system rewrites.
#[derive(Component, Clone, Copy)]
pub enum Part {
    /// The name of a class.
    Label { class: usize },
    /// Its count.
    Count { class: usize },
    /// One line of the derivation.
    Step { line: usize },
    /// The commentary.
    Strip,
    /// The sentence under it.
    Note,
    /// The report, only on the last tick.
    Closing,
}

/// How many diamonds an interval of `theta` carries: one per ten gametes.
fn marks(theta: f64) -> usize {
    ((theta * 10.0).round() as usize).clamp(1, 9)
}

fn draw(ctx: &mut BuildCtx, state: &State) {
    let board = state.board;
    let font = ctx.font;
    let mono = ctx.mono;
    let lang = ctx.lang;
    let commands = &mut *ctx.commands;
    let trace = &state.trace;

    commands.spawn((
        Text2d::new(match lang {
            Lang::Zh => "一条染色体，三个位点",
            Lang::En => "one chromosome, three loci",
        }),
        TextFont {
            font: font.clone().into(),
            font_size: (board.text * 1.15).into(),
            ..default()
        },
        TextColor(theme::TEXT_DIM),
        Anchor::CENTER_LEFT,
        Transform::from_xyz(board.label_x - 4.0, board.head_y, 1.0),
        ViewMarker::Linkage,
    ));

    // The chromosome and its three loci.
    let span = board.chrome_right - board.chrome_left;
    commands.spawn((
        Sprite {
            color: theme::GAP.with_alpha(0.45),
            custom_size: Some(Vec2::new(span, 8.0)),
            ..default()
        },
        Transform::from_xyz(board.chrome_left + span / 2.0, board.chrome_y, 0.5),
        ViewMarker::Linkage,
    ));
    for (index, name) in LOCUS_NAMES.iter().enumerate() {
        let x = board.locus_x(index);
        commands.spawn((
            Text2d::new(*name),
            TextFont {
                font: mono.clone().into(),
                font_size: (board.text * 1.1).into(),
                ..default()
            },
            TextColor(theme::TEXT_SECONDARY),
            Anchor::CENTER,
            Transform::from_xyz(x, board.locus_y, 1.0),
            ViewMarker::Linkage,
        ));
        commands.spawn((
            Sprite {
                color: theme::TEXT_SECONDARY,
                custom_size: Some(Vec2::new(2.0, 18.0)),
                ..default()
            },
            Transform::from_xyz(x, board.chrome_y, 1.0),
            ViewMarker::Linkage,
        ));
    }
    for index in 0..2 {
        let phrase = if index == 0 {
            FIRST_INTERVAL
        } else {
            SECOND_INTERVAL
        };
        commands.spawn((
            Text2d::new(phrase.get(lang)),
            TextFont {
                font: font.clone().into(),
                font_size: board.small.into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Anchor::CENTER,
            Transform::from_xyz(
                (board.locus_x(index) + board.locus_x(index + 1)) / 2.0,
                board.interval_y,
                1.0,
            ),
            ViewMarker::Linkage,
        ));
        commands.spawn((
            Sprite {
                color: Color::NONE,
                custom_size: Some(Vec2::new(
                    board.locus_x(index + 1) - board.locus_x(index),
                    26.0,
                )),
                ..default()
            },
            Transform::from_xyz(
                (board.locus_x(index) + board.locus_x(index + 1)) / 2.0,
                board.chrome_y,
                0.3,
            ),
            Shape::Stretch { interval: index },
            ViewMarker::Linkage,
        ));
        // One diamond per crossover in ten gametes, spread across the stretch.
        let theta = if index == 0 {
            trace.theta_first()
        } else {
            trace.theta_second()
        };
        for mark in 0..marks(theta) {
            let fraction = (mark as f32 + 0.5) / marks(theta) as f32;
            let x = board.locus_x(index)
                + (board.locus_x(index + 1) - board.locus_x(index)) * fraction;
            commands.spawn((
                Sprite {
                    color: theme::WARM.with_alpha(0.85),
                    custom_size: Some(Vec2::new(11.0, 11.0)),
                    ..default()
                },
                Transform::from_xyz(x, board.chrome_y + 18.0, 1.1)
                    .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)),
                Shape::Mark { interval: index },
                ViewMarker::Linkage,
            ));
        }
    }

    // The four gamete classes: a label, a two-segment glyph, a count.
    for (class, name) in CLASS_NAMES.iter().enumerate() {
        let y = board.row_y(class);
        commands.spawn((
            Text2d::new(name.get(lang)),
            TextFont {
                font: font.clone().into(),
                font_size: board.small.into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(board.label_x, y, 1.0),
            Part::Label { class },
            ViewMarker::Linkage,
        ));
        for interval in 0..2 {
            commands.spawn((
                Sprite {
                    color: theme::GAP.with_alpha(0.35),
                    custom_size: Some(Vec2::new(board.glyph_width - 6.0, 9.0)),
                    ..default()
                },
                Transform::from_xyz(board.segment_x(interval), y, 0.8),
                Shape::Segment { class, interval },
                ViewMarker::Linkage,
            ));
        }
        commands.spawn((
            Text2d::new(String::new()),
            TextFont {
                font: mono.clone().into(),
                font_size: board.text.into(),
                ..default()
            },
            TextColor(theme::TEXT_SECONDARY),
            Anchor::CENTER_RIGHT,
            Transform::from_xyz(board.count_x, y, 1.0),
            Part::Count { class },
            ViewMarker::Linkage,
        ));
    }

    // The band over the class under the cursor.
    commands.spawn((
        Sprite {
            color: Color::NONE,
            custom_size: Some(Vec2::new(
                board.count_x - board.label_x + 16.0,
                board.row_gap,
            )),
            ..default()
        },
        Transform::from_xyz(
            (board.label_x + board.count_x) / 2.0 + 8.0,
            board.row_y(0),
            0.4,
        ),
        Shape::Cursor,
        ViewMarker::Linkage,
    ));

    // The derivation on the right, one line per step.
    commands.spawn((
        Text2d::new(STEP_HEAD.get(lang)),
        TextFont {
            font: font.clone().into(),
            font_size: board.small.into(),
            ..default()
        },
        TextColor(theme::TEXT_DIM),
        Anchor::CENTER_LEFT,
        Transform::from_xyz(board.step_x, board.step_y(0) + 36.0, 1.0),
        ViewMarker::Linkage,
    ));
    for line in 0..6 {
        commands.spawn((
            Text2d::new(String::new()),
            TextFont {
                font: font.clone().into(),
                font_size: board.text.into(),
                ..default()
            },
            TextColor(theme::TEXT_SECONDARY),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(board.step_x, board.step_y(line), 1.0),
            Part::Step { line },
            ViewMarker::Linkage,
        ));
    }

    // The commentary, its note, and the closing line.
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
            ViewMarker::Linkage,
        ));
    }
}

/// Fills the classes, the glyphs and the derivation as the replay runs.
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
            Shape::Segment { class, interval } => {
                // A segment is lit when this class carries a crossover there.
                let lit = match (class, interval) {
                    (PARENTAL, _) => false,
                    (FIRST_ONLY, 0) | (SECOND_ONLY, 1) | (BOTH, _) => true,
                    _ => false,
                };
                let counted = step.counted > class;
                sprite.color = if !counted {
                    theme::GAP.with_alpha(0.18)
                } else if lit {
                    theme::WARM
                } else {
                    theme::GAP.with_alpha(0.55)
                };
            }
            Shape::Mark { interval } => {
                let which = if interval == 0 {
                    step.estimate == Some(0)
                } else {
                    step.estimate == Some(1)
                };
                sprite.color = if which {
                    theme::WARM
                } else {
                    theme::WARM.with_alpha(0.45)
                };
            }
            Shape::Stretch { interval } => {
                let which = if interval == 0 {
                    step.estimate == Some(0) || step.convert.is_some()
                } else {
                    step.estimate == Some(1) || step.convert.is_some()
                };
                sprite.color = if which {
                    theme::ACCENT.with_alpha(0.10)
                } else {
                    Color::NONE
                };
                transform.translation.z = 0.3;
            }
            Shape::Cursor => {
                if let Some(class) = step.class {
                    transform.translation.y = board.row_y(class);
                    sprite.color = theme::ACCENT.with_alpha(0.09);
                } else {
                    sprite.color = Color::NONE;
                }
            }
        }
    }

    for (part, mut text, mut color) in &mut parts {
        match *part {
            Part::Label { class } => {
                color.0 = if step.class == Some(class) {
                    theme::TEXT
                } else if step.counted > class {
                    theme::TEXT_SECONDARY
                } else {
                    theme::TEXT_DIM
                };
            }
            Part::Count { class } => {
                let wanted = if step.counted > class {
                    trace.class(class).to_string()
                } else {
                    String::new()
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = if step.class == Some(class) {
                    theme::TEXT
                } else {
                    theme::TEXT_SECONDARY
                };
            }
            Part::Step { line } => {
                let wanted = step_text(trace, tick, line, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
                // The line being worked on is the bright one.
                let current = match (stage, step.estimate, step.convert) {
                    (Stage::Estimate, Some(which), _) => line == which,
                    (Stage::Convert, _, Some(0)) => line == 4,
                    (Stage::Convert, _, Some(1)) => line == 5,
                    _ => false,
                };
                color.0 = if current {
                    theme::TEXT
                } else if line == 4 {
                    theme::ACCENT
                } else {
                    theme::TEXT_SECONDARY
                };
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
                    closing_text(trace, lang)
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

#[cfg(test)]
mod tests {
    use super::*;
    use helixplay_core::linkage::EXAMPLES;

    fn state(index: usize) -> State {
        let mut state = State::new(&Options::default());
        state.index = index;
        state.rebuild();
        state
    }

    #[test]
    fn the_derivation_arrives_one_line_at_a_time() {
        let state = state(0);
        let trace = &state.trace;
        assert_eq!(step_text(trace, 0, 0, Lang::Zh), "");
        assert_eq!(step_text(trace, 4, 0, Lang::Zh), "");
        assert!(step_text(trace, 5, 0, Lang::Zh).contains("0.300"));
        // The second line and the impossible sum arrive together.
        assert!(step_text(trace, 6, 1, Lang::Zh).contains("0.300"));
        assert!(step_text(trace, 6, 2, Lang::Zh).contains("0.600"));
        assert_eq!(step_text(trace, 6, 3, Lang::Zh), "");
        assert!(step_text(trace, 7, 3, Lang::Zh).contains("0.420"));
        assert!(step_text(trace, 8, 4, Lang::Zh).contains("0.916"));
        assert!(step_text(trace, 9, 5, Lang::Zh).contains("3.57"));
    }

    #[test]
    fn every_tick_has_a_line_a_note_and_a_narration() {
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
                }
            }
        }
    }

    #[test]
    fn the_closing_line_carries_both_answers() {
        let state = state(0);
        let closing = closing_text(&state.trace, Lang::Zh);
        assert!(closing.contains("0.600"), "{closing}");
        assert!(closing.contains("0.420"), "{closing}");
        assert!(closing.contains("3.57"), "{closing}");
    }

    #[test]
    fn the_cursor_walks_the_four_classes_then_leaves_the_rows() {
        let state = state(0);
        let trace = &state.trace;
        assert_eq!(trace.step(1).class, Some(0));
        assert_eq!(trace.step(4).class, Some(3));
        assert_eq!(trace.step(5).class, None);
    }

    #[test]
    fn the_phases_follow_the_acts() {
        let state = state(0);
        assert_eq!(state.phase(0), Phase::Test);
        assert_eq!(state.phase(1), Phase::Count);
        assert_eq!(state.phase(5), Phase::Ratio);
        assert_eq!(state.phase(8), Phase::Convert);
        assert_eq!(state.phase(10), Phase::Test);
    }

    #[test]
    fn the_statistics_carry_both_fractions_and_the_lod() {
        let state = state(0);
        let rows = state.stats(0, Lang::Zh);
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0], "配子 100");
        assert_eq!(rows[1], "区间一 0.300");
        assert_eq!(rows[2], "区间二 0.300");
        assert_eq!(rows[3], "LOD 3.57");
    }

    #[test]
    fn the_diamonds_follow_the_recombination_fraction() {
        assert_eq!(marks(0.30), 3);
        assert_eq!(marks(0.10), 1);
        assert_eq!(marks(0.0), 1);
        assert_eq!(marks(0.95), 9);
    }

    #[test]
    fn the_close_case_never_calls_the_sum_impossible() {
        // 0.200 is a perfectly good probability, so the wording that works for
        // 0.600 would be a lie here - the sum is wrong, not impossible.
        let state = state(1);
        let trace = &state.trace;
        let closing = closing_text(trace, Lang::Zh);
        assert!(!closing.contains("不可能"), "{closing}");
        assert!(closing.contains("0.180"), "{closing}");
        let line = step_text(trace, 6, 2, Lang::Zh);
        assert!(!line.contains("越过 1/2"), "{line}");
        assert!(line.contains("0.200"), "{line}");
    }

    #[test]
    fn the_glyphs_and_the_chromosome_read_left_to_right() {
        let board = Board::compute(Vec2::new(1600.0, 900.0));
        assert!(board.locus_x(0) < board.locus_x(1));
        assert!(board.locus_x(1) < board.locus_x(2));
        assert!(board.segment_x(0) < board.segment_x(1));
        assert!(board.row_y(3) > board.strip_y);
        assert!(board.step_y(5) > board.strip_y);
    }
}
