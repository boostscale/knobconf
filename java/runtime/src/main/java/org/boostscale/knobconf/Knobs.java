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

import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.Objects;

/**
 * An immutable set of values for the entries of one spec. A knob with no value set reads as its
 * default.
 */
public final class Knobs {
  private final Spec spec;
  private final Map<Entry<?>, Object> values;

  private Knobs(Spec spec, Map<Entry<?>, Object> values) {
    this.spec = spec;
    this.values = values;
  }

  /**
   * Returns the value set for the entry, or its default if none is set.
   *
   * @throws IllegalArgumentException if the entry is not in the spec of these knobs
   */
  @SuppressWarnings("unchecked")
  public <T> T get(Entry<T> entry) {
    checkInSpec(spec, entry);
    Object value = values.get(entry);
    return value == null ? entry.defaultValue() : (T) value;
  }

  /**
   * Returns the string forms of the values that are set, in spec order. Knobs with no value set are
   * left out.
   */
  public Map<String, String> toMap() {
    Map<String, String> map = new LinkedHashMap<>();
    for (Entry<?> entry : spec.entries()) {
      if (values.containsKey(entry)) {
        map.put(entry.key(), format(entry, values.get(entry)));
      }
    }
    return map;
  }

  /** Returns a builder holding the same values. */
  public Builder toBuilder() {
    Builder builder = new Builder(spec);
    builder.values.putAll(values);
    return builder;
  }

  @Override
  public String toString() {
    return toMap().toString();
  }

  @SuppressWarnings("unchecked")
  private static <T> String format(Entry<T> entry, Object value) {
    return entry.format((T) value);
  }

  private static void checkInSpec(Spec spec, Entry<?> entry) {
    if (!spec.contains(entry)) {
      throw new IllegalArgumentException("Knob '" + entry.key() + "' is not in this spec");
    }
  }

  /** A builder of {@link Knobs}. */
  public static final class Builder {
    private final Spec spec;
    private final Map<Entry<?>, Object> values = new HashMap<>();

    Builder(Spec spec) {
      this.spec = spec;
    }

    /**
     * Sets the value of an entry and returns this builder.
     *
     * @throws IllegalArgumentException if the entry is not in the spec of this builder
     * @throws NullPointerException if the value is null
     */
    public <T> Builder set(Entry<T> entry, T value) {
      checkInSpec(spec, entry);
      values.put(entry, Objects.requireNonNull(value, "value"));
      return this;
    }

    /** Returns the knobs. */
    public Knobs build() {
      return new Knobs(spec, new HashMap<>(values));
    }
  }
}
