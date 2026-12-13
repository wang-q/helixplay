//! Transcript quantification: two unknowns, solved by turns.
//!
//! The reads are on the table, but they do not say which isoform they came
//! from: one that falls inside a shared exon fits every isoform carrying that
//! exon. Counting such a read for each candidate inflates the totals, and
//! throwing it away loses reads. The abundances are unknown for the same
//! reason - you cannot count the reads before you know the abundances, and you
//! cannot know the abundances before the reads are counted.
//!
//! So the screen does what the tools do: start from equal abundances, split
//! every read in proportion, count the split, repeat. The split is the left
//! table (a fraction per read per isoform), the counts the right column (a bar
//! per isoform) - and a reader can check one frame against the next: the
//! numbers in a row, times the copies, add up to the bars beside them.
//!
//! The first pass from equal abundances is the even split, which is the answer
//! that looks reasonable and is wrong: it never comes back to notice that the
//! isoform with more unique reads should claim more of the shared ones.
//! Iterating is the whole lesson.
//!
//! The picture - the table, the bars, the translations of every row and every
//! word - is `assets/scenes/quant/figure.hxs` plus its `copy.*.txt`. What stays
//! here is the tick's data: one record per read, one per read/isoform cell, one
//! per isoform, a run of outlines for the sentences, and the one judgement the
//! file cannot make - which stage this tick is in.

use helixlang::{Var, Vars, record};
use helixplay_core::quant::{self, Example, QuantTrace};

use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// This screen's copy and figure directory, `assets/scenes/quant/`.
const DIR: &str = "quant";

/// One picture, all the way down: the table and the bars are the answer, and
/// the three lines the template keeps room for are the HUD's business.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Quant, Category::Probability, PAGE);

/// What this screen offers and what its run means.
pub struct Quant;

/// The open specimen and its run.
pub type State = Story<Quant>;

impl Model for Quant {
    type Trace = QuantTrace;
    type Example = Example;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Quant;
    /// The whole screen is `assets/scenes/quant/figure.hxs`, so nothing is
    /// painted here.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Quant));
    /// Every tick draws the same read rows, share cells and isoform rows; a
    /// specimen with fewer reads has fewer rows, but the count does not move
    /// within a run.
    const POOL: Pool = Pool::Same;

    runs!(|example| quant::trace(example), |trace| trace
        .timeline_len());

    /// The stage this tick's narration belongs to.
    ///
    /// Three phases of the loop and two endings: the opening question, the
    /// first pass (the even split), a later nudge, and the round that stopped,
    /// with a different sentence for a run that never shared a read and
    /// therefore never had a correction to make.
    fn stage(trace: &QuantTrace, tick: usize) -> Option<&'static str> {
        Some(stage_of(trace, tick))
    }

    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        fill(story, tick, lang, vars);
    }
}

/// The stage a tick fell into, as the script's own `say.<stage>` key.
fn stage_of(trace: &QuantTrace, tick: usize) -> &'static str {
    if tick == 0 {
        "ask"
    } else if trace.round(tick).settled {
        if apart(trace) < 0.01 {
            "settled.alone"
        } else {
            "settled.moved"
        }
    } else if tick == 1 {
        "even"
    } else {
        "round"
    }
}

/// How far the even split ended from the answer: zero when no read was shared.
fn apart(trace: &QuantTrace) -> f64 {
    let final_theta = &trace.round(trace.timeline_len() - 1).theta;
    trace
        .naive()
        .iter()
        .zip(final_theta)
        .map(|(even, now)| (even - now).abs())
        .fold(0.0_f64, f64::max)
}

/// The isoform that moved most this round.
fn biggest_move(trace: &QuantTrace, tick: usize) -> usize {
    (0..trace.round(tick).theta.len())
        .max_by(|&left, &right| {
            let step = |isoform: usize| {
                (trace.round(tick).theta[isoform] - trace.round(tick - 1).theta[isoform])
                    .abs()
            };
            step(left).total_cmp(&step(right))
        })
        .unwrap_or(0)
}

/// The bases an isoform keeps: the sum of its exons' lengths.
fn transcript_length(example: &Example, isoform: &quant::Isoform) -> usize {
    isoform
        .exons
        .iter()
        .map(|&exon| example.exons[exon].seq.len())
        .sum()
}

/// The palette name the copy file gives an isoform, found by its own id.
///
/// The entry is data, not an order: adding a transcript is a line in
/// `ink.isoform`, and this only looks its name up.
fn isoform_ink(id: &str) -> &'static str {
    copy::fields(DIR, "ink.isoform")
        .into_iter()
        .find(|(name, _)| *name == id)
        .map(|(_, colour)| colour)
        .unwrap_or_else(|| {
            panic!("assets/scenes/{DIR}/copy.zh.txt: `ink.isoform` has no `{id}`")
        })
}

/// One tick's numbers, records and the sentences its data picks.
fn fill(story: &Story<Quant>, tick: usize, lang: Lang, vars: &mut Vars) {
    let example = story.example();
    let trace = &story.trace;
    let round = trace.round(tick);
    let total = trace.total();
    let rounds = trace.timeline_len() - 1;

    // The numbers the statistics panel prints, and the flag the figure reads
    // to ink the round that stopped.
    scene_figure::num(vars, "total", total as f64);
    scene_figure::num(vars, "round", tick as f64);
    scene_figure::num(vars, "rounds", rounds as f64);
    scene_figure::num(vars, "change", round.delta);
    vars.insert("settled".to_owned(), scene_figure::flag(round.settled));

    // One record per read: what it is called, how many copies, which isoforms
    // can explain it. The letters are data, not a sentence.
    let reads: Vec<helixlang::Record> = trace
        .readings()
        .iter()
        .map(|reading| {
            let fits: String = reading
                .fits
                .iter()
                .map(|&isoform| example.isoforms[isoform].id)
                .collect();
            record([
                ("label", Var::Text(reading.label.to_owned())),
                ("copies", Var::Num(reading.count as f64)),
                ("fits", Var::Text(fits)),
            ])
        })
        .collect();
    vars.insert("reads".to_owned(), Var::Records(reads));

    // One record per read and isoform: where the cell sits, the fraction the
    // round handed it, and the isoform's ink. A fraction not handed out yet -
    // the opening frame, or an isoform that cannot explain the read - is an
    // empty run, which is zero wide.
    let mut shares = Vec::new();
    for row in 0..trace.readings().len() {
        for (col, isoform) in example.isoforms.iter().enumerate() {
            let share = round.share[row][col];
            let value = if tick == 0 || share == 0.0 {
                Var::Text(String::new())
            } else {
                Var::Num(share)
            };
            shares.push(record([
                ("row", Var::Num(row as f64)),
                ("col", Var::Num(col as f64)),
                ("value", value),
                ("ink", Var::Word(isoform_ink(isoform.id).to_owned())),
            ]));
        }
    }
    vars.insert("shares".to_owned(), Var::Records(shares));

    // One record per isoform: its name, how many bases it keeps, the abundance
    // this round estimated and the one before it, the reads credited to it and
    // the even split's answer. Before the first round there is no previous
    // estimate and nothing has been handed out: those two are blank runs.
    let naive = trace.naive();
    let transcripts: Vec<helixlang::Record> = example
        .isoforms
        .iter()
        .enumerate()
        .map(|(index, isoform)| {
            let theta = round.theta[index];
            let previous = if tick == 0 {
                theta
            } else {
                trace.round(tick - 1).theta[index]
            };
            let expected = if tick == 0 {
                Var::Text(String::new())
            } else {
                Var::Num(trace.expected(tick, index))
            };
            let even = if tick == 0 {
                Var::Text(String::new())
            } else {
                Var::Num(naive[index])
            };
            record([
                ("id", Var::Text(isoform.id.to_owned())),
                (
                    "length",
                    Var::Num(transcript_length(example, isoform) as f64),
                ),
                ("theta", Var::Num(theta)),
                ("prev", Var::Num(previous)),
                ("expected", expected),
                ("naive", even),
                ("ink", Var::Word(isoform_ink(isoform.id).to_owned())),
            ])
        })
        .collect();
    vars.insert("transcripts".to_owned(), Var::Records(transcripts));

    // The sentence's two runs: every isoform's current abundance, and every
    // isoform's even-split answer, glued from the file's own templates so the
    // separator is the copy's business.
    let ids: Vec<&str> = example.isoforms.iter().map(|isoform| isoform.id).collect();
    let list = copy::chain(
        DIR,
        "members",
        lang,
        ids.len(),
        |index, bag| {
            bag.insert("who".to_owned(), Var::Text(ids[index].to_owned()));
            bag.insert("amount".to_owned(), Var::Num(round.theta[index]));
        },
        vars,
    );
    scene_figure::text(vars, "list", &list);
    let even = copy::chain(
        DIR,
        "members",
        lang,
        ids.len(),
        |index, bag| {
            bag.insert("who".to_owned(), Var::Text(ids[index].to_owned()));
            bag.insert("amount".to_owned(), Var::Num(naive[index]));
        },
        vars,
    );
    scene_figure::text(vars, "even", &even);

    // The reads counted this round, one place after the point: the sentence
    // quotes this run rather than joining it.
    let counts = copy::chain(
        DIR,
        "counted",
        lang,
        ids.len(),
        |index, bag| {
            bag.insert("who".to_owned(), Var::Text(ids[index].to_owned()));
            bag.insert(
                "amount".to_owned(),
                Var::Num(round.theta[index] * total as f64),
            );
        },
        vars,
    );
    scene_figure::text(vars, "counts", &counts);

    // The isoform that moved most, and where this round put it: the narration
    // names one isoform, so these are the three numbers that sentence quotes.
    let moved = if tick == 0 {
        0
    } else {
        biggest_move(trace, tick)
    };
    let (previous, now) = if tick == 0 {
        (round.theta[moved], round.theta[moved])
    } else {
        (trace.round(tick - 1).theta[moved], round.theta[moved])
    };
    scene_figure::text(vars, "biggest", example.isoforms[moved].id);
    scene_figure::num(vars, "prev", previous);
    scene_figure::num(vars, "now", now);
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::figure_check::{audit, labels_of, number_of, rects_of, rows_of, word_of};
    use crate::scene::{Driver, Phase};

    /// The shell's claims: every tick lands in a stage the file has a line for,
    /// and the drawing compiles on every tick of every specimen.
    #[test]
    fn the_shell_holds() {
        audit::<Quant>();
    }

    /// A top-level number in the bag.
    fn number(vars: &Vars, name: &str) -> f64 {
        match vars.get(name) {
            Some(Var::Num(value)) => *value,
            other => panic!("`{name}` is {other:?}, not a number"),
        }
    }

    /// The three isoforms' abundances sum to one on every tick, and each
    /// carries a positive length in bases.
    #[test]
    fn the_isoforms_share_one_whole() {
        for index in 0..quant::EXAMPLES.len() {
            let state = State::at(index);
            for tick in 0..state.trace.timeline_len() {
                let rows = rows_of(&Quant::bag(&state, tick, Lang::Zh), "transcripts");
                assert_eq!(rows.len(), 3);
                let sum: f64 = rows.iter().map(|row| number_of(row, "theta")).sum();
                assert!((sum - 1.0).abs() < 1e-9, "tick {tick}: {sum}");
                for row in &rows {
                    assert!(number_of(row, "length") > 0.0);
                }
            }
        }
    }

    /// The previous round's abundance is the one the record before it printed.
    #[test]
    fn the_previous_round_is_the_one_before_it() {
        let state = State::at(0);
        for tick in 2..state.trace.timeline_len() {
            let now = rows_of(&Quant::bag(&state, tick, Lang::Zh), "transcripts");
            let before = rows_of(&Quant::bag(&state, tick - 1, Lang::Zh), "transcripts");
            for (now, before) in now.iter().zip(&before) {
                assert!(
                    (number_of(now, "prev") - number_of(before, "theta")).abs() < 1e-12,
                    "tick {tick}"
                );
            }
        }
    }

    /// The lengths are the exons' bases, summed per isoform.
    #[test]
    fn a_transcript_is_as_long_as_its_exons() {
        let state = State::at(0);
        let rows = rows_of(&Quant::bag(&state, 1, Lang::Zh), "transcripts");
        let example = state.example();
        for (row, isoform) in rows.iter().zip(example.isoforms) {
            let want: usize = isoform
                .exons
                .iter()
                .map(|&exon| example.exons[exon].seq.len())
                .sum();
            assert_eq!(number_of(row, "length"), want as f64);
        }
    }

    /// Before the first round nothing is handed out: every share is blank and
    /// every isoform starts at an equal abundance.
    #[test]
    fn the_opening_frame_hands_out_nothing() {
        let state = State::at(0);
        let vars = Quant::bag(&state, 0, Lang::Zh);
        for row in rows_of(&vars, "shares") {
            assert_eq!(word_of(&row, "value"), "");
        }
        for row in rows_of(&vars, "transcripts") {
            assert_eq!(word_of(&row, "expected"), "");
            assert_eq!(word_of(&row, "naive"), "");
            assert!((number_of(&row, "theta") - 1.0 / 3.0).abs() < 1e-12);
        }
    }

    /// A read is credited only to the isoforms that can explain it, and each
    /// read's shares sum to one once the round has run.
    #[test]
    fn a_read_is_credited_only_where_it_fits() {
        let state = State::at(0);
        for tick in 1..state.trace.timeline_len() {
            let rows = rows_of(&Quant::bag(&state, tick, Lang::Zh), "shares");
            let readings = state.trace.readings();
            let isoform_count = state.example().isoforms.len();
            assert_eq!(rows.len(), readings.len() * isoform_count);
            for row in &rows {
                let read = number_of(row, "row") as usize;
                let isoform = number_of(row, "col") as usize;
                if readings[read].fits.contains(&isoform) {
                    assert!(number_of(row, "value") > 0.0);
                } else {
                    assert_eq!(word_of(row, "value"), "");
                }
            }
            for (read, class) in readings.iter().enumerate() {
                let sum: f64 = (0..isoform_count)
                    .filter(|&isoform| class.fits.contains(&isoform))
                    .map(|isoform| {
                        number_of(
                            rows.iter()
                                .find(|row| {
                                    number_of(row, "row") as usize == read
                                        && number_of(row, "col") as usize == isoform
                                })
                                .expect("every cell is in the table"),
                            "value",
                        )
                    })
                    .sum();
                assert!((sum - 1.0).abs() < 1e-9, "read {read} at tick {tick}");
            }
        }
    }

    /// The bars are drawn to the round's abundances: every isoform has a track
    /// and a fill taking the same share of it as the abundance.
    #[test]
    fn a_bar_is_drawn_to_its_abundance() {
        let state = State::at(0);
        for tick in 0..state.trace.timeline_len() {
            let rows = rows_of(&Quant::bag(&state, tick, Lang::Zh), "transcripts");
            let rects = rects_of(&Quant::still(&state, tick, Lang::Zh));
            assert_eq!(rects.len(), rows.len() * 2);

            // The still groups marks by geometry, not by statement order, so a
            // row's two rectangles are found by their shared left, bottom and
            // top; the wider one is the track.
            let mut used = vec![false; rects.len()];
            let mut shares = Vec::new();
            for index in 0..rects.len() {
                if used[index] {
                    continue;
                }
                let partner = (index + 1..rects.len())
                    .find(|&other| {
                        !used[other]
                            && (rects[other].0 - rects[index].0).abs() < 1e-2
                            && (rects[other].1 - rects[index].1).abs() < 1e-2
                            && (rects[other].3 - rects[index].3).abs() < 1e-2
                    })
                    .expect("a bar is drawn with a track");
                used[index] = true;
                used[partner] = true;
                let width = |rect: (f32, f32, f32, f32)| rect.2 - rect.0;
                let (track, fill) = if width(rects[index]) >= width(rects[partner]) {
                    (rects[index], rects[partner])
                } else {
                    (rects[partner], rects[index])
                };
                shares.push(((fill.2 - fill.0) / width(track)) as f64);
            }

            let mut want: Vec<f64> =
                rows.iter().map(|row| number_of(row, "theta")).collect();
            shares.sort_by(f64::total_cmp);
            want.sort_by(f64::total_cmp);
            for (drawn, drawn_to) in shares.iter().zip(&want) {
                assert!(
                    (drawn - drawn_to).abs() < 1e-3,
                    "tick {tick}: {drawn} vs {drawn_to}"
                );
            }
        }
    }

    /// The stage is the loop's phase, and the two endings are told apart by
    /// whether anything was ever shared.
    #[test]
    fn the_stage_is_where_the_loop_stands() {
        let shared = State::at(0);
        assert_eq!(Quant::stage(&shared.trace, 0), Some("ask"));
        assert_eq!(Quant::stage(&shared.trace, 1), Some("even"));
        let last = shared.trace.timeline_len() - 1;
        assert_eq!(Quant::stage(&shared.trace, last), Some("settled.moved"));
        for tick in 2..last {
            assert_eq!(Quant::stage(&shared.trace, tick), Some("round"));
        }
        let clean = State::at(1);
        let last = clean.trace.timeline_len() - 1;
        assert_eq!(Quant::stage(&clean.trace, last), Some("settled.alone"));
        // Every stage is one more estimate, whatever its name.
        for tick in 0..=last {
            assert_eq!(clean.phase(tick), Phase::Estimate);
        }
    }

    /// The statistics panel has four rows, and they are the file's sentences
    /// for this stage with this tick's bag.
    #[test]
    fn the_panel_has_four_rows_from_the_file() {
        let state = State::at(0);
        assert_eq!(state.stats(0, Lang::Zh).len(), 4);
        let vars = Quant::vars(&state, 0, Lang::Zh);
        let want: Vec<String> = copy::items(DIR, "stat.rows.ask")
            .into_iter()
            .map(|key| copy::say(DIR, key, Lang::Zh, &vars))
            .collect();
        assert_eq!(state.stats(0, Lang::Zh), want);
        assert_eq!(number(&vars, "total"), 12.0);
        assert_eq!(
            number(&vars, "rounds"),
            (state.trace.timeline_len() - 1) as f64
        );
    }

    /// The opening narration asks the specimen's own question, and no two
    /// stages say the same thing.
    #[test]
    fn the_narration_follows_the_stage() {
        let state = State::at(0);
        let question = copy::case(DIR, "question", state.example().id, Lang::Zh);
        assert_eq!(state.narration(0, Lang::Zh), question);
        let last = state.trace.timeline_len() - 1;
        let vars = Quant::vars(&state, last, Lang::Zh);
        assert_eq!(
            state.narration(last, Lang::Zh),
            copy::say(DIR, "nar.settled.moved", Lang::Zh, &vars)
        );
        assert_ne!(
            state.narration(1, Lang::Zh),
            state.narration(last, Lang::Zh)
        );
    }

    /// A run with nothing shared ends on the other closing line: the even split
    /// was already the answer, so the screen must not claim it corrected it.
    #[test]
    fn a_clean_run_says_the_even_split_was_right() {
        let state = State::at(1);
        let last = state.trace.timeline_len() - 1;
        assert_eq!(Quant::stage(&state.trace, last), Some("settled.alone"));
        let vars = Quant::vars(&state, last, Lang::Zh);
        assert_eq!(
            state.narration(last, Lang::Zh),
            copy::say(DIR, "nar.settled.alone", Lang::Zh, &vars)
        );
        assert_ne!(
            copy::say(DIR, "nar.settled.alone", Lang::Zh, &vars),
            copy::say(DIR, "nar.settled.moved", Lang::Zh, &vars)
        );
    }

    /// Every specimen asks a question and has a name in both languages.
    #[test]
    fn every_specimen_asks_and_is_named() {
        for example in &quant::EXAMPLES {
            for lang in [Lang::Zh, Lang::En] {
                assert!(
                    !copy::case(DIR, "question", example.id, lang)
                        .trim()
                        .is_empty()
                );
                assert!(
                    !copy::case(DIR, "example", example.id, lang)
                        .trim()
                        .is_empty()
                );
            }
        }
    }

    /// The picture moves with the tick and with the specimen.
    #[test]
    fn the_picture_changes_with_the_tick_and_the_specimen() {
        let state = State::at(0);
        let last = state.trace.timeline_len() - 1;
        let opening = labels_of(&Quant::still(&state, 0, Lang::Zh));
        let closing = labels_of(&Quant::still(&state, last, Lang::Zh));
        assert_ne!(opening, closing);
        let clean = State::at(1);
        let other = labels_of(&Quant::still(
            &clean,
            clean.trace.timeline_len() - 1,
            Lang::Zh,
        ));
        assert_ne!(closing, other);
    }
}
