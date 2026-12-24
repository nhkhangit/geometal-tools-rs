#![doc = include_str!("README.md")]

use crate::{Error, Result};
use serde::{
    Deserializer,
    de::{MapAccess, Visitor},
};
use serde_json::{Map, Value, value::RawValue};
use std::{fmt, io};

const MAX_BYTES: usize = 8_000_000;
const MAX_DEPTH: usize = 64;
const MAX_OUTPUT: usize = 32_000_000;

// Pretty printing a deeply nested array repeats the indent for every item.
#[derive(Default)]
struct Output(Vec<u8>);

impl io::Write for Output {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > MAX_OUTPUT - self.0.len() {
            return Err(io::Error::other("formatted JSON exceeds 32 MB"));
        }
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

// Read each member before inserting it into a map. Deserializing straight into
// Value would retain only the last occurrence of a repeated property.
struct Members;

impl<'de> Visitor<'de> for Members {
    type Value = Vec<(String, &'de RawValue)>;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("an object")
    }

    fn visit_map<A: MapAccess<'de>>(
        self,
        mut map: A,
    ) -> std::result::Result<Self::Value, A::Error> {
        let mut entries = Vec::new();
        while let Some(entry) = map.next_entry()? {
            entries.push(entry);
        }
        Ok(entries)
    }
}

fn read(raw: &RawValue, depth: usize) -> Result<Value> {
    if depth > MAX_DEPTH {
        return Err(Error::invalid("JSON nesting exceeds 64 levels"));
    }
    let text = raw.get();
    match text.as_bytes().first() {
        Some(b'{') => {
            let mut decoder = serde_json::Deserializer::from_str(text);
            let mut object = Map::new();
            for (key, item) in decoder.deserialize_map(Members)? {
                if object.contains_key(&key) {
                    return Err(Error::invalid(format!("duplicate JSON field {key:?}")));
                }
                object.insert(key, read(item, depth + 1)?);
            }
            Ok(Value::Object(object))
        }
        Some(b'[') => {
            let items: Vec<&RawValue> = serde_json::from_str(text)?;
            let array = items
                .into_iter()
                .map(|item| read(item, depth + 1))
                .collect::<Result<_>>()?;
            Ok(Value::Array(array))
        }
        _ => Ok(serde_json::from_str(text)?),
    }
}

/// Parse one UTF-8 JSON document. Preserves member order and large integer tokens.
pub fn parse(source: &str) -> Result<Value> {
    if source.len() > MAX_BYTES {
        return Err(Error::invalid("JSON exceeds 8 MB"));
    }
    let raw: &RawValue = serde_json::from_str(source.trim_start_matches('\u{feff}'))?;
    read(raw, 0)
}

/// Resolve an RFC 6901 pointer, distinguishing an absent path from JSON null.
pub fn select<'a>(value: &'a Value, pointer: &str) -> Result<&'a Value> {
    if pointer
        .split('~')
        .skip(1)
        .any(|s| !s.starts_with(['0', '1']))
    {
        return Err(Error::invalid("use ~0 for ~ and ~1 for / in JSON Pointer"));
    }
    value
        .pointer(pointer)
        .ok_or_else(|| Error::invalid("JSON Pointer did not resolve"))
}

#[derive(Debug, Clone, Copy)]
pub enum Layout {
    Compact,
    TwoSpaces,
    FourSpaces,
}

/// Pass the empty pointer to format the entire document.
pub fn format(source: &str, pointer: &str, layout: Layout) -> Result<String> {
    use serde::Serialize;
    let document = parse(source)?;
    let value = select(&document, pointer)?;
    let indent = match layout {
        Layout::Compact => return Ok(serde_json::to_string(value)?),
        Layout::TwoSpaces => b"  ".as_slice(),
        Layout::FourSpaces => b"    ".as_slice(),
    };
    let mut output = Output::default();
    let formatter = serde_json::ser::PrettyFormatter::with_indent(indent);
    value.serialize(&mut serde_json::Serializer::with_formatter(
        &mut output,
        formatter,
    ))?;
    String::from_utf8(output.0).map_err(|_| Error::invalid("formatter returned invalid UTF-8"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_duplicate_keys_even_when_escaped() {
        assert!(parse(r#"{"lines":[{"a":1,"\u0061":2}]}"#).is_err());
        assert!(parse("{}{}").is_err());
        assert!(parse(&format!("{}0{}", "[".repeat(65), "]".repeat(65))).is_err());
    }

    #[test]
    fn precision_pointers_and_order() {
        let input = r#"{"z":200000000000000000001,"a/b":[1.000004000005000006,null]}"#;
        assert_eq!(format(input, "", Layout::Compact).unwrap(), input);
        let value = parse(input).unwrap();
        assert!(select(&value, "/a~1b/1").unwrap().is_null());
        assert!(select(&value, "/a~1b/2").is_err());
        assert!(select(&value, "/a~2b").is_err());
        assert!(
            format(input, "", Layout::FourSpaces)
                .unwrap()
                .contains("\n    \"z\"")
        );
    }
}
