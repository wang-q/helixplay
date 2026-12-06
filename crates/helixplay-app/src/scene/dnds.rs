//! dN/dS: two versions of one gene, and how much of the change the protein
//! had to accept.
//!
//! The wheel screen said what one triplet codes for; it never said what happens
//! when a triplet changes. A change in the third position of `GGU` still codes
//! for glycine, one in the second position of `GCA` cannot stay alanine. Two
//! sequences seven bases apart therefore have not diverged equally everywhere,
//! and the number that says so is the ratio of the two rates - nonsynonymous
//! changes per nonsynonymous site over synonymous changes per synonymous site.
//!
//! The screen is one card and one ledger. The card holds the codon being read:
//! the two triplets, the two amino acids, how many synonymous sites that codon
//! has, and the changes split into the two kinds - averaged over the orders
//! they could have happened in, which is why a codon with two differences can
//! contribute half a change of each. The ledger adds it up in four cells and
//! turns them into two proportions, two distances and finally one ratio.
//!
//! The count a first pass makes - nonsynonymous codons over synonymous codons -
//! sits under the ledger for comparison. On both samples it is five or six
//! times the ratio, because the denominator is not the number of codons.
//!
//! The picture — both sequence bands, the card, the ledger, the three footer
//! lines and every coordinate — is `assets/scenes/dnds/figure.hxs`, and every
//! word is `assets/scenes/dnds/copy.*.txt`. The shell reads both (`Model::ASSETS`
//! and `Model::FIGURE`): the page's slots, the copy table, the stage's line, the
//! statistics panel. What is left here is the one thing no file can know: what
//! a tick's run came to — which codon is under the cursor, what its two triplets
//! are, and the four cells the walk has filled so far.

use bevy::prelude::*;
use helixplay_core::dnds::{self, Stage, Verdict};
use helixsvg::{Record, Var, Vars};

use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Story};

/// This screen's copy and figure directory, `assets/scenes/dnds/`.
const DIR: &str = "dnds";

/// Two sequences and the codon being read on the left, the ledger they feed on
/// the right: a table and its running total, so a board.
const PAGE: Template = Template::TableSidebar;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Dnds,
    name: Phrase::asset(DIR, "name"),
    subtitle: Phrase::asset(DIR, "subtitle"),
    tagline: Phrase::asset(DIR, "tagline"),
    template: PAGE,
    category: Category::Population,
    aliases: &[
        "dnds",
        "dn-ds",
        "kaks",
        "ka-ks",
        "omega",
        "selection",
        "nei",
    ],
    // Empty: `handout.1`.. in the copy file, read by `Scene::handout`.
    handout: &[],
};

/// What this screen offers and how it says it.
///
/// The walk itself — which specimen is open, its run, the rebuild after a switch
/// — belongs to [`Story`]; this type holds what is `dnds`'s own: the specimens,
/// the stage each tick fell in, and the numbers that stage's sentences and marks
/// talk about.
pub struct Dnds;

/// The open specimen and its run.
pub type State = Story<Dnds>;

impl Model for Dnds {
    type Trace = dnds::Trace;
    type Example = &'static dnds::Example;
    type Plan = Frame;

    const SCENE: Scene = Scene::Dnds;
    const TEMPLATE: Template = PAGE;
    /// Every mark on this screen is `assets/scenes/dnds/figure.hxs`.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Dnds));
    /// Every word — the card's headings, the ledger's labels, the footer's three
    /// lines and the stage table — is the copy files'.
    const ASSETS: Option<&'static str> = Some(DIR);
    /// One codon a tick and three ticks to read the account: double rate.
    const SPEED: f32 = 2.0;

    fn trace(example: &'static Self::Example) -> dnds::Trace {
        dnds::trace(example)
    }

    /// The figure places both bands, the card and the ledger itself; the page is
    /// all this screen asks the window for.
    fn plan(frame: &Frame, _example: &Self::Example, _trace: &dnds::Trace) -> Frame {
        *frame
    }

    fn timeline_len(trace: &dnds::Trace) -> usize {
        trace.timeline_len()
    }

    /// The stage's name is the case the tick fell in, not just the counter's
    /// step: a codon that did not change says a different sentence from one that
    /// changed and stayed synonymous, and a correction that gave up says a
    /// different one from a correction that worked.
    ///
    /// All of them are `say.<stage>` keys in the copy file — the words are there,
    /// this only decides which one applies.
    fn stage(trace: &dnds::Trace, tick: usize) -> Option<&'static str> {
        let step = trace.step(tick);
        Some(match trace.stage(tick) {
            Stage::Ask => "ask",
            Stage::Walk => {
                let codon = step.codon.as_ref().expect("a codon on every walk tick");
                if codon.split.total() == 0.0 {
                    "walk.identical"
                } else if codon.reference.amino() == codon.variant.amino() {
                    "walk.syn"
                } else if codon.paths.len() > 1 {
                    "walk.two"
                } else {
                    "walk.non"
                }
            }
            Stage::Divide => "divide",
            Stage::Correct => {
                if trace.corrected().is_some() {
                    "correct.ok"
                } else {
                    "correct.none"
                }
            }
            Stage::Report => match trace.verdict() {
                Verdict::Purifying => "report.purifying",
                Verdict::Neutral => "report.neutral",
                Verdict::Positive => "report.positive",
                Verdict::Silent => "report.silent",
            },
        })
    }

    /// The run's numbers, one record per base and per codon, and the three
    /// readings the account only has at the end.
    ///
    /// One bag for the whole screen, and the same bag the figure is compiled
    /// against: a `{walk_syn}` in the narration and a `$split_syn` beside the
    /// ledger are one value, written once. A reading the account does not have
    /// yet is not in the bag at all, and the line that prints it is an empty
    /// string — zero wide, so the right edge stays straight.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let step = trace.step(tick);
        let stage = trace.stage(tick);
        let example = story.example();
        let codons = example.codons();
        let bases = example.bases();

        // The two numbers the bands' geometry is made of: how many bases to
        // spread across the page, and how many codons to leave a gap between.
        scene_figure::num(vars, "bases", bases as f64);
        scene_figure::num(vars, "codons", codons as f64);
        scene_figure::num(vars, "walked", step.walked as f64);

        // Two sequence bands: the letter, whether the two differ there, and
        // whether the walk has reached it. One record per base carries all
        // three, so the two rows cannot colour the same column differently.
        let cells: Vec<Record> = (0..bases)
            .map(|index| {
                let first = example.reference[index / 3].as_bytes()[index % 3] as char;
                let second = example.variant[index / 3].as_bytes()[index % 3] as char;
                row([
                    ("ref", Var::Text(first.to_string())),
                    ("var", Var::Text(second.to_string())),
                    ("diff", flag(first != second)),
                    ("walked", flag(index / 3 < step.walked)),
                ])
            })
            .collect();

        // One record per codon: the amino acid the first sequence reads, whether
        // the protein changed, whether the walk reached it, and the ordinal the
        // band prints every fifth codon. The ordinal is a string because a codon
        // that prints nothing is a codon that prints nothing — an empty run is
        // zero wide, so the statement needs no flag.
        let codon_rows: Vec<Record> = (0..codons)
            .map(|codon| {
                let reference = example.reference_codon(codon);
                let variant = example.variant_codon(codon);
                let ordinal = if codon == 0 || (codon + 1) % 5 == 0 {
                    (codon + 1).to_string()
                } else {
                    String::new()
                };
                row([
                    ("acid", Var::Text(reference.amino().code().to_string())),
                    ("changed", flag(reference.amino() != variant.amino())),
                    ("walked", flag(codon < step.walked)),
                    ("index", Var::Text(ordinal)),
                ])
            })
            .collect();

        // The dark band sits on the codon being read, and exists on no other
        // tick: an empty run is the statement's absence.
        let cursor: Vec<Record> = if stage == Stage::Walk {
            vec![row([("codon", Var::Num(step.walked as f64))])]
        } else {
            Vec::new()
        };

        // The three ticks that read the finished account belong to no single
        // codon, so the card keeps the last one instead of going blank under the
        // totals. Before the walk there is no codon, and the card's lower half
        // is not drawn at all.
        let codon = step.codon.as_ref().or_else(|| match stage {
            Stage::Divide | Stage::Correct | Stage::Report => {
                trace.step(codons).codon.as_ref()
            }
            _ => None,
        });

        let (codon_ref, codon_var, acid_ref, acid_var, changed) = match codon {
            Some(codon) => (
                codon.reference.rna(),
                codon.variant.rna(),
                codon.reference.amino().triplet().to_owned(),
                codon.variant.amino().triplet().to_owned(),
                codon.reference.amino() != codon.variant.amino(),
            ),
            None => (
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                false,
            ),
        };
        // The card's lower half is a list with one entry when there is a codon
        // and no entry when there is not: a run of texts is the statement's
        // absence, so nothing has to be switched off.
        let card = |text: String| {
            Var::Texts(if codon.is_some() {
                vec![text]
            } else {
                Vec::new()
            })
        };
        vars.insert("card_ref".to_owned(), card(codon_ref.clone()));
        vars.insert("card_var".to_owned(), card(codon_var.clone()));
        vars.insert("card_acid_ref".to_owned(), card(acid_ref.clone()));
        vars.insert("card_acid_var".to_owned(), card(acid_var.clone()));
        vars.insert("card_arrow".to_owned(), card("->".to_owned()));
        vars.insert(
            "card_first".to_owned(),
            card(
                copy::lookup(DIR, "first", lang)
                    .expect("`first` is in the copy file")
                    .to_owned(),
            ),
        );
        vars.insert(
            "card_second".to_owned(),
            card(
                copy::lookup(DIR, "second", lang)
                    .expect("`second` is in the copy file")
                    .to_owned(),
            ),
        );
        scene_figure::num(vars, "changed", if changed { 1.0 } else { 0.0 });

        // The codon's own site count, both triplets' values and the average: a
        // codon that changed has a different number of synonymous sites
        // afterwards, so neither codon alone is the divisor.
        let (sites_from, sites_into, sites) = match codon {
            Some(codon) => (
                dnds::synonymous_sites(codon.reference),
                dnds::synonymous_sites(codon.variant),
                codon.sites,
            ),
            None => (0.0, 0.0, 0.0),
        };
        scene_figure::num(vars, "sites_from", sites_from);
        scene_figure::num(vars, "sites_into", sites_into);
        scene_figure::num(vars, "sites", sites);

        // The two kinds of change this codon contributes. A kind worth nothing
        // is drawn dim rather than left out: the row is a row either way.
        let (split_syn, split_non) = match codon {
            Some(codon) => (codon.split.synonymous, codon.split.nonsynonymous),
            None => (0.0, 0.0),
        };
        scene_figure::num(vars, "split_syn_value", split_syn);
        scene_figure::num(vars, "split_non_value", split_non);
        // Three lines of the card, as the file spells them: the site count, and
        // the two kinds of change. They are text rather than `$copy:` keys
        // because a key is substituted bare, and these lines have spaces in them
        // — a quoted value survives a space, a bare one splits into two tokens.
        let sites_line = copy::say(DIR, "sites_line", lang, vars);
        vars.insert("sites_line".to_owned(), card(sites_line));
        let split_syn_line = copy::say(DIR, "split_syn", lang, vars);
        vars.insert("split_syn".to_owned(), card(split_syn_line));
        let split_non_line = copy::say(DIR, "split_non", lang, vars);
        vars.insert("split_non".to_owned(), card(split_non_line));

        // The orders the changes could have happened in, at most two lines: six
        // lines of three-difference paths would neither fit nor teach more than
        // two, so the rest are counted instead of drawn.
        let paths: Vec<Record> = match codon {
            Some(codon) => path_lines(codon, lang, vars),
            None => Vec::new(),
        };

        // The ledger's four cells, added up over the codons walked so far.
        for (name, value) in [
            ("cell_syn_sites", step.tally.syn_sites),
            ("cell_non_sites", step.tally.non_sites),
            ("cell_syn_changes", step.tally.syn_changes),
            ("cell_non_changes", step.tally.non_changes),
            ("syn_sites", step.tally.syn_sites),
            ("non_sites", step.tally.non_sites),
            ("syn_changes", step.tally.syn_changes),
            ("non_changes", step.tally.non_changes),
            ("changes", step.tally.changes()),
        ] {
            scene_figure::num(vars, name, value);
        }
        scene_figure::num(vars, "sum_syn", step.tally.syn_sites);
        scene_figure::num(vars, "sum_non", step.tally.non_sites);
        scene_figure::num(vars, "sum_total", step.tally.sites());
        let sum_line = copy::say(DIR, "sum_line", lang, vars);
        scene_figure::text(vars, "sum_line", &sum_line);

        // The band's legend is a sentence and never changes, so the figure reads
        // it from the copy table (`$copy:legend`) rather than being handed it
        // again on every tick.

        vars.insert("cells".to_owned(), Var::Records(cells));
        vars.insert("codon_rows".to_owned(), Var::Records(codon_rows));
        vars.insert("cursor".to_owned(), Var::Records(cursor));
        vars.insert("paths".to_owned(), Var::Records(paths));

        // The specimen's own question, said on the first tick.
        let question = copy::case(DIR, "question", story.example().id, lang);
        scene_figure::text(vars, "question", question);

        // What the narration says about the codon being read: the two triplets
        // and what it contributed. Only the walk says this, but the names are
        // cheap and the sentence reads them by name.
        scene_figure::text(vars, "from", &acid_ref);
        scene_figure::text(vars, "into", &acid_var);
        scene_figure::text(vars, "reference", &codon_ref);
        scene_figure::text(vars, "variant", &codon_var);
        scene_figure::num(vars, "walk_syn", split_syn);
        scene_figure::num(vars, "walk_non", split_non);

        // Changes over sites: two proportions. Read from the divide onwards,
        // because before it there is no sum to divide.
        let proportion = match stage {
            Stage::Divide | Stage::Correct | Stage::Report => {
                let p = trace.proportion();
                scene_figure::num(vars, "ps", p.synonymous);
                scene_figure::num(vars, "pn", p.nonsynonymous);
                scene_figure::num(vars, "sd", step.tally.syn_changes);
                scene_figure::num(vars, "nd", step.tally.non_changes);
                copy::say(DIR, "proportion.line", lang, vars)
            }
            _ => String::new(),
        };
        scene_figure::text(vars, "proportion", &proportion);

        // The two distances, after the correction — and, when a proportion ran
        // past three quarters, the admission that the formula has no answer.
        // The two distances belong to the correction, so the narration says them
        // there; the ledger's line that prints them is only at the report.
        if matches!(stage, Stage::Correct | Stage::Report)
            && let Some(corrected) = trace.corrected()
        {
            scene_figure::num(vars, "ds", corrected.synonymous);
            scene_figure::num(vars, "dn", corrected.nonsynonymous);
        }
        let distance = if stage == Stage::Report {
            match trace.corrected() {
                Some(_) => copy::say(DIR, "distance.line", lang, vars),
                None => copy::lookup(DIR, "distance.none", lang)
                    .expect("`distance.none` is in the copy file")
                    .to_owned(),
            }
        } else {
            String::new()
        };
        scene_figure::text(vars, "distance", &distance);

        // The ratio and what it reads as, both only at the report.
        let omega = match (stage, trace.omega()) {
            (Stage::Report, Some(ratio)) => {
                scene_figure::num(vars, "omega_value", ratio);
                copy::say(DIR, "omega.line", lang, vars)
            }
            (Stage::Report, None) => copy::lookup(DIR, "omega.none", lang)
                .expect("`omega.none` is in the copy file")
                .to_owned(),
            _ => String::new(),
        };
        scene_figure::text(vars, "omega", &omega);

        let verdict = if stage == Stage::Report {
            copy::case(DIR, "verdict", trace.verdict().key(), lang).to_owned()
        } else {
            String::new()
        };
        scene_figure::text(vars, "verdict", &verdict);

        // What counting codons would have said, under the ledger: the count and
        // its ratio. The ratio is a reading on a dial, so the two places it keeps
        // are the copy's (`naive.ratio: {ratio:.2}`) and the scene hands only the
        // number; the line and the closing sentence then quote that one string,
        // because a sentence quoting a sentence is not a hole inside a hole.
        let naive_ratio = match (stage, trace.naive.ratio()) {
            (Stage::Report, Some(ratio)) => {
                scene_figure::num(vars, "ratio", ratio);
                copy::say(DIR, "naive.ratio", lang, vars)
            }
            (Stage::Report, None) => copy::lookup(DIR, "naive.undefined", lang)
                .expect("`naive.undefined` is in the copy file")
                .to_owned(),
            _ => String::new(),
        };
        scene_figure::text(vars, "naive", &naive_ratio);
        let naive_line = if stage == Stage::Report {
            let naive = trace.naive;
            scene_figure::num(vars, "naive_syn", naive.synonymous as f64);
            scene_figure::num(vars, "naive_non", naive.nonsynonymous as f64);
            scene_figure::text(vars, "naive_ratio", &naive_ratio);
            match naive.ratio() {
                Some(_) => copy::say(DIR, "naive.line", lang, vars),
                None => copy::lookup(DIR, "naive.none", lang)
                    .expect("`naive.none` is in the copy file")
                    .to_owned(),
            }
        } else {
            String::new()
        };
        scene_figure::text(vars, "naive_line", &naive_line);

        // The last line: what the two ways of counting disagree about. Empty
        // until the report, because printing it earlier would answer the
        // question.
        let closing = if stage == Stage::Report {
            copy::say_case(DIR, "closing", trace.verdict().key(), lang, vars)
        } else {
            String::new()
        };
        scene_figure::text(vars, "closing", &closing);
    }
}

/// The orders the changes could have happened in, as the card prints them.
///
/// The route is a string already: three or four triplets joined by arrows, which
/// is a sequence of letters rather than a number. Everything else about the line
/// — the two counts, what to call them, how many places — is the copy file's.
///
/// Returns one or two records; a codon with no change has one line and a codon
/// with one order has one, so an empty second line is simply not there.
fn path_lines(codon: &dnds::CodonPair, lang: Lang, vars: &mut Vars) -> Vec<Record> {
    // The codon chain, glued from two templates: `route.first` for the codon the
    // path starts on, `route.next` for every one after it, which is where the
    // arrow and the spaces around it live. A list that becomes one line is
    // assembled here; what it looks like is the copy's (LESSONS §181).
    let route = |path: &dnds::Path, vars: &mut Vars| {
        let mut chain = String::new();
        for (index, one) in path.codons.iter().enumerate() {
            scene_figure::text(vars, "codon", &one.rna());
            let key = if index == 0 {
                "route.first"
            } else {
                "route.next"
            };
            chain.push_str(&copy::say(DIR, key, lang, vars));
        }
        chain
    };
    let line = |path: &dnds::Path, vars: &mut Vars| {
        let chain = route(path, vars);
        scene_figure::text(vars, "route", &chain);
        scene_figure::num(vars, "path_syn", path.split.synonymous);
        scene_figure::num(vars, "path_non", path.split.nonsynonymous);
        let key = if path.valid { "path.line" } else { "path.stop" };
        copy::say(DIR, key, lang, vars)
    };
    let some = |text: String| vec![row([("line", Var::Text(text))])];

    match (codon.paths.first(), codon.paths.get(1)) {
        (None, _) => some(
            copy::lookup(DIR, "path.identical", lang)
                .expect("in the file")
                .to_owned(),
        ),
        (Some(first), None) => some(line(first, vars)),
        (Some(first), Some(second)) => {
            let mut second_text = line(second, vars);
            if codon.paths.len() > 2 {
                scene_figure::num(vars, "orders", codon.paths.len() as f64);
                second_text = copy::say(DIR, "path.tally", lang, vars);
            }
            vec![
                row([("line", Var::Text(line(first, vars)))]),
                row([("line", Var::Text(second_text))]),
            ]
        }
    }
}

/// A record: the fields the figure reads by name, all built at once.
///
/// The file says `$cells:ref`, so a field added here is a field every statement
/// can ask for, and a misspelt one is reported at the `$` rather than printing a
/// neighbour's value.
fn row<const N: usize>(pairs: [(&str, Var); N]) -> Record {
    pairs
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
}

/// A number that is true or false: the language has no boolean, so a flag is
/// the number 0 or 1 and `pick` compares it.
fn flag(holds: bool) -> Var {
    Var::Num(if holds { 1.0 } else { 0.0 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use helixplay_core::dnds::EXAMPLES;

    use crate::cli::Options;
    use crate::scene::{Driver, Phase};
    use crate::scene_reel::Still;
    use crate::scene_script;

    fn state(index: usize) -> State {
        let mut state = State::new(&Options::default());
        state.index = index;
        state.rebuild();
        state
    }

    /// One tick's numbers, without the page, the panels or the words: what
    /// `dnds` itself puts in the bag.
    fn bag(state: &State, tick: usize, lang: Lang) -> Vars {
        let mut vars = Vars::new();
        Dnds::facts(state, tick, lang, &mut vars);
        vars
    }

    /// The one entry of a run of texts — or the empty string when the run is empty.
    fn first_text(vars: &Vars, name: &str) -> String {
        match vars.get(name) {
            Some(Var::Texts(items)) => items.first().cloned().unwrap_or_default(),
            other => panic!("`{name}` is {other:?}, not a run of lines"),
        }
    }

    /// A text the bag holds, as the figure would print it.
    fn text(vars: &Vars, name: &str) -> String {
        match vars.get(name) {
            Some(Var::Text(text)) | Some(Var::Word(text)) => text.clone(),
            other => panic!("`{name}` is {other:?}, not a line"),
        }
    }

    /// A still of one tick, exactly as the viewer's default paint makes it.
    fn still(state: &State, tick: usize, lang: Lang) -> Still {
        Still::of(scene_figure::compile(DIR, &Dnds::vars(state, tick, lang)))
    }

    #[test]
    fn the_card_holds_the_codon_the_tick_is_reading() {
        let state = state(0);
        let last = EXAMPLES[0].codons();
        let vars = bag(&state, last, Lang::Zh);
        assert_eq!(first_text(&vars, "card_ref"), "CCU");
        assert_eq!(first_text(&vars, "card_var"), "CAA");
        // And on the question tick the card holds nothing rather than the last
        // codon it saw.
        let vars = bag(&state, 0, Lang::Zh);
        assert!(first_text(&vars, "card_ref").is_empty());
        assert!(first_text(&vars, "card_first").is_empty());
    }

    #[test]
    fn the_card_names_both_orders_when_a_codon_has_two_differences() {
        let state = state(0);
        let vars = bag(&state, EXAMPLES[0].codons(), Lang::Zh);
        let Some(Var::Records(paths)) = vars.get("paths") else {
            panic!("no paths in the bag");
        };
        assert_eq!(paths.len(), 2);
        let lines: Vec<&str> = paths
            .iter()
            .map(|path| match path.get("line") {
                Some(Var::Text(text)) => text.as_str(),
                _ => panic!("a path line is not a line"),
            })
            .collect();
        assert!(lines[0].contains("CCU -> CAU -> CAA"), "{}", lines[0]);
        assert!(lines[1].contains("CCU -> CCA -> CAA"), "{}", lines[1]);
        // A codon with one difference has one order and no second line.
        let vars = bag(&state, 2, Lang::Zh);
        let Some(Var::Records(paths)) = vars.get("paths") else {
            panic!("no paths in the bag");
        };
        assert_eq!(paths.len(), 1);
    }

    #[test]
    fn the_ratio_only_appears_at_the_report() {
        let state = state(0);
        let last = state.trace.timeline_len() - 1;
        for tick in 0..last {
            let vars = bag(&state, tick, Lang::Zh);
            assert_eq!(text(&vars, "omega"), "", "tick {tick}");
            assert_eq!(text(&vars, "naive_line"), "", "tick {tick}");
            assert_eq!(text(&vars, "closing"), "", "tick {tick}");
        }
        let vars = bag(&state, last, Lang::Zh);
        assert!(
            text(&vars, "omega").starts_with("dN/dS 0."),
            "{:?}",
            text(&vars, "omega")
        );
        assert!(text(&vars, "naive_line").contains("2.00"));
    }

    #[test]
    fn every_tick_has_a_line_and_a_note() {
        for index in 0..EXAMPLES.len() {
            let state = state(index);
            for tick in 0..state.trace.timeline_len() {
                for lang in [Lang::Zh, Lang::En] {
                    assert!(
                        !state.narration(tick, lang).trim().is_empty(),
                        "narration {tick} in {lang:?}"
                    );
                    let vars = Dnds::vars(&state, tick, lang);
                    let note = scene_script::part(
                        DIR,
                        Dnds::stage(&state.trace, tick).expect("a stage"),
                        "note",
                    );
                    assert!(
                        !copy::say(DIR, note, lang, &vars).trim().is_empty(),
                        "note {tick} in {lang:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_closing_line_waits_for_the_report() {
        let state = state(0);
        let last = state.trace.timeline_len() - 1;
        let closing = text(&bag(&state, last, Lang::Zh), "closing");
        assert!(closing.contains("按位点算"), "{closing}");
    }

    #[test]
    fn the_two_pairs_say_different_things_at_the_end() {
        let one = {
            let state = state(0);
            text(
                &bag(&state, state.trace.timeline_len() - 1, Lang::Zh),
                "closing",
            )
        };
        let two = {
            let state = state(1);
            text(
                &bag(&state, state.trace.timeline_len() - 1, Lang::Zh),
                "closing",
            )
        };
        assert_ne!(one, two);
        assert!(two.contains("几乎中性"), "{two}");
    }

    #[test]
    fn the_phases_follow_the_stages() {
        let state = state(0);
        let codons = EXAMPLES[0].codons();
        assert_eq!(state.phase(0), Phase::Test);
        assert_eq!(state.phase(1), Phase::Classify);
        assert_eq!(state.phase(codons), Phase::Classify);
        assert_eq!(state.phase(codons + 1), Phase::Score);
        assert_eq!(state.phase(codons + 2), Phase::Correct);
        assert_eq!(state.phase(codons + 3), Phase::Test);
    }

    #[test]
    fn the_statistics_count_the_codons_and_the_ratio() {
        let state = state(0);
        let rows = state.stats(0, Lang::Zh);
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0], "密码子 0/15");
        assert_eq!(rows[3], "dN/dS -");
        let end = state.stats(state.trace.timeline_len() - 1, Lang::Zh);
        assert_eq!(end[0], "密码子 15/15");
        assert_eq!(end[1], "同义位点 8.17");
        assert_eq!(end[2], "变化 7.00");
        assert_eq!(end[3], "dN/dS 0.34");
    }

    /// The band is on the codon being read, and on no other tick: the list has
    /// one entry while the walk runs and none before or after it.
    #[test]
    fn the_band_exists_only_while_the_walk_runs() {
        let state = state(0);
        let codons = EXAMPLES[0].codons();
        for tick in 0..state.trace.timeline_len() {
            let vars = bag(&state, tick, Lang::Zh);
            let count = match vars.get("cursor") {
                Some(Var::Records(rows)) => rows.len(),
                other => panic!("`cursor` is {other:?}"),
            };
            if (1..=codons).contains(&tick) {
                assert_eq!(count, 1, "tick {tick}");
            } else {
                assert_eq!(count, 0, "tick {tick}");
            }
        }
    }

    /// Every base and every codon gets a record, and the ordinals are the ones
    /// the band prints: the first codon and every fifth after it.
    #[test]
    fn every_base_and_every_codon_is_one_record() {
        let state = state(0);
        let vars = bag(&state, 0, Lang::Zh);
        let Some(Var::Records(cells)) = vars.get("cells") else {
            panic!("no cells");
        };
        assert_eq!(cells.len(), EXAMPLES[0].bases());
        let Some(Var::Records(codons)) = vars.get("codon_rows") else {
            panic!("no codons");
        };
        assert_eq!(codons.len(), EXAMPLES[0].codons());
        let ordinals: Vec<String> = codons
            .iter()
            .map(|codon| match codon.get("index") {
                Some(Var::Text(text)) => text.clone(),
                _ => panic!("an ordinal is not a line"),
            })
            .collect();
        assert_eq!(ordinals[0], "1");
        assert_eq!(ordinals[1], "");
        assert_eq!(ordinals[4], "5");
        assert_eq!(ordinals[9], "10");
        assert_eq!(ordinals[14], "15");
    }

    /// 抬头与列头之间要留出的空隙，逻辑像素。
    ///
    /// 尺子是准的：`账本 · 记到第 15 个` 在表里 133.8，屏上那串墨迹 134.4。
    /// 所以这条不判"不重叠"——按不重叠算，那句话到"位点"起头还剩 3 px，
    /// 量着过了，看着是一句话（`账本 · 记到第 15 个位点`）。留 14 px 是留给
    /// 眼睛的：两个词之间的空隙得比字缝宽，才读得出这是两栏。
    const CLEARANCE: f32 = 14.0;

    /// 列头所在的横坐标：比它远的居中字才是账本的（序列带上的字母也居中，
    /// 只是更靠左）。抬头自己起步在栏的左边线上，所以找它不按这个筛。
    const COLUMN_X: f32 = 400.0;

    /// 账本抬头和两个列头挤在同一行上：抬头一长就压在"位点"那两个字上。这条
    /// 量的是字形表里的宽度——与画面同一个表——不是"看着还过得去"。
    #[test]
    fn the_ledger_head_clears_the_two_column_heads() {
        use helixsvg::Anchor;
        for lang in [Lang::Zh, Lang::En] {
            let state = state(0);
            let last = state.trace.timeline_len() - 1;
            let still = still(&state, last, lang);
            // 那一行：右栏里最靠上的居中字（两个列头），与同高、靠左起头的
            // 那句抬头。图例也带中点，所以认位置而不是认字。y 朝上，所以最靠
            // 上的一行是最大的那一个。
            let line = still
                .labels
                .iter()
                .filter(|label| label.anchor == Anchor::Center && label.at.x > COLUMN_X)
                .map(|label| label.at.y)
                .max_by(f32::total_cmp)
                .expect("the column heads");
            let same_line =
                |label: &&crate::scene_reel::Label| (label.at.y - line).abs() < 2.0;
            // 这一行上靠左起头的有三句：图例、卡片抬头、账本抬头。账本的
            // 那一句在最右边（它起于栏的左边界）。
            let head = still
                .labels
                .iter()
                .filter(|label| label.anchor == Anchor::West)
                .filter(same_line)
                .max_by(|a, b| a.at.x.total_cmp(&b.at.x))
                .expect("the ledger's heading");
            let head_right =
                head.at.x + crate::textgfx::width(&head.text, head.face, head.size);
            let heads = still
                .labels
                .iter()
                .filter(|label| label.anchor == Anchor::Center)
                .filter(same_line)
                .count();
            assert_eq!(heads, 2, "{lang:?}");
            for column in still.labels.iter().filter(|label| {
                label.anchor == Anchor::Center && (label.at.y - line).abs() < 2.0
            }) {
                let half =
                    crate::textgfx::width(&column.text, column.face, column.size) * 0.5;
                let left = column.at.x - half;
                assert!(
                    head_right + CLEARANCE <= left,
                    "{lang:?}: `{}` 到 {:.1}，压住了 `{}`（{:.1} 起）",
                    head.text,
                    head_right,
                    column.text,
                    left
                );
            }
        }
    }

    /// A still of the first tick is the whole screen minus the words: the two
    /// bands, the card's heading and the ledger. Nothing is spawned by hand.
    #[test]
    fn the_picture_is_one_file() {
        let state = state(0);
        let still = still(&state, 0, Lang::Zh);
        let texts = still.labels.len();
        // Forty-five bases twice, fifteen amino acids, the ordinals, the legend,
        // the two headings and the ledger's own labels.
        assert!(texts > 100, "{texts}");
    }
}
