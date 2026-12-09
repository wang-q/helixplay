//! Palette and colour helpers shared by the scene views and the HUD.

use bevy::prelude::*;
use helixplay_core::codon::Group;

/// Scene background.
pub const BG: Color = Color::srgb(0.016, 0.024, 0.039);
/// Highlight for active elements.
pub const ACCENT: Color = Color::srgb(0.45, 0.85, 1.0);
/// Warm amber: categories, traceback and merge highlights.
pub const WARM: Color = Color::srgb(1.0, 0.72, 0.38);
/// Primary text.
pub const TEXT: Color = Color::srgb(0.95, 0.97, 1.0);
/// Secondary text: descriptions and row labels.
pub const TEXT_SECONDARY: Color = Color::srgb(0.72, 0.77, 0.86);
/// Dimmed labels and metadata.
pub const TEXT_DIM: Color = Color::srgb(0.50, 0.55, 0.65);
/// Base opacity of the glass fill; the frosted blur comes from the composite.
pub const GLASS_ALPHA: f32 = 0.22;
/// Glass panel fill. The composite blurs the scene behind panels; this fill
/// only darkens it enough to keep the labels readable.
pub const GLASS: Color = Color::srgba(0.02, 0.03, 0.05, GLASS_ALPHA);
/// Glass panel border.
pub const GLASS_BORDER: Color = Color::srgba(0.7, 0.85, 1.0, 0.16);
/// Plate behind the skeletal formula. The drawing is black ink on transparent,
/// so on the dark glass it needs a sheet of paper under it to read at all.
pub const PAPER: Color = Color::srgba(0.93, 0.95, 0.97, 0.95);
/// Matched residue.
pub const MATCH: Color = Color::srgb(0.42, 0.95, 0.68);
/// Mismatched residue.
pub const MISS: Color = Color::srgb(1.0, 0.55, 0.45);
/// Gap symbol.
pub const GAP: Color = Color::srgb(0.52, 0.58, 0.70);
/// Cell at rest.
pub const NEUTRAL: Color = Color::srgb(0.075, 0.095, 0.130);
/// A cell with nothing in it yet.
///
/// One step below [`NEUTRAL`], and the only fill that is a **constant** rather
/// than a judgement: a grid's empty half is empty whatever the stage. It has a
/// palette name because the figure draws it (`unfilled`), and this constant is
/// the one owner of the number — `table` and the older screens read it here
/// rather than each keeping a copy (`LESSONS.md` §212).
pub const UNFILLED: Color = Color::srgb(0.045, 0.055, 0.072);
/// Cell with a positive score.
pub const POSITIVE: Color = Color::srgb(0.10, 0.50, 0.58);
/// Cell with a negative score.
pub const NEGATIVE: Color = Color::srgb(0.52, 0.20, 0.25);
/// Heat map at zero distance.
pub const COLD: Color = Color::srgb(0.09, 0.13, 0.20);
/// Heat map at maximum distance.
pub const HOT: Color = Color::srgb(0.95, 0.58, 0.30);
/// Progress bar track.
pub const TRACK: Color = Color::srgba(0.45, 0.85, 1.0, 0.16);
/// Wheel base colours, in the wheel's clockwise order U, C, A, G.
pub const BASE_COLORS: [Color; 4] = [
    Color::srgb(0.62, 0.45, 0.92),
    Color::srgb(0.35, 0.62, 0.95),
    Color::srgb(0.95, 0.60, 0.30),
    Color::srgb(0.35, 0.80, 0.52),
];
/// Cluster colours, one per centre: four hues far enough apart to read as
/// separate groups at a dot's size, and none of them the warm tone the centre
/// arrows use.
pub const CLUSTER_COLORS: [Color; 4] = [
    Color::srgb(0.45, 0.85, 1.0),
    Color::srgb(0.42, 0.95, 0.68),
    Color::srgb(0.95, 0.55, 0.85),
    Color::srgb(0.98, 0.86, 0.38),
];
/// Hydrophobic side chain.
pub const GROUP_NONPOLAR: Color = Color::srgb(0.90, 0.74, 0.36);
/// Uncharged polar side chain.
pub const GROUP_POLAR: Color = Color::srgb(0.38, 0.76, 0.80);
/// Negatively charged side chain.
///
/// No screen mixes this here any more — the figures do, by name — but a name
/// needs a number to stand for, and the drift test is what says which.
#[allow(dead_code)]
pub const GROUP_ACIDIC: Color = Color::srgb(0.92, 0.48, 0.42);
/// Positively charged side chain.
pub const GROUP_BASIC: Color = Color::srgb(0.56, 0.56, 0.96);
/// The near-white a hue is mixed towards when it steps up: not pure white, so a
/// lifted colour stays a shade behind `#ffffff`. Only the figures mix with it
/// (`lift`), so the only reader here is the drift test.
#[allow(dead_code)]
pub const LIFT: Color = Color::srgb(0.98, 0.99, 1.0);

/// The figure's name for a class colour, before a family's step is mixed in.
///
/// The name is the palette's and the numbers are [`GROUP_NONPOLAR`] and its
/// neighbours; the drift test keeps the two sides in step. A figure says a
/// family's colour as `mix( 名字, lift, 档 * 0.12 )` — the same arithmetic
/// [`group_color`] used to do here, with the step count coming from the scene
/// (`LESSONS.md` §211).
pub fn group_name(group: Group) -> &'static str {
    match group {
        Group::Nonpolar => "group_nonpolar",
        Group::Polar => "group_polar",
        Group::Acidic => "group_acidic",
        Group::Basic => "group_basic",
        // A stop codon's class colour is the shared "this one does not match"
        // red, the same name the rest of the app paints it with.
        Group::Stop => "miss",
    }
}

/// Which of its class's three steps a family sits on, wrapped: families hold
/// between one and nine members.
pub fn group_step(index: usize) -> f32 {
    (index % 3) as f32
}

/// Converts a perceptual (sRGB-space) alpha into the alpha Bevy's linear UI
/// blending expects, so a translucent tint matches the reference art.
///
/// Panel fills must not go through this: `GLASS_ALPHA` is already the raw
/// alpha the compositor expects, and dividing by it recovers the panel's
/// blur strength.
pub fn linear_alpha(alpha: f32) -> f32 {
    if alpha <= 0.04045 {
        alpha / 12.92
    } else {
        ((alpha + 0.055) / 1.055).powf(2.4)
    }
}

/// Linear blend between two colours in sRGB space.
pub fn mix(from: Color, to: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    let a = from.to_srgba();
    let b = to.to_srgba();
    Color::srgba(
        a.red + (b.red - a.red) * t,
        a.green + (b.green - a.green) * t,
        a.blue + (b.blue - a.blue) * t,
        a.alpha + (b.alpha - a.alpha) * t,
    )
}

/// Cell fill for a score, normalized against `span`.
pub fn score_color(value: i32, span: i32) -> Color {
    let span = span.max(1) as f32;
    let t = value as f32 / span;
    if t >= 0.0 {
        mix(NEUTRAL, POSITIVE, t)
    } else {
        mix(NEUTRAL, NEGATIVE, -t)
    }
}

/// Heat map fill for a normalized distance in `0..=1`.
pub fn heat_color(t: f32) -> Color {
    mix(COLD, HOT, t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blend_hits_both_ends() {
        assert_eq!(mix(MATCH, MISS, 0.0).to_srgba(), MATCH.to_srgba());
        assert_eq!(mix(MATCH, MISS, 1.0).to_srgba(), MISS.to_srgba());
        // Out-of-range weights clamp instead of extrapolating.
        assert_eq!(mix(MATCH, MISS, 2.0).to_srgba(), MISS.to_srgba());
    }

    #[test]
    fn zero_score_is_neutral_and_extremes_saturate() {
        assert_eq!(score_color(0, 7).to_srgba(), NEUTRAL.to_srgba());
        assert_eq!(score_color(7, 7).to_srgba(), POSITIVE.to_srgba());
        assert_eq!(score_color(-9, 7).to_srgba(), NEGATIVE.to_srgba());
    }

    #[test]
    fn zero_span_does_not_divide_by_zero() {
        let color = score_color(1, 0);
        assert!(color.to_srgba().red.is_finite());
    }

    /// The constant a figure's colour name stands for, in this file's terms.
    ///
    /// The mapping lives here, not in `helixlang`: that crate cannot depend on
    /// Bevy, so it repeats the numbers, and this is the side that has to fix
    /// them when they drift.
    fn figure_colour(name: &str) -> Option<Color> {
        Some(match name {
            "bg" => BG,
            "accent" => ACCENT,
            "warm" => WARM,
            "text" => TEXT,
            "text_secondary" => TEXT_SECONDARY,
            "text_dim" => TEXT_DIM,
            "paper" => PAPER,
            "match" => MATCH,
            "miss" => MISS,
            "gap" => GAP,
            "neutral" => NEUTRAL,
            "unfilled" => UNFILLED,
            "positive" => POSITIVE,
            "negative" => NEGATIVE,
            "cold" => COLD,
            "hot" => HOT,
            "track" => TRACK,
            // The DSL calls it `border`; here it is the glass panel's edge.
            "border" => GLASS_BORDER,
            // The four bases, in `BASE_COLORS` order U, C, A, G.
            "base_u" => BASE_COLORS[0],
            "base_c" => BASE_COLORS[1],
            "base_a" => BASE_COLORS[2],
            "base_g" => BASE_COLORS[3],
            // Which source a chain came from (`net`), and which class a side
            // chain belongs to (`codon`'s key and band).
            "group_nonpolar" => GROUP_NONPOLAR,
            "group_polar" => GROUP_POLAR,
            "group_acidic" => GROUP_ACIDIC,
            "group_basic" => GROUP_BASIC,
            // The near-white a family's three steps are mixed towards.
            "lift" => LIFT,
            _ => return None,
        })
    }

    /// `helixlang::palette` repeats these numbers to stay Bevy-free, and its
    /// module doc used to promise that a test caught the drift. Nothing did:
    /// tweaking a colour here moved the app and left every exported SVG on the
    /// old hue, which only shows in a browser preview.
    #[test]
    fn every_colour_a_figure_can_name_is_this_file_s_constant() {
        use helixlang::palette;
        for name in palette::NAMES {
            let here = figure_colour(name);
            let there = palette::get(name);
            match (here, there) {
                (None, None) => {}
                (Some(color), Some(want)) => {
                    let got = color.to_srgba();
                    assert!(
                        (got.red - want.r).abs() < 1e-6
                            && (got.green - want.g).abs() < 1e-6
                            && (got.blue - want.b).abs() < 1e-6
                            && (got.alpha - want.a).abs() < 1e-6,
                        "`{name}` 两边不是一个颜色：theme.rs 是 \
                         {:.3}/{:.3}/{:.3}/{:.3}，helixlang 是 \
                         {:.3}/{:.3}/{:.3}/{:.3}",
                        got.red,
                        got.green,
                        got.blue,
                        got.alpha,
                        want.r,
                        want.g,
                        want.b,
                        want.a
                    );
                }
                // A name the figures accept but this file has no constant for,
                // or the other way round: whichever side is missing, the two
                // lists have parted.
                (None, Some(_)) => {
                    panic!("`{name}` 在 helixlang 里有颜色，这里找不到对应的常量")
                }
                (Some(_), None) => {
                    panic!("`{name}` 是这里的常量，helixlang 却不认这个名字")
                }
            }
        }
        // `none` is the one name that must not have a colour on either side:
        // it is how a figure says "no stroke/fill" rather than a hue.
        assert!(palette::get("none").is_none());
        assert!(figure_colour("none").is_none());
    }
}
