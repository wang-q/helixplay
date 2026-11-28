//! Genetic code scene: the NHGRI wheel, lit one reading step at a time.
//!
//! Four rings share one centre: the first base, the second base, the third base
//! and the amino acid the triplet codes for. The playback clock is the reading
//! order, so `tick 0` lights the first ring, `tick 3` reaches the amino acid.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, Mesh, Mesh2d, PrimitiveTopology};
use bevy::prelude::*;
use bevy::sprite_render::{ColorMaterial, MeshMaterial2d};
use helixplay_core::codon::{Base, Codon, spans};

use crate::demo::Demo;
use crate::playback::Playback;
use crate::theme;
use crate::view::wheel::{Wedge, Wheel};
use crate::view::{CodonGeom, ViewMarker};

/// Ring count: first base, second base, third base, amino acid.
pub const RINGS: usize = 4;

/// Text on a lit wedge: the fills are bright, so the glyphs go dark.
const INK: Color = Color::srgb(0.03, 0.04, 0.06);
/// How far an unlit wedge is pulled towards the background.
const UNLIT: f32 = 0.70;

/// One wedge of the wheel.
#[derive(Component)]
pub struct WedgeSlot {
    /// Ring index, `0` = first base.
    pub ring: usize,
    /// First slot the wedge covers.
    pub slot: usize,
    /// How many slots it covers: `1` everywhere but the amino-acid band, where
    /// adjacent codons of one family are merged into a single block.
    pub len: usize,
}

/// The label sitting on a wedge.
#[derive(Component)]
pub struct WedgeLabel {
    /// Ring index, `0` = first base.
    pub ring: usize,
    /// First slot of the wedge.
    pub slot: usize,
    /// Slots covered by the wedge.
    pub len: usize,
}

/// Every wedge the wheel draws, as `(ring, first slot, slot count)`.
///
/// The three base rings get one wedge per slot; the amino-acid band gets one
/// per run, which is how the printed wheel merges `Leu` into two blocks instead
/// of six identical slices.
pub fn wedges() -> Vec<(usize, usize, usize)> {
    let mut out = Vec::new();
    for ring in 0..RINGS {
        if ring == RINGS - 1 {
            out.extend(spans().into_iter().map(|span| (ring, span.start, span.len)));
        } else {
            out.extend((0..Wheel::slots(ring)).map(|slot| (ring, slot, 1)));
        }
    }
    out
}

/// Spawns the wheel: one mesh and one label per wedge.
pub fn build(
    commands: &mut Commands,
    wheel: Wheel,
    font: &Handle<Font>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ColorMaterial>,
) {
    let mut painter = Painter {
        wheel,
        font,
        meshes,
        materials,
    };
    for (ring, slot, len) in wedges() {
        painter.spawn(commands, ring, slot, len);
    }
}

/// Everything a block needs besides the entity itself, kept together so the
/// per-block routine stays a plain `(ring, slot, len)` call.
struct Painter<'a> {
    wheel: Wheel,
    font: &'a Handle<Font>,
    meshes: &'a mut Assets<Mesh>,
    materials: &'a mut Assets<ColorMaterial>,
}

impl Painter<'_> {
    /// One block of the wheel: fill plus its single label.
    fn spawn(&mut self, commands: &mut Commands, ring: usize, slot: usize, len: usize) {
        let wedge = self.wheel.wedge_range(ring, slot, len);
        let material = self
            .materials
            .add(ColorMaterial::from_color(theme::NEUTRAL));
        commands.spawn((
            Mesh2d(self.meshes.add(wedge_mesh(&wedge))),
            MeshMaterial2d(material),
            Transform::from_xyz(0.0, 0.0, ring as f32),
            WedgeSlot { ring, slot, len },
            ViewMarker::Codon,
        ));

        let center = self.wheel.span_center(ring, slot, len);
        // Only the four first-base letters stay upright; every finer ring reads
        // along its radius, the way the printed wheel does.
        let rotation = if ring >= 1 {
            self.wheel.span_rotation(ring, slot, len)
        } else {
            Quat::IDENTITY
        };
        commands.spawn((
            Text2d::new(label_text(ring, slot)),
            TextFont {
                font: self.font.clone().into(),
                font_size: self.wheel.label_size(ring).into(),
                ..default()
            },
            TextColor(theme::TEXT),
            Transform::from_xyz(center.x, center.y, 10.0 + ring as f32)
                .with_rotation(rotation),
            WedgeLabel { ring, slot, len },
            ViewMarker::Codon,
        ));
    }
}

/// Repaints the wheel when the codon, the reading step or the build changes.
pub fn sync(
    demo: Res<Demo>,
    playback: Res<Playback>,
    geom: Res<CodonGeom>,
    wedges: Query<(&WedgeSlot, &MeshMaterial2d<ColorMaterial>)>,
    mut labels: Query<(&WedgeLabel, &mut TextColor)>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut painted: Local<Option<(Codon, usize, u64)>>,
) {
    let codon = demo.codon;
    let tick = playback.tick();
    let state = (codon, tick, geom.rev);
    if *painted == Some(state) {
        return;
    }
    *painted = Some(state);

    for (wedge, material_handle) in &wedges {
        let lit = is_lit(wedge.ring, wedge.slot, wedge.len, codon, tick);
        if let Some(mut material) = materials.get_mut(&material_handle.0) {
            material.color = fill(wedge.ring, wedge.slot, lit);
        }
    }
    for (label, mut color) in &mut labels {
        let lit = is_lit(label.ring, label.slot, label.len, codon, tick);
        *color = TextColor(if lit { INK } else { theme::TEXT });
    }
}

/// Codon the wheel would read if the reader clicked at `point`.
///
/// Clicking a base ring changes only that base, so the other two stay where the
/// reader put them; clicking the amino-acid band takes the whole triplet.
pub fn pick(wheel: &Wheel, current: Codon, point: Vec2) -> Option<Codon> {
    let hit = wheel.hit(point)?;
    Some(match hit.ring {
        0 => Codon::new(Base::ALL[hit.slot % 4], current.second, current.third),
        1 => Codon::new(
            Base::ALL[hit.slot / 4 % 4],
            Base::ALL[hit.slot % 4],
            current.third,
        ),
        _ => Codon::from_index(hit.slot),
    })
}

/// True when the reading step has reached this wedge.
///
/// `slot` is the wedge's first slot and `len` how many it covers, so a merged
/// block of the amino-acid band lights as a whole — that is the point of
/// merging: one family, one highlight.
fn is_lit(ring: usize, slot: usize, len: usize, codon: Codon, tick: usize) -> bool {
    match ring {
        0 => slot == codon.first.index(),
        1 => slot == codon.first.index() * 4 + codon.second.index() && tick >= 1,
        2 => slot == codon.index() && tick >= 2,
        _ => tick >= 3 && (slot..slot + len).contains(&codon.index()),
    }
}

/// Fill colour of a wedge, brightened when the reading step has reached it.
fn fill(ring: usize, slot: usize, lit: bool) -> Color {
    let own = own_color(ring, slot);
    if lit {
        theme::mix(own, Color::srgb(1.0, 1.0, 1.0), 0.14)
    } else {
        theme::mix(own, theme::BG, UNLIT)
    }
}

/// The unpainted colour of a wedge: base hues on the rings, family hues outside.
fn own_color(ring: usize, slot: usize) -> Color {
    match ring {
        0 => theme::BASE_COLORS[slot % 4],
        1 | 2 => theme::BASE_COLORS[slot % 4],
        _ => {
            let acid = Codon::from_index(slot).amino();
            theme::group_color(acid.group(), acid.index())
        }
    }
}

/// Glyph on a wedge: a base letter, or the amino acid's three-letter code.
fn label_text(ring: usize, slot: usize) -> String {
    match ring {
        0 => Base::ALL[slot % 4].letter().to_string(),
        1 | 2 => Base::ALL[slot % 4].letter().to_string(),
        _ => Codon::from_index(slot).amino().triplet().to_string(),
    }
}

/// Triangulates a ring segment as a strip between its two edges.
fn wedge_mesh(wedge: &Wedge) -> Mesh {
    let count = wedge.outer.len();
    let mut positions = Vec::with_capacity(count * 2);
    for (outer, inner) in wedge.outer.iter().zip(wedge.inner.iter()) {
        positions.push([outer.x, outer.y, 0.0]);
        positions.push([inner.x, inner.y, 0.0]);
    }
    let mut indices = Vec::with_capacity((count - 1) * 6);
    for step in 0..count.saturating_sub(1) {
        let base = (step * 2) as u32;
        indices.extend_from_slice(&[
            base,
            base + 1,
            base + 2,
            base + 2,
            base + 1,
            base + 3,
        ]);
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    use helixplay_core::codon::AminoAcid;

    fn wheel() -> Wheel {
        Wheel::compute(Vec2::new(1600.0, 900.0))
    }

    /// Blocks of the amino-acid band for one family, as `(first slot, len)`.
    fn blocks(acid: AminoAcid) -> Vec<(usize, usize)> {
        wedges()
            .into_iter()
            .filter(|(ring, slot, _)| {
                *ring == RINGS - 1 && Codon::from_index(*slot).amino() == acid
            })
            .map(|(_, slot, len)| (slot, len))
            .collect()
    }

    #[test]
    fn the_band_merges_adjacent_codons_of_one_family() {
        // 4 + 16 + 64 slots on the base rings, but only 25 runs on the band:
        // the printed wheel labels a block once, not once per codon.
        assert_eq!(wedges().len(), 4 + 16 + 64 + 25);
        assert_eq!(blocks(AminoAcid::Leu), vec![(2, 2), (16, 4)]);
        assert_eq!(blocks(AminoAcid::Ser), vec![(4, 4), (44, 2)]);
        // Six codons, two blocks — not six slices reading "Leu" six times.
        assert_eq!(blocks(AminoAcid::Leu).len(), 2);
        // A family with one codon stays a block of one.
        assert_eq!(blocks(AminoAcid::Met), vec![(35, 1)]);
    }

    #[test]
    fn only_the_band_is_merged() {
        for (ring, _, len) in wedges() {
            if ring < RINGS - 1 {
                assert_eq!(len, 1, "ring {ring} must keep one wedge per slot");
            }
        }
    }

    #[test]
    fn the_first_step_lights_only_the_first_ring() {
        let codon = Codon::parse("AUG").unwrap();
        let lit: Vec<(usize, usize, usize)> = wedges()
            .into_iter()
            .filter(|(ring, slot, len)| is_lit(*ring, *slot, *len, codon, 0))
            .collect();
        assert_eq!(lit, vec![(0, Base::A.index(), 1)]);
    }

    #[test]
    fn each_step_adds_exactly_one_block() {
        let codon = Codon::parse("AUG").unwrap();
        for tick in 0..4 {
            let lit = wedges()
                .into_iter()
                .filter(|(ring, slot, len)| is_lit(*ring, *slot, *len, codon, tick))
                .count();
            assert_eq!(lit, tick + 1, "tick {tick} light count");
        }
    }

    #[test]
    fn a_merged_block_lights_as_a_whole_and_only_for_its_family() {
        let leu = Codon::parse("CUC").unwrap();
        let (start, len) = blocks(AminoAcid::Leu)[1];
        assert!(
            is_lit(RINGS - 1, start, len, leu, 3),
            "CUC sits in this block"
        );
        // Every codon of the run lights the same block...
        for slot in start..start + len {
            let codon = Codon::from_index(slot);
            assert!(
                is_lit(RINGS - 1, start, len, codon, 3),
                "{codon} misses its block"
            );
        }
        // ...and a neighbour from another family does not.
        let ser = Codon::parse("UCU").unwrap();
        assert!(!is_lit(RINGS - 1, start, len, ser, 3));
        // The band stays dark until the third base has been read.
        assert!(!is_lit(RINGS - 1, start, len, leu, 2));
    }

    #[test]
    fn the_lit_blocks_spell_the_codon() {
        let codon = Codon::parse("AUG").unwrap();
        let first = (0..Wheel::slots(0))
            .find(|slot| is_lit(0, *slot, 1, codon, 3))
            .expect("one first-base slot");
        let second = (0..Wheel::slots(1))
            .find(|slot| is_lit(1, *slot, 1, codon, 3))
            .expect("one second-base slot");
        let third = (0..Wheel::slots(2))
            .find(|slot| is_lit(2, *slot, 1, codon, 3))
            .expect("one third-base slot");
        assert_eq!(Base::ALL[first], Base::A);
        assert_eq!(Base::ALL[second % 4], Base::U);
        assert_eq!(Base::ALL[third % 4], Base::G);
        assert_eq!(second / 4, first, "the second ring nests under the first");
    }

    #[test]
    fn the_outer_band_names_the_amino_acid() {
        let codon = Codon::parse("AUG").unwrap();
        let (slot, len) = wedges()
            .into_iter()
            .filter(|(ring, _, _)| *ring == RINGS - 1)
            .find(|(ring, slot, len)| is_lit(*ring, *slot, *len, codon, 3))
            .map(|(_, slot, len)| (slot, len))
            .expect("one amino-acid block");
        assert_eq!((slot, len), (35, 1));
        assert_eq!(label_text(3, slot), "Met");
    }

    #[test]
    fn stop_codons_are_labelled_and_coloured_as_stop() {
        let codon = Codon::parse("UAA").unwrap();
        let acid = codon.amino();
        assert_eq!(acid, AminoAcid::Stop);
        assert_eq!(label_text(3, codon.index()), "Stop");
        assert_eq!(
            own_color(3, codon.index()),
            theme::group_color(acid.group(), acid.index())
        );
        // Two blocks: UAA/UAG together, UGA apart.
        assert_eq!(blocks(AminoAcid::Stop), vec![(10, 2), (14, 1)]);
    }

    #[test]
    fn a_wedge_mesh_has_two_vertices_per_sample() {
        let wheel = wheel();
        let wedge = wheel.wedge_range(2, 0, 1);
        let mesh = wedge_mesh(&wedge);
        assert_eq!(
            mesh.count_vertices(),
            wedge.outer.len() * 2,
            "strip vertices are outer/inner pairs"
        );
    }

    #[test]
    fn a_merged_block_sweeps_its_whole_run() {
        let wheel = wheel();
        let wide = wheel.wedge_range(RINGS - 1, 16, 4);
        let one = wheel.wedge_range(RINGS - 1, 16, 1);
        let bearing = |point: Vec2| {
            (point - wheel.center)
                .x
                .atan2((point - wheel.center).y)
                .rem_euclid(std::f32::consts::TAU)
        };
        let sweep = |wedge: &Wedge| {
            bearing(*wedge.outer.last().unwrap()) - bearing(wedge.outer[0])
        };
        let one_sweep = sweep(&one);
        let step = std::f32::consts::TAU / Wheel::slots(RINGS - 1) as f32;
        // Four slots in one strip: the inter-slot gap shows up only at the two
        // outer edges, so the block is three plain slots plus one gapped slot.
        let expected = 3.0 * step + one_sweep;
        assert!(
            (sweep(&wide) - expected).abs() < 0.02,
            "block sweeps {} rad, expected {expected}",
            sweep(&wide)
        );
        let (inner, outer) = wheel.ring_radii(RINGS - 1);
        for point in wide.outer.iter().chain(wide.inner.iter()) {
            let radius = (*point - wheel.center).length();
            assert!(
                radius >= inner - 0.01 && radius <= outer + 0.01,
                "strip leaves its ring"
            );
        }
    }

    #[test]
    fn a_click_inside_a_merged_block_keeps_the_codon_under_the_cursor() {
        let wheel = wheel();
        let point = wheel.span_center(RINGS - 1, 17, 1);
        let picked =
            pick(&wheel, Codon::parse("AUG").unwrap(), point).expect("hit the band");
        assert_eq!(picked, Codon::from_index(17));
        assert_eq!(picked.amino(), AminoAcid::Leu);
        assert_ne!(
            picked,
            Codon::from_index(16),
            "not the first slot of the block"
        );
    }

    /// Every block must have a label and a visible colour, and the labels must
    /// agree with the codons they cover — otherwise the wheel can look finished
    /// while pointing at the wrong base. Same spirit as starwhirl's
    /// `every_star_has_a_billboard_colour_and_size`.
    #[test]
    fn every_block_is_drawable_and_labelled() {
        for (ring, slot, len) in wedges() {
            let text = label_text(ring, slot);
            assert!(!text.is_empty(), "ring {ring} slot {slot} has no label");
            for lit in [false, true] {
                let alpha = fill(ring, slot, lit).to_srgba().alpha;
                assert!(
                    alpha > 0.0,
                    "ring {ring} slot {slot} lit={lit} is invisible"
                );
            }
            if ring == RINGS - 1 {
                let acid = Codon::from_index(slot).amino();
                assert_eq!(text, acid.triplet(), "block {slot} names the wrong family");
                for inside in slot..slot + len {
                    assert_eq!(
                        Codon::from_index(inside).amino(),
                        acid,
                        "block {slot} swallows {inside}"
                    );
                }
            }
            if ring == 2 {
                let codon = Codon::from_index(slot).rna();
                let third = codon.chars().nth(2).expect("three bases").to_string();
                assert_eq!(text, third, "slot {slot} labels the wrong base");
            }
        }
    }
}
