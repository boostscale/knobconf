#!/usr/bin/env bash
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#     http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.

# Prints the notes of a GitHub release of knobconf, in Markdown: how to use
# this version from CMake, Cargo and Maven.
#
# Usage: release-notes.sh <version> <SHA-256 of knobconf-cmake.tar.gz> <commit>

set -euo pipefail

version=$1
sha256=$2
commit=$3
repo=https://github.com/boostscale/knobconf

tag=v$version
if [[ "$version" == *-SNAPSHOT ]]; then
  intro="The latest snapshot of knobconf $version, built from $commit. Each snapshot publish replaces it."
  # crates.io has no snapshots, so a snapshot comes from git, at the tag that
  # each snapshot publish moves; Cargo.lock pins the commit it resolves to.
  crate="{ git = \"$repo\", tag = \"$tag\", default-features = false }"
  plugin_repository='
<!-- Snapshots of the plugin come from the Central snapshot repository. -->
<pluginRepositories>
  <pluginRepository>
    <id>central-snapshots</id>
    <url>https://central.sonatype.com/repository/maven-snapshots/</url>
    <releases><enabled>false</enabled></releases>
    <snapshots><enabled>true</enabled></snapshots>
  </pluginRepository>
</pluginRepositories>
'
  # A snapshot package changes, so pinning its hash would break the next build.
  url_hash=""
  cmake_note="
The package has no fixed hash, because each snapshot publish replaces it. A build directory keeps the snapshot it first downloaded until you delete its \`_deps/knobconf-*\`. This one's SHA-256 is \`$sha256\`.
"
else
  intro="knobconf $version, built from $commit."
  crate="{ version = \"$version\", default-features = false }"
  plugin_repository=""
  url_hash="
  URL_HASH SHA256=$sha256"
  cmake_note=""
fi

cat <<EOF
$intro

Define your knobs in a spec, \`*.knobs.toml\`; see the [spec format]($repo/blob/$commit/docs/spec.md).

## C++

\`knobconf_generate()\` generates the C++ header of a spec, with its runtime, into the build directory. It comes from the CMake package \`knobconf-cmake.tar.gz\` below, which holds the knobconf CLI for Linux and macOS on x86_64 and aarch64, and Windows on x86_64.

\`\`\`cmake
include(FetchContent)
FetchContent_Declare(knobconf
  URL $repo/releases/download/$tag/knobconf-cmake.tar.gz${url_hash})
FetchContent_MakeAvailable(knobconf)

knobconf_generate(app_knobs SPEC app.knobs.toml)
target_link_libraries(app PRIVATE app_knobs)
\`\`\`
$cmake_note
## Rust

A build script generates the Rust module of a spec, with its runtime, into \`OUT_DIR\`. The spec names the file in its \`[rust]\` table, here \`app_config.rs\`.

\`\`\`toml
[build-dependencies]
knobconf = $crate
\`\`\`

\`\`\`rust
// build.rs
fn main() {
    knobconf::cargo::generate("knobs/app.knobs.toml").unwrap();
}
\`\`\`

\`\`\`rust
mod config {
    include!(concat!(env!("OUT_DIR"), "/app_config.rs"));
}
\`\`\`

## Java

The Maven plugin generates the Java class of a spec, with its runtime, into \`target/generated-sources/knobconf\`. There is no runtime dependency to add.

\`\`\`xml${plugin_repository}
<plugin>
  <groupId>org.boostscale.knobconf</groupId>
  <artifactId>knobconf-maven-plugin</artifactId>
  <version>$version</version>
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
\`\`\`
EOF
