//! Generates the Rust module of a spec, with its runtime.

use std::collections::HashMap;
use std::path::PathBuf;

use anyhow::{Context as _, Result, bail};
use heck::ToUpperCamelCase;
use serde::Serialize;

use crate::checks;
use crate::spec::{Spec, Value};
use crate::{Lang, Output};

const TEMPLATE: &str = include_str!("Module.rs.jinja");
/// The part of the generated module that does not depend on the spec. Not a
/// module of this crate: its text is copied into each generated module.
const RUNTIME: &str = include_str!("Runtime.rs");

#[derive(Serialize)]
struct Context<'a> {
    spec_name: &'a str,
    /// The spec's prefix, as a string literal.
    prefix: String,
    enums: Vec<Enum>,
    knobs: Vec<Knob<'a>>,
    runtime: &'static str,
}

#[derive(Serialize)]
struct Enum {
    name: String,
    doc: String,
    variants: Vec<Variant>,
    /// The `expected()` message as a string literal.
    expected: String,
}

#[derive(Serialize)]
struct Variant {
    /// The value in upper camel case, as Rust names enum variants.
    name: String,
    /// The value as a string literal.
    string: String,
}

#[derive(Serialize)]
struct Knob<'a> {
    constant: &'a str,
    ty: String,
    key: String,
    /// The string form of the default, as a string literal.
    default: String,
    /// The spec's doc, as a string literal.
    doc: String,
    /// The doc of the static, with the bounds of the values, as a string
    /// literal.
    doc_comment: String,
    /// The checks, as a slice expression.
    checks: String,
}

pub fn generate(spec: &Spec, spec_name: &str) -> Result<Output> {
    let options = spec.rust.as_ref().context("the spec has no [rust] table")?;
    let mut enums = Vec::new();
    let mut knobs = Vec::new();
    for knob in &spec.knobs {
        let (ty, default) = match &knob.value {
            Value::Bool { default } => ("bool".to_string(), default.to_string()),
            Value::Int32 { default } => ("i32".to_string(), default.to_string()),
            Value::Int64 { default } => ("i64".to_string(), default.to_string()),
            // The form the runtime's f64::to_knob_string produces.
            Value::Double { default } => ("f64".to_string(), format!("{default:?}")),
            Value::String { default } => ("::std::string::String".to_string(), default.clone()),
            Value::Enum {
                name,
                values,
                default,
            } => {
                enums.push(enum_context(name, values, &knob.constant)?);
                (name.clone(), default.clone())
            }
        };
        let checks: Vec<String> = knob
            .checks
            .iter()
            .map(|check| {
                format!(
                    "Check::new(|v: &{ty}| {}, {})",
                    check.condition(Lang::Rust, knob.value.ty()),
                    string_literal(&check.describe())
                )
            })
            .collect();
        knobs.push(Knob {
            constant: &knob.constant,
            key: string_literal(&knob.key),
            default: string_literal(&default),
            doc: string_literal(&knob.doc),
            doc_comment: string_literal(&match checks::sentence(&knob.checks) {
                Some(sentence) => format!("{} {sentence}", knob.doc),
                None => knob.doc.clone(),
            }),
            checks: format!("&[{}]", checks.join(", ")),
            ty,
        });
    }
    let content = crate::render(
        TEMPLATE,
        Context {
            spec_name,
            prefix: string_literal(&spec.prefix),
            enums,
            knobs,
            runtime: RUNTIME,
        },
    )?;
    Ok(Output {
        path: PathBuf::from(&options.file),
        content,
    })
}

/// Returns the context of an enum. Fails if two of its values have the same
/// Rust name, such as `A_B` and `AB`.
fn enum_context(name: &str, values: &[String], constant: &str) -> Result<Enum> {
    let mut names: HashMap<String, &str> = HashMap::new();
    let mut variants = Vec::new();
    for value in values {
        let variant = value.to_upper_camel_case();
        if let Some(other) = names.insert(variant.clone(), value) {
            bail!(
                "enum {name}: values '{other}' and '{value}' both become the Rust variant {variant}"
            );
        }
        variants.push(Variant {
            name: variant,
            string: string_literal(value),
        });
    }
    Ok(Enum {
        name: name.to_string(),
        doc: string_literal(&format!("The values of [`{constant}`].")),
        variants,
        expected: string_literal(&format!("one of {}", values.join(", "))),
    })
}

/// Returns a Rust string literal of `s`.
fn string_literal(s: &str) -> String {
    // Rust's Debug form of a str is a valid string literal of it.
    format!("{s:?}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rejects_variants_with_the_same_rust_name() {
        let values = [
            "FOO_BAR".to_string(),
            "FOOBAR".to_string(),
            "FOO__BAR".to_string(),
        ];
        let message = format!("{:#}", enum_context("Mode", &values, "MODE").err().unwrap());
        assert!(
            message.contains("'FOO_BAR' and 'FOO__BAR' both become the Rust variant FooBar"),
            "{message}"
        );
    }
}
