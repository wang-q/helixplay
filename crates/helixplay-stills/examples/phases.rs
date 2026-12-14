//! Prints where each screen's phases begin, as one JSON object.
//!
//! The viewer marks these boundaries on its scrub bar, so a reader can see
//! that "the table is filled here, the traceback starts there" before sliding
//! to it. Phases already exist in the content layer (`Screen::phase`); this is
//! only the export, kept out of the app so the portal needs no Bevy.
//!
//! Usage: `cargo run -p helixplay-stills --example phases`

use std::fmt::Write as _;

use helixplay_scenes::{Catalog, META, Opening};

fn main() {
    let mut out = String::from("{\n");
    let mut first_screen = true;
    for meta in META {
        let mut catalog = Catalog::new(&Opening {
            scene: Some(meta.id.to_owned()),
            ..Default::default()
        });
        catalog.prepare(helixlang::P::new(1600.0, 900.0));
        let len = catalog.timeline_len();

        // One entry per run of consecutive ticks sharing a phase.
        let mut starts: Vec<(usize, String)> = Vec::new();
        for tick in 0..len {
            let name = format!("{:?}", catalog.phase(tick));
            match starts.last_mut() {
                Some((_, current)) if *current == name => {}
                _ => starts.push((tick, name)),
            }
        }
        if !first_screen {
            out.push_str(",\n");
        }
        first_screen = false;
        let _ = write!(out, "  \"{}\": [", meta.slug());
        for (i, (tick, name)) in starts.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            let _ = write!(out, "[{tick}, \"{name}\"]");
        }
        out.push(']');
    }
    out.push_str("\n}\n");
    print!("{out}");
}
