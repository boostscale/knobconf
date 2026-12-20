# knobconf

Typed configuration entries for several languages, generated from one spec.

You define each configuration entry ("knob") once, in a TOML spec: its key,
type, default and doc. knobconf generates the matching constants for each
language, so a C++ library and its Java binding, for example, always agree
on every key, type and default.

See [docs/spec.md](docs/spec.md) for the spec format and the generated API.

## Languages

| Language | Generated code | Runtime | Build integration |
|----------|----------------|---------|-------------------|
| C++ (17+) | one header | header-only, `runtime-cpp/` | CMake: `knobconf_generate()` |
| Java (8+) | one class | `org.boostscale.knobconf:knobconf-runtime` | Maven: `knobconf-maven-plugin` |

## Layout

| Directory | Contents |
|-----------|----------|
| `docs/` | The spec format. |
| `cli/` | The `knobconf` CLI, in Rust. Parses and checks a spec, and generates code. |
| `runtime-java/` | The Java runtime. |
| `maven-plugin/` | The Maven plugin, which runs the CLI binary for the build's platform. |
| `runtime-cpp/` | The C++ runtime. |
| `cmake/` | The CMake module. |

## Status

Pre-release. The CLI generates C++ and Java; the runtimes and build
integrations are not written yet, so the generated code does not compile
yet.

```
cd cli
cargo test
cargo run -- generate --spec tests/data/example.knobs.toml --lang cpp --out /tmp/gen
```

## License

Apache License 2.0. See [LICENSE](LICENSE).
