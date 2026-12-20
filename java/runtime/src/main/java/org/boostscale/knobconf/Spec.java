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
package org.boostscale.knobconf;

import java.util.Arrays;
import java.util.Collections;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/** The entries of one spec, in spec order. Generated code creates one per spec. */
public final class Spec {
  private final List<Entry<?>> entries;
  private final Map<String, Entry<?>> entriesByKey = new HashMap<>();

  private Spec(List<Entry<?>> entries) {
    this.entries = Collections.unmodifiableList(entries);
    for (Entry<?> entry : entries) {
      if (entriesByKey.put(entry.key(), entry) != null) {
        throw new IllegalArgumentException("Duplicate knob '" + entry.key() + "'");
      }
    }
  }

  /**
   * Returns the spec of these entries.
   *
   * @throws IllegalArgumentException if two entries have the same key
   */
  public static Spec of(Entry<?>... entries) {
    return new Spec(Arrays.asList(entries.clone()));
  }

  /** Returns the entries, in spec order. */
  public List<Entry<?>> entries() {
    return entries;
  }

  /**
   * Returns the knobs in a map of string forms.
   *
   * @throws IllegalArgumentException if a key is unknown or a value is invalid
   */
  public Knobs parse(Map<String, String> map) {
    Knobs.Builder builder = builder();
    for (Map.Entry<String, String> pair : map.entrySet()) {
      Entry<?> entry = entriesByKey.get(pair.getKey());
      if (entry == null) {
        throw new IllegalArgumentException("Unknown knob '" + pair.getKey() + "'");
      }
      setParsed(builder, entry, pair.getValue());
    }
    return builder.build();
  }

  /** Returns a builder with no knob set. */
  public Knobs.Builder builder() {
    return new Knobs.Builder(this);
  }

  /** Returns whether the entry is one of this spec's. */
  boolean contains(Entry<?> entry) {
    return entriesByKey.get(entry.key()) == entry;
  }

  private static <T> void setParsed(Knobs.Builder builder, Entry<T> entry, String s) {
    builder.set(entry, entry.parse(s));
  }
}
