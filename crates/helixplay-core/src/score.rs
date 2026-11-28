//! Scoring schemes for pairwise alignment.

/// Match, mismatch and gap values for the simple linear-gap scheme.
///
/// `gap` is added to a score, so it is expected to be negative; the demos use
/// whole-number scores to keep the on-screen arithmetic easy to follow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scoring {
    /// Score for two identical residues.
    pub hit: i32,
    /// Score for two different residues.
    pub miss: i32,
    /// Score for aligning a residue against a gap.
    pub gap: i32,
}

impl Scoring {
    /// Unit-cost edit distance written as a score: match `0`, mismatch `-1`,
    /// gap `-1`. Negate the result to read it as the number of edits, which is
    /// what the basics scenes show.
    pub fn edit() -> Self {
        Self {
            hit: 0,
            miss: -1,
            gap: -1,
        }
    }

    /// True for the unit-cost scheme, where the table holds costs, not scores.
    pub fn is_edit(self) -> bool {
        self == Self::edit()
    }

    /// Substitution score for one residue pair.
    pub fn pair(&self, a: u8, b: u8) -> i32 {
        if a == b { self.hit } else { self.miss }
    }

    /// Score of one aligned column, gaps included.
    pub fn column(&self, a: Option<u8>, b: Option<u8>) -> i32 {
        match (a, b) {
            (Some(a), Some(b)) => self.pair(a, b),
            _ => self.gap,
        }
    }
}

impl Default for Scoring {
    /// The textbook setting: `+1` match, `-1` mismatch, `-1` gap.
    fn default() -> Self {
        Self {
            hit: 1,
            miss: -1,
            gap: -1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Scoring;

    #[test]
    fn default_scheme_matches_the_textbook() {
        let s = Scoring::default();
        assert_eq!(s.pair(b'A', b'A'), 1);
        assert_eq!(s.pair(b'A', b'C'), -1);
        assert_eq!(s.column(Some(b'A'), None), -1);
        assert_eq!(s.column(None, None), -1);
    }

    #[test]
    fn edit_distance_is_the_unit_cost_scheme() {
        let s = Scoring::edit();
        assert_eq!(s.pair(b'A', b'A'), 0);
        assert_eq!(s.pair(b'A', b'C'), -1);
        assert_eq!(s.column(Some(b'G'), None), -1);
        assert!(s.is_edit());
        assert!(!Scoring::default().is_edit());
    }
}
