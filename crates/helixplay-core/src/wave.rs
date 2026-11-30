//! Wavefront alignment: the edit graph walked by edit count.
//!
//! The table screens fill row by row, so the work grows with `m * n`. This one
//! walks the same graph along a different axis: wave `d` holds only the cells
//! reachable after `d` edits, one furthest point per diagonal `k = x - y`. A
//! match costs nothing, so every point slides along its diagonal for free until
//! the next difference; that slide is the snake.
//!
//! Three moves reach a diagonal: a substitution stays on `k`, a deletion comes
//! from `k - 1`, an insertion from `k + 1`. Ties go to insert, then delete, then
//! substitution, which is the order `pgr`'s `forward_wave` uses (FastGA's
//! `align.c`). The walk stops at the first wave whose head is the far corner.

/// Longest wave count a demo will walk before giving up.
pub const MAX_WAVES: usize = 32;

/// One worked example: two short strands and the names shown in the gallery.
pub struct Example {
    /// Stable slug used by `--example`.
    pub id: &'static str,
    /// Chinese name.
    pub zh: &'static str,
    /// English name.
    pub en: &'static str,
    /// The strand along the horizontal axis.
    pub query: &'static str,
    /// The strand along the vertical axis.
    pub target: &'static str,
}

/// Every worked example, in gallery order.
pub const EXAMPLES: [Example; 1] = [Example {
    id: "wave-five",
    zh: "五处编辑",
    en: "five edits",
    query: "ACGTTGCAAGCTTAGG",
    target: "ACGTTTTGCAAGATCAG",
}];

/// Looks an example up by its slug.
pub fn example(id: &str) -> Option<&'static Example> {
    EXAMPLES.iter().find(|e| e.id == id)
}

impl Example {
    /// Walks this example into a replayable trace.
    pub fn trace(&self) -> Trace {
        Trace::new(self)
    }
}

/// Where a head entered its diagonal from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum From {
    /// The origin, before any edit.
    Start,
    /// One substitution, from the same diagonal.
    Substitute,
    /// One query base deleted, from diagonal `k - 1`.
    Delete,
    /// One target base inserted, from diagonal `k + 1`.
    Insert,
}

/// One furthest-reaching point: where the snake ended on diagonal `k`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Head {
    /// Diagonal, `x - y`.
    pub k: i32,
    /// Query coordinate after the snake, exclusive.
    pub x: u32,
    /// Target coordinate after the snake, exclusive.
    pub y: u32,
    /// Which move produced the point.
    pub from: From,
    /// Where the snake started, right after the move.
    pub entered: (u32, u32),
}

impl Head {
    /// Cells walked on this diagonal, matches plus the entering move.
    pub fn span(&self) -> u32 {
        self.x - self.entered.0
    }
}

/// Every head reachable after exactly `d` edits.
pub struct Wave {
    /// Edit count, the wave's index.
    pub d: usize,
    /// Heads in diagonal order, `-d` first.
    pub heads: Vec<Head>,
}

/// What one run of the optimal path does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    /// A run of matching bases along one diagonal.
    Snake,
    /// One base replaced by another, a single diagonal step.
    Substitute,
    /// One query base with nothing opposite it.
    Delete,
    /// One target base with nothing opposite it.
    Insert,
}

/// One straight run of the optimal path, either a snake or a single edit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Segment {
    /// Query and target coordinate the run starts at.
    pub from: (u32, u32),
    /// Query and target coordinate the run ends at.
    pub to: (u32, u32),
    /// What the run does.
    pub kind: Move,
}

impl Segment {
    /// True when the run pays an edit rather than matching.
    pub fn is_edit(&self) -> bool {
        self.kind != Move::Snake
    }

    /// Cells covered, counting a diagonal run once and an edit once.
    pub fn len(&self) -> u32 {
        (self.to.0 - self.from.0).max(self.to.1 - self.from.1)
    }

    /// True when the run covers no cell at all.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// What a tick is showing.
pub enum Stage {
    /// Wave `d` is on screen: the origin for zero, one edit per step after.
    Wave(usize),
    /// The walk is over and the path is drawn.
    Verdict,
}

/// A whole wavefront walk over one example.
pub struct Trace {
    query: Vec<u8>,
    target: Vec<u8>,
    waves: Vec<Wave>,
    path: Vec<Segment>,
    distance: usize,
}

impl Trace {
    /// Walks one example until a head reaches the far corner.
    pub fn new(spec: &Example) -> Self {
        let query = spec.query.as_bytes().to_vec();
        let target = spec.target.as_bytes().to_vec();
        let (m, n) = (query.len() as u32, target.len() as u32);

        let first = snake(&query, &target, 0, 0, 0);
        let mut heads = vec![Head {
            k: 0,
            x: first.0,
            y: first.1,
            from: From::Start,
            entered: (0, 0),
        }];
        let mut waves = vec![Wave {
            d: 0,
            heads: heads.clone(),
        }];
        let mut distance = 0;

        if first != (m, n) {
            for d in 1..=MAX_WAVES {
                let mut next = Vec::new();
                for k in -(d as i32)..=(d as i32) {
                    let Some((enter, from)) = step(&heads, k, m, n) else {
                        continue;
                    };
                    let (x, y) = snake(&query, &target, k, enter.0, enter.1);
                    next.push(Head {
                        k,
                        x,
                        y,
                        from,
                        entered: enter,
                    });
                }
                if next.is_empty() {
                    break;
                }
                let done = next.iter().any(|h| (h.x, h.y) == (m, n));
                waves.push(Wave {
                    d,
                    heads: next.clone(),
                });
                if done {
                    distance = d;
                    break;
                }
                heads = next;
            }
        }

        let mut trace = Trace {
            query,
            target,
            waves,
            path: Vec::new(),
            distance,
        };
        trace.path = trace.walk();
        trace
    }

    /// The strand along the horizontal axis.
    pub fn query(&self) -> &[u8] {
        &self.query
    }

    /// The strand along the vertical axis.
    pub fn target(&self) -> &[u8] {
        &self.target
    }

    /// Every wave, the origin first.
    pub fn waves(&self) -> &[Wave] {
        &self.waves
    }

    /// Wave `d`, if the walk got that far.
    pub fn wave(&self, d: usize) -> Option<&Wave> {
        self.waves.get(d)
    }

    /// Edits the walk paid, zero when the strands are identical.
    pub fn distance(&self) -> usize {
        self.distance
    }

    /// True once a head sits on the far corner.
    pub fn finished(&self) -> bool {
        let (m, n) = (self.query.len() as u32, self.target.len() as u32);
        self.waves
            .last()
            .is_some_and(|w| w.heads.iter().any(|h| (h.x, h.y) == (m, n)))
    }

    /// The optimal path, from the origin to the far corner.
    pub fn path(&self) -> &[Segment] {
        &self.path
    }

    /// Table cells a row-by-row fill would have touched.
    pub fn cells(&self) -> usize {
        (self.query.len() + 1) * (self.target.len() + 1)
    }

    /// Points seen after wave `d`: `(d + 1)²` when no head is clipped.
    pub fn points(&self, d: usize) -> usize {
        self.waves.iter().take(d + 1).map(|w| w.heads.len()).sum()
    }

    /// Ticks the screen needs: the origin, one per wave, then the verdict.
    pub fn timeline_len(&self) -> usize {
        self.waves.len() + 1
    }

    /// Which stage a tick falls in.
    pub fn stage_at(&self, tick: usize) -> Stage {
        let last = self.waves.len() - 1;
        if tick > last {
            Stage::Verdict
        } else {
            Stage::Wave(tick)
        }
    }

    /// Heads on screen at `tick`, empty once the walk is over.
    pub fn heads_at(&self, tick: usize) -> &[Head] {
        match self.stage_at(tick) {
            Stage::Wave(d) => &self.waves[d].heads,
            Stage::Verdict => &[],
        }
    }

    /// Wave index shown at `tick`, clamped to the last one.
    pub fn wave_at(&self, tick: usize) -> usize {
        tick.min(self.waves.len() - 1)
    }

    /// Points seen by `tick`, the origin's snake included.
    pub fn points_at(&self, tick: usize) -> usize {
        match self.stage_at(tick) {
            Stage::Wave(d) => self.points(d),
            Stage::Verdict => self.points(self.waves.len() - 1),
        }
    }

    /// True on the tick where the path is drawn.
    pub fn is_final(&self, tick: usize) -> bool {
        matches!(self.stage_at(tick), Stage::Verdict)
    }

    /// Walks the per-wave trace back from the far corner.
    fn walk(&self) -> Vec<Segment> {
        let mut out = Vec::new();
        let (m, n) = (self.query.len() as u32, self.target.len() as u32);
        if !self.finished() {
            return out;
        }
        let mut d = self.waves.len() - 1;
        let (mut x, mut y) = (m, n);
        while let Some(head) = self.waves[d].heads.iter().find(|h| (h.x, h.y) == (x, y))
        {
            let entered = head.entered;
            if entered != (x, y) {
                out.push(Segment {
                    from: entered,
                    to: (x, y),
                    kind: Move::Snake,
                });
            }
            let (px, py, kind) = match head.from {
                From::Start => break,
                From::Substitute => (entered.0 - 1, entered.1 - 1, Move::Substitute),
                From::Delete => (entered.0 - 1, entered.1, Move::Delete),
                From::Insert => (entered.0, entered.1 - 1, Move::Insert),
            };
            out.push(Segment {
                from: (px, py),
                to: entered,
                kind,
            });
            x = px;
            y = py;
            d -= 1;
        }
        out.reverse();
        out
    }
}

/// Picks the entering point for diagonal `k` from the previous wave.
///
/// Ties go to insert, then delete, then substitution: the same order the
/// reference implementation uses, so the traceback agrees with the screen.
fn step(heads: &[Head], k: i32, m: u32, n: u32) -> Option<((u32, u32), From)> {
    let mut best: Option<((u32, u32), From)> = None;
    let mut offer = |enter: (u32, u32), from: From| {
        if enter.0 > m || enter.1 > n {
            return;
        }
        if enter.0 as i32 - enter.1 as i32 != k {
            return;
        }
        let rank = enter.0 + enter.1;
        if best.is_none_or(|(current, _)| rank > current.0 + current.1) {
            best = Some((enter, from));
        }
    };
    if let Some(h) = at(heads, k - 1)
        && h.x < m
    {
        offer((h.x + 1, h.y), From::Delete);
    }
    if let Some(h) = at(heads, k + 1)
        && h.y < n
    {
        offer((h.x, h.y + 1), From::Insert);
    }
    if let Some(h) = at(heads, k)
        && h.x < m
        && h.y < n
    {
        offer((h.x + 1, h.y + 1), From::Substitute);
    }
    best
}

/// Finds the head on diagonal `k` in one wave.
fn at(heads: &[Head], k: i32) -> Option<&Head> {
    heads.iter().find(|h| h.k == k)
}

/// Slides along diagonal `k` while the two strands agree.
fn snake(q: &[u8], t: &[u8], k: i32, mut x: u32, mut y: u32) -> (u32, u32) {
    debug_assert_eq!(x as i32 - y as i32, k);
    while (x as usize) < q.len()
        && (y as usize) < t.len()
        && q[x as usize] == t[y as usize]
    {
        x += 1;
        y += 1;
    }
    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trace() -> Trace {
        Trace::new(&EXAMPLES[0])
    }

    #[test]
    fn examples_are_bilingual_and_short() {
        for e in &EXAMPLES {
            assert!(!e.id.is_empty());
            assert!(!e.zh.is_empty() && !e.en.is_empty());
            assert!(e.query.len() <= 24 && e.target.len() <= 24);
        }
        assert!(EXAMPLES.iter().any(|e| e.id == "wave-five"));
    }

    #[test]
    fn the_example_needs_five_waves() {
        assert_eq!(trace().distance(), 5);
        assert!(trace().finished());
    }

    #[test]
    fn each_wave_holds_two_d_plus_one_heads() {
        let trace = trace();
        for (d, wave) in trace.waves().iter().enumerate() {
            assert_eq!(wave.d, d);
            assert_eq!(wave.heads.len(), 2 * d + 1, "wave {d}");
            let first = wave.heads.first().unwrap().k;
            let last = wave.heads.last().unwrap().k;
            assert_eq!((first, last), (-(d as i32), d as i32));
        }
    }

    #[test]
    fn heads_stay_inside_the_grid() {
        let trace = trace();
        let (m, n) = (trace.query().len() as u32, trace.target().len() as u32);
        for wave in trace.waves() {
            for head in &wave.heads {
                assert!(head.x <= m && head.y <= n, "{head:?}");
                assert_eq!(head.x as i32 - head.y as i32, head.k);
                assert!(head.x >= head.entered.0 && head.y >= head.entered.1);
                assert!(head.entered.0 <= m && head.entered.1 <= n);
            }
        }
    }

    #[test]
    fn the_first_wave_starts_with_a_snake() {
        let trace = trace();
        let origin = &trace.waves()[0].heads;
        assert_eq!(origin.len(), 1);
        assert_eq!(origin[0].k, 0);
        assert_eq!(origin[0].from, From::Start);
        assert_eq!(origin[0].entered, (0, 0));
        assert_eq!((origin[0].x, origin[0].y), (5, 5));
    }

    #[test]
    fn the_last_wave_reaches_the_far_corner() {
        let trace = trace();
        let (m, n) = (trace.query().len() as u32, trace.target().len() as u32);
        let last = trace.waves().last().unwrap();
        let end = last.heads.iter().find(|h| (h.x, h.y) == (m, n)).unwrap();
        assert_eq!(end.k, m as i32 - n as i32);
    }

    #[test]
    fn points_follow_the_square_law() {
        let trace = trace();
        for d in 0..=trace.distance() {
            assert_eq!(trace.points(d), (d + 1) * (d + 1), "after wave {d}");
        }
        assert_eq!(trace.points_at(trace.timeline_len() - 1), 36);
    }

    #[test]
    fn the_path_costs_the_edit_distance() {
        let trace = trace();
        let edits = trace.path().iter().filter(|s| s.is_edit()).count();
        assert_eq!(edits, trace.distance());
        assert!(trace.path().iter().all(|s| !s.is_empty()));
    }

    #[test]
    fn the_path_runs_corner_to_corner() {
        let trace = trace();
        let (m, n) = (trace.query().len() as u32, trace.target().len() as u32);
        let path = trace.path();
        assert_eq!(path.first().unwrap().from, (0, 0));
        assert_eq!(path.last().unwrap().to, (m, n));
        for pair in path.windows(2) {
            assert_eq!(pair[0].to, pair[1].from);
        }
        for seg in path {
            let dx = seg.to.0 - seg.from.0;
            let dy = seg.to.1 - seg.from.1;
            assert!(dx == dy || dx + dy == 1, "{seg:?}");
        }
    }

    #[test]
    fn the_path_spells_the_alignment() {
        let trace = trace();
        let mut q = String::new();
        let mut t = String::new();
        for seg in trace.path() {
            let dx = (seg.to.0 - seg.from.0) as usize;
            let dy = (seg.to.1 - seg.from.1) as usize;
            let qs = &trace.query()[seg.from.0 as usize..seg.to.0 as usize];
            let ts = &trace.target()[seg.from.1 as usize..seg.to.1 as usize];
            match seg.kind {
                Move::Snake | Move::Substitute => {
                    assert_eq!(dx, dy);
                    q.push_str(std::str::from_utf8(qs).unwrap());
                    t.push_str(std::str::from_utf8(ts).unwrap());
                }
                Move::Delete => {
                    q.push(qs[0] as char);
                    t.push('-');
                }
                Move::Insert => {
                    q.push('-');
                    t.push(ts[0] as char);
                }
            }
        }
        assert_eq!(q.len(), t.len());
        assert_eq!(q.replace('-', ""), EXAMPLES[0].query);
        assert_eq!(t.replace('-', ""), EXAMPLES[0].target);
        let inserts = trace
            .path()
            .iter()
            .filter(|s| s.kind == Move::Insert)
            .count();
        let deletes = trace
            .path()
            .iter()
            .filter(|s| s.kind == Move::Delete)
            .count();
        assert_eq!(q.matches('-').count(), inserts);
        assert_eq!(t.matches('-').count(), deletes);
        assert!(inserts > 0 && deletes > 0);
    }

    #[test]
    fn the_timeline_ends_on_the_verdict() {
        let trace = trace();
        let len = trace.timeline_len();
        assert_eq!(len, trace.waves().len() + 1);
        assert!(matches!(trace.stage_at(0), Stage::Wave(0)));
        assert!(
            matches!(trace.stage_at(len - 2), Stage::Wave(d) if d == trace.distance())
        );
        assert!(matches!(trace.stage_at(len - 1), Stage::Verdict));
        assert!(trace.is_final(len - 1));
        assert!(trace.heads_at(len - 1).is_empty());
        assert_eq!(trace.points_at(len - 1), trace.points(trace.distance()));
    }

    #[test]
    fn the_table_is_much_bigger_than_the_walk() {
        let trace = trace();
        assert_eq!(trace.cells(), 17 * 18);
        assert!(trace.points(trace.distance()) * 8 < trace.cells());
    }

    #[test]
    fn every_head_has_a_reason() {
        let trace = trace();
        assert_eq!(trace.waves()[0].heads[0].from, From::Start);
        let seen: Vec<From> = trace
            .waves()
            .iter()
            .flat_map(|w| w.heads.iter().map(|h| h.from))
            .collect();
        assert!(seen.contains(&From::Substitute));
        assert!(seen.contains(&From::Delete));
        assert!(seen.contains(&From::Insert));
    }
}
