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

# Provides knobconf_generate(). Included by the CMakeLists.txt of the knobconf
# CMake package, so it is available after FetchContent_MakeAvailable(knobconf).
# The package holds the knobconf CLI for each platform in bin/.

set(KNOBCONF_EXECUTABLE
    ""
    CACHE
      FILEPATH
      "The knobconf CLI to run. If empty, the CLI in the package's bin/ for the host platform."
)

# knobconf_generate(<target> SPEC <spec>)
#
# Generates the C++ header of a spec and creates <target>, an INTERFACE library
# that carries the header's include directory and requires C++17. Generates at
# configure time, and configures again when the spec changes.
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
  target_compile_features(${target} INTERFACE cxx_std_17)
endfunction()

# Sets out_var to the knobconf CLI: KNOBCONF_EXECUTABLE if set, otherwise the
# CLI in the package's bin/ for the host platform.
function(_knobconf_cli out_var)
  if(KNOBCONF_EXECUTABLE)
    set(${out_var}
        ${KNOBCONF_EXECUTABLE}
        PARENT_SCOPE)
    return()
  endif()

  set(os ${CMAKE_HOST_SYSTEM_NAME})
  set(suffix "")
  if(os STREQUAL "Linux")
    set(os linux)
  elseif(os STREQUAL "Darwin")
    set(os osx)
  elseif(os STREQUAL "Windows")
    set(os windows)
    set(suffix .exe)
  endif()
  set(arch ${CMAKE_HOST_SYSTEM_PROCESSOR})
  if(arch MATCHES "^(x86_64|AMD64)$")
    set(arch x86_64)
  elseif(arch MATCHES "^(aarch64|arm64|ARM64)$")
    set(arch aarch_64)
  endif()
  # The directory of this file, cmake/, is next to bin/ in the package.
  set(cli
      ${CMAKE_CURRENT_FUNCTION_LIST_DIR}/../bin/knobconf-${os}-${arch}${suffix})
  if(NOT EXISTS ${cli})
    message(
      FATAL_ERROR
        "No knobconf CLI for ${CMAKE_HOST_SYSTEM_NAME} ${CMAKE_HOST_SYSTEM_PROCESSOR} at ${cli}, so set KNOBCONF_EXECUTABLE to one"
    )
  endif()
  set(${out_var}
      ${cli}
      PARENT_SCOPE)
endfunction()
