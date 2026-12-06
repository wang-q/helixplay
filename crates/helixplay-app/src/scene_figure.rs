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
//! numbers and [`rebind`] overwrites the meshes in place. A label whose text is
//! a `$name` therefore changes by recompiling the file, exactly like a bar
//! whose length is one: the scene supplies the values, and the drawing says
//! where they sit. What a scene still places itself is the text it does not
//! want in the picture at all — a readout on a panel.
//!
//! A screen whose whole picture moves every tick can go further and hand every
//! compiled figure to `scene_reel` instead: `Still::of(figure)` takes the
//! recompile out of the frame loop entirely, because the tick already picked
//! the picture (`fst` does this). Then nobody has to find a label again after a
//! recompile, which is why there is no slot bookkeeping here anymore.
//!
//! A screen that keeps readings beside its drawing — a card, a ledger — does not
//! build those either: [`panel`] reads the row list from the copy file and prints
//! the bag's number under each row's own name, so the scene says what the numbers
//! are and the page says how a panel is laid out and what a row is called.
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
use helixsvg::{Figure, Item, Record, Var, Vars};

use crate::copy;
use crate::ink;
use crate::layout::Frame;
use crate::loc::Lang;
use crate::scene::{BuildCtx, ViewMarker};
use crate::textgfx::Run;
use crate::theme;

/// The page's numbers, under the names a figure lays itself out with.
///
/// A drawing that carries its own layout needs to know one thing about the
/// window: where the page put it. That is the slots, the heading line and — when
/// the template keeps a footer band — its three baselines: the same numbers for
/// every screen, so no scene has to compute them twice or spell them
/// differently.
///
/// A template without a footer band hands out no footer baselines. Those three
/// lines are then the picture's own, and a figure that reads `$foot_strip` on
/// such a page would be laying itself out against a band the page does not keep.
///
/// This is the seam between the two layers: `layout.rs` cuts the window into
/// slots, the figure fills them. What travels is the slot, never the picture —
/// a bar's width, a row's pitch and a card's rows all stay in the file, where
/// the arithmetic is one `let` away from the number they depend on.
pub fn page(frame: &Frame, vars: &mut Vars) {
    let rail = frame.rail.unwrap_or(frame.main);
    let mut put = |name: &str, value: f32| {
        vars.insert(name.to_owned(), Var::Num(f64::from(value)));
    };
    put("page_left", frame.main.min.x);
    put("page_bottom", frame.main.min.y);
    put("page_right", frame.main.max.x);
    put("page_top", frame.main.max.y);
    put("rail_left", rail.min.x);
    put("rail_bottom", rail.min.y);
    put("rail_right", rail.max.x);
    put("rail_top", rail.max.y);
    put("head", frame.head);
    if frame.has_foot() {
        put("foot_strip", frame.foot.strip);
        put("foot_note", frame.foot.note);
        put("foot_closing", frame.foot.closing);
    }
}

/// A number in the bag, under the name the figure spells it with.
///
/// Three kinds of value travel from a scene to a figure: a number the run
/// computed, a colour, a line of prose. Writing `Var::Num(...)` at every call
/// site is a scene spelling the language instead of its own data, so the two
/// that are a single word live here — a colour is written `Var::Word` where it
/// is mixed, because a colour is the one value that arrives as a literal the
/// figure language reads for itself (`accent@0.09`).
///
/// Takes `f32` or `f64`: a slot the page computed is `f32`, a reading the walk
/// computed is `f64`, and the value travels without being narrowed.
pub fn num(vars: &mut Vars, name: &str, value: impl Into<f64>) {
    vars.insert(name.to_owned(), Var::Num(value.into()));
}

/// A line of prose, holes and all. The holes are filled when the figure compiles,
/// from the same bag the drawing reads.
pub fn text(vars: &mut Vars, name: &str, value: &str) {
    vars.insert(name.to_owned(), Var::Text(value.to_owned()));
}

/// A panel of readings: the copy file names the rows, the bag holds the values.
///
/// A card and a ledger are not drawings — none of their arithmetic is about the
/// picture. Each is a list of rows, and each row is a name: the copy file says
/// which rows there are, in what order, in what ink (`card.rows`), and that same
/// name is what the bag holds (`$card:p1` in the figure, `{p1}` in a sentence).
/// So a scene fills the bag and adds a line of prose; the panel prints itself.
///
/// The value travels as the number the bag holds, never as a string: how many
/// places a panel shows is the statement's (`decimals=`, see
/// `docs/HELIXSVG.md`), so one card can print shares to two places and counts
/// to none without this function knowing either.
pub fn panel(vars: &mut Vars, dir: &str, name: &str, lang: Lang) {
    let rows = copy::rows(dir, &format!("{name}.rows"));
    // The file repeats a statement once per entry it is handed, so the count the
    // drawing reads is the file's own list, never a number the scene keeps.
    vars.insert(format!("{name}_rows"), Var::Num(rows.len() as f64));
    let records: Vec<Record> = rows
        .iter()
        .map(|row| {
            let mut record = Record::new();
            record.insert(
                "label".to_owned(),
                Var::Text(row_label(dir, name, row.key, lang)),
            );
            record.insert("value".to_owned(), row_value(row.key, vars));
            record.insert("ink".to_owned(), Var::Word(ink::hex(ink_of(row.ink))));
            record
        })
        .collect();
    vars.insert(name.to_owned(), Var::Records(records));
}

/// A panel row's label: `<panel>.<name>` in the copy file.
fn row_label(dir: &str, panel: &str, name: &str, lang: Lang) -> String {
    let key = format!("{panel}.{name}");
    copy::lookup(dir, &key, lang)
        .unwrap_or_else(|| panic!("assets/scenes/{dir}/copy.zh.txt: no `{key}`"))
        .to_owned()
}

/// One row's number: the bag's value under the row's own name.
///
/// A name the bag does not carry is a blank row: the card stays empty before the
/// walk starts instead of printing zeroes over rows that do not exist yet, and a
/// blank run is zero wide, which keeps the rail's right edge straight.
fn row_value(name: &str, vars: &Vars) -> Var {
    match vars.get(name) {
        Some(Var::Num(value)) => Var::Num(*value),
        Some(_) => panic!("`{name}` 不是数：面板的每一行只印数"),
        None => Var::Text(String::new()),
    }
}

/// The colour a copy row's ink names.
fn ink_of(ink: copy::Ink) -> Color {
    match ink {
        copy::Ink::Secondary => theme::TEXT_SECONDARY,
        copy::Ink::Text => theme::TEXT,
        copy::Ink::Accent => theme::ACCENT,
    }
}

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
static SOURCES: [Source; 11] = [
    Source {
        dir: "dnds",
        src: include_str!("../../../assets/scenes/dnds/figure.hxs"),
    },
    Source {
        dir: "evalue",
        src: include_str!("../../../assets/scenes/evalue/figure.hxs"),
    },
    Source {
        dir: "fdr",
        src: include_str!("../../../assets/scenes/fdr/figure.hxs"),
    },
    Source {
        dir: "ld",
        src: include_str!("../../../assets/scenes/ld/figure.hxs"),
    },
    Source {
        dir: "lambda",
        src: include_str!("../../../assets/scenes/lambda/figure.hxs"),
    },
    Source {
        dir: "spectrum",
        src: include_str!("../../../assets/scenes/spectrum/figure.hxs"),
    },
    Source {
        dir: "phred",
        src: include_str!("../../../assets/scenes/phred/figure.hxs"),
    },
    Source {
        dir: "codon",
        src: include_str!("../../../assets/scenes/codon/figure.hxs"),
    },
    Source {
        dir: "fst",
        src: include_str!("../../../assets/scenes/fst/figure.hxs"),
    },
    Source {
        dir: "edit",
        src: include_str!("../../../assets/scenes/edit/figure.hxs"),
    },
    Source {
        dir: "linkage",
        src: include_str!("../../../assets/scenes/linkage/figure.hxs"),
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
        let built = ink::mesh_of(items);
        // A layer can hold nothing but words — a screen whose drawing is all
        // labels. Spawning a mesh for it is an empty asset, which the renderer
        // warns about on every load, so the layer keeps its depth but not a
        // handle.
        if built.count_vertices() == 0 {
            continue;
        }
        let geometry = ctx.meshes.add(built);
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
    for item in texts(&figure) {
        if let Item::Text {
            pos,
            anchor,
            text,
            size,
            color,
            face,
            rotate,
        } = item
        {
            Run::new(text, ink::face(*face), *size, ink::paint(*color))
                .turned(*rotate)
                .draw(ctx, Vec2::new(pos.x, pos.y), *anchor, marker);
        }
    }
    figure
}

/// Every `text` item of `figure`, in the order it was compiled.
fn texts(figure: &Figure) -> impl Iterator<Item = &Item> {
    figure
        .items
        .iter()
        .filter(|item| matches!(item, Item::Text { .. }))
}

/// Recompiles `dir` against `vars` and overwrites the meshes [`draw`] made.
///
/// Called from a scene's `sync` when the numbers behind the picture move. The
/// words are [`reletter`]'s job: a file whose labels change is compiled once
/// here and handed to both.
pub fn rebind(
    meshes: &mut Assets<Mesh>,
    parts: &mut Query<(&FigurePart, &mut Mesh2d)>,
    dir: &str,
    vars: &Vars,
) -> Figure {
    let fresh = compile(dir, vars);
    let layers = fresh.layers();
    // Bevy does not promise query order, so each entity asks for its own layer
    // by the number the file gave. A layer with no geometry has no entity at
    // all (`draw` skipped it), which is why this is a lookup and not a zip.
    for (part, mut mesh) in parts.iter_mut().filter(|(part, _)| part.dir == dir) {
        let Some(items) = layers.get(part.layer) else {
            continue;
        };
        let built = ink::mesh_of(items);
        if built.count_vertices() == 0 {
            continue;
        }
        ink::repaint_built(meshes, &mut mesh.0, built);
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
