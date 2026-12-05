//! Six reading frames: one strand, read three ways, in both directions.
//!
//! Nothing in DNA says where a codon starts, so the same letters give six
//! different proteins depending on the first base and the strand. The screen
//! stacks the six rows on one column axis — the letters underneath each other
//! are the same letters, only the cuts move — and all six rows are there at
//! once, because the comparison is the point: five of them are fragments and
//! one runs from a start codon to a stop. Opening them one per tick only
//! delayed the comparison.

use bevy::prelude::*;
use helixplay_core::codon::{Base, Codon};
use helixplay_core::frames::{self, FRAMES, Frame, FramesTrace};
use helixsvg::Anchor;

use crate::cli::Options;
use crate::layout::{Frame as PageFrame, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{BuildCtx, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// Six rows of letters, one picture across the canvas.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Frames,
    name: Phrase::new("六种读框", "Six reading frames"),
    subtitle: Phrase::new("读框 · 同一段 DNA 六种读法", "Frames · six ways to read"),
    tagline: Phrase::new(
        "挪一个碱基，读出来的蛋白全变",
        "Move one base and the protein is gone",
    ),
    template: PAGE,
    category: crate::scene::Category::GeneticCode,
    aliases: &["frames", "frame", "orf", "reading"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

const HANDOUT_1: Phrase = Phrase::new(
    "上一节只说明一个三联体编码什么，未说明从哪里开始切分。DNA 没有标点：同一条链从第 1、2、3 个碱基起都可读，反向链另有三种，共六种读框。",
    "The previous screen said what a triplet encodes, not where the reading starts. DNA has no punctuation: one strand can be read from base 1, 2 or 3, the reverse strand adds three more, and that is six frames.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "六行上下对齐，同一列是同一个碱基：变化的是切分位置，不是字母。多数读框很快遇到终止密码子，或根本没有起始密码子，读出的是一串短肽而非完整蛋白。",
    "The six rows are aligned so a column is one base: what changes is the cut, not the letters. Most frames hit a stop codon quickly or have no start at all, and yield a short peptide rather than a protein.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "暖色圈出的一行从起始密码子读到终止密码子；其余读框中，有的在第 4 个密码子即遇 TGA，有的连 ATG 也没有。把同一段序列改写为反向链（按 E 切换样例），圈出的行会移到另一处。",
    "The warm row runs from a start codon to a stop; other frames hit TGA by the fourth codon, or have no ATG at all. Rewrite the same stretch as the reverse strand, the second example, and the marked row moves.",
);

/// The last tick, when one frame wins.
const ANSWER_ONE: Phrase = Phrase::new(
    "只有这一框读得通，其余五框都是碎片——这就是读框。",
    "Only this one reads through; the other five are fragments - that is the reading frame.",
);
/// The last tick, when several frames have a stretch.
const ANSWER_MANY: Phrase = Phrase::new(
    "有几框都有起始密码子，最长的那一框才是基因。",
    "Several frames meet a start; the longest one is the gene.",
);
/// No frame in this sequence reads from a start to a stop.
const NO_FRAME: Phrase = Phrase::new(
    "六框都读不通：没有一框从起始读到终止",
    "no frame runs from a start to a stop",
);
/// A frame that runs out of sequence before any stop.
const OPEN_END: Phrase =
    Phrase::new("读到末尾也没遇到终止", "no stop before the row ends");
/// A frame whose very first codon is a stop.
const STOPS_AT_ONCE: Phrase =
    Phrase::new("第一个密码子就是终止", "a stop is the first codon");
/// A frame with no start codon anywhere.
const NO_START: Phrase = Phrase::new("整框没有起始密码子", "no start codon in the row");

/// Bases on the row label.
const BASES_LABEL: Phrase = Phrase::new("碱基", "bases");
/// Frames that meet a start codon.
const STARTS_LABEL: Phrase = Phrase::new("有起始", "with a start");
/// The winning frame, once the answer is in.
const BEST_LABEL: Phrase = Phrase::new("最长开放读框", "longest ORF");
/// Header over the three forward rows.
const FORWARD: Phrase = Phrase::new("前链 5'→3'", "forward 5'→3'");
/// Header over the three reverse rows.
const REVERSE: Phrase = Phrase::new("反链 5'→3'", "reverse 5'→3'");

/// One example and its six frames.
pub struct State {
    index: usize,
    trace: FramesTrace,
    layout: Layout,
    revision: u64,
}

impl State {
    /// Builds the first example for the command line.
    pub fn new(_options: &Options) -> Self {
        let trace = frames::EXAMPLES[0].trace();
        Self {
            index: 0,
            trace,
            layout: Layout::default(),
            revision: 0,
        }
    }

    /// Current example.
    fn example(&self) -> &'static frames::FrameExample {
        &frames::EXAMPLES[self.index]
    }

    /// Rebuilds the rows after the example changed.
    fn reload(&mut self) {
        self.trace = self.example().trace();
        self.revision += 1;
    }

    /// One frame's outcome, in a line.
    fn outcome(&self, index: usize, lang: Lang) -> String {
        let frame = self.trace.frame(index);
        let label = frame.label();
        let acids = frame.orf.map_or(0, |orf| orf.acids());
        match frame.orf {
            Some(orf) if orf.closed() => match lang {
                Lang::Zh => format!("{label} 框：起始到终止，{acids} 个氨基酸。"),
                Lang::En => format!("{label}: start to stop, {acids} amino acids."),
            },
            Some(_) => format!("{label} 框：{}。", OPEN_END.get(lang)),
            None => {
                let first_is_stop = frame
                    .codons
                    .first()
                    .is_some_and(|codon| codon.amino().is_stop());
                let why = if first_is_stop {
                    STOPS_AT_ONCE
                } else {
                    NO_START
                };
                match lang {
                    Lang::Zh => format!("{label} 框：{}。", why.get(lang)),
                    Lang::En => format!("{label}: {}.", why.get(lang)),
                }
            }
        }
    }

    /// Frames whose row holds a stretch, for the closing line.
    fn frames_with_stretch(&self) -> usize {
        (0..FRAMES)
            .filter(|index| self.trace.frame(*index).orf.is_some())
            .count()
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Frames
    }

    fn timeline_len(&self) -> usize {
        1
    }

    fn phase(&self, _tick: usize) -> Phase {
        Phase::Read
    }

    fn stats(&self, _tick: usize, lang: Lang) -> Vec<String> {
        let best = match self.trace.longest() {
            Some((index, orf)) => format!(
                "{} {} · {}",
                BEST_LABEL.get(lang),
                self.trace.frame(index).label(),
                orf.acids()
            ),
            None => format!("{} —", BEST_LABEL.get(lang)),
        };
        vec![
            format!("{} {}", BASES_LABEL.get(lang), self.trace.bases()),
            format!(
                "{} {}/{}",
                STARTS_LABEL.get(lang),
                self.frames_with_stretch(),
                FRAMES
            ),
            best,
        ]
    }

    /// The answer and the reason, on the frame that shows all six rows: the
    /// comparison between the rows is what the screen is for, so it is not
    /// withheld until the end.
    fn narration(&self, _tick: usize, lang: Lang) -> String {
        let Some((index, _)) = self.trace.longest() else {
            return NO_FRAME.get(lang).to_owned();
        };
        let closing = if self.frames_with_stretch() > 1 {
            ANSWER_MANY
        } else {
            ANSWER_ONE
        };
        format!("{}  {}", self.outcome(index, lang), closing.get(lang))
    }

    fn example_name(&self, lang: Lang) -> String {
        match lang {
            Lang::Zh => self.example().zh.to_owned(),
            Lang::En => self.example().en.to_owned(),
        }
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    fn example_count(&self) -> usize {
        frames::EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % frames::EXAMPLES.len();
        self.reload();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = frames::EXAMPLES.iter().position(|entry| entry.id == id)
        else {
            return false;
        };
        self.index = index;
        self.reload();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.layout =
            Layout::compute(&PageFrame::of(ctx.window, PAGE), self.trace.bases());
        render(ctx, &self.trace, self.layout);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

/// Where the six rows, their labels and the two strand headers sit.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    /// Distance between the centres of two neighbouring bases.
    pub cell: f32,
    /// X of the first base of a row.
    pub first: f32,
    /// Left edge of the row labels.
    pub label_x: f32,
    /// Y of every row's letters, in reading order.
    pub rows: [f32; FRAMES],
    /// Y of the two strand headers.
    pub headers: [f32; 2],
    /// Font size of a base letter.
    pub letter: f32,
    /// Font size of an amino acid letter.
    pub acid: f32,
    /// Height of one codon box.
    pub box_height: f32,
    /// How far an amino acid sits below its codon's letters.
    pub acid_dy: f32,
}

impl Default for Layout {
    fn default() -> Self {
        Self::compute(&PageFrame::of(Vec2::new(1600.0, 900.0), PAGE), 33)
    }
}

impl Layout {
    /// Fits six rows of `bases` letters into the canvas.
    pub fn compute(frame: &PageFrame, bases: usize) -> Self {
        let bases = bases.max(1) as f32;
        let band_top = frame.main.max.y;
        let band_bottom = frame.main.min.y;
        let band = band_top - band_bottom;
        // The six rows are one picture and are centred on the canvas; the width
        // is what `<` leaves once the row labels and the statistics panel are
        // clear.
        let width = (frame.main.width() - 460.0).clamp(360.0, 980.0);
        let cell = (width / bases).clamp(12.0, 28.0);
        let letter = (cell * 0.62).clamp(10.0, 18.0);
        let acid = letter * 0.86;
        let header = 28.0;
        let gap = 46.0;
        let row = ((band - 2.0 * header - gap) / FRAMES as f32).clamp(44.0, 78.0);

        // Relative positions, header first; the block is centred afterwards.
        let mut rows = [0.0; FRAMES];
        let mut headers = [0.0; 2];
        headers[0] = 0.0;
        for (slot, y) in rows.iter_mut().enumerate().take(3) {
            *y = -(header + slot as f32 * row);
        }
        headers[1] = rows[2] - gap;
        for (slot, y) in rows.iter_mut().enumerate().skip(3) {
            *y = headers[1] - header - (slot - 3) as f32 * row;
        }

        let top = headers[0] + header * 0.5;
        let bottom = rows[FRAMES - 1] - acid - acid * 0.5;
        let shift = (band_top + band_bottom) * 0.5 - (top + bottom) * 0.5;
        for y in rows.iter_mut() {
            *y += shift;
        }
        for y in headers.iter_mut() {
            *y += shift;
        }

        let centre = frame.main.center().x;
        Self {
            cell,
            first: centre - (bases - 1.0) * cell * 0.5 + 26.0,
            label_x: centre - (bases - 1.0) * cell * 0.5 - 26.0,
            rows,
            headers,
            letter,
            acid,
            box_height: letter + 12.0,
            acid_dy: letter * 0.5 + acid,
        }
    }

    /// Left edge of codon `codon` in a frame whose first codon starts at
    /// `offset`.
    pub fn codon_left(&self, offset: usize, codon: usize) -> f32 {
        self.first + (offset + 3 * codon) as f32 * self.cell - self.cell * 0.5
    }

    /// Centre of codon `codon`.
    pub fn codon_centre(&self, offset: usize, codon: usize) -> f32 {
        self.first + (offset + 3 * codon + 1) as f32 * self.cell
    }

    /// Four corners and back, for one codon box on row `row`.
    pub fn codon_box(&self, row: f32, left: f32) -> Vec<Vec2> {
        let half = self.box_height * 0.5;
        let width = 3.0 * self.cell;
        let corners = [
            Vec2::new(left, row - half),
            Vec2::new(left + width, row - half),
            Vec2::new(left + width, row + half),
            Vec2::new(left, row + half),
        ];
        corners.iter().copied().chain([corners[0]]).collect()
    }
}

/// A base letter, an amino acid, a row label or a strand header.
#[derive(Component)]
pub enum Part {
    /// Base `slot` of frame `index`.
    Base {
        /// Which of the six frames.
        index: usize,
        /// Which base of the row.
        slot: usize,
    },
    /// Amino acid of codon `codon` in frame `index`.
    Acid {
        /// Which of the six frames.
        index: usize,
        /// Which codon of the row.
        codon: usize,
    },
    /// The `+1` … `−3` label at the left of a row.
    Label {
        /// Which of the six frames.
        index: usize,
    },
    /// The header over one strand's three rows.
    Header {
        /// 0 for the forward strand, 1 for the reverse.
        which: usize,
    },
}

/// Spawns the letters, the amino acids, the labels and the two headers.
fn render(ctx: &mut BuildCtx, trace: &FramesTrace, layout: Layout) {
    let bases = trace.bases();
    for index in 0..FRAMES {
        for slot in 0..bases {
            Run::new("", Face::Mono, layout.letter, theme::TEXT_DIM).draw(
                ctx,
                Vec2::ZERO,
                Anchor::Center,
                (Part::Base { index, slot }, ViewMarker::Frames),
            );
        }
    }
    for index in 0..FRAMES {
        let codons = trace.frame(index).codons.len();
        for codon in 0..codons {
            Run::new("", Face::Mono, layout.acid, theme::TEXT_SECONDARY).draw(
                ctx,
                Vec2::ZERO,
                Anchor::Center,
                (Part::Acid { index, codon }, ViewMarker::Frames),
            );
        }
    }
    for index in 0..FRAMES {
        Run::new("", Face::Mono, 16.0, theme::TEXT_DIM).draw(
            ctx,
            Vec2::ZERO,
            Anchor::East,
            (Part::Label { index }, ViewMarker::Frames),
        );
    }
    for which in 0..2 {
        Run::new("", Face::Ui, 14.0, theme::TEXT_DIM).draw(
            ctx,
            Vec2::ZERO,
            Anchor::West,
            (Part::Header { which }, ViewMarker::Frames),
        );
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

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

/// Repaints the letters, the boxes and the winning stretch.
pub fn sync(
    demo: Res<Demo>,
    loc: Res<crate::loc::Loc>,
    mut gizmos: Gizmos,
    mut parts: Query<(&Part, &mut Text2d, &mut TextColor, &mut Transform)>,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let trace = &state.trace;
    let layout = state.layout;
    let best = trace.longest();

    for index in 0..FRAMES {
        let frame: &Frame = trace.frame(index);
        let row = layout.rows[index];
        let winning = best.is_some_and(|(slot, _)| slot == index);
        let colour = if winning {
            theme::WARM
        } else {
            theme::GLASS_BORDER
        };
        for codon in 0..frame.codons.len() {
            let left = layout.codon_left(frame.offset, codon);
            gizmos.linestrip_2d(layout.codon_box(row, left), colour);
            // A rail along the box's top edge says "a reading could start
            // here"; along the bottom edge, "this is where it ends". Both are
            // inside the box, so they read at any row height and never touch
            // the amino acid letters underneath.
            if let Some(mark) = mark_of(&frame.codons[codon]) {
                let half = layout.box_height * 0.5;
                let (y, tone) = match mark {
                    Mark::Start => (row + half - 3.0, theme::MATCH),
                    Mark::Stop => (row - half + 3.0, theme::MISS),
                };
                gizmos.line_2d(
                    Vec2::new(left + 2.0, y),
                    Vec2::new(left + 3.0 * layout.cell - 2.0, y),
                    tone,
                );
            }
        }
    }

    // The winning stretch gets a filled band under its letters, so the answer
    // is one block rather than a row of outlines.
    if let Some((index, orf)) = best {
        let frame = trace.frame(index);
        let left = layout.codon_left(frame.offset, orf.first);
        let right = layout.codon_left(frame.offset, orf.last) + 3.0 * layout.cell;
        gizmos.rect_2d(
            Vec2::new((left + right) * 0.5, layout.rows[index]),
            Vec2::new(right - left, layout.box_height + 4.0),
            Color::srgba(1.0, 0.72, 0.38, 0.14),
        );
    }

    for (part, mut label, mut color, mut transform) in &mut parts {
        match *part {
            Part::Base { index, slot } => {
                let row = trace.text_of(index);
                let line = row.chars().nth(slot).map(String::from).unwrap_or_default();
                paint(&mut label, &mut color, line);
                textgfx::place(
                    &mut transform,
                    &label.0,
                    Face::Mono,
                    Vec2::new(
                        layout.first + slot as f32 * layout.cell,
                        textgfx::baseline_of_middle(
                            layout.rows[index],
                            Face::Mono,
                            layout.letter,
                        ),
                    ),
                    Anchor::Center,
                    layout.letter,
                );
                let inside = best.is_some_and(|(best_index, orf)| {
                    best_index == index
                        && slot >= trace.frame(index).offset + 3 * orf.first
                        && slot < trace.frame(index).offset + 3 * (orf.last + 1)
                });
                color.0 = if inside {
                    theme::TEXT
                } else {
                    theme::TEXT_SECONDARY
                };
            }
            Part::Acid { index, codon } => {
                let frame = trace.frame(index);
                let line = frame
                    .codons
                    .get(codon)
                    .map(|codon| codon.amino().code().to_string())
                    .unwrap_or_default();
                paint(&mut label, &mut color, line);
                let offset = frame.offset;
                textgfx::place(
                    &mut transform,
                    &label.0,
                    Face::Mono,
                    Vec2::new(
                        layout.codon_centre(offset, codon),
                        textgfx::baseline_of_middle(
                            layout.rows[index] - layout.acid_dy,
                            Face::Mono,
                            layout.acid,
                        ),
                    ),
                    Anchor::Center,
                    layout.acid,
                );
                let acid = frame.codons.get(codon).map(|codon| codon.amino());
                let in_best = best.is_some_and(|(best_index, orf)| {
                    best_index == index && codon >= orf.first && codon <= orf.last
                });
                color.0 = if acid.is_some_and(|acid| acid.is_stop()) {
                    theme::MISS
                } else if in_best {
                    theme::WARM
                } else {
                    theme::TEXT_SECONDARY
                };
            }
            Part::Label { index } => {
                // Fira Mono has no typographic minus: the row label is the one
                // place a frame name reaches the mono font.
                let line = trace.frame(index).label().replace('−', "-");
                paint(&mut label, &mut color, line);
                textgfx::place(
                    &mut transform,
                    &label.0,
                    Face::Mono,
                    Vec2::new(
                        layout.label_x,
                        textgfx::baseline_of_middle(
                            layout.rows[index],
                            Face::Mono,
                            16.0,
                        ),
                    ),
                    Anchor::East,
                    16.0,
                );
                color.0 = if best.is_some_and(|(slot, _)| slot == index) {
                    theme::WARM
                } else {
                    theme::TEXT_SECONDARY
                };
            }
            Part::Header { which } => {
                let line = match which {
                    0 => FORWARD.get(loc.lang),
                    _ => REVERSE.get(loc.lang),
                };
                paint(&mut label, &mut color, line.to_owned());
                textgfx::place(
                    &mut transform,
                    &label.0,
                    Face::Ui,
                    Vec2::new(
                        layout.label_x,
                        textgfx::baseline_of_middle(
                            layout.headers[which],
                            Face::Ui,
                            14.0,
                        ),
                    ),
                    Anchor::West,
                    14.0,
                );
                color.0 = theme::TEXT_DIM;
            }
        }
    }
}

/// Writes a text entity only when the line actually changed.
fn paint(label: &mut Text2d, _color: &mut TextColor, line: String) {
    if label.0 != line {
        label.0 = line;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn the_six_rows_stay_inside_the_gutters() {
        let frame = PageFrame::of(Vec2::new(1600.0, 900.0), PAGE);
        for entry in frames::EXAMPLES {
            let trace = entry.trace();
            let layout = Layout::compute(&frame, trace.bases());
            let top = layout.headers[0] + 12.0;
            assert!(
                top <= frame.main.max.y,
                "{} starts above the canvas",
                entry.id
            );
            let bottom = layout.rows[FRAMES - 1] - layout.acid_dy - layout.acid;
            assert!(
                bottom >= frame.main.min.y,
                "{} runs off the bottom",
                entry.id
            );
            let left = layout.label_x;
            let right = layout.first + (trace.bases() - 1) as f32 * layout.cell;
            assert!(left >= frame.main.min.x, "{} off the left", entry.id);
            assert!(right <= frame.main.max.x, "{} off the right", entry.id);
            // The six rows are one picture: their letters straddle the middle.
            let middle = (layout.first + right) * 0.5;
            assert!(
                (middle - frame.main.center().x).abs() < 60.0,
                "{} is off centre",
                entry.id
            );
        }
    }

    #[test]
    fn the_three_rows_of_a_strand_share_one_column_axis() {
        let layout = Layout::default();
        assert!(layout.rows[0] > layout.rows[1] && layout.rows[1] > layout.rows[2]);
        assert!(layout.rows[2] > layout.rows[3], "the strands stay apart");
        // Codon 2 of `+1` starts two bases after codon 1 of `+2`: the boxes
        // slide along the same axis rather than moving to another line.
        let first = layout.codon_left(0, 1);
        let behind = layout.codon_left(1, 0);
        assert!((first - behind - 2.0 * layout.cell).abs() < 0.001);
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

    #[test]
    fn the_panel_counts_every_frame_at_once() {
        let demo = demo("frames", "frames-gene");
        let rows = demo.stats(0, Lang::Zh);
        assert_eq!(rows[0], "碱基 33");
        assert_eq!(rows[1], format!("有起始 {}/6", 1));
        assert_eq!(rows[2], "最长开放读框 +1 · 10");
        assert!(rows.len() <= crate::hud::STAT_LINES);
    }

    #[test]
    fn the_line_names_the_only_frame_that_reads_through() {
        let demo = demo("frames", "frames-gene");
        let zh = demo.narration(0, Lang::Zh);
        let en = demo.narration(0, Lang::En);
        assert!(zh.contains("+1"), "{zh}");
        assert!(en.contains("+1"), "{en}");
        assert!(zh.contains("10 个氨基酸"), "{zh}");
        assert!(zh.contains("碎片"), "the other five rows are named: {zh}");
        assert!(demo.stats(0, Lang::Zh).iter().any(|row| row.contains("+1")));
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
