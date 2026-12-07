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
//! The picture is `assets/scenes/spectrum/figure.hxs` and its sentences are in
//! `assets/scenes/spectrum/copy.*.txt` — the two screens are one drawing read at
//! two levels. What is particular to this reading is here: its name in the
//! gallery and its handout (`assets/scenes/microbe/copy.*.txt`), the genome it
//! opens on, where its depth dial starts, and which mark stands nearest the
//! error pile. The engine they share is [`scene_spectrum`](crate::scene_spectrum).

use helixplay_core::spectrum::{HAPLOID, Params, Spectrum};

use crate::scene::{Category, Meta, Scene};
use crate::scene_spectrum::{Plot, Reading};

/// This screen's copy directory, `assets/scenes/microbe/`.
const DIR: &str = "microbe";

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta::of(
    DIR,
    Scene::Microbe,
    Category::Survey,
    crate::scene_spectrum::PAGE,
    &["microbe", "bacteria", "bacterium", "haploid", "coli"],
);

/// One copy: no shoulder to halve against, so the mark nearest the pile is the
/// trough — the cut the reader has to make.
pub struct Haploid;

impl Reading for Haploid {
    const SCENE: Scene = Scene::Microbe;

    /// Twenty-five is the floor here: below it the error pile and the bell's
    /// left flank merge into one U, and the trough cannot be shown.
    const DEPTH_MIN: f64 = 25.0;

    /// The haploid reading always starts from [`HAPLOID`]: its genome is fixed
    /// (*E. coli*, 4.6 Mb) and only the three dials move. Letting `E` cycle the
    /// eukaryotic examples here would hand the reader the shoulder before the
    /// screen has taught what the bell is.
    fn params(_example: usize) -> Params {
        HAPLOID
    }

    fn example_count() -> usize {
        1
    }

    fn example_id(_example: usize) -> &'static str {
        "bacterium"
    }

    fn example_index_of(id: &str) -> Option<usize> {
        (id == "bacterium").then_some(0)
    }

    fn first_mark(trace: &Spectrum) -> (f32, &'static str) {
        (trace.valley() as f32, "trough")
    }

    /// One copy has no heterozygote to name and no repeats to lose: the line is
    /// the same whatever the repeats dial says.
    fn plot_case(_repeats: bool) -> &'static str {
        "haploid"
    }
}

/// The screen's state: the shared plot, told which genome it is reading.
pub type State = Plot<Haploid>;

#[cfg(test)]
mod tests {
    use helixplay_core::spectrum::Guess;

    use super::*;
    use crate::loc::Lang;
    use crate::scene::Driver;

    fn state() -> State {
        State::new(&crate::cli::Options::default())
    }

    #[test]
    fn the_bacterial_screen_reads_one_copy() {
        let state = state();
        assert_eq!(state.scene(), Scene::Microbe);
        // One copy means two stretches, and the mark nearest the pile is the
        // trough: halving needs a second copy to halve against.
        let line = state.narration(0, Lang::Zh);
        assert!(line.contains("两段"), "{line}");
        assert!(line.contains("谷"), "{line}");
        assert!(!line.contains("半深"), "{line}");
        assert!(!line.contains("杂合"), "{line}");
    }

    /// Twenty-five is the floor here, and the floor is the point: below it the
    /// pile and the bell's left flank merge into one U, so the trough — the one
    /// cut this screen teaches — cannot be shown.
    #[test]
    fn the_bacterial_depth_starts_at_twenty_five() {
        let mut state = state();
        state.slide(0, 0.0);
        assert_eq!(state.knobs(Lang::Zh)[0].value, "25×");
        assert!(state.set_param("depth", 5.0));
        assert_eq!(state.knobs(Lang::Zh)[0].value, "25×");
        assert!(state.trace.genome(Guess::Peak) > 4.4e6);
        // The trough has to stay well under the pile at count one, or the
        // "cut here" mark would be pointing at nothing.
        let trace = &state.trace;
        let trough = trace.bins()[trace.valley() - 1];
        let pile = trace.bins()[0];
        assert!(trough * 100 < pile, "{trough} vs {pile}");
    }

    /// One genome, so `E` has nothing to cycle and a stray `--example` is not
    /// a way into the two-copy examples.
    #[test]
    fn the_bacterial_screen_keeps_its_one_example() {
        let mut state = state();
        state.next_example();
        assert_eq!(state.scene(), Scene::Microbe);
        assert!(state.select_example("bacterium"));
        assert!(!state.select_example("reads"));
    }

    /// The four keys this screen owns are in its own copy file: a typo is a
    /// panic the first time the screen prints, not a compile error.
    #[test]
    fn its_name_and_handout_come_from_its_own_copy() {
        for phrase in [META.name, META.subtitle, META.tagline] {
            assert!(phrase.is_asset(), "{phrase:?} is not a file key");
            for lang in [Lang::Zh, Lang::En] {
                assert!(phrase.resolved(lang).is_some(), "a key is missing");
            }
        }
        assert_eq!(META.scene.handout().len(), 4);
    }
}
