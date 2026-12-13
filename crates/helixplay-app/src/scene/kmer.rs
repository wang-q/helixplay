//! k-mer seeding: find the few places worth aligning, then align there.
//!
//! The screen is two strips of letters and an index beside them. Every window
//! of the read is looked up in the index: a hit marks the target, a miss is
//! skipped. Behind the strips the panel puts the probes spent against the cells
//! a full table would need — that comparison is the reason the index exists,
//! and it only holds while a probe is a hash lookup rather than a walk along
//! the target.
//!
//! No window reads the one before it, so there is no clock: all the windows are
//! marked on the first frame, and the legend says what a mark means.

use bevy::prelude::*;
use helixlang::Anchor;
use helixplay_core::kmer::{EXAMPLES, KmerTrace, Params};

use crate::cli::Options;
use crate::layout::{Frame, Slot, Template};
use crate::loc::{Lang, Phrase};
use crate::scene::{BuildCtx, Demo, Driver, Knob, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// Two strips and the index they are looked up in: one figure in two columns,
/// with no footer under it, so it may use the canvas.
const PAGE: Template = Template::Figure;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Kmer,
    name: Phrase::new("k-mer 种子", "k-mer seeds"),
    subtitle: Phrase::new("k-mer 种子 · 先筛后比", "k-mer seeds · screen, then align"),
    tagline: Phrase::new(
        "先用 k 个字找候选，只在候选处细比",
        "Find candidates with k letters, then align only there",
    ),
    template: PAGE,
    category: crate::scene::Category::Pairwise,
    aliases: &["kmer", "k-mer", "seed", "seeds"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3, HANDOUT_4],
};

/// Window length label.
const WINDOW: Phrase = Phrase::new("窗口", "windows");
/// Size of the index in distinct k-mers.
const INDEX: Phrase = Phrase::new("索引", "index");
/// Windows that matched.
const HITS: Phrase = Phrase::new("种子", "seeds");
/// Setting label: the index only takes identical windows.
const EXACT: Phrase = Phrase::new("严格", "exact");
/// Setting label: a window may be one letter off.
const TOLERANT: Phrase = Phrase::new("容错 1", "tol 1");
/// Bar knob: window length, with the tolerance when there is one.
const K_LABEL: Phrase = Phrase::new("k", "k");

/// Heading over the index list.
const INDEX_TITLE: Phrase = Phrase::new("索引表", "index");
/// Legend: what the underline means.
const LEGEND_SEED: Phrase = Phrase::new(
    "下划线：这一段 ref 里也有",
    "underline: the reference has this slice too",
);
/// Legend for a tolerant pass: one line, because the two kinds of seed share it.
const LEGEND_TOLERANT: Phrase = Phrase::new(
    "下划线：这一段 ref 里也有；青色是差一位的",
    "underline: the reference has this slice too; cyan is one letter off",
);
/// Legend: what the frame means.
const LEGEND_WINDOW: Phrase = Phrase::new(
    "短横：read 的每个窗口，查到了没有",
    "tick: every window of the read, hit or missed",
);
/// Closing sentence.
const DONE: Phrase = Phrase::new(
    "只有这几个位置值得逐格比对，其余格子根本不用算",
    "only these spots are worth aligning cell by cell; the rest is never computed",
);
/// Closing sentence when a mismatch was tolerated.
const DONE_NEAR: Phrase = Phrase::new(
    "每个窗口都成了种子：容错补回漏掉的，也多出落在别处的",
    "every window seeds now: tolerance wins back the missed ones and adds a few that land elsewhere",
);

const HANDOUT_1: Phrase = Phrase::new(
    "两条长序列逐格比对的格数为长度之积。绝大多数格离任何合理比对都很远，可以先用很小的代价排除。",
    "Aligning two long sequences cell by cell costs the product of their lengths. Most of those cells are nowhere near a plausible alignment and can be ruled out cheaply first.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "做法：把参考序列切成重叠的 k-mer，建成右侧的索引表；再用读长的每个窗口查表，命中的位置称为种子。",
    "The method: cut the reference into overlapping k-mers and build the index on the right; then look up every window of the read, and call each hit a seed.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "索引只匹配完全相同的 k 个字母，错一个字母即查不到。容错不靠重扫参考序列，而是把窗口的每个单字母变体都查一遍。",
    "The index matches exactly k letters, so one wrong letter finds nothing. Tolerance does not come from rescanning the reference but from looking up every single-letter variant of the window.",
);
const HANDOUT_4: Phrase = Phrase::new(
    "容错一位的代价：k=4 时每个窗口由 1 次查询变为 13 次。控制条的 k 有四档，同一段读长分别查出 5、7、3、7 个种子。",
    "Tolerating one mismatch costs: at k=4 each window goes from one lookup to thirteen. The dial offers four values of k, and the same read yields 5, 7, 3 and 7 seeds.",
);

/// Seeding state: which example, which setting, and the trace they produce.
pub struct State {
    index: usize,
    params: Params,
    /// The window the layout was computed against, so `rebuild` can re-cut it
    /// without waiting for the next `build`.
    window: Vec2,
    /// `--k`: the window length the command line asked for. It stays in force
    /// across example changes until the bar's button takes the dials over.
    forced_k: Option<usize>,
    trace: KmerTrace,
    layout: KmerLayout,
    revision: u64,
}

impl State {
    /// Builds the first example for the command line.
    pub fn new(options: &Options) -> Self {
        let forced_k = options.k;
        let mut params = EXAMPLES[0].params();
        if let Some(k) = forced_k {
            params.k = k;
        }
        let trace = EXAMPLES[0].trace_with(params);
        let window = Vec2::new(1600.0, 900.0);
        let layout = KmerLayout::compute(
            &Frame::of(window, PAGE),
            trace.target.len(),
            trace.index.len(),
        );
        Self {
            index: 0,
            params,
            window,
            forced_k,
            trace,
            layout,
            revision: 0,
        }
    }

    /// Current example.
    fn example(&self) -> &'static helixplay_core::kmer::KmerExample {
        &EXAMPLES[self.index]
    }

    /// Rebuilds the trace after the example or the setting changed.
    fn rebuild(&mut self) {
        if let Some(k) = self.forced_k {
            self.params.k = k;
        }
        self.trace = self.example().trace_with(self.params);
        self.layout = KmerLayout::compute(
            &Frame::of(self.window, PAGE),
            self.trace.target.len(),
            self.trace.index.len(),
        );
        self.revision += 1;
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Kmer
    }

    fn timeline_len(&self) -> usize {
        1
    }

    fn phase(&self, _tick: usize) -> Phase {
        Phase::Scan
    }

    fn stats(&self, _tick: usize, lang: Lang) -> Vec<String> {
        let trace = &self.trace;
        let setting = if trace.params().is_exact() {
            EXACT
        } else {
            TOLERANT
        };
        let mut rows = vec![
            format!("k {} · {}", trace.k, setting.get(lang)),
            format!(
                "{} {}/{}",
                INDEX.get(lang),
                trace.index.len(),
                trace.target.len()
            ),
            format!("{} {}", WINDOW.get(lang), trace.window_count()),
        ];
        if trace.mismatches == 0 {
            rows.push(format!(
                "{} {}/{}",
                HITS.get(lang),
                trace.hits(),
                trace.window_count()
            ));
        } else {
            // `5+2` reads as "five exact, two more only because a letter may
            // differ"; both count as seeds, which is why the second number is
            // not part of the first.
            let exact = trace.hits();
            let seeds = trace.seed_count();
            rows.push(format!(
                "{} {}+{}/{}",
                HITS.get(lang),
                exact,
                seeds - exact,
                trace.window_count()
            ));
        }
        // Lookups are hash probes, so they can be put next to the cells a full
        // table would need: that comparison is the reason seeding exists.
        rows.push(match lang {
            Lang::Zh => format!("查表 {} 次 / 逐格 {}", trace.lookups(), trace.cells()),
            Lang::En => format!("{} lookups / {} cells", trace.lookups(), trace.cells()),
        });
        rows
    }

    /// One line for the finished pass: how many windows seeded, and what the
    /// arithmetic bought. Every window is already marked on the strips, so
    /// naming them one at a time would only repeat the picture.
    fn narration(&self, _tick: usize, lang: Lang) -> String {
        let trace = &self.trace;
        let done = if trace.mismatches == 0 {
            DONE
        } else {
            DONE_NEAR
        };
        format!(
            "{}：{} 个窗口里 {} 个成了种子",
            done.get(lang),
            trace.window_count(),
            trace.seed_count()
        )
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
        EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % EXAMPLES.len();
        self.params = self.example().params();
        self.rebuild();
    }

    /// The bar's button walks the four settings, one dial at a time.
    fn knobs(&self, lang: Lang) -> Vec<Knob> {
        let k = self.params.k;
        let value = if self.params.mismatches == 0 {
            k.to_string()
        } else {
            format!("{k} {}", TOLERANT.get(lang))
        };
        vec![Knob::new(K_LABEL, value)]
    }

    /// The command line's `--k` was only a starting point; the button owns
    /// both dials from here.
    fn turn(&mut self, index: usize) {
        if index != 0 {
            return;
        }
        self.forced_k = None;
        self.params = self.params.next();
        self.rebuild();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = EXAMPLES.iter().position(|entry| entry.id == id) else {
            return false;
        };
        self.index = index;
        self.params = self.example().params();
        self.rebuild();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.window = ctx.window;
        self.layout = KmerLayout::compute(
            &Frame::of(ctx.window, PAGE),
            self.trace.target.len(),
            self.trace.index.len(),
        );
        render(ctx, &self.trace, self.layout);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Advance per letter along the strips.
const MAX_ADVANCE: f32 = 36.0;

/// Geometry of the two strips and the index list.
#[derive(Clone, Copy, Debug)]
pub struct KmerLayout {
    /// Horizontal step between residues.
    pub advance: f32,
    /// Font size of the strips.
    pub text: f32,
    /// Left edge of residue 0.
    pub left: f32,
    /// Vertical centre of the target strip.
    pub target_y: f32,
    /// Vertical centre of the query strip.
    pub query_y: f32,
    /// Vertical centre of the first legend line.
    pub legend_y: f32,
    /// Left edge of the index list.
    pub index_x: f32,
    /// Vertical centre of the first index row.
    pub index_y: f32,
    /// Vertical step between index rows.
    pub index_step: f32,
    /// Rows the index list shows.
    pub index_rows: usize,
    /// Baseline of the word over the index.
    pub title_y: f32,
}

impl KmerLayout {
    /// Puts the strips and their index on the canvas, centred as one group.
    ///
    /// The index is a second column, not a footer, and this screen draws
    /// nothing on the footer lines — the closing sentence is the narration. A
    /// board would have confined both columns to the stage and left the bottom
    /// third of the page empty, so the pair takes the canvas.
    pub fn compute(frame: &Frame, target_len: usize, index_rows: usize) -> Self {
        let canvas = frame.main;
        let seats = target_len.max(1) as f32;
        // The record name hangs off the left of residue 0, so it is part of
        // the group's width.
        let name_gutter = 92.0;
        let index_w = 116.0;
        let advance =
            ((canvas.width() - name_gutter - index_w - 70.0) / seats).min(MAX_ADVANCE);
        let run = seats * advance;
        let group = name_gutter + run + 70.0 + index_w;
        let left = canvas.center().x - group * 0.5 + name_gutter + advance * 0.5;
        let rows = index_rows.max(1);
        let index_step = ((canvas.height() - 120.0) / rows as f32).clamp(13.0, 22.0);
        let middle = canvas.center().y;
        // The strips and their two legend lines are one block, centred on the
        // same line as the list: the pair reads as a picture beside its table.
        let gap = 76.0;
        let tall = gap + 11.0 + 93.0;
        let target_y = middle + tall * 0.5 - 11.0;
        let query_y = target_y - gap;
        let index_y = middle + (rows - 1) as f32 * index_step * 0.5;
        Self {
            advance,
            text: (advance * 0.62).clamp(10.0, 22.0),
            left,
            target_y,
            query_y,
            legend_y: query_y - 62.0,
            index_x: left + run - advance * 0.5 + 70.0,
            index_y,
            index_step,
            index_rows: rows,
            title_y: index_y + index_step * 1.2,
        }
    }

    /// Centre of residue `index` on strip `row`; `0` is the target, `1` the query.
    pub fn residue_pos(&self, row: usize, index: usize) -> Vec2 {
        Vec2::new(
            self.left + (index as f32 + 0.5) * self.advance,
            if row == 0 {
                self.target_y
            } else {
                self.query_y
            },
        )
    }

    /// Left edge of the record name of strip `row`.
    pub fn name_pos(&self, row: usize) -> Vec2 {
        Vec2::new(
            self.left - 14.0,
            if row == 0 {
                self.target_y
            } else {
                self.query_y
            },
        )
    }

    /// Centre of index row `row`.
    pub fn index_pos(&self, row: usize) -> Vec2 {
        Vec2::new(self.index_x, self.index_y - row as f32 * self.index_step)
    }

    /// Centre of legend line `row`, under the query strip.
    pub fn legend_pos(&self, row: usize) -> Vec2 {
        Vec2::new(self.left - 14.0, self.legend_y - row as f32 * 24.0)
    }
}

/// A residue on either strip, a record name, or one line of the index.
#[derive(Component)]
pub enum Part {
    /// Residue `index` of strip `row`.
    Letter { row: usize, index: usize },
    /// Record name at the left of strip `row`.
    Name { row: usize },
}

/// A tick under one of the strips; separate from [`Part`] because it carries no
/// text and the repaint systems must not share a query.
#[derive(Component)]
pub enum Mark {
    /// Bar under target position `pos`, lit when a seed covers it.
    Seed {
        /// Position on the target strip.
        pos: usize,
    },
    /// Bar under window `window` of the read, lit when that window seeded.
    Window {
        /// Which window, left to right.
        window: usize,
    },
}

/// Which face a label is set in.
fn face(mono: bool) -> Face {
    if mono { Face::Mono } else { Face::Ui }
}

/// The baseline of a line given by its vertical middle.
fn line(at: Vec2, mono: bool, size: f32) -> Vec2 {
    Vec2::new(at.x, textgfx::baseline_of_middle(at.y, face(mono), size))
}

/// Spawns one line the sync system recolours later.
#[allow(clippy::too_many_arguments)]
fn spawn_text(
    ctx: &mut BuildCtx,
    body: &str,
    mono: bool,
    size: f32,
    color: Color,
    anchor: Anchor,
    at: Vec2,
    part: Part,
) {
    Run::new(body, face(mono), size, color).draw(
        ctx,
        line(at, mono, size),
        anchor,
        (part, ViewMarker::Kmer),
    );
}

/// Spawns a label the sync system never touches.
fn spawn_label(
    ctx: &mut BuildCtx,
    body: &str,
    mono: bool,
    size: f32,
    color: Color,
    anchor: Anchor,
    at: Vec2,
) {
    Run::new(body, face(mono), size, color).draw(
        ctx,
        line(at, mono, size),
        anchor,
        ViewMarker::Kmer,
    );
}

/// Spawns the strips, the names, the index and one bar per target position.
fn render(ctx: &mut BuildCtx, trace: &KmerTrace, layout: KmerLayout) {
    for row in 0..2 {
        let sequence = if row == 0 {
            &trace.target
        } else {
            &trace.query
        };
        let name = layout.name_pos(row);
        spawn_text(
            ctx,
            sequence.name(),
            false,
            layout.text * 0.72,
            theme::TEXT_DIM,
            Anchor::East,
            name,
            Part::Name { row },
        );
        for index in 0..sequence.len() {
            spawn_text(
                ctx,
                &(sequence.residue(index) as char).to_string(),
                true,
                layout.text,
                theme::TEXT_SECONDARY,
                Anchor::Center,
                layout.residue_pos(row, index),
                Part::Letter { row, index },
            );
        }
    }

    // A bar per target position, lit where a seed landed; a second row of bars
    // under the read, one per window, showing which windows found anything.
    for pos in 0..trace.target.len() {
        let center = layout.residue_pos(0, pos);
        ctx.commands.spawn((
            Sprite::from_color(theme::MATCH, Vec2::new(layout.advance * 0.8, 2.0)),
            Transform::from_xyz(center.x, center.y - layout.text * 0.72, 0.5),
            Visibility::Hidden,
            Mark::Seed { pos },
            ViewMarker::Kmer,
        ));
    }
    for window in 0..trace.window_count() {
        let center = layout.residue_pos(1, window);
        ctx.commands.spawn((
            Sprite::from_color(theme::MATCH, Vec2::new(layout.advance * 0.8, 2.0)),
            Transform::from_xyz(center.x, center.y - layout.text * 0.72, 0.5),
            Visibility::Hidden,
            Mark::Window { window },
            ViewMarker::Kmer,
        ));
    }

    let seed_legend = if trace.mismatches == 0 {
        LEGEND_SEED
    } else {
        LEGEND_TOLERANT
    };
    for (row, phrase) in [seed_legend, LEGEND_WINDOW].iter().enumerate() {
        spawn_label(
            ctx,
            phrase.get(ctx.lang),
            false,
            layout.text * 0.62,
            theme::TEXT_DIM,
            Anchor::West,
            layout.legend_pos(row),
        );
    }

    spawn_label(
        ctx,
        INDEX_TITLE.get(ctx.lang),
        false,
        layout.text * 0.7,
        theme::TEXT_DIM,
        Anchor::West,
        Vec2::new(layout.index_x, layout.title_y),
    );

    for row in 0..layout.index_rows {
        spawn_label(
            ctx,
            &format!("{}  {}", trace.index[row], trace.counts[row]),
            true,
            layout.text * 0.78,
            theme::TEXT_SECONDARY,
            Anchor::West,
            layout.index_pos(row),
        );
    }
}

/// Repaints the strips and the two rows of bars.
///
/// Only colour moves: the letters, the names and the index never change what
/// they say, so their positions are settled once at build time.
pub fn sync(
    demo: Res<Demo>,
    mut parts: Query<(&Part, &mut TextColor), Without<Mark>>,
    mut marks: Query<
        (&Mark, &mut Transform, &mut Visibility, &mut Sprite),
        Without<Part>,
    >,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let trace = &state.trace;
    let layout = state.layout;
    let exact = trace.exact_covered();
    let seeds = trace.covered();
    // `Some(true)` exact, `Some(false)` one letter off, `None` untouched.
    let covered = |pos: usize| {
        if exact.iter().any(|(start, end)| pos >= *start && pos < *end) {
            Some(true)
        } else if seeds.iter().any(|(start, end)| pos >= *start && pos < *end) {
            Some(false)
        } else {
            None
        }
    };

    for (mark, mut transform, mut visibility, mut sprite) in &mut marks {
        let (color, at) = match *mark {
            Mark::Seed { pos } => (
                match covered(pos) {
                    Some(true) => Some(theme::MATCH),
                    Some(false) => Some(theme::ACCENT),
                    None => None,
                },
                layout.residue_pos(0, pos),
            ),
            // A missed window gets a dim bar rather than none: the point of the
            // example is that a window can find nothing at all.
            Mark::Window { window } => {
                let probe = &trace.probes[window];
                let color = if probe.is_hit() {
                    theme::MATCH
                } else if probe.is_seed() {
                    theme::ACCENT
                } else {
                    theme::GAP
                };
                (Some(color), layout.residue_pos(1, window))
            }
        };
        match color {
            Some(color) => {
                *visibility = Visibility::Visible;
                sprite.color = color;
            }
            None => *visibility = Visibility::Hidden,
        }
        transform.translation.x = at.x;
        transform.translation.y = at.y - layout.text * 0.72;
    }

    for (part, mut color) in &mut parts {
        color.0 = match *part {
            Part::Letter { row: 1, .. } => theme::TEXT_SECONDARY,
            Part::Letter { index, .. } => match covered(index) {
                Some(true) => theme::MATCH,
                Some(false) => theme::ACCENT,
                None => theme::TEXT_SECONDARY,
            },
            Part::Name { row: 1 } => theme::TEXT_SECONDARY,
            Part::Name { .. } => theme::TEXT_DIM,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame() -> Frame {
        Frame::of(Vec2::new(1600.0, 900.0), PAGE)
    }

    #[test]
    fn the_index_follows_the_strips_without_running_off_the_page() {
        let frame = frame();
        let layout = KmerLayout::compute(&frame, 21, 18);
        let target_end = layout.residue_pos(0, 20).x + layout.advance * 0.5;
        assert!(
            target_end + 40.0 < layout.index_x,
            "the index sits on the strip"
        );
        assert!(layout.index_x > layout.residue_pos(0, 0).x);
        assert!(layout.residue_pos(1, 0).y < layout.residue_pos(0, 0).y);
        assert!(layout.name_pos(0).x < layout.residue_pos(0, 0).x);
        // Both ends of the list, and the word over it, on the page.
        let last = layout.index_pos(17).y;
        assert!(last > frame.main.min.y + 20.0, "{last}");
        assert!(layout.title_y < frame.main.max.y);
    }

    /// The pair -- strips, legend and list -- is centred on the canvas as one
    /// figure: the screen has no footer, so the picture owns the whole height.
    #[test]
    fn the_pair_is_centred_on_the_canvas() {
        let frame = frame();
        let layout = KmerLayout::compute(&frame, 21, 18);
        let top = layout.index_y;
        let bottom = layout.index_pos(17).y;
        let middle = (top + bottom) * 0.5;
        assert!(
            (middle - frame.main.center().y).abs() < 1.0,
            "list centre {middle} vs canvas centre {}",
            frame.main.center().y
        );
        let strips =
            (layout.target_y + layout.text * 0.5 + layout.legend_pos(1).y - 8.0) * 0.5;
        assert!((strips - frame.main.center().y).abs() < 12.0);
        // And the group is horizontally centred, gutter and list included.
        let left = layout.name_pos(0).x - 60.0;
        let right = layout.index_x + 116.0;
        assert!(((left + right) * 0.5).abs() < 40.0, "{left} .. {right}");
    }

    #[test]
    fn the_panel_counts_windows_and_seeds() {
        let demo = Demo::new(&Options {
            scene: Some("kmer".to_owned()),
            ..Default::default()
        });
        assert_eq!(demo.timeline_len(), 1, "the pass has no clock");
        let rows = demo.stats(0, Lang::En);
        assert_eq!(rows[0], "k 4 · exact");
        assert!(rows[1].starts_with("index "), "{}", rows[1]);
        assert_eq!(rows[3], "seeds 5/7");
        // Every probe paid for, against the table it replaces.
        assert_eq!(rows[4], "7 lookups / 210 cells");
        assert_eq!(demo.stats(0, Lang::En), demo.stats(99, Lang::En));
    }

    #[test]
    fn the_line_names_the_seeds_in_one_go() {
        let demo = Demo::new(&Options {
            scene: Some("kmer".to_owned()),
            ..Default::default()
        });
        let zh = demo.narration(0, Lang::Zh);
        assert!(zh.contains("7 个窗口里 5 个成了种子"), "{zh}");
        let en = demo.narration(0, Lang::En);
        assert!(en.contains("5"), "{en}");
    }

    /// The tolerant example reports exact seeds, the ones tolerance added, and
    /// what the extra lookups cost against a full table.
    #[test]
    fn the_tolerant_panel_shows_both_kinds_of_seed_and_the_price() {
        let demo = Demo::new(&Options {
            scene: Some("kmer".to_owned()),
            example: Some("kmer-sloppy".to_owned()),
            ..Default::default()
        });
        let rows = demo.stats(0, Lang::En);
        assert_eq!(rows[3], "seeds 5+2/7");
        assert_eq!(rows[4], "91 lookups / 210 cells");
        assert_eq!(rows[0], "k 4 · tol 1");
        // The strict example keeps the same five lines, a seventh of the probes.
        let strict = Demo::new(&Options {
            scene: Some("kmer".to_owned()),
            ..Default::default()
        });
        let strict_rows = strict.stats(0, Lang::En);
        assert_eq!(strict_rows.len(), 5);
        assert_eq!(strict_rows[4], "7 lookups / 210 cells");
    }

    /// The button walks the four settings: tolerance first at the same `k`, then the
    /// window length up and down, then home. Changing the example puts the
    /// dials back where that example defines them.
    #[test]
    fn the_m_key_walks_four_settings_one_dial_at_a_time() {
        let mut demo = Demo::new(&Options {
            scene: Some("kmer".to_owned()),
            ..Default::default()
        });
        assert_eq!(demo.stats(0, Lang::En)[0], "k 4 · exact");
        assert_eq!(demo.stats(0, Lang::Zh)[0], "k 4 · 严格");
        let windows = |demo: &Demo| demo.stats(0, Lang::En)[2].clone();
        let baseline = windows(&demo);
        assert_eq!(baseline, "windows 7");

        // Same k, so the same windows; only the allowance moved.
        demo.turn(0);
        assert_eq!(demo.stats(0, Lang::En)[0], "k 4 · tol 1");
        assert_eq!(windows(&demo), baseline);
        let tolerant = demo.stats(0, Lang::En);
        assert_eq!(tolerant[3], "seeds 5+2/7");
        assert_eq!(tolerant[4], "91 lookups / 210 cells");

        // Longer window: fewer windows to walk.
        demo.turn(0);
        assert_eq!(demo.stats(0, Lang::En)[0], "k 5 · exact");
        assert_eq!(windows(&demo), "windows 6");
        assert_eq!(demo.stats(0, Lang::En)[3], "seeds 3/6");

        // Shorter window: more of them, and more seeds.
        demo.turn(0);
        assert_eq!(demo.stats(0, Lang::En)[0], "k 3 · exact");
        assert_eq!(windows(&demo), "windows 8");
        assert_eq!(demo.stats(0, Lang::En)[3], "seeds 7/8");

        // Fourth press comes home to the same table and the same trace.
        demo.turn(0);
        assert_eq!(demo.stats(0, Lang::En)[0], "k 4 · exact");
        assert_eq!(windows(&demo), baseline);
        assert_eq!(demo.current().revision(), 4);

        // An example carries its own dials; picking one resets the override.
        demo.turn(0);
        assert_eq!(demo.stats(0, Lang::En)[0], "k 4 · tol 1");
        demo.next_example();
        assert_eq!(
            demo.stats(0, Lang::En)[0],
            "k 4 · tol 1",
            "sloppy is tolerant"
        );
        demo.next_example();
        assert_eq!(demo.stats(0, Lang::En)[0], "k 3 · exact", "short uses k=3");
    }

    /// `--k` opens on a window length of its own, and the example still owns
    /// the tolerance the command line did not name.
    #[test]
    fn the_command_line_can_open_on_a_longer_window() {
        let long = Demo::new(&Options {
            scene: Some("kmer".to_owned()),
            k: Some(5),
            ..Default::default()
        });
        assert_eq!(long.stats(0, Lang::En)[0], "k 5 · exact");
        assert_eq!(long.stats(0, Lang::Zh)[0], "k 5 · 严格");

        let mixed = Demo::new(&Options {
            scene: Some("kmer".to_owned()),
            example: Some("kmer-sloppy".to_owned()),
            k: Some(3),
            ..Default::default()
        });
        assert_eq!(mixed.stats(0, Lang::En)[0], "k 3 · tol 1");
        // Once the button is pressed it owns both dials, so a stale `--k` cannot
        // pin the window length for the rest of the run. `k 3` with tolerance
        // is a setting the cycle does not hold, so the walk starts over.
        let mut mixed = mixed;
        mixed.turn(0);
        assert_eq!(mixed.stats(0, Lang::En)[0], "k 4 · exact");
    }

    /// A window rescued by tolerance is drawn as a tinted bar, not a green one:
    /// the panel counts it apart from the exact seeds.
    #[test]
    fn a_window_rescued_by_tolerance_is_counted_apart() {
        let demo = Demo::new(&Options {
            scene: Some("kmer".to_owned()),
            example: Some("kmer-sloppy".to_owned()),
            ..Default::default()
        });
        let Some(state) = demo.driver::<State>() else {
            panic!("the k-mer scene is not loaded");
        };
        let rescued: Vec<&helixplay_core::kmer::Probe> = state
            .trace
            .probes
            .iter()
            .filter(|probe| !probe.is_hit() && !probe.near.is_empty())
            .collect();
        assert!(!rescued.is_empty(), "the tolerant example must rescue one");
        // `5+2` in the panel is five exact plus these.
        for probe in &rescued {
            assert!(probe.is_seed(), "{} seeds under tolerance", probe.kmer);
        }
        let line = demo.narration(0, Lang::Zh);
        assert!(line.contains("7 个窗口里 7 个成了种子"), "{line}");
    }
}
