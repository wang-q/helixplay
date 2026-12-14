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
//! - a still is data ([`helixlang::Item`] plus [`Label`] runs), so the same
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
//!
//! The content layer hands over [`helixlang::Figure`]; [`Still::of`] splits the
//! runs out of the marks. A host that writes files (`--stills`) asks
//! [`Still::figure`] for the picture back.

use bevy::prelude::*;
use bevy::sprite_render::{AlphaMode2d, MeshMaterial2d};
use helixlang::{Anchor, Bounds, Item, P, Rgba};

use crate::ui_font::UiFont;
use crate::{ink, textgfx};

/// Depth of the mesh. Text runs sit at `1.0` (`textgfx::Run::draw`), so one
/// number puts the words over the marks.
const INK_Z: f32 = 0.0;

/// One run of text on a still: what it says, where its baseline sits, and how
/// it is set.
#[derive(Clone, Debug)]
pub struct Label {
    /// The string, empty for "not on this tick".
    pub text: String,
    /// Face, as the IR spells it — the app draws `Serif` in the UI face.
    pub face: helixlang::Face,
    /// Font size in logical pixels.
    pub size: f32,
    /// Colour, in the IR's own sRGB.
    pub color: Rgba,
    /// Baseline point, on the anchor edge, in the IR's y-up coordinates.
    pub at: P,
    /// Which horizontal edge `at` refers to.
    pub anchor: Anchor,
    /// How far the run is turned, in degrees, about the middle of its box.
    pub rotate: f32,
    /// Which cut of the face it was measured in: the app draws every cut in
    /// the regular one, but the width the figure used has to travel with it.
    pub cut: helixlang::Cut,
    /// The width the figure measured, when another colour follows on the line.
    pub text_length: Option<f32>,
    /// The window this run is shown through, when it sits inside a `clip`.
    ///
    /// `Text2d` has no scissor, so the window is applied to the *text*: a run
    /// is cut down to the characters the window holds (`textgfx::clipped`).
    pub clip: Option<Bounds>,
}

impl Default for Label {
    fn default() -> Self {
        Self {
            text: String::new(),
            face: helixlang::Face::Ui,
            size: 12.0,
            color: Rgba::rgb(1.0, 1.0, 1.0),
            at: P::new(0.0, 0.0),
            anchor: Anchor::Center,
            rotate: 0.0,
            cut: helixlang::Cut::Plain,
            text_length: None,
            clip: None,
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
    pub fn of(figure: helixlang::Figure) -> Self {
        let mut still = Self::default();
        still.collect(figure.items, None);
        still
    }

    /// Takes the words out of a list of items, under the window they sit in.
    ///
    /// A `clip` folds everything drawn after it into its own list, text
    /// included, so the walk has to descend: a run that is dropped there is a
    /// sentence the SVG keeps and the glass loses.
    fn collect(&mut self, items: Vec<Item>, clip: Option<Bounds>) {
        for item in items {
            match item {
                Item::Text {
                    pos,
                    anchor,
                    text,
                    size,
                    color,
                    face,
                    cut,
                    rotate,
                    text_length,
                } => self.labels.push(Label {
                    text,
                    face,
                    size,
                    color,
                    at: pos,
                    anchor,
                    rotate,
                    cut,
                    text_length,
                    clip,
                }),
                Item::Clip { region, items } => {
                    let window = match (clip, window_of(&region)) {
                        (Some(outer), Some(inner)) => Some(overlap(outer, inner)),
                        (outer, inner) => outer.or(inner),
                    };
                    self.collect(items, window);
                }
                mark => self.items.push(mark),
            }
        }
    }

    /// The still as one figure: marks and words in a single list, which is how
    /// the SVG writer reads a drawing.
    ///
    /// This is what makes a still data rather than entities — the mesh player
    /// takes the marks and the words apart again, but the picture can also be
    /// handed to a file and looked at.
    pub fn figure(&self) -> helixlang::Figure {
        let mut items = self.items.clone();
        for label in &self.labels {
            let text = Item::Text {
                pos: label.at,
                anchor: label.anchor,
                text: label.text.clone(),
                size: label.size,
                color: label.color,
                face: label.face,
                cut: label.cut,
                rotate: label.rotate,
                text_length: label.text_length,
            };
            match label.clip {
                None => items.push(text),
                Some(win) => items.push(Item::Clip {
                    region: Box::new(Item::Rect {
                        min: win.min,
                        max: win.max,
                        radius: 0.0,
                        style: helixlang::Style::default(),
                    }),
                    items: vec![text],
                }),
            }
        }
        helixlang::figure_of_with(items, crate::ui_font::face())
    }
}

/// The window of a clip's region, when it is the rectangle the back end can
/// cut to. Any other region is not guessed at.
fn window_of(item: &Item) -> Option<Bounds> {
    match item {
        Item::Rect { min, max, .. } => Some(Bounds {
            min: P::new(min.x.min(max.x), min.y.min(max.y)),
            max: P::new(min.x.max(max.x), min.y.max(max.y)),
        }),
        _ => None,
    }
}

/// The part of two windows that both hold.
fn overlap(a: Bounds, b: Bounds) -> Bounds {
    Bounds {
        min: P::new(a.min.x.max(b.min.x), a.min.y.max(b.min.y)),
        max: P::new(a.max.x.min(b.max.x), a.max.y.min(b.max.y)),
    }
}

/// The strip of stills behind the open screen, and which one is up.
///
/// Lives on the mesh entity rather than in a resource so it dies with the
/// screen: a scene switch despawns the marker entities, and a reel that stayed
/// behind would be a picture of a screen that is no longer open.
#[derive(Component)]
pub struct Cel {
    /// The strip, in tick order: one still per replayable state.
    stills: Vec<Still>,
    /// Index of the still the mesh and the pool are currently showing;
    /// `usize::MAX` before the first play, so tick zero is not skipped.
    shown: usize,
}

/// Which slot of the text pool this entity is.
#[derive(Component)]
pub struct Slot(usize);

/// Where the player is in the strip.
///
/// The backend does not know the host's clock, only that it can say which tick
/// is up: `Playback` implements this, and so could another host's.
pub trait Clock: Resource {
    /// Integer state to show.
    fn tick(&self) -> usize;
}

/// Spawns the whole reel: one mesh for the marks, one text entity per slot.
///
/// Called from a scene's `paint` — the scene has just built every still, so the
/// tallest still sets the pool's length. Entities are tagged with `marker` so
/// the rebuild system takes them away with the rest of the screen.
pub fn mount<B: Bundle + Clone>(
    ctx: &mut crate::Ctx<'_, '_, '_>,
    stills: Vec<Still>,
    marker: B,
) {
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

    for (index, seed) in seeds.iter().enumerate() {
        textgfx::Run::new(
            &seed.text,
            textgfx::Face::of(seed.face),
            seed.size,
            ink::paint(seed.color),
        )
        .turned(seed.rotate)
        .draw(
            ctx,
            Vec2::new(seed.at.x, seed.at.y),
            seed.anchor,
            (Slot(index), marker.clone()),
        );
    }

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
}

/// Shows the still for the current tick: one mesh repaint, one pass over the
/// text pool. Nothing else runs, and a replay that has not moved costs one
/// comparison.
#[allow(clippy::type_complexity)]
pub fn play<C: Clock>(
    clock: Res<C>,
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
    let tick = clock.tick().min(cel.stills.len() - 1);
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
        let face = textgfx::Face::of(label.face);
        // A clipped run is cut down to what its window shows; a run the window
        // misses is a slot with no label this tick.
        let (shown, at, anchor) = match label.clip {
            Some(win) => match textgfx::clipped(
                &label.text,
                face,
                label.size,
                Vec2::new(label.at.x, label.at.y),
                label.anchor,
                label.rotate,
                win,
            ) {
                Some((text, at, anchor)) => (text, at, anchor),
                None => {
                    *visibility = Visibility::Hidden;
                    continue;
                }
            },
            None => (
                label.text.clone(),
                Vec2::new(label.at.x, label.at.y),
                label.anchor,
            ),
        };
        if text.0 != shown {
            text.0.clone_from(&shown);
        }
        let ink_color = ink::paint(label.color);
        if color.0 != ink_color {
            color.0 = ink_color;
        }
        // The slot is a pool entry, not a label: which label it holds changes
        // with the tick, and so does its face and its size. A slot seeded from
        // a codon at 46 px that now holds a sentence would otherwise set that
        // sentence in Fira Mono at 46 px — and Fira Mono has no CJK glyphs, so
        // the words come out as empty boxes.
        let handle = match face {
            textgfx::Face::Ui => font.text.clone(),
            textgfx::Face::Mono => font.mono.clone(),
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
            face,
            at,
            anchor,
            label.size,
            label.rotate,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_still_is_its_marks_then_its_words() {
        let figure = helixlang::figure_of_with(
            vec![
                Item::Rect {
                    min: P::new(0.0, 0.0),
                    max: P::new(10.0, 4.0),
                    radius: 0.0,
                    style: helixlang::Style {
                        fill: Some(helixlang::Paint::Solid(Rgba::rgb(1.0, 1.0, 1.0))),
                        ..helixlang::Style::default()
                    },
                },
                Item::Text {
                    pos: P::new(3.0, 4.0),
                    anchor: Anchor::East,
                    text: "12".to_owned(),
                    size: 16.0,
                    color: Rgba::rgb(1.0, 1.0, 1.0),
                    face: helixlang::Face::Mono,
                    cut: helixlang::Cut::Plain,
                    rotate: 0.0,
                    text_length: None,
                },
            ],
            crate::ui_font::face(),
        );
        let still = Still::of(figure);
        assert_eq!(still.items.len(), 1, "text is not a mark");
        let label = &still.labels[0];
        assert_eq!(label.text, "12");
        assert_eq!(label.at, P::new(3.0, 4.0));
        assert_eq!(label.anchor, Anchor::East);
        assert_eq!(label.size, 16.0);
    }

    /// A word inside a `clip` is a word the glass draws, under that window.
    /// Before this the nested `Text` was neither a mark nor a label, so the
    /// sentence the SVG kept was a sentence the window lost.
    #[test]
    fn a_clipped_word_is_lifted_with_its_window() {
        let figure = helixlang::figure_of_with(
            vec![Item::Clip {
                region: Box::new(Item::Rect {
                    min: P::new(0.0, 0.0),
                    max: P::new(10.0, 4.0),
                    radius: 0.0,
                    style: helixlang::Style::default(),
                }),
                items: vec![Item::Text {
                    pos: P::new(0.0, 2.0),
                    anchor: Anchor::West,
                    text: "hidden".to_owned(),
                    size: 8.0,
                    color: Rgba::rgb(1.0, 1.0, 1.0),
                    face: helixlang::Face::Ui,
                    cut: helixlang::Cut::Plain,
                    rotate: 0.0,
                    text_length: None,
                }],
            }],
            crate::ui_font::face(),
        );
        let still = Still::of(figure);
        assert!(still.items.is_empty(), "a clip is not a mark of its own");
        assert_eq!(still.labels.len(), 1);
        assert_eq!(
            still.labels[0].clip,
            Some(Bounds {
                min: P::new(0.0, 0.0),
                max: P::new(10.0, 4.0),
            })
        );
    }
}
