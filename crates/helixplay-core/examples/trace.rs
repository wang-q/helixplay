//! Trace dumps for every demo, as plain text.
//!
//! This is the offline half of the viewer: it prints the same trace the app
//! replays, so an algorithm change can be checked in a terminal instead of by
//! squinting at a screenshot. It lives here as an example rather than as a
//! second crate so that it can reach `helixplay_core` without pulling Bevy in:
//! the whole tool builds in seconds and runs without a GPU.
//!
//! ```text
//! cargo run -p helixplay-core --example trace -- examples
//! cargo run -p helixplay-core --example trace -- change --example change-greedy --steps
//! ```

use clap::{Parser, Subcommand};
use helixplay_core::align::{
    AlignMode, AlignTrace, EXAMPLES as ALIGN_EXAMPLES, GapCost, align_with,
};
use helixplay_core::automaton::{
    EXAMPLES as AUTOMATON_EXAMPLES, Stage as AutomatonStage, trace as automaton_trace,
};
use helixplay_core::blosum::{
    EXAMPLES as BLOSUM_EXAMPLES, LETTERS as BLOSUM_LETTERS, Stage as BlosumStage,
    index_of as blosum_index, trace as blosum_trace,
};
use helixplay_core::bwt::{EXAMPLES as BWT_EXAMPLES, Index as BwtIndex};
use helixplay_core::chain::{
    EXAMPLES as CHAIN_EXAMPLES, GRID as CHAIN_GRID, Trace as ChainTrace,
};
use helixplay_core::change::{CoinTrace, EXAMPLES as CHANGE_EXAMPLES};
use helixplay_core::cluster::{Action, ClusterTrace, EXAMPLES as CLUSTER_EXAMPLES};
use helixplay_core::coalescent::{
    EXAMPLES as COALESCENT_EXAMPLES, Example as CoalescentExample,
    Stage as CoalescentStage, trace as coalescent_trace, turns as coalescent_turns,
};
use helixplay_core::codon::{Codon, codon_count};
use helixplay_core::cover::{
    EXAMPLES as COVER_EXAMPLES, Stage as CoverStage, trace as cover_trace,
};
use helixplay_core::digest::{DigestTrace, EXAMPLES as DIGEST_EXAMPLES, StepKind};
use helixplay_core::dispersion::{
    EXAMPLES as DISPERSION_EXAMPLES, fixed as dispersion_fixed, show as dispersion_show,
    trace as dispersion_trace,
};
use helixplay_core::dnds::{
    EXAMPLES as DNDS_EXAMPLES, Stage as DndsStage, trace as dnds_trace,
};
use helixplay_core::dotplot::{
    DotTrace, EXAMPLES as DOT_EXAMPLES, Hsp, Params as DotParams,
};
use helixplay_core::dp::EXAMPLES as DP_EXAMPLES;
use helixplay_core::edit::EXAMPLES as EDIT_EXAMPLES;
use helixplay_core::evalue::{
    EXAMPLES as EVALUE_EXAMPLES, SIGNIFICANT, Tail, score_at as evalue_score_at,
};
use helixplay_core::fdr::{
    EXAMPLES as FDR_EXAMPLES, Rule as FdrRule, Stage as FdrStage, trace as fdr_trace,
};
use helixplay_core::fitch::{
    EXAMPLES as FITCH_EXAMPLES, Example as FitchExample, LEAVES as FITCH_LEAVES,
    NODES as FITCH_NODES, ROOT as FITCH_ROOT, trace as fitch_trace,
};
use helixplay_core::frames::{self, EXAMPLES as FRAME_EXAMPLES, FramesTrace};
use helixplay_core::fst::{
    EXAMPLES as FST_EXAMPLES, Stage as FstStage, trace as fst_trace,
};
use helixplay_core::hmm::{
    EXAMPLES as HMM_EXAMPLES, Example as HmmExample, trace as hmm_trace,
};
use helixplay_core::hwe::{
    EXAMPLES as HWE_EXAMPLES, GENOTYPES as HWE_GENOTYPES, Population as HwePopulation,
    Stage as HweStage, count as hwe_count, fixed as hwe_fixed, trace as hwe_trace,
};
use helixplay_core::kmer::{EXAMPLES as KMER_EXAMPLES, KmerTrace, Params as KmerParams};
use helixplay_core::lambda::{
    CELLS as LAMBDA_CELLS, EXAMPLES as LAMBDA_EXAMPLES, LETTERS as LAMBDA_LETTERS,
    Stage as LambdaStage, fixed as lambda_fixed, precise as lambda_precise,
    show as lambda_show, trace as lambda_trace,
};
use helixplay_core::ld::{
    EXAMPLES as LD_EXAMPLES, HAPLOTYPES as LD_HAPLOTYPES, Stage as LdStage,
    fixed as ld_fixed, milli as ld_milli, signed as ld_signed, trace as ld_trace,
};
use helixplay_core::likelihood::{
    EXAMPLES as LIKELIHOOD_EXAMPLES, Stage as LikelihoodStage, TAXA as LIKELIHOOD_TAXA,
    TOPOLOGIES as LIKELIHOOD_TREES, nats as likelihood_nats, trace as likelihood_trace,
};
use helixplay_core::linkage::{
    EXAMPLES as LINKAGE_EXAMPLES, Stage as LinkageStage, fixed as linkage_fixed,
    show as linkage_show, trace as linkage_trace,
};
use helixplay_core::magic::{
    TRIPLETS, comma_free, cyclic_classes, is_comma_free, self_looping, upper_bound,
};
use helixplay_core::matrix::{
    EXAMPLES as MATRIX_EXAMPLES, FLAT, MatrixTrace, PAM250, Substitution, Verdict,
};
use helixplay_core::motif::{
    BASES as MOTIF_BASES, EXAMPLES as MOTIF_EXAMPLES, MotifTrace,
};
use helixplay_core::msa::{EXAMPLES as MSA_EXAMPLES, MsaTrace};
use helixplay_core::net::{EXAMPLES as NET_EXAMPLES, trace as net_trace};
use helixplay_core::nj::{EXAMPLES as NJ_EXAMPLES, NjTrace};
use helixplay_core::permutation::{
    DRAWS as PERMUTATION_DRAWS, EXAMPLES as PERMUTATION_EXAMPLES,
    GROUP as PERMUTATION_GROUP, Stage as PermutationStage, fixed as permutation_fixed,
    signed as permutation_signed, trace as permutation_trace,
};
use helixplay_core::phase::{EXAMPLES as PHASE_EXAMPLES, trace as phase_trace};
use helixplay_core::phred::{
    BASES as PHRED_BASES, EXAMPLES as PHRED_EXAMPLES, trace as phred_trace,
};
use helixplay_core::poa::{self as poa, EXAMPLES as POA_EXAMPLES, PoaTrace};
use helixplay_core::profile::{
    EXAMPLES as PROFILE_EXAMPLES, Stage as ProfileStage, prices as profile_prices,
    trace as profile_trace,
};
use helixplay_core::quant::{EXAMPLES as QUANT_EXAMPLES, trace as quant_trace};
use helixplay_core::reversal::{EXAMPLES as REVERSAL_EXAMPLES, ReversalTrace, Strategy};
use helixplay_core::rna::{
    EXAMPLES as RNA_EXAMPLES, Objective, PairRule, RnaMove, RnaTrace,
    Scoring as RnaScoring, TraceStep,
};
use helixplay_core::sbh::{EXAMPLES as SBH_EXAMPLES, SbhTrace};
use helixplay_core::score::Scoring;
use helixplay_core::seq::{Alphabet, Sequence};
use helixplay_core::spectrum::{EXAMPLES as SPECTRUM_EXAMPLES, Guess, Spectrum, named};
use helixplay_core::splice::{
    EXAMPLES as SPLICE_EXAMPLES, Model as SpliceModel, Move as SpliceMove,
    trace as splice_trace,
};
use helixplay_core::taxonomy::{EXAMPLES as TAX_EXAMPLES, Trace as TaxTrace};
use helixplay_core::tour::{EXAMPLES as TOUR_EXAMPLES, TourFrom, TourTrace};
use helixplay_core::tree::{
    DistanceModel, EXAMPLES as TREE_EXAMPLES, Linkage, TreeTrace,
};
use helixplay_core::wave::{
    EXAMPLES as WAVE_EXAMPLES, Move as WaveMove, Trace as WaveTrace,
};

#[derive(Parser)]
#[command(
    name = "trace",
    version,
    about = "Trace dumps and checks for the helixplay demos"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List the built-in examples.
    Examples,
    /// Print the score table, the traceback and the aligned rows.
    Align {
        /// Example id (see `examples`).
        #[arg(long, default_value = "dna-global")]
        example: String,
        /// Recurrence: global or local.
        #[arg(long, default_value = "global")]
        mode: String,
        /// Price gaps by run (open -3, extend -1) instead of per column.
        #[arg(long)]
        affine: bool,
        /// Print the fill order cell by cell.
        #[arg(long)]
        steps: bool,
    },
    /// Print the edit-distance table: unit costs, then the operations.
    Edit {
        /// Example id (see `examples`).
        #[arg(long, default_value = "edit-dna")]
        example: String,
        /// Print the fill order cell by cell.
        #[arg(long)]
        steps: bool,
    },
    /// Print both models over one cDNA and its gene.
    Splice {
        /// Example id (see `examples`).
        #[arg(long, default_value = "splice-two-exons")]
        example: String,
        /// Print the fill order cell by cell, model by model.
        #[arg(long)]
        steps: bool,
    },
    /// Print the sorted rotations, the last column and one backward search.
    Bwt {
        /// Example id (see `examples`).
        #[arg(long, default_value = "bwt-gattaca")]
        example: String,
        /// Print every narrowing step instead of the summary.
        #[arg(long)]
        steps: bool,
    },
    /// Print the net: which chain takes which stretch, level by level.
    Net {
        /// Example id (see `examples`).
        #[arg(long, default_value = "net-three-levels")]
        example: String,
        /// Print every attempt instead of the finished tree.
        #[arg(long)]
        steps: bool,
    },
    /// Print which copy each heterozygous site came from.
    Phase {
        /// Example id (see `examples`).
        #[arg(long, default_value = "phase-two-blocks")]
        example: String,
    },
    /// Print the EM rounds: shares, then abundances, until they stop moving.
    Quant {
        /// Example id (see `examples`).
        #[arg(long, default_value = "quant-shared")]
        example: String,
        /// Print every round instead of the summary.
        #[arg(long)]
        steps: bool,
    },
    /// Print the belief at the disputed site, read by read.
    Phred {
        /// Example id (see `examples`).
        #[arg(long, default_value = "phred-poll")]
        example: String,
    },
    /// Print three populations at one allele frequency, and what each is short of.
    Hwe {
        /// Example id (see `examples`).
        #[arg(long, default_value = "hwe-merged")]
        example: String,
        /// Print one line per tick.
        #[arg(long)]
        steps: bool,
    },
    /// Print a four-cell haplotype table, its residual, and the ceiling on r2.
    Ld {
        /// Example id (see `examples`).
        #[arg(long, default_value = "ld-block")]
        example: String,
        /// Print one line per tick.
        #[arg(long)]
        steps: bool,
    },
    /// Print a block, the pairs counted in it, and the scores they give.
    Blosum {
        /// Example id (see `examples`).
        #[arg(long, default_value = "blosum-core")]
        example: String,
        /// Print every column instead of the totals.
        #[arg(long)]
        steps: bool,
    },
    /// Print a block, the table its columns build, and two queries scored by it.
    Profile {
        /// Example id (see `examples`).
        #[arg(long, default_value = "profile-globin")]
        example: String,
        /// Print every column of the model and of both queries.
        #[arg(long)]
        steps: bool,
    },
    /// Print the trie, the failure links and every hit.
    Automaton {
        /// Example id (see `examples`).
        #[arg(long, default_value = "automaton-gattaca")]
        example: String,
        /// Print one line per tick.
        #[arg(long)]
        steps: bool,
    },
    /// Print a genealogy walked backwards: every merge and its wait.
    Coalescent {
        /// Example id (see `examples`).
        #[arg(long, default_value = "coalescent-eight")]
        example: String,
        /// Print one line per tick.
        #[arg(long)]
        steps: bool,
    },
    /// Print a permutation test: the draws, the count, and both denominators.
    Permutation {
        /// Example id (see `examples`).
        #[arg(long, default_value = "permutation-separated")]
        example: String,
        /// Print one line per tick.
        #[arg(long)]
        steps: bool,
    },
    /// Print a scoring table, the curve it defines, and the root of that curve.
    Lambda {
        /// Example id (see `examples`).
        #[arg(long, default_value = "lambda-plain")]
        example: String,
        /// Print one line per tick.
        #[arg(long)]
        steps: bool,
    },
    /// Print two intervals of one chromosome, and the three ways to add them.
    Linkage {
        /// Example id (see `examples`).
        #[arg(long, default_value = "linkage-hundred")]
        example: String,
        /// Print one line per tick.
        #[arg(long)]
        steps: bool,
    },
    /// Print two pairings scored site by site, and the two verdicts.
    Likelihood {
        /// Example id (see `examples`).
        #[arg(long, default_value = "likelihood-long")]
        example: String,
        /// Print one line per tick.
        #[arg(long)]
        steps: bool,
    },
    /// Print a count table with repeats, and the two error bars it implies.
    Dispersion {
        /// Example id (see `examples`).
        #[arg(long, default_value = "dispersion-repeats")]
        example: String,
        /// Print one line per tick.
        #[arg(long)]
        steps: bool,
    },
    /// Print a sequencing run: where each read landed, and what was missed.
    Cover {
        /// Example id (see `examples`).
        #[arg(long, default_value = "cover-thin")]
        example: String,
        /// Print every base instead of the runs of untouched ones.
        #[arg(long)]
        steps: bool,
    },
    /// Print a batch of tests and what each rule reports from it.
    Fdr {
        /// Example id (see `examples`).
        #[arg(long, default_value = "fdr-panel")]
        example: String,
        /// Print every rank instead of the three lists.
        #[arg(long)]
        steps: bool,
    },
    /// Print one gene against another: sites, changes and the ratio.
    Dnds {
        /// Example id (see `examples`).
        #[arg(long, default_value = "dnds-purifying")]
        example: String,
        /// Print every codon instead of the totals.
        #[arg(long)]
        steps: bool,
    },
    /// Print two samples of one species: diversity inside, and between.
    Fst {
        /// Example id (see `examples`).
        #[arg(long, default_value = "fst-gene-flow")]
        example: String,
        /// Print every locus instead of the totals.
        #[arg(long)]
        steps: bool,
    },
    /// Align two sequences given on the command line.
    Pair {
        /// First sequence, e.g. GATTACA.
        a: String,
        /// Second sequence.
        b: String,
        /// Recurrence: global or local.
        #[arg(long, default_value = "global")]
        mode: String,
        /// Price gaps by run (open -3, extend -1) instead of per column.
        #[arg(long)]
        affine: bool,
    },
    /// Print one codon, or the whole table in wheel order.
    Codon {
        /// Triplet to read, e.g. AUG; the DNA spelling ATG is accepted too.
        #[arg(default_value = "AUG")]
        triplet: String,
        /// Print all sixty-four codons instead of one.
        #[arg(long)]
        all: bool,
    },
    /// Print the graph table, the write-back and the consensus path.
    Poa {
        /// Example id (see `examples`).
        #[arg(long, default_value = "poa-runs")]
        example: String,
        /// Print the fill order cell by cell.
        #[arg(long)]
        steps: bool,
    },
    /// Print the k-mer spectrum and the three coverage guesses.
    Spectrum {
        /// Example id (see `examples`).
        #[arg(long, default_value = "reads")]
        example: String,
        /// Sequencing depth to use instead of the example's own.
        #[arg(long)]
        coverage: Option<f64>,
        /// Per-base error rate to use instead of the example's own (Q30 is 0.001).
        #[arg(long)]
        error_rate: Option<f64>,
        /// Fraction of the genome in repeats, instead of the example's own.
        #[arg(long)]
        repeats: Option<f64>,
        /// Print every column the axis draws.
        #[arg(long)]
        steps: bool,
    },
    /// Print the six reading frames and the longest open reading frame.
    Frames {
        /// Example id (see `examples`).
        #[arg(long, default_value = "frames-gene")]
        example: String,
    },
    /// Print the distance matrix and the merge order.
    Tree {
        /// Example id (see `examples`).
        #[arg(long, default_value = "apes")]
        example: String,
        /// Distance model: p or jc.
        #[arg(long, default_value = "p")]
        model: String,
        /// Linkage: average, single or complete.
        #[arg(long, default_value = "average")]
        linkage: String,
    },
    /// Print the coin-change line, the picked coins and the greedy comparison.
    Change {
        /// Example id (see `examples`).
        #[arg(long, default_value = "change-coins")]
        example: String,
        /// Print the recurrence of every amount.
        #[arg(long)]
        steps: bool,
    },
    /// Print the neighbour-joining joins, their Q values and limb lengths.
    Nj {
        /// Example id (see `examples`).
        #[arg(long, default_value = "nj-rates")]
        example: String,
        /// Distance model: p or jc.
        #[arg(long, default_value = "p")]
        model: String,
    },
    /// Print the k-mer index and every window of the query.
    Kmer {
        /// Example id (see `examples`).
        #[arg(long, default_value = "kmer-read")]
        example: String,
        /// Window length to run instead of the example's own (as the bar can).
        #[arg(long)]
        k: Option<usize>,
        /// Tolerate one substitution, as the second setting in the bar does.
        #[arg(long)]
        tolerant: bool,
    },
    /// Print the merged block, the merge order and the conserved columns.
    Msa {
        /// Example id (see `examples`).
        #[arg(long, default_value = "msa-reads")]
        example: String,
    },
    /// Print the tourist grid, both routes and the scores they collect.
    Tour {
        /// Example id (see `examples`).
        #[arg(long, default_value = "tour-lecture")]
        example: String,
        /// Print the two candidates of every vertex.
        #[arg(long)]
        steps: bool,
    },
    /// Print the reversal run: every flip, and the breakpoints it moved.
    Reversal {
        /// Example id (see `examples`).
        #[arg(long, default_value = "reversal-lecture")]
        example: String,
        /// Flipping the shortest way instead of the greedy way.
        #[arg(long)]
        optimal: bool,
    },
    /// Print the partial-digest search: every placement, prune and undo.
    Digest {
        /// Example id (see `examples`).
        #[arg(long, default_value = "digest-hand")]
        example: String,
    },
    /// Print the assembly graph and the walk over it.
    Sbh {
        /// Example id (see `examples`).
        #[arg(long, default_value = "sbh-unique")]
        example: String,
        /// Which walk to replay, when the spectrum supports more than one.
        #[arg(long, default_value_t = 0)]
        path: usize,
    },
    /// Print the dot matrix, its diagonals and the pairs worth aligning.
    Dotplot {
        /// Example id (see `examples`).
        #[arg(long, default_value = "seed-hsp")]
        example: String,
        /// Seed length in bases.
        #[arg(long, default_value_t = 1)]
        k: usize,
        /// List every high-scoring pair instead of just the best.
        #[arg(long)]
        pairs: bool,
    },
    /// Print both passes over the blocks: greedy, then every block's best predecessor.
    Chain {
        /// Example id (see `examples`).
        #[arg(long, default_value = "chain-repeat")]
        example: String,
        /// Print every candidate predecessor, not just the winner.
        #[arg(long)]
        steps: bool,
    },
    /// Print the waves of the edit graph, then the path they imply.
    Wave {
        /// Example id (see `examples`).
        #[arg(long, default_value = "wave-five")]
        example: String,
        /// Print every head of every wave, not just the last one.
        #[arg(long)]
        steps: bool,
    },
    /// Print the two state rows, then the decoding read back off them.
    Hmm {
        /// Example id (see `examples`).
        #[arg(long, default_value = "hmm-casino")]
        example: String,
        /// Print every column's two scores, not just the decoding.
        #[arg(long)]
        steps: bool,
    },
    /// Print both passes of one parsimony column and the two totals.
    Fitch {
        /// Example id (see `examples`).
        #[arg(long, default_value = "fitch-apes")]
        example: String,
        /// Print every column's sets and letters, not just the totals.
        #[arg(long)]
        steps: bool,
    },
    /// Print the chance hits per score column, then the E-value of the match.
    Evalue {
        /// Example id (see `examples`).
        #[arg(long, default_value = "patch-60")]
        example: String,
        /// Library size in bases, overriding the example's own.
        #[arg(long)]
        database: Option<f64>,
        /// Print every column's expectation, not just the extremes.
        #[arg(long)]
        steps: bool,
    },
    /// Print the twenty classes of cyclic shifts and one comma-free set.
    Magic,
    /// Print the profile search: every combination, then the winning table.
    Motif {
        /// Example id (see `examples`).
        #[arg(long, default_value = "motif-clean")]
        example: String,
        /// Print every combination with its score.
        #[arg(long)]
        steps: bool,
    },
    /// Print the filled triangle, the branches of every cell and the fold.
    Rna {
        /// Example id (see `examples`).
        #[arg(long, default_value = "rna-stem")]
        example: String,
        /// Admit the G-U wobble pair.
        #[arg(long)]
        wobble: bool,
        /// Price each pair (GC -3, AU -2, GU -1) and minimise the total.
        #[arg(long)]
        energy: bool,
        /// Print the two branches of every cell.
        #[arg(long)]
        steps: bool,
    },
    /// Print one alignment as a list of substitution-matrix lookups.
    Matrix {
        /// Example id (see `examples`).
        #[arg(long, default_value = "matrix-swaps")]
        example: String,
        /// Read the flat `+1/-1` table instead of PAM250.
        #[arg(long)]
        flat: bool,
        /// Print every lookup with the cell it read.
        #[arg(long)]
        steps: bool,
    },
    /// Print one lineage, the joins, the rank cuts and the collapsed chains.
    Taxonomy {
        /// Example id (see `examples`).
        #[arg(long, default_value = "tax-familiar")]
        example: String,
        /// Print the state of every tick instead of the summary.
        #[arg(long)]
        steps: bool,
    },
    /// Print a k-means replay: every assignment and every recentring.
    Cluster {
        /// Example id (see `examples`).
        #[arg(long, default_value = "cluster-chain")]
        example: String,
        /// How many clusters.
        #[arg(long, default_value_t = 3)]
        k: usize,
    },
}

/// One codon's reading, or the whole table in wheel order.
fn print_codon(triplet: &str, all: bool) -> Result<(), Box<dyn std::error::Error>> {
    if all {
        for (slot, codon) in Codon::ALL.iter().enumerate() {
            let acid = codon.amino();
            println!(
                "{slot:>2}  {}  {}  {:<4}  {:<14}  {:?}",
                codon.rna(),
                codon.dna(),
                acid.triplet(),
                acid.name_en(),
                acid.group()
            );
        }
        return Ok(());
    }
    let codon = Codon::parse(triplet)
        .ok_or_else(|| format!("'{triplet}' is not a three-base triplet"))?;
    let acid = codon.amino();
    println!("codon    {}   DNA {}", codon.rna(), codon.dna());
    println!("amino    {}   {}", acid.triplet(), acid.name_en());
    println!("family   {:?}   {} codons", acid.group(), codon_count(acid));
    println!("start    {}", acid.is_start());
    println!("stop     {}", acid.is_stop());
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    match cli.command {
        Command::Examples => examples(),
        Command::Align {
            example,
            mode,
            affine,
            steps,
        } => {
            let entry = ALIGN_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            let gaps = if affine {
                GapCost::affine()
            } else {
                GapCost::Linear
            };
            let trace = entry.trace_with(parse_mode(&mode), Scoring::default(), gaps);
            print_alignment(&trace, steps, false);
        }
        Command::Edit { example, steps } => {
            let entry = EDIT_EXAMPLES
                .iter()
                .chain(DP_EXAMPLES)
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            let trace = entry.trace(AlignMode::Global, Scoring::edit());
            print_alignment(&trace, steps, true);
        }
        Command::Splice { example, steps } => {
            let entry = SPLICE_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_splice(entry, steps);
        }
        Command::Bwt { example, steps } => {
            let entry = BWT_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_bwt(entry, steps);
        }
        Command::Net { example, steps } => {
            let entry = NET_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_net(entry, steps);
        }
        Command::Phase { example } => {
            let entry = PHASE_EXAMPLES
                .iter()
                .copied()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_phase(entry);
        }
        Command::Quant { example, steps } => {
            let entry = QUANT_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_quant(entry, steps);
        }
        Command::Phred { example } => {
            let entry = PHRED_EXAMPLES
                .iter()
                .copied()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_phred(entry);
        }
        Command::Hwe { example, steps } => {
            let entry = HWE_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_hwe(entry, steps);
        }
        Command::Ld { example, steps } => {
            let entry = LD_EXAMPLES
                .iter()
                .copied()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_ld(entry, steps);
        }
        Command::Blosum { example, steps } => {
            let entry = BLOSUM_EXAMPLES
                .iter()
                .copied()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_blosum(entry, steps);
        }
        Command::Profile { example, steps } => {
            let entry = PROFILE_EXAMPLES
                .iter()
                .copied()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_profile(entry, steps);
        }
        Command::Automaton { example, steps } => {
            let entry = AUTOMATON_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_automaton(entry, steps);
        }
        Command::Coalescent { example, steps } => {
            let entry = COALESCENT_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_coalescent(entry, steps);
        }
        Command::Permutation { example, steps } => {
            let entry = PERMUTATION_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_permutation(entry, steps);
        }
        Command::Lambda { example, steps } => {
            let entry = LAMBDA_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_lambda(entry, steps);
        }
        Command::Linkage { example, steps } => {
            let entry = LINKAGE_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_linkage(entry, steps);
        }
        Command::Likelihood { example, steps } => {
            let entry = LIKELIHOOD_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_likelihood(entry, steps);
        }
        Command::Dispersion { example, steps } => {
            let entry = DISPERSION_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_dispersion(entry, steps);
        }
        Command::Fdr { example, steps } => {
            let Some(entry) = FDR_EXAMPLES.iter().find(|entry| entry.id == example)
            else {
                println!("unknown fdr example {example}");
                return Ok(());
            };
            print_fdr(entry, steps);
        }
        Command::Cover { example, steps } => {
            let entry = COVER_EXAMPLES
                .iter()
                .copied()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_cover(entry, steps);
        }
        Command::Dnds { example, steps } => {
            let entry = DNDS_EXAMPLES
                .iter()
                .copied()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_dnds(entry, steps);
        }
        Command::Fst { example, steps } => {
            let entry = FST_EXAMPLES
                .iter()
                .copied()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_fst(entry, steps);
        }
        Command::Codon { triplet, all } => print_codon(&triplet, all)?,
        Command::Frames { example } => {
            let entry = FRAME_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_frames(&entry.trace());
        }
        Command::Pair { a, b, mode, affine } => {
            let a = Sequence::new("a", &a)?;
            let b = Sequence::new("b", &b)?;
            let gaps = if affine {
                GapCost::affine()
            } else {
                GapCost::Linear
            };
            let trace = align_with(&a, &b, parse_mode(&mode), Scoring::default(), gaps);
            print_alignment(&trace, false, false);
        }
        Command::Tree {
            example,
            model,
            linkage,
        } => {
            let entry = TREE_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            let trace = entry.trace(parse_model(&model), parse_linkage(&linkage));
            print_tree(&trace);
        }
        Command::Nj { example, model } => {
            let entry = NJ_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_nj(&entry.trace(parse_model(&model)));
        }
        Command::Kmer {
            example,
            k,
            tolerant,
        } => {
            let entry = KMER_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            let mut params = entry.params();
            if let Some(k) = k {
                params.k = k;
            }
            if tolerant {
                params.mismatches = 1;
            }
            print_kmer(&entry.trace_with(params));
        }
        Command::Msa { example } => {
            let entry = MSA_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_msa(&entry.trace(Scoring::default()));
        }
        Command::Change { example, steps } => {
            let entry = CHANGE_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_change(&entry.trace(), steps);
        }
        Command::Tour { example, steps } => {
            let entry = TOUR_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_tour(&entry.trace(), steps);
        }
        Command::Reversal { example, optimal } => {
            let entry = REVERSAL_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            let strategy = if optimal {
                Strategy::Optimal
            } else {
                Strategy::Greedy
            };
            print_reversal(&entry.trace(strategy));
        }
        Command::Digest { example } => {
            let entry = DIGEST_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_digest(&entry.trace());
        }
        Command::Sbh { example, path } => {
            let entry = SBH_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            let mut trace = entry.trace();
            trace.choose(path);
            print_sbh(&trace);
        }
        Command::Dotplot { example, k, pairs } => {
            let entry = DOT_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_dotplot(&entry.trace(DotParams { k }), pairs);
        }
        Command::Chain { example, steps } => {
            let entry = CHAIN_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_chain(&entry.trace(), steps);
        }
        Command::Wave { example, steps } => {
            let entry = WAVE_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_wave(&entry.trace(), steps);
        }
        Command::Fitch { example, steps } => {
            let entry = FITCH_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("no fitch example '{example}'"))?;
            print_fitch(entry, steps);
        }
        Command::Hmm { example, steps } => {
            let entry = HMM_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("no hmm example '{example}'"))?;
            print_hmm(entry, steps);
        }
        Command::Evalue {
            example,
            database,
            steps,
        } => {
            let entry = EVALUE_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("no evalue example '{example}'"))?;
            let mut params = entry.params;
            if let Some(database) = database {
                params.database = database;
            }
            print_evalue(&Tail::build(params), steps);
        }
        Command::Magic => print_magic(),
        Command::Motif { example, steps } => {
            let entry = MOTIF_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_motif(&entry.trace(), steps);
        }
        Command::Rna {
            example,
            wobble,
            energy,
            steps,
        } => {
            let entry = RNA_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            let scoring = RnaScoring {
                rule: if wobble || energy {
                    PairRule::Wobble
                } else {
                    PairRule::WatsonCrick
                },
                objective: if energy {
                    Objective::Energy
                } else {
                    Objective::Pairs
                },
            };
            print_rna(&entry.trace(scoring), steps);
        }
        Command::Matrix {
            example,
            flat,
            steps,
        } => {
            let entry = MATRIX_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            let table = if flat { &FLAT } else { &PAM250 };
            print_matrix(&entry.trace(table), table, steps);
        }
        Command::Poa { example, steps } => {
            let entry = poa::example(&example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_poa(&entry.trace(), steps);
        }
        Command::Spectrum {
            example,
            coverage,
            error_rate,
            repeats,
            steps,
        } => {
            let mut params =
                named(&example).ok_or_else(|| format!("unknown example '{example}'"))?;
            if let Some(value) = coverage {
                params = params.at_coverage(value);
            }
            if let Some(value) = error_rate {
                params.error_rate = value;
            }
            if let Some(value) = repeats {
                params.repeats = value;
            }
            print_spectrum(&Spectrum::build(params), steps);
        }
        Command::Cluster { example, k } => {
            let entry = CLUSTER_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_cluster(&entry.trace(k));
        }
        Command::Taxonomy { example, steps } => {
            let entry = helixplay_core::taxonomy::example(&example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            print_taxonomy(&TaxTrace::build(entry), steps);
        }
    }
    Ok(())
}

fn parse_mode(value: &str) -> AlignMode {
    match value.to_ascii_lowercase().as_str() {
        "local" | "sw" => AlignMode::Local,
        "prefix" | "semi" | "glocal" => AlignMode::Prefix,
        _ => AlignMode::Global,
    }
}

fn parse_model(value: &str) -> DistanceModel {
    match value.to_ascii_lowercase().as_str() {
        "jc" | "jukes-cantor" => DistanceModel::JukesCantor,
        _ => DistanceModel::P,
    }
}

fn parse_linkage(value: &str) -> Linkage {
    match value.to_ascii_lowercase().as_str() {
        "single" | "min" => Linkage::Single,
        "complete" | "max" => Linkage::Complete,
        _ => Linkage::Average,
    }
}

fn examples() {
    println!("alignment examples");
    for entry in ALIGN_EXAMPLES {
        let a = Sequence::new(entry.a.0, entry.a.1).expect("built-in example is valid");
        let b = Sequence::new(entry.b.0, entry.b.1).expect("built-in example is valid");
        let unit = match a.alphabet() {
            Alphabet::Dna => "nt",
            Alphabet::Protein => "aa",
        };
        println!(
            "  {:<12} {} / {:<26} {} ({} {unit}) vs {} ({} {unit})",
            entry.id,
            entry.zh,
            entry.en,
            entry.a.0,
            a.len(),
            entry.b.0,
            b.len()
        );
    }
    println!("spliced alignment examples");
    for entry in SPLICE_EXAMPLES {
        let trace = splice_trace(entry, SpliceModel::Splice);
        println!(
            "  {:<18} {} / {:<12} {} cdna, {} genome, {} site",
            entry.id,
            entry.zh,
            entry.en,
            trace.cdna.len(),
            trace.genome.len(),
            trace.sites.len()
        );
    }
    println!("burrows-wheeler examples");
    for entry in BWT_EXAMPLES {
        let index = BwtIndex::build(entry.text);
        let search = index.search(entry.pattern);
        println!(
            "  {:<14} {} / {:<14} {} rows, pattern {} x{}",
            entry.id,
            entry.zh,
            entry.en,
            index.len(),
            entry.pattern,
            search.count()
        );
    }
    println!("net examples");
    for entry in NET_EXAMPLES {
        let trace = net_trace(&entry);
        println!(
            "  {:<16} {} / {:<22} {} chains, {} placed, {} levels",
            entry.id,
            entry.zh,
            entry.en,
            trace.chains().len(),
            trace.placed_at(trace.steps().len()),
            trace.levels_at(trace.steps().len())
        );
    }
    println!("edit-distance examples");
    for entry in EDIT_EXAMPLES.iter().chain(DP_EXAMPLES) {
        let table = entry.trace(AlignMode::Global, Scoring::edit());
        println!(
            "  {:<12} {} / {:<30} {} cells, distance {}",
            entry.id,
            entry.zh,
            entry.en,
            table.rows * table.cols,
            table.best_cost()
        );
    }
    println!("partial order examples");
    for entry in POA_EXAMPLES {
        let trace = entry.trace();
        println!(
            "  {:<12} {} / {:<26} {} in, {} query, {} ties",
            entry.id,
            entry.zh,
            entry.en,
            trace.settled,
            trace.query.len(),
            trace.optimal
        );
    }
    println!("parsimony examples");
    for entry in FITCH_EXAMPLES {
        let trace = fitch_trace(entry);
        println!(
            "  {:<12} {} / {:<24} {} columns, cost {} vs {} counted",
            entry.id,
            entry.zh,
            entry.en,
            trace.columns(),
            trace.total(),
            trace.naive_total()
        );
    }
    println!("hidden-state examples");
    for entry in HMM_EXAMPLES {
        let trace = hmm_trace(entry);
        println!(
            "  {:<12} {} / {:<28} {} columns, score {:.2}",
            entry.id,
            entry.zh,
            entry.en,
            trace.columns(),
            trace.score()
        );
    }
    println!("significance examples");
    for entry in EVALUE_EXAMPLES {
        let tail = Tail::build(entry.params);
        println!(
            "  {:<12} {} / {:<26} score {:.0}, E {:.2e}, needs {}",
            entry.id,
            entry.zh,
            entry.en,
            tail.score(),
            tail.observed(),
            tail.needed()
        );
    }
    println!("k-mer spectrum examples");
    let mut listed = vec![(
        "bacterium",
        "单倍体细菌",
        "a haploid bacterium",
        helixplay_core::spectrum::HAPLOID,
    )];
    listed.extend(
        SPECTRUM_EXAMPLES
            .iter()
            .map(|entry| (entry.id, entry.zh, entry.en, entry.params)),
    );
    for (id, zh, en, params) in listed {
        let trace = Spectrum::build(params);
        println!(
            "  {:<12} {} / {:<26} {} distinct, peak {}, size {:.2} Mb, {} columns",
            id,
            zh,
            en,
            trace.kinds(),
            trace.peak(),
            trace.genome(Guess::Peak) / 1e6,
            trace.columns()
        );
    }
    println!("taxonomy examples");
    for entry in TAX_EXAMPLES {
        let trace = TaxTrace::build(entry);
        println!(
            "  {:<12} {} / {:<24} {} leaves, {} kept, {} chain(s), {} ticks",
            entry.id,
            entry.zh,
            entry.en,
            trace.leaves().len(),
            trace.kept_count(),
            trace.chains().len(),
            trace.timeline_len()
        );
    }
    println!("tree examples");
    for entry in TREE_EXAMPLES {
        println!(
            "  {:<12} {} / {:<26} {} taxa, {} sites",
            entry.id,
            entry.zh,
            entry.en,
            entry.taxa.len(),
            entry.taxa[0].1.len()
        );
    }
    println!("neighbour-joining examples");
    for entry in NJ_EXAMPLES {
        let trace = entry.trace(DistanceModel::P);
        println!(
            "  {:<12} {} / {:<26} {} taxa, deepest leaf {:.3}",
            entry.id,
            entry.zh,
            entry.en,
            entry.taxa.len(),
            trace.max_depth
        );
    }
    println!("cluster examples");
    for entry in CLUSTER_EXAMPLES {
        let trace = entry.trace(3);
        println!(
            "  {:<14} {} / {:<26} {} points, {} ticks, error {:.2}",
            entry.id,
            entry.zh,
            entry.en,
            trace.points().len(),
            trace.timeline_len(),
            trace.state_at(usize::MAX).distortion
        );
    }
    println!("matrix examples");
    for entry in MATRIX_EXAMPLES {
        let trace = entry.trace(&PAM250);
        println!(
            "  {:<12} {} / {:<26} {} columns, total {} (flat {})",
            entry.id,
            entry.zh,
            entry.en,
            trace.lookups.len(),
            trace.total,
            trace.naive
        );
    }
    println!("k-mer examples");
    for entry in KMER_EXAMPLES {
        let trace = entry.trace();
        println!(
            "  {:<12} {} / {:<26} k={}, {} windows, {} hits",
            entry.id,
            entry.zh,
            entry.en,
            trace.k,
            trace.window_count(),
            trace.hits()
        );
    }
    println!("k-mer M cycle (on kmer-read)");
    let entry = &KMER_EXAMPLES[0];
    for params in KmerParams::ALL {
        let trace = entry.trace_with(params);
        println!(
            "  k={} {:<5}  {} windows, {} hits, {} seeds, {} lookups",
            params.k,
            if params.is_exact() { "exact" } else { "tol 1" },
            trace.window_count(),
            trace.hits(),
            trace.seed_count(),
            trace.lookups()
        );
    }
    println!("reading-frame examples");
    for entry in FRAME_EXAMPLES {
        let trace = entry.trace();
        let answer = trace.longest().map_or("-".to_owned(), |(index, orf)| {
            format!("{} ({} aa)", trace.frame(index).label(), orf.acids())
        });
        println!(
            "  {:<12} {} / {:<30} {} bases, longest {answer}",
            entry.id,
            entry.zh,
            entry.en,
            trace.bases()
        );
    }
    println!("multiple-alignment examples");
    for entry in MSA_EXAMPLES {
        let trace = entry.trace(Scoring::default());
        println!(
            "  {:<12} {} / {:<26} {} rows, {} columns, {} conserved",
            entry.id,
            entry.zh,
            entry.en,
            trace.names.len(),
            trace.columns,
            trace.conserved_count()
        );
    }
    println!("coin-change examples");
    for entry in CHANGE_EXAMPLES {
        let trace = entry.trace();
        let coins = entry
            .denominations
            .iter()
            .map(|coin| coin.to_string())
            .collect::<Vec<_>>()
            .join("/");
        println!(
            "  {:<12} {} / {:<30} {coins} to {}: {} coins (greedy {})",
            entry.id,
            entry.zh,
            entry.en,
            entry.target,
            trace.path.len(),
            trace
                .greedy_count()
                .map_or("-".to_owned(), |count| count.to_string())
        );
    }
    println!("tourist examples");
    for entry in TOUR_EXAMPLES {
        let trace = entry.trace();
        println!(
            "  {:<12} {} / {:<26} {}x{} grid: best {} (greedy {})",
            entry.id,
            entry.zh,
            entry.en,
            entry.rows,
            entry.cols,
            trace.best_score,
            trace.greedy_score
        );
    }
    println!("rna folding examples");
    for entry in RNA_EXAMPLES {
        let scores: Vec<String> = RnaScoring::ALL
            .iter()
            .map(|scoring| {
                let trace = entry.trace(*scoring);
                format!(
                    "{} {}={}",
                    scoring.objective.label(),
                    scoring.rule.label(),
                    trace.total()
                )
            })
            .collect();
        let priced = entry.trace(RnaScoring {
            rule: PairRule::Wobble,
            objective: Objective::Energy,
        });
        println!(
            "  {:<11} {} / {:<30} {:<17} {} cells   {}",
            entry.id,
            entry.zh,
            entry.en,
            entry.sequence,
            priced.steps.len(),
            scores.join("  ")
        );
    }
    println!("reversal examples");
    for entry in REVERSAL_EXAMPLES {
        let greedy = entry.trace(Strategy::Greedy);
        let optimal = entry.trace(Strategy::Optimal);
        println!(
            "  {:<16} {} / {:<34} {:?} -> greed {} flips, best {}",
            entry.id,
            entry.zh,
            entry.en,
            entry.blocks,
            greedy.steps().len(),
            optimal.steps().len()
        );
    }
    println!("assembly examples");
    for entry in SBH_EXAMPLES {
        let trace = entry.trace();
        println!(
            "  {:<12} {} / {:<28} {} reads, {} nodes, {} walk(s), {} bases",
            entry.id,
            entry.zh,
            entry.en,
            trace.reads().len(),
            trace.nodes().len(),
            trace.paths().len(),
            trace.string_at(trace.timeline_len() - 1).len()
        );
    }
    println!("dotplot examples");
    for entry in DOT_EXAMPLES {
        let trace = entry.trace(DotParams::default());
        println!(
            "  {:<12} {} x {}  {} seeds, {} runs, {} pairs, best {}",
            entry.id,
            trace.query().len(),
            trace.target().len(),
            trace.seeds().len(),
            trace.runs().len(),
            trace.hsps().len(),
            trace.best_score()
        );
    }
    println!("chaining examples");
    for entry in CHAIN_EXAMPLES {
        let trace = entry.trace();
        println!(
            "  {:<14} {} / {:<24} {} blocks, greedy net {:+}, best net {:+}",
            entry.id,
            entry.zh,
            entry.en,
            trace.blocks().len(),
            trace.greedy_chain().net,
            trace.best_chain().net
        );
    }
    println!("wave examples");
    for entry in WAVE_EXAMPLES {
        let trace = entry.trace();
        println!(
            "  {:<12} {} / {:<16} {} vs {} bases, distance {}, {} cells touched of {}",
            entry.id,
            entry.zh,
            entry.en,
            trace.query().len(),
            trace.target().len(),
            trace.distance(),
            trace.points(trace.distance()),
            trace.cells()
        );
    }
    println!("motif examples");
    for entry in MOTIF_EXAMPLES {
        let trace = entry.trace();
        let starts: Vec<String> = trace
            .starts(trace.best())
            .iter()
            .map(usize::to_string)
            .collect();
        println!(
            "  {:<12} {} / {:<26} {} seqs of {}: l={}, {} combos, best {} at {}",
            entry.id,
            entry.zh,
            entry.en,
            trace.rows().len(),
            trace.rows().first().map_or(0, Vec::len),
            trace.length(),
            trace.count(),
            trace.best_score(),
            starts.join(" ")
        );
    }
    println!("partial digest examples");
    for entry in DIGEST_EXAMPLES {
        let trace = entry.trace();
        println!(
            "  {:<13} {} / {:<32} {:?} -> {} sites, {} moves, {} answers",
            entry.id,
            entry.zh,
            entry.en,
            trace.fragments,
            trace.site_count(),
            trace.timeline_len() - 1,
            trace.solutions().len()
        );
    }
    println!("fdr examples");
    for entry in FDR_EXAMPLES {
        let trace = fdr_trace(entry);
        println!(
            "  {:<12} {} / {}  {} tests, {} real, line keeps {} from {}",
            entry.id,
            entry.zh,
            entry.en,
            entry.count(),
            entry.real(),
            trace.verdict(FdrRule::Benjamini).kept,
            helixplay_core::fdr::show_p(trace.cutoff_at(1))
        );
    }
    println!("dnds examples");
    for entry in DNDS_EXAMPLES {
        let trace = dnds_trace(entry);
        let omega = trace.omega();
        println!(
            "  {:<16} {} / {:<15} {} codons, S {:.2}, naive {}",
            entry.id,
            entry.zh,
            entry.en,
            entry.codons(),
            trace.tally().syn_sites,
            match trace.naive.ratio() {
                Some(ratio) => format!("{ratio:.2}"),
                None => "-".to_owned(),
            }
        );
        if let Some(omega) = omega {
            println!("  {:<16} omega {:.2} ({:?})", "", omega, trace.verdict());
        }
    }
    println!("fst examples");
    for entry in FST_EXAMPLES {
        let trace = fst_trace(entry);
        let summary = trace.summary();
        println!(
            "  {:<14} {} loci, gap {:.2}, fst {:.2}, ceiling {:.2} ({:.0}%) {:?}",
            entry.id,
            entry.len(),
            summary.gap,
            summary.fst(),
            summary.ceiling(),
            100.0 * summary.share(),
            summary.verdict()
        );
    }
    println!();
    println!("coverage examples");
    for entry in COVER_EXAMPLES {
        let trace = cover_trace(entry);
        let last = trace.step(trace.timeline_len() - 1);
        println!(
            "  {:<12} {} / {:<10} {} bases, {} reads of {}, depth {:.1}, {} unseen",
            entry.id,
            entry.zh,
            entry.en,
            entry.genome,
            entry.reads(),
            entry.read_len,
            last.depth(),
            last.holes()
        );
    }
    println!("base quality examples");
    for entry in PHRED_EXAMPLES {
        let trace = phred_trace(entry);
        let last = trace.step(trace.timeline_len() - 1);
        println!(
            "  {:<14} {} / {:<18} {} sites, {} reads, disputed depth {}",
            entry.id,
            entry.zh,
            entry.en,
            entry.sites.len(),
            entry.reads.len(),
            last.depth(entry.focal)
        );
    }
    println!("substitution table examples");
    for entry in BLOSUM_EXAMPLES {
        let trace = blosum_trace(entry);
        let last = trace.step(trace.timeline_len() - 1);
        println!(
            "  {:<14} {} / {:<28} {} rows, {} columns, {} pairs{}",
            entry.id,
            entry.zh,
            entry.en,
            entry.rows.len(),
            entry.columns(),
            last.counts.total,
            if last.counts.score(1, 3).is_none() {
                ", I/E never counted"
            } else {
                ""
            }
        );
    }
    println!("profile examples");
    for entry in PROFILE_EXAMPLES {
        let trace = profile_trace(entry);
        let last = trace.step(trace.timeline_len() - 1);
        println!(
            "  {:<14} {} / {:<30} {} rows, {} columns, totals {} and {}",
            entry.id,
            entry.zh,
            entry.en,
            entry.rows.len(),
            entry.columns(),
            price_as_bits(last.totals[0]),
            price_as_bits(last.totals[1])
        );
    }
    println!("automaton examples");
    for entry in AUTOMATON_EXAMPLES {
        let trace = automaton_trace(entry);
        println!(
            "  {:<18} {} / {:<24} {} bases, {} patterns, {} hits, {} nodes",
            entry.id,
            entry.zh,
            entry.en,
            trace.text().len(),
            entry.patterns.len(),
            trace.hits().len(),
            trace.nodes().len()
        );
    }
    println!("coalescent examples");
    for entry in COALESCENT_EXAMPLES {
        let trace = coalescent_trace(entry);
        let last = trace.step(trace.timeline_len() - 1);
        println!(
            "  {:<18} {} / {:<28} {} samples, {} merges, depth {}, {} histories",
            entry.id,
            entry.zh,
            entry.en,
            entry.sample,
            entry.merges.len(),
            coalescent_turns(last.depth),
            trace.histories()
        );
    }
    println!("permutation examples");
    for entry in PERMUTATION_EXAMPLES {
        let trace = permutation_trace(entry);
        let last = trace.timeline_len() - 1;
        let (all, reach) = trace.splits();
        println!(
            "  {:<22} {} / {:<26} gap {}, {} of {} reached, p {} vs {} (all {} splits: {})",
            entry.id,
            entry.zh,
            entry.en,
            permutation_signed(entry.observed()),
            trace.reaching(last),
            PERMUTATION_DRAWS,
            permutation_fixed(trace.naive(last)),
            permutation_fixed(trace.exact(last)),
            all,
            permutation_fixed(trace.enumerated())
        );
        let _ = reach;
    }
    println!("hwe examples");
    for entry in &HWE_EXAMPLES {
        let trace = hwe_trace(entry);
        let first = &entry.rows[0];
        println!(
            "  {:<14} {} / {:<24} p {}, expected het {}, deficits {}",
            entry.id,
            entry.zh,
            entry.en,
            hwe_fixed(first.frequency() as i32),
            hwe_count(first.expected_hetero()),
            entry
                .rows
                .iter()
                .map(|row| hwe_fixed(row.deficit()))
                .collect::<Vec<_>>()
                .join(" ")
        );
        if let Some(row) = trace.merged() {
            let Some(parts) = row.parts else { continue };
            let seen = parts
                .iter()
                .map(|counts| {
                    let part = HwePopulation {
                        zh: "",
                        en: "",
                        counts: *counts,
                        parts: None,
                    };
                    format!(
                        "{} (het {} short {}, chi2 {})",
                        hwe_fixed(part.frequency() as i32),
                        hwe_count(part.expected_hetero()),
                        hwe_fixed(part.deficit()),
                        hwe_fixed(part.chi_square() as i32)
                    )
                })
                .collect::<Vec<_>>()
                .join(" + ");
            println!(
                "                 pooled: deficit {} = F_ST {}",
                hwe_fixed(row.deficit()),
                hwe_fixed(row.between().unwrap_or(0) as i32)
            );
            println!("                 parts:  {seen}");
        }
    }
    println!("ld examples");
    for entry in LD_EXAMPLES {
        let share = |value: Option<f64>| match value {
            Some(value) => ld_fixed(ld_milli(value)),
            None => "-".to_owned(),
        };
        println!(
            "  {:<12} {} / {:<16} cells {:?}, p_A {}, p_B {}, D {}, r2 {} of {}",
            entry.id,
            entry.zh,
            entry.en,
            entry.counts,
            ld_fixed(ld_milli(entry.first())),
            ld_fixed(ld_milli(entry.second())),
            ld_signed(ld_milli(entry.residual())),
            share(entry.r2()),
            share(entry.ceiling())
        );
    }
    println!("lambda examples");
    for entry in LAMBDA_EXAMPLES {
        let trace = lambda_trace(entry);
        let last = trace.timeline_len() - 1;
        match trace.bracket(last) {
            Some((low, high)) => println!(
                "  {:<16} {} / {:<26} expected {}, root in {} .. {}",
                entry.id,
                entry.zh,
                entry.en,
                lambda_show(entry.expected()),
                lambda_fixed(low),
                lambda_fixed(high)
            ),
            None => println!(
                "  {:<16} {} / {:<26} expected {}, no positive root",
                entry.id,
                entry.zh,
                entry.en,
                lambda_show(entry.expected())
            ),
        }
    }
    println!("linkage examples");
    for entry in LINKAGE_EXAMPLES {
        let trace = linkage_trace(entry);
        println!(
            "  {:<18} {} / {:<26} {} gametes, {}/{}, sum {}, outer {}, LOD {}",
            entry.id,
            entry.zh,
            entry.en,
            entry.total(),
            linkage_fixed(trace.theta_first()),
            linkage_fixed(trace.theta_second()),
            linkage_fixed(trace.naive()),
            linkage_fixed(trace.theta_outer()),
            linkage_show(trace.lod())
        );
    }
    println!("dispersion examples");
    for entry in DISPERSION_EXAMPLES {
        let trace = dispersion_trace(entry);
        println!(
            "  {:<22} {} / {:<28} {} genes, phi {}, {} over the line before, {} after",
            entry.id,
            entry.zh,
            entry.en,
            trace.count(),
            dispersion_fixed(trace.phi_thousandths()),
            trace.passing_poisson(),
            trace.passing_pooled()
        );
    }
    println!("likelihood examples");
    for entry in LIKELIHOOD_EXAMPLES {
        let trace = likelihood_trace(entry);
        println!(
            "  {:<18} {} / {:<28} {} sites, {} changes, {} nats, gap {}",
            entry.id,
            entry.zh,
            entry.en,
            trace.sites(),
            trace.changes(0),
            likelihood_nats(trace.total(0)),
            trace.gap_text()
        );
    }
}

/// Prints the run as it happened: each flip, and the breakpoint count on both
/// sides of it.
fn print_reversal(trace: &ReversalTrace) {
    println!(
        "{} blocks   {} flips by greed, {} by search",
        trace.start.len(),
        trace.steps().len(),
        trace.optimal()
    );
    println!("start  {:?}", trace.start);
    for (tick, step) in trace.steps().iter().enumerate() {
        println!(
            "  {:>2} rho({},{})  {:?} -> {:?}   b {} -> {}{}",
            tick + 1,
            step.from + 1,
            step.to + 1,
            step.before,
            step.after,
            step.breaks_before,
            step.breaks_after,
            if step.breaks_after == step.breaks_before {
                "   (nothing removed)"
            } else {
                ""
            }
        );
    }
}

/// Prints the graph and the walk: every read, the node it leaves and the base
/// it appends.
fn print_sbh(trace: &SbhTrace) {
    println!(
        "{} reads   stride {}   {} nodes   {} edges   {} walk(s)",
        trace.reads().len(),
        trace.stride(),
        trace.nodes().len(),
        trace.edges().len(),
        trace.paths().len()
    );
    for (tick, edge) in trace.walk().iter().enumerate() {
        let edge = &trace.edges()[*edge];
        println!(
            "  {:>2} {:<4} {} -> {}   {:<12} next {}",
            tick + 1,
            trace.read(edge.read),
            trace.node(edge.from),
            trace.node(edge.to),
            trace.string_at(tick + 1),
            trace
                .node_at(tick + 2)
                .map_or_else(|| "-".to_owned(), |node| trace.node(node).to_owned())
        );
    }
    for (index, path) in trace.paths().iter().enumerate() {
        println!(
            "  walk {index}   {} edges   {}",
            path.len(),
            trace.string_of(path)
        );
    }
    let junctions: Vec<&str> = (0..trace.nodes().len())
        .filter(|node| trace.junctions()[*node])
        .map(|node| trace.node(node))
        .collect();
    println!(
        "\n  {} run(s)   junction(s) [{}]   {} bubble(s)",
        trace.contigs(),
        if junctions.is_empty() {
            "none".to_owned()
        } else {
            junctions.join(" ")
        },
        trace.bubble_count()
    );
    for (index, run) in trace.unitigs().iter().enumerate() {
        let reads: Vec<&str> = run.iter().map(|edge| trace.read(*edge)).collect();
        let first = trace.edges()[run[0]];
        let last = trace.edges()[*run.last().unwrap()];
        let bubble = trace
            .bubbles()
            .iter()
            .position(|bubble| bubble.sides.contains(&index));
        println!(
            "  run {}   {:<22} {} -> {}   {}{}",
            index + 1,
            reads.join(" "),
            trace.node(first.from),
            trace.node(last.to),
            trace.string_of(run),
            match bubble {
                Some(side) => format!("   bubble {}", side + 1),
                None => String::new(),
            }
        );
    }
}

/// Prints the classes, the four that repeat, and one comma-free set.
/// The six frames, one row of codons each, and the longest stretch.
fn print_frames(trace: &FramesTrace) {
    println!("forward  {}   {} bases", trace.forward(), trace.bases());
    println!("reverse  {}", trace.reverse());
    for index in 0..frames::FRAMES {
        let frame = trace.frame(index);
        println!();
        println!(
            "  {}  {:?}  offset {}",
            frame.label(),
            frame.strand,
            frame.offset
        );
        let words: Vec<String> = frame.codons.iter().map(|codon| codon.rna()).collect();
        println!("     {}", words.join(" "));
        let acids: String = frame
            .codons
            .iter()
            .map(|codon| codon.amino().code())
            .collect();
        println!("     {acids}");
        match frame.orf {
            Some(orf) => println!(
                "     orf codons {}-{}: {} aa, {}",
                orf.first + 1,
                orf.last + 1,
                orf.acids(),
                if orf.closed() {
                    "closed by a stop"
                } else {
                    "open to the end"
                }
            ),
            None => println!("     no ATG, no stretch"),
        }
    }
    println!();
    match trace.longest() {
        Some((index, orf)) => println!(
            "longest  {}  {} aa  (codons {}-{})",
            trace.frame(index).label(),
            orf.acids(),
            orf.first + 1,
            orf.last + 1
        ),
        None => println!("longest  none"),
    }
}

fn print_magic() {
    let classes = cyclic_classes();
    println!(
        "{} triplets   {} classes of 3 shifts   {} self-looping   bound {}",
        TRIPLETS,
        classes.len(),
        self_looping().len(),
        upper_bound()
    );
    let loners: Vec<String> = self_looping().iter().map(|codon| codon.rna()).collect();
    println!("self-looping  {}", loners.join(" "));
    println!();
    println!("   #  shifts              reads as");
    for (index, class) in classes.iter().enumerate() {
        let words: Vec<String> = class.iter().map(|codon| codon.rna()).collect();
        let acids: Vec<&str> =
            class.iter().map(|codon| codon.amino().triplet()).collect();
        println!(
            "  {:>2}   {:<18}  {}",
            index + 1,
            words.join(" "),
            acids.join(" ")
        );
    }
    let set = comma_free();
    println!();
    println!(
        "comma-free set   {} codons   {} of them sense",
        set.len(),
        set.iter().filter(|codon| !codon.amino().is_stop()).count()
    );
    for chunk in set.chunks(10) {
        let words: Vec<String> = chunk.iter().map(|codon| codon.rna()).collect();
        println!("  {}", words.join(" "));
    }
    println!(
        "  verified: {}",
        if is_comma_free(&set) {
            "no pair spells a third across the seam"
        } else {
            "COLLISION"
        }
    );
}

/// Prints the walk over the combinations, then the table of the best one.
fn print_dotplot(trace: &DotTrace, pairs: bool) {
    println!(
        "k={}  {} x {} = {} cells",
        trace.k(),
        trace.query().len(),
        trace.target().len(),
        trace.cells()
    );
    println!(
        "{} seeds in {} runs, {} survive the {}-base floor, {} pairs",
        trace.seeds().len(),
        trace.runs().len(),
        trace.kept().len(),
        helixplay_core::dotplot::MIN_SPAN,
        trace.hsps().len()
    );
    let line = |hsp: &Hsp| {
        format!(
            "diagonal {:+} rows {}-{}  {}/{} bases, {} mismatches, score {}",
            hsp.diagonal,
            hsp.from + 1,
            hsp.to + 1,
            hsp.matches,
            hsp.len(),
            hsp.mismatches,
            hsp.score()
        )
    };
    if pairs {
        for (index, hsp) in trace.hsps().iter().enumerate() {
            let mark = if index == trace.best() { "*" } else { " " };
            println!(" {mark} {}", line(hsp));
        }
    } else {
        println!("best  {}", line(&trace.hsps()[trace.best()]));
    }
    let mut header = String::from("     ");
    for base in trace.target() {
        header.push(' ');
        header.push(*base as char);
    }
    println!("{header}");
    for (row, base) in trace.query().iter().enumerate() {
        let mut text = format!("  {}  ", *base as char);
        for column in 0..trace.target().len() {
            let pair = trace
                .hsps()
                .iter()
                .enumerate()
                .filter(|(index, _)| pairs || *index == trace.best())
                .find_map(|(_, hsp)| match trace.hsp_cell(hsp, row) {
                    Some((at, agree)) if at == column => Some(agree),
                    _ => None,
                });
            let kept = trace.kept().iter().any(|index| {
                let run = trace.runs()[*index];
                run.rows(trace.k()).contains(&row) && run.column(row) == column as isize
            });
            text.push(' ');
            text.push(match (pair, trace.is_seed(row, column)) {
                (Some(true), _) => '+',
                (Some(false), _) => 'x',
                (None, true) if kept => '#',
                (None, true) => '.',
                (None, false) => ' ',
            });
        }
        println!("{text}");
    }
}

/// Prints the waves, the heads they end on, and the path they imply.
fn print_fitch(example: &'static FitchExample, steps: bool) {
    let trace = fitch_trace(example);
    println!("example   {}  {}", example.id, example.en);
    println!("question  {}", example.question);
    println!("columns   {}", trace.columns());
    let set = |letters: &[u8]| -> String {
        let body: Vec<String> = letters
            .iter()
            .map(|byte| (*byte as char).to_string())
            .collect();
        format!("{{{}}}", body.join(","))
    };
    if steps {
        for index in 0..trace.columns() {
            let symbols = trace.symbols(index);
            let row: String = symbols.iter().map(|byte| *byte as char).collect();
            let column = trace.column(index);
            let node = |slot: usize| -> String {
                if slot < FITCH_LEAVES {
                    (symbols[slot] as char).to_string()
                } else {
                    set(&column.sets[slot])
                }
            };
            println!(
                "  {:>2} {row}  left {:<9} right {:<9} root {:<9} cost {}",
                index + 1,
                node(4),
                node(5),
                node(FITCH_ROOT),
                column.cost
            );
            let letters: Vec<String> = (0..FITCH_NODES)
                .map(|slot| match column.fixed[slot] {
                    Some(letter) => (letter as char).to_string(),
                    None => "?".to_owned(),
                })
                .collect();
            println!("     picked {}", letters.join(" "));
        }
    }
    println!("cost      {}", trace.total());
    println!("counting  {}", trace.naive_total());
}

fn print_hmm(example: &'static HmmExample, steps: bool) {
    let trace = hmm_trace(example);
    println!("example   {}  {}", example.id, example.en);
    println!("question  {}", example.question);
    println!("columns   {}", trace.columns());
    if steps {
        for column in 0..trace.columns() {
            let symbol = example.symbols[column] as char;
            println!(
                "  {:>2} {symbol}  {:>7.3} {:>7.3}  -> {:<6} from {}",
                column + 1,
                trace.delta(column, 0).unwrap(),
                trace.delta(column, 1).unwrap(),
                example.names[trace.best(column)],
                example.names[trace.from(column, trace.best(column))]
            );
        }
    }
    let decoded: String = trace
        .path()
        .iter()
        .map(|state| example.names[*state].chars().next().unwrap())
        .collect();
    println!("decoded   {decoded}");
    println!("score     {:.3}", trace.score());
}

/// Prints the tail of the score distribution and the E-value of the match.
fn print_evalue(tail: &Tail, steps: bool) {
    let params = tail.params();
    let (matches, mismatches) = params.tally();
    println!(
        "search    query {} bp x library {:.2e} bp = {:.2e}",
        params.query,
        params.database,
        params.search_space()
    );
    println!(
        "aligned   {} bp, {matches} match {mismatches} mismatch, score {:.0}",
        params.aligned,
        tail.score()
    );
    println!(
        "scores    lambda {:.3}  K {:.3}  cut {:.0e}",
        params.scores.lambda, params.scores.kappa, SIGNIFICANT
    );
    if steps {
        for column in 0..tail.columns() {
            println!(
                "  {:>2} score {:>2.0}  E {:.3e}",
                column + 1,
                evalue_score_at(column),
                tail.hits()[column]
            );
        }
    }
    println!("E(score)  {:.3e}", tail.observed());
    println!(
        "needed    {}  ({})",
        tail.needed(),
        if tail.passes() { "clears" } else { "short" }
    );
}

fn print_wave(trace: &WaveTrace, steps: bool) {
    let (m, n) = (trace.query().len() as u32, trace.target().len() as u32);
    println!(
        "{} ({m} x {n}) distance {}, {} points of {} cells",
        std::str::from_utf8(trace.query()).unwrap_or("?"),
        trace.distance(),
        trace.points(trace.distance()),
        trace.cells()
    );
    for wave in trace.waves() {
        let heads: Vec<String> = wave
            .heads
            .iter()
            .map(|head| format!("k{:+}({}, {})", head.k, head.x, head.y))
            .collect();
        let far = wave
            .heads
            .iter()
            .max_by_key(|head| head.x + head.y)
            .expect("a wave always has a head");
        let line = if steps || wave.d == trace.distance() {
            heads.join(" ")
        } else {
            format!("{} heads", wave.heads.len())
        };
        println!(
            "  d={}  {} far ({}, {})  {line}",
            wave.d,
            format_args!("{:>2}", wave.heads.len()),
            far.x,
            far.y
        );
    }
    print!("  path ");
    for segment in trace.path() {
        let mark = match segment.kind {
            WaveMove::Snake => format!("={}", segment.len()),
            WaveMove::Substitute => "x".to_owned(),
            WaveMove::Delete => "D".to_owned(),
            WaveMove::Insert => "I".to_owned(),
        };
        print!("{mark} ");
    }
    println!();
}

/// Prints both passes over the blocks and the chains they leave.
fn print_chain(trace: &ChainTrace, steps: bool) {
    let letter = |index: usize| (b'A' + index as u8) as char;
    println!(
        "{} blocks on a {} x {} grid",
        trace.blocks().len(),
        CHAIN_GRID,
        CHAIN_GRID
    );
    for (index, block) in trace.blocks().iter().enumerate() {
        println!(
            "  {}  q {:>3}-{:<3} t {:>3}-{:<3}  {:>3} bases",
            letter(index),
            block.q0,
            block.q1,
            block.t0,
            block.t1,
            block.len()
        );
    }
    println!();
    println!("greedy pass, highest score first");
    let mut running = 0;
    for join in trace.joins() {
        let score = trace.block(join.block).score();
        if join.taken {
            running += score - join.cost as i32;
            println!(
                "  {}  take   {:>3} bases, gap {:>3}  running {running:+}",
                letter(join.block),
                score,
                join.cost
            );
        } else {
            println!("  {}  skip   cannot follow the tail", letter(join.block));
        }
    }
    println!();
    println!("chain pass, target order");
    for step in trace.steps() {
        let via = step.pred.map_or_else(
            || "alone".to_owned(),
            |pred| format!("via {}", letter(pred)),
        );
        println!(
            "  {}  {:>3} bases, gap {:>3}  total {:>+}  ({via})",
            letter(step.block),
            trace.block(step.block).score(),
            step.cost,
            step.total
        );
        if steps {
            let list: Vec<String> = step
                .candidates
                .iter()
                .map(|candidate| {
                    format!("{}{:+}", letter(candidate.pred), candidate.total)
                })
                .collect();
            if !list.is_empty() {
                println!("     candidates  {}", list.join("  "));
            }
        }
    }
    println!();
    let line = |name: &str, chain: &helixplay_core::chain::Chain| {
        let blocks: Vec<String> = chain
            .blocks
            .iter()
            .map(|index| letter(*index).to_string())
            .collect();
        println!(
            "  {name:<7} {:<12} gross {:>3}  gaps {:>3}  net {:>+}",
            blocks.join(" "),
            chain.gross,
            chain.cost,
            chain.net
        );
    };
    line("best", trace.best_chain());
    line("greedy", trace.greedy_chain());
    line("second", trace.second_chain());
}

fn print_motif(trace: &MotifTrace, steps: bool) {
    let best = trace.best();
    let starts: Vec<String> = trace.starts(best).iter().map(usize::to_string).collect();
    let consensus = String::from_utf8_lossy(&trace.consensus(best)).to_string();
    println!(
        "{} sequences   length {}   windows {}   combinations {}",
        trace.rows().len(),
        trace.length(),
        trace.windows(),
        trace.count()
    );
    for (row, sequence) in trace.rows().iter().enumerate() {
        println!("  s{}  {}", row + 1, String::from_utf8_lossy(sequence));
    }
    println!(
        "best   starts {}   score {}/{}   consensus {consensus}",
        starts.join(" "),
        trace.best_score(),
        trace.rows().len() * trace.length()
    );
    let profile = trace.profile(best);
    println!();
    println!(
        "  base  {}",
        (1..=trace.length())
            .map(|slot| format!("{slot:>4}"))
            .collect::<String>()
    );
    for (slot, base) in MOTIF_BASES.iter().enumerate() {
        let counts: String = profile
            .iter()
            .map(|column| format!("{:>4}", column[slot]))
            .collect();
        println!("  {}     {counts}", *base as char);
    }
    let maxima: String = profile
        .iter()
        .map(|column| format!("{:>4}", column.iter().copied().max().unwrap_or(0)))
        .collect();
    println!("  max   {maxima}   = {}", trace.best_score());
    if steps {
        println!();
        println!("   #  starts        score  consensus");
        for index in 0..trace.count() {
            let starts: Vec<String> =
                trace.starts(index).iter().map(usize::to_string).collect();
            println!(
                "  {index:>3}  {:<12} {:>5}  {}",
                starts.join(" "),
                trace.score(index),
                String::from_utf8_lossy(&trace.consensus(index))
            );
        }
    }
}

/// Prints the search as it ran: each placement, each cut, each step back.
fn print_digest(trace: &DigestTrace) {
    println!(
        "strand {}   {} fragments   {} sites",
        trace.width,
        trace.fragments.len(),
        trace.site_count()
    );
    for (tick, step) in trace.steps().iter().enumerate() {
        let action = match step.kind {
            StepKind::Place => "place",
            StepKind::Prune => "prune",
            StepKind::Accept => "ACCEPT",
            StepKind::Undo => "undo",
        };
        let at = step.at.map_or_else(|| "-".to_owned(), |at| at.to_string());
        let unpaid = step.unpaid.map_or_else(String::new, |unpaid| {
            format!(" (missing {})", unpaid.distance)
        });
        println!(
            "  {:>2} {:<6} at {:<3} sites {:?} left {}{unpaid}",
            tick + 1,
            action,
            at,
            step.points,
            step.remaining.len()
        );
    }
    for solution in trace.solutions() {
        println!("  answer {:?}   fragments {:?}", solution, {
            let mut measured = Vec::new();
            for (index, left) in solution.iter().enumerate() {
                for right in &solution[index + 1..] {
                    measured.push(right - left);
                }
            }
            measured.sort_unstable();
            measured
        });
    }
}

/// Prints the fold as a dot-bracket line, then optionally every cell's branches.
fn print_taxonomy(trace: &TaxTrace, steps: bool) {
    println!(
        "nodes    {} kept, {} leaves, {} forks",
        trace.kept_count(),
        trace.leaves().len(),
        trace.forks().len()
    );
    println!("climb    {} steps", trace.climb_len());
    let climb: Vec<&str> = trace
        .climb()
        .iter()
        .map(|id| trace.node(*id).name)
        .collect();
    println!("         {}", climb.join(" < "));
    for (index, join) in trace.joins().iter().enumerate() {
        println!(
            "join {index}   {} meets at {} ({} nodes)",
            trace.node(join.leaf).name,
            trace.node(join.merge).name,
            join.path.len()
        );
    }
    for (index, chain) in trace.chains().iter().enumerate() {
        let ranks: Vec<&str> = chain.iter().map(|id| trace.node(*id).rank).collect();
        println!(
            "chain {index}  {} nodes: {}",
            chain.len(),
            ranks.join(" > ")
        );
    }
    for (index, rank) in helixplay_core::taxonomy::CUT_RANKS.iter().enumerate() {
        let tick = trace.join_end() + index + 1;
        match trace.cut_at(tick) {
            Some((rank, nodes)) => {
                let depths: Vec<String> =
                    nodes.iter().map(|(_, depth)| depth.to_string()).collect();
                println!(
                    "cut {index}    {rank}: {} nodes at depths {}",
                    nodes.len(),
                    depths.join(", ")
                );
            }
            None => println!("cut {index}    {rank}: no nodes"),
        }
    }
    println!("timeline {} ticks", trace.timeline_len());
    if !steps {
        return;
    }
    for tick in 0..trace.timeline_len() {
        let screen = trace.on_screen_at(tick);
        let focus = trace
            .focus_at(tick)
            .map(|id| format!("{} ({})", trace.node(id).name, trace.node(id).rank))
            .unwrap_or_else(|| "-".to_owned());
        println!(
            "{tick:>3}  {:>2} nodes  {}/{} paths  {}/{} pruned  depth {}  {focus}",
            screen.count(),
            trace.paths_at(tick),
            trace.leaves().len(),
            trace.pruned_at(tick),
            trace.chains().len(),
            screen.max_depth()
        );
    }
}

fn print_cluster(trace: &ClusterTrace) {
    println!(
        "k={}  {} points  {} ticks  {} assignments  {} iterations  error {:.2}  converged {}",
        trace.k(),
        trace.points().len(),
        trace.timeline_len(),
        trace.assignments(),
        trace.iterations(),
        trace.state_at(usize::MAX).distortion,
        trace.converged()
    );
    for (tick, step) in trace.steps().iter().enumerate() {
        let sizes: Vec<String> = step.sizes().iter().map(usize::to_string).collect();
        let centers: Vec<String> = step
            .centers
            .iter()
            .map(|point| format!("({:.2},{:.2})", point.x, point.y))
            .collect();
        println!(
            "  {:>2}  {:<8}  moved {:>2}  error {:>6.2}  sizes {}  centres {}",
            tick,
            match step.action {
                Action::Seed => "seed",
                Action::Assign => "assign",
                Action::Recenter => "recentre",
            },
            step.moved,
            step.distortion,
            sizes.join(":"),
            centers.join(" ")
        );
    }
}

fn print_matrix(trace: &MatrixTrace, table: &Substitution, steps: bool) {
    let mut top = String::new();
    let mut bottom = String::new();
    let mut marks = String::new();
    for lookup in &trace.lookups {
        top.push(lookup.a.map_or('-', |acid| acid.code()));
        top.push(' ');
        bottom.push(lookup.b.map_or('-', |acid| acid.code()));
        bottom.push(' ');
        marks.push(match lookup.verdict {
            Verdict::Same => '=',
            Verdict::Conservative => ':',
            Verdict::Radical => 'x',
            Verdict::Gap => ' ',
        });
        marks.push(' ');
    }
    println!(
        "table {}   {} columns, total {}, flat {}",
        table.name.1,
        trace.lookups.len(),
        trace.total,
        trace.naive
    );
    println!("  A {top}");
    println!("    {marks}");
    println!("  B {bottom}");
    if !steps {
        return;
    }
    for (index, lookup) in trace.lookups.iter().enumerate() {
        println!(
            "  {:>2}  {}/{}  row {:>2} col {:>2}  {:+}  {:?}  running {}",
            index + 1,
            lookup.a.map_or('-', |acid| acid.code()),
            lookup.b.map_or('-', |acid| acid.code()),
            lookup.row,
            lookup.col,
            lookup.score,
            lookup.verdict,
            lookup.running
        );
    }
}

fn print_rna(trace: &RnaTrace, steps: bool) {
    println!(
        "{} bases   {} / {}   total {}   {} cells + {} traceback steps",
        trace.len(),
        trace.scoring.objective.label(),
        trace.scoring.rule.label(),
        trace.total(),
        trace.steps.len(),
        trace.trace.len()
    );
    println!("sequence  {}", trace.bases.iter().collect::<String>());
    let pairs = trace.revealed_pairs(trace.timeline_len() - 1);
    let bracket: String = (0..trace.len())
        .map(|position| {
            if pairs.iter().any(|(left, _)| *left == position) {
                '('
            } else if pairs.iter().any(|(_, right)| *right == position) {
                ')'
            } else {
                '.'
            }
        })
        .collect();
    println!("fold      {bracket}");
    println!(
        "pairs     {}",
        pairs
            .iter()
            .map(|(left, right)| format!("{left}-{right}"))
            .collect::<Vec<_>>()
            .join(" ")
    );
    if steps {
        for step in &trace.steps {
            let branches = step
                .candidates
                .iter()
                .map(|candidate| match candidate.choice {
                    RnaMove::Skip => format!("skip={}", candidate.value),
                    RnaMove::Pair(k) => format!("k{k}={}", candidate.value),
                })
                .collect::<Vec<_>>()
                .join("  ");
            println!("  E({},{}) = {:<2}  {branches}", step.i, step.j, step.best);
        }
    }
    for step in &trace.trace {
        match *step {
            TraceStep::Paired(left, right) => println!(
                "  pair {} ({}) - {} ({})",
                left, trace.bases[left], right, trace.bases[right]
            ),
            TraceStep::Unpaired(index) => {
                println!("  free {} ({})", index, trace.bases[index]);
            }
        }
    }
}

/// Prints every join with the Q value that won and the two limbs it handed out.
fn print_nj(trace: &NjTrace) {
    println!(
        "{} taxa   model {:?}   deepest leaf {:.3}",
        trace.leaves.len(),
        trace.model,
        trace.max_depth
    );
    for (index, step) in trace.steps.iter().enumerate() {
        println!(
            "join {}  {:<12} + {:<12} d={:.3}  q={:+.3}  limbs {:.3} / {:.3}",
            index + 1,
            trace.leaves[trace.descendants(step.left)[0]],
            trace.leaves[trace.descendants(step.right)[0]],
            step.distance,
            step.q,
            step.left_limb,
            step.right_limb
        );
    }
    for leaf in 0..trace.leaves.len() {
        println!(
            "  {:<12} depth {:.3}",
            trace.leaves[leaf], trace.nodes[leaf].depth
        );
    }
}

/// Prints the index, then one line per window: the k-mer and where it landed.
fn print_kmer(trace: &KmerTrace) {
    println!(
        "k={}  {} windows, {} exact hits, {} seeds, index of {} distinct k-mers",
        trace.k,
        trace.window_count(),
        trace.hits(),
        trace.seed_count(),
        trace.index.len()
    );
    println!(
        "tolerance {} substitution(s), {} lookups per window: {} lookups for {} cells",
        trace.mismatches,
        trace.lookups_per_window(),
        trace.lookups(),
        trace.cells()
    );
    println!("target  {}", trace.target.text());
    println!("query   {}", trace.query.text());
    for probe in &trace.probes {
        let list = |positions: &[usize]| {
            if positions.is_empty() {
                "-".to_owned()
            } else {
                positions
                    .iter()
                    .map(|at| at.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            }
        };
        let near = if trace.mismatches > 0 {
            format!("  near {}", list(&probe.near))
        } else {
            String::new()
        };
        println!(
            "  {:>2}  {:<8} exact {:<6}{near}",
            probe.at + 1,
            probe.kmer,
            list(&probe.hits)
        );
    }
}

/// Prints the merged block, one merge per line, then the conserved columns.
fn print_msa(trace: &MsaTrace) {
    println!(
        "{} sequences, {} merges, {} columns, {} conserved",
        trace.names.len(),
        trace.steps.len(),
        trace.columns,
        trace.conserved_count()
    );
    let width = trace
        .names
        .iter()
        .map(|name| name.chars().count())
        .max()
        .unwrap_or(0)
        + 2;
    for (name, row) in trace.names.iter().zip(&trace.rows) {
        println!("{:<width$}{row}", name);
    }
    let marks: String = trace
        .conserved
        .iter()
        .map(|same| if *same { '*' } else { '.' })
        .collect();
    println!("{:<width$}{marks}", "same");
    for (index, step) in trace.steps.iter().enumerate() {
        let block = |members: &[usize]| {
            members
                .iter()
                .map(|seq| trace.names[*seq].as_str())
                .collect::<Vec<_>>()
                .join("+")
        };
        println!(
            "merge {}  {} vs {}  score {:>3}  width {}",
            index + 1,
            block(&step.left),
            block(&step.right),
            step.score,
            step.width()
        );
    }
}

/// Prints the coin-change line, with the greedy answer next to the optimum.
fn print_change(trace: &CoinTrace, steps: bool) {
    let coins = trace
        .denominations
        .iter()
        .map(|coin| coin.to_string())
        .collect::<Vec<_>>()
        .join(" ");
    println!("coins {coins}   target {}", trace.target);
    let width = trace.target.to_string().len().max(2) + 1;

    print!("{:<8}", "amount");
    for amount in 0..=trace.target {
        print!("{amount:>width$}");
    }
    println!();
    print!("{:<8}", "fewest");
    for amount in 0..=trace.target {
        match trace.best_of(amount) {
            Some(count) => print!("{count:>width$}"),
            None => print!("{:>width$}", "-"),
        }
    }
    println!();
    print!("{:<8}", "coin");
    for amount in 0..=trace.target {
        let coin = trace.choice.get(amount as usize).copied().unwrap_or(0);
        if coin == 0 {
            print!("{:>width$}", "-");
        } else {
            print!("{coin:>width$}");
        }
    }
    println!();

    println!();
    println!(
        "{:<8}{:<12}{} coins",
        "path",
        coin_list(&trace.path),
        trace.path.len()
    );
    let greedy = match trace.greedy_count() {
        Some(count) => format!(
            "{:<12}{count} coins   {}",
            coin_list(&trace.greedy),
            if count as usize == trace.path.len() {
                "same"
            } else {
                "worse"
            }
        ),
        None => "no way to pay".to_owned(),
    };
    println!("{:<8}{greedy}", "greedy");

    if steps {
        println!();
        for (index, step) in trace.steps.iter().enumerate() {
            let options = step
                .candidates
                .iter()
                .map(|(coin, count)| format!("{coin}+{}=({count})", count - 1))
                .collect::<Vec<_>>()
                .join("  ");
            let best = if step.best == u32::MAX {
                "-".to_owned()
            } else {
                step.best.to_string()
            };
            let picked = if step.coin == 0 {
                "-".to_owned()
            } else {
                step.coin.to_string()
            };
            println!(
                "{index:>4}  amount {:>3}  [{options}] = {best}  coin {picked}",
                step.amount
            );
        }
    }
}

/// Prints the tourist grid with both routes, so the greedy loss is visible.
fn print_tour(trace: &TourTrace, steps: bool) {
    println!(
        "grid {}x{}   best {}   greedy {}",
        trace.rows, trace.cols, trace.best_score, trace.greedy_score
    );
    let width = trace
        .steps
        .iter()
        .map(|step| step.value.to_string().len())
        .max()
        .unwrap_or(1)
        .max(2)
        + 1;

    println!();
    print!("{:>6}", "");
    for col in 0..trace.cols {
        print!("{col:>width$}");
    }
    println!("   scores");
    for row in 0..trace.rows {
        print!("{row:>6}");
        for col in 0..trace.cols {
            print!("{:>width$}", trace.value(row, col));
        }
        println!();
    }

    print!("{:>6}", "");
    for col in 0..trace.cols {
        print!("{col:>width$}");
    }
    println!("   came from");
    for row in 0..trace.rows {
        print!("{row:>6}");
        for col in 0..trace.cols {
            let mark = match trace.from_of(row, col) {
                TourFrom::Start => "S",
                TourFrom::Up => "^",
                TourFrom::Left => "<",
            };
            print!("{mark:>width$}");
        }
        println!();
    }

    println!();
    println!("east rows");
    for row in 0..trace.rows {
        let weights = (0..trace.cols.saturating_sub(1))
            .map(|col| trace.east[row * (trace.cols - 1) + col].to_string())
            .collect::<Vec<_>>()
            .join(" ");
        println!("  {row}: {weights}");
    }
    println!("south rows");
    for row in 0..trace.rows.saturating_sub(1) {
        let weights = (0..trace.cols)
            .map(|col| trace.south[row * trace.cols + col].to_string())
            .collect::<Vec<_>>()
            .join(" ");
        println!("  {row}: {weights}");
    }

    println!();
    println!(
        "{:<8}{}   {}",
        "best",
        route_text(&trace.route()),
        trace.best_score
    );
    println!(
        "{:<8}{}   {}",
        "greedy",
        route_text(&trace.greedy),
        trace.greedy_score
    );

    if steps {
        println!();
        for (index, step) in trace.steps.iter().enumerate() {
            let up = step
                .up
                .map_or_else(|| "-".to_owned(), |value| value.to_string());
            let left = step
                .left
                .map_or_else(|| "-".to_owned(), |value| value.to_string());
            println!(
                "{index:>4}  ({},{}) = {:<4} from {:?}  [up {up}  left {left}]",
                step.row, step.col, step.value, step.from
            );
        }
    }
}

fn coin_list(coins: &[u32]) -> String {
    if coins.is_empty() {
        return "-".to_owned();
    }
    coins
        .iter()
        .map(|coin| coin.to_string())
        .collect::<Vec<_>>()
        .join("+")
}

fn route_text(route: &[(usize, usize)]) -> String {
    route
        .iter()
        .map(|(row, col)| format!("({row},{col})"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Both models over one cDNA and its gene: the contrast is the lesson.
fn print_splice(entry: &'static helixplay_core::splice::Example, steps: bool) {
    println!("example   {}  {}", entry.id, entry.en);
    println!("question  {}", entry.question);
    for site in &splice_trace(entry, SpliceModel::Splice).sites {
        println!(
            "site      GT at {}  AG at {}  span {}  skipped {}",
            site.start,
            site.end,
            site.span(),
            site.skipped()
        );
    }
    for model in [SpliceModel::Plain, SpliceModel::Splice] {
        let trace = splice_trace(entry, model);
        println!(
            "{:<7} score {}  matches {}  covered {}/{}  jumps {}  skipped {}",
            model.tag(),
            trace.best_score,
            trace.stats.matches,
            trace.stats.covered,
            trace.cdna.len(),
            trace.stats.jumps,
            trace.stats.skipped
        );
        let row = |line: usize| -> String {
            trace
                .columns
                .iter()
                .map(|column| {
                    if column.is_jump() {
                        '~'
                    } else if line == 0 {
                        column.cdna_char()
                    } else {
                        column.genome_char()
                    }
                })
                .collect()
        };
        println!("  cdna    {}", row(0));
        println!("  genome  {}", row(1));
        if steps {
            for step in &trace.steps {
                let from = match step.from {
                    SpliceMove::Border => "border".to_owned(),
                    SpliceMove::Zero => "zero".to_owned(),
                    SpliceMove::Diag => "diag".to_owned(),
                    SpliceMove::Up => "up".to_owned(),
                    SpliceMove::Left => "left".to_owned(),
                    SpliceMove::Jump(start) => format!("jump@{start}"),
                };
                let jump = match step.jump {
                    Some((start, value)) => format!("  jump {start}->{value}"),
                    None => String::new(),
                };
                println!(
                    "  D[{:>2}][{:>2}] = {:>3}  {:<8} diag {:>3} up {:>3} left {:>3}{jump}",
                    step.row, step.col, step.value, from, step.diag, step.up, step.left
                );
            }
        }
    }
}

fn print_alignment(trace: &AlignTrace, steps: bool, cost: bool) {
    let headline = if cost {
        format!("edit distance {}", trace.best_cost())
    } else {
        format!("score {}", trace.best_score)
    };
    let model = if trace.gaps.is_affine() {
        " affine"
    } else {
        ""
    };
    println!(
        "{} vs {}   {}{model}   {headline}   identity {:.1}%",
        trace.a.name(),
        trace.b.name(),
        trace.mode.tag(),
        trace.stats.identity() * 100.0
    );
    if cost {
        let (substitutions, deletions, insertions) = trace.edit_ops();
        println!(
            "substitutions {substitutions}  deletions {deletions}  insertions {insertions}"
        );
    }
    println!(
        "matches {}  mismatches {}  gaps {}  columns {}",
        trace.stats.matches,
        trace.stats.mismatches,
        trace.stats.gaps,
        trace.stats.columns
    );
    if trace.gaps.is_affine() {
        println!("gap runs {}", trace.stats.gap_runs);
    }

    let width = trace
        .steps
        .iter()
        .map(|step| step.value.to_string().len())
        .max()
        .unwrap_or(1)
        .max(2);
    print!("{:>width$}", "", width = width + 2);
    for col in 0..trace.cols {
        if col == 0 {
            print!("{:>width$}", "-", width = width + 1);
        } else {
            print!(
                "{:>width$}",
                trace.b.residue(col - 1) as char,
                width = width + 1
            );
        }
    }
    println!();
    for row in 0..trace.rows {
        let label = if row == 0 {
            '-'
        } else {
            trace.a.residue(row - 1) as char
        };
        print!("{label:>width$} ", width = width);
        for col in 0..trace.cols {
            let value = if cost {
                trace.cost(row, col)
            } else {
                trace.value(row, col)
            };
            let mark = if (row, col) == trace.best_cell {
                '*'
            } else {
                ' '
            };
            print!("{value:>width$}{mark}", width = width + 1);
        }
        println!();
    }

    let (top, bottom) = trace.rows_text();
    let bar: String = trace
        .columns
        .iter()
        .map(|column| if column.is_match() { '|' } else { ' ' })
        .collect();
    println!();
    println!("{top}");
    println!("{bar}");
    println!("{bottom}");

    println!();
    print!("path ");
    for (row, col) in &trace.path {
        print!("({row},{col}) ");
    }
    println!();

    if steps {
        println!();
        for (index, step) in trace.steps.iter().enumerate() {
            let candidates = step
                .candidates
                .map(|values| {
                    format!("diag {} up {} left {}", values[0], values[1], values[2])
                })
                .unwrap_or_else(|| "border".to_owned());
            println!(
                "{index:>4}  ({},{}) = {:<4} from {:?}  [{candidates}]",
                step.row, step.col, step.value, step.from
            );
        }
    }
}

fn print_tree(trace: &TreeTrace) {
    println!(
        "{} taxa   model {}   merges {}",
        trace.leaves.len(),
        trace.model.tag(),
        trace.steps.len()
    );
    let width = 7;
    print!("{:<10}", "");
    for leaf in &trace.leaves {
        print!("{leaf:>width$}");
    }
    println!();
    for (row, leaf) in trace.leaves.iter().enumerate() {
        print!("{leaf:<10}");
        for col in 0..trace.leaves.len() {
            let value = trace.initial[row * trace.leaves.len() + col];
            print!("{value:>width$.3}");
        }
        println!();
    }

    println!();
    for (index, step) in trace.steps.iter().enumerate() {
        println!(
            "merge {index:>2}  {:<28} d={:.4}  h={:.4}  size {}",
            format!("{}+{}", name(trace, step.left), name(trace, step.right)),
            step.distance,
            step.height,
            trace.nodes[step.node].size
        );
    }
}

fn name(trace: &TreeTrace, node: usize) -> String {
    trace
        .descendants(node)
        .iter()
        .map(|index| trace.leaves[*index].as_str())
        .collect::<Vec<_>>()
        .join("+")
}

fn print_poa(trace: &PoaTrace, steps: bool) {
    let input = &trace.initial;
    println!(
        "query {} into a graph of {} sequence(s)",
        trace.query, trace.settled
    );
    println!(
        "  in    {} nodes, {} edges",
        input.node_count(),
        input.edges().len()
    );
    let letters: String = trace
        .topo
        .iter()
        .map(|node| input.base(*node).unwrap_or(b'-') as char)
        .collect();
    println!("  cols  {letters}");
    let last = trace.rows - 1;
    println!(
        "  best  {}   ties {}   end {} ({})",
        trace.value(last, trace.column[trace.end]),
        trace.optimal,
        trace.end,
        input.base(trace.end).map_or('-', char::from)
    );

    if steps {
        let names = ["align", "skip-base", "skip-node"];
        for cell in &trace.cells {
            let base = input.base(cell.node).unwrap_or(b'-') as char;
            let shown: Vec<String> = cell
                .candidates
                .iter()
                .flatten()
                .map(|candidate| {
                    format!("{}={}", names[candidate.step as usize], candidate.value)
                })
                .collect();
            println!(
                "  r{} c{} {}  {:<34} -> {}",
                cell.row,
                cell.col,
                base,
                shown.join(" "),
                names[cell.step as usize]
            );
        }
    }

    let path: String = trace
        .path
        .iter()
        .map(|node| {
            node.and_then(|node| input.base(node))
                .map_or('.', char::from)
        })
        .collect();
    println!("  path  {path}");

    let moves: Vec<String> = trace
        .walk
        .iter()
        .map(|step| {
            format!(
                "({},{})->({},{}) {}",
                step.from_row,
                step.from_col,
                step.row,
                step.col,
                match step.step {
                    poa::Move::Align => "align",
                    poa::Move::GapInGraph => "skip-base",
                    poa::Move::GapInQuery => "skip-node",
                }
            )
        })
        .collect();
    println!("  walk  {} moves: {}", trace.walk.len(), moves.join("  "));

    for step in &trace.inserts {
        println!(
            "  write {} {} {}  edge {} -> {}",
            step.row + 1,
            trace.query.as_bytes()[step.row] as char,
            if step.reused { "reuse" } else { "new  " },
            step.from,
            step.node
        );
    }

    let out = trace.graphs.last().expect("a trace always has a graph");
    let edges: Vec<String> = out
        .edges()
        .iter()
        .map(|edge| format!("{}->{}({})", edge.from, edge.to, edge.seqs.count_ones()))
        .collect();
    println!(
        "  out   {} nodes, {} edges",
        out.node_count(),
        out.edges().len()
    );
    println!("  edges {}", edges.join(" "));
    println!(
        "  consensus {}  weight {}",
        trace.consensus_string(),
        trace.consensus_score
    );
    println!("  ticks {}", trace.timeline_len());
}

fn print_spectrum(trace: &Spectrum, columns: bool) {
    let params = trace.params();
    println!(
        "k {} · {} bp · {}x · {} columns",
        params.k,
        params.genome,
        params.coverage,
        trace.columns()
    );
    if columns {
        for (index, count) in trace.bins().iter().enumerate().take(trace.columns()) {
            println!("  {:>3}  {:>10}", index + 1, count);
        }
    }
    println!(
        "  kinds {}  instances {}  mean {:.1}",
        trace.kinds(),
        trace.instances(),
        trace.mean()
    );
    println!(
        "  trough {}  peak {}  tallest {}  double {}",
        trace.valley(),
        trace.peak(),
        trace.tallest(),
        trace.double_depth()
    );
    for (name, guess) in [
        ("mean", Guess::Mean),
        ("tallest", Guess::Tallest),
        ("peak", Guess::Peak),
    ] {
        println!("  {:<8} {:>12.0} bp", name, trace.genome(guess));
    }
    println!("  double depth peak: {}", trace.has_double_depth());
    println!("  axis {} columns wide", trace.columns());
}

/// The sorted square, the last column, then one search read right to left.
fn print_bwt(entry: &'static helixplay_core::bwt::Example, steps: bool) {
    let index = BwtIndex::build(entry.text);
    let search = index.search(entry.pattern);
    println!("example   {}  {}", entry.id, entry.en);
    println!("question  {}", entry.question);
    println!("rows      {}  (text plus the sentinel)", index.len());
    println!();
    for row in 0..index.len() {
        let line: String = (0..index.len())
            .map(|col| index.cell(row, col) as char)
            .collect();
        println!("  {row:>2}  {line}   {}", index.last()[row] as char);
    }
    println!();
    let rebuilt: String = index.reconstruct().iter().map(|&b| b as char).collect();
    println!("last      {}", String::from_utf8_lossy(index.last()));
    println!("rebuilt   {rebuilt}  (the column alone)");
    println!(
        "pattern   {}  ({} letters, read right to left)",
        entry.pattern,
        entry.pattern.len()
    );
    if steps {
        for (turn, step) in search.steps().iter().enumerate() {
            println!(
                "  {}. {}  band [{}, {}) -> [{}, {})  Occ {}..{}  C {}",
                turn + 1,
                step.ch as char,
                step.from.0,
                step.from.1,
                step.to.0,
                step.to.1,
                step.lo,
                step.hi,
                step.below
            );
        }
    }
    println!("hits      {:?}  ({} times)", search.hits(), search.count());
    let mut marks = vec![b' '; entry.text.len()];
    for &hit in search.hits() {
        marks[hit] = b'^';
    }
    println!("          {}", entry.text);
    println!("          {}", String::from_utf8_lossy(&marks));
}

/// The queue, every attempt, then the bars that made it, level by level.
fn print_net(entry: &'static helixplay_core::net::Example, steps: bool) {
    let trace = net_trace(entry);
    println!("example   {}  {}", entry.id, entry.en);
    println!("question  {}", entry.question);
    println!("reference {} bases", helixplay_core::net::REF);
    println!();
    println!("queue");
    for (at, chain) in trace.chains().iter().enumerate() {
        println!(
            "  {}. {:<3} {}  score {:>4}  span {}..{}  {} aligned",
            at + 1,
            chain.id,
            chain.group,
            chain.score,
            chain.t0,
            chain.t1,
            chain.aligned()
        );
    }
    if steps {
        println!();
        println!("attempts");
        for (at, step) in trace.steps().iter().enumerate() {
            let chain = trace.chain(step.chain);
            match &step.fill {
                Some(fill) => println!(
                    "  {}. {:<3} level {} of space {}  left {}  right {}  inner {}",
                    at + 1,
                    chain.id,
                    fill.level,
                    span_of(step.space),
                    span_of(step.left),
                    span_of(step.right),
                    if step.inner.is_empty() {
                        "-".to_string()
                    } else {
                        step.inner
                            .iter()
                            .map(|space| format!("{}..{}", space.t0, space.t1))
                            .collect::<Vec<_>>()
                            .join(", ")
                    }
                ),
                None => println!(
                    "  {}. {:<3} turned away: no single free space holds {}..{}",
                    at + 1,
                    chain.id,
                    chain.t0,
                    chain.t1
                ),
            }
        }
    }
    println!();
    println!("net");
    let mut fills = trace.fills_at(trace.steps().len());
    fills.sort_by_key(|fill| (fill.level, fill.t0));
    for fill in fills {
        let chain = trace.chain(fill.chain);
        let blocks: Vec<String> = fill
            .blocks
            .iter()
            .map(|block| format!("{}..{}", block.t0, block.t1))
            .collect();
        println!(
            "{}fill {:>2}..{:<2} {:<3} {} score {:<3}  {}",
            "  ".repeat(fill.level - 1),
            fill.t0,
            fill.t1,
            chain.id,
            chain.group,
            chain.score,
            blocks.join(" + ")
        );
    }
    println!();
    println!(
        "coverage  {} / {} bases   levels {}   placed {}   turned away {}",
        trace.covered_at(trace.steps().len()),
        helixplay_core::net::REF,
        trace.levels_at(trace.steps().len()),
        trace.placed_at(trace.steps().len()),
        trace.rejects_at(trace.steps().len())
    );
}

/// Prints the reads, then every round: the split handed out and the abundances
/// it turned into.
fn print_quant(entry: &'static helixplay_core::quant::Example, steps: bool) {
    let trace = quant_trace(entry);
    println!("example   {}  {}", entry.id, entry.en);
    println!("question  {}", entry.question);
    println!(
        "reads     {} in {} classes",
        trace.total(),
        trace.readings().len()
    );
    println!();
    println!("isoforms");
    for isoform in entry.isoforms {
        let path: Vec<&str> = isoform
            .exons
            .iter()
            .map(|&exon| entry.exons[exon].label)
            .collect();
        println!("  {:<2} {}", isoform.id, path.join(" "));
    }
    println!();
    println!("reads");
    for read in trace.readings() {
        let fits: Vec<&str> = read
            .fits
            .iter()
            .map(|&isoform| entry.isoforms[isoform].id)
            .collect();
        println!(
            "  {:<6} {:>12}  x{}  fits {}",
            read.label,
            read.seq,
            read.count,
            fits.join("")
        );
    }
    println!();
    println!("rounds");
    for round in 0..trace.timeline_len() {
        let state = trace.round(round);
        let theta: Vec<String> = state
            .theta
            .iter()
            .map(|value| format!("{value:.3}"))
            .collect();
        if round == 0 {
            println!("  0  start            {}", theta.join("  "));
            continue;
        }
        println!(
            "  {round}  delta {:.3}     {}",
            state.delta,
            theta.join("  ")
        );
        if steps {
            for (read, shares) in trace.readings().iter().zip(&state.share) {
                let parts: Vec<String> = read
                    .fits
                    .iter()
                    .map(|&isoform| {
                        format!("{} {:.3}", entry.isoforms[isoform].id, shares[isoform])
                    })
                    .collect();
                println!(
                    "       {:<6} x{}  {}",
                    read.label,
                    read.count,
                    parts.join("  ")
                );
            }
        }
    }
    println!();
    let naive: Vec<String> = trace
        .naive()
        .iter()
        .map(|value| format!("{value:.3}"))
        .collect();
    let last = trace.timeline_len() - 1;
    let final_theta: Vec<String> = trace
        .round(last)
        .theta
        .iter()
        .map(|value| format!("{value:.3}"))
        .collect();
    println!("even split {}", naive.join("  "));
    println!("converged  {}", final_theta.join("  "));
    println!("settled at round {}", trace.settled_at());
}

/// `12..15`, or `-` when there is no space there.
fn span_of(space: Option<helixplay_core::net::Space>) -> String {
    match space {
        Some(space) => format!("{}..{}", space.t0, space.t1),
        None => "-".to_string(),
    }
}

/// Which copy each site came from, block by block.
fn print_phase(entry: &'static helixplay_core::phase::Example) {
    let trace = phase_trace(entry);
    println!("example   {}  {}", entry.id, entry.en);
    println!("question  {}", entry.question);
    println!();
    println!("sites     {} heterozygous", entry.sites.len());
    for (index, site) in entry.sites.iter().enumerate() {
        println!(
            "  v{index:<2} {:>6}  {}/{}",
            site.pos, site.first, site.second
        );
    }
    println!();
    println!("reads");
    for (index, read) in entry.reads.iter().enumerate() {
        let bits: Vec<String> = read.bits.iter().map(u8::to_string).collect();
        let step = trace.step(index + 1);
        let joins: Vec<&str> = step
            .joins
            .iter()
            .map(|join| if join.same { "same" } else { "opp" })
            .collect();
        println!(
            "  {:<4} v{}..v{}  {:<10} {:<10} {}",
            read.id,
            read.from,
            read.to,
            bits.join(" "),
            joins.join(" "),
            if step.conflict { "CONFLICT" } else { "" }
        );
    }
    println!();
    println!("ticks");
    for tick in 0..trace.timeline_len() {
        let step = trace.step(tick);
        let who = match step.read {
            Some(index) => entry.reads[index].id,
            None => "(board)",
        };
        println!(
            "  {tick:<3} {:<8} blocks {}  conflicts {}  {}  {}",
            who,
            step.blocks,
            step.conflicts,
            trace.haplotype(tick, 0),
            trace.haplotype(tick, 1)
        );
    }
    let last = trace.timeline_len() - 1;
    let step = trace.step(last);
    let mut blocks = Vec::new();
    for block in 0..step.blocks {
        if let Some((from, to)) = step.range(block) {
            blocks.push(format!("v{from}..v{to} ({} sites)", step.width(block)));
        }
    }
    println!();
    println!("blocks    {}", blocks.join("   "));
    println!("conflicts {}", step.conflicts);
}

/// What the site believes, read by read, and what a vote would have said.
fn print_phred(entry: &'static helixplay_core::phred::Example) {
    let trace = phred_trace(entry);
    let focal = &entry.sites[entry.focal];
    println!("example   {}  {}", entry.id, entry.en);
    println!("question  {}", entry.question);
    println!("          {}", entry.question_en);
    println!();
    println!(
        "sites     {}, disputed s{} at {} (reference {})",
        entry.sites.len(),
        entry.focal,
        focal.pos,
        focal.reference
    );
    for (index, site) in entry.sites.iter().enumerate() {
        println!(
            "  s{index} {:>6}  {}{}",
            site.pos,
            site.reference,
            if index == entry.focal {
                "   <- disputed"
            } else {
                ""
            }
        );
    }
    println!();
    println!("reads");
    for read in entry.reads {
        let calls: Vec<String> = read
            .calls
            .iter()
            .map(|call| format!("{}{}", call.base, call.q))
            .collect();
        println!(
            "  {:<4} {}..{}  {}",
            read.id,
            read.from,
            read.to,
            calls.join(" ")
        );
    }
    println!();
    println!("ticks");
    for tick in 0..trace.timeline_len() {
        let step = trace.step(tick);
        let who = match step.read {
            Some(index) => entry.reads[index].id,
            None => "(board)",
        };
        let mut post = Vec::new();
        for chance in &step.posterior {
            post.push(format!("{chance:.3}"));
        }
        let mut votes = Vec::new();
        for (base, count) in PHRED_BASES.iter().zip(step.votes) {
            if count > 0 {
                votes.push(format!("{base}{count}"));
            }
        }
        let winner = match step.winner() {
            Some((base, chance)) => format!("{base} {chance:.3} Q{:.0}", step.q()),
            None => "-".to_owned(),
        };
        println!(
            "  {tick:<3} {who:<8} {}  vote {}  -> {winner}",
            post.join(" "),
            if votes.is_empty() {
                "-".to_owned()
            } else {
                votes.join(" ")
            }
        );
    }
    let last = trace.step(trace.timeline_len() - 1);
    let picks: String = last.picks.iter().map(|pick| pick.unwrap_or('?')).collect();
    let reference: String = entry.sites.iter().map(|site| site.reference).collect();
    let mut depth = Vec::new();
    for site in 0..entry.sites.len() {
        depth.push(format!("{}", last.depth(site)));
    }
    println!();
    println!("consensus {picks}   (reference {reference})");
    println!("depth     {}", depth.join(" "));
    let vote = match last.vote() {
        Some(base) => base.to_string(),
        None => "-".to_owned(),
    };
    println!(
        "focal     error {:.3}  Q{:.0}  vote {vote}  {}",
        last.error(),
        last.q(),
        if last.disagrees() { "DISAGREE" } else { "" }
    );
}

/// Prints one block, the pairs counted column by column, and the table those
/// counts turn into.
fn print_blosum(entry: &'static helixplay_core::blosum::Example, steps: bool) {
    let trace = blosum_trace(entry);
    let last = trace.step(trace.timeline_len() - 1);
    let counts = last.counts;
    println!("example   {}  {}", entry.id, entry.en);
    println!("question  {}", entry.question);
    println!("          {}", entry.question_en);
    println!();
    println!(
        "block     {} rows, {} columns",
        entry.rows.len(),
        entry.columns()
    );
    for row in entry.rows {
        println!("  {row}");
    }
    println!();
    println!("pairs     {} per column, {} in all", 15, counts.total);

    if steps {
        println!();
        println!("columns");
        for column in 0..entry.columns() {
            let step = trace.step(column + 1);
            let added = step.added.expect("a counted column");
            let mut moved = Vec::new();
            for (x, first) in BLOSUM_LETTERS.iter().enumerate() {
                for (y, second) in BLOSUM_LETTERS.iter().enumerate().skip(x) {
                    if added.cells[x][y] > 0 {
                        moved.push(format!("{first}{second}+{}", added.cells[x][y]));
                    }
                }
            }
            let letters: String = (0..entry.rows.len())
                .map(|row| entry.letter(row, column))
                .collect();
            println!("  {:>2}  {letters}  {}", column + 1, moved.join(" "));
        }
    }

    println!();
    println!("ticks");
    for tick in 0..trace.timeline_len() {
        let step = trace.step(tick);
        let stage = match step.stage {
            BlosumStage::Ask => "ask",
            BlosumStage::Count => "count",
            BlosumStage::Share => "share",
            BlosumStage::Log => "log",
            BlosumStage::Report => "report",
        };
        println!(
            "  {tick:<3} {stage:<7} {}/{} columns  {} pairs",
            step.counted,
            entry.columns(),
            step.counts.total
        );
    }

    println!();
    println!("table (pairs / expected / ratio / score)");
    print!("  {:<3}", "");
    for letter in BLOSUM_LETTERS {
        print!(" {letter:>14}");
    }
    println!();
    for (x, letter) in BLOSUM_LETTERS.iter().enumerate() {
        print!("  {letter:<3}");
        for (y, pairs) in counts.cells[x].iter().enumerate() {
            let score = match counts.score(x, y) {
                Some(score) => format!("{score:+.1}"),
                None => "-inf".to_owned(),
            };
            print!(
                " {:>3}/{:<5.2}/{:>4}/{:<3}",
                pairs,
                counts.expected(x, y),
                match counts.ratio(x, y) {
                    Some(ratio) => format!("{ratio:.2}"),
                    None => "-".to_owned(),
                },
                score
            );
        }
        println!();
    }
    println!();
    let q: Vec<String> = BLOSUM_LETTERS
        .iter()
        .zip(counts.q())
        .map(|(letter, share)| format!("{letter} {share:.3}"))
        .collect();
    println!("letters   {}", q.join("  "));

    let (a, b) = entry.focal;
    let x = blosum_index(a).expect("letter");
    let y = blosum_index(b).expect("letter");
    println!(
        "focal     {a}/{b} {} pairs, {:.2} expected, {:.3} times chance, {} score",
        counts.cells[x][y],
        counts.expected(x, y),
        counts.ratio(x, y).unwrap_or(0.0),
        match counts.score(x, y) {
            Some(score) => format!("{score:+.1}"),
            None => "-inf".to_owned(),
        }
    );
}

/// Prints one aligned block, the per-column table its votes build, and the two
/// queries scored against that table.
fn print_automaton(entry: &'static helixplay_core::automaton::Example, steps: bool) {
    let trace = automaton_trace(entry);
    let last = trace.timeline_len() - 1;
    println!("example   {}  {}", entry.id, entry.en);
    println!("question  {}", entry.question);
    println!("          {}", entry.question_en);
    println!();
    println!("text      {} bases  {}", trace.text().len(), entry.text);
    println!("patterns  {}", entry.patterns.len());
    for (index, pattern) in entry.patterns.iter().enumerate() {
        println!(
            "  {index}  {:<8} x{}",
            pattern,
            trace.count_until(index, last)
        );
    }
    println!();
    println!(
        "trie      {} nodes, {} edges, {} failure links",
        trace.nodes().len(),
        trace.step(last).edges,
        trace.step(last).linked
    );
    for (index, node) in trace.nodes().iter().enumerate() {
        let label = if index == 0 {
            "(root)".to_owned()
        } else {
            trace.path(index)
        };
        let fail = node
            .fail
            .map_or_else(|| "-".to_owned(), |node| node.to_string());
        let out = if node.outputs.is_empty() {
            "-".to_owned()
        } else {
            node.outputs
                .iter()
                .map(|pattern| entry.patterns[*pattern])
                .collect::<Vec<_>>()
                .join(",")
        };
        println!(
            "  {index:>2}  {label:<6} depth {}  fail {fail:<3} out {out}",
            node.depth
        );
    }
    println!();
    println!(
        "cost      naive {} comparisons; machine {} letters + {} hops = {}",
        trace.naive_comparisons(),
        trace.text().len(),
        trace.follows(),
        trace.machine_steps()
    );
    println!();
    println!("hits      {}", trace.hits().len());
    for hit in trace.hits() {
        println!(
            "  base {:>2}  {:<6} tick {}",
            hit.end + 1,
            entry.patterns[hit.pattern],
            hit.tick
        );
    }
    if steps {
        println!();
        println!("ticks");
        for tick in 0..trace.timeline_len() {
            let step = trace.step(tick);
            let stage = match step.stage {
                AutomatonStage::Ask => "ask",
                AutomatonStage::Build => "build",
                AutomatonStage::Link => "link",
                AutomatonStage::Scan => "scan",
                AutomatonStage::Report => "report",
            };
            let here: Vec<&str> = trace
                .hits_until(tick)
                .filter(|hit| hit.tick == tick)
                .map(|hit| entry.patterns[hit.pattern])
                .collect();
            println!(
                "  {tick:<3} {stage:<6} edges {:>2} links {:>2} read {:>2} state {:>2}{}",
                step.edges,
                step.linked,
                step.scanned,
                step.state,
                if here.is_empty() {
                    String::new()
                } else {
                    format!("  +{}", here.join(" +"))
                }
            );
        }
    }
}

fn print_profile(entry: &'static helixplay_core::profile::Example, steps: bool) {
    let trace = profile_trace(entry);
    let last = trace.step(trace.timeline_len() - 1);
    println!("example   {}  {}", entry.id, entry.en);
    println!("question  {}", entry.question);
    println!("          {}", entry.question_en);
    println!();
    println!(
        "block     {} rows, {} columns",
        entry.rows.len(),
        entry.columns()
    );
    for (row, name) in entry.rows.iter().zip(entry.names) {
        println!("  {name:<5} {row}");
    }
    println!();
    let ladder: Vec<String> = profile_prices()
        .iter()
        .enumerate()
        .map(|(votes, price)| format!("{votes} {}", price_as_bits(*price)))
        .collect();
    println!("prices    {}", ladder.join("  "));
    println!(
        "reference {} for the first row, unchanged",
        price_as_bits(entry.reference_total())
    );

    if steps {
        println!();
        println!("columns");
        for column in 0..entry.columns() {
            let letters: String = (0..entry.rows.len())
                .map(|row| entry.letter(row, column))
                .collect();
            let mut takes = Vec::new();
            for (index, query) in entry.queries.iter().enumerate() {
                let letter = entry.query_letter(index, column);
                takes.push(format!(
                    "{} {letter} x{} {}",
                    query.tag,
                    entry.votes(column, letter),
                    price_as_bits(entry.column_score(index, column))
                ));
            }
            println!("  {:>2}  {letters}  {}", column + 1, takes.join("   "));
        }
    }

    println!();
    println!("ticks");
    for tick in 0..trace.timeline_len() {
        let step = trace.step(tick);
        let stage = match step.stage {
            ProfileStage::Ask => "ask",
            ProfileStage::Build => "build",
            ProfileStage::Score => "score",
            ProfileStage::Report => "report",
        };
        println!(
            "  {tick:<3} {stage:<7} built {}/{}, scored {}/{}, totals {} {}",
            step.built,
            entry.columns(),
            step.scored,
            entry.columns(),
            price_as_bits(step.totals[0]),
            price_as_bits(step.totals[1])
        );
    }

    println!();
    println!("queries");
    for (index, query) in entry.queries.iter().enumerate() {
        println!(
            "  {:<14} {}/{} unchanged  total {}  (loses {})",
            query.tag,
            entry.unchanged(index),
            entry.columns(),
            price_as_bits(last.totals[index]),
            price_as_bits(entry.reference_total() - last.totals[index])
        );
    }
}

/// Hundredths of a bit as a printed score, sign and all.
fn price_as_bits(hundredths: i32) -> String {
    format!("{:+.2}", f64::from(hundredths) / 100.0)
}

/// Prints one batch of tests: the nineteen other screens each look at one
/// measurement, and this one has to say what a batch of them can support.
fn print_fdr(entry: &'static helixplay_core::fdr::Example, steps: bool) {
    let trace = fdr_trace(entry);
    println!("example   {}  {}", entry.id, entry.en);
    println!("question  {}", entry.question);
    println!("          {}", entry.question_en);
    println!();
    println!(
        "batch     {} tests, {} of them real (alpha {}, flat cutoff {})",
        entry.count(),
        entry.real(),
        helixplay_core::fdr::show_p(helixplay_core::fdr::ALPHA),
        helixplay_core::fdr::show_p(trace.bonferroni())
    );

    if steps {
        println!();
        println!("ticks");
        for tick in 0..trace.timeline_len() {
            let step = trace.step(tick);
            let stage = match trace.stage(tick) {
                FdrStage::Ask => "ask",
                FdrStage::Sort => "sort",
                FdrStage::Walk => "walk",
                FdrStage::Report => "report",
            };
            println!(
                "  {tick:<3} {stage:<7} rank {:>2}  line {:>7}  {}  keeps {}",
                step.examined,
                helixplay_core::fdr::show_p(step.cutoff),
                if step.passes { "under" } else { "over " },
                step.best
            );
        }
    }

    println!();
    println!("ranked    p ascending, `*` where the row really changed");
    for rank in 1..=trace.count() {
        let test = trace.test_at(rank);
        let mark = if test.real { '*' } else { ' ' };
        println!(
            "  {rank:>2}  {}  {mark} {:>7}  line {:>7}",
            test.id,
            helixplay_core::fdr::show_p(test.p),
            helixplay_core::fdr::show_p(trace.cutoff_at(rank))
        );
    }

    println!();
    for rule in [FdrRule::Plain, FdrRule::Bonferroni, FdrRule::Benjamini] {
        let verdict = trace.verdict(rule);
        println!(
            "{:<10}  kept {:>2}   false {:>2}   missed {:>2}",
            match rule {
                FdrRule::Plain => "plain",
                FdrRule::Bonferroni => "flat",
                FdrRule::Benjamini => "rising",
            },
            verdict.kept,
            verdict.false_discoveries,
            verdict.missed
        );
    }
}

/// Prints one sequencing run: where the reads landed, what each one added,
/// and which bases were never seen.
fn print_cover(entry: &'static helixplay_core::cover::Example, steps: bool) {
    let trace = cover_trace(entry);
    let last = trace.step(trace.timeline_len() - 1);
    println!("example   {}  {}", entry.id, entry.en);
    println!("question  {}", entry.question);
    println!("          {}", entry.question_en);
    println!();
    println!(
        "genome    {} bases, reads of {}, {} reads, depth {:.2}",
        entry.genome,
        entry.read_len,
        entry.reads(),
        entry.depth()
    );
    println!();
    println!("reads");
    for (index, &start) in entry.starts.iter().enumerate() {
        println!("  {:>2}  {:>3}..{:<3}", index + 1, start, entry.end(start));
    }

    if steps {
        println!();
        println!("ticks");
        for tick in 0..trace.timeline_len() {
            let step = trace.step(tick);
            let stage = match trace.stage(tick) {
                CoverStage::Ask => "ask",
                CoverStage::Land => "land",
                CoverStage::Report => "report",
            };
            let landed = match step.landed {
                Some(start) => format!("at {start}"),
                None => "-".to_owned(),
            };
            println!(
                "  {tick:<3} {stage:<7} {:>2} reads  landed {:<7} {:>3}/{} seen, {} unseen",
                step.reads,
                landed,
                step.covered(),
                entry.genome,
                step.holes()
            );
        }
    }

    println!();
    println!("depth     per base, `.` where nobody read");
    let depth: String = last
        .coverage
        .iter()
        .map(|count| match *count {
            0 => '.',
            n if n < 10 => char::from(b'0' + n as u8),
            _ => '*',
        })
        .collect();
    println!("  {depth}");
    let ruler: String = (0..entry.genome)
        .map(|index| char::from(b'0' + (index % 10) as u8))
        .collect();
    println!("  {ruler}");

    println!();
    println!(
        "covered   {}/{} = {:.1}%   model {:.1}%",
        last.covered(),
        entry.genome,
        last.covered() as f64 / entry.genome as f64 * 100.0,
        last.seen_share() * 100.0
    );
    let gaps: Vec<String> = last
        .gaps()
        .iter()
        .map(|(start, len)| format!("{start}..{} ({len})", start + len))
        .collect();
    println!("gaps      {}", gaps.join(", "));
}

/// Prints one gene against another: what each codon contributes, and the two
/// ratios that come out of the totals.
fn print_dnds(entry: &'static helixplay_core::dnds::Example, steps: bool) {
    let trace = dnds_trace(entry);
    println!("example   {}  {}", entry.id, entry.en);
    println!("question  {}", entry.question);
    println!("          {}", entry.question_en);
    println!();
    println!("reference {}", entry.reference.join(" "));
    println!("variant   {}", entry.variant.join(" "));
    println!();
    println!("codons");
    for tick in 1..=entry.codons() {
        let codon = trace
            .step(tick)
            .codon
            .as_ref()
            .expect("a codon per walk tick");
        println!(
            "  {:>2}  {} -> {}   {} -> {}   sites {:.3}   syn {:.2}   non {:.2}",
            tick,
            codon.reference.rna(),
            codon.variant.rna(),
            codon.reference.amino().code(),
            codon.variant.amino().code(),
            codon.sites,
            codon.split.synonymous,
            codon.split.nonsynonymous
        );
    }

    if steps {
        println!();
        println!("ticks");
        for tick in 0..trace.timeline_len() {
            let step = trace.step(tick);
            let stage = match trace.stage(tick) {
                DndsStage::Ask => "ask",
                DndsStage::Walk => "walk",
                DndsStage::Divide => "divide",
                DndsStage::Correct => "correct",
                DndsStage::Report => "report",
            };
            println!(
                "  {tick:<3} {stage:<8} {:>2}/{} codons   S {:.2}  N {:.2}  Sd {:.2}  Nd {:.2}",
                step.walked,
                entry.codons(),
                step.tally.syn_sites,
                step.tally.non_sites,
                step.tally.syn_changes,
                step.tally.non_changes
            );
        }
    }

    let tally = trace.tally();
    let proportion = trace.proportion();
    println!();
    println!(
        "sites     S {:.2}  N {:.2}   (sum {:.2} of {} bases)",
        tally.syn_sites,
        tally.non_sites,
        tally.sites(),
        entry.bases()
    );
    println!(
        "changes   Sd {:.2}  Nd {:.2}   ({} of them)",
        tally.syn_changes,
        tally.non_changes,
        tally.changes()
    );
    println!(
        "p         pS {:.4}  pN {:.4}",
        proportion.synonymous, proportion.nonsynonymous
    );
    match trace.corrected() {
        Some(corrected) => println!(
            "d         dS {:.4}  dN {:.4}",
            corrected.synonymous, corrected.nonsynonymous
        ),
        None => println!("d         no answer: a proportion is past three quarters"),
    }
    match trace.omega() {
        Some(omega) => println!("omega     {:.4}  ({:?})", omega, trace.verdict()),
        None => println!("omega     undefined  ({:?})", trace.verdict()),
    }
    match trace.naive.ratio() {
        Some(ratio) => println!(
            "naive     {} non / {} syn codons = {:.2}",
            trace.naive.nonsynonymous, trace.naive.synonymous, ratio
        ),
        None => println!(
            "naive     {} non / {} syn codons = -",
            trace.naive.nonsynonymous, trace.naive.synonymous
        ),
    }
}
/// Prints one pair of samples: the per-locus diversity, then the totals the
/// ceiling is measured against.
fn print_fst(entry: &'static helixplay_core::fst::Example, steps: bool) {
    let trace = fst_trace(entry);
    println!("example   {}", entry.id);
    // The name under the title and the question the screen opens on are lines
    // in the app's copy file, both keyed by this id: prose belongs where it is
    // edited, and core stays data a test can read.
    println!();
    println!(
        "loci      {} of {} alleles each side",
        entry.len(),
        helixplay_core::fst::SAMPLE
    );
    for (index, locus) in entry.loci.iter().enumerate() {
        println!(
            "  {:>2}  {:>2}/{:<2}  {:>2}/{:<2}   p {:.1} {:.1}   Hs {:.3}  Ht {:.3}  Ht-Hs {:.3}  {}",
            index + 1,
            locus.first,
            helixplay_core::fst::SAMPLE,
            locus.second,
            helixplay_core::fst::SAMPLE,
            locus.p1(),
            locus.p2(),
            locus.within(),
            locus.pooled(),
            locus.between(),
            match locus.ratio() {
                Some(ratio) => format!("local {ratio:.3}"),
                None => "local -".to_owned(),
            }
        );
    }

    if steps {
        println!();
        println!("ticks");
        for tick in 0..trace.timeline_len() {
            let step = trace.step(tick);
            let stage = match trace.stage(tick) {
                FstStage::Ask => "ask",
                FstStage::Walk => "walk",
                FstStage::Sum => "sum",
                FstStage::Report => "report",
            };
            println!(
                "  {tick:<3} {stage:<7} {:>2}/{} loci   Ht-Hs {:.3}  Ht {:.3}  Hs {:.3}",
                step.walked,
                trace.count(),
                step.between,
                step.pooled,
                step.within
            );
        }
    }

    let summary = trace.summary();
    println!();
    println!(
        "sum       Ht-Hs {:.2}  Ht {:.2}",
        summary.between, summary.pooled
    );
    println!(
        "mean      Hs {:.3}  |p1-p2| {:.2}",
        summary.within, summary.gap
    );
    println!(
        "gst       {:.4}  ({:.0}% of the {:.4} its Hs allows)  {:?}",
        summary.fst(),
        100.0 * summary.share(),
        summary.ceiling(),
        summary.verdict()
    );
    println!(
        "naive     mean |p1-p2| {:.2} - the frequency gap, not the split",
        summary.gap
    );
}

/// Prints the genealogy: every merge, what it waited, and the two bills.
fn print_coalescent(entry: &'static CoalescentExample, steps: bool) {
    let trace = coalescent_trace(entry);
    let name = |node: usize| -> String {
        if node < entry.sample {
            format!("S{}", node + 1)
        } else {
            format!("M{}", node - entry.sample + 1)
        }
    };
    println!("example   {}  {}", entry.id, entry.en);
    println!("question  {}", entry.question);
    println!("          {}", entry.question_en);
    println!(
        "sample    {} lineages, {} pairs to start, {} labelled histories",
        entry.sample,
        CoalescentExample::pairs(entry.sample),
        trace.histories()
    );
    println!();
    println!("merges");
    for (index, merge) in entry.merges.iter().enumerate() {
        let pairs = CoalescentExample::pairs(entry.sample - index);
        println!(
            "  {}  waits {:>6}   {} + {}   {} {} could have merged",
            name(merge.node),
            coalescent_turns(merge.wait),
            name(merge.left),
            name(merge.right),
            pairs,
            if pairs == 1 { "pair" } else { "pairs" }
        );
    }
    let last = trace.step(trace.timeline_len() - 1);
    println!();
    println!(
        "depth     {} back, for a sample of {}",
        coalescent_turns(last.depth),
        entry.sample
    );
    println!(
        "branch    total {}  expected depth {}  expected total {}",
        coalescent_turns(trace.total()),
        coalescent_turns(trace.expected_depth()),
        coalescent_turns(trace.expected_total())
    );
    println!(
        "naive     depth grows with the sample, so four times the sample is 4N - it is {}",
        coalescent_turns(trace.expected_depth())
    );
    if steps {
        println!();
        println!("ticks");
        for tick in 0..trace.timeline_len() {
            let step = trace.step(tick);
            let stage = match step.stage {
                CoalescentStage::Ask => "ask",
                CoalescentStage::Merge => "merge",
                CoalescentStage::Report => "report",
            };
            println!(
                "  {tick:<3} {stage:<6} merged {} left {} depth {}",
                step.merged,
                step.lineages,
                coalescent_turns(step.depth)
            );
        }
    }
}

/// Prints every site on both pairings, then the two verdicts.
fn print_likelihood(entry: &'static helixplay_core::likelihood::Example, steps: bool) {
    let trace = likelihood_trace(entry);
    let long: Vec<&str> = entry
        .long
        .iter()
        .enumerate()
        .filter(|(_, flag)| **flag)
        .map(|(taxon, _)| LIKELIHOOD_TAXA[taxon])
        .collect();
    println!("example   {}  {}", entry.id, entry.en);
    println!("question  {}", entry.question);
    println!("          {}", entry.question_en);
    println!(
        "tree      long branches: {}; {} sites",
        if long.is_empty() {
            "none".to_owned()
        } else {
            long.join(" ")
        },
        trace.sites()
    );
    println!();
    println!("sites");
    for site in 0..trace.sites() {
        let states: String = trace
            .states(site)
            .iter()
            .map(|state| char::from(b'0' + state))
            .collect();
        for (topology, tree) in LIKELIHOOD_TREES.iter().enumerate() {
            println!(
                "{:>5}  {:<4}  {:<12}  chg {}  logL {}",
                if topology == 0 {
                    format!("{}", site + 1)
                } else {
                    String::new()
                },
                if topology == 0 {
                    states.clone()
                } else {
                    String::new()
                },
                tree.zh,
                trace.score(site, topology).parsimony,
                likelihood_nats(trace.site_log(site, topology))
            );
        }
    }
    println!();
    println!("changes   {} : {}", trace.changes(0), trace.changes(1));
    println!(
        "logL      {} : {}   gap {}",
        likelihood_nats(trace.total(0)),
        likelihood_nats(trace.total(1)),
        trace.gap_text()
    );
    let verdict = |choice: Option<usize>| -> String {
        match choice {
            Some(index) => LIKELIHOOD_TREES[index].zh.to_owned(),
            None => "level - it cannot separate them".to_owned(),
        }
    };
    println!("counting  {}", verdict(trace.parsimony_verdict()));
    println!("likelihood {}", verdict(trace.likelihood_verdict()));
    if steps {
        println!();
        println!("ticks");
        for tick in 0..trace.timeline_len() {
            let step = trace.step(tick);
            let stage = match step.stage {
                LikelihoodStage::Ask => "ask",
                LikelihoodStage::Score => "score",
                LikelihoodStage::Report => "report",
            };
            println!(
                "  {tick:<3} {stage:<6} pairing {} site {:<2} running {} {}",
                step.topology
                    .map_or("-", |topology| LIKELIHOOD_TREES[topology].id),
                step.site,
                likelihood_nats(step.running[0]),
                likelihood_nats(step.running[1])
            );
        }
    }
}

/// Prints the two group sums, every drawn gap, and both denominators.
fn print_permutation(entry: &'static helixplay_core::permutation::Example, steps: bool) {
    let trace = permutation_trace(entry);
    let last = trace.timeline_len() - 1;
    println!("example   {}  {}", entry.id, entry.en);
    println!("question  {}", entry.question);
    println!("          {}", entry.question_en);
    println!();
    let half = PERMUTATION_GROUP;
    println!(
        "groups    {} vs {}  ({} values each)",
        entry.sum_first(),
        entry.sum_second(),
        half
    );
    println!("gap       {}", permutation_signed(entry.observed()));
    print!("draws     ");
    for index in 0..PERMUTATION_DRAWS {
        print!("{} ", permutation_signed(trace.value_of(index)));
    }
    println!();
    println!(
        "reached   {} of {} draws",
        trace.reaching(last),
        PERMUTATION_DRAWS
    );
    println!(
        "p         k/B = {}/{} = {}",
        trace.reaching(last),
        PERMUTATION_DRAWS,
        permutation_fixed(trace.naive(last))
    );
    println!(
        "          (k+1)/(B+1) = {}/{} = {}",
        trace.reaching(last) + 1,
        PERMUTATION_DRAWS + 1,
        permutation_fixed(trace.exact(last))
    );
    println!(
        "floor     {} draws cannot report below {}",
        PERMUTATION_DRAWS,
        permutation_fixed(trace.floor())
    );
    let (all, reach) = trace.splits();
    println!(
        "all       {} splits, {} reach the gap: {}/{} = {}",
        all,
        reach,
        reach,
        all,
        permutation_fixed(trace.enumerated())
    );
    if steps {
        println!();
        println!("ticks");
        for tick in 0..trace.timeline_len() {
            let step = trace.step(tick);
            let stage = match step.stage {
                PermutationStage::Ask => "ask",
                PermutationStage::Shuffle => "draw",
                PermutationStage::Count => "count",
                PermutationStage::Report => "report",
            };
            println!(
                "  {tick:<3} {stage:<7} draw {} gap {} taken {} reached {}",
                step.draw.map_or("-".to_owned(), |draw| draw.to_string()),
                permutation_signed(step.value),
                step.taken,
                step.reaching
            );
        }
    }
}

/// Prints the three genotype tables, the row they are all measured against, and
/// the split when there is one.
fn print_hwe(entry: &'static helixplay_core::hwe::Example, steps: bool) {
    let trace = hwe_trace(entry);
    let last = trace.timeline_len() - 1;
    println!("example   {}  {}", entry.id, entry.en);
    println!("question  {}", entry.question);
    println!("          {}", entry.question_en);
    println!();
    println!(
        "          {:<14} {:>5} {:>5} {:>5}  {:>5} {:>5} {:>7}",
        "", "AA", "Aa", "aa", "p", "2pqn", "chi2"
    );
    for row in &entry.rows {
        println!(
            "          {:<14} {:>5} {:>5} {:>5}  {:>5} {:>5} {:>7}",
            row.zh,
            hwe_count(row.counts[0] as usize),
            hwe_count(row.counts[1] as usize),
            hwe_count(row.counts[2] as usize),
            hwe_fixed(row.frequency() as i32),
            hwe_count(row.expected_hetero()),
            hwe_fixed(row.chi_square() as i32)
        );
    }
    println!();
    println!(
        "expected  all three predict {} heterozygotes (2pq n, the same for a shared p)",
        hwe_count(trace.reference().expected_hetero())
    );
    println!(
        "short     {}",
        entry
            .rows
            .iter()
            .map(|row| format!("{} {}", row.zh, hwe_fixed(row.deficit())))
            .collect::<Vec<_>>()
            .join(", ")
    );
    if let Some(row) = trace.merged() {
        let parts = row.parts.unwrap_or([[0; HWE_GENOTYPES]; 2]);
        println!(
            "merged    deficit {} = F_ST {} between the subpopulations",
            hwe_fixed(row.deficit()),
            hwe_fixed(row.between().unwrap_or(0) as i32)
        );
        for (index, counts) in parts.iter().enumerate() {
            let part = HwePopulation {
                zh: "",
                en: "",
                counts: *counts,
                parts: None,
            };
            println!(
                "  part {}   {:>5} {:>5} {:>5}   p {}, het {}, short {}, chi2 {}",
                index + 1,
                hwe_count(counts[0] as usize),
                hwe_count(counts[1] as usize),
                hwe_count(counts[2] as usize),
                hwe_fixed(part.frequency() as i32),
                hwe_count(part.expected_hetero()),
                hwe_fixed(part.deficit()),
                hwe_fixed(part.chi_square() as i32)
            );
        }
    } else {
        println!("merged    nothing was pooled in this dataset");
    }
    if steps {
        println!();
        println!(
            "ticks     {} of them, ending with {} rows read and {} parts open",
            trace.timeline_len(),
            trace.rows_read(last),
            trace.parts_open(last)
        );
        for tick in 0..trace.timeline_len() {
            let step = trace.step(tick);
            let stage = match step.stage {
                HweStage::Ask => "ask",
                HweStage::Expect => "expect",
                HweStage::Deviate => "read",
                HweStage::Split => "split",
                HweStage::Report => "report",
            };
            println!(
                "  {tick:<3} {stage:<7} row {} part {} rows read {} parts open {}",
                step.row.map_or("-".to_owned(), |row| row.to_string()),
                step.part.map_or("-".to_owned(), |part| part.to_string()),
                trace.rows_read(tick),
                trace.parts_open(tick)
            );
        }
    }
}

/// Prints the four cells, the residual, the ratio and the ceiling it is
/// measured against.
fn print_ld(entry: &'static helixplay_core::ld::Example, steps: bool) {
    let trace = ld_trace(entry);
    let total = entry.total();
    println!("{} ({}) - {}", entry.zh, entry.id, entry.en);
    println!("    {total} haplotypes, four cells");
    println!();
    println!("             {:>6} {:>10} {:>14}", "B", "b", "");
    for (row, label) in ["A", "a"].into_iter().enumerate() {
        let left = row * 2;
        let right = left + 1;
        let edge = if row == 0 {
            format!("p_A {}", ld_fixed(ld_milli(entry.first())))
        } else {
            String::new()
        };
        println!(
            "        {label}  {:>6} {:>10} {:>14}",
            format!(
                "{} {}",
                entry.counts[left],
                ld_fixed(ld_milli(entry.frequency(left)))
            ),
            format!(
                "{} {}",
                entry.counts[right],
                ld_fixed(ld_milli(entry.frequency(right)))
            ),
            edge
        );
    }
    println!(
        "                 p_B {}",
        ld_fixed(ld_milli(entry.second()))
    );
    println!();
    println!(
        "  D       = f_AB - p_A p_B = {} - {} = {}",
        ld_fixed(ld_milli(entry.frequency(helixplay_core::ld::BOTH))),
        ld_fixed(ld_milli(entry.expected())),
        ld_signed(ld_milli(entry.residual()))
    );
    let denominator =
        entry.first() * (1.0 - entry.first()) * entry.second() * (1.0 - entry.second());
    let ratio = entry.r2();
    println!(
        "  r^2     = D^2 / (p_A q_A p_B q_B) = {:.4} / {:.4} = {}",
        entry.residual() * entry.residual(),
        denominator,
        match ratio {
            Some(value) => ld_fixed(ld_milli(value)),
            None => "-".to_owned(),
        }
    );
    println!(
        "  ceiling = {} {}",
        match entry.ceiling() {
            Some(value) => ld_fixed(ld_milli(value)),
            None => "-".to_owned(),
        },
        if entry.at_ceiling() {
            "(the table is sitting on it)"
        } else {
            ""
        }
    );
    let empty: Vec<usize> = (0..LD_HAPLOTYPES)
        .filter(|cell| entry.counts[*cell] == 0)
        .collect();
    println!("  empty   = {} of {} cells", empty.len(), LD_HAPLOTYPES);
    if steps {
        println!();
        println!("ticks");
        for tick in 0..trace.timeline_len() {
            let stage = match trace.stage(tick) {
                LdStage::Ask => "ask",
                LdStage::Table => "table",
                LdStage::Edges => "edges",
                LdStage::Residual => "residual",
                LdStage::Ratio => "ratio",
                LdStage::Ceiling => "ceiling",
                LdStage::Report => "report",
            };
            println!(
                "  {tick:<3} {stage:<9} cells {} edges {} residual {} ratio {} ceiling {}",
                trace.cells_shown(tick),
                trace.edges_shown(tick),
                trace.residual_shown(tick),
                trace.ratio_shown(tick),
                trace.ceiling_shown(tick)
            );
        }
    }
}

/// Prints the scoring table, the expected score, and the root the bisection
/// finds.
fn print_lambda(entry: &'static helixplay_core::lambda::Example, steps: bool) {
    let trace = lambda_trace(entry);
    let last = trace.timeline_len() - 1;
    println!("example   {}  {}", entry.id, entry.en);
    println!("question  {}", entry.question);
    println!("          {}", entry.question_en);
    println!();
    print!("          ");
    for letter in LAMBDA_LETTERS {
        print!("{letter:>4}");
    }
    println!();
    for (row, letter) in LAMBDA_LETTERS.iter().enumerate() {
        print!("      {letter:<4}");
        for column in 0..4 {
            print!("{:>4}", entry.score(row * 4 + column));
        }
        println!();
    }
    println!();
    println!(
        "expected  {} over {} cells (a sixteenth each)",
        lambda_show(entry.expected()),
        LAMBDA_CELLS
    );
    print!("curve    ");
    for point in [0.0, 0.5, 1.0, 1.5, 2.0] {
        print!(" f({point}) {}", lambda_fixed(entry.curve(point)));
    }
    println!();
    match trace.bracket(last) {
        Some((low, high)) => {
            println!(
                "bisect    {} probes, bracket {} .. {}, width {}",
                trace.probes(),
                lambda_fixed(low),
                lambda_fixed(high),
                lambda_precise(trace.width(last))
            );
            println!(
                "exact     lambda = ln 3 / {} = {}",
                entry.step(),
                lambda_fixed(trace.exact().unwrap_or(0.0))
            );
        }
        None => println!("bisect    none: the expected score is not negative"),
    }
    if steps {
        println!();
        println!("ticks");
        for tick in 0..trace.timeline_len() {
            let step = trace.step(tick);
            let stage = match step.stage {
                LambdaStage::Ask => "ask",
                LambdaStage::Score => "score",
                LambdaStage::Solve => "probe",
                LambdaStage::Report => "report",
            };
            println!(
                "  {tick:<3} {stage:<7} cell {} sum {} point {} f {} bracket {} .. {}",
                step.cell.map_or("-".to_owned(), |cell| cell.to_string()),
                lambda_show(step.running),
                step.probe
                    .map_or("-".to_owned(), |_| lambda_fixed(step.point)),
                lambda_fixed(step.value),
                lambda_fixed(step.low),
                lambda_fixed(step.high)
            );
        }
    }
}

/// Prints the four classes, the three ways to add the two intervals, and the
/// map that makes the third one agree with the second.
fn print_linkage(entry: &'static helixplay_core::linkage::Example, steps: bool) {
    let trace = linkage_trace(entry);
    println!("example   {}  {}", entry.id, entry.en);
    println!("question  {}", entry.question);
    println!("          {}", entry.question_en);
    println!();
    println!("          {:<6} {:>6} {:>7}", "class", "count", "share");
    for (index, name) in ["parental", "left", "right", "both"].iter().enumerate() {
        println!(
            "          {:<6} {:>6} {:>7}",
            name,
            trace.class(index),
            linkage_fixed(trace.class(index) as f64 / entry.total() as f64)
        );
    }
    println!("          {:<6} {:>6}", "total", entry.total());
    println!();
    println!(
        "intervals first {} ({} of {})  second {} ({} of {})",
        linkage_fixed(trace.theta_first()),
        trace.recombinant_first(),
        entry.total(),
        linkage_fixed(trace.theta_second()),
        trace.recombinant_second(),
        entry.total()
    );
    if trace.naive() > 0.5 {
        println!(
            "sum       {}  <- past 1/2, so not a fraction",
            linkage_fixed(trace.naive())
        );
    } else {
        println!(
            "sum       {}  <- under the ceiling, and still the wrong sum",
            linkage_fixed(trace.naive())
        );
    }
    println!(
        "outer     counted {}  sum minus twice the doubles {}",
        linkage_fixed(trace.theta_outer()),
        linkage_fixed(trace.corrected())
    );
    println!(
        "haldane   {} + {} = {} morgan, back to {}",
        linkage_fixed(helixplay_core::linkage::Trace::distance(
            trace.theta_first()
        )),
        linkage_fixed(helixplay_core::linkage::Trace::distance(
            trace.theta_second()
        )),
        linkage_fixed(trace.distance_sum()),
        linkage_fixed(trace.theta_mapped())
    );
    println!(
        "doubles   {} observed, {:.1} expected without interference",
        trace.class(helixplay_core::linkage::BOTH),
        trace.expected_double() * f64::from(entry.total())
    );
    println!("lod       {}", linkage_show(trace.lod()));
    if steps {
        println!();
        println!("ticks");
        for tick in 0..trace.timeline_len() {
            let step = trace.step(tick);
            let stage = match step.stage {
                LinkageStage::Ask => "ask",
                LinkageStage::Count => "count",
                LinkageStage::Estimate => "estimate",
                LinkageStage::Convert => "convert",
                LinkageStage::Report => "report",
            };
            println!(
                "  {tick:<3} {stage:<9} class {} counted {} estimate {} convert {} tally {:?}",
                step.class.map_or("-".to_owned(), |class| class.to_string()),
                step.counted,
                step.estimate
                    .map_or("-".to_owned(), |which| which.to_string()),
                step.convert
                    .map_or("-".to_owned(), |which| which.to_string()),
                step.tally
            );
        }
    }
}

/// Prints the count table, both tallies, and what each gene's z becomes.
fn print_dispersion(entry: &'static helixplay_core::dispersion::Example, steps: bool) {
    let trace = dispersion_trace(entry);
    let phi = trace.phi();
    println!("example   {}  {}", entry.id, entry.en);
    println!("question  {}", entry.question);
    println!("          {}", entry.question_en);
    println!();
    println!(
        "          {:<4} {:>9} {:>9} {:>6} {:>7} {:>7} {:>7}",
        "gene", "A", "B", "m", "V", "V-m", "m^2"
    );
    for gene in entry.genes {
        println!(
            "          {:<4} {:>9} {:>9} {:>6} {:>7} {:>7} {:>7}",
            gene.name,
            format!("{:?}", gene.a).replace(['[', ']', ','], ""),
            format!("{:?}", gene.b).replace(['[', ']', ','], ""),
            dispersion_show(gene.mean()),
            dispersion_show(gene.variance()),
            dispersion_show(gene.excess()),
            dispersion_show(gene.square())
        );
    }
    let last = trace.step(trace.timeline_len() - 1);
    println!();
    println!(
        "pooled    sum(V - m) {} / sum m^2 {} = phi {}  BCV {}",
        dispersion_show(last.excess),
        dispersion_show(last.square),
        dispersion_fixed(trace.phi_thousandths()),
        dispersion_show(trace.bcv())
    );
    println!(
        "verdicts  {} genes over 1.96 under Poisson, {} with the pooled phi",
        trace.passing_poisson(),
        trace.passing_pooled()
    );
    println!();
    println!(
        "          {:<4} {:>6} {:>8} {:>8} {:>8} {:>8}",
        "gene", "gap", "se,pois", "z,pois", "se,pool", "z,pool"
    );
    for gene in entry.genes {
        println!(
            "          {:<4} {:>6} {:>8} {:>8} {:>8} {:>8}",
            gene.name,
            dispersion_show(gene.gap()),
            dispersion_show(gene.error_poisson()),
            dispersion_show(gene.z_poisson()),
            dispersion_show(gene.error_pooled(phi)),
            dispersion_show(gene.z_pooled(phi))
        );
    }
    if steps {
        println!();
        println!("ticks");
        for tick in 0..trace.timeline_len() {
            let step = trace.step(tick);
            let stage = match step.stage {
                helixplay_core::dispersion::Stage::Ask => "ask",
                helixplay_core::dispersion::Stage::Measure => "measure",
                helixplay_core::dispersion::Stage::Shrink => "shrink",
                helixplay_core::dispersion::Stage::Report => "report",
            };
            println!(
                "  {tick:<3} {stage:<8} gene {:?} measured {} shrunk {} sum(V-m) {}",
                step.gene,
                step.measured,
                step.shrunk,
                dispersion_show(step.excess)
            );
        }
    }
}
