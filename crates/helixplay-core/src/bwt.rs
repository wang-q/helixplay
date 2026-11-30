//! Burrows–Wheeler: the index is the text, reordered.
//!
//! A k-mer index answers "where does this k-mer sit" by keeping a second copy
//! of the data, one entry per k-mer. The Burrows–Wheeler transform answers
//! "how many times does this pattern occur, and where" with no such table: the
//! text is written out as every rotation of itself, the rotations are sorted,
//! and the last column of that square is kept. Because sorting groups rows by
//! their opening letters, every prefix occupies a *contiguous band* of rows, so
//! counting occurrences is narrowing a band.
//!
//! The pattern is read right to left, one letter per step, and each letter
//! narrows the band by looking up how many of that letter sit above two row
//! indices in the last column (`Occ`). The original text is never compared
//! against, which is the whole point: the last column both reproduces the text
//! and serves as the step-back table, so the index and the data are one object.
//!
//! Timeline: one tick to show the text and the column, one tick per pattern
//! letter, and one to read out the answer — the last narrowing must not share
//! its tick with the count.

/// Appended to every text. Smaller than any residue, so sorting rotations of
/// `text + sentinel` sorts the suffixes of `text`.
pub const SENTINEL: u8 = b'$';

/// One text and the pattern it is searched for.
pub struct Example {
    /// Identifier used by `--example`.
    pub id: &'static str,
    /// Name in the subtitle.
    pub zh: &'static str,
    /// Name in the subtitle, English.
    pub en: &'static str,
    /// One sentence the dump prints: what the reader should find.
    pub question: &'static str,
    /// The text, without the sentinel.
    pub text: &'static str,
    /// What is looked up in it.
    pub pattern: &'static str,
}

/// The examples.
pub static EXAMPLES: &[Example] = &[
    Example {
        id: "bwt-gattaca",
        zh: "GATTACA 拼了两遍",
        en: "GATTACA twice",
        question: "这 12 个字母里 GATTA 出现两次，不逐位比原文怎么知道？",
        text: "GATTACAGATTA",
        pattern: "GATTA",
    },
    Example {
        id: "bwt-three-atg",
        zh: "三个 ATG",
        en: "Three ATGs",
        question: "三个 ATG 分散在 0、4、8 三处，为什么在矩阵里挨着？",
        text: "ATGCATGCATG",
        pattern: "ATG",
    },
];

/// Looks up an example by identifier.
pub fn example(id: &str) -> Option<&'static Example> {
    EXAMPLES.iter().find(|entry| entry.id == id)
}

/// The text plus its sorted rotations: everything a search needs.
pub struct Index {
    text: Vec<u8>,
    /// Sorted rotation starts, `sa[row]` is the text position row starts at.
    sa: Vec<usize>,
    /// Last column of the sorted square.
    last: Vec<u8>,
}

impl Index {
    /// Builds the index for `body`, appending the sentinel.
    pub fn build(body: &str) -> Index {
        let mut text: Vec<u8> = body.bytes().collect();
        text.push(SENTINEL);
        let n = text.len();
        let mut sa: Vec<usize> = (0..n).collect();
        // Comparing rotations in place keeps this honest for a text this size;
        // a suffix array would be the answer for megabytes, not for a demo.
        sa.sort_by(|&a, &b| {
            for step in 0..n {
                let left = text[(a + step) % n];
                let right = text[(b + step) % n];
                if left != right {
                    return left.cmp(&right);
                }
            }
            a.cmp(&b)
        });
        let last = sa.iter().map(|&start| text[(start + n - 1) % n]).collect();
        Index { text, sa, last }
    }

    /// Number of rows, sentinel included.
    pub fn len(&self) -> usize {
        self.text.len()
    }

    /// True when there is nothing but the sentinel.
    pub fn is_empty(&self) -> bool {
        self.len() <= 1
    }

    /// The text, sentinel included.
    pub fn text(&self) -> &[u8] {
        &self.text
    }

    /// The last column: the transform itself.
    pub fn last(&self) -> &[u8] {
        &self.last
    }

    /// Text position the rotation at `row` starts at.
    pub fn row(&self, row: usize) -> usize {
        self.sa[row]
    }

    /// Letter at `col` of the rotation on `row`.
    pub fn cell(&self, row: usize, col: usize) -> u8 {
        let n = self.text.len();
        self.text[(self.sa[row] + col) % n]
    }

    /// Row whose rotation starts at `position`.
    pub fn row_of(&self, position: usize) -> usize {
        self.sa
            .iter()
            .position(|&start| start == position)
            .expect("every position is a row")
    }

    /// How many `c` sit in the last column before row `upto`.
    pub fn occ(&self, c: u8, upto: usize) -> usize {
        self.last[..upto]
            .iter()
            .filter(|&&letter| letter == c)
            .count()
    }

    /// How many letters of the text sort before `c`; the `C` table of the
    /// backward search, computed on demand because the texts are tiny.
    pub fn below(&self, c: u8) -> usize {
        self.text.iter().filter(|&&letter| letter < c).count()
    }

    /// Backward search: the band of rows whose rotations start with `pattern`.
    pub fn search(&self, pattern: &str) -> Search {
        let pattern: Vec<u8> = pattern.bytes().collect();
        let mut band = (0, self.len());
        let mut steps = Vec::with_capacity(pattern.len());
        for &ch in pattern.iter().rev() {
            let below = self.below(ch);
            let lo = self.occ(ch, band.0);
            let hi = self.occ(ch, band.1);
            let to = (below + lo, below + hi);
            steps.push(Narrow {
                ch,
                from: band,
                to,
                below,
                lo,
                hi,
            });
            band = to;
        }
        // Rows are in lexicographic order, not in text order, so the band has
        // to be read as positions before it looks like an answer.
        let mut hits = self.sa[band.0..band.1].to_vec();
        hits.sort_unstable();
        Search {
            pattern,
            steps,
            hits,
        }
    }

    /// Direct scan: every start position where `pattern` matches. The slow
    /// answer, kept so the tests can check the fast one against it.
    pub fn scan(&self, pattern: &str) -> Vec<usize> {
        let needle = pattern.as_bytes();
        let body = &self.text[..self.text.len() - 1];
        let mut hits = Vec::new();
        if needle.is_empty() || needle.len() > body.len() {
            return hits;
        }
        for start in 0..=body.len() - needle.len() {
            if &body[start..start + needle.len()] == needle {
                hits.push(start);
            }
        }
        hits
    }

    /// Walks the last column back into the text, which is why the transform is
    /// its own index: nothing else is stored.
    pub fn reconstruct(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.len());
        // Row zero is the rotation that opens with the sentinel, so the walk
        // collects the text backwards from its last letter.
        let mut row = 0;
        for _ in 0..self.len() {
            let letter = self.last[row];
            out.push(letter);
            row = self.below(letter) + self.occ(letter, row);
        }
        out.reverse();
        // The walk closes the circle and may start anywhere; the sentinel marks
        // where the text itself begins.
        if out.first() == Some(&SENTINEL) {
            out.rotate_left(1);
        }
        out
    }
}

/// One letter of the pattern, and what it did to the band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Narrow {
    /// The pattern letter this step reads.
    pub ch: u8,
    /// Band before the step, `[top, bottom)`.
    pub from: (usize, usize),
    /// Band after it.
    pub to: (usize, usize),
    /// Rows above `from.0` that hold `ch` in the last column.
    pub lo: usize,
    /// Rows above `from.1` that hold `ch`.
    pub hi: usize,
    /// Rows that start with a letter smaller than `ch`; the band's new floor.
    pub below: usize,
}

/// A finished search: the letters, the narrowing, the hits.
pub struct Search {
    pattern: Vec<u8>,
    steps: Vec<Narrow>,
    hits: Vec<usize>,
}

impl Search {
    /// The pattern being searched for.
    pub fn pattern(&self) -> &[u8] {
        &self.pattern
    }

    /// One entry per pattern letter, read right to left.
    pub fn steps(&self) -> &[Narrow] {
        &self.steps
    }

    /// Start positions of every occurrence, ascending.
    pub fn hits(&self) -> &[usize] {
        &self.hits
    }

    /// How many times the pattern occurs.
    pub fn count(&self) -> usize {
        self.hits.len()
    }

    /// Replayable states: the opening frame, one per letter, then the answer.
    pub fn timeline_len(&self) -> usize {
        self.steps.len() + 2
    }

    /// Band shown at `tick`: the whole square until a letter is read, the final
    /// band from the last letter on.
    pub fn band(&self, tick: usize) -> (usize, usize) {
        let Some(first) = self.steps.first() else {
            return (0, 0);
        };
        match tick.checked_sub(1) {
            None => first.from,
            Some(index) => self.steps[index.min(self.steps.len() - 1)].to,
        }
    }

    /// Pattern letters consumed by `tick`.
    pub fn read(&self, tick: usize) -> usize {
        tick.min(self.steps.len())
    }

    /// Letter this tick reads, if it reads one.
    pub fn reading(&self, tick: usize) -> Option<u8> {
        tick.checked_sub(1)
            .and_then(|step| self.steps.get(step))
            .map(|step| step.ch)
    }

    /// True once every letter is read and the count may be shown.
    pub fn is_answered(&self, tick: usize) -> bool {
        tick > self.steps.len()
    }

    /// Rows the band holds at `tick`.
    pub fn width(&self, tick: usize) -> usize {
        let (top, bottom) = self.band(tick);
        bottom - top
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gattaca() -> Index {
        Index::build(EXAMPLES[0].text)
    }

    #[test]
    fn the_transform_is_the_last_column_of_the_sorted_rotations() {
        let index = gattaca();
        assert_eq!(index.last(), b"ATTCGGAA$TTAA");
        // Sorted, the rows open with the sentinel, then `A`, then `C`, `G`, `T`.
        let opening: Vec<u8> = (0..index.len()).map(|row| index.cell(row, 0)).collect();
        let mut sorted = opening.clone();
        sorted.sort();
        assert_eq!(opening, sorted, "rows are in order of their first letter");
        assert_eq!(opening[0], SENTINEL);
    }

    /// The teaching claim: counting costs no look at the original text. Every
    /// example is checked against the direct scan.
    #[test]
    fn the_index_finds_the_same_hits_as_a_direct_scan() {
        for case in EXAMPLES {
            let index = Index::build(case.text);
            for pattern in [case.pattern, "A", "GATTACA", "GG", "TTTAC"] {
                let fast = index.search(pattern);
                assert_eq!(
                    fast.hits(),
                    index.scan(pattern).as_slice(),
                    "{} / {}",
                    case.id,
                    pattern
                );
                let band = fast.band(fast.timeline_len() - 1);
                assert_eq!(fast.count(), band.1 - band.0, "the band is the count");
            }
        }
    }

    /// Overlapping occurrences are separate occurrences: this is a band, not a
    /// set of start positions.
    #[test]
    fn overlapping_occurrences_are_all_counted() {
        let index = Index::build("AAAA");
        assert_eq!(index.search("AA").hits(), &[0, 1, 2]);
        assert_eq!(index.search("AAA").hits(), &[0, 1]);
    }

    #[test]
    fn every_step_narrows_the_band_and_never_widens_it() {
        let index = gattaca();
        let search = index.search(EXAMPLES[0].pattern);
        let mut band = (0, index.len());
        let mut width = index.len();
        for step in search.steps() {
            assert_eq!(step.from, band, "each step starts where the last ended");
            // The band stays contiguous but moves in index space, so the test
            // is "never wider", not "inside the old range".
            assert!(step.to.1 - step.to.0 <= width, "a letter can only cut rows");
            band = step.to;
            width = band.1 - band.0;
        }
        assert_eq!(search.count(), band.1 - band.0);
        assert_eq!(search.hits(), &[0, 7]);
    }

    /// The last narrowing may not share its tick with the count.
    #[test]
    fn the_answer_gets_its_own_tick() {
        let search = gattaca().search(EXAMPLES[0].pattern);
        let letters = EXAMPLES[0].pattern.len();
        assert_eq!(search.timeline_len(), letters + 2);
        assert_eq!(search.read(letters), letters);
        assert!(!search.is_answered(letters));
        assert!(search.is_answered(letters + 1));
        assert_eq!(search.reading(0), None);
        assert_eq!(search.reading(letters), Some(b'G'));
        // The band at the last letter is the final answer, one tick early.
        assert_eq!(search.band(letters), search.band(letters + 1));
    }

    /// The last column alone rebuilds the text: index and data are one object.
    #[test]
    fn the_last_column_rebuilds_the_text() {
        for case in EXAMPLES {
            let index = Index::build(case.text);
            assert_eq!(index.reconstruct(), index.text(), "{}", case.id);
        }
    }
}
