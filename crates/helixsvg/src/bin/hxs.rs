//! `hxs` — compile `.hxs` sources to SVG.
//!
//!     hxs figures/tree.hxs                     # writes figures/tree.svg
//!     hxs figures/tree.hxs -o shots/tree.html -H
//!     hxs figures/*.hxs -o shots/fig            # one file per input
//!
//! The source extension is the tool's name; `tree.hxs → tree.svg` reads as
//! "the hxs compiler ate it". It used to be `.fig`, which collided with XFig
//! for no benefit (`docs/HELIXSVG.md` §9).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Parser;
use helixsvg::{Font, Vars, compile_with_font, svg};

/// Compile `.hxs` figure sources to SVG.
#[derive(Parser)]
#[command(name = "hxs", version, about, long_about = None)]
struct Cli {
    /// Sources to compile.
    #[arg(value_name = "INPUT", required = true)]
    inputs: Vec<PathBuf>,

    /// Output file (`tree.svg`, `tree.html`) or directory. Defaults to the
    /// input's own directory.
    #[arg(short, long, value_name = "PATH")]
    out: Option<PathBuf>,

    /// Write an HTML page instead of bare SVG.
    #[arg(short = 'H', long)]
    html: bool,

    /// Write the result to stdout. Only with a single input.
    #[arg(short, long)]
    stdout: bool,

    /// Measure text in this font file instead of the built-in ASCII face.
    ///
    /// The picture goes out as `<text>`, so this changes the widths and the
    /// bounds, not the shapes: a preview and a browser still need a face that
    /// has the characters.
    #[arg(long, value_name = "PATH")]
    font: Option<PathBuf>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    if cli.stdout && cli.inputs.len() > 1 {
        eprintln!(
            "hxs：--stdout 只能配一个输入，这里给了 {}",
            cli.inputs.len()
        );
        return ExitCode::FAILURE;
    }
    let ext = if cli.html { "html" } else { "svg" };
    let mut failed = false;
    for input in &cli.inputs {
        match one(input, &cli, ext) {
            Ok(summary) => {
                if !cli.stdout {
                    println!("{summary}");
                }
            }
            Err(msg) => {
                eprintln!("{msg}");
                failed = true;
            }
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// Compiles one source. Every diagnostic is prefixed with the file it came from,
/// in the usual `file:line:col` shape so an editor or `grep` can jump to it, and
/// so a batch over many figures still says which one broke.
fn one(input: &Path, cli: &Cli, ext: &str) -> Result<String, String> {
    let src =
        fs::read_to_string(input).map_err(|e| format!("{}: {e}", input.display()))?;
    let font = match &cli.font {
        Some(path) => {
            let bytes =
                fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
            Font::from_bytes(&bytes).map_err(|e| format!("{}: {e}", path.display()))?
        }
        None => Font::builtin().clone(),
    };
    let figure = compile_with_font(&src, &Vars::new(), &font).map_err(|diags| {
        diags
            .iter()
            .map(|d| format!("{}:{}", input.display(), d))
            .collect::<Vec<_>>()
            .join("\n")
    })?;
    let body = if cli.html {
        svg::to_html(&figure, &input.display().to_string())
    } else {
        svg::to_svg(&figure)
    };
    if cli.stdout {
        print!("{body}");
        return Ok(String::new());
    }
    let path = destination(input, cli.out.as_deref(), ext);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)
            .map_err(|e| format!("建不了目录 {}：{e}", dir.display()))?;
    }
    fs::write(&path, body).map_err(|e| format!("写不了 {}：{e}", path.display()))?;
    let (w, h) = figure.size();
    Ok(format!(
        "{}  {w:.0}×{h:.0}  {} 个图元",
        path.display(),
        figure.items.len()
    ))
}

/// Where a source writes to. A `-o` with an `.svg` / `.html` extension names the
/// file; anything else is a directory, which is what makes `hxs *.hxs -o out/`
/// do the obvious thing.
fn destination(input: &Path, out: Option<&Path>, ext: &str) -> PathBuf {
    let stem = input.file_stem().unwrap_or_default();
    match out {
        None => input.with_extension(ext),
        Some(p) if is_file(p) => p.to_path_buf(),
        Some(dir) => dir.join(stem).with_extension(ext),
    }
}

fn is_file(p: &Path) -> bool {
    p.extension().is_some_and(|e| e == "svg" || e == "html")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_out_the_extension_changes_in_place() {
        assert_eq!(
            destination(Path::new("figures/tree.hxs"), None, "svg"),
            PathBuf::from("figures/tree.svg")
        );
    }

    #[test]
    fn an_out_with_an_extension_names_the_file() {
        assert_eq!(
            destination(Path::new("a.hxs"), Some(Path::new("shots/a.html")), "html"),
            PathBuf::from("shots/a.html")
        );
    }

    #[test]
    fn any_other_out_is_a_directory() {
        assert_eq!(
            destination(Path::new("a.hxs"), Some(Path::new("shots/fig")), "svg"),
            PathBuf::from("shots/fig/a.svg")
        );
    }
}
