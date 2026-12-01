//! Significance: one score, and the library it had to survive.
//!
//! The dot-matrix screen ended by saying that statistical significance was
//! not done. This screen does it, with one formula and one dial. A raw score
//! is a number of points; what those points are worth depends on how many
//! places a chance hit could have started, which is `query × library`. Draw
//! the expected chance hits for every score as a bar on a log axis and the
//! whole distribution fits on one figure: tall at 8 points, a stub at 46, and
//! the score you actually found somewhere along the slope.
//!
//! It is the second still screen that is not a picture of an algorithm — an
//! interface with a dial, like the spectra. Nothing is replayed, because
//! nothing happens in order: the argument is that the same score means
//! different things at different library sizes, and that is a comparison, not
//! a sequence. Dragging the dial is the demonstration.

use bevy::prelude::*;
use helixplay_core::evalue::{
    BIN, COLUMNS, EXAMPLES, FIRST_SCORE, Params, SIGNIFICANT, Tail, example as lookup,
};
use helixsvg::Anchor;

use crate::cli::Options;
use crate::layout::{Frame, Sheet};
use crate::loc::{Lang, Phrase};
use crate::scene::{
    BuildCtx, Category, Demo, Driver, Knob, Meta, Phase, Scene, ViewMarker,
};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// One picture with no table beside it: the bars own the whole canvas.
const SHEET: Sheet = Sheet::Stage;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Evalue,
    name: Phrase::new("比对显著性", "Alignment significance"),
    subtitle: Phrase::new(
        "E 值 · 库越大越不算数",
        "E value · a bigger library says less",
    ),
    tagline: Phrase::new(
        "同样的 24 分，在小库里是证据，在大库里是噪音",
        "The same 24 points: evidence in a small library, noise in a large one",
    ),
    sheet: SHEET,
    category: Category::Probability,
    aliases: &["evalue", "e-value", "significance", "blast", "karlin"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3, HANDOUT_4],
};

const HANDOUT_1: Phrase = Phrase::new(
    "点阵那一屏留下一句「统计显著性没做」。分数 24 是高是低，不看这段比对，看你翻的库多大：同一个数，在细菌基因组里稀有，在 GenBank 里满地都是。",
    "The dot-matrix screen ended by admitting significance was not done. Whether 24 points is high depends not on the alignment but on how big a library you searched: the same number is rare in a bacterial genome and everywhere in GenBank.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "两个省事的比法都错：比原始分，60 永远压 30；比 identity，20 bp 全对最漂亮。但 20 个匹配只值 20 分，60 bp 错九处是 24 分。",
    "Both easy comparisons are wrong: raw score says 60 beats 30 forever, and identity crowns a 20 bp perfect match. But 20 matches buy only 20 points, and 60 bp with nine mismatches buys 24.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "E = K·m·n·e^(−λS)。m·n 是搜索空间，λ 与 K 由打分系统定；E 是「偶然也能到这个分数」的次数，少于千分之一才算证据。",
    "E = K·m·n·e^(−λS). m·n is the search space; λ and K come from the scoring system. E is the number of chance hits reaching this score; below one in a thousand is evidence.",
);
const HANDOUT_4: Phrase = Phrase::new(
    "拖库大小：一百万碱基时门槛 20 分，一万亿时 30 分。灰柱是偶然也够得着的分数，蓝柱是够不着的；灰色吞掉蓝色的那一刻，它就不再是证据。",
    "Drag the library: a megabase needs 20 points, a terabase 30. Grey bars are scores chance reaches, blue ones it does not; the moment grey eats the blue, the match stops being evidence.",
);

/// Panel labels.
const LIBRARY: Phrase = Phrase::new("库", "library");
const QUERY: Phrase = Phrase::new("查询", "query");
const SCORE: Phrase = Phrase::new("分数", "score");
const CUT: Phrase = Phrase::new("门槛", "cut");

/// Axis names.
const AXIS_Y: Phrase = Phrase::new("偶然命中（对数）", "chance hits (log)");
const AXIS_X: Phrase = Phrase::new("分数", "score");

/// The two marks on the plot.
const OBSERVED: Phrase = Phrase::new("观测", "yours");
const THRESHOLD: Phrase = Phrase::new("显著线", "the cut");

/// The dial.
const LIBRARY_DIAL: Phrase = Phrase::new("库大小", "library");

/// Verdicts under the plot.
const SHORT: Phrase = Phrase::new("差", "short by");
const OVER: Phrase = Phrase::new("过线", "over by");
const EXACT: Phrase = Phrase::new("正好压线", "right on the line");

/// Ends of the dial, in powers of ten of library size.
const LOG_LOW: f64 = 6.0;
const LOG_HIGH: f64 = 12.0;

/// Steps on the dial: the 1–3 ladder, so every stop reads as a round number.
const STOPS: usize = 13;

/// Library size at `step` of the dial: 1 Mb, 3 Mb, 10 Mb … 1 Tb.
fn library_at(step: usize) -> f64 {
    let step = step.min(STOPS - 1);
    10f64.powi(LOG_LOW as i32 + (step / 2) as i32)
        * if step.is_multiple_of(2) { 1.0 } else { 3.0 }
}

/// Nearest stop to `amount` of the way across the dial.
fn stop_at(amount: f32) -> usize {
    (amount.clamp(0.0, 1.0) as f64 * (STOPS - 1) as f64).round() as usize
}

/// Where a library size sits on the dial, as `0..1`.
fn along(database: f64) -> f32 {
    ((database.max(1.0).log10() - LOG_LOW) / (LOG_HIGH - LOG_LOW)).clamp(0.0, 1.0) as f32
}

/// Which search is open, and how large its library is.
pub struct State {
    index: usize,
    database: f64,
    tail: Tail,
    layout: Layout,
    revision: u64,
}

impl State {
    /// Builds the first search for the command line.
    pub fn new(_options: &Options) -> Self {
        let params = EXAMPLES[0].params;
        Self {
            index: 0,
            database: params.database,
            tail: Tail::build(params),
            layout: Layout::default(),
            revision: 0,
        }
    }

    /// The open search's own parameters, with the dial's library size on top.
    fn params(&self) -> Params {
        Params {
            database: self.database,
            ..EXAMPLES[self.index].params
        }
    }

    /// Re-reads the plot after the dial or the search changed.
    fn reread(&mut self) {
        self.tail = Tail::build(self.params());
        self.revision += 1;
    }

    /// Puts the dial back where the open search has it.
    fn reset_dial(&mut self) {
        self.database = EXAMPLES[self.index].params.database;
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Evalue
    }

    /// One state, and it is the whole figure: nothing here happens in order.
    fn timeline_len(&self) -> usize {
        1
    }

    fn phase(&self, _tick: usize) -> Phase {
        // Never printed: a still scene has no phase row. The word still has to
        // be one of the fifteen, and this screen is a scan in the sense that
        // matters — one reading of a distribution, no decisions.
        Phase::Scan
    }

    fn stats(&self, _tick: usize, lang: Lang) -> Vec<String> {
        let params = self.tail.params();
        vec![
            format!("{} {}", LIBRARY.get(lang), size(self.database)),
            format!("{} {} bp", QUERY.get(lang), params.query),
            format!("{} {:.0}", SCORE.get(lang), self.tail.score()),
            // The answer is on the glass from the first frame: nothing is held
            // back for a later tick, because there is no later tick.
            format!("E {}", scientific(self.tail.observed())),
            format!(
                "{} {}",
                CUT.get(lang),
                points(self.tail.needed() as i64, lang)
            ),
        ]
    }

    /// The one sentence the dial rewrites: same score, bigger library.
    fn narration(&self, _tick: usize, lang: Lang) -> String {
        let score = self.tail.score();
        match lang {
            Lang::Zh => format!(
                "{} 的库里，{:.0} 分等于 {} 次偶然命中；库大十倍，这个数就大十倍",
                size(self.database),
                score,
                scientific(self.tail.observed())
            ),
            Lang::En => format!(
                "In a {} library, {:.0} points turn up {} times by chance; ten times the library, ten times that",
                size(self.database),
                score,
                scientific(self.tail.observed())
            ),
        }
    }

    fn example_name(&self, lang: Lang) -> String {
        let entry = &EXAMPLES[self.index];
        match lang {
            Lang::Zh => entry.zh.to_owned(),
            Lang::En => entry.en.to_owned(),
        }
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % EXAMPLES.len();
        self.reset_dial();
        self.reread();
    }

    fn knobs(&self, lang: Lang) -> Vec<Knob> {
        let _ = lang;
        vec![Knob::dial(
            LIBRARY_DIAL,
            size(self.database),
            along(self.database),
        )]
    }

    fn slide(&mut self, index: usize, amount: f32) {
        if index != 0 {
            return;
        }
        self.database = library_at(stop_at(amount));
        self.reread();
    }

    fn set_param(&mut self, name: &str, value: f64) -> bool {
        if name != "db" {
            return false;
        }
        self.database =
            value.clamp(10f64.powi(LOG_LOW as i32), 10f64.powi(LOG_HIGH as i32));
        self.reread();
        true
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(entry) = lookup(id) else {
            return false;
        };
        self.index = EXAMPLES
            .iter()
            .position(|candidate| candidate.id == entry.id)
            .unwrap_or(0);
        self.reset_dial();
        self.reread();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.layout = Layout::compute(&Frame::of(ctx.window, SHEET), COLUMNS);
        render(ctx, &self.tail, self.layout);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

// ---------------------------------------------------------------------------
// Numbers as the screen prints them
// ---------------------------------------------------------------------------

/// A library size in the unit that keeps the number short: Mb, Gb or Tb.
fn size(database: f64) -> String {
    if database >= 1e12 {
        format!("{} Tb", trim(database / 1e12))
    } else if database >= 1e9 {
        format!("{} Gb", trim(database / 1e9))
    } else {
        format!("{} Mb", trim(database / 1e6))
    }
}

/// "1 point", "25 points", "25 分": a score is counted, so it inflects.
fn points(count: i64, lang: Lang) -> String {
    match lang {
        Lang::Zh => format!("{count} 分"),
        Lang::En if count == 1 => "1 point".to_owned(),
        Lang::En => format!("{count} points"),
    }
}

/// Drops the `.0` from a whole number and keeps one decimal otherwise.
fn trim(value: f64) -> String {
    if (value - value.round()).abs() < 1e-9 {
        format!("{}", value.round() as i64)
    } else {
        format!("{value:.1}")
    }
}

/// An expectation, as the panel prints it: plain between 1e-3 and 1e2,
/// scientific outside — `0.0034`, `0.81`, `1.1e-6`.
fn scientific(value: f64) -> String {
    if !value.is_finite() || value <= 0.0 {
        return "0".to_owned();
    }
    let exponent = value.log10().floor() as i32;
    if (-3..=2).contains(&exponent) {
        let places = (2 - exponent).max(0) as usize;
        let mut text = format!("{value:.places$}");
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
        text
    } else {
        format!("{:.1}e{exponent}", value / 10f64.powi(exponent))
    }
}

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

/// Room left of the plot for the decade labels.
const AXIS_GUTTER: f32 = 108.0;

/// Ends of the log axis, in powers of ten.
///
/// Ten at the top: the tallest bar is a chance hit at eight points in the
/// largest library the dial reaches, which is 3.7e9. Minus twelve at the
/// bottom: below that a bar is off the figure, and the stub drawn there says
/// "smaller than this" without pretending to say how much smaller.
const TOP_POWER: i32 = 10;
const FLOOR_POWER: i32 = -12;

/// Geometry of the plot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    /// Left edge of the first column.
    pub left: f32,
    /// Width of one column.
    pub column: f32,
    /// Width of a bar inside its column.
    pub bar: f32,
    /// Y of the axis.
    pub base: f32,
    /// Height of the plot area.
    pub height: f32,
    /// Baseline of the scores and the axis name, under the axis.
    pub tick_line: f32,
    /// Baseline of the verdict, the picture's own last line.
    pub readout_line: f32,
    /// Left edge of the verdict: the frame's, like every other screen's last
    /// line, even though the plot area starts further right.
    pub readout_x: f32,
}

impl Default for Layout {
    fn default() -> Self {
        Self::compute(&Frame::of(Vec2::new(1600.0, 900.0), SHEET), COLUMNS)
    }
}

impl Layout {
    /// Fits `columns` columns into the frame's canvas.
    ///
    /// The canvas, not the stage: this screen has no arithmetic or note line,
    /// and its axis has to sit above the verdict anyway. The verdict itself is
    /// the frame's closing line — the same height the previous screen puts its
    /// last sentence on, so stepping between the two does not move the words.
    pub fn compute(frame: &Frame, columns: usize) -> Self {
        let canvas = frame.canvas;
        let left = canvas.min.x + AXIS_GUTTER;
        let right = canvas.max.x - 110.0;
        let width = (right - left).max(200.0);
        let readout_line = frame.foot.closing;
        let base = readout_line + 62.0;
        // A little air above the plot for the name of the y axis, which sits
        // in the corner the tallest bar does not reach.
        let height = (canvas.max.y - 14.0 - base).max(160.0);
        let column = width / columns.max(1) as f32;
        Self {
            left,
            column,
            bar: (column * 0.72).max(4.0),
            base,
            height,
            tick_line: base - 20.0,
            readout_line,
            readout_x: frame.left(),
        }
    }

    /// Right edge of the last column.
    pub fn right(&self, columns: usize) -> f32 {
        self.left + self.column * columns as f32
    }

    /// Centre X of `column`.
    pub fn column_x(&self, column: usize) -> f32 {
        self.left + self.column * (column as f32 + 0.5)
    }

    /// X of a score, which is the boundary between two columns.
    pub fn score_x(&self, score: f64) -> f32 {
        self.left + self.column * ((score - FIRST_SCORE) / BIN) as f32
    }

    /// Fraction of the height a bar of `hits` reaches, on a log scale.
    pub fn ratio(&self, hits: f64) -> f32 {
        let span = (TOP_POWER - FLOOR_POWER) as f64;
        let power = hits.max(1e-30).log10();
        ((power - FLOOR_POWER as f64) / span).clamp(0.0, 1.0) as f32
    }

    /// Top Y of a bar of `hits`.
    pub fn top_of(&self, hits: f64) -> f32 {
        self.base + self.height * self.ratio(hits)
    }

    /// Y of the grid line for `power` of ten.
    pub fn grid_y(&self, power: i32) -> f32 {
        let span = (TOP_POWER - FLOOR_POWER) as f32;
        self.base + self.height * ((power - FLOOR_POWER) as f32 / span)
    }
}

// ---------------------------------------------------------------------------
// Entities
// ---------------------------------------------------------------------------

/// One column's bar.
#[derive(Component)]
pub struct Bar {
    /// Column index: expected hits at `FIRST_SCORE + BIN × column`.
    pub column: usize,
}

/// The two pieces of text the dial rewrites.
#[derive(Component)]
pub enum Part {
    /// Score of the alignment that was found, at the head of its line.
    Observed,
    /// The verdict under the plot.
    Readout,
}

/// Spawns the bars, the axis, the two rules and the slots that change.
fn render(ctx: &mut BuildCtx, tail: &Tail, layout: Layout) {
    let columns = tail.columns();
    let tick_text = (layout.column * 0.24).clamp(9.0, 13.0);
    let lang = ctx.lang;

    for column in 0..columns {
        ctx.commands.spawn((
            Sprite::from_color(theme::NEUTRAL, Vec2::new(layout.bar, 1.0)),
            Transform::from_xyz(layout.column_x(column), layout.base + 1.0, BAR_Z),
            Bar { column },
            ViewMarker::Evalue,
        ));
    }

    // Scores under the axis, at the boundaries the columns share: 16, 24, 32,
    // 40. Eight and forty-eight are the ends of the axis and carry the title
    // instead of a number, since a label there would hang off the plot.
    for score in (16..48).step_by(8) {
        let label = score.to_string();
        Run::new(&label, Face::Mono, tick_text, theme::TEXT_SECONDARY).draw(
            ctx,
            Vec2::new(layout.score_x(score as f64), layout.tick_line),
            Anchor::Center,
            ViewMarker::Evalue,
        );
    }

    // Both axes name themselves: counts down the side, scores under the bars.
    // The names share the score line and the first decade's baseline, so the
    // figure's two captions sit on rows of their own rather than drifting.
    Run::new(AXIS_X.get(lang), Face::Ui, 13.0, theme::TEXT_DIM).draw(
        ctx,
        Vec2::new(layout.right(columns), layout.tick_line),
        Anchor::East,
        ViewMarker::Evalue,
    );
    Run::new(AXIS_Y.get(lang), Face::Ui, 13.0, theme::TEXT_DIM).draw(
        ctx,
        Vec2::new(
            layout.left - AXIS_GUTTER * 0.92,
            layout.base + layout.height + 2.0,
        ),
        Anchor::West,
        ViewMarker::Evalue,
    );

    // Every third power of ten: eight labels read; twenty-two would not.
    for power in (FLOOR_POWER..TOP_POWER).step_by(3) {
        let label = if power == 0 {
            "1".to_owned()
        } else {
            format!("1e{power}")
        };
        Run::new(&label, Face::Mono, 11.0, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(
                layout.left - 10.0,
                textgfx::baseline_of_middle(layout.grid_y(power), Face::Mono, 11.0),
            ),
            Anchor::East,
            ViewMarker::Evalue,
        );
    }

    // The cut, across the whole plot, labelled at its quiet end: the right
    // side is stubs at the floor, so a label there sits on nothing.
    let cut_y = layout.top_of(SIGNIFICANT);
    dashed_horizontal(ctx, layout, cut_y, theme::WARM);
    Run::new(
        &format!("{} {}", THRESHOLD.get(lang), "0.001"),
        Face::Ui,
        12.5,
        theme::WARM,
    )
    .draw(
        ctx,
        Vec2::new(
            layout.right(columns) - 4.0,
            textgfx::baseline_of_middle(cut_y + 14.0, Face::Ui, 12.5),
        ),
        Anchor::East,
        ViewMarker::Evalue,
    );

    // The score in hand, from the axis to the top of the plot. Its label sits
    // at the head of the line: above the bars, which are already falling away
    // by the time the score is this high.
    let score = tail.score();
    let x = layout.score_x(score);
    dashed_vertical(ctx, layout, x, theme::ACCENT);
    Run::new("", Face::Ui, 13.0, theme::ACCENT).draw(
        ctx,
        Vec2::new(x, layout.base + layout.height - 2.0),
        Anchor::Center,
        (Part::Observed, ViewMarker::Evalue),
    );

    Run::new("", Face::Ui, 15.0, theme::ACCENT).draw(
        ctx,
        Vec2::new(layout.readout_x, layout.readout_line),
        Anchor::West,
        (Part::Readout, ViewMarker::Evalue),
    );
}

/// Bars sit at 0.4 and text at 1.0; the two rules go between, so they are drawn
/// over the bars — a threshold hidden behind the thing it judges is no
/// threshold. `Gizmos` are not an option here: they are drawn before every
/// sprite whatever their depth.
const BAR_Z: f32 = 0.4;
const RULE_Z: f32 = 0.6;

/// Draws a dashed rule across the plot at `y`.
fn dashed_horizontal(ctx: &mut BuildCtx, layout: Layout, y: f32, color: Color) {
    const DASH: f32 = 16.0;
    const GAP: f32 = 12.0;
    let right = layout.right(COLUMNS) + 12.0;
    let mut x = layout.left - 12.0;
    while x < right {
        let end = (x + DASH).min(right);
        ctx.commands.spawn((
            Sprite::from_color(color, Vec2::new(end - x, 1.4)),
            Transform::from_xyz((x + end) * 0.5, y, RULE_Z),
            ViewMarker::Evalue,
        ));
        x = end + GAP;
    }
}

/// Draws a dashed rule down the plot at `x`.
fn dashed_vertical(ctx: &mut BuildCtx, layout: Layout, x: f32, color: Color) {
    const DASH: f32 = 12.0;
    const GAP: f32 = 9.0;
    let top = layout.base + layout.height;
    let mut y = layout.base;
    while y < top {
        let end = (y + DASH).min(top);
        ctx.commands.spawn((
            Sprite::from_color(color, Vec2::new(1.4, end - y)),
            Transform::from_xyz(x, (y + end) * 0.5, RULE_Z),
            ViewMarker::Evalue,
        ));
        y = end + GAP;
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Repaints the bars, the label on the observed line and the verdict.
///
/// No tick in the signature and nothing held back: the figure *is* the state.
/// What changes underneath is the dial — and the only thing a drag moves is
/// the whole staircase, up or down, by exactly the factor the library grew.
pub fn sync(
    demo: Res<Demo>,
    loc: Res<crate::loc::Loc>,
    mut bars: Query<(&Bar, &mut Sprite, &mut Transform), Without<Part>>,
    mut parts: Query<(&Part, &mut Text2d, &mut Transform), Without<Bar>>,
    mut gizmos: Gizmos,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let tail = &state.tail;
    let layout = state.layout;
    let lang = loc.lang;
    let columns = tail.columns();

    for (bar, mut sprite, mut transform) in &mut bars {
        let hits = tail.hits().get(bar.column).copied().unwrap_or(0.0);
        let height = (layout.top_of(hits) - layout.base).max(0.6);
        transform.translation.y = layout.base + height * 0.5;
        sprite.custom_size = Some(Vec2::new(layout.bar, height));
        // Grey where chance also reaches, blue where it does not: the boundary
        // between the two colours is the score this library demands, and
        // watching it walk right is the dial's whole point.
        let colour = if hits > SIGNIFICANT {
            theme::GAP
        } else {
            theme::ACCENT
        };
        if sprite.color != colour {
            sprite.color = colour;
        }
    }

    // Axis, and a grid at every third power of ten.
    gizmos.line_2d(
        Vec2::new(layout.left - 14.0, layout.base),
        Vec2::new(layout.right(columns) + 14.0, layout.base),
        theme::GAP,
    );
    for power in (FLOOR_POWER..TOP_POWER).step_by(3) {
        let y = layout.grid_y(power);
        gizmos.line_2d(
            Vec2::new(layout.left, y),
            Vec2::new(layout.right(columns), y),
            Color::srgba(0.40, 0.46, 0.58, 0.18),
        );
    }

    let score = tail.score();
    let needed = tail.needed();
    for (part, mut text, mut transform) in &mut parts {
        match *part {
            Part::Observed => {
                let wanted = format!("{} {:.0}", OBSERVED.get(lang), score);
                if text.0 != wanted {
                    text.0 = wanted;
                }
                // Centred over a line that moves with the dial, and the label
                // grows from "观测" to "观测 24": re-seat it on both.
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    Vec2::new(layout.score_x(score), layout.base + layout.height - 2.0),
                    Anchor::Center,
                    13.0,
                );
            }
            Part::Readout => {
                let margin = score as i64 - needed as i64;
                let verdict = match margin {
                    0 => EXACT.get(lang).to_owned(),
                    short if short < 0 => {
                        format!("{} {}", SHORT.get(lang), points(-short, lang))
                    }
                    over => format!("{} {}", OVER.get(lang), points(over, lang)),
                };
                let wanted = format!("E = {} · {verdict}", scientific(tail.observed()));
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

    fn state() -> State {
        State::new(&Options::default())
    }

    /// One state, and nothing to play: the bar keeps its dial and drops the
    /// rest. This is the screen's contract with the HUD.
    #[test]
    fn the_screen_is_a_still_picture() {
        let mut state = state();
        assert_eq!(state.timeline_len(), 1);
        assert!(!state.replayable());
        state.slide(0, 1.0);
        assert_eq!(state.timeline_len(), 1);
        assert!(!state.replayable());
    }

    /// The dial walks the 1–3 ladder and stops at both ends, so every reading
    /// is a round number and the last stop is 1 Tb.
    #[test]
    fn the_dial_walks_the_ladder() {
        let mut state = state();
        state.slide(0, 0.0);
        assert_eq!(state.database, 1e6);
        assert_eq!(state.knobs(Lang::Zh)[0].value, "1 Mb");
        state.slide(0, 1.0);
        assert_eq!(state.database, 1e12);
        assert_eq!(state.knobs(Lang::Zh)[0].value, "1 Tb");
        state.slide(0, 0.5);
        assert_eq!(state.database, 1e9);
        assert_eq!(state.knobs(Lang::Zh)[0].value, "1 Gb");
        // Every stop is worth one more half-decade than the last.
        for step in 1..STOPS {
            let ratio = library_at(step) / library_at(step - 1);
            assert!(ratio > 1.4 && ratio < 3.4, "{ratio} at {step}");
        }
    }

    /// The lesson as a measurement: the same score, a library a million times
    /// larger, and the expectation a million times larger with it.
    #[test]
    fn dragging_the_dial_scales_the_expectation() {
        let mut state = state();
        state.slide(0, 0.0);
        let small = state.tail.observed();
        let needed = state.tail.needed();
        assert!(state.tail.passes());
        state.slide(0, 1.0);
        let large = state.tail.observed();
        assert!((large / small - 1e6).abs() < 1.0, "{}", large / small);
        assert!(!state.tail.passes());
        assert!(state.tail.needed() > needed);
    }

    /// The two searches, read at their own library: identity prefers the short
    /// perfect match, the expectation prefers the long sloppy one.
    #[test]
    fn the_perfect_match_is_the_weaker_evidence() {
        let mut state = state();
        let long = state.tail.observed();
        let score = state.tail.score();
        assert!(state.select_example("perfect-20"));
        let short = state.tail.observed();
        assert!(state.tail.score() < score);
        assert!(short > long * 100.0, "{short} vs {long}");
        assert_eq!(state.example_name(Lang::Zh), "20 bp · 全对");
        // `E` cycles, and comes back round.
        state.next_example();
        assert_eq!(state.example_name(Lang::En), "60 bp at 85%");
    }

    /// The panel carries the answer from the first frame: five rows, no dashes
    /// waiting for a scan that does not exist.
    #[test]
    fn the_panel_has_every_number_at_once() {
        let state = state();
        let rows = state.stats(0, Lang::Zh);
        assert_eq!(rows.len(), 5);
        assert!(rows[0].contains("Gb"), "{rows:?}");
        assert!(rows[2].contains("24"), "{rows:?}");
        assert!(rows[3].starts_with("E "), "{rows:?}");
        assert!(rows[4].contains("25"), "{rows:?}");
        assert!(!rows.iter().any(|row| row.ends_with('-')), "{rows:?}");
        assert_eq!(rows, state.stats(999, Lang::Zh));
    }

    /// The verdict is the gap between the score and the cut, and it changes
    /// side where the lesson says it does.
    #[test]
    fn the_verdict_follows_the_dial() {
        let mut state = state();
        state.slide(0, 0.0);
        let passing = state.stats(0, Lang::Zh);
        assert!(passing[4].contains("20"), "{passing:?}");
        state.slide(0, 1.0);
        let failing = state.stats(0, Lang::Zh);
        assert!(failing[4].contains("30"), "{failing:?}");
    }

    /// The cut is printed by the same formatter the line is labelled with, or
    /// the number in the panel and the mark on the plot would disagree.
    #[test]
    fn the_cut_prints_the_way_it_is_labelled() {
        assert_eq!(scientific(SIGNIFICANT), "0.001");
    }

    /// Nothing is drawn outside the frame, and the score's own line is inside
    /// the plot it divides.
    #[test]
    fn the_plot_fits_inside_the_frame() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), SHEET);
        let layout = Layout::compute(&frame, COLUMNS);
        assert!(layout.left > frame.canvas.min.x);
        assert!(layout.right(COLUMNS) < frame.canvas.max.x);
        assert!(layout.base > frame.canvas.min.y);
        assert!(layout.base + layout.height < frame.canvas.max.y);
        // The verdict is the frame's closing line, above the narration, and it
        // starts where every other screen's last line starts.
        assert!((layout.readout_line - frame.foot.closing).abs() < 1e-4);
        assert!((layout.readout_x - frame.left()).abs() < 1e-4);
        assert!(layout.readout_line < layout.base);
        assert!(layout.readout_line > frame.canvas.min.y);
        // The score numbers sit under the axis and clear the readout.
        assert!(layout.tick_line < layout.base);
        assert!(layout.tick_line > layout.readout_line + 10.0);
        let x = layout.score_x(24.0);
        assert!(x > layout.left && x < layout.right(COLUMNS));
        // And the cut's line falls between the top and the floor.
        let y = layout.top_of(SIGNIFICANT);
        assert!(y > layout.base && y < layout.base + layout.height);
    }

    /// The log axis is a log axis: the tallest bar is the far end of four
    /// decades and the smallest is the stub at the floor.
    #[test]
    fn the_scale_is_logarithmic() {
        let layout = Layout::default();
        assert!(layout.ratio(1e-12) < 0.01);
        assert!(layout.ratio(1e10) > 0.99);
        assert!(layout.ratio(1e4) > 0.7 && layout.ratio(1e4) < 0.8);
        // Whatever the dial does, no bar runs off the top.
        for step in 0..STOPS {
            let tail = Tail::build(Params {
                database: library_at(step),
                ..EXAMPLES[0].params
            });
            let tallest = tail.hits().iter().copied().fold(0.0_f64, f64::max);
            assert!(layout.ratio(tallest) <= 1.0, "{tallest} at step {step}");
        }
    }

    /// `--param db=` is how a screenshot reproduces a dragged dial.
    #[test]
    fn a_named_param_reaches_the_dial() {
        let mut state = state();
        assert!(state.set_param("db", 1e9));
        assert!(!state.tail.passes());
        assert!(state.set_param("db", 1.0));
        assert_eq!(state.database, 1e6);
        assert!(!state.set_param("nonsense", 1.0));
    }

    /// Numbers are printed the way a reader says them out loud: three
    /// significant digits in the range where a decimal still fits.
    #[test]
    fn numbers_stay_short() {
        assert_eq!(scientific(0.003361), "0.00336");
        assert_eq!(scientific(0.8062), "0.806");
        assert_eq!(scientific(8.062), "8.06");
        assert_eq!(scientific(1.12e-6), "1.1e-6");
        assert_eq!(scientific(1.112e7), "1.1e7");
        assert_eq!(size(1e6), "1 Mb");
        // A verdict of one point is the case that catches "1 points".
        assert_eq!(points(1, Lang::En), "1 point");
        assert_eq!(points(6, Lang::En), "6 points");
        assert_eq!(points(1, Lang::Zh), "1 分");
        assert_eq!(size(3.1e9), "3.1 Gb");
        assert_eq!(size(1e12), "1 Tb");
    }
}
