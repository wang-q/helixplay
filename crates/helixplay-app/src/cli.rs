//! Command line options.
//!
//! The browser build has no `argv` and takes the defaults; URL parameters are
//! deliberately not parsed, so the web build always opens the first scene.

use std::path::PathBuf;

use bevy::prelude::Resource;
use clap::Parser;

use crate::knobs;

/// Startup options for the viewer.
#[derive(Parser, Clone, Debug, Resource)]
#[command(
    name = "helixplay",
    version,
    about = "Step-through visualizations of bioinformatics algorithms"
)]
pub struct Options {
    /// Open a window instead of borderless fullscreen.
    #[arg(long)]
    pub windowed: bool,
    /// Write one PNG frame and exit.
    #[arg(long, value_name = "PATH", value_parser = png_path)]
    pub screenshot: Option<PathBuf>,
    /// Seconds of animation to run before the screenshot fires.
    #[arg(long, default_value_t = 3.0)]
    pub capture_at: f32,
    /// Write every still of this screen as an SVG into `DIR`, then exit.
    ///
    /// The picture on the glass is one still per tick; this hands the same
    /// images over as files, so a whole timeline can be read in a browser
    /// instead of stepped through with the arrow keys.
    #[arg(long, value_name = "DIR")]
    pub stills: Option<PathBuf>,
    /// Scene id from the gallery, e.g. `poa`, `microbe` or `dp`.
    #[arg(long)]
    pub scene: Option<String>,
    /// Built-in example id, e.g. `dna-global` or `apes`.
    #[arg(long)]
    pub example: Option<String>,
    /// Press a bar button before the first frame: the slot, once per
    /// occurrence. `--turn 1` presses the second button once and
    /// `--turn 1 --turn 1` presses it twice, exactly as two clicks would.
    #[arg(long, value_name = "SLOT", value_parser = knob_slot)]
    pub turn: Vec<usize>,
    /// Set a range dial before the first frame, e.g. `--param depth=45`. One
    /// name per scene, applied in order after `--example`, so a screenshot can
    /// reproduce a dragged dial the bar cannot state by clicking.
    #[arg(long, value_name = "NAME=VALUE", value_parser = named_param)]
    pub param: Vec<(String, f64)>,
    /// Freeze the clock on this tick instead of playing.
    #[arg(long)]
    pub tick: Option<usize>,
    /// UI language: `zh` or `en`.
    #[arg(long)]
    pub lang: Option<String>,
    /// Alignment recurrence: `global`, `prefix` or `local`.
    #[arg(long)]
    pub mode: Option<String>,
    /// Distance model for the tree: `p` or `jc`.
    #[arg(long)]
    pub distance: Option<String>,
    /// Linkage for the tree: `average`, `single` or `complete`.
    #[arg(long)]
    pub linkage: Option<String>,
    /// Window length for the k-mer screen (2 to 8). The tolerance still comes
    /// from the example; the bar's button takes over from here.
    #[arg(long, value_name = "K", value_parser = k_window)]
    pub k: Option<usize>,
    /// Open the help card on start (useful for screenshots).
    #[arg(long)]
    pub help_card: bool,
    /// Open the scene handout on start (useful for screenshots).
    #[arg(long)]
    pub handout: bool,
    /// Start with the HUD hidden, as if `Tab` had been pressed.
    #[arg(long)]
    pub no_hud: bool,
    /// Draw the template's slots over the scene: the body, the rail and the
    /// three footer lines. For checking that a scene sits in its slots, not for
    /// showing anyone.
    #[arg(long)]
    pub outline: bool,
    /// Assembly graph: `edges` for reads as edges (Euler), `vertices` for
    /// reads as vertices (Hamiltonian), `skeleton` for the same Euler graph
    /// pressed flat with only the junctions boxed.
    #[arg(long)]
    pub view: Option<String>,
    /// Codon card drawing: `2d` for the skeletal formula, `3d` for the model.
    #[arg(long)]
    pub figure: Option<String>,
    /// Open the scene gallery on start.
    #[arg(long)]
    pub gallery: bool,
    /// Window width in logical pixels.
    #[arg(long, default_value_t = 1600)]
    pub width: u32,
    /// Window height in logical pixels.
    #[arg(long, default_value_t = 900)]
    pub height: u32,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            windowed: true,
            screenshot: None,
            capture_at: 3.0,
            stills: None,
            scene: None,
            example: None,
            turn: Vec::new(),
            param: Vec::new(),
            tick: None,
            lang: None,
            mode: None,
            distance: None,
            linkage: None,
            k: None,
            help_card: false,
            handout: false,
            no_hud: false,
            outline: false,
            view: None,
            figure: None,
            gallery: false,
            width: 1600,
            height: 900,
        }
    }
}

impl Options {
    /// Parses `argv` on desktop and returns the defaults on the web.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_env() -> Self {
        Self::parse()
    }

    /// The browser has no arguments; everything runs with the defaults.
    #[cfg(target_arch = "wasm32")]
    pub fn from_env() -> Self {
        Self::default()
    }

    /// The four fields a run is started from, in the content's own terms.
    ///
    /// Everything the window needs — the flag names, the capture path, the
    /// window size — stays here; the content crate is handed only ids and
    /// numbers, and never sees a parser.
    pub fn opening(&self) -> helixplay_scenes::Opening {
        helixplay_scenes::Opening {
            scene: self.scene.clone(),
            example: self.example.clone(),
            turn: self.turn.clone(),
            param: self.param.clone(),
            mode: self.mode.clone(),
            view: self.view.clone(),
            figure: self.figure.clone(),
            distance: self.distance.clone(),
            linkage: self.linkage.clone(),
            k: self.k,
        }
    }

    /// True when the run writes files instead of showing a picture. Both the
    /// PNG capture and the SVG stills are background work: neither may paint
    /// over the screen or take the keyboard from whatever the user is doing.
    /// A window that starts hidden still renders, so the files come out the
    /// same as they would with the picture on.
    pub fn writes_files(&self) -> bool {
        self.screenshot.is_some() || self.stills.is_some()
    }
}

/// Window length has to leave a few windows on both sides: below 2 a window is
/// not a seed, above 8 the 10-letter read in the built-in examples runs out of
/// them.
fn k_window(value: &str) -> Result<usize, String> {
    let k: usize = value
        .parse()
        .map_err(|_| format!("'{value}' is not a whole number"))?;
    if (2..=8).contains(&k) {
        Ok(k)
    } else {
        Err(format!("k must be between 2 and 8, got {k}"))
    }
}

/// `name=value`, the pair a range dial is set from.
fn named_param(value: &str) -> Result<(String, f64), String> {
    let (name, number) = value
        .split_once('=')
        .ok_or_else(|| format!("'{value}' should read name=value, e.g. depth=45"))?;
    let amount: f64 = number
        .parse()
        .map_err(|_| format!("'{number}' is not a number"))?;
    if name.is_empty() {
        return Err(format!("'{value}' has no name before the '='"));
    }
    Ok((name.to_owned(), amount))
}

/// The bar has at most [`knobs::MAX`] buttons and they are numbered from zero,
/// so a slot past that is a typo rather than a scene-specific state.
fn knob_slot(value: &str) -> Result<usize, String> {
    let slot: usize = value
        .parse()
        .map_err(|_| format!("'{value}' is not a whole number"))?;
    if slot < knobs::MAX {
        Ok(slot)
    } else {
        Err(format!(
            "the bar has at most {} buttons, so the slot is 0..{}; got {slot}",
            knobs::MAX,
            knobs::MAX
        ))
    }
}

/// Only PNG is writable: asking for `.jpg` makes Bevy log
/// "The image format Jpeg is not supported" and leave a 0-byte file behind.
fn png_path(value: &str) -> Result<PathBuf, String> {
    let path = PathBuf::from(value);
    let png = path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("png"));
    if !png {
        return Err(format!(
            "'{}' must end in .png — the screenshot writer only supports PNG",
            path.display()
        ));
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screenshots_must_be_png() {
        assert!(png_path("shots/a.png").is_ok());
        assert!(png_path("shots/A.PNG").is_ok());
        assert!(png_path("shots/a.jpg").is_err());
        assert!(png_path("shots/a").is_err());
    }

    #[test]
    fn a_param_is_a_name_and_a_number() {
        assert_eq!(named_param("depth=45"), Ok(("depth".to_owned(), 45.0)));
        assert_eq!(named_param("error=0.001"), Ok(("error".to_owned(), 0.001)));
        assert!(named_param("depth").is_err());
        assert!(named_param("=45").is_err());
        assert!(named_param("depth=deep").is_err());
    }

    #[test]
    fn the_turn_flag_repeats_and_rejects_a_slot_the_bar_lacks() {
        let twice = Options::try_parse_from(["helixplay", "--turn", "1", "--turn", "1"])
            .expect("two presses parse");
        assert_eq!(twice.turn, vec![1, 1]);
        let none = Options::try_parse_from(["helixplay"]).expect("defaults parse");
        assert!(none.turn.is_empty(), "a scene opens on its own settings");
        assert!(Options::try_parse_from(["helixplay", "--turn", "3"]).is_err());
        assert!(Options::try_parse_from(["helixplay", "--turn", "x"]).is_err());
    }

    #[test]
    fn the_k_window_keeps_a_few_windows_on_both_sides() {
        assert_eq!(k_window("3"), Ok(3));
        assert_eq!(k_window("8"), Ok(8));
        assert!(k_window("1").is_err());
        assert!(k_window("9").is_err());
        assert!(k_window("four").is_err());
        assert!(k_window("4").is_ok());
    }

    #[test]
    fn the_jpeg_error_names_the_path() {
        let err = png_path("shots/a.jpg").unwrap_err();
        assert!(err.contains("shots/a.jpg"), "{err}");
        assert!(err.contains(".png"), "{err}");
    }
}
