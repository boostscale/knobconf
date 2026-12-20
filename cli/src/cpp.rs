//! Generates the C++ header of a spec.

use std::path::PathBuf;

use anyhow::{Context as _, Result};
use serde::Serialize;

use crate::Output;
use crate::spec::{Spec, Value};

const TEMPLATE: &str = include_str!("templates/cpp.h.jinja");

#[derive(Serialize)]
struct Context<'a> {
    spec_name: &'a str,
    namespace: &'a str,
    includes: Vec<&'static str>,
    enums: Vec<Enum<'a>>,
    knobs: Vec<Knob<'a>>,
}

#[derive(Serialize)]
struct Enum<'a> {
    name: &'a str,
    values: &'a [String],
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
    let mut uses_ints = false;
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
                uses_ints = true;
                args.push(default.to_string());
                "std::int32_t"
            }
            Value::Int64 { default } => {
                uses_ints = true;
                // -9223372036854775808 is not a valid literal, because its
                // positive part overflows before the minus applies.
                args.push(if *default == i64::MIN {
                    "INT64_MIN".to_string()
                } else {
                    default.to_string()
                });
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
                enums.push(Enum { name, values });
                let names: Vec<String> = values.iter().map(|value| string_literal(value)).collect();
                args.push(format!("{name}::{default}"));
                args.push(format!("{{{}}}", names.join(", ")));
                name
            }
        };
        args.push(string_literal(&knob.doc));
        knobs.push(Knob {
            constant: &knob.constant,
            ty,
            args: args.join(",\n    "),
        });
    }

    let mut includes = Vec::new();
    if uses_ints {
        includes.push("cstdint");
    }
    includes.extend(["string", "unordered_map"]);
    let content = crate::render(
        TEMPLATE,
        Context {
            spec_name,
            namespace: &options.namespace,
            includes,
            enums,
            knobs,
        },
    )?;
    Ok(Output {
        path: PathBuf::from(&options.header),
        content,
    })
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
