//! Parses and checks a spec. See docs/spec.md for the format.

use std::collections::HashSet;

use anyhow::{Context, Result, bail, ensure};
use heck::ToShoutySnakeCase;
use regex::Regex;
use serde::Deserialize;

use crate::checks::{self, Check};

/// A spec that passed every check in docs/spec.md.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    // Declared so that deny_unknown_fields accepts it; parse() reads it on
    // its own.
    #[serde(rename = "knobconf")]
    _version: i64,
    pub prefix: String,
    pub cpp: Option<CppOptions>,
    pub rust: Option<RustOptions>,
    pub java: Option<JavaOptions>,
    #[serde(rename = "knob")]
    pub knobs: Vec<Knob>,
}

/// The `[cpp]` table of a spec.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CppOptions {
    pub namespace: String,
    pub header: String,
}

/// The `[rust]` table of a spec.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RustOptions {
    pub file: String,
}

/// The `[java]` table of a spec.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JavaOptions {
    pub class: String,
}

impl JavaOptions {
    /// Returns the package and the simple name of the class.
    pub fn split(&self) -> (&str, &str) {
        self.class.rsplit_once('.').expect("checked by parse()")
    }
}

/// One knob of a spec.
#[derive(Debug, Deserialize)]
pub struct Knob {
    pub key: String,
    pub doc: String,
    #[serde(flatten)]
    pub value: Value,
    /// The `check` table, as written.
    #[serde(default, rename = "check")]
    check_table: toml::Table,
    /// The key without the prefix, in upper snake case. Set by parse().
    #[serde(skip)]
    pub constant: String,
    /// The checks of the `check` table, in the order of checks::KINDS. Set by
    /// parse().
    #[serde(skip)]
    pub checks: Vec<Box<dyn Check>>,
}

/// The type of a knob together with its default.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
pub enum Value {
    Bool {
        default: bool,
    },
    Int32 {
        default: i32,
    },
    Int64 {
        default: i64,
    },
    Double {
        default: f64,
    },
    String {
        default: String,
    },
    Enum {
        #[serde(rename = "enum")]
        name: String,
        values: Vec<String>,
        default: String,
    },
}

/// The type of a knob.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    Bool,
    Int32,
    Int64,
    Double,
    String,
    Enum,
}

impl Value {
    pub fn ty(&self) -> Type {
        match self {
            Value::Bool { .. } => Type::Bool,
            Value::Int32 { .. } => Type::Int32,
            Value::Int64 { .. } => Type::Int64,
            Value::Double { .. } => Type::Double,
            Value::String { .. } => Type::String,
            Value::Enum { .. } => Type::Enum,
        }
    }
}

/// The names of the generated runtime types, which an enum declared next to
/// them cannot take.
const RESERVED_ENUM_NAMES: [&str; 8] = [
    "Check",
    "Entry",
    "EntryBase",
    "Error",
    "Knobs",
    "KnobsBuilder",
    "Type",
    "Value",
];

const SEGMENT: &str = "[a-z][A-Za-z0-9]*";
const IDENTIFIER: &str = "[A-Za-z_][A-Za-z0-9_]*";

/// Parses a spec from TOML text and checks it.
///
/// Fails on invalid TOML or on any spec that docs/spec.md does not allow.
pub fn parse(text: &str) -> Result<Spec> {
    // Reads the version on its own first, so that a spec of another version
    // fails on its version rather than on the fields it has.
    #[derive(Deserialize)]
    struct Version {
        knobconf: i64,
    }
    let version: Version = toml::from_str(text)?;
    ensure!(
        version.knobconf == 1,
        "unsupported spec format version {}, expected 1",
        version.knobconf
    );
    let mut spec: Spec = toml::from_str(text)?;
    ensure!(
        matches(&format!(r"({SEGMENT}\.)+"), &spec.prefix),
        "prefix '{}' must be segments matching {SEGMENT}, each followed by '.'",
        spec.prefix
    );
    if let Some(cpp) = &spec.cpp {
        check_cpp(cpp).context("[cpp]")?;
    }
    if let Some(rust) = &spec.rust {
        check_relative_path(&rust.file, ".rs").context("[rust]: file")?;
    }
    if let Some(java) = &spec.java {
        ensure!(
            matches(&format!(r"{IDENTIFIER}(\.{IDENTIFIER})+"), &java.class),
            "[java]: class '{}' must be a package and a class name, identifiers separated by '.'",
            java.class
        );
    }
    ensure!(!spec.knobs.is_empty(), "a spec needs at least one [[knob]]");

    let mut keys = HashSet::new();
    let mut constants = HashSet::new();
    let mut enums = HashSet::new();
    for knob in &mut spec.knobs {
        check_knob(&spec.prefix, knob).with_context(|| format!("knob '{}'", knob.key))?;
        ensure!(
            keys.insert(knob.key.clone()),
            "duplicate key '{}'",
            knob.key
        );
        ensure!(
            constants.insert(knob.constant.clone()),
            "knob '{}': constant name {} is already used by another knob",
            knob.key,
            knob.constant
        );
        if let Value::Enum { name, .. } = &knob.value {
            ensure!(
                enums.insert(name.clone()),
                "knob '{}': enum {name} is already declared by another knob",
                knob.key
            );
        }
    }
    if let Some(name) = enums.iter().find(|name| constants.contains(*name)) {
        bail!("enum {name} has the same name as a knob constant");
    }
    if let Some(java) = &spec.java {
        let (_, class) = java.split();
        ensure!(
            !enums.contains(class),
            "enum {class} has the same name as the Java class"
        );
    }
    Ok(spec)
}

fn check_cpp(cpp: &CppOptions) -> Result<()> {
    ensure!(
        matches(&format!("{IDENTIFIER}(::{IDENTIFIER})*"), &cpp.namespace),
        "namespace '{}' must be identifiers separated by '::'",
        cpp.namespace
    );
    check_relative_path(&cpp.header, ".h").context("header")
}

/// Checks that `path` is a relative path of [A-Za-z0-9_.-] segments separated
/// by '/', ending with `extension`.
fn check_relative_path(path: &str, extension: &str) -> Result<()> {
    ensure!(
        matches(r"[A-Za-z0-9_.-]+(/[A-Za-z0-9_.-]+)*", path)
            && path.ends_with(extension)
            && !path
                .split('/')
                .any(|segment| segment == "." || segment == ".."),
        "'{path}' must be a relative path of [A-Za-z0-9_.-] segments separated by '/', ending with '{extension}'"
    );
    Ok(())
}

fn check_knob(prefix: &str, knob: &mut Knob) -> Result<()> {
    let Some(rest) = knob.key.strip_prefix(prefix) else {
        bail!("the key must start with the prefix '{prefix}'");
    };
    ensure!(
        matches(&format!(r"{SEGMENT}(\.{SEGMENT})*"), rest),
        "the key must be the prefix followed by segments matching {SEGMENT}, separated by '.'"
    );
    knob.constant = rest.to_shouty_snake_case();
    knob.checks = checks::parse(&knob.check_table, &knob.value)?;
    ensure!(!knob.doc.trim().is_empty(), "doc must not be empty");
    match &knob.value {
        Value::Double { default } => ensure!(default.is_finite(), "default must be finite"),
        Value::Enum {
            name,
            values,
            default,
        } => {
            ensure!(
                matches("[A-Z][A-Za-z0-9]*", name),
                "enum name '{name}' must match [A-Z][A-Za-z0-9]*"
            );
            ensure!(
                !RESERVED_ENUM_NAMES.contains(&name.as_str()),
                "enum name '{name}' is reserved, like each of {}",
                RESERVED_ENUM_NAMES.join(", ")
            );
            ensure!(!values.is_empty(), "values must not be empty");
            let mut seen = HashSet::new();
            for value in values {
                ensure!(
                    matches("[A-Z][A-Z0-9_]*", value),
                    "enum value '{value}' must match [A-Z][A-Z0-9_]*"
                );
                ensure!(seen.insert(value), "duplicate enum value '{value}'");
            }
            ensure!(
                values.contains(default),
                "default '{default}' must be one of values"
            );
        }
        _ => {}
    }
    Ok(())
}

/// Returns whether all of `s` matches `pattern`.
fn matches(pattern: &str, s: &str) -> bool {
    Regex::new(&format!("^(?:{pattern})$")).unwrap().is_match(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = "knobconf = 1\nprefix = \"app.\"\n";

    fn knob(body: &str) -> String {
        format!("{HEADER}[[knob]]\n{body}\n")
    }

    fn error(text: &str) -> String {
        format!("{:#}", parse(text).unwrap_err())
    }

    #[test]
    fn test_constant_name() {
        let spec = parse(&format!(
            "{HEADER}\
             [[knob]]\nkey = \"app.init.logging.verboseLevel\"\ntype = \"int32\"\ndefault = 0\ndoc = \"d\"\n\
             [[knob]]\nkey = \"app.log4j\"\ntype = \"int32\"\ndefault = 0\ndoc = \"d\"\n\
             [[knob]]\nkey = \"app.maxHTTPSize\"\ntype = \"int32\"\ndefault = 0\ndoc = \"d\"\n"
        ))
        .unwrap();
        let constants: Vec<&str> = spec
            .knobs
            .iter()
            .map(|knob| knob.constant.as_str())
            .collect();
        assert_eq!(
            constants,
            ["INIT_LOGGING_VERBOSE_LEVEL", "LOG4J", "MAX_HTTP_SIZE"]
        );
    }

    #[test]
    fn test_parse_every_type() {
        let text = format!(
            "{HEADER}\
             [[knob]]\nkey = \"app.b\"\ntype = \"bool\"\ndefault = true\ndoc = \"d\"\n\
             [[knob]]\nkey = \"app.i\"\ntype = \"int32\"\ndefault = -2147483648\ndoc = \"d\"\n\
             [[knob]]\nkey = \"app.l\"\ntype = \"int64\"\ndefault = 9223372036854775807\ndoc = \"d\"\n\
             [[knob]]\nkey = \"app.d\"\ntype = \"double\"\ndefault = 2\ndoc = \"d\"\n\
             [[knob]]\nkey = \"app.s\"\ntype = \"string\"\ndefault = \"x\"\ndoc = \"d\"\n\
             [[knob]]\nkey = \"app.e\"\ntype = \"enum\"\nenum = \"Mode\"\nvalues = [\"A\", \"B_2\"]\ndefault = \"B_2\"\ndoc = \"d\"\n"
        );
        let spec = parse(&text).unwrap();
        let values: Vec<String> = spec
            .knobs
            .iter()
            .map(|knob| format!("{:?}", knob.value))
            .collect();
        assert_eq!(
            values,
            [
                "Bool { default: true }",
                "Int32 { default: -2147483648 }",
                "Int64 { default: 9223372036854775807 }",
                "Double { default: 2.0 }",
                "String { default: \"x\" }",
                "Enum { name: \"Mode\", values: [\"A\", \"B_2\"], default: \"B_2\" }",
            ]
        );
    }

    #[test]
    fn test_parse_checks() {
        let text = format!(
            "{HEADER}\
             [[knob]]\nkey = \"app.i\"\ntype = \"int32\"\ndefault = 4\ncheck = {{ gte = 1, lt = 1024 }}\ndoc = \"d\"\n\
             [[knob]]\nkey = \"app.d\"\ntype = \"double\"\ndefault = 0.5\ncheck = {{ gt = 0, lte = 1.0 }}\ndoc = \"d\"\n\
             [[knob]]\nkey = \"app.s\"\ntype = \"string\"\ndefault = \"ab\"\ncheck = {{ min_len = 2, max_len = 8 }}\ndoc = \"d\"\n"
        );
        let spec = parse(&text).unwrap();
        let describe = |knob: &Knob| -> Vec<String> {
            knob.checks.iter().map(|check| check.describe()).collect()
        };
        assert_eq!(describe(&spec.knobs[0]), [">= 1", "< 1024"]);
        assert_eq!(describe(&spec.knobs[1]), ["> 0", "<= 1"]);
        assert_eq!(
            describe(&spec.knobs[2]),
            ["of length >= 2", "of length <= 8"]
        );
        assert_eq!(
            checks::sentence(&spec.knobs[0].checks).unwrap(),
            "Must be >= 1 and < 1024."
        );
    }

    #[test]
    fn test_rejects_invalid_specs() {
        let ok = "key = \"app.a\"\ntype = \"int32\"\ndefault = 1\ndoc = \"d\"";
        let cases = [
            (
                "knobconf = 2\nnewField = 1\n".to_string(),
                "unsupported spec format version 2",
            ),
            (
                format!("knobconf = 1\nprefix = \"app\"\n[[knob]]\n{ok}"),
                "prefix 'app'",
            ),
            (
                format!("knobconf = 1\nprefix = \"App.\"\n[[knob]]\n{ok}"),
                "prefix 'App.'",
            ),
            (format!("{HEADER}extra = 1\n"), "unknown field `extra`"),
            (HEADER.to_string(), "missing field `knob`"),
            (format!("{HEADER}knob = []\n"), "at least one [[knob]]"),
            (
                format!("{HEADER}[cpp]\nnamespace = \"a::1b\"\nheader = \"a.h\"\n[[knob]]\n{ok}"),
                "namespace 'a::1b'",
            ),
            (
                format!("{HEADER}[cpp]\nnamespace = \"a\"\nheader = \"../a.h\"\n[[knob]]\n{ok}"),
                "'../a.h' must be a relative path",
            ),
            (
                format!("{HEADER}[rust]\nfile = \"config.txt\"\n[[knob]]\n{ok}"),
                "[rust]: file: 'config.txt' must be a relative path",
            ),
            (
                format!("{HEADER}[java]\nclass = \"Configs\"\n[[knob]]\n{ok}"),
                "class 'Configs'",
            ),
            (knob(&format!("{ok}\nextra = 1")), "unknown field `extra`"),
            (
                knob("key = \"other.a\"\ntype = \"int32\"\ndefault = 1\ndoc = \"d\""),
                "must start with the prefix",
            ),
            (
                knob("key = \"app.A\"\ntype = \"int32\"\ndefault = 1\ndoc = \"d\""),
                "segments matching",
            ),
            (
                knob("key = \"app.a\"\ntype = \"int32\"\ndefault = 1\ndoc = \" \""),
                "doc must not be empty",
            ),
            (
                knob("key = \"app.a\"\ntype = \"float\"\ndefault = 1\ndoc = \"d\""),
                "unknown variant `float`",
            ),
            (
                knob("key = \"app.a\"\ntype = \"bool\"\ndefault = 1\ndoc = \"d\""),
                "expected a boolean",
            ),
            (
                knob("key = \"app.a\"\ntype = \"int32\"\ndefault = 2147483648\ndoc = \"d\""),
                "expected i32",
            ),
            (
                knob("key = \"app.a\"\ntype = \"double\"\ndefault = inf\ndoc = \"d\""),
                "must be finite",
            ),
            (
                knob("key = \"app.a\"\ntype = \"string\"\ndefault = 1\ndoc = \"d\""),
                "expected a string",
            ),
            (
                knob(
                    "key = \"app.a\"\ntype = \"bool\"\ndefault = true\ncheck = { gte = 1 }\ndoc = \"d\"",
                ),
                "check: 'gte' does not apply to a knob of type Bool",
            ),
            (
                knob(
                    "key = \"app.a\"\ntype = \"int32\"\ndefault = 1\ncheck = { min_len = 1 }\ndoc = \"d\"",
                ),
                "check: 'min_len' does not apply to a knob of type Int32",
            ),
            (
                knob(
                    "key = \"app.a\"\ntype = \"string\"\ndefault = \"a\"\ncheck = { min_len = -1 }\ndoc = \"d\"",
                ),
                "must be an integer >= 0",
            ),
            (
                knob(
                    "key = \"app.a\"\ntype = \"string\"\ndefault = \"é\"\ncheck = { min_len = 2 }\ndoc = \"d\"",
                ),
                "the default must meet check 'min_len' = 2",
            ),
            (
                knob(
                    "key = \"app.a\"\ntype = \"string\"\ndefault = \"abc\"\ncheck = { max_len = 2 }\ndoc = \"d\"",
                ),
                "the default must meet check 'max_len' = 2",
            ),
            (
                knob(
                    "key = \"app.a\"\ntype = \"int32\"\ndefault = 1\ncheck = { min = 0 }\ndoc = \"d\"",
                ),
                "check: unknown kind 'min'",
            ),
            (
                knob(
                    "key = \"app.a\"\ntype = \"int32\"\ndefault = 1\ncheck = { gte = 2147483648 }\ndoc = \"d\"",
                ),
                "must be an int32",
            ),
            (
                knob(
                    "key = \"app.a\"\ntype = \"int64\"\ndefault = 1\ncheck = { gte = 0.5 }\ndoc = \"d\"",
                ),
                "must be a number of the knob's type",
            ),
            (
                knob(
                    "key = \"app.a\"\ntype = \"int64\"\ndefault = 4\ncheck = { gt = 5, lt = 3 }\ndoc = \"d\"",
                ),
                "the default must meet check 'gt' = 5",
            ),
            (
                knob(
                    "key = \"app.a\"\ntype = \"int32\"\ndefault = 0\ncheck = { gte = 1 }\ndoc = \"d\"",
                ),
                "the default must meet check 'gte' = 1",
            ),
            (
                knob(
                    "key = \"app.a\"\ntype = \"double\"\ndefault = 1.0\ncheck = { lt = 1.0 }\ndoc = \"d\"",
                ),
                "the default must meet check 'lt' = 1.0",
            ),
            (
                knob(
                    "key = \"app.a\"\ntype = \"double\"\ndefault = 1.0\ncheck = { lt = nan }\ndoc = \"d\"",
                ),
                "must be finite",
            ),
            (
                knob("key = \"app.a\"\ntype = \"int32\"\nenum = \"E\"\ndefault = 1\ndoc = \"d\""),
                "unknown field `enum`",
            ),
            (
                knob(
                    "key = \"app.a\"\ntype = \"enum\"\nvalues = [\"A\"]\ndefault = \"A\"\ndoc = \"d\"",
                ),
                "missing field `enum`",
            ),
            (
                knob(
                    "key = \"app.a\"\ntype = \"enum\"\nenum = \"e\"\nvalues = [\"A\"]\ndefault = \"A\"\ndoc = \"d\"",
                ),
                "enum name 'e'",
            ),
            (
                knob(
                    "key = \"app.a\"\ntype = \"enum\"\nenum = \"Knobs\"\nvalues = [\"A\"]\ndefault = \"A\"\ndoc = \"d\"",
                ),
                "enum name 'Knobs' is reserved",
            ),
            (
                knob(
                    "key = \"app.a\"\ntype = \"enum\"\nenum = \"E\"\nvalues = []\ndefault = \"A\"\ndoc = \"d\"",
                ),
                "values must not be empty",
            ),
            (
                knob(
                    "key = \"app.a\"\ntype = \"enum\"\nenum = \"E\"\nvalues = [\"a\"]\ndefault = \"a\"\ndoc = \"d\"",
                ),
                "enum value 'a'",
            ),
            (
                knob(
                    "key = \"app.a\"\ntype = \"enum\"\nenum = \"E\"\nvalues = [\"A\", \"A\"]\ndefault = \"A\"\ndoc = \"d\"",
                ),
                "duplicate enum value",
            ),
            (
                knob(
                    "key = \"app.a\"\ntype = \"enum\"\nenum = \"E\"\nvalues = [\"A\"]\ndefault = \"B\"\ndoc = \"d\"",
                ),
                "must be one of values",
            ),
            (
                format!("{}[[knob]]\n{ok}\n", knob(ok)),
                "duplicate key 'app.a'",
            ),
            (
                format!(
                    "{}[[knob]]\nkey = \"app.b.c\"\ntype = \"int32\"\ndefault = 1\ndoc = \"d\"\n",
                    knob("key = \"app.bC\"\ntype = \"int32\"\ndefault = 1\ndoc = \"d\"")
                ),
                "constant name B_C is already used",
            ),
            (
                format!(
                    "{}[[knob]]\nkey = \"app.b\"\ntype = \"enum\"\nenum = \"E\"\nvalues = [\"A\"]\ndefault = \"A\"\ndoc = \"d\"\n",
                    knob(
                        "key = \"app.a\"\ntype = \"enum\"\nenum = \"E\"\nvalues = [\"A\"]\ndefault = \"A\"\ndoc = \"d\""
                    )
                ),
                "enum E is already declared",
            ),
            (
                knob(
                    "key = \"app.e\"\ntype = \"enum\"\nenum = \"E\"\nvalues = [\"A\"]\ndefault = \"A\"\ndoc = \"d\"",
                ),
                "enum E has the same name as a knob constant",
            ),
            (
                format!(
                    "{HEADER}[java]\nclass = \"a.Mode\"\n[[knob]]\nkey = \"app.a\"\ntype = \"enum\"\nenum = \"Mode\"\nvalues = [\"A\"]\ndefault = \"A\"\ndoc = \"d\"\n"
                ),
                "same name as the Java class",
            ),
        ];
        for (text, expected) in cases {
            let message = error(&text);
            assert!(
                message.contains(expected),
                "expected '{expected}' in '{message}' for:\n{text}"
            );
        }
    }
}
