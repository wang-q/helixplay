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
use crate::scene::Driver;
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
    let frame = Frame::of_size(P::new(1600.0, 900.0), M::template());
    // The three phrases under the title are the file's too. A key the file
    // forgot is a panic on the first frame rather than a compile error, so the
    // screen that moved its words out has them looked up here.
    for phrase in [
        M::SCENE.meta().name,
        M::SCENE.meta().subtitle,
        M::SCENE.meta().tagline,
    ] {
        for lang in [Lang::Zh, Lang::En] {
            assert!(
                phrase.resolved(lang).is_some(),
                "{:?}: a heading key is missing in `{dir}` for {lang:?}",
                M::SCENE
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
    face.width(helixplay_bevy::ui_font::face(), cut, text, size)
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
