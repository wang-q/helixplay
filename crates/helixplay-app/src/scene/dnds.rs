//! dN/dS: two versions of one gene, and how much of the change the protein
//! had to accept.
//!
//! The wheel screen said what one triplet codes for; it never said what happens
//! when a triplet changes. A change in the third position of `GGU` still codes
//! for glycine, one in the second position of `GCA` cannot stay alanine. Two
//! sequences seven bases apart therefore have not diverged equally everywhere,
//! and the number that says so is the ratio of the two rates - nonsynonymous
//! changes per nonsynonymous site over synonymous changes per synonymous site.
//!
//! The screen is one card and one ledger. The card holds the codon being read:
//! the two triplets, the two amino acids, how many synonymous sites that codon
//! has, and the changes split into the two kinds - averaged over the orders
//! they could have happened in, which is why a codon with two differences can
//! contribute half a change of each. The ledger adds it up in four cells and
//! turns them into two proportions, two distances and finally one ratio.
//!
//! The count a first pass makes - nonsynonymous codons over synonymous codons -
//! sits under the ledger for comparison. On both samples it is five or six
//! times the ratio, because the denominator is not the number of codons.

use std::any::Any;

use bevy::prelude::*;
use helixplay_core::dnds::{self, Example, Stage, Verdict};
use helixsvg::Anchor;

use crate::cli::Options;
use crate::layout::{Frame, Template};
use crate::loc::{Lang, Loc, Phrase};
use crate::playback::Playback;
use crate::scene::{BuildCtx, Category, Demo, Driver, Meta, Phase, Scene, ViewMarker};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// Two sequences and the codon being read on the left, the ledger they feed on
/// the right: a table and its running total, so a board.
const PAGE: Template = Template::TableSidebar;

/// Room at either end of the sequence band.
const SEQ_INSET: f32 = 12.0;
/// Extra space between codons in the band.
const CODON_GAP: f32 = 10.0;
/// Widest the card's own copy gets: its sites line is the longest of the four,
/// and the card is centred on this so it sits under the middle of the band.
const CARD_W: f32 = 404.0;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Dnds,
    name: Phrase::new("同义与非同义", "Synonymous and not"),
    subtitle: Phrase::new("两个物种的同一段基因差在哪里", "where two species differ"),
    tagline: Phrase::new(
        "数密码子会把净化看成正选择",
        "counting codons reads purifying selection as positive",
    ),
    template: PAGE,
    category: Category::Population,
    aliases: &[
        "dnds",
        "dn-ds",
        "kaks",
        "ka-ks",
        "omega",
        "selection",
        "nei",
    ],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// Statistics panel labels.
const CODONS: Phrase = Phrase::new("密码子", "codons");
const SITE_LABEL: Phrase = Phrase::new("同义位点", "syn sites");
const CHANGE_LABEL: Phrase = Phrase::new("变化", "changes");

/// Ledger headings.
const SITE_HEAD: Phrase = Phrase::new("位点", "sites");
const CHANGE_HEAD: Phrase = Phrase::new("变化", "changes");
const SYN_ROW: Phrase = Phrase::new("同义", "syn");
const NON_ROW: Phrase = Phrase::new("非同义", "non");

const HANDOUT_1: Phrase = Phrase::new(
    "上一节的密码表只说明一个三联体编码什么，没有说明两个物种的同一段基因差几个碱基。第三位改变常常不改变氨基酸，第二位改变则几乎总是改变——同一处变化，代价不同。",
    "The codon table says what a triplet encodes, not how many bases two species differ by. A change in the third position often keeps the amino acid and one in the second almost never does: the same substitution, a different cost.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "直觉的做法是数密码子：氨基酸改变的记为非同义，未改变的记为同义，四比二得 2.0，据此报告正选择。错在分母：可同义改变的位置并不等于第三位，须按每个密码子的简并度逐一计数。",
    "The intuitive method counts codons: changes that alter the amino acid are non-synonymous, the rest synonymous, four against two gives 2.0, and positive selection is declared. The denominator is wrong: synonymous sites are not simply third positions, and degeneracy must be counted codon by codon.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "一个密码子有两处差异时，先发生哪一处无法确定；两条路径都计入再取平均，并补上同一处发生两次替换的情形。同一份数据，按密码子数是 2.0，按位点校正后是 0.34。",
    "When a codon differs at two sites, which changed first is unknown: count both paths and average, and add the case of two substitutions at one site. On the same data, counting codons gives 2.0 and the site-corrected ratio gives 0.34.",
);

/// Geometry of the two sequence rows, the card and the ledger.
#[derive(Clone, Copy)]
pub struct Board {
    /// Centre of the first base of the alignment.
    pub seq_x: f32,
    /// Distance between neighbouring bases.
    pub base_pitch: f32,
    /// Extra space between codons.
    pub codon_gap: f32,
    /// The first species' bases.
    pub ref_y: f32,
    /// The second species' bases.
    pub var_y: f32,
    /// The amino acids the first species' codons code for.
    pub acid_y: f32,
    /// The codon numbers.
    pub index_y: f32,
    /// Height of the band over the codon being read.
    pub band_y: f32,
    /// How tall that band is: from the first row to the acids under it.
    pub band_height: f32,
    /// Left edge of the card.
    pub card_x: f32,
    /// Left edge of the legend on the card's heading row. It is placed by its
    /// left edge, not by its right: the line is longer in Chinese than in
    /// English, and a run set East from here would change where it starts.
    pub legend_x: f32,
    /// Heading over the card and the ledger.
    pub head_y: f32,
    /// The two species labels over the triplets.
    pub label_y: f32,
    /// The two triplets in the card.
    pub codon_y: f32,
    /// How far right of the first triplet the second one sits.
    pub codon_gap_x: f32,
    /// The two amino acids.
    pub card_acid_y: f32,
    /// The synonymous-site arithmetic.
    pub sites_y: f32,
    /// The split into the two kinds of change.
    pub split_y: f32,
    /// How far right the second kind of change sits.
    pub split_x: f32,
    /// First line of the path list.
    pub path_y: f32,
    /// Distance between path lines.
    pub path_gap: f32,
    /// Left edge of the ledger, in the rail.
    pub ledger_x: f32,
    /// The first value column.
    pub site_x: f32,
    /// The second value column.
    pub change_x: f32,
    /// Heading row of the ledger.
    pub ledger_head_y: f32,
    /// The rule under the headings.
    pub ledger_rule_y: f32,
    /// The first ledger row.
    pub ledger_top: f32,
    /// Distance between the two ledger rows.
    pub ledger_gap: f32,
    /// The check that the sites add up.
    pub sum_y: f32,
    /// The two proportions.
    pub proportion_y: f32,
    /// The two distances.
    pub distance_y: f32,
    /// The ratio.
    pub omega_y: f32,
    /// What counting codons would have said: the screen's arithmetic line.
    pub naive_line: f32,
    /// The line that explains the current codon.
    pub note_line: f32,
    /// The verdict, once there is one.
    pub closing_line: f32,
    /// Left edge of the three full-width lines under the picture.
    pub label_x: f32,
}

impl Board {
    /// Lays the band out across the stage and the ledger down the rail.
    ///
    /// The band is the one element that is as wide as the screen: forty-five
    /// bases at the pitch they need. The card below it is only as wide as its
    /// longest line, so it is centred under the band rather than left against
    /// the margin with a third of the screen empty beside it. The ledger goes
    /// in the rail, where its totals line up as a column of their own.
    pub fn compute(frame: &Frame, bases: usize, codons: usize) -> Self {
        let stage = frame.main;
        let rail = frame.rail.unwrap_or(stage);
        let span = (stage.width() - 2.0 * SEQ_INSET).max(1.0);
        let gaps = codons.saturating_sub(1) as f32 * CODON_GAP;
        let base_pitch = if bases > 1 {
            ((span - gaps) / (bases - 1) as f32).clamp(14.0, 26.0)
        } else {
            0.0
        };
        let ref_y = stage.max.y - 10.0;
        let var_y = ref_y - 28.0;
        let acid_y = var_y - 26.0;
        let index_y = acid_y - 24.0;
        // The card starts a clear line under the numbers, then runs down in
        // even steps: labels, triplets, acids, sites, split, two paths.
        let head_y = index_y - 32.0;
        let label_y = head_y - 30.0;
        let codon_y = label_y - 34.0;
        let card_x = stage.min.x + (stage.width() - CARD_W).max(0.0) * 0.5;
        Self {
            seq_x: stage.min.x + SEQ_INSET + base_pitch * 0.5,
            base_pitch,
            codon_gap: CODON_GAP,
            ref_y,
            var_y,
            acid_y,
            index_y,
            band_y: (ref_y + acid_y) * 0.5,
            band_height: (ref_y - acid_y + 22.0).max(40.0),
            card_x,
            legend_x: stage.max.x - 286.0,
            head_y,
            label_y,
            codon_y,
            codon_gap_x: 200.0,
            card_acid_y: codon_y - 32.0,
            sites_y: codon_y - 64.0,
            split_y: codon_y - 96.0,
            split_x: 200.0,
            path_y: codon_y - 126.0,
            path_gap: 22.0,
            ledger_x: rail.min.x,
            site_x: rail.min.x + 150.0,
            change_x: rail.min.x + 320.0,
            ledger_head_y: head_y,
            ledger_rule_y: head_y - 16.0,
            ledger_top: head_y - 42.0,
            ledger_gap: 38.0,
            sum_y: head_y - 108.0,
            proportion_y: head_y - 144.0,
            distance_y: head_y - 178.0,
            omega_y: head_y - 214.0,
            naive_line: frame.foot.strip,
            note_line: frame.foot.note,
            closing_line: frame.foot.closing,
            label_x: frame.left(),
        }
    }

    /// Centre of one base of the alignment.
    pub fn base_x(&self, index: usize) -> f32 {
        self.seq_x + index as f32 * self.base_pitch + (index / 3) as f32 * self.codon_gap
    }

    /// Centre of one codon's three bases.
    pub fn codon_x(&self, codon: usize) -> f32 {
        (self.base_x(codon * 3) + self.base_x(codon * 3 + 2)) / 2.0
    }

    /// Width of the band over one codon.
    pub fn band_width(&self) -> f32 {
        self.base_pitch * 2.0 + 26.0
    }
}

/// Which example is on screen and what the walk has made of it.
pub struct State {
    index: usize,
    trace: dnds::Trace,
    board: Board,
    window: Vec2,
    revision: u64,
}

impl State {
    /// Opens on the pair whose protein is being kept in check.
    pub fn new(_options: &Options) -> Self {
        let index = 0;
        let trace = dnds::trace(dnds::EXAMPLES[index]);
        let window = Vec2::new(1600.0, 900.0);
        let example = dnds::EXAMPLES[index];
        let board =
            Board::compute(&Frame::of(window, PAGE), example.bases(), example.codons());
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
        dnds::EXAMPLES[self.index]
    }

    /// Rebuilds the run after the example changed.
    fn rebuild(&mut self) {
        self.trace = dnds::trace(self.example());
        let example = self.example();
        self.board = Board::compute(
            &Frame::of(self.window, PAGE),
            example.bases(),
            example.codons(),
        );
        self.revision += 1;
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Dnds
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn speed(&self) -> f32 {
        2.0
    }

    fn phase(&self, tick: usize) -> Phase {
        match self.trace.stage(tick) {
            Stage::Ask | Stage::Report => Phase::Test,
            Stage::Walk => Phase::Classify,
            Stage::Divide => Phase::Score,
            Stage::Correct => Phase::Correct,
        }
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let step = self.trace.step(tick);
        let tally = step.tally;
        let omega = match self.trace.stage(tick) {
            Stage::Report => match self.trace.omega() {
                Some(omega) => format!("{omega:.2}"),
                None => "-".to_owned(),
            },
            _ => "-".to_owned(),
        };
        vec![
            format!(
                "{} {}/{}",
                CODONS.get(lang),
                step.walked,
                self.example().codons()
            ),
            format!("{} {:.2}", SITE_LABEL.get(lang), tally.syn_sites),
            format!("{} {:.2}", CHANGE_LABEL.get(lang), tally.changes()),
            format!("dN/dS {omega}"),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let trace = &self.trace;
        let step = trace.step(tick);
        let stage = trace.stage(tick);
        let example = self.example();
        match stage {
            Stage::Ask => match lang {
                Lang::Zh => example.question.to_owned(),
                Lang::En => example.question_en.to_owned(),
            },
            Stage::Walk => {
                let codon = step.codon.as_ref().expect("a codon on every walk tick");
                let reference = codon.reference.rna();
                let variant = codon.variant.rna();
                let syn = dnds::short(codon.split.synonymous);
                let non = dnds::short(codon.split.nonsynonymous);
                match lang {
                    Lang::Zh => format!(
                        "第 {} 个：{reference} -> {variant}，{syn} 个同义变化、{non} 个非同义；账上 S {:.2}、Nd {:.2}。",
                        step.walked, step.tally.syn_sites, step.tally.non_changes
                    ),
                    Lang::En => format!(
                        "codon {}: {reference} -> {variant}, {syn} synonymous and {non} nonsynonymous; the ledger reads S {:.2}, Nd {:.2}.",
                        step.walked, step.tally.syn_sites, step.tally.non_changes
                    ),
                }
            }
            Stage::Divide => {
                let p = trace.proportion();
                match lang {
                    Lang::Zh => format!(
                        "变化除以位点：pS {:.3}、pN {:.3}。分母是同义位点数，不是密码子数。",
                        p.synonymous, p.nonsynonymous
                    ),
                    Lang::En => format!(
                        "changes over sites: pS {:.3}, pN {:.3}. The divisor is synonymous sites, not codons.",
                        p.synonymous, p.nonsynonymous
                    ),
                }
            }
            Stage::Correct => match (trace.corrected(), lang) {
                (Some(d), Lang::Zh) => format!(
                    "Jukes-Cantor：dS {:.3}、dN {:.3}——比例越大补回来的越多，两个数不是等比例放大。",
                    d.synonymous, d.nonsynonymous
                ),
                (Some(d), Lang::En) => format!(
                    "Jukes-Cantor: dS {:.3}, dN {:.3} - the larger proportion is lifted more, so the two are not scaled alike.",
                    d.synonymous, d.nonsynonymous
                ),
                (None, Lang::Zh) => "有一个比例过了四分之三，校正公式给不出数。".to_owned(),
                (None, Lang::En) => {
                    "a proportion is past three quarters and the correction has no answer.".to_owned()
                }
            },
            Stage::Report => match (trace.omega(), lang) {
                (Some(omega), Lang::Zh) => format!(
                    "dN/dS = {omega:.2}；数密码子会给 {}。",
                    naive_ratio(trace, Lang::Zh)
                ),
                (Some(omega), Lang::En) => format!(
                    "dN/dS = {omega:.2}; counting codons gives {}.",
                    naive_ratio(trace, Lang::En)
                ),
                (None, Lang::Zh) => "没有同义变化，这个比值没有定义。".to_owned(),
                (None, Lang::En) => "no synonymous change, so the ratio is not defined.".to_owned(),
            },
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
        dnds::EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % dnds::EXAMPLES.len();
        self.rebuild();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = dnds::EXAMPLES.iter().position(|entry| entry.id == id) else {
            return false;
        };
        self.index = index;
        self.rebuild();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.window = ctx.window;
        let example = self.example();
        self.board = Board::compute(
            &Frame::of(ctx.window, PAGE),
            example.bases(),
            example.codons(),
        );
        draw(ctx, self);
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// The ratio counting codons would give, as the screen prints it.
fn naive_ratio(trace: &dnds::Trace, lang: Lang) -> String {
    match trace.naive.ratio() {
        Some(ratio) => format!("{ratio:.2}"),
        None => match lang {
            Lang::Zh => "无从算起".to_owned(),
            Lang::En => "nothing to divide".to_owned(),
        },
    }
}

/// Heading over the card: which codon is being read.
fn card_head(trace: &dnds::Trace, step: &dnds::Step, lang: Lang) -> String {
    let codons = trace.example.codons();
    if step.walked == 0 {
        return match lang {
            Lang::Zh => "还没开始数".to_owned(),
            Lang::En => "nothing read yet".to_owned(),
        };
    }
    if step.walked < codons {
        return match lang {
            Lang::Zh => format!("第 {} 个密码子", step.walked),
            Lang::En => format!("codon {} of {codons}", step.walked),
        };
    }
    match lang {
        Lang::Zh => format!("读完了 {codons} 个密码子，最后一个是它"),
        Lang::En => format!("{codons} codons read, this was the last"),
    }
}

/// The site count, with the two codons' values written out.
///
/// The average is the point: a codon that changed has a different number of
/// synonymous sites afterwards, so neither codon alone is the divisor.
fn sites_text(codon: &dnds::CodonPair, lang: Lang) -> String {
    let from = dnds::synonymous_sites(codon.reference);
    let into = dnds::synonymous_sites(codon.variant);
    let label = match lang {
        Lang::Zh => "同义位点",
        Lang::En => "syn sites",
    };
    format!(
        "{label} ({} + {}) / 2 = {}",
        dnds::short(from),
        dnds::short(into),
        dnds::short(codon.sites)
    )
}

/// The two numbers the codon contributes, each with its own label.
fn split_texts(codon: &dnds::CodonPair, lang: Lang) -> (String, String) {
    match lang {
        Lang::Zh => (
            format!("同义 {}", dnds::short(codon.split.synonymous)),
            format!("非同义 {}", dnds::short(codon.split.nonsynonymous)),
        ),
        Lang::En => (
            format!("syn {}", dnds::short(codon.split.synonymous)),
            format!("non {}", dnds::short(codon.split.nonsynonymous)),
        ),
    }
}

/// The orders the changes could have happened in, at most two lines.
///
/// Six lines of three-difference paths would neither fit nor teach more than
/// two, so the rest are counted instead of drawn.
fn path_texts(codon: &dnds::CodonPair, lang: Lang) -> (String, String) {
    let joined = |path: &dnds::Path| {
        path.codons
            .iter()
            .map(|codon| codon.rna())
            .collect::<Vec<String>>()
            .join(" -> ")
    };
    let (syn, non) = match lang {
        Lang::Zh => ("同义", "非"),
        Lang::En => ("syn", "non"),
    };
    let line = |path: &dnds::Path| {
        if path.valid {
            format!(
                "{}   {syn} {} / {non} {}",
                joined(path),
                dnds::short(path.split.synonymous),
                dnds::short(path.split.nonsynonymous)
            )
        } else {
            format!("{}   经过终止密码子，不算", joined(path))
        }
    };
    match (codon.paths.first(), codon.paths.get(1)) {
        (None, _) => match lang {
            Lang::Zh => ("两个密码子一模一样，没有变化可算".to_owned(), String::new()),
            Lang::En => ("the two codons are identical".to_owned(), String::new()),
        },
        (Some(first), None) => (line(first), String::new()),
        (Some(first), Some(second)) => {
            let mut tally_line = line(second);
            if codon.paths.len() > 2 {
                tally_line = match lang {
                    Lang::Zh => format!("{} 条顺序，取平均", codon.paths.len()),
                    Lang::En => format!("{} orders, averaged", codon.paths.len()),
                };
            }
            (line(first), tally_line)
        }
    }
}

/// Heading over the ledger, which moves while the walk is running.
fn ledger_head(trace: &dnds::Trace, step: &dnds::Step, lang: Lang) -> String {
    let total = trace.example.codons();
    if step.walked == 0 {
        return match lang {
            Lang::Zh => format!("账本 · 一个都还没记（共 {total}）"),
            Lang::En => format!("ledger - nothing yet (of {total})"),
        };
    }
    match lang {
        Lang::Zh => format!("账本 · 记到第 {} 个（共 {}）", step.walked, total),
        Lang::En => format!("ledger - {} of {}", step.walked, total),
    }
}

/// The check that the four cells account for every base.
fn sum_text(tally: dnds::Tally, lang: Lang) -> String {
    match lang {
        Lang::Zh => format!(
            "{} + {} = {} 个位点",
            dnds::short(tally.syn_sites),
            dnds::short(tally.non_sites),
            dnds::short(tally.sites())
        ),
        Lang::En => format!(
            "{} + {} = {} sites",
            dnds::short(tally.syn_sites),
            dnds::short(tally.non_sites),
            dnds::short(tally.sites())
        ),
    }
}

/// The two proportions, once everything is counted.
fn proportion_text(trace: &dnds::Trace, stage: Stage) -> String {
    if !matches!(stage, Stage::Correct | Stage::Report) {
        return String::new();
    }
    let p = trace.proportion();
    format!("pS {:.3}   pN {:.3}", p.synonymous, p.nonsynonymous)
}

/// The two distances, after the correction.
fn distance_text(trace: &dnds::Trace, stage: Stage) -> String {
    if stage != Stage::Report {
        return String::new();
    }
    match trace.corrected() {
        Some(d) => format!("dS {:.3}   dN {:.3}", d.synonymous, d.nonsynonymous),
        None => "dS -   dN -".to_owned(),
    }
}

/// The ratio, once both distances exist.
fn omega_text(trace: &dnds::Trace, stage: Stage) -> String {
    if stage != Stage::Report {
        return String::new();
    }
    match trace.omega() {
        Some(omega) => format!("dN/dS {omega:.2}"),
        None => "dN/dS -".to_owned(),
    }
}

/// What the ratio means, in two words.
fn verdict_text(trace: &dnds::Trace, stage: Stage, lang: Lang) -> String {
    if stage != Stage::Report {
        return String::new();
    }
    match (trace.verdict(), lang) {
        (Verdict::Purifying, Lang::Zh) => "净化选择".to_owned(),
        (Verdict::Purifying, Lang::En) => "purifying".to_owned(),
        (Verdict::Neutral, Lang::Zh) => "近乎中性".to_owned(),
        (Verdict::Neutral, Lang::En) => "nearly neutral".to_owned(),
        (Verdict::Positive, Lang::Zh) => "正选择".to_owned(),
        (Verdict::Positive, Lang::En) => "positive".to_owned(),
        (Verdict::Silent, Lang::Zh) => "无从判断".to_owned(),
        (Verdict::Silent, Lang::En) => "no ratio".to_owned(),
    }
}

/// The count a first pass makes, sitting under the ledger for comparison.
fn naive_text(trace: &dnds::Trace, stage: Stage, lang: Lang) -> String {
    if stage != Stage::Report {
        return String::new();
    }
    let naive = trace.naive;
    match (naive.ratio(), lang) {
        (Some(ratio), Lang::Zh) => format!(
            "按密码子数：{} 非同义 / {} 同义 = {ratio:.2}",
            naive.nonsynonymous, naive.synonymous
        ),
        (Some(ratio), Lang::En) => format!(
            "counting codons: {} non / {} syn = {ratio:.2}",
            naive.nonsynonymous, naive.synonymous
        ),
        (None, Lang::Zh) => "按密码子数：没有同义密码子，算不出比值".to_owned(),
        (None, Lang::En) => {
            "counting codons: no synonymous codon to divide by".to_owned()
        }
    }
}

/// One line under the card saying what the current tick is doing.
fn note_text(
    trace: &dnds::Trace,
    step: &dnds::Step,
    stage: Stage,
    lang: Lang,
) -> String {
    match stage {
        Stage::Ask => match lang {
            Lang::Zh => "两个物种的同一段基因，一个密码子一个密码子对过去：变化落在第几位，决定它要不要改蛋白。"
                .to_owned(),
            Lang::En => {
                "one gene in two species, read codon by codon: which position moved decides whether the protein moved with it."
                    .to_owned()
            }
        },
        Stage::Walk => {
            let codon = step.codon.as_ref().expect("a codon on every walk tick");
            let changes = codon.split.total();
            let changed = codon.reference.amino() != codon.variant.amino();
            let from = codon.reference.amino().triplet();
            let into = codon.variant.amino().triplet();
            match (changes, changed, lang) {
                (0.0, _, Lang::Zh) => "这个密码子一模一样：没有变化，也不占账。".to_owned(),
                (0.0, _, Lang::En) => "identical, so nothing goes into the ledger.".to_owned(),
                (_, false, Lang::Zh) => format!(
                    "{from} 还是 {into}：变化落在同一个氨基酸内部，算同义。"
                ),
                (_, false, Lang::En) => format!(
                    "{from} stays {into}: the change lands inside one amino acid, so it counts as synonymous."
                ),
                (_, true, Lang::Zh) if codon.paths.len() > 1 => format!(
                    "{from} 变成 {into}：这一处一定改蛋白；两处差异，两种顺序各走一遍再平均。"
                ),
                (_, true, Lang::En) if codon.paths.len() > 1 => format!(
                    "{from} becomes {into}: the protein changes here, and with two differences both orders are walked and averaged."
                ),
                (_, true, Lang::Zh) => {
                    format!("{from} 变成 {into}：这一处一定改蛋白，算 1 个非同义。")
                }
                (_, true, Lang::En) => format!(
                    "{from} becomes {into}: the protein changes here, so it counts as one nonsynonymous change."
                ),
            }
        }
        Stage::Divide => {
            let tally = trace.tally();
            match lang {
                Lang::Zh => format!(
                    "Sd / S = {} / {}，Nd / N = {} / {}：分母是同义位点数，不是密码子数。",
                    dnds::short(tally.syn_changes),
                    dnds::short(tally.syn_sites),
                    dnds::short(tally.non_changes),
                    dnds::short(tally.non_sites)
                ),
                Lang::En => format!(
                    "Sd / S = {} / {}, Nd / N = {} / {}: the divisor is sites, not codons.",
                    dnds::short(tally.syn_changes),
                    dnds::short(tally.syn_sites),
                    dnds::short(tally.non_changes),
                    dnds::short(tally.non_sites)
                ),
            }
        }
        Stage::Correct => match lang {
            Lang::Zh => "同一个位置可以变两次、只留下一个差异，看到的比例总偏小；过了四分之三，公式不再有答案。"
                .to_owned(),
            Lang::En => {
                "a site can change twice and leave one difference, so the proportion always understates; past three quarters the formula gives up."
                    .to_owned()
            }
        },
        Stage::Report => match lang {
            Lang::Zh => "分子不是变化数，分母不是密码子数——两处都错，所以数密码子会把净化读成正选择。"
                .to_owned(),
            Lang::En => {
                "the numerator is not the count of changes and the denominator is not codons: wrong twice over, so the count reads purifying selection as positive."
                    .to_owned()
            }
        },
    }
}

/// The last line: what the two ways of counting disagree about. Empty until the
/// report, because printing it earlier would answer the question.
fn closing_line(trace: &dnds::Trace, stage: Stage, lang: Lang) -> String {
    if stage != Stage::Report {
        return String::new();
    }
    let naive = naive_ratio(trace, lang);
    let tally = trace.tally();
    let kept = dnds::short(tally.non_changes);
    let total = dnds::short(tally.changes());
    match (trace.omega(), trace.verdict(), lang) {
        (Some(omega), Verdict::Purifying, Lang::Zh) => format!(
            "数密码子得到 {naive}，看着像正选择；按位点算 {omega:.2}——{total} 处变化里，只有 {kept} 处被留下。"
        ),
        (Some(omega), Verdict::Purifying, Lang::En) => format!(
            "counting codons gives {naive}, which reads as positive selection; by sites it is {omega:.2} - of {total} changes, {kept} were kept."
        ),
        (Some(omega), Verdict::Neutral, Lang::Zh) => format!(
            "数密码子得到 {naive}，看着是强正选择；按位点算 {omega:.2}——几乎中性，{total} 处变化留下 {kept} 处。"
        ),
        (Some(omega), Verdict::Neutral, Lang::En) => format!(
            "counting codons gives {naive}, which reads as strong positive selection; by sites it is {omega:.2} - nearly neutral, {kept} of {total} changes kept."
        ),
        (Some(omega), Verdict::Positive, Lang::Zh) => format!(
            "数密码子得到 {naive}，按位点算是 {omega:.2}——两次都过一，改到蛋白上的变化真的被留下了。"
        ),
        (Some(omega), Verdict::Positive, Lang::En) => format!(
            "counting codons gives {naive}, and by sites it is {omega:.2} - over one either way, the changes to the protein are being kept."
        ),
        (_, _, Lang::Zh) => "没有一处同义变化：比值没有定义，这一对序列说不出选择。".to_owned(),
        (_, _, Lang::En) => {
            "not one synonymous change, so the ratio is undefined and this pair says nothing about selection."
                .to_owned()
        }
    }
}

/// Backgrounds and markers the sync system moves.
#[derive(Component, Clone, Copy)]
pub enum Shape {
    /// The band over the codon being read.
    Cursor,
}

/// Texts the sync system rewrites or recolours.
#[derive(Component, Clone, Copy)]
pub enum Part {
    /// One base of the first sequence.
    RefBase(usize),
    /// One base of the second sequence.
    VarBase(usize),
    /// The amino acid of one codon, as the first sequence reads it.
    Acid(usize),
    /// The heading over the card.
    CardHead,
    /// The label over the first triplet.
    CardRefLabel,
    /// The label over the second triplet.
    CardVarLabel,
    /// The arrow between the two triplets.
    CardArrow,
    /// The first species' triplet.
    CardRef,
    /// The second species' triplet.
    CardVar,
    /// The first species' amino acid.
    CardRefAcid,
    /// The second species' amino acid.
    CardVarAcid,
    /// The synonymous sites of this codon.
    Sites,
    /// The synonymous changes.
    SplitSyn,
    /// The nonsynonymous changes.
    SplitNon,
    /// The first order the changes could have happened in.
    Path0,
    /// The second order, or a count of the rest.
    Path1,
    /// Heading over the ledger.
    LedgerHead,
    /// Synonymous sites, added up.
    CellSynSites,
    /// Nonsynonymous sites, added up.
    CellNonSites,
    /// Synonymous changes, added up.
    CellSynChanges,
    /// Nonsynonymous changes, added up.
    CellNonChanges,
    /// The check that the sites add up to the length.
    SitesSum,
    /// The two proportions.
    Proportion,
    /// The two distances.
    Distance,
    /// The ratio.
    Omega,
    /// What the ratio means.
    Verdict,
    /// What counting codons would have said.
    Naive,
    /// The line under the card.
    Note,
    /// The verdict, only once everything is counted.
    Closing,
}

/// Which face a label is set in.
fn face(mono: bool) -> Face {
    if mono { Face::Mono } else { Face::Ui }
}

/// The baseline of a line given by its vertical middle.
fn line(at: Vec2, mono: bool, size: f32) -> Vec2 {
    Vec2::new(at.x, textgfx::baseline_of_middle(at.y, face(mono), size))
}

/// Spawns one line the sync system rewrites.
#[allow(clippy::too_many_arguments)]
fn spawn_text(
    ctx: &mut BuildCtx,
    mono: bool,
    size: f32,
    color: Color,
    anchor: Anchor,
    at: Vec2,
    part: Part,
) {
    Run::new("", face(mono), size, color).draw(
        ctx,
        line(at, mono, size),
        anchor,
        (part, ViewMarker::Dnds),
    );
}

/// Spawns a fixed label the sync system never touches.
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
        ViewMarker::Dnds,
    );
}

fn draw(ctx: &mut BuildCtx, state: &State) {
    let board = state.board;
    let lang = ctx.lang;
    let example = state.example();

    // The band over the codon being read, behind everything else.
    ctx.commands.spawn((
        Sprite {
            color: Color::NONE,
            custom_size: Some(Vec2::new(board.band_width(), board.band_height)),
            ..default()
        },
        Transform::from_xyz(board.codon_x(0), board.band_y, 0.5),
        Shape::Cursor,
        ViewMarker::Dnds,
    ));

    // The two sequences, one text object per base so a difference can be
    // coloured without rebuilding the line.
    for index in 0..example.bases() {
        for (y, part) in [
            (board.ref_y, Part::RefBase(index)),
            (board.var_y, Part::VarBase(index)),
        ] {
            spawn_text(
                ctx,
                true,
                24.0,
                theme::TEXT_SECONDARY,
                Anchor::Center,
                Vec2::new(board.base_x(index), y),
                part,
            );
        }
    }
    for codon in 0..example.codons() {
        spawn_text(
            ctx,
            true,
            15.0,
            theme::TEXT_DIM,
            Anchor::Center,
            Vec2::new(board.codon_x(codon), board.acid_y),
            Part::Acid(codon),
        );
        if (codon + 1) % 5 == 0 || codon == 0 {
            spawn_label(
                ctx,
                &(codon + 1).to_string(),
                true,
                11.0,
                theme::TEXT_DIM.with_alpha(0.7),
                Anchor::Center,
                Vec2::new(board.codon_x(codon), board.index_y),
            );
        }
    }

    // What the two codes on the band mean.
    spawn_label(
        ctx,
        match lang {
            Lang::Zh => "红字＝两个序列不同 · 框＝正在读",
            Lang::En => "red = the two differ · box = being read",
        },
        false,
        14.0,
        theme::TEXT_DIM,
        Anchor::West,
        Vec2::new(board.legend_x, board.head_y),
    );

    // The card: heading, the two triplets, the two amino acids.
    spawn_text(
        ctx,
        false,
        15.0,
        theme::TEXT_DIM,
        Anchor::West,
        Vec2::new(board.card_x, board.head_y),
        Part::CardHead,
    );
    for (x, part) in [
        (0.0, Part::CardRefLabel),
        (board.codon_gap_x, Part::CardVarLabel),
    ] {
        spawn_text(
            ctx,
            false,
            13.0,
            theme::TEXT_DIM.with_alpha(0.8),
            Anchor::West,
            Vec2::new(board.card_x + x, board.label_y),
            part,
        );
    }
    spawn_text(
        ctx,
        true,
        46.0,
        theme::TEXT,
        Anchor::West,
        Vec2::new(board.card_x, board.codon_y),
        Part::CardRef,
    );
    spawn_text(
        ctx,
        true,
        28.0,
        theme::TEXT_DIM,
        Anchor::Center,
        Vec2::new(
            board.card_x + board.codon_gap_x / 2.0 + 4.0,
            board.codon_y + 6.0,
        ),
        Part::CardArrow,
    );
    spawn_text(
        ctx,
        true,
        46.0,
        theme::TEXT,
        Anchor::West,
        Vec2::new(board.card_x + board.codon_gap_x, board.codon_y),
        Part::CardVar,
    );
    spawn_text(
        ctx,
        true,
        22.0,
        theme::TEXT_SECONDARY,
        Anchor::West,
        Vec2::new(board.card_x, board.card_acid_y),
        Part::CardRefAcid,
    );
    spawn_text(
        ctx,
        true,
        22.0,
        theme::WARM,
        Anchor::West,
        Vec2::new(board.card_x + board.codon_gap_x, board.card_acid_y),
        Part::CardVarAcid,
    );
    spawn_text(
        ctx,
        false,
        19.0,
        theme::TEXT_SECONDARY,
        Anchor::West,
        Vec2::new(board.card_x, board.sites_y),
        Part::Sites,
    );
    spawn_text(
        ctx,
        false,
        20.0,
        theme::MATCH,
        Anchor::West,
        Vec2::new(board.card_x, board.split_y),
        Part::SplitSyn,
    );
    spawn_text(
        ctx,
        false,
        20.0,
        theme::MISS,
        Anchor::West,
        Vec2::new(board.card_x + board.split_x, board.split_y),
        Part::SplitNon,
    );
    for (index, part) in [Part::Path0, Part::Path1].into_iter().enumerate() {
        spawn_text(
            ctx,
            false,
            16.0,
            theme::TEXT_DIM,
            Anchor::West,
            Vec2::new(board.card_x, board.path_y - index as f32 * board.path_gap),
            part,
        );
    }

    // The ledger: two rows of two cells, with headings over them.
    spawn_text(
        ctx,
        false,
        15.0,
        theme::TEXT_DIM,
        Anchor::West,
        Vec2::new(board.ledger_x, board.head_y),
        Part::LedgerHead,
    );
    for (x, phrase) in [(board.site_x, SITE_HEAD), (board.change_x, CHANGE_HEAD)] {
        spawn_label(
            ctx,
            phrase.get(lang),
            false,
            13.0,
            theme::TEXT_DIM,
            Anchor::Center,
            Vec2::new(x, board.ledger_head_y),
        );
    }
    for (index, phrase) in [SYN_ROW, NON_ROW].into_iter().enumerate() {
        spawn_label(
            ctx,
            phrase.get(lang),
            false,
            19.0,
            theme::TEXT_SECONDARY,
            Anchor::West,
            Vec2::new(
                board.ledger_x,
                board.ledger_top - index as f32 * board.ledger_gap,
            ),
        );
    }
    ctx.commands.spawn((
        Sprite {
            color: theme::TEXT_DIM.with_alpha(0.35),
            custom_size: Some(Vec2::new(board.change_x - board.ledger_x + 24.0, 1.2)),
            ..default()
        },
        Transform::from_xyz(
            (board.ledger_x + board.change_x) / 2.0 + 12.0,
            board.ledger_rule_y,
            0.8,
        ),
        ViewMarker::Dnds,
    ));
    for (part, x, y, color) in [
        (
            Part::CellSynSites,
            board.site_x,
            board.ledger_top,
            theme::TEXT,
        ),
        (
            Part::CellSynChanges,
            board.change_x,
            board.ledger_top,
            theme::MATCH,
        ),
        (
            Part::CellNonSites,
            board.site_x,
            board.ledger_top - board.ledger_gap,
            theme::TEXT,
        ),
        (
            Part::CellNonChanges,
            board.change_x,
            board.ledger_top - board.ledger_gap,
            theme::WARM,
        ),
    ] {
        spawn_text(
            ctx,
            true,
            24.0,
            color,
            Anchor::Center,
            Vec2::new(x, y),
            part,
        );
    }
    spawn_text(
        ctx,
        false,
        13.0,
        theme::TEXT_DIM,
        Anchor::West,
        Vec2::new(board.ledger_x, board.sum_y),
        Part::SitesSum,
    );
    for (part, y) in [
        (Part::Proportion, board.proportion_y),
        (Part::Distance, board.distance_y),
    ] {
        spawn_text(
            ctx,
            true,
            20.0,
            theme::TEXT_SECONDARY,
            Anchor::West,
            Vec2::new(board.ledger_x, y),
            part,
        );
    }
    spawn_text(
        ctx,
        true,
        32.0,
        theme::ACCENT,
        Anchor::West,
        Vec2::new(board.ledger_x, board.omega_y),
        Part::Omega,
    );
    spawn_text(
        ctx,
        false,
        20.0,
        theme::ACCENT,
        Anchor::West,
        Vec2::new(board.ledger_x + 250.0, board.omega_y),
        Part::Verdict,
    );
    spawn_text(
        ctx,
        false,
        16.0,
        theme::WARM,
        Anchor::West,
        Vec2::new(board.label_x, board.naive_line),
        Part::Naive,
    );

    // The two lines at the foot of the screen.
    for (part, y, color) in [
        (Part::Note, board.note_line, theme::TEXT_SECONDARY),
        (Part::Closing, board.closing_line, theme::TEXT_DIM),
    ] {
        spawn_text(
            ctx,
            false,
            17.0,
            color,
            Anchor::West,
            Vec2::new(board.label_x, y),
            part,
        );
    }
}

/// Moves the band and fills the card, the ledger and the lines as the replay
/// advances.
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
    let stage = trace.stage(tick);
    let lang = loc.lang;
    let example = state.example();
    // The three summing ticks read a finished account; the card keeps the last
    // codon it read rather than going blank under the totals.
    let codon = step.codon.as_ref().or_else(|| match stage {
        Stage::Divide | Stage::Correct | Stage::Report => {
            trace.step(example.codons()).codon.as_ref()
        }
        _ => None,
    });

    for (shape, mut sprite, mut transform) in &mut shapes {
        match *shape {
            Shape::Cursor => {
                if stage == Stage::Walk {
                    transform.translation.x = board.codon_x(step.walked - 1);
                    sprite.color = theme::ACCENT.with_alpha(0.12);
                } else {
                    sprite.color = Color::NONE;
                }
            }
        }
    }

    for (part, mut text, mut color, mut transform) in &mut parts {
        match *part {
            Part::RefBase(index) | Part::VarBase(index) => {
                let first = example.reference[index / 3].as_bytes()[index % 3] as char;
                let second = example.variant[index / 3].as_bytes()[index % 3] as char;
                let mine = if matches!(*part, Part::RefBase(_)) {
                    first
                } else {
                    second
                };
                let wanted = mine.to_string();
                if text.0 != wanted {
                    text.0 = wanted;
                }
                let walked = index / 3 < step.walked;
                color.0 = if first != second {
                    theme::WARM
                } else if walked {
                    theme::TEXT_SECONDARY
                } else {
                    theme::TEXT_DIM
                };
            }
            Part::Acid(index) => {
                let reference = example.reference_codon(index);
                let variant = example.variant_codon(index);
                let code = reference.amino().code().to_string();
                if text.0 != code {
                    text.0 = code;
                }
                let walked = index < step.walked;
                color.0 = if reference.amino() != variant.amino() {
                    theme::WARM
                } else if walked {
                    theme::TEXT_SECONDARY
                } else {
                    theme::TEXT_DIM
                };
            }
            Part::CardHead => {
                let wanted = card_head(trace, step, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::CardRefLabel | Part::CardVarLabel => {
                let wanted = match codon {
                    Some(_) => {
                        if matches!(*part, Part::CardRefLabel) {
                            match lang {
                                Lang::Zh => "物种一",
                                Lang::En => "first",
                            }
                        } else {
                            match lang {
                                Lang::Zh => "物种二",
                                Lang::En => "second",
                            }
                        }
                    }
                    None => "",
                };
                if text.0 != wanted {
                    text.0 = wanted.to_owned();
                }
            }
            Part::CardArrow => {
                let wanted = if codon.is_some() { "->" } else { "" };
                if text.0 != wanted {
                    text.0 = wanted.to_owned();
                }
                // Empty on the first frame, so its width moves the middle.
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    line(
                        Vec2::new(
                            board.card_x + board.codon_gap_x / 2.0 + 4.0,
                            board.codon_y + 6.0,
                        ),
                        true,
                        28.0,
                    ),
                    Anchor::Center,
                    28.0,
                );
            }
            Part::CardRef | Part::CardVar => {
                let wanted = match codon {
                    Some(codon) => {
                        if matches!(*part, Part::CardRef) {
                            codon.reference.rna()
                        } else {
                            codon.variant.rna()
                        }
                    }
                    None => String::new(),
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                color.0 = if codon.is_some() {
                    theme::TEXT
                } else {
                    theme::TEXT_DIM
                };
            }
            Part::CardRefAcid | Part::CardVarAcid => {
                let wanted = match codon {
                    Some(codon) => {
                        if matches!(*part, Part::CardRefAcid) {
                            codon.reference.amino().triplet().to_owned()
                        } else {
                            codon.variant.amino().triplet().to_owned()
                        }
                    }
                    None => String::new(),
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                let changed = codon
                    .map(|codon| codon.reference.amino() != codon.variant.amino())
                    .unwrap_or(false);
                color.0 = if changed && matches!(*part, Part::CardVarAcid) {
                    theme::WARM
                } else {
                    theme::TEXT_SECONDARY
                };
            }
            Part::Sites => {
                let wanted = codon
                    .map(|codon| sites_text(codon, lang))
                    .unwrap_or_default();
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::SplitSyn | Part::SplitNon => {
                let wanted = match codon {
                    Some(codon) => {
                        let (syn, non) = split_texts(codon, lang);
                        if matches!(*part, Part::SplitSyn) {
                            syn
                        } else {
                            non
                        }
                    }
                    None => String::new(),
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
                let empty = codon
                    .map(|codon| {
                        if matches!(*part, Part::SplitSyn) {
                            codon.split.synonymous == 0.0
                        } else {
                            codon.split.nonsynonymous == 0.0
                        }
                    })
                    .unwrap_or(true);
                color.0 = if empty {
                    theme::TEXT_DIM
                } else if matches!(*part, Part::SplitSyn) {
                    theme::MATCH
                } else {
                    theme::MISS
                };
            }
            Part::Path0 | Part::Path1 => {
                let wanted = match codon {
                    Some(codon) => {
                        let (first, second) = path_texts(codon, lang);
                        if matches!(*part, Part::Path0) {
                            first
                        } else {
                            second
                        }
                    }
                    None => String::new(),
                };
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::LedgerHead => {
                let wanted = ledger_head(trace, step, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::CellSynSites
            | Part::CellNonSites
            | Part::CellSynChanges
            | Part::CellNonChanges => {
                let tally = step.tally;
                let value = match *part {
                    Part::CellSynSites => tally.syn_sites,
                    Part::CellNonSites => tally.non_sites,
                    Part::CellSynChanges => tally.syn_changes,
                    _ => tally.non_changes,
                };
                let wanted = format!("{value:.2}");
                if text.0 != wanted {
                    text.0 = wanted;
                }
                // Centred under its heading, and born empty: the value's width
                // decides its left edge, so it goes back on the column every
                // frame.
                let row = if matches!(*part, Part::CellSynSites | Part::CellSynChanges) {
                    board.ledger_top
                } else {
                    board.ledger_top - board.ledger_gap
                };
                let column = if matches!(*part, Part::CellSynSites | Part::CellNonSites)
                {
                    board.site_x
                } else {
                    board.change_x
                };
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Mono,
                    line(Vec2::new(column, row), true, 24.0),
                    Anchor::Center,
                    24.0,
                );
            }
            Part::SitesSum => {
                let wanted = sum_text(step.tally, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Proportion => {
                let wanted = proportion_text(trace, stage);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Distance => {
                let wanted = distance_text(trace, stage);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Omega => {
                let wanted = omega_text(trace, stage);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Verdict => {
                let wanted = verdict_text(trace, stage, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Naive => {
                let wanted = naive_text(trace, stage, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Note => {
                let wanted = note_text(trace, step, stage, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
            Part::Closing => {
                let wanted = closing_line(trace, stage, lang);
                if text.0 != wanted {
                    text.0 = wanted;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use helixplay_core::dnds::EXAMPLES;

    fn state(index: usize) -> State {
        let mut state = State::new(&Options::default());
        state.index = index;
        state.rebuild();
        state
    }

    #[test]
    fn the_card_holds_the_codon_the_tick_is_reading() {
        let state = state(0);
        let step = state.trace.step(EXAMPLES[0].codons());
        let codon = step.codon.as_ref().expect("a codon");
        assert_eq!(codon.reference.rna(), "CCU");
        assert_eq!(codon.variant.rna(), "CAA");
        assert_eq!(codon.paths.len(), 2);
        // And on the question tick the card holds nothing rather than the last
        // codon it saw.
        assert!(state.trace.step(0).codon.is_none());
    }

    #[test]
    fn the_card_names_both_orders_when_a_codon_has_two_differences() {
        let state = state(0);
        let codon = state
            .trace
            .step(EXAMPLES[0].codons())
            .codon
            .clone()
            .expect("a codon");
        let (first, second) = path_texts(&codon, Lang::Zh);
        assert!(first.contains("CCU -> CAU -> CAA"), "{first}");
        assert!(second.contains("CCU -> CCA -> CAA"), "{second}");
        // A codon with one difference has one order and no second line.
        let single = state.trace.step(2).codon.clone().expect("a codon");
        let (first, second) = path_texts(&single, Lang::Zh);
        assert!(first.contains("GUU -> GUC"), "{first}");
        assert!(second.is_empty());
    }

    #[test]
    fn the_ratio_only_appears_at_the_report() {
        let state = state(0);
        let last = state.trace.timeline_len() - 1;
        for tick in 0..last {
            let stage = state.trace.stage(tick);
            assert!(omega_text(&state.trace, stage).is_empty(), "tick {tick}");
            assert!(naive_text(&state.trace, stage, Lang::Zh).is_empty());
        }
        let stage = state.trace.stage(last);
        assert!(omega_text(&state.trace, stage).starts_with("dN/dS 0."));
        assert!(naive_text(&state.trace, stage, Lang::Zh).contains("2.00"));
    }

    #[test]
    fn every_tick_has_a_line_and_a_note() {
        for (index, _example) in EXAMPLES.iter().enumerate() {
            let state = state(index);
            for tick in 0..state.trace.timeline_len() {
                let step = state.trace.step(tick);
                let stage = state.trace.stage(tick);
                for lang in [Lang::Zh, Lang::En] {
                    assert!(
                        !state.narration(tick, lang).trim().is_empty(),
                        "narration {tick} in {lang:?}"
                    );
                    assert!(
                        !note_text(&state.trace, step, stage, lang).trim().is_empty(),
                        "note {tick} in {lang:?}"
                    );
                    assert!(
                        !card_head(&state.trace, step, lang).trim().is_empty(),
                        "head {tick} in {lang:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_closing_line_waits_for_the_report() {
        let state = state(0);
        let last = state.trace.timeline_len() - 1;
        for tick in 0..last {
            let stage = state.trace.stage(tick);
            assert!(
                closing_line(&state.trace, stage, Lang::Zh).is_empty(),
                "tick {tick} prints the verdict early"
            );
        }
        let closing = closing_line(&state.trace, state.trace.stage(last), Lang::Zh);
        assert!(closing.contains("按位点算"), "{closing}");
    }

    #[test]
    fn the_two_pairs_say_different_things_at_the_end() {
        let first = state(0);
        let second = state(1);
        let last = first.trace.timeline_len() - 1;
        let one = closing_line(&first.trace, first.trace.stage(last), Lang::Zh);
        let two = closing_line(&second.trace, second.trace.stage(last), Lang::Zh);
        assert_ne!(one, two);
        assert!(two.contains("几乎中性"), "{two}");
    }

    #[test]
    fn the_phases_follow_the_stages() {
        let state = state(0);
        let codons = EXAMPLES[0].codons();
        assert_eq!(state.phase(0), Phase::Test);
        assert_eq!(state.phase(1), Phase::Classify);
        assert_eq!(state.phase(codons), Phase::Classify);
        assert_eq!(state.phase(codons + 1), Phase::Score);
        assert_eq!(state.phase(codons + 2), Phase::Correct);
        assert_eq!(state.phase(codons + 3), Phase::Test);
    }

    #[test]
    fn the_statistics_count_the_codons_and_the_ratio() {
        let state = state(0);
        let rows = state.stats(0, Lang::Zh);
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0], "密码子 0/15");
        assert_eq!(rows[3], "dN/dS -");
        let end = state.stats(state.trace.timeline_len() - 1, Lang::Zh);
        assert_eq!(end[0], "密码子 15/15");
        assert_eq!(end[1], "同义位点 8.17");
        assert_eq!(end[2], "变化 7.00");
        assert_eq!(end[3], "dN/dS 0.34");
    }

    #[test]
    fn the_band_covers_the_codon_it_is_reading() {
        let example = &EXAMPLES[0];
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let board = Board::compute(&frame, example.bases(), example.codons());
        // The band spans the stage, first base to last.
        assert!(board.base_x(0) > frame.main.min.x);
        assert!(board.base_x(example.bases() - 1) < frame.main.max.x);
        // And it is wider than the three bases it covers, so the gaps inside a
        // codon are inside the band too.
        assert!(board.band_width() > board.base_pitch * 2.0);
    }

    /// The two columns keep to their regions: nothing under the band is drawn
    /// across the rail, nothing in the rail crosses into the stage.
    #[test]
    fn the_card_and_the_ledger_keep_to_their_columns() {
        let example = &EXAMPLES[0];
        let frame = Frame::of(Vec2::new(1600.0, 900.0), PAGE);
        let board = Board::compute(&frame, example.bases(), example.codons());
        let rail = frame.rail.expect("a board has a rail");
        // The card sits inside the stage, the ledger inside the rail.
        assert!(board.card_x >= frame.main.min.x);
        assert!(board.card_x + CARD_W <= frame.main.max.x);
        assert!(board.ledger_x >= rail.min.x);
        // Both values columns and the verdict stay inside the rail's right
        // edge, where the statistics card above them ends.
        assert!(board.change_x + 40.0 < rail.max.x, "{}", board.change_x);
        assert!(board.ledger_x + 250.0 + 90.0 < rail.max.x);
        // The picture stops above the arithmetic line, and the three lines
        // sit on the frame's footer.
        let bottom = board.path_y - board.path_gap - 10.0;
        assert!(bottom > frame.foot.strip, "{bottom}");
        assert!(board.omega_y - 20.0 > frame.foot.strip);
        assert!((board.naive_line - frame.foot.strip).abs() < 1e-4);
        assert!((board.closing_line - frame.foot.closing).abs() < 1e-4);
    }
}
