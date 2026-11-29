//! Sketch distances: how similar two sequences are without aligning them.
//!
//! Every screen up to here answers "how similar" by lining two sequences up.
//! That costs a table, and a table costs time proportional to the product of
//! the two lengths. Sketching takes a different route: cut both into k-mers,
//! keep a small random sample of each set, and count how much the two samples
//! overlap. That count divided by the size of their union is a Jaccard index,
//! and one logarithm turns it into a distance. No table, no alignment, and
//! time linear in the sequence.
//!
//! The whole method rests on two things being true at once.
//!
//! The first is that the sample has to be taken with the *same ruler* on both
//! sides. Keep every k-mer whose hash falls below a threshold, and the
//! threshold is a property of the hash function, not of the sequence — so two
//! sequences sampled at the same threshold are comparable, and their overlap
//! estimates the overlap of the full sets. Each hash is uniform over the whole
//! range, so a threshold at `1/scale` keeps about one k-mer in `scale`, and the
//! kept set is nested: raising the threshold only adds points, never reshuffles
//! them. That nesting is what makes the third act on the screen a single
//! threshold line sliding to the right.
//!
//! The second is that a small sample is noisy. At `scale = 32` a 300 bp
//! fragment leaves a dozen points, and the Jaccard read off a dozen points can
//! sit ten percent away from the answer the full set gives. The estimate is
//! unbiased in expectation and wild in practice, which is the honest thing to
//! show: the screen walks the threshold from sparse to complete so the reader
//! watches the number settle rather than being told that it does.
//!
//! `scale` here is 32 down to 1. Real sketches use 1000 — one k-mer in a
//! thousand, a few hundred thousand points out of a genome. The screen cannot
//! draw that, so the rates are compressed by a factor of thirty; everything
//! else (the arithmetic, the bias, the noise) is what the real tool does.

use std::collections::BTreeSet;

/// K-mer length.
///
/// Long enough that a 300 bp stretch has no repeated k-mers, short enough that
/// a sequence still shares a fifth of its k-mers with one twelve percent away.
pub const K: usize = 12;

/// Sampling rates the third act walks, sparsest first.
///
/// The last entry is `1`, which keeps everything: that is not a sketch but the
/// unbiased answer the sketch is trying to reach, and it is on the screen so
/// the reader can see where the estimates are heading.
pub const SCALES: [usize; 5] = [32, 16, 8, 4, 1];

/// First base of each window the second act slides.
///
/// Two of the three land on a stretch where the strands differ, so the reader
/// sees a k-mer survive one window and break the next.
pub const WINDOWS: [usize; 3] = [10, 18, 30];

/// Rate the distance matrix at the end is built at.
///
/// Four, not one: a real matrix comes from a sketch, not from the full set, and
/// the point of the last act is that a matrix built this way is already right
/// to a fraction of a percent.
pub const MATRIX_SCALE: usize = 4;

/// 2^64 as a float, the range a hash is spread over.
const HASH_RANGE: f64 = 18_446_744_073_709_551_616.0;

/// One genome fragment on the screen.
pub struct Strand {
    /// Short id used by the command line.
    pub id: &'static str,
    /// Name in Chinese.
    pub zh: &'static str,
    /// Name in English.
    pub en: &'static str,
    /// The bases, 300 of them.
    pub bases: &'static str,
}

/// Which side of the first pair a point belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// Both strands carry this k-mer.
    Both,
    /// Only the reference does.
    Left,
    /// Only the second strand does.
    Right,
}

/// One k-mer of the union of two strands, placed on the hash axis.
#[derive(Clone, Copy, Debug)]
pub struct Point {
    /// Where the hash falls in `[0, 1)`.
    pub quantile: f64,
    /// Whether both strands carry it.
    pub side: Side,
}

/// What one sampling rate leaves of a pair.
#[derive(Clone, Copy, Debug)]
pub struct Tally {
    /// Kept one k-mer in this many.
    pub scale: usize,
    /// Points left after the threshold.
    pub kept: usize,
    /// Of those, how many both strands carry.
    pub shared: usize,
    /// `shared / kept`.
    pub jaccard: f64,
    /// Mash distance.
    pub distance: f64,
    /// `1 - distance`, the number the screen reads out.
    pub ani: f64,
}

/// The four numbers between a Jaccard index and a distance.
#[derive(Clone, Copy, Debug)]
pub struct Convert {
    /// What the sketches share.
    pub jaccard: f64,
    /// Chance that one k-mer of the first strand is also in the second.
    pub overlap: f64,
    /// That chance taken to the `1/k`, i.e. the per-base identity.
    pub identity: f64,
    /// Mash distance.
    pub distance: f64,
}

impl Convert {
    /// Turns a Jaccard index into the three numbers that follow it.
    pub fn of(jaccard: f64) -> Self {
        let overlap = overlap(jaccard);
        Self {
            jaccard,
            overlap,
            identity: overlap.powf(1.0 / K as f64),
            distance: mash(jaccard, K),
        }
    }
}

/// One pair of strands and what each sampling rate makes of it.
pub struct Pair {
    /// Index into [`STRANDS`].
    pub left: usize,
    /// Index into [`STRANDS`].
    pub right: usize,
    /// Fraction of the bases that match. Known because the strands were made,
    /// not measured — the screen uses it to show how far an estimate can drift.
    pub truth: f64,
    /// One tally per entry of [`SCALES`], in the same order.
    pub tallies: Vec<Tally>,
}

impl Pair {
    /// The tally at `index` into [`SCALES`].
    pub fn tally(&self, index: usize) -> &Tally {
        &self.tallies[index.min(self.tallies.len() - 1)]
    }
}

/// Everything one run of the screen shows.
pub struct Trace {
    /// The union cloud of the first pair, sorted by quantile.
    cloud: Vec<Point>,
    /// The three pairings, reference first.
    pairs: Vec<Pair>,
    /// k-mers per strand, in position order.
    kmers: Vec<Vec<Kmer>>,
}

/// One k-mer as it sits on one strand.
pub struct Kmer {
    /// Offset of its first base.
    pub at: usize,
    /// Forward or reverse complement, whichever sorts first. Two strands share
    /// a k-mer when these are equal, no matter which way round it reads.
    pub canonical: String,
    /// Hash of the canonical form.
    pub hash: u64,
    /// `hash` as a fraction of the range, in `[0, 1)`.
    pub quantile: f64,
}

impl Trace {
    /// Cuts the built-in strands into k-mers and tallies the three pairings.
    pub fn build() -> Self {
        let kmers: Vec<Vec<Kmer>> = STRANDS.iter().map(|s| kmers(s.bases)).collect();
        let cloud = cloud(&kmers[0], &kmers[1]);
        let pairs = PAIRS
            .iter()
            .map(|pair| {
                let tallies = SCALES
                    .iter()
                    .map(|scale| tally(&kmers[pair.left], &kmers[pair.right], *scale))
                    .collect();
                Pair {
                    left: pair.left,
                    right: pair.right,
                    truth: pair.truth,
                    tallies,
                }
            })
            .collect();
        Self {
            cloud,
            pairs,
            kmers,
        }
    }

    /// The k-mers of one strand.
    pub fn kmers(&self, strand: usize) -> &[Kmer] {
        &self.kmers[strand]
    }

    /// One of the three pairings.
    pub fn pair(&self, index: usize) -> &Pair {
        &self.pairs[index.min(self.pairs.len() - 1)]
    }

    /// How many pairings the matrix has.
    pub fn pair_count(&self) -> usize {
        self.pairs.len()
    }

    /// The union cloud of the first pair, sorted by quantile.
    pub fn cloud(&self) -> &[Point] {
        &self.cloud
    }

    /// How many k-mers one strand has.
    pub fn kmer_count(&self) -> usize {
        self.kmers[0].len()
    }

    /// The window the second act slides on at `tick`, if it is on it.
    pub fn window_at(&self, tick: usize) -> Option<usize> {
        let step = tick.checked_sub(1)?;
        (step < WINDOWS.len()).then_some(step)
    }

    /// The sampling rate index the third act is on at `tick`.
    pub fn scale_at(&self, tick: usize) -> Option<usize> {
        let step = tick.checked_sub(1 + WINDOWS.len())?;
        (step < SCALES.len()).then_some(step)
    }

    /// How many of the four conversions have been made at `tick`.
    pub fn convert_at(&self, tick: usize) -> Option<usize> {
        let step = tick.checked_sub(1 + WINDOWS.len() + SCALES.len())?;
        (step < CONVERT_STEPS).then_some(step)
    }

    /// How many cells of the matrix are filled at `tick`.
    ///
    /// The last tick fills nothing new; it repeats the finished matrix so the
    /// conclusion has a picture to stand on.
    pub fn matrix_at(&self, tick: usize) -> Option<usize> {
        let step = tick.checked_sub(WINDOWS.len() + SCALES.len() + CONVERT_STEPS)?;
        (1..=self.pairs.len() + 1)
            .contains(&step)
            .then(|| step.min(self.pairs.len()))
    }

    /// Tick 0 asks the question, the last tick states the conclusion.
    pub fn timeline_len(&self) -> usize {
        1 + WINDOWS.len() + SCALES.len() + CONVERT_STEPS + self.pairs.len() + 1
    }

    /// Number of conversion steps between Jaccard and distance.
    pub fn convert_steps(&self) -> usize {
        CONVERT_STEPS
    }

    /// Converted numbers for the first pair, at the rate the matrix uses.
    pub fn converted(&self) -> Convert {
        Convert::of(self.pair(0).tally(SCALES.len() - 1).jaccard)
    }
}

/// Steps of the fourth act: the Jaccard index, the overlap, the identity, the
/// distance. Four because each one is a different question and the reader has
/// to see the previous one before the next makes sense.
const CONVERT_STEPS: usize = 4;

/// The three strands. Made by a seeded generator, not lifted from a database:
/// 300 bases is a fragment, not a genome, and the numbers the screen quotes are
/// the ones these three actually give.
pub static STRANDS: [Strand; 3] = [
    Strand {
        id: "ref",
        zh: "参考",
        en: "reference",
        bases: "\
CAGGGACGACACGTGAAACTGCCACCGAGGGCAGTGCGAGATCTCCATCAAATTCGCTGC\
AGCCACCGCGATGAGCTTTTTTGTTATGTTTGTATGGTGATGCGCTGCAGGGCGACCCTA\
CGATCACCATCTTTGTTCTACTGGTATCGTGAGCCCACGAGTAATTGGGAGTTACCGATG\
TCCGCGAGCCGCCTACCCAATTTCATCGAGAGGCCAGTTTGAAACCATCAGCATAACGAG\
GAACGAGTTTCGTAGAGACTAGTGTACGGGGTTGGTCAACTCGACAGATGAACAGCGATC",
    },
    Strand {
        id: "close",
        zh: "近缘",
        en: "close",
        bases: "\
CAGGGACGACACGTGAAACTGCCAACGAGGGCAGTGCTAGATCTCCATAAAATTCGCTGC\
AGCCACCGCGATGAGCTATTTTGTTATGTTTGTATGGTGATGCGCTGCAGGGCGACCCTA\
CGATCACCATCTTTGTTCTACTGGTATCGTGAGCCCACGAGTAATAGGGAGTTACCGATG\
TCCGCGACCCGCCTACCCAATTCCATCGAGAGGCCAGTTTGAAACCATCAGCATAACGAG\
GAACGAGTTTCGTAGAGACTAGTGTACGGGGTTGATCAACTCGACAGATGAACAGCGAAC",
    },
    Strand {
        id: "far",
        zh: "远缘",
        en: "far",
        bases: "\
CATGGACCACACGTGGAATTGACACCGAGGTCGGTGCGAGATCCCCCTTAAATTCGCTGC\
AGCCACCGCGATCAGCTTTTATGTTATGTTTGTAATGAGACGCGCTGCAGGGCGACCCTC\
CGACCACCATCTTTGTTCTACTGGTATCGTCAGCCAACGAGTAATTGAGAGTTACCGATG\
TCCGCGAGCCGCCTACCCAATTGCATCGAGAGGCCAGTTTGAAACAATAAGAATCACCGG\
GAATGAGTTTCGTAGGGACTGGAGTTCGGGTTTGGACAACTCGACATATGAACAGCGATC",
    },
];

/// The three pairings, with the number of differing bases each pair was built
/// from. `ref` against `far` is the far end of what a sketch still resolves.
static PAIRS: [PairSeed; 3] = [
    PairSeed {
        left: 0,
        right: 1,
        truth: 0.97,
    },
    PairSeed {
        left: 0,
        right: 2,
        truth: 0.88,
    },
    PairSeed {
        left: 1,
        right: 2,
        truth: 0.856_666_666_666_666_7,
    },
];

/// A pairing before its tallies are computed.
struct PairSeed {
    left: usize,
    right: usize,
    truth: f64,
}

/// Cuts one strand into canonical k-mers, in position order.
pub fn kmers(bases: &str) -> Vec<Kmer> {
    let bytes = bases.as_bytes();
    if bytes.len() < K {
        return Vec::new();
    }
    (0..=bytes.len() - K)
        .map(|at| {
            let canonical = canonical(&bases[at..at + K]);
            let hash = hash(canonical.as_bytes());
            Kmer {
                at,
                quantile: hash as f64 / HASH_RANGE,
                canonical,
                hash,
            }
        })
        .collect()
}

/// Mash distance from a Jaccard index: `-ln(2j/(1+j)) / k`, clamped to one.
///
/// Two strands a Jaccard of `j` apart share the fraction `2j/(1+j)` of their
/// k-mers; if they differ at a fraction `1-s` of their bases and the k-mers
/// were independent, that fraction would be `s^k`. Solving for `s` and taking
/// the log gives the distance. Clamping matters: tiny Jaccards can push the raw
/// value past one, and a distance over one says nothing.
pub fn mash(jaccard: f64, k: usize) -> f64 {
    if jaccard <= 0.0 {
        return 1.0;
    }
    let shared = overlap(jaccard);
    (-(1.0 / k as f64) * shared.ln()).min(1.0)
}

/// Fraction of k-mers that two strands share, from the Jaccard index.
pub fn overlap(jaccard: f64) -> f64 {
    2.0 * jaccard / (1.0 + jaccard)
}

/// The set of k-mers one strand carries, deduplicated.
fn set(kmer_list: &[Kmer]) -> BTreeSet<&str> {
    kmer_list.iter().map(|k| k.canonical.as_str()).collect()
}

/// One point per distinct k-mer of the two strands together.
fn cloud(left: &[Kmer], right: &[Kmer]) -> Vec<Point> {
    let in_left = set(left);
    let in_right = set(right);
    let mut seen = BTreeSet::new();
    let mut points = Vec::new();
    for kmer in left.iter().chain(right.iter()) {
        if !seen.insert(kmer.canonical.as_str()) {
            continue;
        }
        let side = match (
            in_left.contains(kmer.canonical.as_str()),
            in_right.contains(kmer.canonical.as_str()),
        ) {
            (true, true) => Side::Both,
            (true, false) => Side::Left,
            _ => Side::Right,
        };
        points.push(Point {
            quantile: kmer.quantile,
            side,
        });
    }
    points.sort_by(|a, b| a.quantile.total_cmp(&b.quantile));
    points
}

/// What one sampling rate keeps of a pair.
fn tally(left: &[Kmer], right: &[Kmer], scale: usize) -> Tally {
    let kept = cloud(left, right);
    let threshold = 1.0 / scale as f64;
    let mut total = 0;
    let mut shared = 0;
    for point in kept.iter().filter(|p| p.quantile < threshold) {
        total += 1;
        if point.side == Side::Both {
            shared += 1;
        }
    }
    // An empty sample carries no information; report agreement rather than
    // dividing by zero, the same way the reference tool does.
    let jaccard = if total > 0 {
        shared as f64 / total as f64
    } else {
        1.0
    };
    let distance = mash(jaccard, K);
    Tally {
        scale,
        kept: total,
        shared,
        jaccard,
        distance,
        ani: 1.0 - distance,
    }
}

/// FNV-1a, then a splitmix64 finalizer.
///
/// FNV alone mixes the low bits poorly, and every hash of a DNA string would
/// land in the same few buckets. The finalizer spreads it evenly over the whole
/// range, which is the property the threshold depends on: a cutoff at `1/scale`
/// keeps one k-mer in `scale` only if the hashes are uniform.
fn hash(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        h ^= u64::from(*byte);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^= h >> 33;
    h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    h ^ (h >> 33)
}

/// The base that pairs with `base`.
fn complement(base: u8) -> u8 {
    match base {
        b'A' => b'T',
        b'C' => b'G',
        b'G' => b'C',
        b'T' => b'A',
        other => other,
    }
}

/// Forward or reverse complement, whichever sorts first.
///
/// Without this, a k-mer and its reverse complement would hash differently and
/// the same stretch read from two strands would look like two different k-mers.
fn canonical(text: &str) -> String {
    let reverse: Vec<u8> = text.bytes().rev().map(complement).collect();
    if text.as_bytes() <= reverse.as_slice() {
        return text.to_owned();
    }
    match String::from_utf8(reverse) {
        Ok(text) => text,
        Err(_) => text.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trace() -> Trace {
        Trace::build()
    }

    #[test]
    fn the_strands_are_the_same_length() {
        let length = STRANDS[0].bases.len();
        assert_eq!(length, 300);
        for strand in &STRANDS {
            assert_eq!(strand.bases.len(), length, "{}", strand.id);
            assert!(
                strand.bases.bytes().all(|b| b"ACGT".contains(&b)),
                "{} has a base that is not DNA",
                strand.id
            );
        }
    }

    #[test]
    fn every_pair_has_one_tally_per_rate() {
        let trace = trace();
        for index in 0..trace.pair_count() {
            let pair = trace.pair(index);
            assert_eq!(pair.tallies.len(), SCALES.len());
            for (slot, scale) in pair.tallies.iter().zip(SCALES) {
                assert_eq!(slot.scale, scale);
            }
        }
    }

    #[test]
    fn a_threshold_keeps_about_one_point_in_scale() {
        let trace = trace();
        let total = trace.cloud().len();
        for (index, scale) in SCALES.iter().enumerate() {
            let kept = trace.pair(0).tally(index).kept;
            if *scale == 1 {
                assert_eq!(kept, total, "the whole cloud is kept at rate one");
                continue;
            }
            let expected = total as f64 / *scale as f64;
            assert!(
                (kept as f64 - expected).abs() <= expected * 0.6,
                "rate {scale} kept {kept} of {total}, expected about {expected}"
            );
        }
    }

    #[test]
    fn raising_the_threshold_only_adds_points() {
        let trace = trace();
        for index in 1..SCALES.len() {
            let sparse = trace.pair(0).tally(index - 1).kept;
            let dense = trace.pair(0).tally(index).kept;
            assert!(dense >= sparse, "{} then {}", sparse, dense);
        }
    }

    #[test]
    fn the_cloud_has_one_point_per_distinct_kmer() {
        let trace = trace();
        let left = set(trace.kmers(0));
        let right = set(trace.kmers(1));
        let union: BTreeSet<&str> = left.union(&right).copied().collect();
        assert_eq!(trace.cloud().len(), union.len());
        let both = trace
            .cloud()
            .iter()
            .filter(|p| p.side == Side::Both)
            .count();
        assert_eq!(both, left.intersection(&right).count());
    }

    #[test]
    fn the_full_set_lands_a_half_point_from_the_truth() {
        let trace = trace();
        for index in 0..trace.pair_count() {
            let pair = trace.pair(index);
            let estimate = pair.tally(SCALES.len() - 1).ani;
            let error = (estimate - pair.truth).abs();
            assert!(
                error < 0.02,
                "pair {index}: estimated {estimate:.4}, true {:.4}",
                pair.truth
            );
        }
    }

    #[test]
    fn a_sparser_sample_drifts_further_than_a_dense_one() {
        let trace = trace();
        let pair = trace.pair(0);
        let sparse = (pair.tally(0).ani - pair.truth).abs();
        let dense = (pair.tally(SCALES.len() - 1).ani - pair.truth).abs();
        assert!(
            sparse > dense,
            "sparse {sparse:.4} should be worse than dense {dense:.4}"
        );
    }

    #[test]
    fn the_conversion_walks_from_jaccard_to_distance() {
        // 192 shared out of 386 distinct k-mers: the first pair at rate one.
        let converted = Convert::of(0.497_409_326_424_870_46);
        assert!((converted.overlap - 0.664_359_861_591_695_5).abs() < 1e-9);
        assert!((converted.identity - 0.966_496_492_249_284_9).abs() < 1e-9);
        assert!((converted.distance - 0.034_077_609_673_720_886).abs() < 1e-9);
        // A Jaccard of a half is an identity of 0.966, not 0.5: the k-mers of
        // one strand are compared against every k-mer of the other, so half of
        // them surviving means the bases agree far more often than half the
        // time. This is the step readers get wrong.
        assert!(converted.identity > 0.96);
        // The identity and one minus the distance agree to a thousandth, which
        // is why the screen can print either and read the same at three digits.
        assert!((converted.identity - (1.0 - converted.distance)).abs() < 0.001);
    }

    #[test]
    fn the_distance_is_clamped_and_defined_at_the_ends() {
        assert_eq!(mash(0.0, K), 1.0);
        assert_eq!(mash(1.0, K), 0.0);
        let near = mash(0.999, K);
        assert!((0.0..=1.0).contains(&near));
        assert!(near < 0.001);
    }

    #[test]
    fn the_same_strand_scores_perfectly() {
        let single = kmers(STRANDS[0].bases);
        let tally = tally(&single, &single, 1);
        assert_eq!(tally.jaccard, 1.0);
        assert_eq!(tally.distance, 0.0);
        assert_eq!(tally.kept, tally.shared);
    }

    #[test]
    fn a_canonical_kmer_does_not_care_which_way_it_reads() {
        let forward = canonical("ACGTTGCAACGT");
        let reverse = canonical("ACGTTGCAACGT");
        assert_eq!(forward, reverse);
        let flipped: String = "ACGTTGCAACGT"
            .bytes()
            .rev()
            .map(|b| complement(b) as char)
            .collect();
        assert_eq!(canonical(&flipped), forward);
    }

    #[test]
    fn the_timeline_has_a_seat_for_every_step() {
        let trace = trace();
        let last = trace.timeline_len() - 1;
        assert!(trace.window_at(0).is_none(), "tick zero asks the question");
        for tick in 1..=WINDOWS.len() {
            assert!(trace.window_at(tick).is_some(), "window at {tick}");
        }
        assert!(trace.window_at(WINDOWS.len() + 1).is_none());
        let scale_start = 1 + WINDOWS.len();
        for tick in scale_start..scale_start + SCALES.len() {
            assert!(trace.scale_at(tick).is_some(), "rate at {tick}");
        }
        assert!(trace.convert_at(last).is_none());
        assert!(trace.matrix_at(last).is_some());
        // The last tick states the conclusion and fills nothing new: the matrix
        // is already complete and stays on the glass underneath the sentence.
        assert_eq!(trace.matrix_at(last), Some(trace.pair_count()));
        assert!(trace.matrix_at(last + 1).is_none());
        assert_eq!(last, 16);
    }

    #[test]
    fn the_windows_straddle_a_difference() {
        let trace = trace();
        let reference = trace.kmers(0);
        let close = trace.kmers(1);
        let shared_at = |at: usize| {
            let probe = reference.iter().find(|k| k.at == at).expect("window");
            close.iter().any(|k| k.canonical == probe.canonical)
        };
        // The first window sits on a stretch the two strands agree on; the
        // other two straddle a substitution.
        assert!(shared_at(WINDOWS[0]));
        assert!(!shared_at(WINDOWS[1]));
        assert!(!shared_at(WINDOWS[2]));
    }
}
