//! Why the code has three bases and twenty amino acids.
//!
//! Nothing is computed here: the screen walks the argument that, between 1953
//! and 1961, kept arriving at twenty, and then lets one experiment end it. The
//! clock is the step of that argument rather than an algorithm's state, so the
//! timeline is a fixed count of steps. The drawing is one grid whose cells
//! change meaning as the argument turns: candidates, classes, survivors, and
//! finally the real code's own redundancy.

use bevy::prelude::*;

use helixplay_core::codon::Codon;
use helixplay_core::magic::{
    TRIPLETS, comma_free, cyclic_classes, self_looping, sense_codons, upper_bound, words,
};

use crate::cli::Options;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;
use helixsvg::Anchor;

/// Sixty-four plates and one caption under them, with no footer of its own.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Magic,
    name: Phrase::new("密码的由来", "Origin of the code"),
    subtitle: Phrase::new("密码史 · 三次推导一次实验", "Three twenties, one test"),
    tagline: Phrase::new(
        "64 个三联体对应 20 个氨基酸：1953 至 1961 年的理论推导",
        "Sixty-four triplets for twenty acids: the theory of 1953 to 1961",
    ),
    template: PAGE,
    category: crate::scene::Category::GeneticCode,
    aliases: &["magic", "twenty", "history"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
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

const HANDOUT_1: Phrase = Phrase::new(
    "1953 年只确定了两端：DNA 有 4 种碱基，蛋白质有 20 种氨基酸，中间的对应关系是空白。一个碱基 4 种、两个 16 种，都不足以编码 20 种；三个 64 种才够。",
    "In 1953 only the two ends were known: four bases in DNA, twenty amino acids in protein, nothing in between. One base gives 4 combinations and two give 16, neither enough for 20; three give 64, which is.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "DNA 上没有标点，三联体一个挨一个。要让读法唯一，任意两个码字相连时，跨界那三个不能又是码字。AAA、CCC、GGG、UUU 自连即失效；余下 60 个每三个互为移位，分 20 组各取一个。",
    "DNA carries no punctuation; triplets sit side by side. For reading to be unique, no two codewords may be joined so that a triplet across the seam is itself a codeword. AAA, CCC, GGG and UUU fail on themselves; the remaining 60 fall into 20 shift classes, one codeword each.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "三次独立的理论构造都得到 20，看似巧合。但 poly-U 只测出苯丙氨酸，而理论恰好把 UUU 排除掉了。真实密码表几乎用满 64 格：几个码字对应同一氨基酸，错一个碱基常常还是它。",
    "Three independent constructions landed on 20, which looks like no coincidence. But poly-U reads as phenylalanine, and the theory had just excluded UUU. The real table uses nearly all 64: several codons per amino acid, so one wrong base often still gives it.",
);

/// Codon count at this many bases.
const CANDIDATES: Phrase = Phrase::new("候选", "codons");
/// How many codons cannot be used at all.
const DROPPED: Phrase = Phrase::new("剔除", "dropped");
/// Classes of cyclic shifts.
const GROUPS: Phrase = Phrase::new("移位组", "classes");
/// Most codons a comma-free code can hold.
const BOUND: Phrase = Phrase::new("上限", "bound");
/// Sense codons plus the three that stop.
const REAL: Phrase = Phrase::new("实际", "real");
/// Shown before the count that row reports has been reached.
const DASH: &str = "—";

const OPENING: Phrase = Phrase::new(
    "1953：DNA 四个字母，蛋白二十个，中间怎么映射？",
    "1953: four letters in DNA, twenty amino acids in protein, and what maps one to the other?",
);
const THREE_BASES: Phrase = Phrase::new(
    "至少三个碱基：两个只有 16 种，三个有 64 种。",
    "Three bases at least: two give 16, three give 64.",
);
const SELF_LOOP: Phrase = Phrase::new(
    "AAA、CCC、GGG、UUU 自己拼自己，读不出边界，先扔掉。",
    "AAA, CCC, GGG and UUU repeat themselves, so they go first.",
);
const SHIFT_GROUPS: Phrase = Phrase::new(
    "剩下 60 个，每三个互为移位，同一次读法里只能用一个。",
    "The other 60 pair into classes of three shifts; one per class.",
);
const ONE_EACH: Phrase = Phrase::new(
    "20 组各留一个，上限就是 20 —— Golomb 证明能取满。",
    "One per class, so 20 at most - and Golomb showed 20 is reached.",
);
const POLY_U: Phrase = Phrase::new(
    "poly-U 测出苯丙氨酸，而 UUU 刚被理论排除：理论出局",
    "poly-U translated to phenylalanine, and the theory had just ruled out UUU: the theory was out",
);
const LONER_NOTE: Phrase = Phrase::new(
    "周期 1：移位还是它自己，读不出边界",
    "Period one: every shift is itself, so no boundary",
);
const SETTLED: Phrase = Phrase::new(
    "真实密码几乎用满 64 格，用同义密码子换取容错",
    "The real code uses nearly all 64 triplets, buying error tolerance with synonymous codons",
);

/// The loner that the experiment says is phenylalanine: `UUU`.
const PHE_LONER: usize = 3;

/// Where the grid sits for the current window.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    /// Size of one cell.
    pub cell: Vec2,
    /// Horizontal step between columns.
    pub col: f32,
    /// Vertical step between rows.
    pub row: f32,
    /// Centre of class 0, shift 0.
    pub origin: Vec2,
    /// Centre of the first of the four loner cells.
    pub loner: Vec2,
    /// Font size of a codon.
    pub word: f32,
    /// Font size of the residue line under it.
    pub residue: f32,
}

impl Default for Layout {
    fn default() -> Self {
        Self::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE))
    }
}

/// Room kept clear at the left and right edges.
const SIDE: f32 = 80.0;
/// Widest one column gets; twenty of them never stretch past this.
const COL_MAX: f32 = 70.0;
/// Vertical step between rows.
const ROW_STEP: f32 = 100.0;
/// Gap between a cell's edge and its neighbours.
const GAP: f32 = 7.0;
/// Height kept under the loner row for its caption.
const CAPTION: f32 = 30.0;
/// Space between the last row and the loner row.
const LONER_GAP: f32 = 36.0;

impl Layout {
    /// Fits the grid into the canvas and centres the whole picture in it.
    ///
    /// The plate grid plus the row of loners plus the caption under them is one
    /// picture: it is measured, then centred, rather than hung off a gutter the
    /// scene picked alone. There is no footer line on this screen, so the
    /// canvas is the whole room.
    pub fn compute(frame: &Frame) -> Self {
        let canvas = frame.main;
        let width = (canvas.width() - 2.0 * SIDE).max(400.0);
        let col = (width / CLASSES as f32).min(COL_MAX);
        let cell = Vec2::new(col - GAP, ROW_STEP - 12.0);
        let block = SHIFTS as f32 * ROW_STEP + LONER_GAP + cell.y + CAPTION;
        let top = canvas.center().y + block * 0.5;
        let origin = Vec2::new(
            canvas.center().x - (CLASSES as f32 * col) * 0.5 + col * 0.5,
            top - cell.y * 0.5,
        );
        // Four loners centre themselves under the whole grid.
        let loner = Vec2::new(
            canvas.center().x - 1.5 * col,
            top - SHIFTS as f32 * ROW_STEP - LONER_GAP - cell.y * 0.5,
        );
        Self {
            cell,
            col,
            row: ROW_STEP,
            origin,
            loner,
            word: (cell.x * 0.29).clamp(13.0, 20.0),
            residue: (cell.x * 0.21).clamp(9.0, 14.0),
        }
    }

    /// Centre of a cell's codon line: centred while the cell is alone, lifted
    /// once the residue line joins it.
    pub fn word_offset(&self, settled: bool) -> f32 {
        if settled { self.cell.y * 0.14 } else { 0.0 }
    }

    /// Centre of one cell.
    pub fn at(&self, cell: Cell) -> Vec2 {
        match cell {
            Cell::Group { class, shift } => {
                self.origin - Vec2::new(0.0, shift as f32 * self.row)
                    + Vec2::X * (class as f32 * self.col)
            }
            Cell::Loner { index } => self.loner + Vec2::X * (index as f32 * self.col),
        }
    }

    /// Where the caption under the loner row sits.
    pub fn caption_y(&self) -> f32 {
        self.loner.y - self.cell.y * 0.5 - 18.0
    }

    /// Box that holds one whole class, drawn as a brace around its three cells.
    pub fn class_box(&self, class: usize) -> (Vec2, Vec2) {
        let top = self.origin.y + self.cell.y * 0.5;
        let bottom =
            self.origin.y - (SHIFTS as f32 - 1.0) * self.row - self.cell.y * 0.5;
        let center = Vec2::new(
            self.origin.x + class as f32 * self.col,
            (top + bottom) * 0.5,
        );
        (center, Vec2::new(self.cell.x + 6.0, top - bottom + 6.0))
    }
}

/// Which cell of the grid a label belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    /// Codon `shift` of cyclic class `class`.
    Group {
        /// Class index, in [`cyclic_classes`] order.
        class: usize,
        /// Reading frame: `0` is the class's own codon.
        shift: usize,
    },
    /// One of the four codons that spell themselves again.
    Loner {
        /// Index into the four.
        index: usize,
    },
}

/// The filled rectangle behind a codon.
#[derive(Component)]
pub struct Plate {
    /// Cell this plate belongs to.
    pub cell: Cell,
}

/// A text line inside a cell.
#[derive(Component)]
pub enum Part {
    /// The codon itself.
    Word {
        /// Cell it sits in.
        cell: Cell,
    },
    /// The residue it really codes for, shown once the code is settled.
    Residue {
        /// Cell it sits in.
        cell: Cell,
    },
}

/// Everything the scene needs to draw and to colour.
pub struct State {
    classes: Vec<[Codon; 3]>,
    loners: [Codon; 4],
    chosen: Vec<Codon>,
    layout: Layout,
    revision: u64,
}

impl State {
    /// Builds the grid data once; the argument itself is fixed.
    pub fn new(_options: &Options) -> Self {
        Self {
            classes: cyclic_classes(),
            loners: self_looping(),
            chosen: comma_free(),
            layout: Layout::default(),
            revision: 0,
        }
    }

    /// The codon a cell holds.
    pub fn codon(&self, cell: Cell) -> Codon {
        match cell {
            Cell::Group { class, shift } => self.classes[class][shift],
            Cell::Loner { index } => self.loners[index],
        }
    }

    /// True when `codon` is one of the twenty survivors.
    fn chosen(&self, codon: Codon) -> bool {
        self.chosen.contains(&codon)
    }

    /// Fill behind a cell at `tick`.
    fn fill(&self, cell: Cell, tick: usize) -> Color {
        let lift = |to: Color, share: f32| theme::mix(theme::BG, to, share);
        if tick >= FIRST_TABLE {
            let acid = self.codon(cell).amino();
            return lift(theme::group_color(acid.group(), acid.index()), 0.45);
        }
        match cell {
            Cell::Loner { index } => {
                if tick == FIRST_TEST && index == PHE_LONER {
                    return lift(theme::MISS, 0.55);
                }
                if tick == 0 {
                    lift(theme::NEUTRAL, 0.55)
                } else {
                    lift(theme::MISS, 0.12)
                }
            }
            Cell::Group { .. } => {
                if tick == 0 {
                    return lift(theme::NEUTRAL, 0.55);
                }
                if tick >= 4 {
                    return if self.chosen(self.codon(cell)) {
                        lift(theme::ACCENT, 0.42)
                    } else {
                        lift(theme::MISS, 0.10)
                    };
                }
                lift(theme::TEXT_DIM, 0.28)
            }
        }
    }

    /// Colour of a cell's text at `tick`; dim once the cell is out of play.
    fn ink(&self, cell: Cell, tick: usize) -> Color {
        if tick == 0 {
            return theme::TEXT_DIM;
        }
        if tick >= FIRST_TABLE {
            return theme::TEXT;
        }
        let out = match cell {
            Cell::Loner { index } => {
                tick >= 2 && !(tick == FIRST_TEST && index == PHE_LONER)
            }
            Cell::Group { .. } => tick >= 4 && !self.chosen(self.codon(cell)),
        };
        if out { theme::TEXT_DIM } else { theme::TEXT }
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Magic
    }

    fn speed(&self) -> f32 {
        // One state is one more letter in a sentence, not one more cell: two
        // seconds each, because the line arrives at the same time as the count.
        0.5
    }

    fn timeline_len(&self) -> usize {
        STEPS
    }

    fn phase(&self, tick: usize) -> Phase {
        if tick >= FIRST_TEST {
            Phase::Test
        } else {
            Phase::Count
        }
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let row = |phrase: Phrase, reached: bool, value: usize| {
            if reached {
                format!("{} {}", phrase.get(lang), value)
            } else {
                format!("{} {DASH}", phrase.get(lang))
            }
        };
        let sense = sense_codons();
        let settled = if tick >= FIRST_TABLE {
            format!("{} {} + {}", REAL.get(lang), sense, TRIPLETS - sense)
        } else {
            format!("{} {DASH}", REAL.get(lang))
        };
        vec![
            row(CANDIDATES, tick >= 1, words(3)),
            row(DROPPED, tick >= 2, self.loners.len()),
            row(GROUPS, tick >= 3, self.classes.len()),
            row(BOUND, tick >= 4, upper_bound()),
            settled,
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let line = match tick {
            0 => OPENING,
            1 => THREE_BASES,
            2 => SELF_LOOP,
            3 => SHIFT_GROUPS,
            4 => ONE_EACH,
            FIRST_TEST => POLY_U,
            _ => SETTLED,
        };
        line.get(lang).to_owned()
    }

    fn example_name(&self, _lang: Lang) -> String {
        String::new()
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    fn next_example(&mut self) {}

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.layout = Layout::compute(&Frame::of(ctx.window, PAGE));
        render(ctx, self.layout, &self.classes, &self.loners);
        self.revision += 1;
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Spawns the plates, their two text lines and the caption under the loner row.
fn render(
    ctx: &mut BuildCtx,
    layout: Layout,
    classes: &[[Codon; 3]],
    loners: &[Codon; 4],
) {
    for (class, group) in classes.iter().enumerate() {
        for (shift, codon) in group.iter().enumerate() {
            spawn(ctx, layout, Cell::Group { class, shift }, &codon.rna());
        }
    }
    for (index, codon) in loners.iter().enumerate() {
        spawn(ctx, layout, Cell::Loner { index }, &codon.rna());
    }
    // One line, centred under the row it describes, so it keeps the row's
    // centre rather than the frame's left edge.
    Run::new(LONER_NOTE.get(ctx.lang), Face::Ui, 14.0, theme::TEXT_DIM).draw(
        ctx,
        Vec2::new(
            layout.loner.x + 1.5 * layout.col,
            textgfx::baseline_of_middle(layout.caption_y(), Face::Ui, 14.0),
        ),
        Anchor::Center,
        ViewMarker::Magic,
    );
}

/// One plate, its codon and its empty residue line.
fn spawn(ctx: &mut BuildCtx, layout: Layout, cell: Cell, label: &str) {
    let at = layout.at(cell);
    ctx.commands.spawn((
        Sprite::from_color(theme::NEUTRAL, layout.cell),
        Transform::from_xyz(at.x, at.y, 0.0),
        Plate { cell },
        ViewMarker::Magic,
    ));
    Run::new(label, Face::Mono, layout.word, theme::TEXT).draw(
        ctx,
        Vec2::new(
            at.x,
            textgfx::baseline_of_middle(
                at.y + layout.cell.y * 0.14,
                Face::Mono,
                layout.word,
            ),
        ),
        Anchor::Center,
        (Part::Word { cell }, ViewMarker::Magic),
    );
    Run::new("", Face::Mono, layout.residue, theme::TEXT_SECONDARY).draw(
        ctx,
        Vec2::new(
            at.x,
            textgfx::baseline_of_middle(
                at.y - layout.cell.y * 0.20,
                Face::Mono,
                layout.residue,
            ),
        ),
        Anchor::Center,
        (Part::Residue { cell }, ViewMarker::Magic),
    );
}

/// Repaints the grid and braces the classes.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    mut gizmos: Gizmos,
    mut plates: Query<(&Plate, &mut Sprite)>,
    mut parts: Query<(&Part, &mut Text2d, &mut TextColor, &mut Transform)>,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let tick = playback.tick().min(STEPS - 1);

    for (plate, mut sprite) in &mut plates {
        sprite.color = state.fill(plate.cell, tick);
    }
    for (part, mut text, mut color, mut transform) in &mut parts {
        let (cell, settled) = match part {
            Part::Word { cell } => (*cell, false),
            Part::Residue { cell } => (*cell, true),
        };
        if !settled {
            // Alone in the cell the codon sits centred; with a residue line
            // under it the pair splits the height.
            let middle =
                state.layout.at(cell).y + state.layout.word_offset(tick >= FIRST_TABLE);
            textgfx::place(
                &mut transform,
                &text.0,
                Face::Mono,
                Vec2::new(
                    state.layout.at(cell).x,
                    textgfx::baseline_of_middle(middle, Face::Mono, state.layout.word),
                ),
                Anchor::Center,
                state.layout.word,
            );
        }
        if settled {
            let label = if tick >= FIRST_TABLE {
                state.codon(cell).amino().triplet().to_owned()
            } else {
                String::new()
            };
            if text.0 != label {
                text.0 = label;
            }
        }
        *color = TextColor(state.ink(cell, tick));
    }

    // The braces appear with the classes and stay: "one per class" is the
    // argument, and the argument does not stop once the count is reached.
    if tick >= 3 {
        for class in 0..state.classes.len() {
            let (center, size) = state.layout.class_box(class);
            gizmos.rect_2d(center, size, theme::mix(theme::BG, theme::ACCENT, 0.78));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout() -> Layout {
        Layout::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE))
    }

    #[test]
    fn every_cell_gets_its_own_place() {
        let layout = layout();
        let mut seen = Vec::new();
        for class in 0..CLASSES {
            for shift in 0..SHIFTS {
                seen.push(layout.at(Cell::Group { class, shift }));
            }
        }
        for index in 0..4 {
            seen.push(layout.at(Cell::Loner { index }));
        }
        assert_eq!(seen.len(), 64);
        for (index, point) in seen.iter().enumerate() {
            assert!(
                !seen[index + 1..].contains(point),
                "two cells share {point:?}"
            );
        }
    }

    #[test]
    fn the_grid_stays_inside_the_window() {
        let layout = layout();
        let half = layout.cell * 0.5;
        let left = layout.at(Cell::Group { class: 0, shift: 0 }).x - half.x;
        let right = layout
            .at(Cell::Group {
                class: CLASSES - 1,
                shift: 0,
            })
            .x
            + half.x;
        let top = layout.at(Cell::Group { class: 0, shift: 0 }).y + half.y;
        let bottom = layout.at(Cell::Loner { index: 0 }).y - half.y;
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        assert!(left >= frame.main.min.x, "{left}");
        assert!(right <= frame.main.max.x, "{right}");
        assert!(top <= frame.main.max.y, "{top}");
        assert!(bottom >= frame.main.min.y, "{bottom}");
        // The grid, the loner row and the caption are centred as one picture.
        assert!((left + right).abs() < 1.0, "off centre: {left} {right}");
        assert!(layout.caption_y() > frame.main.min.y);
    }

    #[test]
    fn a_class_box_holds_exactly_its_three_cells() {
        let layout = layout();
        let (center, size) = layout.class_box(7);
        for shift in 0..SHIFTS {
            let at = layout.at(Cell::Group { class: 7, shift });
            assert!((at.x - center.x).abs() < 0.01);
            assert!(at.y <= center.y + size.y * 0.5);
            assert!(at.y >= center.y - size.y * 0.5);
        }
        // A neighbouring class is outside it.
        let other = layout.at(Cell::Group { class: 8, shift: 0 });
        assert!((other.x - center.x).abs() > size.x * 0.5);
    }

    #[test]
    fn the_steps_are_ordered_and_the_phases_split_them() {
        let state = State::new(&Options::default());
        assert_eq!(state.timeline_len(), STEPS);
        for tick in 0..STEPS {
            let phase = state.phase(tick);
            assert_eq!(phase == Phase::Test, tick >= FIRST_TEST);
            assert!(!state.narration(tick, Lang::Zh).is_empty());
            assert!(!state.narration(tick, Lang::En).is_empty());
        }
    }

    #[test]
    fn the_loner_row_is_the_four_that_repeat() {
        let state = State::new(&Options::default());
        for index in 0..4 {
            let codon = state.codon(Cell::Loner { index });
            assert_eq!(codon.first, codon.second);
            assert_eq!(codon.second, codon.third);
        }
        assert_eq!(state.codon(Cell::Loner { index: PHE_LONER }).rna(), "UUU");
    }

    #[test]
    fn the_survivors_are_drawn_from_every_class() {
        let state = State::new(&Options::default());
        assert_eq!(state.chosen.len(), CLASSES);
        for class in 0..CLASSES {
            let members = (0..SHIFTS)
                .filter(|shift| {
                    state.chosen(state.codon(Cell::Group {
                        class,
                        shift: *shift,
                    }))
                })
                .count();
            assert_eq!(members, 1, "class {class}");
        }
    }
}
