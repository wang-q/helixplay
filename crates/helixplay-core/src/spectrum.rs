//! The k-mer spectrum: one histogram per genome, and the numbers read off it.
//!
//! Sequence a genome to depth `λ` and count every k-mer. The homozygous ones
//! turn up about `λ` times, the ones spanning a heterozygous site about `λ/2`,
//! and the ones inside a repeat twice or three times as often. Sequencing
//! errors pile up at count 1. So the histogram has three bells, not one, and
//! the genome's size sits in the position of the full-depth one.
//!
//! Nothing here simulates reads. The bin heights are the probability mass of a
//! negative-binomial mixture, scaled by how many k-mer positions each component
//! owns, so a parameter change moves the picture the way a real run would. The
//! error pile is the one component that is *derived* from a physical number: a
//! per-base error rate ε puts `ε·λ·k` distinct bad k-mers on every k-mer
//! position of the genome, which is why the left column grows with depth.

/// Highest count drawn; anything longer is folded into the last bin.
pub const MAX_COUNT: usize = 120;

/// Ratio between the height of the error pile at count `c+1` and at `c`.
/// Real error k-mers are nearly all singletons — the same mistake twice is
/// rare — so the pile falls away about four to five times per column.
const ERROR_DECAY: f64 = 0.22;

/// Counting parameters for one sequencing run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Params {
    /// Haploid genome length in bases.
    pub genome: u64,
    /// K-mer length.
    pub k: usize,
    /// Average depth over homozygous sequence.
    pub coverage: f64,
    /// Heterozygosity: the fraction of bases that differ between the copies.
    pub hetero: f64,
    /// Fraction of the genome that lies in repeated sequence.
    pub repeats: f64,
    /// Per-base sequencing error rate, e.g. `1e-3` for Q30.
    ///
    /// One bad base spoils the `k` windows that span it, so the run carries
    /// about `error_rate × coverage × k` bad k-mers per k-mer position — and
    /// the pile at count 1 grows with the depth, which is what a real run does.
    pub error_rate: f64,
    /// Negative-binomial size. Large is nearly Poisson, small is overdispersed.
    pub bias: f64,
}

impl Default for Params {
    fn default() -> Self {
        Self::new()
    }
}

impl Params {
    /// Thirty-fold coverage of a five-megabase genome — a small eukaryotic
    /// chromosome, since bacteria have no second copy to be heterozygous
    /// against — with a third of it in repeats.
    pub fn new() -> Self {
        Self {
            genome: 5_000_000,
            k: 21,
            coverage: 30.0,
            hetero: 0.01,
            repeats: 0.30,
            error_rate: 1e-3,
            bias: 200.0,
        }
    }

    /// The same genome sequenced deeper or shallower.
    pub fn at_coverage(mut self, coverage: f64) -> Self {
        self.coverage = coverage;
        self
    }
}

/// Which coverage the genome size is divided by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Guess {
    /// The average over every k-mer, errors included.
    Mean,
    /// The count of the tallest column.
    Tallest,
    /// The mode of the full-depth bell, after the error pile is cut off.
    Peak,
}

/// One sequencing run, counted out.
pub struct Spectrum {
    params: Params,
    bins: Vec<u64>,
    /// Index of the trough between the error pile and the genome's bells.
    valley: usize,
    /// Index of the full-depth bell.
    peak: usize,
    /// Index of the tallest column, which is usually the error pile.
    tallest: usize,
    kinds: u64,
    instances: u64,
}

/// Named runs the `E` key cycles through.
pub struct SpectrumExample {
    /// Stable identifier for `--example`.
    pub id: &'static str,
    /// Chinese name for the picker.
    pub zh: &'static str,
    /// English name for the picker.
    pub en: &'static str,
    /// Counting parameters for this run.
    pub params: Params,
}

/// Two runs of the same numbers: one with replaced sequence, one without.
pub static EXAMPLES: &[SpectrumExample] = &[
    SpectrumExample {
        id: "reads",
        zh: "有重复的基因组",
        en: "A genome with repeats",
        params: Params {
            genome: 5_000_000,
            k: 21,
            coverage: 30.0,
            hetero: 0.01,
            repeats: 0.30,
            error_rate: 1e-3,
            bias: 200.0,
        },
    },
    SpectrumExample {
        id: "single-copy",
        zh: "一份单拷贝",
        en: "One clean copy",
        params: Params {
            genome: 5_000_000,
            k: 21,
            coverage: 30.0,
            hetero: 0.0,
            repeats: 0.0,
            error_rate: 1e-3,
            bias: 200.0,
        },
    },
];

/// The haploid run the bacterial screen opens with.
///
/// An *E. coli*-sized chromosome at thirty-fold: one copy, so there is no
/// heterozygous bell to explain, and two percent of it in repeats — the small
/// shoulder real bacteria do have, kept low so it does not stand beside the
/// full-depth bell as an equal. Learning the reading here means learning it
/// with two stretches on the plot instead of four.
pub static HAPLOID: Params = Params {
    genome: 4_600_000,
    k: 21,
    coverage: 30.0,
    hetero: 0.0,
    repeats: 0.02,
    error_rate: 1e-3,
    bias: 200.0,
};

/// Looks up a named run.
pub fn example(id: &str) -> Option<&'static SpectrumExample> {
    EXAMPLES.iter().find(|entry| entry.id == id)
}

/// Looks up the parameters of a run by name, including the haploid one that is
/// not in [`EXAMPLES`] because it has a screen of its own.
pub fn named(id: &str) -> Option<Params> {
    if id == "bacterium" {
        return Some(HAPLOID);
    }
    example(id).map(|entry| entry.params)
}

impl Spectrum {
    /// Counts the run described by `params`.
    pub fn build(params: Params) -> Self {
        let positions = params.genome.saturating_sub(params.k as u64 - 1) as f64;
        let hetero = params.hetero.clamp(0.0, 0.4);
        let repeats = params.repeats.clamp(0.0, 0.5);
        let single = (1.0 - 2.0 * hetero - repeats).max(0.0);

        let mut counts = vec![0.0_f64; MAX_COUNT];
        // Each heterozygous site splits the k-mers that span it into two
        // versions, both at half depth, so the bell owns twice the positions.
        add_negative_binomial(
            &mut counts,
            single * positions,
            params.coverage,
            params.bias,
        );
        add_negative_binomial(
            &mut counts,
            2.0 * hetero * positions,
            params.coverage * 0.5,
            params.bias,
        );
        add_negative_binomial(
            &mut counts,
            repeats * positions * 0.5,
            params.coverage * 2.0,
            params.bias,
        );
        add_error_pile(&mut counts, error_kinds(&params, positions));

        let bins: Vec<u64> = counts
            .iter()
            .map(|mass| mass.round().max(0.0) as u64)
            .collect();
        let kinds: u64 = bins.iter().sum();
        let instances: u64 = bins
            .iter()
            .enumerate()
            .map(|(index, count)| count * (index as u64 + 1))
            .sum();

        let smooth = smooth(&bins);
        let valley = valley_at(&smooth);
        let peak = tallest_after(&smooth, valley + 1);
        let tallest = tallest_after(&smooth, 0);

        Self {
            params,
            bins,
            valley,
            peak,
            tallest,
            kinds,
            instances,
        }
    }

    /// The run these bins came from.
    pub fn params(&self) -> Params {
        self.params
    }

    /// `bins[i]` is how many distinct k-mers turned up `i + 1` times.
    pub fn bins(&self) -> &[u64] {
        &self.bins
    }

    /// Distinct k-mers counted.
    pub fn kinds(&self) -> u64 {
        self.kinds
    }

    /// K-mer occurrences, which is `Σ (count × kinds at that count)`.
    pub fn instances(&self) -> u64 {
        self.instances
    }

    /// Columns the plot draws.
    ///
    /// A little past the double-depth bell and no further: everything right of
    /// it is the long tail of a negative binomial, a thousand-fold below the
    /// bell, and drawing it only squeezes the part that can be read. The limit
    /// is also the axis length, so a deeper run gets a longer axis and a
    /// narrower column — the picture keeps its shape, the scale changes.
    pub fn columns(&self) -> usize {
        (2 * self.peak + 10).min(MAX_COUNT)
    }

    /// Count at the trough below the genome's bells.
    pub fn valley(&self) -> usize {
        self.valley + 1
    }

    /// Count at the full-depth bell: the coverage the genome is measured by.
    pub fn peak(&self) -> usize {
        self.peak + 1
    }

    /// Depth at the full-depth bell, with the fraction the grid throws away.
    ///
    /// `peak()` is the tallest *column*: the mode of a negative binomial sits a
    /// hair below its mean, and rounding it to a whole count throws away up to
    /// one more, which at 15-fold is 7% of the depth. The vertex of a parabola
    /// through the log heights of the three columns around the top keeps that
    /// fraction — the log of the bell is near enough quadratic there.
    ///
    /// It still reads 2–4% low, and the size therefore 2–4% high: the mode is
    /// not the mean. GenomeScope gets the last percent back by fitting the whole
    /// curve, which this screen deliberately does not do.
    pub fn peak_depth(&self) -> f64 {
        let mode = self.peak;
        let at = |index: usize| self.bins.get(index).copied().unwrap_or(0) as f64;
        let column = (mode + 1) as f64;
        if mode == 0 || mode + 1 >= self.bins.len() {
            return column;
        }
        let (left, top, right) = (
            at(mode - 1).max(1.0).ln(),
            at(mode).max(1.0).ln(),
            at(mode + 1).max(1.0).ln(),
        );
        let curve = left - 2.0 * top + right;
        if curve >= -1e-12 {
            // A flat or rising top has no vertex; the column is the answer.
            return column;
        }
        let offset = 0.5 * (left - right) / curve;
        column + offset.clamp(-1.0, 1.0)
    }

    /// Count at the tallest column: the error pile, almost always.
    pub fn tallest(&self) -> usize {
        self.tallest + 1
    }

    /// The average count over every distinct k-mer.
    pub fn mean(&self) -> f64 {
        self.instances as f64 / self.kinds.max(1) as f64
    }

    /// Genome length implied by `guess`, in bases.
    ///
    /// Only [`Guess::Peak`] cuts the error pile off first: that pile is what
    /// the other two guesses are here to get wrong.
    pub fn genome(&self, guess: Guess) -> f64 {
        match guess {
            Guess::Mean => self.instances as f64 / self.mean().max(1e-9),
            Guess::Tallest => self.instances as f64 / (self.tallest + 1) as f64,
            Guess::Peak => {
                let errors: u64 = self.bins[..self.valley]
                    .iter()
                    .enumerate()
                    .map(|(index, count)| count * (index as u64 + 1))
                    .sum();
                (self.instances - errors) as f64 / self.peak_depth()
            }
        }
    }

    /// Count at the double-depth bell, where a sequence present twice lands.
    pub fn double_depth(&self) -> usize {
        (2 * (self.peak + 1)).min(MAX_COUNT)
    }

    /// Whether anything stands at double depth.
    ///
    /// A k-mer species found at twice the coverage occurs at least twice in the
    /// genome. The test is relative: the column has to clear the long tail of
    /// the full-depth bell, which is why it is not simply `> 0`.
    pub fn has_double_depth(&self) -> bool {
        let here = self.bins[self.double_depth() - 1] as f64;
        let peak = self.bins[self.peak - 1] as f64;
        here > peak * 0.05
    }
}

/// Adds `kinds` worth of negative-binomial mass, starting at count 1.
fn add_negative_binomial(out: &mut [f64], kinds: f64, mean: f64, bias: f64) {
    if kinds <= 0.0 || mean <= 0.0 {
        return;
    }
    let size = bias.max(1.0);
    let p = size / (size + mean);
    let q = mean / (size + mean);
    // P(1) = P(0) * size * q, with P(0) = p^size. Every later term follows by
    // P(c+1) = P(c) * (c + size) / (c + 1) * q, so no gamma function is needed.
    let mut term = p.powf(size) * size * q;
    for (index, slot) in out.iter_mut().enumerate() {
        if index > 0 {
            let c = index as f64;
            term *= (c + size) / (c + 1.0) * q;
        }
        *slot += kinds * term;
    }
}

/// Scatters error k-mers over the low counts, falling away geometrically.
///
/// `singletons` is the number of distinct bad k-mers seen exactly once, which
/// is the height of the left column; the rest of the pile is the rare bad k-mer
/// that turned up twice or three times.
fn add_error_pile(out: &mut [f64], singletons: f64) {
    if singletons <= 0.0 {
        return;
    }
    let mut term = singletons;
    for slot in out.iter_mut() {
        *slot += term;
        term *= ERROR_DECAY;
    }
}

/// Distinct bad k-mers in the run: one error spoils the `k` windows over it.
fn error_kinds(params: &Params, positions: f64) -> f64 {
    params.error_rate * params.coverage * positions * params.k as f64
}

/// Three-point average, so a bin that rounds to zero between two tall ones does
/// not read as a trough.
fn smooth(bins: &[u64]) -> Vec<f64> {
    let at = |index: usize| bins.get(index).copied().unwrap_or(0) as f64;
    (0..bins.len())
        .map(|index| {
            let left = at(index.saturating_sub(1));
            let right = at(index + 1);
            (left + 2.0 * at(index) + right) * 0.25
        })
        .collect()
}

/// Index of the first trough after the error pile has fallen.
fn valley_at(smooth: &[f64]) -> usize {
    let mut falling = false;
    for index in 0..smooth.len().saturating_sub(1) {
        let here = smooth[index];
        let next = smooth[index + 1];
        if next < here {
            falling = true;
        } else if falling && next > here {
            return index;
        }
    }
    0
}

/// Index of the tallest column at or after `from`.
fn tallest_after(smooth: &[f64], from: usize) -> usize {
    let mut best = from.min(smooth.len().saturating_sub(1));
    for (index, value) in smooth.iter().enumerate().skip(from) {
        if *value > smooth[best] {
            best = index;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reads() -> Spectrum {
        Spectrum::build(Params::new())
    }

    #[test]
    fn the_bell_sits_at_the_coverage() {
        let spectrum = reads();
        let peak = spectrum.peak() as f64;
        assert!(
            (peak - 30.0).abs() <= 3.0,
            "peak at {peak} should be near the 30-fold coverage"
        );
    }

    #[test]
    fn the_error_pile_is_the_tallest_column() {
        let spectrum = reads();
        assert_eq!(spectrum.tallest(), 1);
        assert!(spectrum.bins()[0] > spectrum.bins()[spectrum.peak() - 1] * 5);
    }

    #[test]
    fn the_peak_estimate_lands_within_a_tenth() {
        let spectrum = reads();
        let size = spectrum.genome(Guess::Peak);
        let truth = spectrum.params().genome as f64;
        assert!(
            (size - truth).abs() / truth < 0.10,
            "{size} should be within a tenth of {truth}"
        );
    }

    /// The depth read off the bell sits above the tallest column (the mode is
    /// truncated to a whole count) and below the depth we put in (the mode is
    /// not the mean). Both directions, or the parabola is not doing its job.
    #[test]
    fn the_depth_is_read_between_the_column_and_the_mean() {
        let spectrum = reads();
        let depth = spectrum.peak_depth();
        assert!(depth > spectrum.peak() as f64, "{depth}");
        assert!(depth < spectrum.params().coverage, "{depth}");
    }

    /// The left column is `ε·λ·k` bad k-mers per k-mer position, so a deeper run
    /// of the same genome carries proportionally more of them.
    #[test]
    fn deeper_sequencing_raises_the_error_pile() {
        let shallow = Spectrum::build(Params::new().at_coverage(15.0));
        let deep = Spectrum::build(Params::new().at_coverage(45.0));
        let ratio = deep.bins()[0] as f64 / shallow.bins()[0] as f64;
        assert!((ratio - 3.0).abs() < 0.3, "45x vs 15x gave {ratio}");
    }

    /// No errors, no pile: the left column falls to whatever the bell's own
    /// tail leaves there, which on this scale is nothing.
    #[test]
    fn a_perfect_run_has_no_error_pile() {
        let mut params = Params::new();
        params.error_rate = 0.0;
        let clean = Spectrum::build(params);
        assert!(clean.bins()[0] < clean.bins()[clean.peak() - 1] / 100);
        assert!(clean.genome(Guess::Peak) > 0.0);
    }

    #[test]
    fn the_mean_and_the_tallest_column_both_overestimate() {
        let spectrum = reads();
        let truth = spectrum.params().genome as f64;
        assert!(spectrum.genome(Guess::Mean) > truth * 1.3);
        assert!(spectrum.genome(Guess::Tallest) > truth * 10.0);
        assert!(spectrum.genome(Guess::Mean) < spectrum.genome(Guess::Tallest));
    }

    #[test]
    fn a_clean_copy_has_nothing_at_double_depth() {
        let plain = Spectrum::build(EXAMPLES[1].params);
        let replaced = reads();
        assert!(!plain.has_double_depth());
        assert!(replaced.has_double_depth());
    }

    #[test]
    fn deeper_sequencing_moves_the_bell_but_not_the_genome() {
        let shallow = Spectrum::build(Params::new().at_coverage(15.0));
        let deep = Spectrum::build(Params::new().at_coverage(45.0));
        assert!(deep.peak() > shallow.peak() * 2);
        let a = shallow.genome(Guess::Peak);
        let b = deep.genome(Guess::Peak);
        assert!((a - b).abs() / a < 0.05, "{a} and {b} should agree");
    }

    /// The axis reaches past the double-depth bell and stops: the tail beyond it
    /// is a thousand-fold below the bell and would only squeeze the readable
    /// half of the plot.
    #[test]
    fn the_axis_runs_past_the_double_bell_and_no_further() {
        let spectrum = reads();
        assert!(spectrum.columns() > spectrum.double_depth());
        assert!(spectrum.columns() <= MAX_COUNT);
        let deep = Spectrum::build(Params::new().at_coverage(45.0));
        assert!(deep.columns() > spectrum.columns());
    }

    /// One copy halves nothing, so half depth holds only the left flank of the
    /// genome's own bell. This is what lets the bacterial screen read itself
    /// with two stretches: there is no second component to name.
    #[test]
    fn a_haploid_run_has_no_half_depth_bell() {
        let haploid = Spectrum::build(HAPLOID);
        let half = haploid.peak() / 2 - 1;
        let full = haploid.peak() - 1;
        let ratio = haploid.bins()[half] as f64 / haploid.bins()[full] as f64;
        assert!(ratio < 0.10, "half depth is {ratio} of the peak");
    }

    /// The bacterial run survives the same dial the eukaryotic one exposes: at
    /// every depth the peak still divides back to the 4.6 Mb that went in, and
    /// the mean still runs high. Tenfold is the worst case, one column there
    /// being a tenth of the depth.
    #[test]
    fn the_bacterial_run_reads_back_to_its_own_size() {
        let truth = HAPLOID.genome as f64;
        for depth in [10.0, 15.0, 30.0, 45.0] {
            let spectrum = Spectrum::build(HAPLOID.at_coverage(depth));
            let size = spectrum.genome(Guess::Peak);
            assert!(
                (size - truth).abs() / truth < 0.08,
                "{depth}x gave {size}, truth {truth}"
            );
            // The mean's overshoot shrinks with depth — the error pile it is
            // dragged by is `ε·λ·k` — but it never comes back down to the truth.
            assert!(
                spectrum.genome(Guess::Mean) > truth * 1.2,
                "{depth}x: the mean should still overshoot"
            );
        }
    }

    #[test]
    fn a_name_reaches_the_haploid_run_too() {
        assert_eq!(named("bacterium"), Some(HAPLOID));
        assert_eq!(named("reads"), Some(EXAMPLES[0].params));
        assert_eq!(named("nothing"), None);
    }
}
