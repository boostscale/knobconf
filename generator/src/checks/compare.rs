//! The comparisons gt, gte, lt and lte: numbers ordered against a bound.

use std::cmp::Ordering;
use std::fmt::{self, Display};

use anyhow::{Result, bail, ensure};

use crate::Lang;
use crate::checks::{Check, Kind};
use crate::spec::{Type, Value};

const NUMBERS: &[Type] = &[Type::Int32, Type::Int64, Type::Double];

pub const GT: Kind = Kind {
    name: "gt",
    types: NUMBERS,
    parse: |value, ty| parse(Op::Gt, value, ty),
};

pub const GTE: Kind = Kind {
    name: "gte",
    types: NUMBERS,
    parse: |value, ty| parse(Op::Gte, value, ty),
};

pub const LT: Kind = Kind {
    name: "lt",
    types: NUMBERS,
    parse: |value, ty| parse(Op::Lt, value, ty),
};

pub const LTE: Kind = Kind {
    name: "lte",
    types: NUMBERS,
    parse: |value, ty| parse(Op::Lte, value, ty),
};

#[derive(Clone, Copy, Debug)]
enum Op {
    Gt,
    Gte,
    Lt,
    Lte,
}

impl Op {
    // The operator, which C++, Rust and Java write alike.
    fn symbol(self) -> &'static str {
        match self {
            Op::Gt => ">",
            Op::Gte => ">=",
            Op::Lt => "<",
            Op::Lte => "<=",
        }
    }

    // Returns whether a value that compares with the bound as `ordering`
    // meets this operator.
    fn accepts(self, ordering: Ordering) -> bool {
        match self {
            Op::Gt => ordering == Ordering::Greater,
            Op::Gte => ordering != Ordering::Less,
            Op::Lt => ordering == Ordering::Less,
            Op::Lte => ordering != Ordering::Greater,
        }
    }
}

/// A number of the knob's type.
#[derive(Clone, Copy, Debug)]
enum Number {
    Int(i64),
    Double(f64),
}

/// Writes the number as in docs and errors: a double without its fraction if
/// it is whole, such as 1 for 1.0.
impl Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Number::Int(value) => write!(f, "{value}"),
            Number::Double(value) => write!(f, "{value}"),
        }
    }
}

/// A knob's values compared with a bound.
#[derive(Debug)]
struct Compare {
    op: Op,
    bound: Number,
}

impl Check for Compare {
    fn holds(&self, default: &Value) -> bool {
        let ordering = match (default, self.bound) {
            (Value::Int32 { default }, Number::Int(bound)) => i64::from(*default).cmp(&bound),
            (Value::Int64 { default }, Number::Int(bound)) => default.cmp(&bound),
            (Value::Double { default }, Number::Double(bound)) => default
                .partial_cmp(&bound)
                .expect("the spec checked that the default and the bound are finite"),
            _ => unreachable!("parse() made a bound of the knob's type"),
        };
        self.op.accepts(ordering)
    }

    fn condition(&self, lang: Lang, ty: Type) -> String {
        let value = match lang {
            Lang::Rust => "*v",
            Lang::Cpp | Lang::Java => "v",
        };
        let bound = match (lang, ty, self.bound) {
            // -9223372036854775808 is not a C++ literal, because its positive
            // part overflows before the minus applies.
            (Lang::Cpp, _, Number::Int(i64::MIN)) => "INT64_MIN".to_string(),
            (Lang::Java, Type::Int64, Number::Int(bound)) => format!("{bound}L"),
            (_, _, Number::Int(bound)) => bound.to_string(),
            (_, _, Number::Double(bound)) => format!("{bound:?}"),
        };
        format!("{value} {} {bound}", self.op.symbol())
    }

    fn describe(&self) -> String {
        format!("{} {}", self.op.symbol(), self.bound)
    }
}

// Returns the comparison by `op` with a bound, which must be a number of the
// knob's type `ty`.
fn parse(op: Op, value: &toml::Value, ty: Type) -> Result<Box<dyn Check>> {
    let bound = match (ty, value) {
        (Type::Int32, toml::Value::Integer(value)) => {
            ensure!(i32::try_from(*value).is_ok(), "must be an int32");
            Number::Int(*value)
        }
        (Type::Int64, toml::Value::Integer(value)) => Number::Int(*value),
        (Type::Double, toml::Value::Float(value)) => {
            ensure!(value.is_finite(), "must be finite");
            Number::Double(*value)
        }
        // Like a double default, an integer bound is a double.
        (Type::Double, toml::Value::Integer(value)) => Number::Double(*value as f64),
        _ => bail!("must be a number of the knob's type"),
    };
    Ok(Box::new(Compare { op, bound }))
}
