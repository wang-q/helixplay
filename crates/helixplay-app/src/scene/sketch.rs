//! Sketch distance: how alike two strands are without lining them up.
//!
//! Every screen since the coin change has answered "how alike" by filling a
//! table. This one does not fill anything. It cuts both strands into k-mers,
//! keeps a random sample of each set, and counts how much the two samples
//! overlap. Four acts, and each one removes something the last act depended on.
//!
//! The first act cuts: a twelve-base window slides along both strands, and the
//! reader sees a k-mer survive one window and break at the next substitution.
//! The second act draws every distinct k-mer of the pair on one axis, ordered
//! by its hash, coloured by who carries it, and slides a threshold across. That
//! is all a sketch is: the points to the left of the line. The third act is
//! arithmetic — a Jaccard index of a half means the bases agree 96.6% of the
//! time, which is the step readers get wrong. The fourth act fills a distance
//! matrix from the sketches: the table the next screen builds its tree from.
//!
//! Nothing here is simulated. The three strands are real strings in
//! `helixplay-core`, the k-mers are cut from them at build time, and the
//! numbers on the glass — including the ones that miss the truth by half a
//! percent — are what those strings actually give.
//!
//! The picture, the page's slots and every word are in
//! `assets/scenes/sketch/`. The shell reads the page, the stage's line and the
//! statistics panel; what is left here is what only this screen knows: which
//! act a tick is in and what its run came to — the strip's bases, the window's
//! twelve letters, the cloud's points, the four converted numbers and the nine
//! matrix cells.

use helixlang::{Record, Var, Vars, record};
use helixplay_core::sketch::{K, SCALES, STRANDS, Side, Trace, WINDOWS};

use crate::copy;
use crate::layout::{Frame, Template};
use crate::loc::Lang;
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_specimen::SketchExample;
use crate::scene_story::{Model, Pool, Story, plan_is_the_page, runs};

/// This screen's copy and figure directory, `assets/scenes/sketch/`.
const DIR: &str = "sketch";

/// Four acts on one page, with nothing under them but the narration.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(DIR, Scene::Sketch, Category::Phylogeny, PAGE);

/// What this screen offers and how it says it.
pub struct Sketch;

/// The open specimen and its run.
pub type State = Story<Sketch>;

/// The stage names of the four conversion steps, in order.
const CONVERT_STAGES: [&str; 4] = ["convert.1", "convert.2", "convert.3", "convert.4"];

/// The stage names of the matrix's filled counts, in order.
const MATRIX_STAGES: [&str; 3] = ["matrix.1", "matrix.2", "matrix.3"];

/// The copy keys of each conversion block's two labels, in order.
const BLOCK_KEYS: [(&str, &str); 4] = [
    ("block.1.name", "block.1.note"),
    ("block.2.name", "block.2.note"),
    ("block.3.name", "block.3.note"),
    ("block.4.name", "block.4.note"),
];

impl Model for Sketch {
    type Trace = Trace;
    type Example = SketchExample;
    plan_is_the_page!(Frame);

    const SCENE: Scene = Scene::Sketch;
    /// The whole screen is `assets/scenes/sketch/figure.hxs`.
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Sketch));
    /// Every act keeps its text runs in the file, hidden by a zero size until
    /// its turn: the list is the same list on every tick.
    const POOL: Pool = Pool::Same;
    /// Seventeen states, each one a sentence of arithmetic the reader has to
    /// follow: one a second, the default.
    const SPEED: f32 = crate::playback::DEFAULT_SPEED;

    runs!(|_example| Trace::build(), |trace| trace.timeline_len());

    /// Which act `tick` is in. The cut's three windows share one stage, and so
    /// do the sparse sampling rates; the sentences are the same templates with
    /// the tick's numbers in their holes.
    fn stage(trace: &Trace, tick: usize) -> Option<&'static str> {
        let tick = tick.min(trace.timeline_len() - 1);
        if tick == 0 {
            return Some("ask");
        }
        if trace.window_at(tick).is_some() {
            return Some("cut");
        }
        if let Some(index) = trace.scale_at(tick) {
            return Some(if SCALES[index] == 1 {
                "sample.full"
            } else {
                "sample.sparse"
            });
        }
        if let Some(step) = trace.convert_at(tick) {
            return Some(CONVERT_STAGES[step]);
        }
        let filled = trace.matrix_at(tick).unwrap_or(1);
        Some(MATRIX_STAGES[filled.saturating_sub(1).min(MATRIX_STAGES.len() - 1)])
    }

    /// The run's numbers, lists and words, and the one case its data picks.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let trace = &story.trace;
        let tick = tick.min(trace.timeline_len() - 1);
        let window = trace.window_at(tick);
        let scale = trace.scale_at(tick);
        let convert = trace.convert_at(tick);
        let matrix = trace.matrix_at(tick);

        let at = WINDOWS[window.unwrap_or(0)];
        let rate = scale.map(|index| SCALES[index]).unwrap_or(1);
        let threshold = 1.0 / rate as f64;

        let pair = trace.pair(0);
        let full = pair.tally(SCALES.len() - 1);
        let tally = scale.map(|index| pair.tally(index)).unwrap_or(full);
        let matrix_pair = matrix.map(|filled| {
            trace.pair(filled.saturating_sub(1).min(trace.pair_count() - 1))
        });
        let shown = matrix_pair
            .map(|picked| picked.tally(SCALES.len() - 1))
            .unwrap_or(tally);
        let converted = trace.converted();
        let picked = matrix_pair.unwrap_or(pair);

        let reference = STRANDS[0].bases.as_bytes();
        let close = STRANDS[1].bases.as_bytes();
        let probe = trace.kmers(0).iter().find(|kmer| kmer.at == at);
        let quantile = probe.map(|kmer| kmer.quantile).unwrap_or(0.0);
        let shared_window = probe.is_some_and(|kmer| {
            trace
                .kmers(1)
                .iter()
                .any(|other| other.canonical == kmer.canonical)
        });

        // The bases, one record per base per strand.
        let mut bases = Vec::with_capacity(2 * reference.len());
        for (strand, strand_data) in STRANDS.iter().enumerate() {
            for (pos, base) in strand_data.bases.bytes().enumerate() {
                bases.push(record([
                    ("strand", Var::Num(strand as f64)),
                    ("pos", Var::Num(pos as f64)),
                    ("base", Var::Num(base_code(base))),
                ]));
            }
        }
        // The ticks over the positions the two strands disagree on.
        let diffs: Vec<Record> = reference
            .iter()
            .zip(close)
            .enumerate()
            .filter(|(_, (left, right))| left != right)
            .map(|(pos, _)| record([("pos", Var::Num(pos as f64))]))
            .collect();

        // The twelve letters of the window being cut, both strands.
        let tiles: Vec<Record> = (0..K)
            .map(|slot| {
                let top = reference[at + slot];
                let bottom = close[at + slot];
                record([
                    ("slot", Var::Num(slot as f64)),
                    ("top_base", Var::Num(base_code(top))),
                    ("bottom_base", Var::Num(base_code(bottom))),
                    ("top_letter", Var::Text(char::from(top).to_string())),
                    ("bottom_letter", Var::Text(char::from(bottom).to_string())),
                    ("differs", scene_figure::flag(top != bottom)),
                ])
            })
            .collect();

        // The union cloud, with the row the figure packs it into and whether
        // this tick's threshold keeps it.
        let points: Vec<Record> = trace
            .cloud()
            .iter()
            .enumerate()
            .map(|(index, point)| {
                record([
                    ("quantile", Var::Num(point.quantile)),
                    ("row", Var::Num((index % 5) as f64)),
                    ("side", Var::Num(side_code(point.side))),
                    ("keep", scene_figure::flag(point.quantile < threshold)),
                ])
            })
            .collect();

        // The four converted numbers, each shown once its step has been made.
        let values = [
            converted.jaccard,
            converted.overlap,
            converted.identity,
            converted.distance,
        ];
        let blocks: Vec<Record> = (0..4)
            .map(|index| {
                record([
                    ("index", Var::Num(index as f64)),
                    ("value", Var::Num(values[index])),
                    (
                        "shown",
                        scene_figure::flag(convert.is_some_and(|step| index <= step)),
                    ),
                    ("current", scene_figure::flag(convert == Some(index))),
                    ("name_key", Var::Word(BLOCK_KEYS[index].0.to_owned())),
                    ("note_key", Var::Word(BLOCK_KEYS[index].1.to_owned())),
                ])
            })
            .collect();

        // The three arrows between the blocks; the passed ones are accent.
        let arrows: Vec<Record> = (0..3)
            .map(|index| {
                record([
                    ("index", Var::Num(index as f64)),
                    (
                        "lit",
                        scene_figure::flag(convert.is_some_and(|step| step > index)),
                    ),
                ])
            })
            .collect();

        // The nine matrix cells: three filled cells of the walk plus a zero
        // diagonal that is on the page from the moment the matrix is.
        let filled = matrix.unwrap_or(0);
        let mut cells = Vec::with_capacity(9);
        for row in 0..3 {
            for column in 0..3 {
                let index = pair_index(row, column);
                let cell_filled = index.is_some_and(|slot| slot < filled);
                let value = index
                    .map(|slot| trace.pair(slot).tally(SCALES.len() - 1).distance)
                    .unwrap_or(0.0);
                let ani = index
                    .map(|slot| 100.0 * trace.pair(slot).tally(SCALES.len() - 1).ani)
                    .unwrap_or(0.0);
                cells.push(record([
                    ("row", Var::Num(row as f64)),
                    ("col", Var::Num(column as f64)),
                    ("value", Var::Num(value)),
                    ("ani", Var::Num(ani)),
                    ("filled", scene_figure::flag(cell_filled)),
                    ("diag", scene_figure::flag(row == column)),
                    (
                        "shown",
                        scene_figure::flag(
                            matrix.is_some() && (row == column || cell_filled),
                        ),
                    ),
                ]));
            }
        }

        for (name, holds) in [
            ("ask", tick == 0),
            ("cut", window.is_some()),
            ("sample", scale.is_some()),
            ("convert", convert.is_some()),
            ("matrix", matrix.is_some()),
            ("strips", tick == 0 || window.is_some()),
            ("shared", shared_window),
        ] {
            vars.insert(name.to_owned(), scene_figure::flag(holds));
        }

        for (name, value) in [
            ("k", K as f64),
            ("window", K as f64),
            ("kmers", trace.kmer_count() as f64),
            ("base_count", reference.len() as f64),
            ("differences", diffs.len() as f64),
            ("at", at as f64),
            ("win_base", at as f64),
            ("quantile", quantile),
            ("kept", shown.kept as f64),
            ("shared_count", shown.shared as f64),
            ("jaccard", shown.jaccard),
            ("distance", shown.distance),
            ("overlap", converted.overlap),
            ("identity", converted.identity),
            ("truth", pair.truth),
            ("ani_pct", 100.0 * shown.ani),
            ("rate", rate as f64),
            ("threshold", threshold),
            ("pairs", trace.pair_count() as f64),
        ] {
            scene_figure::num(vars, name, value);
        }

        scene_figure::text(
            vars,
            "word",
            copy::case(
                DIR,
                "cut.word",
                if shared_window { "same" } else { "diff" },
                lang,
            ),
        );
        scene_figure::word(
            vars,
            "read_key",
            if shared_window {
                "readout.same"
            } else {
                "readout.diff"
            },
        );
        scene_figure::word(
            vars,
            "rate_key",
            if rate == 1 { "rate.all" } else { "rate.one" },
        );
        scene_figure::text(
            vars,
            "left",
            copy::case(DIR, "name", STRANDS[picked.left].id, lang),
        );
        scene_figure::text(
            vars,
            "right",
            copy::case(DIR, "name", STRANDS[picked.right].id, lang),
        );
        vars.insert(
            "names".to_owned(),
            Var::Texts(
                STRANDS
                    .iter()
                    .map(|strand| copy::case(DIR, "name", strand.id, lang).to_owned())
                    .collect(),
            ),
        );

        vars.insert("bases".to_owned(), Var::Records(bases));
        vars.insert("diffs".to_owned(), Var::Records(diffs));
        vars.insert("tiles".to_owned(), Var::Records(tiles));
        vars.insert("points".to_owned(), Var::Records(points));
        vars.insert("blocks".to_owned(), Var::Records(blocks));
        vars.insert("arrows".to_owned(), Var::Records(arrows));
        vars.insert("cells".to_owned(), Var::Records(cells));
    }
}

/// The palette picks a base's colour from this number: A, C, G, T.
fn base_code(base: u8) -> f64 {
    match base {
        b'A' => 0.0,
        b'C' => 1.0,
        b'G' => 2.0,
        _ => 3.0,
    }
}

/// The number a point's side travels as: both, left only, right only.
fn side_code(side: Side) -> f64 {
    match side {
        Side::Both => 0.0,
        Side::Left => 1.0,
        Side::Right => 2.0,
    }
}

/// Which matrix cell holds pair `index`.
fn pair_cell(index: usize) -> (usize, usize) {
    [(0, 1), (0, 2), (1, 2)][index.min(2)]
}

/// The pair index of a matrix cell, if it is off the diagonal.
fn pair_index(row: usize, column: usize) -> Option<usize> {
    if row == column {
        return None;
    }
    let (low, high) = if row < column {
        (row, column)
    } else {
        (column, row)
    };
    (0..3).find(|index| pair_cell(*index) == (low, high))
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::figure_check::{labels_of, number_of, rows_of};

    /// The shell's claims: every tick lands in a stage the file has a line
    /// for, every sentence renders, and the drawing compiles.
    #[test]
    fn the_shell_holds() {
        crate::figure_check::audit::<Sketch>();
    }

    fn number(vars: &Vars, name: &str) -> f64 {
        match vars.get(name) {
            Some(Var::Num(value)) => *value,
            other => panic!("`{name}` is {other:?}, not a number"),
        }
    }

    /// The acts, one tick each: ask, a window, the sparse rates, the full set,
    /// the four conversions, then the matrix filling.
    #[test]
    fn each_act_has_its_own_stage() {
        let state = State::at(0);
        assert_eq!(Sketch::stage(&state.trace, 0), Some("ask"));
        assert_eq!(Sketch::stage(&state.trace, 1), Some("cut"));
        assert_eq!(Sketch::stage(&state.trace, 4), Some("sample.sparse"));
        assert_eq!(Sketch::stage(&state.trace, 8), Some("sample.full"));
        assert_eq!(Sketch::stage(&state.trace, 9), Some("convert.1"));
        assert_eq!(Sketch::stage(&state.trace, 12), Some("convert.4"));
        assert_eq!(Sketch::stage(&state.trace, 13), Some("matrix.1"));
        assert_eq!(Sketch::stage(&state.trace, 16), Some("matrix.3"));
    }

    /// The cloud holds one point per distinct k-mer of the pair.
    #[test]
    fn the_cloud_is_every_distinct_kmer() {
        let state = State::at(0);
        let vars = Sketch::bag(&state, 0, Lang::Zh);
        assert_eq!(rows_of(&vars, "points").len(), state.trace.cloud().len());
        assert_eq!(rows_of(&vars, "points").len(), 386);
    }

    /// At rate one the sketch is the full set, so the bag carries the answer
    /// the next act starts from.
    #[test]
    fn the_full_set_carries_the_answer() {
        let state = State::at(0);
        let vars = Sketch::bag(&state, 8, Lang::Zh);
        let converted = state.trace.converted();
        assert!((number(&vars, "jaccard") - converted.jaccard).abs() < 1e-12);
        assert!((number(&vars, "distance") - converted.distance).abs() < 1e-12);
        assert_eq!(number(&vars, "kept"), 386.0);
    }

    /// Raising the threshold only adds points; it never reshuffles them.
    #[test]
    fn a_threshold_only_adds_points() {
        let state = State::at(0);
        let mut previous = 0usize;
        for tick in 4..=8 {
            let vars = Sketch::bag(&state, tick, Lang::Zh);
            let kept = rows_of(&vars, "points")
                .iter()
                .filter(|point| number_of(point, "keep") > 0.0)
                .count();
            assert!(kept >= previous, "tick {tick}: {kept} after {previous}");
            previous = kept;
        }
        assert_eq!(previous, state.trace.cloud().len());
    }

    /// The window's twelve tiles are the twelve bases cut at this tick.
    #[test]
    fn the_tiles_are_the_bases_the_window_cuts() {
        for tick in 1..=WINDOWS.len() {
            let state = State::at(0);
            let vars = Sketch::bag(&state, tick, Lang::Zh);
            let bases = rows_of(&vars, "bases");
            let at = number(&vars, "at") as usize;
            let tiles = rows_of(&vars, "tiles");
            assert_eq!(tiles.len(), K);
            for (slot, tile) in tiles.iter().enumerate() {
                assert_eq!(
                    number_of(tile, "top_base"),
                    number_of(&bases[at + slot], "base"),
                    "tick {tick} slot {slot}"
                );
            }
        }
    }

    /// The statistics panel keeps its four rows on every tick.
    #[test]
    fn the_panel_keeps_four_rows() {
        let state = State::at(0);
        for tick in 0..state.trace.timeline_len() {
            assert_eq!(Sketch::stats(&state, tick, Lang::Zh).len(), 4);
        }
    }

    /// Each act redraws the page: the ask prints the verdict and hides the
    /// window's readout; the cut realises the letters and the readout.
    #[test]
    fn each_act_redraws_the_page() {
        let state = State::at(0);
        let ask = Sketch::still(&state, 0, Lang::Zh);
        let cut = Sketch::still(&state, 1, Lang::Zh);
        assert!(
            crate::figure_check::runs_of(&ask)
                .first()
                .is_some_and(|run| run.size > 0.0)
        );
        assert!(
            crate::figure_check::runs_of(&cut)
                .first()
                .is_some_and(|run| run.size == 0.0)
        );
        let shared = labels_of(&Sketch::still(&state, 1, Lang::Zh));
        let differs = labels_of(&Sketch::still(&state, 2, Lang::Zh));
        assert_ne!(shared, differs, "window 1 breaks the k-mer");
    }

    /// The matrix is symmetric: each filled pair shows in two cells, so one
    /// pair per tick is two cells, and the last tick repeats the third pair.
    #[test]
    fn the_matrix_fills_one_pair_per_tick() {
        let state = State::at(0);
        let filled = |tick: usize| {
            rows_of(&Sketch::bag(&state, tick, Lang::Zh), "cells")
                .iter()
                .filter(|cell| number_of(cell, "filled") > 0.0)
                .count()
        };
        assert_eq!(filled(13), 2);
        assert_eq!(filled(14), 4);
        assert_eq!(filled(15), 6);
        assert_eq!(filled(16), 6);
    }
}
