//! Writes every still of the open screen into `--stills DIR`, then exits.
//!
//! A review tool, not part of the viewer: the whole point of a reel is that the
//! timeline is a list of pictures, and this prints that list so it can be read
//! in a browser, diffed, or put in a handout. The reel itself lives in
//! `helixplay-bevy`; this is the host's half — a file on disk.

use bevy::app::AppExit;
use bevy::prelude::*;
use helixlang::svg;
use helixplay_bevy::reel::Cel;

use crate::cli::Options;
use crate::scene::Demo;

/// How many frames `dump` waits for the reel before calling a screen still-less.
/// The cel is spawned while the scene builds, so two frames is already generous;
/// a few more cost nothing and keep a slow first build from being called empty.
const GRACE_FRAMES: u8 = 4;

/// Writes every still of the open screen into `--stills DIR`, then exits.
pub fn dump(
    options: Option<Res<Options>>,
    demo: Res<Demo>,
    cels: Query<&Cel>,
    mut written: Local<bool>,
    mut waited: Local<u8>,
    mut exit: MessageWriter<AppExit>,
) {
    if *written {
        return;
    }
    let Some(dir) = options.as_ref().and_then(|options| options.stills.clone()) else {
        return;
    };
    let Ok(cel) = cels.single() else {
        // A screen that draws its own board has no reel, so there is nothing to
        // dump — and a hidden window waiting for a cel that will never come is
        // an invisible hang. Give the build a few frames to spawn one, then say
        // so and leave.
        *waited += 1;
        if *waited >= GRACE_FRAMES {
            warn!(
                "--stills: {} mounts no reel, so it has no stills to write",
                demo.scene().meta().slug()
            );
            *written = true;
            exit.write(AppExit::error());
        }
        return;
    };
    *written = true;

    if let Err(error) = std::fs::create_dir_all(&dir) {
        warn!("--stills: cannot make {}: {error}", dir.display());
        exit.write(AppExit::error());
        return;
    }
    let slug = demo.scene().meta().slug();
    for (index, still) in cel.stills().iter().enumerate() {
        let path = dir.join(format!("{slug}-{index:02}.svg"));
        if let Err(error) = std::fs::write(&path, svg::to_svg(&still.figure())) {
            warn!("--stills: cannot write {}: {error}", path.display());
        }
    }
    info!(
        "--stills: {} stills in {}",
        cel.stills().len(),
        dir.display()
    );
    exit.write(AppExit::Success);
}
