//! Generates typed configuration entries for several languages from one spec.

mod cpp;
mod java;
pub mod spec;

use std::path::PathBuf;

use anyhow::Result;
use minijinja::syntax::SyntaxConfig;
use minijinja::{AutoEscape, Environment, UndefinedBehavior};
use serde::Serialize;

use crate::spec::Spec;

/// A language that knobconf generates code for.
#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum Lang {
    Cpp,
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
        Lang::Java => java::generate(spec, spec_name),
    }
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
