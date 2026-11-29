//! The amino acid structure figures: the 2D skeletal formula and the 3D model.
//!
//! These are the drawings that sat on the right of the Flash courseware's card,
//! lifted out of `Genetic_Code[0].swf` and rendered through Ruffle (see
//! `docs/AMINO-ACIDS.md` §7). They are embedded the same way the UI font is, so
//! the web build needs no asset server and the PNGs cannot go missing beside the
//! binary.
//!
//! Both drawings come in two flavours that need different treatment in the HUD:
//! the skeletal formula is black ink on transparent and only reads on a light
//! plate, the model is light spheres on black and sits straight on the glass.

use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;
use helixplay_core::codon::AminoAcid;

use crate::Startup;

/// Which of the two drawings is on screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    /// Skeletal formula, black on transparent. Needs the paper plate.
    #[default]
    Skeletal,
    /// Space-filling model, light on black. Reads on the glass as it is.
    Model,
}

/// The choice belongs to the scene that shows the drawing, so it lives on the
/// codon state rather than in a resource of its own: `--figure` and the bar's
/// button write the same field.
impl Style {
    /// The other drawing, for the bar's button.
    pub fn other(self) -> Style {
        match self {
            Style::Skeletal => Style::Model,
            Style::Model => Style::Skeletal,
        }
    }
}

/// A decoded drawing and the pixel size it was drawn at, so the HUD can keep
/// the aspect ratio without waiting a frame for Bevy to measure the texture.
#[derive(Clone)]
pub struct Picture {
    /// Texture handle.
    pub image: Handle<Image>,
    /// Intrinsic size in pixels.
    pub size: Vec2,
}

/// Both drawings for every residue, indexed by [`AminoAcid::index`].
///
/// The stop signal has no residue, so its slot stays empty.
#[derive(Resource, Default)]
pub struct Figures {
    skeletal: Vec<Option<Picture>>,
    model: Vec<Option<Picture>>,
}

impl Figures {
    /// The drawing for this residue, or `None` for the stop signal.
    pub fn picture(&self, acid: AminoAcid, style: Style) -> Option<&Picture> {
        let shelf = match style {
            Style::Skeletal => &self.skeletal,
            Style::Model => &self.model,
        };
        shelf.get(acid.index()).and_then(Option::as_ref)
    }
}

/// Installs the figure loader.
pub struct FigurePlugin;

impl Plugin for FigurePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load.in_set(Startup::Assets));
    }
}

macro_rules! picture_set {
    ($($acid:ident),* $(,)?) => {
        /// Every residue's two drawings, as they are stored on disk.
        const SOURCES: [(AminoAcid, &[u8], &[u8]); 20] = [
            $((
                AminoAcid::$acid,
                include_bytes!(concat!(
                    "../../../assets/amino-acids/2d/",
                    stringify!($acid),
                    ".png"
                )),
                include_bytes!(concat!(
                    "../../../assets/amino-acids/3d/",
                    stringify!($acid),
                    ".png"
                )),
            )),*
        ];
    };
}

picture_set! {
    Ala, Arg, Asn, Asp, Cys, Gln, Glu, Gly, His, Ile,
    Leu, Lys, Met, Phe, Pro, Ser, Thr, Trp, Tyr, Val,
}

/// Decodes one PNG. `None` means the decoder is off, which is what a missing
/// `png` feature looks like: the figures would silently stay blank.
fn decode(bytes: &[u8]) -> Option<Image> {
    let decoded = Image::from_buffer(
        bytes,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::Default,
        RenderAssetUsages::default(),
    );
    match decoded {
        Ok(image) => Some(image),
        Err(error) => {
            warn!("structure figure failed to decode: {error}");
            None
        }
    }
}

/// Decodes both drawings of every residue into the image assets.
fn load(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut figures = Figures {
        skeletal: vec![None; AminoAcid::ALL.len()],
        model: vec![None; AminoAcid::ALL.len()],
    };
    for (acid, skeletal, model) in SOURCES {
        let slot = acid.index();
        for (bytes, shelf) in [
            (skeletal, &mut figures.skeletal),
            (model, &mut figures.model),
        ] {
            let Some(image) = decode(bytes) else {
                continue;
            };
            let size = Vec2::new(image.width() as f32, image.height() as f32);
            shelf[slot] = Some(Picture {
                image: images.add(image),
                size,
            });
        }
    }
    commands.insert_resource(figures);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every file is in the binary and the decoder actually runs: without the
    /// `png` feature `Image::from_buffer` errors out and this fails, instead of
    /// the HUD quietly showing nothing.
    #[test]
    fn every_residue_decodes_both_drawings() {
        assert_eq!(SOURCES.len(), 20);
        for (acid, skeletal, model) in SOURCES {
            for (style, bytes) in [("2d", skeletal), ("3d", model)] {
                let image = decode(bytes)
                    .unwrap_or_else(|| panic!("{acid:?} {style} did not decode"));
                assert!(image.width() > 100, "{acid:?} {style} is too small");
                assert!(image.height() > 100, "{acid:?} {style} is too small");
            }
        }
    }

    /// The models were all cropped to the one frame the courseware drew them
    /// in; a resize there would mean the extraction slipped.
    #[test]
    fn models_share_the_one_frame() {
        let sizes: Vec<_> = SOURCES
            .iter()
            .map(|(_, _, bytes)| {
                let image = decode(bytes).expect("model decodes");
                image.size()
            })
            .collect();
        assert!(sizes.iter().all(|size| *size == sizes[0]), "{sizes:?}");
    }

    #[test]
    fn the_swap_returns_to_where_it_started() {
        assert_eq!(Style::default(), Style::Skeletal);
        assert_eq!(Style::Skeletal.other().other(), Style::Skeletal);
        assert_eq!(Style::Skeletal.other(), Style::Model);
    }

    /// The stop signal has no residue, so it has no drawings; everything else
    /// has both, and they are indexed by `AminoAcid::index`.
    #[test]
    fn the_stop_signal_has_no_picture() {
        let blank = Figures {
            skeletal: vec![None; AminoAcid::ALL.len()],
            model: vec![None; AminoAcid::ALL.len()],
        };
        assert!(blank.picture(AminoAcid::Stop, Style::Skeletal).is_none());
        let listed: Vec<_> = SOURCES.iter().map(|(acid, ..)| *acid).collect();
        for acid in AminoAcid::ALL {
            let expected = acid != AminoAcid::Stop;
            assert_eq!(listed.contains(&acid), expected, "{acid:?}");
        }
    }
}
