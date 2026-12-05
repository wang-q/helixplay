//! Golden files: what the writer puts on disk, frozen.
//!
//! `svg::to_svg` is a pure function of the IR, so any change in its bytes is a
//! change in what a browser shows. Either the language grew, or the writer
//! drifted — both deserve a diff in the review rather than a quiet new output.
//!
//! Two samples, two jobs: `tree.hxs` is the layout (Newick → coordinates) and
//! `primer.hxs` is the writer (every statement once, both `math` forms, a turned
//! `group`). Regenerate after a *deliberate* change and read the diff:
//!
//! ```text
//! cargo run -p helixsvg --bin hxs -- crates/helixsvg/figures/tree.hxs \
//!     -o crates/helixsvg/tests/golden/tree.svg
//! ```
//!
//! Line endings are not normalised here: `.gitattributes` pins `eol=lf`, so the
//! bytes on disk are the bytes this test compares.

use std::path::{Path, PathBuf};

use helixsvg::{compile, svg};

fn check(name: &str, source: &str, golden: &str) {
    let figure = match compile(source) {
        Ok(figure) => figure,
        Err(diags) => {
            let message = diags
                .iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n");
            panic!("{name}.hxs 编不过：\n{message}");
        }
    };
    let got = svg::to_svg(&figure);
    assert!(
        got == golden,
        "{name}.svg 变了（{}）：\n{}\n\n确认是有意的改动之后，用 hxs 重出这一份基准。",
        name,
        first_difference(&got, golden)
    );
}

/// The first line that differs, with a little context, clipped so that one
/// formula's path data does not fill the terminal.
fn first_difference(got: &str, want: &str) -> String {
    let got_lines: Vec<&str> = got.lines().collect();
    let want_lines: Vec<&str> = want.lines().collect();
    for index in 0..got_lines.len().max(want_lines.len()) {
        let (a, b) = (got_lines.get(index), want_lines.get(index));
        if a == b {
            continue;
        }
        let clip = |line: Option<&&str>| match line {
            Some(line) => line.chars().take(120).collect::<String>(),
            None => "<没有这一行>".to_string(),
        };
        return format!(
            "第 {} 行\n  现在：{}\n  基准：{}",
            index + 1,
            clip(a),
            clip(b)
        );
    }
    "内容相同，只有结尾不同".to_string()
}

#[test]
fn tree_matches_its_golden() {
    check(
        "tree",
        include_str!("../figures/tree.hxs"),
        include_str!("golden/tree.svg"),
    );
}

#[test]
fn primer_matches_its_golden() {
    check(
        "primer",
        include_str!("../figures/primer.hxs"),
        include_str!("golden/primer.svg"),
    );
}

/// A sample without a golden is a sample nobody compares, and a golden without
/// a sample is a file that can never be regenerated. Keep the two sets equal.
#[test]
fn every_figure_has_a_golden() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let figures = stems(&root.join("figures"), "hxs");
    let goldens = stems(&root.join("tests").join("golden"), "svg");
    assert_eq!(
        figures, goldens,
        "figures/ 与 tests/golden/ 要一一对应：新样例先用 hxs 出一份 .svg 基准"
    );
}

fn stems(dir: &Path, extension: &str) -> Vec<PathBuf> {
    let mut names: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("读不了 {}：{e}", dir.display()))
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            if path.extension()? != extension {
                return None;
            }
            Some(PathBuf::from(path.file_stem()?))
        })
        .collect();
    names.sort();
    names
}
