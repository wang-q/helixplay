//! What shape a screen's content has, read from the scene's own directory.
//!
//! [`crate::layout`] decides where the *slots* are — margins, the heading, the
//! three footer lines, the split. That is one set of numbers for all fifty-one
//! screens, and it has to be: a margin that differs by six pixels reads as
//! "this slide moved".
//!
//! What goes *inside* a slot was each screen's own business, and each screen
//! tuned it with numbers only its author could explain. `phred` placed its read
//! labels at `canvas.min.x + 96`, its first column at `label_x + 58`, its rows
//! `clamp(40, 130)` apart, its chips `100` wide and `0.62` of the row pitch
//! tall, and three type sizes at `17 / 15 / 12`. `chain` set a column at `260`,
//! `wave` at `250`. Nothing in the repository could tell you whether those two
//! were meant to agree, because nothing put them side by side.
//!
//! A chip is a hundred pixels wide because a letter and a score have to fit,
//! not because the window is 1600 across. That is a fact about the content, so
//! it moves next to the content: `assets/scenes/<scene>/layout.txt`, one
//! `key: value` per fact, embedded with `include_str!` like the copy.
//!
//! ```text
//! shape: grid+bars
//! cell: 100
//! row_gap_limits: 40..130
//! type: 17 15 12
//! ```
//!
//! Three kinds of value are allowed: a number, a `lo..hi` range the slot's
//! arithmetic may clamp into, and a row of numbers for a small step (the three
//! type sizes). Rows and columns are *not* here — how many reads and how many
//! sites is the data, and the screen passes `reads.len()` and `sites.len()`.
//!
//! What is deliberately not in the file: leading. The distance from a row to
//! the rule under it, from the last row to the consensus line, from a bar to
//! the next bar — that is the breathing of one kind of figure, and it belongs
//! to the figure's vocabulary, not to a screen's data. Those numbers are named
//! `LEAD_*` below and shared.
//!
//! A wrong key is a panic, not a default: a layout that silently falls back is
//! a screen that moves by four pixels and nobody knows why.

use std::collections::BTreeMap;
use std::sync::OnceLock;

/// One screen's content shape, parsed once.
///
/// The variant says which arrangement a screen is drawn in; the fields say what
/// that arrangement needs. They are kept apart rather than in one wide struct
/// because a chip's width means nothing to a screen of paired bars, and a field
/// that nobody reads is a number that drifts from the screen it was tuned for.
#[derive(Clone, Copy, Debug)]
pub enum Geometry {
    /// A grid of chips — one per read and site — with a column of bars beside
    /// it. `phred`.
    GridBars(GridBars),
}

/// The facts a grid of chips needs.
#[derive(Clone, Copy, Debug)]
pub struct GridBars {
    /// Width of one chip.
    pub cell: f32,
    /// Distance between two chips on one row.
    pub cell_gap: f32,
    /// Height of a chip as a share of the row pitch.
    pub cell_height: f32,
    /// Bounds the share is held to, so a three-read example does not draw
    /// three enormous boxes and a six-read one does not draw slivers.
    pub cell_height_limits: (f32, f32),
    /// Left edge of the read labels, from the slot's left edge.
    pub label_inset: f32,
    /// From the labels' left edge to the centre of the first column.
    pub column_offset: f32,
    /// Bounds on the row pitch: a short example leaves the rest of the column
    /// empty rather than throwing its rows to the four corners.
    pub row_gap_limits: (f32, f32),
    /// Width the base labels take at the left of the bar column.
    pub bar_label: f32,
    /// Width the value `1.00` takes at the right of the bar column.
    pub bar_value: f32,
    /// Narrowest a bar may get on a window too small for the column.
    pub bar_min: f32,
    /// Height of one bar.
    pub bar_height: f32,
    /// The three type sizes printed inside the figure: residue and value,
    /// label, and the small print on ticks and scores.
    pub number: f32,
    /// See [`GridBars::number`].
    pub text: f32,
    /// See [`GridBars::number`].
    pub small: f32,
}

/// Leading: the breathing of a pileup, shared by every screen drawn as one.
///
/// These are not in `layout.txt` on purpose. A screen says how big a chip is;
/// how far a row sits above the rule under it is a property of the figure, and
/// a second screen with a grid gets these for free.
pub mod lead {
    /// From the heading's baseline down to the reference row.
    pub const REF: f32 = 28.0;
    /// From the reference row down to the middle of the first read.
    pub const BAND: f32 = 34.0;
    /// Closest the consensus line may come to the slot's bottom edge.
    pub const FLOOR: f32 = 106.0;
    /// From the last read's middle to the rule above the consensus line: half
    /// a chip plus the gap that keeps the two from touching.
    pub const CLEARANCE: f32 = 62.0;
    /// From the consensus line down to its caption.
    pub const CAPTION: f32 = 66.0;
    /// From the heading down to the verdict in the bar column.
    pub const VERDICT: f32 = 36.0;
    /// From the verdict down to the error rate under it.
    pub const QUALITY: f32 = 28.0;
    /// From the consensus line up to the vote line.
    pub const VOTE: f32 = 34.0;
    /// From the error rate down to the first bar.
    pub const FIRST_BAR: f32 = 62.0;
    /// From the vote line down to the last bar.
    pub const LAST_BAR: f32 = 70.0;
    /// Closest two bars may sit.
    pub const BAR_GAP_MIN: f32 = 30.0;
}

/// One scene whose layout lives under `assets/scenes/`.
struct Source {
    /// Directory under `assets/scenes/`.
    dir: &'static str,
    /// `layout.txt`, embedded.
    src: &'static str,
}

/// Every scene that has moved its shape out of its Rust file.
///
/// Adding a row is the whole cost of moving the next one.
static SOURCES: [Source; 1] = [Source {
    dir: "phred",
    src: include_str!("../../../assets/scenes/phred/layout.txt"),
}];

/// The parsed files, built on the first lookup.
fn parsed() -> &'static BTreeMap<&'static str, Geometry> {
    static PARSED: OnceLock<BTreeMap<&'static str, Geometry>> = OnceLock::new();
    PARSED.get_or_init(|| {
        SOURCES
            .iter()
            .map(|source| (source.dir, parse(source.dir, source.src)))
            .collect()
    })
}

/// The shape of `dir`, or a panic naming the file that is missing.
pub fn geometry(dir: &str) -> &'static Geometry {
    parsed().get(dir).unwrap_or_else(|| {
        panic!(
            "assets/scenes/{dir}/layout.txt is not registered in scene_layout::SOURCES"
        )
    })
}

/// The grid of `dir`, or a panic naming the file when it is not registered.
pub fn grid_bars(dir: &str) -> &'static GridBars {
    match geometry(dir) {
        Geometry::GridBars(shape) => shape,
    }
}

/// `assets/scenes/<dir>/layout.txt`, for the messages.
fn path(dir: &str) -> String {
    format!("assets/scenes/{dir}/layout.txt")
}

/// Reads one file into the facts a grid needs.
///
/// Keys are taken one by one and removed; whatever is left over is a key that
/// does not exist. That catches both halves of a typo — a fact the file never
/// states, and a line the code will never read.
fn parse(dir: &str, source: &'static str) -> Geometry {
    let file = path(dir);
    let mut map: BTreeMap<&'static str, (&'static str, usize)> = BTreeMap::new();
    for (index, raw) in source.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once(':') else {
            panic!(
                "{file}:{}: a layout line reads `key: value`, got {line:?}",
                index + 1
            );
        };
        let key = key.trim();
        let value = value.trim();
        assert!(!key.is_empty(), "{file}:{}: empty key", index + 1);
        assert!(
            !value.is_empty(),
            "{file}:{}: `{key}` has no value",
            index + 1
        );
        if map.insert(key, (value, index + 1)).is_some() {
            panic!("{file}:{}: `{key}` appears twice", index + 1);
        }
    }

    let mut take = |key: &str| -> (&'static str, usize) {
        map.remove(key)
            .unwrap_or_else(|| panic!("{file}: `{key}` is missing"))
    };

    let (shape, line) = take("shape");
    let geometry = match shape {
        "grid+bars" => Geometry::GridBars(parse_grid_bars(&file, &mut take)),
        other => panic!(
            "{file}:{line}: unknown shape {other:?}; the shape so far is `grid+bars`"
        ),
    };

    assert!(map.is_empty(), "{file}: unknown keys {map:?}");
    geometry
}

/// The facts a grid of chips states.
fn parse_grid_bars(
    file: &str,
    take: &mut dyn FnMut(&str) -> (&'static str, usize),
) -> GridBars {
    let [number_size, text_size, small_size] = triple(file, take("type"));
    GridBars {
        cell: number(file, take("cell")),
        cell_gap: number(file, take("cell_gap")),
        cell_height: number(file, take("cell_height")),
        cell_height_limits: limits(file, take("cell_height_limits")),
        label_inset: number(file, take("label_inset")),
        column_offset: number(file, take("column_offset")),
        row_gap_limits: limits(file, take("row_gap_limits")),
        bar_label: number(file, take("bar_label")),
        bar_value: number(file, take("bar_value")),
        bar_min: number(file, take("bar_min")),
        bar_height: number(file, take("bar_height")),
        number: number_size,
        text: text_size,
        small: small_size,
    }
}

/// One number, with the line it came from in the message.
fn number(file: &str, (text, line): (&'static str, usize)) -> f32 {
    text.parse()
        .unwrap_or_else(|_| panic!("{file}:{line}: `{text}` is not a number"))
}

/// A `lo..hi` range, refused when it is backwards.
fn limits(file: &str, (text, line): (&'static str, usize)) -> (f32, f32) {
    let (lo, hi) = text
        .split_once("..")
        .unwrap_or_else(|| panic!("{file}:{line}: `{text}` is not a range `lo..hi`"));
    let lo = number(file, (lo, line));
    let hi = number(file, (hi, line));
    assert!(lo <= hi, "{file}:{line}: range `{text}` runs backwards");
    (lo, hi)
}

/// A row of exactly three numbers — the figure's three type sizes.
fn triple(file: &str, (text, line): (&'static str, usize)) -> [f32; 3] {
    let parts: Vec<&'static str> = text.split_whitespace().collect();
    assert!(
        parts.len() == 3,
        "{file}:{line}: `{text}` needs three sizes, got {}",
        parts.len()
    );
    [
        number(file, (parts[0], line)),
        number(file, (parts[1], line)),
        number(file, (parts[2], line)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A complete file, with one line appended by the caller.
    fn sample(extra: &str) -> &'static str {
        let text = format!(
            "shape: grid+bars\n\
             cell: 100\n\
             cell_gap: 12\n\
             cell_height: 0.62\n\
             cell_height_limits: 30..56\n\
             label_inset: 96\n\
             column_offset: 58\n\
             row_gap_limits: 40..130\n\
             bar_label: 26\n\
             bar_value: 70\n\
             bar_min: 80\n\
             bar_height: 30\n\
             type: 17 15 12\n\
             {extra}"
        );
        Box::leak(text.into_boxed_str())
    }

    /// The file the screen actually draws from, read back as numbers.
    #[test]
    fn the_pileup_reads_back_as_the_shape_it_draws() {
        let shape = grid_bars("phred");
        assert_eq!(shape.cell, 100.0);
        assert_eq!(shape.cell_gap, 12.0);
        assert_eq!(shape.cell_height, 0.62);
        assert_eq!(shape.cell_height_limits, (30.0, 56.0));
        assert_eq!(shape.label_inset, 96.0);
        assert_eq!(shape.column_offset, 58.0);
        assert_eq!(shape.row_gap_limits, (40.0, 130.0));
        assert_eq!(shape.bar_label, 26.0);
        assert_eq!(shape.bar_value, 70.0);
        assert_eq!(shape.bar_min, 80.0);
        assert_eq!(shape.bar_height, 30.0);
        assert_eq!((shape.number, shape.text, shape.small), (17.0, 15.0, 12.0));
    }

    /// A screen that is not registered is a message naming the file, not a
    /// default shape drawn at somebody else's numbers.
    #[test]
    #[should_panic(expected = "assets/scenes/nobody/layout.txt is not registered")]
    fn an_unregistered_screen_is_named() {
        geometry("nobody");
    }

    #[test]
    #[should_panic(expected = "is missing")]
    fn a_missing_key_is_refused() {
        parse("sample", "shape: grid+bars\n");
    }

    /// A key the code does not read is a fact the file thinks it is setting.
    #[test]
    #[should_panic(expected = "unknown keys")]
    fn a_key_nobody_reads_is_refused() {
        parse("sample", sample("cell_width: 120\n"));
    }

    #[test]
    #[should_panic(expected = "runs backwards")]
    fn a_range_that_runs_backwards_is_refused() {
        let text =
            sample("").replace("row_gap_limits: 40..130", "row_gap_limits: 130..40");
        parse("sample", Box::leak(text.into_boxed_str()));
    }

    #[test]
    #[should_panic(expected = "needs three sizes")]
    fn three_sizes_means_three() {
        let text = sample("").replace("type: 17 15 12", "type: 17 15");
        parse("sample", Box::leak(text.into_boxed_str()));
    }

    #[test]
    #[should_panic(expected = "unknown shape")]
    fn a_shape_nobody_has_written_yet_is_refused() {
        let text = sample("").replace("shape: grid+bars", "shape: plot");
        parse("sample", Box::leak(text.into_boxed_str()));
    }

    #[test]
    #[should_panic(expected = "is not a number")]
    fn a_value_that_is_not_a_number_says_which_line() {
        let text = sample("").replace("cell: 100", "cell: wide");
        parse("sample", Box::leak(text.into_boxed_str()));
    }
}
