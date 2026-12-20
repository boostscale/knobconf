# knobconf spec format, version 1

A knobconf spec is a TOML 1.0 file, by convention named `<name>.knobs.toml`.
It defines a set of configuration entries ("knobs"). The `knobconf` CLI
generates code for each language from it, so every language sees the same
keys, types, defaults and docs.

## Example

```toml
knobconf = 1
prefix = "velox4j."

[cpp]
namespace = "facebook::velox4j"
header = "velox4j/config/Velox4jConfigs.h"

[java]
class = "org.boostscale.velox4j.config.Velox4jConfigs"

[[knob]]
key = "velox4j.init.preset"
type = "enum"
enum = "Preset"
values = ["SPARK", "FLINK"]
default = "SPARK"
doc = "The engine whose functions, connectors and settings Velox4J registers."

[[knob]]
key = "velox4j.init.logging.verboseLevel"
type = "int32"
default = 0
doc = "The verbose logging level of Velox (glog's FLAGS_v)."
```

## Top-level fields

| Field      | Type    | Required | Meaning |
|------------|---------|----------|---------|
| `knobconf` | integer | yes      | The spec format version. Must be `1`. |
| `prefix`   | string  | yes      | The prefix of every key: one or more segments matching `[a-z][A-Za-z0-9]*`, each followed by `.`. |
| `cpp`      | table   | to generate C++  | See [C++](#c). |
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
| `enum`    | string | `enum` only | The name of the generated enum type, matching `[A-Z][A-Za-z0-9]*`. Each name is declared by exactly one knob, and differs from every constant name and from the Java class name. |
| `values`  | array of strings | `enum` only | The enum values, at least one, unique, each matching `[A-Z][A-Z0-9_]*`. |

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
| `double` | float or integer, finite | `-?(0\|[1-9][0-9]*)(\.[0-9]+)?([eE][-+]?[0-9]+)?`, finite. Formatting produces a form that parses back to the same value; its text differs between languages, for example `1.0E20` in Java and `1e+20` in C++. |
| `string` | string | The string itself. |
| `enum`   | string, one of `values` | One of `values`, case-sensitive. |

## Generated code

### C++

| Field       | Meaning |
|-------------|---------|
| `namespace` | The namespace of the generated code, for example `facebook::velox4j`. |
| `header`    | The include path of the generated header, ending with `.h`. |

`knobconf generate --lang cpp --out <dir>` writes one header,
`<dir>/<header>`, which needs C++17 and the knobconf C++ runtime:

```cpp
namespace facebook::velox4j {

enum class Preset { SPARK, FLINK };

inline const knobconf::Entry<Preset> INIT_PRESET{...};
inline const knobconf::Entry<int32_t> INIT_LOGGING_VERBOSE_LEVEL{...};

// Returns the spec, whose entries keep the spec order.
const knobconf::Spec& knobSpec();
// Returns the knobs in a map. Throws knobconf::Error on an unknown key or an
// invalid value.
knobconf::Knobs parseKnobs(const std::unordered_map<std::string, std::string>& map);
// Returns a builder with no knob set.
knobconf::Knobs::Builder newKnobsBuilder();

} // namespace facebook::velox4j
```

### Java

| Field   | Meaning |
|---------|---------|
| `class` | The fully qualified name of the generated class. |

`knobconf generate --lang java --out <dir>` writes one source file under
`<dir>`, by package, which needs Java 8 and `org.boostscale.knobconf:knobconf-runtime`:

```java
public final class Velox4jConfigs {
  public static final Entry<Preset> INIT_PRESET = ...;
  public static final Entry<Integer> INIT_LOGGING_VERBOSE_LEVEL = ...;

  /** Returns the spec, whose entries keep the spec order. */
  public static Spec spec();
  /** Returns the knobs in a map. Throws IllegalArgumentException on an unknown key or an invalid value. */
  public static Knobs parse(Map<String, String> map);
  /** Returns a builder with no knob set. */
  public static Knobs.Builder builder();

  public enum Preset { SPARK, FLINK }
}
```

## Runtime API

The runtime of each language has the same three types. Names follow each
language's conventions.

- `Entry<T>`: one knob.
  - `key()`, `type()`, `doc()`, `defaultValue()`, and `defaultString()`,
    which returns the string form of the default.
  - `parse(string)` returns the value of a string form. Throws on an invalid
    one.
  - `format(value)` returns the string form of a value.
- `Spec`: the entries of one spec, in spec order.
  - `entries()` returns them.
  - `parse(map)` returns the knobs in a map. Throws on an unknown key or an
    invalid value.
  - `builder()` returns a builder with no knob set.
- `Knobs`: an immutable set of values for the entries of one spec.
  - `get(entry)` returns the value set for the entry, or its default if none
    is set. Throws if the entry is not in the spec.
  - `toMap()` returns the string forms of the values that are set. Unset
    knobs are left out.
  - `toBuilder()` returns a builder holding the same values.
  - `Knobs.Builder.set(entry, value)` sets a value and returns the builder.
    Throws if the entry is not in the spec. `build()` returns the knobs.

Untyped input enters only through `parse(map)`, which checks every key and
value. Typed input enters only through `Builder.set`, which the compiler
checks.

Errors are `IllegalArgumentException` in Java and `knobconf::Error`, a
subclass of `std::invalid_argument`, in C++.
