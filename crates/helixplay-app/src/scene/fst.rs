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
use helixsvg::{Record, Var, Vars, spell};

use crate::copy;
use crate::ink;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{Category, Meta, Phase, Scene, ViewMarker};
use crate::scene_figure;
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
    /// The whole screen is `assets/scenes/fst/figure.hxs`: every column, row,
    /// card and footer line is placed there, so this file paints nothing.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some(("fst", ViewMarker::Fst));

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
        // The panel's four rows are the copy file's, in its order; which four
        // is the only thing this screen decides. The last row swaps from
        // "counted so far" to the ratio once the division happens — the panel is
        // about the run, not about the cursor.
        let key = match trace.stage(tick) {
            Stage::Ask | Stage::Walk => "stat.rows",
            Stage::Sum | Stage::Report => "stat.rows.after",
        };
        copy::keys(DIR, key)
            .into_iter()
            .map(|row| say(row, lang, &values))
            .collect()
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

    /// The template's slots, this tick's rows, the card and the ledger, and the
    /// sentence keys that depend on where the walk is — everything
    /// `assets/scenes/fst/figure.hxs` is compiled against.
    ///
    /// The drawing states its own shape: the columns, the row pitch, the card's
    /// rows and the three footer lines are `let`s in the file, computed from the
    /// page's numbers and the number of loci. What is left here is only what
    /// this tick decides — which rows the walk has reached, what the card is
    /// showing, what the arithmetic came to, and the colours that follow from
    /// those. Not one coordinate is computed in this file.
    ///
    /// A tick is one compile and nothing else: no entity is spawned, moved or
    /// recoloured, and tick `t` cannot inherit anything from tick `t - 1`.
    fn vars(story: &Story<Self>, tick: usize, lang: Lang) -> Vars {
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
        // strings it prints. One row, one value — the statements in the file read
        // whichever field they need, so there is one list rather than twelve that
        // must stay in step.
        let pending = Look::of(RowState::Pending);
        let walked = Look::of(RowState::Walked);
        let focus = Look::of(RowState::Focus);
        let loci: Vec<Record> = (1..=count)
            .map(|row| {
                let state = if step.locus == Some(row - 1) {
                    RowState::Focus
                } else if row <= step.walked {
                    RowState::Walked
                } else {
                    RowState::Pending
                };
                let look = match state {
                    RowState::Pending => &pending,
                    RowState::Walked => &walked,
                    RowState::Focus => &focus,
                };
                locus_row(trace.locus(row - 1), row, state, look)
            })
            .collect();
        vars.insert("loci".to_string(), Var::Records(loci));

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

        // The card and the ledger: every row is a label, a right-aligned value and
        // the ink it is set in. The copy file names the rows and decides which of
        // them is emphasised; the value is the bag's number under the same name, so
        // a row added there needs no line of this function.
        let card_rows: Vec<Record> = card
            .iter()
            .map(|row| {
                panel_row(
                    label(DIR, "card", row.key, lang),
                    panel_value(row.key, &vars),
                    row.ink,
                )
            })
            .collect();
        vars.insert("card".to_string(), Var::Records(card_rows));

        // The ledger: the running totals, one of them the numerator.
        let ledger_rows: Vec<Record> = ledger
            .iter()
            .map(|row| {
                panel_row(
                    label(DIR, "ledger", row.key, lang),
                    panel_value(row.key, &vars),
                    row.ink,
                )
            })
            .collect();
        vars.insert("ledger".to_string(), Var::Records(ledger_rows));

        // The words that stand alone. The headings, the two sample names and the
        // three column heads are static, so the figure reads them straight from the
        // copy file — `$copy:heading`, `$copy:head_gap` — and this screen never sees
        // them. The four below depend on the tick (which stage, which locus), so
        // picking the key is the one thing left to do here; the figure still fills
        // their holes from the numbers above.
        vars.insert("copy".to_string(), Var::Record(copy::table(DIR, lang)));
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

/// One number a panel prints, under the name the copy file gave the row.
///
/// The value is already in the bag — the card's rows are the locus's numbers,
/// the ledger's are the run's totals — so a panel needs no arithmetic of its
/// own and the scene keeps no list of names. A name the bag does not carry is a
/// blank row: a blank run is zero wide, which keeps the rail's right edge.
fn panel_value(name: &str, values: &Vars) -> String {
    match values.get(name) {
        Some(Var::Num(value)) => spell(*value, 2),
        Some(_) => panic!("`{name}` 不是数：面板的每一行只印数"),
        None => String::new(),
    }
}

/// One row of the card or the ledger: what it is called, what it reads, and
/// the ink the copy file gave it.
fn panel_row(label: String, value: String, ink: copy::Ink) -> Record {
    let mut record = Record::new();
    record.insert("label".to_string(), Var::Text(label));
    record.insert("value".to_string(), Var::Text(value));
    record.insert("ink".to_string(), Var::Word(ink::hex(ink_of(ink))));
    record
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
/// against: a sentence's `{between}` and a mark's `$between` are one value,
/// spelled once. A name that would mean two things keeps two names — this
/// locus's `between` is Ht − Hs, the run's total is `total_between` — because a
/// bag with one name for two meanings would print whichever was written last.
///
/// Nothing here is a string: a number goes in as a number and the language
/// writes it out where the sentence asks (`{between:2}`), so the screen cannot
/// show 0.187 in one place and 0.19 in another. The card and the ledger print
/// these same numbers by name (`card.rows`), so a panel row has no value of its
/// own to compute.
fn facts(trace: &fst::Trace, tick: usize, lang: Lang) -> Vars {
    let step = trace.step(tick);
    let summary = trace.summary();
    let locus = card_locus(trace, tick).map(|index| trace.locus(index));
    let mut vars = Vars::new();

    // The run's own numbers: what the counter says, what the walk has counted,
    // and what the division came to. A table, because the names are the copy
    // file's and the values are the run's — nothing here is arithmetic about
    // the picture.
    for (name, value) in [
        ("index", step.locus.map_or(0.0, |i| (i + 1) as f64)),
        ("count", trace.count() as f64),
        ("walked", step.walked as f64),
        ("total", trace.count() as f64),
        ("sample", f64::from(fst::SAMPLE)),
        ("running", step.between),
        ("total_between", step.between),
        ("total_pooled", step.pooled),
        ("ratio", summary.fst()),
        ("mean", summary.gap),
        ("mean_hs", summary.within),
        ("ceiling", summary.ceiling()),
        ("share", 100.0 * summary.share()),
    ] {
        at(&mut vars, name, value);
    }

    // The row's own numbers exist only while there is a row to show. A panel
    // row reads the bag by name, so a missing number is a blank row: that is
    // how the card stays empty before the walk starts instead of printing six
    // zeroes over rows that do not exist yet. Two differences, two names:
    // `freq_gap` is p1 − p2 (the card's 频率差), `between` is Ht − Hs (the
    // sentence's 归给分化).
    if let Some(locus) = locus {
        for (name, value) in [
            ("p1", locus.p1()),
            ("p2", locus.p2()),
            ("freq_gap", locus.gap()),
            ("hs", locus.within()),
            ("ht", locus.pooled()),
            ("between", locus.between()),
        ] {
            at(&mut vars, name, value);
        }
    }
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

/// The three states a row can be in: not reached, counted, under the cursor.
///
/// A row's six inks are one decision, not six: the bar, the link and the label
/// of a counted row are all "counted", and a row whose bar and label disagreed
/// about which state it is in would be a mistake no screenshot shows until
/// someone reads it closely. Naming the state is what lets the colours be
/// written down once per state instead of once per row.
#[derive(Clone, Copy, PartialEq, Eq)]
enum RowState {
    /// The walk has not counted this row: dim bars, dim text, no share.
    Pending,
    /// Counted, and not the row under the cursor.
    Walked,
    /// The row the card is describing.
    Focus,
}

/// One row's six inks, already written the way `figure.hxs` reads a colour.
///
/// The colours are mixed here rather than in the file because the language does
/// no arithmetic on colours: a tint arrives as `#rrggbbaa`. What the file owns is
/// where each one goes.
struct Look {
    /// Ink of the first sample's bar.
    bar1: String,
    /// Ink of the second sample's.
    bar2: String,
    /// Ink of the diagonal joining them.
    link: String,
    /// Ink of the locus name.
    name: String,
    /// Ink of the frequency gap.
    gap: String,
    /// Ink of the share, the one number the screen is about.
    split: String,
}

impl Look {
    /// The inks a row in `state` is drawn in.
    ///
    /// Two tables, not six per-row choices: the bars and the link change with
    /// "counted", the three labels distinguish the row under the cursor from the
    /// rest. A row the walk has not reached keeps its bars at 55% of `gap`,
    /// which is what makes the two columns read as "not counted yet" rather than
    /// as two short bars.
    fn of(state: RowState) -> Self {
        let unfilled = theme::GAP.with_alpha(0.55);
        let soft = theme::ACCENT.with_alpha(0.7);
        let (bar1, bar2, link) = match state {
            RowState::Pending => (unfilled, unfilled, theme::GAP.with_alpha(0.35)),
            RowState::Walked | RowState::Focus => {
                (theme::ACCENT, theme::WARM, theme::GAP)
            }
        };
        let (name, gap, split) = match state {
            RowState::Pending => (theme::TEXT_DIM, theme::TEXT_DIM, soft),
            RowState::Walked => (theme::TEXT_SECONDARY, theme::TEXT_DIM, soft),
            RowState::Focus => (theme::TEXT, theme::TEXT, theme::ACCENT),
        };
        Self {
            bar1: ink::hex(bar1),
            bar2: ink::hex(bar2),
            link: ink::hex(link),
            name: ink::hex(name),
            gap: ink::hex(gap),
            split: ink::hex(split),
        }
    }
}

/// One locus's row: two numbers, three strings and six inks.
///
/// The file reads them by field — `$loci:p1`, `$loci:split` — so a row is built
/// whole and travels whole. Building it as one value keeps its eleven columns in
/// step: a field added here is a field every statement can ask for, and a
/// misspelt field is reported at the `$` rather than printing a neighbour's
/// value.
fn locus_row(locus: fst::Locus, row: usize, state: RowState, look: &Look) -> Record {
    // The share is blank until the walk reaches the locus; a blank run is zero
    // wide, which keeps the right edge straight.
    let split = match state {
        RowState::Pending => String::new(),
        RowState::Walked | RowState::Focus => format!("+{}", spell(locus.between(), 2)),
    };
    [
        ("p1", Var::Num(locus.p1())),
        ("p2", Var::Num(locus.p2())),
        ("bar1", Var::Word(look.bar1.clone())),
        ("bar2", Var::Word(look.bar2.clone())),
        ("link", Var::Word(look.link.clone())),
        ("name", Var::Text(format!("L{row:02}"))),
        ("gap", Var::Text(spell(locus.gap(), 2))),
        ("split", Var::Text(split)),
        ("name_ink", Var::Word(look.name.clone())),
        ("gap_ink", Var::Word(look.gap.clone())),
        ("split_ink", Var::Word(look.split.clone())),
    ]
    .into_iter()
    .map(|(name, value)| (name.to_owned(), value))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use helixplay_core::fst::EXAMPLES;

    use crate::cli::Options;
    use crate::scene::Driver;
    use crate::scene_reel::Still;

    /// One tick's whole picture, exactly as the viewer's default paint makes it.
    fn still(story: &State, tick: usize, lang: Lang) -> Still {
        Still::of(scene_figure::compile("fst", &Fst::vars(story, tick, lang)))
    }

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
    ///
    /// The check itself belongs to the template, not to this screen
    /// (`figure_check`): every figure owes its page the same thing, and a scene
    /// that converts inherits it rather than copying the forty lines.
    #[test]
    fn every_mark_stays_on_the_page() {
        for index in 0..EXAMPLES.len() {
            let state = state(index);
            let stills: Vec<Still> = (0..state.trace.timeline_len())
                .flat_map(|tick| {
                    [Lang::Zh, Lang::En].map(|lang| still(&state, tick, lang))
                })
                .collect();
            // The cursor band runs a little past the stage on both sides; a
            // mark that reached the footer would be a hundred pixels out.
            crate::figure_check::marks_on_the_page(&stills, &state.plan, 26.0);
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
        let figure = scene_figure::compile("fst", &Fst::vars(&state, 3, Lang::Zh));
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
        // The panel reads the same bag: a row's value is the number the walk
        // put there under that name, and a name this tick has no row for is a
        // blank line rather than a zero.
        let values = |tick| facts(trace, tick, Lang::Zh);
        assert_eq!(panel_value("p1", &values(3)), "0.7");
        assert_eq!(panel_value("p2", &values(3)), "0.4");
        assert_eq!(panel_value("hs", &values(3)), "0.45");
        assert_eq!(panel_value("p1", &values(0)), "");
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
        // it, silently, onto the wrong words. Like the page check above, this
        // is the template's rule, so `figure_check` owns it.
        for index in 0..EXAMPLES.len() {
            let state = state(index);
            let stills: Vec<Still> = (0..state.trace.timeline_len())
                .flat_map(|tick| {
                    [Lang::Zh, Lang::En].map(|lang| still(&state, tick, lang))
                })
                .collect();
            assert_eq!(
                crate::figure_check::slot_count(&stills),
                69,
                "the file's own count of text statements"
            );
        }
    }

    #[test]
    fn the_file_prints_the_numbers_the_scene_computes() {
        let state = state(0);
        let figure = scene_figure::compile("fst", &Fst::vars(&state, 3, Lang::Zh));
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
        let report = scene_figure::compile("fst", &Fst::vars(&state, last, Lang::Zh));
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
