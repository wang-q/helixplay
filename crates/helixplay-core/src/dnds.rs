//! dN/dS: how much of the change between two versions of a gene the protein
//! had to accept.
//!
//! Two sequences that differ at seven bases have not diverged equally at every
//! site: a third-position change in `GGU` still codes for glycine, while the
//! second position of `GCA` cannot move without turning alanine into something
//! else. Nei and Gojobori (1986) turned that into arithmetic: count the
//! synonymous sites each codon has, split every difference into the two kinds,
//! divide, and correct the result for the changes that landed on a base that
//! had already changed.
//!
//! The number this screen exists for is the ratio of the two rates. Above one
//! says a gene is being kept for what it does differently, below one says most
//! of what it could do is being thrown away. The count a first pass makes -
//! nonsynonymous codons over synonymous codons - is not that number, and on
//! both samples here it is off by a factor of five or six, in the direction
//! that makes purifying selection look positive.

use crate::codon::{Base, Codon};

/// One gene, in two versions, aligned codon by codon.
pub struct Example {
    /// Stable id used by `--example`.
    ///
    /// The name under the title and the question the screen opens with are
    /// prose, and prose is `assets/scenes/dnds/copy.*.txt`'s (`example.<id>`,
    /// `question.<id>`): this type is the alignment and nothing else.
    pub id: &'static str,
    /// The first sequence, one triplet per codon, RNA spelling.
    pub reference: &'static [&'static str],
    /// The second sequence, in the same frame.
    pub variant: &'static [&'static str],
}

impl Example {
    /// Number of codons in the alignment.
    pub fn codons(&self) -> usize {
        self.reference.len()
    }

    /// Length in bases, which is also the number of sites to account for.
    pub fn bases(&self) -> usize {
        self.codons() * 3
    }

    /// The codon at `index` in the first sequence.
    pub fn reference_codon(&self, index: usize) -> Codon {
        Codon::parse(self.reference[index]).expect("every codon is three bases")
    }

    /// The codon at `index` in the second sequence.
    pub fn variant_codon(&self, index: usize) -> Codon {
        Codon::parse(self.variant[index]).expect("every codon is three bases")
    }
}

/// What the replay is doing at one tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Nothing is counted: the two sequences and the question.
    Ask,
    /// One codon sorted into synonymous and nonsynonymous.
    Walk,
    /// Changes over sites: two proportions.
    Divide,
    /// Proportions turned into distances, because a site can change twice.
    Correct,
    /// The ratio, and what the naive count would have said.
    Report,
}

/// Changes in one codon, averaged over the orders they could have happened in.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Split {
    /// Substitutions that leave the amino acid alone.
    pub synonymous: f64,
    /// Substitutions that change it.
    pub nonsynonymous: f64,
}

impl Split {
    /// Changes of both kinds.
    pub fn total(&self) -> f64 {
        self.synonymous + self.nonsynonymous
    }
}

/// The two sequences' accounts, added up over the codons walked so far.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tally {
    /// Synonymous sites: `S`.
    pub syn_sites: f64,
    /// Nonsynonymous sites: `N`.
    pub non_sites: f64,
    /// Synonymous differences: `Sd`.
    pub syn_changes: f64,
    /// Nonsynonymous differences: `Nd`.
    pub non_changes: f64,
}

impl Tally {
    /// Both kinds of site, which is the length of the alignment in bases.
    pub fn sites(&self) -> f64 {
        self.syn_sites + self.non_sites
    }

    /// Both kinds of change.
    pub fn changes(&self) -> f64 {
        self.syn_changes + self.non_changes
    }
}

/// One order the changes between two codons could have happened in.
#[derive(Clone, Debug, PartialEq)]
pub struct Path {
    /// The codons passed through, from the first to the second.
    pub codons: Vec<Codon>,
    /// Changes of each kind along the way.
    pub split: Split,
    /// False when the order passes through a stop codon; such an order never
    /// happened and is left out of the average.
    pub valid: bool,
}

/// One codon of the alignment and what it contributed.
#[derive(Clone, Debug, PartialEq)]
pub struct CodonPair {
    /// The first sequence's codon.
    pub reference: Codon,
    /// The second sequence's codon.
    pub variant: Codon,
    /// Synonymous sites, averaged over the two codons: the site count changes
    /// when the codon does, so neither codon alone is the denominator.
    pub sites: f64,
    /// Changes, split into the two kinds.
    pub split: Split,
    /// Every order the changes could have happened in, one per tick of the
    /// card: with two differences there are two.
    pub paths: Vec<Path>,
}

/// What one tick holds.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    /// Codons walked so far.
    pub walked: usize,
    /// The codon looked at on this tick, unless this tick only adds up.
    pub codon: Option<CodonPair>,
    /// The account after this tick.
    pub tally: Tally,
}

/// A rate per site: `p` before the correction, `d` after it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rates {
    /// Synonymous rate.
    pub synonymous: f64,
    /// Nonsynonymous rate.
    pub nonsynonymous: f64,
}

impl Rates {
    /// `dN / dS`, or `None` when the synonymous rate is zero: a gene with no
    /// synonymous change says nothing about selection, and dividing by zero
    /// would print an infinity instead of admitting that.
    pub fn ratio(&self) -> Option<f64> {
        if self.synonymous == 0.0 {
            None
        } else {
            Some(self.nonsynonymous / self.synonymous)
        }
    }
}

/// The count a first pass makes: one codon, one change, no sites.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Naive {
    /// Codons whose amino acid is unchanged.
    pub synonymous: usize,
    /// Codons whose amino acid changed.
    pub nonsynonymous: usize,
}

impl Naive {
    /// Nonsynonymous changes over synonymous ones, the ratio this screen is
    /// here to disagree with.
    pub fn ratio(&self) -> Option<f64> {
        if self.synonymous == 0 {
            None
        } else {
            Some(self.nonsynonymous as f64 / self.synonymous as f64)
        }
    }
}

/// Every state of one comparison, from the empty account to the ratio.
pub struct Trace {
    /// The pair being replayed.
    pub example: &'static Example,
    /// One step per tick: the question, one per codon, then three that read
    /// the finished account.
    pub steps: Vec<Step>,
    /// Codons with a synonymous change, and codons with any other.
    pub naive: Naive,
}

impl Trace {
    /// Number of replayable states: a question tick, one codon per tick, then
    /// the divide, the correction and the report.
    pub fn timeline_len(&self) -> usize {
        self.example.codons() + 4
    }

    /// State at `tick`, clamped to the last one.
    pub fn step(&self, tick: usize) -> &Step {
        let last = self.steps.len() - 1;
        &self.steps[tick.min(last)]
    }

    /// What the replay is doing at `tick`.
    pub fn stage(&self, tick: usize) -> Stage {
        let codons = self.example.codons();
        match tick {
            0 => Stage::Ask,
            tick if tick <= codons => Stage::Walk,
            tick if tick == codons + 1 => Stage::Divide,
            tick if tick == codons + 2 => Stage::Correct,
            _ => Stage::Report,
        }
    }

    /// The account once everything is counted.
    pub fn tally(&self) -> Tally {
        self.step(self.timeline_len() - 1).tally
    }

    /// Changes over sites: the two proportions the correction starts from.
    pub fn proportion(&self) -> Rates {
        let tally = self.tally();
        Rates {
            synonymous: tally.syn_changes / tally.syn_sites,
            nonsynonymous: tally.non_changes / tally.non_sites,
        }
    }

    /// The same two rates after Jukes-Cantor, or `None` when a proportion is
    /// past three quarters and the correction has no answer.
    pub fn corrected(&self) -> Option<Rates> {
        let proportion = self.proportion();
        Some(Rates {
            synonymous: jukes_cantor(proportion.synonymous)?,
            nonsynonymous: jukes_cantor(proportion.nonsynonymous)?,
        })
    }

    /// `dN / dS`, the number the screen is for.
    pub fn omega(&self) -> Option<f64> {
        self.corrected()?.ratio()
    }

    /// The proportion ratio, before the correction moves both numbers.
    pub fn proportion_ratio(&self) -> Option<f64> {
        self.proportion().ratio()
    }

    /// What the ratio means, as a verdict.
    pub fn verdict(&self) -> Verdict {
        match self.omega() {
            None => Verdict::Silent,
            Some(omega) if omega < 0.5 => Verdict::Purifying,
            Some(omega) if omega <= 1.0 => Verdict::Neutral,
            Some(_) => Verdict::Positive,
        }
    }
}

/// What a ratio of the two rates says about the gene.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Most changes to the protein are being thrown away.
    Purifying,
    /// Changes are kept and lost at the same rate.
    Neutral,
    /// A changed protein is being kept, faster than chance allows.
    Positive,
    /// No synonymous change: the ratio is not defined.
    Silent,
}

impl Verdict {
    /// The case name the copy file keys a sentence by: `verdict.purifying`.
    ///
    /// The word is a key, not prose — `assets/scenes/dnds/copy.*.txt` holds the
    /// sentences — so the join lives here, beside the type, and no scene builds
    /// it with `format!`.
    pub fn key(&self) -> &'static str {
        match self {
            Verdict::Purifying => "purifying",
            Verdict::Neutral => "neutral",
            Verdict::Positive => "positive",
            Verdict::Silent => "silent",
        }
    }
}

/// Runs one pair, tick by tick.
pub fn trace(example: &'static Example) -> Trace {
    let reference = parse(example.reference);
    let variant = parse(example.variant);
    let mut tally = Tally::default();
    let mut steps = vec![Step {
        walked: 0,
        codon: None,
        tally,
    }];
    let mut naive = Naive {
        synonymous: 0,
        nonsynonymous: 0,
    };
    for (index, (from, into)) in reference.iter().zip(variant.iter()).enumerate() {
        let sites = (synonymous_sites(*from) + synonymous_sites(*into)) / 2.0;
        let split = split(*from, *into);
        tally.syn_sites += sites;
        tally.non_sites += 3.0 - sites;
        tally.syn_changes += split.synonymous;
        tally.non_changes += split.nonsynonymous;
        if split.total() > 0.0 {
            if from.amino() == into.amino() {
                naive.synonymous += 1;
            } else {
                naive.nonsynonymous += 1;
            }
        }
        steps.push(Step {
            walked: index + 1,
            codon: Some(CodonPair {
                reference: *from,
                variant: *into,
                sites,
                split,
                paths: paths(*from, *into),
            }),
            tally,
        });
    }
    // The divide, the correction and the report all read the finished account;
    // each is its own tick because each changes what the numbers mean.
    for _ in 0..3 {
        steps.push(Step {
            walked: reference.len(),
            codon: None,
            tally,
        });
    }
    Trace {
        example,
        steps,
        naive,
    }
}

/// Parses a codon list, panicking on a typo rather than silently skipping it.
fn parse(codons: &'static [&'static str]) -> Vec<Codon> {
    codons
        .iter()
        .map(|text| Codon::parse(text).expect("every codon is three bases"))
        .collect()
}

/// The same codon with one base swapped out.
fn replace(codon: Codon, slot: usize, base: Base) -> Codon {
    let mut bases = [codon.first, codon.second, codon.third];
    bases[slot] = base;
    Codon::new(bases[0], bases[1], bases[2])
}

/// How many of a codon's three sites are synonymous.
///
/// Each site is worth a third of a substitution for every one of the three
/// changes that leaves the amino acid alone, so `GGU` counts one whole site,
/// `GAA` a third, and `AUG` none at all. Averaged over the 64 codons this comes
/// to well under one, which is why a gene has far fewer synonymous sites than
/// it has third positions.
pub fn synonymous_sites(codon: Codon) -> f64 {
    let mut synonymous = 0;
    for slot in 0..3 {
        for base in Base::ALL {
            let other = replace(codon, slot, base);
            if other != codon && other.amino() == codon.amino() {
                synonymous += 1;
            }
        }
    }
    synonymous as f64 / 3.0
}

/// Splits the changes between two codons into the two kinds.
///
/// With one difference there is nothing to average. With two or three there are
/// two or six orders they could have happened in, and a codon can carry one
/// change of each kind, so every order is walked and the counts averaged. An
/// order that passes through a stop codon never happened and is dropped, which
/// is the one place where the answer depends on the genetic code rather than on
/// the letters.
pub fn split(from: Codon, into: Codon) -> Split {
    let paths = paths(from, into);
    let valid: Vec<&Path> = paths.iter().filter(|path| path.valid).collect();
    if valid.is_empty() {
        // Nothing to average, or every order walks into a stop: count the
        // differences as what they are, substitutions of the protein.
        let mismatches = (0..3)
            .filter(|slot| base_at(from, *slot) != base_at(into, *slot))
            .count();
        return Split {
            synonymous: 0.0,
            nonsynonymous: mismatches as f64,
        };
    }
    let mut counted = Split::default();
    for path in &valid {
        counted.synonymous += path.split.synonymous;
        counted.nonsynonymous += path.split.nonsynonymous;
    }
    Split {
        synonymous: counted.synonymous / valid.len() as f64,
        nonsynonymous: counted.nonsynonymous / valid.len() as f64,
    }
}

/// Every order the changes between two codons could have happened in.
///
/// Two differences give two orders, three give six. Each order is walked one
/// substitution at a time; an order that passes through a stop codon is marked
/// invalid rather than dropped, so the screen can say why it was left out.
/// Identical codons give no paths at all: there is nothing to order.
pub fn paths(from: Codon, into: Codon) -> Vec<Path> {
    let slots: Vec<usize> = (0..3)
        .filter(|slot| base_at(from, *slot) != base_at(into, *slot))
        .collect();
    if slots.is_empty() {
        return Vec::new();
    }
    let mut orders = Vec::new();
    orderings(&mut slots.clone(), &mut Vec::new(), &mut orders);
    orders
        .iter()
        .map(|order| {
            let mut current = from;
            let mut split = Split::default();
            let mut codons = vec![from];
            let mut stopped = false;
            for slot in order {
                let next = replace(current, *slot, base_at(into, *slot));
                if next.amino().is_stop() {
                    stopped = true;
                    break;
                }
                if next.amino() == current.amino() {
                    split.synonymous += 1.0;
                } else {
                    split.nonsynonymous += 1.0;
                }
                current = next;
                codons.push(current);
            }
            Path {
                codons,
                split,
                valid: !stopped,
            }
        })
        .collect()
}

/// The base in one slot of a codon.
fn base_at(codon: Codon, slot: usize) -> Base {
    match slot {
        0 => codon.first,
        1 => codon.second,
        _ => codon.third,
    }
}

/// Every ordering of `slots`, appended to `out`.
fn orderings(
    slots: &mut Vec<usize>,
    prefix: &mut Vec<usize>,
    out: &mut Vec<Vec<usize>>,
) {
    if slots.is_empty() {
        out.push(prefix.clone());
        return;
    }
    for index in 0..slots.len() {
        let slot = slots.remove(index);
        prefix.push(slot);
        orderings(slots, prefix, out);
        prefix.pop();
        slots.insert(index, slot);
    }
}

/// A number at the width the card prints it: two places, no trailing zeros.
pub fn short(value: f64) -> String {
    let text = format!("{value:.2}");
    let trimmed = text.trim_end_matches('0').trim_end_matches('.');
    if trimmed.is_empty() {
        "0".to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// Jukes-Cantor: the distance that would produce this proportion of differences
/// if a site could change more than once.
///
/// A base that changed and changed back, or changed twice, leaves one
/// difference in the alignment, so the observed proportion is always an
/// underestimate. The correction is small at five percent and runs away as the
/// proportion approaches three quarters, which is where the formula itself
/// stops having an answer.
pub fn jukes_cantor(proportion: f64) -> Option<f64> {
    let inside = 1.0 - 4.0 * proportion / 3.0;
    if inside <= 0.0 {
        None
    } else {
        Some(-0.75 * inside.ln())
    }
}

/// Two species, seven bases apart, and the protein barely touched.
///
/// The changes are chosen to make the two lessons visible: two of them are
/// third-position changes that keep the amino acid, one codon carries two
/// changes at once and so splits between the two kinds, and the rest land where
/// they have to change the protein.
pub const PURIFYING: Example = Example {
    id: "dnds-purifying",
    reference: &[
        "AUG", "GUU", "GCU", "GCU", "GAA", "UUU", "GAC", "AAA", "GGU", "CAA", "UUA",
        "UGG", "GCA", "AAA", "CCU",
    ],
    variant: &[
        "AUG", "GUC", "ACU", "GCU", "GAG", "UUU", "GAC", "AGA", "GGU", "CAA", "UUA",
        "UGG", "GAA", "AAA", "CAA",
    ],
};

/// The same gene against a closer relative of the changes: four codons move,
/// three of them in the protein, and the ratio still is not what it looks like.
pub const NEUTRAL: Example = Example {
    id: "dnds-neutral",
    reference: &[
        "AUG", "GUU", "GCU", "GCU", "GAA", "UUU", "GAC", "AAA", "GGU", "CAA", "UUA",
        "UGG", "GCA", "AAA", "CCU",
    ],
    variant: &[
        "AUG", "GUC", "ACU", "GCU", "GAA", "UUU", "GAC", "AGA", "GGU", "CAA", "UUA",
        "UGG", "GAA", "AAA", "CUU",
    ],
};

/// Both pairs, in the order `E` cycles through them.
pub static EXAMPLES: &[&Example] = &[&PURIFYING, &NEUTRAL];

#[cfg(test)]
mod tests {
    use super::*;

    fn codon(text: &str) -> Codon {
        Codon::parse(text).expect("three bases")
    }

    fn close(left: f64, right: f64) -> bool {
        (left - right).abs() < 1e-9
    }

    #[test]
    fn a_codon_has_as_many_synonymous_sites_as_its_degeneracy_allows() {
        // Four-fold: the third position is free, nothing else is.
        assert!(close(synonymous_sites(codon("GGU")), 1.0));
        assert!(close(synonymous_sites(codon("GCU")), 1.0));
        // Two-fold: a third of a site at the third position.
        assert!(close(synonymous_sites(codon("GAA")), 1.0 / 3.0));
        assert!(close(synonymous_sites(codon("AAA")), 1.0 / 3.0));
        // `UUA` is one of the two Leu codons whose first position can also
        // move without changing anything.
        assert!(close(synonymous_sites(codon("UUA")), 2.0 / 3.0));
        // Methionine and tryptophan have one codon each.
        assert!(close(synonymous_sites(codon("AUG")), 0.0));
        assert!(close(synonymous_sites(codon("UGG")), 0.0));
    }

    #[test]
    fn a_single_change_is_one_or_the_other() {
        assert_eq!(
            split(codon("GUU"), codon("GUC")),
            Split {
                synonymous: 1.0,
                nonsynonymous: 0.0
            }
        );
        assert_eq!(
            split(codon("GCU"), codon("ACU")),
            Split {
                synonymous: 0.0,
                nonsynonymous: 1.0
            }
        );
        assert_eq!(split(codon("GCU"), codon("GCU")), Split::default());
    }

    #[test]
    fn two_changes_are_averaged_over_the_orders_they_could_happen_in() {
        // `CCU` to `CAA`: through `CAU` both changes are in the protein,
        // through `CCA` the first one is silent. Half a synonymous change.
        let two = split(codon("CCU"), codon("CAA"));
        assert!(close(two.synonymous, 0.5));
        assert!(close(two.nonsynonymous, 1.5));
        assert!(close(two.total(), 2.0));
    }

    #[test]
    fn each_order_is_a_path_the_card_can_draw() {
        // One difference: a single path of two codons.
        let one = paths(codon("GUU"), codon("GUC"));
        assert_eq!(one.len(), 1);
        assert_eq!(one[0].codons.len(), 2);
        assert!(one[0].valid);
        // Two differences: two orders, so two ways through, each with three.
        let two = paths(codon("CCU"), codon("CAA"));
        assert_eq!(two.len(), 2);
        assert!(two.iter().all(|path| path.codons.len() == 3));
        assert!(two.iter().all(|path| path.valid));
        assert_eq!(two[0].codons.first(), Some(&codon("CCU")));
        assert_eq!(two[0].codons.last(), Some(&codon("CAA")));
        // No difference: nothing to order.
        assert!(paths(codon("GCU"), codon("GCU")).is_empty());
        // The stop path is kept but marked, so the screen can name it.
        let stop = paths(codon("AAA"), codon("UAU"));
        assert_eq!(stop.len(), 2);
        assert_eq!(stop.iter().filter(|path| !path.valid).count(), 1);
    }

    #[test]
    fn short_prints_a_number_without_padding() {
        assert_eq!(short(1.0), "1");
        assert_eq!(short(0.5), "0.5");
        assert_eq!(short(0.333_333), "0.33");
        assert_eq!(short(0.0), "0");
    }

    #[test]
    fn an_order_through_a_stop_codon_never_happened() {
        // `AAA` to `UAU`: the short way goes through the stop `UAA` and is
        // dropped, leaving only `AAA -> AAU -> UAU`.
        let stop = split(codon("AAA"), codon("UAU"));
        assert!(close(stop.synonymous, 0.0));
        assert!(close(stop.nonsynonymous, 2.0));
    }

    #[test]
    fn sites_always_add_up_to_the_length_of_the_alignment() {
        for example in EXAMPLES {
            let run = trace(example);
            let tally = run.tally();
            assert!(close(tally.sites(), example.bases() as f64));
            // And no codon ever changes the account by more than three sites.
            for step in &run.steps {
                assert!(step.tally.sites() <= example.bases() as f64 + 1e-9);
            }
        }
    }

    #[test]
    fn the_timeline_is_a_question_every_codon_and_three_sums() {
        for example in EXAMPLES {
            let run = trace(example);
            assert_eq!(run.timeline_len(), example.codons() + 4);
            assert_eq!(run.stage(0), Stage::Ask);
            assert_eq!(run.stage(1), Stage::Walk);
            assert_eq!(run.stage(example.codons()), Stage::Walk);
            assert_eq!(run.stage(example.codons() + 1), Stage::Divide);
            assert_eq!(run.stage(example.codons() + 2), Stage::Correct);
            assert_eq!(run.stage(example.codons() + 3), Stage::Report);
        }
    }

    #[test]
    fn the_account_only_grows() {
        for example in EXAMPLES {
            let run = trace(example);
            for pair in run.steps.windows(2) {
                assert!(pair[1].tally.sites() >= pair[0].tally.sites() - 1e-9);
                assert!(pair[1].tally.changes() >= pair[0].tally.changes() - 1e-9);
            }
        }
    }

    #[test]
    fn the_purifying_pair_keeps_a_third_of_the_changes() {
        let run = trace(&PURIFYING);
        let tally = run.tally();
        assert!(close(tally.syn_sites, 8.166_666_666_666_667));
        assert!(close(tally.non_sites, 36.833_333_333_333_33));
        assert!(close(tally.syn_changes, 2.5));
        assert!(close(tally.non_changes, 4.5));
        let proportion = run.proportion();
        assert!(close(proportion.synonymous, 0.306_122_448_979_591_8));
        assert!(close(proportion.nonsynonymous, 0.122_171_945_701_357_47));
        let omega = run.omega().expect("both rates are defined");
        assert!((omega - 0.339).abs() < 0.001, "{omega}");
        assert_eq!(run.verdict(), Verdict::Purifying);
    }

    #[test]
    fn the_naive_count_is_off_by_the_ratio_of_the_sites() {
        let run = trace(&PURIFYING);
        assert_eq!(run.naive.synonymous, 2);
        assert_eq!(run.naive.nonsynonymous, 4);
        let naive = run.naive.ratio().expect("two synonymous codons");
        assert!(close(naive, 2.0));
        // The count calls it positive selection by a factor of six.
        assert!(naive / run.omega().expect("a ratio") > 5.0);
    }

    #[test]
    fn the_second_pair_is_nearly_neutral_although_the_count_says_otherwise() {
        let run = trace(&NEUTRAL);
        assert_eq!(run.naive.synonymous, 1);
        assert_eq!(run.naive.nonsynonymous, 4);
        let omega = run.omega().expect("both rates are defined");
        assert!((omega - 0.93).abs() < 0.01, "{omega}");
        assert_eq!(run.verdict(), Verdict::Neutral);
        assert!(run.naive.ratio().expect("a ratio") > 3.5);
    }

    #[test]
    fn the_correction_moves_both_rates_the_same_way_but_not_equally() {
        let run = trace(&PURIFYING);
        let proportion = run.proportion();
        let corrected = run.corrected().expect("both rates are defined");
        // A site can change twice and leave one difference, so both corrected
        // rates sit above the proportion they started from.
        assert!(corrected.synonymous > proportion.synonymous);
        assert!(corrected.nonsynonymous > proportion.nonsynonymous);
        // The larger proportion is lifted the more, so the ratio falls.
        assert!(
            corrected.synonymous / proportion.synonymous
                > corrected.nonsynonymous / proportion.nonsynonymous
        );
        assert!(
            run.omega().expect("a ratio") < run.proportion_ratio().expect("a ratio")
        );
    }

    #[test]
    fn jukes_cantor_has_no_answer_past_three_quarters() {
        assert!(close(jukes_cantor(0.0).expect("zero"), 0.0));
        assert!(jukes_cantor(0.75).is_none());
        assert!(jukes_cantor(0.9).is_none());
        let small = jukes_cantor(0.05).expect("small");
        assert!(small > 0.05);
    }

    #[test]
    fn a_gene_with_no_synonymous_change_has_no_ratio() {
        let rates = Rates {
            synonymous: 0.0,
            nonsynonymous: 0.1,
        };
        assert_eq!(rates.ratio(), None);
        let silent = Naive {
            synonymous: 0,
            nonsynonymous: 3,
        };
        assert_eq!(silent.ratio(), None);
    }

    #[test]
    fn both_samples_walk_fifteen_codons() {
        for example in EXAMPLES {
            assert_eq!(example.codons(), 15);
            assert_eq!(example.bases(), 45);
            assert_eq!(example.reference.len(), example.variant.len());
        }
    }
}
