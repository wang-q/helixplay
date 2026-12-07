//! Coin change: the fewest coins for every amount up to a target.
//!
//! This scene owns one thing: the numbers a tick produced. The recurrence is
//! `helixplay_core::change`; the drawing is `assets/scenes/change/figure.hxs`
//! and every sentence is the same directory's `copy.*.txt`, so what is left
//! here is the arithmetic and the one judgement no file can make — which stage
//! a tick belongs to.

use bevy::prelude::*;
use helixplay_core::change::{CoinExample, CoinTrace};
use helixsvg::{Record, Var, Vars, record};

use crate::copy;
use crate::ink;
use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Story};

/// The amount line and the tray fill the width; the caption rides above them.
const PAGE: Template = Template::Figure;

/// This screen's copy directory, `assets/scenes/change/`.
const DIR: &str = "change";

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(
    DIR,
    Scene::Change,
    Category::Basics,
    PAGE,
    &["change", "coins", "coin-change"],
);

/// Colour of an amount the fill has not reached.
///
/// A figure names its inks, and this one is not in the palette: it is the empty
/// box, not a theme colour. It travels as `#rrggbbaa` and comes back quantised,
/// like every colour a screen computes (`LESSONS.md` §139).
const UNFILLED: Color = Color::srgb(0.045, 0.055, 0.072);

/// What this screen offers and how it says it.
///
/// The walk — which example is open, its run, the rebuild after a switch —
/// belongs to [`Story`]. This type holds only what `change` is: the coin sets,
/// this tick's numbers, and the stage that names which line the file says.
pub struct Change;

/// The open specimen and its run.
pub type State = Story<Change>;

impl Model for Change {
    type Trace = CoinTrace;
    type Example = CoinExample;
    type Plan = Frame;

    const SCENE: Scene = Scene::Change;
    const TEMPLATE: Template = PAGE;
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Change));
    const ASSETS: Option<&'static str> = Some(DIR);

    fn trace(example: &'static Self::Example) -> CoinTrace {
        example.trace()
    }

    /// The page is the plan: the file places every box against its slots.
    fn plan(frame: &Frame, _example: &Self::Example, _trace: &CoinTrace) -> Frame {
        *frame
    }

    fn timeline_len(trace: &CoinTrace) -> usize {
        trace.timeline_len()
    }

    /// Which sentence this tick says: the question before any box is filled, a
    /// box being solved (or one that has no candidate at all), then the
    /// traceback — a step, or the closing sentence once it lands on zero.
    fn stage(trace: &CoinTrace, tick: usize) -> Option<&'static str> {
        let fill = trace.fill_steps();
        Some(if tick == 0 {
            "fill.open"
        } else if tick < fill {
            match trace.steps.get(tick - 1) {
                Some(step) if step.candidates.is_empty() => "fill.none",
                _ => "fill.step",
            }
        } else if tick + 1 >= trace.timeline_len() {
            "trace.done"
        } else {
            "trace.step"
        })
    }

    /// Every number this tick has: the cells of the amount line, the coins the
    /// traceback has handed back, the two rungs of ladder it draws, and the
    /// readings the panel and the spoken line quote.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let fill = trace.fill_steps();
        let target = trace.target;
        let current = tick.min(target as usize) as u32;
        let span = trace.best_of(target).unwrap_or(1).max(1);
        let revealed = trace.revealed_count(tick);
        let remaining = trace.remaining(tick);
        // The marker for "this amount cannot be formed": a word, because the
        // language prints numbers and the absence of one is a sentence's
        // (§195) — and the word is the copy's, not a dash this file happens to
        // spell the same way in both languages.
        let none = copy::sentence(DIR, "none", lang).to_owned();

        scene_figure::num(vars, "cells_n", target as f64 + 1.0);
        scene_figure::num(vars, "span", span);
        scene_figure::num(vars, "path_n", trace.path.len() as f64);
        scene_figure::num(vars, "fill_n", fill as f64);
        scene_figure::num(vars, "tick", tick as f64);
        vars.insert("empty".to_owned(), Var::Word(ink::hex(UNFILLED)));

        // One record per amount: whether it is decided yet, how warm its box is,
        // the count its colour leans on, the number it prints, and the coin in
        // its corner — in the fill's ink for "+c", in the traceback's for "c".
        let cells: Vec<Record> = (0..=target)
            .map(|amount| {
                let known = amount <= current;
                let heavy = tick >= fill && amount == remaining && revealed > 0;
                let wash = if tick < fill && amount == current {
                    0.55
                } else if heavy {
                    0.35
                } else {
                    0.0
                };
                let fewest = trace.best_of(amount);
                let coin = trace.choice.get(amount as usize).copied().unwrap_or(0);
                let corner = known && coin > 0;
                record([
                    ("amount", Var::Num(f64::from(amount))),
                    ("known", flag(known)),
                    ("heavy", flag(heavy)),
                    ("wash", Var::Num(wash)),
                    // A count the axis cannot use still has to be a number: the
                    // widest one leaves the colour at the neutral end.
                    ("fewest", Var::Num(f64::from(fewest.unwrap_or(span)))),
                    (
                        "value",
                        match (known, fewest) {
                            (true, Some(count)) => Var::Num(f64::from(count)),
                            (true, None) => Var::Text(none.clone()),
                            (false, _) => Var::Text(String::new()),
                        },
                    ),
                    (
                        "plus",
                        if corner && tick < fill {
                            Var::Num(f64::from(coin))
                        } else {
                            Var::Text(String::new())
                        },
                    ),
                    (
                        "badge",
                        if corner && tick >= fill {
                            Var::Num(f64::from(coin))
                        } else {
                            Var::Text(String::new())
                        },
                    ),
                ])
            })
            .collect();
        vars.insert("cells".to_owned(), Var::Records(cells));

        // The tray holds what the traceback has handed back so far; the last one
        // is the coin it just took.
        let tray: Vec<Record> = trace
            .path
            .iter()
            .take(revealed)
            .enumerate()
            .map(|(index, &coin)| {
                record([
                    ("coin", Var::Num(f64::from(coin))),
                    ("warm", flag(index + 1 == revealed)),
                ])
            })
            .collect();
        vars.insert("tray".to_owned(), Var::Records(tray));

        // Two runs of ladder: the rung with an arrowhead (the candidate that won
        // while filling, every step of the traceback) and the faint ones that
        // lost. `stem` is the shaft's opacity, which is the only difference
        // between the arrow a fill draws and the one a traceback draws.
        let mut arrows: Vec<Record> = Vec::new();
        let mut plains: Vec<Record> = Vec::new();
        if tick < fill {
            if tick > 0
                && let Some(step) = trace.steps.get(tick - 1)
                && step.amount > 0
            {
                for (rung, &(coin, _)) in step.candidates.iter().enumerate() {
                    let row = record([
                        ("from", Var::Num(f64::from(step.amount))),
                        ("to", Var::Num(f64::from(step.amount - coin))),
                        ("rung", Var::Num(rung as f64)),
                    ]);
                    if coin == step.coin {
                        let mut row = row;
                        row.insert("warm".to_owned(), flag(false));
                        row.insert("stem".to_owned(), Var::Num(0.55));
                        arrows.push(row);
                    } else {
                        plains.push(row);
                    }
                }
            }
        } else {
            let mut left = target;
            for (rung, &coin) in trace.path[..revealed].iter().enumerate() {
                arrows.push(record([
                    ("from", Var::Num(f64::from(left))),
                    ("to", Var::Num(f64::from(left.saturating_sub(coin)))),
                    ("rung", Var::Num(rung as f64)),
                    ("warm", flag(rung + 1 == revealed)),
                    ("stem", Var::Num(0.45)),
                ]));
                left = left.saturating_sub(coin);
            }
        }
        vars.insert("arrows".to_owned(), Var::Records(arrows));
        vars.insert("plains".to_owned(), Var::Records(plains));

        // The readings the panel prints and the sentence quotes. `best` is the
        // count of the amount under the cursor while filling and of the target
        // once the traceback starts — the number the row is about either way.
        let counted = if tick < fill {
            trace.best_of(current)
        } else {
            trace.best_of(target)
        };
        vars.insert("best".to_owned(), counted_or(&none, counted));
        vars.insert("greedy".to_owned(), counted_or(&none, trace.greedy_count()));
        scene_figure::num(vars, "amount", f64::from(current));
        scene_figure::num(vars, "remaining", f64::from(remaining));
        scene_figure::num(vars, "filled", (current as usize + 1).min(fill) as f64);
        // The denominations as one line, glued from the file's two templates:
        // whether the list is separated by ` / ` or by nothing is the copy's.
        let coins = copy::chain_of(
            DIR,
            "coins",
            "coin",
            lang,
            trace
                .denominations
                .iter()
                .map(|coin| Var::Num(f64::from(*coin))),
            vars,
        );
        scene_figure::text(vars, "coins", &coins);

        // The candidates of the amount under the cursor, as one clause:
        // `3: 1+1 · 5: 1+1`. Two numbers per item, so the bag is filled here;
        // what the clause looks like is the copy's (`options.first` /
        // `options.next`), and `rest` is the count the remainder was solved
        // with — the `1+` is spelled there.
        let clause = match trace.steps.get(tick.wrapping_sub(1)) {
            Some(step) if tick > 0 && tick < fill => copy::chain(
                DIR,
                "options",
                lang,
                step.candidates.len(),
                |index, vars| {
                    let (coin, count) = step.candidates[index];
                    scene_figure::num(vars, "coin", f64::from(coin));
                    scene_figure::num(vars, "rest", f64::from(count - 1));
                },
                vars,
            ),
            _ => String::new(),
        };
        scene_figure::text(vars, "options", &clause);

        // The two coins a tick can name: the one the amount under the cursor
        // was solved with, and the one the traceback has just taken. Two names,
        // because they are two numbers (§159).
        let chosen = trace
            .steps
            .get(tick.wrapping_sub(1))
            .filter(|_| tick > 0 && tick < fill)
            .map_or(0, |step| step.coin);
        scene_figure::num(vars, "chosen", f64::from(chosen));

        // The traceback's newest step: the amount it pays from, the coin it
        // takes and what is still owed afterwards.
        let (taken, total) =
            match revealed.checked_sub(1).and_then(|i| trace.path.get(i)) {
                Some(&coin) => (coin, remaining + coin),
                None => (0, target),
            };
        scene_figure::num(vars, "taken", f64::from(taken));
        scene_figure::num(vars, "total", f64::from(total));
        scene_figure::num(vars, "left", f64::from(remaining));
    }
}

/// A count, or the marker the copy file gives for "there is none".
fn counted_or(none: &str, count: Option<u32>) -> Var {
    match count {
        Some(count) => Var::Num(f64::from(count)),
        None => Var::Text(none.to_owned()),
    }
}

/// A true/false flag, as the number the language compares against zero.
fn flag(value: bool) -> Var {
    Var::Num(if value { 1.0 } else { 0.0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    use helixsvg::{Figure, Item};

    use crate::cli::Options;
    use crate::figure_check::{number_of, text_of};
    use crate::scene::{Demo, Driver};
    use crate::scene_reel::Still;

    /// The shell's claims: every tick lands in a stage the file has a line
    /// for, and the drawing compiles.
    #[test]
    fn the_shell_holds() {
        crate::figure_check::audit::<Change>();
    }

    fn demo(example: Option<&str>) -> Demo {
        Demo::new(&Options {
            scene: Some("change".to_owned()),
            example: example.map(str::to_owned),
            ..Default::default()
        })
    }

    /// The picture of one tick, compiled from the file the way the viewer does.
    fn figure(story: &State, tick: usize, lang: Lang) -> Figure {
        scene_figure::compile(DIR, &Change::vars(story, tick, lang))
    }

    fn still(story: &State, tick: usize, lang: Lang) -> Still {
        Still::of(figure(story, tick, lang))
    }

    fn count_of<F: Fn(&Item) -> bool>(figure: &Figure, what: F) -> usize {
        figure.items.iter().filter(|item| what(item)).count()
    }

    /// Five rows, and the two counts the screen exists to compare: the optimum
    /// is fewer coins than the greedy take.
    #[test]
    fn the_panel_compares_the_optimum_with_greedy() {
        let demo = demo(Some("change-greedy"));
        let last = demo.timeline_len() - 1;
        let lines = demo.stats(last, Lang::Zh);
        assert_eq!(lines.len(), 5);
        let state = demo.driver::<State>().expect("change is open");
        let vars = Change::vars(state, last, Lang::Zh);
        assert_eq!(number_of(&vars, "best"), 2.0);
        assert_eq!(number_of(&vars, "greedy"), 3.0);
        assert!(
            number_of(&vars, "best") < number_of(&vars, "greedy"),
            "the optimum is the one with fewer coins"
        );
        // The panel names the denominations the run was given, not a list of
        // its own.
        let coins = text_of(&vars, "coins");
        for coin in state.trace.denominations.iter() {
            assert!(coins.contains(&coin.to_string()), "{coins}");
        }
    }

    /// The line is about the amount under the cursor: it lists a candidate per
    /// denomination and names the coin that solved it. Amount 5 with 1/3/5 wins
    /// outright with the single coin; amount 7 ties at three, and the first
    /// denomination takes the tie.
    #[test]
    fn the_line_lists_every_candidate_and_the_chosen_coin() {
        let demo = demo(None);
        let opening = copy::lookup(DIR, "question", Lang::Zh).expect("the question");
        assert_eq!(demo.narration(0, Lang::Zh), opening);
        let state = demo.driver::<State>().expect("change is open");
        let five = Change::vars(state, 5, Lang::Zh);
        assert_eq!(number_of(&five, "amount"), 5.0);
        assert_eq!(number_of(&five, "best"), 1.0);
        assert_eq!(number_of(&five, "chosen"), 5.0);
        // Every denomination is a candidate, so the clause names as many as the
        // run has.
        let clause = text_of(&five, "options");
        assert!(!clause.is_empty(), "the candidates are listed");
        let seven = Change::vars(state, 7, Lang::Zh);
        assert_eq!(number_of(&seven, "best"), 3.0);
        assert_eq!(number_of(&seven, "chosen"), 1.0);
        // The two ticks say different things because their counts differ.
        assert_ne!(clause, text_of(&seven, "options"));
        // The narration is the one sentence, and the last tick is the closing.
        assert!(demo.narration(5, Lang::Zh).contains(&clause), "{clause}");
        let done = copy::lookup(DIR, "done", Lang::Zh).expect("the closing line");
        assert_eq!(demo.narration(demo.timeline_len() - 1, Lang::Zh), done);
    }

    /// Every tick is drawn whole: no still may borrow a box from the one before
    /// it, because the player only ever shows one.
    #[test]
    fn every_still_draws_the_whole_row_of_boxes() {
        let story = State::at(0);
        let boxes = story.trace.target as usize + 1;
        for tick in 0..story.timeline_len() {
            let figure = figure(&story, tick, Lang::Zh);
            assert_eq!(
                count_of(&figure, |item| matches!(item, Item::Rect { .. })),
                boxes,
                "tick {tick}"
            );
            // Three marks per box and the legend above the row.
            assert!(
                still(&story, tick, Lang::Zh).labels.len() > boxes * 3,
                "tick {tick}"
            );
        }
    }

    /// The tray is the traceback's, so it starts empty and ends with one coin
    /// per path step — and the rings and the numbers agree on the count.
    #[test]
    fn the_tray_fills_as_the_traceback_walks() {
        let story = State::at(0);
        assert_eq!(
            count_of(&figure(&story, 0, Lang::Zh), |item| matches!(
                item,
                Item::Circle { .. }
            )),
            0
        );
        let last = story.timeline_len() - 1;
        let drawn = figure(&story, last, Lang::Zh);
        assert_eq!(
            count_of(&drawn, |item| matches!(item, Item::Circle { .. })),
            story.trace.path.len()
        );
        // Each ring's value is written inside it, so the tray has that many
        // numbers on the last tick.
        let written = still(&story, last, Lang::Zh)
            .labels
            .iter()
            .filter(|label| label.text.chars().all(|c| c.is_ascii_digit()))
            .count();
        assert!(written >= story.trace.path.len());
    }

    /// Two ticks in a row are two pictures: a still that ignored its tick would
    /// draw the same one all the way through.
    #[test]
    fn the_picture_moves_with_the_tick() {
        let story = State::at(0);
        let last = story.timeline_len() - 1;
        let words = |tick: usize| -> Vec<String> {
            still(&story, tick, Lang::Zh)
                .labels
                .iter()
                .map(|label| label.text.clone())
                .collect()
        };
        assert_ne!(words(1), words(2));
        assert_ne!(words(0), words(last));
    }

    #[test]
    fn the_amount_line_stays_on_one_row() {
        let story = State::at(0);
        let drawn = figure(&story, 0, Lang::Zh);
        let boxes = story.trace.target as f64 + 1.0;
        assert_eq!(drawn.number("per_row"), Some(boxes), "eleven boxes fit");
        let right = drawn
            .items
            .iter()
            .filter_map(|item| match item {
                Item::Rect { max, .. } => Some(max.x),
                _ => None,
            })
            .fold(f32::MIN, f32::max);
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        assert!(right <= frame.main.max.x, "{right} past {:?}", frame.main);
    }

    /// A narrow window wraps the line rather than running off it: how many boxes
    /// fit on a row is the file's own arithmetic, so this pins that it happens.
    #[test]
    fn a_narrow_window_wraps_the_line() {
        let story = State::at(0);
        let frame = Frame::of(Vec2::new(620.0, 900.0), PAGE);
        let mut vars = Change::vars(&story, 0, Lang::Zh);
        scene_figure::page(&frame, &mut vars);
        let drawn = scene_figure::compile(DIR, &vars);
        let cells = story.trace.target as f64 + 1.0;
        let per_row = drawn.number("per_row").expect("the row's length");
        let rows = drawn.number("rows").expect("how many rows");
        assert!(per_row < cells, "{per_row} of {cells} fit");
        assert_eq!(rows, (cells / per_row).ceil());
        // One box per amount, and the second row hangs below the first.
        let bottoms: Vec<i32> = drawn
            .items
            .iter()
            .filter_map(|item| match item {
                Item::Rect { min, .. } => Some(min.y.round() as i32),
                _ => None,
            })
            .collect();
        assert_eq!(bottoms.len(), cells as usize);
        assert_eq!(
            bottoms
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            rows as usize
        );
    }

    /// Nothing is drawn outside the page, at either window height.
    #[test]
    fn the_drawing_fits_inside_the_page() {
        let story = State::at(0);
        for height in [900.0, 1080.0] {
            let frame = Frame::of(Vec2::new(height * 16.0 / 9.0, height), PAGE);
            let mut vars = Change::vars(&story, 0, Lang::Zh);
            scene_figure::page(&frame, &mut vars);
            let drawn = crate::scene_reel::Still::of(scene_figure::compile(DIR, &vars));
            crate::figure_check::marks_on_the_page(&[drawn], &frame, 0.0);
        }
    }

    #[test]
    fn the_coin_tray_sits_below_the_line_and_above_the_narrator() {
        let story = State::at(0);
        let drawn = figure(&story, 0, Lang::Zh);
        let origin_y = drawn.number("origin_y").expect("the line's first row") as f32;
        let cell_h = drawn.number("cell_h").expect("a cell's height") as f32;
        let tray_y = drawn.number("tray_y").expect("the tray's middle") as f32;
        let radius = drawn.number("coin_radius").expect("a coin's radius") as f32;
        assert!(tray_y < origin_y - cell_h * 0.5);
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        assert!(tray_y - radius > frame.main.min.y);
        // The legend needs its room above the line.
        let words = copy::lookup(DIR, "caption", Lang::Zh).expect("the legend's words");
        let caption = drawn
            .items
            .iter()
            .find_map(|item| match item {
                Item::Text { pos, text, .. } if text == words => Some(pos.y),
                _ => None,
            })
            .expect("the legend is on every tick");
        assert!(caption > origin_y + cell_h * 0.5);
        assert!(caption < frame.main.max.y);
    }
}
