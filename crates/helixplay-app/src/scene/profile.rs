//! A table per column: where the position starts to matter.
//!
//! The log-odds screen counts one table for a whole block, and the matrix
//! screen reads it as if a substitution cost the same wherever it landed. This
//! screen splits that table into eighteen: one per aligned column, each counted
//! from its own four residues.
//!
//! Two queries carry the lesson. Both change one letter, both keep seventeen of
//! the eighteen columns, and they come out 2.32 apart: one changes a letter in a
//! column where all four rows are the same, the other in a column that already
//! held the new letter. Counting matches scores them the same, which is the
//! wrong move this screen exists to refuse.

use std::any::Any;

use bevy::prelude::*;
use helixplay_core::profile::{self, Example, QUERIES, ROWS, Stage, Trace};
use helixsvg::Anchor;

use crate::cli::Options;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Loc, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Category, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// The block and the card share one wide column; neither is a side panel.
const PAGE: Template = Template::FigureCaption;

/// Gap between the row labels and the first block column.
const BLOCK_INSET: f32 = 96.0;
/// Width the card needs: a residue, its vote bar, a count, a price and two
/// marks, each in its own column. Taken from the right edge, so the card ends
/// where the template does instead of leaving a strip of nothing on the right.
const CARD_W: f32 = 480.0;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Profile,
    name: Phrase::new("位置特异性矩阵", "Position-specific matrix"),
    subtitle: Phrase::new(
        "同一个替换，为什么价不一样",
        "why one change costs more here",
    ),
    tagline: Phrase::new(
        "分数依赖位置，不只是一张通用表",
        "a score can depend on where it lands",
    ),
    template: PAGE,
    category: Category::Pairwise,
    aliases: &["profile", "profile-hmm", "pssm", "phmm"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// Heading over the aligned block.
const BLOCK_HEAD: Phrase = Phrase::new("四条球蛋白", "four globins");
/// Heading over the column card.
const CARD_HEAD: Phrase = Phrase::new("这一列", "this column");
/// Statistics panel labels.
const BUILT: Phrase = Phrase::new("建表", "built");
const SCORED: Phrase = Phrase::new("打分", "scored");
/// Prefix of the price ladder under the card.
const LADDER_HEAD: Phrase = Phrase::new("票数", "votes");

const HANDOUT_1: Phrase = Phrase::new(
    "前面几节的替换分数是全局的：同一个替换落在任何位置都同价。本节把表按列拆开——四条球蛋白排成十八列，每列各自统计四个残基，各自生成一张表，即位置特异性打分矩阵（PSSM）。",
    "Earlier substitution scores were global: the same swap costs the same anywhere. This section splits the matrix by column. Four globins in eighteen columns, each column counting its own four residues and producing its own table: a position-specific scoring matrix.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "错误的做法是把这一块压成一条一致序列，再数相同字母。第 6、10 两列四个残基互不相同，一致序列在该列无从取值；勉强取一个，两条 query 会得到相同的分数。",
    "The wrong approach flattens the block into a consensus and counts matches. Columns 6 and 10 have four different residues each, so the consensus has no value there; force one and two different queries score alike.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "分数只看该字母在这一列有多常见，取 log2 后各位点可相加：四票全为该字母 +2.06，该列无此字母 -0.26。改动落在最保守的列罚 2.32，本就有此字母的列不罚。完整模型还含插入与缺失。",
    "A score says how common the letter is in that column, as log2, so positions simply add up: four votes give +2.06, an absent letter -0.26. A change in the most conserved column costs 2.32, and a column already holding the letter costs nothing. The full model also has indels, not shown.",
);

/// Geometry of the block, the card and the two query rows.
#[derive(Clone, Copy)]
pub struct Board {
    /// Centre of the first block column.
    pub block_left: f32,
    /// Distance between block columns.
    pub step: f32,
    /// Centre of the first block row.
    pub block_top: f32,
    /// Distance between block rows.
    pub row_gap: f32,
    /// Left edge of the row labels.
    pub label_x: f32,
    /// Height of the column numbers.
    pub header_y: f32,
    /// Height of the two panel headings.
    pub heading_y: f32,
    /// Left edge of the card.
    pub card_x: f32,
    /// Centre of the first card row.
    pub card_top: f32,
    /// Distance between card rows.
    pub card_gap: f32,
    /// Left end of the vote bar.
    pub vote_x: f32,
    /// Width of one vote slot.
    pub vote_slot: f32,
    /// Left edge of the vote count.
    pub count_x: f32,
    /// Left edge of the price.
    pub price_x: f32,
    /// Left edge of the mark for the first query.
    pub mark_x: f32,
    /// Left edge of the mark for the second query.
    pub mark_gap: f32,
    /// Height of the price ladder.
    pub ladder_y: f32,
    /// Centre of each query row.
    pub query_y: [f32; QUERIES],
    /// Left edge of the running total.
    pub total_x: f32,
    /// Left end of the total bar.
    pub bar_x: f32,
    /// Length of the total bar.
    pub bar_len: f32,
    /// Baseline of the arithmetic line.
    pub strip_y: f32,
    /// Baseline of the line under it.
    pub note_y: f32,
    /// Baseline of the closing line.
    pub closing_y: f32,
    /// Font size for residues.
    pub number: f32,
    /// Font size for labels and captions.
    pub text: f32,
    /// Font size for column numbers.
    pub small: f32,
}

impl Board {
    /// Places the block from the left edge and the card from the right one,
    /// with the three footers on the template's own lines.
    ///
    /// The block starts at the top of the safe area and grows down; the card
    /// starts on the same line, so its first residue is level with the block's
    /// first row. Both edges come from the frame: the old numbers were a set of
    /// coordinates that only worked in one window, and the card sat 260 px
    /// short of the right margin.
    pub fn compute(frame: &Frame) -> Self {
        let stage = frame.main;
        let row_gap = 40.0;
        // The heading sits on the frame's heading baseline, not on the edge of
        // the safe area: every other screen puts its first line there.
        let heading_y = frame.head;
        let header_y = heading_y - 34.0;
        let block_top = header_y - 34.0;
        let block_bottom = block_top - (ROWS as f32 - 1.0) * row_gap;
        let ladder_y = block_bottom - 60.0;
        let card_x = stage.max.x - CARD_W;
        let bar_x = card_x + 110.0;
        Self {
            block_left: stage.min.x + BLOCK_INSET,
            step: 36.0,
            block_top,
            row_gap,
            label_x: stage.min.x,
            header_y,
            heading_y,
            card_x,
            card_top: block_top,
            card_gap: 38.0,
            vote_x: card_x + 38.0,
            vote_slot: 26.0,
            count_x: card_x + 160.0,
            price_x: card_x + 210.0,
            mark_x: card_x + 280.0,
            mark_gap: 140.0,
            ladder_y,
            query_y: [ladder_y - 38.0, ladder_y - 76.0],
            total_x: card_x,
            bar_x,
            bar_len: stage.max.x - bar_x - 8.0,
            strip_y: frame.foot.strip,
            note_y: frame.foot.note,
            closing_y: frame.foot.closing,
            number: 18.0,
            text: 15.0,
            small: 12.0,
        }
    }

    /// Centre of one block column.
    pub fn column_x(&self, column: usize) -> f32 {
        self.block_left + column as f32 * self.step
    }

    /// Centre of one block row.
    pub fn row_y(&self, row: usize) -> f32 {
        self.block_top - row as f32 * self.row_gap
    }

    /// Centre of one row of the card.
    pub fn card_y(&self, row: usize) -> f32 {
        self.card_top - row as f32 * self.card_gap
    }

    /// Size of a caption: headings, marks, the ladder, the footers.
    pub fn caption(&self) -> f32 {
        self.text * 0.93
    }

    /// Baseline of the panel headings.
    pub fn heading_line(&self) -> f32 {
        textgfx::baseline_of_middle(self.heading_y, Face::Ui, self.text)
    }

    /// Baseline of the column numbers over the block.
    pub fn header_line(&self) -> f32 {
        textgfx::baseline_of_middle(self.header_y, Face::Mono, self.small)
    }

    /// Baseline of block row `row`: its label, its four letters and, on the
    /// card, the residue, the count and the price.
    pub fn row_line(&self, row: usize) -> f32 {
        textgfx::baseline_of_middle(self.row_y(row), Face::Mono, self.number)
    }

    /// Baseline of card row `row`.
    pub fn card_line(&self, row: usize) -> f32 {
        textgfx::baseline_of_middle(self.card_y(row), Face::Mono, self.number)
    }

    /// Baseline of query row `query`: its tag, its letters and its total.
    pub fn query_line(&self, query: usize) -> f32 {
        textgfx::baseline_of_middle(self.query_y[query], Face::Mono, self.number)
    }

    /// Baseline of the price ladder.
    pub fn ladder_line(&self) -> f32 {
        textgfx::baseline_of_middle(self.ladder_y, Face::Ui, self.caption())
    }
}

/// Which example is on screen and what its block works out to.
pub struct State {
    index: usize,
    trace: Trace,
    board: Board,
    window: Vec2,
    revision: u64,
}

impl State {
    /// Opens on the block with no column counted yet.
    pub fn new(_options: &Options) -> Self {
        let index = 0;
        let trace = profile::trace(profile::EXAMPLES[index]);
        let window = Vec2::new(1600.0, 900.0);
        let board = Board::compute(&Frame::of(window, PAGE));
        Self {
            index,
            trace,
            board,
            window,
            revision: 0,
        }
    }

    /// Current example.
    fn example(&self) -> &'static Example {
        profile::EXAMPLES[self.index]
    }

    /// Rebuilds the run after the example changed.
    fn rebuild(&mut self) {
        self.trace = profile::trace(self.example());
        self.board = Board::compute(&Frame::of(self.window, PAGE));
        self.revision += 1;
    }

    /// Column the card is showing: the one just built, or the one just scored.
    fn card_column(&self, tick: usize) -> Option<usize> {
        let step = self.trace.step(tick);
        match step.stage {
            Stage::Ask => None,
            Stage::Build => Some(step.built.saturating_sub(1)),
            Stage::Score => Some(step.scored.saturating_sub(1)),
            // At the report the card parks on the column that decides the bill,
            // so the last frame shows the same column the closing line names.
            Stage::Report => self
                .example()
                .deciding_column()
                .or_else(|| Some(step.scored.saturating_sub(1))),
        }
    }

    /// Which card row a letter occupies in the column on show.
    fn row_of(&self, column: usize, letter: char) -> Option<usize> {
        self.example()
            .card_rows(column)
            .iter()
            .position(|(seen, _)| *seen == letter)
    }
}

/// Rows the card can show: the four residues a column holds, plus one letter a
/// query asks about that the column never saw.
const CARD_ROWS: usize = ROWS + 1;

/// Hundredths of a bit as a printed score.
fn bits(hundredths: i32) -> String {
    format!("{:+.2}", f64::from(hundredths) / 100.0)
}

/// The letters of one column, as the block and the card both print them.
fn column_letters(example: &Example, column: usize) -> String {
    (0..example.rows.len())
        .map(|row| example.letter(row, column))
        .collect()
}

/// The five prices, as the legend under the card prints them.
fn ladder(lang: Lang) -> String {
    let steps: Vec<String> = profile::prices()
        .iter()
        .enumerate()
        .map(|(votes, price)| format!("{votes} {}", bits(*price)))
        .collect();
    format!("{} {}", LADDER_HEAD.get(lang), steps.join(" · "))
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Profile
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn speed(&self) -> f32 {
        2.0
    }

    fn phase(&self, tick: usize) -> Phase {
        match self.trace.step(tick).stage {
            Stage::Ask | Stage::Build => Phase::Tally,
            Stage::Score | Stage::Report => Phase::Score,
        }
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let step = self.trace.step(tick);
        let columns = self.example().columns();
        let mut rows = vec![
            format!("{} {}/{}", BUILT.get(lang), step.built, columns),
            format!("{} {}/{}", SCORED.get(lang), step.scored, columns),
        ];
        for (query, total) in self.example().queries.iter().zip(step.totals) {
            rows.push(format!("{} {}", query.tag, bits(total)));
        }
        rows
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let step = self.trace.step(tick);
        let example = self.example();
        match step.stage {
            Stage::Ask => match lang {
                Lang::Zh => example.question.to_owned(),
                Lang::En => example.question_en.to_owned(),
            },
            Stage::Build => {
                let column = step.built - 1;
                let letters = column_letters(example, column);
                let (top, votes) = example.residues(column)[0];
                let price = profile::price(votes);
                match lang {
                    Lang::Zh => format!(
                        "第 {} 列 {letters}：{top} 拿到 {votes} 票记 {}；这一列没见过的字母 0 票记 {}",
                        column + 1,
                        bits(price),
                        bits(profile::price(0))
                    ),
                    Lang::En => format!(
                        "column {} {letters}: {top} takes {votes} votes for {}; a letter this column never saw gets {}",
                        column + 1,
                        bits(price),
                        bits(profile::price(0))
                    ),
                }
            }
            Stage::Score => {
                let column = step.scored - 1;
                let takes = score_takes(example, column, lang);
                match lang {
                    Lang::Zh => format!("第 {} 列：{}", column + 1, takes.join("；")),
                    Lang::En => format!("column {}: {}", column + 1, takes.join("; ")),
                }
            }
            Stage::Report => {
                let first = example.queries[0].tag;
                let second = example.queries[1].tag;
                let gap = step.totals[0] - step.totals[1];
                let apart = format!("{:.2}", f64::from(gap.abs()) / 100.0);
                match lang {
                    Lang::Zh => format!(
                        "十八列打完：{first} {}，{second} {}，两条差 {} 分",
                        bits(step.totals[0]),
                        bits(step.totals[1]),
                        apart
                    ),
                    Lang::En => format!(
                        "eighteen columns scored: {first} {}, {second} {}, {} apart",
                        bits(step.totals[0]),
                        bits(step.totals[1]),
                        apart
                    ),
                }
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

    fn example_count(&self) -> usize {
        profile::EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % profile::EXAMPLES.len();
        self.rebuild();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = profile::EXAMPLES.iter().position(|entry| entry.id == id)
        else {
            return false;
        };
        self.index = index;
        self.rebuild();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.window = ctx.window;
        self.board = Board::compute(&Frame::of(ctx.window, PAGE));
        draw(ctx, self);
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Backgrounds the sync system recolours or resizes.
#[derive(Component, Clone, Copy)]
pub enum Shape {
    /// The band marking the column being read.
    Cursor,
    /// Track behind one vote bar, hidden when the row holds no residue.
    Slot { row: usize },
    /// Fill of one vote bar in the card.
    Vote { row: usize },
    /// Fill of the running-total bar of one query.
    Total { query: usize },
}

/// Texts the sync system rewrites.
#[derive(Component, Clone, Copy)]
pub enum Part {
    /// One letter of the block.
    BlockLetter { column: usize },
    /// The card's subtitle: which column it is showing.
    ColumnTitle,
    /// A residue in the card.
    Residue { row: usize },
    /// How many rows carry that residue.
    Count { row: usize },
    /// What the residue would score.
    Price { row: usize },
    /// One query's tag, parked beside the row it lands on.
    Mark { query: usize },
    /// One letter of a query row.
    QueryLetter { query: usize, column: usize },
    /// A query's running total.
    TotalText { query: usize },
    /// The arithmetic line.
    Strip,
    /// The hint under it.
    Note,
    /// The line that only appears once every column is scored.
    Closing,
}

fn draw(ctx: &mut BuildCtx, state: &State) {
    let board = state.board;
    let example = state.example();
    let lang = ctx.lang;
    let columns = example.columns();

    // Panel headings.
    for (x, phrase) in [(board.label_x, BLOCK_HEAD), (board.card_x, CARD_HEAD)] {
        Run::new(phrase.get(lang), Face::Ui, board.text, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(x, board.heading_line()),
            Anchor::West,
            ViewMarker::Profile,
        );
    }

    // The band that follows the column being read, drawn first so the letters
    // sit on top of it.
    ctx.commands.spawn((
        Sprite {
            color: Color::NONE,
            custom_size: Some(Vec2::new(board.step - 6.0, board.row_gap * 4.0)),
            ..default()
        },
        Transform::from_xyz(
            board.column_x(0),
            board.block_top - 1.5 * board.row_gap,
            0.4,
        ),
        Shape::Cursor,
        ViewMarker::Profile,
    ));

    // Row labels, then the column numbers and the block itself. A label is set
    // two steps below the letters it names and still sits on their baseline.
    for (row, name) in example.names.iter().enumerate() {
        Run::new(name, Face::Mono, board.small, theme::TEXT_DIM).draw(
            ctx,
            Vec2::new(board.label_x, board.row_line(row)),
            Anchor::West,
            ViewMarker::Profile,
        );
    }
    for column in 0..columns {
        Run::new(
            &(column + 1).to_string(),
            Face::Mono,
            board.small,
            theme::TEXT_DIM,
        )
        .draw(
            ctx,
            Vec2::new(board.column_x(column), board.header_line()),
            Anchor::Center,
            ViewMarker::Profile,
        );
        for row in 0..example.rows.len() {
            Run::new(
                &example.letter(row, column).to_string(),
                Face::Mono,
                board.number,
                theme::TEXT_SECONDARY,
            )
            .draw(
                ctx,
                Vec2::new(board.column_x(column), board.row_line(row)),
                Anchor::Center,
                (Part::BlockLetter { column }, ViewMarker::Profile),
            );
        }
    }

    // The card: which column it is, then one line per residue it holds.
    Run::new("", Face::Ui, board.text, theme::TEXT_SECONDARY).draw(
        ctx,
        Vec2::new(board.card_x, board.header_line()),
        Anchor::West,
        (Part::ColumnTitle, ViewMarker::Profile),
    );
    for row in 0..CARD_ROWS {
        let y = board.card_y(row);
        let line = board.card_line(row);
        Run::new("", Face::Mono, board.number, theme::TEXT).draw(
            ctx,
            Vec2::new(board.card_x, line),
            Anchor::West,
            (Part::Residue { row }, ViewMarker::Profile),
        );
        // The vote bar: one slot per row of the block that carries it.
        ctx.commands.spawn((
            Sprite {
                color: theme::NEUTRAL,
                custom_size: Some(Vec2::new(board.vote_slot * 4.0, 12.0)),
                ..default()
            },
            Transform::from_xyz(board.vote_x + board.vote_slot * 2.0, y, 0.5),
            Shape::Slot { row },
            ViewMarker::Profile,
        ));
        ctx.commands.spawn((
            Sprite {
                color: Color::NONE,
                custom_size: Some(Vec2::new(0.0, 12.0)),
                ..default()
            },
            Transform::from_xyz(board.vote_x, y, 0.6),
            Shape::Vote { row },
            ViewMarker::Profile,
        ));
        Run::new("", Face::Mono, board.text, theme::TEXT_SECONDARY).draw(
            ctx,
            Vec2::new(board.count_x, line),
            Anchor::West,
            (Part::Count { row }, ViewMarker::Profile),
        );
        Run::new("", Face::Mono, board.text, theme::TEXT).draw(
            ctx,
            Vec2::new(board.price_x, line),
            Anchor::West,
            (Part::Price { row }, ViewMarker::Profile),
        );
    }

    // One mark per query, parked beside the row its letter lands on.
    for query in 0..QUERIES {
        Run::new("", Face::Ui, board.caption(), theme::ACCENT).draw(
            ctx,
            Vec2::new(
                board.mark_x + board.mark_gap * query as f32,
                board.card_line(0),
            ),
            Anchor::West,
            (Part::Mark { query }, ViewMarker::Profile),
        );
    }

    // The five prices, always on screen: the card shows one column's table,
    // this line shows the ladder every column draws its prices from.
    Run::new(&ladder(lang), Face::Ui, board.caption(), theme::TEXT_DIM).draw(
        ctx,
        Vec2::new(board.card_x, board.ladder_line()),
        Anchor::West,
        ViewMarker::Profile,
    );

    // The two query rows, aligned under the block columns so a changed letter
    // sits under the column it changes.
    for (query, entry) in example.queries.iter().enumerate() {
        let y = board.query_y[query];
        let line = board.query_line(query);
        Run::new(entry.tag, Face::Ui, board.caption(), theme::TEXT_SECONDARY).draw(
            ctx,
            Vec2::new(board.block_left - 14.0, line),
            Anchor::East,
            ViewMarker::Profile,
        );
        for column in 0..columns {
            Run::new(
                &example.query_letter(query, column).to_string(),
                Face::Mono,
                board.number,
                theme::TEXT_DIM,
            )
            .draw(
                ctx,
                Vec2::new(board.column_x(column), line),
                Anchor::Center,
                (Part::QueryLetter { query, column }, ViewMarker::Profile),
            );
        }
        Run::new("", Face::Mono, board.number, theme::TEXT).draw(
            ctx,
            Vec2::new(board.total_x, line),
            Anchor::West,
            (Part::TotalText { query }, ViewMarker::Profile),
        );
        ctx.commands.spawn((
            Sprite {
                color: theme::NEUTRAL,
                custom_size: Some(Vec2::new(board.bar_len, 6.0)),
                ..default()
            },
            Transform::from_xyz(board.bar_x + board.bar_len / 2.0, y, 0.5),
            ViewMarker::Profile,
        ));
        ctx.commands.spawn((
            Sprite {
                color: Color::NONE,
                custom_size: Some(Vec2::new(0.0, 6.0)),
                ..default()
            },
            Transform::from_xyz(board.bar_x, y, 0.6),
            Shape::Total { query },
            ViewMarker::Profile,
        ));
    }

    // The arithmetic line, its hint, and the closing line. These three are
    // given as baselines by the template, so they go straight in.
    for (y, part, size) in [
        (board.strip_y, Part::Strip, board.text),
        (board.note_y, Part::Note, board.caption()),
        (board.closing_y, Part::Closing, board.caption()),
    ] {
        let color = if matches!(part, Part::Strip) {
            theme::TEXT_SECONDARY
        } else {
            theme::TEXT_DIM
        };
        Run::new("", Face::Ui, size, color).draw(
            ctx,
            Vec2::new(board.label_x, y),
            Anchor::West,
            (part, ViewMarker::Profile),
        );
    }
}

/// Recolours the card and rewrites every number as the replay advances.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<Loc>,
    mut shapes: Query<(&Shape, &mut Sprite, &mut Transform)>,
    mut parts: Query<
        (&Part, &mut Text2d, &mut TextColor, &mut Transform),
        Without<Shape>,
    >,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let board = state.board;
    let tick = playback.tick();
    let trace = &state.trace;
    let step = trace.step(tick);
    let example = state.example();
    let lang = loc.lang;
    let card = state.card_column(tick);
    // Resolved once: every part of the card reads the same rows, including the
    // letter a query takes where the column never saw it.
    let rows: Vec<(char, usize)> =
        card.map_or_else(Vec::new, |column| example.card_rows(column));

    for (shape, mut sprite, mut transform) in &mut shapes {
        match *shape {
            Shape::Cursor => {
                let column = match step.stage {
                    Stage::Build => Some(step.built - 1),
                    Stage::Score => Some(step.scored - 1),
                    Stage::Ask | Stage::Report => None,
                };
                match column {
                    Some(column) => {
                        transform.translation.x = board.column_x(column);
                        sprite.color = theme::ACCENT.with_alpha(0.10);
                    }
                    None => sprite.color = Color::NONE,
                }
            }
            Shape::Slot { row } => {
                let filled = row < rows.len();
                sprite.color = if filled { theme::NEUTRAL } else { Color::NONE };
            }
            Shape::Vote { row } => {
                let votes = rows.get(row).map_or(0, |(_, votes)| *votes);
                if votes == 0 {
                    sprite.color = Color::NONE;
                } else {
                    let width = board.vote_slot * votes as f32;
                    sprite.custom_size = Some(Vec2::new(width, 12.0));
                    transform.translation.x = board.vote_x + width / 2.0;
                    sprite.color = theme::ACCENT.with_alpha(0.55);
                }
            }
            Shape::Total { query } => {
                let ceiling =
                    profile::price(profile::MAX_VOTES) as f32 * example.columns() as f32;
                let share = (step.totals[query] as f32 / ceiling).clamp(0.0, 1.0);
                let width = board.bar_len * share;
                sprite.custom_size = Some(Vec2::new(width, 6.0));
                transform.translation.x = board.bar_x + width / 2.0;
                sprite.color = if query == 0 {
                    theme::ACCENT
                } else {
                    theme::WARM
                };
            }
        }
    }

    for (part, mut text, mut color, mut transform) in &mut parts {
        match *part {
            Part::BlockLetter { column } => {
                // Nothing is unread while the question is still on screen: the
                // block is the subject, not a column that has been skipped.
                let read = step.stage == Stage::Ask || column < step.built;
                color.0 = if read {
                    theme::TEXT_SECONDARY
                } else {
                    theme::TEXT_DIM.with_alpha(0.55)
                };
            }
            Part::ColumnTitle => {
                let wanted = match card {
                    Some(column) => match lang {
                        Lang::Zh => format!("第 {} 列", column + 1),
                        Lang::En => format!("column {}", column + 1),
                    },
                    None => match lang {
                        Lang::Zh => "还没建表".to_owned(),
                        Lang::En => "nothing counted yet".to_owned(),
                    },
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    Vec2::new(board.card_x, board.header_line()),
                    Anchor::West,
                    board.text,
                );
            }
            Part::Residue { row } => {
                let wanted = rows
                    .get(row)
                    .map_or_else(String::new, |(letter, _)| letter.to_string());
                if text.0 != wanted {
                    text.0 = wanted;
                }
                // A residue the two queries both land on is the accent's; one
                // only the second lands on stays warm.
                let mut marker = None;
                if let Some(column) = card {
                    for query in 0..QUERIES {
                        if state.row_of(column, example.query_letter(query, column))
                            == Some(row)
                        {
                            marker = Some(query);
                            break;
                        }
                    }
                }
                color.0 = match marker {
                    Some(0) => theme::ACCENT,
                    Some(_) => theme::WARM,
                    None => theme::TEXT,
                };
                // The card is rebuilt column by column, so a residue appears in
                // a run whose string was empty a frame ago.
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(board.card_x, board.card_line(row)),
                    Anchor::West,
                    board.number,
                );
            }
            Part::Count { row } => {
                let wanted = rows
                    .get(row)
                    .map_or_else(String::new, |(_, votes)| format!("x{votes}"));
                if text.0 != wanted {
                    text.0 = wanted;
                }
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(board.count_x, board.card_line(row)),
                    Anchor::West,
                    board.text,
                );
            }
            Part::Price { row } => {
                let wanted = rows
                    .get(row)
                    .map_or_else(String::new, |(_, votes)| bits(profile::price(*votes)));
                if text.0 != wanted {
                    text.0 = wanted;
                }
                // A letter the column never held is the one that pays: it is
                // the only negative price on the card, so it gets the alert
                // colour rather than the ordinary text colour.
                color.0 = if rows.get(row).is_some_and(|(_, votes)| *votes == 0) {
                    theme::MISS
                } else {
                    theme::TEXT
                };
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(board.price_x, board.card_line(row)),
                    Anchor::West,
                    board.text,
                );
            }
            Part::Mark { query } => {
                // The mark sits on the row its letter lands on, and only once
                // there is a column to score.
                match card.and_then(|column| {
                    state
                        .row_of(column, example.query_letter(query, column))
                        .map(|row| (row, column))
                }) {
                    Some((row, _)) => {
                        let wanted = example.queries[query].tag.to_string();
                        if text.0 != wanted {
                            text.0 = wanted;
                        }
                        color.0 = if query == 0 {
                            theme::ACCENT
                        } else {
                            theme::WARM
                        };
                        // The mark moves from row to row as the card fills, so
                        // it is placed every time rather than nudged in y.
                        textgfx::place(
                            &mut transform,
                            &text.0,
                            Face::Ui,
                            Vec2::new(
                                board.mark_x + board.mark_gap * query as f32,
                                board.card_line(row),
                            ),
                            Anchor::West,
                            board.caption(),
                        );
                    }
                    None => {
                        if !text.0.is_empty() {
                            text.0.clear();
                        }
                    }
                }
            }
            Part::QueryLetter { query, column } => {
                let done = column < step.scored;
                let changed =
                    example.query_letter(query, column) != example.letter(0, column);
                color.0 = match (done, changed) {
                    (false, _) => theme::TEXT_DIM.with_alpha(0.45),
                    (true, true) => {
                        if query == 0 {
                            theme::ACCENT
                        } else {
                            theme::WARM
                        }
                    }
                    (true, false) => theme::TEXT_SECONDARY,
                };
            }
            Part::TotalText { query } => {
                let wanted = bits(step.totals[query]);
                if text.0 != wanted {
                    text.0 = wanted;
                }
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    Vec2::new(board.total_x, board.query_line(query)),
                    Anchor::West,
                    board.number,
                );
            }
            Part::Strip => {
                let wanted = strip_text(state, tick, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    Vec2::new(board.label_x, board.strip_y),
                    Anchor::West,
                    board.text,
                );
            }
            Part::Note => {
                let wanted = note_text(state, tick, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    Vec2::new(board.label_x, board.note_y),
                    Anchor::West,
                    board.caption(),
                );
            }
            Part::Closing => {
                // The bill waits for the last column: printed from the first
                // frame it would answer the question before it is asked.
                let wanted = if step.stage == Stage::Report {
                    closing_text(example, step.totals, lang)
                } else {
                    String::new()
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    Vec2::new(board.label_x, board.closing_y),
                    Anchor::West,
                    board.caption(),
                );
            }
        }
    }
}

/// The arithmetic for the column on show.
fn strip_text(state: &State, tick: usize, lang: Lang) -> String {
    let example = state.example();
    let step = state.trace.step(tick);
    let Some(column) = state.card_column(tick) else {
        return match lang {
            Lang::Zh => "还没建表：每一列都还没有价目".to_owned(),
            Lang::En => "nothing built yet: no column has a price".to_owned(),
        };
    };
    match step.stage {
        Stage::Build => {
            let letters = column_letters(example, column);
            let (top, votes) = example.residues(column)[0];
            match lang {
                Lang::Zh => format!(
                    "第 {} 列 {letters}：{top} ×{votes} → {}，其余残基 ×0 → {}",
                    column + 1,
                    bits(profile::price(votes)),
                    bits(profile::price(0))
                ),
                Lang::En => format!(
                    "column {} {letters}: {top} x{votes} -> {}, any other residue x0 -> {}",
                    column + 1,
                    bits(profile::price(votes)),
                    bits(profile::price(0))
                ),
            }
        }
        Stage::Score | Stage::Report => {
            let takes = score_takes(example, column, lang);
            match lang {
                Lang::Zh => format!("第 {} 列：{}", column + 1, takes.join("；")),
                Lang::En => format!("column {}: {}", column + 1, takes.join("; ")),
            }
        }
        Stage::Ask => String::new(),
    }
}

/// The one thing worth saying about this stage, under the arithmetic.
fn note_text(state: &State, tick: usize, lang: Lang) -> String {
    let step = state.trace.step(tick);
    match step.stage {
        Stage::Ask => match lang {
            Lang::Zh => "四行的每一列，都要自己数一遍".to_owned(),
            Lang::En => "every column counts its own four residues".to_owned(),
        },
        Stage::Build => match lang {
            Lang::Zh => "一列一张表：四个数字换出五档价目".to_owned(),
            Lang::En => "one table per column: four counts, five prices".to_owned(),
        },
        Stage::Score => match lang {
            Lang::Zh => "同一个字母，落在不同的列上价不同".to_owned(),
            Lang::En => {
                "the same letter is worth different amounts in different columns"
                    .to_owned()
            }
        },
        Stage::Report => match lang {
            Lang::Zh => "分数依赖位置——这就是 profile 与通用表的区别".to_owned(),
            Lang::En => "the score depends on position: that is a profile, not a table"
                .to_owned(),
        },
    }
}

/// What each query takes from one column: the letter, its votes, its price.
fn score_takes(example: &Example, column: usize, lang: Lang) -> Vec<String> {
    (0..QUERIES)
        .map(|index| {
            let tag = example.queries[index].tag;
            let letter = example.query_letter(index, column);
            let votes = example.votes(column, letter);
            let score = bits(example.column_score(index, column));
            match lang {
                Lang::Zh => format!("{tag} 取 {letter}，{votes} 票 {score}"),
                Lang::En => format!("{tag} takes {letter}, {votes} votes {score}"),
            }
        })
        .collect()
}

/// One change, said with its bill: `第 13 列 P→A 罚 2.32`.
fn change_phrase(example: &Example, query: usize, column: usize, lang: Lang) -> String {
    let from = example.letter(0, column);
    let to = example.query_letter(query, column);
    let cost = profile::price(example.votes(column, from))
        - example.column_score(query, column);
    let bill = if cost == 0 {
        match lang {
            Lang::Zh => "不罚".to_owned(),
            Lang::En => "costs nothing".to_owned(),
        }
    } else {
        match lang {
            Lang::Zh => format!("罚 {:.2}", f64::from(cost) / 100.0),
            Lang::En => format!("costs {:.2}", f64::from(cost) / 100.0),
        }
    };
    match lang {
        Lang::Zh => format!("第 {} 列 {from}→{to} {bill}", column + 1),
        Lang::En => format!("column {} {from}->{to} {bill}", column + 1),
    }
}

/// The change in one query that costs the most.
fn worst_change(example: &Example, query: usize) -> Option<usize> {
    example.queries[query]
        .changes
        .iter()
        .map(|(column, _)| *column)
        .max_by_key(|column| {
            profile::price(example.votes(*column, example.letter(0, *column)))
                - example.column_score(query, *column)
        })
}

/// The last line: the two bills, side by side, and why counting cannot see the
/// difference.
fn closing_text(example: &Example, totals: [i32; QUERIES], lang: Lang) -> String {
    let bill = |query: usize| match worst_change(example, query) {
        Some(column) => change_phrase(example, query, column, lang),
        None => match lang {
            Lang::Zh => "没有改动".to_owned(),
            Lang::En => "unchanged".to_owned(),
        },
    };
    let (first, second) = (example.queries[0].tag, example.queries[1].tag);
    match lang {
        Lang::Zh => format!(
            "{first} {}：{}；{second} {}：{}。同为 {}/{}，数相同字母给不出这个差。",
            bits(totals[0]),
            bill(0),
            bits(totals[1]),
            bill(1),
            example.unchanged(0),
            example.columns()
        ),
        Lang::En => format!(
            "{first} {}: {}; {second} {}: {}. Both keep {} of {}: counting matches cannot tell them apart.",
            bits(totals[0]),
            bill(0),
            bits(totals[1]),
            bill(1),
            example.unchanged(0),
            example.columns()
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use helixplay_core::profile::EXAMPLES;

    fn state(index: usize) -> State {
        let mut state = State::new(&Options::default());
        state.index = index;
        state.rebuild();
        state
    }

    #[test]
    fn the_card_follows_the_column_being_built_then_scored() {
        let state = state(0);
        assert_eq!(state.card_column(0), None);
        assert_eq!(state.card_column(1), Some(0));
        assert_eq!(state.card_column(18), Some(17));
        assert_eq!(state.card_column(19), Some(0));
        assert_eq!(state.card_column(36), Some(17));
        // The report parks on the column that decides the bill, not the last.
        assert_eq!(state.card_column(37), Some(12));
    }

    #[test]
    fn every_tick_has_a_line_in_both_languages() {
        for index in 0..EXAMPLES.len() {
            let state = state(index);
            for tick in 0..state.trace.timeline_len() {
                for lang in [Lang::Zh, Lang::En] {
                    let line = state.narration(tick, lang);
                    assert!(!line.trim().is_empty(), "{index} tick {tick} in {lang:?}");
                }
            }
        }
    }

    #[test]
    fn the_column_that_decides_the_bill_is_named_in_the_narration() {
        let state = state(0);
        // Column 13 holds `PPPP`; the query that changes it there loses 2.32.
        let line = state.narration(19, Lang::Zh);
        assert!(line.contains("第 1 列"), "{line}");
        let last = state.narration(state.trace.timeline_len() - 1, Lang::Zh);
        assert!(last.contains("2.32"), "{last}");
    }

    #[test]
    fn the_closing_line_puts_both_bills_side_by_side() {
        let globin = state(0);
        let totals = globin.trace.step(globin.trace.timeline_len() - 1).totals;
        let closing = closing_text(EXAMPLES[0], totals, Lang::Zh);
        assert!(closing.contains("罚 2.32"), "{closing}");
        assert!(closing.contains("不罚"), "{closing}");
        let flat = state(1);
        let totals = flat.trace.step(flat.trace.timeline_len() - 1).totals;
        let closing = closing_text(EXAMPLES[1], totals, Lang::Zh);
        assert!(
            closing.contains("罚 2.32") && closing.contains("罚 1.00"),
            "{closing}"
        );
    }

    #[test]
    fn the_marks_sit_on_the_rows_the_queries_land_on() {
        // Column 13 is `PPPP`: both queries keep `P` there, so both marks sit
        // on the first row of the card.
        let state = state(0);
        assert_eq!(state.row_of(12, 'P'), Some(0));
        // Column 14 is `WTEA`: four residues with one vote each, so the card
        // prints them in letter order and `W` is the last row.
        assert_eq!(state.row_of(13, 'A'), Some(0));
        assert_eq!(state.row_of(13, 'W'), Some(3));
    }

    #[test]
    fn the_statistics_carry_the_column_and_both_totals() {
        let state = state(0);
        let rows = state.stats(state.trace.timeline_len() - 1, Lang::Zh);
        assert_eq!(rows.len(), 4);
        assert!(rows[0].contains("18/18"), "{}", rows[0]);
        assert!(rows[2].contains("+19.86"), "{}", rows[2]);
        assert!(rows[3].contains("+22.18"), "{}", rows[3]);
    }

    fn frame() -> Frame {
        Frame::of(Vec2::new(1600.0, 900.0), PAGE)
    }

    #[test]
    fn the_block_and_the_card_hang_off_opposite_edges() {
        let frame = frame();
        let board = Board::compute(&frame);
        // The row labels start the block; the card ends the sheet.
        assert!((board.label_x - frame.main.min.x).abs() < 1e-4);
        assert!(
            (board.card_x + CARD_W - frame.main.max.x).abs() < 1e-4,
            "{}",
            board.card_x + CARD_W
        );
        // The last mark, plus the tag it prints, stays inside the canvas.
        let last = board.mark_x
            + board.mark_gap
            + textgfx::width("P13→A", Face::Ui, board.caption());
        assert!(last <= frame.main.max.x, "{last}");
        // And the whole block sits between the labels and the card.
        let block_right = board.column_x(EXAMPLES[0].columns() - 1) + board.step * 0.5;
        assert!(block_right < board.card_x, "{block_right}");
    }

    #[test]
    fn the_three_footers_take_the_template_s_lines() {
        let frame = frame();
        let board = Board::compute(&frame);
        assert!((board.strip_y - frame.foot.strip).abs() < 1e-4);
        assert!((board.note_y - frame.foot.note).abs() < 1e-4);
        assert!((board.closing_y - frame.foot.closing).abs() < 1e-4);
    }

    #[test]
    fn a_row_puts_its_label_and_its_letters_on_one_line() {
        // The label is set two steps below the letters; both use the row's
        // baseline so the row does not tilt.
        let board = Board::compute(&frame());
        for row in 0..ROWS {
            let middle = board.row_y(row);
            let line = board.row_line(row);
            assert!(line < middle, "{line} {middle}");
            // Fira Mono's baseline sits 0.335 em under the middle of its box;
            // the 12 px label is set two steps smaller but takes this line.
            assert!(
                (middle - line - 0.335 * board.number).abs() < 1e-3,
                "{line}"
            );
        }
    }

    #[test]
    fn the_phases_follow_the_stages() {
        let state = state(0);
        let columns = EXAMPLES[0].columns();
        assert_eq!(state.phase(0), Phase::Tally);
        assert_eq!(state.phase(columns), Phase::Tally);
        assert_eq!(state.phase(columns + 1), Phase::Score);
        assert_eq!(state.phase(2 * columns + 1), Phase::Score);
    }
}
