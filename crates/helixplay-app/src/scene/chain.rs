//! Chaining: which hits belong to the same piece of homology.
//!
//! The screen picks up where `dotplot` stops: a pile of high-scoring pairs on a
//! coordinate grid, and two ways to stitch them into a chain. Greedy takes the
//! biggest block first and appends whatever still fits behind the tail; the
//! chain pass asks every block which predecessor leaves the best total once the
//! gaps are paid. On this example the two disagree on one move, and the jump the
//! greedy pass never priced is what separates the two nets in the last frame.
//!
//! The drawing, the page's slots, the two axes, the three priced rows and every
//! word — down to the specimen's own question — are in `assets/scenes/chain/`.
//! What is left here is what only this screen knows: which blocks a tick has
//! chained, how each connector stands, and what one step came to.

use helixlang::{Var, Vars, record};
use helixplay_core::chain::{Example, GRID, Stage, Trace};

use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// This screen's copy and figure directory, `assets/scenes/chain/`.
const DIR: &str = "chain";

/// The plot has to be square and 560 px is what the blocks need, so the picture
/// wants the whole body: a two-column template would hand it a 370 px main slot
/// and the blocks would have to shrink by a third. The column is not a side
/// panel either — it belongs beside the plot, on the same centre line.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Chain, Category::Pairwise, PAGE);

/// What this screen offers and how it says it.
pub struct Chain;

/// The open specimen and its run.
pub type State = Story<Chain>;

impl Model for Chain {
    type Trace = Trace;
    type Example = Example;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Chain;
    /// The whole picture is `assets/scenes/chain/figure.hxs`, so nothing is
    /// painted here.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Chain));

    /// Every list the figure repeats over is the specimen's whole data — one
    /// record per block, one per adjacent pair of each packed chain, one per
    /// grid line and axis tick. The walk changes their flags, not their count,
    /// and the three working lines are fixed slots.
    const POOL: Pool = Pool::Same;

    runs!(|example| example.trace(), |trace| trace.timeline_len());

    /// Which pass this tick is in. The paragraphs and the priced rows are
    /// `say.<stage>` in the copy file.
    fn stage(trace: &Trace, tick: usize) -> Option<&'static str> {
        Some(match trace.stage_at(tick) {
            Stage::Ask => "ask",
            Stage::Greedy(_) => "greedy",
            Stage::Choose(_) => "choose",
            Stage::Verdict => "verdict",
        })
    }

    /// The run's numbers and lists for one tick, under the names the figure and
    /// the sentences spell.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let tick = tick.min(trace.timeline_len().saturating_sub(1));

        let greedy_blocks = trace.greedy_chain_at(tick);
        let best_blocks = trace.best_chain_at(tick);
        let band_blocks = if trace.is_final(tick) {
            trace.second_chain().blocks.clone()
        } else {
            Vec::new()
        };
        let greedy = price(trace, &greedy_blocks);
        let best = price(trace, &best_blocks);
        let band = price(trace, &band_blocks);
        let second = trace.second_chain();

        scene_figure::num(vars, "blocks", trace.blocks().len() as f64);
        scene_figure::num(vars, "grid", f64::from(GRID));
        scene_figure::num(vars, "greedy_count", greedy.count as f64);
        scene_figure::num(vars, "greedy_gross", f64::from(greedy.gross));
        scene_figure::num(vars, "greedy_cost", f64::from(greedy.cost));
        scene_figure::num(vars, "greedy_net", f64::from(greedy.net));
        scene_figure::num(vars, "best_count", best.count as f64);
        scene_figure::num(vars, "best_gross", f64::from(best.gross));
        scene_figure::num(vars, "best_cost", f64::from(best.cost));
        scene_figure::num(vars, "best_net", f64::from(best.net));
        scene_figure::num(vars, "band_count", band.count as f64);
        scene_figure::num(vars, "band_gross", f64::from(band.gross));
        scene_figure::num(vars, "band_cost", f64::from(band.cost));
        scene_figure::num(vars, "band_net", f64::from(band.net));
        // The panel's repeat-band row is the finished runner-up at every tick,
        // while the figure's row above grows with the replay: two readings, so
        // two names (`band_*` is what is on the glass, `second_*` is the price
        // the peel settled on).
        scene_figure::num(vars, "second_count", second.blocks.len() as f64);
        scene_figure::num(vars, "second_gross", f64::from(second.gross));
        scene_figure::num(vars, "second_cost", f64::from(second.cost));
        scene_figure::num(vars, "second_net", f64::from(second.net));
        scene_figure::num(
            vars,
            "apart",
            f64::from(trace.best_chain().net - trace.greedy_chain().net),
        );

        // One record per hit: its two stretches, its score, and which chain it
        // is drawn as (2 best, 1 greedy, 3 the repeat band, 0 not chained yet;
        // the order is the priority the old screen used). Which ink each state
        // takes is the figure's (`pick` in `figure.hxs`).
        let chain_of = |index: usize| -> f64 {
            if best_blocks.contains(&index) {
                2.0
            } else if greedy_blocks.contains(&index) {
                1.0
            } else if trace.is_final(tick)
                && trace.second_chain().blocks.contains(&index)
            {
                3.0
            } else {
                0.0
            }
        };
        let mut hits = Vec::with_capacity(trace.blocks().len());
        for (index, block) in trace.blocks().iter().enumerate() {
            let label = copy::say(
                DIR,
                "block.label",
                lang,
                &record([
                    ("letter", Var::Text(letter(index))),
                    ("score", Var::Num(f64::from(block.score()))),
                ]),
            );
            let active = trace.join_at(tick).is_some_and(|join| join.block == index)
                || trace.step_at(tick).is_some_and(|step| step.block == index);
            hits.push(record([
                ("label", Var::Text(label)),
                ("q0", Var::Num(f64::from(block.q0))),
                ("q1", Var::Num(f64::from(block.q1))),
                ("t0", Var::Num(f64::from(block.t0))),
                ("t1", Var::Num(f64::from(block.t1))),
                ("score", Var::Num(f64::from(block.score()))),
                ("active", scene_figure::flag(active)),
                ("chain", Var::Num(chain_of(index))),
            ]));
        }
        vars.insert("hits".to_owned(), Var::Records(hits));

        // One record per adjacent pair of each packed chain. A connector is
        // shown once both of its blocks are in the chain being drawn; the chain
        // pass can switch branches, so the pair is compared against the grown
        // chain rather than against a prefix length.
        let mut links = Vec::new();
        for (which, packed, grown) in [
            (1.0, trace.greedy_chain(), &greedy_blocks),
            (2.0, trace.best_chain(), &best_blocks),
            (3.0, trace.second_chain(), &band_blocks),
        ] {
            for pair in packed.blocks.windows(2) {
                let from = trace.block(pair[0]);
                let to = trace.block(pair[1]);
                let shown = grown.windows(2).any(|step| step == pair);
                links.push(record([
                    ("chain", Var::Num(which)),
                    ("qa", Var::Num(f64::from(from.q1))),
                    ("ta", Var::Num(f64::from(from.t1))),
                    ("qb", Var::Num(f64::from(to.q0))),
                    ("tb", Var::Num(f64::from(to.t0))),
                    ("shown", scene_figure::flag(shown)),
                ]));
            }
        }
        vars.insert("links".to_owned(), Var::Records(links));

        // The faint grid every ten bases and the numbered ticks every twenty:
        // the figure prints both on the two axes it draws.
        let mut lines = Vec::new();
        for base in (0..=GRID).step_by(10) {
            lines.push(record([("base", Var::Num(f64::from(base)))]));
        }
        vars.insert("grid_lines".to_owned(), Var::Records(lines));
        let mut ticks = Vec::new();
        for base in (0..=GRID).step_by(20) {
            ticks.push(record([("base", Var::Num(f64::from(base)))]));
        }
        vars.insert("ticks".to_owned(), Var::Records(ticks));

        match trace.stage_at(tick) {
            Stage::Ask => {
                let first = copy::say(DIR, "note.ask.blocks", lang, vars);
                scene_figure::text(vars, "note1", &first);
                scene_figure::num(vars, "note1_tone", 1.0);
                let second = copy::say(DIR, "note.ask.watch", lang, vars);
                scene_figure::text(vars, "note2", &second);
                scene_figure::num(vars, "note2_tone", 1.0);
                scene_figure::text(vars, "note3", "");
                scene_figure::num(vars, "note3_tone", 0.0);
            }
            Stage::Greedy(_) => {
                if let Some(join) = trace.join_at(tick) {
                    let block = trace.block(join.block);
                    scene_figure::text(vars, "letter", &letter(join.block));
                    scene_figure::num(vars, "score", f64::from(block.score()));
                    scene_figure::text(vars, "prev", &previous(trace, tick));
                    scene_figure::num(vars, "jump", f64::from(join.cost));
                    scene_figure::num(vars, "q0", f64::from(block.q0));
                    scene_figure::num(vars, "q1", f64::from(block.q1));
                    scene_figure::num(vars, "t0", f64::from(block.t0));
                    scene_figure::num(vars, "t1", f64::from(block.t1));

                    let key = if !join.taken {
                        "note.refused"
                    } else if join.cost > 0 {
                        "nar.after"
                    } else {
                        "note.start"
                    };
                    let detail = copy::say(DIR, key, lang, vars);
                    scene_figure::text(vars, "detail", &detail);

                    let span = copy::say(DIR, "note.span", lang, vars);
                    scene_figure::text(vars, "note1", &span);
                    scene_figure::num(vars, "note1_tone", 1.0);
                    if !join.taken {
                        let line = copy::say(DIR, "note.refused", lang, vars);
                        scene_figure::text(vars, "note2", &line);
                        scene_figure::num(vars, "note2_tone", 0.0);
                        scene_figure::text(vars, "note3", "");
                        scene_figure::num(vars, "note3_tone", 0.0);
                    } else if join.cost > 0 {
                        let line = copy::say(DIR, "note.jump", lang, vars);
                        scene_figure::text(vars, "note2", &line);
                        scene_figure::num(vars, "note2_tone", 2.0);
                        let line = copy::say(DIR, "note.net", lang, vars);
                        scene_figure::text(vars, "note3", &line);
                        scene_figure::num(vars, "note3_tone", 3.0);
                    } else {
                        let line = copy::say(DIR, "note.start", lang, vars);
                        scene_figure::text(vars, "note2", &line);
                        scene_figure::num(vars, "note2_tone", 2.0);
                        scene_figure::text(vars, "note3", "");
                        scene_figure::num(vars, "note3_tone", 0.0);
                    }
                }
            }
            Stage::Choose(_) => {
                if let Some(step) = trace.step_at(tick) {
                    scene_figure::text(vars, "letter", &letter(step.block));
                    scene_figure::num(vars, "candidates", step.candidates.len() as f64);

                    let head = if step.candidates.is_empty() {
                        copy::say(DIR, "note.no_pred", lang, vars)
                    } else {
                        copy::say(DIR, "note.candidates", lang, vars)
                    };
                    scene_figure::text(vars, "note1", &head);
                    scene_figure::num(vars, "note1_tone", 1.0);

                    let mut detail = if step.candidates.is_empty() {
                        copy::say(DIR, "cand.none", lang, vars)
                    } else {
                        copy::say(DIR, "cand.head", lang, vars)
                    };
                    for (position, candidate) in
                        step.candidates.iter().take(2).enumerate()
                    {
                        scene_figure::text(vars, "pred", &letter(candidate.pred));
                        scene_figure::num(
                            vars,
                            "cand_total",
                            f64::from(candidate.total),
                        );
                        let case = if candidate.total > 0 { "plus" } else { "minus" };
                        let line = copy::say_case(DIR, "cand", case, lang, vars);
                        let slot = if position == 0 { "note2" } else { "note3" };
                        scene_figure::text(vars, slot, &line);
                        let tone = if step.pred == Some(candidate.pred) {
                            4.0
                        } else {
                            3.0
                        };
                        let tone_slot = if position == 0 {
                            "note2_tone"
                        } else {
                            "note3_tone"
                        };
                        scene_figure::num(vars, tone_slot, tone);
                        let family = if position == 0 { "cand" } else { "cand.next" };
                        detail.push_str(&copy::say_case(DIR, family, case, lang, vars));
                    }
                    if step.candidates.is_empty() {
                        scene_figure::text(vars, "note2", "");
                        scene_figure::num(vars, "note2_tone", 0.0);
                        scene_figure::text(vars, "note3", "");
                        scene_figure::num(vars, "note3_tone", 0.0);
                    } else if step.candidates.len() == 1 {
                        scene_figure::text(vars, "note3", "");
                        scene_figure::num(vars, "note3_tone", 0.0);
                    }
                    scene_figure::text(vars, "detail", &detail);
                }
            }
            Stage::Verdict => {
                let greedy = trace.greedy_chain();
                let best = trace.best_chain();
                scene_figure::text(vars, "greedy_signed", &signed(greedy.net, lang));
                scene_figure::text(vars, "best_signed", &signed(best.net, lang));

                let line = copy::say(DIR, "note.best_line", lang, vars);
                scene_figure::text(vars, "note1", &line);
                scene_figure::num(vars, "note1_tone", 4.0);
                let line = copy::say(DIR, "note.greedy_line", lang, vars);
                scene_figure::text(vars, "note2", &line);
                scene_figure::num(vars, "note2_tone", 3.0);
                let case = if best.net - greedy.net >= 0 {
                    "plus"
                } else {
                    "minus"
                };
                let line = copy::say_case(DIR, "note.apart", case, lang, vars);
                scene_figure::text(vars, "note3", &line);
                scene_figure::num(vars, "note3_tone", 1.0);
            }
        }
    }
}

/// A chain's four numbers: how many blocks, what they score, what the gaps cost.
struct Priced {
    count: usize,
    gross: i32,
    cost: i32,
    net: i32,
}

/// Prices a list of blocks with the rule the trace uses: scores added, gaps
/// between neighbours paid.
fn price(trace: &Trace, blocks: &[usize]) -> Priced {
    let mut gross = 0;
    let mut cost = 0;
    for (index, id) in blocks.iter().enumerate() {
        gross += trace.block(*id).score();
        if index > 0 {
            let gap = trace
                .block(blocks[index - 1])
                .gap_to(trace.block(*id))
                .unwrap_or(0);
            cost += gap as i32;
        }
    }
    Priced {
        count: blocks.len(),
        gross,
        cost,
        net: gross - cost,
    }
}

/// `A` for block 0 and so on: the letters are the screen's names for the blocks.
fn letter(index: usize) -> String {
    char::from(b'A' + (index as u8 % 26)).to_string()
}

/// A score that keeps its sign, because the comparison is the point. The sign
/// and its unit are the copy file's (`sign.plus` / `sign.minus`).
fn signed(amount: i32, lang: Lang) -> String {
    let mut vars = Vars::new();
    scene_figure::num(&mut vars, "value", f64::from(amount));
    let case = if amount >= 0 { "plus" } else { "minus" };
    copy::say_case(DIR, "sign", case, lang, &vars)
}

/// Letter of the block the greedy tail sits on when the tick asks: the last
/// block it took, ignoring the ones it refused.
fn previous(trace: &Trace, tick: usize) -> String {
    let shown = trace.greedy_shown(tick).saturating_sub(1);
    trace
        .joins()
        .iter()
        .take(shown)
        .rev()
        .find(|join| join.taken)
        .map_or_else(String::new, |join| letter(join.block))
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::figure_check::{
        labels_of, number_of, rows_of, text_of, vars_at, word_of,
    };
    use crate::scene::Driver;
    use crate::scene_phase::Phase;

    /// The shell's claims: every tick lands in a stage the file has a line for,
    /// the drawing compiles, and the pool keeps its length.
    #[test]
    fn the_shell_holds() {
        crate::figure_check::audit::<Chain>();
    }

    fn state() -> State {
        State::new(&crate::cli::Options::default())
    }

    /// Four stages, the question first and the two nets last, with the two
    /// phases the old screen showed.
    #[test]
    fn the_timeline_walks_ask_greedy_choose_verdict() {
        let state = state();
        let trace = &state.trace;
        assert_eq!(Chain::timeline_len(trace), 16);
        assert_eq!(Chain::stage(trace, 0), Some("ask"));
        assert_eq!(Chain::stage(trace, 1), Some("greedy"));
        assert_eq!(Chain::stage(trace, 7), Some("greedy"));
        assert_eq!(Chain::stage(trace, 8), Some("choose"));
        assert_eq!(Chain::stage(trace, 14), Some("choose"));
        assert_eq!(Chain::stage(trace, 15), Some("verdict"));
        assert_eq!(state.phase(0), Phase::Best);
        assert_eq!(state.phase(1), Phase::Greedy);
        assert_eq!(state.phase(8), Phase::Best);
        assert_eq!(state.phase(15), Phase::Best);
    }

    /// One record per hit, with both stretches and the chain it is drawn as:
    /// the last tick puts four blocks on the diagonal, one on the greedy tail
    /// and one on the repeat band.
    #[test]
    fn the_hits_are_one_record_each_with_their_chain_number() {
        let state = state();
        let vars = vars_at(&state, 15);
        let hits = rows_of(&vars, "hits");
        assert_eq!(hits.len(), state.trace.blocks().len());
        assert_eq!(number_of(&vars, "blocks"), hits.len() as f64);
        for hit in &hits {
            assert!(number_of(hit, "q1") > number_of(hit, "q0"));
            assert_eq!(
                number_of(hit, "score"),
                number_of(hit, "q1") - number_of(hit, "q0")
            );
            assert!(!word_of(hit, "label").is_empty());
        }
        let count = |chain: f64| {
            hits.iter()
                .filter(|hit| number_of(hit, "chain") == chain)
                .count()
        };
        assert_eq!(count(2.0), 4);
        assert_eq!(count(1.0), 1);
        assert_eq!(count(3.0), 1);
        assert_eq!(count(0.0), 1);
        // Nothing is chained before the first pass: the opening frame is the
        // whole pile of hits, all in the dim state.
        let opening = vars_at(&state, 0);
        let hits = rows_of(&opening, "hits");
        assert!(hits.iter().all(|hit| number_of(hit, "chain") == 0.0));
    }

    /// Each row is priced as far as its chain has grown, and the repeat band
    /// keeps its finished price in the panel.
    #[test]
    fn the_rows_are_priced_as_far_as_they_have_grown() {
        let state = state();
        let first = vars_at(&state, 0);
        assert_eq!(number_of(&first, "greedy_count"), 0.0);
        assert_eq!(number_of(&first, "best_count"), 0.0);
        assert_eq!(number_of(&first, "band_count"), 0.0);
        assert_eq!(number_of(&first, "second_net"), 29.0);

        let one = vars_at(&state, 1);
        assert_eq!(number_of(&one, "greedy_count"), 1.0);
        assert_eq!(number_of(&one, "greedy_net"), 21.0);

        let seven = vars_at(&state, 7);
        assert_eq!(number_of(&seven, "greedy_count"), 2.0);
        assert_eq!(number_of(&seven, "greedy_net"), -5.0);
        assert_eq!(number_of(&seven, "band_count"), 0.0);

        let last = vars_at(&state, 15);
        assert_eq!(number_of(&last, "best_count"), 4.0);
        assert_eq!(number_of(&last, "best_net"), 46.0);
        assert_eq!(number_of(&last, "band_net"), 29.0);
        assert_eq!(number_of(&last, "apart"), 51.0);
    }

    /// A connector is on the glass only when both of its blocks are: greedy's
    /// one pair appears on the tick that appends the second block.
    #[test]
    fn a_connector_needs_both_of_its_blocks() {
        let state = state();
        let links = |tick: usize| rows_of(&vars_at(&state, tick), "links");
        assert_eq!(links(0).len(), 5);
        assert!(links(0).iter().all(|link| number_of(link, "shown") == 0.0));
        let shown = |tick: usize| {
            links(tick)
                .iter()
                .filter(|link| number_of(link, "shown") > 0.0)
                .count()
        };
        assert_eq!(shown(3), 0);
        assert_eq!(shown(4), 1);
        // By the last greedy step the diagonal chain has three joins of its own.
        assert_eq!(shown(14), 4);
        // The fifth is the repeat band's, and it appears on the last tick only.
        assert_eq!(shown(15), 5);
    }

    /// The greedy step names the jump it pays: block D follows E across 44
    /// bases.
    #[test]
    fn the_greedy_step_names_the_jump_it_pays() {
        let state = state();
        let vars = vars_at(&state, 4);
        assert_eq!(number_of(&vars, "jump"), 44.0);
        assert_eq!(text_of(&vars, "prev"), "E");
        assert_eq!(text_of(&vars, "letter"), "D");
        assert!(text_of(&vars, "note2").contains("44"));
        let line = state.narration(4, Lang::Zh);
        assert!(line.contains('D'), "{line}");
        assert!(line.contains("44"), "{line}");
        assert!(state.narration(4, Lang::En).contains('D'), "english");
    }

    /// The three working slots are the stage's, and a tick with nothing to add
    /// to the third leaves it empty rather than inventing a line.
    #[test]
    fn the_working_slots_follow_the_stage() {
        let state = state();
        let opening = vars_at(&state, 0);
        assert!(!text_of(&opening, "note1").trim().is_empty());
        assert!(!text_of(&opening, "note2").trim().is_empty());
        assert_eq!(number_of(&opening, "note3_tone"), 0.0);
        let verdict = vars_at(&state, 15);
        assert_eq!(number_of(&verdict, "note1_tone"), 4.0);
        assert_eq!(number_of(&verdict, "note2_tone"), 3.0);
        assert!(!text_of(&verdict, "note3").trim().is_empty());
    }

    /// Four statistics rows on every tick, and the last one prices both chains
    /// plus the finished repeat band.
    #[test]
    fn the_panel_keeps_four_rows() {
        let state = state();
        for tick in 0..Chain::timeline_len(&state.trace) {
            let rows = state.stats(tick, Lang::Zh);
            assert_eq!(rows.len(), 4, "tick {tick}: {rows:?}");
            assert!(rows.iter().all(|row| !row.trim().is_empty()), "{tick}");
            assert!(!state.narration(tick, Lang::Zh).is_empty(), "{tick}");
            assert!(!state.narration(tick, Lang::En).is_empty(), "{tick}");
        }
        let last = state.stats(15, Lang::Zh);
        assert!(last[1].contains("-5"), "{last:?}");
        assert!(last[2].contains("46"), "{last:?}");
        assert!(last[3].contains("29"), "{last:?}");
    }

    /// The picture is a fresh still every tick: the heading and the priced rows
    /// move with the pass.
    #[test]
    fn the_picture_moves_with_the_tick() {
        let state = state();
        let opening = labels_of(&Chain::still(&state, 0, Lang::Zh));
        let last = labels_of(&Chain::still(&state, 15, Lang::Zh));
        assert_ne!(opening, last);
        assert_eq!(
            opening.len(),
            last.len(),
            "the pool is the same list on every tick"
        );
    }

    /// The one specimen answers to its own id, and its caption is the copy
    /// file's line rather than a second spelling in Rust.
    #[test]
    fn the_specimen_answers_to_its_id() {
        let mut state = state();
        assert_eq!(state.example().id, "chain-repeat");
        assert_eq!(
            state.example_name(Lang::Zh),
            crate::copy::case(DIR, "example", "chain-repeat", Lang::Zh)
        );
        assert!(state.select_example("chain-repeat"));
        assert!(!state.select_example("nope"));
    }
}
