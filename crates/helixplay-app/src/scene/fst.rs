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
use helixsvg::{Record, Var, Vars};

use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{Category, Meta, Phase, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Story};

/// Two bar columns on the left, the card and the ledger in the rail.
///
/// No footer band: the three lines under the picture are drawn by the figure
/// itself, so the picture owns the page's full height and can sit in its middle
/// (`assets/scenes/fst/figure.hxs`). A template that keeps a footer band hands
/// the body a height with three lines already taken out of it, and a drawing
/// that fills that body ends up in the top half of the screen.
const PAGE: Template = Template::FigureSidebar;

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
/// The walk itself — which example is open, its run, the rebuild after a switch —
/// belongs to [`Story`]; this type only holds what is `fst`'s own: the specimens,
/// their arithmetic, and the numbers each tick's sentences and marks talk about.
/// The words are in `assets/scenes/fst/copy.*.txt`, and where every mark and every
/// line sits is `assets/scenes/fst/figure.hxs` — down to how many places a number
/// prints.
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
        // The panel's four rows are the copy file's, in its order; which four a
        // stage shows is one `stat=` entry in that stage's line (`say.<stage>`),
        // so the only thing left here is the lookup.
        let stage = story.trace.stage(tick);
        let values = facts(story, tick, lang);
        copy::keys(DIR, part(stage, "stat"))
            .into_iter()
            .map(|row| say(row, lang, &values))
            .collect()
    }

    fn narration(story: &Story<Self>, tick: usize, lang: Lang) -> String {
        let stage = story.trace.stage(tick);
        say(part(stage, "nar"), lang, &facts(story, tick, lang))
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
        // The sentences' numbers and the drawing's numbers are one bag: a `{between}` in
        // a line of prose and a `$between` under a bar are the same value.
        let mut vars = facts(story, tick, lang);

        // The page: where the window cut its slots. The file turns them into columns
        // and rows; the scene never sees either.
        scene_figure::page(&story.plan, &mut vars);

        // The card and the ledger say which rows they carry, in what order, and
        // which of them are emphasised; the copy file owns that (`card.rows` /
        // `ledger.rows`), and each row prints the bag's number under the row's own
        // name. So a row added there needs no line of this function — and how a
        // panel is laid out is the page's business, not this screen's
        // (`scene_figure::panel`).
        scene_figure::panel(&mut vars, DIR, "card", lang);
        scene_figure::panel(&mut vars, DIR, "ledger", lang);

        // The file repeats a statement once per item, `$count` times: the number
        // of loci is the count the sentences already talk about, so the spacing
        // of the chart needs no second name for it.
        //
        // One entry per locus: the two frequencies the bars are drawn from, the
        // inks that follow from whether the walk has reached the row, and the three
        // numbers it prints. One row, one value — the statements in the file read
        // whichever field they need, so there is one list rather than twelve that
        // must stay in step.
        let loci: Vec<Record> = (1..=count)
            .map(|row| {
                let state = if step.locus == Some(row - 1) {
                    RowState::Focus
                } else if row <= step.walked {
                    RowState::Walked
                } else {
                    RowState::Pending
                };
                locus_row(trace.locus(row - 1), row, state, INKS[state.index()])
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

        // The words that stand alone. The headings, the two sample names and the
        // three column heads are static, so the figure reads them straight from the
        // copy file — `$copy:heading`, `$copy:head_gap`, `$copy:stat_counted_line` —
        // and this screen never sees them. The rest is the stage's line as a row:
        // `$say:card`, `$say:strip`, `$say:note`, `$say:closing`, under the names
        // the copy file itself uses, so the drawing's slots are the script's parts
        // and there is no third vocabulary between them.
        vars.insert("copy".to_string(), Var::Record(copy::table(DIR, lang)));
        vars.insert("say".to_string(), Var::Record(script(trace, stage, lang)));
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

/// The last line's key: which of its two readings this run gets.
///
/// Not a stage's question — the readings differ in what the data turned out to
/// be (nothing varies inside either sample, or something does) — while *whether*
/// the line appears at all is the report's.
fn closing_key(trace: &fst::Trace) -> &'static str {
    if trace.summary().within <= 0.0 {
        // Both samples fixed: the ceiling collapses onto 1 and the two
        // readings agree, which is the one case worth naming.
        "closing.fixed"
    } else {
        "closing.main"
    }
}

/// One part of a stage's script: which key that stage prints under the bars, in
/// the card's heading, as its footnote, as its narration.
///
/// The five parts are this screen's own words — it calls them `card`, `strip`,
/// `note`, `nar`, `stat` — which is why they live here and not in `copy`: the
/// page can hand out a line's pairs, but only `fst` knows what it calls its own
/// columns. Reading by name (not by position) means a part the script leaves
/// out is simply never asked for, and the closing line, which waits for the
/// report, is not a part at all.
fn part(stage: Stage, name: &str) -> &'static str {
    copy::field(DIR, &format!("say.{}", stage.key()), name)
}

/// The stage's line as one row, under the names the copy file already uses.
///
/// `figure.hxs` says `$say:card`, `$say:strip`, `$say:note` — the script's own
/// words — instead of four slot names this file had to invent and keep in step
/// with them. The sentences still carry their `{…}` holes; the figure fills them
/// from the same bag it draws from.
///
/// The closing line is the one the script does not name: it waits for the
/// report, and which of its two readings this run gets is the data's question,
/// not a stage's ([`closing_key`]).
fn script(trace: &fst::Trace, stage: Stage, lang: Lang) -> Record {
    let closing = match stage {
        Stage::Report => tpl(closing_key(trace), lang),
        _ => "",
    };
    let mut row: Record = copy::fields(DIR, &format!("say.{}", stage.key()))
        .into_iter()
        .map(|(part, key)| (part.to_owned(), Var::Text(tpl(key, lang).to_owned())))
        .collect();
    row.insert("closing".to_owned(), Var::Text(closing.to_owned()));
    row
}

/// This screen's copy directory, so the calls below read as sentences.
const DIR: &str = "fst";

/// A sentence from `assets/scenes/fst/copy.*.txt`, holes filled.
fn say(key: &str, lang: Lang, vars: &Vars) -> String {
    crate::copy::say(DIR, key, lang, vars)
}

/// The numbers (and the two sentences) every line on this screen may mention.
///
/// One bag for the whole screen, and the same bag the drawing is compiled
/// against: a sentence's `{between}` and a mark's `$between` are one value,
/// spelled once. A name that would mean two things keeps two names — this
/// locus's `between` is Ht − Hs, the run's total is `total_between` — and two
/// names for one meaning do not exist: `count` is the number of loci whether a
/// line counts rows or divides them, and the running numerator is
/// `total_between` from the first locus to the last.
///
/// Nothing here is a string: a number goes in as a number, and the language
/// writes it where the sentence asks (`{between:2}`) or where the statement that
/// prints it says so (`decimals=2`, `prefix="+"`) — so the screen cannot show
/// 0.187 in one place and 0.19 in another. The card and the ledger print these
/// same numbers by name (`card.rows`), so a panel row has no value of its own to
/// compute. The two sentences are values too: `verdict` is the band the share
/// fell in, and `question` is what the specimen asked before anything was
/// counted — the copy file's opening narration is just `{question}`.
fn facts(story: &State, tick: usize, lang: Lang) -> Vars {
    let trace = &story.trace;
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
        ("sample", f64::from(fst::SAMPLE)),
        ("total_between", step.between),
        ("total_pooled", step.pooled),
        ("ratio", summary.fst()),
        ("mean", summary.gap),
        ("mean_hs", summary.within),
        ("ceiling", summary.ceiling()),
        ("share", 100.0 * summary.share()),
    ] {
        scene_figure::num(&mut vars, name, value);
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
            scene_figure::num(&mut vars, name, value);
        }
    }
    scene_figure::text(
        &mut vars,
        "verdict",
        tpl(&format!("verdict.{}", summary.verdict().key()), lang),
    );
    scene_figure::text(
        &mut vars,
        "question",
        match lang {
            Lang::Zh => story.example().question,
            Lang::En => story.example().question_en,
        },
    );
    vars
}

/// A sentence's text, holes and all, from `assets/scenes/fst/copy.*.txt`.
///
/// The holes are filled by the language when the figure is compiled, from the
/// same bag the drawing reads; this only fetches the line.
fn tpl(key: &str, lang: Lang) -> &'static str {
    copy::lookup(DIR, key, lang)
        .unwrap_or_else(|| panic!("assets/scenes/{DIR}/copy.zh.txt: no `{key}`"))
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

impl RowState {
    /// Which row of [`INKS`] a row in this state is drawn from.
    fn index(self) -> usize {
        match self {
            RowState::Pending => 0,
            RowState::Walked => 1,
            RowState::Focus => 2,
        }
    }
}

/// One row's six inks, one set per state: bar 1, bar 2, the diagonal joining
/// them, the locus name, the gap, the share.
///
/// Written the way the figure language spells a colour — `gap@0.55` is the gap
/// ink at 55% — rather than as a mixed `#rrggbbaa`, so the inks stay named
/// colours that follow the theme instead of eight-bit numbers frozen here. The
/// table is three rows, not six choices per state, because a row whose bar and
/// label disagreed about which state it is in would be a mistake no screenshot
/// shows until someone reads it closely.
const INKS: [&[&str; 6]; 3] = [
    // Not counted: both bars sit on the track, the link is its faintest.
    &[
        "gap@0.55",
        "gap@0.55",
        "gap@0.35",
        "text_dim",
        "text_dim",
        "accent@0.7",
    ],
    // Counted, and not the row under the cursor: the bars fill, the text lifts.
    &[
        "accent",
        "warm",
        "gap",
        "text_secondary",
        "text_dim",
        "accent@0.7",
    ],
    // The row the card is describing: everything at full strength.
    &["accent", "warm", "gap", "text", "text", "accent"],
];

/// One locus's row: five numbers and six inks.
///
/// The file reads them by field — `$loci:p1`, `$loci:between` — so a row is
/// built whole and travels whole. Building it as one value keeps its eleven
/// columns in step: a field added here is a field every statement can ask for,
/// and a misspelt field is reported at the `$` rather than printing a
/// neighbour's value.
///
/// Nothing here is spelled into a string: the statements print the numbers, with
/// the places and the prefix they state (`docs/HELIXSVG.md` §2.7). That is why
/// the row name is the row's *number* — `L01` is `L` plus two places, which is a
/// property of the label column, not of this list.
fn locus_row(
    locus: fst::Locus,
    row: usize,
    state: RowState,
    inks: &[&str; 6],
) -> Record {
    // The share is blank until the walk reaches the locus: a row whose number is
    // not known yet carries an empty string, and an empty run is zero wide, so
    // the right edge stays straight.
    let between = match state {
        RowState::Pending => Var::Text(String::new()),
        RowState::Walked | RowState::Focus => Var::Num(locus.between()),
    };
    [
        ("p1", Var::Num(locus.p1())),
        ("p2", Var::Num(locus.p2())),
        ("gap", Var::Num(locus.gap())),
        ("name", Var::Num(row as f64)),
        ("between", between),
        ("bar1", Var::Word(inks[0].to_owned())),
        ("bar2", Var::Word(inks[1].to_owned())),
        ("link", Var::Word(inks[2].to_owned())),
        ("name_ink", Var::Word(inks[3].to_owned())),
        ("gap_ink", Var::Word(inks[4].to_owned())),
        ("split_ink", Var::Word(inks[5].to_owned())),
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
    fn painted(key: &str, state: &State, tick: usize, lang: Lang) -> String {
        say(key, lang, &facts(state, tick, lang))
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
        // The last row clears the page, the first sits under the ruler.
        let page = state.plan.main;
        assert!(centres[11] - 5.0 > page.min.y, "{}", centres[11]);
        assert!(centres[0] < state.plan.head - 50.0, "{}", centres[0]);
    }

    /// The picture is the page's middle, not its top.
    ///
    /// This screen draws its own three sentences, so it takes the template
    /// without a footer band and the whole page is its to use. The stack —
    /// column headers, twelve rows, three sentences — is placed with the air
    /// above it equal to the air below it. Anchoring the rows under the heading
    /// instead is what left the copy this round started from: the picture in the
    /// top half, the card's first value under the frosted panel.
    #[test]
    fn the_stack_sits_in_the_middle_of_the_page() {
        for index in 0..EXAMPLES.len() {
            let state = state(index);
            let still = still(&state, 3, Lang::Zh);
            // The column headers stand 34 px above the first row, and the
            // lowest word on the page is the closing sentence.
            let top = row_centres(&still)[0] + 34.0;
            let bottom = still
                .labels
                .iter()
                .map(|label| label.at.y)
                .fold(f32::INFINITY, f32::min);
            let above = (state.plan.head - 8.0) - top;
            let below = bottom - state.plan.main.min.y;
            assert!(
                (above - below).abs() < 0.5,
                "example {index}: {above} above, {below} below"
            );
        }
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
        // put there under that name — the card prints it, with the places its
        // own statement asks for — and a name this tick has no row for is a
        // blank line rather than a zero. The rows are the copy file's, in its
        // order — p1, p2, freq_gap, hs, ht, between.
        let card_at = |tick| -> Vec<Option<f64>> {
            let mut vars = facts(&state, tick, Lang::Zh);
            scene_figure::panel(&mut vars, DIR, "card", Lang::Zh);
            let Some(Var::Records(rows)) = vars.get("card") else {
                panic!("卡片没有进袋子");
            };
            rows.iter()
                .map(|row| match row.get("value") {
                    Some(Var::Num(value)) => Some(*value),
                    Some(Var::Text(blank)) if blank.is_empty() => None,
                    other => panic!("面板的一行没有值：{other:?}"),
                })
                .collect()
        };
        let card = card_at(3);
        assert_eq!(card[0], Some(0.7));
        assert_eq!(card[1], Some(0.4));
        assert!((card[3].expect("hs") - 0.45).abs() < 1e-9);
        assert_eq!(card_at(0)[0], None);
    }

    /// The card's heading comes from the stage's script line, and the four
    /// stages name three keys: nothing counted, one locus, the whole run.
    ///
    /// The keys themselves are the copy file's business; what this checks is
    /// that the script points at the right one.
    #[test]
    fn the_card_heading_says_where_the_walk_is() {
        let state = state(0);
        assert_eq!(part(Stage::Ask, "card"), "card.none");
        assert_eq!(part(Stage::Walk, "card"), "card.at");
        assert_eq!(part(Stage::Sum, "card"), "card.all");
        assert_eq!(part(Stage::Report, "card"), "card.all");
        assert_eq!(
            painted(part(Stage::Ask, "card"), &state, 0, Lang::Zh),
            "还没开始数"
        );
        assert_eq!(
            painted(part(Stage::Walk, "card"), &state, 1, Lang::Zh),
            "第 1 个位点，共 12"
        );
        assert_eq!(
            painted(part(Stage::Report, "card"), &state, 14, Lang::Zh),
            "12 个位点都数完了"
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
                    let stage = state.trace.stage(tick);
                    for (label, name) in
                        [("strip", "strip"), ("note", "note"), ("card head", "card")]
                    {
                        assert!(
                            !painted(part(stage, name), &state, tick, lang)
                                .trim()
                                .is_empty(),
                            "{}: {label} {tick} in {lang:?}",
                            example.id
                        );
                    }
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
        let closing = painted(closing_key(&state.trace), &state, last_tick, Lang::Zh);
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
            &first_state,
            first_state.trace.timeline_len() - 1,
            Lang::Zh,
        );
        let second = painted(
            closing_key(&second_state.trace),
            &second_state,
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
                    assert!(!state.narration(tick, lang).trim().is_empty());
                    assert_eq!(state.stats(tick, lang).len(), 4);
                    let stage = state.trace.stage(tick);
                    let lines = [
                        painted(part(stage, "strip"), &state, tick, lang),
                        painted(part(stage, "note"), &state, tick, lang),
                        painted(part(stage, "card"), &state, tick, lang),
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
            for lang in [Lang::Zh, Lang::En] {
                assert!(
                    !painted(closing_key(&state.trace), &state, last, lang)
                        .trim()
                        .is_empty()
                );
            }
        }
    }

    /// Every key a stage's script names is a line the copy file has, in both
    /// languages.
    ///
    /// A typo in `say.<stage>` is not a compile error and not a visible one
    /// either: only that stage's sentence goes missing, and only when a reader
    /// gets there. Walking the tables here is the cheap half of the check; the
    /// other half is `copy::problems`, which compares the two files' keys.
    #[test]
    fn every_part_a_stage_names_is_a_line_the_file_has() {
        for stage in [Stage::Ask, Stage::Walk, Stage::Sum, Stage::Report] {
            for name in ["card", "strip", "note", "nar"] {
                let key = part(stage, name);
                for lang in [Lang::Zh, Lang::En] {
                    assert!(
                        copy::lookup(DIR, key, lang).is_some(),
                        "say.{}: `{name}={key}` is not in {lang:?}",
                        stage.key()
                    );
                }
            }
            let rows = part(stage, "stat");
            assert!(!copy::keys(DIR, rows).is_empty(), "{}: {rows}", stage.key());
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
