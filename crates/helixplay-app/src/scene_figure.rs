//! Scene drawings that live in `assets/scenes/`, not in the scene's Rust file.
//!
//! A scene's picture is two things at once: a drawing (what is where, in which
//! weight and colour, labelled with which words) and a set of numbers that the
//! run produces (where this axis stands in this window, what this language calls
//! it). The second part is the scene's job; the first is not, and keeping it in
//! Rust means every change to a margin, a tick row or a dashed rule is a
//! recompile and a diff in the middle of the drawing code.
//!
//! So a scene may ship one figure file:
//!
//! ```text
//! assets/scenes/evalue/figure.hxs
//! ```
//!
//! The scene compiles it against its own numbers ([`helixsvg::Vars`]), inks the
//! result and lets the text items go through the text pipeline. What moves is
//! the *drawing*: what is drawn, in what order, in which colour and face, and
//! which words it carries. What stays is the *data*: every number in the file
//! arrives as a `$name`, and a scene that has a column of them hands over a run
//! instead of a loop (`docs/HELIXSVG.md` §2.9).
//!
//! A file may name layers (`layer 0; layer 1; …`). Each becomes its own mesh,
//! because a mesh has one depth and a rule that has to sit over the bars cannot
//! share theirs. The file says which marks belong together; [`draw`] is given
//! the depths, because what the drawing shares the screen with is the scene's
//! knowledge and nobody else's.
//!
//! A figure that changes with the run — a bar chart whose bars follow a dial —
//! is not rewritten into Rust for it: the scene recompiles the file with fresh
//! numbers and [`rebind`] overwrites the meshes in place. Text is placed once
//! and not re-spawned, so a scene that rebinds must keep the file's words the
//! same; the words that change belong on a [`Figure`] of their own or in the
//! scene's own text.
//!
//! Files are embedded with `include_str!`, the same way the copy files under
//! `assets/scenes/<scene>/copy.*.txt` are: the desktop build and the browser
//! build then read exactly the same bytes. Editing a figure still needs a
//! rebuild — that is the price of one binary, not a decision about where the
//! drawing lives.
//!
//! **`tools/make_font_subset.py` reads these files too.** A character the
//! embedded font does not have is skipped silently when the text is drawn, so a
//! label added here without rerunning that script shows up as gaps.

use bevy::mesh::Mesh2d;
use bevy::prelude::*;
use bevy::sprite_render::{AlphaMode2d, ColorMaterial, MeshMaterial2d};
use helixsvg::{Figure, Item, Vars};

use crate::ink;
use crate::scene::{BuildCtx, ViewMarker};
use crate::textgfx::{Face, Run};

/// Which layer of which scene's figure an entity is.
///
/// Spawned with every mesh [`draw`] makes, so [`rebind`] can find them again
/// without the scene holding on to handles.
#[derive(Component, Clone, Copy, Debug)]
pub struct FigurePart {
    /// Directory under `assets/scenes/`.
    pub dir: &'static str,
    /// Layer number, as the file spells it.
    pub layer: usize,
}

/// One scene whose figure lives under `assets/scenes/`.
struct Source {
    /// Directory under `assets/scenes/`, which is also the scene's name.
    dir: &'static str,
    /// The figure source, embedded.
    src: &'static str,
}

/// Every scene that has moved its drawing out of Rust.
///
/// Adding a row is the whole cost of moving the next one; the scene then draws
/// through [`draw`] instead of spawning its own shapes.
static SOURCES: [Source; 3] = [
    Source {
        dir: "evalue",
        src: include_str!("../../../assets/scenes/evalue/figure.hxs"),
    },
    Source {
        dir: "spectrum",
        src: include_str!("../../../assets/scenes/spectrum/figure.hxs"),
    },
    Source {
        dir: "phred",
        src: include_str!("../../../assets/scenes/phred/figure.hxs"),
    },
];

/// `assets/scenes/<dir>/figure.hxs`, for the messages.
pub fn path(dir: &str) -> String {
    format!("assets/scenes/{dir}/figure.hxs")
}

/// The source of `dir`, when that scene has one.
pub fn source(dir: &str) -> Option<&'static str> {
    SOURCES
        .iter()
        .find(|source| source.dir == dir)
        .map(|source| source.src)
}

/// Compiles the figure of `dir` against `vars`.
///
/// A figure that does not compile is a bug in the build, not a state the screen
/// can show: the file ships inside the binary, so every error is one the author
/// could have seen before running it. The panic names the file and the line the
/// language points at.
pub fn compile(dir: &str, vars: &Vars) -> Figure {
    let src = source(dir).unwrap_or_else(|| panic!("没有 {} 这张图", path(dir)));
    match helixsvg::compile_with(src, vars) {
        Ok(figure) => figure,
        Err(diags) => {
            let lines: Vec<String> = diags
                .iter()
                .map(|diag| format!("{}:{diag}", path(dir)))
                .collect();
            panic!("{}", lines.join("\n"));
        }
    }
}

/// Draws the figure of `dir`, one mesh per layer, plus its text.
///
/// `depths` is read one entry per layer the file names; a file with no `layer`
/// statement is one mesh at `depths[0]`. Too few depths is a mistake in the
/// build, not a state the screen can show, and it panics the same way a figure
/// that does not compile does.
///
/// Returns the compiled figure so the caller can line live marks up with it:
/// `figure.names` holds every `point` the file named, which is how a scene puts
/// a moving marker on a joint the drawing owns.
///
/// The text goes through [`Run`] rather than into the mesh — glyphs come from
/// the text pipeline, and carrying a rasteriser into `ink` would be a much
/// larger thing than a figure needs. Text sits at the depth `Run` always uses.
pub fn draw(
    ctx: &mut BuildCtx,
    dir: &str,
    vars: &Vars,
    marker: ViewMarker,
    depths: &[f32],
) -> Figure {
    let figure = compile(dir, vars);
    // A figure's colours carry their own alpha — a grid hairline is a colour at
    // 18%, not a darker colour — so the material has to blend. The default
    // `from_color(WHITE)` is opaque and drops every alpha channel to one, which
    // turned the plot's ladder into eight solid lines.
    let material = ctx.materials.add(ColorMaterial {
        color: Color::WHITE,
        alpha_mode: AlphaMode2d::Blend,
        ..default()
    });
    let layers = figure.layers();
    for (layer, items) in layers.iter().enumerate() {
        let Some(z) = depths.get(layer).copied() else {
            panic!(
                "{} 有 {} 层，但只给了 {} 个深度",
                path(dir),
                layers.len(),
                depths.len()
            );
        };
        let geometry = ctx.meshes.add(ink::mesh_of(items));
        ctx.commands.spawn((
            Mesh2d(geometry),
            MeshMaterial2d(material.clone()),
            Transform::from_xyz(0.0, 0.0, z),
            marker,
            FigurePart {
                dir: source_dir(dir),
                layer,
            },
        ));
    }
    for item in &figure.items {
        if let Item::Text {
            pos,
            anchor,
            text,
            size,
            color,
            face,
        } = item
        {
            Run::new(text, face_of(*face), *size, paint(*color)).draw(
                ctx,
                Vec2::new(pos.x, pos.y),
                *anchor,
                marker,
            );
        }
    }
    figure
}

/// Recompiles `dir` against `vars` and overwrites the meshes [`draw`] made.
///
/// Called from a scene's `sync` when the numbers behind the picture move. The
/// text is not touched: [`draw`] placed it once, and a rebinding scene keeps
/// its file's words fixed (the words that change are the scene's own).
pub fn rebind(
    meshes: &mut Assets<Mesh>,
    parts: &mut Query<(&FigurePart, &mut Mesh2d)>,
    dir: &str,
    vars: &Vars,
) -> Figure {
    let fresh = compile(dir, vars);
    // Bevy does not promise query order, and a layer's mesh has to land on the
    // layer's entity: sort by the number the file gave.
    let mut slots: Vec<(usize, Mut<Mesh2d>)> = parts
        .iter_mut()
        .filter(|(part, _)| part.dir == dir)
        .map(|(part, mesh)| (part.layer, mesh))
        .collect();
    slots.sort_by_key(|(layer, _)| *layer);
    for ((_, mut mesh), items) in slots.into_iter().zip(fresh.layers()) {
        ink::repaint_of(meshes, &mut mesh.0, items);
    }
    fresh
}

/// A number for "the run behind this drawing", for deciding when to rebuild it.
///
/// A scene hands over the few numbers it would otherwise compare one by one —
/// the score, the bins, the layout — and gets back something it can keep in a
/// `Local` between frames. Not a hash of the `Vars`: building those allocates
/// once per mark. FNV-1a, because a collision here costs one stale frame.
pub fn fingerprint(values: impl IntoIterator<Item = u64>) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for value in values {
        h = (h ^ value).wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// The registration of `dir`, which is also its directory name.
///
/// A `&'static str` for [`FigurePart`]: the table is static, so a scene's
/// directory outlives every entity on screen.
fn source_dir(dir: &str) -> &'static str {
    SOURCES
        .iter()
        .find(|source| source.dir == dir)
        .map(|source| source.dir)
        .unwrap_or_else(|| panic!("没有 {} 这张图", path(dir)))
}

/// The app's face for the IR's.
fn face_of(face: helixsvg::Face) -> Face {
    match face {
        helixsvg::Face::Ui => Face::Ui,
        helixsvg::Face::Mono => Face::Mono,
    }
}

/// A colour from the IR's.
///
/// The two are the same numbers by construction (`helixsvg::palette` mirrors
/// `theme.rs`), so this is a change of type, not a conversion of value.
fn paint(color: helixsvg::Rgba) -> Color {
    Color::srgba(color.r, color.g, color.b, color.a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scene_without_a_file_has_no_source() {
        assert!(source("no-such-scene").is_none());
        assert!(source("evalue").is_some());
        assert!(source("spectrum").is_some());
    }

    #[test]
    fn a_fingerprint_notices_one_changed_number() {
        assert_eq!(fingerprint([1, 2, 3]), fingerprint([1, 2, 3]));
        assert_ne!(fingerprint([1, 2, 3]), fingerprint([1, 2, 4]));
        // Order counts: two runs of the same numbers are different pictures.
        assert_ne!(fingerprint([1, 2]), fingerprint([2, 1]));
    }
}
