//! Rendering-independent algorithm core for the helixplay demos.
//!
//! Every algorithm here returns a *trace*: the ordered states the viewer
//! replays. Nothing in this crate knows about windows, fonts or frames, so the
//! demos stay testable on a machine without a GPU.

pub mod align;
pub mod amino;
pub mod automaton;
pub mod blosum;
pub mod bwt;
pub mod chain;
pub mod change;
pub mod cluster;
pub mod coalescent;
pub mod codon;
pub mod cover;
pub mod digest;
pub mod dispersion;
pub mod dnds;
pub mod dotplot;
pub mod dp;
pub mod edit;
pub mod evalue;
pub mod fdr;
pub mod fitch;
pub mod frames;
pub mod fst;
pub mod hmm;
pub mod hwe;
pub mod kmer;
pub mod lambda;
pub mod ld;
pub mod likelihood;
pub mod linkage;
pub mod magic;
pub mod matrix;
pub mod motif;
pub mod msa;
pub mod net;
pub mod nj;
pub mod permutation;
pub mod phase;
pub mod phred;
pub mod poa;
pub mod profile;
pub mod quant;
pub mod reversal;
pub mod rna;
pub mod sbh;
pub mod score;
pub mod seq;
pub mod sketch;
pub mod spectrum;
pub mod splice;
pub mod taxonomy;
pub mod tour;
pub mod tree;
pub mod wave;
