//! Transcript quantification: how many reads came from each isoform.
//!
//! Reads are short and isoforms of one gene share exons, so a read that falls
//! inside a shared exon fits every isoform that carries it. Counting such a
//! read once for each candidate inflates the totals; dropping it loses the
//! reads that are the whole point of sequencing. The way out is to admit that
//! two things are unknown at once - which isoform each read came from, and how
//! abundant each isoform is - and solve them by turns:
//!
//! * **E step**: with the abundances we have, split each read across the
//!   isoforms that can explain it, in proportion to their abundances;
//! * **M step**: count the split reads and turn the counts into new abundances.
//!
//! The first pass from equal abundances *is* the naive answer (split every
//! ambiguous read evenly), which is why that answer looks reasonable and is
//! still wrong: it never comes back to notice that the isoform with more unique
//! reads should also claim more of the shared ones. Iterating until the
//! abundances stop moving is the whole algorithm; each round only nudges them,
//! and the nudge shrinks.
//!
//! This is the maximum-likelihood estimate under a simple model: every read is
//! drawn from one isoform with probability proportional to that isoform's
//! abundance, and every position in an isoform is equally likely. The real
//! tools add effective length, fragment-length and error models on top (see
//! `docs/REFERENCE.md` §20); none of that changes the loop on screen.

/// Abundances move by less than this and the run stops. Coarse on purpose:
/// the screen prints two decimals, so a finer tolerance would only add ticks
/// that change nothing a reader can see.
pub const TOLERANCE: f64 = 0.005;

/// Hard stop, in rounds, for data that keeps drifting.
pub const MAX_ROUNDS: usize = 24;

/// One exon: a name and its bases, shared by every isoform that carries it.
pub struct Exon {
    /// Name printed on the exon strip, e.g. `E1`.
    pub label: &'static str,
    /// Bases, which is also the block's width on the strip.
    pub seq: &'static str,
}

/// One isoform: a name and the exons it keeps, in order.
pub struct Isoform {
    /// Name printed beside the bar, e.g. `A`.
    pub id: &'static str,
    /// Indices into [`Example::exons`], in transcript order.
    pub exons: &'static [usize],
}

/// One kind of read: where it sits, and how many copies of it were sequenced.
pub struct Class {
    /// Where the read sits, e.g. `E1|E2` for a read across that junction.
    pub label: &'static str,
    /// The bases; a read fits an isoform when they contain this string.
    pub seq: &'static str,
    /// How many reads of this kind the run produced.
    pub count: usize,
}

/// One worked example: a gene, its isoforms, and the reads off the sequencer.
pub struct Example {
    /// Id for `--example`.
    pub id: &'static str,
    /// Name in the subtitle.
    pub zh: &'static str,
    /// Name in the subtitle, English.
    pub en: &'static str,
    /// The question the opening frame asks.
    pub question: &'static str,
    /// Exons the isoforms are built from.
    pub exons: &'static [Exon],
    /// The isoforms being quantified.
    pub isoforms: &'static [Isoform],
    /// Read classes, in the order the table lists them.
    pub reads: &'static [Class],
}

/// The exons both examples are cut from.
const EXONS: [Exon; 4] = [
    Exon {
        label: "E1",
        seq: "ATGGCTTCAATTCCTGATCG",
    },
    Exon {
        label: "E2",
        seq: "GTACTTCACCTTACAGATTCC",
    },
    Exon {
        label: "E3",
        seq: "TGACCGTAGCTTACGATCGGT",
    },
    Exon {
        label: "E4",
        seq: "ACGTTCAGCATGCTAGGCATT",
    },
];

/// A keeps every exon, B skips E2, C starts at E2 and stops after E4.
const ISOFORMS: [Isoform; 3] = [
    Isoform {
        id: "A",
        exons: &[0, 1, 2],
    },
    Isoform {
        id: "B",
        exons: &[0, 2],
    },
    Isoform {
        id: "C",
        exons: &[1, 2, 3],
    },
];

/// Every example, in `--example` order.
pub static EXAMPLES: [Example; 2] = [
    Example {
        id: "quant-shared",
        zh: "三个剪接体，十二条 read",
        en: "three isoforms, twelve reads",
        question: "十二条 read 落在一个基因的三个剪接体上，每个各占多少？",
        exons: &EXONS,
        isoforms: &ISOFORMS,
        reads: &[
            Class {
                label: "E1|E2",
                seq: "TGATCGGTACTT",
                count: 2,
            },
            Class {
                label: "E1|E3",
                seq: "TGATCGTGACCG",
                count: 1,
            },
            Class {
                label: "E3|E4",
                seq: "ATCGGTACGTTC",
                count: 2,
            },
            Class {
                label: "E1",
                seq: "ATGGCTTCAATT",
                count: 2,
            },
            Class {
                label: "E2",
                seq: "ACTTCACCTTAC",
                count: 2,
            },
            Class {
                label: "E3",
                seq: "GTAGCTTACGAT",
                count: 3,
            },
        ],
    },
    Example {
        id: "quant-clean",
        zh: "每条 read 各认一个",
        en: "every read fits one isoform",
        question: "如果每条 read 只落在一个剪接体里，还需要一轮轮地猜吗？",
        exons: &EXONS,
        isoforms: &ISOFORMS,
        reads: &[
            Class {
                label: "E1|E2",
                seq: "TGATCGGTACTT",
                count: 3,
            },
            Class {
                label: "E1|E3",
                seq: "TGATCGTGACCG",
                count: 1,
            },
            Class {
                label: "E3|E4",
                seq: "ATCGGTACGTTC",
                count: 2,
            },
        ],
    },
];

/// One read class as the trace sees it: the bases, the isoforms that contain
/// them, and how many reads there were.
pub struct Reading {
    /// Where the read sits, e.g. `E1|E2`.
    pub label: &'static str,
    /// The bases.
    pub seq: &'static str,
    /// How many reads of this kind.
    pub count: usize,
    /// Indices into the example's isoforms, ascending.
    pub fits: Vec<usize>,
}

/// One state of the replay: the abundances, and the split that produced them.
pub struct Round {
    /// Abundance of each isoform, summing to one.
    pub theta: Vec<f64>,
    /// Per read class, the fraction of it credited to each isoform. Zero for an
    /// isoform that cannot explain the read. All zeros on the opening frame,
    /// where nothing has been handed out yet.
    pub share: Vec<Vec<f64>>,
    /// Largest change in any abundance since the round before; zero on the
    /// opening frame.
    pub delta: f64,
    /// True when this round moved nothing a reader could see.
    pub settled: bool,
}

/// The whole run: the reads, then one state per round.
pub struct QuantTrace {
    readings: Vec<Reading>,
    rounds: Vec<Round>,
}

impl QuantTrace {
    /// The read classes, in table order.
    pub fn readings(&self) -> &[Reading] {
        &self.readings
    }

    /// State at `tick`, clamped to the last round.
    pub fn round(&self, tick: usize) -> &Round {
        &self.rounds[tick.min(self.rounds.len() - 1)]
    }

    /// Number of states, including the opening frame.
    pub fn timeline_len(&self) -> usize {
        self.rounds.len()
    }

    /// Reads sequenced in total, the denominator of every abundance.
    pub fn total(&self) -> usize {
        self.readings.iter().map(|read| read.count).sum()
    }

    /// Abundances after the first pass from equal shares: the answer a reader
    /// gets by splitting every ambiguous read evenly.
    pub fn naive(&self) -> &[f64] {
        &self.rounds[1].theta
    }

    /// Round that first moved less than [`TOLERANCE`].
    pub fn settled_at(&self) -> usize {
        self.rounds
            .iter()
            .position(|round| round.settled)
            .unwrap_or(self.rounds.len() - 1)
    }

    /// Expected number of reads from isoform `isoform` at `tick`.
    pub fn expected(&self, tick: usize, isoform: usize) -> f64 {
        self.round(tick).theta[isoform] * self.total() as f64
    }

    /// Log-likelihood of the reads under `theta`, which EM may only raise.
    pub fn log_likelihood(&self, theta: &[f64]) -> f64 {
        self.readings
            .iter()
            .map(|read| {
                let mass: f64 = read.fits.iter().map(|&isoform| theta[isoform]).sum();
                read.count as f64 * mass.ln()
            })
            .sum()
    }
}

/// True when `isoform` contains `read`'s bases.
pub fn fits(example: &Example, isoform: usize, read: &str) -> bool {
    let spec = &example.isoforms[isoform];
    let seq: String = spec
        .exons
        .iter()
        .map(|&exon| example.exons[exon].seq)
        .collect();
    seq.contains(read)
}

/// Splits every read across the isoforms that explain it, in proportion to
/// `theta`, and turns the counts back into abundances.
fn step(readings: &[Reading], theta: &[f64]) -> (Vec<Vec<f64>>, Vec<f64>) {
    let mut share = vec![vec![0.0; theta.len()]; readings.len()];
    let mut counted = vec![0.0; theta.len()];
    for (index, read) in readings.iter().enumerate() {
        let mass: f64 = read.fits.iter().map(|&isoform| theta[isoform]).sum();
        for &isoform in &read.fits {
            let part = read.count as f64 * theta[isoform] / mass;
            share[index][isoform] = theta[isoform] / mass;
            counted[isoform] += part;
        }
    }
    // The parts add up to the reads sequenced, so this only guards rounding.
    let total: f64 = counted.iter().sum();
    for value in counted.iter_mut() {
        *value /= total;
    }
    (share, counted)
}

/// Runs the loop on one example and keeps every state.
pub fn trace(example: &Example) -> QuantTrace {
    let readings: Vec<Reading> = example
        .reads
        .iter()
        .map(|class| Reading {
            label: class.label,
            seq: class.seq,
            count: class.count,
            fits: (0..example.isoforms.len())
                .filter(|&isoform| fits(example, isoform, class.seq))
                .collect(),
        })
        .collect();

    let isoforms = example.isoforms.len();
    let mut theta = vec![1.0 / isoforms as f64; isoforms];
    let mut rounds = vec![Round {
        theta: theta.clone(),
        share: vec![vec![0.0; isoforms]; readings.len()],
        delta: 0.0,
        settled: false,
    }];
    loop {
        let (share, next) = step(&readings, &theta);
        let delta = theta
            .iter()
            .zip(&next)
            .map(|(old, new)| (new - old).abs())
            .fold(0.0_f64, f64::max);
        let settled = delta < TOLERANCE;
        rounds.push(Round {
            theta: next.clone(),
            share,
            delta,
            settled,
        });
        theta = next;
        if settled || rounds.len() > MAX_ROUNDS {
            break;
        }
    }
    QuantTrace { readings, rounds }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shared() -> QuantTrace {
        trace(&EXAMPLES[0])
    }

    #[test]
    fn every_read_fits_at_least_one_isoform() {
        for example in &EXAMPLES {
            for class in example.reads {
                let fits: Vec<usize> = (0..example.isoforms.len())
                    .filter(|&isoform| fits(example, isoform, class.seq))
                    .collect();
                assert!(!fits.is_empty(), "{} fits nothing", class.label);
            }
        }
    }

    /// The three junction reads are what tells `A`, `B` and `C` apart; the
    /// other three are what makes the problem hard. If the sequences stop
    /// agreeing with the labels, the table on screen lies.
    #[test]
    fn the_junction_reads_name_the_isoforms_they_fit() {
        let trace = shared();
        let fits: Vec<String> = trace
            .readings()
            .iter()
            .map(|read| {
                format!(
                    "{}:{}",
                    read.label,
                    read.fits
                        .iter()
                        .map(|&isoform| EXAMPLES[0].isoforms[isoform].id)
                        .collect::<Vec<_>>()
                        .join("")
                )
            })
            .collect();
        assert_eq!(
            fits,
            ["E1|E2:A", "E1|E3:B", "E3|E4:C", "E1:AB", "E2:AC", "E3:ABC"]
        );
    }

    #[test]
    fn the_reads_add_up_to_the_counts_in_the_table() {
        let trace = shared();
        assert_eq!(trace.total(), 12);
        assert_eq!(
            trace
                .readings()
                .iter()
                .map(|read| read.count)
                .sum::<usize>(),
            12
        );
    }

    #[test]
    fn every_round_hands_out_each_read_exactly_once() {
        let trace = shared();
        for round in 0..trace.timeline_len() {
            let state = trace.round(round);
            assert!((state.theta.iter().sum::<f64>() - 1.0).abs() < 1e-9);
            for (index, shares) in state.share.iter().enumerate() {
                let sum: f64 = shares.iter().sum();
                // The opening frame has handed nothing out yet.
                if round == 0 {
                    assert_eq!(sum, 0.0);
                } else {
                    assert!((sum - 1.0).abs() < 1e-9, "read {index} in round {round}");
                }
                for (isoform, share) in shares.iter().enumerate() {
                    if !trace.readings()[index].fits.contains(&isoform) {
                        assert_eq!(*share, 0.0, "a read credited to a foreign isoform");
                    }
                }
            }
        }
    }

    /// The first pass from equal abundances is the naive split: every ambiguous
    /// read is divided evenly. The screen leans on this, so it is checked.
    #[test]
    fn the_first_round_is_the_even_split() {
        let trace = shared();
        let naive = trace.naive();
        assert!(
            (naive[0] - (2.0 + 2.0 * 0.5 + 2.0 * 0.5 + 3.0 / 3.0) / 12.0).abs() < 1e-9
        );
        assert!((naive[1] - (1.0 + 2.0 * 0.5 + 3.0 / 3.0) / 12.0).abs() < 1e-9);
        assert!((naive[2] - (2.0 + 2.0 * 0.5 + 3.0 / 3.0) / 12.0).abs() < 1e-9);
    }

    /// EM may only raise the likelihood of the reads under its own model; a
    /// round that lowers it means the update is wrong.
    #[test]
    fn every_round_raises_the_likelihood() {
        let trace = shared();
        let mut previous = trace.log_likelihood(&trace.round(0).theta);
        for round in 1..trace.timeline_len() {
            let now = trace.log_likelihood(&trace.round(round).theta);
            assert!(
                now >= previous - 1e-9,
                "round {round} lowered the likelihood"
            );
            previous = now;
        }
    }

    #[test]
    fn the_nudges_shrink_and_the_run_stops() {
        let trace = shared();
        let last = trace.timeline_len() - 1;
        assert!(trace.round(last).settled);
        assert!(trace.round(1).delta > trace.round(last).delta);
        assert!(trace.timeline_len() > 3, "a sharing example needs rounds");
        assert!(trace.timeline_len() <= MAX_ROUNDS + 1);
    }

    /// The answer sits away from the even split, and away from the answer a
    /// reader would get by counting only unique reads.
    #[test]
    fn the_answer_is_neither_the_even_split_nor_the_unique_counts() {
        let trace = shared();
        let final_round = trace.round(trace.timeline_len() - 1);
        let naive = trace.naive();
        assert!((final_round.theta[0] - naive[0]).abs() > 0.05);
        let unique = [2.0 / 12.0, 1.0 / 12.0, 2.0 / 12.0];
        assert!((final_round.theta[0] - unique[0]).abs() > 0.2);
        // A is the isoform with the most unique reads, so it ends above the
        // even split; B has the fewest, so it ends below.
        assert!(final_round.theta[0] > naive[0]);
        assert!(final_round.theta[1] < naive[1]);
    }

    #[test]
    fn the_expected_counts_are_the_abundances_times_the_reads() {
        let trace = shared();
        let middle = trace.timeline_len() / 2;
        for isoform in 0..3 {
            assert!(
                (trace.expected(middle, isoform)
                    - trace.round(middle).theta[isoform] * 12.0)
                    .abs()
                    < 1e-9
            );
        }
    }

    #[test]
    fn a_clean_run_settles_on_the_counts() {
        let trace = trace(&EXAMPLES[1]);
        assert_eq!(trace.timeline_len(), 3);
        let last = trace.round(trace.timeline_len() - 1);
        assert!(last.settled);
        assert!((last.theta[0] - 3.0 / 6.0).abs() < 1e-9);
        assert!((last.theta[1] - 1.0 / 6.0).abs() < 1e-9);
        assert!((last.theta[2] - 2.0 / 6.0).abs() < 1e-9);
    }

    #[test]
    fn every_example_opens_on_equal_abundances() {
        for example in &EXAMPLES {
            let trace = trace(example);
            let opening = trace.round(0);
            for value in &opening.theta {
                assert!((value - 1.0 / example.isoforms.len() as f64).abs() < 1e-9);
            }
            assert!(!opening.settled, "nothing has happened yet");
        }
    }
}
