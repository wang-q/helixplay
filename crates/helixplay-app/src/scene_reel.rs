//! A screen cut into stills: one whole picture per tick, played back by index.
//!
//! Every scene before this one is built the other way round — the opening
//! picture is spawned once, and a `sync` system walks the entities on every
//! tick to recolour a box, rewrite a label, move a marker. That shape costs two
//! functions per screen and a naming table (`Part`, `Shape`) so `sync` can find
//! what it means to change, and it can leave a value behind from the tick before
//! (`LESSONS.md` §51): the picture is state, and state drifts.
//!
//! Here a scene says what tick `t` looks like, in full, and nothing else. The
//! whole timeline is built in one pass when the screen is built, and the tick
//! only picks which picture to show. Three consequences worth the price:
//!
//! - the drawing is a function of the tick, so it cannot inherit the last one;
//! - drawing order is source order, so nothing has to be given a depth;
//! - a still is data ([`helixsvg::Item`] plus [`Label`] runs), so the same
//!   picture can go to the mesh, to the SVG writer, or to a test.
//!
//! The vocabulary is the film one: a *still* is one frame, a *reel* is the
//! strip of them, and playing is picking still `tick`.
//!
//! Text is not in the mesh — glyphs come from the text pipeline, not from a
//! rasteriser (`ink.rs` says why) — so a still carries its text runs beside its
//! items, and the player writes them into a pool of `Text2d` entities. The pool
//! is as long as the still that uses the most runs; a still with fewer hides the
//! rest, which is how "this label only exists while the traceback runs" is
//! spelled.

use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::sprite_render::{AlphaMode2d, MeshMaterial2d};
use helixsvg::{Anchor, Arrow, Item, P, svg};

use crate::cli::Options;
use crate::ink;
use crate::playback::Playback;
use crate::scene::{BuildCtx, Demo, UiFont, ViewMarker};
use crate::textgfx::{self, Face};

/// Depth of the mesh. Text runs sit at `1.0` (`textgfx::Run::draw`), so one
/// number puts the words over the marks.
const INK_Z: f32 = 0.0;

/// One run of text on a still: what it says, where its baseline sits, and how
/// it is set.
#[derive(Clone, Debug)]
pub struct Label {
    /// The string, empty for "not on this tick".
    pub text: String,
    /// Face.
    pub face: Face,
    /// Font size in logical pixels.
    pub size: f32,
    /// Colour.
    pub color: Color,
    /// Baseline point, on the anchor edge.
    pub at: Vec2,
    /// Which horizontal edge `at` refers to.
    pub anchor: Anchor,
    /// How far the run is turned, in degrees, about the middle of its box.
    pub rotate: f32,
}

impl Default for Label {
    fn default() -> Self {
        Self {
            text: String::new(),
            face: Face::Ui,
            size: 12.0,
            color: Color::WHITE,
            at: Vec2::ZERO,
            anchor: Anchor::Center,
            rotate: 0.0,
        }
    }
}

/// One tick's whole picture: the marks, then the words that go on them.
#[derive(Clone, Debug, Default)]
pub struct Still {
    /// Marks, back to front.
    pub items: Vec<Item>,
    /// Text runs, in the order the scene says them.
    pub labels: Vec<Label>,
}

impl Still {
    /// The still a compiled figure makes: its marks stay marks, its words
    /// become runs.
    ///
    /// This is how a screen whose drawing is in `assets/scenes/<dir>/figure.hxs`
    /// joins a reel — the file is compiled once per tick against that tick's
    /// numbers, and the result is a still like any other. The split is the same
    /// one [`Still::figure`] undoes, and for the same reason: glyphs come from
    /// the text pipeline, so a word is not a mark.
    pub fn of(figure: helixsvg::Figure) -> Self {
        let mut still = Self::default();
        for item in figure.items {
            match item {
                Item::Text {
                    pos,
                    anchor,
                    text,
                    size,
                    color,
                    face,
                    rotate,
                } => still.labels.push(Label {
                    text,
                    face: ink::face(face),
                    size,
                    color: ink::paint(color),
                    at: Vec2::new(pos.x, pos.y),
                    anchor,
                    rotate,
                }),
                mark => still.items.push(mark),
            }
        }
        still
    }

    /// A filled box centred on `center`.
    pub fn rect(&mut self, center: Vec2, size: Vec2, radius: f32, color: Color) {
        let half = size * 0.5;
        self.items.push(Item::Rect {
            min: P::new(center.x - half.x, center.y - half.y),
            max: P::new(center.x + half.x, center.y + half.y),
            radius,
            style: ink::fill(color),
        });
    }

    /// A stroked circle — a ring, since nothing fills it.
    pub fn ring(&mut self, center: Vec2, r: f32, width: f32, color: Color) {
        self.items.push(Item::Circle {
            center: P::new(center.x, center.y),
            r,
            style: ink::stroke(color, width),
        });
    }

    /// A straight stroke from `from` to `to`.
    pub fn line(&mut self, from: Vec2, to: Vec2, width: f32, color: Color) {
        self.items.push(Item::Line {
            pts: vec![P::new(from.x, from.y), P::new(to.x, to.y)],
            closed: false,
            style: ink::stroke(color, width),
        });
    }

    /// The same, with a head at `to`.
    pub fn arrow(&mut self, from: Vec2, to: Vec2, width: f32, color: Color) {
        let mut style = ink::stroke(color, width);
        style.arrow = Arrow::End;
        self.items.push(Item::Line {
            pts: vec![P::new(from.x, from.y), P::new(to.x, to.y)],
            closed: false,
            style,
        });
    }

    /// The still as one figure: marks and words in a single list, which is how
    /// the SVG writer reads a drawing.
    ///
    /// This is what makes a still data rather than entities — the mesh player
    /// takes the marks and the words apart again, but the picture can also be
    /// handed to a file and looked at.
    pub fn figure(&self) -> helixsvg::Figure {
        let mut items = self.items.clone();
        for label in &self.labels {
            items.push(Item::Text {
                pos: P::new(label.at.x, label.at.y),
                anchor: label.anchor,
                text: label.text.clone(),
                size: label.size,
                color: ink::tone(label.color),
                face: ink::ir_face(label.face),
                rotate: label.rotate,
            });
        }
        helixsvg::figure_of(items)
    }

    /// A run of text with its baseline at `at`.
    pub fn text(
        &mut self,
        text: impl Into<String>,
        face: Face,
        size: f32,
        color: Color,
        at: Vec2,
        anchor: Anchor,
    ) {
        self.labels.push(Label {
            text: text.into(),
            face,
            size,
            color,
            at,
            anchor,
            rotate: 0.0,
        });
    }
}

/// The strip of stills behind the open screen, and which one is up.
///
/// Lives on the mesh entity rather than in a resource so it dies with the
/// screen: a scene switch despawns the marker entities, and a reel that stayed
/// behind would be a picture of a screen that is no longer open.
#[derive(Component)]
pub struct Cel {
    stills: Vec<Still>,
    /// Index of the still the mesh and the pool are currently showing;
    /// `usize::MAX` before the first play, so tick zero is not skipped.
    shown: usize,
}

/// Which slot of the text pool this entity is.
#[derive(Component)]
pub struct Slot(usize);

/// Spawns the whole reel: one mesh for the marks, one text entity per slot.
///
/// Called from a scene's `paint` — the scene has just built every still, so the
/// tallest still sets the pool's length. Entities are tagged with `marker` so
/// the rebuild system takes them away with the rest of the screen.
pub fn mount(ctx: &mut BuildCtx, stills: Vec<Still>, marker: ViewMarker) {
    let items = stills.first().map_or(&[][..], |still| &still.items[..]);
    let geometry = ctx.meshes.add(ink::mesh_of(items));
    // A still's colours carry their own alpha — a track is the accent at 16%,
    // not a darker accent — so the material has to blend. The default
    // `from_color(WHITE)` is opaque and drops every alpha channel to one
    // (`LESSONS.md` §139): a track painted that way is a solid bar, and a
    // cursor band at 9% becomes a slab over the row it marks.
    let material = ctx.materials.add(ColorMaterial {
        color: Color::WHITE,
        alpha_mode: AlphaMode2d::Blend,
        ..default()
    });

    let slots = stills
        .iter()
        .map(|still| still.labels.len())
        .max()
        .unwrap_or(0);
    // Each slot is spawned with the run of the first still that has one, so an
    // empty string still gets that still's face and size.
    let seeds: Vec<Label> = (0..slots)
        .map(|index| {
            stills
                .iter()
                .find_map(|still| still.labels.get(index))
                .cloned()
                .unwrap_or_default()
        })
        .collect();

    ctx.commands.spawn((
        Mesh2d(geometry),
        MeshMaterial2d(material),
        Transform::from_xyz(0.0, 0.0, INK_Z),
        Cel {
            stills,
            shown: usize::MAX,
        },
        marker,
    ));

    for (index, seed) in seeds.iter().enumerate() {
        textgfx::Run::new(&seed.text, seed.face, seed.size, seed.color)
            .turned(seed.rotate)
            .draw(ctx, seed.at, seed.anchor, (Slot(index), marker));
    }
}

/// Shows the still for the current tick: one mesh repaint, one pass over the
/// text pool. Nothing else runs, and a replay that has not moved costs one
/// comparison.
#[allow(clippy::type_complexity)]
pub fn play(
    playback: Res<Playback>,
    font: Res<UiFont>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut cels: Query<(&mut Cel, &mut Mesh2d)>,
    mut slots: Query<
        (
            &Slot,
            &mut Text2d,
            &mut TextColor,
            &mut TextFont,
            &mut Transform,
            &mut Visibility,
        ),
        Without<Cel>,
    >,
) {
    let Ok((mut cel, mut mesh)) = cels.single_mut() else {
        return;
    };
    if cel.stills.is_empty() {
        return;
    }
    let tick = playback.tick().min(cel.stills.len() - 1);
    if cel.shown == tick {
        return;
    }
    cel.shown = tick;

    let still = &cel.stills[tick];
    ink::repaint_of(&mut meshes, &mut mesh.0, &still.items);

    for (slot, mut text, mut color, mut font_of, mut transform, mut visibility) in
        &mut slots
    {
        let Some(label) = still.labels.get(slot.0) else {
            *visibility = Visibility::Hidden;
            continue;
        };
        if text.0 != label.text {
            text.0.clone_from(&label.text);
        }
        if color.0 != label.color {
            color.0 = label.color;
        }
        // The slot is a pool entry, not a label: which label it holds changes
        // with the tick, and so does its face and its size. A slot seeded from
        // a codon at 46 px that now holds a sentence would otherwise set that
        // sentence in Fira Mono at 46 px — and Fira Mono has no CJK glyphs, so
        // the words come out as empty boxes.
        let handle = match label.face {
            Face::Ui => font.text.clone(),
            Face::Mono => font.mono.clone(),
        };
        let handle = FontSource::from(handle);
        if font_of.font != handle {
            font_of.font = handle;
        }
        if font_of.font_size != label.size.into() {
            font_of.font_size = label.size.into();
        }
        *visibility = Visibility::Visible;
        textgfx::pose(
            &mut transform,
            &text.0,
            label.face,
            label.at,
            label.anchor,
            label.size,
            label.rotate,
        );
    }
}

/// How many frames `dump` waits for the reel before calling a screen still-less.
/// The cel is spawned while the scene builds, so two frames is already generous;
/// a few more cost nothing and keep a slow first build from being called empty.
const GRACE_FRAMES: u8 = 4;

/// Writes every still of the open screen into `--stills DIR`, then exits.
///
/// A review tool, not part of the viewer: the whole point of a reel is that the
/// timeline is a list of pictures, and this prints that list so it can be read
/// in a browser, diffed, or put in a handout.
pub fn dump(
    options: Option<Res<Options>>,
    demo: Res<Demo>,
    cels: Query<&Cel>,
    mut written: Local<bool>,
    mut waited: Local<u8>,
    mut exit: MessageWriter<AppExit>,
) {
    if *written {
        return;
    }
    let Some(dir) = options.as_ref().and_then(|options| options.stills.clone()) else {
        return;
    };
    let Ok(cel) = cels.single() else {
        // A screen that draws its own board has no reel, so there is nothing to
        // dump — and a hidden window waiting for a cel that will never come is
        // an invisible hang. Give the build a few frames to spawn one, then say
        // so and leave.
        *waited += 1;
        if *waited >= GRACE_FRAMES {
            warn!(
                "--stills: {} mounts no reel, so it has no stills to write",
                demo.scene().meta().aliases[0]
            );
            *written = true;
            exit.write(AppExit::error());
        }
        return;
    };
    *written = true;

    if let Err(error) = std::fs::create_dir_all(&dir) {
        warn!("--stills: cannot make {}: {error}", dir.display());
        exit.write(AppExit::error());
        return;
    }
    let slug = demo.scene().meta().aliases[0];
    for (index, still) in cel.stills.iter().enumerate() {
        let path = dir.join(format!("{slug}-{index:02}.svg"));
        if let Err(error) = std::fs::write(&path, svg::to_svg(&still.figure())) {
            warn!("--stills: cannot write {}: {error}", path.display());
        }
    }
    info!("--stills: {} stills in {}", cel.stills.len(), dir.display());
    exit.write(AppExit::Success);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The box a still drew, as `(min.x, min.y, max.x, max.y)`.
    fn boxed(still: &Still) -> (f32, f32, f32, f32) {
        match &still.items[0] {
            Item::Rect { min, max, .. } => (min.x, min.y, max.x, max.y),
            other => panic!("expected a box, got {other:?}"),
        }
    }

    #[test]
    fn a_box_is_centred_on_the_point_it_was_given() {
        let mut still = Still::default();
        still.rect(
            Vec2::new(100.0, 50.0),
            Vec2::new(40.0, 20.0),
            0.0,
            Color::WHITE,
        );
        assert_eq!(boxed(&still), (80.0, 40.0, 120.0, 60.0));
    }

    #[test]
    fn a_plain_line_has_no_head_and_an_arrow_has_one_at_the_end() {
        let mut still = Still::default();
        still.line(Vec2::ZERO, Vec2::new(10.0, 0.0), 2.0, Color::WHITE);
        still.arrow(Vec2::ZERO, Vec2::new(10.0, 0.0), 2.0, Color::WHITE);
        let heads: Vec<Arrow> = still
            .items
            .iter()
            .map(|item| match item {
                Item::Line { style, .. } => style.arrow,
                other => panic!("expected a line, got {other:?}"),
            })
            .collect();
        assert_eq!(heads, vec![Arrow::No, Arrow::End]);
    }

    #[test]
    fn a_run_remembers_its_own_point_and_anchor() {
        let mut still = Still::default();
        still.text(
            "12",
            Face::Mono,
            16.0,
            Color::WHITE,
            Vec2::new(3.0, 4.0),
            Anchor::East,
        );
        assert!(still.items.is_empty(), "text is not a mark");
        let label = &still.labels[0];
        assert_eq!(label.text, "12");
        assert_eq!(label.at, Vec2::new(3.0, 4.0));
        assert_eq!(label.anchor, Anchor::East);
    }
}
