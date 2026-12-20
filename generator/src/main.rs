use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::Result;
use clap::{Parser, Subcommand};
use knobconf::{Lang, generate_file};

/// Generates typed configuration entries for several languages from one spec.
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Generates the source file of a spec for one language.
    Generate {
        /// The spec file.
        #[arg(long)]
        spec: PathBuf,
        /// The language to generate.
        #[arg(long, value_enum)]
        lang: Lang,
        /// The directory to write the file under, at the path the spec gives.
        #[arg(long)]
        out: PathBuf,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<()> {
    let Command::Generate { spec, lang, out } = cli.command;
    generate_file(&spec, lang, &out)
}
