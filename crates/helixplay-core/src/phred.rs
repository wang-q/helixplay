//! Base quality: a letter is only worth the score printed beside it.
//!
//! Every screen before this one treats a read's letters as facts. They are
//! not. The sequencer prints a Phred score next to each base, and `Q30` means
//! a one-in-a-thousand chance that the letter is wrong; `Q10` means one in ten.
//! Two `A`s and one `G` at the same position are therefore not a 2:1 vote -
//! they are three pieces of evidence of very different weight.
//!
//! The screen folds those pieces one read at a time. Each call rules out the
//! other three bases by its error rate, so the belief at a site is the product
//! of the calls that cover it:
//!
//! * **A single `Q30` beats two `Q10`s.** Two weak votes for `A` are about
//!   100:1 for `A`; one strong vote for `G` is 3000:1 against each of them, and
//!   100:1 cannot survive that. The vote says `A`, the evidence says `G`.
//! * **Agreeing evidence adds up.** Three `Q30` calls for the same base leave
//!   an error rate of about `1e-9`. That is why depth matters, and why a real
//!   caller refuses a variant supported by a single read.
//!
//! Only the disputed site is reported in full. The sites where every read
//! agrees finish at `Q100` and beyond, a number nobody can check by hand; the
//! consensus row shows those letters alone.

/// The four bases, in the order the posterior panel lists them.
pub const BASES: [char; 4] = ['A', 'C', 'G', 'T'];

/// `Q` above this is printed as this: past `Q60` the number is arithmetic
/// noise, not evidence, and real callers cap it for the same reason.
pub const Q_CAP: f64 = 60.0;

/// The error rate behind a Phred score: `Q30` is `1e-3`, `Q10` is `1e-1`.
pub fn error_rate(q: u8) -> f64 {
    10f64.powf(-f64::from(q) / 10.0)
}

/// The Phred score behind an error rate, capped at [`Q_CAP`].
pub fn q_score(error: f64) -> f64 {
    let error = error.clamp(1e-6, 1.0);
    (-10.0 * error.log10()).min(Q_CAP)
}

/// Position of a base in [`BASES`], `None` for anything else.
pub fn index_of(base: char) -> Option<usize> {
    BASES.iter().position(|each| *each == base)
}

/// One read's call at one site: the base it saw and how sure it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Call {
    /// Base the sequencer read.
    pub base: char,
    /// Phred score, so `Q30` is `30`.
    pub q: u8,
}

/// One site: a position on the reference and the base it carries there.
pub struct Site {
    /// Position along the chromosome, in bases.
    pub pos: u32,
    /// Base the reference genome has at this position. A consensus that
    /// differs from it is a variant candidate.
    pub reference: char,
}

/// One read: the stretch of sites it covers and what it called there.
pub struct Read {
    /// Name printed beside the row, e.g. `R3`.
    pub id: &'static str,
    /// First site covered, inclusive.
    pub from: usize,
    /// Last site covered, inclusive.
    pub to: usize,
    /// One call per covered site, left to right.
    pub calls: &'static [Call],
}

/// One worked example: the reference window and the reads over it.
pub struct Example {
    /// Id for `--example`.
    pub id: &'static str,
    /// Name in the subtitle.
    pub zh: &'static str,
    /// Name in the subtitle, English.
    pub en: &'static str,
    /// The question the opening frame asks.
    pub question: &'static str,
    /// The same question in English. The other screens carry one string and
    /// show it in both languages; a question is the one line a reader has to
    /// understand before anything moves, so this one is written twice.
    pub question_en: &'static str,
    /// Sites under the reads, left to right.
    pub sites: &'static [Site],
    /// Reads in the order the screen folds them in.
    pub reads: &'static [Read],
    /// The site the side panel reports on, where the reads disagree.
    pub focal: usize,
}

impl Example {
    /// Sites covered by one read, `to - from + 1`.
    pub fn width(&self, read: &Read) -> usize {
        read.to - read.from + 1
    }

    /// What one read called at one site, `None` where it does not reach.
    pub fn call(&self, read: usize, site: usize) -> Option<&Call> {
        let entry = &self.reads[read];
        if site < entry.from || site > entry.to {
            return None;
        }
        Some(&entry.calls[site - entry.from])
    }
}

/// The board after one read has been folded in.
#[derive(Clone, Debug)]
pub struct Step {
    /// Which read this tick added, `None` on the opening and the last frame.
    pub read: Option<usize>,
    /// What is believed at the focal site, one value per base in [`BASES`].
    pub posterior: [f64; 4],
    /// Raw counts per base at the focal site: what a vote would use.
    pub votes: [u32; 4],
    /// Consensus so far per site; `None` where no read reaches.
    pub picks: Vec<Option<char>>,
    /// Reads that have covered each site.
    pub coverage: Vec<usize>,
}

impl Step {
    /// Base believed at the focal site, and how much probability it holds.
    pub fn winner(&self) -> Option<(char, f64)> {
        let (index, &chance) = self
            .posterior
            .iter()
            .enumerate()
            .max_by(|left, right| left.1.total_cmp(right.1))?;
        if chance <= 0.25 {
            // A uniform belief names no base: the strongest one is only a
            // quarter likely, which is what "nothing said yet" looks like.
            return None;
        }
        Some((BASES[index], chance))
    }

    /// Probability the winner is wrong, and how much the screen can claim.
    pub fn error(&self) -> f64 {
        self.winner().map_or(1.0, |(_, chance)| 1.0 - chance)
    }

    /// Phred score of the consensus at the focal site.
    pub fn q(&self) -> f64 {
        q_score(self.error())
    }

    /// What a majority vote would answer, `None` on an empty or tied site.
    pub fn vote(&self) -> Option<char> {
        let best = self.votes.iter().copied().max()?;
        if best == 0 {
            return None;
        }
        let leaders: Vec<usize> = (0..self.votes.len())
            .filter(|base| self.votes[*base] == best)
            .collect();
        if leaders.len() > 1 {
            return None;
        }
        Some(BASES[leaders[0]])
    }

    /// Reads that have covered the focal site.
    pub fn depth(&self, site: usize) -> usize {
        self.coverage[site]
    }

    /// True when the vote and the evidence name different bases.
    pub fn disagrees(&self) -> bool {
        match (self.vote(), self.winner()) {
            (Some(vote), Some((winner, _))) => vote != winner,
            _ => false,
        }
    }
}

/// One run: the board after each read.
pub struct Trace {
    /// The example this run came from.
    pub example: &'static Example,
    /// `tick 0`, one per read, then a final frame repeating the last state.
    pub steps: Vec<Step>,
}

impl Trace {
    /// Number of ticks, `reads + 2`.
    pub fn timeline_len(&self) -> usize {
        self.steps.len()
    }

    /// Board at one tick, clamped to the last.
    pub fn step(&self, tick: usize) -> &Step {
        &self.steps[tick.min(self.steps.len() - 1)]
    }

    /// Read folded in at one tick, `None` outside `1..=reads`.
    pub fn read_at(&self, tick: usize) -> Option<usize> {
        self.step(tick).read
    }
}

/// Folds one call into the belief at a site.
fn observe(posterior: &mut [f64; 4], call: &Call) {
    let error = error_rate(call.q);
    let hit = index_of(call.base).expect("every call is one of the four bases");
    let mut total = 0.0;
    for (base, chance) in posterior.iter_mut().enumerate() {
        // One of four bases is right and the other three are wrong, so a wrong
        // call spreads the remaining error rate evenly over them.
        let likelihood = if base == hit {
            1.0 - error
        } else {
            error / 3.0
        };
        *chance *= likelihood;
        total += *chance;
    }
    if total > 0.0 {
        for chance in posterior.iter_mut() {
            *chance /= total;
        }
    }
}

/// Runs one example, folding in one read per tick.
pub fn trace(example: &'static Example) -> Trace {
    let sites = example.sites.len();
    let mut posterior = vec![[0.25; 4]; sites];
    let mut votes = [0u32; 4];
    let mut coverage = vec![0usize; sites];
    let mut picks: Vec<Option<char>> = vec![None; sites];
    let mut steps = Vec::with_capacity(example.reads.len() + 2);
    steps.push(Step {
        read: None,
        posterior: posterior[example.focal],
        votes,
        picks: picks.clone(),
        coverage: coverage.clone(),
    });

    for (index, read) in example.reads.iter().enumerate() {
        for (offset, call) in read.calls.iter().enumerate() {
            let site = read.from + offset;
            observe(&mut posterior[site], call);
            coverage[site] += 1;
            if site == example.focal {
                let hit =
                    index_of(call.base).expect("every call is one of the four bases");
                votes[hit] += 1;
            }
        }
        // The consensus at a site can change when a later read disagrees, so it
        // is read off the belief every time rather than left at the last call.
        for (site, pick) in picks.iter_mut().enumerate() {
            if coverage[site] > 0 {
                let (best, _) = posterior[site]
                    .iter()
                    .enumerate()
                    .max_by(|left, right| left.1.total_cmp(right.1))
                    .expect("four bases");
                *pick = Some(BASES[best]);
            }
        }
        steps.push(Step {
            read: Some(index),
            posterior: posterior[example.focal],
            votes,
            picks: picks.clone(),
            coverage: coverage.clone(),
        });
    }

    let last = steps.last().cloned().expect("a run has an opening frame");
    steps.push(Step { read: None, ..last });
    Trace { example, steps }
}

/// Two weak votes for `A` against one strong vote for `G`: the vote and the
/// evidence part ways, which is the whole lesson.
pub static POLL: Example = Example {
    id: "phred-poll",
    zh: "两条弱，一条强",
    en: "two weak, one strong",
    question: "同一格上两条 read 说 A、一条说 G，该信谁？",
    question_en: "Two reads say A and one says G at the same site. Which do you trust?",
    sites: &[
        Site {
            pos: 41,
            reference: 'A',
        },
        Site {
            pos: 42,
            reference: 'C',
        },
        Site {
            pos: 43,
            reference: 'A',
        },
        Site {
            pos: 44,
            reference: 'T',
        },
        Site {
            pos: 45,
            reference: 'A',
        },
    ],
    reads: &[
        Read {
            id: "R1",
            from: 0,
            to: 1,
            calls: &[Call { base: 'A', q: 30 }, Call { base: 'C', q: 30 }],
        },
        Read {
            id: "R2",
            from: 0,
            to: 2,
            calls: &[
                Call { base: 'A', q: 25 },
                Call { base: 'C', q: 25 },
                Call { base: 'A', q: 10 },
            ],
        },
        Read {
            id: "R3",
            from: 1,
            to: 3,
            calls: &[
                Call { base: 'C', q: 30 },
                Call { base: 'A', q: 10 },
                Call { base: 'T', q: 30 },
            ],
        },
        Read {
            id: "R4",
            from: 2,
            to: 4,
            calls: &[
                Call { base: 'G', q: 30 },
                Call { base: 'T', q: 20 },
                Call { base: 'A', q: 30 },
            ],
        },
        Read {
            id: "R5",
            from: 0,
            to: 1,
            calls: &[Call { base: 'A', q: 20 }, Call { base: 'C', q: 20 }],
        },
        Read {
            id: "R6",
            from: 3,
            to: 4,
            calls: &[Call { base: 'T', q: 25 }, Call { base: 'A', q: 25 }],
        },
    ],
    focal: 2,
};

/// A site no second read reaches: the answer is that read's own score, with
/// nothing to back it up.
pub static SINGLE: Example = Example {
    id: "phred-single",
    zh: "只有一条覆盖",
    en: "one read deep",
    question: "这一格只有一条 read 压过，它说是 A、参考是 G，能报吗？",
    question_en: "One read is all this site has, and it says A where the reference has G. Good enough to call?",
    sites: &[
        Site {
            pos: 880,
            reference: 'C',
        },
        Site {
            pos: 881,
            reference: 'T',
        },
        Site {
            pos: 882,
            reference: 'G',
        },
        Site {
            pos: 883,
            reference: 'A',
        },
        Site {
            pos: 884,
            reference: 'C',
        },
    ],
    reads: &[
        Read {
            id: "M1",
            from: 0,
            to: 2,
            calls: &[
                Call { base: 'C', q: 30 },
                Call { base: 'T', q: 30 },
                Call { base: 'A', q: 30 },
            ],
        },
        Read {
            id: "M2",
            from: 0,
            to: 1,
            calls: &[Call { base: 'C', q: 20 }, Call { base: 'T', q: 20 }],
        },
        Read {
            id: "M3",
            from: 3,
            to: 4,
            calls: &[Call { base: 'A', q: 25 }, Call { base: 'C', q: 25 }],
        },
    ],
    focal: 2,
};

/// Every worked example, in the order the screen cycles them.
pub static EXAMPLES: &[&Example] = &[&POLL, &SINGLE];

#[cfg(test)]
mod tests {
    use super::*;

    fn example(id: &str) -> &'static Example {
        EXAMPLES
            .iter()
            .copied()
            .find(|entry| entry.id == id)
            .expect("example exists")
    }

    #[test]
    fn a_phred_score_is_a_power_of_ten() {
        assert!((error_rate(30) - 0.001).abs() < 1e-12);
        assert!((error_rate(10) - 0.1).abs() < 1e-12);
        assert!((error_rate(0) - 1.0).abs() < 1e-12);
        assert!((q_score(0.001) - 30.0).abs() < 1e-9);
        assert_eq!(q_score(1.0), 0.0);
        assert_eq!(q_score(0.0), Q_CAP);
    }

    #[test]
    fn every_read_fills_its_span() {
        for entry in EXAMPLES {
            for read in entry.reads {
                assert_eq!(
                    read.calls.len(),
                    entry.width(read),
                    "{} {} covers {} sites",
                    entry.id,
                    read.id,
                    entry.width(read)
                );
                assert!(read.from <= read.to);
                assert!(read.to < entry.sites.len());
                for call in read.calls {
                    assert!(index_of(call.base).is_some(), "{}", call.base);
                    assert!((1..=60).contains(&call.q), "Q{}", call.q);
                }
            }
        }
    }

    #[test]
    fn positions_increase_and_the_focal_site_exists() {
        for entry in EXAMPLES {
            for pair in entry.sites.windows(2) {
                assert!(pair[0].pos < pair[1].pos, "{}", entry.id);
            }
            assert!(entry.focal < entry.sites.len(), "{}", entry.id);
        }
    }

    #[test]
    fn one_read_per_tick_plus_both_ends() {
        for entry in EXAMPLES {
            let run = trace(entry);
            assert_eq!(run.timeline_len(), entry.reads.len() + 2, "{}", entry.id);
            assert!(run.read_at(0).is_none());
            assert!(run.read_at(entry.reads.len() + 1).is_none());
            assert_eq!(run.step(0).posterior, [0.25; 4], "{}", entry.id);
            assert!(run.step(0).picks.iter().all(Option::is_none));
        }
    }

    #[test]
    fn the_belief_is_distributed() {
        for entry in EXAMPLES {
            let run = trace(entry);
            for tick in 0..run.timeline_len() {
                let total: f64 = run.step(tick).posterior.iter().sum();
                assert!((total - 1.0).abs() < 1e-12, "{} tick {tick}", entry.id);
            }
        }
    }

    #[test]
    fn one_strong_read_beats_two_weak_ones() {
        let entry = example("phred-poll");
        let run = trace(entry);
        let last = run.step(run.timeline_len() - 1);
        assert_eq!(last.votes, [2, 0, 1, 0]);
        assert_eq!(last.vote(), Some('A'), "the vote goes with the count");
        let (winner, chance) = last.winner().expect("a base is believed");
        assert_eq!(winner, 'G', "the evidence goes with the quality");
        assert!((chance - 0.804).abs() < 0.002, "{chance}");
        // Q7, not Q30: a strong call cannot carry two weak ones for free.
        assert_eq!(last.q().round(), 7.0);
        assert!(last.disagrees());
    }

    #[test]
    fn the_consensus_follows_the_stronger_evidence_not_the_last_call() {
        let entry = example("phred-poll");
        let run = trace(entry);
        let last = run.timeline_len() - 1;
        // R4 (Q30 G) arrives at tick 4 and turns the site over; R2 and R3 had
        // said A and stay on the board, so the pick cannot be "what the last
        // read said".
        assert_eq!(run.step(3).picks[2], Some('A'));
        assert_eq!(run.step(4).picks[2], Some('G'));
        assert_eq!(run.step(last).picks[2], Some('G'));
    }

    #[test]
    fn folding_order_does_not_matter() {
        let entry = example("phred-poll");
        let forward = trace(entry);
        let last = forward.step(forward.timeline_len() - 1).posterior;
        // The same calls, folded in reverse: multiplying likelihoods is
        // commutative, so the belief has to land on the same numbers.
        let mut posterior = [0.25; 4];
        for read in entry.reads.iter().rev() {
            for (offset, call) in read.calls.iter().enumerate().rev() {
                if read.from + offset == entry.focal {
                    observe(&mut posterior, call);
                }
            }
        }
        for (left, right) in posterior.iter().zip(&last) {
            assert!((left - right).abs() < 1e-12, "{posterior:?} vs {last:?}");
        }
    }

    #[test]
    fn agreeing_reads_add_up() {
        let entry = example("phred-poll");
        let run = trace(entry);
        // Site 1 is C in every read that covers it: its consensus has to be
        // better than the best single call, and the best single call is Q30.
        let last = run.step(run.timeline_len() - 1);
        assert_eq!(last.picks[1], Some('C'));
        assert!(last.depth(1) >= 3);
    }

    #[test]
    fn a_single_read_answers_with_its_own_score() {
        let entry = example("phred-single");
        let run = trace(entry);
        let last = run.step(run.timeline_len() - 1);
        assert_eq!(last.depth(entry.focal), 1);
        let (winner, _) = last.winner().expect("the one call is an answer");
        assert_eq!(winner, 'A');
        // One Q30 call: the consensus is Q30, and no better.
        assert_eq!(last.q().round(), 30.0);
        assert!(!last.disagrees(), "one read cannot disagree with itself");
        assert_ne!(
            last.picks[entry.focal],
            Some(entry.sites[entry.focal].reference),
            "the sample carries a variant the reference does not"
        );
    }

    #[test]
    fn a_read_outside_the_focal_site_leaves_it_alone() {
        let entry = example("phred-poll");
        let run = trace(entry);
        // R1 covers sites 0 and 1 only: the focal belief cannot move.
        assert_eq!(run.step(0).posterior, run.step(1).posterior);
        assert_eq!(run.step(0).votes, run.step(1).votes);
        assert_eq!(run.step(1).coverage[0], 1);
    }
}
