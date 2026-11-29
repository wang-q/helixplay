//! k-means clustering: place k centres, assign, recentre, repeat.
//!
//! Lloyd's algorithm is the only loop in the project that stops when nothing
//! moves. Every other scene fills a table or walks a fixed number of steps, so
//! the replay ends here on the assignment that re-assigned no point: the frame
//! the reader is meant to look at is the one where the picture does not change.
//!
//! The recording is one action per tick. Tick 0 places the centres and assigns
//! nothing; after that an [`Action::Assign`] is always followed by a
//! [`Action::Recenter`], and the last action is the assign that found every
//! point already in its cluster.

/// A point in the expression plane.
///
/// Coordinates are expression levels in the lecture's `0..5` range, one axis
/// per condition. They are `f64` because a centre is a mean and rarely lands on
/// a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    /// Expression in the first condition.
    pub x: f64,
    /// Expression in the second condition.
    pub y: f64,
}

impl Point {
    /// A point at `(x, y)`.
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// Squared euclidean distance; squared because the objective squares it
    /// anyway and a square root would only cost a rounding.
    pub fn squared_distance(self, other: Point) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        dx * dx + dy * dy
    }

    /// True when the two are the same centre to within a rounding.
    pub fn same(self, other: Point) -> bool {
        self.squared_distance(other) < 1.0e-12
    }

    /// The mean of `points`, or `self` when there is nothing to average.
    ///
    /// The fallback is what keeps an emptied cluster's centre where it was
    /// instead of sending it to the origin: a centre with no members has no
    /// mean, and moving it would drag the next assignment even further away.
    pub fn mean_of(points: &[Point], fallback: Point) -> Point {
        if points.is_empty() {
            return fallback;
        }
        let count = points.len() as f64;
        let x = points.iter().map(|point| point.x).sum::<f64>() / count;
        let y = points.iter().map(|point| point.y).sum::<f64>() / count;
        Point::new(x, y)
    }
}

/// What one tick of the loop does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Centres placed, nothing assigned yet.
    Seed,
    /// Every point joined its nearest centre.
    Assign,
    /// Every centre moved to the mean of its members.
    Recenter,
}

impl Action {
    /// Short name, for the offline tool's log.
    pub fn label(self) -> &'static str {
        match self {
            Action::Seed => "seed",
            Action::Assign => "assign",
            Action::Recenter => "recentre",
        }
    }
}

/// The state after one action: what the screen draws for that tick.
#[derive(Clone, Debug)]
pub struct Step {
    /// The action that produced this state.
    pub action: Action,
    /// Centre positions after the action.
    pub centers: Vec<Point>,
    /// Cluster of each point; `None` until the first assignment.
    pub assignment: Vec<Option<usize>>,
    /// Sum of squared distances to the nearest centre.
    pub distortion: f64,
    /// Points that changed cluster on this tick.
    ///
    /// Only an assignment can move a point, so this is `0` on every other
    /// action; `0` after an assignment is the convergence test.
    pub moved: usize,
}

impl Step {
    /// Members of cluster `index`, in input order.
    pub fn members(&self, points: &[Point], index: usize) -> Vec<Point> {
        self.assignment
            .iter()
            .zip(points)
            .filter(|(cluster, _)| **cluster == Some(index))
            .map(|(_, point)| *point)
            .collect()
    }

    /// Number of points in each cluster.
    pub fn sizes(&self) -> Vec<usize> {
        let clusters = self.centers.len();
        let mut sizes = vec![0; clusters];
        for cluster in self.assignment.iter().flatten() {
            sizes[*cluster] += 1;
        }
        sizes
    }
}

/// A full replay: the points, and every state the loop passed through.
#[derive(Clone, Debug)]
pub struct ClusterTrace {
    points: Vec<Point>,
    steps: Vec<Step>,
}

impl ClusterTrace {
    /// The points being clustered.
    pub fn points(&self) -> &[Point] {
        &self.points
    }

    /// Every recorded state, `steps()[0]` being the seeding.
    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    /// State shown at `tick`; ticks past the end clamp to the last state.
    pub fn state_at(&self, tick: usize) -> &Step {
        let last = self.steps.len().saturating_sub(1);
        &self.steps[tick.min(last)]
    }

    /// The action taken at `tick`, `None` at tick 0 (which is the seeding).
    pub fn step_at(&self, tick: usize) -> Option<&Step> {
        if tick == 0 {
            return None;
        }
        self.steps.get(tick)
    }

    /// Number of ticks in the replay: one per action.
    pub fn timeline_len(&self) -> usize {
        self.steps.len()
    }

    /// Assignments performed, counting the one that found nothing to move.
    pub fn assignments(&self) -> usize {
        self.steps
            .iter()
            .filter(|step| step.action == Action::Assign)
            .count()
    }

    /// Rearrangements of the centres, i.e. the loop's iterations.
    pub fn iterations(&self) -> usize {
        self.iterations_at(self.steps.len().saturating_sub(1))
    }

    /// Iterations completed by `tick`.
    pub fn iterations_at(&self, tick: usize) -> usize {
        self.steps
            .iter()
            .take(tick + 1)
            .filter(|step| step.action == Action::Recenter)
            .count()
    }

    /// True when the replay ends because no point changed cluster.
    pub fn converged(&self) -> bool {
        self.steps
            .last()
            .is_some_and(|step| step.action == Action::Assign && step.moved == 0)
    }

    /// Number of clusters, read off the last state.
    pub fn k(&self) -> usize {
        self.steps.first().map_or(0, |step| step.centers.len())
    }
}

/// A point set the screen offers.
pub struct ClusterExample {
    /// Stable id for `--example` and the offline tool.
    pub id: &'static str,
    /// Name in Chinese.
    pub zh: &'static str,
    /// Name in English.
    pub en: &'static str,
    /// The points, in the order the seeding rule walks them.
    pub points: &'static [(f64, f64)],
}

/// The `k` values `M` cycles through, in the order it presses them.
///
/// Three first, because that is how many groups the data actually has; then
/// two, which forces two of them together; then four, which splits one. The
/// wrong answers are more instructive than the right one, so they follow it.
pub const KS: [usize; 3] = [3, 2, 4];

impl ClusterExample {
    /// Runs Lloyd's algorithm on the example with `k` clusters.
    ///
    /// The seeding takes every `n/k`-th point as a centre, which is the
    /// "arbitrarily assign k centres" line of the pseudocode made repeatable:
    /// same points, same order, same starting picture every time.
    pub fn trace(&self, k: usize) -> ClusterTrace {
        let points: Vec<Point> =
            self.points.iter().map(|&(x, y)| Point::new(x, y)).collect();
        let k = k.clamp(1, points.len());
        let mut centers: Vec<Point> = (0..k)
            .map(|index| points[index * points.len() / k])
            .collect();

        let mut steps = vec![Step {
            action: Action::Seed,
            distortion: distortion(&points, &centers, &clustered(&points, &centers)),
            assignment: vec![None; points.len()],
            centers: centers.clone(),
            moved: 0,
        }];

        let mut previous: Vec<usize> = Vec::new();
        loop {
            let assignment = clustered(&points, &centers);
            // With no previous assignment every point is new to its cluster;
            // otherwise the count of changed labels is the progress measure.
            let moved = if previous.is_empty() {
                points.len()
            } else {
                assignment
                    .iter()
                    .zip(&previous)
                    .filter(|(now, before)| now != before)
                    .count()
            };
            steps.push(Step {
                action: Action::Assign,
                distortion: distortion(&points, &centers, &assignment),
                assignment: assignment.iter().copied().map(Some).collect(),
                centers: centers.clone(),
                moved,
            });
            if moved == 0 {
                break;
            }
            previous = assignment;

            let mut next = Vec::with_capacity(k);
            for (index, centre) in centers.iter().enumerate() {
                let members: Vec<Point> = points
                    .iter()
                    .zip(&previous)
                    .filter(|(_, cluster)| **cluster == index)
                    .map(|(point, _)| *point)
                    .collect();
                next.push(Point::mean_of(&members, *centre));
            }
            centers = next;
            // The members are the ones the last assignment picked; the error
            // is measured against the centres they have just been given.
            steps.push(Step {
                action: Action::Recenter,
                distortion: distortion(&points, &centers, &previous),
                assignment: previous.iter().copied().map(Some).collect(),
                centers: centers.clone(),
                moved: 0,
            });
        }

        ClusterTrace { points, steps }
    }
}

/// Index of the nearest centre. Ties go to the lower index, so the same input
/// always produces the same replay.
fn nearest(point: Point, centers: &[Point]) -> usize {
    let mut best = 0;
    let mut best_distance = f64::INFINITY;
    for (index, center) in centers.iter().enumerate() {
        let distance = point.squared_distance(*center);
        if distance < best_distance {
            best_distance = distance;
            best = index;
        }
    }
    best
}

/// Nearest centre for every point.
fn clustered(points: &[Point], centers: &[Point]) -> Vec<usize> {
    points
        .iter()
        .map(|point| nearest(*point, centers))
        .collect()
}

/// Sum of squared distances from each point to the centre it joined.
fn distortion(points: &[Point], centers: &[Point], assignment: &[usize]) -> f64 {
    points
        .iter()
        .zip(assignment)
        .map(|(point, cluster)| point.squared_distance(centers[*cluster]))
        .sum()
}

/// The point sets the screen offers, in the order `E` walks them.
///
/// All three sit in the lecture's `0..5` square. The first is a band rather
/// than blobs on purpose: a band has no obvious answer, so the loop has to run
/// several times and the reader can watch a centre travel. The other two are
/// the same three blobs with different seedings — the gentle case and the one
/// where Lloyd's local optimum is plain to see.
pub static EXAMPLES: &[ClusterExample] = &[
    ClusterExample {
        id: "cluster-chain",
        zh: "斜带 · 要挪好几步",
        en: "A diagonal band",
        points: &[
            (0.5, 0.6),
            (0.9, 1.2),
            (1.3, 1.7),
            (1.8, 2.1),
            (2.2, 2.6),
            (2.7, 3.0),
            (3.1, 3.4),
            (3.5, 3.9),
            (3.9, 4.2),
            (4.4, 4.5),
            (1.1, 0.7),
            (2.0, 1.4),
            (2.9, 2.2),
            (3.8, 3.0),
            (4.3, 3.6),
        ],
    },
    ClusterExample {
        id: "cluster-blobs",
        zh: "三团 · 一步就停",
        en: "Three blobs",
        points: &[
            (0.7, 0.9),
            (1.1, 1.4),
            (1.5, 0.8),
            (0.9, 1.9),
            (1.7, 1.7),
            (0.6, 1.5),
            (3.6, 0.8),
            (4.1, 1.2),
            (4.4, 0.6),
            (3.9, 1.8),
            (4.3, 1.5),
            (3.5, 1.3),
            (2.0, 3.6),
            (2.5, 4.0),
            (2.9, 3.7),
            (2.3, 4.3),
            (2.7, 4.4),
            (2.1, 4.1),
        ],
    },
    ClusterExample {
        id: "cluster-trap",
        zh: "三团 · 漏掉一团",
        en: "One blob missed",
        // Same three blobs, one point more on the left, and an order that
        // makes the seeding take two of its three centres from that blob: the
        // top group is never found, and nothing brings the loop back to it.
        points: &[
            (0.6, 0.8),
            (1.1, 1.2),
            (1.5, 0.7),
            (0.9, 1.7),
            (1.6, 1.6),
            (0.5, 1.3),
            (1.3, 0.9),
            (3.6, 0.8),
            (4.1, 1.2),
            (4.4, 0.6),
            (3.9, 1.8),
            (4.3, 1.5),
            (3.5, 1.3),
            (1.9, 3.7),
            (2.4, 4.1),
            (2.8, 3.7),
            (2.2, 4.4),
            (2.6, 4.0),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn trace(id: &str, k: usize) -> ClusterTrace {
        EXAMPLES
            .iter()
            .find(|entry| entry.id == id)
            .unwrap_or_else(|| panic!("no example {id}"))
            .trace(k)
    }

    #[test]
    fn every_replay_ends_on_an_assignment_that_moved_nothing() {
        for example in EXAMPLES {
            for k in KS {
                let trace = example.trace(k);
                assert!(trace.converged(), "{} k={k} did not converge", example.id);
                let last = trace.steps().last().expect("a seeding at least");
                assert_eq!(last.action, Action::Assign);
                assert_eq!(last.moved, 0);
                assert!(trace.timeline_len() >= 3, "{} k={k} too short", example.id);
            }
        }
    }

    #[test]
    fn actions_alternate_after_the_seeding() {
        for example in EXAMPLES {
            let trace = example.trace(3);
            for (index, step) in trace.steps().iter().enumerate() {
                let expected = match index {
                    0 => Action::Seed,
                    tick if tick % 2 == 1 => Action::Assign,
                    _ => Action::Recenter,
                };
                assert_eq!(step.action, expected, "{} tick {index}", example.id);
            }
        }
    }

    #[test]
    fn distortion_never_increases() {
        // This is the whole reason the loop terminates, so it is worth
        // checking on real data rather than trusting the proof.
        for example in EXAMPLES {
            for k in KS {
                let trace = example.trace(k);
                for pair in trace.steps().windows(2) {
                    assert!(
                        pair[1].distortion <= pair[0].distortion + 1.0e-9,
                        "{} k={k}: {} then {}",
                        example.id,
                        pair[0].distortion,
                        pair[1].distortion
                    );
                }
            }
        }
    }

    #[test]
    fn every_point_joins_a_cluster_on_the_first_assignment() {
        for example in EXAMPLES {
            for k in KS {
                let trace = example.trace(k);
                let seeded = trace.state_at(0);
                assert!(seeded.assignment.iter().all(Option::is_none));
                let first = trace.state_at(1);
                assert!(first.assignment.iter().all(Option::is_some));
                assert_eq!(first.assignment.len(), example.points.len());
                assert!(first.assignment.iter().all(|slot| slot.unwrap() < k));
            }
        }
    }

    #[test]
    fn at_convergence_every_centre_is_the_mean_of_its_members() {
        for example in EXAMPLES {
            for k in KS {
                let trace = example.trace(k);
                let last = trace.steps().last().expect("a seeding at least");
                for index in 0..k {
                    let members = last.members(trace.points(), index);
                    assert!(!members.is_empty(), "{} k={k}: empty cluster", example.id);
                    let mean = Point::mean_of(&members, last.centers[index]);
                    assert!(
                        mean.same(last.centers[index]),
                        "{} k={k}: cluster {index} centre is not its mean",
                        example.id
                    );
                }
            }
        }
    }

    #[test]
    fn the_first_assignment_counts_every_point_as_moved() {
        // There is no previous assignment to compare against, so the seeded
        // state must report all of them; otherwise the first tick looks like
        // an already-converged loop.
        let trace = trace("cluster-blobs", 3);
        assert_eq!(trace.state_at(1).moved, trace.points().len());
    }

    #[test]
    fn more_clusters_never_costs_more() {
        // `M` does not walk the `k` values in order, so compare them sorted.
        for example in EXAMPLES {
            let sse = |k: usize| example.trace(k).state_at(usize::MAX).distortion;
            assert!(sse(2) >= sse(3) - 1.0e-9, "{}: k=3 cost more", example.id);
            assert!(sse(3) >= sse(4) - 1.0e-9, "{}: k=4 cost more", example.id);
        }
    }

    #[test]
    fn the_trap_example_really_loses_a_blob() {
        // The screen's whole point is that this run converges on an answer
        // that leaves one group unclustered, so the data must keep doing it.
        let trapped = EXAMPLES
            .iter()
            .find(|entry| entry.id == "cluster-trap")
            .expect("the trap example");
        let clean = EXAMPLES
            .iter()
            .find(|entry| entry.id == "cluster-blobs")
            .expect("the clean example");
        let trapped = trapped.trace(3).state_at(usize::MAX).distortion;
        let clean = clean.trace(3).state_at(usize::MAX).distortion;
        assert!(
            trapped > clean * 3.0,
            "the trap ({trapped}) is not much worse than the clean run ({clean})"
        );
    }

    #[test]
    fn a_centre_with_no_members_keeps_its_place() {
        // The trace never seeds more centres than points, so an empty cluster
        // only arises while recentring. A centre with no mean to move to stays
        // where it was instead of collapsing onto the origin.
        let lone = Point::new(2.0, 3.0);
        assert!(Point::mean_of(&[], lone).same(lone));
        let mean = Point::mean_of(&[Point::new(0.0, 0.0), Point::new(2.0, 4.0)], lone);
        assert!(mean.same(Point::new(1.0, 2.0)));
    }

    #[test]
    fn one_centre_per_point_gives_one_point_per_cluster() {
        let example = &EXAMPLES[0];
        let trace = example.trace(example.points.len());
        assert!(trace.converged());
        let sizes = trace.steps().last().expect("at least a seeding").sizes();
        assert!(sizes.iter().all(|size| *size == 1), "{sizes:?}");
    }

    #[test]
    fn ties_go_to_the_lower_cluster() {
        // A point exactly between two centres belongs to the first one, so the
        // same input always gives the same replay.
        let point = Point::new(1.0, 1.0);
        let centers = [Point::new(0.0, 1.0), Point::new(2.0, 1.0)];
        assert_eq!(nearest(point, &centers), 0);
    }

    #[test]
    fn every_example_stays_inside_the_lecture_range() {
        for example in EXAMPLES {
            for &(x, y) in example.points {
                assert!((0.0..=5.0).contains(&x), "{} x={x}", example.id);
                assert!((0.0..=5.0).contains(&y), "{} y={y}", example.id);
            }
        }
    }

    #[test]
    fn k_is_clamped_to_what_the_points_can_support() {
        let example = &EXAMPLES[0];
        assert_eq!(example.trace(0).k(), 1);
        assert_eq!(example.trace(99).k(), example.points.len());
    }

    #[test]
    fn the_counts_add_up() {
        for example in EXAMPLES {
            for k in KS {
                let trace = example.trace(k);
                let last = trace.steps().last().expect("at least a seeding");
                let sizes = last.sizes();
                assert_eq!(sizes.len(), k);
                assert_eq!(sizes.iter().sum::<usize>(), example.points.len());
            }
        }
    }
}
