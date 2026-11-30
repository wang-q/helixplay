//! Scene gallery: the reference's left drawer with category sections and a
//! live preview footer.
//!
//! Structure and metrics follow `starwhirl/gallery.rs`: a 380-pixel drawer that
//! slides in from the left edge, a header with the wordmark and the scene
//! count, 34-pixel rows with an accent bar on the selected one, and a footer
//! that previews the hovered or running scene. The list is built from
//! `Scene::ALL`, so a new scene shows up without touching this file.

use std::sync::OnceLock;

use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollPixelsPerLine};
use bevy::prelude::*;
use bevy::text::Font;
use bevy::ui::{BorderRadius, Overflow, RelativeCursorPosition, UiRect};
use bevy::window::PrimaryWindow;

use crate::keymap::{self, Action};
use crate::loc::{Key, Loc};
use crate::playback::Playback;
use crate::render::GlassSurface;
use crate::scene::UiFont;
use crate::scene::{Category, Demo, Scene};
use crate::theme;
use crate::{Frame, Startup};

/// Height of one list row.
const ROW_HEIGHT: f32 = 34.0;
/// Height of a category heading: the reference gives it a full row.
const HEADING_HEIGHT: f32 = 34.0;
/// Height of the drawer header.
const HEADER_HEIGHT: f32 = 52.0;
/// Wheel distance per notch.
const WHEEL_STEP: f32 = 68.0;
/// Width cap of the drawer.
const DRAWER_WIDTH: f32 = 380.0;
/// Left and top offset, matching the title block it replaces.
const MARGIN: f32 = 34.0;
const TOP: f32 = 26.0;
/// Kept clear of the transport pill and the narrator line.
const BOTTOM_RESERVE: f32 = 108.0;
/// Footer height when there is room for the description.
const FOOTER_TALL: f32 = 118.0;
/// Footer height on a short window: tag and name only.
const FOOTER_SHORT: f32 = 64.0;

/// Drawer state: open flag, slide animation, cursor and scroll.
#[derive(Resource, Default)]
pub struct GalleryState {
    /// Whether the drawer is open.
    pub open: bool,
    /// Slide-in progress in `0..=1`; the HUD fades the title block with it.
    pub anim: f32,
    /// Highlighted row, an index into `Scene::ALL`.
    pub selected: usize,
    scroll: f32,
    scroll_goal: f32,
    scroll_to_current: bool,
    was_open: bool,
}

impl GalleryState {
    /// State that starts with the drawer open, for screenshots.
    pub fn opened(open: bool, scene: Scene) -> Self {
        Self {
            open,
            selected: index_of(scene),
            ..default()
        }
    }
}

/// Root of the drawer.
#[derive(Component)]
struct GalleryRoot;

/// One line of the list: a category heading or a scene row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Row {
    Heading(Category),
    Scene(usize),
}

/// Rows in display order: a heading before the first scene of each category.
fn rows() -> &'static [Row] {
    static ROWS: OnceLock<Vec<Row>> = OnceLock::new();
    ROWS.get_or_init(|| {
        let mut rows = Vec::with_capacity(Scene::ALL.len() + 3);
        let mut current: Option<Category> = None;
        for (index, scene) in Scene::ALL.iter().enumerate() {
            if current != Some(scene.category()) {
                current = Some(scene.category());
                rows.push(Row::Heading(scene.category()));
            }
            rows.push(Row::Scene(index));
        }
        rows
    })
}

fn row_height(row: Row) -> f32 {
    match row {
        Row::Heading(_) => HEADING_HEIGHT,
        Row::Scene(_) => ROW_HEIGHT,
    }
}

/// Total height of the list content.
fn content_height() -> f32 {
    rows().iter().map(|row| row_height(*row)).sum()
}

/// Vertical offset of the scene at `index`, headings included.
fn offset_of(index: usize) -> f32 {
    let mut offset = 0.0;
    for row in rows() {
        if *row == Row::Scene(index) {
            return offset;
        }
        offset += row_height(*row);
    }
    0.0
}

/// Index of `scene` in `Scene::ALL`.
fn index_of(scene: Scene) -> usize {
    Scene::ALL
        .iter()
        .position(|candidate| *candidate == scene)
        .unwrap_or(0)
}

/// Edges of the drawer for a window of `window` logical pixels.
#[derive(Clone, Copy, Debug)]
struct Drawer {
    left: f32,
    top: f32,
    width: f32,
    height: f32,
    footer: f32,
    list: f32,
}

impl Drawer {
    fn fit(window: Vec2) -> Self {
        let width = DRAWER_WIDTH.min((window.x - MARGIN * 2.0).max(180.0));
        let available = (window.y - TOP - BOTTOM_RESERVE).max(160.0);
        let footer = if available > 440.0 {
            FOOTER_TALL
        } else {
            FOOTER_SHORT
        };
        let content = HEADER_HEIGHT + content_height() + footer + 10.0;
        let height = content.min(available);
        Self {
            left: MARGIN,
            top: TOP,
            width,
            height,
            footer,
            list: (height - HEADER_HEIGHT - footer).max(0.0),
        }
    }
}

/// Vertical fade so rows dissolve instead of being cut at the list edges.
fn row_fade(row_y: f32, list_height: f32) -> f32 {
    let top = ((row_y + 20.0) / 30.0).clamp(0.0, 1.0);
    let bottom = ((list_height - row_y - 20.0) / 30.0).clamp(0.0, 1.0);
    top * bottom
}

/// Nodes the gallery positions or recolours.
#[derive(Component, Clone, Copy)]
enum Part {
    Root,
    List,
    Inner,
    Footer,
    Row(usize),
    AccentBar(usize),
}

/// Text slots refreshed from the language table.
#[derive(Component, Clone, Copy)]
enum GalleryText {
    HeaderCount,
    Heading(Category),
    Row(usize),
    FooterTag,
    FooterName,
    FooterDesc,
}

/// Installs the gallery drawer.
pub struct GalleryPlugin;

impl Plugin for GalleryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GalleryState>()
            .add_systems(Startup, setup.in_set(Startup::Nodes))
            .add_systems(
                Update,
                (gallery_input, hover, click, scroll)
                    .chain()
                    .in_set(Frame::Input),
            )
            .add_systems(Update, sync.in_set(Frame::Hud));
    }
}

fn gallery_text(
    slot: GalleryText,
    font: &Handle<Font>,
    size: f32,
    color: Color,
) -> impl Bundle {
    (
        slot,
        Text::new(""),
        TextFont {
            font: font.clone().into(),
            font_size: size.into(),
            ..default()
        },
        TextColor(color),
    )
}

fn setup(mut commands: Commands, font: Res<UiFont>) {
    let text = font.text.clone();
    commands
        .spawn((
            GalleryRoot,
            Part::Root,
            GlobalZIndex(20),
            Node {
                position_type: PositionType::Absolute,
                flex_direction: FlexDirection::Column,
                left: px(MARGIN),
                top: px(TOP),
                width: px(DRAWER_WIDTH),
                height: px(400.0),
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(18.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(theme::GLASS),
            BorderColor::all(theme::GLASS_BORDER),
            RelativeCursorPosition::default(),
            GlassSurface,
            Visibility::Hidden,
        ))
        .with_children(|drawer| {
            spawn_header(drawer, &text);
            spawn_list(drawer, &text);
            spawn_footer(drawer, &text);
        });
}

fn spawn_header(drawer: &mut ChildSpawnerCommands, font: &Handle<Font>) {
    drawer
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                height: px(HEADER_HEIGHT),
                padding: UiRect::horizontal(px(22.0)),
                border: UiRect::bottom(px(1.0)),
                ..default()
            },
            BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.08)),
        ))
        .with_children(|header| {
            header.spawn((
                Text::new("H E L I X P L A Y"),
                TextFont {
                    font: font.clone().into(),
                    font_size: 13.0.into(),
                    ..default()
                },
                TextColor(theme::ACCENT),
            ));
            header.spawn(gallery_text(
                GalleryText::HeaderCount,
                font,
                13.0,
                theme::TEXT_DIM,
            ));
        });
}

fn spawn_list(drawer: &mut ChildSpawnerCommands, font: &Handle<Font>) {
    drawer
        .spawn((
            Part::List,
            Node {
                flex_direction: FlexDirection::Column,
                width: percent(100.0),
                overflow: Overflow::clip(),
                ..default()
            },
        ))
        .with_children(|list| {
            list.spawn((
                Part::Inner,
                Node {
                    flex_direction: FlexDirection::Column,
                    width: percent(100.0),
                    padding: UiRect::bottom(px(10.0)),
                    ..default()
                },
            ))
            .with_children(|inner| {
                for row in rows() {
                    match *row {
                        Row::Heading(category) => {
                            inner
                                .spawn(Node {
                                    height: px(HEADING_HEIGHT),
                                    flex_shrink: 0.0,
                                    align_items: AlignItems::Center,
                                    padding: UiRect::left(px(22.0)),
                                    ..default()
                                })
                                .with_children(|heading| {
                                    heading.spawn(gallery_text(
                                        GalleryText::Heading(category),
                                        font,
                                        11.0,
                                        theme::WARM,
                                    ));
                                });
                        }
                        Row::Scene(index) => spawn_row(inner, font, index),
                    }
                }
            });
        });
}

fn spawn_row(inner: &mut ChildSpawnerCommands, font: &Handle<Font>, index: usize) {
    inner
        .spawn((
            Part::Row(index),
            Node {
                height: px(ROW_HEIGHT),
                flex_shrink: 0.0,
                margin: UiRect::horizontal(px(12.0)),
                padding: UiRect::left(px(14.0)),
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(px(9.0)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            RelativeCursorPosition::default(),
        ))
        .with_children(|row| {
            row.spawn((
                Part::AccentBar(index),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(2.0),
                    top: px(10.0),
                    width: px(3.0),
                    height: px(14.0),
                    border_radius: BorderRadius::all(px(1.5)),
                    ..default()
                },
                BackgroundColor(theme::ACCENT),
                Visibility::Hidden,
            ));
            row.spawn(gallery_text(
                GalleryText::Row(index),
                font,
                14.0,
                theme::TEXT_SECONDARY,
            ));
        });
}

fn spawn_footer(drawer: &mut ChildSpawnerCommands, font: &Handle<Font>) {
    drawer
        .spawn((
            Part::Footer,
            Node {
                position_type: PositionType::Absolute,
                bottom: px(0.0),
                left: px(0.0),
                width: percent(100.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::new(px(22.0), px(22.0), px(10.0), px(12.0)),
                border: UiRect::top(px(1.0)),
                ..default()
            },
            BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.08)),
        ))
        .with_children(|footer| {
            footer.spawn((
                gallery_text(GalleryText::FooterTag, font, 11.0, theme::WARM),
                Node {
                    margin: UiRect::top(px(10.0)),
                    ..default()
                },
            ));
            footer.spawn((
                gallery_text(GalleryText::FooterName, font, 19.0, theme::TEXT),
                Node {
                    margin: UiRect::top(px(2.0)),
                    ..default()
                },
            ));
            footer.spawn((
                gallery_text(GalleryText::FooterDesc, font, 12.0, theme::TEXT_SECONDARY),
                Node {
                    margin: UiRect::top(px(6.0)),
                    ..default()
                },
            ));
        });
}

/// Animates the drawer, scrolls the list and mirrors state into the nodes.
#[allow(clippy::too_many_arguments)]
fn sync(
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    demo: Res<Demo>,
    loc: Res<Loc>,
    mut gallery: ResMut<GalleryState>,
    mut parts: Query<(&Part, &mut Node, &mut Visibility, &mut BackgroundColor)>,
    mut texts: Query<(&GalleryText, &mut Text, &mut TextColor)>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let drawer = Drawer::fit(Vec2::new(
        window.resolution.width(),
        window.resolution.height(),
    ));
    let max_scroll = (content_height() + 10.0 - drawer.list).max(0.0);
    let current = index_of(demo.scene());

    // Opening the drawer jumps the list so the running scene is centred.
    if gallery.open && !gallery.was_open {
        gallery.scroll_to_current = true;
    }
    gallery.was_open = gallery.open;

    let target = if gallery.open { 1.0 } else { 0.0 };
    gallery.anim += (target - gallery.anim) * (1.0 - (-time.delta_secs() * 10.0).exp());
    if (target - gallery.anim).abs() < 0.002 {
        gallery.anim = target;
    }

    if gallery.scroll_to_current {
        let centred = offset_of(gallery.selected) - drawer.list * 0.5 + ROW_HEIGHT * 0.5;
        gallery.scroll = centred.clamp(0.0, max_scroll);
        gallery.scroll_goal = gallery.scroll;
        gallery.scroll_to_current = false;
    }
    gallery.scroll_goal = gallery.scroll_goal.clamp(0.0, max_scroll);
    gallery.scroll += (gallery.scroll_goal - gallery.scroll)
        * (1.0 - (-time.delta_secs() * 14.0).exp());
    gallery.scroll = gallery.scroll.clamp(0.0, max_scroll);

    let alpha = gallery.anim;
    let row_alpha =
        |index: usize| row_fade(offset_of(index) - gallery.scroll, drawer.list);

    for (part, mut node, mut visibility, mut background) in &mut parts {
        match *part {
            Part::Root => {
                node.left = px(drawer.left - (1.0 - alpha) * (drawer.width + 40.0));
                node.top = px(drawer.top);
                node.width = px(drawer.width);
                node.height = px(drawer.height);
                let want = if alpha > 0.01 {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                if *visibility != want {
                    *visibility = want;
                }
                let fill = theme::GLASS.with_alpha(theme::GLASS_ALPHA * alpha);
                if background.0 != fill {
                    background.0 = fill;
                }
            }
            Part::List => {
                node.height = px(drawer.list);
            }
            Part::Inner => {
                node.margin = UiRect::top(px(-gallery.scroll));
            }
            Part::Footer => {
                node.height = px(drawer.footer);
            }
            Part::Row(index) => {
                let fade = row_fade(offset_of(index) - gallery.scroll, drawer.list);
                let color = if gallery.selected == index {
                    theme::ACCENT.with_alpha(theme::linear_alpha(0.13) * alpha * fade)
                } else {
                    Color::NONE
                };
                if background.0 != color {
                    background.0 = color;
                }
            }
            Part::AccentBar(index) => {
                let want = if gallery.selected == index {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                if *visibility != want {
                    *visibility = want;
                }
                let color = theme::ACCENT.with_alpha(alpha * row_alpha(index));
                if background.0 != color {
                    background.0 = color;
                }
            }
        }
    }

    let preview = gallery.selected;
    let footer_alpha = if gallery.anim > 0.01 { alpha } else { 0.0 };

    for (slot, mut text, mut color) in &mut texts {
        let (value, base) = match *slot {
            GalleryText::HeaderCount => (
                format!(
                    "{} · {} {}",
                    loc.text(Key::GalleryTitle),
                    Scene::ALL.len(),
                    loc.text(Key::GalleryCount)
                ),
                theme::TEXT_DIM,
            ),
            GalleryText::Heading(category) => {
                (loc.text(category.label()).to_uppercase(), theme::WARM)
            }
            GalleryText::Row(index) => {
                let base = if gallery.selected == index {
                    theme::ACCENT
                } else if index == current {
                    theme::TEXT
                } else {
                    theme::TEXT_SECONDARY
                };
                // The list and the opening picture have to agree about where to
                // begin: the app starts on `Scene::ENTRY`, which sits past the
                // first section, so the row says so instead of leaving the
                // reader to guess why the drawer opens elsewhere.
                let mut name = Scene::ALL[index].name().get(loc.lang).to_owned();
                if Scene::ALL[index] == Scene::ENTRY {
                    name.push_str(" · ");
                    name.push_str(loc.text(Key::GalleryStart));
                }
                (name, base)
            }
            GalleryText::FooterTag => {
                if preview == current {
                    (loc.text(Key::NowPlaying).to_owned(), theme::ACCENT)
                } else {
                    (
                        loc.text(Scene::ALL[preview].category().label())
                            .to_uppercase(),
                        theme::WARM,
                    )
                }
            }
            GalleryText::FooterName => (
                Scene::ALL[preview].name().get(loc.lang).to_owned(),
                theme::TEXT,
            ),
            GalleryText::FooterDesc => {
                let value = if drawer.footer > FOOTER_SHORT {
                    Scene::ALL[preview].tagline().get(loc.lang).to_owned()
                } else {
                    String::new()
                };
                (value, theme::TEXT_SECONDARY)
            }
        };
        if text.0 != value {
            text.0 = value;
        }
        let fade = match *slot {
            GalleryText::Heading(category) => {
                let mut offset = 0.0;
                for row in rows() {
                    if *row == Row::Heading(category) {
                        break;
                    }
                    offset += row_height(*row);
                }
                row_fade(offset - gallery.scroll, drawer.list)
            }
            GalleryText::Row(index) => row_alpha(index),
            _ => 1.0,
        };
        let want = base.with_alpha(footer_alpha * fade);
        if color.0 != want {
            color.0 = want;
        }
    }
}

/// Row under the mouse, if any.
fn hovered_row(parts: &Query<(&Part, &RelativeCursorPosition)>) -> Option<usize> {
    parts.iter().find_map(|(part, cursor)| match part {
        Part::Row(index) if cursor.cursor_over() => Some(*index),
        _ => None,
    })
}

/// `G` toggles, arrows move, `Enter` opens, `Esc` closes.
///
/// `G` and `Esc` come from the shared keymap. The drawer's own `↑`/`↓` and
/// `Enter` stay here: they only mean "move the highlight" and "open the row"
/// while the drawer is up, and the card does not list them.
pub fn gallery_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut gallery: ResMut<GalleryState>,
    mut demo: ResMut<Demo>,
    mut playback: ResMut<Playback>,
) {
    if keymap::pressed(&keys, Action::Gallery) {
        gallery.open = !gallery.open;
        if gallery.open {
            gallery.selected = index_of(demo.scene());
            // Reading the list while the clock runs is noise; the caller
            // restarts playback when it opens a scene.
            playback.playing = false;
        }
        return;
    }
    if !gallery.open {
        return;
    }
    if keymap::pressed(&keys, Action::Close) {
        gallery.open = false;
        return;
    }
    if keys.just_pressed(KeyCode::ArrowDown) {
        gallery.selected = (gallery.selected + 1) % Scene::ALL.len();
    }
    if keys.just_pressed(KeyCode::ArrowUp) {
        gallery.selected = (gallery.selected + Scene::ALL.len() - 1) % Scene::ALL.len();
    }
    if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter) {
        demo.set_scene(Scene::ALL[gallery.selected]);
        playback.enter_scene(demo.speed());
        gallery.open = false;
    }
}

/// Hovering a row moves the highlight, so mouse and keyboard agree.
fn hover(
    mut gallery: ResMut<GalleryState>,
    parts: Query<(&Part, &RelativeCursorPosition)>,
) {
    if !gallery.open {
        return;
    }
    if let Some(index) = hovered_row(&parts)
        && index != gallery.selected
    {
        gallery.selected = index;
    }
}

/// Clicking a row opens it; the drawer only accepts clicks once it is in.
fn click(
    mouse: Res<ButtonInput<MouseButton>>,
    mut gallery: ResMut<GalleryState>,
    mut demo: ResMut<Demo>,
    mut playback: ResMut<Playback>,
    parts: Query<(&Part, &RelativeCursorPosition)>,
) {
    if !gallery.open || gallery.anim < 0.8 || !mouse.just_released(MouseButton::Left) {
        return;
    }
    if let Some(index) = hovered_row(&parts) {
        demo.set_scene(Scene::ALL[index]);
        playback.enter_scene(demo.speed());
        gallery.open = false;
    }
}

/// Wheel over the drawer scrolls the list.
///
/// Desktop reports lines, the browser reports pixels (one notch is ~100), so
/// the delta is normalized to lines first — without this the drawer flies off
/// the list in a single wheel tick on the web build.
fn scroll(
    wheel: Res<AccumulatedMouseScroll>,
    mut gallery: ResMut<GalleryState>,
    root: Query<&RelativeCursorPosition, With<GalleryRoot>>,
) {
    let lines = wheel_lines(&wheel, &MouseScrollPixelsPerLine::default()).y;
    if !gallery.open || lines == 0.0 {
        return;
    }
    if root.single().is_ok_and(|cursor| cursor.cursor_over()) {
        gallery.scroll_goal -= lines * WHEEL_STEP;
    }
}

/// Scroll distance in lines, whatever unit the platform reports.
///
/// Browsers send pixel deltas and desktops send notches; without this the
/// drawer scrolls 100× too fast on the web and not at all elsewhere.
fn wheel_lines(
    wheel: &AccumulatedMouseScroll,
    per_line: &MouseScrollPixelsPerLine,
) -> Vec2 {
    wheel.to_lines(per_line).delta
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_starts_with_the_genetic_code_heading() {
        assert_eq!(rows()[0], Row::Heading(Category::GeneticCode));
        assert_eq!(rows()[1], Row::Scene(0));
    }

    #[test]
    fn every_scene_gets_exactly_one_row() {
        let mut seen = vec![0usize; Scene::ALL.len()];
        for row in rows() {
            if let Row::Scene(index) = row {
                seen[*index] += 1;
            }
        }
        assert!(seen.iter().all(|count| *count == 1));
    }

    #[test]
    fn headings_appear_once_per_category() {
        let headings: Vec<Row> = rows()
            .iter()
            .copied()
            .filter(|row| matches!(row, Row::Heading(_)))
            .collect();
        assert_eq!(
            headings,
            vec![
                Row::Heading(Category::GeneticCode),
                Row::Heading(Category::Basics),
                Row::Heading(Category::Pairwise),
                Row::Heading(Category::Mapping),
                Row::Heading(Category::Phylogeny),
                Row::Heading(Category::Taxonomy),
                Row::Heading(Category::Multiple),
                Row::Heading(Category::Structure),
                Row::Heading(Category::Survey),
                Row::Heading(Category::Probability),
                Row::Heading(Category::Variation),
                Row::Heading(Category::Evolution),
            ]
        );
        // One heading per section: a category split in two would list twice.
        for pair in headings.windows(2) {
            assert_ne!(pair[0], pair[1]);
        }
    }

    #[test]
    fn offsets_count_the_headings() {
        assert_eq!(offset_of(0), HEADING_HEIGHT);
        // The second genetic-code scene shares the first heading.
        assert_eq!(offset_of(1), HEADING_HEIGHT + ROW_HEIGHT);
        // Change opens the second section: two headings and two rows above it.
        let change = Scene::Change.index();
        assert_eq!(
            offset_of(change),
            2.0 * HEADING_HEIGHT + change as f32 * ROW_HEIGHT
        );
        assert!(content_height() > offset_of(Scene::ALL.len() - 1));
    }

    #[test]
    fn the_selection_round_trips_through_the_scene_list() {
        for scene in Scene::ALL {
            assert_eq!(Scene::ALL[index_of(scene)], scene);
        }
    }

    #[test]
    fn the_drawer_fits_the_default_window() {
        let window = Vec2::new(1600.0, 900.0);
        let drawer = Drawer::fit(window);
        assert!(drawer.height <= window.y - TOP - BOTTOM_RESERVE + 0.5);
        assert!(drawer.width >= 180.0);
        assert!(drawer.list > 0.0, "{drawer:?}");
    }

    #[test]
    fn a_tall_window_shows_the_footer_description() {
        let window = Vec2::new(1600.0, 900.0);
        let drawer = Drawer::fit(window);
        assert!(drawer.footer > FOOTER_SHORT);
        // The drawer hugs its content while the band can hold it, and stops at
        // the band once it cannot; the list scrolls in that case, which is what
        // `gallery_scroll` and the scroll-to-current row rely on.
        let band = window.y - TOP - BOTTOM_RESERVE;
        let content = HEADER_HEIGHT + content_height() + drawer.footer + 10.0;
        let expected = content.min(band);
        assert!(
            (drawer.height - expected).abs() < 0.5,
            "the drawer took {} of {expected}: {drawer:?}",
            drawer.height
        );
        assert!(drawer.list > 0.0, "{drawer:?}");
    }

    /// `G` must open the drawer on the first press. Runs the real wiring —
    /// `GalleryPlugin` plus the transport keys from `main` — headless, so a
    /// second registration of `gallery_input` (which toggles the flag twice in
    /// one frame and makes `G` look dead) fails here.
    #[test]
    fn one_g_press_opens_the_drawer() {
        use clap::Parser;

        use crate::cli::Options;
        use crate::hud::{HandoutOpen, HelpOpen, HudHidden, ShotToast};
        use crate::loc::Loc;
        use crate::playback::Playback;
        use crate::scene::Demo;
        use crate::scene::UiFont;

        let options = Options::parse_from(["helixplay", "--scene", "align"]);
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(UiFont {
                text: Handle::default(),
                mono: Handle::default(),
            })
            .insert_resource(Loc::from_option(None))
            .insert_resource(HelpOpen(false))
            .insert_resource(HandoutOpen(false))
            .insert_resource(ButtonInput::<KeyCode>::default())
            .insert_resource(ButtonInput::<MouseButton>::default())
            .insert_resource(AccumulatedMouseScroll::default())
            .insert_resource(GalleryState::opened(false, Scene::Align))
            .insert_resource(Demo::new(&options))
            .insert_resource(Playback::default())
            // The global keys read these two; the HUD plugin is not part of
            // this app either.
            .insert_resource(HudHidden::default())
            .insert_resource(ShotToast::default())
            .add_plugins(GalleryPlugin);
        crate::add_input_systems(&mut app);

        let press_g = |app: &mut App| {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::KeyG);
            app.update();
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .reset_all();
        };

        press_g(&mut app);
        assert!(
            app.world().resource::<GalleryState>().open,
            "one press must open the drawer; two copies cancel out"
        );
        assert!(!app.world().resource::<Playback>().playing);

        press_g(&mut app);
        assert!(
            !app.world().resource::<GalleryState>().open,
            "the second press closes it again"
        );
    }

    /// Browsers report pixels, desktops report notches. Both must land on the
    /// same number of lines, or the drawer jumps a screen per notch on the web.
    /// Same check as starwhirl's `browser_pixel_scroll_matches_one_notch`.
    #[test]
    fn browser_pixel_scroll_matches_one_notch() {
        use bevy::input::mouse::MouseScrollUnit;

        let pixels = MouseScrollPixelsPerLine::default();
        let notch = AccumulatedMouseScroll {
            unit: MouseScrollUnit::Line,
            delta: Vec2::new(0.0, 1.0),
        };
        let web = AccumulatedMouseScroll {
            unit: MouseScrollUnit::Pixel,
            delta: Vec2::new(0.0, 100.0),
        };
        let from_notch = wheel_lines(&notch, &pixels).y;
        let from_pixels = wheel_lines(&web, &pixels).y;
        assert!(from_notch > 0.0);
        assert!(
            (from_pixels - from_notch).abs() < 1e-6,
            "100 px gave {from_pixels} lines, a notch gave {from_notch}"
        );
    }
}
