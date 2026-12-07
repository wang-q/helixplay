//! Why the code has three bases and twenty amino acids.
//!
//! Nothing is computed here: the screen walks the argument that, between 1953
//! and 1961, kept arriving at twenty, and then lets one experiment end it. The
//! clock is the step of that argument rather than an algorithm's state, so the
//! timeline is a fixed count of steps. The drawing is one grid whose cells
//! change meaning as the argument turns: candidates, classes, survivors, and
//! finally the real code's own redundancy.
//!
//! The grid is the same 64 triplets on every tick — what changes is each cell's
//! fill, its ink and whether the residue line under it has a word yet. So the
//! screen hands the figure one record per cell and nothing else: `figure.hxs`
//! owns where a cell sits, how wide a column is, and where the four self-looping
//! triplets stand.

use helixplay_core::codon::Codon;
use helixplay_core::magic::{
    TRIPLETS, comma_free, cyclic_classes, self_looping, sense_codons, upper_bound, words,
};
use helixsvg::{Record, Var, Vars};

use crate::copy;
use crate::ink;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{Category, Meta, Scene, ViewMarker};
use crate::scene_specimen::One;
use crate::scene_story::{Model, Story};
use crate::theme;

/// Three bands of the argument on one grid, nothing in a rail: one picture
/// across the canvas.
const PAGE: Template = Template::Figure;

/// Where this screen's words and its drawing live.
const DIR: &str = "magic";

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Magic,
    name: Phrase::asset(DIR, "name"),
    subtitle: Phrase::asset(DIR, "subtitle"),
    tagline: Phrase::asset(DIR, "tagline"),
    template: PAGE,
    category: Category::GeneticCode,
    aliases: &["magic", "twenty", "history"],
    // Empty: `handout.1`.. in the copy file, read by `Scene::handout`.
    handout: &[],
};

/// Steps of the argument, in playback order.
pub const STEPS: usize = 7;
/// First step that belongs to the experiment rather than the counting.
pub const FIRST_TEST: usize = 5;
/// First step that shows the real code's own grouping.
pub const FIRST_TABLE: usize = 6;

/// How many classes of cyclic shifts the screen lays out.
pub const CLASSES: usize = 20;
/// Codons per class.
pub const SHIFTS: usize = 3;

/// The loner that the experiment says is phenylalanine: `UUU`.
const PHE_LONER: usize = 3;

/// The run: the grid the argument is about.
///
/// Seven steps of counting do not produce a result the way a walk does — what
/// they produce is *which cells are still in play*. So the trace is three
/// tables: twenty classes of three shifts, four codons that spell themselves,
/// and the twenty survivors, one from each class.
pub struct Grid {
    classes: Vec<[Codon; 3]>,
    loners: [Codon; 4],
    chosen: Vec<Codon>,
}

impl Grid {
    /// True when `codon` is one of the twenty survivors.
    fn chosen(&self, codon: Codon) -> bool {
        self.chosen.contains(&codon)
    }
}

/// 密码的由来：七步论证，一张 64 格的网格。
pub struct Magic;

/// What a screen hands the shell.
pub type State = Story<Magic>;

/// Which of the two rows a cell belongs to.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// Codon `shift` of cyclic class `slot`.
    Group,
    /// One of the four that spell themselves again.
    Loner,
}

impl Model for Magic {
    type Trace = Grid;
    type Example = One;
    type Plan = Frame;

    const SCENE: Scene = Scene::Magic;
    const TEMPLATE: Template = PAGE;
    const FIGURE: Option<(&'static str, ViewMarker)> = Some((DIR, ViewMarker::Magic));
    const ASSETS: Option<&'static str> = Some(DIR);
    /// One state is one more letter in a sentence, not one more cell: two
    /// seconds each, because the line arrives at the same time as the count.
    const SPEED: f32 = 0.5;

    fn trace(_example: &'static One) -> Grid {
        Grid {
            classes: cyclic_classes(),
            loners: self_looping(),
            chosen: comma_free(),
        }
    }

    fn plan(frame: &Frame, _example: &One, _trace: &Grid) -> Frame {
        *frame
    }

    fn timeline_len(_trace: &Grid) -> usize {
        STEPS
    }

    fn stage(_trace: &Grid, tick: usize) -> Option<&'static str> {
        Some(match tick {
            0 => "count.0",
            1 => "count.1",
            2 => "count.2",
            3 => "count.3",
            4 => "count.4",
            FIRST_TEST => "test.polyu",
            _ => "test.settled",
        })
    }

    /// Numbers the sentences spell and the cells are coloured by.
    ///
    /// The figure gets one record per cell — its codon, its residue, its fill,
    /// its ink, and whether the residue line has arrived — and no coordinate:
    /// where a cell sits is `figure.hxs`'s arithmetic.
    fn facts(story: &Story<Self>, tick: usize, lang: Lang, vars: &mut Vars) {
        let grid = &story.trace;

        // The grid's shape: twenty columns, three rows. The figure derives its
        // column width and row pitch from these two, so a narrower window makes
        // the cells smaller rather than pushing the last column off the page.
        crate::scene_figure::num(vars, "classes", CLASSES as f64);
        crate::scene_figure::num(vars, "shifts", SHIFTS as f64);

        // The card's five numbers. Which of them has arrived is the scene's
        // `stats`, below; the numbers themselves are the same on every tick.
        crate::scene_figure::num(vars, "candidates", words(3) as f64);
        crate::scene_figure::num(vars, "dropped", grid.loners.len() as f64);
        crate::scene_figure::num(vars, "bound", upper_bound() as f64);
        let sense = sense_codons();
        crate::scene_figure::num(vars, "sense", sense as f64);
        crate::scene_figure::num(vars, "stop", (TRIPLETS - sense) as f64);

        // The one sentence the picture carries: why the four stand alone.
        let note = copy::say(DIR, "note", lang, vars);
        crate::scene_figure::text(vars, "note", &note);

        // Sixty cells, one record each: the twenty classes the argument counts.
        let mut cells = Vec::with_capacity(CLASSES * SHIFTS);
        for (class, group) in grid.classes.iter().enumerate() {
            for (shift, codon) in group.iter().enumerate() {
                cells.push(cell(grid, *codon, Kind::Group, class, shift, tick, "class"));
            }
        }
        vars.insert("cells".to_owned(), Var::Records(cells));

        // The four self-looping triplets: the row that a comma-free code cannot
        // hold, kept on screen because the experiment lands on one of them.
        let mut loners = Vec::with_capacity(4);
        for (index, codon) in grid.loners.iter().enumerate() {
            loners.push(cell(grid, *codon, Kind::Loner, index, 0, tick, "slot"));
        }
        vars.insert("loners".to_owned(), Var::Records(loners));

        // The braces appear with the classes and stay: "one per class" is the
        // argument, and it does not stop once the count is reached. Before the
        // third step this is a list of zero — the statements vanish.
        let braces: Vec<Record> = if tick >= 3 {
            (0..CLASSES)
                .map(|class| {
                    let mut record = Record::new();
                    record.insert("class".to_owned(), Var::Num(class as f64));
                    record
                })
                .collect()
        } else {
            Vec::new()
        };
        vars.insert("braces".to_owned(), Var::Records(braces));

        // The braces are drawn in the accent mixed most of the way into the
        // background. Mixing is sRGB arithmetic, so it happens here and the
        // figure takes the result as one colour.
        vars.insert(
            "brace_ink".to_owned(),
            Var::Word(ink::hex(theme::mix(theme::BG, theme::ACCENT, 0.78))),
        );
    }

    /// The card, five rows, each arriving on its own step.
    ///
    /// The rows are the copy file's (`stat.rows`), and each has two spellings —
    /// `early` (a dash) and `late` (the number). Which one is said is this
    /// screen's arithmetic; the words are the file's.
    fn stats(story: &Story<Self>, tick: usize, lang: Lang) -> Vec<String> {
        let mut vars = Vars::new();
        Self::facts(story, tick, lang, &mut vars);
        copy::items(DIR, "stat.rows")
            .into_iter()
            .map(|key| {
                let reached = match key {
                    "stat.candidates" => tick >= 1,
                    "stat.dropped" => tick >= 2,
                    "stat.groups" => tick >= 3,
                    "stat.bound" => tick >= 4,
                    _ => tick >= FIRST_TABLE,
                };
                copy::say_case(
                    DIR,
                    key,
                    if reached { "late" } else { "early" },
                    lang,
                    &vars,
                )
            })
            .collect()
    }
}

/// One cell as the figure reads it: its place in the grid and this tick's look.
fn cell(
    grid: &Grid,
    codon: Codon,
    kind: Kind,
    slot: usize,
    shift: usize,
    tick: usize,
    place: &str,
) -> Record {
    let chosen = grid.chosen(codon);
    let mut record = Record::new();
    // The first row's cells are addressed by `class`, the loner row by `slot`:
    // the two rows are the same shape with different names for their column.
    record.insert(place.to_owned(), Var::Num(slot as f64));
    record.insert("shift".to_owned(), Var::Num(shift as f64));
    record.insert("word".to_owned(), Var::Text(codon.rna()));
    record.insert(
        "residue".to_owned(),
        Var::Text(match tick >= FIRST_TABLE {
            true => codon.amino().triplet().to_owned(),
            false => String::new(),
        }),
    );
    record.insert(
        "settled".to_owned(),
        Var::Num(if tick >= FIRST_TABLE { 1.0 } else { 0.0 }),
    );
    record.insert(
        "fill".to_owned(),
        Var::Word(ink::hex(fill(codon, kind, slot, chosen, tick))),
    );
    record.insert(
        "ink".to_owned(),
        Var::Word(ink_name(kind, slot, chosen, tick).to_owned()),
    );
    record
}

/// The colour behind a cell at `tick`.
///
/// Mixed here rather than in the figure because the mix is sRGB arithmetic and
/// the figure's mesh blends in linear space: the two would not give the same
/// pixel (`LESSONS.md` §193).
fn fill(
    codon: Codon,
    kind: Kind,
    slot: usize,
    chosen: bool,
    tick: usize,
) -> bevy::prelude::Color {
    let lift = |to: bevy::prelude::Color, share: f32| theme::mix(theme::BG, to, share);
    // The settled code: each cell in its amino acid's family colour.
    if tick >= FIRST_TABLE {
        let acid = codon.amino();
        return lift(theme::group_color(acid.group(), acid.index()), 0.45);
    }
    match kind {
        Kind::Loner => {
            if tick == FIRST_TEST && slot == PHE_LONER {
                return lift(theme::MISS, 0.55);
            }
            if tick == 0 {
                lift(theme::NEUTRAL, 0.55)
            } else {
                lift(theme::MISS, 0.12)
            }
        }
        Kind::Group => {
            if tick == 0 {
                return lift(theme::NEUTRAL, 0.55);
            }
            if tick >= 4 {
                return if chosen {
                    lift(theme::ACCENT, 0.42)
                } else {
                    lift(theme::MISS, 0.10)
                };
            }
            lift(theme::TEXT_DIM, 0.28)
        }
    }
}

/// Which ink a cell's words are drawn in: the quiet one once it is out of play.
fn ink_name(kind: Kind, slot: usize, chosen: bool, tick: usize) -> &'static str {
    if tick == 0 {
        return "text_dim";
    }
    if tick >= FIRST_TABLE {
        return "text";
    }
    let out = match kind {
        Kind::Loner => tick >= 2 && !(tick == FIRST_TEST && slot == PHE_LONER),
        Kind::Group => tick >= 4 && !chosen,
    };
    if out { "text_dim" } else { "text" }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Options;
    use crate::scene::{Driver, Phase};
    use bevy::prelude::Vec2;

    fn state() -> State {
        State::new(&Options::default())
    }

    fn figure(tick: usize) -> helixsvg::Figure {
        let state = state();
        crate::scene_figure::compile(DIR, &Magic::vars(&state, tick, Lang::Zh))
    }

    fn rects(figure: &helixsvg::Figure) -> Vec<(Vec2, Vec2)> {
        figure
            .items
            .iter()
            .filter_map(|item| match item {
                helixsvg::Item::Rect { min, max, .. } => {
                    Some((Vec2::new(min.x, min.y), Vec2::new(max.x, max.y)))
                }
                _ => None,
            })
            .collect()
    }

    /// Sixty cells and four loners, no two of them on the same spot.
    ///
    /// The grid is one picture: the cells are placed by the file's own `let`s
    /// from the class and shift each record carries.
    #[test]
    fn every_cell_gets_its_own_place() {
        let boxes = rects(&figure(0));
        assert_eq!(boxes.len(), CLASSES * SHIFTS + 4);
        for (index, (a_min, a_max)) in boxes.iter().enumerate() {
            for (b_min, b_max) in &boxes[index + 1..] {
                let apart = a_max.x <= b_min.x
                    || b_max.x <= a_min.x
                    || a_max.y <= b_min.y
                    || b_max.y <= a_min.y;
                assert!(apart, "two cells overlap: {a_min:?}..{a_max:?}");
            }
        }
    }

    /// The whole picture is inside the page, and the grid is centred in it.
    #[test]
    fn the_grid_stays_inside_the_window() {
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let boxes = rects(&figure(0));
        let mut left = f32::INFINITY;
        let mut right = f32::NEG_INFINITY;
        for (min, max) in &boxes {
            assert!(min.x >= frame.main.min.x - 1.0, "{min:?}");
            assert!(max.x <= frame.main.max.x + 1.0, "{max:?}");
            assert!(min.y >= frame.main.min.y - 1.0, "{min:?}");
            assert!(max.y <= frame.main.max.y + 1.0, "{max:?}");
            left = left.min(min.x);
            right = right.max(max.x);
        }
        let middle = (frame.main.min.x + frame.main.max.x) * 0.5;
        assert!(
            ((left + right) * 0.5 - middle).abs() < 1.0,
            "{left} {right}"
        );
    }

    /// A brace holds exactly its own three cells and nothing of its neighbour.
    #[test]
    fn a_class_box_holds_exactly_its_three_cells() {
        let figure = figure(3);
        let boxes = rects(&figure);
        assert_eq!(boxes.len(), CLASSES * SHIFTS + 4 + CLASSES);
        let cells = &boxes[..CLASSES * SHIFTS];
        let braces = &boxes[CLASSES * SHIFTS + 4..];
        let (min, max) = braces[7];
        let held = cells
            .iter()
            .filter(|(cell_min, cell_max)| {
                cell_min.x >= min.x
                    && cell_max.x <= max.x
                    && cell_min.y >= min.y
                    && cell_max.y <= max.y
            })
            .count();
        assert_eq!(held, SHIFTS, "class 7 holds its three shifts");
    }

    #[test]
    fn the_steps_are_ordered_and_the_phases_split_them() {
        let state = state();
        assert_eq!(state.timeline_len(), STEPS);
        for tick in 0..STEPS {
            let phase = Magic::phase(&state.trace, tick);
            assert_eq!(phase == Phase::Test, tick >= FIRST_TEST);
            assert!(!state.narration(tick, Lang::Zh).is_empty());
            assert!(!state.narration(tick, Lang::En).is_empty());
            assert_eq!(state.stats(tick, Lang::Zh).len(), 5);
        }
    }

    #[test]
    fn the_loner_row_is_the_four_that_repeat() {
        let state = state();
        for codon in &state.trace.loners {
            assert_eq!(codon.first, codon.second);
            assert_eq!(codon.second, codon.third);
        }
        assert_eq!(state.trace.loners[PHE_LONER].rna(), "UUU");
    }

    #[test]
    fn the_survivors_are_drawn_from_every_class() {
        let state = state();
        assert_eq!(state.trace.chosen.len(), CLASSES);
        for (class, group) in state.trace.classes.iter().enumerate() {
            let members = group
                .iter()
                .filter(|codon| state.trace.chosen(**codon))
                .count();
            assert_eq!(members, 1, "class {class}");
        }
    }

    /// The card says a dash until the count reaches that row, then the number.
    #[test]
    fn a_card_row_says_a_dash_until_it_is_counted() {
        let state = state();
        assert!(state.stats(0, Lang::Zh)[0].contains('—'));
        assert!(!state.stats(1, Lang::Zh)[0].contains('—'));
        assert!(state.stats(1, Lang::Zh)[1].contains('—'));
        assert!(!state.stats(FIRST_TABLE, Lang::Zh)[4].contains('—'));
    }
}
