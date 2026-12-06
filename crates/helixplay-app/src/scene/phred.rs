//! Base quality: how much a letter is worth.
//!
//! The pileup is the same shape the phasing screen uses - reads in rows, sites
//! in columns - but that screen reads the letters alone. Here every letter
//! carries the score the sequencer gave it, and the screen folds those scores
//! into a belief about one disputed site. Two weak votes for `A` lose to one
//! strong vote for `G`, and the written answer is a probability, not a count.
//!
//! The frame is meant to be checked, not admired: the four bars at the right
//! are the belief at the disputed site and sum to one, the vote line under them
//! is what counting would have said, and the two disagreeing is the whole
//! lesson.
//!
//! The picture — position row, reference row, read labels, the rule, every cell,
//! the gauge inside it, the tracks, the four bars, and the letters and scores
//! printed on them — is `assets/scenes/phred/figure.hxs`, whole. The file places
//! its own columns and rows out of the page's slots, so the scene hands over no
//! coordinate at all: what leaves here is the run — which reads reached which
//! sites, what they called, how sure they were, and what the four bases are
//! worth at the disputed site.
//!
//! The words are the same directory's `copy.*.txt`, and so is the script: which
//! sentence a tick says is a stage name (`say.<stage>`), and the stage is
//! decided by what the read did, not by a counter. The right column has its own
//! four readings — nothing called, a vote with no winner, the vote with the
//! evidence, against it — and each of them writes its six lines in full in
//! `answer.<state>`, blank slots and all. The shell reads the rest
//! (`Model::ASSETS`), so this file is left with the run's arithmetic and the
//! case the data fell in.

use bevy::prelude::*;
use helixplay_core::phred::{self, BASES, Example, Trace};
use helixsvg::{Record, Var, Vars};

use crate::copy;
use crate::ink;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Story};
use crate::theme::{BASE_COLORS, BG, TEXT, TEXT_DIM, TEXT_SECONDARY, mix};

/// The pileup in the wide slot, the belief panel in the narrow one: the reads
/// are the evidence, the panel is what the evidence is worth. No footer band,
/// so the two columns take the whole body.
const PAGE: Template = Template::FigureSidebar;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Phred,
    name: Phrase::asset(DIR, "name"),
    subtitle: Phrase::asset(DIR, "subtitle"),
    tagline: Phrase::asset(DIR, "tagline"),
    template: PAGE,
    category: Category::Variation,
    aliases: &["phred", "quality", "consensus", "pileup", "baseq"],
    handout: &[],
};

/// This screen's copy and figure directory, `assets/scenes/phred/`.
const DIR: &str = "phred";

/// What an answer falls back to when the vote is split.
///
/// Every other word on this screen is the figure's (`$copy:…`, the whole table
/// in one record); this one is not printed by the figure but spoken by a
/// sentence, so the scene needs it by name.
const TIE: Phrase = Phrase::asset(DIR, "tie");

/// What this screen offers and how it says it.
///
/// The walk itself — which specimen is open, its run, the rebuild after a
/// switch — belongs to [`Story`]; this type holds what is `phred`'s own: the
/// numbers each tick's sentences and marks talk about.
pub struct Phred;

/// The open specimen and its run.
pub type State = Story<Phred>;

impl Model for Phred {
    type Trace = Trace;
    type Example = &'static phred::Example;
    type Plan = Frame;

    const SCENE: Scene = Scene::Phred;
    const TEMPLATE: Template = PAGE;
    /// The whole screen is `assets/scenes/phred/figure.hxs`, so nothing is
    /// painted here.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Phred));
    /// The words are files too: the script (which sentence a stage prints), the
    /// statistics list, the four readings of the right column (`answer.<state>`),
    /// the specimen's own question. The shell reads them, so this impl is left
    /// with the run's arithmetic and the two cases it falls in.
    const ASSETS: Option<&'static str> = Some(DIR);

    fn trace(example: &'static Self::Example) -> Trace {
        phred::trace(example)
    }

    /// The figure places its own columns and rows; the page is all this screen
    /// asks the window for.
    fn plan(frame: &Frame, _example: &Self::Example, _trace: &Trace) -> Frame {
        *frame
    }

    fn timeline_len(trace: &Trace) -> usize {
        trace.timeline_len()
    }

    /// What this tick's line is about, as the script's own `say.<stage>` key.
    ///
    /// Not a counter: every tick is the same phase (`weigh`, from
    /// `stage.phase` in the copy file), and what changes is what the read did —
    /// stop short of the disputed site, agree with it, turn it over — or, at the
    /// end, which of the four closing readings the run came to. The stage is
    /// therefore the case, and `say.<stage>` says which sentence it prints; the
    /// words themselves are `nar.*` and `closing.*` in the same file.
    fn stage(trace: &Trace, tick: usize) -> Option<&'static str> {
        let example = trace.example;
        let last = trace.timeline_len() - 1;
        if tick == 0 {
            return Some("ask");
        }
        if tick == last {
            return Some(closing_case(trace, example));
        }
        let step = trace.step(tick);
        let read = step.read.expect("a middle tick has a read");
        let entry = &example.reads[read];
        if !(entry.from..=entry.to).contains(&example.focal) {
            return Some("miss");
        }
        let before = trace.step(tick - 1).winner().map(|(base, _)| base);
        let now = step.winner().map(|(base, _)| base);
        Some(if before != now { "turn" } else { "call" })
    }

    /// The run's numbers, the lists its figure repeats over, and the two words
    /// only the run can name (the vote, when it is tied).
    ///
    /// One bag for the whole screen: a `{chance}` in a sentence and the bar's
    /// share are one value, written once. The figure is compiled against this
    /// same bag, so a `$cells:q` and a `{q}` are the same number under two
    /// spellings for two readers.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        fill(story, tick, lang, vars);
    }
}

/// The colour a base is drawn in, the same four the rest of the app uses.
fn base_color(base: char) -> Color {
    match base {
        'A' => BASE_COLORS[2],
        'C' => BASE_COLORS[1],
        'G' => BASE_COLORS[3],
        'T' | 'U' => BASE_COLORS[0],
        _ => TEXT_SECONDARY,
    }
}

/// True once the replay has folded one read in.
fn folded(tick: usize, read: usize) -> bool {
    tick > read
}

/// Every value this screen spells, in one bag.
///
/// Read by the sentences the shell says and by the figure, which is compiled
/// against this same bag: a `{q}` in a line and a `$cells:q` in a cell are one
/// number under two spellings. What the drawing gets is its *data* — how many
/// reads and sites there are, one record per cell, the marks under a consensus
/// letter that disagrees, the four bars — and no coordinate: where they sit is
/// the figure's.
fn fill(story: &Story<Phred>, tick: usize, lang: Lang, vars: &mut Vars) {
    let example = story.example();
    let trace = &story.trace;
    let step = trace.step(tick);
    let focal = example.focal;
    let site = &example.sites[focal];

    // What the sentences are about: the disputed site, its reference base, and
    // the answer the run has reached so far.
    scene_figure::num(vars, "pos", f64::from(site.pos));
    scene_figure::text(vars, "ref", &site.reference.to_string());
    let (base, chance) = step.winner().unwrap_or(('—', 0.0));
    scene_figure::text(vars, "base", &base.to_string());
    scene_figure::num(vars, "chance", chance);
    scene_figure::num(vars, "error", (1.0 - chance).max(0.0));
    scene_figure::num(vars, "q", step.q());

    // What counting alone would answer, and the votes it counted. Each vote is
    // one line of the copy file — `{base} {count:0}`, and `· {base} {count:0}`
    // for every one after the first — so the separator's spaces live in the
    // file too, and this loop only concatenates what it is handed.
    let vote = step
        .vote()
        .map_or_else(|| TIE.get(lang).to_owned(), |base| base.to_string());
    scene_figure::text(vars, "vote", &vote);
    let mut entries = Vec::new();
    for (index, (base, count)) in BASES
        .iter()
        .zip(step.votes)
        .filter(|(_, count)| *count > 0)
        .enumerate()
    {
        let mut one = Vars::new();
        scene_figure::text(&mut one, "base", &base.to_string());
        scene_figure::num(&mut one, "count", count as f64);
        let key = if index == 0 {
            "vote.first"
        } else {
            "vote.next"
        };
        entries.push(copy::say(DIR, key, lang, &one));
    }
    scene_figure::text(vars, "counts", &entries.concat());

    // How far the walk has come: reads folded in, depth at the disputed site.
    scene_figure::num(vars, "taken", tick.min(example.reads.len()) as f64);
    scene_figure::num(vars, "total", example.reads.len() as f64);
    scene_figure::num(vars, "depth", step.coverage[focal] as f64);

    // The read this tick folded in, for the middle lines; the opening and the
    // last tick have none, and nothing said there asks for these. `read_base`
    // and `read_q` are that read's own call, not the run's verdict — the two do
    // not share a name (§164).
    let read = step.read.map(|index| &example.reads[index]);
    let call = step.read.and_then(|index| example.call(index, focal));
    scene_figure::text(vars, "id", read.map_or("", |entry| entry.id));
    scene_figure::num(vars, "from", read.map_or(0, |entry| entry.from) as f64);
    scene_figure::num(vars, "to", read.map_or(0, |entry| entry.to) as f64);
    let read_base = call.map_or('—', |call| call.base);
    scene_figure::text(vars, "read_base", &read_base.to_string());
    scene_figure::num(vars, "read_q", f64::from(call.map_or(0, |call| call.q)));

    // The specimen's own question: a line of the copy file, keyed by its id,
    // filled from this same bag — a question that quotes the site's position
    // prints the number, rather than passing its braces on to `nar.ask`.
    let question = copy::say_case(DIR, "question", example.id, lang, vars);
    scene_figure::text(vars, "question", &question);

    // 图的数据：行数、列数、每一格、变异标记、四条概率条。
    //
    // The figure places them; this says what they are. `site` and `read` are
    // one-based because the file multiplies them by a gap and subtracts — a
    // column is `col_left + (site - 1) * col_gap`, written there.
    scene_figure::num(vars, "reads", example.reads.len() as f64);
    scene_figure::num(vars, "sites", example.sites.len() as f64);

    // The row above the grid: the position numbers and the reference letters.
    // The numbers travel as numbers; how many places the row prints is the
    // statement's (`decimals=0` beside `$pos_label`), not this file's.
    let positions = example.sites.iter().map(|site| site.pos as f32);
    vars.insert("pos_label".to_owned(), Var::Nums(positions.collect()));
    let reference = example.sites.iter().map(|site| site.reference.to_string());
    vars.insert("ref_label".to_owned(), Var::Texts(reference.collect()));
    let reads = example.reads.iter().map(|entry| entry.id.to_string());
    vars.insert("read_id".to_owned(), Var::Texts(reads.collect()));

    // The consensus row: a letter per site, or a question mark where nothing
    // has been called yet, each in its own ink.
    let (letters, inks): (Vec<String>, Vec<String>) = example
        .sites
        .iter()
        .enumerate()
        .map(|(site, _)| match step.picks[site] {
            Some(pick) => (pick.to_string(), ink::hex(base_color(pick))),
            None => ("?".to_owned(), "text_dim".to_owned()),
        })
        .unzip();
    vars.insert("consensus_letter".to_owned(), Var::Texts(letters));
    vars.insert("consensus_ink".to_owned(), Var::Words(inks));

    // One record per cell, one per site its read reaches.
    let cells: Vec<Record> = example
        .reads
        .iter()
        .enumerate()
        .flat_map(|(read, entry)| {
            let folded = folded(tick, read);
            (entry.from..=entry.to).map(move |site| cell(example, read, site, folded))
        })
        .collect();
    vars.insert("cells".to_owned(), Var::Records(cells));

    // The mark under a consensus letter that differs from the reference: one
    // record per differing site, so a site that agrees has nothing to draw and
    // the statement produces no mark at all.
    let marks: Vec<Record> = (0..example.sites.len())
        .filter(|site| {
            matches!(step.picks[*site], Some(pick) if pick != example.sites[*site].reference)
        })
        .map(|site| [("site".to_owned(), Var::Num((site + 1) as f64))].into_iter().collect())
        .collect();
    vars.insert("marks".to_owned(), Var::Records(marks));

    // The four bars: what each base is worth at the disputed site.
    let bars: Vec<Record> = BASES
        .iter()
        .enumerate()
        .map(|(index, label)| {
            let tint = base_color(*label);
            [
                ("label", Var::Text(label.to_string())),
                ("label_ink", Var::Word(ink::hex(tint))),
                ("fill", Var::Word(ink::hex(mix(BG, tint, 0.85)))),
                ("share", Var::Num(step.posterior[index])),
            ]
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value))
            .collect()
        })
        .collect();
    vars.insert("bars".to_owned(), Var::Records(bars));

    // The right column's four lines, and the two fragments the statistics quote.
    //
    // Which of the four readings this tick is, is the run's: nothing called and
    // nothing voted, a vote with no winner behind it, the vote with the evidence
    // or against it. What each reading says — and which of the six slots it
    // leaves out, which is how the rail looks before the evidence arrives — is
    // `answer.<state>` in the copy file: six lines of prose that used to be six
    // branches here, and one table instead of two for the rail and the panel.
    let rail = match (step.winner().is_some(), step.votes.iter().sum::<u32>()) {
        (false, 0) => "none",
        (false, _) => "split",
        (true, _) if step.disagrees() => "disagree",
        (true, _) => "agree",
    };
    let answer = copy::fields(DIR, &format!("answer.{rail}"));
    for part in ["verdict", "quality", "votes", "note", "belief", "result"] {
        let line = answer
            .iter()
            .find(|(name, _)| *name == part)
            .map(|(_, key)| copy::say(DIR, key, lang, vars))
            .unwrap_or_default();
        vars.insert(part.to_owned(), Var::Text(line));
    }
    for (part, colour) in copy::fields(DIR, &format!("ink.answer.{rail}")) {
        vars.insert(part.to_owned(), Var::Word(colour.to_owned()));
    }
}

/// One cell: its row and column, the base called there, that read's score, and
/// the four inks this cell's state gives them.
///
/// The tints are colour arithmetic — a base mixed into the background at one of
/// two weights, faint before the replay reaches the read and solid after — which
/// the language does not do, so they arrive as `#rrggbbaa`.
fn cell(example: &Example, read: usize, site: usize, folded: bool) -> Record {
    let call = example
        .call(read, site)
        .expect("a cell exists only where its read reaches");
    let tint = base_color(call.base);
    let [fill, letter, score, gauge] = if folded {
        [
            mix(BG, tint, 0.30),
            mix(tint, TEXT, 0.35),
            TEXT_SECONDARY,
            tint,
        ]
    } else {
        [
            mix(BG, tint, 0.10),
            tint.with_alpha(0.45),
            TEXT_DIM.with_alpha(0.35),
            tint.with_alpha(0.30),
        ]
    };
    [
        ("site", Var::Num((site + 1) as f64)),
        ("read", Var::Num((read + 1) as f64)),
        ("fill", Var::Word(ink::hex(fill))),
        ("letter", Var::Text(call.base.to_string())),
        ("letter_ink", Var::Word(ink::hex(letter))),
        ("q", Var::Num(f64::from(call.q))),
        ("q_ink", Var::Word(ink::hex(score))),
        ("gauge_ink", Var::Word(ink::hex(gauge))),
    ]
    .into_iter()
    .map(|(name, value)| (name.to_owned(), value))
    .collect()
}

/// Which closing line this run gets.
///
/// Not a stage's question: the four readings differ in what the data turned out
/// to be — nothing reached the site, one read did, the vote disagrees with the
/// evidence, or the two agree — and each reading is a stage of the script
/// (`say.close.none`, …) whose `nar=` names the sentence.
fn closing_case(trace: &Trace, example: &Example) -> &'static str {
    let step = trace.step(trace.timeline_len() - 1);
    if step.winner().is_none() {
        "close.none"
    } else if step.coverage[example.focal] == 1 {
        "close.single"
    } else if step.disagrees() {
        "close.vote"
    } else {
        "close.agree"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::cli::Options;
    use crate::scene::Demo;
    use crate::scene::Driver;
    use crate::scene_reel::Still;
    use crate::scene_script;

    /// Every stage the script can reach, as `say.<stage>` names them: four for
    /// the middle of the walk, four for the readings it can close on.
    const STAGES: [&str; 8] = [
        "ask",
        "miss",
        "turn",
        "call",
        "close.none",
        "close.single",
        "close.vote",
        "close.agree",
    ];

    fn demo() -> Demo {
        Demo::new(&Options {
            scene: Some("phred".to_owned()),
            ..Default::default()
        })
    }

    /// One specimen open, its run built.
    fn state_for(id: &str) -> State {
        let mut state = State::new(&Options::default());
        assert!(state.select_example(id), "{id}");
        state
    }

    /// One tick's whole picture, exactly as the viewer's default paint makes it.
    fn still(state: &State, tick: usize, lang: Lang) -> Still {
        Still::of(scene_figure::compile(DIR, &Phred::vars(state, tick, lang)))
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

    /// The cells: everything a hundred pixels wide, which is the file's one
    /// flat size (`let cell_w = 100`). A gauge is narrower, a bar is a share.
    fn cells(still: &Still) -> Vec<(f32, f32, f32, f32)> {
        rects(still)
            .into_iter()
            .filter(|r| (r.2 - r.0 - 100.0).abs() < 1e-2)
            .collect()
    }

    /// The centre heights of the cells' rows, top first.
    fn row_centres(still: &Still) -> Vec<f32> {
        let mut centres: Vec<f32> =
            cells(still).iter().map(|r| (r.1 + r.3) * 0.5).collect();
        centres.sort_by(|a, b| b.partial_cmp(a).expect("a page has a top"));
        centres.dedup_by(|a, b| (*a - *b).abs() < 1e-2);
        centres
    }

    /// A tick's picture is a whole picture: the file places the last row so its
    /// chip clears the rule over the consensus line, and the caption stays on
    /// the page under it.
    ///
    /// The first cut put the last row's middle on the consensus row's own line:
    /// the chips and the letters printed on top of each other, which is only
    /// visible in a screenshot. Now the file's own `let read_gap` has to leave
    /// half a chip between them.
    #[test]
    fn the_last_read_row_clears_the_rule_above_the_consensus() {
        for example in phred::EXAMPLES {
            let state = state_for(example.id);
            for tick in [0, state.timeline_len() - 1] {
                let still = still(&state, tick, Lang::Zh);
                let lowest = cells(&still)
                    .iter()
                    .map(|r| r.1)
                    .fold(f32::INFINITY, f32::min);
                let rule = still
                    .items
                    .iter()
                    .filter_map(|item| match item {
                        helixsvg::Item::Line { pts, .. } => Some(pts[0].y),
                        _ => None,
                    })
                    .next()
                    .expect("the rule under the grid");
                assert!(
                    lowest > rule,
                    "{} at {tick}: chip bottom {lowest} vs rule {rule}",
                    example.id
                );
                // And the caption, the lowest word of the picture, stays on the
                // page.
                let page = state.plan.main;
                let caption = still
                    .labels
                    .iter()
                    .map(|label| label.at.y)
                    .fold(f32::INFINITY, f32::min);
                assert!(caption > page.min.y, "{} at {tick}: {caption}", example.id);
            }
        }
    }

    /// Three reads must not be thrown to the four corners: the file caps the
    /// row pitch, and the pileup stops where its band ends instead of using the
    /// whole page. The six-read example is the one that does reach the bottom.
    #[test]
    fn a_short_example_keeps_its_rows_a_stack() {
        let short = row_centres(&still(&state_for("phred-single"), 0, Lang::Zh));
        let long = row_centres(&still(&state_for("phred-poll"), 0, Lang::Zh));
        assert_eq!(short.len(), 3);
        assert_eq!(long.len(), 6);
        let pitch = |centres: &[f32]| centres[0] - centres[1];
        assert!(pitch(&short) <= 130.0, "{}", pitch(&short));
        assert!(
            pitch(&long) < pitch(&short),
            "{} vs {}",
            pitch(&long),
            pitch(&short)
        );
        // The short one leaves the bottom of the page empty; the long one takes
        // more of it, because its band is the same and it has more rows to put
        // in it.
        assert!(*short.last().expect("three rows") > *long.last().expect("six rows"));
    }

    /// The bars and their values stay inside the rail, and the pileup's last
    /// chip ends before the panel's letters begin.
    #[test]
    fn the_bars_and_their_values_stay_inside_their_column() {
        let example = phred::EXAMPLES[0];
        let state = state_for(example.id);
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let rail = frame.rail.expect("the belief panel has its own column");
        let still = still(&state, 0, Lang::Zh);

        // `0.00` is the widest reading, printed just past the track.
        let values_end = still
            .labels
            .iter()
            .filter(|label| label.text.parse::<f32>().is_ok())
            .map(|label| {
                label.at.x + crate::textgfx::width(&label.text, label.face, label.size)
            })
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(values_end <= rail.max.x, "{values_end}");

        // The pileup's last chip ends before the rail begins.
        let last_chip = cells(&still)
            .iter()
            .map(|r| r.2)
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(last_chip < rail.min.x, "{last_chip}");
        assert!(last_chip <= frame.main.max.x, "{last_chip}");
    }

    #[test]
    fn the_screen_opens_with_the_reads_and_no_call() {
        let demo = demo();
        assert_eq!(demo.stats(0, Lang::Zh)[0], "read 0/6");
        assert_eq!(demo.stats(0, Lang::Zh)[1], "深度 0");
        assert_eq!(demo.stats(0, Lang::Zh)[2], "证据 —");
        assert_eq!(demo.stats(0, Lang::Zh)[3], "结论 —");
        assert!(demo.narration(0, Lang::Zh).contains('？'));
        assert_eq!(demo.knobs(Lang::Zh).len(), 0, "no knobs on this screen");
    }

    #[test]
    fn a_read_that_misses_the_site_leaves_it_alone() {
        let demo = demo();
        let line = demo.narration(1, Lang::Zh);
        assert!(line.contains("R1"), "{line}");
        assert!(line.contains("没跨到"), "{line}");
        assert_eq!(demo.stats(1, Lang::Zh)[1], "深度 0");
    }

    #[test]
    fn the_weak_reads_are_named_with_their_scores() {
        let demo = demo();
        let line = demo.narration(2, Lang::Zh);
        assert!(line.contains("R2"), "{line}");
        assert!(line.contains("A，Q10"), "{line}");
        assert_eq!(demo.stats(2, Lang::Zh)[1], "深度 1");
        assert_eq!(demo.stats(2, Lang::Zh)[3], "结论 A Q10");
    }

    #[test]
    fn the_strong_read_turns_the_site_over() {
        let demo = demo();
        let line = demo.narration(4, Lang::Zh);
        assert!(line.contains("R4"), "{line}");
        assert!(line.contains("G，Q30"), "{line}");
        assert!(line.contains("翻"), "{line}");
        // `{chance:2}` is two places, trailing zeros dropped: `0.8`, not
        // `0.80` (one spelling of a number, `LESSONS.md` §158).
        assert_eq!(demo.stats(4, Lang::Zh)[2], "证据 G 0.8");
        assert_eq!(demo.stats(4, Lang::Zh)[3], "结论 G Q7");
    }

    #[test]
    fn the_closing_line_names_the_vote_that_lost() {
        let demo = demo();
        let end = demo.timeline_len() - 1;
        let line = demo.narration(end, Lang::Zh);
        assert!(line.contains("判成 G"), "{line}");
        assert!(line.contains("Q7"), "{line}");
        assert!(line.contains("数票给的是 A"), "{line}");
        let english = demo.narration(end, Lang::En);
        assert!(english.contains("Counting votes says A"), "{english}");
    }

    #[test]
    fn one_read_deep_answers_with_that_reads_score() {
        let demo = Demo::new(&Options {
            scene: Some("phred".to_owned()),
            example: Some("phred-single".to_owned()),
            ..Default::default()
        });
        let end = demo.timeline_len() - 1;
        let line = demo.narration(end, Lang::Zh);
        assert!(line.contains("只有一条 read"), "{line}");
        assert!(line.contains("Q30"), "{line}");
        assert_eq!(demo.stats(end, Lang::Zh)[1], "深度 1");
    }

    /// The whole pileup — rows, cells, gauges, tracks, bars — is
    /// `assets/scenes/phred/figure.hxs`, and this is the contract between the
    /// two halves: the file asks for names, the scene supplies them, and the two
    /// layers come back with the marks in the order the file wrote them.
    ///
    /// `scene_figure::compile` panics on an unbound name, so a file that asks for
    /// something the scene stopped handing over fails here rather than on screen.
    #[test]
    fn the_whole_pileup_is_a_figure_the_scene_can_fill() {
        let state = State::new(&Options::default());
        let example = phred::EXAMPLES[0];
        let cells: usize = example
            .reads
            .iter()
            .map(|entry| entry.to - entry.from + 1)
            .sum();
        let rects = |items: &[helixsvg::Item]| {
            items
                .iter()
                .filter(|item| matches!(item, helixsvg::Item::Rect { .. }))
                .count()
        };
        for lang in [Lang::Zh, Lang::En] {
            let figure =
                crate::scene_figure::compile(DIR, &Phred::vars(&state, 0, lang));
            let texts: Vec<&str> = figure
                .items
                .iter()
                .filter_map(|item| match item {
                    helixsvg::Item::Text { text, .. } => Some(text.as_str()),
                    _ => None,
                })
                .collect();
            // The rows above the cells: positions and the reference.
            assert!(texts.contains(&"41"), "{texts:?}");
            assert!(texts.contains(&"45"), "{texts:?}");
            let reference = example.sites[0].reference.to_string();
            assert!(texts.iter().any(|text| *text == reference), "{texts:?}");
            // The panel's heading, and the labels that name the bases.
            assert!(
                texts
                    .iter()
                    .any(|text| text
                        .contains(&example.sites[example.focal].pos.to_string())),
                "{texts:?}"
            );
            for base in BASES {
                let base = base.to_string();
                assert!(texts.iter().any(|text| *text == base), "{base} 不在标签里");
            }
            // The fixed words are the copy table's, read by the file itself
            // (`$copy:reference`, `$copy:call_caption`), in the language the
            // screen is set in.
            for key in ["reference", "call_caption", "bar_caption"] {
                let word = copy::lookup(DIR, key, lang).expect("a key the figure reads");
                assert!(texts.contains(&word), "{key} in {lang:?}: {texts:?}");
            }

            let layers = figure.layers();
            assert_eq!(layers.len(), 2, "the file names two layers");
            // Under the marks: the four tracks.
            assert_eq!(rects(layers[0]), 4);
            // Over them: a cell and a gauge per read-site, four bars, and a mark
            // under every consensus letter that disagrees (none at tick zero).
            assert_eq!(rects(layers[1]), cells * 2 + 4, "{lang:?}");
        }
    }

    /// Every word this scene prints is a key in `assets/scenes/phred/copy.*.txt`.
    #[test]
    fn every_string_this_scene_asks_for_is_in_its_files() {
        let phrases = [META.name, META.subtitle, META.tagline, TIE];
        for phrase in phrases {
            assert!(
                phrase.is_asset(),
                "phred's copy lives in assets/scenes/phred"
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
        let handout = crate::copy::handout(Scene::Phred).expect("phred is registered");
        assert_eq!(handout.len(), 3, "three paragraphs");
    }

    /// Every line this screen can say, on every tick, in both languages.
    ///
    /// A coverage test, not a spelling test: a template with a hole the bag
    /// never fills panics in `copy::say`, and so does a key that is not in the
    /// file. Both would otherwise show up as a blank line on one tick.
    #[test]
    fn every_sentence_renders_on_every_tick() {
        for example in phred::EXAMPLES {
            let demo = Demo::new(&Options {
                scene: Some("phred".to_owned()),
                example: Some(example.id.to_owned()),
                ..Default::default()
            });
            for tick in 0..demo.timeline_len() {
                for lang in [Lang::Zh, Lang::En] {
                    let rows = demo.stats(tick, lang);
                    assert_eq!(rows.len(), 4, "{}: {tick} in {lang:?}", example.id);
                    assert!(
                        rows.iter().all(|row| !row.trim().is_empty()),
                        "{}: a blank row at {tick} in {lang:?}",
                        example.id
                    );
                    assert!(
                        !demo.narration(tick, lang).trim().is_empty(),
                        "{}: a blank line at {tick} in {lang:?}",
                        example.id
                    );
                }
            }
        }
    }

    /// Every stage the script can reach names a sentence, a list and a phase.
    ///
    /// A typo in `say.<stage>` is not a compile error and not a visible one
    /// either: only that tick's line goes missing, only in one language, and
    /// only when a reader gets there. Two of the eight stages — `close.none`
    /// and `close.agree` — are not reached by either specimen at all, so
    /// walking the table here is the only thing that sees them.
    #[test]
    fn every_stage_names_a_line_and_a_phase() {
        for stage in STAGES {
            for lang in [Lang::Zh, Lang::En] {
                let nar = scene_script::part(DIR, stage, "nar");
                assert!(
                    copy::lookup(DIR, nar, lang).is_some(),
                    "say.{stage}: `nar={nar}` is not a line in {lang:?}"
                );
                let stat = scene_script::part(DIR, stage, "stat");
                assert!(
                    !copy::items(DIR, stat).is_empty(),
                    "say.{stage}: `stat={stat}` is not a list"
                );
            }
            copy::phase(DIR, stage);
        }
    }

    /// The stage is what the read did, and the closing one is the run's reading.
    ///
    /// Not a counter and not a phase — eight stages share one phase — so this
    /// pins the judgement itself: the opening tick asks, a read that stops short
    /// leaves the site alone, the first call raises a base out of nothing, a
    /// later one that keeps it is a plain call, and the strong read turns it
    /// over. Get one of these wrong and the screen says the wrong sentence with
    /// every number still right.
    #[test]
    fn the_stage_is_what_the_read_did() {
        let poll = state_for("phred-poll");
        let stage = |tick: usize| Phred::stage(&poll.trace, tick);
        assert_eq!(stage(0), Some("ask"));
        // R1 covers sites 0–1, short of the disputed site 2.
        assert_eq!(stage(1), Some("miss"));
        // R2 reaches it with a weak `A`: the site has no answer, and now it has.
        assert_eq!(stage(2), Some("turn"));
        // R3 calls `A` again and changes nothing.
        assert_eq!(stage(3), Some("call"));
        // R4 (G, Q30) turns it over.
        assert_eq!(stage(4), Some("turn"));
        // R5 and R6 stay off the site.
        assert_eq!(stage(5), Some("miss"));
        assert_eq!(stage(6), Some("miss"));
        // The vote says A, the evidence says G: the closing line for that.
        let last = poll.timeline_len() - 1;
        assert_eq!(stage(last), Some("close.vote"));
        // One read deep: the closing line for a single read, not for a vote.
        let single = state_for("phred-single");
        assert_eq!(
            Phred::stage(&single.trace, single.timeline_len() - 1),
            Some("close.single")
        );
    }

    /// Every line this screen can say is a table the file has, in both languages.
    ///
    /// Walking the specimens covers the readings they reach; the ones they never
    /// do — `close.none`, `close.agree`, and the rail's `split` and `disagree` —
    /// are seen only here. A typo in a table is not a compile error and not a
    /// visible one either: that line goes missing, in one language, on the tick a
    /// reader happens to get there.
    #[test]
    fn every_reading_this_screen_can_take_is_a_table_the_file_has() {
        let families: [(&str, &[&str]); 3] = [
            ("closing", &["none", "single", "vote", "agree"]),
            ("belief", &["some", "none"]),
            ("result", &["some", "none"]),
        ];
        for (family, cases) in families {
            for case in cases {
                let key = format!("{family}.{case}");
                for lang in [Lang::Zh, Lang::En] {
                    assert!(
                        copy::lookup(DIR, &key, lang).is_some(),
                        "`{key}` is missing in {lang:?}"
                    );
                }
            }
        }
        // The rail's four readings: every slot a state names is one this scene
        // fills, the two lines that are always said are always named, and both
        // inks are colours the language knows.
        let slots = ["verdict", "quality", "votes", "note", "belief", "result"];
        for state in ["none", "split", "agree", "disagree"] {
            let table = copy::fields(DIR, &format!("answer.{state}"));
            for part in ["verdict", "votes"] {
                assert!(
                    table.iter().any(|(name, _)| *name == part),
                    "answer.{state}: no `{part}`"
                );
            }
            for &(part, key) in &table {
                assert!(
                    slots.contains(&part),
                    "answer.{state}: `{part}` is not a slot"
                );
                for lang in [Lang::Zh, Lang::En] {
                    assert!(
                        copy::lookup(DIR, key, lang).is_some(),
                        "answer.{state}: {part}={key} is not a line in {lang:?}"
                    );
                }
            }
            let inks = copy::fields(DIR, &format!("ink.answer.{state}"));
            assert_eq!(inks.len(), 2, "ink.answer.{state}: {inks:?}");
            for &(field, colour) in &inks {
                assert!(["vote_ink", "note_ink"].contains(&field), "{field}");
                assert!(
                    helixsvg::palette::get(colour).is_some(),
                    "ink.answer.{state}: `{colour}` is not a colour"
                );
            }
        }
        // The statistics list is the file's, in its order, and the heading is a
        // line of the file with two holes in it.
        let rows = copy::items(DIR, "stat.rows");
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0], "stat.reads.line");
        assert_eq!(rows[3], "stat.result.line");
        for lang in [Lang::Zh, Lang::En] {
            assert!(copy::lookup(DIR, "heading", lang).is_some());
        }
        assert_eq!(demo().stats(0, Lang::Zh)[0], "read 0/6");
    }

    /// A specimen's name and question are the copy file's, keyed by its id.
    #[test]
    fn every_specimen_is_named_and_asked_by_the_copy_file() {
        for example in phred::EXAMPLES {
            for lang in [Lang::Zh, Lang::En] {
                assert!(
                    !Phred::name(example, lang).trim().is_empty(),
                    "{} in {lang:?}",
                    example.id
                );
                assert!(
                    !copy::case(DIR, "question", example.id, lang)
                        .trim()
                        .is_empty(),
                    "{} in {lang:?}",
                    example.id
                );
            }
        }
        assert_eq!(Phred::name(&phred::EXAMPLES[0], Lang::Zh), "两条弱，一条强");
        assert_eq!(Phred::name(&phred::EXAMPLES[1], Lang::En), "one read deep");
    }

    /// A tick moves the picture, and the same tick twice is the same picture.
    ///
    /// The reel is built whole, so this is the property that replaced the
    /// rebuild stamp: tick `t` cannot inherit a word from `t - 1`.
    #[test]
    fn a_tick_moves_the_picture() {
        let state = State::new(&Options::default());
        let end = state.timeline_len() - 1;
        let words = |tick: usize| -> Vec<String> {
            still(&state, tick, Lang::Zh)
                .labels
                .into_iter()
                .map(|label| label.text)
                .collect()
        };
        assert_ne!(words(0), words(end));
        assert_eq!(words(0), words(0));
    }
}
