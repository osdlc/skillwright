//! The one YAML reader: every frontmatter block and the root file are read
//! here, as JSON values that keep the source's key order.
//!
//! `yaml-splice` parses the text, as it does for `bump`'s edits and, through
//! its TypeScript twin, for an editor, so they all read a note alike.

use std::fmt;

use serde_json::{Number, Value};
use yaml_splice::parse::ParseError;

/// Why a YAML text could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct YamlError {
    /// Whether the text is not well-formed YAML. False for YAML that is well
    /// formed and that this reader cannot hold: a list or a mapping as a key,
    /// two keys that read as one text, or a number JSON cannot carry.
    pub malformed: bool,
    detail: String,
}

impl YamlError {
    fn unheld(detail: String) -> Self {
        Self {
            malformed: false,
            detail,
        }
    }
}

impl fmt::Display for YamlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.detail)
    }
}

/// Reads `text`, one YAML document, as JSON. An empty document is `null`.
///
/// # Errors
///
/// What [`parse`] refuses, and a number that would ship as another value: one
/// JSON cannot carry, or one written with leading zeros.
pub(crate) fn read(text: &str) -> Result<Value, YamlError> {
    let value = to_json(&parse(text)?).map_err(YamlError::unheld)?;
    match zero_padded(text).find(|(_, number)| holds_number(&value, *number)) {
        None => Ok(value),
        Some((written, _)) => Err(YamlError::unheld(format!(
            "the number {written} loses its leading zeros; quote it to keep it as text"
        ))),
    }
}

/// Parses `text`, one YAML document, for a caller that checks the YAML and
/// carries none of it.
///
/// # Errors
///
/// [`YamlError::malformed`] when `text` is not well-formed YAML, repeats a key
/// or holds a second document. Otherwise, a mapping with a key this reader
/// cannot hold.
pub(crate) fn parse(text: &str) -> Result<yaml_splice::Value, YamlError> {
    let value = yaml_splice::parse::parse(text).map_err(|err| YamlError {
        malformed: !matches!(
            err,
            ParseError::CollectionKey(_) | ParseError::KeyCollision(_)
        ),
        detail: err.to_string(),
    })?;
    if has_second_document(text) {
        return Err(YamlError {
            malformed: true,
            detail: "it holds more than one YAML document".to_owned(),
        });
    }
    Ok(value)
}

/// Each number in `text` that has a leading zero to lose, such as `0123`, with
/// its value. It is found by its text alone, so it may sit in a string or a
/// comment: [`holds_number`] says whether the document has that number.
fn zero_padded(text: &str) -> impl Iterator<Item = (&str, f64)> {
    text.split(|c: char| c.is_whitespace() || "[]{},".contains(c))
        .filter(|word| {
            let digits = word.trim_start_matches(['+', '-']).as_bytes();
            digits.len() > 1 && digits[0] == b'0' && digits[1].is_ascii_digit()
        })
        .filter_map(|word| Some((word, word.parse().ok()?)))
}

/// Whether a number equal to `number` is anywhere in `value`.
fn holds_number(value: &Value, number: f64) -> bool {
    match value {
        Value::Number(held) => held.as_f64() == Some(number),
        Value::Array(items) => items.iter().any(|item| holds_number(item, number)),
        Value::Object(map) => map.values().any(|item| holds_number(item, number)),
        _ => false,
    }
}

/// Whether a `---` or `...` line of `text` has content both before and after
/// it. `yaml-splice` reads the first document and drops the rest.
fn has_second_document(text: &str) -> bool {
    let has_content = |line: &str| {
        let line = line.trim_start_matches('\u{feff}').trim();
        !line.is_empty() && !line.starts_with('#')
    };
    let mut content = false;
    let mut ended = false;
    for line in text.lines() {
        let after = line
            .strip_prefix("---")
            .or_else(|| line.strip_prefix("..."))
            .filter(|after| after.is_empty() || after.starts_with([' ', '\t']));
        ended |= after.is_some() && content;
        if has_content(after.unwrap_or(line)) {
            if ended {
                return true;
            }
            content = true;
        }
    }
    false
}

fn to_json(value: &yaml_splice::Value) -> Result<Value, String> {
    use yaml_splice::Value as Yaml;
    let too_large = |written: String| {
        format!("the number {written} cannot be carried exactly; quote it to keep it as text")
    };
    Ok(match value {
        Yaml::Null => Value::Null,
        Yaml::Bool(value) => Value::Bool(*value),
        Yaml::Int(value) => Value::from(*value),
        Yaml::BigInt(value) => {
            let written = value.to_string();
            Value::from(written.parse::<u64>().map_err(|_| too_large(written))?)
        }
        Yaml::Float(value) => Number::from_f64(*value)
            .map(Value::Number)
            .ok_or_else(|| too_large(yaml_splice::value::js_float_to_string(*value)))?,
        Yaml::Str(value) => Value::String(value.clone()),
        Yaml::Seq(items) => Value::Array(items.iter().map(to_json).collect::<Result<_, _>>()?),
        Yaml::Map(map) => Value::Object(
            map.iter()
                .map(|(key, value)| Ok((key.to_owned(), to_json(value)?)))
                .collect::<Result<_, String>>()?,
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn yaml_reads_as_json_in_source_order() {
        let read = read("b: 1\na: [x, 1.0, true, ~]\n5: '1.10'\nc: {d: 18446744073709551615}\n");
        assert_eq!(
            read.unwrap().to_string(),
            r#"{"b":1,"a":["x",1.0,true,null],"5":"1.10","c":{"d":18446744073709551615}}"#
        );
        assert_eq!(super::read("# only a comment\n").unwrap(), Value::Null);
    }

    #[test]
    fn what_json_would_lose_is_refused() {
        for text in [
            "a: 1\na: 2",
            "[a]: 1",
            "a: .nan",
            "commit: 12e4567",
            "commit: 0123456",
            "a: [x, -007]",
            "a: 01.5",
            "a: 99999999999999999999999",
        ] {
            assert!(read(text).is_err(), "{text}");
        }
    }

    #[test]
    fn a_leading_zero_in_text_is_no_number() {
        for text in ["a: '010'\nb: 9", "a: 7\nb: agent 008", "a: 0\nb: 0.5"] {
            assert!(read(text).is_ok(), "{text}");
        }
    }

    /// A template's `{{title}}` is a mapping with a mapping for a key: YAML,
    /// though nothing this reader can hold.
    #[test]
    fn only_text_that_is_not_yaml_is_malformed() {
        for (text, malformed) in [
            ("title: {{title}}", false),
            ("1: a\n'1': b", false),
            ("a: [b", true),
            ("a: 1\na: 2", true),
            ("a: 1\n---\nb: 2", true),
        ] {
            assert_eq!(parse(text).unwrap_err().malformed, malformed, "{text}");
        }
    }

    #[test]
    fn a_second_document_is_refused_and_a_marker_alone_is_not() {
        for text in ["a: 1\n---\nb: 2", "a: 1\n--- # x\nb: 2", "a: 1\n...\nb: 2"] {
            assert!(read(text).is_err(), "{text}");
        }
        for text in [
            "a: 1\n...\n",
            "a: 1\n...\n# done\n",
            "a: |\n  ---\n  x\nb: ---x",
        ] {
            assert!(read(text).is_ok(), "{text}");
        }
        assert_eq!(read("--- \na: 1").unwrap(), json!({"a": 1}));
    }
}
