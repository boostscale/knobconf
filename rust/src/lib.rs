//! Tests the Rust module that knobconf generates from the CLI's example spec.

pub mod example {
    include!(concat!(env!("OUT_DIR"), "/example_config.rs"));
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use crate::example::{self, EntryBase, Mode, Type};

    #[test]
    fn test_generated_entries() {
        assert_eq!(example::CACHE_MODE.key(), "example.cache.mode");
        assert_eq!(example::CACHE_MODE.value_type(), Type::Enum);
        assert_eq!(example::CACHE_MODE.default_value(), Mode::Lfu);
        assert_eq!(example::CACHE_MODE.default_string(), "LFU");
        assert_eq!(example::CACHE_MODE.doc(), "The eviction mode.");
        assert_eq!(example::CACHE_MIN_SIZE.default_value(), i32::MIN);
        assert_eq!(example::CACHE_MAX_BYTES.default_value(), i64::MIN);
        assert_eq!(example::CACHE_PATH.default_value(), "C:\\tmp\\\"cache\"\né");
        let keys: Vec<&str> = example::entries().iter().map(|entry| entry.key()).collect();
        assert_eq!(keys.len(), 10);
        assert_eq!(keys[0], "example.cache.enabled");
    }

    #[test]
    fn test_parse_valid_forms() {
        assert!(!example::CACHE_ENABLED.parse("false").unwrap());
        assert_eq!(example::CACHE_MIN_SIZE.parse("-12").unwrap(), -12);
        assert_eq!(
            example::CACHE_MAX_BYTES
                .parse("9223372036854775807")
                .unwrap(),
            i64::MAX
        );
        assert_eq!(
            example::CACHE_LOAD_FACTOR.parse("-1.5E-3").unwrap(),
            -1.5e-3
        );
        assert_eq!(example::CACHE_PATH.parse("").unwrap(), "");
        assert_eq!(example::CACHE_MODE.parse("FIFO_2").unwrap(), Mode::Fifo2);
    }

    #[test]
    fn test_parse_rejects_invalid_forms() {
        let cases = [
            ("cache.enabled", "TRUE"),
            ("cache.enabled", "1"),
            ("cache.minSize", "+1"),
            ("cache.minSize", "01"),
            ("cache.minSize", "1.0"),
            ("cache.minSize", "2147483648"),
            ("cache.maxBytes", "9223372036854775808"),
            ("cache.loadFactor", ".5"),
            ("cache.loadFactor", "1."),
            ("cache.loadFactor", "NaN"),
            ("cache.loadFactor", "Infinity"),
            ("cache.loadFactor", "1e999"),
            ("cache.mode", "lfu"),
        ];
        for (key, value) in cases {
            let key = format!("example.{key}");
            assert!(
                example::parse([(key.as_str(), value)]).is_err(),
                "{key} = {value}"
            );
        }
    }

    #[test]
    fn test_double_round_trip() {
        for value in [0.75, -0.0, 1e20, 4.9e-324, f64::MAX] {
            let entry = &example::CACHE_LOAD_FACTOR;
            assert_eq!(
                entry.parse(&entry.format(&value)).unwrap(),
                value,
                "{value}"
            );
        }
    }

    #[test]
    fn test_parse_and_get() {
        let knobs = example::parse([
            ("example.cache.mode", "LRU"),
            ("example.cache.minSize", "8"),
        ])
        .unwrap();
        assert_eq!(knobs.get(&example::CACHE_MODE), Mode::Lru);
        assert_eq!(knobs.get(&example::CACHE_MIN_SIZE), 8);
        assert!(knobs.get(&example::CACHE_ENABLED));
    }

    #[test]
    fn test_parse_rejects_unknown_key() {
        let error = example::parse([("example.typo", "1")]).unwrap_err();
        assert_eq!(error.to_string(), "Unknown knob 'example.typo'");
    }
    #[test]
    fn test_parse_by_prefix_ignores_keys_without_the_prefix() {
        let knobs = example::parse_by_prefix([
            ("spark.sql.shuffle.partitions", "8"),
            ("example.cache.minSize", "8"),
        ])
        .unwrap();
        assert_eq!(knobs.get(&example::CACHE_MIN_SIZE), 8);
    }

    #[test]
    fn test_parse_by_prefix_rejects_unknown_key_with_the_prefix() {
        let error = example::parse_by_prefix([("example.typo", "1")]).unwrap_err();
        assert_eq!(error.to_string(), "Unknown knob 'example.typo'");
    }

    #[test]
    fn test_parse_rejects_invalid_value() {
        let error = example::parse([("example.cache.mode", "MRU")]).unwrap_err();
        assert_eq!(
            error.to_string(),
            "Invalid value 'MRU' for knob 'example.cache.mode', expected one of LRU, LFU, FIFO_2"
        );
    }

    #[test]
    fn test_parse_checks_bounds() {
        assert_eq!(example::POOL_THREADS.parse("1").unwrap(), 1);
        assert_eq!(example::POOL_THREADS.parse("1023").unwrap(), 1023);
        assert_eq!(example::POOL_IDLE_FRACTION.parse("1").unwrap(), 1.0);
        assert_eq!(
            example::POOL_OFFSET.parse("-9223372036854775807").unwrap(),
            i64::MIN + 1
        );
        for (key, value) in [
            ("pool.threads", "0"),
            ("pool.threads", "1024"),
            ("pool.idleFraction", "-0.0"),
            ("pool.idleFraction", "1.5"),
            ("pool.offset", "-9223372036854775808"),
        ] {
            assert!(
                example::parse([(format!("example.{key}"), value)]).is_err(),
                "{key} = {value}"
            );
        }
    }

    // Strings are as long as their Unicode code points: é is one code point in
    // two UTF-8 bytes, and 😀 one in four bytes and two UTF-16 units.
    #[test]
    fn test_parse_checks_length_in_code_points() {
        assert_eq!(example::POOL_NAME.parse("ab").unwrap(), "ab");
        assert_eq!(example::POOL_NAME.parse("éé").unwrap(), "éé");
        assert!(example::POOL_NAME.parse("é").is_err());
        assert!(example::POOL_NAME.parse("😀").is_err());
        let eight_emoji = "😀".repeat(8);
        assert_eq!(example::POOL_NAME.parse(&eight_emoji).unwrap(), eight_emoji);
        assert!(example::POOL_NAME.parse("abcdefghi").is_err());
    }

    #[test]
    fn test_parse_names_the_failed_check() {
        let error = example::POOL_THREADS.parse("1024").unwrap_err();
        assert_eq!(
            error.to_string(),
            "Invalid value '1024' for knob 'example.pool.threads', expected a value < 1024"
        );
    }

    #[test]
    #[should_panic(
        expected = "Invalid value '0' for knob 'example.pool.threads', expected a value >= 1"
    )]
    fn test_set_panics_on_value_out_of_bounds() {
        example::builder().set(&example::POOL_THREADS, 0);
    }

    #[test]
    fn test_to_map_holds_only_set_values() {
        let knobs = example::builder()
            .set(&example::CACHE_MODE, Mode::Fifo2)
            .set(&example::CACHE_ENABLED, false)
            .build();
        let expected = HashMap::from([
            ("example.cache.enabled".to_string(), "false".to_string()),
            ("example.cache.mode".to_string(), "FIFO_2".to_string()),
        ]);
        assert_eq!(knobs.to_map(), expected);
        assert_eq!(example::parse(&knobs.to_map()).unwrap().to_map(), expected);
    }

    #[test]
    fn test_to_builder_keeps_knobs_unchanged() {
        let knobs = example::builder().set(&example::CACHE_MAX_BYTES, 1).build();
        let updated = knobs.to_builder().set(&example::CACHE_MAX_BYTES, 2).build();
        assert_eq!(knobs.get(&example::CACHE_MAX_BYTES), 1);
        assert_eq!(updated.get(&example::CACHE_MAX_BYTES), 2);
    }
}
