//! The haploid k-mer spectrum: one copy, so two stretches and one division.
//!
//! This is the screen before [`spectrum`](super::spectrum). A bacterium has a
//! single chromosome: no second copy to make a heterozygous shoulder, no
//! half-depth bell, no question of which of three positions is the divisible
//! one. What is left is the argument in its shortest form — the error pile on
//! the left, one bell in the middle, and the genome's size in the bell's
//! position. Learning to read that here is what makes the eukaryotic screen's
//! two extra stretches a detail rather than a wall.
//!
//! The drawing, the dials and the state all live in `spectrum.rs`; this file
//! owns only what is particular to the haploid reading: its name in the
//! gallery and its handout — both `assets/scenes/microbe/copy.*.txt`.

use crate::scene::{Category, Meta, Scene};

/// This screen's copy directory, `assets/scenes/microbe/`.
const DIR: &str = "microbe";

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(
    DIR,
    Scene::Microbe,
    Category::Survey,
    crate::layout::Template::Figure,
    &["microbe", "bacteria", "bacterium", "haploid", "coli"],
);
