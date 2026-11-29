//! Six reading frames: one strand, read three ways, in both directions.
//!
//! Nothing in DNA says where a codon starts, so the same letters give six
//! different proteins depending on the first base and the strand. The screen
//! stacks the six rows on one column axis — the letters underneath each other
//! are the same letters, only the cuts move — and reads one frame per tick.
//! The last tick marks the only row that runs from a start codon to a stop.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use helixplay_core::frames::{self, FRAMES, Frame, FramesTrace};

use crate::cli::Options;
use crate::loc::{Lang, Phrase};
use crate::playback::Playback;
use crate::scene::{
    BOTTOM_GUTTER, BuildCtx, Demo, Driver, Meta, Phase, Scene, TOP_GUTTER, ViewMarker,
};
use crate::theme;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Frames,
    name: Phrase::new("六种读框", "Six reading frames"),
    subtitle: Phrase::new("读框 · 同一段 DNA 六种读法", "Frames · six ways to read"),
    tagline: Phrase::new(
        "挪一个碱基，读出来的蛋白全变",
        "Move one base and the protein is gone",
    ),
    category: crate::scene::Category::GeneticCode,
    aliases: &["frames", "frame", "orf", "reading"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

const HANDOUT_1: Phrase = Phrase::new(
    "上一屏只回答“一个三联体读什么”，没说从哪里开始切。DNA 里没有标点：同一条链从第一个、第二个、第三个碱基起都能切，反链再三种，一共六种读法。",
    "The wheel answered what one triplet codes for; it never said where a codon starts. DNA carries no punctuation: the same strand can be cut from its first, second or third base, and the other strand adds three more.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "六行上下对齐，所以竖着看是同一个碱基：变的是切法，不是字母。大多数切法很快就撞上终止密码子，或根本没有起始密码子——读出来是一串碎片，不是蛋白。",
    "The six rows share one column axis, so a column holds one base: the cutting moves, the letters do not. Most cuts hit a stop almost at once, or never meet a start at all, and the row reads as fragments rather than a protein.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "按 → 一框一框读，末拍圈出唯一从 ATG 读到终止的那一框，它通常就是基因。先猜：把整段换成反链重写（E 换样例），答案会跳到哪一框？",
    "Press → to read one frame per tick; the last one rings the only row that runs from ATG to a stop, which is usually the gene. Guess first: write the same molecule the other way round (E) and which frame wins?",
);

/// The question, asked before any motion.
const OPENING: Phrase = Phrase::new(
    "问：同一条链从第二个碱基开始切，还是刚才那个蛋白吗？六种切法，先猜哪一框读得通。",
    "Q: start the cuts one base later - is it still the same protein? Six ways to cut; guess which one reads through.",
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
/// Frames read so far.
const READ_LABEL: Phrase = Phrase::new("已读", "read");
/// The frame just opened.
const FRAME_LABEL: Phrase = Phrase::new("这一框", "frame");
/// Amino acids in the frame just opened.
const ACIDS_LABEL: Phrase = Phrase::new("氨基酸", "acids");
/// Codons in the frame just opened.
const CODONS: Phrase = Phrase::new("个密码子", "codons");
/// The winning frame, once the answer is in.
const BEST_LABEL: Phrase = Phrase::new("最长开放读框", "longest ORF");
/// Header over the three forward rows.
const FORWARD: Phrase = Phrase::new("前链 5'→3'", "forward 5'→3'");
/// Header over the three reverse rows.
const REVERSE: Phrase = Phrase::new("反链 5'→3'", "reverse 5'→3'");
/// Shown before any frame is read.
const UNREAD: Phrase = Phrase::new("先按 →", "press → first");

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

    /// Tick clamped to the trace, so `E` after a longer example cannot leave
    /// the replay past its end.
    fn clamp(&self, tick: usize) -> usize {
        tick.min(self.trace.timeline_len().saturating_sub(1))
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
        self.trace.timeline_len()
    }

    fn phase(&self, tick: usize) -> Phase {
        if self.trace.answered(self.clamp(tick)) {
            Phase::Trace
        } else {
            Phase::Read
        }
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let tick = self.clamp(tick);
        let opened = self.trace.opened_at(tick);
        let current = opened.saturating_sub(1);
        let frame = self.trace.frame(current);
        let mut rows = vec![
            format!("{} {}", BASES_LABEL.get(lang), self.trace.bases()),
            format!("{} {}/{}", READ_LABEL.get(lang), opened, FRAMES),
        ];
        // Nothing is read yet: the panel says so rather than borrowing the
        // first frame's numbers before the reader has seen them.
        if opened == 0 {
            rows.push(format!("{} —", FRAME_LABEL.get(lang)));
            rows.push(format!("{} —", ACIDS_LABEL.get(lang)));
        } else {
            rows.push(format!(
                "{} {} · {} {}",
                FRAME_LABEL.get(lang),
                frame.label(),
                frame.codons.len(),
                CODONS.get(lang)
            ));
            rows.push(format!("{} {}", ACIDS_LABEL.get(lang), frame.acids()));
        }
        let best = match self.trace.longest() {
            Some((index, orf)) if self.trace.answered(tick) => format!(
                "{} {} · {}",
                BEST_LABEL.get(lang),
                self.trace.frame(index).label(),
                orf.acids()
            ),
            _ => format!("{} {}", BEST_LABEL.get(lang), UNREAD.get(lang)),
        };
        rows.push(best);
        rows
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let tick = self.clamp(tick);
        let opened = self.trace.opened_at(tick);
        let body = if opened == 0 {
            OPENING.get(lang).to_owned()
        } else {
            self.outcome(opened - 1, lang)
        };
        if !self.trace.answered(tick) {
            return body;
        }
        let Some((index, _)) = self.trace.longest() else {
            return body;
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
        self.layout = Layout::compute(ctx.window, self.trace.bases());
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
        Self::compute(Vec2::new(1600.0, 900.0), 33)
    }
}

impl Layout {
    /// Fits six rows of `bases` letters into the band between the gutters.
    pub fn compute(window: Vec2, bases: usize) -> Self {
        let bases = bases.max(1) as f32;
        let band_top = window.y * 0.5 - TOP_GUTTER;
        let band_bottom = -window.y * 0.5 + BOTTOM_GUTTER;
        let band = band_top - band_bottom;
        // Room on the left for `+1` and on the right for the statistics panel.
        let width = (window.x - 460.0).clamp(360.0, 980.0);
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

        Self {
            cell,
            first: -(bases - 1.0) * cell * 0.5 + 26.0,
            label_x: -(bases - 1.0) * cell * 0.5 - 26.0,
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
    let mono = ctx.mono.clone();
    let bases = trace.bases();
    for index in 0..FRAMES {
        for slot in 0..bases {
            ctx.commands.spawn((
                Text2d::new(""),
                TextFont {
                    font: mono.clone().into(),
                    font_size: layout.letter.into(),
                    ..default()
                },
                TextColor(theme::TEXT_DIM),
                Transform::from_xyz(0.0, 0.0, 2.0),
                Part::Base { index, slot },
                ViewMarker::Frames,
            ));
        }
    }
    for index in 0..FRAMES {
        let codons = trace.frame(index).codons.len();
        for codon in 0..codons {
            ctx.commands.spawn((
                Text2d::new(""),
                TextFont {
                    font: mono.clone().into(),
                    font_size: layout.acid.into(),
                    ..default()
                },
                TextColor(theme::TEXT_SECONDARY),
                Transform::from_xyz(0.0, 0.0, 2.0),
                Part::Acid { index, codon },
                ViewMarker::Frames,
            ));
        }
    }
    for index in 0..FRAMES {
        ctx.commands.spawn((
            Text2d::new(""),
            TextFont {
                font: mono.clone().into(),
                font_size: 16.0.into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Anchor::CENTER_RIGHT,
            Transform::from_xyz(0.0, 0.0, 2.0),
            Part::Label { index },
            ViewMarker::Frames,
        ));
    }
    for which in 0..2 {
        ctx.commands.spawn((
            Text2d::new(""),
            TextFont {
                font: ctx.font.clone().into(),
                font_size: 14.0.into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(0.0, 0.0, 2.0),
            Part::Header { which },
            ViewMarker::Frames,
        ));
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Repaints the letters, the boxes and the winning stretch.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<crate::loc::Loc>,
    mut gizmos: Gizmos,
    mut parts: Query<(&Part, &mut Text2d, &mut TextColor, &mut Transform)>,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let trace = &state.trace;
    let layout = state.layout;
    let tick = state.clamp(playback.tick());
    let opened = trace.opened_at(tick);
    let answered = trace.answered(tick);
    let best = if answered { trace.longest() } else { None };

    for index in 0..FRAMES {
        let frame: &Frame = trace.frame(index);
        let row = layout.rows[index];
        let reading = index + 1 == opened && !answered;
        let winning = best.is_some_and(|(slot, _)| slot == index);
        if index < opened {
            let colour = if winning {
                theme::WARM
            } else if reading {
                theme::ACCENT
            } else {
                theme::GLASS_BORDER
            };
            for codon in 0..frame.codons.len() {
                gizmos.linestrip_2d(
                    layout.codon_box(row, layout.codon_left(frame.offset, codon)),
                    colour,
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
                transform.translation = Vec2::new(
                    layout.first + slot as f32 * layout.cell,
                    layout.rows[index],
                )
                .extend(2.0);
                let inside = best.is_some_and(|(best_index, orf)| {
                    best_index == index
                        && slot >= trace.frame(index).offset + 3 * orf.first
                        && slot < trace.frame(index).offset + 3 * (orf.last + 1)
                });
                color.0 = if index >= opened {
                    theme::TEXT_DIM
                } else if inside || index + 1 == opened {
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
                transform.translation = Vec2::new(
                    layout.codon_centre(offset, codon),
                    layout.rows[index] - layout.acid_dy,
                )
                .extend(2.0);
                let acid = frame.codons.get(codon).map(|codon| codon.amino());
                let in_best = best.is_some_and(|(best_index, orf)| {
                    best_index == index && codon >= orf.first && codon <= orf.last
                });
                color.0 = if index >= opened {
                    Color::NONE
                } else if acid.is_some_and(|acid| acid.is_stop()) {
                    theme::MISS
                } else if in_best {
                    theme::WARM
                } else if index + 1 == opened {
                    theme::TEXT
                } else {
                    theme::TEXT_SECONDARY
                };
            }
            Part::Label { index } => {
                // Fira Mono has no typographic minus: the row label is the one
                // place a frame name reaches the mono font.
                let line = trace.frame(index).label().replace('−', "-");
                paint(&mut label, &mut color, line);
                transform.translation =
                    Vec2::new(layout.label_x, layout.rows[index]).extend(2.0);
                color.0 = if best.is_some_and(|(slot, _)| slot == index) {
                    theme::WARM
                } else if index < opened {
                    theme::TEXT_SECONDARY
                } else {
                    theme::TEXT_DIM
                };
            }
            Part::Header { which } => {
                let line = match which {
                    0 => FORWARD.get(loc.lang),
                    _ => REVERSE.get(loc.lang),
                };
                paint(&mut label, &mut color, line.to_owned());
                transform.translation =
                    Vec2::new(layout.label_x, layout.headers[which]).extend(2.0);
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
    fn the_six_rows_stay_inside_the_gutters() {
        let window = Vec2::new(1600.0, 900.0);
        for entry in frames::EXAMPLES {
            let trace = entry.trace();
            let layout = Layout::compute(window, trace.bases());
            let top = layout.headers[0] + 12.0;
            assert!(
                top <= window.y * 0.5 - TOP_GUTTER + 1.0,
                "{} starts above the title block",
                entry.id
            );
            let bottom = layout.rows[FRAMES - 1] - layout.acid_dy - layout.acid;
            assert!(
                bottom >= -window.y * 0.5 + BOTTOM_GUTTER - 1.0,
                "{} runs into the transport bar",
                entry.id
            );
            let left = layout.label_x;
            let right = layout.first + (trace.bases() - 1) as f32 * layout.cell;
            assert!(left >= -window.x * 0.5, "{} runs off the left", entry.id);
            assert!(right <= window.x * 0.5, "{} runs off the right", entry.id);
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
    fn the_caption_opens_with_the_question() {
        let demo = demo("frames", "frames-gene");
        assert!(demo.narration(0, Lang::Zh).contains('？'));
        assert!(demo.narration(0, Lang::En).contains('?'));
    }

    #[test]
    fn every_tick_reads_one_more_frame() {
        let demo = demo("frames", "frames-gene");
        assert_eq!(demo.timeline_len(), FRAMES + 2);
        for tick in 1..=FRAMES {
            let row = &demo.stats(tick, Lang::Zh)[1];
            assert!(row.contains(&format!("{tick}/{FRAMES}")), "{row}");
        }
    }

    #[test]
    fn the_last_tick_names_the_only_frame_that_reads_through() {
        let demo = demo("frames", "frames-gene");
        let last = demo.timeline_len() - 1;
        let zh = demo.narration(last, Lang::Zh);
        let en = demo.narration(last, Lang::En);
        assert!(zh.contains("+1"), "{zh}");
        assert!(en.contains("+1"), "{en}");
        assert!(zh.contains('1') && en.contains('1'));
        assert!(
            demo.stats(last, Lang::Zh)
                .iter()
                .any(|row| row.contains("+1"))
        );
    }

    #[test]
    fn reading_the_other_way_round_moves_the_answer_to_the_reverse_rows() {
        let first = demo("frames", "frames-gene");
        let second = demo("frames", "frames-flip");
        assert!(first.narration(0, Lang::Zh).contains("六种"));
        let last = second.timeline_len() - 1;
        assert!(second.narration(last, Lang::Zh).contains("−1"));
    }

    #[test]
    fn the_stat_panel_holds_a_full_block() {
        let demo = demo("frames", "frames-gene");
        for tick in [0, 3, demo.timeline_len() - 1] {
            let stats = demo.stats(tick, Lang::Zh);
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
    fn switching_examples_keeps_the_clock_inside_the_trace() {
        let mut demo = demo("frames", "frames-gene");
        demo.next_example();
        assert_eq!(demo.timeline_len(), FRAMES + 2);
        assert!(demo.stats(99, Lang::Zh).iter().all(|row| !row.is_empty()));
    }
}
