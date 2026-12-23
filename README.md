# knobconf

Typed, dependency-free config code generator.

You define your configuration entries ("knobs") once, in a TOML spec. knobconf
generates code from it for each language you use. The code parses and
validates the knobs, and every language agrees on their keys, types and
defaults.

The generated code includes everything it needs at run time. Your project
uses knobconf only to build, and ships no knobconf library.

The spec format is described in [docs/spec.md](docs/spec.md).

## Using it

The examples below use this spec:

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
check = { gte = 1 }
doc = "The number of worker threads."
```

The optional `check` table limits a knob's values, here to at least 1. Numbers
can be bounded with `gt`, `gte`, `lt` and `lte`, and strings by length with
`min_len` and `max_len`. See [Checks](docs/spec.md#checks).

### C++

At build time, `knobconf_generate()` generates `app/Config.h` into the build
directory. The header carries its own runtime in the namespace `app::config`.
`knobconf_generate()` comes from the knobconf CMake package,
`knobconf-cmake.tar.gz`, which each [GitHub release](https://github.com/boostscale/knobconf/releases)
publishes with the knobconf CLI for every platform inside, and its SHA-256 in
the release notes:

```cmake
include(FetchContent)
FetchContent_Declare(knobconf
  URL https://github.com/boostscale/knobconf/releases/download/v<version>/knobconf-cmake.tar.gz
  URL_HASH SHA256=<SHA-256 from the release notes>)
FetchContent_MakeAvailable(knobconf)

knobconf_generate(app_knobs SPEC app.knobs.toml)
target_link_libraries(app PRIVATE app_knobs)
```

`<version>` is a release version. A snapshot version, `<version>-SNAPSHOT`,
has a pre-release of the same name that each publish of the snapshot replaces,
so leave out `URL_HASH` for it. A build directory keeps the snapshot it first
downloaded until you delete its `_deps/knobconf-*`.

At run time:

```cpp
#include "app/Config.h"

namespace config = app::config;

config::Knobs knobs = config::parse(conf);   // Throws config::Error on an unknown key, an invalid value
                                             // or one that fails a check, such as app.threads = 0.
int32_t threads = knobs.get(config::THREADS);   // 4 if unset.

config::Knobs updated = knobs.toBuilder().set(config::THREADS, 8).build();
std::unordered_map<std::string, std::string> map = updated.toMap();   // {app.threads: 8}
```

### Rust

At build time, a build script generates `app_config.rs`, with its runtime,
into Cargo's `OUT_DIR`. knobconf runs there as a library, so there is no CLI
to install:

```toml
[build-dependencies]
knobconf = { version = "<version>", default-features = false }
```

```rust
// build.rs
fn main() {
    knobconf::cargo::generate("knobs/app.knobs.toml").unwrap();
}
```

For a snapshot version, which crates.io does not hold, depend on the crate
from git at the tag of its pre-release instead:
`knobconf = { git = "https://github.com/boostscale/knobconf", tag = "v<version>-SNAPSHOT", default-features = false }`.
`Cargo.lock` pins the commit the tag points at, and `cargo update -p knobconf`
moves to the latest snapshot.

At run time:

```rust
mod config {
    include!(concat!(env!("OUT_DIR"), "/app_config.rs"));
}

let knobs = config::parse(&conf)?;             // Err on an unknown key, an invalid value or one that
                                               // fails a check, such as app.threads = 0.
let threads: i32 = knobs.get(&config::THREADS);  // 4 if unset.

let updated = knobs.to_builder().set(&config::THREADS, 8).build();
let map = updated.to_map();                    // {"app.threads": "8"}
```

### Java

At build time, the Maven plugin generates `AppConfig.java` into
`target/generated-sources/knobconf`. The class carries its own runtime, so
there is no dependency to add:

```xml
<plugin>
  <groupId>org.boostscale.knobconf</groupId>
  <artifactId>knobconf-maven-plugin</artifactId>
  <version>${knobconf.version}</version>
  <configuration>
    <spec>src/main/knobs/app.knobs.toml</spec>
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

At run time:

```java
import com.example.app.AppConfig;
import com.example.app.AppConfig.Knobs;

Knobs knobs = AppConfig.parse(conf);           // Throws on an unknown key, an invalid value or one that
                                               // fails a check, such as app.threads = 0.
int threads = knobs.get(AppConfig.THREADS);    // 4 if unset.

Knobs updated = knobs.toBuilder().set(AppConfig.THREADS, 8).build();
Map<String, String> map = updated.toMap();     // {app.threads=8}
```

### The knobconf CLI

The CMake package carries the knobconf CLI in its `bin/`. The Maven plugin
downloads the CLI of its own version from Maven Central, as
`org.boostscale.knobconf:knobconf-cli`; for a snapshot version, the build lists
the snapshot repository `https://central.sonatype.com/repository/maven-snapshots/`
among its plugin repositories. Both cover Linux and macOS on x86_64 and
aarch64, and Windows on x86_64.

To run another CLI, such as a local build, set `-DKNOBCONF_EXECUTABLE=<path>`
for CMake or `-Dknobconf.executable=<path>` for Maven. Rust needs no CLI,
because its build script runs knobconf as a library.

## Building

The C++ and Java builds run the locally built CLI, so build it first. The Rust
build runs knobconf from source.

### CLI

Requires Rust 1.88 or later.

```
cargo build --manifest-path generator/Cargo.toml
```

This writes `generator/target/debug/knobconf`, the CLI the other builds use. Add
`--release` for an optimized binary in `generator/target/release/knobconf`.

### C++

Requires CMake 3.24 or later and a C++17 compiler.

```
cmake -S cpp -B cpp/build
cmake --build cpp/build
ctest --test-dir cpp/build
```

The C++ side is a CMake module, so this build only builds and runs its tests. To
use a local checkout from another project, declare it with
`FetchContent_Declare(knobconf SOURCE_DIR <path to knobconf>/cpp)` and set
`-DKNOBCONF_EXECUTABLE=<path to generator/target/debug/knobconf>`, because a
checkout has no `bin/`.

### Rust

```
cargo test --manifest-path rust/Cargo.toml
```

This tests the generated Rust code: `rust/` is a crate whose build script
generates the CLI's example spec with knobconf as a library. To use a local
checkout from another project, depend on it with
`knobconf = { path = "<path to knobconf>/cli", default-features = false }`.

### Java

Requires JDK 11 or later and Maven 3.6.3 or later.

```
mvn -f java/pom.xml install
```

This installs `knobconf-maven-plugin` into the local Maven repository. The CLI binaries are not installed, so a project using this
build sets `-Dknobconf.executable=<path to generator/target/debug/knobconf>`.

## License

Apache License 2.0. See [LICENSE](LICENSE).
