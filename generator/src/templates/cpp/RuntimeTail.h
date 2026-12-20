// The rest of the runtime, which needs entries().

namespace detail {

inline const std::unordered_map<std::string_view, const EntryBase*>&
entriesByKey() {
  static const std::unordered_map<std::string_view, const EntryBase*> byKey =
      [] {
        std::unordered_map<std::string_view, const EntryBase*> map;
        for (const EntryBase* entry : entries()) {
          map.emplace(entry->key(), entry);
        }
        return map;
      }();
  return byKey;
}

inline void checkEntry(const EntryBase& entry) {
  auto it = entriesByKey().find(entry.key());
  if (it == entriesByKey().end() || it->second != &entry) {
    throw Error("Knob '" + entry.key() + "' is not one of this namespace's");
  }
}

} // namespace detail

inline std::unordered_map<std::string, std::string> Knobs::toMap() const {
  std::unordered_map<std::string, std::string> map;
  for (const auto& [entry, value] : values_) {
    map.emplace(entry->key(), entry->formatAny(value));
  }
  return map;
}

inline Knobs parse(const std::unordered_map<std::string, std::string>& map) {
  Knobs::Builder builder;
  for (const auto& [key, value] : map) {
    auto it = detail::entriesByKey().find(key);
    if (it == detail::entriesByKey().end()) {
      throw Error("Unknown knob '" + key + "'");
    }
    builder.values_[it->second] = it->second->parseAny(value);
  }
  return builder.build();
}

inline Knobs parseByPrefix(
    const std::unordered_map<std::string, std::string>& map) {
  std::unordered_map<std::string, std::string> own;
  for (const auto& [key, value] : map) {
    if (key.compare(0, kPrefix.size(), kPrefix) == 0) {
      own.emplace(key, value);
    }
  }
  return parse(own);
}

inline Knobs::Builder builder() {
  return Knobs::Builder();
}
