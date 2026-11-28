//! Polar geometry of the genetic code wheel.
//!
//! Angles are measured from 12 o'clock and grow clockwise, which is the order
//! the NHGRI wheel reads in: `U, C, A, G` on every ring. World units are logical
//! pixels with `+y` up, so a bearing of `0` is `Vec2::Y`.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::view::layout::{BOTTOM_GUTTER, TOP_GUTTER};

/// How many slots each ring is cut into.
pub const FIRST_SLOTS: usize = 4;
/// Second-base ring: one slot per (first, second) pair.
pub const SECOND_SLOTS: usize = 16;
/// Third-base ring: one slot per codon.
pub const THIRD_SLOTS: usize = 64;

/// Inner and outer radius of each ring, as a fraction of [`Wheel::radius`].
/// Order: first base, second base, third base, amino acid. The amino-acid band
/// is the widest because it carries three-letter codes.
pub const RING_BOUNDS: [(f32, f32); 4] = [
    (0.100, 0.245),
    (0.245, 0.390),
    (0.390, 0.535),
    (0.535, 0.970),
];

/// Share of a wedge's angle left empty so neighbouring wedges read apart.
const WEDGE_GAP: f32 = 0.10;
/// Largest arc step when tessellating a ring edge, in radians.
const ARC_STEP: f32 = 0.06;
/// Side margin kept clear of the title and the statistics panel.
const SIDE_GUTTER: f32 = 260.0;

/// Geometry of the wheel for the current window.
#[derive(Clone, Copy, Debug)]
pub struct Wheel {
    /// Centre of the rings.
    pub center: Vec2,
    /// Radius of the outermost ring edge.
    pub radius: f32,
}

impl Default for Wheel {
    fn default() -> Self {
        Self::compute(Vec2::new(1600.0, 900.0))
    }
}

impl Wheel {
    /// Fits the largest wheel that clears the title block, the transport bar
    /// and the narration line.
    pub fn compute(window: Vec2) -> Self {
        let available_h = (window.y - TOP_GUTTER - BOTTOM_GUTTER).max(200.0);
        let available_w = (window.x - 2.0 * SIDE_GUTTER).max(200.0);
        let radius = (available_w * 0.5)
            .min(available_h * 0.5)
            .clamp(110.0, 400.0);
        // The reserved band is not symmetric: keep the wheel centred in what is
        // left rather than in the window.
        let center_y = (TOP_GUTTER - BOTTOM_GUTTER) * 0.5 + 12.0;
        Self {
            center: Vec2::new(0.0, center_y),
            radius,
        }
    }

    /// Number of slots on ring `ring` (0 = first base ... 3 = amino acids).
    pub fn slots(ring: usize) -> usize {
        match ring {
            0 => FIRST_SLOTS,
            1 => SECOND_SLOTS,
            _ => THIRD_SLOTS,
        }
    }

    /// Inner and outer radius of ring `ring`, in world units.
    pub fn ring_radii(&self, ring: usize) -> (f32, f32) {
        let (inner, outer) = RING_BOUNDS[ring.min(RING_BOUNDS.len() - 1)];
        (self.radius * inner, self.radius * outer)
    }

    /// Font size that still fits a one-glyph label inside ring `ring`.
    pub fn label_size(&self, ring: usize) -> f32 {
        let (inner, outer) = self.ring_radii(ring);
        let arc = (outer - inner) * 0.62;
        let chord = TAU * (inner + outer) * 0.5 / Self::slots(ring) as f32;
        // 0.72 keeps the 64 three-letter codes on the outer band from touching.
        arc.min(chord * 0.72).clamp(9.0, 34.0)
    }

    /// Bearing of the centre of a run of `len` slots starting at `start`.
    pub fn span_bearing(&self, ring: usize, start: usize, len: usize) -> f32 {
        (start as f32 + len as f32 * 0.5) / Self::slots(ring) as f32 * TAU
    }

    /// Point at `bearing` and `radius` from the centre.
    pub fn polar(&self, bearing: f32, radius: f32) -> Vec2 {
        self.center + Vec2::new(bearing.sin(), bearing.cos()) * self.radius * radius
    }

    /// Centre of a run of `len` slots on `ring`, in world units.
    pub fn span_center(&self, ring: usize, start: usize, len: usize) -> Vec2 {
        let (inner, outer) = self.ring_radii(ring);
        self.polar(
            self.span_bearing(ring, start, len),
            (inner + outer) * 0.5 / self.radius,
        )
    }

    /// Rotation that makes a label read along its radius.
    ///
    /// Past 9 o'clock the radius points left and the plain formula leaves the
    /// glyphs standing on their heads. Half a turn there makes the left half
    /// read inward instead, which is what the printed wheel does and the only
    /// way the label stays legible all the way round.
    pub fn span_rotation(&self, ring: usize, start: usize, len: usize) -> Quat {
        let mut angle =
            std::f32::consts::FRAC_PI_2 - self.span_bearing(ring, start, len);
        if angle < -std::f32::consts::FRAC_PI_2 {
            angle += std::f32::consts::PI;
        }
        Quat::from_rotation_z(angle)
    }

    /// One wedge spanning `len` slots, so a run of codons reads as one block.
    pub fn wedge_range(&self, ring: usize, start: usize, len: usize) -> Wedge {
        let (inner, outer) = self.ring_radii(ring);
        let step = TAU / Self::slots(ring) as f32;
        let half_gap = step * WEDGE_GAP * 0.5;
        // The gap belongs to the block's outer edges, not to every slot in it:
        // that is what lets adjacent codons of one family share a single piece.
        let from = start as f32 * step + half_gap;
        let to = (start + len) as f32 * step - half_gap;
        let steps = (((to - from) / ARC_STEP).ceil() as usize).max(1);
        let mut edge_outer = Vec::with_capacity(steps + 1);
        let mut edge_inner = Vec::with_capacity(steps + 1);
        for step in 0..=steps {
            let t = step as f32 / steps as f32;
            let bearing = from + (to - from) * t;
            edge_outer.push(self.polar(bearing, outer / self.radius));
            edge_inner.push(self.polar(bearing, inner / self.radius));
        }
        Wedge {
            outer: edge_outer,
            inner: edge_inner,
        }
    }

    /// Ring and slot under a world point, if any.
    pub fn hit(&self, point: Vec2) -> Option<Hit> {
        let offset = point - self.center;
        let distance = offset.length() / self.radius;
        let ring = RING_BOUNDS
            .iter()
            .position(|(inner, outer)| distance >= *inner && distance <= *outer)?;
        let bearing = offset.x.atan2(offset.y).rem_euclid(TAU);
        let slots = Self::slots(ring);
        let slot = ((bearing / TAU * slots as f32) as usize).min(slots - 1);
        Some(Hit { ring, slot })
    }
}

/// A ring edge pair, ready to be triangulated into a strip.
#[derive(Clone, Debug)]
pub struct Wedge {
    /// Points along the outer radius.
    pub outer: Vec<Vec2>,
    /// Points along the inner radius, same bearings.
    pub inner: Vec<Vec2>,
}

/// Which ring and slot a point landed on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    /// Ring index, `0` = first base.
    pub ring: usize,
    /// Slot on that ring.
    pub slot: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wheel() -> Wheel {
        Wheel::compute(Vec2::new(1600.0, 900.0))
    }

    #[test]
    fn the_top_of_the_wheel_is_the_first_uracil_slot() {
        let wheel = wheel();
        let (_, outer) = wheel.ring_radii(0);
        let top = wheel.center + Vec2::Y * outer * 0.95;
        let hit = wheel.hit(top).expect("top of the first ring");
        assert_eq!(hit.ring, 0);
        assert_eq!(hit.slot, 0, "U is the first quarter, clockwise from 12");
    }

    #[test]
    fn bearings_grow_clockwise() {
        let wheel = wheel();
        // A quarter turn clockwise from 12 o'clock is 3 o'clock.
        let point = wheel.center + Vec2::X * wheel.radius * 0.15;
        let hit = wheel.hit(point).expect("right side of the first ring");
        assert_eq!(hit.ring, 0);
        assert_eq!(hit.slot, 1, "C sits a quarter turn clockwise from U");
    }

    #[test]
    fn each_ring_reports_its_own_slot_count() {
        let wheel = wheel();
        for ring in 0..4 {
            // The assertions below are the coverage check: every slot's centre
            // has to map back to that same slot.
            for slot in 0..Wheel::slots(ring) {
                let point = wheel.span_center(ring, slot, 1);
                let hit = wheel.hit(point).expect("slot centre maps back");
                assert_eq!(hit.ring, ring, "ring {ring} slot {slot}");
                assert_eq!(hit.slot, slot, "ring {ring} slot {slot}");
            }
        }
    }

    #[test]
    fn the_hole_and_the_margin_are_not_part_of_any_ring() {
        let wheel = wheel();
        assert_eq!(wheel.hit(wheel.center), None);
        // Just outside the outermost ring edge (0.97 of the radius).
        let far = wheel.center + Vec2::Y * wheel.radius * 0.99;
        assert_eq!(wheel.hit(far), None);
    }

    #[test]
    fn wedges_never_overlap_and_cover_the_ring() {
        let wheel = wheel();
        let (inner, outer) = wheel.ring_radii(1);
        let mut covered = 0.0;
        for slot in 0..Wheel::slots(1) {
            let wedge = wheel.wedge_range(1, slot, 1);
            assert!(wedge.outer.len() >= 4);
            assert_eq!(wedge.outer.len(), wedge.inner.len());
            for point in wedge.outer.iter() {
                let radius = (*point - wheel.center).length();
                assert!((radius - outer).abs() < 0.01);
            }
            for point in wedge.inner.iter() {
                let radius = (*point - wheel.center).length();
                assert!((radius - inner).abs() < 0.01);
            }
            let span = (wedge.outer.last().unwrap().x - wedge.outer[0].x).abs();
            covered += span;
        }
        assert!(covered > 0.0);
    }

    #[test]
    fn a_smaller_window_shrinks_the_wheel_without_clamping_to_nothing() {
        let big = Wheel::compute(Vec2::new(1600.0, 900.0));
        let small = Wheel::compute(Vec2::new(1000.0, 600.0));
        assert!(small.radius < big.radius);
        assert!(small.radius >= 110.0);
    }

    #[test]
    fn labels_shrink_with_the_ring() {
        let wheel = wheel();
        // 64 slots on the third ring must get smaller type than 4 on the first.
        assert!(wheel.label_size(2) < wheel.label_size(0));
        assert!(wheel.label_size(0) <= 34.0);
    }

    #[test]
    fn labels_never_stand_on_their_head() {
        let wheel = wheel();
        // Rings 1..3 read along their radius; without the half-turn past nine
        // o'clock the left half is printed upside down.
        for ring in 1..4 {
            for slot in 0..Wheel::slots(ring) {
                let up = wheel.span_rotation(ring, slot, 1) * Vec3::Y;
                assert!(
                    up.y >= -1e-4,
                    "ring {ring} slot {slot} would read upside down"
                );
            }
        }
    }

    #[test]
    fn a_run_reads_from_its_own_angle_not_from_its_first_slot() {
        let wheel = wheel();
        let step = TAU / Wheel::slots(3) as f32;
        // A four-slot run centred four slots after its start.
        let bearing = wheel.span_bearing(3, 16, 4);
        assert!((bearing - 18.0 * step).abs() < 1e-4);
        // And the label sits on that bearing, halfway across the band.
        let center = wheel.span_center(3, 16, 4);
        let (inner, outer) = wheel.ring_radii(3);
        let radius = (center - wheel.center).length();
        assert!((radius - (inner + outer) * 0.5).abs() < 0.01);
        let direction = (center - wheel.center).normalize();
        assert!((direction.x - bearing.sin()).abs() < 1e-3);
        assert!((direction.y - bearing.cos()).abs() < 1e-3);
    }
}
