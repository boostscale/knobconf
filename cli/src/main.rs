use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use knobconf::{Lang, generate, spec};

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
    let Command::Generate {
        spec: spec_path,
        lang,
        out,
    } = cli.command;
    let text = fs::read_to_string(&spec_path)
        .with_context(|| format!("cannot read {}", spec_path.display()))?;
    let spec = spec::parse(&text).with_context(|| spec_path.display().to_string())?;
    let spec_name = spec_path
        .file_name()
        .context("the spec path has no file name")?
        .to_string_lossy();
    let output = generate(&spec, &spec_name, lang)?;
    write_if_changed(&out.join(&output.path), &output.content)
}

/// Writes a file, creating its directories. Does nothing if the file already
/// has this content, so that build tools see no change.
fn write_if_changed(path: &Path, content: &str) -> Result<()> {
    if fs::read_to_string(path).is_ok_and(|existing| existing == content) {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("cannot create {}", parent.display()))?;
    }
    fs::write(path, content).with_context(|| format!("cannot write {}", path.display()))
}
