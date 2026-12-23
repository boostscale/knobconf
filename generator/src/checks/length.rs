//! The lengths min_len and max_len: strings whose length, in Unicode code
//! points, is within a bound. Code points count the same in every language,
//! unlike the bytes of C++ and Rust strings and the UTF-16 units of Java's.

use anyhow::{Result, bail};

use crate::Lang;
use crate::checks::{Check, Kind};
use crate::spec::{Type, Value};

pub const MIN_LEN: Kind = Kind {
    name: "min_len",
    types: &[Type::String],
    parse: |value, _| Ok(Box::new(MinLen(length_bound(value)?))),
};

pub const MAX_LEN: Kind = Kind {
    name: "max_len",
    types: &[Type::String],
    parse: |value, _| Ok(Box::new(MaxLen(length_bound(value)?))),
};

/// A string at least this many code points long.
#[derive(Debug)]
struct MinLen(i64);

impl Check for MinLen {
    fn holds(&self, default: &Value) -> bool {
        length(default) >= self.0
    }

    fn condition(&self, lang: Lang, _: Type) -> String {
        format!("{} >= {}", length_expression(lang), self.0)
    }

    fn describe(&self) -> String {
        format!("of length >= {}", self.0)
    }
}

/// A string at most this many code points long.
#[derive(Debug)]
struct MaxLen(i64);

impl Check for MaxLen {
    fn holds(&self, default: &Value) -> bool {
        length(default) <= self.0
    }

    fn condition(&self, lang: Lang, _: Type) -> String {
        format!("{} <= {}", length_expression(lang), self.0)
    }

    fn describe(&self) -> String {
        format!("of length <= {}", self.0)
    }
}

// Returns a length that a spec gives: an integer >= 0.
fn length_bound(value: &toml::Value) -> Result<i64> {
    match value {
        toml::Value::Integer(length) if *length >= 0 => Ok(*length),
        _ => bail!("must be an integer >= 0"),
    }
}

// Returns the length of a string default, in code points.
fn length(default: &Value) -> i64 {
    match default {
        // A length beyond i64 exceeds every bound.
        Value::String { default } => i64::try_from(default.chars().count()).unwrap_or(i64::MAX),
        _ => unreachable!("the spec checked that the knob is a string"),
    }
}

// Returns the length of `v`, in code points, as an expression of `lang`.
fn length_expression(lang: Lang) -> &'static str {
    match lang {
        // Counts the bytes that do not continue a UTF-8 sequence.
        Lang::Cpp => {
            "std::count_if(v.begin(), v.end(), [](char c) { return (static_cast<unsigned char>(c) & 0xC0) != 0x80; })"
        }
        Lang::Rust => "v.chars().count()",
        Lang::Java => "v.codePointCount(0, v.length())",
    }
}
