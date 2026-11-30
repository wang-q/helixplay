//! Haplotype phasing: which copy of the chromosome each allele belongs to.
//!
//! Every screen before this one assumes the sequence is a single strand. A
//! diploid genome is two strands, and a heterozygous site therefore has two
//! alleles whose *origin* the data does not record: `A` here may sit on the
//! copy inherited from the father or on the one from the mother. Reads are the
//! only evidence that ties two sites together. A read spanning two sites says
//! whether they carry the same allele or different ones; a chain of such
//! statements links a whole run of sites into one phase block.
//!
//! Two consequences drive the screen:
//!
//! * **A gap with no read across it cannot be phased.** The block ends there:
//!   what lies on either side is known internally, but not relative to each
//!   other. Short reads give short blocks, which is why population-based
//!   phasing (HapMap and friends) exists at all.
//! * **A read can contradict the others.** That is a sequencing error or a
//!   repeat, and this screen reports it rather than folding it in. Correcting
//!   the minimum number of alleles is the weighted MEC problem WhatsHap solves
//!   optimally (see `docs/REFERENCE.md` §21); none of that is on screen.
//!
//! The two haplotypes are also interchangeable: flipping every label in a block
//! accounts for the same reads. The screen pins each block by whichever read
//! reached it first, which is a choice, not a discovery.

/// One heterozygous site: a position where the two copies differ.
pub struct Site {
    /// Position along the chromosome, in bases.
    pub pos: u32,
    /// Base on the copy this screen calls the first haplotype.
    pub first: char,
    /// Base on the other copy.
    pub second: char,
}

/// One read: the stretch of sites it covers and the allele it saw at each.
pub struct Read {
    /// Name printed beside the line, e.g. `R3`.
    pub id: &'static str,
    /// First site covered, inclusive.
    pub from: usize,
    /// Last site covered, inclusive.
    pub to: usize,
    /// `0` for the first allele, `1` for the second, one per covered site.
    pub bits: &'static [u8],
}

/// One worked example: the sites, and the reads off the sequencer.
pub struct Example {
    /// Id for `--example`.
    pub id: &'static str,
    /// Name in the subtitle.
    pub zh: &'static str,
    /// Name in the subtitle, English.
    pub en: &'static str,
    /// The question the opening frame asks.
    pub question: &'static str,
    /// Heterozygous sites, left to right.
    pub sites: &'static [Site],
    /// Reads in the order the screen reads them.
    pub reads: &'static [Read],
}

impl Example {
    /// Sites covered by one read, `to - from + 1`.
    pub fn width(&self, read: &Read) -> usize {
        read.to - read.from + 1
    }

    /// Base one read saw at one site, as printed on screen.
    pub fn base(&self, site: usize, bit: u8) -> char {
        if bit == 0 {
            self.sites[site].first
        } else {
            self.sites[site].second
        }
    }
}

/// Two neighbouring sites joined by one read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Join {
    /// Left site.
    pub left: usize,
    /// Right site.
    pub right: usize,
    /// True when the read saw the same allele at both.
    pub same: bool,
}

impl Join {
    /// True when the read tied the two sites against each other.
    pub fn opposite(&self) -> bool {
        !self.same
    }
}

/// The board after one read has been taken in.
#[derive(Clone, Debug)]
pub struct Step {
    /// Which read this tick added, `None` on the opening frame and the last.
    pub read: Option<usize>,
    /// Site pairs this read tied together.
    pub joins: Vec<Join>,
    /// True when the read disagreed with what earlier reads said.
    pub conflict: bool,
    /// Block per site, in site order; `None` where no read reaches.
    pub block: Vec<Option<usize>>,
    /// First-haplotype allele per site, in site order; `None` while unknown.
    pub alleles: Vec<Option<u8>>,
    /// How many blocks are on the board.
    pub blocks: usize,
    /// Conflicts seen so far.
    pub conflicts: usize,
}

impl Step {
    /// Sites this read covered, as `(from, to)`; `None` before the first read.
    pub fn span(&self, example: &Example) -> Option<(usize, usize)> {
        self.read.map(|index| {
            let read = &example.reads[index];
            (read.from, read.to)
        })
    }

    /// How many sites this block holds.
    pub fn width(&self, block: usize) -> usize {
        self.block
            .iter()
            .filter(|&&each| each == Some(block))
            .count()
    }

    /// First and last site of one block, `None` when it holds nothing.
    pub fn range(&self, block: usize) -> Option<(usize, usize)> {
        let mut span = None;
        for (site, each) in self.block.iter().enumerate() {
            if *each == Some(block) {
                span = match span {
                    None => Some((site, site)),
                    Some((first, _)) => Some((first, site)),
                };
            }
        }
        span
    }

    /// Sites that no read has reached yet.
    pub fn orphans(&self) -> usize {
        self.block.iter().filter(|each| each.is_none()).count()
    }
}

/// One run: the board after each read.
pub struct PhaseTrace {
    /// The example this run came from.
    pub example: &'static Example,
    /// `tick 0`, one per read, then a final frame repeating the last state.
    pub steps: Vec<Step>,
}

impl PhaseTrace {
    /// Number of ticks, `reads + 2`.
    pub fn timeline_len(&self) -> usize {
        self.steps.len()
    }

    /// Board at one tick, clamped to the last.
    pub fn step(&self, tick: usize) -> &Step {
        &self.steps[tick.min(self.steps.len() - 1)]
    }

    /// Read taken in at one tick, `None` outside `1..=reads`.
    pub fn read_at(&self, tick: usize) -> Option<usize> {
        self.step(tick).read
    }

    /// Haplotype this screen calls the first, as bases; `?` where unknown.
    pub fn haplotype(&self, tick: usize, copy: u8) -> String {
        let step = self.step(tick);
        self.example
            .sites
            .iter()
            .zip(&step.alleles)
            .map(|(site, allele)| match allele {
                Some(bit) => {
                    if *bit == copy {
                        site.first
                    } else {
                        site.second
                    }
                }
                None => '?',
            })
            .collect()
    }
}

/// Union-find with a parity bit: sites in one set are phased relative to each
/// other, and the bit says whether they carry the same allele.
struct Sets {
    parent: Vec<usize>,
    flip: Vec<bool>,
    reached: Vec<bool>,
}

impl Sets {
    fn new(sites: usize) -> Self {
        Sets {
            parent: (0..sites).collect(),
            flip: vec![false; sites],
            reached: vec![false; sites],
        }
    }

    /// Root of `site`, and whether it is flipped relative to that root.
    fn find(&mut self, site: usize) -> (usize, bool) {
        let mut parity = false;
        let mut node = site;
        while self.parent[node] != node {
            parity ^= self.flip[node];
            node = self.parent[node];
        }
        let root = node;
        let mut node = site;
        let mut prefix = false;
        while self.parent[node] != root {
            let next = self.parent[node];
            let edge = self.flip[node];
            self.parent[node] = root;
            self.flip[node] = parity ^ prefix;
            prefix ^= edge;
            node = next;
        }
        (root, parity)
    }

    /// Ties two sites. Returns false when they already disagreed.
    fn join(&mut self, left: usize, right: usize, same: bool) -> bool {
        let (root_left, flip_left) = self.find(left);
        let (root_right, flip_right) = self.find(right);
        let wanted = !same;
        if root_left == root_right {
            return (flip_left ^ flip_right) == wanted;
        }
        self.parent[root_right] = root_left;
        self.flip[root_right] = flip_left ^ flip_right ^ wanted;
        true
    }
}

/// Board right now, block ids renumbered left to right.
fn snapshot(
    sets: &mut Sets,
    alleles: &[Option<u8>],
    read: Option<usize>,
    joins: Vec<Join>,
    conflict: bool,
    conflicts: usize,
) -> Step {
    let sites = sets.parent.len();
    let mut ids: Vec<Option<usize>> = vec![None; sites];
    let mut block = vec![None; sites];
    let mut blocks = 0;
    for (site, each) in block.iter_mut().enumerate() {
        if !sets.reached[site] {
            continue;
        }
        let (root, _) = sets.find(site);
        let id = match ids[root] {
            Some(id) => id,
            None => {
                ids[root] = Some(blocks);
                blocks += 1;
                blocks - 1
            }
        };
        *each = Some(id);
    }
    let mut values = vec![None; sites];
    for (site, each) in block.iter().enumerate() {
        if each.is_some() {
            let (root, parity) = sets.find(site);
            values[site] = alleles[root].map(|allele| allele ^ u8::from(parity));
        }
    }
    Step {
        read,
        joins,
        conflict,
        block,
        alleles: values,
        blocks,
        conflicts,
    }
}

/// Runs one example, taking one read per tick.
pub fn trace(example: &'static Example) -> PhaseTrace {
    let sites = example.sites.len();
    let mut sets = Sets::new(sites);
    let mut alleles: Vec<Option<u8>> = vec![None; sites];
    let mut conflicts = 0;
    let mut steps = Vec::with_capacity(example.reads.len() + 2);
    steps.push(snapshot(&mut sets, &alleles, None, Vec::new(), false, 0));

    for (index, read) in example.reads.iter().enumerate() {
        let mut joins = Vec::new();
        let mut conflict = false;
        for each in &mut sets.reached[read.from..=read.to] {
            *each = true;
        }
        for offset in 1..read.bits.len() {
            let left = read.from + offset - 1;
            let right = read.from + offset;
            let same = read.bits[offset - 1] == read.bits[offset];
            if !sets.join(left, right, same) {
                conflict = true;
            }
            joins.push(Join { left, right, same });
        }
        if conflict {
            conflicts += 1;
        } else {
            let (root, parity) = sets.find(read.from);
            if alleles[root].is_none() {
                alleles[root] = Some(read.bits[0] ^ u8::from(parity));
            }
            for site in 0..sites {
                let (root, parity) = sets.find(site);
                if let Some(allele) = alleles[root] {
                    alleles[site] = Some(allele ^ u8::from(parity));
                }
            }
        }
        steps.push(snapshot(
            &mut sets,
            &alleles,
            Some(index),
            joins,
            conflict,
            conflicts,
        ));
    }

    let last = steps.last().cloned().expect("a run has an opening frame");
    steps.push(Step { read: None, ..last });
    PhaseTrace { example, steps }
}

/// The layout most of a chromosome never gets: sites close enough that a short
/// read spans two, with a gap in the middle that no read crosses.
pub static TWO_BLOCKS: Example = Example {
    id: "phase-two-blocks",
    zh: "两块，一处断开",
    en: "two blocks, one gap",
    question: "每个位点两份碱基，哪份来自同一条染色体？",
    sites: &[
        Site {
            pos: 120,
            first: 'A',
            second: 'G',
        },
        Site {
            pos: 240,
            first: 'A',
            second: 'G',
        },
        Site {
            pos: 360,
            first: 'A',
            second: 'G',
        },
        Site {
            pos: 480,
            first: 'A',
            second: 'G',
        },
        Site {
            pos: 600,
            first: 'A',
            second: 'G',
        },
        Site {
            pos: 720,
            first: 'A',
            second: 'G',
        },
        Site {
            pos: 840,
            first: 'A',
            second: 'G',
        },
    ],
    reads: &[
        Read {
            id: "R1",
            from: 0,
            to: 1,
            bits: &[0, 0],
        },
        Read {
            id: "R2",
            from: 1,
            to: 2,
            bits: &[0, 1],
        },
        Read {
            id: "R3",
            from: 2,
            to: 3,
            bits: &[1, 1],
        },
        Read {
            id: "R4",
            from: 3,
            to: 4,
            bits: &[1, 0],
        },
        Read {
            id: "R5",
            from: 5,
            to: 6,
            bits: &[0, 1],
        },
        Read {
            id: "R6",
            from: 1,
            to: 3,
            bits: &[1, 0, 0],
        },
        Read {
            id: "R7",
            from: 2,
            to: 3,
            bits: &[1, 0],
        },
    ],
};

/// The same chromosome read with long reads: everything joins into one block.
pub static LONG_READ: Example = Example {
    id: "phase-long-read",
    zh: "长读连成一块",
    en: "one block, long reads",
    question: "read 变长以后，能不能把整段连成一块？",
    sites: &[
        Site {
            pos: 100,
            first: 'A',
            second: 'G',
        },
        Site {
            pos: 200,
            first: 'A',
            second: 'G',
        },
        Site {
            pos: 300,
            first: 'A',
            second: 'G',
        },
        Site {
            pos: 400,
            first: 'A',
            second: 'G',
        },
        Site {
            pos: 500,
            first: 'A',
            second: 'G',
        },
        Site {
            pos: 600,
            first: 'A',
            second: 'G',
        },
    ],
    reads: &[
        Read {
            id: "L1",
            from: 0,
            to: 3,
            bits: &[0, 1, 1, 0],
        },
        Read {
            id: "L2",
            from: 2,
            to: 5,
            bits: &[1, 0, 1, 1],
        },
        Read {
            id: "L3",
            from: 3,
            to: 5,
            bits: &[1, 0, 0],
        },
    ],
};

/// Every worked example, in the order the screen cycles them.
pub static EXAMPLES: &[&Example] = &[&TWO_BLOCKS, &LONG_READ];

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
    fn every_read_fills_its_span() {
        for entry in EXAMPLES {
            for read in entry.reads {
                assert_eq!(
                    read.bits.len(),
                    entry.width(read),
                    "{} {} covers {} sites",
                    entry.id,
                    read.id,
                    entry.width(read)
                );
                assert!(read.from <= read.to);
                assert!(read.to < entry.sites.len());
            }
        }
    }

    #[test]
    fn positions_increase() {
        for entry in EXAMPLES {
            for pair in entry.sites.windows(2) {
                assert!(pair[0].pos < pair[1].pos, "{}", entry.id);
            }
        }
    }

    #[test]
    fn the_short_reads_leave_two_blocks() {
        let run = trace(example("phase-two-blocks"));
        let last = run.step(run.timeline_len() - 1);
        assert_eq!(last.blocks, 2, "{:?}", last.block);
        assert_eq!(last.width(0), 5);
        assert_eq!(last.width(1), 2);
        assert_eq!(last.orphans(), 0);
        assert_eq!(last.conflicts, 1);
    }

    #[test]
    fn the_first_copy_reads_back_the_sites() {
        let entry = example("phase-two-blocks");
        let run = trace(entry);
        let last = run.timeline_len() - 1;
        assert_eq!(run.haplotype(last, 0), "AAGGAAG");
        assert_eq!(run.haplotype(last, 1), "GGAAGGA");
    }

    #[test]
    fn the_long_reads_leave_one_block() {
        let entry = example("phase-long-read");
        let run = trace(entry);
        let last = run.step(run.timeline_len() - 1);
        assert_eq!(last.blocks, 1);
        assert_eq!(last.width(0), entry.sites.len());
        assert_eq!(last.conflicts, 0);
    }

    #[test]
    fn one_read_per_tick_plus_both_ends() {
        for entry in EXAMPLES {
            let run = trace(entry);
            assert_eq!(run.timeline_len(), entry.reads.len() + 2, "{}", entry.id);
            assert_eq!(run.step(0).blocks, 0);
            assert!(run.step(0).orphans() == entry.sites.len());
            assert!(run.read_at(0).is_none());
            assert!(run.read_at(entry.reads.len() + 1).is_none());
        }
    }

    #[test]
    fn blocks_only_grow_then_merge() {
        for entry in EXAMPLES {
            let run = trace(entry);
            let counts: Vec<usize> = (1..=entry.reads.len())
                .map(|tick| run.step(tick).blocks)
                .collect();
            for pair in counts.windows(2) {
                // One read either reaches new sites (at most one new block, on
                // its left end) or merges two blocks that were already there.
                assert!(pair[1] <= pair[0] + 1, "{} {:?}", entry.id, counts);
            }
        }
    }

    #[test]
    fn a_conflict_does_not_change_the_board() {
        let entry = example("phase-two-blocks");
        let run = trace(entry);
        let before = run.step(entry.reads.len() - 1);
        let after = run.step(entry.reads.len());
        assert!(after.conflict);
        assert_eq!(before.block, after.block);
        assert_eq!(before.alleles, after.alleles);
        assert_eq!(after.conflicts, before.conflicts + 1);
    }

    #[test]
    fn every_clean_read_matches_one_of_the_copies() {
        let entry = example("phase-two-blocks");
        let run = trace(entry);
        let last = run.timeline_len() - 1;
        let first = run.haplotype(last, 0);
        for (index, read) in entry.reads.iter().enumerate() {
            if run.step(index + 1).conflict {
                continue;
            }
            let agrees = read
                .bits
                .iter()
                .enumerate()
                .filter(|(offset, bit)| {
                    let site = read.from + offset;
                    entry.base(site, **bit) == first.as_bytes()[site] as char
                })
                .count();
            assert!(
                agrees == read.bits.len() || agrees == 0,
                "{} {} agrees at {agrees} of {}",
                entry.id,
                read.id,
                read.bits.len()
            );
        }
    }

    #[test]
    fn every_reached_site_is_resolved() {
        for entry in EXAMPLES {
            let run = trace(entry);
            let last = run.step(run.timeline_len() - 1);
            assert_eq!(last.orphans(), 0, "{}", entry.id);
            assert!(last.alleles.iter().all(Option::is_some), "{}", entry.id);
        }
    }
}
