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
import java.util.function.Function;
import java.util.regex.Pattern;

/**
 * A knob: a typed configuration entry with a key, a default and a doc. Generated code creates the
 * entries of a spec as constants.
 *
 * <p>Every value has a string form, the form it takes in a configuration map. {@link #parse}
 * accepts exactly the string forms of docs/spec.md and {@link #format} produces them.
 *
 * @param <T> the type of the values
 */
public final class Entry<T> {
  /** The type of an entry. */
  public enum Type {
    BOOL,
    INT32,
    INT64,
    DOUBLE,
    STRING,
    ENUM
  }

  private static final Pattern INTEGER = Pattern.compile("-?(0|[1-9][0-9]*)");
  private static final Pattern DOUBLE =
      Pattern.compile("-?(0|[1-9][0-9]*)(\\.[0-9]+)?([eE][-+]?[0-9]+)?");

  private final String key;
  private final Type type;
  private final T defaultValue;
  private final String doc;
  private final String expected;
  // Returns null for a string that is not a valid string form.
  private final Function<String, T> parser;
  private final Function<T, String> formatter;

  private Entry(
      String key,
      Type type,
      T defaultValue,
      String doc,
      String expected,
      Function<String, T> parser,
      Function<T, String> formatter) {
    this.key = key;
    this.type = type;
    this.defaultValue = defaultValue;
    this.doc = doc;
    this.expected = expected;
    this.parser = parser;
    this.formatter = formatter;
  }

  /** Returns a {@link Type#BOOL} entry. */
  public static Entry<Boolean> ofBool(String key, boolean defaultValue, String doc) {
    return new Entry<>(
        key,
        Type.BOOL,
        defaultValue,
        doc,
        "true or false",
        s -> s.equals("true") ? Boolean.TRUE : s.equals("false") ? Boolean.FALSE : null,
        String::valueOf);
  }

  /** Returns a {@link Type#INT32} entry. */
  public static Entry<Integer> ofInt32(String key, int defaultValue, String doc) {
    return new Entry<>(
        key,
        Type.INT32,
        defaultValue,
        doc,
        "an int32",
        s -> parseInteger(s, Integer::valueOf),
        String::valueOf);
  }

  /** Returns a {@link Type#INT64} entry. */
  public static Entry<Long> ofInt64(String key, long defaultValue, String doc) {
    return new Entry<>(
        key,
        Type.INT64,
        defaultValue,
        doc,
        "an int64",
        s -> parseInteger(s, Long::valueOf),
        String::valueOf);
  }

  /** Returns a {@link Type#DOUBLE} entry. */
  public static Entry<Double> ofDouble(String key, double defaultValue, String doc) {
    return new Entry<>(
        key,
        Type.DOUBLE,
        defaultValue,
        doc,
        "a finite double",
        Entry::parseDouble,
        String::valueOf);
  }

  /** Returns a {@link Type#STRING} entry. */
  public static Entry<String> ofString(String key, String defaultValue, String doc) {
    return new Entry<>(
        key, Type.STRING, defaultValue, doc, "a string", Function.identity(), Function.identity());
  }

  /** Returns a {@link Type#ENUM} entry, whose string forms are the names of the constants. */
  public static <E extends Enum<E>> Entry<E> ofEnum(
      String key, Class<E> enumClass, E defaultValue, String doc) {
    E[] constants = enumClass.getEnumConstants();
    String[] names = Arrays.stream(constants).map(Enum::name).toArray(String[]::new);
    return new Entry<>(
        key,
        Type.ENUM,
        defaultValue,
        doc,
        "one of " + String.join(", ", names),
        s -> Arrays.stream(constants).filter(c -> c.name().equals(s)).findFirst().orElse(null),
        Enum::name);
  }

  public String key() {
    return key;
  }

  public Type type() {
    return type;
  }

  public String doc() {
    return doc;
  }

  public T defaultValue() {
    return defaultValue;
  }

  /** Returns the string form of the default. */
  public String defaultString() {
    return format(defaultValue);
  }

  /**
   * Returns the value of a string form.
   *
   * @throws IllegalArgumentException if {@code s} is not a valid string form of this entry
   */
  public T parse(String s) {
    T value = parser.apply(s);
    if (value == null) {
      throw new IllegalArgumentException(
          String.format("Invalid value '%s' for knob '%s', expected %s", s, key, expected));
    }
    return value;
  }

  /** Returns the string form of a value. */
  public String format(T value) {
    return formatter.apply(value);
  }

  @Override
  public String toString() {
    return key;
  }

  private static <N> N parseInteger(String s, Function<String, N> valueOf) {
    if (!INTEGER.matcher(s).matches()) {
      return null;
    }
    try {
      return valueOf.apply(s);
    } catch (NumberFormatException e) {
      // The digits are valid, so the value is out of range.
      return null;
    }
  }

  private static Double parseDouble(String s) {
    if (!DOUBLE.matcher(s).matches()) {
      return null;
    }
    double value = Double.parseDouble(s);
    return Double.isInfinite(value) ? null : value;
  }
}
