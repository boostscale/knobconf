//! The Cargo integration: generating the Rust module of a spec from a build
//! script.

use std::path::Path;

use anyhow::{Context, Result};

use crate::{Lang, generate_file};

/// Generates the Rust module of a spec into Cargo's `OUT_DIR`.
///
/// `spec_path` is relative to the package root, like every path in a build
/// script. The module is written to `$OUT_DIR/<file>`, where `file` is the
/// `[rust]` table's, for the package to include with
/// `include!(concat!(env!("OUT_DIR"), "/<file>"))`. Also tells Cargo to run the
/// build script again when the spec changes. Fails as [`generate_file`] does,
/// or if `OUT_DIR` is not set because no build script runs this.
pub fn generate(spec_path: impl AsRef<Path>) -> Result<()> {
    let spec_path = spec_path.as_ref();
    let out_dir = std::env::var_os("OUT_DIR")
        .context("OUT_DIR is not set; call knobconf::cargo::generate() from a build script")?;
    println!("cargo:rerun-if-changed={}", spec_path.display());
    generate_file(spec_path, Lang::Rust, Path::new(&out_dir))
}
