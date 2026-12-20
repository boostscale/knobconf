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

# Checks that every build file states the version in VERSION, and prints it.
# Fails, listing each file that differs, otherwise.
#
# Usage: check-version.sh, from the root of the repository.

set -euo pipefail

version=$(cat VERSION)
failed=0

# Prints an error and records the failure if a file states another version.
check() {
  local file=$1 found=$2
  if [ "$found" != "$version" ]; then
    echo "error: $file states version '$found', but VERSION is '$version'" >&2
    failed=1
  fi
}

check generator/Cargo.toml "$(sed -n 's|^version = "\(.*\)"$|\1|p' generator/Cargo.toml | head -1)"
# The project version of the parent pom, and the parent version of each module.
check java/pom.xml "$(sed -n 's|^  <version>\(.*\)</version>$|\1|p' java/pom.xml | head -1)"
for pom in java/*/pom.xml; do
  check "$pom" "$(sed -n 's|^    <version>\(.*\)</version>$|\1|p' "$pom" | head -1)"
done

if [ "$failed" -ne 0 ]; then
  exit 1
fi
echo "$version"
