//! The names a figure may use for colours.
//!
//! These numbers mirror `helixplay-app/src/theme.rs`. Duplicating them keeps the
//! crate Bevy-free; the drift check lives in that file's tests
//! (`every_colour_a_figure_can_name_is_this_file_s_constant`), because the app
//! is the side that owns the colour and has to fix it.

use crate::ir::Rgba;

/// Looks a palette name up.
pub fn get(name: &str) -> Option<Rgba> {
    let c = match name {
        "bg" => Rgba::rgb(0.016, 0.024, 0.039),
        "accent" => Rgba::rgb(0.45, 0.85, 1.0),
        "warm" => Rgba::rgb(1.0, 0.72, 0.38),
        "text" => Rgba::rgb(0.95, 0.97, 1.0),
        "text_secondary" => Rgba::rgb(0.72, 0.77, 0.86),
        "text_dim" => Rgba::rgb(0.50, 0.55, 0.65),
        "paper" => Rgba::with_alpha(0.93, 0.95, 0.97, 0.95),
        "match" => Rgba::rgb(0.42, 0.95, 0.68),
        "miss" => Rgba::rgb(1.0, 0.55, 0.45),
        "gap" => Rgba::rgb(0.52, 0.58, 0.70),
        "neutral" => Rgba::rgb(0.075, 0.095, 0.130),
        // 一格还空着：常数，不是判据（`table` 与两个网格屏的底）。
        "unfilled" => Rgba::rgb(0.045, 0.055, 0.072),
        "positive" => Rgba::rgb(0.10, 0.50, 0.58),
        "negative" => Rgba::rgb(0.52, 0.20, 0.25),
        "cold" => Rgba::rgb(0.09, 0.13, 0.20),
        "hot" => Rgba::rgb(0.95, 0.58, 0.30),
        "track" => Rgba::with_alpha(0.45, 0.85, 1.0, 0.16),
        "border" => Rgba::with_alpha(0.7, 0.85, 1.0, 0.16),
        // 四个碱基的色相，次序是 U、C、A、G：一格是哪个碱基，说的就是这一支色。
        "base_u" => Rgba::rgb(0.62, 0.45, 0.92),
        "base_c" => Rgba::rgb(0.35, 0.62, 0.95),
        "base_a" => Rgba::rgb(0.95, 0.60, 0.30),
        "base_g" => Rgba::rgb(0.35, 0.80, 0.52),
        // 一条链来自哪一组，说的就是这一支色（`net` 的三种来源，`codon` 的五类）。
        "group_nonpolar" => Rgba::rgb(0.90, 0.74, 0.36),
        "group_polar" => Rgba::rgb(0.38, 0.76, 0.80),
        "group_acidic" => Rgba::rgb(0.92, 0.48, 0.42),
        "group_basic" => Rgba::rgb(0.56, 0.56, 0.96),
        // 一个色相往"亮一点"那边走时混进去的近白。不是纯白：这是主题里那支色，
        // 一族三档明度混的就是它（`codon` 的家族带）。
        "lift" => Rgba::rgb(0.98, 0.99, 1.0),
        "none" => return None,
        _ => return None,
    };
    Some(c)
}

/// Every name `get` accepts, in the order `docs/HELIXSVG.md` lists them.
pub const NAMES: [&str; 28] = [
    "bg",
    "accent",
    "warm",
    "text",
    "text_secondary",
    "text_dim",
    "paper",
    "match",
    "miss",
    "gap",
    "neutral",
    "unfilled",
    "positive",
    "negative",
    "cold",
    "hot",
    "track",
    "border",
    "base_u",
    "base_c",
    "base_a",
    "base_g",
    "group_nonpolar",
    "group_polar",
    "group_acidic",
    "group_basic",
    "lift",
    "none",
];

#[cfg(test)]
mod tests {
    use super::*;

    /// `NAMES` is what the compiler's "did you mean" hints and the docs page
    /// list, so it has to be the whole accepted set: a name in `get` but not
    /// here is a colour nobody can discover, and a name here that `get` drops
    /// is dead documentation.
    ///
    /// The colour *values* are checked against `theme.rs` on the app side; this
    /// only checks that the list and the lookup agree.
    #[test]
    fn every_listed_name_resolves_and_none_of_them_repeat() {
        let mut seen = std::collections::HashSet::new();
        for name in NAMES {
            assert!(seen.insert(name), "`{name}` 在 NAMES 里出现了两次");
            if name == "none" {
                assert!(get(name).is_none(), "`none` 是\"不画\"，不该有颜色");
            } else {
                assert!(get(name).is_some(), "`{name}` 列在 NAMES 里，get 却不认");
            }
        }
    }
}
