//! What every figure screen owes its page, checked once.
//!
//! A screen whose drawing is `assets/scenes/<dir>/figure.hxs` does not write
//! its own drawing code, so it should not write its own checks either. Three
//! things belong to the shell rather than to the screen:
//!
//! - **every mark sits on the page it was given** ([`marks_on_the_page`]). A
//!   figure places itself with `let`, from the slots the template handed it; one
//!   wrong `let` puts a row on the footer line, and that is the same mistake in
//!   every screen.
//! - **the words are in the files** ([`audit`]): every tick lands in a stage the
//!   copy file has a line for, every part of that line is a sentence, and the
//!   drawing compiles on every tick of every specimen.
//! - **the text pool is a list, read by position** ([`stills_of`]). A screen
//!   says what its pool does in [`crate::scene_story::Model::POOL`]: a fixed
//!   number of runs is pinned, a list that arrives with the walk only claims
//!   it is the same on every tick of a specimen, and a list that grows claims
//!   nothing.
//! - **both writers read the figure the same way** ([`writers_agree`]). The
//!   SVG file and the PDF a second writer makes of the same still must hold the
//!   same page, the same faces and the same words, or the window and the file
//!   would disagree silently (`docs/DEBT.md`).
//!
//! What stays in a scene's own test module is its arithmetic: a bar ending where
//! its frequency says, a card showing the row under the cursor. Those are the
//! screen's claims, not the template's.

use helixlang::ir::{FillRule, Join};
use helixlang::{
    Anchor, Cap, Cut, Face, Figure, Item, P, Paint, Record, Style, Var, Vars,
};

use crate::copy;
use crate::layout::Frame;
use crate::loc::Lang;
use crate::scene::Screen;
use crate::scene_script;
use crate::scene_story::{Model, Pool, Story};

/// Everything the shell can say about a screen without knowing which one it is.
///
/// A screen made of files makes these claims, and each holds whatever it draws:
/// every specimen has an id the command line can name and a caption in both
/// languages, the three headings are keys in the copy file, every tick lands in
/// a stage its copy file has a line for, every part of that line is a sentence
/// the file holds, the drawing compiles on every tick of every specimen, and
/// the text pool behaves as the screen declared ([`Pool`]). Each of those is
/// the template's rule, not the screen's, so each screen was writing them out
/// again with its own fixture and its own wording — and the last one only where
/// someone remembered.
///
/// The *length* of the pool is not one rule — a list that has not arrived yet
/// is zero runs (§190) — so the screen says which kind it has and this asks for
/// exactly that.
///
/// What a screen still checks itself is what only it can: how many rows its
/// statistics panel has, which sentence the last tick says, where a bar ends.
pub fn audit<M: Model>() {
    let examples = M::examples();
    assert!(
        !examples.is_empty(),
        "a screen with files offers a specimen"
    );
    let mut ids: Vec<&str> = Vec::new();
    for example in examples {
        let id = M::id(example);
        assert!(!id.is_empty(), "a specimen needs an id for `--example`");
        assert!(!ids.contains(&id), "two specimens answer to `{id}`");
        ids.push(id);
    }

    let dir = M::ASSETS.expect("a screen of files names its directory");
    // The window every screen opens at, laid out on the screen's own template:
    // the same frame the story cuts its plan from, so the marks checked here are
    // the marks the reader sees.
    let frame = Frame::of(P::new(1600.0, 900.0), M::template());
    // The three phrases under the title are the file's too. A key the file
    // forgot is a panic on the first frame rather than a compile error, so the
    // screen that moved its words out has them looked up here.
    for phrase in [M::meta().name, M::meta().subtitle, M::meta().tagline] {
        for lang in [Lang::Zh, Lang::En] {
            assert!(
                phrase.resolved(lang).is_some(),
                "{:?}: a heading key is missing in `{dir}` for {lang:?}",
                M::ID
            );
        }
    }
    for index in 0..examples.len() {
        let story = Story::<M>::at(index);
        let id = M::id(story.example());
        let len = story.timeline_len();
        assert!(len > 0, "{id} has no ticks");
        for lang in [Lang::Zh, Lang::En] {
            // The caption under the heading is the specimen's name. A screen
            // with one specimen and nothing to choose (`magic`) leaves it empty
            // on purpose — the caption then shows the scene's own name — so a
            // name is owed only by a screen that offers a choice.
            if examples.len() > 1 {
                assert!(
                    !M::name(story.example(), lang).trim().is_empty(),
                    "{id} has no name in {lang:?}"
                );
            }
        }
        for tick in 0..len {
            let stage = M::stage(&story.trace, tick)
                .unwrap_or_else(|| panic!("{id}: tick {tick} has no stage"));
            // The counter reads this every frame; a stage the file does not
            // fold into a phase is a stage the screen added and did not finish.
            story.phase(tick);
            for lang in [Lang::Zh, Lang::En] {
                let parts = copy::fields(dir, &format!("say.{stage}"));
                assert!(!parts.is_empty(), "{id}: `say.{stage}` names no part");
                let vars = M::vars(&story, tick, lang);
                for (part, key) in parts {
                    assert!(
                        !part.is_empty(),
                        "{id}: a part of `say.{stage}` has no name"
                    );
                    // A part the line names is a line that is said: not a key
                    // the file forgot, and not a sentence whose holes are all
                    // empty on this tick.
                    assert!(
                        !copy::say(dir, key, lang, &vars).trim().is_empty(),
                        "{id}: `say.{stage}` says `{part}={key}` and it is blank at {tick} in {lang:?}"
                    );
                }
                assert!(
                    !story.narration(tick, lang).trim().is_empty(),
                    "{id}: no narration at {tick} in {lang:?}"
                );
                // A stage that declares a panel has one; a screen that keys its
                // rows some other way (`magic` reads its own table) is not
                // bound by the declaration, but no row may print blank.
                let rows = story.stats(tick, lang);
                if scene_script::optional(dir, stage, "stat").is_some() {
                    assert!(
                        !rows.is_empty(),
                        "{id}: `say.{stage}` declares a panel and prints none at {tick}"
                    );
                }
                assert!(
                    rows.iter().all(|row| !row.trim().is_empty()),
                    "{id}: a blank statistics row at {tick} in {lang:?}: {rows:?}"
                );
                // The drawing itself: every sentence the stage names renders,
                // and no number is missing from the bag.
                let figure = M::still(&story, tick, lang);
                assert!(!figure.items.is_empty(), "{id}: a blank page at {tick}");
                // Every still is drawn twice — SVG by the writer, pixels by the
                // mesh and text pipelines — and the backend cannot yet draw a
                // handful of what the language can. Until `docs/DEBT.md` pays
                // D2–D5 and D7, a screen that reaches for one of them would draw
                // one picture to the SVG and another to the window, silently.
                reject_stand_ins(&figure, id, tick);
                // The mono face is ASCII on the glass and in the PDF, while a
                // browser's font stack falls back for anything else.
                mono_is_ascii(&figure.items, id, tick);
                // The PDF writer is the second consumer that reads the figure
                // and nothing else, so the two files can be compared as data.
                // Three ticks per specimen keep the font subsetting — the PDF
                // writer's cost — off the longest timelines.
                if tick == 0 || tick + 1 == len || tick == len / 2 {
                    writers_agree(&figure, id, tick, lang);
                }
            }
        }
        // Every mark of every tick sits on the page it was handed. One wrong
        // `let` puts a row on the footer line, and that is the same mistake in
        // every screen, so the shell asks it rather than each screen's test
        // module — the overhang a picture means to have is `Model::SLACK`.
        marks_on_the_page(&stills_of(&story), &frame, M::SLACK);
    }

    // The pool, in the form the screen said it has. A screen whose list arrives
    // with the walk claims nothing about its length, and this asks for nothing.
    match M::POOL {
        Pool::Grows => {}
        Pool::Same => same_pool::<M>(),
        Pool::Pinned(slots) => pinned_pool::<M>(slots),
    }
}

/// Panics if a monospaced run holds a character the face does not have.
///
/// The window draws `Mono` in Bevy's Fira Mono subset and the PDF writer in
/// Courier; neither carries a CJK glyph, so `空位` set in mono is invisible on
/// the glass and an error in the PDF — while a browser's font stack falls back
/// and shows it. Three answers to one run is two too many, so the shell refuses
/// it here rather than letting the screen look different in each.
fn mono_is_ascii(items: &[Item], id: &str, tick: usize) {
    for item in items {
        match item {
            Item::Text {
                face: Face::Mono,
                text,
                ..
            } => {
                if let Some(ch) = text.chars().find(|ch| !ch.is_ascii()) {
                    panic!(
                        "{id} tick {tick}: `{ch}` is set in the mono face, which is ASCII-only"
                    );
                }
            }
            Item::Clip { items, .. } => mono_is_ascii(items, id, tick),
            _ => {}
        }
    }
}

/// Panics if a still reaches for a mark the Bevy backend only approximates.
///
/// The language draws all of these — the SVG and PDF writers honour them — but
/// the mesh and text pipelines flatten, drop or ignore them, so the window would
/// disagree with the file without saying so. `docs/DEBT.md` D2–D5 and D7 are
/// those gaps; until they are paid, the shell refuses a screen that uses one
/// rather than letting it through quietly.
fn reject_stand_ins(figure: &Figure, id: &str, tick: usize) {
    for item in &figure.items {
        if let Item::Text { face, cut, .. } = item {
            assert!(
                *face != Face::Serif,
                "{id} tick {tick}: `Serif` is drawn in the UI face (DEBT D4)"
            );
            assert!(
                *cut == Cut::Plain,
                "{id} tick {tick}: `cut` is accepted but not drawn (DEBT D5)"
            );
        }
        reject_item(item, id, tick);
    }
}

/// One mark: a clip window (D3), a style the backend only approximates (D2, D7),
/// or a path whose holes a solid fill would close (D7).
fn reject_item(item: &Item, id: &str, tick: usize) {
    if let Item::Path { subpaths, .. } = item {
        assert!(
            subpaths.len() <= 1,
            "{id} tick {tick}: a multi-subpath fill is filled solid (DEBT D7)"
        );
    }
    if matches!(item, Item::Clip { .. }) {
        panic!("{id} tick {tick}: `clip` is dropped, not honoured (DEBT D3)");
    }
    if let Some(style) = item.style() {
        reject_style(style, id, tick);
    }
}

/// A style the mesh pipeline cannot draw as written: a non-solid fill (D2), and
/// the stroke decorations it ignores (D7).
fn reject_style(style: &Style, id: &str, tick: usize) {
    if let Some(paint) = &style.fill {
        assert!(
            matches!(paint, Paint::Solid(_)),
            "{id} tick {tick}: a non-solid fill is flattened to its midpoint colour (DEBT D2)"
        );
    }
    assert!(
        style.double.is_none(),
        "{id} tick {tick}: `double` is accepted but not drawn (DEBT D7)"
    );
    assert!(
        style.fading.is_none(),
        "{id} tick {tick}: `fading` is accepted but not drawn (DEBT D7)"
    );
    assert!(
        style.fillrule == FillRule::NonZero,
        "{id} tick {tick}: `fillrule` is accepted but not honoured (DEBT D7)"
    );
    assert!(
        style.cap != Cap::Rect,
        "{id} tick {tick}: `cap=rect` is drawn as a butt end (DEBT D7)"
    );
    assert!(
        style.join == Join::Miter,
        "{id} tick {tick}: a non-miter join is drawn square (DEBT D7)"
    );
    assert!(
        (style.miterlimit - 10.0).abs() <= f32::EPSILON,
        "{id} tick {tick}: `miterlimit` is accepted but not honoured (DEBT D7)"
    );
}

/// Width of a run in the face its figure measured it with, in logical pixels.
///
/// The layout's own arithmetic: the embedded face's advances, no kerning. A
/// screen's test that asks "does this line fit" asks about the drawing, so the
/// number must not come from the backend's text table.
pub fn text_width(text: &str, face: Face, cut: Cut, size: f32) -> f32 {
    face.width(crate::font::face(), cut, text, size)
}

/// Every mark of every still inside `frame`'s safe area, give or take `slack`.
///
/// Slack is for the deliberate overhangs — a cursor band that runs a little past
/// the stage on both sides, a heading that starts four pixels left of the text
/// column — not for a relaxed check: a mark that lands on the footer line is a
/// hundred pixels out, and no slack worth the name would hide it.
///
/// A mark with no ink is not a mark ([`inked`]): a figure may keep the geometry
/// it means to hide, and `lambda` does — the segments of its curve that leave
/// the box are drawn with `opacity` 0 rather than left out.
pub fn marks_on_the_page(figures: &[Figure], frame: &Frame, slack: f32) {
    let (min, max) = (frame.safe.min, frame.safe.max);
    for (tick, figure) in figures.iter().enumerate() {
        for item in &figure.items {
            mark_on_the_page(item, min, max, slack, tick);
        }
    }
}

/// One mark, or every mark a clip holds, against the page.
fn mark_on_the_page(item: &Item, min: P, max: P, slack: f32, tick: usize) {
    if !inked(item) {
        return;
    }
    match item {
        Item::Rect {
            min: left,
            max: right,
            ..
        } => {
            inside(*left, min, max, slack, tick);
            inside(*right, min, max, slack, tick);
        }
        Item::Circle { center, r, .. } | Item::Arc { center, r, .. } => {
            outside_by(center, *r, min, max, slack, tick);
        }
        Item::Wedge { center, outer, .. } => {
            outside_by(center, *outer, min, max, slack, tick)
        }
        Item::Ellipse { center, rx, ry, .. } => {
            inside(P::new(center.x - rx, center.y - ry), min, max, slack, tick);
            inside(P::new(center.x + rx, center.y + ry), min, max, slack, tick);
        }
        Item::Line { pts, .. } => {
            for point in pts {
                inside(*point, min, max, slack, tick);
            }
        }
        Item::Curve { p0, c1, c2, p3, .. } => {
            for point in [p0, c1, c2, p3] {
                inside(*point, min, max, slack, tick);
            }
        }
        // A path walks every subpath; the pen lifting between two is not a
        // straight edge, so the ends are what the page has to hold.
        Item::Path { subpaths, .. } => {
            for sub in subpaths {
                inside(sub.start, min, max, slack, tick);
                for seg in &sub.segs {
                    match seg {
                        helixlang::ir::Seg::Line(to) => {
                            inside(*to, min, max, slack, tick)
                        }
                        helixlang::ir::Seg::Curve { c1, c2, to } => {
                            for point in [c1, c2, to] {
                                inside(*point, min, max, slack, tick);
                            }
                        }
                    }
                }
            }
        }
        Item::Math { pos, .. } | Item::Point { pos, .. } => {
            inside(*pos, min, max, slack, tick);
        }
        // Text is not a mark: a run's width is the font's business, not the
        // page's.
        Item::Text { .. } => {}
        // A clip is a window: the marks the page has to hold are the ones
        // shown through it.
        Item::Clip { items, .. } => {
            for item in items {
                mark_on_the_page(item, min, max, slack, tick);
            }
        }
    }
}

/// Whether an item puts any ink on the page.
///
/// A figure may keep the geometry it means to hide: `lambda` draws the segments
/// of its curve that leave the box with `opacity` 0 rather than skipping the
/// tick (`assets/scenes/lambda/figure.hxs`), so its walk does not stop at the
/// frame. A fully transparent mark is not one the page has to hold — the same
/// reason [`Item::Text`] is not a mark here.
fn inked(item: &Item) -> bool {
    let style = match item {
        Item::Line { style, .. }
        | Item::Curve { style, .. }
        | Item::Arc { style, .. }
        | Item::Wedge { style, .. }
        | Item::Rect { style, .. }
        | Item::Circle { style, .. }
        | Item::Ellipse { style, .. }
        | Item::Path { style, .. }
        | Item::Point { style, .. } => style,
        // A formula is drawn as it stands: its `MathStyle` carries no opacity,
        // and `Still` keeps it as a mark.
        Item::Math { .. } => return true,
        Item::Text { .. } => return false,
        // The window draws nothing itself; its ink is the ink of what it holds.
        Item::Clip { items, .. } => return items.iter().any(inked),
    };
    style.stroke.is_some_and(|ink| ink.a > 0.0)
        || style.fill.is_some_and(|paint| paint.at(0.5).a > 0.0)
}

/// A point has to be inside the page, grown by `slack`.
fn inside(point: P, min: P, max: P, slack: f32, tick: usize) {
    assert!(
        point.x >= min.x - slack
            && point.x <= max.x + slack
            && point.y >= min.y - slack
            && point.y <= max.y + slack,
        "tick {tick}: ({}, {}) is off the page [{}, {}]×[{}, {}] by more than {slack}",
        point.x,
        point.y,
        min.x,
        max.x,
        min.y,
        max.y
    );
}

/// A shape with a radius is inside when its box is: one centre and one width,
/// instead of four edges to keep in step.
fn outside_by(center: &P, r: f32, min: P, max: P, slack: f32, tick: usize) {
    let corner = P::new(center.x - r, center.y - r);
    let far = P::new(center.x + r, center.y + r);
    inside(corner, min, max, slack, tick);
    inside(far, min, max, slack, tick);
}

/// One tick's whole bag, the way a test reads it: the page's slots, the copy
/// table, the stage's line, and the facts — in the language the copy files are
/// keyed in.
///
/// A test that has to look at what the screen handed the drawing starts here
/// rather than at the screen's own `vars`: the same call every screen was
/// making, one per test module, with the same language every time.
pub fn vars_at<M: Model>(story: &Story<M>, tick: usize) -> Vars {
    M::vars(story, tick, Lang::Zh)
}

/// The record run the bag holds under `name` — a column of cells, rows, marks.
pub fn rows_of(vars: &Vars, name: &str) -> Vec<Record> {
    match vars.get(name) {
        Some(Var::Records(rows)) => rows.clone(),
        other => panic!("`{name}` is {other:?}, not a run of records"),
    }
}

/// One record's field, as a number.
pub fn number_of(record: &Record, key: &str) -> f64 {
    match record.get(key) {
        Some(Var::Num(value)) => *value,
        other => panic!("`{key}` is {other:?}, not a number"),
    }
}

/// One record's field, as a line: a `Word` and a `Text` read the same here,
/// because a test asks what the screen said, not which arm it took.
pub fn word_of(record: &Record, key: &str) -> String {
    match record.get(key) {
        Some(Var::Word(text) | Var::Text(text)) => text.clone(),
        other => panic!("`{key}` is {other:?}, not a line"),
    }
}

/// A line the bag holds, as the figure would print it.
pub fn text_of(vars: &Vars, name: &str) -> String {
    match vars.get(name) {
        Some(Var::Text(text) | Var::Word(text)) => text.clone(),
        other => panic!("`{name}` is {other:?}, not a line"),
    }
}

/// The first line of a run of lines the bag holds (`Var::Texts`).
pub fn first_text(vars: &Vars, name: &str) -> String {
    match vars.get(name) {
        Some(Var::Texts(items)) => items.first().cloned().unwrap_or_default(),
        other => panic!("`{name}` is {other:?}, not a run of lines"),
    }
}

/// Every still of a specimen's timeline, in the order the reel holds them.
pub fn stills_of<M: Model>(story: &Story<M>) -> Vec<Figure> {
    (0..story.timeline_len())
        .map(|tick| M::still(story, tick, Lang::Zh))
        .collect()
}

/// Every rectangle in a figure, as `(left, bottom, right, top)`.
pub fn rects_of(figure: &Figure) -> Vec<(f32, f32, f32, f32)> {
    figure
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Rect { min, max, .. } => Some((min.x, min.y, max.x, max.y)),
            _ => None,
        })
        .collect()
}

/// One text run of a compiled figure, as a screen's test reads it.
pub struct Run<'a> {
    /// The string.
    pub text: &'a str,
    /// Baseline point, on the anchor edge.
    pub at: P,
    /// Which horizontal edge `at` refers to.
    pub anchor: Anchor,
    /// Font size in logical pixels.
    pub size: f32,
    /// Face, as the IR spells it.
    pub face: Face,
    /// Which cut of the face it was measured in.
    pub cut: Cut,
}

/// Every text run of a compiled figure, in the order the file draws them.
pub fn runs_of(figure: &Figure) -> Vec<Run<'_>> {
    figure
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text {
                pos,
                anchor,
                text,
                size,
                face,
                cut,
                ..
            } => Some(Run {
                text,
                at: *pos,
                anchor: *anchor,
                size: *size,
                face: *face,
                cut: *cut,
            }),
            _ => None,
        })
        .collect()
}

/// Every text run of a compiled figure, as its own line.
pub fn labels_of(figure: &Figure) -> Vec<String> {
    runs_of(figure)
        .into_iter()
        .map(|run| run.text.to_owned())
        .collect()
}

/// Every text run of a compiled figure, in the order the file draws them.
pub fn texts_in(figure: &Figure) -> Vec<&str> {
    figure
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

/// A screen whose drawing carries the same list of text runs on every tick.
///
/// The pool is as long as the longest still ([`slot_count`]), so a list that
/// grows as the walk goes shifts every label after it, silently, onto the wrong
/// marks. That is worth writing down where it holds — and it holds per
/// specimen, because opening another specimen mounts another reel.
///
/// Called from [`audit`] when the screen declares [`Pool::Same`]; a screen that
/// also knows the number declares [`Pool::Pinned`] instead ([`pinned_pool`]).
pub fn same_pool<M: Model>() {
    for index in 0..M::examples().len() {
        let story = Story::<M>::at(index);
        let figures: Vec<Figure> = (0..story.timeline_len())
            .flat_map(|tick| {
                [Lang::Zh, Lang::En].map(|lang| M::still(&story, tick, lang))
            })
            .collect();
        slot_count(&figures);
    }
}

/// The same, with the length the screen says its drawing has.
pub fn pinned_pool<M: Model>(slots: usize) {
    same_pool::<M>();
    for index in 0..M::examples().len() {
        let story = Story::<M>::at(index);
        let figures: Vec<Figure> = (0..story.timeline_len())
            .flat_map(|tick| {
                [Lang::Zh, Lang::En].map(|lang| M::still(&story, tick, lang))
            })
            .collect();
        let count = slot_count(&figures);
        assert_eq!(
            slots,
            count,
            "{}: the drawing is {slots} text runs, not {count}",
            M::id(story.example())
        );
    }
}

/// How many text runs every still carries — the length of the reel's pool.
///
/// The number is returned so a screen can pin what it expects; the check that
/// matters is that no tick disagrees with another.
pub fn slot_count(figures: &[Figure]) -> usize {
    let mut counts = figures.iter().map(|figure| texts_in(figure).len());
    let first = counts.next().expect("a screen has at least one tick");
    for (tick, count) in figures.iter().map(|f| texts_in(f).len()).enumerate() {
        assert_eq!(
            count, first,
            "tick {tick} has {count} text slots; the pool is indexed by position"
        );
    }
    first
}

// ---------------------------------------------------------------------------
// Two writers, one figure
// ---------------------------------------------------------------------------

/// Points per logical pixel: the scale `pdf::to_pdf` puts on its page.
const PT: f32 = 72.0 / 2.54 / 60.0;

/// The same still through both writers that read a figure, compared as data.
///
/// A figure is neutral: the SVG writer turns it into a file, the PDF writer
/// into another, and the mesh and text pipelines into a window. The first two
/// can be compared here without a GPU — one page each, the same box, the same
/// faces, and the same words in the same order. A disagreement means one
/// writer read the figure differently, which is the window and the file
/// disagreeing in advance.
///
/// Per-mark comparison is not here: `pdf::to_pdf` returns bytes, not
/// operations (`docs/SPLIT.md` §5, S4). What is here catches the two mistakes
/// that matter — a writer dropping a run and a page sized differently — on
/// every screen, without writing a file to disk.
fn writers_agree(figure: &Figure, id: &str, tick: usize, lang: Lang) {
    let at = format!("{id} tick {tick} ({lang:?})");
    let svg = helixlang::svg::to_svg(figure);
    let pdf = helixlang::pdf::to_pdf(figure).unwrap_or_else(|message| {
        panic!("{at}: the PDF writer refused the figure: {message}")
    });

    // One page whose box is the picture's. SVG clamps a degenerate box to one
    // pixel; the PDF writer refuses one, so a valid figure never meets that.
    let (width, height) = figure.size();
    let view = svg_view_box(&svg);
    close(
        view[0],
        figure.bounds.min.x,
        &at,
        "the SVG viewBox's left edge",
    );
    close(
        view[1],
        -figure.bounds.max.y,
        &at,
        "the SVG viewBox's top edge",
    );
    close(view[2], width.max(1.0), &at, "the SVG viewBox's width");
    close(view[3], height.max(1.0), &at, "the SVG viewBox's height");
    assert_eq!(svg.matches("<svg ").count(), 1, "{at}: one SVG document");
    assert_eq!(svg.matches("</svg>").count(), 1, "{at}: one SVG document");

    let read = read_pdf(&pdf, &at);
    assert_eq!(read.pages, 1, "{at}: one PDF page");
    close(read.media[2], width * PT, &at, "the PDF page's width");
    close(read.media[3], height * PT, &at, "the PDF page's height");
    close(read.media[0], 0.0, &at, "the PDF page's origin");
    close(read.media[1], 0.0, &at, "the PDF page's origin");

    // The same faces: one embedded font per `(face, cut)` that is not mono, one
    // Courier per monospaced cut, and one per math face the formula asked for.
    let mut faces: Vec<(Face, Cut)> = Vec::new();
    let mut math: Vec<String> = Vec::new();
    faces_used(&figure.items, &mut faces, &mut math);
    let mono = faces.iter().filter(|(face, _)| *face == Face::Mono).count();
    let embedded = faces.len() - mono;
    assert_eq!(
        read.embedded,
        embedded + math.len(),
        "{at}: the PDF embeds one font per face and cut it was asked for"
    );
    assert_eq!(
        read.mono, mono,
        "{at}: the PDF carries one Courier entry per monospaced cut"
    );

    // The same words, in the same order. SVG has one `<text>` per run, blank
    // ones included (a pool slot with nothing in it is still an element); PDF
    // has one `Tj` per run and one per math glyph, and skips a blank run.
    assert_eq!(
        svg_texts(&svg),
        drawn(&figure.items, false, true),
        "{at}: the SVG's words are the figure's runs"
    );
    assert_eq!(
        read.runs,
        drawn(&figure.items, true, false),
        "{at}: the PDF's words are the figure's runs"
    );
}

/// One number two writers must agree on, within the precision they print.
fn close(actual: f32, expected: f32, at: &str, what: &str) {
    assert!(
        (actual - expected).abs() <= 0.01,
        "{at}: {what} is {actual}, wanted {expected}"
    );
}

/// Every run each writer draws, in drawing order.
///
/// A zero-size run is a run the figure means to hide (`net`'s bar labels
/// multiply their size by a fit test), and both writers skip it. A blank run is
/// written by SVG as an empty `<text>` and skipped by PDF as an empty `Tj`, so
/// `blank` says which of the two rules to follow. `math` includes a formula's
/// glyphs, which only the PDF writer shows as text; the SVG writer draws a
/// formula as paths.
fn drawn(items: &[Item], math: bool, blank: bool) -> Vec<String> {
    let mut out = Vec::new();
    for item in items {
        match item {
            Item::Text { text, size, .. } => {
                if *size > 0.0 && (blank || !text.is_empty()) {
                    out.push(text.clone());
                }
            }
            Item::Math { size, parts, .. } if math && *size > 0.0 => {
                for part in parts {
                    if let helixlang::ir::MathPart::Glyph {
                        size: glyph, ch, ..
                    } = part
                        && *glyph > 0.0
                    {
                        out.push(ch.to_string());
                    }
                }
            }
            Item::Clip { items, .. } => out.extend(drawn(items, math, blank)),
            _ => {}
        }
    }
    out
}

/// Every `(face, cut)` the figure asks a font for, and every math face, in the
/// order they first appear.
fn faces_used(items: &[Item], faces: &mut Vec<(Face, Cut)>, math: &mut Vec<String>) {
    for item in items {
        match item {
            Item::Text { face, cut, .. } => {
                if !faces.contains(&(*face, *cut)) {
                    faces.push((*face, *cut));
                }
            }
            Item::Math { parts, .. } => {
                for part in parts {
                    if let helixlang::ir::MathPart::Glyph { face, .. } = part
                        && !math.contains(face)
                    {
                        math.push(face.clone());
                    }
                }
            }
            Item::Clip { items, .. } => faces_used(items, faces, math),
            _ => {}
        }
    }
}

/// The four numbers of an SVG `viewBox`.
fn svg_view_box(svg: &str) -> [f32; 4] {
    let key = svg.find("viewBox=\"").expect("an SVG has a viewBox") + "viewBox=\"".len();
    let end = key + svg[key..].find('"').expect("a viewBox is quoted");
    let numbers: Vec<f32> = svg[key..end]
        .split_whitespace()
        .map(|number| number.parse().expect("a viewBox holds numbers"))
        .collect();
    assert_eq!(numbers.len(), 4, "a viewBox has four numbers");
    [numbers[0], numbers[1], numbers[2], numbers[3]]
}

/// Every `<text>` element's content, in document order.
fn svg_texts(svg: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(open) = svg[at..].find("<text ") {
        let open = at + open;
        let Some(tag) = svg[open..].find('>').map(|index| open + index) else {
            break;
        };
        let Some(close) = svg[tag..].find("</text>").map(|index| tag + index) else {
            break;
        };
        out.push(unescape(&svg[tag + 1..close]));
        at = close + "</text>".len();
    }
    out
}

/// The four escapes the SVG writer makes, undone in one pass.
fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(offset) = text[at..].find('&') {
        let amp = at + offset;
        out.push_str(&text[at..amp]);
        let tail = &text[amp..];
        let mut matched = false;
        for (entity, decoded) in [
            ("&amp;", '&'),
            ("&lt;", '<'),
            ("&gt;", '>'),
            ("&quot;", '"'),
        ] {
            if tail.starts_with(entity) {
                out.push(decoded);
                at = amp + entity.len();
                matched = true;
                break;
            }
        }
        if !matched {
            out.push('&');
            at = amp + 1;
        }
    }
    out.push_str(&text[at..]);
    out
}

/// What a PDF page says, in the terms the SVG side can answer.
struct PdfRead {
    /// Number of pages. A figure is one page, so this is `1` or the writer is
    /// wrong.
    pages: usize,
    /// The page box, in points: `[x, y, width, height]`.
    media: [f32; 4],
    /// Fonts with an embedded file (a Type 0 font each).
    embedded: usize,
    /// Courier entries (one per monospaced cut, no file).
    mono: usize,
    /// Every shown string, in drawing order.
    runs: Vec<String>,
}

/// One font the page declares: its character map, or Courier's own encoding.
struct PdfFace {
    unicode: Option<std::collections::BTreeMap<u16, String>>,
}

impl PdfFace {
    /// The text a `Tj` operand stands for.
    fn decode(&self, bytes: &[u8], at: &str) -> String {
        match &self.unicode {
            Some(map) => {
                assert!(
                    bytes.len().is_multiple_of(2),
                    "{at}: a CID string is two bytes per character"
                );
                let mut out = String::new();
                for pair in bytes.chunks(2) {
                    let cid = u16::from_be_bytes([pair[0], pair[1]]);
                    let Some(text) = map.get(&cid) else {
                        panic!("{at}: the character map has no CID {cid}");
                    };
                    out.push_str(text);
                }
                out
            }
            // Courier carries no map: one byte, one character.
            None => bytes.iter().map(|byte| *byte as char).collect(),
        }
    }
}

/// The bytes of a `Tj` operand, in either form the writer uses.
///
/// `pdf-writer` writes an all-ASCII string as a literal `(...)` with escapes,
/// and anything with a byte above `0x7f` as a hex `<...>` string — and a CID
/// is two bytes that are usually both ASCII-range, so most runs are literal.
fn pdf_string(operand: &[u8]) -> Vec<u8> {
    match (operand.first(), operand.last()) {
        (Some(b'<'), Some(b'>')) => hex_bytes(&operand[1..operand.len() - 1]),
        (Some(b'('), Some(b')')) => literal_bytes(&operand[1..operand.len() - 1]),
        _ => panic!(
            "a `Tj` operand is a string, not `{}`",
            String::from_utf8_lossy(operand)
        ),
    }
}

/// A PDF literal string's bytes, with its escapes undone.
fn literal_bytes(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'\\' => {
                at += 1;
                let Some(byte) = bytes.get(at).copied() else {
                    break;
                };
                match byte {
                    b'n' => {
                        out.push(b'\n');
                        at += 1;
                    }
                    b'r' => {
                        out.push(b'\r');
                        at += 1;
                    }
                    b't' => {
                        out.push(b'\t');
                        at += 1;
                    }
                    b'b' => {
                        out.push(0x08);
                        at += 1;
                    }
                    b'f' => {
                        out.push(0x0c);
                        at += 1;
                    }
                    b'(' | b')' | b'\\' => {
                        out.push(byte);
                        at += 1;
                    }
                    b'0'..=b'7' => {
                        let mut value = 0u32;
                        let mut digits = 0;
                        while digits < 3
                            && let Some(digit @ b'0'..=b'7') = bytes.get(at).copied()
                        {
                            value = value * 8 + u32::from(digit - b'0');
                            at += 1;
                            digits += 1;
                        }
                        out.push(value as u8);
                    }
                    other => {
                        out.push(other);
                        at += 1;
                    }
                }
            }
            b'(' => {
                out.push(b'(');
                depth += 1;
                at += 1;
            }
            b')' => {
                if depth == 0 {
                    break;
                }
                out.push(b')');
                depth -= 1;
                at += 1;
            }
            byte => {
                out.push(byte);
                at += 1;
            }
        }
    }
    out
}

/// One indirect object's dictionary, and the stream under it when it has one.
struct RawObject<'a> {
    id: u32,
    body: &'a [u8],
    stream: Option<&'a [u8]>,
}

/// Reads the page the PDF writer makes of one figure.
///
/// The writer leaves its content stream uncompressed and its dictionaries
/// pretty-printed, so the data the check needs — the page box, the font table,
/// the text operands — can be taken from the bytes without a PDF reader. That
/// is enough for "the two writers agree", not for a general parser: no object
/// streams, no cross-reference parsing, no filters.
fn read_pdf(bytes: &[u8], at: &str) -> PdfRead {
    let objects = pdf_objects(bytes);
    let pages: Vec<&RawObject<'_>> = objects
        .iter()
        .filter(|object| {
            contains(object.body, b"/Type /Page")
                && !contains(object.body, b"/Type /Pages")
        })
        .collect();
    let Some(page) = pages.first() else {
        panic!("{at}: the PDF has no page");
    };
    let media = pdf_media_box(page.body, at);
    let contents = pdf_ref(page.body, b"/Contents ")
        .unwrap_or_else(|| panic!("{at}: the page has no content stream"));
    let content = objects
        .iter()
        .find(|object| object.id == contents)
        .and_then(|object| object.stream)
        .unwrap_or_else(|| panic!("{at}: the content stream is missing"));

    // Every font object, by the id the page points at.
    let mut by_id: Vec<(u32, PdfFace)> = Vec::new();
    for object in &objects {
        if contains(object.body, b"/Subtype /Type0") {
            let unicode = pdf_ref(object.body, b"/ToUnicode ")
                .and_then(|id| objects.iter().find(|other| other.id == id))
                .and_then(|object| object.stream)
                .map(read_cmap);
            by_id.push((object.id, PdfFace { unicode }));
        } else if contains(object.body, b"/Subtype /Type1") {
            by_id.push((object.id, PdfFace { unicode: None }));
        }
    }
    let fonts = pdf_font_resources(page.body);
    // A resource name to the entry it points at, found once.
    let font_entry = |name: &str| -> usize {
        let id = fonts
            .iter()
            .find(|(font, _)| font == name)
            .unwrap_or_else(|| panic!("{at}: the page names no font `{name}`"))
            .1;
        by_id
            .iter()
            .position(|(other, _)| *other == id)
            .unwrap_or_else(|| panic!("{at}: font object {id} is not a font"))
    };

    let mut runs = Vec::new();
    let mut current: Option<usize> = None;
    for line in content.split(|byte| *byte == b'\n') {
        if line.ends_with(b" Tf") {
            let name = line
                .strip_prefix(b"/")
                .and_then(|rest| rest.split(|byte| *byte == b' ').next())
                .map(|bytes| String::from_utf8_lossy(bytes).into_owned())
                .unwrap_or_else(|| panic!("{at}: a `Tf` without a font name"));
            current = Some(font_entry(&name));
        } else if line.ends_with(b"Tj") {
            let Some(index) = current else {
                panic!("{at}: a `Tj` before any `Tf`");
            };
            let bytes = pdf_string(&line[..line.len() - b" Tj".len()]);
            runs.push(by_id[index].1.decode(&bytes, at));
        }
    }

    PdfRead {
        pages: pages.len(),
        media,
        embedded: by_id
            .iter()
            .filter(|(_, face)| face.unicode.is_some())
            .count(),
        mono: by_id
            .iter()
            .filter(|(_, face)| face.unicode.is_none())
            .count(),
        runs,
    }
}

/// Every object in the file, dictionary and stream separated.
///
/// The walk trusts the dictionary's `/Length` to step over a stream, which is
/// the only way to look at dictionaries without mistaking a byte inside an
/// embedded font for an object header.
fn pdf_objects(bytes: &[u8]) -> Vec<RawObject<'_>> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(header) = find(bytes, b" 0 obj\n", at) {
        let mut start = header;
        while start > 0 && bytes[start - 1].is_ascii_digit() {
            start -= 1;
        }
        let id = std::str::from_utf8(&bytes[start..header])
            .ok()
            .and_then(|digits| digits.parse().ok())
            .unwrap_or_else(|| panic!("a PDF object header without a number"));
        let body = header + b" 0 obj\n".len();
        // The object's own dictionary closes at column zero; a nested one is
        // indented by its depth, so this is the outer close.
        let close = find(bytes, b"\n>>", body).expect("a PDF object has a dictionary");
        if bytes[close + 3..].starts_with(b"\nstream\n") {
            let length = pdf_length(&bytes[body..close]);
            let data = close + 3 + b"\nstream\n".len();
            out.push(RawObject {
                id,
                body: &bytes[body..close],
                stream: Some(&bytes[data..data + length]),
            });
            at = data + length;
        } else {
            out.push(RawObject {
                id,
                body: &bytes[body..close],
                stream: None,
            });
            at = close;
        }
    }
    out
}

/// The `/Length` a stream's dictionary declares.
fn pdf_length(body: &[u8]) -> usize {
    let key = find(body, b"/Length ", 0).expect("a stream declares its length")
        + b"/Length ".len();
    let mut end = key;
    while end < body.len() && body[end].is_ascii_digit() {
        end += 1;
    }
    std::str::from_utf8(&body[key..end])
        .ok()
        .and_then(|digits| digits.parse().ok())
        .expect("a stream length is a number")
}

/// The object a `/Key N 0 R` entry points at.
fn pdf_ref(body: &[u8], key: &[u8]) -> Option<u32> {
    let at = find(body, key, 0)? + key.len();
    let mut end = at;
    while end < body.len() && body[end].is_ascii_digit() {
        end += 1;
    }
    std::str::from_utf8(&body[at..end]).ok()?.parse().ok()
}

/// The page's `/MediaBox`, as `[x, y, width, height]`.
fn pdf_media_box(body: &[u8], at: &str) -> [f32; 4] {
    let key = find(body, b"/MediaBox", 0).unwrap_or_else(|| panic!("{at}: no MediaBox"));
    let open =
        key + find(&body[key..], b"[", 0).unwrap_or_else(|| panic!("{at}: no MediaBox"));
    let close = open
        + find(&body[open..], b"]", 0).unwrap_or_else(|| panic!("{at}: no MediaBox"));
    let text =
        std::str::from_utf8(&body[open + 1..close]).expect("a MediaBox holds numbers");
    let numbers: Vec<f32> = text
        .split_whitespace()
        .map(|number| number.parse().expect("a MediaBox holds numbers"))
        .collect();
    assert_eq!(numbers.len(), 4, "{at}: a MediaBox has four numbers");
    [numbers[0], numbers[1], numbers[2], numbers[3]]
}

/// Every font the page's resources name, as `(name, object id)`.
fn pdf_font_resources(body: &[u8]) -> Vec<(String, u32)> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(slash) = find(body, b"/F", at) {
        let mut end = slash + 2;
        while end < body.len() && body[end].is_ascii_digit() {
            end += 1;
        }
        if end == slash + 2 {
            at = slash + 2;
            continue;
        }
        let name = String::from_utf8_lossy(&body[slash + 1..end]).into_owned();
        let mut cursor = end;
        while cursor < body.len() && body[cursor] == b' ' {
            cursor += 1;
        }
        let mut digits = cursor;
        while digits < body.len() && body[digits].is_ascii_digit() {
            digits += 1;
        }
        if digits > cursor
            && body[digits..].starts_with(b" 0 R")
            && let Ok(id) = std::str::from_utf8(&body[cursor..digits])
                .unwrap_or("")
                .parse()
        {
            out.push((name, id));
        }
        at = end;
    }
    out
}

/// A `/ToUnicode` stream, as `CID → the characters it stands for`.
fn read_cmap(stream: &[u8]) -> std::collections::BTreeMap<u16, String> {
    let mut map = std::collections::BTreeMap::new();
    let mut at = 0;
    while let Some(begin) = find(stream, b"beginbfchar", at) {
        let end = find(stream, b"endbfchar", begin).unwrap_or(stream.len());
        let section = &stream[begin..end];
        let mut cursor = 0;
        while let Some(open) = find(section, b"<", cursor) {
            let Some(close) = find(section, b">", open) else {
                break;
            };
            let Some(next) = find(section, b"<", close) else {
                break;
            };
            let Some(last) = find(section, b">", next) else {
                break;
            };
            let cid = hex_number(&section[open + 1..close]);
            let mut units = Vec::new();
            for chunk in section[next + 1..last].chunks(4) {
                units.push(hex_number(chunk));
            }
            let text: String = char::decode_utf16(units)
                .map(|unit| unit.unwrap_or('\u{fffd}'))
                .collect();
            map.insert(cid, text);
            cursor = last + 1;
        }
        at = end;
    }
    map
}

/// A four-digit hex number, as the character maps spell CIDs.
fn hex_number(bytes: &[u8]) -> u16 {
    u16::from_str_radix(std::str::from_utf8(bytes).unwrap_or("0"), 16).unwrap_or(0)
}

/// A hex string's bytes.
fn hex_bytes(hex: &[u8]) -> Vec<u8> {
    assert!(
        hex.len().is_multiple_of(2),
        "a hex string holds whole bytes: `{}`",
        String::from_utf8_lossy(hex)
    );
    hex.chunks(2)
        .map(|pair| {
            u8::from_str_radix(std::str::from_utf8(pair).unwrap_or("0"), 16)
                .unwrap_or_else(|_| {
                    panic!("`{}` is not a hex pair", String::from_utf8_lossy(pair))
                })
        })
        .collect()
}

/// Whether `haystack` holds `needle`.
fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    find(haystack, needle, 0).is_some()
}

/// Position of `needle` in `haystack` at or after `from`.
fn find(haystack: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    if from > haystack.len() || needle.is_empty() {
        return None;
    }
    haystack[from..]
        .windows(needle.len())
        .position(|window| window == needle)
        .map(|index| index + from)
}
