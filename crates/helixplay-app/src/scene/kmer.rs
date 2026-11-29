//! k-mer seeding: find the few places worth aligning, then align there.
//!
//! The screen is two strips of letters and an index beside them. Every tick
//! slides the query's window one residue right and looks the k-mer up: a hit
//! marks the target, a miss skips. Behind the strips the panel puts the probes
//! spent against the cells a full table would need — that comparison is the
//! reason the index exists, and it only holds while a probe is a hash lookup
//! rather than a walk along the target.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use helixplay_core::kmer::{EXAMPLES, KmerTrace, Params};

use crate::cli::Options;
use crate::loc::{Lang, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Demo, Driver, Knob, Meta, Phase, Scene, ViewMarker};
use crate::theme;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Kmer,
    name: Phrase::new("k-mer 种子", "k-mer seeds"),
    subtitle: Phrase::new("k-mer 种子 · 先筛后比", "k-mer seeds · screen, then align"),
    tagline: Phrase::new(
        "先用 k 个字找候选，只在候选处细比",
        "Find candidates with k letters, then align only there",
    ),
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
    "方框：read 正在查的 k 个字",
    "box: the k letters the read is looking up",
);
/// The question, asked before the first window moves.
const OPENING: Phrase = Phrase::new(
    "问：两条长序列逐格比对太贵，能不能先只算几处？",
    "Q: cell-by-cell alignment of two long strings is expensive — can we compute only a few spots?",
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
    "两条长序列逐格比对的格子数是长度相乘。绝大多数格子离任何合理比对都很远，先花很小的代价把它们排除掉。",
    "Cell-by-cell alignment of two long strings has length times length cells. Nearly all of them are far from any sensible alignment; rule them out cheaply first.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "做法：把 ref 切成 k 个字母的重叠片，建成右边那张索引表；再把 read 的每个窗口拿去查，查到的地方就叫种子。",
    "The method: cut the reference into overlapping k-letter slices, keep the index on the right, then look up each window of the read. A match is called a seed.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "索引只认一模一样的 k 个字，错一个字母就查不到。容错不是重扫 ref：把窗口的每个单字母变体都拿去查表。",
    "The index only finds identical k-mers: one wrong letter and the lookup misses. Tolerance is not a rescan of the reference — every single-letter variant of the window is looked up instead.",
);
const HANDOUT_4: Phrase = Phrase::new(
    "先猜：容错一位要付多少？k=4 时每窗 1 次变 13 次。用控制条上的 k 换四档，同一段读长查出 5、7、3、7 个种子。",
    "Guess first: what does one mismatch cost? At k=4 a window goes from one lookup to thirteen. Press M to move one dial at a time: the same read seeds 5, 7, 3, 7 times.",
);

/// Seeding state: which example, which setting, and the trace they produce.
pub struct State {
    index: usize,
    params: Params,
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
        let layout = KmerLayout::compute(
            Vec2::new(1600.0, 900.0),
            trace.target.len(),
            trace.index.len(),
        );
        Self {
            index: 0,
            params,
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
            Vec2::new(1600.0, 900.0),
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
        self.trace.timeline_len()
    }

    fn phase(&self, _tick: usize) -> Phase {
        Phase::Scan
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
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
                trace.hits_until(tick),
                trace.window_count()
            ));
        } else {
            // `5+2` reads as "five exact, two more only because a letter may
            // differ"; both count as seeds, which is why the second number is
            // not part of the first.
            let exact = trace.hits_until(tick);
            let seeds = trace.seeds_until(tick);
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
            Lang::Zh => format!(
                "查表 {} 次 / 逐格 {}",
                trace.lookups_until(tick),
                trace.cells()
            ),
            Lang::En => format!(
                "{} lookups / {} cells",
                trace.lookups_until(tick),
                trace.cells()
            ),
        });
        rows
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let trace = &self.trace;
        if tick == 0 {
            return match (lang, trace.mismatches) {
                (Lang::Zh, 0) => format!(
                    "{}：先把 {} 的每个 {} 字片记进索引，共 {} 片",
                    OPENING.get(lang),
                    trace.target.name(),
                    trace.k,
                    trace.index.len()
                ),
                (Lang::Zh, _) => format!(
                    "{}：索引 {} 片；这次允许差一位，每个窗口要查 {} 次表",
                    OPENING.get(lang),
                    trace.index.len(),
                    trace.lookups_per_window()
                ),
                (Lang::En, 0) => format!(
                    "{} The index of {} holds {} distinct {}-letter slices",
                    OPENING.get(lang),
                    trace.target.name(),
                    trace.index.len(),
                    trace.k
                ),
                (Lang::En, _) => format!(
                    "{} The index holds {} slices; tolerating one mismatch costs {} lookups per window",
                    OPENING.get(lang),
                    trace.index.len(),
                    trace.lookups_per_window()
                ),
            };
        }
        let Some(probe) = trace.probe_at(tick) else {
            return String::new();
        };
        if tick + 1 == trace.timeline_len() {
            let done = if trace.mismatches == 0 {
                DONE
            } else {
                DONE_NEAR
            };
            return format!(
                "{}：{} 个窗口里 {} 个成了种子",
                done.get(lang),
                trace.window_count(),
                trace.seeds_until(tick)
            );
        }
        let separator = match lang {
            Lang::Zh => "、",
            Lang::En => ", ",
        };
        let list = |positions: &[usize]| {
            positions
                .iter()
                .map(|at| at.to_string())
                .collect::<Vec<_>>()
                .join(separator)
        };
        if probe.is_hit() {
            match lang {
                Lang::Zh => format!(
                    "窗口 {} {}：{} 也有，位置 {} → 一个种子",
                    probe.at + 1,
                    probe.kmer,
                    trace.target.name(),
                    list(&probe.hits)
                ),
                Lang::En => format!(
                    "window {} {}: also in {}, at {} — a seed",
                    probe.at + 1,
                    probe.kmer,
                    trace.target.name(),
                    list(&probe.hits)
                ),
            }
        } else if !probe.near.is_empty() {
            match lang {
                Lang::Zh => format!(
                    "窗口 {} {}：ref 里没有一样的，位置 {} 只差一位 → 也算种子",
                    probe.at + 1,
                    probe.kmer,
                    list(&probe.near)
                ),
                Lang::En => format!(
                    "window {} {}: not in {}, but {} is one letter off — still a seed",
                    probe.at + 1,
                    probe.kmer,
                    trace.target.name(),
                    list(&probe.near)
                ),
            }
        } else {
            match (lang, trace.mismatches) {
                (Lang::Zh, 0) => {
                    format!("窗口 {} {}：索引里没有 → 跳过", probe.at + 1, probe.kmer)
                }
                (Lang::Zh, _) => format!(
                    "窗口 {} {}：连同差一位的都没有 → 跳过",
                    probe.at + 1,
                    probe.kmer
                ),
                (Lang::En, 0) => format!(
                    "window {} {}: not in the index — skipped",
                    probe.at + 1,
                    probe.kmer
                ),
                (Lang::En, _) => format!(
                    "window {} {}: nothing even one letter off — skipped",
                    probe.at + 1,
                    probe.kmer
                ),
            }
        }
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
        self.layout = KmerLayout::compute(
            ctx.window,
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
    /// Left edge of the index list.
    pub index_x: f32,
    /// Vertical centre of the first index row.
    pub index_y: f32,
    /// Vertical step between index rows.
    pub index_step: f32,
    /// Rows the index list shows.
    pub index_rows: usize,
}

impl Default for KmerLayout {
    fn default() -> Self {
        Self::compute(Vec2::new(1600.0, 900.0), 21, 18)
    }
}

impl KmerLayout {
    /// Splits the window into a strip on the left and an index on the right.
    pub fn compute(window: Vec2, target_len: usize, index_rows: usize) -> Self {
        let strip_w = (window.x * 0.5 - 90.0).max(120.0);
        let advance = (strip_w / target_len.max(1) as f32).min(MAX_ADVANCE);
        let left = -window.x * 0.5 + 128.0;
        let rows = index_rows.max(1);
        // Keep the list inside the band the HUD leaves free.
        let index_step = (380.0 / rows as f32).clamp(14.0, 22.0);
        Self {
            advance,
            text: (advance * 0.62).clamp(10.0, 22.0),
            left,
            target_y: -20.0,
            query_y: -100.0,
            index_x: left + target_len.max(1) as f32 * advance + 70.0,
            index_y: 160.0,
            index_step,
            index_rows: rows,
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
}

/// A residue on either strip, a record name, or one line of the index.
#[derive(Component)]
pub enum Part {
    /// Residue `index` of strip `row`.
    Letter { row: usize, index: usize },
    /// Record name at the left of strip `row`.
    Name { row: usize },
    /// One line of the index list.
    IndexRow { row: usize },
}

/// Bar under one target position; separate from [`Part`] because it carries no
/// text and the repaint systems must not share a query.
#[derive(Component)]
pub struct SeedMark {
    /// Target position the bar sits under.
    pub pos: usize,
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
        ctx.commands.spawn((
            Text2d::new(sequence.name()),
            TextFont {
                font: ctx.font.clone().into(),
                font_size: (layout.text * 0.72).into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            Transform::from_xyz(name.x, name.y, 1.0),
            Part::Name { row },
            ViewMarker::Kmer,
        ));
        for index in 0..sequence.len() {
            let pos = layout.residue_pos(row, index);
            ctx.commands.spawn((
                Text2d::new((sequence.residue(index) as char).to_string()),
                TextFont {
                    font: ctx.mono.clone().into(),
                    font_size: layout.text.into(),
                    ..default()
                },
                TextColor(theme::TEXT_SECONDARY),
                Transform::from_xyz(pos.x, pos.y, 1.0),
                Part::Letter { row, index },
                ViewMarker::Kmer,
            ));
        }
    }

    for pos in 0..trace.target.len() {
        let center = layout.residue_pos(0, pos);
        ctx.commands.spawn((
            Sprite::from_color(theme::MATCH, Vec2::new(layout.advance * 0.8, 2.0)),
            Transform::from_xyz(center.x, center.y - layout.text * 0.72, 0.5),
            Visibility::Hidden,
            SeedMark { pos },
            ViewMarker::Kmer,
        ));
    }

    let seed_legend = if trace.mismatches == 0 {
        LEGEND_SEED
    } else {
        LEGEND_TOLERANT
    };
    for (row, phrase) in [seed_legend, LEGEND_WINDOW].iter().enumerate() {
        let pos = layout.residue_pos(1, 0);
        ctx.commands.spawn((
            Text2d::new(phrase.get(ctx.lang)),
            TextFont {
                font: ctx.font.clone().into(),
                font_size: (layout.text * 0.62).into(),
                ..default()
            },
            TextColor(theme::TEXT_DIM),
            // Left-aligned from the strip's first residue: a centred line of
            // prose this long runs off the window edge.
            Anchor::CENTER_LEFT,
            Transform::from_xyz(pos.x - 14.0, pos.y - 62.0 - row as f32 * 24.0, 1.0),
            ViewMarker::Kmer,
        ));
    }

    let title = layout.index_pos(0);
    ctx.commands.spawn((
        Text2d::new(INDEX_TITLE.get(ctx.lang)),
        TextFont {
            font: ctx.font.clone().into(),
            font_size: (layout.text * 0.7).into(),
            ..default()
        },
        TextColor(theme::TEXT_DIM),
        Transform::from_xyz(title.x, title.y + layout.index_step * 1.6, 1.0),
        ViewMarker::Kmer,
    ));

    for row in 0..layout.index_rows {
        let pos = layout.index_pos(row);
        ctx.commands.spawn((
            Text2d::new(format!("{}  {}", trace.index[row], trace.counts[row])),
            TextFont {
                font: ctx.mono.clone().into(),
                font_size: (layout.text * 0.78).into(),
                ..default()
            },
            TextColor(theme::TEXT_SECONDARY),
            Transform::from_xyz(pos.x, pos.y, 1.0),
            Part::IndexRow { row },
            ViewMarker::Kmer,
        ));
    }
}

/// Repaints the strips, the index and the seed bars for the current tick.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    mut gizmos: Gizmos,
    mut parts: Query<(&Part, &mut Text2d, &mut TextColor), Without<SeedMark>>,
    mut bars: Query<
        (&SeedMark, &mut Transform, &mut Visibility, &mut Sprite),
        Without<Part>,
    >,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let trace = &state.trace;
    let layout = state.layout;
    let tick = playback.tick();
    let probe = trace.probe_at(tick);
    let exact = trace.exact_seeds(tick);
    let seeds = trace.seeds(tick);
    // `Some(true)` exact, `Some(false)` one letter off, `None` untouched.
    let seeded = |pos: usize| {
        if exact.iter().any(|(start, end)| pos >= *start && pos < *end) {
            Some(true)
        } else if seeds.iter().any(|(start, end)| pos >= *start && pos < *end) {
            Some(false)
        } else {
            None
        }
    };

    for (seed, mut transform, mut visibility, mut sprite) in &mut bars {
        match seeded(seed.pos) {
            Some(is_exact) => {
                *visibility = Visibility::Visible;
                sprite.color = if is_exact {
                    theme::MATCH
                } else {
                    theme::ACCENT
                };
            }
            None => *visibility = Visibility::Hidden,
        }
        let center = layout.residue_pos(0, seed.pos);
        transform.translation.x = center.x;
        transform.translation.y = center.y - layout.text * 0.72;
    }

    for (part, mut text, mut color) in &mut parts {
        match *part {
            Part::Letter { row, index } => {
                let inside = probe.is_some_and(|probe| {
                    row == 1 && index >= probe.at && index < probe.at + trace.k
                });
                color.0 = if inside {
                    theme::WARM
                } else if row == 1 {
                    theme::TEXT_SECONDARY
                } else {
                    match seeded(index) {
                        Some(true) => theme::MATCH,
                        Some(false) => theme::ACCENT,
                        None => theme::TEXT_SECONDARY,
                    }
                };
            }
            Part::Name { row } => {
                color.0 = if row == 1 && probe.is_some() {
                    theme::TEXT_SECONDARY
                } else {
                    theme::TEXT_DIM
                };
            }
            Part::IndexRow { row } => {
                let current = probe.is_some_and(|probe| trace.index[row] == probe.kmer);
                color.0 = if current {
                    theme::WARM
                } else {
                    theme::TEXT_SECONDARY
                };
                if text.0.is_empty() {
                    text.0 = format!("{}  {}", trace.index[row], trace.counts[row]);
                }
            }
        }
    }

    if let Some(probe) = probe {
        let first = layout.residue_pos(1, probe.at);
        let last = layout.residue_pos(1, probe.at + trace.k - 1);
        let half = Vec2::new(
            (last.x - first.x) * 0.5 + layout.advance * 0.46,
            layout.text * 0.75,
        );
        gizmos.rect_2d((first + last) * 0.5, half * 2.0, theme::WARM);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_strips_and_the_index_stay_in_their_halves() {
        let window = Vec2::new(1600.0, 900.0);
        let layout = KmerLayout::compute(window, 21, 18);
        let target_end = layout.residue_pos(0, 20).x;
        assert!(target_end < layout.index_x, "{window:?}");
        assert!(layout.index_x < window.x * 0.5);
        assert!(layout.residue_pos(1, 0).y < layout.residue_pos(0, 0).y);
        assert!(layout.name_pos(0).x < layout.residue_pos(0, 0).x);
    }

    #[test]
    fn the_panel_counts_windows_and_seeds() {
        let demo = Demo::new(&Options {
            scene: Some("kmer".to_owned()),
            ..Default::default()
        });
        let first = demo.stats(0, Lang::En);
        assert_eq!(first[0], "k 4 · exact");
        assert!(first[1].starts_with("index "), "{}", first[1]);
        assert!(first[3].ends_with("0/7"), "{}", first[3]);
        // Nothing probed yet, and the table it replaces is the whole grid.
        assert_eq!(first[4], "0 lookups / 210 cells");

        let last = demo.stats(demo.timeline_len() - 1, Lang::En);
        assert!(!last[3].ends_with("0/7"), "{}", last[3]);
        assert_eq!(last[4], "7 lookups / 210 cells");
    }

    #[test]
    fn the_caption_opens_with_the_question_and_names_the_hits() {
        let demo = Demo::new(&Options {
            scene: Some("kmer".to_owned()),
            ..Default::default()
        });
        assert!(demo.narration(0, Lang::Zh).contains('？'));
        assert!(demo.narration(1, Lang::Zh).contains("窗口"));
        let last = demo.narration(demo.timeline_len() - 1, Lang::Zh);
        assert!(last.contains("种子"), "{last}");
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
        let last = demo.stats(demo.timeline_len() - 1, Lang::En);
        assert_eq!(last[3], "seeds 5+2/7");
        assert_eq!(last[4], "91 lookups / 210 cells");
        // One window costs thirteen probes, not one: that is the price the
        // handout asks the reader to guess.
        assert_eq!(demo.stats(1, Lang::En)[4], "13 lookups / 210 cells");
        // The strict example keeps the same five lines, a seventh of the probes.
        let strict = Demo::new(&Options {
            scene: Some("kmer".to_owned()),
            ..Default::default()
        });
        let strict_last = strict.stats(strict.timeline_len() - 1, Lang::En);
        assert_eq!(strict_last.len(), 5);
        assert_eq!(strict_last[4], "7 lookups / 210 cells");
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
        let baseline = demo.timeline_len();
        assert_eq!(demo.stats(0, Lang::En)[0], "k 4 · exact");
        assert_eq!(demo.stats(0, Lang::Zh)[0], "k 4 · 严格");

        // Same k, so the same windows; only the allowance moved.
        demo.turn(0);
        assert_eq!(demo.stats(0, Lang::En)[0], "k 4 · tol 1");
        assert_eq!(demo.timeline_len(), baseline);
        let tolerant = demo.stats(demo.timeline_len() - 1, Lang::En);
        assert_eq!(tolerant[3], "seeds 5+2/7");
        assert_eq!(tolerant[4], "91 lookups / 210 cells");

        // Longer window: fewer windows to walk.
        demo.turn(0);
        assert_eq!(demo.stats(0, Lang::En)[0], "k 5 · exact");
        assert!(demo.timeline_len() < baseline, "{}", demo.timeline_len());
        let long = demo.stats(demo.timeline_len() - 1, Lang::En);
        assert_eq!(long[3], "seeds 3/6");

        // Shorter window: more of them, and more seeds.
        demo.turn(0);
        assert_eq!(demo.stats(0, Lang::En)[0], "k 3 · exact");
        assert!(demo.timeline_len() > baseline, "{}", demo.timeline_len());
        let short = demo.stats(demo.timeline_len() - 1, Lang::En);
        assert_eq!(short[3], "seeds 7/8");

        // Fourth press comes home to the same table and the same trace.
        demo.turn(0);
        assert_eq!(demo.stats(0, Lang::En)[0], "k 4 · exact");
        assert_eq!(demo.timeline_len(), baseline);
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

    #[test]
    fn a_window_rescued_by_tolerance_says_so() {
        let demo = Demo::new(&Options {
            scene: Some("kmer".to_owned()),
            example: Some("kmer-sloppy".to_owned()),
            ..Default::default()
        });
        // Window 5 is `ATTT`: no exact hit, one target slice one letter off.
        let line = demo.narration(5, Lang::Zh);
        assert!(line.contains("差一位"), "{line}");
        assert!(line.contains("种子"), "{line}");
        // Window 1 matches exactly; its line must not mention tolerance.
        let exact = demo.narration(1, Lang::Zh);
        assert!(!exact.contains("差一位"), "{exact}");
    }
}
