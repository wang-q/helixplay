//! Scene plugin: the embedded font, layout geometry and per-frame repainting.

mod align_view;
mod codon_view;
mod layout;
mod tree_view;
mod wheel;

pub use codon_view::pick;
pub use layout::{AlignLayout, TreeLayout};
pub use wheel::Wheel;

use bevy::gizmos::config::GizmoConfigStore;
use bevy::prelude::*;
use bevy::sprite_render::ColorMaterial;
use bevy::window::PrimaryWindow;

use crate::demo::{Demo, Scene};
use crate::{Frame, Startup};

/// Marks entities owned by a scene so a rebuild can clear them.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum ViewMarker {
    /// Entity belongs to a table scene: DP, edit distance or alignment.
    Table,
    /// Entity belongs to the tree scene.
    Tree,
    /// Entity belongs to the genetic-code wheel.
    Codon,
}

/// Embedded UI font, shared by the HUD and every scene label.
#[derive(Resource, Clone)]
pub struct UiFont {
    /// Handle to the subset font built by `tools/make_font_subset.py`.
    pub text: Handle<Font>,
}

/// Geometry of the alignment scene for the current window.
#[derive(Resource, Clone, Copy)]
pub struct AlignGeom {
    /// Grid geometry.
    pub layout: AlignLayout,
    /// Logical window size, needed for the result rows.
    pub window: Vec2,
}

impl Default for AlignGeom {
    fn default() -> Self {
        Self {
            layout: AlignLayout::default(),
            window: Vec2::new(1600.0, 900.0),
        }
    }
}

/// Geometry of the tree scene for the current window.
#[derive(Resource, Clone, Copy, Default)]
pub struct TreeGeom {
    /// Matrix and dendrogram geometry.
    pub layout: TreeLayout,
}

/// Geometry of the codon wheel for the current window.
#[derive(Resource, Clone, Copy, Default)]
pub struct CodonGeom {
    /// Rings, radii and hit testing.
    pub wheel: Wheel,
    /// Bumped on every rebuild, so the paint system knows its cache is stale.
    pub rev: u64,
}

/// What the scene entities were last built for.
#[derive(Clone, Copy, PartialEq, Eq)]
struct BuiltKey {
    scene: Scene,
    revision: u64,
    width: u32,
    height: u32,
}

/// Installs the scene systems.
pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AlignGeom>()
            .init_resource::<TreeGeom>()
            .init_resource::<CodonGeom>()
            .add_systems(
                Startup,
                (load_font, configure_gizmos).in_set(Startup::Assets),
            )
            .add_systems(Update, rebuild.in_set(Frame::Build))
            .add_systems(
                Update,
                (
                    align_view::sync.run_if(in_table),
                    tree_view::sync.run_if(in_tree),
                    codon_view::sync.run_if(in_codon),
                )
                    .in_set(Frame::Paint),
            );
    }
}

/// True while one of the table scenes is open.
fn in_table(demo: Res<Demo>) -> bool {
    demo.scene.is_table()
}

/// True while the tree scene is open.
fn in_tree(demo: Res<Demo>) -> bool {
    demo.scene == Scene::Tree
}

/// True while the codon wheel is open.
fn in_codon(demo: Res<Demo>) -> bool {
    demo.scene == Scene::Codon
}

/// Loads the embedded subset font once.
fn load_font(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let text = fonts.add(Font::from_bytes(
        include_bytes!("../../../../assets/fonts/NotoSansSC-subset.ttf").to_vec(),
    ));
    commands.insert_resource(UiFont { text });
}

/// Thickens gizmo lines: the default hairline vanishes on a 4K screen.
fn configure_gizmos(mut store: ResMut<GizmoConfigStore>) {
    let (config, _) = store.config_mut::<DefaultGizmoConfigGroup>();
    config.line.width = 2.5;
}

/// Rebuilds the open scene when the trace, the scene or the window changes.
#[allow(clippy::too_many_arguments)]
fn rebuild(
    mut commands: Commands,
    demo: Res<Demo>,
    font: Option<Res<UiFont>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    existing: Query<Entity, With<ViewMarker>>,
    mut built: Local<Option<BuiltKey>>,
    mut align_geom: ResMut<AlignGeom>,
    mut tree_geom: ResMut<TreeGeom>,
    mut codon_geom: ResMut<CodonGeom>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let Some(font) = font else {
        return;
    };
    let Ok(window) = windows.single() else {
        return;
    };
    let window_size = Vec2::new(window.resolution.width(), window.resolution.height());
    let revision = match demo.scene {
        Scene::Tree => demo.tree_rev,
        _ => demo.table_rev,
    };
    let key = BuiltKey {
        scene: demo.scene,
        revision,
        width: window_size.x as u32,
        height: window_size.y as u32,
    };
    if *built == Some(key) {
        return;
    }

    for entity in &existing {
        commands.entity(entity).despawn();
    }

    match demo.scene {
        Scene::Tree => {
            let leaves = demo.tree.leaves.len();
            let max_height = demo.tree.max_height();
            let layout = TreeLayout::compute(window_size, leaves, max_height);
            tree_view::build(&mut commands, &demo, &font.text, layout);
            *tree_geom = TreeGeom { layout };
        }
        Scene::Codon => {
            let wheel = Wheel::compute(window_size);
            codon_view::build(
                &mut commands,
                wheel,
                &font.text,
                &mut meshes,
                &mut materials,
            );
            *codon_geom = CodonGeom {
                wheel,
                rev: codon_geom.rev + 1,
            };
        }
        _ => {
            let trace = demo.table().expect("table scene carries a trace");
            let layout = AlignLayout::compute(window_size, trace.rows, trace.cols);
            align_view::build(&mut commands, trace, &font.text, layout);
            *align_geom = AlignGeom {
                layout,
                window: window_size,
            };
        }
    }
    *built = Some(key);
}
