//! Generates typed configuration entries for several languages from one spec.

pub mod cargo;
pub mod checks;
mod cpp;
mod java;
mod rust;
pub mod spec;

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use minijinja::syntax::SyntaxConfig;
use minijinja::{AutoEscape, Environment, UndefinedBehavior};
use serde::Serialize;

use crate::spec::Spec;

/// A language that knobconf generates code for.
#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "cli", derive(clap::ValueEnum))]
pub enum Lang {
    Cpp,
    Rust,
    Java,
}

/// A generated source file.
pub struct Output {
    /// The path of the file, relative to the output directory.
    pub path: PathBuf,
    pub content: String,
}

/// Generates the source file of a spec for one language.
///
/// `spec_name` is the file name of the spec, which the generated file
/// mentions. Fails if the spec has no table for the language.
pub fn generate(spec: &Spec, spec_name: &str, lang: Lang) -> Result<Output> {
    match lang {
        Lang::Cpp => cpp::generate(spec, spec_name),
        Lang::Rust => rust::generate(spec, spec_name),
        Lang::Java => java::generate(spec, spec_name),
    }
}

/// Reads and checks the spec file `spec_path`, and writes its source file for
/// one language under `out_dir`, at the path the spec gives.
///
/// Does nothing to a file that already has the generated content, so that
/// build tools see no change. Fails if the spec cannot be read, is invalid, or
/// has no table for the language.
pub fn generate_file(spec_path: &Path, lang: Lang, out_dir: &Path) -> Result<()> {
    let text = fs::read_to_string(spec_path)
        .with_context(|| format!("cannot read {}", spec_path.display()))?;
    let spec = spec::parse(&text).with_context(|| spec_path.display().to_string())?;
    let spec_name = spec_path
        .file_name()
        .context("the spec path has no file name")?
        .to_string_lossy();
    let output = generate(&spec, &spec_name, lang)?;
    write_if_changed(&out_dir.join(&output.path), &output.content)
}

// Writes a file, creating its directories. Does nothing if the file already
// has this content.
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

/// Renders a template, failing on any undefined variable.
fn render(template: &str, context: impl Serialize) -> Result<String> {
    let mut env = Environment::new();
    env.set_syntax(
        SyntaxConfig::builder()
            .trim_blocks(true)
            .lstrip_blocks(true)
            .keep_trailing_newline(true)
            .build()?,
    );
    env.set_auto_escape_callback(|_| AutoEscape::None);
    env.set_undefined_behavior(UndefinedBehavior::Strict);
    Ok(env.render_str(template, minijinja::value::Serde(context))?)
}
