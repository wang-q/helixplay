//! One price table per column instead of one for the whole sequence.
//!
//! Every table before this one is global: `matrix` reads it, `blosum` counts
//! it, `align` uses it, and all three assume a substitution costs the same
//! wherever it lands. A profile drops that assumption. The block on screen is
//! four globins aligned, eighteen columns wide; each column counts its own four
//! residues and turns those counts into its own prices. Replacing a residue in
//! a column that never saw anything else costs 2.32 bits; replacing it in a
//! column where all four rows differ costs 1.00, or nothing at all if the new
//! letter was already one of the four.
//!
//! The model is the emission half of a profile HMM: match states only. Insert
//! and delete states, and the training that sets transitions, are left out -
//! the screen has one thing to say, and it is about columns, not about paths
//! through a model.
//!
//! Prices are hundredths of a bit, held as integers: `log2(p / q)` with a +1
//! pseudocount over a uniform twenty-residue background. A frame's arithmetic
//! therefore adds up exactly, which a score printed from floating point would
//! not (`docs/LESSONS.md` §43).

/// Sequences in every example block.
pub const ROWS: usize = 4;

/// Queries scored side by side, one changed letter each.
pub const QUERIES: usize = 2;

/// Most votes a column can give one residue.
pub const MAX_VOTES: usize = ROWS;

/// Residues in the background: the twenty amino acids.
const ALPHABET: f64 = 20.0;

/// Count added to every residue in every column, so a letter the block never
/// saw scores badly instead of running to minus infinity.
const PSEUDOCOUNT: f64 = 1.0;

/// Score of a residue that `votes` of the four rows carry in one column, in
/// hundredths of a bit.
///
/// `p = (votes + 1) / (4 + 20)`, `q = 1 / 20`, score `= 100 · log2(p / q)`.
/// Five values come out: -26, 74, 132, 174, 206.
pub fn price(votes: usize) -> i32 {
    let total = ROWS as f64 + ALPHABET * PSEUDOCOUNT;
    let odds = (votes as f64 + PSEUDOCOUNT) / total / (1.0 / ALPHABET);
    (odds.log2() * 100.0).round() as i32
}

/// The five prices, for the legend under the card.
pub fn prices() -> [i32; MAX_VOTES + 1] {
    std::array::from_fn(price)
}

/// One query: the block's first row with a few letters replaced.
pub struct Query {
    /// Label under the row, e.g. `P13→A`, in the screen's own column numbers.
    pub tag: &'static str,
    /// Columns this query departs from the first row in, 0-based, with the
    /// letter it puts there.
    pub changes: &'static [(usize, char)],
}

/// Which block is on screen and which two queries it is scored against.
pub struct Example {
    /// `--example` id.
    pub id: &'static str,
    /// Name under the title, Chinese.
    pub zh: &'static str,
    /// Name under the title, English.
    pub en: &'static str,
    /// What the reader is asked before the model is built.
    pub question: &'static str,
    /// The same question in English.
    pub question_en: &'static str,
    /// The aligned block, one string per row, all the same length.
    pub rows: [&'static str; ROWS],
    /// Short names for the rows, in block order.
    pub names: [&'static str; ROWS],
    /// The two queries scored against the block.
    pub queries: [Query; QUERIES],
}

impl Example {
    /// Number of aligned columns.
    pub fn columns(&self) -> usize {
        self.rows[0].chars().count()
    }

    /// The letter in one cell.
    pub fn letter(&self, row: usize, column: usize) -> char {
        self.rows[row]
            .chars()
            .nth(column)
            .expect("every row is as long as the block")
    }

    /// How many of the four rows carry `letter` in `column`.
    pub fn votes(&self, column: usize, letter: char) -> usize {
        (0..ROWS)
            .filter(|row| self.letter(*row, column) == letter)
            .count()
    }

    /// The residues present in one column, most votes first, ties by letter.
    ///
    /// This is the column's own table: what it saw, and how often.
    pub fn residues(&self, column: usize) -> Vec<(char, usize)> {
        let mut found: Vec<(char, usize)> = Vec::with_capacity(ROWS);
        for row in 0..ROWS {
            let letter = self.letter(row, column);
            match found.iter_mut().find(|(seen, _)| *seen == letter) {
                Some((_, count)) => *count += 1,
                None => found.push((letter, 1)),
            }
        }
        found.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        found
    }

    /// The rows the card shows for one column: the residues the column holds,
    /// plus any query letter it does **not** hold (which is exactly the case
    /// the screen is about - the letter that scores negative). Zero-vote rows
    /// sort last, so a column's own residues stay at the top of the card.
    pub fn card_rows(&self, column: usize) -> Vec<(char, usize)> {
        let mut rows = self.residues(column);
        for query in 0..QUERIES {
            let letter = self.query_letter(query, column);
            if !rows.iter().any(|(seen, _)| *seen == letter) {
                rows.push((letter, 0));
            }
        }
        rows.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        rows
    }

    /// The letter one query carries in one column.
    pub fn query_letter(&self, query: usize, column: usize) -> char {
        self.queries[query]
            .changes
            .iter()
            .find(|(changed, _)| *changed == column)
            .map_or_else(|| self.letter(0, column), |(_, letter)| *letter)
    }

    /// What one query earns in one column, in hundredths of a bit.
    pub fn column_score(&self, query: usize, column: usize) -> i32 {
        price(self.votes(column, self.query_letter(query, column)))
    }

    /// What one query earns over the whole block, in hundredths of a bit.
    pub fn total(&self, query: usize) -> i32 {
        (0..self.columns())
            .map(|column| self.column_score(query, column))
            .sum()
    }

    /// What the first row scores against its own block, unchanged.
    ///
    /// Both queries are compared against this figure: every letter they change
    /// hands back some of it.
    pub fn reference_total(&self) -> i32 {
        (0..self.columns())
            .map(|column| price(self.votes(column, self.letter(0, column))))
            .sum()
    }

    /// The column where the two queries are furthest apart: the one that
    /// decides the bill. `None` when they score the same everywhere.
    pub fn deciding_column(&self) -> Option<usize> {
        let mut best: Option<(usize, i32)> = None;
        for column in 0..self.columns() {
            let apart =
                (self.column_score(0, column) - self.column_score(1, column)).abs();
            if apart > 0 && best.is_none_or(|(_, seen)| apart > seen) {
                best = Some((column, apart));
            }
        }
        best.map(|(column, _)| column)
    }

    /// Columns the query leaves as the first row has them.
    ///
    /// Both queries of an example keep the same number, which is the point:
    /// the same amount of change, a different bill.
    pub fn unchanged(&self, query: usize) -> usize {
        (0..self.columns())
            .filter(|column| {
                self.query_letter(query, *column) == self.letter(0, *column)
            })
            .count()
    }
}

/// Which part of the story a tick belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The block and the question, with no column counted yet.
    Ask,
    /// Building the model: one column per tick.
    Build,
    /// Scoring the queries: one column per tick.
    Score,
    /// The finished totals and what they say about the block.
    Report,
}

/// One replayable state: how much of the model is built, how far the queries
/// have been scored, and what they hold so far.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    /// Which part of the story this is.
    pub stage: Stage,
    /// Columns counted into the model.
    pub built: usize,
    /// Columns scored for the queries.
    pub scored: usize,
    /// Running total per query, in hundredths of a bit.
    pub totals: [i32; QUERIES],
}

/// The whole replay for one example.
pub struct Trace {
    /// The block and the queries being scored.
    pub example: &'static Example,
    /// One state per tick.
    pub steps: Vec<Step>,
}

impl Trace {
    /// Number of replayable states: the question, one tick per column to build
    /// the model, one per column to score the queries, then the report.
    pub fn timeline_len(&self) -> usize {
        2 * self.example.columns() + 2
    }

    /// The state at `tick`, clamped to the last one.
    pub fn step(&self, tick: usize) -> &Step {
        &self.steps[tick.min(self.steps.len() - 1)]
    }
}

/// Builds the model one column at a time, then scores both queries against it.
pub fn trace(example: &'static Example) -> Trace {
    let columns = example.columns();
    let none = [0; QUERIES];
    let mut steps = Vec::with_capacity(2 * columns + 2);
    steps.push(Step {
        stage: Stage::Ask,
        built: 0,
        scored: 0,
        totals: none,
    });

    for column in 0..columns {
        steps.push(Step {
            stage: Stage::Build,
            built: column + 1,
            scored: 0,
            totals: none,
        });
    }

    let mut totals = none;
    for column in 0..columns {
        for (slot, total) in totals.iter_mut().enumerate() {
            *total += example.column_score(slot, column);
        }
        steps.push(Step {
            stage: Stage::Score,
            built: columns,
            scored: column + 1,
            totals,
        });
    }

    steps.push(Step {
        stage: Stage::Report,
        built: columns,
        scored: columns,
        totals,
    });
    debug_assert_eq!(steps.len(), 2 * columns + 2);

    Trace { example, steps }
}

/// The block every screen opens on: four globins, eighteen columns, two
/// queries that both change one letter.
pub const GLOBIN: Example = Example {
    id: "profile-globin",
    zh: "球蛋白的 N 端螺旋",
    en: "four globins",
    question: "两条 query 都只改了一个字母，凭什么一条罚 2.32、一条一分不罚？",
    question_en: "both queries change one letter: why does one cost 2.32 and the other nothing?",
    rows: [
        "GGEALGRLLVVYPWTQRF",
        "GAEALERMFLSFPTTKTY",
        "GQDILIRLFKSHPETLEK",
        "GVDILVKFFTSTPAAQEF",
    ],
    names: ["HBB", "HBA", "MYG", "GLB5"],
    queries: [
        Query {
            tag: "P13→A",
            changes: &[(12, 'A')],
        },
        Query {
            tag: "W14→A",
            changes: &[(13, 'A')],
        },
    ],
};

/// The same block, two queries that both change two letters: one pair of
/// changes lands in columns that never saw anything else, the other in columns
/// where all four rows differ.
pub const FLAT: Example = Example {
    id: "profile-flat",
    zh: "两处都改，账不一样",
    en: "two changes each, two bills",
    question: "两条 query 都改成 16/18，凭什么一条掉 4.64、一条只掉 2.00？",
    question_en: "both keep 16 of 18, why does one lose 4.64 and the other 2.00?",
    rows: [
        "GGEALGRLLVVYPWTQRF",
        "GAEALERMFLSFPTTKTY",
        "GQDILIRLFKSHPETLEK",
        "GVDILVKFFTSTPAAQEF",
    ],
    names: ["HBB", "HBA", "MYG", "GLB5"],
    queries: [
        Query {
            tag: "L5→A P13→A",
            changes: &[(4, 'A'), (12, 'A')],
        },
        Query {
            tag: "G6→A V10→A",
            changes: &[(5, 'A'), (9, 'A')],
        },
    ],
};

/// Every block, in the order `E` cycles them.
pub const EXAMPLES: [&Example; 2] = [&GLOBIN, &FLAT];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_five_prices_are_the_ones_the_legend_prints() {
        assert_eq!(prices(), [-26, 74, 132, 174, 206]);
    }

    #[test]
    fn a_column_that_never_saw_the_letter_scores_negative() {
        assert_eq!(price(0), -26);
        assert!(price(0) < 0);
        assert!(price(4) > price(1), "four votes must beat one");
    }

    #[test]
    fn both_blocks_are_four_rows_of_eighteen() {
        for example in EXAMPLES {
            assert_eq!(example.columns(), 18, "{}", example.id);
            for row in example.rows {
                assert_eq!(row.chars().count(), 18, "{}", example.id);
            }
            assert_eq!(example.names.len(), ROWS);
        }
    }

    #[test]
    fn every_column_gives_exactly_four_votes() {
        for example in EXAMPLES {
            for column in 0..example.columns() {
                let total: usize = example
                    .residues(column)
                    .iter()
                    .map(|(_, votes)| votes)
                    .sum();
                assert_eq!(total, ROWS, "{} column {}", example.id, column + 1);
                assert!(example.residues(column).len() <= ROWS);
            }
        }
    }

    #[test]
    fn the_residues_come_out_most_votes_first() {
        // Column 13 (local) is `PPPP`: one residue, four votes.
        let fixed = GLOBIN.residues(12);
        assert_eq!(fixed, vec![('P', 4)]);
        // Column 2 is `GAQV`: four residues, one vote each, in letter order.
        let spread = GLOBIN.residues(1);
        assert_eq!(spread, vec![('A', 1), ('G', 1), ('Q', 1), ('V', 1)]);
    }

    #[test]
    fn the_block_has_columns_that_are_unanimous_and_columns_that_agree_on_nothing() {
        let unanimous: Vec<usize> = (0..GLOBIN.columns())
            .filter(|column| GLOBIN.residues(*column).len() == 1)
            .collect();
        let split: Vec<usize> = (0..GLOBIN.columns())
            .filter(|column| GLOBIN.residues(*column).len() == ROWS)
            .collect();
        // Both kinds have to be on screen, or the screen cannot make its point.
        assert_eq!(unanimous, vec![0, 4, 12]);
        assert_eq!(split, vec![1, 5, 9, 11, 13]);
    }

    #[test]
    fn the_first_row_scores_the_figure_the_screen_quotes() {
        // Hand-added column by column; the legend, the strip and the tests all
        // quote it, so it has to stay put.
        assert_eq!(GLOBIN.reference_total(), 2218);
        // One changed letter in a unanimous column, one in a column that
        // already held the new letter.
        assert_eq!(GLOBIN.total(0), 1986);
        assert_eq!(GLOBIN.total(1), 2218);
        assert_eq!(GLOBIN.unchanged(0), 17);
        assert_eq!(GLOBIN.unchanged(1), 17);
    }

    #[test]
    fn one_change_costs_two_thirty_two_in_a_unanimous_column() {
        // P48 sits in `PPPP`; A is not there at all.
        assert_eq!(GLOBIN.votes(12, 'A'), 0);
        assert_eq!(GLOBIN.column_score(0, 12), -26);
        assert_eq!(GLOBIN.total(0), 2218 - 232);
    }

    #[test]
    fn one_change_costs_nothing_where_the_letter_was_already_there() {
        // W49 sits in `WTEA`; A is one of the four.
        assert_eq!(GLOBIN.votes(13, 'A'), 1);
        assert_eq!(GLOBIN.column_score(1, 13), 74);
        assert_eq!(GLOBIN.total(1), 2218);
    }

    #[test]
    fn the_second_block_keeps_the_same_columns_and_pays_two_bills() {
        assert_eq!(FLAT.unchanged(0), 16);
        assert_eq!(FLAT.unchanged(1), 16);
        // Two unanimous columns: 2 × (206 - (-26)).
        assert_eq!(FLAT.total(0), FLAT.reference_total() - 2 * 232);
        // Two columns whose four rows all differ: 2 × (74 - (-26)).
        assert_eq!(FLAT.total(1), FLAT.reference_total() - 2 * 100);
    }

    #[test]
    fn the_card_shows_the_letter_the_column_never_saw() {
        // Column 13 is `PPPP`; the first query asks about `A`, which the card
        // therefore lists with no votes at all.
        assert_eq!(GLOBIN.card_rows(12), vec![('P', 4), ('A', 0)]);
        // Column 14 is `WTEA` with one vote each; both query letters are
        // already there, so nothing is added.
        assert_eq!(GLOBIN.card_rows(13).len(), 4);
        assert!(GLOBIN.card_rows(13).iter().all(|(_, votes)| *votes == 1));
    }

    #[test]
    fn the_card_never_needs_more_than_five_rows() {
        // The screen draws `ROWS + 1` rows: the four the block can hold, plus
        // one letter a query asks for that the column never saw. Both queries
        // of an example change different columns, so at most one of them can be
        // missing from any single column - this test holds the screen's row
        // budget to that fact.
        for example in EXAMPLES {
            for column in 0..example.columns() {
                let rows = example.card_rows(column);
                assert!(
                    rows.len() <= ROWS + 1,
                    "{} column {column} needs {} rows",
                    example.id,
                    rows.len()
                );
                assert!(rows.iter().any(|(_, votes)| *votes > 0));
            }
        }
        // Column 6 of the second block is the five-row case: `G E I V` with one
        // vote each, plus the `A` the second query asks for.
        let rows = FLAT.card_rows(5);
        assert_eq!(rows.len(), 5);
        assert_eq!(rows[4], ('A', 0));
    }

    #[test]
    fn the_column_that_decides_the_bill_is_where_the_queries_are_furthest_apart() {
        // Column 13 is `PPPP`: the first query changed it to `A` and loses 2.32
        // there; the second leaves `P` in place.
        assert_eq!(GLOBIN.deciding_column(), Some(12));
        // The second block has two such columns (5 and 13); the earlier wins.
        assert_eq!(FLAT.deciding_column(), Some(4));
    }

    #[test]
    fn a_query_differs_from_the_first_row_only_where_it_says() {
        for example in EXAMPLES {
            for (index, query) in example.queries.iter().enumerate() {
                let mut changed = Vec::new();
                for column in 0..example.columns() {
                    if example.query_letter(index, column) != example.letter(0, column) {
                        changed.push(column);
                    }
                }
                let declared: Vec<usize> =
                    query.changes.iter().map(|(column, _)| *column).collect();
                assert_eq!(changed, declared, "{} — {}", example.id, query.tag);
            }
        }
    }

    #[test]
    fn the_stages_come_in_order() {
        let run = trace(&GLOBIN);
        let columns = GLOBIN.columns();
        assert_eq!(run.timeline_len(), 2 * columns + 2);
        assert_eq!(run.timeline_len(), run.steps.len());
        assert_eq!(run.step(0).stage, Stage::Ask);
        assert_eq!(run.step(1).stage, Stage::Build);
        assert_eq!(run.step(columns).stage, Stage::Build);
        assert_eq!(run.step(columns).built, columns);
        assert_eq!(run.step(columns + 1).stage, Stage::Score);
        assert_eq!(run.step(2 * columns).stage, Stage::Score);
        assert_eq!(run.step(2 * columns).scored, columns);
        assert_eq!(run.step(2 * columns + 1).stage, Stage::Report);
    }

    #[test]
    fn the_totals_add_up_one_column_at_a_time() {
        let run = trace(&GLOBIN);
        let columns = GLOBIN.columns();
        for tick in (columns + 1)..=(2 * columns) {
            let before = run.step(tick - 1).totals;
            let after = run.step(tick).totals;
            for query in 0..QUERIES {
                assert_eq!(
                    after[query] - before[query],
                    GLOBIN.column_score(query, tick - columns - 1)
                );
            }
        }
        let last = run.step(run.timeline_len() - 1);
        for query in 0..QUERIES {
            assert_eq!(last.totals[query], GLOBIN.total(query));
        }
    }

    #[test]
    fn nothing_is_scored_before_the_model_is_built() {
        let run = trace(&GLOBIN);
        for tick in 0..=GLOBIN.columns() {
            assert_eq!(run.step(tick).totals, [0, 0]);
        }
    }
}
