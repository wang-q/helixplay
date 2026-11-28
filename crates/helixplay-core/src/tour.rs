//! The Manhattan tourist problem: the richest path across a weighted grid.
//!
//! A tourist walks from the top-left corner to the bottom-right one, moving
//! only east and south, and collects the weight of every street segment used.
//! The demo replays the longest-path recurrence vertex by vertex, then walks
//! the winning route back to the source. A largest-edge-first greedy route is
//! recorded too: it is the natural first guess and it is not always optimal.
//!
//! Reference: the Manhattan Tourist Problem in `LOPRESTI-L10`; the same grid
//! with diagonal `+1` edges is the LCS problem.

/// Where a vertex's score came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TourFrom {
    /// Source vertex, score zero.
    Start,
    /// From the vertex above, along a southbound street.
    Up,
    /// From the vertex to the left, along an eastbound street.
    Left,
}

/// One vertex, in fill order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TourStep {
    /// Grid row, `0` at the source.
    pub row: usize,
    /// Grid column, `0` at the source.
    pub col: usize,
    /// Best score reaching this vertex.
    pub value: i32,
    /// Which neighbour won.
    pub from: TourFrom,
    /// Score when arriving from above, `None` on the first row.
    pub up: Option<i32>,
    /// Score when arriving from the left, `None` on the first column.
    pub left: Option<i32>,
}

/// Everything the viewer needs to replay one grid.
#[derive(Clone, Debug)]
pub struct TourTrace {
    /// Number of vertex rows.
    pub rows: usize,
    /// Number of vertex columns.
    pub cols: usize,
    /// Eastbound edge weights, row-major with `cols - 1` entries per row.
    pub east: Vec<i32>,
    /// Southbound edge weights, row-major with `cols` entries per row.
    pub south: Vec<i32>,
    /// Vertices in fill order.
    pub steps: Vec<TourStep>,
    /// Final scores, row-major.
    table: Vec<i32>,
    /// Which neighbour each vertex used, row-major.
    froms: Vec<TourFrom>,
    /// Best route, from the sink back to the source.
    pub path: Vec<(usize, usize)>,
    /// Largest-edge-first route, from the source to the sink.
    pub greedy: Vec<(usize, usize)>,
    /// Score of the best route.
    pub best_score: i32,
    /// Score of the greedy route.
    pub greedy_score: i32,
}

/// Solves the tourist problem on a `rows` by `cols` vertex grid.
///
/// `east` holds `(rows) * (cols - 1)` weights and `south` holds
/// `(rows - 1) * cols`, both row-major. Ties at a vertex prefer the neighbour
/// above, matching the alignment recurrence; ties in the greedy walk prefer
/// the eastbound street.
pub fn tour(rows: usize, cols: usize, east: &[i32], south: &[i32]) -> TourTrace {
    assert!(rows > 0 && cols > 0, "the grid needs at least one vertex");
    assert_eq!(
        east.len(),
        rows * cols.saturating_sub(1),
        "east needs one weight per street"
    );
    assert_eq!(
        south.len(),
        rows.saturating_sub(1) * cols,
        "south needs one weight per street"
    );

    let mut table = vec![0i32; rows * cols];
    let mut froms = vec![TourFrom::Start; rows * cols];
    let mut steps = Vec::with_capacity(rows * cols);

    for row in 0..rows {
        for col in 0..cols {
            let index = row * cols + col;
            if row == 0 && col == 0 {
                steps.push(TourStep {
                    row,
                    col,
                    value: 0,
                    from: TourFrom::Start,
                    up: None,
                    left: None,
                });
                continue;
            }
            let up = (row > 0).then(|| {
                let edge = south[(row - 1) * cols + col];
                table[index - cols] + edge
            });
            let left = (col > 0).then(|| {
                let edge = east[row * (cols - 1) + (col - 1)];
                table[index - 1] + edge
            });
            let (value, from) = match (up, left) {
                (Some(up), Some(left)) => {
                    if up >= left {
                        (up, TourFrom::Up)
                    } else {
                        (left, TourFrom::Left)
                    }
                }
                (Some(up), None) => (up, TourFrom::Up),
                (None, Some(left)) => (left, TourFrom::Left),
                (None, None) => unreachable!("the source is handled above"),
            };
            table[index] = value;
            froms[index] = from;
            steps.push(TourStep {
                row,
                col,
                value,
                from,
                up,
                left,
            });
        }
    }

    let sink = (rows - 1, cols - 1);
    let mut path = vec![sink];
    let mut cell = sink;
    while froms[cell.0 * cols + cell.1] != TourFrom::Start {
        cell = match froms[cell.0 * cols + cell.1] {
            TourFrom::Up => (cell.0 - 1, cell.1),
            TourFrom::Left => (cell.0, cell.1 - 1),
            TourFrom::Start => break,
        };
        path.push(cell);
    }

    let greedy = greedy_route(rows, cols, east, south);
    let greedy_score = route_score(cols, east, south, &greedy);

    TourTrace {
        rows,
        cols,
        east: east.to_vec(),
        south: south.to_vec(),
        steps,
        table: table.clone(),
        froms,
        path,
        greedy,
        best_score: table[rows * cols - 1],
        greedy_score,
    }
}

/// Walks east/south, always taking the richer of the two streets ahead.
pub fn greedy_route(
    rows: usize,
    cols: usize,
    east: &[i32],
    south: &[i32],
) -> Vec<(usize, usize)> {
    let mut route = vec![(0, 0)];
    let (mut row, mut col) = (0, 0);
    while row + 1 < rows || col + 1 < cols {
        let go_east = if col + 1 >= cols {
            false
        } else if row + 1 >= rows {
            true
        } else {
            east[row * (cols - 1) + col] >= south[row * cols + col]
        };
        if go_east {
            col += 1;
        } else {
            row += 1;
        }
        route.push((row, col));
    }
    route
}

/// Total weight collected along a route.
fn route_score(
    cols: usize,
    east: &[i32],
    south: &[i32],
    route: &[(usize, usize)],
) -> i32 {
    let mut score = 0;
    for pair in route.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        if from.0 == to.0 {
            score += east[from.0 * (cols - 1) + from.1];
        } else {
            score += south[from.0 * cols + from.1];
        }
    }
    score
}

impl TourTrace {
    /// Number of vertices the fill phase visits.
    pub fn fill_steps(&self) -> usize {
        self.rows * self.cols
    }

    /// Total ticks: every vertex, then the route back to the source.
    pub fn timeline_len(&self) -> usize {
        self.fill_steps() + self.path.len()
    }

    /// Final score of a vertex.
    pub fn value(&self, row: usize, col: usize) -> i32 {
        self.table[row * self.cols + col]
    }

    /// Which neighbour a vertex used.
    pub fn from_of(&self, row: usize, col: usize) -> TourFrom {
        self.froms[row * self.cols + col]
    }

    /// Vertex filled by `step`, or `None` past the end.
    pub fn cell_of(&self, step: usize) -> Option<(usize, usize)> {
        self.steps.get(step).map(|step| (step.row, step.col))
    }

    /// Fill-order index of a vertex.
    pub fn step_of(&self, row: usize, col: usize) -> usize {
        row * self.cols + col
    }

    /// How many route cells are visible at `tick`, counted from the sink.
    ///
    /// The last fill step already shows every vertex, so the first route cell
    /// appears on the tick right after it.
    pub fn revealed_path(&self, tick: usize) -> &[(usize, usize)] {
        let shown = tick
            .saturating_add(1)
            .saturating_sub(self.fill_steps())
            .min(self.path.len());
        &self.path[..shown]
    }

    /// Route in walking order, source first.
    pub fn route(&self) -> Vec<(usize, usize)> {
        let mut route = self.path.clone();
        route.reverse();
        route
    }
}

/// A Manhattan-tourist grid: vertex count plus the two sets of street weights.
pub struct TourExample {
    /// Stable identifier used by `--example` and the CLI tools.
    pub id: &'static str,
    /// Chinese title.
    pub zh: &'static str,
    /// English title.
    pub en: &'static str,
    /// Vertex rows.
    pub rows: usize,
    /// Vertex columns.
    pub cols: usize,
    /// Eastbound weights, row-major.
    pub east: &'static [i32],
    /// Southbound weights, row-major.
    pub south: &'static [i32],
}

impl TourExample {
    /// Builds the trace for this example.
    pub fn trace(&self) -> TourTrace {
        tour(self.rows, self.cols, self.east, self.south)
    }
}

/// Manhattan-tourist grids. The first one is small enough to check by eye and
/// deliberately makes the greedy walk lose.
pub static EXAMPLES: &[TourExample] = &[
    TourExample {
        id: "tour-lecture",
        zh: "3×3 贪心 8 最优 10",
        en: "3×3, greedy 8 vs 10",
        rows: 3,
        cols: 3,
        east: &[8, 0, 5, 5, 0, 0],
        south: &[0, -6, 0, 0, 0, 0],
    },
    TourExample {
        id: "tour-wide",
        zh: "4×3 街道更多",
        en: "4×3, more streets",
        rows: 4,
        cols: 3,
        east: &[2, 1, 0, 3, 4, 0, 1, 1],
        south: &[1, 0, 2, 0, 5, 0, 2, 0, 1],
    },
];

/// Looks up a Manhattan-tourist example by identifier.
pub fn example(id: &str) -> Option<&'static TourExample> {
    EXAMPLES.iter().find(|entry| entry.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_example_has_a_better_route_than_greedy() {
        for entry in EXAMPLES {
            let trace = entry.trace();
            assert_eq!(
                trace.route().len(),
                entry.rows + entry.cols - 1,
                "{}",
                entry.id
            );
            assert!(
                trace.best_score >= trace.greedy_score,
                "{}: best {} < greedy {}",
                entry.id,
                trace.best_score,
                trace.greedy_score
            );
            assert!(trace.timeline_len() > 1, "{}", entry.id);
        }
        let lecture = example("tour-lecture").unwrap().trace();
        assert_eq!((lecture.best_score, lecture.greedy_score), (10, 8));
    }

    /// Three by three: the greedy 8 along the top row loses to the 10 that
    /// pays -6 to reach two 5s.
    fn lecture_grid() -> TourTrace {
        // East: row 0 [8, 0], row 1 [5, 5], row 2 [0, 0].
        // South: row 0 [0, -6, 0], row 1 [0, 0, 0].
        tour(3, 3, &[8, 0, 5, 5, 0, 0], &[0, -6, 0, 0, 0, 0])
    }

    #[test]
    fn the_source_is_the_only_zero() {
        let trace = lecture_grid();
        assert_eq!(trace.value(0, 0), 0);
        assert_eq!(trace.value(0, 1), 8);
        assert_eq!(trace.value(0, 2), 8);
        assert_eq!(trace.value(1, 0), 0);
        assert_eq!(trace.value(1, 1), 5);
        assert_eq!(trace.value(1, 2), 10);
        assert_eq!(trace.value(2, 2), 10);
        assert_eq!(trace.best_score, 10);
    }

    #[test]
    fn greedy_is_tempted_by_the_first_street() {
        let trace = lecture_grid();
        assert_eq!(trace.greedy, vec![(0, 0), (0, 1), (0, 2), (1, 2), (2, 2)]);
        assert_eq!(trace.greedy_score, 8);
        assert!(trace.greedy_score < trace.best_score);
    }

    #[test]
    fn the_route_runs_from_the_sink_back_to_the_source() {
        let trace = lecture_grid();
        assert_eq!(trace.path.first(), Some(&(2, 2)));
        assert_eq!(trace.path.last(), Some(&(0, 0)));
        assert_eq!(trace.route(), vec![(0, 0), (1, 0), (1, 1), (1, 2), (2, 2)]);
    }

    #[test]
    fn each_vertex_keeps_the_better_predecessor() {
        let trace = lecture_grid();
        for step in &trace.steps {
            let value = match (&step.up, &step.left) {
                (Some(up), Some(left)) => (*up).max(*left),
                (Some(up), None) => *up,
                (None, Some(left)) => *left,
                (None, None) => 0,
            };
            assert_eq!(step.value, value, "({}, {})", step.row, step.col);
        }
    }

    #[test]
    fn a_single_vertex_needs_no_route() {
        let trace = tour(1, 1, &[], &[]);
        // The fill is one tick; the route re-reveals that same vertex.
        assert_eq!(trace.timeline_len(), 2);
        assert_eq!(trace.revealed_path(0).len(), 0);
        assert_eq!(trace.revealed_path(1), [(0, 0)]);
        assert_eq!(trace.best_score, 0);
    }

    #[test]
    fn the_last_fill_tick_reveals_no_route_cell() {
        let trace = lecture_grid();
        let fill = trace.fill_steps();
        assert_eq!(trace.revealed_path(fill - 1).len(), 0);
        assert_eq!(trace.revealed_path(fill).len(), 1);
        assert_eq!(
            trace.revealed_path(trace.timeline_len() - 1).len(),
            trace.path.len()
        );
    }

    #[test]
    fn a_wider_grid_still_optimizes() {
        let trace = tour(
            4,
            3,
            &[2, 1, 0, 3, 4, 0, 1, 1],
            &[1, 0, 2, 0, 5, 0, 2, 0, 1],
        );
        assert_eq!(trace.best_score, 8);
        assert_eq!(trace.greedy_score, 6);
        assert_eq!(trace.route().len(), 4 + 3 - 1);
    }
}
