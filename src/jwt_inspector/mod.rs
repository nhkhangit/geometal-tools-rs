#![doc = include_str!("README.md")]

use crate::{Error, Result, base64::Alphabet::UrlSafe, json_formatter};
use jiff::Timestamp;
use serde_json::Value;

/// Unverified data for troubleshooting. Never use it to authorize access.
#[derive(Debug)]
pub struct Inspection {
    pub header: Value,
    pub payload: Value,
    pub signature_present: bool,
    pub expires_at: Option<Timestamp>,
    pub not_before: Option<Timestamp>,
}

impl Inspection {
    /// Compares only the exp claim. None means the claim is absent.
    pub fn expired_at(&self, now: Timestamp) -> Option<bool> {
        self.expires_at.map(|exp| now >= exp)
    }
}

fn object(segment: &str) -> Result<Value> {
    let json = UrlSafe.decode_text(segment)?;
    let value =
        json_formatter::parse(&json).map_err(|_| Error::invalid("invalid JWT JSON object"))?;
    if !value.is_object() {
        return Err(Error::invalid(
            "expected a JSON object for JWT header and payload",
        ));
    }
    Ok(value)
}

fn date(payload: &Value, key: &str) -> Result<Option<Timestamp>> {
    payload
        .get(key)
        .map(|field| {
            field
                .as_i64()
                .and_then(|s| Timestamp::from_second(s).ok())
                .ok_or_else(|| Error::invalid(format!("expected {key} in whole Unix seconds")))
        })
        .transpose()
}

/// Inspect a three-segment compact token without fetching keys or verifying a signature.
pub fn inspect(token: &str) -> Result<Inspection> {
    if token.len() > 131_072 {
        return Err(Error::invalid("token exceeds 128 KiB"));
    }
    let mut parts = token.trim().split('.');
    let (Some(header), Some(payload), Some(signature), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(Error::invalid("expected three JWT segments"));
    };
    let header = object(header)?;
    let payload = object(payload)?;
    if !signature
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return Err(Error::invalid("invalid JWT signature alphabet"));
    }
    Ok(Inspection {
        expires_at: date(&payload, "exp")?,
        not_before: date(&payload, "nbf")?,
        signature_present: !signature.is_empty(),
        header,
        payload,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_expiration_differs_from_expiration_at_epoch() {
        let header = UrlSafe.encode(r#"{"alg":"none"}"#);
        let decoded = inspect(&format!("{header}.e30.")).unwrap();
        assert_eq!(decoded.expired_at(Timestamp::UNIX_EPOCH), None);
        assert!(!decoded.signature_present);
        assert!(
            inspect(&format!(
                "{header}.{}.sig",
                UrlSafe.encode(r#"{"exp":"0"}"#)
            ))
            .is_err()
        );
        assert!(inspect(&format!("{header}.{}.sig", UrlSafe.encode("[]"))).is_err());
        for token in ["broken", "a.b.c.d", "e30.e30.%%", "e30.."] {
            assert!(inspect(token).is_err());
        }
    }
}
