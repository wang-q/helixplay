//! The scene as the window sees it: the font, the strip of stills, and the
//! rebuild that mounts it.
//!
//! What a scene *is* lives in `helixplay-scenes`; this module is the host half.
//! It holds the open [`Catalog`] as a resource, tags every entity the scene owns
//! so a rebuild can clear them, and compiles the whole timeline into the reel
//! whenever the scene, its plan or the language changes.

use std::ops::{Deref, DerefMut};

use bevy::prelude::*;
use bevy::sprite_render::ColorMaterial;
use bevy::window::PrimaryWindow;

use helixlang::P;
use helixplay_bevy::reel::{self, Still};
use helixplay_bevy::ui_font::UiFont;
use helixplay_scenes::layout::Frame;
use helixplay_scenes::{Catalog, Catalog as Registry, META};

use crate::{Frame as FrameSet, Startup};

/// The open scene's screens, as a resource.
///
/// The boxes behind it are the content crate's; this wrapper exists only because
/// a resource must be a type this crate owns.
#[derive(Resource)]
pub struct Demo(pub Catalog);

impl Deref for Demo {
    type Target = Registry;

    fn deref(&self) -> &Registry {
        &self.0
    }
}

impl DerefMut for Demo {
    fn deref_mut(&mut self) -> &mut Registry {
        &mut self.0
    }
}

/// Marks entities owned by the open scene so a rebuild can clear them.
///
/// One marker, not one per screen: nothing here branches on which scene owns an
/// entity, only on whether the current rebuild owns it.
#[derive(Component, Clone, Copy)]
pub struct ViewMarker;

/// Whether the frame is drawn over the scene, from `--outline`.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Outline(pub bool);

/// What the scene entities were last built for.
#[derive(Clone, Copy, PartialEq, Eq)]
struct BuiltKey {
    scene: &'static str,
    revision: u64,
    width: u32,
    height: u32,
    lang: helixplay_scenes::Lang,
}

/// Installs the scene systems.
pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Startup,
            (load_font, configure_gizmos).in_set(Startup::Assets),
        )
        .add_systems(Update, rebuild.in_set(FrameSet::Build))
        .add_systems(
            Update,
            helixplay_bevy::reel::play::<crate::playback::Playback>
                .in_set(FrameSet::Paint),
        );
    }
}

/// Draws the current scene's frame over it, when `--outline` asked for one.
///
/// The point is to see whether a scene actually sits in its slots: a table that
/// starts four pixels inside the main slot, a column that drifted into the gap,
/// or a footer line that moved is otherwise only visible by stepping between
/// two screens and trusting your eye. Colours are deliberately not in the
/// theme: this is a measuring tool, and it should never look like part of the
/// picture.
pub fn paint_outline(
    outline: Res<Outline>,
    demo: Res<Demo>,
    windows: Query<&Window>,
    mut gizmos: Gizmos,
) {
    if !outline.0 {
        return;
    }
    let Some(window) = windows.iter().next() else {
        return;
    };
    let template = META[demo.index()].template;
    let frame = Frame::of(P::new(window.width(), window.height()), template);
    let safe = Color::srgb(0.35, 0.85, 1.0);
    let main = Color::srgb(1.0, 0.72, 0.25);
    let rail = Color::srgb(0.55, 1.0, 0.45);
    let foot = Color::srgb(1.0, 0.45, 0.65);

    box_2d(&mut gizmos, frame.main, main);
    if let Some(column) = frame.rail {
        // The safe border only earns its place when there is a second column:
        // it is the edge the column is measured against.
        box_2d(&mut gizmos, frame.safe, safe);
        box_2d(&mut gizmos, column, rail);
    }
    ticks(&mut gizmos, &frame, frame.head, foot);
    if frame.has_foot() {
        for y in [frame.foot.strip, frame.foot.note, frame.foot.closing] {
            ticks(&mut gizmos, &frame, y, foot);
        }
    }
}

/// A reference line, drawn only at the right end.
///
/// A full-width line lands on top of the heading and the footers it is meant to
/// measure — the first version cut straight through "同一个条件做三遍" and made
/// it look like a strikethrough. Even a 44 px tick at the left end covers the
/// first character, because that is where a left-aligned run starts. The right
/// end is the one place a scene leaves empty, so the tick goes there; the safe
/// area's own border already gives the horizontal position.
fn ticks(gizmos: &mut Gizmos, frame: &Frame, y: f32, color: Color) {
    const LENGTH: f32 = 44.0;
    let x = frame.safe.max.x - LENGTH;
    gizmos.line_2d(Vec2::new(x, y), Vec2::new(x + LENGTH, y), color);
}

/// One rectangle, closed.
fn box_2d(gizmos: &mut Gizmos, rect: helixlang::Bounds, color: Color) {
    let (min, max) = (rect.min, rect.max);
    gizmos.linestrip_2d(
        [
            Vec2::new(min.x, min.y),
            Vec2::new(max.x, min.y),
            Vec2::new(max.x, max.y),
            Vec2::new(min.x, max.y),
            Vec2::new(min.x, min.y),
        ],
        color,
    );
}

/// Loads the embedded subset font once.
fn load_font(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let text = fonts.add(Font::from_bytes(helixplay_bevy::ui_font::BYTES.to_vec()));
    // The `default_font` feature inserts Fira Mono at the default asset id, so
    // the default handle already points at it; nothing to add here.
    commands.insert_resource(UiFont {
        text,
        mono: Handle::default(),
    });
}

/// Thickens gizmo lines: the default hairline vanishes on a 4K screen.
fn configure_gizmos(mut store: ResMut<GizmoConfigStore>) {
    let (config, _) = store.config_mut::<DefaultGizmoConfigGroup>();
    config.line.width = 2.5;
}

/// Rebuilds the open scene when the scene, its plan or the window changes.
#[allow(clippy::too_many_arguments)]
fn rebuild(
    mut commands: Commands,
    mut demo: ResMut<Demo>,
    font: Option<Res<UiFont>>,
    loc: Res<crate::loc::Loc>,
    windows: Query<&Window, With<PrimaryWindow>>,
    existing: Query<Entity, With<ViewMarker>>,
    mut built: Local<Option<BuiltKey>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let Some(font) = font else {
        return;
    };
    let Ok(window) = windows.single() else {
        return;
    };
    let window_size = P::new(window.resolution.width(), window.resolution.height());
    let key = BuiltKey {
        scene: demo.scene(),
        revision: demo.current().revision(),
        width: window_size.x as u32,
        height: window_size.y as u32,
        lang: loc.lang,
    };
    if *built == Some(key) {
        return;
    }

    for entity in &existing {
        commands.entity(entity).despawn();
    }

    // The plan is cut from this window before any tick is compiled: a screen's
    // figure reads slots, not the window.
    demo.prepare(window_size);
    let len = demo.timeline_len();
    let mut stills = Vec::with_capacity(len);
    for tick in 0..len {
        stills.push(Still::of(demo.figure(tick, loc.lang)));
    }
    let mut ctx = helixplay_bevy::Ctx {
        commands: &mut commands,
        font: &font.text,
        mono: &font.mono,
        meshes: &mut meshes,
        materials: &mut materials,
    };
    reel::mount(&mut ctx, stills, ViewMarker);
    // A build may bump the revision (the wheel does); store what the state
    // reports now so the next frame sees a stable key instead of rebuilding
    // forever.
    *built = Some(BuiltKey {
        revision: demo.current().revision(),
        ..key
    });
}
