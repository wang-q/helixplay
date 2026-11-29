//! k-mer seeding: the cheap pass that picks where the expensive one runs.
//!
//! Comparing two long sequences cell by cell is quadratic, and almost all of
//! those cells are far from any sensible alignment. So the aligners people
//! actually use first cut the query into overlapping k-mers, look each one up in
//! an index of the target, and only align around the hits. This module builds
//! that index and walks the query one window at a time.
//!
//! A window only has to match *exactly* to be found by a lookup, so a single
//! substitution hides a real seed. Tolerating one mismatch does not mean
//! scanning the target again: it means looking up every single-substitution
//! variant of the window as well, which costs `3k` extra lookups per window.
//!
//! That price only makes sense because a lookup is a hash probe into the index
//! rather than a walk along the target: with a scan, tolerance would be
//! quadratic again and the comparison in the statistics panel a lie. The trace
//! counts what it pays — `lookups_until` against `cells` — so the claim on
//! screen is measured, not asserted.

use std::collections::HashMap;

use crate::seq::Sequence;

/// Alphabet the variant lookups walk.
const BASES: [u8; 4] = *b"ACGT";

/// The two dials of a seeding pass: how long a window is, and how many
/// substitutions it may carry and still seed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Params {
    /// Window length.
    pub k: usize,
    /// Substitutions a window may carry and still seed; `0` or `1`.
    pub mismatches: usize,
}

impl Params {
    /// The settings the `M` key cycles, one dial at a time.
    ///
    /// It starts from the baseline, then pays for tolerance at the same `k`,
    /// then moves `k` up and down. Longer windows make rarer and more
    /// trustworthy seeds; shorter ones find more of them and blur the
    /// difference, which is the trade the handout asks the reader to guess.
    pub const ALL: [Params; 4] = [
        Params {
            k: 4,
            mismatches: 0,
        },
        Params {
            k: 4,
            mismatches: 1,
        },
        Params {
            k: 5,
            mismatches: 0,
        },
        Params {
            k: 3,
            mismatches: 0,
        },
    ];

    /// True when a window has to match exactly.
    pub fn is_exact(self) -> bool {
        self.mismatches == 0
    }

    /// The setting `M` moves to, wrapping round after the last.
    pub fn next(self) -> Self {
        match Self::ALL.iter().position(|entry| *entry == self) {
            Some(at) => Self::ALL[(at + 1) % Self::ALL.len()],
            // The command line can build a setting the cycle does not hold
            // (`--k 3` on the tolerant example). Rather than guess a
            // neighbour, the key starts the walk over from the top.
            None => Self::ALL[0],
        }
    }
}

impl Default for Params {
    fn default() -> Self {
        Self::ALL[0]
    }
}

/// One window of the query, and where the target holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Probe {
    /// Position of the window's first residue in the query.
    pub at: usize,
    /// The k-mer itself.
    pub kmer: String,
    /// Positions in the target where this k-mer starts, in order.
    pub hits: Vec<usize>,
    /// Positions matched by a one-substitution variant, in order. Empty unless
    /// the trace tolerates a mismatch.
    pub near: Vec<usize>,
}

impl Probe {
    /// True when the index holds this k-mer exactly.
    pub fn is_hit(&self) -> bool {
        !self.hits.is_empty()
    }

    /// True when this window found anywhere worth following up, exactly or one
    /// letter off.
    pub fn is_seed(&self) -> bool {
        self.is_hit() || !self.near.is_empty()
    }

    /// Target positions this window seeds, exact hits first.
    pub fn seeded(&self) -> impl Iterator<Item = usize> + '_ {
        self.hits.iter().chain(self.near.iter()).copied()
    }
}

/// Everything the viewer needs to replay one seeding pass.
#[derive(Clone, Debug)]
pub struct KmerTrace {
    /// Sequence that is cut into an index.
    pub target: Sequence,
    /// Sequence that is slid across it.
    pub query: Sequence,
    /// Window length.
    pub k: usize,
    /// Substitutions a window may carry and still seed; `0` or `1`.
    pub mismatches: usize,
    /// Distinct k-mers of the target, in first-occurrence order.
    pub index: Vec<String>,
    /// Occurrences of each indexed k-mer.
    pub counts: Vec<usize>,
    /// Every window of the query, left to right.
    pub probes: Vec<Probe>,
}

impl KmerTrace {
    /// The two dials this trace ran with.
    pub fn params(&self) -> Params {
        Params {
            k: self.k,
            mismatches: self.mismatches,
        }
    }

    /// Number of windows the query yields.
    pub fn window_count(&self) -> usize {
        self.probes.len()
    }

    /// Lookups one window costs: the k-mer itself, plus three per position when
    /// a substitution is tolerated.
    pub fn lookups_per_window(&self) -> usize {
        1 + if self.mismatches == 0 { 0 } else { self.k * 3 }
    }

    /// Index probes paid for up to and including `tick`.
    ///
    /// Every probe is one hash lookup of one k-mer; nothing here walks the
    /// target, so the number the viewer reports is the work actually done.
    pub fn lookups_until(&self, tick: usize) -> usize {
        self.probes.len().min(tick) * self.lookups_per_window()
    }

    /// Cells a cell-by-cell comparison of the two sequences would fill.
    ///
    /// The seeding pass exists to avoid touching these, so the viewer prints
    /// both numbers side by side.
    pub fn cells(&self) -> usize {
        self.target.len() * self.query.len()
    }

    /// Total ticks: the finished index, then one probe per window.
    pub fn timeline_len(&self) -> usize {
        self.probes.len() + 1
    }

    /// Probe revealed at `tick`; `None` while the index is still being shown.
    pub fn probe_at(&self, tick: usize) -> Option<&Probe> {
        tick.checked_sub(1).and_then(|index| self.probes.get(index))
    }

    /// Windows that matched exactly up to and including `tick`.
    pub fn hits_until(&self, tick: usize) -> usize {
        self.probes
            .iter()
            .take(tick)
            .filter(|probe| probe.is_hit())
            .count()
    }

    /// Windows worth following up, exact or one letter off, up to `tick`.
    pub fn seeds_until(&self, tick: usize) -> usize {
        self.probes
            .iter()
            .take(tick)
            .filter(|probe| probe.is_seed())
            .count()
    }

    /// Target positions covered by a seed, exact or one letter off.
    pub fn seeds(&self, tick: usize) -> Vec<(usize, usize)> {
        self.covered(tick, true)
    }

    /// Target positions covered by an exact hit only.
    pub fn exact_seeds(&self, tick: usize) -> Vec<(usize, usize)> {
        self.covered(tick, false)
    }

    /// Target positions covered only by a one-substitution seed.
    pub fn near_seeds(&self, tick: usize) -> Vec<(usize, usize)> {
        let mut seeds: Vec<(usize, usize)> = self
            .probes
            .iter()
            .take(tick)
            .flat_map(|probe| probe.near.iter().map(|at| (*at, *at + self.k)))
            .collect();
        seeds.sort_unstable();
        seeds.dedup();
        seeds
    }

    /// Union of exact and tolerant seeds when `tolerant`, exact seeds only
    /// otherwise.
    fn covered(&self, tick: usize, tolerant: bool) -> Vec<(usize, usize)> {
        let mut seeds: Vec<(usize, usize)> = self
            .probes
            .iter()
            .take(tick)
            .flat_map(|probe| {
                let near = if tolerant { &probe.near[..] } else { &[][..] };
                probe
                    .hits
                    .iter()
                    .chain(near.iter())
                    .map(|at| (*at, *at + self.k))
            })
            .collect();
        seeds.sort_unstable();
        seeds.dedup();
        seeds
    }

    /// True when the target holds `kmer`, used by the panel and the tests.
    pub fn indexed(&self, kmer: &str) -> bool {
        self.index.iter().any(|entry| entry == kmer)
    }
}

/// The target's k-mers: display order, counts, and where each one starts.
///
/// Built in one pass over the target. `positions` is what makes a probe a hash
/// lookup; `kmers` / `counts` exist so the viewer can list the index in the
/// order the target produces it.
struct Index {
    /// Distinct k-mers, first occurrence first.
    kmers: Vec<Vec<u8>>,
    /// Occurrences per entry, parallel to `kmers`.
    counts: Vec<usize>,
    /// Start positions of every occurrence, ascending per k-mer.
    positions: HashMap<Vec<u8>, Vec<usize>>,
}

impl Index {
    /// Cuts `residues` into overlapping k-mers and records where each starts.
    fn build(residues: &[u8], k: usize) -> Self {
        let mut index = Self {
            kmers: Vec::new(),
            counts: Vec::new(),
            positions: HashMap::new(),
        };
        if k == 0 || residues.len() < k {
            return index;
        }
        for start in 0..=residues.len() - k {
            let window = &residues[start..start + k];
            match index.positions.get_mut(window) {
                Some(found) => found.push(start),
                None => {
                    index.kmers.push(window.to_vec());
                    index.positions.insert(window.to_vec(), vec![start]);
                }
            }
        }
        index.counts = index
            .kmers
            .iter()
            .map(|kmer| index.positions[kmer].len())
            .collect();
        index
    }

    /// Positions of `kmer`; empty when the target does not hold it.
    fn at(&self, kmer: &[u8]) -> &[usize] {
        self.positions.get(kmer).map_or(&[], Vec::as_slice)
    }
}

/// Cuts `target` into its distinct k-mers, in first-occurrence order.
pub fn index(target: &Sequence, k: usize) -> (Vec<String>, Vec<usize>) {
    let built = Index::build(target.residues(), k);
    (
        built
            .kmers
            .iter()
            .map(|entry| String::from_utf8_lossy(entry).into_owned())
            .collect(),
        built.counts,
    )
}

/// Builds the index of `target` and probes `query` against it, exact matches
/// only.
pub fn trace(target: &Sequence, query: &Sequence, k: usize) -> KmerTrace {
    trace_with(target, query, k, 0)
}

/// Builds the index and probes `query`, tolerating `mismatches` substitutions.
///
/// Only `0` and `1` are modelled. A tolerant lookup costs the window itself plus
/// one lookup per single-substitution variant (`3k` of them), which is exactly
/// the trade this scene teaches; higher tolerances multiply the variants until
/// the index stops paying for itself.
pub fn trace_with(
    target: &Sequence,
    query: &Sequence,
    k: usize,
    mismatches: usize,
) -> KmerTrace {
    assert!(k > 0, "a k-mer needs at least one residue");
    assert!(mismatches <= 1, "only one substitution is modelled");
    let built = Index::build(target.residues(), k);
    let residues = query.residues();
    let mut probes = Vec::new();
    if residues.len() >= k {
        for at in 0..=residues.len() - k {
            let kmer = &residues[at..at + k];
            let hits = built.at(kmer).to_vec();
            let mut near: Vec<usize> = Vec::new();
            if mismatches > 0 {
                let mut variant = kmer.to_vec();
                for position in 0..k {
                    let original = variant[position];
                    for base in BASES {
                        if base == original {
                            continue;
                        }
                        variant[position] = base;
                        near.extend_from_slice(built.at(&variant));
                    }
                    variant[position] = original;
                }
                near.sort_unstable();
                near.dedup();
                near.retain(|start| !hits.contains(start));
            }
            probes.push(Probe {
                at,
                kmer: String::from_utf8_lossy(kmer).into_owned(),
                hits,
                near,
            });
        }
    }
    KmerTrace {
        target: target.clone(),
        query: query.clone(),
        k,
        mismatches,
        index: built
            .kmers
            .iter()
            .map(|entry| String::from_utf8_lossy(entry).into_owned())
            .collect(),
        counts: built.counts,
        probes,
    }
}

/// A pair of sequences for the seeding scene.
pub struct KmerExample {
    /// Stable identifier used by `--example` and the CLI tools.
    pub id: &'static str,
    /// Chinese title.
    pub zh: &'static str,
    /// English title.
    pub en: &'static str,
    /// Indexed record: name and residues.
    pub target: (&'static str, &'static str),
    /// Sliding record: name and residues.
    pub query: (&'static str, &'static str),
    /// Window length.
    pub k: usize,
    /// Substitutions a window may carry and still seed.
    pub mismatches: usize,
}

impl KmerExample {
    /// Builds the two sequences of this example.
    pub fn sequences(&self) -> (Sequence, Sequence) {
        (
            Sequence::new(self.target.0, self.target.1)
                .expect("built-in example is valid"),
            Sequence::new(self.query.0, self.query.1)
                .expect("built-in example is valid"),
        )
    }

    /// The setting this example was written for.
    pub fn params(&self) -> Params {
        Params {
            k: self.k,
            mismatches: self.mismatches,
        }
    }

    /// Builds the seeding trace of this example at its own setting.
    pub fn trace(&self) -> KmerTrace {
        self.trace_with(self.params())
    }

    /// Builds the seeding trace of this example at another setting.
    ///
    /// The two sequences stay the same as `M` moves; only the dials change,
    /// which is the point of holding them apart from the example.
    pub fn trace_with(&self, params: Params) -> KmerTrace {
        let (target, query) = self.sequences();
        trace_with(&target, &query, params.k, params.mismatches)
    }
}

/// Seeding examples, shortest target first. The first two share their sequences
/// on purpose: pressing `E` flips only the tolerance, so the extra seeds are the
/// whole difference on screen.
pub static EXAMPLES: &[KmerExample] = &[
    KmerExample {
        id: "kmer-read",
        zh: "一段读长",
        en: "One read",
        target: ("ref", "ACGTTGCAGATTACAGGCTAA"),
        query: ("read", "GCAGATTTAC"),
        k: 4,
        mismatches: 0,
    },
    KmerExample {
        id: "kmer-sloppy",
        zh: "差一位",
        en: "One off",
        target: ("ref", "ACGTTGCAGATTACAGGCTAA"),
        query: ("read", "GCAGATTTAC"),
        k: 4,
        mismatches: 1,
    },
    KmerExample {
        id: "kmer-short",
        zh: "短 k",
        en: "Short k",
        target: ("ref", "ACGTTGCAGATTACAGGCTAA"),
        query: ("read", "TTGCAGATTAC"),
        k: 3,
        mismatches: 0,
    },
];

/// Looks up a seeding example by identifier.
pub fn example(id: &str) -> Option<&'static KmerExample> {
    EXAMPLES.iter().find(|entry| entry.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seq(name: &str, text: &str) -> Sequence {
        Sequence::new(name, text).unwrap()
    }

    #[test]
    fn the_index_counts_every_window_of_the_target() {
        let target = seq("t", "ACGTACG");
        let (index, counts) = index(&target, 3);
        assert_eq!(index, vec!["ACG", "CGT", "GTA", "TAC"]);
        assert_eq!(counts, vec![2, 1, 1, 1]);
        assert_eq!(counts.iter().sum::<usize>(), target.len() - 2);
    }

    /// The map has to hold every occurrence, repeats included: a probe returns
    /// positions, not "the" position.
    #[test]
    fn a_repeated_target_reports_every_occurrence() {
        let trace = trace(&seq("t", "AAAAAAAA"), &seq("q", "AAAA"), 4);
        assert_eq!(trace.probes[0].hits, vec![0, 1, 2, 3, 4]);
        assert_eq!(trace.index, vec!["AAAA"]);
        assert_eq!(trace.counts, vec![5]);
    }

    /// The caption prints lookups against cells; both have to be the numbers
    /// the run actually costs, or the comparison teaches the wrong thing.
    #[test]
    fn the_reported_cost_matches_the_work_done() {
        let entry = example("kmer-read").unwrap();
        let trace = entry.trace();
        let windows = trace.window_count();
        assert_eq!(trace.lookups_until(0), 0);
        assert_eq!(trace.lookups_until(1), 1);
        assert_eq!(trace.lookups_until(usize::MAX), windows);
        assert_eq!(trace.cells(), trace.target.len() * trace.query.len());

        let sloppy = example("kmer-sloppy").unwrap().trace();
        assert_eq!(
            sloppy.lookups_until(usize::MAX),
            windows * sloppy.k * 3 + windows
        );
    }

    #[test]
    fn every_probe_is_a_window_of_the_query() {
        let entry = example("kmer-read").unwrap();
        let trace = entry.trace();
        let query = trace.query.text();
        for (offset, probe) in trace.probes.iter().enumerate() {
            assert_eq!(probe.at, offset);
            let window = &query[offset..offset + trace.k];
            assert_eq!(probe.kmer, window);
        }
        assert_eq!(trace.window_count(), query.len() - trace.k + 1);
    }

    #[test]
    fn hits_point_at_real_occurrences_in_the_target() {
        let entry = example("kmer-read").unwrap();
        let trace = entry.trace();
        let target = trace.target.text();
        for probe in &trace.probes {
            for at in &probe.hits {
                assert_eq!(&target[*at..*at + trace.k], probe.kmer);
            }
            // Every occurrence is listed, not just the first.
            let matches = target.match_indices(&probe.kmer).count();
            assert_eq!(probe.hits.len(), matches, "{}", probe.kmer);
        }
    }

    #[test]
    fn a_mismatch_drops_the_windows_that_cover_it() {
        let entry = example("kmer-read").unwrap();
        let trace = entry.trace();
        let missed = trace.probes.iter().filter(|probe| !probe.is_hit()).count();
        assert!(missed > 0, "the example needs a window that misses");
        assert!(trace.hits_until(trace.window_count()) < trace.window_count());
    }

    #[test]
    fn the_timeline_starts_with_the_index_and_ends_after_the_last_probe() {
        let trace = example("kmer-read").unwrap().trace();
        assert_eq!(trace.timeline_len(), trace.window_count() + 1);
        assert!(trace.probe_at(0).is_none());
        assert_eq!(trace.probe_at(1), trace.probes.first());
        assert_eq!(
            trace.probe_at(trace.timeline_len() - 1),
            trace.probes.last()
        );
        assert_eq!(trace.hits_until(0), 0);
    }

    #[test]
    fn seeds_are_merged_and_sorted() {
        let trace = example("kmer-read").unwrap().trace();
        let seeds = trace.seeds(trace.timeline_len() - 1);
        assert!(!seeds.is_empty());
        for pair in seeds.windows(2) {
            assert!(pair[0] < pair[1]);
        }
    }

    #[test]
    fn a_query_longer_than_the_k_but_shorter_than_the_target_is_handled() {
        let trace = trace(&seq("t", "ACGTACGT"), &seq("q", "CGT"), 3);
        assert_eq!(trace.window_count(), 1);
        assert_eq!(trace.probes[0].hits, vec![1, 5]);
    }

    /// Seeds found by tolerance really do sit one substitution away, and they
    /// point at positions the exact pass could not reach.
    #[test]
    fn a_tolerant_pass_reaches_windows_the_index_misses() {
        let strict = example("kmer-read").unwrap().trace();
        let sloppy = example("kmer-sloppy").unwrap().trace();
        let target = sloppy.target.text();
        let mut rescued = 0;
        for (a, b) in strict.probes.iter().zip(&sloppy.probes) {
            assert_eq!(a.kmer, b.kmer);
            assert_eq!(a.hits, b.hits, "tolerance must not change exact hits");
            if !b.near.is_empty() && b.hits.is_empty() {
                rescued += 1;
            }
            for at in &b.near {
                assert!(!b.hits.contains(at), "{} hit twice", b.kmer);
                let slice = &target[*at..*at + sloppy.k];
                let differing = slice
                    .bytes()
                    .zip(b.kmer.bytes())
                    .filter(|(x, y)| x != y)
                    .count();
                assert_eq!(differing, 1, "{slice} vs {}", b.kmer);
            }
        }
        assert!(
            rescued > 0,
            "the example needs a window only tolerance finds"
        );
        assert_eq!(sloppy.window_count(), strict.window_count());
        assert!(
            sloppy.seeds_until(sloppy.window_count())
                > strict.seeds_until(strict.window_count())
        );
    }

    #[test]
    fn a_tolerant_window_costs_three_lookups_per_position() {
        let strict = example("kmer-read").unwrap().trace();
        let sloppy = example("kmer-sloppy").unwrap().trace();
        assert_eq!(strict.lookups_per_window(), 1);
        assert_eq!(sloppy.lookups_per_window(), 1 + 3 * sloppy.k);
    }

    #[test]
    fn tolerant_seeds_stay_separate_from_exact_ones() {
        let trace = example("kmer-sloppy").unwrap().trace();
        let last = trace.window_count();
        let near = trace.near_seeds(last);
        assert!(!near.is_empty());
        let all = trace.seeds(last);
        // Every tolerant seed is part of the covered set, and the exact set is
        // what it was without tolerance.
        for seed in &near {
            assert!(all.contains(seed), "{seed:?}");
        }
        assert!(trace.seeds(last).len() > near.len());
    }

    /// `M` moves one dial at a time and comes home after four presses.
    #[test]
    fn the_m_cycle_changes_one_dial_at_a_time() {
        assert_eq!(Params::default(), Params::ALL[0]);
        for (index, params) in Params::ALL.iter().enumerate() {
            assert_eq!(
                params.next(),
                Params::ALL[(index + 1) % Params::ALL.len()],
                "{params:?}"
            );
        }
        // Four settings, none repeated: three presses must not come home early.
        for (index, first) in Params::ALL.iter().enumerate() {
            for second in &Params::ALL[index + 1..] {
                assert_ne!(first, second);
            }
        }
        // Only the second setting tolerates a substitution, and it is the one
        // whose `next` goes back to paying thirteen probes a window.
        let tolerant: Vec<Params> = Params::ALL
            .iter()
            .copied()
            .filter(|params| !params.is_exact())
            .collect();
        assert_eq!(tolerant.len(), 1);
        assert_eq!(tolerant[0], Params::ALL[1]);
        assert!(tolerant[0].next().is_exact());
        // A setting the cycle does not hold comes back to the baseline instead
        // of landing on a neighbour by accident.
        let outside = Params {
            k: 3,
            mismatches: 1,
        };
        assert!(!Params::ALL.contains(&outside));
        assert_eq!(outside.next(), Params::ALL[0]);
    }

    /// Moving `k` rebuilds the index and the windows rather than carrying the
    /// old ones over, and the trade shows up in the seed count: the same read
    /// seeds three times at `k = 5`, five times at `k = 4`, seven at `k = 3`.
    #[test]
    fn a_longer_window_trades_seeds_for_certainty() {
        let entry = example("kmer-read").unwrap();
        let strict = entry.trace();
        let long = entry.trace_with(Params {
            k: 5,
            mismatches: 0,
        });
        let short = entry.trace_with(Params {
            k: 3,
            mismatches: 0,
        });

        let seeds = |trace: &KmerTrace| trace.seeds_until(trace.window_count());
        assert_eq!(seeds(&strict), 5);
        assert_eq!(seeds(&long), 3);
        assert_eq!(seeds(&short), 7);

        // Windows come from the query at the new length, and the index from the
        // target at the same one.
        assert_eq!(long.window_count(), entry.query.1.len() - 5 + 1);
        assert_eq!(short.window_count(), entry.query.1.len() - 3 + 1);
        assert!(long.probes.iter().all(|probe| probe.kmer.len() == 5));
        assert!(short.probes.iter().all(|probe| probe.kmer.len() == 3));
        assert!(long.index.iter().all(|kmer| kmer.len() == 5));
        assert!(short.index.iter().all(|kmer| kmer.len() == 3));
        // A shorter window slices the target more finely, so its rows sum to
        // more occurrences than a longer one: `k` moves the index, not just the
        // query.
        assert!(long.counts.iter().sum::<usize>() < strict.counts.iter().sum::<usize>());
        assert!(
            strict.counts.iter().sum::<usize>() < short.counts.iter().sum::<usize>()
        );
        assert_eq!(strict.params(), entry.params());
        assert_eq!(long.params().k, 5);
    }
}
