  // The runtime: the part of every generated class that does not depend on its
  // spec. It names java.* types in full, so that no enum of the spec can shadow
  // them.

  private static final java.util.Map<java.lang.String, Entry<?>> entriesByKey = byKey(entries);

  /** Returns the entries, in spec order. */
  public static java.util.List<Entry<?>> entries() {
    return entries;
  }

  /**
   * Returns the knobs in a map of string forms.
   *
   * @throws IllegalArgumentException if a key is unknown or a value is invalid
   */
  public static Knobs parse(java.util.Map<java.lang.String, java.lang.String> map) {
    Knobs.Builder builder = builder();
    for (java.util.Map.Entry<java.lang.String, java.lang.String> pair : map.entrySet()) {
      Entry<?> entry = entriesByKey.get(pair.getKey());
      if (entry == null) {
        throw new java.lang.IllegalArgumentException("Unknown knob '" + pair.getKey() + "'");
      }
      setParsed(builder, entry, pair.getValue());
    }
    return builder.build();
  }

  /**
   * Returns the knobs in the entries of a map whose keys start with the prefix of this class's
   * keys, and ignores the other entries, so the map can hold the entries of other systems too.
   *
   * @throws IllegalArgumentException if a key with the prefix is unknown or a value is invalid
   */
  public static Knobs parseByPrefix(java.util.Map<java.lang.String, java.lang.String> map) {
    java.util.Map<java.lang.String, java.lang.String> own = new java.util.LinkedHashMap<>();
    for (java.util.Map.Entry<java.lang.String, java.lang.String> pair : map.entrySet()) {
      if (pair.getKey().startsWith(prefix)) {
        own.put(pair.getKey(), pair.getValue());
      }
    }
    return parse(own);
  }

  /** Returns a builder with no knob set. */
  public static Knobs.Builder builder() {
    return new Knobs.Builder();
  }

  private static java.util.Map<java.lang.String, Entry<?>> byKey(java.util.List<Entry<?>> list) {
    java.util.Map<java.lang.String, Entry<?>> byKey = new java.util.HashMap<>();
    for (Entry<?> entry : list) {
      byKey.put(entry.key(), entry);
    }
    return byKey;
  }

  private static <T> void setParsed(Knobs.Builder builder, Entry<T> entry, java.lang.String s) {
    builder.set(entry, entry.parse(s));
  }

  /**
   * A knob: a typed configuration entry with a key, a default and a doc. Only this class creates
   * entries, as its constants.
   *
   * <p>Every value has a string form, the form it takes in a configuration map. {@link #parse}
   * accepts exactly the string forms of the knobconf spec format, and {@link #format} produces
   * them.
   *
   * @param <T> the type of the values
   */
  public static final class Entry<T> {
    /** The type of an entry. */
    public enum Type {
      BOOL,
      INT32,
      INT64,
      DOUBLE,
      STRING,
      ENUM
    }

    private static final java.util.regex.Pattern INTEGER =
        java.util.regex.Pattern.compile("-?(0|[1-9][0-9]*)");
    private static final java.util.regex.Pattern DOUBLE =
        java.util.regex.Pattern.compile("-?(0|[1-9][0-9]*)(\\.[0-9]+)?([eE][-+]?[0-9]+)?");

    private final java.lang.String key;
    private final Type type;
    private final T defaultValue;
    private final java.lang.String doc;
    private final java.lang.String expected;
    // Returns null for a string that is not a valid string form.
    private final java.util.function.Function<java.lang.String, T> parser;
    private final java.util.function.Function<T, java.lang.String> formatter;
    private final java.util.List<Check<T>> checks;

    private Entry(
        java.lang.String key,
        Type type,
        T defaultValue,
        java.lang.String doc,
        java.lang.String expected,
        java.util.function.Function<java.lang.String, T> parser,
        java.util.function.Function<T, java.lang.String> formatter,
        java.util.List<Check<T>> checks) {
      this.key = key;
      this.type = type;
      this.defaultValue = defaultValue;
      this.doc = doc;
      this.expected = expected;
      this.parser = parser;
      this.formatter = formatter;
      this.checks = checks;
    }

    private static Entry<java.lang.Boolean> ofBool(
        java.lang.String key, boolean defaultValue, java.lang.String doc) {
      return new Entry<>(
          key,
          Type.BOOL,
          defaultValue,
          doc,
          "true or false",
          s ->
              s.equals("true")
                  ? java.lang.Boolean.TRUE
                  : s.equals("false") ? java.lang.Boolean.FALSE : null,
          java.lang.String::valueOf,
          java.util.Collections.emptyList());
    }

    @java.lang.SafeVarargs
    private static Entry<java.lang.Integer> ofInt32(
        java.lang.String key,
        int defaultValue,
        java.lang.String doc,
        Check<java.lang.Integer>... checks) {
      return new Entry<>(
          key,
          Type.INT32,
          defaultValue,
          doc,
          "an int32",
          s -> parseInteger(s, java.lang.Integer::valueOf),
          java.lang.String::valueOf,
          java.util.Arrays.asList(checks));
    }

    @java.lang.SafeVarargs
    private static Entry<java.lang.Long> ofInt64(
        java.lang.String key,
        long defaultValue,
        java.lang.String doc,
        Check<java.lang.Long>... checks) {
      return new Entry<>(
          key,
          Type.INT64,
          defaultValue,
          doc,
          "an int64",
          s -> parseInteger(s, java.lang.Long::valueOf),
          java.lang.String::valueOf,
          java.util.Arrays.asList(checks));
    }

    @java.lang.SafeVarargs
    private static Entry<java.lang.Double> ofDouble(
        java.lang.String key,
        double defaultValue,
        java.lang.String doc,
        Check<java.lang.Double>... checks) {
      return new Entry<>(
          key,
          Type.DOUBLE,
          defaultValue,
          doc,
          "a finite double",
          Entry::parseDouble,
          java.lang.String::valueOf,
          java.util.Arrays.asList(checks));
    }

    @java.lang.SafeVarargs
    private static Entry<java.lang.String> ofString(
        java.lang.String key,
        java.lang.String defaultValue,
        java.lang.String doc,
        Check<java.lang.String>... checks) {
      return new Entry<>(
          key,
          Type.STRING,
          defaultValue,
          doc,
          "a string",
          java.util.function.Function.identity(),
          java.util.function.Function.identity(),
          java.util.Arrays.asList(checks));
    }

    // The string forms of an enum entry are the names of its constants.
    private static <E extends java.lang.Enum<E>> Entry<E> ofEnum(
        java.lang.String key,
        java.lang.Class<E> enumClass,
        E defaultValue,
        java.lang.String doc) {
      E[] constants = enumClass.getEnumConstants();
      java.lang.String[] names =
          java.util.Arrays.stream(constants)
              .map(java.lang.Enum::name)
              .toArray(java.lang.String[]::new);
      return new Entry<>(
          key,
          Type.ENUM,
          defaultValue,
          doc,
          "one of " + java.lang.String.join(", ", names),
          s ->
              java.util.Arrays.stream(constants)
                  .filter(c -> c.name().equals(s))
                  .findFirst()
                  .orElse(null),
          java.lang.Enum::name,
          java.util.Collections.emptyList());
    }

    public java.lang.String key() {
      return key;
    }

    public Type type() {
      return type;
    }

    public java.lang.String doc() {
      return doc;
    }

    public T defaultValue() {
      return defaultValue;
    }

    /** Returns the string form of the default. */
    public java.lang.String defaultString() {
      return format(defaultValue);
    }

    /**
     * Returns the value of a string form.
     *
     * @throws IllegalArgumentException if {@code s} is not a valid string form of this entry, or
     *     its value does not meet the entry's checks
     */
    public T parse(java.lang.String s) {
      T value = parser.apply(s);
      if (value == null) {
        throw invalid(s, expected);
      }
      checkValue(value, s);
      return value;
    }

    /** Returns the string form of a value. */
    public java.lang.String format(T value) {
      return formatter.apply(value);
    }

    @java.lang.Override
    public java.lang.String toString() {
      return key;
    }

    // Throws IllegalArgumentException if value does not meet a check.
    private void checkValue(T value) {
      if (!checks.isEmpty()) {
        checkValue(value, format(value));
      }
    }

    // Throws IllegalArgumentException, naming s as the value, if value does not meet a check.
    private void checkValue(T value, java.lang.String s) {
      for (Check<T> check : checks) {
        if (!check.holds(value)) {
          throw invalid(s, "a value " + check.description());
        }
      }
    }

    private java.lang.IllegalArgumentException invalid(
        java.lang.String s, java.lang.String expected) {
      return new java.lang.IllegalArgumentException(
          java.lang.String.format(
              "Invalid value '%s' for knob '%s', expected %s", s, key, expected));
    }

    private static <N> N parseInteger(
        java.lang.String s, java.util.function.Function<java.lang.String, N> valueOf) {
      if (!INTEGER.matcher(s).matches()) {
        return null;
      }
      try {
        return valueOf.apply(s);
      } catch (java.lang.NumberFormatException e) {
        // The digits are valid, so the value is out of range.
        return null;
      }
    }

    private static java.lang.Double parseDouble(java.lang.String s) {
      if (!DOUBLE.matcher(s).matches()) {
        return null;
      }
      double value = java.lang.Double.parseDouble(s);
      return java.lang.Double.isInfinite(value) ? null : value;
    }
  }

  /**
   * A condition that the values of an entry must meet, with its description. Only this class
   * creates checks, for its entries.
   *
   * @param <T> the type of the values
   */
  public static final class Check<T> {
    private final java.util.function.Predicate<T> holds;
    private final java.lang.String description;

    private Check(java.util.function.Predicate<T> holds, java.lang.String description) {
      this.holds = holds;
      this.description = description;
    }

    private static <T> Check<T> of(
        java.util.function.Predicate<T> holds, java.lang.String description) {
      return new Check<>(holds, description);
    }

    /** Returns whether a value meets this check. */
    public boolean holds(T value) {
      return holds.test(value);
    }

    /** Returns what values must be, such as {@code ">= 1"}. */
    public java.lang.String description() {
      return description;
    }
  }

  /**
   * An immutable set of values for the entries of this class. A knob with no value set reads as
   * its default.
   */
  public static final class Knobs {
    private final java.util.Map<Entry<?>, java.lang.Object> values;

    private Knobs(java.util.Map<Entry<?>, java.lang.Object> values) {
      this.values = values;
    }

    /** Returns the value set for the entry, or its default if none is set. */
    @java.lang.SuppressWarnings("unchecked")
    public <T> T get(Entry<T> entry) {
      java.lang.Object value = values.get(entry);
      return value == null ? entry.defaultValue() : (T) value;
    }

    /**
     * Returns the string forms of the values that are set, in spec order. Knobs with no value set
     * are left out.
     */
    public java.util.Map<java.lang.String, java.lang.String> toMap() {
      java.util.Map<java.lang.String, java.lang.String> map = new java.util.LinkedHashMap<>();
      for (Entry<?> entry : entries) {
        if (values.containsKey(entry)) {
          map.put(entry.key(), format(entry, values.get(entry)));
        }
      }
      return map;
    }

    /** Returns a builder holding the same values. */
    public Builder toBuilder() {
      Builder builder = new Builder();
      builder.values.putAll(values);
      return builder;
    }

    @java.lang.Override
    public java.lang.String toString() {
      return toMap().toString();
    }

    @java.lang.SuppressWarnings("unchecked")
    private static <T> java.lang.String format(Entry<T> entry, java.lang.Object value) {
      return entry.format((T) value);
    }

    /** A builder of {@link Knobs}. */
    public static final class Builder {
      private final java.util.Map<Entry<?>, java.lang.Object> values = new java.util.HashMap<>();

      private Builder() {}

      /**
       * Sets the value of an entry and returns this builder.
       *
       * @throws NullPointerException if the value is null
       * @throws IllegalArgumentException if the value does not meet the entry's checks
       */
      public <T> Builder set(Entry<T> entry, T value) {
        java.util.Objects.requireNonNull(value, "value");
        entry.checkValue(value);
        values.put(entry, value);
        return this;
      }

      /** Returns the knobs. */
      public Knobs build() {
        return new Knobs(new java.util.HashMap<>(values));
      }
    }
  }
