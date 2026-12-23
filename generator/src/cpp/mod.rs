//! Generates the C++ header of a spec.

use std::path::PathBuf;

use anyhow::{Context as _, Result};
use serde::Serialize;

use crate::spec::{Spec, Value};
use crate::{Lang, Output};

const TEMPLATE: &str = include_str!("Header.h.jinja");
/// The part of the generated header that does not depend on the spec, before
/// and after its knobs.
const RUNTIME_HEAD: &str = include_str!("RuntimeHead.h");
const RUNTIME_TAIL: &str = include_str!("RuntimeTail.h");

#[derive(Serialize)]
struct Context<'a> {
    spec_name: &'a str,
    /// The spec's prefix, as a string literal.
    prefix: String,
    namespace: &'a str,
    runtime_head: &'static str,
    runtime_tail: &'static str,
    enums: Vec<Enum<'a>>,
    knobs: Vec<Knob<'a>>,
}

#[derive(Serialize)]
struct Enum<'a> {
    name: &'a str,
    values: &'a [String],
    /// The constant of the knob that declares the enum.
    constant: &'a str,
}

#[derive(Serialize)]
struct Knob<'a> {
    constant: &'a str,
    ty: &'a str,
    /// The constructor arguments, joined into one string.
    args: String,
}

pub fn generate(spec: &Spec, spec_name: &str) -> Result<Output> {
    let options = spec.cpp.as_ref().context("the spec has no [cpp] table")?;
    let mut enums = Vec::new();
    let mut knobs = Vec::new();
    for knob in &spec.knobs {
        let mut args = vec![string_literal(&knob.key)];
        let ty = match &knob.value {
            Value::Bool { default } => {
                args.push(default.to_string());
                "bool"
            }
            Value::Int32 { default } => {
                args.push(default.to_string());
                "std::int32_t"
            }
            Value::Int64 { default } => {
                args.push(int64_literal(*default));
                "std::int64_t"
            }
            Value::Double { default } => {
                args.push(format!("{default:?}"));
                "double"
            }
            Value::String { default } => {
                args.push(string_literal(default));
                "std::string"
            }
            Value::Enum {
                name,
                values,
                default,
            } => {
                enums.push(Enum {
                    name,
                    values,
                    constant: &knob.constant,
                });
                let names: Vec<String> = values.iter().map(|value| string_literal(value)).collect();
                args.push(format!("{name}::{default}"));
                args.push(format!("{{{}}}", names.join(", ")));
                name
            }
        };
        args.push(string_literal(&knob.doc));
        if !knob.checks.is_empty() {
            let checks: Vec<String> = knob
                .checks
                .iter()
                .map(|check| {
                    format!(
                        "Check<{ty}>([](const {ty}& v) {{ return {}; }}, {})",
                        check.condition(Lang::Cpp, knob.value.ty()),
                        string_literal(&check.describe())
                    )
                })
                .collect();
            args.push(format!("{{{}}}", checks.join(",\n     ")));
        }
        knobs.push(Knob {
            constant: &knob.constant,
            ty,
            args: args.join(",\n    "),
        });
    }

    let content = crate::render(
        TEMPLATE,
        Context {
            spec_name,
            prefix: string_literal(&spec.prefix),
            namespace: &options.namespace,
            runtime_head: RUNTIME_HEAD,
            runtime_tail: RUNTIME_TAIL,
            enums,
            knobs,
        },
    )?;
    Ok(Output {
        path: PathBuf::from(&options.header),
        content,
    })
}

/// Returns a C++ literal of `value`. -9223372036854775808 is not one, because
/// its positive part overflows before the minus applies.
fn int64_literal(value: i64) -> String {
    if value == i64::MIN {
        "INT64_MIN".to_string()
    } else {
        value.to_string()
    }
}

/// Returns a C++ string literal of `s`. Bytes outside printable ASCII become
/// octal escapes, so the literal holds the same UTF-8 bytes whatever source
/// encoding the compiler assumes.
fn string_literal(s: &str) -> String {
    let mut literal = String::from("\"");
    for byte in s.bytes() {
        match byte {
            b'\\' => literal.push_str("\\\\"),
            b'"' => literal.push_str("\\\""),
            b'\n' => literal.push_str("\\n"),
            b'\r' => literal.push_str("\\r"),
            b'\t' => literal.push_str("\\t"),
            0x20..=0x7e => literal.push(byte as char),
            _ => literal.push_str(&format!("\\{byte:03o}")),
        }
    }
    literal.push('"');
    literal
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_string_literal() {
        assert_eq!(string_literal("a\"b\\c\nd"), r#""a\"b\\c\nd""#);
        assert_eq!(string_literal("é\u{1}"), r#""\303\251\001""#);
    }
}
