#![doc = include_str!("README.md")]

use crate::{Error, Result, json_formatter};
use serde_json::Value;
use serde_saphyr::{DuplicateKeyPolicy, MergeKeyPolicy, NonFiniteFloatPolicy};

/// Read a single data-only YAML document within a fixed expansion budget.
pub fn to_json(source: &str) -> Result<Value> {
    if source.trim().is_empty() || source.len() > 8_000_000 {
        return Err(Error::invalid(
            "expected a non-empty YAML document up to 8 MB",
        ));
    }
    let options = serde_saphyr::options! {
        budget: serde_saphyr::budget! {
            max_documents: 1,
            max_aliases: 0,
            max_depth: 64,
            max_events: 200_000,
        },
        duplicate_keys: DuplicateKeyPolicy::Error,
        merge_keys: MergeKeyPolicy::Error,
        non_finite_float_policy: NonFiniteFloatPolicy::Strict,
        reject_unsupported_tags: true,
    };
    serde_saphyr::from_str_with_options(source, options)
        .map_err(|e| Error::invalid(format!("YAML: {e}")))
}

// JSON quoted strings are valid YAML 1.2 scalars. Keeping numbers as tokens
// avoids routing arbitrary-precision JSON numbers through a floating-point cast.
fn emit(value: &Value, depth: usize, output: &mut String) -> Result<()> {
    let mut entry = |key: Option<&str>, child: &Value| -> Result<()> {
        output.push_str(&"  ".repeat(depth));
        if let Some(name) = key {
            output.push_str(&serde_json::to_string(name)?);
            output.push(':');
        } else {
            output.push('-');
        }
        let nested = matches!(child, Value::Object(map) if !map.is_empty())
            || matches!(child, Value::Array(items) if !items.is_empty());
        output.push(if nested { '\n' } else { ' ' });
        emit(child, depth + 1, output)
    };
    match value {
        Value::Object(map) if !map.is_empty() => {
            for (key, child) in map {
                entry(Some(key), child)?;
            }
        }
        Value::Array(items) if !items.is_empty() => {
            for child in items {
                entry(None, child)?;
            }
        }
        _ => {
            output.push_str(&serde_json::to_string(value)?);
            output.push('\n');
        }
    }
    if output.len() > 12_000_000 {
        return Err(Error::invalid("YAML output exceeds 12 MB"));
    }
    Ok(())
}

/// Write block YAML, checking that the same parser can recover the JSON values.
pub fn from_json(source: &str) -> Result<String> {
    let value = json_formatter::parse(source)?;
    let mut output = String::new();
    emit(&value, 0, &mut output)?;
    if to_json(&output)? != value {
        return Err(Error::invalid("YAML conversion would change a value"));
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_ambiguous_documents() {
        for bad in [
            "key: 1\nkey: 2",
            "a: &a [1]\nb: *a",
            "a: .nan",
            "---\na: 1\n---\na: 2",
            "a: !custom 1",
        ] {
            assert!(to_json(bad).is_err(), "accepted {bad:?}");
        }
    }

    #[test]
    fn preserves_empty_collections_quoted_types_and_multiline_values() {
        let input = r#"{"true":["001","true",null,false,{},[],{"n":2.5}],"item":"hello\nworld"}"#;
        assert_eq!(
            to_json(&from_json(input).unwrap()).unwrap(),
            json_formatter::parse(input).unwrap()
        );
    }
}
