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

use bevy::prelude::*;
use helixplay_core::fst::{self, Stage, Summary, Verdict};
use helixsvg::{Var, Vars};

use crate::copy::Fill;
use crate::ink;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{BuildCtx, Category, Meta, Phase, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_reel::{self, Still};
use crate::scene_story::{Model, Story};
use crate::textgfx::{self, Face};
use crate::theme;

/// Two bar columns on the left, the card and the ledger in the rail.
const PAGE: Template = Template::TableSidebar;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Fst,
    name: Phrase::asset("fst", "name"),
    subtitle: Phrase::asset("fst", "subtitle"),
    tagline: Phrase::asset("fst", "tagline"),
    template: PAGE,
    category: Category::Population,
    aliases: &["fst", "gst", "differentiation", "population"],
    // Empty: `handout.1`.. in the copy file, read by `Scene::handout`.
    handout: &[],
};

/// Column headings over the two samples.
const SAMPLE_ONE: Phrase = Phrase::asset("fst", "sample.one");
const SAMPLE_TWO: Phrase = Phrase::asset("fst", "sample.two");
const GAP_HEAD: Phrase = Phrase::asset("fst", "head.gap");
const SPLIT_HEAD: Phrase = Phrase::asset("fst", "head.split");

/// Card and ledger labels.
const CARD_P1: Phrase = Phrase::asset("fst", "card.p1");
const CARD_P2: Phrase = Phrase::asset("fst", "card.p2");
const CARD_GAP: Phrase = Phrase::asset("fst", "card.gap");
const CARD_HS: Phrase = Phrase::asset("fst", "card.hs");
const CARD_HT: Phrase = Phrase::asset("fst", "card.ht");
const CARD_BETWEEN: Phrase = Phrase::asset("fst", "card.between");
const LEDGER_HEAD: Phrase = Phrase::asset("fst", "ledger.head");
const LEDGER_BETWEEN: Phrase = Phrase::asset("fst", "ledger.between");
const LEDGER_POOLED: Phrase = Phrase::asset("fst", "ledger.pooled");

/// The stage heading over the bars.
const HEADING: Phrase = Phrase::asset("fst", "heading");

/// Width of the locus label column.
const LABEL_W: f32 = 62.0;
/// Width of the share column at the right end of the stage.
const SPLIT_W: f32 = 92.0;
/// Width of the gap column.
const GAP_W: f32 = 74.0;
/// Gap between the two samples' bars.
const BAR_GAP: f32 = 26.0;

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
    /// Right edge of the value column.
    pub card_value_x: f32,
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
    /// Places the two bar columns in the stage and the card in the rail.
    ///
    /// The old numbers were a fixed frame that happened to work in one window:
    /// the bars were 200 px wide whatever the stage had room for, and the card
    /// started at x = 210 — inside the stage, printed over the split column,
    /// with its second value column at 780, ten pixels past the right margin.
    /// Now the bars take the width the stage has left once the label, the gap
    /// and the split columns are cut out, and the card starts where the rail
    /// starts.
    pub fn compute(frame: &Frame, count: usize) -> Self {
        let stage = frame.main;
        let rail = frame.rail.unwrap_or(frame.main);
        let head_y = frame.head;
        let label_x = stage.min.x;
        let split_x = stage.max.x;
        let gap_x = split_x - SPLIT_W;
        let bar2_right = gap_x - GAP_W;
        let bar1_x = label_x + LABEL_W;
        let bar_width = ((bar2_right - bar1_x - BAR_GAP) * 0.5).max(80.0);
        let axis_y = head_y - 26.0;
        let top_y = axis_y - 34.0;
        // The rows fill what is left of the stage: the bar of the last locus
        // used to reach four pixels into the footer line under it.
        let row_gap =
            ((top_y - stage.min.y - 24.0) / (count.max(1) - 1) as f32).clamp(16.0, 30.0);
        Self {
            label_x,
            bar1_x,
            bar2_x: bar1_x + bar_width + BAR_GAP,
            bar_width,
            gap_x,
            split_x,
            head_y,
            axis_y,
            top_y,
            row_gap,
            card_head_y: head_y,
            card_label_x: rail.min.x,
            card_value_x: rail.max.x,
            card_row_y: head_y - 44.0,
            card_row_gap: 30.0,
            ledger_head_y: head_y - 216.0,
            ledger_row_y: head_y - 250.0,
            count_y: head_y - 300.0,
            strip_y: frame.foot.strip,
            note_y: frame.foot.note,
            closing_y: frame.foot.closing,
            text: 20.0,
            small: 15.0,
        }
    }

    /// Baseline of the panel heading.
    pub fn head_line(&self) -> f32 {
        textgfx::baseline_of_middle(self.head_y, Face::Ui, self.text * 1.15)
    }

    /// Baseline of the two sample headings.
    pub fn axis_line(&self) -> f32 {
        textgfx::baseline_of_middle(self.axis_y, Face::Ui, self.small)
    }

    /// Baseline of the frequency ruler under them.
    pub fn ruler_line(&self) -> f32 {
        textgfx::baseline_of_middle(self.axis_y - 19.0, Face::Mono, self.small * 0.8)
    }

    /// Baseline of a bar row: its label, its gap and its share.
    pub fn row_line(&self, index: usize) -> f32 {
        textgfx::baseline_of_middle(self.row_y(index), Face::Mono, self.small)
    }

    /// Baseline of the card's heading.
    pub fn card_head_line(&self) -> f32 {
        textgfx::baseline_of_middle(self.card_head_y, Face::Ui, self.text * 0.9)
    }

    /// Baseline of card row `row`, shared by its label and its value.
    pub fn card_line(&self, row: usize) -> f32 {
        textgfx::baseline_of_middle(
            self.card_row_y - row as f32 * self.card_row_gap,
            Face::Mono,
            self.text,
        )
    }

    /// Baseline of the ledger's heading.
    pub fn ledger_head_line(&self) -> f32 {
        textgfx::baseline_of_middle(self.ledger_head_y, Face::Ui, self.text * 0.9)
    }

    /// Baseline of a ledger row.
    pub fn ledger_line(&self, row: usize) -> f32 {
        textgfx::baseline_of_middle(
            self.ledger_row_y - row as f32 * 30.0,
            Face::Mono,
            self.text,
        )
    }

    /// Baseline of the counted line.
    pub fn counted_line(&self) -> f32 {
        textgfx::baseline_of_middle(self.count_y, Face::Ui, self.small)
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

/// What this screen offers and how it says it.
///
/// The walk itself — which example is open, its run, its geometry, the rebuild
/// after a switch — belongs to [`Story`]; this type only holds what is `fst`'s
/// own: the specimens, their arithmetic, the numbers each tick's sentences talk
/// about, and the drawing. The sentences themselves are in
/// `assets/scenes/fst/copy.*.txt`, and `assets/scenes/fst/figure.hxs` says where
/// each one goes.
pub struct Fst;

/// The open specimen and its run.
pub type State = Story<Fst>;

impl Model for Fst {
    type Trace = fst::Trace;
    type Example = &'static fst::Example;
    type Plan = Board;

    const SCENE: Scene = Scene::Fst;
    const TEMPLATE: Template = PAGE;

    fn examples() -> &'static [Self::Example] {
        &fst::EXAMPLES
    }

    fn id(example: &Self::Example) -> &'static str {
        example.id
    }

    /// Opens on the two samples with most of their diversity still inside.
    fn name(example: &Self::Example, lang: Lang) -> &'static str {
        match lang {
            Lang::Zh => example.zh,
            Lang::En => example.en,
        }
    }

    fn trace(example: &'static Self::Example) -> fst::Trace {
        fst::trace(example)
    }

    fn plan(frame: &Frame, _example: &Self::Example, trace: &fst::Trace) -> Board {
        Board::compute(frame, trace.count())
    }

    fn timeline_len(trace: &fst::Trace) -> usize {
        trace.timeline_len()
    }

    fn speed() -> f32 {
        2.0
    }

    fn phase(trace: &fst::Trace, tick: usize) -> Phase {
        match trace.stage(tick) {
            Stage::Ask | Stage::Report => Phase::Test,
            Stage::Walk => Phase::Tally,
            Stage::Sum => Phase::Ratio,
        }
    }

    fn stats(story: &Story<Self>, tick: usize, lang: Lang) -> Vec<String> {
        let trace = &story.trace;
        let values = fill(trace, tick, lang);
        // The last row swaps from "counted so far" to the ratio once the
        // division happens: the panel is about the run, not about the cursor.
        let last = match trace.stage(tick) {
            Stage::Ask | Stage::Walk => "stat.counted.line",
            Stage::Sum | Stage::Report => "stat.ratio.line",
        };
        vec![
            say("stat.loci.line", lang, &values),
            say("stat.each.line", lang, &values),
            say("stat.gap.line", lang, &values),
            say(last, lang, &values),
        ]
    }

    fn narration(story: &Story<Self>, tick: usize, lang: Lang) -> String {
        let trace = &story.trace;
        match nar_key(trace.stage(tick)) {
            // Before the walk there is nothing this screen can say that the
            // specimen has not already said.
            None => match lang {
                Lang::Zh => story.example().question.to_owned(),
                Lang::En => story.example().question_en.to_owned(),
            },
            Some(key) => say(key, lang, &fill(trace, tick, lang)),
        }
    }

    fn paint(ctx: &mut BuildCtx, story: &Story<Self>) {
        let lang = ctx.lang;
        let stills = (0..story.trace.timeline_len())
            .map(|tick| still(story, tick, lang))
            .collect();
        scene_reel::mount(ctx, stills, ViewMarker::Fst);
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

/// The card's heading: which locus is under it, or that nothing is yet.
fn card_head(trace: &fst::Trace, tick: usize, lang: Lang) -> String {
    let count = trace.count();
    match card_locus(trace, tick) {
        None => say("card.none", lang, &Fill::new()),
        Some(index) => match trace.stage(tick) {
            // The division and the report belong to no single row.
            Stage::Sum | Stage::Report => {
                say("card.all", lang, &Fill::new().with("count", count))
            }
            _ => say(
                "card.at",
                lang,
                &Fill::new().with("index", index + 1).with("count", count),
            ),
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

/// This screen's copy directory, so the calls below read as sentences.
const DIR: &str = "fst";

/// A sentence from `assets/scenes/fst/copy.*.txt`, holes filled.
fn say(key: &str, lang: Lang, fill: &Fill<'_>) -> String {
    crate::copy::say(DIR, key, lang, fill)
}

/// The numbers every sentence on this screen may mention, filled once a tick.
///
/// One table for the whole screen rather than one per sentence: a stage asks
/// for the holes it needs and leaves the rest. The names are the ones in
/// `copy.*.txt`, and a value that means two different things carries two names
/// — the locus's difference is `gap`, the run's average is `mean` — because a
/// table with one name for two meanings would print whichever was filled last.
///
/// Every number is spelt here, and nowhere else: the drawing and the sentence
/// read the same string, so the screen cannot show 0.187 in one place and
/// 0.19 in another.
fn fill(trace: &fst::Trace, tick: usize, lang: Lang) -> Fill<'static> {
    let step = trace.step(tick);
    let summary = trace.summary();
    let locus = trace.locus(step.locus.unwrap_or(0));
    let verdict = verdict_text(summary, lang);
    Fill::new()
        .with("index", step.locus.unwrap_or(0) + 1)
        .with("count", trace.count())
        .with("walked", step.walked)
        .with("total", trace.count())
        .with("sample", fst::SAMPLE)
        .with("p1", fst::show(locus.p1()))
        .with("p2", fst::show(locus.p2()))
        .with("hs", fst::show(locus.within()))
        .with("ht", fst::show(locus.pooled()))
        .with("gap", fst::show(locus.between()))
        .with("between", fst::show(step.between))
        .with("running", fst::show(step.between))
        .with("pooled", fst::show(step.pooled))
        .with("ratio", fst::show(summary.fst()))
        .with("mean", fst::show(summary.gap))
        .with("mean_hs", fst::show(summary.within))
        .with("ceiling", fst::show(summary.ceiling()))
        .with("share", format!("{:.0}", 100.0 * summary.share()))
        .with("verdict", verdict)
}

/// The narration key of a stage; `None` before the walk, when the specimen's
/// own question is the line.
fn nar_key(stage: Stage) -> Option<&'static str> {
    match stage {
        Stage::Ask => None,
        Stage::Walk => Some("nar.walk"),
        Stage::Sum => Some("nar.sum"),
        Stage::Report => Some("nar.report"),
    }
}

/// The arithmetic under the rows: what this locus adds, then the division.
fn strip_text(trace: &fst::Trace, tick: usize, lang: Lang) -> String {
    let key = match trace.stage(tick) {
        Stage::Ask => "strip.ask",
        Stage::Walk => "strip.walk",
        Stage::Sum => "strip.sum",
        Stage::Report => "strip.report",
    };
    say(key, lang, &fill(trace, tick, lang))
}

/// The one thing worth saying under the arithmetic.
fn note_text(trace: &fst::Trace, tick: usize, lang: Lang) -> String {
    let key = match trace.stage(tick) {
        Stage::Ask => "note.ask",
        Stage::Walk => "note.walk",
        Stage::Sum => "note.sum",
        Stage::Report => "note.report",
    };
    say(key, lang, &Fill::new())
}

/// Which of the four verdicts this run earned.
fn verdict_key(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Open => "verdict.open",
        Verdict::Partly => "verdict.partly",
        Verdict::Mostly => "verdict.mostly",
        Verdict::Split => "verdict.split",
    }
}

/// What the ratio is worth, in one sentence about this dataset.
fn verdict_text(summary: &Summary, lang: Lang) -> String {
    say(verdict_key(summary.verdict()), lang, &Fill::new())
}

/// The last line: what the frequency gap would have said instead.
///
/// Empty until the report, because until then there is nothing to compare.
fn closing_line(trace: &fst::Trace, lang: Lang) -> String {
    let key = if trace.summary().within <= 0.0 {
        // Both samples fixed: the ceiling collapses onto 1 and the two
        // readings agree, which is the one case worth naming.
        "closing.fixed"
    } else {
        "closing.main"
    };
    let last = trace.timeline_len().saturating_sub(1);
    say(key, lang, &fill(trace, last, lang))
}

/// A number under the name `figure.hxs` spells it with.
fn at(vars: &mut Vars, name: &str, value: f32) {
    vars.insert(name.to_string(), Var::Num(value));
}

/// A point the same way.
fn point(vars: &mut Vars, name: &str, at: Vec2) {
    vars.insert(name.to_string(), Var::Point(at.x, at.y));
}

/// A colour as the file writes one: `#rrggbbaa`, eight bits a channel.
///
/// The language does no arithmetic on colours, so a tint the scene computes —
/// the accent at 70% for a locus the walk has not reached — arrives already
/// mixed.
fn word(vars: &mut Vars, name: &str, color: Color) {
    vars.insert(name.to_string(), Var::Word(ink::hex(color)));
}

/// A sentence the file prints.
fn text(vars: &mut Vars, name: &str, value: &str) {
    vars.insert(name.to_string(), Var::Text(value.to_owned()));
}

/// Everything `assets/scenes/fst/figure.hxs` needs to say this tick.
///
/// The drawing's own shape — where a row's three columns sit, which face a
/// number is set in, which sentences the screen has — is in the file. What is
/// here is only what this tick decides: which rows the walk has reached, what
/// the card is showing, what the arithmetic came to.
fn vars(story: &State, tick: usize, lang: Lang) -> Vars {
    let board = story.plan;
    let trace = &story.trace;
    let step = trace.step(tick);
    let stage = trace.stage(tick);
    let count = trace.count();
    let mut vars = Vars::new();

    // One point per single-line label.
    let left = board.label_x - 4.0;
    point(&mut vars, "heading_at", Vec2::new(left, board.head_line()));
    point(
        &mut vars,
        "sample_one_at",
        Vec2::new(board.bar1_x, board.axis_line()),
    );
    point(
        &mut vars,
        "sample_two_at",
        Vec2::new(board.bar2_x, board.axis_line()),
    );
    point(
        &mut vars,
        "gap_head_at",
        Vec2::new(board.gap_x, board.axis_line()),
    );
    point(
        &mut vars,
        "split_head_at",
        Vec2::new(board.split_x, board.axis_line()),
    );
    point(
        &mut vars,
        "card_head_at",
        Vec2::new(board.card_label_x, board.card_head_line()),
    );
    point(
        &mut vars,
        "ledger_head_at",
        Vec2::new(board.card_label_x, board.ledger_head_line()),
    );
    point(
        &mut vars,
        "counted_at",
        Vec2::new(board.card_label_x, board.counted_line()),
    );
    point(&mut vars, "strip_at", Vec2::new(left, board.strip_y));
    point(&mut vars, "note_at", Vec2::new(left, board.note_y));
    point(&mut vars, "closing_at", Vec2::new(left, board.closing_y));

    // The five sizes the screen uses.
    at(&mut vars, "heading_size", board.text * 1.15);
    at(&mut vars, "head_size", board.text * 0.9);
    at(&mut vars, "strip_size", board.text * 1.08);
    at(&mut vars, "ruler_size", board.small * 0.8);
    at(&mut vars, "small", board.small);
    at(&mut vars, "text", board.text);

    // The frequency ruler: three ticks, one run of two bases each.
    let line = board.ruler_line();
    let ruler = |shift: f32| {
        vec![
            (board.bar1_x + board.bar_width * shift, line),
            (board.bar2_x + board.bar_width * shift, line),
        ]
    };
    vars.insert("ruler_zero".to_string(), Var::Points(ruler(0.0)));
    vars.insert("ruler_half".to_string(), Var::Points(ruler(0.5)));
    vars.insert("ruler_one".to_string(), Var::Points(ruler(1.0)));
    word(&mut vars, "dim75", theme::TEXT_DIM.with_alpha(0.75));

    // The marks: a track and a fill for each column of each row, the diagonal
    // joining the two columns of a row, and the band over the locus under the
    // cursor. Each is a pair of corners, so they arrive as runs and the file
    // copies one statement per row — the bars are the run's arithmetic, and a
    // tick is drawn in one go rather than edited after the fact.
    let mut track_a = Vec::with_capacity(count * 2);
    let mut track_b = Vec::with_capacity(count * 2);
    let mut fill_a = Vec::with_capacity(count * 2);
    let mut fill_b = Vec::with_capacity(count * 2);
    let mut fill_color = Vec::with_capacity(count * 2);
    let mut link_a = Vec::with_capacity(count);
    let mut link_b = Vec::with_capacity(count);
    let mut link_color = Vec::with_capacity(count);
    for row in 1..=count {
        let locus = trace.locus(row - 1);
        let walked = row <= step.walked;
        let y = board.row_y(row);
        for (sample, base) in [(0, board.bar1_x), (1, board.bar2_x)] {
            // The two columns lean apart: the first sits five above its row's
            // centre, the second five below, and the diagonal spans the gap.
            let lift = if sample == 0 { 5.0 } else { -5.0 };
            let top = y + lift - 5.0;
            let bottom = y + lift + 5.0;
            track_a.push((base, top));
            track_b.push((base + board.bar_width, bottom));
            let frequency = if sample == 0 { locus.p1() } else { locus.p2() };
            // A bar at frequency zero is still one pixel: a row that keeps
            // nothing inside has to look like a row, not like a missing one.
            let width = (board.bar_width * frequency as f32).max(1.0);
            fill_a.push((base, top));
            fill_b.push((base + width, bottom));
            fill_color.push(ink::hex(if !walked {
                theme::GAP.with_alpha(0.55)
            } else if sample == 0 {
                theme::ACCENT
            } else {
                theme::WARM
            }));
        }
        link_a.push((board.bar_end(0, locus.p1()), y + 5.0));
        link_b.push((board.bar_end(1, locus.p2()), y - 5.0));
        link_color.push(ink::hex(if walked {
            theme::GAP
        } else {
            theme::GAP.with_alpha(0.35)
        }));
    }
    vars.insert("track_a".to_string(), Var::Points(track_a));
    vars.insert("track_b".to_string(), Var::Points(track_b));
    vars.insert("fill_a".to_string(), Var::Points(fill_a));
    vars.insert("fill_b".to_string(), Var::Points(fill_b));
    vars.insert("fill_color".to_string(), Var::Words(fill_color));
    vars.insert("link_a".to_string(), Var::Points(link_a));
    vars.insert("link_b".to_string(), Var::Points(link_b));
    vars.insert("link_color".to_string(), Var::Words(link_color));

    // The cursor band: one row, and no row at all before the walk starts. The
    // empty run is the whole statement's absence (`docs/HELIXSVG.md` §2.10).
    let (mut cursor_a, mut cursor_b) = (Vec::new(), Vec::new());
    if let Some(index) = step.locus {
        let half_x = (board.split_x - board.label_x + 26.0) / 2.0;
        let center = Vec2::new(
            (board.label_x + board.split_x) / 2.0 - 12.0,
            board.row_y(index + 1),
        );
        cursor_a.push((center.x - half_x, center.y - board.row_gap / 2.0));
        cursor_b.push((center.x + half_x, center.y + board.row_gap / 2.0));
    }
    vars.insert("cursor_a".to_string(), Var::Points(cursor_a));
    vars.insert("cursor_b".to_string(), Var::Points(cursor_b));
    word(&mut vars, "cursor_fill", theme::ACCENT.with_alpha(0.09));

    // Twelve rows: three runs of points, three of strings, three of colours.
    let mut label_at = Vec::with_capacity(count);
    let mut gap_at = Vec::with_capacity(count);
    let mut split_at = Vec::with_capacity(count);
    let mut names = Vec::with_capacity(count);
    let mut gaps = Vec::with_capacity(count);
    let mut splits = Vec::with_capacity(count);
    let mut name_color = Vec::with_capacity(count);
    let mut gap_color = Vec::with_capacity(count);
    let mut split_color = Vec::with_capacity(count);
    for row in 1..=count {
        let locus = trace.locus(row - 1);
        let line = board.row_line(row);
        label_at.push((board.label_x, line));
        gap_at.push((board.gap_x, line));
        split_at.push((board.split_x, line));
        names.push(format!("L{row:02}"));
        gaps.push(fst::show(locus.gap()));
        // The share is blank until the walk reaches the locus; a blank run is
        // zero wide, which is what keeps the right edge straight.
        splits.push(if row <= step.walked {
            format!("+{}", fst::show(locus.between()))
        } else {
            String::new()
        });
        let focus = step.locus == Some(row - 1);
        name_color.push(ink::hex(if focus {
            theme::TEXT
        } else if row <= step.walked {
            theme::TEXT_SECONDARY
        } else {
            theme::TEXT_DIM
        }));
        gap_color.push(ink::hex(if focus { theme::TEXT } else { theme::TEXT_DIM }));
        split_color.push(ink::hex(if focus {
            theme::ACCENT
        } else {
            theme::ACCENT.with_alpha(0.7)
        }));
    }
    vars.insert("row_label_at".to_string(), Var::Points(label_at));
    vars.insert("row_gap_at".to_string(), Var::Points(gap_at));
    vars.insert("row_split_at".to_string(), Var::Points(split_at));
    vars.insert("row_names".to_string(), Var::Texts(names));
    vars.insert("row_gaps".to_string(), Var::Texts(gaps));
    vars.insert("row_splits".to_string(), Var::Texts(splits));
    vars.insert("row_name_color".to_string(), Var::Words(name_color));
    vars.insert("row_gap_color".to_string(), Var::Words(gap_color));
    vars.insert("row_split_color".to_string(), Var::Words(split_color));

    // The card: six named rows, each a label and a right-aligned value.
    let values = card_values(trace, tick);
    let card = [CARD_P1, CARD_P2, CARD_GAP, CARD_HS, CARD_HT, CARD_BETWEEN];
    let mut card_label_at = Vec::with_capacity(card.len());
    let mut card_value_at = Vec::with_capacity(card.len());
    let mut card_labels = Vec::with_capacity(card.len());
    let mut card_values_text = Vec::with_capacity(card.len());
    let mut card_value_color = Vec::with_capacity(card.len());
    for (row, phrase) in card.iter().enumerate() {
        let line = board.card_line(row);
        card_label_at.push((board.card_label_x, line));
        card_value_at.push((board.card_value_x, line));
        card_labels.push(phrase.get(lang).to_owned());
        card_values_text.push(values[row].clone());
        card_value_color.push(ink::hex(match row {
            2 => theme::TEXT,
            5 => theme::ACCENT,
            _ => theme::TEXT_SECONDARY,
        }));
    }
    vars.insert("card_label_at".to_string(), Var::Points(card_label_at));
    vars.insert("card_value_at".to_string(), Var::Points(card_value_at));
    vars.insert("card_labels".to_string(), Var::Texts(card_labels));
    vars.insert("card_values".to_string(), Var::Texts(card_values_text));
    vars.insert("card_value_color".to_string(), Var::Words(card_value_color));

    // The ledger: two totals, one of them the numerator.
    let ledger = [LEDGER_BETWEEN, LEDGER_POOLED];
    let totals = [fst::show(step.between), fst::show(step.pooled)];
    let mut ledger_label_at = Vec::with_capacity(ledger.len());
    let mut ledger_value_at = Vec::with_capacity(ledger.len());
    let mut ledger_labels = Vec::with_capacity(ledger.len());
    let mut ledger_value_color = Vec::with_capacity(ledger.len());
    for (row, phrase) in ledger.iter().enumerate() {
        let line = board.ledger_line(row);
        ledger_label_at.push((board.card_label_x, line));
        ledger_value_at.push((board.card_value_x, line));
        ledger_labels.push(phrase.get(lang).to_owned());
        ledger_value_color.push(ink::hex(if row == 0 {
            theme::ACCENT
        } else {
            theme::TEXT
        }));
    }
    vars.insert("ledger_label_at".to_string(), Var::Points(ledger_label_at));
    vars.insert("ledger_value_at".to_string(), Var::Points(ledger_value_at));
    vars.insert("ledger_labels".to_string(), Var::Texts(ledger_labels));
    vars.insert("ledger_values".to_string(), Var::Texts(totals.to_vec()));
    vars.insert(
        "ledger_value_color".to_string(),
        Var::Words(ledger_value_color),
    );

    // The words that stand alone.
    text(&mut vars, "heading", HEADING.get(lang));
    text(&mut vars, "sample_one", SAMPLE_ONE.get(lang));
    text(&mut vars, "sample_two", SAMPLE_TWO.get(lang));
    text(&mut vars, "gap_head", GAP_HEAD.get(lang));
    text(&mut vars, "split_head", SPLIT_HEAD.get(lang));
    text(&mut vars, "ledger_head", LEDGER_HEAD.get(lang));
    text(&mut vars, "card_head", &card_head(trace, tick, lang));
    text(
        &mut vars,
        "counted",
        &say("stat.counted.line", lang, &fill(trace, tick, lang)),
    );
    text(&mut vars, "strip", &strip_text(trace, tick, lang));
    text(&mut vars, "note", &note_text(trace, tick, lang));
    let closing = if stage == Stage::Report {
        closing_line(trace, lang)
    } else {
        String::new()
    };
    text(&mut vars, "closing", &closing);
    word(
        &mut vars,
        "closing_color",
        if stage == Stage::Report {
            theme::TEXT_SECONDARY
        } else {
            theme::TEXT_DIM
        },
    );
    vars
}

/// One tick's whole picture: the screen's file, compiled against that tick's
/// numbers.
///
/// The bars, the diagonal and the cursor band are in the file with everything
/// else, so a tick is one compile and nothing else — no entity is spawned,
/// moved or recoloured, and tick `t` cannot inherit anything from tick `t - 1`.
fn still(story: &State, tick: usize, lang: Lang) -> Still {
    Still::of(scene_figure::compile("fst", &vars(story, tick, lang)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use helixplay_core::fst::EXAMPLES;

    use crate::cli::Options;
    use crate::scene::Driver;

    fn state(index: usize) -> State {
        let mut state = State::new(&Options::default());
        state.index = index;
        state.rebuild();
        state
    }

    fn frame() -> Frame {
        Frame::of(Vec2::new(1600.0, 900.0), PAGE)
    }

    #[test]
    fn the_bars_fill_the_stage_and_stop_before_the_share_column() {
        let frame = frame();
        let board = Board::compute(&frame, 12);
        let stage = frame.main;
        assert!((board.label_x - stage.min.x).abs() < 1e-4);
        assert!((board.split_x - stage.max.x).abs() < 1e-4);
        // The second bar ends where the gap column starts, and the two bars
        // share whatever the stage had left.
        let bar2_end = board.bar2_x + board.bar_width;
        assert!(
            (bar2_end - (board.gap_x - GAP_W)).abs() < 1e-3,
            "{bar2_end}"
        );
        assert!(board.bar_width > 200.0, "{}", board.bar_width);
        // Every row stays inside the stage, above the first footer line.
        let last = board.row_y(12);
        assert!(last - 5.0 > stage.min.y, "{last}");
        assert!(last > board.strip_y, "{last}");
    }

    #[test]
    fn the_card_sits_in_the_rail_and_its_values_end_at_its_edge() {
        let frame = frame();
        let board = Board::compute(&frame, 12);
        let rail = frame.rail.expect("a board has a rail");
        assert!((board.card_label_x - rail.min.x).abs() < 1e-4);
        assert!((board.card_value_x - rail.max.x).abs() < 1e-4);
        // Six rows, one under another, and the ledger under them.
        for row in 1..6 {
            assert!(board.card_line(row) < board.card_line(row - 1));
        }
        assert!(board.ledger_head_line() < board.card_line(5));
        assert!(board.counted_line() > frame.main.min.y);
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

    /// Every sentence this screen can say, on every tick, in both languages.
    ///
    /// This is a coverage test, not a spelling test: a template with a hole the
    /// scene never fills panics in `copy::say`, and a stage with no key at all
    /// panics in the same place. Both are the failure a golden dump would only
    /// show as a blank line.
    #[test]
    fn every_sentence_renders_on_every_tick() {
        for (index, example) in EXAMPLES.iter().enumerate() {
            let state = state(index);
            for tick in 0..state.trace.timeline_len() {
                for lang in [Lang::Zh, Lang::En] {
                    let trace = &state.trace;
                    assert!(!state.narration(tick, lang).trim().is_empty());
                    assert_eq!(state.stats(tick, lang).len(), 4);
                    assert!(!strip_text(trace, tick, lang).trim().is_empty());
                    assert!(!note_text(trace, tick, lang).trim().is_empty());
                    assert!(!card_head(trace, tick, lang).trim().is_empty());
                    assert!(
                        !example.id.is_empty(),
                        "the specimen keeps its id at {tick}"
                    );
                }
            }
            assert!(!closing_line(&state.trace, Lang::Zh).trim().is_empty());
            assert!(!closing_line(&state.trace, Lang::En).trim().is_empty());
        }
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
    fn every_tick_compiles_to_the_same_run_of_words() {
        // The text pool is indexed by position: label n of one tick has to be
        // the same statement as label n of the next. A run whose length leaked
        // into the drawing (a list that grows) would shift every label after
        // it, silently, onto the wrong words.
        let mut slot_count = None;
        for (index, example) in EXAMPLES.iter().enumerate() {
            let state = state(index);
            for tick in 0..state.trace.timeline_len() {
                for lang in [Lang::Zh, Lang::En] {
                    let figure = scene_figure::compile("fst", &vars(&state, tick, lang));
                    let texts = figure
                        .items
                        .iter()
                        .filter(|item| matches!(item, helixsvg::Item::Text { .. }))
                        .count();
                    match slot_count {
                        None => slot_count = Some(texts),
                        Some(count) => assert_eq!(
                            texts, count,
                            "{} tick {tick} in {lang:?}",
                            example.id
                        ),
                    }
                }
            }
        }
        assert_eq!(slot_count, Some(69));
    }

    #[test]
    fn the_file_prints_the_numbers_the_scene_computes() {
        let state = state(0);
        let figure = scene_figure::compile("fst", &vars(&state, 3, Lang::Zh));
        let words: Vec<&str> = figure
            .items
            .iter()
            .filter_map(|item| match item {
                helixsvg::Item::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        // The card's six values, in the order the file asks for them.
        assert!(words.contains(&"0.7"), "{words:?}");
        assert!(words.contains(&"0.45"), "{words:?}");
        // The row that has been counted says what it added; the ones after it
        // are blank, and a blank run is what keeps the column's edge straight.
        assert!(words.contains(&"+0.08"), "{words:?}");
        assert!(words.iter().filter(|word| word.is_empty()).count() >= 8);
        // The closing line waits for the report, like every other screen.
        let last = state.trace.timeline_len() - 1;
        let report = scene_figure::compile("fst", &vars(&state, last, Lang::Zh));
        let closing = report
            .items
            .iter()
            .rev()
            .find_map(|item| match item {
                helixsvg::Item::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .expect("the closing line is the last label");
        assert!(closing.contains("Gst"), "{closing}");
    }

    /// Every tick is a whole picture: both columns, every row, and no mark
    /// borrowed from the tick before it.
    #[test]
    fn every_still_draws_both_columns_of_bars() {
        for (index, example) in EXAMPLES.iter().enumerate() {
            let state = state(index);
            let count = state.trace.count();
            for tick in 0..state.trace.timeline_len() {
                let still = still(&state, tick, Lang::Zh);
                let rects = still
                    .items
                    .iter()
                    .filter(|item| matches!(item, helixsvg::Item::Rect { .. }))
                    .count();
                let lines = still
                    .items
                    .iter()
                    .filter(|item| matches!(item, helixsvg::Item::Line { .. }))
                    .count();
                // A track and a bar for each of the two columns of each row,
                // plus the cursor band when there is a row under the cursor.
                let band = usize::from(state.trace.step(tick).locus.is_some());
                assert_eq!(rects, count * 4 + band, "{}: tick {tick}", example.id);
                assert_eq!(lines, count, "{}: tick {tick}", example.id);
            }
        }
    }

    /// A bar ends where its own frequency says, on every row of both columns —
    /// and a row that keeps nothing inside is still one pixel of bar, not a
    /// hole in the column.
    #[test]
    fn a_bar_ends_where_its_frequency_says() {
        let state = state(0);
        let board = Board::compute(&frame(), state.trace.count());
        let ended = |still: &Still, base: f32, top: f32, to: f32| {
            still.items.iter().any(|item| {
                matches!(
                    item,
                    helixsvg::Item::Rect { min, max, .. }
                        if (min.x - base).abs() < 1e-3
                            && (min.y - top).abs() < 1e-3
                            && (max.x - to).abs() < 1e-3
                )
            })
        };
        // The report counts every row, so every bar is at full colour by then.
        let still = still(&state, state.trace.timeline_len() - 1, Lang::Zh);
        for row in 1..=state.trace.count() {
            let locus = state.trace.locus(row - 1);
            for (sample, base) in [(0, board.bar1_x), (1, board.bar2_x)] {
                let frequency = if sample == 0 { locus.p1() } else { locus.p2() };
                let top = board.row_y(row) + if sample == 0 { 0.0 } else { -10.0 };
                let width = (board.bar_width * frequency as f32).max(1.0);
                assert!(
                    ended(&still, base, top, base + width),
                    "row {row} column {sample}: no bar of {width} at {base}"
                );
                // The track is its own full-length box under the bar.
                assert!(ended(&still, base, top, base + board.bar_width));
            }
        }
    }

    /// The band is the cursor, so it moves with it and is absent before the
    /// walk starts.
    #[test]
    fn the_band_sits_on_the_row_under_the_cursor() {
        let state = state(0);
        let board = Board::compute(&frame(), state.trace.count());
        let band = |tick: usize| {
            let still = still(&state, tick, Lang::Zh);
            let width = board.split_x - board.label_x + 26.0;
            still.items.iter().find_map(|item| match item {
                helixsvg::Item::Rect { min, max, .. }
                    if (max.x - min.x - width).abs() < 1e-3 =>
                {
                    Some(((min.y + max.y) / 2.0, max.y - min.y))
                }
                _ => None,
            })
        };
        assert_eq!(band(0), None);
        let (center, height) = band(3).expect("a band over the third locus");
        assert!((center - board.row_y(3)).abs() < 1e-3, "{center}");
        assert!((height - board.row_gap).abs() < 1e-3, "{height}");
    }

    #[test]
    fn the_bands_sit_on_their_rows() {
        let board = Board::compute(&frame(), 12);
        assert!(board.row_y(1) > board.row_y(2));
        assert!((board.row_y(1) - board.top_y).abs() < 1e-6);
        // A bar at frequency one ends exactly at the track's end.
        assert!((board.bar_end(0, 1.0) - (board.bar1_x + board.bar_width)).abs() < 1e-6);
        assert!((board.bar_end(1, 0.0) - board.bar2_x).abs() < 1e-6);
    }

    #[test]
    fn the_rows_are_all_inside_the_frame() {
        let board = Board::compute(&frame(), 12);
        // The last row sits above the division line, and the first below the
        // column headings.
        assert!(board.row_y(12) > board.strip_y);
        assert!(board.row_y(1) < board.axis_y);
        assert!(board.row_y(12) - board.row_gap / 2.0 > board.note_y);
    }
}
