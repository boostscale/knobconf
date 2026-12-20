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
# this version from Maven and from CMake.
#
# Usage: release-notes.sh <version> <SHA-256 of knobconf-cmake.tar.gz> <commit>

set -euo pipefail

version=$1
sha256=$2
commit=$3
repo=https://github.com/boostscale/knobconf

if [[ "$version" == *-SNAPSHOT ]]; then
  tag=snapshot
  intro="The latest snapshot of knobconf $version, built from $commit. Each snapshot publish replaces it."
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
The package has no fixed hash, because each snapshot publish replaces it. A build directory keeps the snapshot it first downloaded until you delete its \`_deps/knobconf-*\`. This one's SHA-256 is \`$sha256\`."
else
  tag=v$version
  intro="knobconf $version, built from $commit."
  plugin_repository=""
  url_hash="
  URL_HASH SHA256=$sha256"
  cmake_note=""
fi

cat <<EOF
$intro

Define your knobs in a spec, \`*.knobs.toml\`; see the [spec format]($repo/blob/$commit/docs/spec.md).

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
EOF
