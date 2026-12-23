# knobconf spec format, version 1

A knobconf spec is a TOML 1.0 file, by convention named `<name>.knobs.toml`.
It defines a set of configuration entries ("knobs"). The `knobconf` CLI
generates code for each language from it, so every language sees the same
keys, types, defaults and docs.

## Example

```toml
knobconf = 1
prefix = "app."

[cpp]
namespace = "app::config"
header = "app/Config.h"

[rust]
file = "app_config.rs"

[java]
class = "com.example.app.AppConfig"

[[knob]]
key = "app.threads"
type = "int32"
default = 4
doc = "The number of worker threads."

[[knob]]
key = "app.cache.mode"
type = "enum"
enum = "CacheMode"
values = ["LRU", "LFU"]
default = "LRU"
doc = "How the cache evicts entries."
```

## Top-level fields

| Field      | Type    | Required | Meaning |
|------------|---------|----------|---------|
| `knobconf` | integer | yes      | The spec format version. Must be `1`. |
| `prefix`   | string  | yes      | The prefix of every key: one or more segments matching `[a-z][A-Za-z0-9]*`, each followed by `.`. |
| `cpp`      | table   | to generate C++  | See [C++](#c). |
| `rust`     | table   | to generate Rust | See [Rust](#rust). |
| `java`     | table   | to generate Java | See [Java](#java). |
| `knob`     | array of tables | yes | The knobs, at least one. Generated code keeps this order. |

The generator fails on any field this document does not define.

## Knob fields

| Field     | Type   | Required | Meaning |
|-----------|--------|----------|---------|
| `key`     | string | yes | The key. See [Keys](#keys). |
| `type`    | string | yes | One of `bool`, `int32`, `int64`, `double`, `string`, `enum`. |
| `default` | TOML value | yes | The value used when the key is unset. See [Types](#types). |
| `doc`     | string | yes | One or more sentences for the users of the knob. Must not be empty. |
| `enum`    | string | `enum` only | The name of the generated enum type, matching `[A-Z][A-Za-z0-9]*`. Each name is declared by exactly one knob, and differs from every constant name, from the Java class name and from the runtime's type names: `Check`, `Entry`, `EntryBase`, `Error`, `Knobs`, `KnobsBuilder`, `Type` and `Value`. |
| `values`  | array of strings | `enum` only | The enum values, at least one, unique, each matching `[A-Z][A-Z0-9_]*`. |
| `check`   | table  | no | Conditions that the values must meet. See [Checks](#checks). |

## Keys

A key is `prefix` followed by one or more segments separated by `.`. Each
segment matches `[a-z][A-Za-z0-9]*`. Keys are unique.

The constant name of a knob is its key without the prefix, in upper snake
case: the words are split at `.` and at camel-case boundaries, upper-cased
and joined with `_`. A run of capitals stays one word. For example:

| Key without the prefix       | Constant name                |
|------------------------------|------------------------------|
| `init.logging.verboseLevel`  | `INIT_LOGGING_VERBOSE_LEVEL` |
| `maxHTTPSize`                | `MAX_HTTP_SIZE`              |
| `log4j`                      | `LOG4J`                      |

Constant names are unique, so `a.bC` and `a.b.c` cannot both be keys.

## Types

Every value has a string form: the form it takes in a configuration map, so
in JNI calls, JSON or files. Parsing accepts exactly these forms in every
language, and formatting produces them.

| Type     | `default` in TOML | String form |
|----------|-------------------|-------------|
| `bool`   | boolean | `true` or `false`. |
| `int32`  | integer in the 32-bit signed range | `-?(0\|[1-9][0-9]*)`, in range. |
| `int64`  | integer | `-?(0\|[1-9][0-9]*)`, in range. |
| `double` | float or integer, finite | `-?(0\|[1-9][0-9]*)(\.[0-9]+)?([eE][-+]?[0-9]+)?`, finite. Formatting produces a form that parses back to the same value; its text differs between languages, for example `1e+20` in C++, `1e20` in Rust and `1.0E20` in Java. |
| `string` | string | The string itself. |
| `enum`   | string, one of `values` | One of `values`, case-sensitive. |

## Checks

A knob can limit its values with a `check` table:

```toml
[[knob]]
key = "app.threads"
type = "int32"
default = 4
check = { gte = 1, lt = 1024 }
doc = "The number of worker threads."
```

| Key       | Knob types | Value | Values must be |
|-----------|------------|-------|----------------|
| `gt`      | `int32`, `int64`, `double` | a number of the knob's type | greater than the bound. |
| `gte`     | `int32`, `int64`, `double` | a number of the knob's type | greater than or equal to the bound. |
| `lt`      | `int32`, `int64`, `double` | a number of the knob's type | less than the bound. |
| `lte`     | `int32`, `int64`, `double` | a number of the knob's type | less than or equal to the bound. |
| `min_len` | `string` | an integer >= 0 | at least as long as the bound, in Unicode code points. |
| `max_len` | `string` | an integer >= 0 | at most as long as the bound, in Unicode code points. |

A number of the knob's type is an integer in its range for `int32` and
`int64`, and a finite float or an integer for `double`. A value must meet every
check. The default must too, so a knob always allows a value, and checks that
no value can meet together, such as `gt = 5` with `lt = 3`, fail. The generator
fails on any other key, and on a key that does not apply to the knob's type.

Lengths count Unicode code points in every language, so `é` has length 1,
although it is two bytes in a C++ or Rust string, and so has `😀`, although it is
two UTF-16 units in a Java string.

Parsing a value that does not meet a check fails like an invalid string form,
for example `Invalid value '0' for knob 'app.threads', expected a value >= 1`.
So does setting it with `Builder.set`. The generated docs, which are Rust doc
attributes and Javadoc, end with the checks, such as `Must be >= 1 and < 1024.`,
while `doc()` returns the spec's `doc` unchanged.

## Generated code

Each spec generates one self-contained unit per language: its knobs, plus the
runtime that reads and writes their values. A project that uses knobconf
needs no knobconf library, and units generated by different knobconf versions
can be used together.

### C++

| Field       | Meaning |
|-------------|---------|
| `namespace` | The namespace of the generated code, which belongs to this spec alone, for example `app::config`. By C++ convention it is lower case. |
| `header`    | The include path of the generated header, ending with `.h`. |

`knobconf generate --lang cpp --out <dir>` writes one header, `<dir>/<header>`,
which needs C++17 and nothing else:

```cpp
namespace app::config {

// The runtime: Error, Type, EntryBase, Entry<T> and Knobs (see below).

enum class CacheMode { LRU, LFU };

inline const Entry<std::int32_t> THREADS{...};
inline const Entry<CacheMode> CACHE_MODE{...};

// Returns the entries, in spec order.
const std::vector<const EntryBase*>& entries();
// Returns the knobs in a map. Throws Error on an unknown key or an invalid
// value.
Knobs parse(const std::unordered_map<std::string, std::string>& map);
// Returns the knobs in the entries whose keys start with the prefix, and ignores
// the others. Throws Error on an unknown key with the prefix or an invalid value.
Knobs parseByPrefix(const std::unordered_map<std::string, std::string>& map);
// Returns a builder with no knob set.
Knobs::Builder builder();

} // namespace app::config
```

### Rust

| Field  | Meaning |
|--------|---------|
| `file` | The path of the generated module, ending with `.rs`. |

`knobconf generate --lang rust --out <dir>` writes one module,
`<dir>/<file>`, which needs nothing but `std`. A build script writes it into
Cargo's `OUT_DIR` with `knobconf::cargo::generate(<spec>)` instead, and the crate
includes it as a module:

```rust
mod config {
    include!(concat!(env!("OUT_DIR"), "/app_config.rs"));
}
```

The module holds:

```rust
// The runtime: Type, Error, the Value and EntryBase traits, Entry<T>, Knobs
// and KnobsBuilder (see below).

pub enum CacheMode { Lru, Lfu }   // The variants in upper camel case.

pub static THREADS: Entry<i32> = ...;
pub static CACHE_MODE: Entry<CacheMode> = ...;

/// Returns the entries, in spec order.
pub fn entries() -> &'static [&'static dyn EntryBase];
/// Returns the knobs in a map. Fails on an unknown key or an invalid value.
pub fn parse<K: AsRef<str>, V: AsRef<str>>(map: impl IntoIterator<Item = (K, V)>) -> Result<Knobs, Error>;
/// Returns the knobs in the entries whose keys start with the prefix, and ignores the others.
pub fn parse_by_prefix<K: AsRef<str>, V: AsRef<str>>(map: impl IntoIterator<Item = (K, V)>) -> Result<Knobs, Error>;
/// Returns a builder with no knob set.
pub fn builder() -> KnobsBuilder;
```

An enum value becomes a variant in upper camel case, such as `FIFO_2` as
`Fifo2`; its string form stays the value. The generator fails if two values of
an enum become the same variant, such as `A_B` and `A__B`.

### Java

| Field   | Meaning |
|---------|---------|
| `class` | The fully qualified name of the generated class. |

`knobconf generate --lang java --out <dir>` writes one source file under
`<dir>`, by package, which needs Java 8 and nothing else:

```java
public final class AppConfig {
  public static final Entry<Integer> THREADS = ...;
  public static final Entry<CacheMode> CACHE_MODE = ...;

  public enum CacheMode { LRU, LFU }

  /** Returns the entries, in spec order. */
  public static List<Entry<?>> entries();
  /** Returns the knobs in a map. Throws IllegalArgumentException on an unknown key or an invalid value. */
  public static Knobs parse(Map<String, String> map);
  /** Returns the knobs in the entries whose keys start with the prefix, and ignores the others. */
  public static Knobs parseByPrefix(Map<String, String> map);
  /** Returns a builder with no knob set. */
  public static Knobs.Builder builder();

  // The runtime: Entry<T> and Knobs (see below), as nested classes.
}
```

## Runtime API

The runtime of each language has the same types. Names follow each
language's conventions: Rust writes them in snake case, such as `to_map()`,
names `type()` `value_type()` because `type` is a keyword, and names the
builder `KnobsBuilder`.

- `Check<T>`: a condition that the values of an entry must meet. Only the
  generated code creates checks.
  - `holds(value)` returns whether a value meets it.
  - `description()` returns what values must be, such as `>= 1`.
- `Entry<T>`: one knob. Only the generated code creates entries.
  - `key()`, `type()`, `doc()`, `defaultValue()`, and `defaultString()`,
    which returns the string form of the default.
  - `parse(string)` returns the value of a string form. Throws on an invalid
    one, or on a value that does not meet the entry's checks.
  - `format(value)` returns the string form of a value.
- `Knobs`: an immutable set of values for the entries of one spec.
  - `get(entry)` returns the value set for the entry, or its default if none
    is set.
  - `toMap()` returns the string forms of the values that are set. Unset
    knobs are left out.
  - `toBuilder()` returns a builder holding the same values.
  - `Knobs.Builder.set(entry, value)` sets a value and returns the builder.
    Throws on a value that does not meet the entry's checks, and panics in
    Rust. `build()` returns the knobs.

Untyped input enters only through `parse(map)`, which checks every key and
value, or `parseByPrefix(map)`, which does the same for the keys that start
with the spec's prefix and ignores the others, so one map can hold the entries
of several systems. Typed input enters only through `Builder.set`, which the compiler
checks: in Rust and Java, an entry of another spec has another type. In C++,
which cannot stop code from creating an entry, `get` and `set` also throw
`Error` on an entry that is not one of the spec's.

Errors are `Error`, a subclass of `std::invalid_argument`, in C++; `Error`,
returned in a `Result`, in Rust; and `IllegalArgumentException` in Java.
