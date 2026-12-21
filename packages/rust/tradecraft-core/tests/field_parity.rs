//! The slug and the `argument-hint` against `tests/fixtures/field-parity.json`,
//! the vectors `@osdlc/skillwright-fields` (TypeScript) is tested against too.
//! The arguments rules read the same file in `frontmatter.rs`, where the
//! validator is private.

use agent_adapt::Argument;
use agent_adapt::render::derive_argument_hint;
use serde_json::Value;
use tradecraft_core::discover::slugify;

fn fixture() -> Value {
    serde_json::from_str(include_str!("fixtures/field-parity.json")).unwrap()
}

#[test]
fn slugify_matches_the_shared_vectors() {
    let cases = fixture();
    let cases = cases["slugify"].as_array().unwrap();
    assert!(!cases.is_empty());
    for case in cases {
        let input = case["input"].as_str().unwrap();
        assert_eq!(
            slugify(input),
            case["expected"].as_str().unwrap(),
            "{input:?}"
        );
    }
}

#[test]
fn the_argument_hint_matches_the_shared_vectors() {
    let cases = fixture();
    let cases = cases["hint"].as_array().unwrap();
    assert!(!cases.is_empty());
    for case in cases {
        let arguments: Vec<Argument> = serde_json::from_value(case["arguments"].clone()).unwrap();
        let expected = case["expected"].as_str().map(str::to_owned);
        assert_eq!(
            derive_argument_hint(&arguments),
            expected,
            "{}",
            case["case"]
        );
    }
}
