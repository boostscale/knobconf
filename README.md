# knobconf

Define configuration entries ("knobs") once in a TOML spec, and get typed
constants for each language that always agree on keys, types and defaults.
See [docs/spec.md](docs/spec.md) for the spec format.

## Using it

The examples below use this spec:

```toml
knobconf = 1
prefix = "app."

[cpp]
namespace = "app::config"
header = "app/Config.h"

[java]
class = "com.example.app.AppConfig"

[[knob]]
key = "app.threads"
type = "int32"
default = 4
doc = "The number of worker threads."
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

Knobs knobs = AppConfig.parse(conf);           // Throws on an unknown key or an invalid value.
int threads = knobs.get(AppConfig.THREADS);    // 4 if unset.

Knobs updated = knobs.toBuilder().set(AppConfig.THREADS, 8).build();
Map<String, String> map = updated.toMap();     // {app.threads=8}
```

### C++

At build time, `knobconf_generate()` generates `app/Config.h` into the build
directory. The header carries its own runtime in the namespace `app::config`:

```cmake
include(FetchContent)
FetchContent_Declare(knobconf
  GIT_REPOSITORY https://github.com/boostscale/knobconf
  GIT_TAG v0.1.0
  SOURCE_SUBDIR cpp)
FetchContent_MakeAvailable(knobconf)

knobconf_generate(app_knobs SPEC app.knobs.toml)
target_link_libraries(app PRIVATE app_knobs)
```

At run time:

```cpp
#include "app/Config.h"

namespace config = app::config;

config::Knobs knobs = config::parse(conf);   // Throws config::Error on an unknown key or an invalid value.
int32_t threads = knobs.get(config::THREADS);   // 4 if unset.

config::Knobs updated = knobs.toBuilder().set(config::THREADS, 8).build();
std::unordered_map<std::string, std::string> map = updated.toMap();   // {app.threads: 8}
```

### The knobconf CLI

The Maven plugin and the CMake module run the knobconf CLI of their own
version, downloaded from Maven Central for Linux and macOS on x86_64 and
aarch64, and Windows on x86_64. To run another, such as a local build, set
`-Dknobconf.executable=<path>` for Maven or `-DKNOBCONF_EXECUTABLE=<path>` for
CMake. CMake always needs this for a snapshot version, whose CLI it does not
download; Maven downloads it from the snapshot repository
`https://central.sonatype.com/repository/maven-snapshots/` once the build
lists that repository.

## Building

The Java and C++ builds run the locally built CLI, so build it first.

### CLI

Requires Rust 1.88 or later.

```
cargo build --manifest-path cli/Cargo.toml
```

This writes `cli/target/debug/knobconf`, the CLI the other builds use. Add
`--release` for an optimized binary in `cli/target/release/knobconf`.

### Java

Requires JDK 11 or later and Maven 3.6.3 or later.

```
mvn -f java/pom.xml install
```

This installs `knobconf-maven-plugin` into the local Maven repository. The CLI binaries are not installed, so a project using this
build sets `-Dknobconf.executable=<path to cli/target/debug/knobconf>`.

### C++

Requires CMake 3.24 or later and a C++17 compiler.

```
cmake -S cpp -B cpp/build
cmake --build cpp/build
ctest --test-dir cpp/build
```

The C++ side is a CMake module, so this build only builds and runs its tests. To
use a local checkout from another project, declare it with
`FetchContent_Declare(knobconf SOURCE_DIR <path to knobconf> SOURCE_SUBDIR cpp)`
and set `-DKNOBCONF_EXECUTABLE=<path to cli/target/debug/knobconf>`.

## License

Apache License 2.0. See [LICENSE](LICENSE).
