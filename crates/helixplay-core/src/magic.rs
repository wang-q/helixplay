//! Why the code has three bases and twenty amino acids.
//!
//! Between 1953 and 1961 several people tried to derive the genetic code from
//! first principles, and every attempt arrived at the same twenty. This module
//! holds the counts those attempts rest on: the 64 triplets, the four that read
//! the same in every frame, the twenty classes of cyclic shifts, and one
//! comma-free set showing the bound can in fact be reached.

use crate::codon::Codon;

/// Letters in the nucleotide alphabet.
pub const ALPHABET: usize = 4;

/// Codons three bases long.
pub const TRIPLETS: usize = 64;

/// The four codons that spell themselves again after every base.
///
/// `UUUUUU` can be cut into codons at any of six places and reads the same, so
/// a code that has to be readable without separators cannot contain one.
pub const SELF_LOOPING: [&str; 4] = ["AAA", "CCC", "GGG", "UUU"];

/// One comma-free code of twenty codons, as RNA.
///
/// Twenty is Golomb's bound `(4^3 - 4) / 3`; this set meets it: no two members,
/// read back to back, spell a third across the seam. Which of the 408 maximal
/// codes is arbitrary — the slides use the count, not a set — so this one is
/// chosen to avoid the three stop codons, keeping the twenty on screen a plain
/// one-to-one reading rather than a row that already means "end".
pub const COMMA_FREE: [&str; 20] = [
    "AAC", "AAG", "AAU", "CAC", "CAG", "CAU", "CUA", "CUC", "CUG", "GAC", "GAG", "GAU",
    "GCC", "GCG", "GUA", "GUC", "GUG", "UUA", "UUC", "UUG",
];

/// How many words of `len` letters the four-letter alphabet spells.
pub fn words(len: usize) -> usize {
    ALPHABET.pow(len as u32)
}

/// Golomb's bound on a comma-free triplet code, `(4^3 - 4) / 3`.
pub fn upper_bound() -> usize {
    (words(3) - ALPHABET) / 3
}

/// Codons that name an amino acid; the rest of the 64 stop translation.
pub fn sense_codons() -> usize {
    (0..TRIPLETS)
        .filter(|index| !Codon::from_index(*index).amino().is_stop())
        .count()
}

/// The four codons that cannot be part of a comma-free code.
pub fn self_looping() -> [Codon; 4] {
    SELF_LOOPING.map(|text| Codon::parse(text).expect("listed codons parse"))
}

/// The twenty codons of [`COMMA_FREE`], ready to compare against a class.
pub fn comma_free() -> Vec<Codon> {
    COMMA_FREE
        .iter()
        .map(|text| Codon::parse(text).expect("listed codons parse"))
        .collect()
}

/// True when reading `left` straight into `right` spells a member across the
/// seam: the two triplets that straddle the boundary belong to the code.
pub fn collides(left: Codon, right: Codon, set: &[Codon]) -> bool {
    let first = Codon::new(left.second, left.third, right.first);
    let second = Codon::new(left.third, right.first, right.second);
    set.contains(&first) || set.contains(&second)
}

/// True when no pair of members spells a third across the seam.
pub fn is_comma_free(codons: &[Codon]) -> bool {
    codons
        .iter()
        .all(|left| codons.iter().all(|right| !collides(*left, *right, codons)))
}

/// The twenty classes of codons related by a cyclic shift.
///
/// `AGU`, `GUA` and `UAG` are one class: a frame shift turns any of them into
/// the others, so at most one may be used. The four self-looping codons form
/// classes of one and are left out — they are excluded on their own.
///
/// Classes are ordered by their lowest codon index, and each class lists its
/// three rotations in shift order, so slot `k` is the same reading frame.
pub fn cyclic_classes() -> Vec<[Codon; 3]> {
    let mut classes = Vec::with_capacity(upper_bound());
    let mut taken = [false; TRIPLETS];
    for index in 0..TRIPLETS {
        if taken[index] {
            continue;
        }
        let codon = Codon::from_index(index);
        let shifts = [
            codon,
            Codon::new(codon.second, codon.third, codon.first),
            Codon::new(codon.third, codon.first, codon.second),
        ];
        if shifts[1] == codon {
            // Period one: rotating it changes nothing, so it is not a class of
            // three and never joins the rotation argument.
            continue;
        }
        for shift in shifts {
            taken[shift.index()] = true;
        }
        classes.push(shifts);
    }
    classes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codon::AminoAcid;

    #[test]
    fn the_sixty_repeatable_codons_split_into_twenty_classes() {
        let classes = cyclic_classes();
        assert_eq!(classes.len(), 20);
        let covered: usize = classes.iter().map(|class| class.len()).sum();
        assert_eq!(covered + SELF_LOOPING.len(), TRIPLETS);
    }

    #[test]
    fn each_class_is_three_rotations_of_one_codon() {
        for class in cyclic_classes() {
            let [first, second, third] = class;
            assert_eq!(second, Codon::new(first.second, first.third, first.first));
            assert_eq!(third, Codon::new(first.third, first.first, first.second));
            assert_ne!(first, second, "a class of one is not a class");
            assert_ne!(second, third);
            assert_ne!(first, third);
        }
    }

    #[test]
    fn every_codon_lands_in_exactly_one_class_or_is_self_looping() {
        let mut seen = [0_usize; TRIPLETS];
        for class in cyclic_classes() {
            for codon in class {
                seen[codon.index()] += 1;
            }
        }
        for codon in self_looping() {
            seen[codon.index()] += 1;
        }
        assert!(seen.iter().all(|count| *count == 1));
    }

    #[test]
    fn the_classes_are_ordered_by_their_lowest_codon() {
        let classes = cyclic_classes();
        for pair in classes.windows(2) {
            let left = pair[0].iter().map(|codon| codon.index()).min().unwrap();
            let right = pair[1].iter().map(|codon| codon.index()).min().unwrap();
            assert!(left < right);
        }
    }

    #[test]
    fn the_bound_is_the_class_count() {
        // (64 - 4) / 3: the count and the argument have to agree, since the
        // whole screen turns on that number being 20 twice over.
        assert_eq!(upper_bound(), 20);
        assert_eq!(upper_bound(), cyclic_classes().len());
        assert_eq!(words(1), 4);
        assert_eq!(words(2), 16);
        assert_eq!(words(3), 64);
    }

    #[test]
    fn the_listed_set_is_comma_free() {
        let set = comma_free();
        assert_eq!(set.len(), 20);
        assert!(is_comma_free(&set));
    }

    #[test]
    fn the_listed_set_takes_one_codon_per_class() {
        let set = comma_free();
        for class in cyclic_classes() {
            let members = class.iter().filter(|codon| set.contains(codon)).count();
            assert_eq!(members, 1, "class {class:?} contributes {members}");
        }
    }

    #[test]
    fn the_listed_set_avoids_the_self_looping_codons() {
        let set = comma_free();
        for codon in self_looping() {
            assert!(!set.contains(&codon));
        }
    }

    #[test]
    fn the_listed_set_holds_no_stop_codon() {
        // Chosen this way: a comma-free code has no notion of "end", so a
        // selected row that is also a stop codon would read as the opposite.
        for codon in comma_free() {
            assert!(!codon.amino().is_stop(), "{codon:?} is a stop codon");
        }
    }

    #[test]
    fn the_slides_own_example_is_caught() {
        // Lecture 19, p.26: with CGU and AAG in the code, a frame shift reads
        // GUA or UAA, so neither may be added.
        let parse = |text: &str| Codon::parse(text).unwrap();
        let mut set = vec![parse("CGU"), parse("AAG")];
        assert!(is_comma_free(&set));
        for intruder in ["GUA", "UAA", "AGC", "GCG"] {
            let mut wider = set.clone();
            wider.push(parse(intruder));
            assert!(!is_comma_free(&wider), "{intruder} should collide");
        }
        set.push(parse("GUA"));
        assert!(collides(parse("CGU"), parse("AAG"), &set));
    }

    #[test]
    fn a_single_codon_is_never_comma_free() {
        // A codon repeated spells itself across the seam.
        for codon in self_looping() {
            assert!(!is_comma_free(&[codon]));
        }
    }

    #[test]
    fn the_code_speaks_for_twenty_amino_acids_and_a_stop() {
        // The screen's closing claim: the real table fills nearly everything,
        // unlike a comma-free code that has to drop two thirds.
        let amino: std::collections::HashSet<AminoAcid> = (0..TRIPLETS)
            .map(|index| Codon::from_index(index).amino())
            .collect();
        assert_eq!(amino.len(), 21, "twenty residues plus stop");
        let sense = (0..TRIPLETS)
            .filter(|index| !Codon::from_index(*index).amino().is_stop())
            .count();
        assert_eq!(sense, 61);
    }
}
