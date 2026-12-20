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
namespace = "app"
header = "app/AppKnobs.h"

[java]
class = "com.example.app.AppKnobs"

[[knob]]
key = "app.threads"
type = "int32"
default = 4
doc = "The number of worker threads."
```

### Java

At build time, the Maven plugin generates `AppKnobs.java` into
`target/generated-sources/knobconf`:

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
Knobs knobs = AppKnobs.parse(conf);            // Throws on an unknown key or an invalid value.
int threads = knobs.get(AppKnobs.THREADS);     // 4 if unset.

Knobs updated = knobs.toBuilder().set(AppKnobs.THREADS, 8).build();
Map<String, String> map = updated.toMap();     // {app.threads=8}
```

### C++

At build time, `knobconf_generate()` generates `app/AppKnobs.h` into the
build directory:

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
#include "app/AppKnobs.h"

knobconf::Knobs knobs = app::parseKnobs(conf);   // Throws knobconf::Error on an unknown key or an invalid value.
int32_t threads = knobs.get(app::THREADS);       // 4 if unset.

knobconf::Knobs updated = knobs.toBuilder().set(app::THREADS, 8).build();
std::unordered_map<std::string, std::string> map = updated.toMap();   // {app.threads: 8}
```

### The knobconf CLI

The Maven plugin and the CMake module run the knobconf CLI of their own
version, downloaded from Maven Central for Linux and macOS on x86_64 and
aarch64, and Windows on x86_64. To run another, such as a local build, set
`-Dknobconf.executable=<path>` for Maven or `-DKNOBCONF_EXECUTABLE=<path>` for
CMake. Snapshot versions always need this, because they are not published.

## License

Apache License 2.0. See [LICENSE](LICENSE).
