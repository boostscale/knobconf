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

  @ParameterizedTest
  @CsvSource({"0.75", "-0.0", "1.0E20", "4.9E-324", "1.7976931348623157E308"})
  public void testDoubleRoundTrip(double value) {
    Entry<Double> entry = ExampleConfig.CACHE_LOAD_FACTOR;
    assertEquals(value, entry.parse(entry.format(value)));
  }
}
