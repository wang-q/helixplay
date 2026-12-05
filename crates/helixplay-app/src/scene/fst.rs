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
use helixplay_core::fst::{self, Stage};
use helixsvg::{Var, Vars, spell};

use crate::copy;
use crate::ink;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{BuildCtx, Category, Meta, Phase, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_reel::{self, Still};
use crate::scene_story::{Model, Story};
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
    type Plan = Frame;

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

    /// 这一屏的版面在 `assets/scenes/fst/figure.hxs` 里：场景只需要知道窗口把页
    /// 切在哪儿，剩下的列宽、行距、卡片的每一行都是图自己算的。
    fn plan(frame: &Frame, _example: &Self::Example, _trace: &fst::Trace) -> Frame {
        *frame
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
        let values = facts(trace, tick, lang);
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
        let stage = trace.stage(tick);
        if stage == Stage::Ask {
            // Before the walk there is nothing this screen can say that the
            // specimen has not already said.
            return match lang {
                Lang::Zh => story.example().question.to_owned(),
                Lang::En => story.example().question_en.to_owned(),
            };
        }
        say(
            &format!("nar.{}", stage.key()),
            lang,
            &facts(trace, tick, lang),
        )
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

/// One number the card prints, named the way `card.rows` names it.
///
/// Empty while there is no locus to show: a blank run is zero wide, so the
/// card keeps its right edge.
fn card_value(name: &str, locus: Option<fst::Locus>) -> String {
    let Some(locus) = locus else {
        return String::new();
    };
    let value = match name {
        "p1" => locus.p1(),
        "p2" => locus.p2(),
        "gap" => locus.gap(),
        "hs" => locus.within(),
        "ht" => locus.pooled(),
        "between" => locus.between(),
        other => panic!("`card.rows` has no value called `{other}`"),
    };
    spell(value, 2)
}

/// One total the ledger prints, named the way `ledger.rows` names it.
fn ledger_value(name: &str, step: fst::Step) -> String {
    match name {
        "between" => spell(step.between, 2),
        "pooled" => spell(step.pooled, 2),
        other => panic!("`ledger.rows` has no value called `{other}`"),
    }
}

/// The colour a row's ink names.
fn ink_of(ink: copy::Ink) -> Color {
    match ink {
        copy::Ink::Secondary => theme::TEXT_SECONDARY,
        copy::Ink::Text => theme::TEXT,
        copy::Ink::Accent => theme::ACCENT,
    }
}

/// A panel row's label: `<panel>.<name>` in the copy file.
///
/// The name in `card.rows` is both what the row is worth and what it is called,
/// so one word in the copy file supplies both halves and the scene never keeps
/// a parallel list of labels.
fn label(dir: &str, panel: &str, name: &str, lang: Lang) -> String {
    let key = format!("{panel}.{name}");
    copy::lookup(dir, &key, lang)
        .unwrap_or_else(|| panic!("assets/scenes/{dir}/copy.zh.txt: no `{key}`"))
        .to_owned()
}

/// This screen's copy directory, so the calls below read as sentences.
const DIR: &str = "fst";

/// A sentence from `assets/scenes/fst/copy.*.txt`, holes filled.
fn say(key: &str, lang: Lang, vars: &Vars) -> String {
    crate::copy::say(DIR, key, lang, vars)
}

/// The numbers (and the one sentence) every line on this screen may mention.
///
/// One bag for the whole screen, and the same bag the drawing is compiled
/// against: a sentence's `{gap}` and a mark's `$gap` are one value, spelled
/// once. A name that would mean two things keeps two names — the locus's
/// difference is `gap`, the run's average is `mean` — because a bag with one
/// name for two meanings would print whichever was written last.
///
/// Nothing here is a string: a number goes in as a number and the language
/// writes it out where the sentence asks (`{gap:2}`), so the screen cannot show
/// 0.187 in one place and 0.19 in another.
fn facts(trace: &fst::Trace, tick: usize, lang: Lang) -> Vars {
    let step = trace.step(tick);
    let summary = trace.summary();
    let locus = card_locus(trace, tick).map(|index| trace.locus(index));
    let mut vars = Vars::new();
    at(
        &mut vars,
        "index",
        (step.locus.map(|i| i + 1).unwrap_or(0)) as f32,
    );
    at(&mut vars, "count", trace.count() as f32);
    at(&mut vars, "walked", step.walked as f32);
    at(&mut vars, "total", trace.count() as f32);
    at(&mut vars, "sample", f32::from(fst::SAMPLE));
    let each = |pick: fn(&fst::Locus) -> f64| locus.map_or(0.0, |l| pick(&l));
    at(&mut vars, "p1", each(|l| l.p1()));
    at(&mut vars, "p2", each(|l| l.p2()));
    at(&mut vars, "hs", each(|l| l.within()));
    at(&mut vars, "ht", each(|l| l.pooled()));
    // `gap` is what a sentence means by the word: this locus's Ht - Hs. The
    // difference of the two frequencies is a different number (the card's
    // `card.gap`), and no sentence asks a hole for it.
    at(&mut vars, "gap", each(|l| l.between()));
    at(&mut vars, "between", step.between);
    at(&mut vars, "running", step.between);
    at(&mut vars, "pooled", step.pooled);
    at(&mut vars, "ratio", summary.fst());
    at(&mut vars, "mean", summary.gap);
    at(&mut vars, "mean_hs", summary.within);
    at(&mut vars, "ceiling", summary.ceiling());
    at(&mut vars, "share", 100.0 * summary.share());
    text(
        &mut vars,
        "verdict",
        tpl(&format!("verdict.{}", summary.verdict().key()), lang),
    );
    vars
}

/// The card's heading, by key: which locus is under it, or that nothing is yet.
///
/// The sentence is a template — its `{index}` and `{count}` are `facts` — so the
/// figure writes the numbers into it, and this function only decides *which*
/// sentence this tick gets.
fn card_key(trace: &fst::Trace, tick: usize) -> &'static str {
    match card_locus(trace, tick) {
        None => "card.none",
        // The division and the report belong to no single row.
        Some(_) => match trace.stage(tick) {
            Stage::Sum | Stage::Report => "card.all",
            _ => "card.at",
        },
    }
}

/// The last line's key: what the frequency gap would have said instead.
fn closing_key(trace: &fst::Trace) -> &'static str {
    if trace.summary().within <= 0.0 {
        // Both samples fixed: the ceiling collapses onto 1 and the two
        // readings agree, which is the one case worth naming.
        "closing.fixed"
    } else {
        "closing.main"
    }
}

/// A sentence's text, holes and all, from `assets/scenes/fst/copy.*.txt`.
///
/// The holes are filled by the language when the figure is compiled, from the
/// same bag the drawing reads; this only fetches the line.
fn tpl(key: &str, lang: Lang) -> &'static str {
    copy::lookup(DIR, key, lang)
        .unwrap_or_else(|| panic!("assets/scenes/{DIR}/copy.zh.txt: no `{key}`"))
}

/// A number under the name `figure.hxs` spells it with.
///
/// Takes `f32` or `f64`: a coordinate the page computed is `f32`, a reading the
/// walk computed is `f64`, and the value travels without being narrowed.
fn at(vars: &mut Vars, name: &str, value: impl Into<f64>) {
    vars.insert(name.to_string(), Var::Num(value.into()));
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

/// One locus's row: the two frequencies, the three strings and the three inks
/// the drawing puts on one line.
///
/// The file takes them as columns, one per name. Building a row as one value
/// keeps those eleven columns in step: a field added here is a field every
/// column has, and the loop that fills them stays a list of facts.
struct Row {
    /// First sample's allele frequency.
    p1: f32,
    /// Second sample's.
    p2: f32,
    /// Ink of the first bar.
    bar1: String,
    /// Ink of the second bar.
    bar2: String,
    /// Ink of the diagonal that joins them.
    link: String,
    /// `L01`.
    name: String,
    /// The row's frequency gap.
    gap: String,
    /// This locus's share of the numerator, blank before the walk reaches it.
    split: String,
    /// Ink of `name`.
    name_ink: String,
    /// Ink of `gap`.
    gap_ink: String,
    /// Ink of `split`.
    split_ink: String,
}

/// Everything `assets/scenes/fst/figure.hxs` needs to say this tick.
///
/// The drawing states its own shape: the columns, the row pitch, the card's rows
/// and the three footer lines are `let`s in the file, computed from the page's
/// numbers and the number of loci. What is left here is only what this tick
/// decides — which rows the walk has reached, what the card is showing, what the
/// arithmetic came to, and the colours that follow from those. Not one
/// coordinate is computed in this file.
fn vars(story: &State, tick: usize, lang: Lang) -> Vars {
    let trace = &story.trace;
    let step = trace.step(tick);
    let stage = trace.stage(tick);
    let count = trace.count();
    // The sentences' numbers and the drawing's numbers are one bag: a `{gap}` in
    // a line of prose and a `$gap` under a bar are the same value.
    let mut vars = facts(trace, tick, lang);

    // The page: where the window cut its slots. The file turns them into columns
    // and rows; the scene never sees either.
    scene_figure::page(&story.plan, &mut vars);

    // The card and the ledger say which rows they carry, in what order, and
    // which of them are emphasised; the copy file owns that (`card.rows` /
    // `ledger.rows`), the scene only fills in a value per name. So these two
    // counts come from the files, and a row added there needs no Rust at all.
    let card = copy::rows(DIR, "card.rows");
    let ledger = copy::rows(DIR, "ledger.rows");

    // The file repeats a statement once per item, so these three numbers decide
    // the height of two lists and the spacing of the whole chart.
    at(&mut vars, "rows", count as f32);
    at(&mut vars, "card_rows", card.len() as f32);
    at(&mut vars, "ledger_rows", ledger.len() as f32);

    // One entry per locus: the two frequencies the bars are drawn from, the
    // inks that follow from whether the walk has reached the row, and the three
    // strings it prints. Building one row at a time keeps the twelve columns of
    // the drawing in step — a field added here is a field every column has.
    let unfilled = ink::hex(theme::GAP.with_alpha(0.55));
    let loci: Vec<Row> = (1..=count)
        .map(|row| {
            let locus = trace.locus(row - 1);
            let walked = row <= step.walked;
            let focus = step.locus == Some(row - 1);
            Row {
                p1: locus.p1() as f32,
                p2: locus.p2() as f32,
                // A row the walk has not reached keeps its bars at 55% of
                // `gap`, which is what makes the two columns read as "not
                // counted yet" rather than as short bars.
                bar1: if walked {
                    ink::hex(theme::ACCENT)
                } else {
                    unfilled.clone()
                },
                bar2: if walked {
                    ink::hex(theme::WARM)
                } else {
                    unfilled.clone()
                },
                link: ink::hex(if walked {
                    theme::GAP
                } else {
                    theme::GAP.with_alpha(0.35)
                }),
                name: format!("L{row:02}"),
                gap: spell(locus.gap(), 2),
                // The share is blank until the walk reaches the locus; a blank
                // run is zero wide, which keeps the right edge straight.
                split: if walked {
                    format!("+{}", spell(locus.between(), 2))
                } else {
                    String::new()
                },
                name_ink: ink::hex(if focus {
                    theme::TEXT
                } else if walked {
                    theme::TEXT_SECONDARY
                } else {
                    theme::TEXT_DIM
                }),
                gap_ink: ink::hex(if focus { theme::TEXT } else { theme::TEXT_DIM }),
                split_ink: ink::hex(if focus {
                    theme::ACCENT
                } else {
                    theme::ACCENT.with_alpha(0.7)
                }),
            }
        })
        .collect();
    vars.insert(
        "p1".to_string(),
        Var::Nums(loci.iter().map(|r| r.p1).collect()),
    );
    vars.insert(
        "p2".to_string(),
        Var::Nums(loci.iter().map(|r| r.p2).collect()),
    );
    let words = |pick: fn(&Row) -> &String| {
        Var::Words(loci.iter().map(|r| pick(r).clone()).collect())
    };
    let texts = |pick: fn(&Row) -> &String| {
        Var::Texts(loci.iter().map(|r| pick(r).clone()).collect())
    };
    vars.insert("bar1_color".to_string(), words(|r| &r.bar1));
    vars.insert("bar2_color".to_string(), words(|r| &r.bar2));
    vars.insert("link_color".to_string(), words(|r| &r.link));
    vars.insert("row_name_color".to_string(), words(|r| &r.name_ink));
    vars.insert("row_gap_color".to_string(), words(|r| &r.gap_ink));
    vars.insert("row_split_color".to_string(), words(|r| &r.split_ink));
    vars.insert("row_names".to_string(), texts(|r| &r.name));
    vars.insert("row_gaps".to_string(), texts(|r| &r.gap));
    vars.insert("row_splits".to_string(), texts(|r| &r.split));

    // The cursor band is one row, and no row at all before the walk starts: an
    // empty run is the whole statement's absence (`docs/HELIXSVG.md` §2.10), so
    // nothing in the file has to know whether there is a cursor.
    let band = match step.locus {
        Some(index) => vec![(index + 1) as f32],
        None => Vec::new(),
    };
    vars.insert("band_index".to_string(), Var::Nums(band));
    word(&mut vars, "cursor_fill", theme::ACCENT.with_alpha(0.09));
    word(&mut vars, "dim75", theme::TEXT_DIM.with_alpha(0.75));

    // The card: every row is a label and a right-aligned value, both named by
    // the copy file. The scene supplies the number and the ink; which row is
    // set in the reading colour and which in accent was decided there too, so
    // adding or reordering a row changes no line of this function.
    let locus = card_locus(trace, tick).map(|index| trace.locus(index));
    let mut card_labels = Vec::with_capacity(card.len());
    let mut card_marks = Vec::with_capacity(card.len());
    let mut card_value_color = Vec::with_capacity(card.len());
    for row in &card {
        card_labels.push(label(DIR, "card", row.key, lang));
        card_marks.push(card_value(row.key, locus));
        card_value_color.push(ink::hex(ink_of(row.ink)));
    }
    vars.insert("card_labels".to_string(), Var::Texts(card_labels));
    vars.insert("card_values".to_string(), Var::Texts(card_marks));
    vars.insert("card_value_color".to_string(), Var::Words(card_value_color));

    // The ledger: the running totals, one of them the numerator.
    let mut ledger_labels = Vec::with_capacity(ledger.len());
    let mut ledger_values = Vec::with_capacity(ledger.len());
    let mut ledger_value_color = Vec::with_capacity(ledger.len());
    for row in &ledger {
        ledger_labels.push(label(DIR, "ledger", row.key, lang));
        ledger_values.push(ledger_value(row.key, *step));
        ledger_value_color.push(ink::hex(ink_of(row.ink)));
    }
    vars.insert("ledger_labels".to_string(), Var::Texts(ledger_labels));
    vars.insert("ledger_values".to_string(), Var::Texts(ledger_values));
    vars.insert(
        "ledger_value_color".to_string(),
        Var::Words(ledger_value_color),
    );

    // The words that stand alone. The three at the foot of the page are the
    // sentence for this stage, holes and all: the figure fills them from the
    // numbers above, so picking the key is all this screen does about wording.
    let phrase = |key| Phrase::asset(DIR, key).get(lang);
    text(&mut vars, "heading", phrase("heading"));
    text(&mut vars, "sample_one", phrase("sample.one"));
    text(&mut vars, "sample_two", phrase("sample.two"));
    text(&mut vars, "gap_head", phrase("head.gap"));
    text(&mut vars, "split_head", phrase("head.split"));
    text(&mut vars, "ledger_head", phrase("ledger.head"));
    text(&mut vars, "card_head", tpl(card_key(trace, tick), lang));
    text(&mut vars, "counted", tpl("stat.counted.line", lang));
    text(
        &mut vars,
        "strip",
        tpl(&format!("strip.{}", stage.key()), lang),
    );
    text(
        &mut vars,
        "note",
        tpl(&format!("note.{}", stage.key()), lang),
    );
    let closing = if stage == Stage::Report {
        tpl(closing_key(trace), lang)
    } else {
        ""
    };
    text(&mut vars, "closing", closing);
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
/// A tick is one compile and nothing else — no entity is spawned, moved or
/// recoloured, and tick `t` cannot inherit anything from tick `t - 1`. Where
/// every mark sits is the file's business; what the marks are made of is this
/// tick's.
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

    /// A line of the page, printed: the sentence for `key` with the holes a
    /// tick's bag fills — the same pass the figure runs.
    fn painted(key: &str, trace: &fst::Trace, tick: usize, lang: Lang) -> String {
        say(key, lang, &facts(trace, tick, lang))
    }

    /// Every rectangle in a still, as `(left, bottom, right, top)`.
    fn rects(still: &Still) -> Vec<(f32, f32, f32, f32)> {
        still
            .items
            .iter()
            .filter_map(|item| match item {
                helixsvg::Item::Rect { min, max, .. } => {
                    Some((min.x, min.y, max.x, max.y))
                }
                _ => None,
            })
            .collect()
    }

    /// The two columns of bars: everything ten pixels tall. The cursor band is
    /// a row high, so it is not in here.
    fn bars(still: &Still) -> Vec<(f32, f32, f32, f32)> {
        rects(still)
            .into_iter()
            .filter(|r| (r.3 - r.1 - 10.0).abs() < 1e-3)
            .collect()
    }

    /// How far a bar reaches at frequency one — the longest thing in the stage.
    fn bar_width(still: &Still) -> f32 {
        bars(still).iter().map(|r| r.2 - r.0).fold(0.0, f32::max)
    }

    /// The full-length rails, one per row of both columns.
    fn tracks(still: &Still) -> Vec<(f32, f32, f32, f32)> {
        let width = bar_width(still);
        bars(still)
            .into_iter()
            .filter(|r| (r.2 - r.0 - width).abs() < 1e-2)
            .collect()
    }

    /// The centre of every row, in order down the page. The first column's
    /// rails sit on the row itself; the second column's are ten pixels lower.
    fn row_centres(still: &Still) -> Vec<f32> {
        let tracks = tracks(still);
        let left = tracks.iter().map(|r| r.0).fold(f32::INFINITY, f32::min);
        let mut centres: Vec<f32> = tracks
            .iter()
            .filter(|r| (r.0 - left).abs() < 1e-2)
            .map(|r| r.1)
            .collect();
        centres.sort_by(|a, b| b.partial_cmp(a).expect("a page has a top"));
        centres
    }

    /// Every mark this screen draws is inside the page it was given. Twelve
    /// rows of bars, a card and a ledger placed by the file's own arithmetic;
    /// one wrong `let` and something lands on the footer line.
    #[test]
    fn every_mark_stays_on_the_page() {
        for (index, example) in EXAMPLES.iter().enumerate() {
            let state = state(index);
            let safe = state.plan.safe;
            for tick in 0..state.trace.timeline_len() {
                for lang in [Lang::Zh, Lang::En] {
                    let still = still(&state, tick, lang);
                    for (left, bottom, right, top) in rects(&still) {
                        // The cursor band runs a little past the stage on both
                        // sides; nothing else leaves the page.
                        assert!(
                            left >= safe.min.x - 26.0 && right <= safe.max.x + 2.0,
                            "{} {tick}: [{left}, {right}]",
                            example.id
                        );
                        assert!(
                            bottom >= safe.min.y && top <= safe.max.y + 1.0,
                            "{} {tick}: [{bottom}, {top}]",
                            example.id
                        );
                    }
                    for item in &still.items {
                        if let helixsvg::Item::Line { pts, .. } = item {
                            for p in pts {
                                assert!(
                                    p.x >= safe.min.x && p.x <= safe.max.x,
                                    "{} {tick}: line at {}",
                                    example.id,
                                    p.x
                                );
                                assert!(
                                    p.y >= safe.min.y && p.y <= safe.max.y,
                                    "{} {tick}: line at {}",
                                    example.id,
                                    p.y
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    /// The rows fill what the stage has left, evenly, inside the pitch limits
    /// the file states: twelve loci use the height, five would not be thrown
    /// to the four corners.
    #[test]
    fn the_rows_are_evenly_spaced() {
        let state = state(0);
        let still = still(&state, 3, Lang::Zh);
        let centres = row_centres(&still);
        assert_eq!(centres.len(), 12);
        let pitches: Vec<f32> = centres.windows(2).map(|w| w[0] - w[1]).collect();
        for pitch in &pitches {
            assert!((pitch - pitches[0]).abs() < 1e-3, "{pitches:?}");
            assert!((16.0..=30.0).contains(pitch), "{pitch}");
        }
        // The last row still clears the footer, the first sits under the ruler.
        let page = state.plan.main;
        assert!(centres[11] - 5.0 > page.min.y, "{}", centres[11]);
        assert!(centres[0] < state.plan.head - 50.0, "{}", centres[0]);
    }

    /// A bar ends where its own frequency says, on every row of both columns —
    /// and a row that keeps nothing inside is still one pixel of bar, not a
    /// hole in the column.
    #[test]
    fn a_bar_ends_where_its_frequency_says() {
        let state = state(0);
        let still = still(&state, state.trace.timeline_len() - 1, Lang::Zh);
        let width = bar_width(&still);
        let tracks = tracks(&still);
        let lefts: Vec<f32> = {
            let mut seen: Vec<f32> = tracks.iter().map(|r| r.0).collect();
            seen.sort_by(|a, b| a.partial_cmp(b).expect("a page has a left"));
            seen.dedup_by(|a, b| (*a - *b).abs() < 1e-2);
            seen
        };
        assert_eq!(lefts.len(), 2, "two columns");
        let fills = bars(&still);
        for row in 0..state.trace.count() {
            let locus = state.trace.locus(row);
            for (sample, left) in lefts.iter().enumerate() {
                let frequency = if sample == 0 { locus.p1() } else { locus.p2() };
                let want = (width * frequency as f32).max(1.0);
                assert!(
                    fills
                        .iter()
                        .any(|r| (r.0 - left).abs() < 1e-2
                            && (r.2 - r.0 - want).abs() < 1e-2),
                    "row {row} column {sample}: no bar of {want} at {left}"
                );
            }
        }
        // A bar never reaches past its own rail.
        for fill in &fills {
            let rail = tracks
                .iter()
                .find(|t| (t.0 - fill.0).abs() < 1e-2 && (t.3 - fill.3).abs() < 1e-2);
            let rail = rail.expect("every bar sits on a rail");
            assert!(fill.2 <= rail.2 + 1e-2, "{fill:?} beyond {rail:?}");
        }
    }

    /// The band is the cursor, so it moves with it and is absent before the
    /// walk starts.
    #[test]
    fn the_band_sits_on_the_row_under_the_cursor() {
        let state = state(0);
        let page = state.plan.main;
        let band = |tick: usize| {
            let still = still(&state, tick, Lang::Zh);
            let width = page.width() + 26.0;
            rects(&still)
                .into_iter()
                .find(|r| (r.2 - r.0 - width).abs() < 1e-2)
        };
        assert_eq!(band(0), None);
        let centres = row_centres(&still(&state, 3, Lang::Zh));
        let (_, bottom, _, top) = band(3).expect("a band over the third locus");
        let centre = (bottom + top) / 2.0;
        assert!(
            (centre - centres[2]).abs() < 1e-2,
            "{centre} vs {:?}",
            centres[2]
        );
        assert!((top - bottom) > 15.0, "the band is a row, not a hairline");
    }

    /// The card's values end at the rail's right edge, and its labels start at
    /// its left one: the rail is the column, and the file reads it as one.
    #[test]
    fn the_card_and_the_ledger_end_at_the_rail() {
        let state = state(0);
        let rail = state.plan.rail.expect("this screen has a rail");
        let figure = scene_figure::compile("fst", &vars(&state, 3, Lang::Zh));
        let mut values = 0;
        let mut labels = 0;
        for item in &figure.items {
            let helixsvg::Item::Text {
                pos, anchor, size, ..
            } = item
            else {
                continue;
            };
            if (*size - 20.0).abs() < 1e-3 && pos.x > rail.min.x - 1.0 {
                assert!(
                    (pos.x - rail.max.x).abs() < 1e-2,
                    "a value at {} is not on the rail's edge {}",
                    pos.x,
                    rail.max.x
                );
                values += 1;
            }
            if (*size - 15.0).abs() < 1e-3 && (*anchor == helixsvg::Anchor::West) {
                labels += 1;
            }
        }
        assert_eq!(values, 8, "six card rows and two totals");
        assert!(labels >= 3, "the card's labels and the counts");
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
        let shown = |tick| card_locus(trace, tick).map(|index| trace.locus(index));
        assert_eq!(card_value("p1", shown(3)), "0.7");
        assert_eq!(card_value("p2", shown(3)), "0.4");
        assert_eq!(card_value("hs", shown(3)), "0.45");
        assert_eq!(card_value("p1", shown(0)), "");
    }

    #[test]
    fn the_card_heading_says_where_the_walk_is() {
        let state = state(0);
        let trace = &state.trace;
        assert_eq!(
            painted(card_key(trace, 0), trace, 0, Lang::Zh),
            "还没开始数"
        );
        assert!(painted(card_key(trace, 1), trace, 1, Lang::Zh).contains("第 1 个位点"));
        assert!(
            painted(card_key(trace, 13), trace, 13, Lang::Zh)
                .contains("12 个位点都数完了")
        );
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
                        !painted(
                            &format!("strip.{}", state.trace.stage(tick).key()),
                            &state.trace,
                            tick,
                            lang
                        )
                        .trim()
                        .is_empty(),
                        "{}: strip {tick} in {lang:?}",
                        example.id
                    );
                    assert!(
                        !painted(
                            &format!("note.{}", state.trace.stage(tick).key()),
                            &state.trace,
                            tick,
                            lang
                        )
                        .trim()
                        .is_empty(),
                        "{}: note {tick} in {lang:?}",
                        example.id
                    );
                    assert!(
                        !painted(card_key(&state.trace, tick), &state.trace, tick, lang)
                            .trim()
                            .is_empty(),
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
        let last_tick = state.trace.timeline_len() - 1;
        let closing =
            painted(closing_key(&state.trace), &state.trace, last_tick, Lang::Zh);
        assert!(closing.contains("0.14"), "{closing}");
        assert!(closing.contains("0.43"), "{closing}");
        assert!(closing.contains("34%"), "{closing}");
    }

    #[test]
    fn the_two_datasets_end_differently() {
        let first_state = state(0);
        let second_state = state(1);
        let first = painted(
            closing_key(&first_state.trace),
            &first_state.trace,
            first_state.trace.timeline_len() - 1,
            Lang::Zh,
        );
        let second = painted(
            closing_key(&second_state.trace),
            &second_state.trace,
            second_state.trace.timeline_len() - 1,
            Lang::Zh,
        );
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
                    let stage = trace.stage(tick).key();
                    let lines = [
                        painted(&format!("strip.{stage}"), trace, tick, lang),
                        painted(&format!("note.{stage}"), trace, tick, lang),
                        painted(card_key(trace, tick), trace, tick, lang),
                    ];
                    assert!(
                        lines.iter().all(|line| !line.trim().is_empty()),
                        "{}: a blank line at {tick} in {lang:?}",
                        example.id
                    );
                    assert!(
                        !example.id.is_empty(),
                        "the specimen keeps its id at {tick}"
                    );
                }
            }
            let last = state.trace.timeline_len() - 1;
            assert!(
                !painted(closing_key(&state.trace), &state.trace, last, Lang::Zh)
                    .trim()
                    .is_empty()
            );
            assert!(
                !painted(closing_key(&state.trace), &state.trace, last, Lang::En)
                    .trim()
                    .is_empty()
            );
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
}
