//! The coin-change problem: the fewest coins for every amount up to a target.
//!
//! This is the one-dimensional warm-up for the alignment table. Each amount
//! depends only on a handful of smaller amounts, so the replay is a line of
//! states instead of a grid — the smallest place to see "solve each
//! subproblem once, then read the answer off the last cell".
//!
//! Reference: the Change Problem in `LOPRESTI-L10`, solved by `DPChange`.
//! Greedy change is recorded alongside the optimum so the demo can show that
//! taking the largest coin first is not always best.

/// One amount's decision, in fill order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoinStep {
    /// Amount being solved, `1..=target`.
    pub amount: u32,
    /// Fewest coins for this amount; `u32::MAX` when it cannot be formed.
    pub best: u32,
    /// Every coin that fits, with the count it would produce.
    pub candidates: Vec<(u32, u32)>,
    /// Coin the recurrence picked; `0` when the amount is unreachable.
    pub coin: u32,
}

/// Everything the viewer needs to replay one coin-change run.
#[derive(Clone, Debug)]
pub struct CoinTrace {
    /// Coin values, in the order the caller supplied them.
    pub denominations: Vec<u32>,
    /// Amount to make change for.
    pub target: u32,
    /// Fewest coins for every amount `0..=target`; `u32::MAX` when impossible.
    pub best: Vec<u32>,
    /// Coin chosen for every amount `0..=target`; `0` for amount zero and for
    /// amounts that cannot be formed.
    pub choice: Vec<u32>,
    /// Decisions for amounts `1..=target`, in fill order.
    pub steps: Vec<CoinStep>,
    /// Coins the traceback hands back, largest decision first.
    pub path: Vec<u32>,
    /// Coins a largest-first greedy run would hand back; empty when it gets
    /// stuck.
    pub greedy: Vec<u32>,
}

/// Solves the coin-change problem for every amount up to `target`.
///
/// Denominations must be positive; duplicates are harmless. Ties are broken by
/// the order the caller supplied, so a fixed input always yields one trace.
/// Amounts that cannot be formed keep `u32::MAX` in `best` and `0` in `choice`.
pub fn change(denominations: &[u32], target: u32) -> CoinTrace {
    assert!(!denominations.is_empty(), "change needs at least one coin");
    assert!(
        denominations.iter().all(|coin| *coin > 0),
        "coin values must be positive"
    );
    let size = target as usize + 1;
    let mut best = vec![u32::MAX; size];
    let mut choice = vec![0u32; size];
    best[0] = 0;

    let mut steps = Vec::with_capacity(target as usize);
    for amount in 1..=target {
        let mut candidates = Vec::new();
        let mut picked = u32::MAX;
        let mut picked_coin = 0;
        for &coin in denominations {
            if coin > amount {
                continue;
            }
            let rest = best[(amount - coin) as usize];
            if rest == u32::MAX {
                continue;
            }
            let count = rest + 1;
            candidates.push((coin, count));
            // Strict `<` keeps the first denomination on a tie.
            if count < picked {
                picked = count;
                picked_coin = coin;
            }
        }
        best[amount as usize] = picked;
        choice[amount as usize] = picked_coin;
        steps.push(CoinStep {
            amount,
            best: picked,
            candidates,
            coin: picked_coin,
        });
    }

    let path = if best[target as usize] == u32::MAX {
        Vec::new()
    } else {
        let mut path = Vec::new();
        let mut left = target;
        while left > 0 {
            let coin = choice[left as usize];
            debug_assert!(coin > 0, "reachable amount needs a coin");
            path.push(coin);
            left -= coin;
        }
        path
    };

    CoinTrace {
        denominations: denominations.to_vec(),
        target,
        best,
        choice,
        steps,
        path,
        greedy: greedy_change(denominations, target),
    }
}

/// Largest-first change, the natural but not always optimal strategy.
///
/// Returns the coins it would hand back, or an empty vector when no coin fits.
pub fn greedy_change(denominations: &[u32], target: u32) -> Vec<u32> {
    let mut sorted: Vec<u32> = denominations.to_vec();
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    let mut left = target;
    let mut coins = Vec::new();
    while left > 0 {
        match sorted.iter().find(|coin| **coin <= left) {
            Some(&coin) => {
                coins.push(coin);
                left -= coin;
            }
            None => return Vec::new(),
        }
    }
    coins
}

impl CoinTrace {
    /// Number of states the fill phase has: amount 0 plus one per amount.
    pub fn fill_steps(&self) -> usize {
        self.target as usize + 1
    }

    /// Total replayable states: the fill, then the traceback.
    pub fn timeline_len(&self) -> usize {
        self.fill_steps() + self.path.len()
    }

    /// Fewest coins for `amount`, `None` when it cannot be formed.
    pub fn best_of(&self, amount: u32) -> Option<u32> {
        match self.best.get(amount as usize) {
            Some(&count) if count != u32::MAX => Some(count),
            _ => None,
        }
    }

    /// Number of coins the traceback has revealed by `tick`.
    pub fn revealed_count(&self, tick: usize) -> usize {
        (tick + 1)
            .saturating_sub(self.fill_steps())
            .min(self.path.len())
    }

    /// Amount still to be paid after the revealed traceback coins.
    pub fn remaining(&self, tick: usize) -> u32 {
        let paid = self
            .path
            .iter()
            .take(self.revealed_count(tick))
            .sum::<u32>();
        self.target.saturating_sub(paid)
    }

    /// Coins the greedy run spends; useful for the HUD comparison.
    pub fn greedy_count(&self) -> Option<u32> {
        if self.greedy.is_empty() && self.target > 0 {
            None
        } else {
            Some(self.greedy.len() as u32)
        }
    }
}

/// A coin-change example: denominations and the amount to make.
pub struct CoinExample {
    /// Stable identifier used by `--example` and the CLI tools.
    pub id: &'static str,
    /// Chinese title.
    pub zh: &'static str,
    /// English title.
    pub en: &'static str,
    /// Coin values.
    pub denominations: &'static [u32],
    /// Amount to make change for.
    pub target: u32,
}

impl CoinExample {
    /// Builds the trace for this example.
    pub fn trace(&self) -> CoinTrace {
        change(self.denominations, self.target)
    }
}

/// Coin-change examples: the first two are the lecture's own amounts, the
/// third is the classic case where largest-first greedy spends an extra coin.
pub static EXAMPLES: &[CoinExample] = &[
    CoinExample {
        id: "change-coins",
        zh: "1/3/5 凑 10",
        en: "1/3/5 to 10",
        denominations: &[1, 3, 5],
        target: 10,
    },
    CoinExample {
        id: "change-seven",
        zh: "1/3/7 凑 9",
        en: "1/3/7 to 9",
        denominations: &[1, 3, 7],
        target: 9,
    },
    CoinExample {
        id: "change-greedy",
        zh: "1/3/4 凑 6（贪心非最优）",
        en: "1/3/4 to 6, greedy not optimal",
        denominations: &[1, 3, 4],
        target: 6,
    },
];

/// Looks up a coin-change example by identifier.
pub fn example(id: &str) -> Option<&'static CoinExample> {
    EXAMPLES.iter().find(|entry| entry.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_example_pays_exactly_its_target() {
        for entry in EXAMPLES {
            let trace = entry.trace();
            assert_eq!(trace.path.iter().sum::<u32>(), entry.target, "{}", entry.id);
            assert_eq!(
                trace.path.len() as u32,
                trace.best_of(entry.target).unwrap(),
                "{}",
                entry.id
            );
            assert!(trace.timeline_len() > 1, "{}", entry.id);
        }
        assert_eq!(
            example("change-coins").unwrap().trace().best_of(10),
            Some(2)
        );
        assert_eq!(
            example("change-greedy").unwrap().trace().greedy_count(),
            Some(3)
        );
    }

    #[test]
    fn ten_cents_with_one_three_five_takes_two_coins() {
        let trace = change(&[1, 3, 5], 10);
        assert_eq!(trace.best_of(10), Some(2));
        assert_eq!(trace.path, vec![5, 5]);
        assert_eq!(trace.best_of(0), Some(0));
        // The lecture's own progression: 1, 2, 1, 2, 1, 2, 3, 2, 3, 2.
        let counts: Vec<u32> = (1..=10).map(|m| trace.best_of(m).unwrap()).collect();
        assert_eq!(counts, vec![1, 2, 1, 2, 1, 2, 3, 2, 3, 2]);
    }

    #[test]
    fn every_step_is_the_minimum_of_its_candidates() {
        let trace = change(&[1, 3, 7], 9);
        for step in &trace.steps {
            let minimum = step
                .candidates
                .iter()
                .map(|(_, count)| *count)
                .min()
                .unwrap();
            assert_eq!(step.best, minimum, "amount {}", step.amount);
            assert!(step.candidates.iter().any(|(coin, _)| *coin == step.coin));
        }
    }

    #[test]
    fn the_traceback_adds_up_to_the_target() {
        for (coins, target) in [
            (vec![1, 3, 5], 10),
            (vec![1, 3, 7], 9),
            (vec![1, 3, 4], 6),
            (vec![2, 5], 12),
        ] {
            let trace = change(&coins, target);
            assert_eq!(trace.path.iter().sum::<u32>(), target, "{coins:?}");
            assert_eq!(
                trace.path.len() as u32,
                trace.best_of(target).unwrap(),
                "{coins:?}"
            );
        }
    }

    /// The classic counter-example: 4 + 1 + 1 is greedy, 3 + 3 is optimal.
    #[test]
    fn greedy_loses_to_the_optimum() {
        let trace = change(&[1, 3, 4], 6);
        assert_eq!(trace.best_of(6), Some(2));
        assert_eq!(trace.path, vec![3, 3]);
        assert_eq!(trace.greedy, vec![4, 1, 1]);
        assert_eq!(trace.greedy_count(), Some(3));
    }

    #[test]
    fn an_unreachable_amount_stays_unreachable() {
        let trace = change(&[2, 5], 3);
        assert_eq!(trace.best_of(3), None);
        assert!(trace.path.is_empty());
        assert_eq!(trace.choice[3], 0);
        // Every step is still recorded, with no candidates.
        assert_eq!(trace.steps.len(), 3);
        assert!(trace.steps[2].candidates.is_empty());
    }

    #[test]
    fn zero_target_is_a_single_state() {
        let trace = change(&[1, 3, 5], 0);
        assert_eq!(trace.timeline_len(), 1);
        assert_eq!(trace.revealed_count(0), 0);
        assert_eq!(trace.remaining(0), 0);
    }

    #[test]
    fn the_last_fill_tick_reveals_no_coin_yet() {
        let trace = change(&[1, 3, 5], 10);
        let fill = trace.fill_steps();
        assert_eq!(trace.revealed_count(fill - 1), 0);
        assert_eq!(trace.revealed_count(fill), 1);
        assert_eq!(trace.revealed_count(trace.timeline_len() - 1), 2);
        assert_eq!(trace.remaining(trace.timeline_len() - 1), 0);
    }
}
