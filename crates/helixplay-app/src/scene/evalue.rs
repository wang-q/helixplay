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
use crate::layout::{Frame, Steps, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{
    BuildCtx, Category, Demo, Driver, Knob, Meta, Phase, Scene, ViewMarker,
};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// One picture with no table beside it: the bars own the whole canvas.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Evalue,
    name: Phrase::new("比对显著性", "Alignment significance"),
    subtitle: Phrase::new(
        "E 值 · 库越大越不算数",
        "E value · a bigger library says less",
    ),
    tagline: Phrase::new(
        "E 值随搜索空间增大：同一个分数在大库中不构成证据",
        "E grows with the search space: the same score stops being evidence in a large library",
    ),
    template: PAGE,
    category: Category::Probability,
    aliases: &["evalue", "e-value", "significance", "blast", "karlin"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3, HANDOUT_4],
};

const HANDOUT_1: Phrase = Phrase::new(
    "点阵比对留下一个未答的问题：统计显著性。分数 24 是高是低，不取决于这段比对本身，而取决于搜索的库有多大。同一个分数在细菌基因组中罕见，在 GenBank 中常见。",
    "Dot plots left one question open: statistical significance. Whether a score of 24 is high does not depend on the alignment but on the size of the library searched; the same score is rare in one bacterial genome and common in GenBank.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "两种简便的比较都不正确：比原始分，60 永远高于 30；比一致性，20 bp 全对最高。但按 BLASTN 的 +1/−3，20 个匹配只得 20 分，60 bp 错九处仍得 24 分。",
    "Two convenient comparisons both fail: by raw score, 60 always beats 30; by identity, 20 of 20 is best. But under BLASTN's +1/−3, twenty matches score 20, while 60 bp with nine errors still scores 24.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "E = K*m*n*e^(-lambda*S)。m*n 为搜索空间，lambda 与 K 由打分系统决定。E 表示偶然也能达到该分数的期望次数，小于千分之一方可作为证据。",
    "E = K*m*n*e^(-lambda*S). m*n is the search space, and lambda and K are fixed by the scoring system. E is the expected number of chance hits at that score; below one in a thousand it counts as evidence.",
);
const HANDOUT_4: Phrase = Phrase::new(
    "拖动库大小：一百万碱基时门槛 20 分，一万亿时 30 分。灰柱为偶然可达到的分数段，蓝柱为不可达到的部分；灰色覆盖蓝色之处，该分数不再构成证据。",
    "Drag the library size: a million bases put the cut at 20, a trillion at 30. Grey bars are scores chance can reach, blue bars the rest; where grey swallows blue, the score is no longer evidence.",
);

/// Panel labels.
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

/// The gap to the cut, said the way the narration says it.
const SHORT: Phrase = Phrase::new("还差", "short by");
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

    /// The library is not repeated here: its value is written on the dial, and
    /// a number printed twice on one panel is a number the reader has to check
    /// against itself. Everything else is a reading with no handle.
    fn stats(&self, _tick: usize, lang: Lang) -> Vec<String> {
        let params = self.tail.params();
        vec![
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

    /// The one sentence the dial rewrites: same score, bigger library — and
    /// whether that score is enough.
    ///
    /// The verdict used to be printed under the plot, on the frame's closing
    /// line, and it read as a headline the figure had been captioned under.
    /// It belongs in the spoken line: this screen's last word is a 旁白, not a
    /// paragraph (`LESSONS.md` §116).
    fn narration(&self, _tick: usize, lang: Lang) -> String {
        let score = self.tail.score();
        let verdict = verdict(score as i64 - self.tail.needed() as i64, lang);
        match lang {
            Lang::Zh => format!(
                "{} 的库里，{:.0} 分等于 {} 次偶然命中，{}；库大十倍，这个数就大十倍",
                size(self.database),
                score,
                scientific(self.tail.observed()),
                verdict
            ),
            Lang::En => format!(
                "In a {} library, {:.0} points turn up {} times by chance, {}; ten times the library, ten times that",
                size(self.database),
                score,
                scientific(self.tail.observed()),
                verdict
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

    fn example_count(&self) -> usize {
        EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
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
        self.layout = Layout::compute(
            &Frame::of(ctx.window, PAGE),
            COLUMNS,
            Steps::of(ctx.window.y),
        );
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

/// The gap to the cut as a clause: "还差 1 分", "过线 4 分", "正好压线".
///
/// Negative when the score falls short — the case the screen usually shows.
fn verdict(margin: i64, lang: Lang) -> String {
    match margin {
        0 => EXACT.get(lang).to_owned(),
        short if short < 0 => format!("{} {}", SHORT.get(lang), points(-short, lang)),
        over => format!("{} {}", OVER.get(lang), points(over, lang)),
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

/// Gap between a decade label and the plot's left edge, and between the same
/// label and the figure's left edge.
const GUTTER_GAP: f32 = 14.0;

/// How wide the picture is, as a multiple of its height.
///
/// On a 1600×900 window that is 857 px of the 1540-px canvas: a picture with a
/// margin on both sides, instead of the band it used to be. The band was not a
/// decision — `right` was `canvas.max.x - 110`, a leftover constant with no
/// comment — and it read as a stretched figure because the bars stop at the
/// floor around score 42 while the plot ran on to 48: the right fifth of the
/// picture was empty grid (user, 2026-12-05: "图过宽了 … 应该左右对称").
///
/// 3:2 is the ratio the reader settled on, one viewing after 2:1: at 2:1 the
/// picture still read as a band with margins rather than as a figure on a
/// page. It is a judgement about one picture, not a new rule — the next plot
/// starts from 2:1 and asks.
const FIGURE_ASPECT: f32 = 1.5;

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
    /// Baseline of the scores, under the axis.
    pub tick_line: f32,
    /// Baseline of the vertical axis's name, over the plot.
    pub caption_line: f32,
    /// Left edge of the names printed beside the picture: the picture's own
    /// left edge, the gutter of decade labels outside it. Not the frame's —
    /// this page has one figure and centres it (`FIGURE_ASPECT`).
    pub axis_name_x: f32,
    /// Size of every word on the screen: the decade labels, the axis names,
    /// the threshold's label, the marker on the observed score.
    ///
    /// One rung, T5, because all of them are the same kind of thing —
    /// instrumentation printed on a figure — and the body of this screen is
    /// the plot itself. The verdict that used to sit under it at body size
    /// read as a headline the picture had been captioned *under*; it is gone
    /// now, and the narration says it (`LESSONS.md` §116).
    pub text: f32,
}

impl Default for Layout {
    fn default() -> Self {
        Self::compute(
            &Frame::of(Vec2::new(1600.0, 900.0), PAGE),
            COLUMNS,
            Steps::of(900.0),
        )
    }
}

impl Layout {
    /// Sets `columns` columns of the picture on the page.
    ///
    /// The canvas, not the stage: this screen has no arithmetic or note line.
    /// Nothing is printed under the axis any more — the verdict that used to
    /// sit on the frame's closing line is gone (the narration says it) — so
    /// the picture owns the whole canvas, and the only thing that keeps the
    /// axis off the bottom margin is the row of scores hanging under it.
    ///
    /// The picture is sized by its height and centred, not spread across the
    /// canvas: see [`FIGURE_ASPECT`]. Type comes from [`Steps::readout`] and
    /// nowhere else. Everything that has to move with it is measured from it:
    /// the gutter is the width of the widest decade label as printed, the
    /// numerals hang one numeral-height under the axis, and the plot stops
    /// under a caption band that holds the name of the vertical axis.
    pub fn compute(frame: &Frame, columns: usize, steps: Steps) -> Self {
        let canvas = frame.main;
        let text = steps.readout;
        let gutter = textgfx::width(&decade_label(FLOOR_POWER), Face::Mono, text)
            + 2.0 * GUTTER_GAP;

        // The axis stands on the scores' row: their box is 0.95 + 0.265 of the
        // type, and one more type-height of air keeps that row from merging
        // with the HUD's narration line, which is drawn just under the frame.
        let base = canvas.min.y + text * 2.2;
        // The vertical axis cannot be titled beside itself — there is no
        // rotated type — so its name goes over the plot, the way a figure's
        // caption does, and the bars stop under it instead of running through
        // it.
        let caption_line = canvas.max.y - textgfx::baseline(Face::Ui, text);
        let top = caption_line - text * 0.35;
        let height = (top - base).max(160.0);

        // A figure is a picture on the page, not a band across it: twice as
        // wide as tall, and never wider than the canvas it is set in. `Figure`
        // has no second column to fill, so nothing stretches the picture — the
        // width follows the height, which is the one dimension the window
        // fixes.
        let room = (canvas.width() - gutter).max(200.0);
        let width = (height * FIGURE_ASPECT).min(room).max(200.0);

        // Centred as one block, the decade labels included: the picture's left
        // edge is the widest label's, not the frame's. The frame's rule —
        // sentences start at `frame.left()` — is for text pages; a page with
        // one picture centres it, and that is what makes the two margins
        // equal. A narrow window falls back to the old full-width fit: when
        // `room` is the smaller term, `block` is the canvas and `left` lands
        // on the gutter as before.
        let block = gutter + width;
        let left = canvas.center().x - block * 0.5 + gutter;

        let column = width / columns.max(1) as f32;
        Self {
            left,
            column,
            bar: (column * 0.72).max(4.0),
            base,
            height,
            tick_line: base - text * 0.95,
            caption_line,
            axis_name_x: left - gutter,
            text,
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

/// The one piece of text the dial rewrites: the score of the alignment that
/// was found, at the head of its line.
#[derive(Component)]
pub struct Observed;

/// That label, so the bars and it can mutate `Transform` in the same system:
/// one `Without` on each side keeps the two queries disjoint.
type ObservedLabels<'w, 's> = Query<
    'w,
    's,
    (&'static mut Text2d, &'static mut Transform),
    (With<Observed>, Without<Bar>),
>;

/// How a decade of ten is printed on the axis: `1`, `1e3`, `1e-12`.
fn decade_label(power: i32) -> String {
    if power == 0 {
        "1".to_owned()
    } else {
        format!("1e{power}")
    }
}

/// Spawns the bars, the axis, the two rules and the slots that change.
fn render(ctx: &mut BuildCtx, tail: &Tail, layout: Layout) {
    let columns = tail.columns();
    let lang = ctx.lang;
    // Every word here is a reading printed on the figure: the decade labels
    // and the axis names name the picture, the threshold's label marks a rule.
    // One rung, because the picture is the body — there is no sentence under
    // it, and the answer is spoken by the narration line.
    let label = layout.text;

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
        let label_text = score.to_string();
        Run::new(&label_text, Face::Mono, label, theme::TEXT_SECONDARY).draw(
            ctx,
            Vec2::new(layout.score_x(score as f64), layout.tick_line),
            Anchor::Center,
            ViewMarker::Evalue,
        );
    }

    // The axis name shares the score line, at its right end: the row under the
    // plot is the only place a horizontal name can go, and the vertical one is
    // up in the caption band over the bars.
    Run::new(AXIS_X.get(lang), Face::Ui, label, theme::TEXT_DIM).draw(
        ctx,
        Vec2::new(layout.right(columns), layout.tick_line),
        Anchor::East,
        ViewMarker::Evalue,
    );
    Run::new(AXIS_Y.get(lang), Face::Ui, label, theme::TEXT_DIM).draw(
        ctx,
        Vec2::new(layout.axis_name_x, layout.caption_line),
        Anchor::West,
        ViewMarker::Evalue,
    );

    // Every third power of ten: eight labels read; twenty-two would not.
    for power in (FLOOR_POWER..TOP_POWER).step_by(3) {
        let text = decade_label(power);
        Run::new(&text, Face::Mono, label, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(
                layout.left - GUTTER_GAP,
                textgfx::baseline_of_middle(layout.grid_y(power), Face::Mono, label),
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
        label,
        theme::WARM,
    )
    .draw(
        ctx,
        Vec2::new(
            layout.right(columns) - 4.0,
            textgfx::baseline_of_middle(cut_y + label * 0.55, Face::Ui, label),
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
    Run::new("", Face::Ui, label, theme::ACCENT).draw(
        ctx,
        Vec2::new(x, layout.base + layout.height - 2.0),
        Anchor::Center,
        (Observed, ViewMarker::Evalue),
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

/// Repaints the bars and the label on the observed line.
///
/// No tick in the signature and nothing held back: the figure *is* the state.
/// What changes underneath is the dial — and the only thing a drag moves is
/// the whole staircase, up or down, by exactly the factor the library grew.
pub fn sync(
    demo: Res<Demo>,
    loc: Res<crate::loc::Loc>,
    mut bars: Query<(&Bar, &mut Sprite, &mut Transform), Without<Observed>>,
    mut labels: ObservedLabels,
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
    for (mut text, mut transform) in &mut labels {
        let wanted = format!("{} {:.0}", OBSERVED.get(lang), score);
        if text.0 != wanted {
            text.0 = wanted;
        }
        // Centred over a line that moves with the dial, and the label grows
        // from "观测" to "观测 24": re-seat it on both.
        textgfx::place(
            &mut transform,
            &text.0,
            Face::Ui,
            Vec2::new(layout.score_x(score), layout.base + layout.height - 2.0),
            Anchor::Center,
            layout.text,
        );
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

    /// The panel carries the answer from the first frame: four readings and no
    /// dashes waiting for a scan that does not exist. The library is on the
    /// dial, not among the readings — printed in both places it would be the
    /// same number twice.
    #[test]
    fn the_panel_has_every_number_at_once() {
        let state = state();
        let rows = state.stats(0, Lang::Zh);
        assert_eq!(rows.len(), 4);
        assert!(rows[0].contains("300"), "{rows:?}");
        assert!(rows[1].contains("24"), "{rows:?}");
        assert!(rows[2].starts_with("E "), "{rows:?}");
        assert!(rows[3].contains("25"), "{rows:?}");
        assert!(!rows.iter().any(|row| row.ends_with('-')), "{rows:?}");
        assert_eq!(rows, state.stats(999, Lang::Zh));
    }

    /// The cut the panel prints walks up the dial, step by step.
    #[test]
    fn the_cut_follows_the_dial() {
        let mut state = state();
        state.slide(0, 0.0);
        let passing = state.stats(0, Lang::Zh);
        assert!(passing[3].contains("20"), "{passing:?}");
        state.slide(0, 1.0);
        let failing = state.stats(0, Lang::Zh);
        assert!(failing[3].contains("30"), "{failing:?}");
    }

    /// The verdict left the plot and lives in the spoken line: the same score
    /// in a bigger library is a miss, and the sentence says by how much.
    #[test]
    fn the_narration_carries_the_verdict() {
        let mut state = state();
        let said = state.narration(0, Lang::Zh);
        assert!(said.contains("还差 1 分"), "{said}");
        assert!(said.contains("0.00336"), "{said}");
        state.slide(0, 0.0);
        let small = state.narration(0, Lang::Zh);
        assert!(small.contains("过线 4 分"), "{small}");
        assert!(state.narration(0, Lang::En).contains("over by 4 points"));
    }

    /// The cut is printed by the same formatter the line is labelled with, or
    /// the number in the panel and the mark on the plot would disagree.
    #[test]
    fn the_cut_prints_the_way_it_is_labelled() {
        assert_eq!(scientific(SIGNIFICANT), "0.001");
    }

    /// Nothing is drawn outside the frame, and the score's own line is inside
    /// the plot it divides.
    ///
    /// The plot now runs to the bottom margin: with the verdict gone, the last
    /// row of words is the scores under the axis, and that row's box — not a
    /// closing line — is what keeps the axis off the frame's edge.
    #[test]
    fn the_plot_fits_inside_the_frame() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let layout = Layout::compute(&frame, COLUMNS, Steps::of(900.0));
        assert!(layout.left > frame.main.min.x);
        assert!(layout.right(COLUMNS) < frame.main.max.x);
        assert!(layout.base > frame.main.min.y);
        assert!(layout.base + layout.height < frame.main.max.y);
        // The scores hang under the axis and stay inside the canvas.
        assert!(layout.tick_line < layout.base);
        assert!(
            layout.tick_line - layout.text * 0.265 > frame.main.min.y + 4.0,
            "{}",
            layout.tick_line - layout.text * 0.265
        );
        // The axis name starts at the picture's left edge, which is the gutter
        // of labels — the figure is centred as a block, so that edge sits
        // inside the frame rather than on it.
        assert!(layout.axis_name_x > frame.main.min.x);
        // The picture took the room the verdict used to hold: its axis is
        // lower than the closing line every other screen writes on.
        assert!(layout.base < frame.foot.closing, "{}", layout.base);
        let x = layout.score_x(24.0);
        assert!(x > layout.left && x < layout.right(COLUMNS));
        // And the cut's line falls between the top and the floor.
        let y = layout.top_of(SIGNIFICANT);
        assert!(y > layout.base && y < layout.base + layout.height);
    }

    /// The picture sits in the middle of the page: the margin left of its
    /// labels equals the margin right of its last column.
    ///
    /// It used to start at the frame's left edge and stop 110 px short of the
    /// frame's right one — a band across the page, not a figure (user,
    /// 2026-12-05: "左端是顶平的，右端边缘空了一点 … 应该左右对称"). The
    /// block that is centred includes the gutter: centring the bars alone
    /// would leave the labels hanging outside the symmetry.
    #[test]
    fn the_figure_is_centred_on_the_page() {
        for height in [900.0, 1080.0] {
            let frame = Frame::of(Vec2::new(height * 16.0 / 9.0, height), PAGE);
            let layout = Layout::compute(&frame, COLUMNS, Steps::of(height));
            let left_margin = layout.axis_name_x - frame.main.min.x;
            let right_margin = frame.main.max.x - layout.right(COLUMNS);
            assert!(
                (left_margin - right_margin).abs() < 1e-3,
                "{left_margin} vs {right_margin} at {height}"
            );
            assert!(left_margin > 40.0, "{left_margin} at {height}");
            // A picture, not a band: twice as wide as tall, unless the window
            // is too narrow to hold that — then it keeps the gutter and fills.
            let width = layout.right(COLUMNS) - layout.left;
            assert!(
                width <= layout.height * FIGURE_ASPECT + 1.0,
                "{width} at {height}"
            );
        }
    }

    /// One size, the readout rung, and no rung of its own for the verdict.
    ///
    /// The old sizes were 11, 12.5, 13, 13 and 15 — five values and no rule,
    /// which is why the axis was unreadable from the back of the room. Body
    /// (40) was the first correction and overshot: one sentence at body size
    /// with nothing but a plot under it reads as a headline, and the picture
    /// looks captioned under it rather than shown by it. Caption (36) still
    /// looked large, and 32 was still a caption of its own — the verdict is a
    /// reading of the plot, so it takes the reading rung and keeps its
    /// distinction in the accent colour.
    #[test]
    fn the_words_take_the_readout_rung() {
        for (height, text) in [(900.0, 26.0), (1080.0, 32.0)] {
            let layout = Layout::compute(
                &Frame::of(Vec2::new(height * 16.0 / 9.0, height), PAGE),
                COLUMNS,
                Steps::of(height),
            );
            assert_eq!(layout.text, text);
            assert_eq!(layout.text, Steps::of(height).readout);
            // A taller window still has room: the plot grows with it.
            assert!(layout.height > 160.0, "{height}");
        }
    }

    /// However tall the type, the widest decade label still fits the gutter and
    /// the numerals still hang under the axis instead of across it.
    #[test]
    fn the_labels_fit_the_gutter_they_were_measured_for() {
        for height in [900.0, 1080.0] {
            let frame = Frame::of(Vec2::new(height * 16.0 / 9.0, height), PAGE);
            let layout = Layout::compute(&frame, COLUMNS, Steps::of(height));
            let widest = decade_label(FLOOR_POWER);
            let width = textgfx::width(&widest, Face::Mono, layout.text);
            // The widest label starts a gap inside the picture's own left
            // edge — the edge the gutter was measured against.
            assert!(
                layout.left - width - GUTTER_GAP >= layout.axis_name_x,
                "{width} at {height}"
            );
            // The numerals' box: its top sits on the axis, its bottom above
            // the verdict.
            let top = layout.tick_line + layout.text * 0.935;
            assert!(top <= layout.base + 1.0, "{top} at {height}");
            assert!(
                layout.tick_line - layout.text * 0.265 > frame.main.min.y + 4.0,
                "{height}"
            );
            // The axis names itself over the plot, and the tallest bar stops
            // under it instead of running through it.
            let plot_top = layout.base + layout.height;
            assert!(
                plot_top < layout.caption_line - layout.text * 0.3,
                "{plot_top} vs {} at {height}",
                layout.caption_line
            );
        }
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
