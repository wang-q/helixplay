//! Residue sequences, alphabets and FASTA parsing.

use std::fmt;

/// Alphabet a sequence is validated against.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alphabet {
    /// DNA: `A C G T` plus the `N` wildcard.
    Dna,
    /// Protein: `A`-`Z` plus the `*` stop symbol.
    Protein,
}

impl Alphabet {
    /// Short label used by the viewer's badges.
    pub fn tag(self) -> &'static str {
        match self {
            Alphabet::Dna => "DNA",
            Alphabet::Protein => "AA",
        }
    }

    /// True when `residue` is a member of this alphabet.
    pub fn accepts(self, residue: u8) -> bool {
        match self {
            Alphabet::Dna => matches!(residue, b'A' | b'C' | b'G' | b'T' | b'N'),
            Alphabet::Protein => residue.is_ascii_uppercase() || residue == b'*',
        }
    }
}

/// Why a sequence could not be built.
#[derive(Debug, PartialEq, Eq)]
pub enum SeqError {
    /// A FASTA record had no `>` header line.
    MissingHeader,
    /// A record had a header but no residues.
    EmptySequence { name: String },
    /// Input contained a byte outside printable ASCII.
    NotAscii { index: usize },
    /// A residue is not part of the inferred alphabet.
    BadResidue { index: usize, found: char },
}

impl fmt::Display for SeqError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SeqError::MissingHeader => write!(f, "FASTA record without a '>' header"),
            SeqError::EmptySequence { name } => {
                write!(f, "sequence '{name}' has no residues")
            }
            SeqError::NotAscii { index } => {
                write!(f, "non-ASCII byte at offset {index}")
            }
            SeqError::BadResidue { index, found } => {
                write!(f, "residue '{found}' at offset {index} is not DNA")
            }
        }
    }
}

impl std::error::Error for SeqError {}

/// A named residue string, upper-cased and validated on construction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sequence {
    name: String,
    residues: Vec<u8>,
    alphabet: Alphabet,
}

impl Sequence {
    /// Builds a sequence, ignoring layout whitespace and lower/upper case.
    pub fn new(name: impl Into<String>, text: &str) -> Result<Self, SeqError> {
        let mut residues = Vec::with_capacity(text.len());
        for (index, byte) in text.bytes().enumerate() {
            if !byte.is_ascii() {
                return Err(SeqError::NotAscii { index });
            }
            if byte.is_ascii_whitespace() {
                continue;
            }
            residues.push(byte.to_ascii_uppercase());
        }
        let name = name.into();
        if residues.is_empty() {
            return Err(SeqError::EmptySequence { name });
        }
        // A sequence is DNA only when every residue is one; anything else is
        // read as protein rather than rejected, which keeps FASTA import simple.
        let alphabet = if residues.iter().all(|r| Alphabet::Dna.accepts(*r)) {
            Alphabet::Dna
        } else {
            Alphabet::Protein
        };
        for (index, residue) in residues.iter().enumerate() {
            if !alphabet.accepts(*residue) {
                return Err(SeqError::BadResidue {
                    index,
                    found: *residue as char,
                });
            }
        }
        Ok(Self {
            name,
            residues,
            alphabet,
        })
    }

    /// Record name, empty when the input carried no header.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Upper-case residues, one byte each.
    pub fn residues(&self) -> &[u8] {
        &self.residues
    }

    /// Number of residues.
    pub fn len(&self) -> usize {
        self.residues.len()
    }

    /// True when the sequence carries no residues; never true for a built value.
    pub fn is_empty(&self) -> bool {
        self.residues.is_empty()
    }

    /// Alphabet inferred at construction.
    pub fn alphabet(&self) -> Alphabet {
        self.alphabet
    }

    /// Residue at `index`, or `b'-'` past the end.
    pub fn residue(&self, index: usize) -> u8 {
        self.residues.get(index).copied().unwrap_or(b'-')
    }

    /// Residues joined back into a plain string.
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.residues).into_owned()
    }
}

/// Parses FASTA text into sequences; blank lines and `;` comments are ignored.
pub fn parse_fasta(text: &str) -> Result<Vec<Sequence>, SeqError> {
    let mut out: Vec<Sequence> = Vec::new();
    let mut name: Option<String> = None;
    let mut body = String::new();

    let flush = |name: &Option<String>,
                 body: &str,
                 out: &mut Vec<Sequence>|
     -> Result<(), SeqError> {
        if let Some(name) = name {
            out.push(Sequence::new(name.clone(), body)?);
        }
        Ok(())
    };

    for line in text.lines() {
        let line = line.trim_end();
        if let Some(header) = line.strip_prefix('>') {
            flush(&name, &body, &mut out)?;
            name = Some(header.trim().to_owned());
            body.clear();
        } else if line.starts_with(';') || line.is_empty() {
            continue;
        } else {
            body.push_str(line);
        }
    }
    if name.is_none() && body.trim().is_empty() {
        return Ok(out);
    }
    flush(&name, &body, &mut out)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lower_case_and_layout_whitespace_are_normalized() {
        let seq = Sequence::new("x", "ac gt\nAC\n").unwrap();
        assert_eq!(seq.text(), "ACGTAC");
        assert_eq!(seq.len(), 6);
        assert_eq!(seq.alphabet(), Alphabet::Dna);
    }

    #[test]
    fn non_dna_residues_are_read_as_protein() {
        let seq = Sequence::new("p", "MKWVTF").unwrap();
        assert_eq!(seq.alphabet(), Alphabet::Protein);
        assert_eq!(seq.alphabet().tag(), "AA");
    }

    #[test]
    fn empty_sequence_is_rejected() {
        assert_eq!(
            Sequence::new("empty", "  \n"),
            Err(SeqError::EmptySequence {
                name: "empty".to_owned()
            })
        );
    }

    #[test]
    fn fasta_records_are_split_on_headers() {
        let fasta = ">first record\nACGT\n>second\nGGTT\n\n";
        let seqs = parse_fasta(fasta).unwrap();
        assert_eq!(seqs.len(), 2);
        assert_eq!(seqs[0].name(), "first record");
        assert_eq!(seqs[0].text(), "ACGT");
        assert_eq!(seqs[1].text(), "GGTT");
    }

    #[test]
    fn fasta_rejects_a_record_without_residues() {
        assert!(parse_fasta(">only a header\n").is_err());
    }
}
