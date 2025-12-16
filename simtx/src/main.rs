use clap::{Parser, Subcommand};
use std::{collections::HashSet, fs};
use anyhow::Result;

pub mod util;

#[derive(Parser)]
#[command(name = "simtx")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Inspect {
        #[arg(short, long)]
        tx: String,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Inspect { tx } => {
            let tx_bytes = load_transaction_bytes(&tx)?;
            let tx = decode_transaction(&tx_bytes)?;
            let profile = introspect_transaction(&tx)?;
            print_profile(&profile);
        }
    }

    Ok(())
}
