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

import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.Map;

import org.example.ExampleConfig.Knobs;
import org.example.ExampleConfig.Mode;
import org.junit.jupiter.api.Test;

public class KnobsTest {
  @Test
  public void testParseAndGet() {
    Map<String, String> map = new LinkedHashMap<>();
    map.put("example.cache.mode", "LRU");
    map.put("example.cache.minSize", "8");
    Knobs knobs = ExampleConfig.parse(map);
    assertEquals(Mode.LRU, knobs.get(ExampleConfig.CACHE_MODE));
    assertEquals(8, knobs.get(ExampleConfig.CACHE_MIN_SIZE));
    assertEquals(true, knobs.get(ExampleConfig.CACHE_ENABLED));
  }

  @Test
  public void testParseRejectsUnknownKey() {
    IllegalArgumentException e =
        assertThrows(
            IllegalArgumentException.class,
            () -> ExampleConfig.parse(Collections.singletonMap("example.typo", "1")));
    assertEquals("Unknown knob 'example.typo'", e.getMessage());
  }

  @Test
  public void testParseByPrefixIgnoresKeysWithoutThePrefix() {
    Map<String, String> map = new LinkedHashMap<>();
    map.put("spark.sql.shuffle.partitions", "8");
    map.put("example.cache.minSize", "8");
    assertEquals(8, ExampleConfig.parseByPrefix(map).get(ExampleConfig.CACHE_MIN_SIZE));
  }

  @Test
  public void testParseByPrefixRejectsUnknownKeyWithThePrefix() {
    IllegalArgumentException e =
        assertThrows(
            IllegalArgumentException.class,
            () -> ExampleConfig.parseByPrefix(Collections.singletonMap("example.typo", "1")));
    assertEquals("Unknown knob 'example.typo'", e.getMessage());
  }

  @Test
  public void testParseRejectsInvalidValue() {
    IllegalArgumentException e =
        assertThrows(
            IllegalArgumentException.class,
            () -> ExampleConfig.parse(Collections.singletonMap("example.cache.mode", "MRU")));
    assertEquals(
        "Invalid value 'MRU' for knob 'example.cache.mode', expected one of LRU, LFU, FIFO_2",
        e.getMessage());
  }

  @Test
  public void testSetChecksBounds() {
    assertEquals(
        8,
        ExampleConfig.builder()
            .set(ExampleConfig.POOL_THREADS, 8)
            .build()
            .get(ExampleConfig.POOL_THREADS));
    IllegalArgumentException e =
        assertThrows(
            IllegalArgumentException.class,
            () -> ExampleConfig.builder().set(ExampleConfig.POOL_THREADS, 0));
    assertEquals(
        "Invalid value '0' for knob 'example.pool.threads', expected a value >= 1", e.getMessage());
  }

  @Test
  public void testToMapHoldsOnlySetValuesInSpecOrder() {
    Knobs knobs =
        ExampleConfig.builder()
            .set(ExampleConfig.CACHE_MODE, Mode.FIFO_2)
            .set(ExampleConfig.CACHE_ENABLED, false)
            .build();
    Map<String, String> expected = new LinkedHashMap<>();
    expected.put("example.cache.enabled", "false");
    expected.put("example.cache.mode", "FIFO_2");
    assertEquals(expected, knobs.toMap());
    assertEquals(expected, ExampleConfig.parse(knobs.toMap()).toMap());
  }

  @Test
  public void testToBuilderKeepsKnobsUnchanged() {
    Knobs knobs = ExampleConfig.builder().set(ExampleConfig.CACHE_MIN_SIZE, 1).build();
    Knobs updated = knobs.toBuilder().set(ExampleConfig.CACHE_MIN_SIZE, 2).build();
    assertEquals(1, knobs.get(ExampleConfig.CACHE_MIN_SIZE));
    assertEquals(2, updated.get(ExampleConfig.CACHE_MIN_SIZE));
  }
}
