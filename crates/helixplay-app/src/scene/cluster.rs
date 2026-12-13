//! k-means clustering: a scatter of points, k centres, and the loop that
//! settles them.
//!
//! Every other screen in the project walks through a fixed amount of work: a
//! table has as many cells as it has, a tree merges a known number of times.
//! This one runs until *nothing moves*, which is why it is the only screen
//! where the last frame is the interesting one — the picture that stopped
//! changing. The bar's button changes `k`, `E` changes the points, and the third point set
//! is there to show a run that stops in the wrong place.

use bevy::prelude::*;
use bevy::sprite::Anchor as SpriteAnchor;
use bevy::sprite_render::{ColorMaterial, MeshMaterial2d};
use helixlang::Anchor;
use helixplay_core::cluster::{self, Action, ClusterTrace, Point};

use crate::cli::Options;
use crate::layout::{Frame, Slot, Template};
use crate::loc::{Lang, Phrase};
use crate::playback::Playback;
use crate::scene::{
    BuildCtx, Category, Demo, Driver, Knob, Meta, Phase, Scene, ViewMarker,
};
use crate::textgfx::{self, Face, Run};
use crate::theme;

/// A square plot and the ladder it wrote: one picture, so one stage.
const PAGE: Template = Template::Figure;

/// Width reserved at the right for the statistics panel, which hangs over the
/// top corner: the ladder stops short of that column rather than under it.
const PANEL_CLEARANCE: f32 = 300.0;

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Cluster,
    name: Phrase::new("k 均值聚类", "k-means clustering"),
    subtitle: Phrase::new("分配到不动 · 一拍半步", "assign until nothing moves"),
    tagline: Phrase::new(
        "没有标签，只有位置：这些点该分成几组",
        "No labels, only positions: how many groups are in here?",
    ),
    template: PAGE,
    category: Category::Phylogeny,
    aliases: &["cluster", "kmeans", "k-means", "clustering"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3],
};

/// The question, asked before any motion.
const OPENING: Phrase = Phrase::new(
    "只有两个坐标、没有标签：这些点分成几组？k 均值先摆 k 个中心再迭代",
    "Two coordinates and no labels: into how many groups? k-means places k centres and iterates",
);
/// Placing the seed centres.
const SEED: Phrase =
    Phrase::new("先拿 k 个点直接当中心", "take k of the points as centres");
/// Assigning every point.
const ASSIGN: Phrase =
    Phrase::new("每个点归最近的中心", "every point joins its nearest centre");
/// Nothing changed sides.
const NO_CHANGE: Phrase = Phrase::new("没有一个点换族", "not one point changed sides");
/// How many changed cluster this tick.
const CHANGED: Phrase = Phrase::new("换了族", "changed cluster");
/// Moving the centres.
const RECENTER: Phrase = Phrase::new(
    "每个中心挪到本族的平均位置",
    "every centre moves to the mean of its members",
);
/// How far the busiest centre travelled.
const MOVED_MOST: Phrase =
    Phrase::new("挪得最远的那个走了", "the one that moved most went");
/// The loop stops.
const DONE: Phrase = Phrase::new("循环停在这里", "so the loop stops here");
/// What stopping means.
const LOCAL: Phrase = Phrase::new(
    "这只是一组局部最优：换一组初始中心，答案会不一样",
    "and that is only a local optimum: other starting centres give another answer",
);

/// Stat labels.
const K_LABEL: Phrase = Phrase::new("组数 k", "k");
const ITERATIONS: Phrase = Phrase::new("迭代", "iterations");
const ERROR: Phrase = Phrase::new("平方误差", "squared error");
const MOVED: Phrase = Phrase::new("本步改属", "moved this step");
const SIZES: Phrase = Phrase::new("各族人数", "sizes");
/// Shown before the first assignment.
const NOTHING_YET: Phrase = Phrase::new("尚未分配", "nothing assigned yet");
/// How far the centres moved on a recentring tick.
const SHIFT: Phrase = Phrase::new("中心位移", "centre shift");
/// Chart furniture.
const CHART_TITLE: Phrase = Phrase::new("平方误差", "squared error");
const CHART_TICK: Phrase = Phrase::new("拍", "tick");

/// Axis titles.
const AXIS_X: Phrase = Phrase::new("条件 1 →", "condition 1 →");
const AXIS_Y: Phrase = Phrase::new("条件 2 →", "condition 2 →");

const HANDOUT_1: Phrase = Phrase::new(
    "一组点只有两个坐标，没有类别标签，问题是它们自然分成几组——这是聚类。同组要近、异组要远，但这两条并不能唯一决定怎么分。",
    "A set of points with two coordinates each and no labels: the question is how many groups they fall into, which is clustering. Close within a group, far between groups: those two wishes do not by themselves fix a grouping.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "k 均值只有三步：选 k 个初始中心，每点归最近的中心，中心移到本族均值处，重复到无人换族。平方误差只降不升，循环必然停——但停的是附近的最低点，未必是最好的分法。",
    "k-means is three steps: place k centres, assign each point to the nearest, move each centre to the mean of its group, and repeat until nothing changes sides. The squared error only falls, so the loop must stop — but where it stops is the lowest point nearby, not necessarily the best split.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "颜色为族，圆圈为中心，细线为归属。k 由使用者给定：3 能分开，2 被迫合并，4 把一团拆开。第三例上方那团没有中心——算法不会自己加组；换一组初值，也可能停在别处。",
    "Colours are groups, circles are centres, thin lines are assignments. k is given: three separates the groups, two forces a merge, four splits one cluster. In the third example the upper cluster has no centre — the algorithm never adds a group, and another starting set may stop elsewhere.",
);

/// Which point set and how many centres are open.
pub struct State {
    index: usize,
    k: usize,
    trace: ClusterTrace,
    layout: ClusterLayout,
    revision: u64,
}

impl State {
    /// Opens the band with three centres.
    pub fn new(_options: &Options) -> Self {
        let index = 0;
        let k = cluster::KS[0];
        Self {
            index,
            k,
            trace: cluster::EXAMPLES[index].trace(k),
            layout: ClusterLayout::default(),
            revision: 0,
        }
    }

    /// Current point set.
    fn example(&self) -> &'static cluster::ClusterExample {
        &cluster::EXAMPLES[self.index]
    }

    /// Re-runs the loop after the points or `k` changed.
    fn recluster(&mut self) {
        self.trace = self.example().trace(self.k);
        self.revision += 1;
    }

    /// Tick clamped to the trace.
    fn clamp(&self, tick: usize) -> usize {
        tick.min(self.trace.timeline_len().saturating_sub(1))
    }

    /// How far the furthest centre travelled on `tick`, in plot units.
    fn furthest_move(&self, tick: usize) -> f64 {
        let now = &self.trace.state_at(tick).centers;
        let before = &self.trace.state_at(tick.saturating_sub(1)).centers;
        now.iter()
            .zip(before)
            .map(|(a, b)| a.squared_distance(*b).sqrt())
            .fold(0.0, f64::max)
    }
}

impl Driver for State {
    fn scene(&self) -> Scene {
        Scene::Cluster
    }

    fn timeline_len(&self) -> usize {
        self.trace.timeline_len()
    }

    fn phase(&self, tick: usize) -> Phase {
        match self.trace.step_at(tick) {
            None => Phase::Seed,
            Some(step) => match step.action {
                Action::Assign => Phase::Assign,
                _ => Phase::Recenter,
            },
        }
    }

    fn stats(&self, tick: usize, lang: Lang) -> Vec<String> {
        let tick = self.clamp(tick);
        let state = self.trace.state_at(tick);
        let sizes: Vec<String> = state.sizes().iter().map(usize::to_string).collect();
        vec![
            format!("{} {}", K_LABEL.get(lang), self.trace.k()),
            format!(
                "{} {}",
                ITERATIONS.get(lang),
                self.trace.iterations_at(tick)
            ),
            format!("{} {:.2}", ERROR.get(lang), state.distortion),
            match self.trace.step_at(tick) {
                None => NOTHING_YET.get(lang).to_owned(),
                Some(step) if step.action == Action::Recenter => {
                    format!("{} {:.2}", SHIFT.get(lang), self.furthest_move(tick))
                }
                Some(step) => format!(
                    "{} {}/{}",
                    MOVED.get(lang),
                    step.moved,
                    self.trace.points().len()
                ),
            },
            format!("{} {}", SIZES.get(lang), sizes.join("·")),
        ]
    }

    fn narration(&self, tick: usize, lang: Lang) -> String {
        let tick = self.clamp(tick);
        let last = self.trace.timeline_len().saturating_sub(1);
        let total = self.trace.points().len();
        let mut line = match self.trace.step_at(tick) {
            None => format!(
                "{}   k = {}，{}",
                OPENING.get(lang),
                self.trace.k(),
                SEED.get(lang)
            ),
            Some(step) => match step.action {
                Action::Assign if step.moved == 0 => {
                    format!("{}   {}", ASSIGN.get(lang), NO_CHANGE.get(lang))
                }
                Action::Assign => format!(
                    "{}   {} {} / {}",
                    ASSIGN.get(lang),
                    CHANGED.get(lang),
                    step.moved,
                    total
                ),
                _ => format!(
                    "{}   {} {:.2}",
                    RECENTER.get(lang),
                    MOVED_MOST.get(lang),
                    self.furthest_move(tick)
                ),
            },
        };
        if tick == last {
            line.push_str(&format!("   {}；{}", DONE.get(lang), LOCAL.get(lang)));
        }
        line
    }

    fn example_name(&self, lang: Lang) -> String {
        match lang {
            Lang::Zh => self.example().zh.to_owned(),
            Lang::En => self.example().en.to_owned(),
        }
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    fn example_count(&self) -> usize {
        cluster::EXAMPLES.len()
    }

    fn example_index(&self) -> usize {
        self.index
    }

    fn next_example(&mut self) {
        self.index = (self.index + 1) % cluster::EXAMPLES.len();
        self.recluster();
    }

    fn knobs(&self, _lang: Lang) -> Vec<Knob> {
        vec![Knob::new(K_LABEL, self.k.to_string())]
    }

    /// Walks `cluster::KS`: three centres, then two, then four.
    fn turn(&mut self, index: usize) {
        if index != 0 {
            return;
        }
        let at = cluster::KS.iter().position(|k| *k == self.k).unwrap_or(0);
        self.k = cluster::KS[(at + 1) % cluster::KS.len()];
        self.recluster();
    }

    fn select_example(&mut self, id: &str) -> bool {
        let Some(index) = cluster::EXAMPLES.iter().position(|entry| entry.id == id)
        else {
            return false;
        };
        self.index = index;
        self.recluster();
        true
    }

    fn build(&mut self, ctx: &mut BuildCtx) {
        self.layout = ClusterLayout::compute(&Frame::of(ctx.window, PAGE));
        render(ctx, &self.trace, self.layout);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

/// The plot square, the error ladder beside it, and the sizes of what is
/// drawn on both.
#[derive(Clone, Copy, Debug)]
pub struct ClusterLayout {
    /// Bottom-left corner of the plot, in world units.
    pub origin: Vec2,
    /// Edge of the plot square.
    pub side: f32,
    /// Radius of a data point.
    pub dot: f32,
    /// Radius of a centre's ring.
    pub ring: f32,
    /// Font size of the tick numbers.
    pub tick: f32,
    /// Font size of the two axis titles.
    pub title: f32,
    /// Font size of the number beside a centre.
    pub label: f32,
    /// Font size of the ladder's labels.
    pub chart_text: f32,
    /// Bottom-left corner of the error ladder.
    pub panel: Vec2,
    /// Width and height of the error ladder.
    pub panel_size: Vec2,
}

/// Positions inside the error ladder, shared by the builder and the painter.
#[derive(Clone, Copy, Debug)]
pub struct ChartFrame {
    /// Bottom-left corner.
    pub origin: Vec2,
    /// Width and height.
    pub size: Vec2,
    /// Error at the seeding, which is the top of the scale.
    pub max: f64,
    /// How many ticks the ladder has to hold.
    pub ticks: usize,
}

impl ChartFrame {
    /// X of tick `index`.
    pub fn x(&self, index: usize) -> f32 {
        let span = (self.ticks.saturating_sub(1)).max(1) as f32;
        self.origin.x + 10.0 + (self.size.x - 22.0) * index as f32 / span
    }

    /// Y of an error value; zero sits on the baseline and the seeding's error
    /// at the top, so the ladder only ever steps down.
    pub fn y(&self, value: f64) -> f32 {
        let span = (self.size.y - 46.0).max(20.0);
        self.origin.y + 24.0 + span * (value / self.max) as f32
    }

    /// Y of the baseline.
    pub fn base(&self) -> f32 {
        self.origin.y + 24.0
    }

    /// Y of the top of the scale.
    pub fn ceiling(&self) -> f32 {
        self.y(self.max)
    }
}

impl Default for ClusterLayout {
    fn default() -> Self {
        Self::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE))
    }
}

impl ClusterLayout {
    /// Sizes the plot square, then stacks the ladder beside it.
    ///
    /// Square on purpose: both axes are expression levels on the same `0..5`
    /// scale, and a stretched plot would misreport every distance the
    /// algorithm compares. The pair is then a group of fixed width, so it is
    /// laid out from its right edge, against the column the statistics panel
    /// occupies, instead of being stretched to the page.
    pub fn compute(frame: &Frame) -> Self {
        let canvas = frame.main;
        // Room under the plot for the tick numbers and the x axis title.
        let below = 56.0;
        let side = (canvas.height() - below).clamp(240.0, 760.0);
        let gap = 70.0;
        let panel_size = Vec2::new((side * 0.52).clamp(150.0, 300.0), side * 0.78);
        let group = side + gap + panel_size.x;
        let left = (frame.safe.max.x - PANEL_CLEARANCE - group).max(frame.left());
        let bottom =
            canvas.min.y + below + (canvas.height() - below - side).max(0.0) * 0.5;
        let origin = Vec2::new(left, bottom);
        let dot = (side * 0.0155).clamp(5.0, 9.0);
        let tick = (side * 0.023).clamp(11.0, 15.0);
        Self {
            origin,
            side,
            dot,
            ring: dot * 1.9,
            tick,
            title: (tick * 0.95).clamp(11.0, 14.0),
            label: (dot * 2.1).clamp(13.0, 19.0),
            chart_text: (tick * 0.88).clamp(10.0, 13.0),
            panel: Vec2::new(origin.x + side + gap, origin.y),
            panel_size,
        }
    }

    /// Baseline of the numbers under the x axis.
    pub fn tick_line(&self) -> f32 {
        let middle = self.origin.y - 12.0 - self.tick * 0.5;
        textgfx::baseline_of_middle(middle, Face::Mono, self.tick)
    }

    /// Baseline of the x axis title, on the line under the numbers.
    pub fn axis_line(&self) -> f32 {
        let middle = self.origin.y - 34.0 - self.title * 0.5;
        textgfx::baseline_of_middle(middle, Face::Ui, self.title)
    }

    /// Point the y axis title is centred on; it runs upwards through it.
    pub fn upright_center(&self) -> Vec2 {
        Vec2::new(self.origin.x - 34.0, self.origin.y + self.side * 0.5)
    }

    /// Where the ladder's label `slot` sits, and which edge of it that is.
    pub fn chart_label(&self, chart: &ChartFrame, slot: usize) -> (Vec2, Anchor) {
        let face = Face::Mono;
        match slot {
            0 => (
                Vec2::new(chart.origin.x, chart.ceiling() + self.chart_text + 6.0),
                Anchor::West,
            ),
            1 => (
                Vec2::new(
                    chart.origin.x - 6.0,
                    textgfx::baseline_of_middle(chart.ceiling(), face, self.chart_text),
                ),
                Anchor::East,
            ),
            2 => (
                Vec2::new(
                    chart.origin.x - 6.0,
                    textgfx::baseline_of_middle(chart.base(), face, self.chart_text),
                ),
                Anchor::East,
            ),
            _ => (
                Vec2::new(chart.origin.x + chart.size.x, chart.base() - 12.0),
                Anchor::East,
            ),
        }
    }

    /// Frame of the error ladder for a given replay.
    pub fn chart(&self, trace: &ClusterTrace) -> ChartFrame {
        let max = trace
            .steps()
            .first()
            .map_or(1.0, |step| step.distortion)
            .max(1.0);
        ChartFrame {
            origin: self.panel,
            size: self.panel_size,
            max,
            ticks: trace.timeline_len(),
        }
    }

    /// World position of a data point, `0..5` on both axes.
    pub fn at(&self, point: Point) -> Vec2 {
        Vec2::new(
            self.origin.x + (point.x / 5.0) as f32 * self.side,
            self.origin.y + (point.y / 5.0) as f32 * self.side,
        )
    }

    /// Right edge of the plot.
    pub fn right(&self) -> f32 {
        self.origin.x + self.side
    }

    /// Top edge of the plot.
    pub fn top(&self) -> f32 {
        self.origin.y + self.side
    }
}

/// A data point; the mesh's colour changes every tick.
#[derive(Component)]
pub struct Dot {
    /// Position in the input order.
    pub index: usize,
}

/// One of the texts on the plot.
#[derive(Component)]
pub enum Part {
    /// The number drawn beside centre `index`.
    Center {
        /// Which centre.
        index: usize,
    },
    /// The x axis title.
    AxisX,
    /// The y axis title.
    AxisY,
    /// A label on the error ladder; `slot` 0 is the title, 1 the scale top,
    /// 2 the zero, 3 the tick-axis label.
    Chart {
        /// Which label.
        slot: usize,
    },
}

// ---------------------------------------------------------------------------
// Building
// ---------------------------------------------------------------------------

/// Spawns the dots, the centre numbers and the axis furniture.
fn render(ctx: &mut BuildCtx, trace: &ClusterTrace, layout: ClusterLayout) {
    let circle = ctx.meshes.add(Circle::new(layout.dot));
    for (index, point) in trace.points().iter().enumerate() {
        let position = layout.at(*point);
        // One material per dot: only its colour changes per tick, and
        // recolouring an existing material beats swapping handles in sync.
        let material = ctx
            .materials
            .add(ColorMaterial::from_color(theme::TEXT_DIM));
        ctx.commands.spawn((
            Mesh2d(circle.clone()),
            MeshMaterial2d(material),
            Transform::from_xyz(position.x, position.y, 2.0),
            Dot { index },
            ViewMarker::Cluster,
        ));
    }

    // Centre numbers: born empty and rewritten every tick, so the first frame
    // and every later one go through the same arithmetic.
    for index in 0..trace.k() {
        spawn_text(
            ctx,
            "",
            Face::Mono,
            layout.label,
            theme::TEXT,
            Vec2::ZERO,
            Anchor::West,
            Part::Center { index },
        );
    }

    // Ticks and titles never move: the plot is the same square whatever the
    // data, so they are placed once and left alone.
    for value in 0..=5usize {
        let label = value.to_string();
        let x = layout.origin.x + layout.side * value as f32 / 5.0;
        spawn_label(
            ctx,
            &label,
            Face::Mono,
            layout.tick,
            theme::TEXT_DIM,
            Vec2::new(x, layout.tick_line()),
            Anchor::Center,
        );

        let y = layout.origin.y + layout.side * value as f32 / 5.0;
        spawn_label(
            ctx,
            &label,
            Face::Mono,
            layout.tick,
            theme::TEXT_DIM,
            Vec2::new(
                layout.origin.x - 12.0,
                textgfx::baseline_of_middle(y, Face::Mono, layout.tick),
            ),
            Anchor::East,
        );
    }

    spawn_text(
        ctx,
        AXIS_X.zh(),
        Face::Ui,
        layout.title,
        theme::TEXT_SECONDARY,
        Vec2::new(layout.right(), layout.axis_line()),
        Anchor::East,
        Part::AxisX,
    );

    // The y title runs up the left margin: putting it above the plot would
    // collide with the top tick and the title panel above that.
    let corner = upright_corner(AXIS_Y.zh(), layout.title, layout.upright_center());
    ctx.commands.spawn((
        Text2d::new(AXIS_Y.zh()),
        TextFont {
            font: ctx.font.clone().into(),
            font_size: layout.title.into(),
            ..default()
        },
        TextColor(theme::TEXT_SECONDARY),
        SpriteAnchor::TOP_LEFT,
        Transform::from_xyz(corner.x, corner.y, 1.0)
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        Part::AxisY,
        ViewMarker::Cluster,
    ));

    // The error ladder: a title over the scale, the two ends of the scale, and
    // the name of its horizontal axis.
    let chart = layout.chart(trace);
    let labels = [
        (0usize, CHART_TITLE.zh().to_owned()),
        (1, format!("{:.0}", chart.max)),
        (2, "0".to_owned()),
        (3, CHART_TICK.zh().to_owned()),
    ];
    for (slot, body) in labels {
        let (at, anchor) = layout.chart_label(&chart, slot);
        let face = if slot == 1 || slot == 2 {
            Face::Mono
        } else {
            Face::Ui
        };
        let color = if slot == 0 {
            theme::TEXT_SECONDARY
        } else {
            theme::TEXT_DIM
        };
        spawn_text(
            ctx,
            &body,
            face,
            layout.chart_text,
            color,
            at,
            anchor,
            Part::Chart { slot },
        );
    }
}

/// Spawns one line the sync system fills in later.
#[allow(clippy::too_many_arguments)]
fn spawn_text(
    ctx: &mut BuildCtx,
    body: &str,
    face: Face,
    size: f32,
    color: Color,
    at: Vec2,
    anchor: Anchor,
    part: Part,
) {
    Run::new(body, face, size, color).draw(ctx, at, anchor, (part, ViewMarker::Cluster));
}

/// Spawns a label the sync system never touches.
fn spawn_label(
    ctx: &mut BuildCtx,
    body: &str,
    face: Face,
    size: f32,
    color: Color,
    at: Vec2,
    anchor: Anchor,
) {
    Run::new(body, face, size, color).draw(ctx, at, anchor, ViewMarker::Cluster);
}

/// Corner of a run turned a quarter turn whose ink is centred on `at`.
///
/// `Run::draw` knows how to put a *horizontal* baseline on a point; after the
/// turn the box runs upwards from its corner, so the corner has to be walked
/// back by half the run's width, and sideways by the distance from the box top
/// down to the middle of the ink.
fn upright_corner(body: &str, size: f32, at: Vec2) -> Vec2 {
    let face = Face::Ui;
    let below_top =
        textgfx::baseline(face, size) + textgfx::baseline_of_middle(0.0, face, size);
    Vec2::new(
        at.x - below_top,
        at.y - textgfx::width(body, face, size) * 0.5,
    )
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Repaints the plot for `tick`.
#[allow(clippy::too_many_arguments)]
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<crate::loc::Loc>,
    mut gizmos: Gizmos,
    mut materials: ResMut<Assets<ColorMaterial>>,
    dots: Query<(&Dot, &MeshMaterial2d<ColorMaterial>)>,
    mut parts: Query<(&Part, &mut Text2d, &mut TextColor, &mut Transform)>,
    mut painted: Local<Option<(usize, u64)>>,
) {
    let Some(state) = demo.driver::<State>() else {
        return;
    };
    let trace = &state.trace;
    let layout = state.layout;
    let lang = loc.lang;
    let tick = state.clamp(playback.tick());
    let step = trace.state_at(tick);
    let previous = (tick > 0).then(|| trace.state_at(tick - 1));

    draw_axes(&mut gizmos, layout);
    draw_chart(&mut gizmos, trace, layout, tick);

    if let Some(step) = trace.step_at(tick) {
        match step.action {
            // A line from each point to the centre that claimed it: the
            // assignment is a claim on a point, so it is drawn as one.
            Action::Assign => {
                for (point, cluster) in trace.points().iter().zip(&step.assignment) {
                    let Some(cluster) = *cluster else { continue };
                    gizmos.line_2d(
                        layout.at(*point),
                        layout.at(step.centers[cluster]),
                        colour(cluster).with_alpha(0.32),
                    );
                }
            }
            // Arrows from where a centre was to where it went.
            Action::Recenter => {
                if let Some(previous) = previous {
                    for (index, center) in step.centers.iter().enumerate() {
                        let from = layout.at(previous.centers[index]);
                        let to = layout.at(*center);
                        if from.distance(to) < 1.0 {
                            continue;
                        }
                        gizmos.arrow_2d(from, to, theme::WARM).with_tip_length(9.0);
                    }
                }
            }
            Action::Seed => {}
        }
    }

    // Centre rings go on top of both the dots and the assignment lines.
    for (index, center) in step.centers.iter().enumerate() {
        let position = layout.at(*center);
        gizmos
            .circle_2d(position, layout.ring, colour(index))
            .resolution(30);
        gizmos
            .circle_2d(position, layout.ring * 0.30, colour(index))
            .resolution(14);
    }

    if *painted != Some((tick, state.revision)) {
        for (dot, material) in &dots {
            let cluster = step.assignment.get(dot.index).copied().flatten();
            let want = cluster.map_or(theme::TEXT_DIM, colour);
            if let Some(mut asset) = materials.get_mut(&material.0) {
                asset.color = want;
            }
        }
        *painted = Some((tick, state.revision));
    }

    let chart = layout.chart(trace);
    for (part, mut text, mut color, mut transform) in &mut parts {
        match *part {
            Part::Center { index } => {
                let center = step.centers.get(index).copied();
                let body = center.map_or_else(String::new, |_| (index + 1).to_string());
                if text.0 != body {
                    text.0 = body;
                }
                color.0 = colour(index);
                if let Some(center) = center {
                    let at = layout.at(center);
                    textgfx::place(
                        &mut transform,
                        &text.0,
                        Face::Mono,
                        Vec2::new(
                            at.x + layout.ring + 4.0,
                            textgfx::baseline_of_middle(at.y, Face::Mono, layout.label),
                        ),
                        Anchor::West,
                        layout.label,
                    );
                }
            }
            Part::AxisX => {
                set(&mut text, AXIS_X.get(lang));
                textgfx::place(
                    &mut transform,
                    &text.0,
                    Face::Ui,
                    Vec2::new(layout.right(), layout.axis_line()),
                    Anchor::East,
                    layout.title,
                );
            }
            Part::AxisY => {
                set(&mut text, AXIS_Y.get(lang));
                let corner =
                    upright_corner(&text.0, layout.title, layout.upright_center());
                transform.translation.x = corner.x;
                transform.translation.y = corner.y;
            }
            Part::Chart { slot } => {
                if slot == 0 {
                    set(&mut text, CHART_TITLE.get(lang));
                } else if slot == 3 {
                    set(&mut text, CHART_TICK.get(lang));
                }
                let (at, anchor) = layout.chart_label(&chart, slot);
                let face = if slot == 1 || slot == 2 {
                    Face::Mono
                } else {
                    Face::Ui
                };
                textgfx::place(
                    &mut transform,
                    &text.0,
                    face,
                    at,
                    anchor,
                    layout.chart_text,
                );
            }
        }
    }
}

/// Writes `wanted` into the text only when it changed.
fn set(text: &mut Text2d, wanted: &str) {
    if text.0 != wanted {
        text.0 = wanted.to_owned();
    }
}

/// Colour of cluster `index`; wraps so an over-large `k` cannot panic.
fn colour(index: usize) -> Color {
    theme::CLUSTER_COLORS[index % theme::CLUSTER_COLORS.len()]
}

/// The error ladder: one step per tick, so the descent is a staircase and the
/// flat tail at the end is the loop coming to rest.
fn draw_chart(
    gizmos: &mut Gizmos,
    trace: &ClusterTrace,
    layout: ClusterLayout,
    tick: usize,
) {
    let chart = layout.chart(trace);
    let steps = trace.steps();
    gizmos.line_2d(
        Vec2::new(chart.origin.x, chart.base()),
        Vec2::new(chart.origin.x + chart.size.x, chart.base()),
        theme::TEXT_DIM,
    );
    gizmos.line_2d(
        Vec2::new(chart.origin.x, chart.base()),
        Vec2::new(chart.origin.x, chart.ceiling()),
        theme::TEXT_DIM,
    );
    gizmos.line_2d(
        Vec2::new(chart.origin.x, chart.ceiling()),
        Vec2::new(chart.origin.x + chart.size.x, chart.ceiling()),
        theme::GLASS_BORDER,
    );

    // The run up to the current tick is drawn bright; the rest of the ladder
    // is already known, so it is drawn as a plan rather than a result.
    let colour_at = |index: usize| {
        if index <= tick {
            theme::ACCENT
        } else {
            theme::TRACK
        }
    };
    if steps.len() > 1 {
        gizmos.line_2d(
            Vec2::new(chart.x(0), chart.y(steps[0].distortion)),
            Vec2::new(chart.x(1), chart.y(steps[0].distortion)),
            colour_at(1),
        );
    }
    for index in 1..steps.len() {
        let x = chart.x(index - 1);
        gizmos.line_2d(
            Vec2::new(x, chart.y(steps[index - 1].distortion)),
            Vec2::new(x, chart.y(steps[index].distortion)),
            colour_at(index),
        );
        gizmos.line_2d(
            Vec2::new(x, chart.y(steps[index].distortion)),
            Vec2::new(chart.x(index), chart.y(steps[index].distortion)),
            colour_at(index),
        );
    }

    // Where the reader is: a guide down the ladder and a dot on the rung.
    let here = chart.x(tick.min(steps.len().saturating_sub(1)));
    gizmos.line_2d(
        Vec2::new(here, chart.base()),
        Vec2::new(here, chart.ceiling()),
        theme::GLASS_BORDER,
    );
    if let Some(step) = steps.get(tick) {
        gizmos
            .circle_2d(Vec2::new(here, chart.y(step.distortion)), 4.5, theme::WARM)
            .resolution(14);
    }
}

/// The plot frame: grid lines at the integers plus the two axes.
fn draw_axes(gizmos: &mut Gizmos, layout: ClusterLayout) {
    for step in 1..5 {
        let offset = layout.side * step as f32 / 5.0;
        gizmos.line_2d(
            Vec2::new(layout.origin.x + offset, layout.origin.y),
            Vec2::new(layout.origin.x + offset, layout.top()),
            theme::GLASS_BORDER,
        );
        gizmos.line_2d(
            Vec2::new(layout.origin.x, layout.origin.y + offset),
            Vec2::new(layout.right(), layout.origin.y + offset),
            theme::GLASS_BORDER,
        );
    }
    gizmos.line_2d(
        layout.origin,
        Vec2::new(layout.right(), layout.origin.y),
        theme::TEXT_DIM,
    );
    gizmos.line_2d(
        layout.origin,
        Vec2::new(layout.origin.x, layout.top()),
        theme::TEXT_DIM,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demo() -> Demo {
        Demo::new(&Options {
            scene: Some("cluster".to_owned()),
            ..Default::default()
        })
    }

    #[test]
    fn the_plot_stays_clear_of_the_trim() {
        let window = Vec2::new(1600.0, 900.0);
        let frame = Frame::of(window, PAGE);
        let layout = ClusterLayout::compute(&frame);
        assert!(
            layout.top() <= frame.main.max.y,
            "the plot runs into the title"
        );
        assert!(
            layout.tick_line() >= frame.main.min.y,
            "the x ticks run into the narration"
        );
        assert!(layout.right() <= frame.safe.max.x);
        assert!(layout.origin.x >= frame.left());
        // The ladder stops short of the column the statistics panel keeps.
        let ladder = layout.panel.x + layout.panel_size.x;
        assert!((ladder - (frame.safe.max.x - PANEL_CLEARANCE)).abs() < 0.01);
    }

    #[test]
    fn the_plot_is_square_so_distances_are_true() {
        for window in [
            Vec2::new(1600.0, 900.0),
            Vec2::new(1280.0, 720.0),
            Vec2::new(2560.0, 1440.0),
        ] {
            let layout = ClusterLayout::compute(&Frame::of(window, PAGE));
            let a = layout.at(Point::new(0.0, 0.0));
            let b = layout.at(Point::new(5.0, 0.0));
            let c = layout.at(Point::new(0.0, 5.0));
            assert!((a.distance(b) - a.distance(c)).abs() < 0.01);
        }
    }

    #[test]
    fn the_corners_of_the_data_square_land_on_the_plot_corners() {
        let layout = ClusterLayout::compute(&Frame::of(Vec2::new(1600.0, 900.0), PAGE));
        assert!(layout.at(Point::new(0.0, 0.0)).distance(layout.origin) < 0.01);
        let top_right = Vec2::new(layout.right(), layout.top());
        assert!(layout.at(Point::new(5.0, 5.0)).distance(top_right) < 0.01);
    }

    #[test]
    fn the_opening_line_asks_the_question() {
        let demo = demo();
        assert!(demo.narration(0, Lang::Zh).contains('？'));
        assert!(demo.narration(0, Lang::En).contains('?'));
    }

    #[test]
    fn the_last_line_says_where_the_loop_stopped() {
        let demo = demo();
        let last = demo.timeline_len() - 1;
        assert!(demo.narration(last, Lang::Zh).contains(DONE.get(Lang::Zh)));
        assert!(demo.narration(last, Lang::En).contains(DONE.get(Lang::En)));
        assert!(demo.narration(last, Lang::Zh).contains(LOCAL.get(Lang::Zh)));
        // The final tick is the assignment that moved nobody, and the line has
        // to say so rather than report a progress count of zero.
        assert!(
            demo.narration(last, Lang::Zh)
                .contains(NO_CHANGE.get(Lang::Zh)),
            "{}",
            demo.narration(last, Lang::Zh)
        );
    }

    #[test]
    fn the_phase_names_the_half_of_the_loop() {
        let demo = demo();
        assert_eq!(demo.phase(0), Phase::Seed);
        assert_eq!(demo.phase(1), Phase::Assign);
        assert_eq!(demo.phase(2), Phase::Recenter);
        assert_eq!(demo.phase(3), Phase::Assign);
    }

    #[test]
    fn the_sizes_line_adds_up_to_the_point_count() {
        let mut demo = demo();
        for _ in 0..cluster::KS.len() {
            let Some(state) = demo.driver::<State>() else {
                panic!("the cluster scene is not loaded");
            };
            let total = state.trace.points().len();
            for tick in [0, 1, demo.timeline_len() - 1] {
                let stats = demo.stats(tick, Lang::Zh);
                assert!(stats.len() <= crate::hud::STAT_LINES);
                let sizes = stats.last().expect("a sizes row");
                let sum: usize = sizes
                    .rsplit(' ')
                    .next()
                    .expect("sizes after the label")
                    .split('·')
                    .map(|part| part.parse::<usize>().expect("a count"))
                    .sum();
                // Tick 0 has placed the centres but assigned nobody, so every
                // cluster is empty rather than the counts being wrong.
                let expected = if tick == 0 { 0 } else { total };
                assert_eq!(sum, expected, "{sizes} at tick {tick}");
            }
            demo.turn(0);
        }
    }

    #[test]
    fn the_k_toggle_visits_every_size() {
        let mut demo = demo();
        let mut seen = vec![demo.stats(0, Lang::Zh)[0].clone()];
        for _ in 1..cluster::KS.len() {
            demo.turn(0);
            seen.push(demo.stats(0, Lang::Zh)[0].clone());
        }
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), cluster::KS.len(), "{seen:?}");
    }

    #[test]
    fn centres_stay_inside_the_data_square() {
        let demo = demo();
        let Some(state) = demo.driver::<State>() else {
            panic!("the cluster scene is not loaded");
        };
        for step in state.trace.steps() {
            for center in &step.centers {
                assert!(
                    (0.0..=5.0).contains(&center.x) && (0.0..=5.0).contains(&center.y),
                    "a centre left the plot at {:?}",
                    center
                );
            }
        }
    }

    #[test]
    fn switching_point_sets_re_reads_the_loop() {
        let mut demo = demo();
        let first = demo.timeline_len();
        demo.next_example();
        assert_ne!(demo.timeline_len(), first, "the toggle changed nothing");
        demo.next_example();
        demo.next_example();
        assert_eq!(demo.timeline_len(), first, "the cycle did not come back");
    }
}
