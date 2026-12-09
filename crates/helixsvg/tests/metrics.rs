//! How wide a run is, and where its box ends.
//!
//! These numbers come from the font's own tables (`head`/`hhea`/`hmtx` of the
//! subset), read at run time by `font::Font`; there is no separate width table
//! to drift from the bytes the renderer draws.
//! so they are the only place in the crate that can notice the table going
//! stale or the font being replaced.

use std::path::Path;

use helixsvg::font;

fn ok(src: &str) -> helixsvg::Figure {
    helixsvg::compile(src).unwrap_or_else(|d| panic!("{src}: {d:?}"))
}

#[test]
fn an_ideograph_is_one_em_and_a_capital_is_narrower() {
    // 法 is full width in this face; `A` is 574/1000. The first comes from the
    // table's `default`, the second from a row of its own -- both numbers are
    // read off the font, not off a rendering, so a replacement font fails here
    // first.
    assert!((font::text_width("法", 10.0) - 10.0).abs() < 1e-3);
    assert!((font::text_width("A", 10.0) - 5.74).abs() < 1e-3);
    assert!((font::text_width(" ", 10.0) - 2.2).abs() < 1e-3);
}

#[test]
fn an_unlisted_ideograph_takes_the_default_not_a_guess() {
    // Nothing in the sources uses 龘, so it has no row. It is an ideograph, so
    // it has to come out one em wide -- the ASCII half-width guess would put a
    // label made of such characters half a box too narrow.
    assert!(!font::measured('龘'));
    assert!((font::text_width("龘", 12.0) - 12.0).abs() < 1e-3);
}

#[test]
fn a_run_scales_with_its_size_and_adds_up() {
    let small = font::text_width("Homo sapiens", 10.0);
    assert!((font::text_width("Homo sapiens", 20.0) - small * 2.0).abs() < 1e-3);
    let halves = font::text_width("Homo", 10.0) + font::text_width(" sapiens", 10.0);
    assert!((small - halves).abs() < 1e-3, "{small} vs {halves}");
}

#[test]
fn an_east_anchored_run_ends_exactly_at_its_anchor() {
    let fig = ok("text (100, 50) \"Homo\" size=10 anchor=e;");
    let w = font::text_width("Homo", 10.0);
    assert!((fig.bounds.max.x - 100.0).abs() < 1e-3, "{:?}", fig.bounds);
    assert!(
        (fig.bounds.min.x - (100.0 - w)).abs() < 1e-3,
        "{:?}",
        fig.bounds
    );
}

#[test]
fn the_box_is_the_line_and_not_the_ink() {
    // A figure reserves the font's line box, which is taller than the letters:
    // that is why a label has a little air above it and a descender is not
    // clipped.
    assert!(font::ascent() > 0.7, "{}", font::ascent());
    assert!(font::descent() > 0.1, "{}", font::descent());
    let fig = ok("text (0, 0) \"Hg\" size=20;");
    assert!((fig.bounds.max.y - 20.0 * font::ascent()).abs() < 1e-3);
    assert!((fig.bounds.min.y + 20.0 * font::descent()).abs() < 1e-3);
}

#[test]
fn every_ascii_character_in_a_figure_has_its_own_row() {
    // An ideograph is allowed to fall back to the table's `default`; that is
    // what the default is for. ASCII is not: its fallback is a half-width
    // guess, so a row that went missing would silently shrink the box. This
    // therefore checks that the table was regenerated after the figures
    // changed -- which is all one can check from here. Whether an ideograph's
    // *glyph* made it into the subset is decided by tools/make_font_subset.py,
    // which exits non-zero when a character has no outline.
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("figures");
    let mut checked = 0;
    for entry in std::fs::read_dir(&dir).expect("figures directory") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("hxs") {
            continue;
        }
        let src = std::fs::read_to_string(&path).expect("read");
        for ch in src.chars().filter(|c| *c >= ' ') {
            assert!(
                font::measured(ch) || !ch.is_ascii(),
                "{} 里的 {ch:?} 不在表里——重跑 tools/make_font_subset.py",
                path.display()
            );
            checked += 1;
        }
    }
    assert!(checked > 0, "figures/ 里一个 .hxs 都没找到");
}
