//! Base quality: how much a letter is worth.
//!
//! The pileup is the same shape the phasing screen uses - reads in rows, sites
//! in columns - but that screen reads the letters alone. Here every letter
//! carries the score the sequencer gave it, and the screen folds those scores
//! into a belief about one disputed site. Two weak votes for `A` lose to one
//! strong vote for `G`, and the written answer is a probability, not a count.
//!
//! The frame is meant to be checked, not admired: the four bars at the right
//! are the belief at the disputed site and sum to one, the vote line under them
//! is what counting would have said, and the two disagreeing is the whole
//! lesson.
//!
//! The picture — position row, reference row, read labels, the rule, every cell,
//! the gauge inside it, the tracks and the four bars — is
//! `assets/scenes/phred/figure.hxs`. It rebinds on every tick, because a cell's
//! tint and a bar's length *are* the replay. What stays here is the text that
//! repaints: the letters and scores inside the cells, the consensus row, and the
//! panel's verdict, vote and note.
//!
//! The shape of it — how wide a chip is, how far apart two rows sit, how much
//! room the base labels and the values take in the bar column — is
//! `assets/scenes/phred/layout.txt`. Rows and columns are not in that file:
//! they are the data, and `Board::compute` is handed the read count.

use bevy::prelude::*;
use helixplay_core::phred::{self, BASES, Example, Step, Trace};
use helixsvg::{Anchor, Var, Vars};

use crate::ink;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Loc, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Category, Demo, Meta, Phase, Scene, ViewMarker};
use crate::scene_figure;
use crate::scene_layout::{self, Geometry, Shape, lead};
use crate::scene_story::{Model, Story};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// The pileup in the wide slot, the belief panel in the narrow one: the reads
/// are the evidence, the panel is what the evidence is worth. No footer band,
/// so the two columns take the whole body.
const PAGE: Template = Template::FigureSidebar;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Phred,
    name: Phrase::asset("phred", "name"),
    subtitle: Phrase::asset("phred", "subtitle"),
    tagline: Phrase::asset("phred", "tagline"),
    template: PAGE,
    category: Category::Variation,
    aliases: &["phred", "quality", "consensus", "pileup", "baseq"],
    handout: &[],
};

/// Row label for the consensus line.
const CONSENSUS: Phrase = Phrase::asset("phred", "consensus");
/// Stats and panel labels.
const READS: Phrase = Phrase::asset("phred", "reads");
const DEPTH: Phrase = Phrase::asset("phred", "depth");
const EVIDENCE: Phrase = Phrase::asset("phred", "evidence");
const RESULT: Phrase = Phrase::asset("phred", "result");
const CALLED: Phrase = Phrase::asset("phred", "called");
const VOTE: Phrase = Phrase::asset("phred", "vote");
const TIE: Phrase = Phrase::asset("phred", "tie");
const REFERENCE: Phrase = Phrase::asset("phred", "reference");
const BAR_CAPTION: Phrase = Phrase::asset("phred", "bar_caption");
const CALL_CAPTION: Phrase = Phrase::asset("phred", "call_caption");

/// Depths of the two layers the figure names: what the marks are read against,
/// and the marks.
const DEPTHS: [f32; 2] = [0.2, 0.4];

/// A piece of text the replay rewrites.
#[derive(Component)]
pub enum Part {
    /// The base printed in one pileup cell.
    CellBase { read: usize, site: usize },
    /// The score printed beside it.
    CellQ { read: usize, site: usize },
    /// One letter of the consensus line.
    Consensus { site: usize },
    /// Share of belief printed after a bar.
    BarValue { base: usize },
    /// The headline: which base this site is called as.
    Verdict,
    /// The error rate that headline stands on.
    Quality,
    /// What counting the reads would have said.
    Votes,
    /// One line saying how the two answers compare.
    Note,
}

/// Geometry of the pileup and the belief panel.
#[derive(Clone, Copy)]
pub struct Board {
    /// Left edge of the read labels.
    pub label_x: f32,
    /// Centre of the first site column.
    pub column_left: f32,
    /// Distance between site columns.
    pub column_gap: f32,
    /// Size of one pileup cell.
    pub cell: Vec2,
    /// Baseline of the position numbers.
    pub pos_line: f32,
    /// Height of the reference row.
    pub ref_line: f32,
    /// Centre of the first read row.
    pub read_top: f32,
    /// Distance between read rows.
    pub read_gap: f32,
    /// Baseline of the consensus row.
    pub consensus_line: f32,
    /// Baseline of the caption under the consensus row.
    pub caption_line: f32,
    /// Left edge of the belief bars.
    pub panel_left: f32,
    /// Right edge of the base labels, left of the bars.
    pub bar_label_x: f32,
    /// Width of a bar at probability one.
    pub bar_width: f32,
    /// Height of a bar.
    pub bar_height: f32,
    /// Centre height of the four bars.
    pub bars: [f32; 4],
    /// Baseline of the panel heading.
    pub heading_line: f32,
    /// Baseline of the verdict.
    pub verdict_line: f32,
    /// Baseline of the error rate under the verdict.
    pub quality_line: f32,
    /// Baseline of the vote line.
    pub vote_line: f32,
    /// Baseline of the comparison line.
    pub note_line: f32,
    /// Baseline of the caption under the bars.
    pub bar_caption_line: f32,
    /// Font size for residues and bars.
    pub number: f32,
    /// Font size for labels and captions.
    pub text: f32,
    /// Font size for positions and scores.
    pub small: f32,
}

impl Board {
    /// Places the pileup in the wide slot and the belief panel in the narrow
    /// one.
    ///
    /// This screen writes nothing under its picture — the closing sentence is
    /// the narration line, which the HUD draws outside the frame — so both
    /// slots take the whole body instead of stopping at the footer's first
    /// line. They start on the frame's heading and end on the slot's bottom
    /// edge together: that is what keeps the two halves from drifting apart
    /// when an example has three reads instead of six.
    ///
    /// Every size comes from `assets/scenes/phred/layout.txt`; what is left
    /// here is the arithmetic that turns a shape into positions.
    pub fn compute(frame: &Frame, reads: usize, shape: &Geometry) -> Self {
        assert_eq!(
            shape.shape,
            Shape::GridBars,
            "phred's layout.txt asks for a shape this screen cannot lay out"
        );
        let canvas = frame.main;
        let column = frame.rail.unwrap_or(frame.main);
        let head = frame.head;

        let label_x = canvas.min.x + shape.label_inset;
        let column_left = label_x + shape.column_offset;
        let ref_line = head - lead::REF;
        // The rows hang off the reference line — they are what it heads — and
        // take the band's height between them, stopping a chip and a rule short
        // of the consensus row. Six reads land on that rule; three spread out
        // over the same band rather than leaving half the canvas empty.
        let band_top = ref_line - lead::BAND;
        let floor = canvas.min.y + lead::FLOOR;
        // Above this a pileup stops reading as a stack of reads and starts
        // reading as a list; a short example leaves the rest of the column
        // empty rather than throwing its three rows to the four corners.
        let (row_min, row_max) = shape.row_gap_limits;
        let read_gap = if reads > 1 {
            ((band_top - floor - lead::CLEARANCE) / (reads - 1) as f32)
                .clamp(row_min, row_max)
        } else {
            0.0
        };
        let read_top = band_top;
        let last_read = band_top - read_gap * reads.saturating_sub(1) as f32;
        let consensus_line = (last_read - lead::CLEARANCE).max(floor);
        let caption_line = consensus_line - lead::CAPTION;

        // The bars fill their own column: the base labels take `bar_label` px
        // and `0.00` the last `bar_value`, so the track is whatever the column
        // has left rather than a share of the whole window.
        let bar_label_x = column.min.x;
        let panel_left = bar_label_x + shape.bar_label;
        let bar_width =
            (column.width() - shape.bar_label - shape.bar_value).max(shape.bar_min);
        let verdict_line = head - lead::VERDICT;
        let quality_line = verdict_line - lead::QUALITY;
        let vote_line = consensus_line + lead::VOTE;
        let first_bar = quality_line - lead::FIRST_BAR;
        let last_bar = vote_line + lead::LAST_BAR;
        let bar_gap = ((first_bar - last_bar) / 3.0).max(lead::BAR_GAP_MIN);

        let (cell_min, cell_max) = shape.cell_height_limits;

        Self {
            label_x,
            column_left,
            column_gap: shape.cell + shape.cell_gap,
            cell: Vec2::new(
                shape.cell,
                (read_gap * shape.cell_height).clamp(cell_min, cell_max),
            ),
            pos_line: head,
            ref_line,
            read_top,
            read_gap,
            consensus_line,
            caption_line,
            panel_left,
            bar_label_x,
            bar_width,
            bar_height: shape.bar_height,
            bars: [
                first_bar,
                first_bar - bar_gap,
                first_bar - 2.0 * bar_gap,
                first_bar - 3.0 * bar_gap,
            ],
            heading_line: head,
            verdict_line,
            quality_line,
            vote_line,
            note_line: consensus_line,
            bar_caption_line: caption_line,
            number: shape.number,
            text: shape.text,
            small: shape.small,
        }
    }

    /// Centre of one site column.
    pub fn column_x(&self, site: usize) -> f32 {
        self.column_left + site as f32 * self.column_gap
    }

    /// Centre of read row `read` — the middle of its chips.
    pub fn read_y(&self, read: usize) -> f32 {
        self.read_top - read as f32 * self.read_gap
    }

    /// Baseline of read row `read`, shared by its label, its base and its
    /// score: three sizes on one line, so one line has one baseline.
    pub fn read_line(&self, read: usize) -> f32 {
        textgfx::baseline_of_middle(self.read_y(read), Face::Mono, self.number)
    }

    /// Baseline of a bar's letter and its value.
    pub fn bar_line(&self, base: usize) -> f32 {
        textgfx::baseline_of_middle(self.bars[base], Face::Mono, self.number * 1.05)
    }

    /// Height of the quality underline inside a read's chip.
    pub fn gauge_y(&self, read: usize) -> f32 {
        self.read_y(read) - self.cell.y * 0.38
    }
}

/// What this screen offers and how it says it.
///
/// The walk — which example is open, its run, its board, the rebuild after a
/// switch — belongs to [`Story`]. This type holds only what is `phred`'s own:
/// the reads, the sentence per tick, and the drawing.
pub struct Phred;

/// The open specimen and its run.
pub type State = Story<Phred>;

impl Model for Phred {
    type Trace = Trace;
    type Example = &'static phred::Example;
    type Plan = Board;

    const SCENE: Scene = Scene::Phred;
    const TEMPLATE: Template = PAGE;

    fn examples() -> &'static [Self::Example] {
        phred::EXAMPLES
    }

    fn id(example: &Self::Example) -> &'static str {
        example.id
    }

    fn name(example: &Self::Example, lang: Lang) -> &'static str {
        match lang {
            Lang::Zh => example.zh,
            Lang::En => example.en,
        }
    }

    fn trace(example: &'static Self::Example) -> Trace {
        phred::trace(example)
    }

    /// One row per read, one column per site: the board reads the specimen for
    /// its read count and the file for its cell shape.
    fn plan(frame: &Frame, example: &Self::Example, _trace: &Trace) -> Board {
        Board::compute(frame, example.reads.len(), scene_layout::geometry("phred"))
    }

    fn timeline_len(trace: &Trace) -> usize {
        trace.timeline_len()
    }

    /// One act all the way through: reads keep arriving, nothing else changes.
    fn phase(_trace: &Trace, _tick: usize) -> Phase {
        Phase::Weigh
    }

    fn stats(story: &Story<Self>, tick: usize, lang: Lang) -> Vec<String> {
        let example = story.example();
        let step = story.trace.step(tick);
        let focal = example.focal;
        vec![
            format!(
                "{} {}/{}",
                READS.get(lang),
                taken(example, tick),
                example.reads.len()
            ),
            format!("{} {}", DEPTH.get(lang), step.coverage[focal]),
            format!("{} {}", EVIDENCE.get(lang), belief_text(step)),
            match step.winner() {
                Some((base, _)) => {
                    format!("{} {base} Q{:.0}", RESULT.get(lang), step.q())
                }
                None => format!("{} —", RESULT.get(lang)),
            },
        ]
    }

    fn narration(story: &Story<Self>, tick: usize, lang: Lang) -> String {
        let example = story.example();
        let trace = &story.trace;
        if tick == 0 {
            return match lang {
                Lang::Zh => example.question.to_owned(),
                Lang::En => example.question_en.to_owned(),
            };
        }
        let last = trace.timeline_len() - 1;
        if tick == last {
            return closing_line(trace, example, lang);
        }
        let read = trace.step(tick).read.expect("a middle tick has a read");
        let entry = &example.reads[read];
        let step = trace.step(tick);
        let before = trace.step(tick - 1);
        let focal = example.focal;
        let place = site_text(example, focal);
        let now = belief_text(step);
        let id = entry.id;
        match (entry.from <= focal && focal <= entry.to, lang) {
            (false, Lang::Zh) => format!(
                "{id} 只覆盖 {}，没跨到{place}：那一格不动，还是 {now}。",
                span_text(entry)
            ),
            (false, Lang::En) => format!(
                "{id} covers {} only, short of the disputed site: that column does not move, still {now}.",
                span_text(entry)
            ),
            (true, lang) => {
                let call = example
                    .call(read, focal)
                    .expect("a read that covers the site has a call there");
                let changed = before.winner().map(|(base, _)| base)
                    != step.winner().map(|(base, _)| base);
                match (changed, lang) {
                    (true, Lang::Zh) => format!(
                        "{id} 在{place}读到 {}，Q{}——证据翻过来了：{now}。",
                        call.base, call.q
                    ),
                    (true, Lang::En) => format!(
                        "{id} calls {} at the disputed site with Q{} - the evidence turns over: {now}.",
                        call.base, call.q
                    ),
                    (false, Lang::Zh) => {
                        format!("{id} 在{place}读到 {}，Q{}：{now}。", call.base, call.q)
                    }
                    (false, Lang::En) => format!(
                        "{id} calls {} there with Q{}: {now}.",
                        call.base, call.q
                    ),
                }
            }
        }
    }

    fn paint(ctx: &mut BuildCtx, story: &Story<Self>) {
        draw(ctx, story);
    }
}

/// How many reads have been folded in by `tick`.
fn taken(example: &Example, tick: usize) -> usize {
    tick.min(example.reads.len())
}

/// The colour a base is drawn in, the same four the rest of the app uses.
fn base_color(base: char) -> Color {
    match base {
        'A' => theme::BASE_COLORS[2],
        'C' => theme::BASE_COLORS[1],
        'G' => theme::BASE_COLORS[3],
        'T' | 'U' => theme::BASE_COLORS[0],
        _ => theme::TEXT_SECONDARY,
    }
}

/// True once the replay has folded one read in.
fn folded(tick: usize, read: usize) -> bool {
    tick > read
}

/// `41–43`, the span a read covers, as printed in the narration.
fn span_text(read: &phred::Read) -> String {
    format!("{}–{}", read.from, read.to)
}

/// Global position of a site, for the narration.
fn site_text(example: &Example, site: usize) -> String {
    format!("第 {} 位", example.sites[site].pos)
}

/// The belief at the focal site, as a short string: `G 0.80`, or `—`.
fn belief_text(step: &Step) -> String {
    match step.winner() {
        Some((base, chance)) => format!("{base} {chance:.2}"),
        None => "—".to_owned(),
    }
}

/// The closing line: what the site is called as, and what counting said.
fn closing_line(trace: &Trace, example: &Example, lang: Lang) -> String {
    let last = trace.timeline_len() - 1;
    let step = trace.step(last);
    let focal = example.focal;
    let place = site_text(example, focal);
    let covered = step.coverage[focal];
    let reference = example.sites[focal].reference;
    let Some((winner, chance)) = step.winner() else {
        return match lang {
            Lang::Zh => format!("{place}没有 read 压过，什么也判不出来。"),
            Lang::En => "No read covers the disputed site, so there is nothing to call."
                .to_owned(),
        };
    };
    let error = 1.0 - chance;
    let q = step.q();
    if covered == 1 {
        return match lang {
            Lang::Zh => format!(
                "{place}只有一条 read 压过：判成 {winner}，错率 {error:.3}、也就是 Q{q:.0}——就是它自己的分，没有第二条来加固。参考是 {reference}。"
            ),
            Lang::En => format!(
                "One read covers the disputed site: it is called {winner} at Q{q:.0} - that read's own score, with nothing behind it. The reference has {reference}."
            ),
        };
    }
    match (step.disagrees(), lang) {
        (true, Lang::Zh) => {
            let vote = step.vote().expect("a disagreement has a vote");
            format!(
                "{place}判成 {winner}：错率 {error:.3}，也就是 Q{q:.0}。数票给的是 {vote}——它只数了条数，没问那几条 read 有多可信。参考是 {reference}。"
            )
        }
        (true, Lang::En) => {
            let vote = step.vote().expect("a disagreement has a vote");
            format!(
                "The site is called {winner} at Q{q:.0} (error {error:.3}). Counting votes says {vote}: it counted reads and never asked how sure they were. The reference has {reference}."
            )
        }
        (false, Lang::Zh) => format!(
            "{place}判成 {winner}，错率 {error:.3}、也就是 Q{q:.0}；数票也是 {winner}，这一次两者一致。"
        ),
        (false, Lang::En) => format!(
            "The site is called {winner} at Q{q:.0} (error {error:.3}) and the vote agrees; this time counting would have worked."
        ),
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Draws the figure and puts its empty text slots on top of it.
///
/// Everything measured — the two label rows, every cell, the gauge inside it,
/// the tracks and the four bars — is `assets/scenes/phred/figure.hxs`. What is
/// spawned below is the other half of the same picture: letters and numbers that
/// change with the replay, so they are `Text2d` and `sync` rewrites them. A cell
/// starts with an empty run because the tick it belongs to may not have arrived.
fn draw(ctx: &mut BuildCtx, state: &Story<Phred>) {
    let board = state.plan;
    let example = state.example();
    let sites = example.sites.len();
    let lang = ctx.lang;

    scene_figure::draw(
        ctx,
        "phred",
        &vars(state, 0, lang),
        ViewMarker::Phred,
        &DEPTHS,
    );

    for (read, entry) in example.reads.iter().enumerate() {
        for site in entry.from..=entry.to {
            let x = board.column_x(site);
            let line = board.read_line(read);
            Run::new("", Face::Mono, board.number, theme::TEXT).draw(
                ctx,
                Vec2::new(x - 24.0, line),
                Anchor::Center,
                (Part::CellBase { read, site }, ViewMarker::Phred),
            );
            Run::new("", Face::Mono, board.small * 0.9, theme::TEXT_DIM).draw(
                ctx,
                Vec2::new(x + 22.0, line),
                Anchor::Center,
                (Part::CellQ { read, site }, ViewMarker::Phred),
            );
        }
    }

    for site in 0..sites {
        Run::new("?", Face::Mono, board.number * 1.15, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(board.column_x(site), board.consensus_line),
            Anchor::Center,
            (Part::Consensus { site }, ViewMarker::Phred),
        );
    }

    Run::new("", Face::Ui, 24.0, theme::TEXT).draw(
        ctx,
        Vec2::new(board.panel_left, board.verdict_line),
        Anchor::West,
        (Part::Verdict, ViewMarker::Phred),
    );
    Run::new("", Face::Ui, board.small * 1.05, theme::TEXT_SECONDARY).draw(
        ctx,
        Vec2::new(board.panel_left, board.quality_line),
        Anchor::West,
        (Part::Quality, ViewMarker::Phred),
    );
    for base in 0..BASES.len() {
        Run::new("", Face::Mono, board.number * 0.9, theme::TEXT_SECONDARY).draw(
            ctx,
            Vec2::new(
                board.panel_left + board.bar_width + 12.0,
                board.bar_line(base),
            ),
            Anchor::West,
            (Part::BarValue { base }, ViewMarker::Phred),
        );
    }
    Run::new("", Face::Ui, board.text * 0.95, theme::TEXT_SECONDARY).draw(
        ctx,
        Vec2::new(board.panel_left, board.vote_line),
        Anchor::West,
        (Part::Votes, ViewMarker::Phred),
    );
    Run::new("", Face::Ui, board.text * 0.95, theme::WARM).draw(
        ctx,
        Vec2::new(board.panel_left, board.note_line),
        Anchor::West,
        (Part::Note, ViewMarker::Phred),
    );
}

/// The numbers `assets/scenes/phred/figure.hxs` is compiled against.
///
/// One statement is the whole pileup: a cell is two corners and a tint, and all
/// three are things the run decided, so they arrive as three runs. The tint is a
/// mix — a base colour into the background, faint before its read is folded in
/// and solid after — and the language does not do arithmetic on a colour, so it
/// arrives as `#rrggbbaa`. Where a cell is and how big belongs to the file; which
/// tint belongs to the run.
fn vars(state: &Story<Phred>, tick: usize, lang: Lang) -> Vars {
    let board = state.plan;
    let example = state.example();
    let step = state.trace.step(tick);
    let sites = example.sites.len();
    let focal = example.focal;
    let mut vars = Vars::new();

    at(&mut vars, "label_x", board.label_x);
    at(&mut vars, "ref_line", board.ref_line);
    at(&mut vars, "consensus_line", board.consensus_line);
    at(&mut vars, "caption_line", board.caption_line);
    at(&mut vars, "panel_left", board.panel_left);
    at(&mut vars, "bar_caption_line", board.bar_caption_line);
    at(&mut vars, "heading_line", board.heading_line);
    at(&mut vars, "small", board.small);
    at(&mut vars, "tiny", board.text * 0.8);
    at(&mut vars, "ref_size", board.text * 0.75);
    at(&mut vars, "label_size", board.text * 0.85);
    at(&mut vars, "id_size", board.small * 1.1);
    at(&mut vars, "heading_size", board.text * 0.9);
    at(&mut vars, "base_size", board.number * 1.05);

    // The hairline under the grid: the same width the cells span, a little past
    // the first and last column.
    let left = board.column_x(0) - board.column_gap * 0.45;
    let right = board.column_x(sites - 1) + board.column_gap * 0.45;
    at(&mut vars, "rule_l", left);
    at(&mut vars, "rule_r", right);
    at(&mut vars, "rule_y", board.consensus_line + 30.0);
    vars.insert(
        "rule_tint".to_string(),
        Var::Word(ink::hex(theme::TEXT_DIM.with_alpha(0.30))),
    );

    // Position numbers and the reference letters, one run each.
    let mut pos_at = Vec::with_capacity(sites);
    let mut pos_label = Vec::with_capacity(sites);
    let mut ref_at = Vec::with_capacity(sites);
    let mut ref_label = Vec::with_capacity(sites);
    for site in 0..sites {
        let x = board.column_x(site);
        pos_at.push((x, board.pos_line));
        pos_label.push(example.sites[site].pos.to_string());
        ref_at.push((x, board.ref_line));
        ref_label.push(example.sites[site].reference.to_string());
    }
    vars.insert("pos_at".to_string(), Var::Points(pos_at));
    vars.insert("pos_label".to_string(), Var::Texts(pos_label));
    vars.insert("ref_at".to_string(), Var::Points(ref_at));
    vars.insert("ref_label".to_string(), Var::Texts(ref_label));

    // One read label per row, right-aligned on the row's first chip.
    let mut read_at = Vec::with_capacity(example.reads.len());
    let mut read_id = Vec::with_capacity(example.reads.len());
    for (read, entry) in example.reads.iter().enumerate() {
        read_at.push((board.label_x, board.read_line(read)));
        read_id.push(entry.id.to_string());
    }
    vars.insert("read_at".to_string(), Var::Points(read_at));
    vars.insert("read_id".to_string(), Var::Texts(read_id));

    // The cells and the gauge inside each: one entry per (read, site) the read
    // reaches, in reading order.
    let (half_x, half_y) = (board.cell.x * 0.5, board.cell.y * 0.5);
    let mut cell_a = Vec::new();
    let mut cell_b = Vec::new();
    let mut cell_fill = Vec::new();
    let mut gauge_a = Vec::new();
    let mut gauge_b = Vec::new();
    let mut gauge_fill = Vec::new();
    for (read, entry) in example.reads.iter().enumerate() {
        let y = board.read_y(read);
        let gauge_y = board.gauge_y(read);
        for site in entry.from..=entry.to {
            let call = example
                .call(read, site)
                .expect("a cell exists only where its read reaches");
            let tint = base_color(call.base);
            let x = board.column_x(site);
            cell_a.push((x - half_x, y - half_y));
            cell_b.push((x + half_x, y + half_y));
            cell_fill.push(ink::hex(if folded(tick, read) {
                theme::mix(theme::BG, tint, 0.30)
            } else {
                theme::mix(theme::BG, tint, 0.10)
            }));
            let share = (f32::from(call.q) / 40.0).clamp(0.08, 1.0);
            let half = board.cell.x * 0.82 * share * 0.5;
            gauge_a.push((x - half, gauge_y - 1.25));
            gauge_b.push((x + half, gauge_y + 1.25));
            gauge_fill.push(ink::hex(if folded(tick, read) {
                tint
            } else {
                tint.with_alpha(0.30)
            }));
        }
    }
    vars.insert("cell_a".to_string(), Var::Points(cell_a));
    vars.insert("cell_b".to_string(), Var::Points(cell_b));
    vars.insert("cell_fill".to_string(), Var::Words(cell_fill));
    vars.insert("gauge_a".to_string(), Var::Points(gauge_a));
    vars.insert("gauge_b".to_string(), Var::Points(gauge_b));
    vars.insert("gauge_fill".to_string(), Var::Words(gauge_fill));

    // The mark under a consensus letter that differs from the reference. Only
    // the differing sites are in the run, so a site that agrees has nothing to
    // draw and no statement is produced for it.
    let mut var_a = Vec::new();
    let mut var_b = Vec::new();
    for site in 0..sites {
        let differs = matches!(step.picks[site], Some(pick) if pick != example.sites[site].reference);
        if !differs {
            continue;
        }
        let x = board.column_x(site);
        let half = board.cell.x * 0.55 * 0.5;
        let y = board.consensus_line - 22.0;
        var_a.push((x - half, y - 1.5));
        var_b.push((x + half, y + 1.5));
    }
    vars.insert("var_a".to_string(), Var::Points(var_a));
    vars.insert("var_b".to_string(), Var::Points(var_b));

    // The four tracks and the four bars: a bar grows out of its track's left
    // end, so both start at the panel's left edge.
    let half_bar = board.bar_height * 0.5;
    let mut track_a = Vec::with_capacity(BASES.len());
    let mut track_b = Vec::with_capacity(BASES.len());
    let mut bar_a = Vec::with_capacity(BASES.len());
    let mut bar_b = Vec::with_capacity(BASES.len());
    let mut bar_fill = Vec::with_capacity(BASES.len());
    let mut base_at = Vec::with_capacity(BASES.len());
    let mut base_label = Vec::with_capacity(BASES.len());
    let mut base_tint = Vec::with_capacity(BASES.len());
    for (base, label) in BASES.iter().enumerate() {
        let y = board.bars[base];
        let width = (board.bar_width as f64 * step.posterior[base]) as f32;
        track_a.push((board.panel_left, y - half_bar));
        track_b.push((board.panel_left + board.bar_width, y + half_bar));
        bar_a.push((board.panel_left, y - half_bar));
        bar_b.push((board.panel_left + width.max(0.0), y + half_bar));
        bar_fill.push(ink::hex(theme::mix(theme::BG, base_color(*label), 0.85)));
        base_at.push((board.bar_label_x, board.bar_line(base)));
        base_label.push(label.to_string());
        base_tint.push(ink::hex(base_color(*label)));
    }
    vars.insert("track_a".to_string(), Var::Points(track_a));
    vars.insert("track_b".to_string(), Var::Points(track_b));
    vars.insert(
        "track_fill".to_string(),
        Var::Word(ink::hex(theme::mix(theme::BG, theme::TEXT_DIM, 0.16))),
    );
    vars.insert("bar_a".to_string(), Var::Points(bar_a));
    vars.insert("bar_b".to_string(), Var::Points(bar_b));
    vars.insert("bar_fill".to_string(), Var::Words(bar_fill));
    vars.insert("base_at".to_string(), Var::Points(base_at));
    vars.insert("base_label".to_string(), Var::Texts(base_label));
    vars.insert("base_tint".to_string(), Var::Words(base_tint));

    // The panel's own heading names the disputed site and what the reference
    // has there; it is fixed for an example, so it lives with the drawing.
    let site = &example.sites[focal];
    vars.insert(
        "heading".to_string(),
        Var::Text(match lang {
            Lang::Zh => format!("第 {} 位 · 参考 {}", site.pos, site.reference),
            Lang::En => format!("site {} · reference {}", site.pos, site.reference),
        }),
    );
    vec![
        ("ref_word", REFERENCE),
        ("consensus_word", CONSENSUS),
        ("call_caption", CALL_CAPTION),
        ("bar_caption", BAR_CAPTION),
    ]
    .into_iter()
    .for_each(|(name, phrase)| {
        vars.insert(name.to_string(), Var::Text(phrase.get(lang).to_owned()));
    });
    vars
}

/// One number under the name the file spells it with.
fn at(vars: &mut Vars, name: &str, value: f32) {
    vars.insert(name.to_string(), Var::Num(value));
}

/// A colour as the file writes one: `#rrggbbaa`, eight bits a channel.
///
/// A number for "the run behind this picture", for deciding when to rebuild it.
///
/// The figure changes with the tick — a cell's tint, a gauge's length, a bar's
/// share — so the tick is in here, along with the example and the language that
/// change its words. The board's own numbers are in it because a resized window
/// moves every mark without moving the run.
fn stamp(state: &Story<Phred>, tick: usize, lang: Lang) -> u64 {
    let board = state.plan;
    let numbers = [
        board.label_x,
        board.ref_line,
        board.read_gap,
        board.cell.x,
        board.cell.y,
        board.consensus_line,
        board.panel_left,
        board.bar_width,
        board.bars[0],
    ]
    .map(|value| value.to_bits() as u64);
    scene_figure::fingerprint(
        [tick as u64, state.revision, matches!(lang, Lang::En) as u64]
            .into_iter()
            .chain(numbers),
    )
}

/// Repaints the cells, the consensus row and the belief panel for this tick.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<Loc>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut figures: Query<(&scene_figure::FigurePart, &mut Mesh2d)>,
    mut parts: Query<(&Part, &mut Text2d, &mut TextColor, &mut Transform)>,
    mut drawn: Local<Option<u64>>,
) {
    let Some(story) = demo.driver::<State>() else {
        return;
    };
    let board = story.plan;
    let tick = playback.tick();
    let trace = &story.trace;
    let example = story.example();
    let lang = loc.lang;
    let step = trace.step(tick);

    // `sync` runs sixty times a second and the replay does not: the figure is
    // recompiled only when the tick, the example or the window behind it moved.
    let id = stamp(story, tick, lang);
    if *drawn != Some(id) {
        *drawn = Some(id);
        scene_figure::rebind(
            &mut meshes,
            &mut figures,
            "phred",
            &vars(story, tick, lang),
        );
    }

    for (part, mut text, mut color, mut transform) in &mut parts {
        match *part {
            Part::CellBase { read, site } => {
                let call = example
                    .call(read, site)
                    .expect("a cell exists only where its read reaches");
                let wanted = call.base.to_string();
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = if folded(tick, read) {
                    theme::mix(base_color(call.base), theme::TEXT, 0.35)
                } else {
                    base_color(call.base).with_alpha(0.45)
                };
                // A cell starts as an empty run, and an empty run is zero wide:
                // a centred one has to be put back on its column once it holds
                // a letter.
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(board.column_x(site) - 24.0, board.read_line(read)),
                    Anchor::Center,
                    board.number,
                );
            }
            Part::CellQ { read, site } => {
                let call = example
                    .call(read, site)
                    .expect("a cell exists only where its read reaches");
                let wanted = f32::from(call.q).round().to_string();
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = if folded(tick, read) {
                    theme::TEXT_SECONDARY
                } else {
                    theme::TEXT_DIM.with_alpha(0.35)
                };
                // `9` and `30` are not the same width either.
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(board.column_x(site) + 22.0, board.read_line(read)),
                    Anchor::Center,
                    board.small * 0.9,
                );
            }
            Part::Consensus { site } => {
                let wanted = match step.picks[site] {
                    Some(pick) => pick.to_string(),
                    None => "?".to_owned(),
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = match step.picks[site] {
                    Some(pick) => base_color(pick),
                    None => theme::TEXT_DIM,
                };
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(board.column_x(site), board.consensus_line),
                    Anchor::Center,
                    board.number * 1.15,
                );
            }
            Part::BarValue { base } => {
                let wanted = format!("{:.2}", step.posterior[base]);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Verdict => {
                let wanted = match step.winner() {
                    Some((base, _)) => format!("{} {base}", CALLED.get(lang)),
                    None => format!("{} —", CALLED.get(lang)),
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Quality => {
                let wanted = match step.winner() {
                    Some((_, chance)) => {
                        let error = (1.0 - chance).max(0.0);
                        match lang {
                            Lang::Zh => format!("错率 {error:.3} · Q{:.0}", step.q()),
                            Lang::En => format!("error {error:.3} · Q{:.0}", step.q()),
                        }
                    }
                    None => String::new(),
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Votes => {
                let total: u32 = step.votes.iter().sum();
                let mut counts = Vec::new();
                for (base, count) in BASES.iter().zip(step.votes) {
                    if count > 0 {
                        counts.push(format!("{base} {count}"));
                    }
                }
                let answer = match step.vote() {
                    Some(base) => base.to_string(),
                    None => TIE.get(lang).to_owned(),
                };
                let wanted = if total == 0 {
                    format!("{} —", VOTE.get(lang))
                } else {
                    format!("{} {} → {answer}", VOTE.get(lang), counts.join(" · "))
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = if step.disagrees() {
                    theme::MISS
                } else {
                    theme::TEXT_SECONDARY
                };
            }
            Part::Note => {
                let wanted = match (step.vote(), step.winner(), step.disagrees()) {
                    (Some(vote), Some((winner, _)), true) => match lang {
                        Lang::Zh => {
                            format!("票多的是 {vote}，证据判的是 {winner}")
                        }
                        Lang::En => {
                            format!("the vote says {vote}, the evidence says {winner}")
                        }
                    },
                    (Some(_), Some(_), false) => match lang {
                        Lang::Zh => "这一次票数和证据一致".to_owned(),
                        Lang::En => "here the vote and the evidence agree".to_owned(),
                    },
                    _ => String::new(),
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = if step.disagrees() {
                    theme::WARM
                } else {
                    theme::TEXT_DIM
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::cli::Options;
    use crate::scene::Demo;
    use crate::scene::Driver;

    fn demo() -> Demo {
        Demo::new(&Options {
            scene: Some("phred".to_owned()),
            ..Default::default()
        })
    }

    fn frame() -> Frame {
        Frame::of(Vec2::new(1600.0, 900.0), PAGE)
    }

    fn board(example: &Example) -> Board {
        Board::compute(
            &frame(),
            example.reads.len(),
            scene_layout::geometry("phred"),
        )
    }

    /// The chip's width is a fact about the file, not about this file.
    ///
    /// Changing the shape changes the board through the one argument that
    /// carries it; if a number ever goes back into the arithmetic, this test
    /// stops noticing it and that is the point.
    #[test]
    fn the_chip_comes_from_the_layout_file() {
        let standard = scene_layout::geometry("phred");
        let mut wider = *standard;
        wider.cell = 120.0;

        let base = Board::compute(&frame(), 6, standard);
        let altered = Board::compute(&frame(), 6, &wider);

        assert_eq!(base.cell.x, standard.cell);
        assert_eq!(base.column_gap, standard.cell + standard.cell_gap);
        assert!((altered.column_gap - base.column_gap - 20.0).abs() < 1e-4);
        assert_eq!(base.number, standard.number);
    }

    #[test]
    fn the_last_read_row_clears_the_rule_above_the_consensus() {
        // The first cut put the last row's middle on the consensus row's own
        // line: the chips and the letters printed on top of each other, which
        // is only visible in a screenshot. The rule under the grid sits 30 px
        // above the consensus baseline, so half a chip has to fit between them.
        for example in phred::EXAMPLES {
            let board = board(example);
            let last = board.read_y(example.reads.len() - 1);
            assert!(
                last - board.cell.y * 0.5 > board.consensus_line + 30.0,
                "{}: chip bottom {} vs rule {}",
                example.id,
                last - board.cell.y * 0.5,
                board.consensus_line + 30.0
            );
            // And the caption stays inside the canvas under it.
            assert!(board.caption_line > frame().main.min.y);
        }
    }

    #[test]
    fn a_short_example_keeps_its_rows_a_stack() {
        // Three reads must not be thrown to the four corners: the row gap is
        // capped, and what is left over stays empty at the bottom.
        let single = phred::EXAMPLES[1];
        let short = board(single);
        assert!(single.reads.len() < 5);
        assert!(short.read_gap <= 130.0, "{}", short.read_gap);
        assert!(short.consensus_line > frame().main.min.y + 110.0);
        // The six-read example does reach the bottom of the canvas.
        let long = board(phred::EXAMPLES[0]);
        assert!(long.read_gap < short.read_gap);
        assert!(long.consensus_line <= frame().main.min.y + 110.0);
    }

    #[test]
    fn the_bars_and_their_values_stay_inside_their_column() {
        let frame = frame();
        let board = board(phred::EXAMPLES[0]);
        let column = frame.rail.expect("the belief panel has its own column");
        assert!(board.panel_left > board.label_x);
        // `0.00` is the widest reading, printed just past the track.
        let values_end = board.panel_left
            + board.bar_width
            + 12.0
            + textgfx::width("0.00", Face::Mono, 15.3);
        assert!(values_end <= column.max.x, "{values_end}");
        // The pileup's last chip ends before the panel's letters begin.
        let sites = phred::EXAMPLES[0].sites.len();
        let last_chip = board.column_x(sites - 1) + board.cell.x * 0.5;
        assert!(last_chip < board.bar_label_x, "{last_chip}");
        assert!(last_chip <= frame.main.max.x, "{last_chip}");
    }

    #[test]
    fn the_screen_opens_with_the_reads_and_no_call() {
        let demo = demo();
        assert_eq!(demo.stats(0, Lang::Zh)[0], "read 0/6");
        assert_eq!(demo.stats(0, Lang::Zh)[1], "深度 0");
        assert_eq!(demo.stats(0, Lang::Zh)[2], "证据 —");
        assert_eq!(demo.stats(0, Lang::Zh)[3], "结论 —");
        assert!(demo.narration(0, Lang::Zh).contains('？'));
        assert_eq!(demo.knobs(Lang::Zh).len(), 0, "no knobs on this screen");
    }

    #[test]
    fn a_read_that_misses_the_site_leaves_it_alone() {
        let demo = demo();
        let line = demo.narration(1, Lang::Zh);
        assert!(line.contains("R1"), "{line}");
        assert!(line.contains("没跨到"), "{line}");
        assert_eq!(demo.stats(1, Lang::Zh)[1], "深度 0");
    }

    #[test]
    fn the_weak_reads_are_named_with_their_scores() {
        let demo = demo();
        let line = demo.narration(2, Lang::Zh);
        assert!(line.contains("R2"), "{line}");
        assert!(line.contains("A，Q10"), "{line}");
        assert_eq!(demo.stats(2, Lang::Zh)[1], "深度 1");
        assert_eq!(demo.stats(2, Lang::Zh)[3], "结论 A Q10");
    }

    #[test]
    fn the_strong_read_turns_the_site_over() {
        let demo = demo();
        let line = demo.narration(4, Lang::Zh);
        assert!(line.contains("R4"), "{line}");
        assert!(line.contains("G，Q30"), "{line}");
        assert!(line.contains("翻"), "{line}");
        assert_eq!(demo.stats(4, Lang::Zh)[2], "证据 G 0.80");
        assert_eq!(demo.stats(4, Lang::Zh)[3], "结论 G Q7");
    }

    #[test]
    fn the_closing_line_names_the_vote_that_lost() {
        let demo = demo();
        let end = demo.timeline_len() - 1;
        let line = demo.narration(end, Lang::Zh);
        assert!(line.contains("判成 G"), "{line}");
        assert!(line.contains("Q7"), "{line}");
        assert!(line.contains("数票给的是 A"), "{line}");
        let english = demo.narration(end, Lang::En);
        assert!(english.contains("Counting votes says A"), "{english}");
    }

    #[test]
    fn one_read_deep_answers_with_that_reads_score() {
        let demo = Demo::new(&Options {
            scene: Some("phred".to_owned()),
            example: Some("phred-single".to_owned()),
            ..Default::default()
        });
        let end = demo.timeline_len() - 1;
        let line = demo.narration(end, Lang::Zh);
        assert!(line.contains("只有一条 read"), "{line}");
        assert!(line.contains("Q30"), "{line}");
        assert_eq!(demo.stats(end, Lang::Zh)[1], "深度 1");
    }

    /// The whole pileup — rows, cells, gauges, tracks, bars — is
    /// `assets/scenes/phred/figure.hxs`, and this is the contract between the
    /// two halves: the file asks for names, the scene supplies them, and the two
    /// layers come back with the marks in the order the file wrote them.
    ///
    /// `scene_figure::compile` panics on an unbound name, so a file that asks for
    /// something the scene stopped handing over fails here rather than on screen.
    #[test]
    fn the_whole_pileup_is_a_figure_the_scene_can_fill() {
        let state = State::new(&Options::default());
        let example = phred::EXAMPLES[0];
        let cells: usize = example
            .reads
            .iter()
            .map(|entry| entry.to - entry.from + 1)
            .sum();
        let rects = |items: &[helixsvg::Item]| {
            items
                .iter()
                .filter(|item| matches!(item, helixsvg::Item::Rect { .. }))
                .count()
        };
        for lang in [Lang::Zh, Lang::En] {
            let figure = crate::scene_figure::compile("phred", &vars(&state, 0, lang));
            let texts: Vec<&str> = figure
                .items
                .iter()
                .filter_map(|item| match item {
                    helixsvg::Item::Text { text, .. } => Some(text.as_str()),
                    _ => None,
                })
                .collect();
            // The rows above the cells: positions and the reference.
            assert!(texts.contains(&"41"), "{texts:?}");
            assert!(texts.contains(&"45"), "{texts:?}");
            let reference = example.sites[0].reference.to_string();
            assert!(texts.iter().any(|text| *text == reference), "{texts:?}");
            // The panel's heading, and the labels that name the bases.
            assert!(
                texts
                    .iter()
                    .any(|text| text
                        .contains(&example.sites[example.focal].pos.to_string())),
                "{texts:?}"
            );
            for base in BASES {
                let base = base.to_string();
                assert!(texts.iter().any(|text| *text == base), "{base} 不在标签里");
            }
            // The words are the scene's, in the language on screen.
            assert!(texts.contains(&REFERENCE.get(lang)), "{texts:?}");
            assert!(texts.contains(&CALL_CAPTION.get(lang)), "{texts:?}");

            let layers = figure.layers();
            assert_eq!(layers.len(), 2, "the file names two layers");
            // Under the marks: the four tracks.
            assert_eq!(rects(layers[0]), 4);
            // Over them: a cell and a gauge per read-site, four bars, and a mark
            // under every consensus letter that disagrees (none at tick zero).
            assert_eq!(rects(layers[1]), cells * 2 + 4, "{lang:?}");
        }
    }

    /// Every word this scene prints is a key in `assets/scenes/phred/copy.*.txt`.
    #[test]
    fn every_string_this_scene_asks_for_is_in_its_files() {
        let phrases = [
            META.name,
            META.subtitle,
            META.tagline,
            CONSENSUS,
            READS,
            DEPTH,
            EVIDENCE,
            RESULT,
            CALLED,
            VOTE,
            TIE,
            REFERENCE,
            BAR_CAPTION,
            CALL_CAPTION,
        ];
        for phrase in phrases {
            assert!(
                phrase.is_asset(),
                "phred's copy lives in assets/scenes/phred"
            );
            for lang in [Lang::Zh, Lang::En] {
                assert!(
                    phrase.resolved(lang).is_some(),
                    "a key in copy.{} is missing",
                    match lang {
                        Lang::Zh => "zh.txt",
                        Lang::En => "en.txt",
                    }
                );
            }
        }
        let handout = crate::copy::handout(Scene::Phred).expect("phred is registered");
        assert_eq!(handout.len(), 3, "three paragraphs");
    }

    /// A tick moves the picture: the figure is recompiled when the stamp moves,
    /// and the stamp has to see the tick even when no number in the panel does.
    #[test]
    fn a_tick_moves_the_picture() {
        let state = State::new(&Options::default());
        let end = state.timeline_len() - 1;
        assert_ne!(stamp(&state, 0, Lang::Zh), stamp(&state, end, Lang::Zh));
        // The phase under the pointer is not part of the picture's identity.
        assert_eq!(stamp(&state, 0, Lang::Zh), stamp(&state, 0, Lang::Zh));
    }

    #[test]
    fn every_tick_has_something_to_say() {
        for entry in phred::EXAMPLES {
            let demo = Demo::new(&Options {
                scene: Some("phred".to_owned()),
                example: Some(entry.id.to_owned()),
                ..Default::default()
            });
            for tick in 0..demo.timeline_len() {
                assert!(
                    !demo.narration(tick, Lang::Zh).is_empty(),
                    "{} tick {tick}",
                    entry.id
                );
                assert!(
                    !demo.narration(tick, Lang::En).is_empty(),
                    "{} tick {tick}",
                    entry.id
                );
            }
        }
    }
}
