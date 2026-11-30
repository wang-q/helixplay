//! Karlin–Altschul: what one score is worth, given how big the library is.
//!
//! A local alignment's raw score means nothing on its own. Search a 4.6 Mb
//! genome and a 24-point hit is a rarity; search all of GenBank and the same
//! 24 points turn up by chance often enough to be no evidence at all. The
//! expected number of chance hits scoring at least `S` is
//!
//! ```text
//! E(S) = K · m · n · e^(−λ S)
//! ```
//!
//! where `m·n` is the search space — query length times library length — and
//! `λ` and `K` are constants of the scoring system, fixed once the matrix and
//! the gap costs are. BLASTN's defaults (`+1` for a match, `−3` for a
//! mismatch, gaps `5/2`) give 1.37 and 0.711.
//!
//! Nothing here aligns anything. `E` is a closed form, so the screen can hold
//! the score still and move one thing: the size of the library. Every bar moves
//! with it, by exactly the same factor — which is the whole lesson, and the
//! reason the picture is worth a dial instead of a paragraph.

/// Karlin–Altschul constants of one scoring system.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scores {
    /// Decay rate of the score distribution, per raw score point.
    pub lambda: f64,
    /// Scale of the search space, the constant in front of `m·n`.
    pub kappa: f64,
}

/// BLASTN's defaults: `+1` a match, `−3` a mismatch, gaps `5/2`.
///
/// These are the numbers a reader meets if they run `blastn` without touching
/// the scoring, and they are what the screen's panel prints.
pub const BLASTN: Scores = Scores {
    lambda: 1.37,
    kappa: 0.711,
};

/// The cut this screen calls significant: one chance hit in a thousand tries.
///
/// A convention, not a law — 1e-5 is used as often — but the formula does not
/// care which cut is drawn, and a screen has to draw one line.
pub const SIGNIFICANT: f64 = 1e-3;

/// Lowest score drawn, and the width of one column.
pub const FIRST_SCORE: f64 = 8.0;
pub const BIN: f64 = 2.0;

/// Columns drawn: scores `8..48`, two points each.
pub const COLUMNS: usize = 20;

/// One search: a query, a library, and the stretch of alignment that was found.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Params {
    /// Query length in bases, the `m` of the search space.
    pub query: u64,
    /// Total library length in bases, the `n` of the search space.
    pub database: f64,
    /// Length of the aligned stretch, in bases.
    pub aligned: u64,
    /// Identity of that stretch, `0..1`. Mismatches are what it does not cover.
    pub identity: f64,
    /// Scoring system the score and the constants come from.
    pub scores: Scores,
}

impl Params {
    /// Bases that match, and bases that do not.
    ///
    /// The score is derived rather than typed in: a stretch of sixty bases at
    /// 85% is 51 matches and 9 mismatches, which under `+1/−3` is 24 points.
    /// Keeping the arithmetic here means the panel can print the identity and
    /// the score side by side without either being a second guess.
    pub fn tally(&self) -> (u64, u64) {
        let matches =
            (self.aligned as f64 * self.identity.clamp(0.0, 1.0)).round() as u64;
        (matches, self.aligned.saturating_sub(matches))
    }

    /// Raw score of the aligned stretch: one point a match, three a mismatch.
    pub fn score(&self) -> f64 {
        let (matches, mismatches) = self.tally();
        matches as f64 - 3.0 * mismatches as f64
    }

    /// `m · n`, the number of places a chance hit could start.
    pub fn search_space(&self) -> f64 {
        self.query as f64 * self.database.max(1.0)
    }
}

/// The tail of the score distribution, read as expected chance hits.
///
/// `hits()` is one value per column: the number of hits scoring at least that
/// column's own score that chance alone would produce. The screen draws them as
/// bars on a log axis, and the bar's height *is* the E-value of that score —
/// not a density and not a cumulative sum the reader would have to do in their
/// head.
pub struct Tail {
    params: Params,
    hits: Vec<f64>,
}

/// A search the `E` key cycles through.
pub struct Example {
    /// Stable identifier for `--example`.
    pub id: &'static str,
    /// Chinese name for the picker.
    pub zh: &'static str,
    /// English name for the picker.
    pub en: &'static str,
    /// The search itself.
    pub params: Params,
}

/// Two stretches of alignment, both found in the same three-gigabase library.
///
/// The pair is the screen's second lesson. The first is the long, sloppy one:
/// sixty bases at 85% identity, nine mismatches, 24 points. The second is
/// twenty bases with every base the same — 100% identity, and only 20 points,
/// because twenty matches can only buy twenty points. Identity ranks the second
/// above the first; the expectation ranks it 250 times below. That is why this
/// screen exists.
pub static EXAMPLES: &[Example] = &[
    Example {
        id: "patch-60",
        zh: "60 bp · 85% 一致",
        en: "60 bp at 85%",
        params: Params {
            query: 300,
            database: 3.0e9,
            aligned: 60,
            identity: 0.85,
            scores: BLASTN,
        },
    },
    Example {
        id: "perfect-20",
        zh: "20 bp · 全对",
        en: "20 bp, all matching",
        params: Params {
            query: 300,
            database: 3.0e9,
            aligned: 20,
            identity: 1.0,
            scores: BLASTN,
        },
    },
];

/// Looks up a named search.
pub fn example(id: &str) -> Option<&'static Example> {
    EXAMPLES.iter().find(|entry| entry.id == id)
}

/// Looks up the parameters of a named search.
pub fn named(id: &str) -> Option<Params> {
    example(id).map(|entry| entry.params)
}

impl Tail {
    /// Reads the tail of `params`'s distribution off the closed form.
    pub fn build(params: Params) -> Self {
        let hits = (0..COLUMNS)
            .map(|column| expectation(&params, score_at(column)))
            .collect();
        Self { params, hits }
    }

    /// The search these bars came from.
    pub fn params(&self) -> Params {
        self.params
    }

    /// Score of the alignment that was found.
    pub fn score(&self) -> f64 {
        self.params.score()
    }

    /// Expected chance hits at or above `score`.
    pub fn expectation(&self, score: f64) -> f64 {
        expectation(&self.params, score)
    }

    /// Expected chance hits at or above the score that was found.
    pub fn observed(&self) -> f64 {
        self.expectation(self.score())
    }

    /// One value per column, highest score first.
    pub fn hits(&self) -> &[f64] {
        &self.hits
    }

    /// Columns drawn.
    pub fn columns(&self) -> usize {
        self.hits.len()
    }

    /// Whether the found score clears [`SIGNIFICANT`].
    pub fn passes(&self) -> bool {
        self.observed() <= SIGNIFICANT
    }

    /// The lowest whole score that clears [`SIGNIFICANT`] in this library.
    ///
    /// Rounded to a whole point, because that is how the reader compares it
    /// with the score they have: "this one needs 25, you have 24". The two
    /// loops settle the boundary rather than trusting `ceil`, which lands on
    /// the wrong side when the crossing falls a hair off a whole number.
    pub fn needed(&self) -> u32 {
        let params = &self.params;
        let exact = (params.scores.kappa * params.search_space() / SIGNIFICANT).ln()
            / params.scores.lambda;
        let mut score = exact.floor().max(0.0) as u32;
        while self.expectation(score as f64) > SIGNIFICANT {
            score += 1;
        }
        while score > 0 && self.expectation((score - 1) as f64) <= SIGNIFICANT {
            score -= 1;
        }
        score
    }
}

/// Score at the bottom of `column`, which is also the bar's label.
pub fn score_at(column: usize) -> f64 {
    FIRST_SCORE + BIN * column as f64
}

/// `K · m · n · e^(−λ S)`, the expected number of chance hits at or above `S`.
fn expectation(params: &Params, score: f64) -> f64 {
    params.scores.kappa * params.search_space() * (-params.scores.lambda * score).exp()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn patch() -> Tail {
        Tail::build(EXAMPLES[0].params)
    }

    /// The score is the tally, not a number typed into the example: sixty
    /// bases at 85% is 51 and 9, which is 24 points under `+1/−3`.
    #[test]
    fn the_score_is_the_mismatches_paid_for() {
        let params = EXAMPLES[0].params;
        assert_eq!(params.tally(), (51, 9));
        assert_eq!(params.score(), 24.0);
        assert_eq!(EXAMPLES[1].params.tally(), (20, 0));
        assert_eq!(EXAMPLES[1].params.score(), 20.0);
    }

    /// The one hard fact of the screen: ten times the library, ten times the
    /// expectation. Nothing else in the model moves.
    #[test]
    fn the_expectation_is_linear_in_the_library() {
        let small = Tail::build(Params {
            database: 3.0e6,
            ..EXAMPLES[0].params
        });
        let large = Tail::build(Params {
            database: 3.0e9,
            ..EXAMPLES[0].params
        });
        let ratio = large.observed() / small.observed();
        assert!((ratio - 1000.0).abs() < 1.0, "{ratio}");
    }

    /// Neighbouring bars differ by one bin's worth of decay, so the plot is a
    /// staircase whose steps are all the same size — that is what makes it
    /// readable as one line.
    #[test]
    fn every_column_falls_by_the_same_factor() {
        let tail = patch();
        let step = (BIN * tail.params().scores.lambda).exp();
        for pair in tail.hits().windows(2) {
            let ratio = pair[0] / pair[1];
            assert!((ratio - step).abs() < 1e-6, "{ratio} should be {step}");
        }
    }

    /// The two examples, read against each other: identity prefers the short
    /// perfect match, the expectation prefers the long sloppy one, and not by a
    /// little.
    #[test]
    fn the_perfect_short_match_is_the_weaker_evidence() {
        let long = Tail::build(EXAMPLES[0].params);
        let short = Tail::build(EXAMPLES[1].params);
        assert!(short.score() < long.score());
        assert!(short.observed() > long.observed() * 100.0);
        // 100% identity, and still about one chance hit: the lesson in a line.
        assert!(short.observed() > 0.1 && short.observed() < 1.0);
    }

    /// The same 24 points, read in a small library and in a huge one: it is
    /// evidence in the first and none in the second.
    #[test]
    fn the_same_score_drops_out_as_the_library_grows() {
        let mut small = Tail::build(Params {
            database: 1.0e6,
            ..EXAMPLES[0].params
        });
        assert!(small.passes());
        // 19 points is a hair short of the cut in a megabase: E(19) is 1.05e-3.
        assert_eq!(small.needed(), 20);
        small = Tail::build(Params {
            database: 1.0e12,
            ..EXAMPLES[0].params
        });
        assert!(!small.passes());
        assert!(small.observed() > 1.0);
        assert_eq!(small.needed(), 30);
    }

    /// The cut is a boundary, not a suggestion: `needed` clears it and the
    /// point below it does not.
    #[test]
    fn the_needed_score_is_the_first_that_clears_the_cut() {
        for database in [1.0e6, 3.0e8, 3.0e9, 1.0e11, 1.0e12] {
            let tail = Tail::build(Params {
                database,
                ..EXAMPLES[0].params
            });
            let needed = tail.needed();
            assert!(tail.expectation(needed as f64) <= SIGNIFICANT, "{needed}");
            assert!(
                tail.expectation(needed as f64 - 1.0) > SIGNIFICANT,
                "{} is not the first",
                needed
            );
        }
        let small = Tail::build(Params {
            database: 1.0e6,
            ..EXAMPLES[0].params
        });
        let large = Tail::build(Params {
            database: 1.0e12,
            ..EXAMPLES[0].params
        });
        assert!(large.needed() > small.needed());
    }

    /// Growing the library can only make the bar taller, never shorter.
    #[test]
    fn the_bars_never_fall_when_the_library_grows() {
        let small = Tail::build(Params {
            database: 1.0e7,
            ..EXAMPLES[0].params
        });
        let large = Tail::build(Params {
            database: 1.0e10,
            ..EXAMPLES[0].params
        });
        for (a, b) in small.hits().iter().zip(large.hits()) {
            assert!(b > a);
        }
    }

    #[test]
    fn a_name_reaches_its_search() {
        assert_eq!(named("patch-60"), Some(EXAMPLES[0].params));
        assert_eq!(named("perfect-20"), Some(EXAMPLES[1].params));
        assert_eq!(named("nothing"), None);
        // Scores sit on the axis the screen draws, or a bar would have no top.
        for entry in EXAMPLES {
            let score = entry.params.score();
            assert!(score >= FIRST_SCORE);
            assert!(score < FIRST_SCORE + BIN * COLUMNS as f64);
        }
    }

    /// `search_space` is the only place `m·n` appears, so a doubled query is
    /// the same as a doubled library.
    #[test]
    fn the_query_and_the_library_enter_as_a_product() {
        let base = EXAMPLES[0].params;
        let doubled = Tail::build(Params {
            query: base.query * 2,
            ..base
        });
        let wider = Tail::build(Params {
            database: base.database * 2.0,
            ..base
        });
        assert!((doubled.observed() - wider.observed()).abs() < 1e-15);
    }
}
