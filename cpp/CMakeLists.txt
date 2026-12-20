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

# The C++ side of knobconf. A project uses it with
#
# ~~~
# FetchContent_Declare(knobconf GIT_REPOSITORY ... GIT_TAG v<version> SOURCE_SUBDIR cpp)
# FetchContent_MakeAvailable(knobconf)
# knobconf_generate(my_knobs SPEC my.knobs.toml)
# target_link_libraries(my_target PRIVATE my_knobs)
# ~~~

cmake_minimum_required(VERSION 3.24)
project(knobconf_cpp LANGUAGES CXX)

# A global property, so knobconf_generate() reads it from any directory.
set_property(GLOBAL PROPERTY KNOBCONF_VERSION 0.1.0-SNAPSHOT)

# The header-only runtime of the generated code.
add_library(knobconf_runtime INTERFACE)
add_library(knobconf::runtime ALIAS knobconf_runtime)
target_include_directories(knobconf_runtime
                           INTERFACE ${CMAKE_CURRENT_SOURCE_DIR}/include)
target_compile_features(knobconf_runtime INTERFACE cxx_std_17)

include(${CMAKE_CURRENT_SOURCE_DIR}/cmake/Knobconf.cmake)

if(PROJECT_IS_TOP_LEVEL)
  # The tests generate the CLI's example spec through knobconf_generate(), so
  # they cover the module, the generated code and the runtime together. They run
  # the locally built CLI unless KNOBCONF_EXECUTABLE names another.
  if(NOT KNOBCONF_EXECUTABLE)
    set(KNOBCONF_EXECUTABLE
        ${CMAKE_CURRENT_SOURCE_DIR}/../cli/target/debug/knobconf)
    if(NOT EXISTS ${KNOBCONF_EXECUTABLE})
      message(
        FATAL_ERROR
          "Build the CLI first: cargo build in cli/, missing ${KNOBCONF_EXECUTABLE}"
      )
    endif()
  endif()
  knobconf_generate(
    example_knobs SPEC
    ${CMAKE_CURRENT_SOURCE_DIR}/../cli/tests/data/example.knobs.toml)

  include(FetchContent)
  FetchContent_Declare(
    googletest
    URL https://github.com/google/googletest/releases/download/v1.17.0/googletest-1.17.0.tar.gz
        FIND_PACKAGE_ARGS
        NAMES
        GTest)
  FetchContent_MakeAvailable(googletest)

  enable_testing()
  add_executable(knobconf_test test/KnobsTest.cc)
  target_compile_options(knobconf_test PRIVATE -Wall -Wextra -Wpedantic -Werror)
  target_link_libraries(knobconf_test PRIVATE example_knobs GTest::gtest_main)
  include(GoogleTest)
  gtest_discover_tests(knobconf_test)
endif()
