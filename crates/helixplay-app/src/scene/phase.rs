//! Haplotype phasing: which copy of the chromosome each allele belongs to.
//!
//! Every site here shows two alleles, and nothing on screen says which allele
//! came from which parent. Reads are the only evidence: a read across two sites
//! says whether they carry the same allele, and a chain of such statements ties
//! a run of sites into one phase block. Two blocks with no read across the gap
//! between them have no knowable order - that is the whole reason short reads
//! leave a genome in pieces.
//!
//! The screen therefore draws what the reads say, not what the truth is: the
//! two haplotype rows fill in left to right as blocks resolve, a conflicting
//! read turns red and stays out, and the block strips underneath show how far
//! each run of sites reaches.
//!
//! The picture and the words are `assets/scenes/phase/`: the site axis, the
//! block list, every cell and every read line are placed by `figure.hxs`'s own
//! `let`s, and the sentences are `copy.zh.txt` / `copy.en.txt`. What is left
//! here is one tick's arithmetic: the cells that have resolved, the bands the
//! blocks cover, the inks a read has earned, and the records the figure draws.

use helixlang::{Var, Vars, record};
use helixplay_core::phase::{self, PhaseTrace};

use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// This screen's copy and figure directory, `assets/scenes/phase/`.
const DIR: &str = "phase";

/// The site axis on the left, the block list it produces on the right. One
/// picture across the canvas, and no footer of its own.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Phase, Category::Variation, PAGE);

/// Marks the drawing on this screen.
pub struct Phase;

/// The open specimen and its run.
pub type State = Story<Phase>;

impl Model for Phase {
    type Trace = PhaseTrace;
    type Example = &'static phase::Example;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Phase;
    /// The whole screen is `assets/scenes/phase/figure.hxs`, so nothing is
    /// painted here.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Phase));
    /// Every still carries the same runs: two row labels, both alleles of every
    /// site, the site names and positions, one line per read and one letter per
    /// site it saw, and one row per possible block. What changes is the text
    /// and the ink, not how many runs there are.
    const POOL: Pool = Pool::Same;

    runs!(|example| phase::trace(example), |trace| trace
        .timeline_len());

    /// Which case `tick` fell into, as the script's own `say.<stage>` key.
    ///
    /// The opening asks, each read either starts a block, joins two, extends
    /// one, agrees, or disagrees, and the ending reports the blocks and whether
    /// a read stayed out. Naming the case leaves the wording to the copy file.
    fn stage(trace: &PhaseTrace, tick: usize) -> Option<&'static str> {
        let step = trace.step(tick);
        let last = trace.timeline_len() - 1;
        if tick == 0 {
            return Some("ask");
        }
        if tick == last {
            let clean = step.conflicts == 0;
            return Some(match (step.blocks == 1, clean) {
                (true, true) => "report.one.clean",
                (true, false) => "report.one.conflict",
                (false, true) => "report.many.clean",
                (false, false) => "report.many.conflict",
            });
        }
        let read = step.read.expect("a middle tick has a read");
        let before = trace.step(tick - 1);
        let entry = &trace.example.reads[read];
        let grew = (entry.from..=entry.to).any(|site| before.block[site].is_none());
        Some(if step.conflict {
            "conflict"
        } else if step.blocks > before.blocks {
            "new"
        } else if step.blocks < before.blocks {
            "join"
        } else if grew {
            "grow"
        } else {
            "same"
        })
    }

    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        fill(story, tick, lang, vars);
    }
}

/// The copy a read came from, once its block has an orientation.
fn copy_of(
    trace: &PhaseTrace,
    example: &phase::Example,
    read: usize,
    tick: usize,
) -> Option<u8> {
    let entry = &example.reads[read];
    let allele = trace.step(tick).alleles[entry.from]?;
    Some(allele ^ entry.bits[0])
}

/// The alleles a read saw, e.g. `GAA`.
fn seen_text(example: &phase::Example, read: usize) -> String {
    let entry = &example.reads[read];
    entry
        .bits
        .iter()
        .enumerate()
        .map(|(offset, bit)| example.base(entry.from + offset, *bit))
        .collect()
}

/// Every value this screen spells, in one bag.
///
/// The sentences and the figure read the same bag: a `{blocks:0}` in the
/// closing line and the block list beside the picture are one number. What
/// leaves here is the run's data - one record per allele cell, site column,
/// block band, read line, read base and block row - and no coordinate: where
/// anything sits is the figure's.
fn fill(story: &Story<Phase>, tick: usize, lang: Lang, vars: &mut Vars) {
    let trace = &story.trace;
    let example = trace.example;
    let step = trace.step(tick);
    let sites = example.sites.len();
    let reads = example.reads.len();
    let taken = tick.min(reads);

    for (name, value) in [
        ("sites", sites as f64),
        ("reads", reads as f64),
        ("taken", taken as f64),
        ("blocks", step.blocks as f64),
        ("conflicts", step.conflicts as f64),
    ] {
        scene_figure::num(vars, name, value);
    }

    // One record per allele cell and one per site column. A cell that has not
    // resolved prints `?`; a resolved one prints the base of its copy.
    let mut cells = Vec::with_capacity(sites * 2);
    let mut columns = Vec::with_capacity(sites);
    for site in 0..sites {
        columns.push(record([
            ("index", Var::Num(site as f64)),
            ("name", Var::Text(format!("v{site}"))),
            ("pos", Var::Num(f64::from(example.sites[site].pos))),
        ]));
        for copy in 0..2u8 {
            let allele = step.alleles[site];
            let letter = match allele {
                Some(bit) if bit == copy => example.sites[site].first,
                Some(_) => example.sites[site].second,
                None => '?',
            };
            cells.push(record([
                ("site", Var::Num(site as f64)),
                ("copy", Var::Num(f64::from(copy))),
                ("known", scene_figure::flag(allele.is_some())),
                ("letter", Var::Text(letter.to_string())),
            ]));
        }
    }
    vars.insert("cell".to_owned(), Var::Records(cells));
    vars.insert("site".to_owned(), Var::Records(columns));

    // One band per block on the board, and the spans list the closing line
    // quotes. The list's punctuation lives in the copy file (`span.first` /
    // `span.next`), not in a `join` here.
    let mut bands = Vec::with_capacity(step.blocks);
    for block in 0..step.blocks {
        if let Some((from, to)) = step.range(block) {
            bands.push(record([
                ("index", Var::Num(block as f64)),
                ("from", Var::Num(from as f64)),
                ("to", Var::Num(to as f64)),
            ]));
        }
    }
    let mut span_vars = Vars::new();
    let spans = copy::chain(
        DIR,
        "span",
        lang,
        step.blocks,
        |block, bag| {
            if let Some((from, to)) = step.range(block) {
                bag.insert("from".to_owned(), Var::Num(from as f64));
                bag.insert("to".to_owned(), Var::Num(to as f64));
            }
        },
        &mut span_vars,
    );
    scene_figure::text(vars, "spans", &spans);
    vars.insert("band".to_owned(), Var::Records(bands));

    // One wire, one label, one square and one letter per site each read saw.
    // A read that has not been taken in yet is faint; a conflicting one is
    // warm-red and stays out; a clean one is the ink of the copy it agrees
    // with, or neutral while that copy is unknown.
    let mut wires = Vec::with_capacity(reads);
    let mut readrows = Vec::with_capacity(reads);
    let mut dots = Vec::new();
    let mut bases = Vec::new();
    for (read, entry) in example.reads.iter().enumerate() {
        let is_taken = tick > read;
        let conflict = trace.step(read + 1).conflict;
        let copy = if is_taken {
            copy_of(trace, example, read, tick)
        } else {
            None
        };
        let copy_flag = copy.map_or(2.0, f64::from);
        wires.push(record([
            ("read", Var::Num(read as f64)),
            ("from", Var::Num(entry.from as f64)),
            ("to", Var::Num(entry.to as f64)),
            ("taken", scene_figure::flag(is_taken)),
            ("conflict", scene_figure::flag(conflict)),
            ("copy", Var::Num(copy_flag)),
        ]));
        readrows.push(record([
            ("index", Var::Num(read as f64)),
            ("id", Var::Text(entry.id.to_owned())),
        ]));
        for site in entry.from..=entry.to {
            let bit = entry.bits[site - entry.from];
            bases.push(record([
                ("read", Var::Num(read as f64)),
                ("site", Var::Num(site as f64)),
                ("text", Var::Text(example.base(site, bit).to_string())),
                ("taken", scene_figure::flag(is_taken)),
            ]));
            dots.push(record([
                ("read", Var::Num(read as f64)),
                ("site", Var::Num(site as f64)),
                ("taken", scene_figure::flag(is_taken)),
                ("conflict", scene_figure::flag(conflict)),
                ("copy", Var::Num(copy_flag)),
            ]));
        }
    }
    vars.insert("wire".to_owned(), Var::Records(wires));
    vars.insert("readrow".to_owned(), Var::Records(readrows));
    vars.insert("dot".to_owned(), Var::Records(dots));
    vars.insert("base".to_owned(), Var::Records(bases));

    // One row per possible block, so the list's height never changes. A row a
    // block does not fill is blank (zero wide); the first row says "nothing
    // joined" on the opening frame.
    let mut rows = Vec::with_capacity(sites);
    for block in 0..sites {
        let has = block < step.blocks;
        let text = if has {
            let (from, to) = step.range(block).expect("a block has a range");
            let mut row_vars = Vars::new();
            row_vars.insert("block".to_owned(), Var::Num((block + 1) as f64));
            row_vars.insert("from".to_owned(), Var::Num(from as f64));
            row_vars.insert("to".to_owned(), Var::Num(to as f64));
            row_vars.insert("count".to_owned(), Var::Num(step.width(block) as f64));
            copy::say(DIR, "block.line", lang, &row_vars)
        } else if block == 0 && step.blocks == 0 {
            copy::lookup(DIR, "nothing_yet", lang)
                .unwrap_or_default()
                .to_owned()
        } else {
            String::new()
        };
        rows.push(record([
            ("index", Var::Num(block as f64)),
            ("text", Var::Text(text)),
            ("has", scene_figure::flag(has)),
        ]));
    }
    vars.insert("blockrow".to_owned(), Var::Records(rows));

    // The read the narration is about, and the span and bases it saw. A tick
    // that takes no read in leaves all three blank.
    let (read_id, span, seen) = match step.read {
        Some(read) => {
            let entry = &example.reads[read];
            (
                entry.id.to_owned(),
                format!("v{}–v{}", entry.from, entry.to),
                seen_text(example, read),
            )
        }
        None => (String::new(), String::new(), String::new()),
    };
    scene_figure::text(vars, "read_id", &read_id);
    scene_figure::text(vars, "span", &span);
    scene_figure::text(vars, "seen", &seen);
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::figure_check::{labels_of, number_of, rows_of, vars_at};
    use crate::scene::Driver;

    /// The shell's claims: every tick lands in a stage the file has a line
    /// for, and the drawing compiles.
    #[test]
    fn the_shell_holds() {
        crate::figure_check::audit::<Phase>();
    }

    /// The opening frame counts the sites, takes no read in, and leaves every
    /// allele unknown. The block list still has one row per possible block.
    #[test]
    fn the_screen_opens_with_sites_and_no_reads() {
        let state = State::at(0);
        let vars = vars_at(&state, 0);
        assert_eq!(number_of(&vars, "sites"), 7.0);
        assert_eq!(number_of(&vars, "reads"), 7.0);
        assert_eq!(number_of(&vars, "taken"), 0.0);
        assert_eq!(number_of(&vars, "blocks"), 0.0);
        assert_eq!(number_of(&vars, "conflicts"), 0.0);
        assert!(rows_of(&vars, "band").is_empty());
        let cells = rows_of(&vars, "cell");
        assert_eq!(cells.len(), 14);
        assert!(cells.iter().all(|cell| number_of(cell, "known") == 0.0));
        let rows = rows_of(&vars, "blockrow");
        assert_eq!(rows.len(), 7, "one row per possible block");
        assert_eq!(number_of(&rows[0], "has"), 0.0);
    }

    /// The first read resolves the two sites it crosses, one band appears, and
    /// the panel counts the read.
    #[test]
    fn the_first_read_starts_a_block() {
        let state = State::at(0);
        let vars = vars_at(&state, 1);
        assert_eq!(number_of(&vars, "taken"), 1.0);
        assert_eq!(number_of(&vars, "blocks"), 1.0);
        assert_eq!(rows_of(&vars, "band").len(), 1);
        let cells = rows_of(&vars, "cell");
        assert_eq!(number_of(&cells[0], "known"), 1.0);
        assert_eq!(number_of(&cells[1], "known"), 1.0);
        assert_eq!(number_of(&cells[4], "known"), 0.0);
        assert_eq!(number_of(&rows_of(&vars, "blockrow")[0], "has"), 1.0);
    }

    /// The bands are exactly the blocks on the board, every tick.
    #[test]
    fn the_bands_follow_the_blocks() {
        let state = State::at(0);
        for tick in 0..state.timeline_len() {
            let vars = vars_at(&state, tick);
            assert_eq!(
                rows_of(&vars, "band").len(),
                state.trace.step(tick).blocks,
                "tick {tick}"
            );
        }
    }

    /// The stages are the cases the reads fell into, not a counter.
    #[test]
    fn the_stages_follow_the_reads() {
        let state = State::at(0);
        assert_eq!(Phase::stage(&state.trace, 0), Some("ask"));
        assert_eq!(Phase::stage(&state.trace, 1), Some("new"));
        assert_eq!(Phase::stage(&state.trace, 6), Some("same"));
        assert_eq!(Phase::stage(&state.trace, 7), Some("conflict"));
        let last = state.timeline_len() - 1;
        assert_eq!(
            Phase::stage(&state.trace, last),
            Some("report.many.conflict")
        );
        let long = State::at(1);
        let last = long.timeline_len() - 1;
        assert_eq!(Phase::stage(&long.trace, last), Some("report.one.clean"));
    }

    /// Every tick is the same phase: this screen is one long linking act.
    #[test]
    fn the_phases_are_all_link() {
        let state = State::at(0);
        for tick in 0..state.timeline_len() {
            assert_eq!(state.phase(tick), crate::scene::Phase::Link);
        }
    }

    /// The panel keeps its four rows and the closing count is the run's.
    #[test]
    fn the_panel_counts_the_run() {
        for index in 0..2 {
            let state = State::at(index);
            for tick in 0..state.timeline_len() {
                assert_eq!(state.stats(tick, Lang::Zh).len(), 4, "example {index}");
            }
        }
        let state = State::at(0);
        let last = state.timeline_len() - 1;
        let vars = vars_at(&state, last);
        assert_eq!(number_of(&vars, "blocks"), 2.0);
        assert_eq!(number_of(&vars, "conflicts"), 1.0);
    }

    /// The picture is the tick's, not the one before it: the opening frame and
    /// the first read say different words, and two specimens differ too.
    #[test]
    fn the_picture_changes_with_the_tick_and_the_specimen() {
        let state = State::at(1);
        let opening = labels_of(&Phase::still(&state, 0, Lang::Zh));
        let first = labels_of(&Phase::still(&state, 1, Lang::Zh));
        assert_ne!(opening, first);
        let other = labels_of(&Phase::still(&State::at(0), 1, Lang::Zh));
        assert_ne!(first, other);
    }
}
