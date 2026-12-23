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
package org.example;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;

import org.example.ExampleConfig.Entry;
import org.example.ExampleConfig.Mode;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.CsvSource;

public class EntryTest {
  @Test
  public void testGeneratedEntries() {
    assertEquals("example.cache.mode", ExampleConfig.CACHE_MODE.key());
    assertEquals(Entry.Type.ENUM, ExampleConfig.CACHE_MODE.type());
    assertEquals(Mode.LFU, ExampleConfig.CACHE_MODE.defaultValue());
    assertEquals("LFU", ExampleConfig.CACHE_MODE.defaultString());
    assertEquals("The eviction mode.", ExampleConfig.CACHE_MODE.doc());
    assertEquals(Integer.MIN_VALUE, ExampleConfig.CACHE_MIN_SIZE.defaultValue());
    assertEquals(Long.MIN_VALUE, ExampleConfig.CACHE_MAX_BYTES.defaultValue());
    assertEquals("C:\\tmp\\\"cache\"\n\u00e9", ExampleConfig.CACHE_PATH.defaultValue());
  }

  @Test
  public void testParseValidForms() {
    assertEquals(false, ExampleConfig.CACHE_ENABLED.parse("false"));
    assertEquals(-12, ExampleConfig.CACHE_MIN_SIZE.parse("-12"));
    assertEquals(Long.MAX_VALUE, ExampleConfig.CACHE_MAX_BYTES.parse("9223372036854775807"));
    assertEquals(-1.5e-3, ExampleConfig.CACHE_LOAD_FACTOR.parse("-1.5E-3"));
    assertEquals("", ExampleConfig.CACHE_PATH.parse(""));
    assertEquals(Mode.FIFO_2, ExampleConfig.CACHE_MODE.parse("FIFO_2"));
  }

  @ParameterizedTest
  @CsvSource({
    "cache.enabled, TRUE",
    "cache.enabled, 1",
    "cache.minSize, +1",
    "cache.minSize, 01",
    "cache.minSize, 1.0",
    "cache.minSize, 2147483648",
    "cache.maxBytes, 9223372036854775808",
    "cache.loadFactor, .5",
    "cache.loadFactor, 1.",
    "cache.loadFactor, NaN",
    "cache.loadFactor, Infinity",
    "cache.loadFactor, 1e999",
    "cache.mode, lfu",
  })
  public void testParseRejectsInvalidForms(String key, String value) {
    Entry<?> entry =
        ExampleConfig.entries().stream()
            .filter(e -> e.key().equals("example." + key))
            .findFirst()
            .get();
    assertThrows(IllegalArgumentException.class, () -> entry.parse(value));
  }

  @Test
  public void testParseChecksBounds() {
    assertEquals(1, ExampleConfig.POOL_THREADS.parse("1"));
    assertEquals(1023, ExampleConfig.POOL_THREADS.parse("1023"));
    assertEquals(1.0, ExampleConfig.POOL_IDLE_FRACTION.parse("1"));
    assertEquals(Long.MIN_VALUE + 1, ExampleConfig.POOL_OFFSET.parse("-9223372036854775807"));
  }

  @ParameterizedTest
  @CsvSource({
    "pool.threads, 0",
    "pool.threads, 1024",
    "pool.idleFraction, -0.0",
    "pool.idleFraction, 1.5",
    "pool.offset, -9223372036854775808",
  })
  public void testParseRejectsValuesOutOfBounds(String key, String value) {
    Entry<?> entry =
        ExampleConfig.entries().stream()
            .filter(e -> e.key().equals("example." + key))
            .findFirst()
            .get();
    assertThrows(IllegalArgumentException.class, () -> entry.parse(value));
  }

  // Strings are as long as their Unicode code points: \u00e9 is one code point in two UTF-8
  // bytes, and \uD83D\uDE00 one in four bytes and two UTF-16 units.
  @Test
  public void testParseChecksLengthInCodePoints() {
    assertEquals("ab", ExampleConfig.POOL_NAME.parse("ab"));
    assertEquals("\u00e9\u00e9", ExampleConfig.POOL_NAME.parse("\u00e9\u00e9"));
    assertThrows(IllegalArgumentException.class, () -> ExampleConfig.POOL_NAME.parse("\u00e9"));
    assertThrows(
        IllegalArgumentException.class, () -> ExampleConfig.POOL_NAME.parse("\uD83D\uDE00"));
    String eightEmoji = String.join("", java.util.Collections.nCopies(8, "\uD83D\uDE00"));
    assertEquals(eightEmoji, ExampleConfig.POOL_NAME.parse(eightEmoji));
    assertThrows(IllegalArgumentException.class, () -> ExampleConfig.POOL_NAME.parse("abcdefghi"));
  }

  @Test
  public void testParseNamesTheFailedCheck() {
    IllegalArgumentException e =
        assertThrows(
            IllegalArgumentException.class, () -> ExampleConfig.POOL_THREADS.parse("1024"));
    assertEquals(
        "Invalid value '1024' for knob 'example.pool.threads', expected a value < 1024",
        e.getMessage());
  }

  @ParameterizedTest
  @CsvSource({"0.75", "-0.0", "1.0E20", "4.9E-324", "1.7976931348623157E308"})
  public void testDoubleRoundTrip(double value) {
    Entry<Double> entry = ExampleConfig.CACHE_LOAD_FACTOR;
    assertEquals(value, entry.parse(entry.format(value)));
  }
}
