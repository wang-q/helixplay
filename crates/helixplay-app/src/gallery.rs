//! Scene gallery: the reference's left drawer with category sections and a
//! live preview footer.
//!
//! Structure and metrics follow `starwhirl/gallery.rs`: a 380-pixel drawer that
//! slides in from the left edge, a header with the wordmark and the scene
//! count, 34-pixel rows with an accent bar on the selected one, and a footer
//! that previews the hovered or running scene. The list is built from
//! `"all"`, so a new scene shows up without touching this file. One
//! section is open at a time — the running scene's, when the drawer opens —
//! and headings are rows the keyboard can land on, so a collapsed section can
//! still be opened without a mouse.

use std::sync::OnceLock;

use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollPixelsPerLine};
use bevy::prelude::*;
use bevy::text::Font;
use bevy::ui::{BorderRadius, Display, Overflow, RelativeCursorPosition, UiRect};
use bevy::window::PrimaryWindow;

use crate::keymap::{self, Action};
use crate::loc::{Key, Loc};
use crate::playback::Playback;
use crate::render::GlassSurface;
use helixplay_bevy::ui_font::UiFont;
use helixplay_scenes::scene::{ENTRY, meta_of, scene_index};
use helixplay_scenes::{Category, META};

use crate::scene::Demo;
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
/// Kept clear of the narrator line.
///
/// The transport used to sit here as well; it moved into the corner panel, but
/// the reserve stays — the drawer should not grow into the sentence's row, and
/// the extra air at the foot costs nothing.
const BOTTOM_RESERVE: f32 = 108.0;
/// Footer height when there is room for the description.
const FOOTER_TALL: f32 = 118.0;
/// Footer height on a short window: tag and name only.
const FOOTER_SHORT: f32 = 64.0;

/// A row the keyboard can land on: a section heading or one of its scenes.
///
/// Headings are selectable on purpose: a collapsed section has no scene rows,
/// so without this the keyboard could never open it again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Selection {
    Heading(Category),
    Scene(usize),
}

impl Selection {
    fn row(self) -> Row {
        match self {
            Selection::Heading(category) => Row::Heading(category),
            Selection::Scene(index) => Row::Scene(index),
        }
    }
}

impl Default for Selection {
    fn default() -> Self {
        Selection::Scene(0)
    }
}

/// What the list should do about the offset on the next layout pass.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum ScrollAsk {
    /// Nothing asked; the wheel owns the offset.
    #[default]
    None,
    /// Just opened: put the highlighted row in the middle.
    Centre,
    /// After a move or a toggle: only bring the row inside the list.
    Reveal,
}

/// Drawer state: open flag, slide animation, cursor and scroll.
#[derive(Resource, Default)]
pub struct GalleryState {
    /// Whether the drawer is open.
    pub open: bool,
    /// Slide-in progress in `0..=1`; the HUD fades the title block with it.
    pub anim: f32,
    selected: Selection,
    /// The one section whose scenes are listed; `None` when every section is shut.
    expanded: Option<Category>,
    scroll: f32,
    scroll_goal: f32,
    scroll_ask: ScrollAsk,
    was_open: bool,
}

impl GalleryState {
    /// State that starts with the drawer open, for screenshots.
    pub fn opened(open: bool, scene: &str) -> Self {
        Self {
            open,
            selected: Selection::Scene(index_of(scene)),
            expanded: Some(meta_of(scene).category),
            ..default()
        }
    }

    /// Opens `category` and shuts the open one, or shuts `category` itself.
    fn toggle(&mut self, category: Category) {
        self.expanded = if self.expanded == Some(category) {
            None
        } else {
            Some(category)
        };
        self.scroll_ask = ScrollAsk::Reveal;
    }

    /// Moves the highlight through the rows that are on screen, wrapping.
    fn move_by(&mut self, delta: isize) {
        let list = selectable(self.expanded);
        // The heading rows are always on screen, so the list is never empty.
        let at = list.iter().position(|item| *item == self.selected);
        let next = match at {
            Some(at) => (at as isize + delta).rem_euclid(list.len() as isize) as usize,
            None => 0,
        };
        self.selected = list[next];
        self.scroll_ask = ScrollAsk::Reveal;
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
        let mut rows = Vec::with_capacity(META.len() + 3);
        let mut current: Option<Category> = None;
        for (index, meta) in META.iter().enumerate() {
            if current != Some(meta.category) {
                current = Some(meta.category);
                rows.push(Row::Heading(meta.category));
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

/// Whether `row` is on screen: headings always, scenes only in the open section.
fn is_visible(row: Row, expanded: Option<Category>) -> bool {
    match row {
        Row::Heading(_) => true,
        Row::Scene(index) => Some(META[index].category) == expanded,
    }
}

/// Every row on screen, in display order.
fn selectable(expanded: Option<Category>) -> Vec<Selection> {
    rows()
        .iter()
        .filter(|row| is_visible(**row, expanded))
        .map(|row| match *row {
            Row::Heading(category) => Selection::Heading(category),
            Row::Scene(index) => Selection::Scene(index),
        })
        .collect()
}

/// Number of scenes under `category`.
fn count_in(category: Category) -> usize {
    META.iter().filter(|meta| meta.category == category).count()
}

/// Total height of the rows on screen.
fn content_height(expanded: Option<Category>) -> f32 {
    rows()
        .iter()
        .filter(|row| is_visible(**row, expanded))
        .map(|row| row_height(*row))
        .sum()
}

/// Vertical offset of `row`, counting only the rows above it that are on screen.
///
/// `None` when the row itself is hidden, so callers cannot take the offset of
/// a collapsed scene for a place to scroll to.
fn offset_of(row: Row, expanded: Option<Category>) -> Option<f32> {
    let mut offset = 0.0;
    for candidate in rows() {
        if *candidate == row {
            return is_visible(row, expanded).then_some(offset);
        }
        if is_visible(*candidate, expanded) {
            offset += row_height(*candidate);
        }
    }
    None
}

/// Index of `id` in [`META`].
fn index_of(id: &str) -> usize {
    scene_index(Some(id)).unwrap_or_else(|| panic!("no scene is called `{id}`"))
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
    fn fit(window: Vec2, expanded: Option<Category>) -> Self {
        let width = DRAWER_WIDTH.min((window.x - MARGIN * 2.0).max(180.0));
        let available = (window.y - TOP - BOTTOM_RESERVE).max(160.0);
        let footer = if available > 440.0 {
            FOOTER_TALL
        } else {
            FOOTER_SHORT
        };
        let content = HEADER_HEIGHT + content_height(expanded) + footer + 10.0;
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
    Heading(Category),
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
                        Row::Heading(category) => spawn_heading(inner, font, category),
                        Row::Scene(index) => spawn_row(inner, font, index),
                    }
                }
            });
        });
}

/// One section heading: a click target that opens or shuts its scenes.
fn spawn_heading(
    inner: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    category: Category,
) {
    inner
        .spawn((
            Part::Heading(category),
            Node {
                height: px(HEADING_HEIGHT),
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
        .with_children(|heading| {
            heading.spawn(gallery_text(
                GalleryText::Heading(category),
                font,
                11.0,
                theme::WARM,
            ));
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
    let drawer = Drawer::fit(
        Vec2::new(window.resolution.width(), window.resolution.height()),
        gallery.expanded,
    );
    let expanded = gallery.expanded;
    let max_scroll = (content_height(expanded) + 10.0 - drawer.list).max(0.0);
    let current = index_of(demo.scene());

    // Opening the drawer puts the running scene in the middle of the list.
    if gallery.open && !gallery.was_open {
        gallery.scroll_ask = ScrollAsk::Centre;
    }
    gallery.was_open = gallery.open;

    let target = if gallery.open { 1.0 } else { 0.0 };
    gallery.anim += (target - gallery.anim) * (1.0 - (-time.delta_secs() * 10.0).exp());
    if (target - gallery.anim).abs() < 0.002 {
        gallery.anim = target;
    }

    let selected = gallery.selected;
    match std::mem::take(&mut gallery.scroll_ask) {
        ScrollAsk::Centre => {
            if let Some(offset) = offset_of(selected.row(), expanded) {
                gallery.scroll = (offset - drawer.list * 0.5 + ROW_HEIGHT * 0.5)
                    .clamp(0.0, max_scroll);
                gallery.scroll_goal = gallery.scroll;
            }
        }
        ScrollAsk::Reveal => {
            if let Some(offset) = offset_of(selected.row(), expanded) {
                let height = row_height(selected.row());
                if offset < gallery.scroll {
                    gallery.scroll = offset;
                } else if offset + height > gallery.scroll + drawer.list {
                    gallery.scroll = offset + height - drawer.list;
                }
                gallery.scroll = gallery.scroll.clamp(0.0, max_scroll);
                gallery.scroll_goal = gallery.scroll;
            }
        }
        ScrollAsk::None => {}
    }
    gallery.scroll_goal = gallery.scroll_goal.clamp(0.0, max_scroll);
    gallery.scroll += (gallery.scroll_goal - gallery.scroll)
        * (1.0 - (-time.delta_secs() * 14.0).exp());
    gallery.scroll = gallery.scroll.clamp(0.0, max_scroll);

    let alpha = gallery.anim;
    let row_alpha = |row: Row| {
        offset_of(row, expanded)
            .map_or(0.0, |offset| row_fade(offset - gallery.scroll, drawer.list))
    };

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
            Part::Heading(category) => {
                let fade = row_alpha(Row::Heading(category));
                let color = if selected == Selection::Heading(category) {
                    theme::ACCENT.with_alpha(theme::linear_alpha(0.11) * alpha * fade)
                } else {
                    Color::NONE
                };
                if background.0 != color {
                    background.0 = color;
                }
            }
            Part::Row(index) => {
                let row = Row::Scene(index);
                let display = if is_visible(row, expanded) {
                    Display::Flex
                } else {
                    Display::None
                };
                if node.display != display {
                    node.display = display;
                }
                let fade = row_alpha(row);
                let color = if display == Display::Flex
                    && selected == Selection::Scene(index)
                {
                    theme::ACCENT.with_alpha(theme::linear_alpha(0.13) * alpha * fade)
                } else {
                    Color::NONE
                };
                if background.0 != color {
                    background.0 = color;
                }
            }
            Part::AccentBar(index) => {
                let lit = selected == Selection::Scene(index)
                    && is_visible(Row::Scene(index), expanded);
                let want = if lit {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                if *visibility != want {
                    *visibility = want;
                }
                let color =
                    theme::ACCENT.with_alpha(alpha * row_alpha(Row::Scene(index)));
                if background.0 != color {
                    background.0 = color;
                }
            }
        }
    }

    let footer_alpha = if gallery.anim > 0.01 { alpha } else { 0.0 };

    for (slot, mut text, mut color) in &mut texts {
        let (value, base) = match *slot {
            GalleryText::HeaderCount => (
                format!(
                    "{} · {} {}",
                    loc.text(Key::GalleryTitle),
                    META.len(),
                    loc.text(Key::GalleryCount)
                ),
                theme::TEXT_DIM,
            ),
            GalleryText::Heading(category) => {
                // ASCII marks only: the UI font may not carry arrows, and a
                // missing glyph would be a box instead of a chevron.
                let mark = if expanded == Some(category) {
                    "- "
                } else {
                    "+ "
                };
                let base = if selected == Selection::Heading(category) {
                    theme::ACCENT
                } else {
                    theme::WARM
                };
                (
                    format!(
                        "{mark}{} · {}",
                        loc.text(crate::loc::category_label(category))
                            .to_uppercase(),
                        count_in(category)
                    ),
                    base,
                )
            }
            GalleryText::Row(index) => {
                let base = if selected == Selection::Scene(index) {
                    theme::ACCENT
                } else if index == current {
                    theme::TEXT
                } else {
                    theme::TEXT_SECONDARY
                };
                // The list and the opening picture have to agree about where to
                // begin: the app starts on `"entry"`, which sits past the
                // first section, so the row says so instead of leaving the
                // reader to guess why the drawer opens elsewhere.
                let mut name = META[index].name.get(loc.lang).to_owned();
                if META[index].id == ENTRY {
                    name.push_str(" · ");
                    name.push_str(loc.text(Key::GalleryStart));
                }
                (name, base)
            }
            GalleryText::FooterTag => match selected {
                Selection::Scene(index) if index == current => {
                    (loc.text(Key::NowPlaying).to_owned(), theme::ACCENT)
                }
                Selection::Scene(index) => (
                    loc.text(crate::loc::category_label(META[index].category))
                        .to_uppercase(),
                    theme::WARM,
                ),
                Selection::Heading(category) => (
                    format!("{} {}", count_in(category), loc.text(Key::GalleryCount)),
                    theme::WARM,
                ),
            },
            GalleryText::FooterName => match selected {
                Selection::Scene(index) => {
                    (META[index].name.get(loc.lang).to_owned(), theme::TEXT)
                }
                Selection::Heading(category) => (
                    loc.text(crate::loc::category_label(category)).to_owned(),
                    theme::TEXT,
                ),
            },
            GalleryText::FooterDesc => {
                let value = if drawer.footer > FOOTER_SHORT {
                    match selected {
                        Selection::Scene(index) => {
                            META[index].tagline.get(loc.lang).to_owned()
                        }
                        Selection::Heading(_) => String::new(),
                    }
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
            GalleryText::Heading(category) => row_alpha(Row::Heading(category)),
            GalleryText::Row(index) => row_alpha(Row::Scene(index)),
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

/// Heading under the mouse, if any.
fn hovered_heading(parts: &Query<(&Part, &RelativeCursorPosition)>) -> Option<Category> {
    parts.iter().find_map(|(part, cursor)| match part {
        Part::Heading(category) if cursor.cursor_over() => Some(*category),
        _ => None,
    })
}

/// `G` toggles, arrows move, `Enter` opens a scene or a section, `Esc` closes.
///
/// `G` and `Esc` come from the shared keymap. The drawer's own `↑`/`↓` and
/// `Enter` stay here: they only mean "move the highlight" and "act on the
/// highlighted row" while the drawer is up, and the card does not list them.
/// A heading is a row too, so `Enter` on one opens or shuts its section.
pub fn gallery_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut gallery: ResMut<GalleryState>,
    mut demo: ResMut<Demo>,
    mut playback: ResMut<Playback>,
) {
    if keymap::pressed(&keys, Action::Gallery) {
        gallery.open = !gallery.open;
        if gallery.open {
            let scene = demo.scene();
            gallery.selected = Selection::Scene(index_of(scene));
            gallery.expanded = Some(meta_of(scene).category);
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
        gallery.move_by(1);
    }
    if keys.just_pressed(KeyCode::ArrowUp) {
        gallery.move_by(-1);
    }
    if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter) {
        match gallery.selected {
            Selection::Heading(category) => gallery.toggle(category),
            Selection::Scene(index) => {
                demo.set_scene(META[index].id);
                playback.enter_scene(demo.speed());
                gallery.open = false;
            }
        }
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
    if let Some(index) = hovered_row(&parts) {
        let selected = Selection::Scene(index);
        if gallery.selected != selected {
            gallery.selected = selected;
        }
    } else if let Some(category) = hovered_heading(&parts) {
        let selected = Selection::Heading(category);
        if gallery.selected != selected {
            gallery.selected = selected;
        }
    }
}

/// Clicking a scene opens it, clicking a heading opens or shuts its section;
/// the drawer only accepts clicks once it is in.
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
        demo.set_scene(META[index].id);
        playback.enter_scene(demo.speed());
        gallery.open = false;
    } else if let Some(category) = hovered_heading(&parts) {
        gallery.selected = Selection::Heading(category);
        gallery.toggle(category);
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

    /// The categories in `META` order, one heading apiece.
    ///
    /// The drawer builds its rows by the same walk, so this is a reading of the
    /// content table, not a second list to keep in step.
    fn sections() -> Vec<Category> {
        let mut order: Vec<Category> = Vec::new();
        for meta in META {
            if order.last() != Some(&meta.category) {
                order.push(meta.category);
            }
        }
        order
    }

    #[test]
    fn the_list_starts_with_the_genetic_code_heading() {
        assert_eq!(rows()[0], Row::Heading(Category::GeneticCode));
        assert_eq!(rows()[1], Row::Scene(0));
    }

    #[test]
    fn every_scene_gets_exactly_one_row() {
        let mut seen = vec![0usize; META.len()];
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
        // The expectation is walked from `META`, not listed: a new category is
        // a row in that table, and this test is what proves the drawer needs
        // nothing else (`SPLIT.md` §5 S5).
        let want: Vec<Row> = sections().into_iter().map(Row::Heading).collect();
        assert_eq!(headings, want);
    }

    #[test]
    fn offsets_count_only_the_rows_on_screen() {
        let open = Some(Category::GeneticCode);
        assert_eq!(offset_of(Row::Scene(0), open), Some(HEADING_HEIGHT));
        // The second genetic-code scene shares the first heading.
        assert_eq!(
            offset_of(Row::Scene(1), open),
            Some(HEADING_HEIGHT + ROW_HEIGHT)
        );
        // Every other section is shut, so its scenes have no place to scroll to.
        assert_eq!(offset_of(Row::Scene(index_of("change")), open), None);
        assert_eq!(
            offset_of(Row::Heading(Category::Basics), open),
            Some(HEADING_HEIGHT + 3.0 * ROW_HEIGHT)
        );
        assert_eq!(
            content_height(open),
            HEADING_HEIGHT * sections().len() as f32 + ROW_HEIGHT * 3.0
        );
    }

    #[test]
    fn the_open_section_holds_the_running_scene() {
        let gallery = GalleryState::opened(false, "align");
        assert_eq!(gallery.expanded, Some(Category::Pairwise));
        assert_eq!(gallery.selected, Selection::Scene(index_of("align")));
    }

    #[test]
    fn a_shut_drawer_lists_only_headings() {
        assert_eq!(content_height(None), HEADING_HEIGHT * 10.0);
        assert_eq!(selectable(None).len(), 10);
    }

    #[test]
    fn toggling_a_heading_shuts_the_open_section() {
        let mut gallery = GalleryState::opened(true, "align");
        gallery.toggle(Category::Pairwise);
        assert_eq!(gallery.expanded, None);
        gallery.toggle(Category::Phylogeny);
        assert_eq!(gallery.expanded, Some(Category::Phylogeny));
    }

    #[test]
    fn arrows_skip_the_scenes_of_closed_sections() {
        // Wave is the last pairwise scene; the sections below it are shut, so
        // the next rows are headings, not their scenes.
        let mut gallery = GalleryState::opened(true, "wave");
        assert_eq!(gallery.expanded, Some(Category::Pairwise));
        gallery.move_by(1);
        assert_eq!(gallery.selected, Selection::Heading(Category::Mapping));
        gallery.move_by(1);
        assert_eq!(gallery.selected, Selection::Heading(Category::Phylogeny));
        gallery.move_by(-1);
        assert_eq!(gallery.selected, Selection::Heading(Category::Mapping));
    }

    #[test]
    fn the_selection_round_trips_through_the_scene_list() {
        for meta in META {
            assert!(std::ptr::eq(META[index_of(meta.id)], meta));
        }
    }

    #[test]
    fn the_drawer_fits_the_default_window() {
        let window = Vec2::new(1600.0, 900.0);
        let drawer = Drawer::fit(window, Some(Category::Pairwise));
        assert!(drawer.height <= window.y - TOP - BOTTOM_RESERVE + 0.5);
        assert!(drawer.width >= 180.0);
        assert!(drawer.list > 0.0, "{drawer:?}");
    }

    #[test]
    fn a_tall_window_shows_the_footer_description() {
        let window = Vec2::new(1600.0, 900.0);
        let expanded = Some(Category::Pairwise);
        let drawer = Drawer::fit(window, expanded);
        assert!(drawer.footer > FOOTER_SHORT);
        // The drawer hugs its content while the band can hold it, and stops at
        // the band once it cannot; the list scrolls in that case, which is what
        // the scroll request and the fade rely on.
        let band = window.y - TOP - BOTTOM_RESERVE;
        let content = HEADER_HEIGHT + content_height(expanded) + drawer.footer + 10.0;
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
        use helixplay_bevy::ui_font::UiFont;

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
            .insert_resource(GalleryState::opened(false, "align"))
            .insert_resource(Demo(helixplay_scenes::Catalog::new(&options.opening())))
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
