#![doc = include_str!("README.md")]

use crate::{Error, Result, json_formatter};
use serde_json::Value;
use similar::TextDiff;
use std::collections::BTreeSet;

/// Unified line diff with three lines of context.
pub fn lines(before: &str, after: &str) -> String {
    TextDiff::from_lines(before, after)
        .unified_diff()
        .context_radius(3)
        .header("before", "after")
        .to_string()
}

#[derive(Debug, PartialEq)]
pub struct Change {
    pub pointer: String,
    /// None represents an absent value. Some(Value::Null) is a real value.
    pub before: Option<Value>,
    pub after: Option<Value>,
}

fn compare(
    path: &str,
    left: Option<&Value>,
    right: Option<&Value>,
    out: &mut Vec<Change>,
) -> Result<()> {
    if path.len() > 4096 {
        return Err(Error::invalid("JSON Pointer exceeds 4096 bytes"));
    }
    match (left, right) {
        (Some(Value::Object(a)), Some(Value::Object(b))) => {
            let keys: BTreeSet<_> = a.keys().chain(b.keys()).collect();
            for name in keys {
                let escaped = name.replace('~', "~0").replace('/', "~1");
                compare(&format!("{path}/{escaped}"), a.get(name), b.get(name), out)?;
            }
        }
        (Some(Value::Array(a)), Some(Value::Array(b))) => {
            for index in 0..a.len().max(b.len()) {
                compare(&format!("{path}/{index}"), a.get(index), b.get(index), out)?;
            }
        }
        _ if left == right => {}
        _ => {
            if out.len() == 5000 {
                return Err(Error::invalid("over 5000 changes, select a smaller branch"));
            }
            out.push(Change {
                pointer: path.to_owned(),
                before: left.cloned(),
                after: right.cloned(),
            });
        }
    }
    Ok(())
}

/// Compare object fields by name and array elements by position.
pub fn json(before: &str, after: &str) -> Result<Vec<Change>> {
    let old = json_formatter::parse(before)?;
    let new = json_formatter::parse(after)?;
    let mut changes = Vec::new();
    compare("", Some(&old), Some(&new), &mut changes)?;
    Ok(changes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prevents_long_keys_from_multiplying_across_array_edits() {
        let document = format!(r#"{{"{}":[1,2,3]}}"#, "k".repeat(4096));
        assert!(json(&document, "{}").is_err());
    }

    #[test]
    fn reorder_is_ignored_and_pointers_are_escaped() {
        let a = r#"{"k":1,"a/b":[{"x~y":null}]}"#;
        let b = r#"{"a/b":[{}],"k":1}"#;
        let changes = json(a, b).unwrap();
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].pointer, "/a~1b/0/x~0y");
        assert_eq!(changes[0].before, Some(Value::Null));
        assert_eq!(changes[0].after, None);
        assert!(lines("abc", "abc").is_empty());
    }
}
