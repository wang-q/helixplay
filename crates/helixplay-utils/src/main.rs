//! Offline tools: dump the traces the viewer replays, as plain text.
//!
//! These run without a GPU, which makes them the fastest way to check an
//! algorithm change and the basis for the golden-output tests.

use clap::{Parser, Subcommand};
use helixplay_core::align::{AlignMode, AlignTrace, align};
use helixplay_core::codon::{Codon, codon_count};
use helixplay_core::library::{
    ALIGN_EXAMPLES, DP_EXAMPLES, EDIT_EXAMPLES, TREE_EXAMPLES,
};
use helixplay_core::score::Scoring;
use helixplay_core::seq::{Alphabet, Sequence};
use helixplay_core::tree::{DistanceModel, TreeTrace};

#[derive(Parser)]
#[command(
    name = "helixplay-utils",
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
    /// Align two sequences given on the command line.
    Pair {
        /// First sequence, e.g. GATTACA.
        a: String,
        /// Second sequence.
        b: String,
        /// Recurrence: global or local.
        #[arg(long, default_value = "global")]
        mode: String,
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
    /// Print the distance matrix and the merge order.
    Tree {
        /// Example id (see `examples`).
        #[arg(long, default_value = "apes")]
        example: String,
        /// Distance model: p or jc.
        #[arg(long, default_value = "p")]
        model: String,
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
            steps,
        } => {
            let entry = ALIGN_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            let trace = entry.trace(parse_mode(&mode), Scoring::default());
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
        Command::Codon { triplet, all } => print_codon(&triplet, all)?,
        Command::Pair { a, b, mode } => {
            let a = Sequence::new("a", &a)?;
            let b = Sequence::new("b", &b)?;
            let trace = align(&a, &b, parse_mode(&mode), Scoring::default());
            print_alignment(&trace, false, false);
        }
        Command::Tree { example, model } => {
            let entry = TREE_EXAMPLES
                .iter()
                .find(|entry| entry.id == example)
                .ok_or_else(|| format!("unknown example '{example}'"))?;
            let trace = entry.trace(parse_model(&model));
            print_tree(&trace);
        }
    }
    Ok(())
}

fn parse_mode(value: &str) -> AlignMode {
    match value.to_ascii_lowercase().as_str() {
        "local" | "sw" => AlignMode::Local,
        _ => AlignMode::Global,
    }
}

fn parse_model(value: &str) -> DistanceModel {
    match value.to_ascii_lowercase().as_str() {
        "jc" | "jukes-cantor" => DistanceModel::JukesCantor,
        _ => DistanceModel::P,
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
}

fn print_alignment(trace: &AlignTrace, steps: bool, cost: bool) {
    let headline = if cost {
        format!("edit distance {}", trace.best_cost())
    } else {
        format!("score {}", trace.best_score)
    };
    println!(
        "{} vs {}   {}   {headline}   identity {:.1}%",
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
