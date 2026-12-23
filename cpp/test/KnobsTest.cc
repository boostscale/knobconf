/*
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

#include <cstdint>
#include <limits>
#include <string>
#include <unordered_map>

#include <gtest/gtest.h>

#include "example/Config.h"

namespace example::config {
namespace {

TEST(EntryTest, generatedEntries) {
  EXPECT_EQ(CACHE_MODE.key(), "example.cache.mode");
  EXPECT_EQ(CACHE_MODE.type(), Type::kEnum);
  EXPECT_EQ(CACHE_MODE.defaultValue(), Mode::LFU);
  EXPECT_EQ(CACHE_MODE.defaultString(), "LFU");
  EXPECT_EQ(CACHE_MODE.doc(), "The eviction mode.");
  EXPECT_EQ(
      CACHE_MIN_SIZE.defaultValue(), std::numeric_limits<std::int32_t>::min());
  EXPECT_EQ(
      CACHE_MAX_BYTES.defaultValue(), std::numeric_limits<std::int64_t>::min());
  EXPECT_EQ(CACHE_PATH.defaultValue(), "C:\\tmp\\\"cache\"\n\xc3\xa9");
}

TEST(EntryTest, parseValidForms) {
  EXPECT_EQ(CACHE_ENABLED.parse("false"), false);
  EXPECT_EQ(CACHE_MIN_SIZE.parse("-12"), -12);
  EXPECT_EQ(
      CACHE_MAX_BYTES.parse("9223372036854775807"),
      std::numeric_limits<std::int64_t>::max());
  EXPECT_EQ(CACHE_LOAD_FACTOR.parse("-1.5E-3"), -1.5e-3);
  EXPECT_EQ(CACHE_PATH.parse(""), "");
  EXPECT_EQ(CACHE_MODE.parse("FIFO_2"), Mode::FIFO_2);
}

TEST(EntryTest, parseRejectsInvalidForms) {
  const std::pair<std::string, std::string> cases[] = {
      {"cache.enabled", "TRUE"},
      {"cache.enabled", "1"},
      {"cache.minSize", "+1"},
      {"cache.minSize", "01"},
      {"cache.minSize", "1.0"},
      {"cache.minSize", "2147483648"},
      {"cache.maxBytes", "9223372036854775808"},
      {"cache.loadFactor", ".5"},
      {"cache.loadFactor", "1."},
      {"cache.loadFactor", "NaN"},
      {"cache.loadFactor", "Infinity"},
      {"cache.loadFactor", "1e999"},
      {"cache.mode", "lfu"},
  };
  for (const auto& [key, value] : cases) {
    EXPECT_THROW(parse({{"example." + key, value}}), Error)
        << key << " = " << value;
  }
}

TEST(EntryTest, parseChecksBounds) {
  EXPECT_EQ(POOL_THREADS.parse("1"), 1);
  EXPECT_EQ(POOL_THREADS.parse("1023"), 1023);
  EXPECT_EQ(POOL_IDLE_FRACTION.parse("1"), 1.0);
  EXPECT_EQ(
      POOL_OFFSET.parse("-9223372036854775807"),
      std::numeric_limits<std::int64_t>::min() + 1);
  const std::pair<std::string, std::string> cases[] = {
      {"pool.threads", "0"},
      {"pool.threads", "1024"},
      {"pool.idleFraction", "-0.0"},
      {"pool.idleFraction", "1.5"},
      {"pool.offset", "-9223372036854775808"},
  };
  for (const auto& [key, value] : cases) {
    EXPECT_THROW(parse({{"example." + key, value}}), Error)
        << key << " = " << value;
  }
}

// Strings are as long as their Unicode code points: \xc3\xa9 is one code point
// in two UTF-8 bytes, and \xf0\x9f\x98\x80 one in four bytes and two UTF-16
// units.
TEST(EntryTest, parseChecksLengthInCodePoints) {
  EXPECT_EQ(POOL_NAME.parse("ab"), "ab");
  EXPECT_EQ(POOL_NAME.parse("\xc3\xa9\xc3\xa9"), "\xc3\xa9\xc3\xa9");
  EXPECT_THROW(POOL_NAME.parse("\xc3\xa9"), Error);
  EXPECT_THROW(POOL_NAME.parse("\xf0\x9f\x98\x80"), Error);
  const std::string eightEmoji = "\xf0\x9f\x98\x80\xf0\x9f\x98\x80\xf0\x9f\x98\x80\xf0\x9f\x98\x80\xf0\x9f\x98\x80\xf0\x9f\x98\x80\xf0\x9f\x98\x80\xf0\x9f\x98\x80";
  EXPECT_EQ(POOL_NAME.parse(eightEmoji), eightEmoji);
  EXPECT_THROW(POOL_NAME.parse("abcdefghi"), Error);
}

TEST(EntryTest, parseNamesTheFailedCheck) {
  try {
    POOL_THREADS.parse("1024");
    FAIL();
  } catch (const Error& e) {
    EXPECT_STREQ(
        e.what(),
        "Invalid value '1024' for knob 'example.pool.threads', expected a value < 1024");
  }
}

TEST(EntryTest, doubleRoundTrip) {
  for (double value :
       {0.75, -0.0, 1e20, 4.9e-324, std::numeric_limits<double>::max()}) {
    EXPECT_EQ(CACHE_LOAD_FACTOR.parse(CACHE_LOAD_FACTOR.format(value)), value)
        << value;
  }
}

TEST(KnobsTest, parseAndGet) {
  Knobs knobs =
      parse({{"example.cache.mode", "LRU"}, {"example.cache.minSize", "8"}});
  EXPECT_EQ(knobs.get(CACHE_MODE), Mode::LRU);
  EXPECT_EQ(knobs.get(CACHE_MIN_SIZE), 8);
  EXPECT_EQ(knobs.get(CACHE_ENABLED), true);
}

TEST(KnobsTest, parseRejectsUnknownKey) {
  try {
    parse({{"example.typo", "1"}});
    FAIL();
  } catch (const Error& e) {
    EXPECT_STREQ(e.what(), "Unknown knob 'example.typo'");
  }
}

TEST(KnobsTest, parseByPrefixIgnoresKeysWithoutThePrefix) {
  Knobs knobs = parseByPrefix(
      {{"spark.sql.shuffle.partitions", "8"}, {"example.cache.minSize", "8"}});
  EXPECT_EQ(knobs.get(CACHE_MIN_SIZE), 8);
}

TEST(KnobsTest, parseByPrefixRejectsUnknownKeyWithThePrefix) {
  try {
    parseByPrefix({{"example.typo", "1"}});
    FAIL();
  } catch (const Error& e) {
    EXPECT_STREQ(e.what(), "Unknown knob 'example.typo'");
  }
}

TEST(KnobsTest, parseRejectsInvalidValue) {
  try {
    parse({{"example.cache.mode", "MRU"}});
    FAIL();
  } catch (const Error& e) {
    EXPECT_STREQ(
        e.what(),
        "Invalid value 'MRU' for knob 'example.cache.mode', expected one of LRU, LFU, FIFO_2");
  }
}

TEST(KnobsTest, toMapHoldsOnlySetValues) {
  Knobs knobs =
      builder().set(CACHE_MODE, Mode::FIFO_2).set(CACHE_ENABLED, false).build();
  std::unordered_map<std::string, std::string> expected = {
      {"example.cache.enabled", "false"}, {"example.cache.mode", "FIFO_2"}};
  EXPECT_EQ(knobs.toMap(), expected);
  EXPECT_EQ(parse(knobs.toMap()).toMap(), expected);
}

TEST(KnobsTest, toBuilderKeepsKnobsUnchanged) {
  Knobs knobs = builder().set(CACHE_MAX_BYTES, 1).build();
  Knobs updated = knobs.toBuilder().set(CACHE_MAX_BYTES, 2).build();
  EXPECT_EQ(knobs.get(CACHE_MAX_BYTES), 1);
  EXPECT_EQ(updated.get(CACHE_MAX_BYTES), 2);
}

TEST(KnobsTest, setChecksBounds) {
  EXPECT_EQ(builder().set(POOL_THREADS, 8).build().get(POOL_THREADS), 8);
  try {
    builder().set(POOL_THREADS, 0);
    FAIL();
  } catch (const Error& e) {
    EXPECT_STREQ(
        e.what(),
        "Invalid value '0' for knob 'example.pool.threads', expected a value >= 1");
  }
}

TEST(KnobsTest, rejectsEntryOfAnotherSpec) {
  const Entry<std::int32_t> other{
      "example.cache.minSize", 0, "Another spec's entry."};
  Knobs knobs = builder().build();
  EXPECT_THROW(knobs.get(other), Error);
  EXPECT_THROW(builder().set(other, 1), Error);
}

} // namespace
} // namespace example::config
