//! The kinds of checks that a knob's `check` table can hold. See the Checks
//! section of docs/spec.md.

mod compare;
mod length;

use std::fmt::Debug;

use anyhow::{Context, Result, ensure};

use crate::Lang;
use crate::spec::{Type, Value};

/// A kind of check: a key of a knob's `check` table. Adding a kind is adding
/// one of these to KINDS; the spec format, the generators and the runtimes need
/// no change.
pub struct Kind {
    /// The key in the `check` table.
    pub name: &'static str,
    /// The knob types it applies to.
    pub types: &'static [Type],
    /// Returns the check that the key's value in a spec gives a knob of type
    /// `ty`. Fails if the value is not valid for this kind.
    pub parse: fn(value: &toml::Value, ty: Type) -> Result<Box<dyn Check>>,
}

/// A check of a knob, with what its kind read from the spec.
pub trait Check: Debug {
    /// Returns whether the knob's default meets this check.
    fn holds(&self, default: &Value) -> bool;

    /// Returns the condition that a value `v` of type `ty` must meet, in
    /// `lang`: `v` is a const reference in C++, a reference in Rust, and a
    /// boxed value in Java.
    fn condition(&self, lang: Lang, ty: Type) -> String;

    /// Returns what values must be, completing "a value ...", such as ">= 1".
    fn describe(&self) -> String;
}

/// Every kind of check, in the order that generated code checks them.
pub const KINDS: &[Kind] = &[
    compare::GT,
    compare::GTE,
    compare::LT,
    compare::LTE,
    length::MIN_LEN,
    length::MAX_LEN,
];

/// Returns the checks of a knob as a sentence for generated docs, such as
/// "Must be >= 1 and < 1024.", or None if it has none.
pub fn sentence(checks: &[Box<dyn Check>]) -> Option<String> {
    let descriptions: Vec<String> = checks.iter().map(|check| check.describe()).collect();
    (!descriptions.is_empty()).then(|| format!("Must be {}.", descriptions.join(" and ")))
}

/// Returns the checks of a knob's `check` table, in the order of KINDS. Fails
/// on an unknown kind, a kind that does not apply to the knob's type, an
/// invalid value, or a default that does not meet a check, so the values a
/// knob allows are never none.
pub(crate) fn parse(table: &toml::Table, value: &Value) -> Result<Vec<Box<dyn Check>>> {
    for name in table.keys() {
        let kind = KINDS
            .iter()
            .find(|kind| kind.name == name)
            .with_context(|| format!("check: unknown kind '{name}'"))?;
        ensure!(
            kind.types.contains(&value.ty()),
            "check: '{name}' does not apply to a knob of type {:?}",
            value.ty()
        );
    }
    let mut checks = Vec::new();
    for kind in KINDS {
        let Some(spec_value) = table.get(kind.name) else {
            continue;
        };
        let check = (kind.parse)(spec_value, value.ty())
            .with_context(|| format!("check: '{}' = {spec_value}", kind.name))?;
        ensure!(
            check.holds(value),
            "the default must meet check '{}' = {spec_value}",
            kind.name
        );
        checks.push(check);
    }
    Ok(checks)
}
