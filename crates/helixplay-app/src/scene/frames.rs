//! Six reading frames: one strand, read three ways, in both directions.
//!
//! Nothing in DNA says where a codon starts, so the same letters give six
//! different proteins depending on the first base and the strand. The screen
//! stacks the six rows on one column axis — the letters underneath each other
//! are the same letters, only the cuts move — and all six rows are there at
//! once, because the comparison is the point: five of them are fragments and
//! one runs from a start codon to a stop. Opening them one per tick only
//! delayed the comparison.
//!
//! Every letter, box, tick and colour on it is `assets/scenes/frames/figure.hxs`;
//! every word is `assets/scenes/frames/copy.*.txt`. The page's slots and the
//! column axis are the file's own `let`s. What is left here is what no file can
//! know: which case this run fell in (the stage), and the six rows' letters,
//! amino acids and marks as the records its statements repeat over.

use bevy::prelude::*;
use helixplay_core::codon::{Base, Codon};
use helixplay_core::frames::{self, FRAMES, FramesTrace};
use helixsvg::{Record, Var, Vars, record};

use crate::layout::{Frame as PageFrame, Template};
use crate::loc::Lang;
use crate::scene::{Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_story::{Model, Pool, Story};

/// This screen's copy and figure directory, `assets/scenes/frames/`.
const DIR: &str = "frames";

/// Six rows of letters, one picture across the canvas.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(
    DIR,
    Scene::Frames,
    crate::scene::Category::GeneticCode,
    PAGE,
    &["frames", "frame", "orf", "reading"],
);

/// What this screen offers and how it says it.
///
/// The walk — which example is open, its run, the rebuild after a switch —
/// belongs to [`Story`]. This type holds only what `frames` is: the six rows of
/// letters, the marks on them, and the case this run fell in.
pub struct Frames;

/// The open specimen and its run.
pub type State = Story<Frames>;

impl Model for Frames {
    type Trace = FramesTrace;
    type Example = frames::FrameExample;
    type Plan = PageFrame;

    const SCENE: Scene = Scene::Frames;
    const TEMPLATE: Template = PAGE;
    /// Every letter, box and tick on this screen is `assets/scenes/frames/figure.hxs`.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Frames));
    /// Every word — the two strand headers, the panel's three rows, the narration
    /// and the handout — is the copy files'.
    const ASSETS: Option<&'static str> = Some(DIR);
    /// One list of words for the whole timeline: the pool is read by position.
    const POOL: Pool = Pool::Same;

    fn trace(example: &'static Self::Example) -> FramesTrace {
        example.trace()
    }

    /// The figure places the six rows itself; the page is all this screen asks
    /// the window for.
    fn plan(
        frame: &PageFrame,
        _example: &Self::Example,
        _trace: &FramesTrace,
    ) -> PageFrame {
        *frame
    }

    /// The whole answer is on screen at once; there is nothing to replay.
    fn timeline_len(_trace: &FramesTrace) -> usize {
        1
    }

    /// Which case this run fell in. All six rows are drawn on every tick, so the
    /// stage is not a counter: it is what the winning frame's stretch came to
    /// (closed, open-ended, a stop at once, no start) and whether it was the only
    /// one. `say.read.<case>` in the copy file says what that case says.
    fn stage(trace: &FramesTrace, _tick: usize) -> Option<&'static str> {
        let Some((_, orf)) = trace.longest() else {
            return Some("read.none");
        };
        let many = frames_with_stretch(trace) > 1;
        // `longest` only answers with a stretch on a row that has an `orf`, so
        // the two ways a row can fail (a stop at once, no start at all) are not
        // cases this screen can be in: they are why the *other* five rows are
        // not here, and the narration says that as a whole.
        let case = if orf.closed() { "closed" } else { "open" };
        Some(match (case, many) {
            ("closed", false) => "read.closed.one",
            ("closed", true) => "read.closed.many",
            (_, false) => "read.open.one",
            (_, true) => "read.open.many",
        })
    }

    /// The six rows as the records the figure's statements repeat over, plus the
    /// three numbers the panel prints.
    ///
    /// Two tables, not six: the forward three rows and the reverse three are the
    /// same shape one strand-gap apart, and a row is `row` 0, 1 or 2 in its own
    /// table. One record per base carries the letter and its ink; one per codon
    /// carries the amino acid, the box's colour and — where it has one — the
    /// tick's. Colours are names (`text`, `warm`, `miss`, `border`): choosing one
    /// is this run's reading, but none of them is a number only here knows.
    fn facts(story: &Story<Self>, _tick: usize, _lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let bases = trace.bases();
        let best = trace.longest();
        scene_figure::num(vars, "bases", bases as f64);
        scene_figure::num(vars, "frames", FRAMES as f64);
        scene_figure::num(vars, "starts", frames_with_stretch(trace) as f64);
        match best {
            Some((index, orf)) => {
                scene_figure::text(vars, "label", &trace.frame(index).label());
                scene_figure::num(vars, "acids", orf.acids() as f64);
            }
            // No stretch anywhere: the panel's third row says so with a dash, so
            // the two holes it would print are zero wide.
            None => {
                scene_figure::text(vars, "label", "");
                scene_figure::num(vars, "acids", 0.0);
            }
        }

        let mut tables = [Table::default(), Table::default()];
        for index in 0..FRAMES {
            let frame = trace.frame(index);
            let text = trace.text_of(index);
            let table = &mut tables[if index < FRAMES / 2 { 0 } else { 1 }];
            let line = index % 3;
            let winning = best.is_some_and(|(slot, _)| slot == index);

            for slot in 0..bases {
                let inside = best.is_some_and(|(slot_index, orf)| {
                    slot_index == index
                        && slot >= frame.offset + 3 * orf.first
                        && slot < frame.offset + 3 * (orf.last + 1)
                });
                table.letters.push(record([
                    ("row", Var::Num(line as f64)),
                    ("slot", Var::Num(slot as f64)),
                    (
                        "letter",
                        Var::Text(
                            text.chars().nth(slot).map(String::from).unwrap_or_default(),
                        ),
                    ),
                    ("ink", word(if inside { "text" } else { "text_secondary" })),
                ]));
            }

            for (codon, entry) in frame.codons.iter().enumerate() {
                let acid = entry.amino();
                let in_best = best.is_some_and(|(slot, orf)| {
                    slot == index && codon >= orf.first && codon <= orf.last
                });
                table.acids.push(record([
                    ("row", Var::Num(line as f64)),
                    ("codon", Var::Num(codon as f64)),
                    ("acid", Var::Text(acid.code().to_string())),
                    (
                        "ink",
                        word(if acid.is_stop() {
                            "miss"
                        } else if in_best {
                            "warm"
                        } else {
                            "text_secondary"
                        }),
                    ),
                ]));
                // The winning row's boxes are warm, the rest are the glass edge:
                // one colour per row, decided by this run's answer.
                table.boxes.push(record([
                    ("row", Var::Num(line as f64)),
                    ("codon", Var::Num(codon as f64)),
                    ("ink", word(if winning { "warm" } else { "border" })),
                ]));
                // A tick lives on the box's own edges — top for a start, bottom
                // for a stop — so `z` is which way it leans, not a coordinate.
                if let Some(mark) = mark_of(entry) {
                    table.marks.push(record([
                        ("row", Var::Num(line as f64)),
                        ("codon", Var::Num(codon as f64)),
                        ("z", Var::Num(if mark == Mark::Start { 1.0 } else { -1.0 })),
                        (
                            "ink",
                            word(match mark {
                                Mark::Start => "match",
                                Mark::Stop => "miss",
                            }),
                        ),
                    ]));
                }
            }

            // The band under the winning stretch is one record, or none at all:
            // a screen with nothing reading through draws no band, and zero
            // entries is how the file says that.
            if let (true, Some((_, orf))) = (winning, best) {
                table.bands.push(record([
                    ("row", Var::Num(line as f64)),
                    ("first", Var::Num(orf.first as f64)),
                    ("last", Var::Num(orf.last as f64)),
                ]));
            }

            // A row's name, in the mono face: `−1` becomes `-1`, because the
            // font has no typographic minus. Which glyph a font has is not a
            // sentence, so it is decided here.
            table.labels.push(record([
                ("row", Var::Num(line as f64)),
                ("label", Var::Text(frame.label().replace('−', "-"))),
                ("ink", word(if winning { "warm" } else { "text_secondary" })),
            ]));
        }

        vars.insert("fwd".to_owned(), Var::Records(tables[0].letters.clone()));
        vars.insert("fwd_acid".to_owned(), Var::Records(tables[0].acids.clone()));
        vars.insert("fwd_box".to_owned(), Var::Records(tables[0].boxes.clone()));
        vars.insert("fwd_mark".to_owned(), Var::Records(tables[0].marks.clone()));
        vars.insert("fwd_band".to_owned(), Var::Records(tables[0].bands.clone()));
        vars.insert(
            "labels_f".to_owned(),
            Var::Records(tables[0].labels.clone()),
        );
        vars.insert("rev".to_owned(), Var::Records(tables[1].letters.clone()));
        vars.insert("rev_acid".to_owned(), Var::Records(tables[1].acids.clone()));
        vars.insert("rev_box".to_owned(), Var::Records(tables[1].boxes.clone()));
        vars.insert("rev_mark".to_owned(), Var::Records(tables[1].marks.clone()));
        vars.insert("rev_band".to_owned(), Var::Records(tables[1].bands.clone()));
        vars.insert(
            "labels_r".to_owned(),
            Var::Records(tables[1].labels.clone()),
        );
    }
}

/// The six lists one strand's three rows are drawn from.
#[derive(Default, Clone)]
struct Table {
    letters: Vec<Record>,
    acids: Vec<Record>,
    boxes: Vec<Record>,
    marks: Vec<Record>,
    bands: Vec<Record>,
    labels: Vec<Record>,
}

/// One record out of named fields.
/// A colour a figure names for itself (`text`, `warm`, `miss`, `border`).
fn word(name: &str) -> Var {
    Var::Word(name.to_owned())
}

/// Frames whose row holds a stretch, for the panel's second line.
fn frames_with_stretch(trace: &FramesTrace) -> usize {
    (0..FRAMES)
        .filter(|index| trace.frame(*index).orf.is_some())
        .count()
}

/// What a codon's box says about the reading frame: a protein could start
/// here, it ends here, or neither.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mark {
    /// `ATG`, where translation could begin.
    Start,
    /// One of the three stops, where it ends.
    Stop,
}

/// Borrowed from ORFfinder's six-frame view, which hangs a green tick over
/// every start and a red one under every stop. The ticks live on the box's own
/// edges here: the amino acid row occupies the space below, where ORFfinder
/// puts its lower tick.
fn mark_of(codon: &Codon) -> Option<Mark> {
    if codon.amino().is_stop() {
        return Some(Mark::Stop);
    }
    let start =
        codon.first == Base::A && codon.second == Base::U && codon.third == Base::G;
    start.then_some(Mark::Start)
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::Demo;
    use crate::cli::Options;
    use crate::figure_check::{number_of, text_of};

    /// The shell's claims: every tick lands in a stage the file has a line
    /// for, and the drawing compiles.
    #[test]
    fn the_shell_holds() {
        crate::figure_check::audit::<Frames>();
    }

    fn demo(scene: &str, example: &str) -> Demo {
        Demo::new(&Options {
            scene: Some(scene.to_owned()),
            example: Some(example.to_owned()),
            ..Default::default()
        })
    }

    #[test]
    fn a_codon_is_marked_by_where_it_starts_and_stops() {
        assert_eq!(mark_of(&Codon::parse("ATG").unwrap()), Some(Mark::Start));
        for stop in ["TAA", "TAG", "TGA"] {
            assert_eq!(
                mark_of(&Codon::parse(stop).unwrap()),
                Some(Mark::Stop),
                "{stop}"
            );
        }
        assert_eq!(mark_of(&Codon::parse("AAA").unwrap()), None);
        // ATG also codes methionine, so an internal Met is not a start; only
        // the codon itself is marked.
        assert_eq!(mark_of(&Codon::parse("CTG").unwrap()), None);
    }

    #[test]
    fn the_winning_frame_opens_on_a_marked_start() {
        let demo = demo("frames", "frames-gene");
        let state = demo.driver::<State>().expect("frames driver");
        let (index, orf) = state.trace.longest().expect("a gene");
        let codon = state.trace.frame(index).codons[orf.first];
        assert_eq!(mark_of(&codon), Some(Mark::Start), "{codon}");
        if let Some(stop) = orf.stop {
            let codon = state.trace.frame(index).codons[stop];
            assert_eq!(mark_of(&codon), Some(Mark::Stop), "{codon}");
        }
    }

    /// Six rows of the same length, all on one column axis, all inside the page.
    ///
    /// The rows are grouped by their letters' size — one number the file's `let`s
    /// derive — so an amino acid or a row label cannot be counted as a base. Two
    /// rows having the *same* x list is the column axis: a column is one base,
    /// whether the cut puts a codon edge there or not.
    #[test]
    fn the_six_rows_share_one_column_axis_and_stay_on_the_page() {
        let frame = PageFrame::of(Vec2::new(1600.0, 900.0), PAGE);
        for entry in frames::EXAMPLES {
            let demo = Demo::new(&Options {
                example: Some(entry.id.to_owned()),
                ..Default::default()
            });
            let state = demo.driver::<State>().expect("frames driver");
            let bases = state.trace.bases();
            let cell = ((frame.main.width() - 460.0).clamp(360.0, 980.0) / bases as f32)
                .clamp(12.0, 28.0);
            let letter = (cell * 0.62).clamp(10.0, 18.0);
            let figure = scene_figure::compile(DIR, &Frames::vars(state, 0, Lang::Zh));

            let mut rows: std::collections::BTreeMap<i32, Vec<f32>> = Default::default();
            for item in &figure.items {
                let helixsvg::Item::Text { pos, size, .. } = item else {
                    continue;
                };
                assert!(
                    pos.x >= frame.main.min.x - 1.0 && pos.x <= frame.main.max.x + 1.0,
                    "{}: a letter at {} is off the page",
                    entry.id,
                    pos.x
                );
                assert!(
                    pos.y >= frame.main.min.y - 1.0 && pos.y <= frame.main.max.y + 1.0,
                    "{}: a letter at {} is off the page",
                    entry.id,
                    pos.y
                );
                if (*size - letter).abs() < 0.01 {
                    rows.entry(pos.y.round() as i32).or_default().push(pos.x);
                }
            }
            let six: Vec<&Vec<f32>> =
                rows.values().filter(|xs| !xs.is_empty()).collect();
            assert_eq!(six.len(), FRAMES, "{}: six rows of letters", entry.id);
            let axis: Vec<i32> =
                six[0].iter().map(|x| (x * 100.0).round() as i32).collect();
            for row in &six {
                assert_eq!(row.len(), bases, "{}: every row is the sequence", entry.id);
                let mine: Vec<i32> =
                    row.iter().map(|x| (x * 100.0).round() as i32).collect();
                assert_eq!(mine, axis, "{}: one column axis", entry.id);
            }
        }
    }

    #[test]
    fn the_screen_is_a_still_picture_of_six_rows() {
        let demo = demo("frames", "frames-gene");
        assert_eq!(demo.timeline_len(), 1, "six rows, no clock");
        for tick in [0, 5] {
            assert_eq!(demo.narration(tick, Lang::Zh), demo.narration(0, Lang::Zh));
            assert_eq!(demo.stats(tick, Lang::Zh), demo.stats(0, Lang::Zh));
        }
    }

    /// Three rows, and the figures are the run's: the length, how many of the
    /// six frames carry a start, and which frame wins with how many residues.
    #[test]
    fn the_panel_counts_every_frame_at_once() {
        let demo = demo("frames", "frames-gene");
        let rows = demo.stats(0, Lang::Zh);
        assert_eq!(rows.len(), 3);
        let state = demo.driver::<State>().expect("frames is open");
        let vars = Frames::vars(state, 0, Lang::Zh);
        assert_eq!(number_of(&vars, "bases"), 33.0);
        assert_eq!(number_of(&vars, "frames"), 6.0);
        assert_eq!(number_of(&vars, "starts"), 1.0);
        assert_eq!(number_of(&vars, "acids"), 10.0);
        let (winner, _) = state.trace.longest().expect("one frame reads through");
        assert_eq!(text_of(&vars, "label"), state.trace.frame(winner).label());
        assert!(rows.len() <= crate::hud::STAT_LINES);
    }

    /// One frame reads through, and the line says so in the case name the copy
    /// file keys by — `read.closed.one` — rather than "one of six" being prose
    /// the screen retypes.
    #[test]
    fn the_line_names_the_only_frame_that_reads_through() {
        let demo = demo("frames", "frames-gene");
        let state = demo.driver::<State>().expect("frames is open");
        assert_eq!(Frames::stage(&state.trace, 0), Some("read.closed.one"));
        let zh = demo.narration(0, Lang::Zh);
        let en = demo.narration(0, Lang::En);
        let (winner, _) = state.trace.longest().expect("one frame reads through");
        let label = state.trace.frame(winner).label();
        assert!(zh.contains(&label), "{zh}");
        assert!(en.contains(&label), "{en}");
        // The residue count is a hole, so it is in the line as a number.
        assert!(zh.contains("10"), "{zh}");
        assert!(
            demo.stats(0, Lang::Zh)
                .iter()
                .any(|row| row.contains(&label))
        );
    }

    #[test]
    fn reading_the_other_way_round_moves_the_answer_to_the_reverse_rows() {
        let second = demo("frames", "frames-flip");
        assert!(second.narration(0, Lang::Zh).contains("−1"));
    }

    #[test]
    fn the_stat_panel_holds_a_full_block() {
        let demo = demo("frames", "frames-gene");
        for lang in [Lang::Zh, Lang::En] {
            let stats = demo.stats(0, lang);
            assert!(stats.len() <= crate::hud::STAT_LINES);
            assert!(stats.iter().all(|row| !row.trim().is_empty()));
        }
    }

    #[test]
    fn the_codon_rows_spell_the_triplets_the_reader_sees() {
        let trace = frames::EXAMPLES[0].trace();
        assert_eq!(trace.frame(0).triplet(0), "AUG");
        assert_eq!(trace.frame(1).triplet(0), "UGG");
    }

    #[test]
    fn switching_examples_keeps_the_panel_inside_its_lines() {
        let mut demo = demo("frames", "frames-gene");
        demo.next_example();
        assert_eq!(demo.timeline_len(), 1);
        assert!(demo.stats(99, Lang::Zh).iter().all(|row| !row.is_empty()));
    }
}
