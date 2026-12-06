//! Side-chain chemistry behind one amino acid.
//!
//! These are the numbers a printed amino acid card lists: molecular formula and
//! weight, isoelectric point, polarity, volume, composition, plus the two flags
//! the card adds (side-chain class and essentiality). The values come from the
//! Flash card deck described in `docs/AMINO-ACIDS.md` (`FLASH-CODE`), which
//! quotes Zimmerman et al. 1968 for `pI` and Grantham 1974 for polarity, volume
//! and composition.
//!
//! Composition is Grantham's ratio: hetero (non-carbon) atoms in the end groups
//! or rings of the side chain against the carbons of the side chain, so the
//! pure hydrocarbon side chains (Ala, Ile, Leu, Met, Phe, Val) are exactly 0.

use crate::codon::AminoAcid;

/// How the side chain is built, as the card groups it.
///
/// This is a finer cut than [`crate::codon::Group`], which is what the wheel
/// colours by: the wheel lumps Ala/Val/Leu/Ile/Pro/Phe/Met/Trp into one
/// "nonpolar" colour, while the card separates aliphatic, aromatic and imino.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SideChain {
    /// Straight or branched hydrocarbon chain.
    Aliphatic,
    /// Benzene ring, or a ring with a hydroxyl on it.
    Aromatic,
    /// Secondary amine folded back into a ring.
    Imino,
    /// Carboxyl in the side chain.
    Acidic,
    /// Amino or guanidino group in the side chain.
    Basic,
    /// Neither charged nor a bare hydrocarbon.
    Neutral,
}

impl SideChain {
    /// Every class, in the order the legend would list them.
    pub const ALL: [SideChain; 6] = [
        SideChain::Aliphatic,
        SideChain::Aromatic,
        SideChain::Imino,
        SideChain::Acidic,
        SideChain::Basic,
        SideChain::Neutral,
    ];

    /// Position in [`SideChain::ALL`].
    pub fn index(self) -> usize {
        match self {
            SideChain::Aliphatic => 0,
            SideChain::Aromatic => 1,
            SideChain::Imino => 2,
            SideChain::Acidic => 3,
            SideChain::Basic => 4,
            SideChain::Neutral => 5,
        }
    }

    /// The name a copy file gives this class: `side.<key>`.
    pub fn key(self) -> &'static str {
        match self {
            SideChain::Aliphatic => "aliphatic",
            SideChain::Aromatic => "aromatic",
            SideChain::Imino => "imino",
            SideChain::Acidic => "acidic",
            SideChain::Basic => "basic",
            SideChain::Neutral => "neutral",
        }
    }
}

/// One amino acid's card: formula, measurements and the two flags.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Details {
    /// Molecular formula of the free amino acid, e.g. `C3H7NO2`.
    pub formula: &'static str,
    /// Molecular weight in daltons.
    pub weight: f32,
    /// Isoelectric point (Zimmerman et al. 1968).
    pub isoelectric: f32,
    /// Grantham polarity (1974).
    pub polarity: f32,
    /// Grantham volume (1974).
    pub volume: f32,
    /// Grantham composition ratio (1974); 0 for pure hydrocarbon chains.
    pub composition: f32,
    /// Side-chain class.
    pub side_chain: SideChain,
    /// Whether the human body cannot make it and it must come from food.
    pub essential: bool,
}

impl AminoAcid {
    /// The card for this amino acid; `None` for the stop signal, which is not
    /// an amino acid and has no side chain to describe.
    pub fn details(self) -> Option<Details> {
        let (
            formula,
            weight,
            isoelectric,
            polarity,
            volume,
            composition,
            side,
            essential,
        ) = match self {
            AminoAcid::Ala => (
                "C3H7NO2",
                89.09,
                6.0,
                8.1,
                31.0,
                0.0,
                SideChain::Aliphatic,
                false,
            ),
            AminoAcid::Arg => (
                "C6H14N4O2",
                174.20,
                10.76,
                10.5,
                124.0,
                0.65,
                SideChain::Basic,
                false,
            ),
            AminoAcid::Asn => (
                "C4H8N2O3",
                132.12,
                5.41,
                11.6,
                56.0,
                1.33,
                SideChain::Neutral,
                false,
            ),
            AminoAcid::Asp => (
                "C4H7NO4",
                133.10,
                2.77,
                13.0,
                54.0,
                1.38,
                SideChain::Acidic,
                false,
            ),
            AminoAcid::Cys => (
                "C3H7NO2S",
                121.16,
                5.05,
                5.5,
                55.0,
                2.75,
                SideChain::Neutral,
                false,
            ),
            AminoAcid::Gln => (
                "C5H10N2O3",
                146.15,
                5.65,
                10.5,
                85.0,
                0.89,
                SideChain::Neutral,
                false,
            ),
            AminoAcid::Glu => (
                "C5H9NO4",
                147.13,
                3.22,
                12.3,
                83.0,
                0.92,
                SideChain::Acidic,
                false,
            ),
            AminoAcid::Gly => (
                "C2H5NO2",
                75.07,
                5.97,
                9.0,
                3.0,
                0.74,
                SideChain::Neutral,
                false,
            ),
            AminoAcid::His => (
                "C6H9N3O2",
                155.16,
                7.59,
                10.4,
                96.0,
                0.58,
                SideChain::Basic,
                false,
            ),
            AminoAcid::Ile => (
                "C6H13NO2",
                131.17,
                6.02,
                5.2,
                111.0,
                0.0,
                SideChain::Aliphatic,
                true,
            ),
            AminoAcid::Leu => (
                "C6H13NO2",
                131.17,
                5.98,
                4.9,
                111.0,
                0.0,
                SideChain::Aliphatic,
                true,
            ),
            AminoAcid::Lys => (
                "C6H14N2O2",
                146.19,
                9.74,
                11.3,
                119.0,
                0.33,
                SideChain::Basic,
                true,
            ),
            AminoAcid::Met => (
                "C5H11NO2S",
                149.21,
                5.74,
                5.7,
                105.0,
                0.0,
                SideChain::Neutral,
                true,
            ),
            AminoAcid::Phe => (
                "C9H11NO2",
                165.19,
                5.48,
                5.2,
                132.0,
                0.0,
                SideChain::Aromatic,
                true,
            ),
            AminoAcid::Pro => (
                "C5H9NO2",
                115.13,
                6.30,
                8.0,
                32.5,
                0.39,
                SideChain::Imino,
                false,
            ),
            AminoAcid::Ser => (
                "C3H7NO3",
                105.09,
                5.68,
                9.2,
                32.0,
                1.42,
                SideChain::Neutral,
                false,
            ),
            AminoAcid::Thr => (
                "C4H9NO3",
                119.12,
                5.66,
                8.6,
                61.0,
                0.71,
                SideChain::Neutral,
                true,
            ),
            AminoAcid::Trp => (
                "C11H12N2O2",
                204.23,
                5.89,
                5.4,
                170.0,
                0.13,
                SideChain::Aromatic,
                true,
            ),
            AminoAcid::Tyr => (
                "C9H11NO3",
                181.19,
                5.66,
                6.2,
                136.0,
                0.20,
                SideChain::Aromatic,
                false,
            ),
            AminoAcid::Val => (
                "C5H11NO2",
                117.15,
                5.96,
                5.9,
                84.0,
                0.0,
                SideChain::Aliphatic,
                true,
            ),
            AminoAcid::Stop => return None,
        };
        Some(Details {
            formula,
            weight,
            isoelectric,
            polarity,
            volume,
            composition,
            side_chain: side,
            essential,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_amino_acid_has_a_card_and_stop_does_not() {
        for acid in AminoAcid::ALL {
            assert_eq!(acid.details().is_some(), !acid.is_stop(), "{acid}");
        }
    }

    #[test]
    fn alanine_matches_the_reference_card() {
        let card = AminoAcid::Ala.details().expect("Ala has a card");
        assert_eq!(card.formula, "C3H7NO2");
        assert_eq!(card.weight, 89.09);
        assert_eq!(card.isoelectric, 6.0);
        assert_eq!(card.polarity, 8.1);
        assert_eq!(card.volume, 31.0);
        assert_eq!(card.composition, 0.0);
        assert_eq!(card.side_chain, SideChain::Aliphatic);
        assert!(!card.essential);
    }

    #[test]
    fn every_side_chain_class_is_used() {
        let mut seen = [false; 6];
        for acid in AminoAcid::ALL {
            if let Some(card) = acid.details() {
                seen[card.side_chain.index()] = true;
            }
        }
        assert!(seen.iter().all(|used| *used), "{seen:?}");
    }

    #[test]
    fn essential_set_matches_the_reference_card() {
        let essential: Vec<&str> = AminoAcid::ALL
            .iter()
            .filter(|acid| acid.details().is_some_and(|card| card.essential))
            .map(|acid| acid.triplet())
            .collect();
        assert_eq!(
            essential,
            ["Ile", "Leu", "Lys", "Met", "Phe", "Thr", "Trp", "Val"]
        );
    }

    #[test]
    fn numbers_stay_inside_plausible_ranges() {
        for acid in AminoAcid::ALL {
            let Some(card) = acid.details() else { continue };
            assert!(
                (75.0..210.0).contains(&card.weight),
                "{acid} {}",
                card.weight
            );
            assert!((2.0..12.0).contains(&card.isoelectric), "{acid}");
            assert!((4.0..14.0).contains(&card.polarity), "{acid}");
            assert!((0.0..180.0).contains(&card.volume), "{acid}");
            assert!((0.0..3.0).contains(&card.composition), "{acid}");
            assert!(card.formula.starts_with('C'), "{acid} {}", card.formula);
        }
    }
}
