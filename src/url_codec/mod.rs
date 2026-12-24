#![doc = include_str!("README.md")]

use crate::{Error, Result};
use std::fmt::Write;

/// Encodes one path or query component using JavaScript encodeURIComponent rules.
pub fn encode(component: &str) -> String {
    let mut output = String::with_capacity(component.len());
    for b in component.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
            output.push(char::from(b));
        } else {
            write!(output, "%{b:02X}").expect("writing to a String");
        }
    }
    output
}

/// Rejects incomplete escapes and invalid UTF-8. A literal plus remains a plus.
pub fn decode(component: &str) -> Result<String> {
    let mut source = component.bytes();
    let mut bytes = Vec::with_capacity(component.len());
    while let Some(b) = source.next() {
        if b != b'%' {
            bytes.push(b);
            continue;
        }
        let mut nibble = || {
            source
                .next()
                .and_then(|d| char::from(d).to_digit(16))
                .ok_or_else(|| Error::invalid("expected two hexadecimal digits after '%'"))
        };
        bytes.push((nibble()? * 16 + nibble()?) as u8);
    }
    String::from_utf8(bytes).map_err(|_| Error::invalid("decoded component is not UTF-8"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_exactly_once() {
        assert_eq!(decode("%252F+x").unwrap(), "%2F+x");
        assert_eq!(decode(&encode("Áo / 50% & !")).unwrap(), "Áo / 50% & !");
        for bad in ["%", "%0", "%GG", "%C3%28", "%00%ff"] {
            assert!(decode(bad).is_err());
        }
    }
}
