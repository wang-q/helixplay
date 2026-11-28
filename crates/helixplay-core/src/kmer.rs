//! k-mer seeding: the cheap pass that picks where the expensive one runs.
//!
//! Comparing two long sequences cell by cell is quadratic, and almost all of
//! those cells are far from any sensible alignment. So the aligners people
//! actually use first cut the query into overlapping k-mers, look each one up in
//! an index of the target, and only align around the hits. This module builds
//! that index and walks the query one window at a time.

use crate::seq::Sequence;

/// One window of the query, and where the target holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Probe {
    /// Position of the window's first residue in the query.
    pub at: usize,
    /// The k-mer itself.
    pub kmer: String,
    /// Positions in the target where this k-mer starts, in order.
    pub hits: Vec<usize>,
}

impl Probe {
    /// True when the index holds this k-mer.
    pub fn is_hit(&self) -> bool {
        !self.hits.is_empty()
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
    /// Distinct k-mers of the target, in first-occurrence order.
    pub index: Vec<String>,
    /// Occurrences of each indexed k-mer.
    pub counts: Vec<usize>,
    /// Every window of the query, left to right.
    pub probes: Vec<Probe>,
}

impl KmerTrace {
    /// Number of windows the query yields.
    pub fn window_count(&self) -> usize {
        self.probes.len()
    }

    /// Total ticks: the finished index, then one probe per window.
    pub fn timeline_len(&self) -> usize {
        self.probes.len() + 1
    }

    /// Probe revealed at `tick`; `None` while the index is still being shown.
    pub fn probe_at(&self, tick: usize) -> Option<&Probe> {
        tick.checked_sub(1).and_then(|index| self.probes.get(index))
    }

    /// Hits scored up to and including `tick`.
    pub fn hits_until(&self, tick: usize) -> usize {
        self.probes
            .iter()
            .take(tick)
            .filter(|probe| probe.is_hit())
            .count()
    }

    /// Target positions covered by a hit, as `(start, end)` pairs in order.
    pub fn seeds(&self, tick: usize) -> Vec<(usize, usize)> {
        let mut seeds: Vec<(usize, usize)> = self
            .probes
            .iter()
            .take(tick)
            .flat_map(|probe| probe.hits.iter().map(|at| (*at, *at + self.k)))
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

/// Cuts `target` into its distinct k-mers, in first-occurrence order.
pub fn index(target: &Sequence, k: usize) -> (Vec<String>, Vec<usize>) {
    let mut kmers: Vec<&[u8]> = Vec::new();
    let mut counts: Vec<usize> = Vec::new();
    let residues = target.residues();
    for start in 0..=residues.len().saturating_sub(k) {
        if k == 0 || start + k > residues.len() {
            break;
        }
        let window = &residues[start..start + k];
        match kmers.iter().position(|entry| *entry == window) {
            Some(slot) => counts[slot] += 1,
            None => {
                kmers.push(window);
                counts.push(1);
            }
        }
    }
    (
        kmers
            .iter()
            .map(|entry| String::from_utf8_lossy(entry).into_owned())
            .collect(),
        counts,
    )
}

/// Builds the index of `target` and probes `query` against it.
pub fn trace(target: &Sequence, query: &Sequence, k: usize) -> KmerTrace {
    assert!(k > 0, "a k-mer needs at least one residue");
    let (index, counts) = index(target, k);
    let residues = query.residues();
    let mut probes = Vec::new();
    if residues.len() >= k {
        for at in 0..=residues.len() - k {
            let kmer = &residues[at..at + k];
            let hits = (0..=target.len().saturating_sub(k))
                .filter(|start| {
                    *start + k <= target.len()
                        && &target.residues()[*start..*start + k] == kmer
                })
                .collect();
            probes.push(Probe {
                at,
                kmer: String::from_utf8_lossy(kmer).into_owned(),
                hits,
            });
        }
    }
    KmerTrace {
        target: target.clone(),
        query: query.clone(),
        k,
        index,
        counts,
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

    /// Builds the seeding trace of this example.
    pub fn trace(&self) -> KmerTrace {
        let (target, query) = self.sequences();
        trace(&target, &query, self.k)
    }
}

/// Seeding examples, shortest target first.
pub static EXAMPLES: &[KmerExample] = &[
    KmerExample {
        id: "kmer-read",
        zh: "一段读长",
        en: "One read",
        target: ("ref", "ACGTTGCAGATTACAGGCTAA"),
        query: ("read", "GCAGATTTAC"),
        k: 4,
    },
    KmerExample {
        id: "kmer-short",
        zh: "短 k",
        en: "Short k",
        target: ("ref", "ACGTTGCAGATTACAGGCTAA"),
        query: ("read", "TTGCAGATTAC"),
        k: 3,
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
}
