//! Generates the Java class of a spec.

use std::path::PathBuf;

use anyhow::{Context as _, Result};
use serde::Serialize;

use crate::checks;
use crate::spec::{Spec, Value};
use crate::{Lang, Output};

const TEMPLATE: &str = include_str!("Class.java.jinja");
/// The part of the generated class that does not depend on the spec.
const RUNTIME: &str = include_str!("Runtime.java");

/// The width of a doc line, so that with its `   * ` prefix it fits in 80
/// columns.
const DOC_WIDTH: usize = 75;

#[derive(Serialize)]
struct Context<'a> {
    spec_name: &'a str,
    /// The spec's prefix, as a string literal.
    prefix: String,
    spec_name_doc: String,
    package: &'a str,
    class: &'a str,
    enums: Vec<Enum<'a>>,
    knobs: Vec<Knob<'a>>,
    /// The knob constants, joined into one string.
    constants: String,
    runtime: &'static str,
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
    doc: Vec<String>,
    ty: &'a str,
    factory: &'static str,
    /// The factory arguments, joined into one string.
    args: String,
}

pub fn generate(spec: &Spec, spec_name: &str) -> Result<Output> {
    let options = spec.java.as_ref().context("the spec has no [java] table")?;
    let mut enums = Vec::new();
    let mut knobs = Vec::new();
    for knob in &spec.knobs {
        let mut args = vec![string_literal(&knob.key)];
        let (ty, factory, default) = match &knob.value {
            Value::Bool { default } => ("java.lang.Boolean", "ofBool", default.to_string()),
            Value::Int32 { default } => ("java.lang.Integer", "ofInt32", default.to_string()),
            Value::Int64 { default } => ("java.lang.Long", "ofInt64", format!("{default}L")),
            Value::Double { default } => ("java.lang.Double", "ofDouble", format!("{default:?}")),
            Value::String { default } => ("java.lang.String", "ofString", string_literal(default)),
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
                args.push(format!("{name}.class"));
                (name.as_str(), "ofEnum", format!("{name}.{default}"))
            }
        };
        args.push(default);
        args.push(string_literal(&knob.doc));
        for check in &knob.checks {
            args.push(format!(
                "Check.of(v -> {}, {})",
                check.condition(Lang::Java, knob.value.ty()),
                string_literal(&check.describe())
            ));
        }
        let doc = match checks::sentence(&knob.checks) {
            Some(sentence) => format!("{} {sentence}", knob.doc),
            None => knob.doc.clone(),
        };
        let wrap_options = textwrap::Options::new(DOC_WIDTH).break_words(false);
        knobs.push(Knob {
            constant: &knob.constant,
            doc: textwrap::wrap(&doc_text(&doc), wrap_options)
                .into_iter()
                .map(String::from)
                .collect(),
            ty,
            factory,
            args: args.join(",\n          "),
        });
    }

    let constants: Vec<&str> = spec
        .knobs
        .iter()
        .map(|knob| knob.constant.as_str())
        .collect();
    let (package, class) = options.split();
    let content = crate::render(
        TEMPLATE,
        Context {
            spec_name,
            prefix: string_literal(&spec.prefix),
            spec_name_doc: doc_text(spec_name),
            package,
            class,
            enums,
            knobs,
            constants: constants.join(",\n              "),
            runtime: RUNTIME,
        },
    )?;
    let mut path: PathBuf = package.split('.').collect();
    path.push(format!("{class}.java"));
    Ok(Output { path, content })
}

/// Returns a Java string literal of `s`. Characters outside printable ASCII
/// become escapes, so the literal does not depend on the source encoding.
fn string_literal(s: &str) -> String {
    let mut literal = String::from("\"");
    for c in s.chars() {
        match c {
            '\\' => literal.push_str("\\\\"),
            '"' => literal.push_str("\\\""),
            '\n' => literal.push_str("\\n"),
            '\r' => literal.push_str("\\r"),
            '\t' => literal.push_str("\\t"),
            ' '..='~' => literal.push(c),
            // An octal escape, because javac turns a \u escape of a line
            // terminator into a real line break inside the literal.
            '\0'..='\u{7f}' => literal.push_str(&format!("\\{:03o}", c as u32)),
            _ => push_unicode_escapes(&mut literal, c),
        }
    }
    literal.push('"');
    literal
}

/// Returns `s` escaped for a Javadoc comment: HTML special characters become
/// entities, so do `@` (which would start a tag), `*/` (which would end the
/// comment) and `\` (which javac would read as the start of a \u escape).
/// Characters outside ASCII become \u escapes.
fn doc_text(s: &str) -> String {
    let mut text = String::new();
    let mut previous = '\0';
    for c in s.chars() {
        match c {
            '&' => text.push_str("&amp;"),
            '<' => text.push_str("&lt;"),
            '>' => text.push_str("&gt;"),
            '@' => text.push_str("&#64;"),
            '\\' => text.push_str("&#92;"),
            '/' if previous == '*' => text.push_str("&#47;"),
            '\0'..='\u{7f}' => text.push(c),
            _ => push_unicode_escapes(&mut text, c),
        }
        previous = c;
    }
    text
}

fn push_unicode_escapes(out: &mut String, c: char) {
    let mut units = [0u16; 2];
    for unit in c.encode_utf16(&mut units) {
        out.push_str(&format!("\\u{unit:04x}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_string_literal() {
        assert_eq!(string_literal("a\"b\\c\nd"), r#""a\"b\\c\nd""#);
        assert_eq!(string_literal("é\u{1}😀"), r#""\u00e9\001\ud83d\ude00""#);
    }

    #[test]
    fn test_doc_text() {
        assert_eq!(
            doc_text("a<b>&c @x */ C:\\u é"),
            r"a&lt;b&gt;&amp;c &#64;x *&#47; C:&#92;u \u00e9"
        );
    }
}
