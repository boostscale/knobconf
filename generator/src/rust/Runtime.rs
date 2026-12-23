// The runtime: the part of every generated module that does not depend on its
// spec. It names core and std items by their full paths, so that no enum of the
// spec can shadow them.

/// The type of an entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Type {
    Bool,
    Int32,
    Int64,
    Double,
    String,
    Enum,
}

/// An error from parsing a value, or a map of values, of this module's
/// entries.
#[derive(Clone, Debug)]
pub struct Error {
    message: ::std::string::String,
}

impl ::core::fmt::Display for Error {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.write_str(&self.message)
    }
}

impl ::std::error::Error for Error {}

/// A type that knobs can have: bool, i32, i64, f64, String, or an enum of this
/// module.
pub trait Value:
    ::core::clone::Clone + ::core::marker::Send + ::core::marker::Sync + 'static
{
    /// The type of the entries of this value type.
    const TYPE: Type;

    /// Returns the value of a string form, or None if `s` is not one.
    fn from_knob_str(s: &str) -> ::core::option::Option<Self>;

    /// Returns the string form of this value.
    fn to_knob_string(&self) -> ::std::string::String;

    /// Returns what the valid string forms are, for error messages.
    fn expected() -> ::std::string::String;
}

impl Value for bool {
    const TYPE: Type = Type::Bool;

    fn from_knob_str(s: &str) -> ::core::option::Option<Self> {
        match s {
            "true" => ::core::option::Option::Some(true),
            "false" => ::core::option::Option::Some(false),
            _ => ::core::option::Option::None,
        }
    }

    fn to_knob_string(&self) -> ::std::string::String {
        ::std::string::String::from(if *self { "true" } else { "false" })
    }

    fn expected() -> ::std::string::String {
        ::std::string::String::from("true or false")
    }
}

impl Value for i32 {
    const TYPE: Type = Type::Int32;

    fn from_knob_str(s: &str) -> ::core::option::Option<Self> {
        if is_number(s, false) { s.parse().ok() } else { ::core::option::Option::None }
    }

    fn to_knob_string(&self) -> ::std::string::String {
        ::std::format!("{self}")
    }

    fn expected() -> ::std::string::String {
        ::std::string::String::from("an int32")
    }
}

impl Value for i64 {
    const TYPE: Type = Type::Int64;

    fn from_knob_str(s: &str) -> ::core::option::Option<Self> {
        if is_number(s, false) { s.parse().ok() } else { ::core::option::Option::None }
    }

    fn to_knob_string(&self) -> ::std::string::String {
        ::std::format!("{self}")
    }

    fn expected() -> ::std::string::String {
        ::std::string::String::from("an int64")
    }
}

impl Value for f64 {
    const TYPE: Type = Type::Double;

    fn from_knob_str(s: &str) -> ::core::option::Option<Self> {
        if is_number(s, true) {
            s.parse::<f64>().ok().filter(|value| value.is_finite())
        } else {
            ::core::option::Option::None
        }
    }

    // The shortest form that parses back to the same value.
    fn to_knob_string(&self) -> ::std::string::String {
        ::std::format!("{self:?}")
    }

    fn expected() -> ::std::string::String {
        ::std::string::String::from("a finite double")
    }
}

impl Value for ::std::string::String {
    const TYPE: Type = Type::String;

    fn from_knob_str(s: &str) -> ::core::option::Option<Self> {
        ::core::option::Option::Some(::std::string::String::from(s))
    }

    fn to_knob_string(&self) -> ::std::string::String {
        self.clone()
    }

    fn expected() -> ::std::string::String {
        ::std::string::String::from("a string")
    }
}

// Returns whether `s` matches -?(0|[1-9][0-9]*), followed by
// (\.[0-9]+)?([eE][-+]?[0-9]+)? if `real`.
fn is_number(s: &str, real: bool) -> bool {
    let bytes = s.as_bytes();
    let mut i = 0;
    // Returns how many digits start at `i`, and moves `i` past them.
    let digits = |i: &mut usize| {
        let start = *i;
        while *i < bytes.len() && bytes[*i].is_ascii_digit() {
            *i += 1;
        }
        *i - start
    };
    if i < bytes.len() && bytes[i] == b'-' {
        i += 1;
    }
    let start = i;
    let count = digits(&mut i);
    if count == 0 || (count > 1 && bytes[start] == b'0') {
        return false;
    }
    if real {
        if i < bytes.len() && bytes[i] == b'.' {
            i += 1;
            if digits(&mut i) == 0 {
                return false;
            }
        }
        if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
            i += 1;
            if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
                i += 1;
            }
            if digits(&mut i) == 0 {
                return false;
            }
        }
    }
    i == bytes.len()
}

/// The part of an entry that does not depend on its value type, so that
/// [`entries`] can hold entries of every type.
pub trait EntryBase: ::core::marker::Sync {
    fn key(&self) -> &'static str;

    fn doc(&self) -> &'static str;

    fn value_type(&self) -> Type;

    /// Returns the string form of the default.
    fn default_string(&self) -> &'static str;

    #[doc(hidden)]
    fn parse_any(&self, s: &str) -> ::core::result::Result<::std::sync::Arc<dyn ::core::any::Any + ::core::marker::Send + ::core::marker::Sync>, Error>;

    #[doc(hidden)]
    fn format_any(&self, value: &::std::sync::Arc<dyn ::core::any::Any + ::core::marker::Send + ::core::marker::Sync>) -> ::std::string::String;
}

/// A condition that the values of an entry must meet, with its description.
/// Only this module creates checks, for its entries.
pub struct Check<T: 'static> {
    holds: fn(&T) -> bool,
    description: &'static str,
}

impl<T> Check<T> {
    const fn new(holds: fn(&T) -> bool, description: &'static str) -> Self {
        Self { holds, description }
    }

    /// Returns whether a value meets this check.
    pub fn holds(&self, value: &T) -> bool {
        (self.holds)(value)
    }

    /// Returns what values must be, such as ">= 1".
    pub fn description(&self) -> &'static str {
        self.description
    }
}

/// A knob: a typed configuration entry with a key, a default and a doc. Only
/// this module creates entries, as its statics.
///
/// Every value has a string form, the form it takes in a configuration map.
/// [`Entry::parse`] accepts exactly the string forms of the knobconf spec
/// format, and [`Entry::format`] produces them.
pub struct Entry<T: Value> {
    key: &'static str,
    // Its string form, because String values cannot be built in a static.
    // knobconf checked that it parses.
    default: &'static str,
    doc: &'static str,
    checks: &'static [Check<T>],
}

impl<T: Value> Entry<T> {
    const fn new(
        key: &'static str,
        default: &'static str,
        doc: &'static str,
        checks: &'static [Check<T>],
    ) -> Self {
        Self {
            key,
            default,
            doc,
            checks,
        }
    }

    pub fn key(&self) -> &'static str {
        self.key
    }

    pub fn doc(&self) -> &'static str {
        self.doc
    }

    pub fn default_value(&self) -> T {
        T::from_knob_str(self.default).expect("knobconf checked the default")
    }

    /// Returns the value of a string form. Fails if `s` is not a valid string
    /// form of this entry, or its value does not meet the entry's checks.
    pub fn parse(&self, s: &str) -> ::core::result::Result<T, Error> {
        let value = T::from_knob_str(s).ok_or_else(|| self.invalid(s, &T::expected()))?;
        self.check_value(&value, s)?;
        ::core::result::Result::Ok(value)
    }

    /// Returns the string form of a value.
    pub fn format(&self, value: &T) -> ::std::string::String {
        value.to_knob_string()
    }

    // Fails, naming `s` as the value, if `value` does not meet a check.
    fn check_value(&self, value: &T, s: &str) -> ::core::result::Result<(), Error> {
        match self.checks.iter().find(|check| !check.holds(value)) {
            ::core::option::Option::Some(check) => ::core::result::Result::Err(self.invalid(
                s,
                &::std::format!("a value {}", check.description()),
            )),
            ::core::option::Option::None => ::core::result::Result::Ok(()),
        }
    }

    fn invalid(&self, s: &str, expected: &str) -> Error {
        Error {
            message: ::std::format!(
                "Invalid value '{s}' for knob '{}', expected {expected}",
                self.key
            ),
        }
    }
}

impl<T: Value> EntryBase for Entry<T> {
    fn key(&self) -> &'static str {
        self.key
    }

    fn doc(&self) -> &'static str {
        self.doc
    }

    fn value_type(&self) -> Type {
        T::TYPE
    }

    fn default_string(&self) -> &'static str {
        self.default
    }

    fn parse_any(&self, s: &str) -> ::core::result::Result<::std::sync::Arc<dyn ::core::any::Any + ::core::marker::Send + ::core::marker::Sync>, Error> {
        let value: ::std::sync::Arc<dyn ::core::any::Any + ::core::marker::Send + ::core::marker::Sync> = ::std::sync::Arc::new(self.parse(s)?);
        ::core::result::Result::Ok(value)
    }

    fn format_any(&self, value: &::std::sync::Arc<dyn ::core::any::Any + ::core::marker::Send + ::core::marker::Sync>) -> ::std::string::String {
        self.format(value.downcast_ref::<T>().expect("set through this entry"))
    }
}

/// An immutable set of values for the entries of this module. A knob with no
/// value set reads as its default.
#[derive(Clone)]
pub struct Knobs {
    values: ::std::collections::HashMap<&'static str, ::std::sync::Arc<dyn ::core::any::Any + ::core::marker::Send + ::core::marker::Sync>>,
}

impl Knobs {
    /// Returns the value set for the entry, or its default if none is set.
    pub fn get<T: Value>(&self, entry: &Entry<T>) -> T {
        match self.values.get(entry.key) {
            ::core::option::Option::Some(value) => value
                .downcast_ref::<T>()
                .expect("set through this entry")
                .clone(),
            ::core::option::Option::None => entry.default_value(),
        }
    }

    /// Returns the string forms of the values that are set. Knobs with no
    /// value set are left out.
    pub fn to_map(&self) -> ::std::collections::HashMap<::std::string::String, ::std::string::String> {
        entries()
            .iter()
            .filter_map(|entry| {
                self.values.get(entry.key()).map(|value| {
                    (::std::string::String::from(entry.key()), entry.format_any(value))
                })
            })
            .collect()
    }

    /// Returns a builder holding the same values.
    pub fn to_builder(&self) -> KnobsBuilder {
        KnobsBuilder {
            values: self.values.clone(),
        }
    }
}

impl ::core::fmt::Debug for Knobs {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.debug_map().entries(self.to_map()).finish()
    }
}

/// A builder of [`Knobs`].
pub struct KnobsBuilder {
    values: ::std::collections::HashMap<&'static str, ::std::sync::Arc<dyn ::core::any::Any + ::core::marker::Send + ::core::marker::Sync>>,
}

impl KnobsBuilder {
    /// Sets the value of an entry and returns this builder.
    ///
    /// # Panics
    ///
    /// If the value does not meet the entry's checks.
    pub fn set<T: Value>(mut self, entry: &Entry<T>, value: T) -> Self {
        if !entry.checks.is_empty() {
            entry
                .check_value(&value, &entry.format(&value))
                .unwrap_or_else(|error| ::core::panic!("{error}"));
        }
        self.values.insert(entry.key, ::std::sync::Arc::new(value));
        self
    }

    /// Returns the knobs.
    pub fn build(self) -> Knobs {
        Knobs {
            values: self.values,
        }
    }
}

/// Returns the knobs in a map of string forms. Fails on an unknown key or an
/// invalid value.
pub fn parse<K: ::core::convert::AsRef<str>, V: ::core::convert::AsRef<str>>(
    map: impl ::core::iter::IntoIterator<Item = (K, V)>,
) -> ::core::result::Result<Knobs, Error> {
    let mut values = ::std::collections::HashMap::new();
    for (key, value) in map {
        let (key, value) = (key.as_ref(), value.as_ref());
        let entry = entries()
            .iter()
            .find(|entry| entry.key() == key)
            .ok_or_else(|| Error {
                message: ::std::format!("Unknown knob '{key}'"),
            })?;
        values.insert(entry.key(), entry.parse_any(value)?);
    }
    ::core::result::Result::Ok(Knobs { values })
}

/// Returns the knobs in the entries of a map whose keys start with the prefix
/// of this module's keys, and ignores the other entries, so the map can hold
/// the entries of other systems too. Fails on an unknown key with the prefix
/// or an invalid value.
pub fn parse_by_prefix<K: ::core::convert::AsRef<str>, V: ::core::convert::AsRef<str>>(
    map: impl ::core::iter::IntoIterator<Item = (K, V)>,
) -> ::core::result::Result<Knobs, Error> {
    parse(
        map.into_iter()
            .filter(|(key, _)| key.as_ref().starts_with(__PREFIX)),
    )
}

/// Returns a builder with no knob set.
pub fn builder() -> KnobsBuilder {
    KnobsBuilder {
        values: ::std::collections::HashMap::new(),
    }
}
