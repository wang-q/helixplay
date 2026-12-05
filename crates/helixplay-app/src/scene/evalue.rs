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
use helixsvg::{Anchor, Var, Vars};

use crate::cli::Options;
use crate::layout::{Frame, Steps, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{
    BuildCtx, Category, Demo, Driver, Knob, Meta, Phase, Scene, ViewMarker,
};
use crate::scene_figure;
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// One picture with no table beside it: the bars own the whole canvas.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Evalue,
    name: Phrase::asset("evalue", "name"),
    subtitle: Phrase::asset("evalue", "subtitle"),
    tagline: Phrase::asset("evalue", "tagline"),
    template: PAGE,
    category: Category::Probability,
    aliases: &["evalue", "e-value", "significance", "blast", "karlin"],
    handout: &[],
};

/// Panel labels.
const QUERY: Phrase = Phrase::asset("evalue", "query");
const SCORE: Phrase = Phrase::asset("evalue", "score");
const CUT: Phrase = Phrase::asset("evalue", "cut");

/// Axis names.
const AXIS_Y: Phrase = Phrase::asset("evalue", "axis_y");
const AXIS_X: Phrase = Phrase::asset("evalue", "axis_x");

/// The two marks on the plot.
const OBSERVED: Phrase = Phrase::asset("evalue", "observed");
const THRESHOLD: Phrase = Phrase::asset("evalue", "threshold");

/// The dial.
const LIBRARY_DIAL: Phrase = Phrase::asset("evalue", "library");

/// The gap to the cut, said the way the narration says it.
const SHORT: Phrase = Phrase::asset("evalue", "short");
const OVER: Phrase = Phrase::asset("evalue", "over");
const EXACT: Phrase = Phrase::asset("evalue", "exact");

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
        // The frame of the plot — axis, ladder, score row, names — is a figure
        // in `assets/scenes/evalue/figure.hxs`; the scene hands it the numbers it
        // was measured from and gets the drawing back as one mesh.
        scene_figure::draw(
            ctx,
            "evalue",
            &vars(&self.tail, self.layout, ctx.lang),
            ViewMarker::Evalue,
            &DEPTHS,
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

/// The one piece of text the dial rewrites: the score of the alignment that
/// was found, at the head of its line.
#[derive(Component)]
pub struct Observed;

/// That label. Nothing else on this screen mutates a `Text2d` transform, so the
/// query needs no second filter to stay disjoint.
type ObservedLabels<'w, 's> =
    Query<'w, 's, (&'static mut Text2d, &'static mut Transform), With<Observed>>;

/// How a decade of ten is printed on the axis: `1`, `1e3`, `1e-12`.
fn decade_label(power: i32) -> String {
    if power == 0 {
        "1".to_owned()
    } else {
        format!("1e{power}")
    }
}

/// Spawns the one thing the file cannot say: the label on the observed score.
///
/// Everything else — the axis, the ladder, the score row, the names, the bars,
/// both rules — is `assets/scenes/evalue/figure.hxs`. The label's words are the
/// run's (`观测 24`), and a word that changes per tick is text, not drawing: the
/// scene recompiles the file as the dial turns, and every label it placed once
/// would have to be placed again.
fn render(ctx: &mut BuildCtx, tail: &Tail, layout: Layout) {
    let x = layout.score_x(tail.score());
    Run::new("", Face::Ui, layout.text, theme::ACCENT).draw(
        ctx,
        Vec2::new(x, layout.base + layout.height - 2.0),
        Anchor::Center,
        (Observed, ViewMarker::Evalue),
    );
}

/// Where each of the file's three layers sits, back to front: the frame under
/// the bars, the bars, then the two rules over them.
///
/// A rule that judged the bars from behind them would not be a rule, which is
/// why the drawing is three layers and not one — a mesh carries one depth.
const DEPTHS: [f32; 3] = [0.2, 0.4, 0.6];

/// The numbers `assets/scenes/evalue/figure.hxs` is compiled against.
///
/// The picture is measured from the canvas, so the drawing cannot own these:
/// every margin moves with the window and with the type size. What the file owns
/// is what to *do* with them — which rungs carry a label, in which face, which
/// words, where a name sits against the plot.
fn vars(tail: &Tail, layout: Layout, lang: Lang) -> Vars {
    let mut vars = Vars::new();
    let mut at = |name: &str, value: f32| {
        vars.insert(name.to_string(), Var::Num(f64::from(value)));
    };
    let label = layout.text;
    let right = layout.right(COLUMNS);

    // The bars, measured before any of this touches `vars`: one run of points
    // for their feet, one for their heads, one run of colour names. Twenty-eight
    // columns are three statements in the file and one loop here, which is the
    // shape of a chart — not a loop in the middle of a picture.
    let columns = tail.columns();
    let mut feet = Vec::with_capacity(columns);
    let mut heads = Vec::with_capacity(columns);
    let mut fills = Vec::with_capacity(columns);
    for column in 0..columns {
        let x = layout.column_x(column);
        let hits = tail.hits().get(column).copied().unwrap_or(0.0);
        let height = (layout.top_of(hits) - layout.base).max(0.6);
        feet.push((x - layout.bar * 0.5, layout.base));
        heads.push((x + layout.bar * 0.5, layout.base + height));
        // Grey where chance also reaches, blue where it does not.
        fills.push(if hits > SIGNIFICANT { "gap" } else { "accent" });
    }

    at("axis_l", layout.left - 14.0);
    at("axis_r", right + 14.0);
    at("left", layout.left);
    at("right", right);
    at("base", layout.base);
    at("tick_line", layout.tick_line);
    at("caption_line", layout.caption_line);
    at("axis_name_x", layout.axis_name_x);
    at("gutter_x", layout.left - GUTTER_GAP);
    at("text", label);

    // Scores under the axis, at the boundaries the columns share: 16, 24, 32,
    // 40. Eight and forty-eight are the ends of the axis and carry the title
    // instead of a number, since a label there would hang off the plot.
    for score in (16..48).step_by(8) {
        at(&format!("x{score}"), layout.score_x(score as f64));
    }

    // Every third power of ten: eight labels read; twenty-two would not. The
    // rung's y, and the baseline that centres a label on it — the file is given
    // both rather than an offset, because the language has no arithmetic.
    //
    // The file has one row per rung, spelled out with its label. Changing the
    // ends of the axis here without adding the rows there is a compile panic
    // naming the missing `$gy_…`, which is the loud failure this wants.
    for power in (FLOOR_POWER..TOP_POWER).step_by(3) {
        let rung = power_name(power);
        at(&format!("gy_{rung}"), layout.grid_y(power));
        at(
            &format!("dy_{rung}"),
            textgfx::baseline_of_middle(layout.grid_y(power), Face::Mono, label),
        );
    }

    // The cut's label, at the quiet end of its rule.
    let cut_y = layout.top_of(SIGNIFICANT);
    at("cut_x", right - 4.0);
    at(
        "cut_line",
        textgfx::baseline_of_middle(cut_y + label * 0.55, Face::Ui, label),
    );
    at("cut_y", cut_y);

    // The two rules: the cut across the plot, the marker down it.
    at("rule_l", layout.left - 12.0);
    at("rule_r", right + 12.0);
    at("plot_top", layout.base + layout.height);
    at("mark_x", layout.score_x(tail.score()));

    vars.insert("bar_a".to_string(), Var::Points(feet));
    vars.insert("bar_b".to_string(), Var::Points(heads));
    vars.insert(
        "bar_fill".to_string(),
        Var::Words(fills.into_iter().map(str::to_owned).collect()),
    );
    vars.insert(
        "axis_x_name".to_string(),
        Var::Text(AXIS_X.get(lang).to_owned()),
    );
    vars.insert(
        "axis_y_name".to_string(),
        Var::Text(AXIS_Y.get(lang).to_owned()),
    );
    vars.insert(
        "cut_label".to_string(),
        Var::Text(format!("{} 0.001", THRESHOLD.get(lang))),
    );
    vars
}

/// A power of ten as a variable name: `-12` is `m12`, so `gy_m12`.
///
/// A name may not carry a minus, and `gy12`/`gym12` would both be read as
/// twelve; the `m` is the only spelling that keeps the sign.
fn power_name(power: i32) -> String {
    if power < 0 {
        format!("m{}", -power)
    } else {
        power.to_string()
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Rebuilds the picture when a number behind it moves, and repaints the one
/// label the picture does not own.
///
/// No tick in the signature and nothing held back: the figure *is* the state.
/// What changes underneath is the dial — and the only thing a drag moves is the
/// whole staircase, up or down, by exactly the factor the library grew. `sync`
/// runs sixty times a second; the run does not, which is why the rebuild is
/// guarded by a fingerprint of the few numbers the drawing is measured from.
pub fn sync(
    demo: Res<Demo>,
    loc: Res<crate::loc::Loc>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut parts: Query<(&scene_figure::FigurePart, &mut Mesh2d)>,
    mut labels: ObservedLabels,
    mut drawn: Local<Option<u64>>,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let tail = &state.tail;
    let layout = state.layout;
    let lang = loc.lang;

    let id = tail_id(tail, layout);
    if *drawn != Some(id) {
        *drawn = Some(id);
        scene_figure::rebind(
            &mut meshes,
            &mut parts,
            "evalue",
            &vars(tail, layout, lang),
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

/// A number for "the run behind this picture", for deciding when to rebuild it.
///
/// Not a hash of the `Vars` — building those allocates once per bar — but of the
/// handful of things they are measured from: the score, the hits, the layout.
/// FNV-1a: a collision here costs one stale frame and nothing worse.
fn tail_id(tail: &Tail, layout: Layout) -> u64 {
    let hits = tail.hits().iter().map(|hit| hit.to_bits());
    let sizes = [
        layout.base,
        layout.height,
        layout.column,
        layout.bar,
        layout.text,
    ]
    .map(|value| value.to_bits() as u64);
    scene_figure::fingerprint(
        std::iter::once(tail.score().to_bits())
            .chain(hits)
            .chain(sizes),
    )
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

    /// The whole plot is `assets/scenes/evalue/figure.hxs`, and this is the
    /// contract between the two halves: the file asks for names, the scene
    /// supplies them, and the result is the frame, the bars and both rules.
    ///
    /// `scene_figure::compile` panics on an unbound name, so a file that asks
    /// for something the scene stopped handing over fails here rather than on
    /// the screen.
    #[test]
    fn the_whole_plot_is_a_figure_the_scene_can_fill() {
        let tail = Tail::build(EXAMPLES[0].params);
        let columns = tail.columns();
        for lang in [Lang::Zh, Lang::En] {
            let figure = crate::scene_figure::compile(
                "evalue",
                &vars(&tail, Layout::default(), lang),
            );
            let texts: Vec<&str> = figure
                .items
                .iter()
                .filter_map(|item| match item {
                    helixsvg::Item::Text { text, .. } => Some(text.as_str()),
                    _ => None,
                })
                .collect();
            // The ladder's two ends, one rung between them, and the score row.
            assert!(texts.contains(&"1e-12"), "{texts:?}");
            assert!(texts.contains(&"1e9"), "{texts:?}");
            assert!(texts.contains(&"1"), "{texts:?}");
            assert!(texts.contains(&"16") && texts.contains(&"40"), "{texts:?}");
            // The words are the scene's, not the file's: the file names the
            // slot, the scene hands over the sentence in this language.
            let cut = texts.iter().find(|text| text.contains("0.001"));
            assert!(cut.is_some(), "{texts:?}");
            assert!(
                texts.contains(&AXIS_X.get(lang)),
                "the score axis is named in the active language"
            );

            // Three layers: the frame (8 rungs as lines and labels, 4 scores,
            // 2 axis names, the cut's label, the axis line), then one rect per
            // column, then the cut and the marker.
            let frame = 1 + 8 + 8 + 4 + 1 + 1 + 1;
            assert_eq!(figure.splits, vec![frame, frame + columns], "{lang:?}");
            assert_eq!(figure.items.len(), frame + columns + 2, "{lang:?}");
            let bars = figure
                .items
                .iter()
                .filter(|item| matches!(item, helixsvg::Item::Rect { .. }))
                .count();
            assert_eq!(bars, columns, "one rect per column");
        }
    }

    /// Every word this scene prints is a key in `assets/scenes/evalue/copy.*.txt`.
    /// The prop is the screen's name, so it is checked by the placement test;
    /// the rest are here.
    #[test]
    fn every_string_this_scene_asks_for_is_in_its_files() {
        let phrases = [
            META.name,
            META.subtitle,
            META.tagline,
            QUERY,
            SCORE,
            CUT,
            AXIS_X,
            AXIS_Y,
            OBSERVED,
            THRESHOLD,
            LIBRARY_DIAL,
            SHORT,
            OVER,
            EXACT,
        ];
        for phrase in phrases {
            assert!(
                phrase.is_asset(),
                "evalue's copy lives in assets/scenes/evalue"
            );
            for lang in [Lang::Zh, Lang::En] {
                assert!(
                    phrase.resolved(lang).is_some(),
                    "a key in copy.{} is missing",
                    match lang {
                        Lang::Zh => "zh.txt",
                        Lang::En => "en.txt",
                    }
                );
            }
        }
    }
}
