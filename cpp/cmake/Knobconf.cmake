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

# Provides knobconf_generate(). Included by knobconf's cpp/CMakeLists.txt, so it
# is available after FetchContent_MakeAvailable(knobconf).

set(KNOBCONF_EXECUTABLE
    ""
    CACHE
      FILEPATH
      "The knobconf CLI to run. If empty, the CLI of this knobconf version is downloaded from Maven Central."
)

# knobconf_generate(<target> SPEC <spec>)
#
# Generates the C++ header of a spec and creates <target>, an INTERFACE library
# that carries the header's include directory and links knobconf::runtime.
# Generates at configure time, and configures again when the spec changes.
function(knobconf_generate target)
  cmake_parse_arguments(
    PARSE_ARGV
    1
    ARG
    ""
    "SPEC"
    "")
  if(NOT ARG_SPEC OR ARG_UNPARSED_ARGUMENTS)
    message(FATAL_ERROR "Usage: knobconf_generate(<target> SPEC <spec>)")
  endif()
  cmake_path(
    ABSOLUTE_PATH
    ARG_SPEC
    BASE_DIRECTORY
    ${CMAKE_CURRENT_SOURCE_DIR}
    OUTPUT_VARIABLE
    spec)
  _knobconf_cli(cli)
  set(out ${CMAKE_CURRENT_BINARY_DIR}/knobconf/${target})
  execute_process(
    COMMAND ${cli} generate --spec ${spec} --lang cpp --out ${out}
    RESULT_VARIABLE result
    OUTPUT_VARIABLE output
    ERROR_VARIABLE output)
  if(NOT result EQUAL 0)
    message(FATAL_ERROR "knobconf failed (${result}):\n${output}")
  endif()
  set_property(
    DIRECTORY
    APPEND
    PROPERTY CMAKE_CONFIGURE_DEPENDS ${spec} ${cli})

  add_library(${target} INTERFACE)
  target_include_directories(${target} INTERFACE ${out})
  target_link_libraries(${target} INTERFACE knobconf::runtime)
endfunction()

# Sets out_var to the knobconf CLI: KNOBCONF_EXECUTABLE if set, otherwise the
# CLI of this knobconf version for the host platform, downloaded once into the
# build directory.
function(_knobconf_cli out_var)
  if(KNOBCONF_EXECUTABLE)
    set(${out_var}
        ${KNOBCONF_EXECUTABLE}
        PARENT_SCOPE)
    return()
  endif()
  get_property(version GLOBAL PROPERTY KNOBCONF_VERSION)
  if(version MATCHES "-SNAPSHOT$")
    message(
      FATAL_ERROR
        "knobconf ${version} is not released, so set KNOBCONF_EXECUTABLE to a knobconf CLI built from it"
    )
  endif()

  # The platform names of knobconf-cli on Maven Central.
  set(os ${CMAKE_HOST_SYSTEM_NAME})
  if(os STREQUAL "Linux")
    set(os linux)
  elseif(os STREQUAL "Darwin")
    set(os osx)
  elseif(os STREQUAL "Windows")
    set(os windows)
  endif()
  set(arch ${CMAKE_HOST_SYSTEM_PROCESSOR})
  if(arch MATCHES "^(x86_64|AMD64)$")
    set(arch x86_64)
  elseif(arch MATCHES "^(aarch64|arm64|ARM64)$")
    set(arch aarch_64)
  endif()
  set(platform ${os}-${arch})
  if(NOT platform IN_LIST _KNOBCONF_PLATFORMS)
    message(
      FATAL_ERROR
        "knobconf-cli is not published for ${CMAKE_HOST_SYSTEM_NAME} ${CMAKE_HOST_SYSTEM_PROCESSOR}, so set KNOBCONF_EXECUTABLE to a knobconf CLI built for it"
    )
  endif()

  set(name knobconf-cli-${version}-${platform}.exe)
  set(cli ${CMAKE_BINARY_DIR}/_knobconf/${name})
  if(NOT EXISTS ${cli})
    set(url
        https://repo1.maven.org/maven2/org/boostscale/knobconf/knobconf-cli/${version}/${name}
    )
    file(DOWNLOAD ${url}.sha1 ${cli}.sha1 STATUS status)
    _knobconf_check_download("${status}" ${url}.sha1)
    file(READ ${cli}.sha1 sha1)
    string(STRIP "${sha1}" sha1)
    # Downloads to a temporary name, so an interrupted download is not taken for
    # the CLI the next time.
    file(
      DOWNLOAD ${url} ${cli}.part
      EXPECTED_HASH SHA1=${sha1}
      STATUS status)
    _knobconf_check_download("${status}" ${url})
    file(
      CHMOD
      ${cli}.part
      PERMISSIONS
      OWNER_READ
      OWNER_WRITE
      OWNER_EXECUTE
      GROUP_READ
      GROUP_EXECUTE
      WORLD_READ
      WORLD_EXECUTE)
    file(RENAME ${cli}.part ${cli})
  endif()
  set(${out_var}
      ${cli}
      PARENT_SCOPE)
endfunction()

set(_KNOBCONF_PLATFORMS
    linux-x86_64
    linux-aarch_64
    osx-x86_64
    osx-aarch_64
    windows-x86_64)

function(_knobconf_check_download status url)
  list(GET status 0 code)
  if(NOT code EQUAL 0)
    list(GET status 1 message)
    message(FATAL_ERROR "Cannot download ${url}: ${message}")
  endif()
endfunction()
