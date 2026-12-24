#![doc = include_str!("README.md")]

use crate::{Error, Result};
use ::base64::Engine;
use ::base64::engine::general_purpose::{GeneralPurpose, STANDARD, URL_SAFE_NO_PAD};

/// Select the wire format explicitly to avoid mixed alphabets.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Alphabet {
    Standard,
    UrlSafe,
}

impl Alphabet {
    fn engine(self) -> GeneralPurpose {
        match self {
            Self::Standard => STANDARD,
            Self::UrlSafe => URL_SAFE_NO_PAD,
        }
    }

    /// Encodes arbitrary bytes. Standard encoding includes padding.
    pub fn encode(self, bytes: impl AsRef<[u8]>) -> String {
        self.engine().encode(bytes)
    }

    /// Rejects malformed padding, invalid symbols and non-canonical final bits.
    pub fn decode(self, encoded: &str) -> Result<Vec<u8>> {
        self.engine()
            .decode(encoded)
            .map_err(|_| Error::invalid("invalid Base64 alphabet or padding"))
    }

    /// Use for text payloads. Keep binary artifacts in byte form via decode.
    pub fn decode_text(self, encoded: &str) -> Result<String> {
        String::from_utf8(self.decode(encoded)?)
            .map_err(|_| Error::invalid("decoded payload is not UTF-8"))
    }
}

#[cfg(test)]
mod tests {
    use super::Alphabet::*;

    #[test]
    fn rejects_mixed_encodings_and_binary_as_text() {
        assert_eq!(Standard.encode([251, 255]), "+/8=");
        assert_eq!(UrlSafe.encode([251, 255]), "-_8");
        assert!(UrlSafe.decode("+/8=").is_err());
        assert!(Standard.decode("-_8").is_err());
        assert!(Standard.decode_text("/w==").is_err());
        assert_eq!(Standard.decode("").unwrap(), b"");
    }
}
