//! Writes every still of every screen as SVG, with no window and no GPU.
//!
//! This is the second consumer of the content layer, and the cheapest proof
//! that "content → neutral `Figure`" does not depend on the renderer: the whole
//! chain here is `Catalog` → one `Figure` per tick → `svg::to_svg` → a file.
//! Bevy is not linked, so it runs on a machine with no display.
//!
//! The output is meant to be read and diffed, not re-imported: text is real
//! `<text>`, which the figure language does not parse back.

use std::path::PathBuf;
use std::process::ExitCode;

use helixlang::{P, svg};
use helixplay_scenes::scene::scene_index;
use helixplay_scenes::{Catalog, Lang, META, Opening};

/// Width every screen is cut for when `--width` says nothing.
///
/// The same default the viewer opens at: a still is only comparable with the
/// picture the reader saw if both use the same frame.
const WIDTH: f32 = 1600.0;
/// Height every screen is cut for when `--height` says nothing.
const HEIGHT: f32 = 900.0;

fn main() -> ExitCode {
    let args = match Args::parse(std::env::args().skip(1)) {
        Ok(args) => args,
        Err(message) => {
            eprintln!("{message}");
            eprintln!("{}", USAGE);
            return ExitCode::from(2);
        }
    };
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

/// One run's settings.
#[derive(Debug)]
struct Args {
    /// Directory the SVG files go into.
    out: PathBuf,
    /// Scene ids or `--scene` spellings; empty means every screen.
    scenes: Vec<String>,
    /// Language the copy is written in.
    lang: Lang,
    /// Width in logical pixels.
    width: f32,
    /// Height in logical pixels.
    height: f32,
}

const USAGE: &str = "usage: helixplay-stills [--out DIR] [--scene ID]... [--lang zh|en] [--width N] [--height N]";

impl Args {
    fn parse(args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut parsed = Self {
            out: PathBuf::from("shots/stills"),
            scenes: Vec::new(),
            lang: Lang::Zh,
            width: WIDTH,
            height: HEIGHT,
        };
        let mut args = args.peekable();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--out" => parsed.out = PathBuf::from(next(&mut args, "--out")?),
                "--scene" => parsed.scenes.push(next(&mut args, "--scene")?),
                "--lang" => {
                    parsed.lang =
                        match next(&mut args, "--lang")?.to_ascii_lowercase().as_str() {
                            "zh" => Lang::Zh,
                            "en" => Lang::En,
                            other => return Err(format!("unknown language `{other}`")),
                        }
                }
                "--width" => parsed.width = number(&mut args, "--width")?,
                "--height" => parsed.height = number(&mut args, "--height")?,
                other => return Err(format!("unknown argument `{other}`")),
            }
        }
        if parsed.width <= 0.0 || parsed.height <= 0.0 {
            return Err("the window must have a positive size".to_owned());
        }
        Ok(parsed)
    }
}

fn next(args: &mut impl Iterator<Item = String>, flag: &str) -> Result<String, String> {
    args.next().ok_or_else(|| format!("{flag} needs a value"))
}

fn number(args: &mut impl Iterator<Item = String>, flag: &str) -> Result<f32, String> {
    let value = next(args, flag)?;
    value
        .parse()
        .map_err(|_| format!("{flag} needs a number, not `{value}`"))
}

/// Writes every selected screen's timeline; returns the first failure.
fn run(args: &Args) -> Result<(), String> {
    let screens = select(&args.scenes)?;
    std::fs::create_dir_all(&args.out)
        .map_err(|error| format!("cannot make {}: {error}", args.out.display()))?;
    for index in screens {
        let meta = META[index];
        let mut catalog = Catalog::new(&Opening {
            scene: Some(meta.id.to_owned()),
            ..Default::default()
        });
        catalog.prepare(P::new(args.width, args.height));
        let len = catalog.timeline_len();
        for tick in 0..len {
            let path = args.out.join(format!("{}-{tick:02}.svg", meta.slug()));
            let body = svg::to_svg(&stack_text_last(catalog.figure(tick, args.lang)));
            std::fs::write(&path, body)
                .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
        }
        println!("{}: {len} stills", meta.slug());
    }
    Ok(())
}

/// Puts the words after the marks, which is where the screen draws them.
///
/// The viewer keeps text in a pool above the mesh rather than in the figure's
/// own stack, so a still that is compared with the screen has to write every
/// run last: a mark added after a word would otherwise cover it. The figure is
/// then rebuilt from its items, which is also what the viewer does — the
/// declared `bbox` and layer cuts describe the reel, not this file.
fn stack_text_last(figure: helixlang::Figure) -> helixlang::Figure {
    let mut marks = Vec::with_capacity(figure.items.len());
    let mut words = Vec::new();
    for item in figure.items {
        match item {
            item @ helixlang::Item::Text { .. } => words.push(item),
            item => marks.push(item),
        }
    }
    marks.extend(words);
    helixlang::figure_of_with(marks, helixplay_scenes::font::face())
}

/// Turns the `--scene` values into gallery indexes, in gallery order.
fn select(values: &[String]) -> Result<Vec<usize>, String> {
    if values.is_empty() {
        return Ok((0..META.len()).collect());
    }
    let mut selected = Vec::new();
    for value in values {
        let index = scene_index(Some(value))
            .ok_or_else(|| format!("no scene is called `{value}`"))?;
        selected.push(index);
    }
    // Gallery order, not the order the flags came in: a diff of two runs is
    // read screen by screen.
    selected.sort_unstable();
    selected.dedup();
    Ok(selected)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Args, String> {
        Args::parse(args.iter().map(|arg| (*arg).to_owned()))
    }

    #[test]
    fn the_default_run_is_every_screen_at_the_viewers_size() {
        let args = parse(&[]).expect("no flags is a run");
        assert_eq!(args.out, PathBuf::from("shots/stills"));
        assert_eq!(args.lang, Lang::Zh);
        assert_eq!((args.width, args.height), (WIDTH, HEIGHT));
        assert_eq!(select(&args.scenes).unwrap().len(), META.len());
    }

    #[test]
    fn a_scene_may_be_spelled_the_way_the_command_line_spells_it() {
        let args = parse(&["--scene", "sw"]).expect("an alias is a scene");
        let selected = select(&args.scenes).unwrap();
        assert_eq!(selected, vec![scene_index(Some("align")).unwrap()]);
    }

    /// Two names for one screen write one set of files: a duplicate would
    /// overwrite the same SVG twice and report two runs.
    #[test]
    fn repeated_scenes_collapse_to_gallery_order() {
        let args = parse(&["--scene", "tree", "--scene", "align", "--scene", "tree"])
            .expect("three names are a run");
        let selected = select(&args.scenes).unwrap();
        assert_eq!(
            selected,
            vec![
                scene_index(Some("align")).unwrap(),
                scene_index(Some("tree")).unwrap()
            ]
        );
    }

    #[test]
    fn an_unknown_flag_or_scene_is_an_error() {
        assert!(parse(&["--nope"]).unwrap_err().contains("--nope"));
        assert!(parse(&["--scene"]).is_err());
        assert!(parse(&["--width", "wide"]).is_err());
        assert!(parse(&["--width", "0"]).is_err());
        assert!(select(&["nope".to_owned()]).is_err());
    }

    #[test]
    fn english_and_a_custom_size_come_through() {
        let args = parse(&["--lang", "EN", "--width", "800", "--height", "600"])
            .expect("a language and a size are a run");
        assert_eq!(args.lang, Lang::En);
        assert_eq!((args.width, args.height), (800.0, 600.0));
    }
}
