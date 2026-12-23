// The runtime: the part of every generated header that does not depend on its
// spec. RuntimeTail.h, after the knobs, holds the part that needs entries().

/// An error from parsing a value, or from using an entry that is not one of
/// this namespace's.
class Error : public std::invalid_argument {
 public:
  using std::invalid_argument::invalid_argument;
};

/// The type of an entry.
enum class Type { kBool, kInt32, kInt64, kDouble, kString, kEnum };

class EntryBase;
class Knobs;

/// Returns the entries, in spec order.
inline const std::vector<const EntryBase*>& entries();

/// Returns the knobs in a map of string forms. Throws Error on an unknown key
/// or an invalid value.
inline Knobs parse(const std::unordered_map<std::string, std::string>& map);

/// Returns the knobs in the entries of a map whose keys start with kPrefix, and
/// ignores the other entries, so the map can hold the entries of other systems
/// too. Throws Error on an unknown key with the prefix or an invalid value.
inline Knobs parseByPrefix(
    const std::unordered_map<std::string, std::string>& map);

/// The part of an entry that does not depend on its value type, so that
/// entries() can hold entries of every type.
class EntryBase {
 public:
  virtual ~EntryBase() = default;

  // Not copyable, because knobs refer to entries by address.
  EntryBase(const EntryBase&) = delete;
  EntryBase& operator=(const EntryBase&) = delete;

  const std::string& key() const {
    return key_;
  }

  Type type() const {
    return type_;
  }

  const std::string& doc() const {
    return doc_;
  }

  /// Returns the string form of the default.
  virtual std::string defaultString() const = 0;

 protected:
  EntryBase(std::string key, Type type, std::string doc)
      : key_(std::move(key)), type_(type), doc_(std::move(doc)) {}

 private:
  friend class Knobs;
  friend Knobs parse(const std::unordered_map<std::string, std::string>& map);

  // Returns the value of a string form, as an std::any holding the value
  // type. Throws Error on an invalid string form.
  virtual std::any parseAny(std::string_view s) const = 0;
  // Returns the string form of an std::any holding the value type.
  virtual std::string formatAny(const std::any& value) const = 0;

  const std::string key_;
  const Type type_;
  const std::string doc_;
};

namespace detail {

template <typename T>
constexpr Type typeOf() {
  if constexpr (std::is_same_v<T, bool>) {
    return Type::kBool;
  } else if constexpr (std::is_same_v<T, std::int32_t>) {
    return Type::kInt32;
  } else if constexpr (std::is_same_v<T, std::int64_t>) {
    return Type::kInt64;
  } else if constexpr (std::is_same_v<T, double>) {
    return Type::kDouble;
  } else if constexpr (std::is_same_v<T, std::string>) {
    return Type::kString;
  } else {
    static_assert(
        std::is_enum_v<T>,
        "Entry supports bool, std::int32_t, std::int64_t, double, std::string and enums");
    return Type::kEnum;
  }
}

// Makes a parameter take part in no template argument deduction, so that
// set(INT64_ENTRY, 5) deduces T from the entry alone. std::type_identity
// needs C++20.
template <typename T>
struct Identity {
  using type = T;
};

// Throws Error if the entry is not one of entries().
inline void checkEntry(const EntryBase& entry);

} // namespace detail

/// A condition that the values of an entry must meet, with its description.
/// The generated code creates the checks of each entry.
template <typename T>
class Check {
 public:
  Check(bool (*holds)(const T&), std::string description)
      : holds_(holds), description_(std::move(description)) {}

  /// Returns whether a value meets this check.
  bool holds(const T& value) const {
    return holds_(value);
  }

  /// Returns what values must be, such as ">= 1".
  const std::string& description() const {
    return description_;
  }

 private:
  bool (*holds_)(const T&);
  std::string description_;
};

/// A knob: a typed configuration entry with a key, a default and a doc. The
/// generated code creates the entries of this namespace as constants.
///
/// Every value has a string form, the form it takes in a configuration map.
/// parse() accepts exactly the string forms of the knobconf spec format, and
/// format() produces them.
template <typename T>
class Entry final : public EntryBase {
 public:
  /// Creates an entry of a type that is not an enum, whose values must meet
  /// the checks.
  Entry(
      std::string key,
      T defaultValue,
      std::string doc,
      std::vector<Check<T>> checks = {})
      : EntryBase(std::move(key), detail::typeOf<T>(), std::move(doc)),
        defaultValue_(std::move(defaultValue)),
        checks_(std::move(checks)) {
    static_assert(
        !std::is_enum_v<T>, "An enum entry needs the names of its values");
  }

  /// Creates an entry of an enum type, whose values must be 0 to
  /// names.size() - 1 in order, with these names as their string forms.
  Entry(
      std::string key,
      T defaultValue,
      std::vector<std::string> names,
      std::string doc)
      : EntryBase(std::move(key), Type::kEnum, std::move(doc)),
        defaultValue_(defaultValue),
        names_(std::move(names)) {
    static_assert(std::is_enum_v<T>, "Only an enum entry has names");
  }

  const T& defaultValue() const {
    return defaultValue_;
  }

  std::string defaultString() const override {
    return format(defaultValue_);
  }

  /// Returns the value of a string form. Throws Error if s is not a valid
  /// string form of this entry, or its value does not meet the entry's checks.
  T parse(std::string_view s) const {
    T value = parseForm(s);
    checkValue(value, s);
    return value;
  }

  /// Throws Error if a value does not meet the checks of this entry.
  void checkValue(const T& value) const {
    if (!checks_.empty()) {
      checkValue(value, format(value));
    }
  }

  /// Returns the string form of a value.
  std::string format(const T& value) const;

 private:
  std::any parseAny(std::string_view s) const override {
    return parse(s);
  }

  std::string formatAny(const std::any& value) const override {
    return format(std::any_cast<const T&>(value));
  }

  // Returns the value of a string form, without the checks. Throws Error if s
  // is not a valid string form.
  T parseForm(std::string_view s) const;

  // Throws Error, naming s as the value, if value does not meet a check.
  void checkValue(const T& value, std::string_view s) const {
    for (const auto& check : checks_) {
      if (!check.holds(value)) {
        fail(s, "a value " + check.description());
      }
    }
  }

  [[noreturn]] void fail(std::string_view s, const std::string& expected)
      const {
    throw Error(
        "Invalid value '" + std::string(s) + "' for knob '" + key() +
        "', expected " + expected);
  }

  const T defaultValue_;
  // The names of the enum values, indexed by value. Empty for other types.
  const std::vector<std::string> names_;
  const std::vector<Check<T>> checks_;
};

/// An immutable set of values for the entries of this namespace. A knob with
/// no value set reads as its default.
class Knobs {
 public:
  /// A builder of Knobs.
  class Builder {
   public:
    /// Sets the value of an entry and returns this builder. Throws Error if
    /// the entry is not one of this namespace's, or the value does not meet
    /// its checks.
    template <typename T>
    Builder& set(
        const Entry<T>& entry,
        typename detail::Identity<T>::type value);

    /// Returns the knobs.
    Knobs build() const {
      return Knobs(values_);
    }

   private:
    friend class Knobs;
    friend Builder builder();
    friend Knobs parse(const std::unordered_map<std::string, std::string>& map);

    Builder() = default;

    std::unordered_map<const EntryBase*, std::any> values_;
  };

  /// Returns the value set for the entry, or its default if none is set.
  /// Throws Error if the entry is not one of this namespace's.
  template <typename T>
  T get(const Entry<T>& entry) const;

  /// Returns the string forms of the values that are set. Knobs with no
  /// value set are left out.
  std::unordered_map<std::string, std::string> toMap() const;

  /// Returns a builder holding the same values.
  Builder toBuilder() const {
    Builder builder;
    builder.values_ = values_;
    return builder;
  }

 private:
  explicit Knobs(std::unordered_map<const EntryBase*, std::any> values)
      : values_(std::move(values)) {}

  std::unordered_map<const EntryBase*, std::any> values_;
};

/// Returns a builder with no knob set.
inline Knobs::Builder builder();

template <typename T>
T Entry<T>::parseForm(std::string_view s) const {
  if constexpr (std::is_same_v<T, bool>) {
    if (s == "true") {
      return true;
    }
    if (s == "false") {
      return false;
    }
    fail(s, "true or false");
  } else if constexpr (
      std::is_same_v<T, std::int32_t> || std::is_same_v<T, std::int64_t>) {
    static const std::regex kInteger("-?(0|[1-9][0-9]*)");
    T value{};
    if (std::regex_match(s.data(), s.data() + s.size(), kInteger) &&
        std::from_chars(s.data(), s.data() + s.size(), value).ec ==
            std::errc()) {
      return value;
    }
    fail(s, std::is_same_v<T, std::int32_t> ? "an int32" : "an int64");
  } else if constexpr (std::is_same_v<T, double>) {
    static const std::regex kDouble(
        R"(-?(0|[1-9][0-9]*)(\.[0-9]+)?([eE][-+]?[0-9]+)?)");
    if (std::regex_match(s.data(), s.data() + s.size(), kDouble)) {
      // A stream with the classic locale, because std::from_chars for
      // double is missing from older standard libraries and std::strtod
      // depends on the global locale.
      std::istringstream in{std::string(s)};
      in.imbue(std::locale::classic());
      double value = 0;
      in >> value;
      if (!in.fail() && std::isfinite(value)) {
        return value;
      }
    }
    fail(s, "a finite double");
  } else if constexpr (std::is_same_v<T, std::string>) {
    return std::string(s);
  } else {
    for (std::size_t i = 0; i < names_.size(); ++i) {
      if (names_[i] == s) {
        return static_cast<T>(i);
      }
    }
    std::string expected = "one of ";
    for (std::size_t i = 0; i < names_.size(); ++i) {
      expected += (i == 0 ? "" : ", ") + names_[i];
    }
    fail(s, expected);
  }
}

template <typename T>
std::string Entry<T>::format(const T& value) const {
  if constexpr (std::is_same_v<T, bool>) {
    return value ? "true" : "false";
  } else if constexpr (
      std::is_same_v<T, std::int32_t> || std::is_same_v<T, std::int64_t>) {
    return std::to_string(value);
  } else if constexpr (std::is_same_v<T, double>) {
    // The shortest form that parses back to the same value.
    char buffer[32];
    return std::string(
        buffer, std::to_chars(buffer, buffer + sizeof(buffer), value).ptr);
  } else if constexpr (std::is_same_v<T, std::string>) {
    return value;
  } else {
    return names_.at(static_cast<std::size_t>(value));
  }
}

template <typename T>
Knobs::Builder& Knobs::Builder::set(
    const Entry<T>& entry,
    typename detail::Identity<T>::type value) {
  detail::checkEntry(entry);
  entry.checkValue(value);
  values_[&entry] = std::move(value);
  return *this;
}

template <typename T>
T Knobs::get(const Entry<T>& entry) const {
  detail::checkEntry(entry);
  auto it = values_.find(&entry);
  return it == values_.end() ? entry.defaultValue()
                             : std::any_cast<const T&>(it->second);
}
