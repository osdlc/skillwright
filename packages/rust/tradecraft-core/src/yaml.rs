//! The one YAML reader: every frontmatter block and the root file are read
//! here, as JSON values that keep the source's key order.
//!
//! `yaml-splice` parses the text, as it does for `bump`'s edits and, through
//! its TypeScript twin, for an editor, so they all read a note alike.

use serde_json::{Number, Value};

/// Reads `text`, one YAML document, as JSON. An empty document is `null`.
///
/// # Errors
///
/// What [`parse`] refuses, and a number JSON cannot carry, which would
/// otherwise ship as another value.
pub(crate) fn read(text: &str) -> Result<Value, String> {
    to_json(&parse(text)?)
}

/// Parses `text`, one YAML document, for a caller that checks the YAML and
/// carries none of it.
///
/// # Errors
///
/// Says what is wrong when `text` is not well-formed YAML, has a key that
/// repeats or is a list or mapping, or holds a second document.
pub(crate) fn parse(text: &str) -> Result<yaml_splice::Value, String> {
    let value = yaml_splice::parse::parse(text).map_err(|err| err.to_string())?;
    if has_second_document(text) {
        return Err("it holds more than one YAML document".to_owned());
    }
    Ok(value)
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
            "a: 99999999999999999999999",
        ] {
            assert!(read(text).is_err(), "{text}");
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
