//! Compares the generated files of tests/data/example.knobs.toml with the
//! expected files under tests/data/expected. Set KNOBCONF_UPDATE_GOLDEN to
//! rewrite the expected files instead.

use std::fs;
use std::path::Path;

use knobconf::{Lang, generate, spec};

#[test]
fn test_golden() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    let spec = spec::parse(&fs::read_to_string(data.join("example.knobs.toml")).unwrap()).unwrap();
    for lang in [Lang::Cpp, Lang::Rust, Lang::Java] {
        let output = generate(&spec, "example.knobs.toml", lang).unwrap();
        let expected = data.join("expected").join(&output.path);
        if std::env::var_os("KNOBCONF_UPDATE_GOLDEN").is_some() {
            fs::create_dir_all(expected.parent().unwrap()).unwrap();
            fs::write(&expected, &output.content).unwrap();
        }
        assert_eq!(
            output.content,
            fs::read_to_string(&expected).unwrap(),
            "{}",
            expected.display()
        );
    }
}
