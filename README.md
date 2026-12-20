# knobconf

Typed configuration entries for several languages, generated from one spec.

You define each configuration entry ("knob") once, in a TOML spec: its key,
type, default and doc. knobconf generates the matching constants for each
language, so a C++ library and its Java binding, for example, always agree
on every key, type and default.

See [docs/spec.md](docs/spec.md) for the spec format and the generated API.

## Using it

**Maven** generates the Java class into `target/generated-sources/knobconf`:

```xml
<dependency>
  <groupId>org.boostscale.knobconf</groupId>
  <artifactId>knobconf-runtime</artifactId>
  <version>${knobconf.version}</version>
</dependency>

<plugin>
  <groupId>org.boostscale.knobconf</groupId>
  <artifactId>knobconf-maven-plugin</artifactId>
  <version>${knobconf.version}</version>
  <configuration>
    <spec>src/main/knobs/my.knobs.toml</spec>
  </configuration>
  <executions>
    <execution>
      <goals>
        <goal>generate</goal>
      </goals>
    </execution>
  </executions>
</plugin>
```

**CMake** generates the C++ header into the build directory:

```cmake
include(FetchContent)
FetchContent_Declare(knobconf
  GIT_REPOSITORY https://github.com/boostscale/knobconf
  GIT_TAG v0.1.0
  SOURCE_SUBDIR cpp)
FetchContent_MakeAvailable(knobconf)

knobconf_generate(my_knobs SPEC my.knobs.toml)
target_link_libraries(my_target PRIVATE my_knobs)
```

Both run the knobconf CLI of their own version, which they download from
Maven Central for the build's platform: Linux and macOS on x86_64 and
aarch64, and Windows on x86_64. To run another CLI, such as a local build,
set `-Dknobconf.executable=<path>` for Maven or
`-DKNOBCONF_EXECUTABLE=<path>` for CMake. Snapshot versions are not
published, so they always need it.

## Layout

| Directory | Contents |
|-----------|----------|
| `docs/` | The spec format. |
| `cli/` | The `knobconf` CLI, in Rust. Checks a spec and generates code. |
| `java/runtime/` | `knobconf-runtime`, the Java runtime (Java 8, no dependencies). |
| `java/maven-plugin/` | `knobconf-maven-plugin`. |
| `java/cli-dist/` | `knobconf-cli`, which publishes the CLI binaries to Maven Central. |
| `cpp/` | The header-only C++ runtime (C++17) and the `knobconf_generate()` CMake module. |

## Building

The Maven plugin and C++ tests run the locally built CLI, so build it first.

```
cargo test --manifest-path cli/Cargo.toml     # also builds cli/target/debug/knobconf
mvn -f java/pom.xml verify
cmake -S cpp -B build && cmake --build build && ctest --test-dir build
```

The tests of both languages use the CLI's example spec in `cli/tests/data`, so
they also check that the generated code works with each runtime: the Java
runtime tests compile its golden Java file, and the C++ tests generate the
header through `knobconf_generate()`.

## License

Apache License 2.0. See [LICENSE](LICENSE).
