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

// The C++ runtime of the code knobconf generates. See docs/spec.md.

#pragma once

#include <any>
#include <charconv>
#include <cmath>
#include <cstdint>
#include <locale>
#include <regex>
#include <sstream>
#include <stdexcept>
#include <string>
#include <string_view>
#include <type_traits>
#include <unordered_map>
#include <utility>
#include <vector>

namespace knobconf {

/// An error from parsing a value, or from using an entry with knobs of
/// another spec.
class Error : public std::invalid_argument {
 public:
  using std::invalid_argument::invalid_argument;
};

/// The type of an entry.
enum class Type { kBool, kInt32, kInt64, kDouble, kString, kEnum };

class Knobs;
class Spec;

/// The part of an entry that does not depend on its value type, so that a
/// spec can hold entries of every type.
class EntryBase {
 public:
  virtual ~EntryBase() = default;

  // Not copyable, because specs and knobs refer to entries by address.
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
  friend class Spec;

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

} // namespace detail

/// A knob: a typed configuration entry with a key, a default and a doc.
/// Generated code creates the entries of a spec as constants.
///
/// Every value has a string form, the form it takes in a configuration map.
/// parse() accepts exactly the string forms of docs/spec.md and format()
/// produces them.
template <typename T>
class Entry final : public EntryBase {
 public:
  /// Creates an entry of a type that is not an enum.
  Entry(std::string key, T defaultValue, std::string doc)
      : EntryBase(std::move(key), detail::typeOf<T>(), std::move(doc)),
        defaultValue_(std::move(defaultValue)) {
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
  /// string form of this entry.
  T parse(std::string_view s) const;

  /// Returns the string form of a value.
  std::string format(const T& value) const;

 private:
  std::any parseAny(std::string_view s) const override {
    return parse(s);
  }

  std::string formatAny(const std::any& value) const override {
    return format(std::any_cast<const T&>(value));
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
};

/// An immutable set of values for the entries of one spec. A knob with no
/// value set reads as its default.
class Knobs {
 public:
  /// A builder of Knobs.
  class Builder {
   public:
    /// Sets the value of an entry and returns this builder. Throws Error if
    /// the entry is not in the spec of this builder.
    template <typename T>
    Builder& set(
        const Entry<T>& entry,
        typename detail::Identity<T>::type value);

    /// Returns the knobs.
    Knobs build() const {
      return Knobs(spec_, values_);
    }

   private:
    friend class Knobs;
    friend class Spec;

    explicit Builder(const Spec* spec) : spec_(spec) {}

    // Sets a value already wrapped in an std::any of the entry's value type.
    void setAny(const EntryBase& entry, std::any value);

    const Spec* spec_;
    std::unordered_map<const EntryBase*, std::any> values_;
  };

  /// Returns the value set for the entry, or its default if none is set.
  /// Throws Error if the entry is not in the spec of these knobs.
  template <typename T>
  T get(const Entry<T>& entry) const;

  /// Returns the string forms of the values that are set. Knobs with no
  /// value set are left out.
  std::unordered_map<std::string, std::string> toMap() const;

  /// Returns a builder holding the same values.
  Builder toBuilder() const {
    Builder builder(spec_);
    builder.values_ = values_;
    return builder;
  }

 private:
  Knobs(const Spec* spec, std::unordered_map<const EntryBase*, std::any> values)
      : spec_(spec), values_(std::move(values)) {}

  const Spec* spec_;
  std::unordered_map<const EntryBase*, std::any> values_;
};

/// The entries of one spec, in spec order. Generated code creates one per
/// spec.
class Spec {
 public:
  /// Creates the spec of these entries. Throws Error if two entries have the
  /// same key.
  explicit Spec(std::vector<const EntryBase*> entries)
      : entries_(std::move(entries)) {
    for (const EntryBase* entry : entries_) {
      if (!entriesByKey_.emplace(entry->key(), entry).second) {
        throw Error("Duplicate knob '" + entry->key() + "'");
      }
    }
  }

  // Not copyable, because knobs refer to their spec by address.
  Spec(const Spec&) = delete;
  Spec& operator=(const Spec&) = delete;

  /// Returns the entries, in spec order.
  const std::vector<const EntryBase*>& entries() const {
    return entries_;
  }

  /// Returns the knobs in a map of string forms. Throws Error on an unknown
  /// key or an invalid value.
  Knobs parse(const std::unordered_map<std::string, std::string>& map) const {
    Knobs::Builder builder(this);
    for (const auto& [key, value] : map) {
      auto it = entriesByKey_.find(key);
      if (it == entriesByKey_.end()) {
        throw Error("Unknown knob '" + key + "'");
      }
      builder.setAny(*it->second, it->second->parseAny(value));
    }
    return builder.build();
  }

  /// Returns a builder with no knob set.
  Knobs::Builder builder() const {
    return Knobs::Builder(this);
  }

 private:
  friend class Knobs;
  friend class Knobs::Builder;

  // Throws Error if the entry is not one of this spec's.
  void checkContains(const EntryBase& entry) const {
    auto it = entriesByKey_.find(entry.key());
    if (it == entriesByKey_.end() || it->second != &entry) {
      throw Error("Knob '" + entry.key() + "' is not in this spec");
    }
  }

  const std::vector<const EntryBase*> entries_;
  std::unordered_map<std::string, const EntryBase*> entriesByKey_;
};

template <typename T>
T Entry<T>::parse(std::string_view s) const {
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
  setAny(entry, std::move(value));
  return *this;
}

inline void Knobs::Builder::setAny(const EntryBase& entry, std::any value) {
  spec_->checkContains(entry);
  values_[&entry] = std::move(value);
}

template <typename T>
T Knobs::get(const Entry<T>& entry) const {
  spec_->checkContains(entry);
  auto it = values_.find(&entry);
  return it == values_.end() ? entry.defaultValue()
                             : std::any_cast<const T&>(it->second);
}

inline std::unordered_map<std::string, std::string> Knobs::toMap() const {
  std::unordered_map<std::string, std::string> map;
  for (const auto& [entry, value] : values_) {
    map.emplace(entry->key(), entry->formatAny(value));
  }
  return map;
}

} // namespace knobconf
