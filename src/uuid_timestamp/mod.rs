#![doc = include_str!("README.md")]

use crate::{Error, Result};
use jiff::{
    Timestamp, ZonedDateTime,
    civil::DateTime,
    tz::{TimeZone, offset},
};
pub use uuid::Uuid;

#[derive(Clone, Copy, Debug)]
pub enum Version {
    V4,
    V6,
    V7,
}

/// Generate 1–100 identifiers. UUIDv6 uses an ephemeral random node identifier.
pub fn batch(version: Version, count: usize) -> Result<Vec<Uuid>> {
    if !(1..=100).contains(&count) {
        return Err(Error::invalid("choose 1–100 identifiers"));
    }
    let mut node = [0u8; 6];
    if matches!(version, Version::V6) {
        getrandom::fill(&mut node).map_err(|_| Error::Crypto("randomness unavailable"))?;
        node[0] |= 1;
    }
    Ok((0..count)
        .map(|_| match version {
            Version::V4 => Uuid::new_v4(),
            Version::V6 => Uuid::now_v6(&node),
            Version::V7 => Uuid::now_v7(),
        })
        .collect())
}

/// Repeated namespace and name bytes give the same UUIDv5.
pub fn named(namespace: Uuid, name: &str) -> Result<Uuid> {
    if name.is_empty() {
        return Err(Error::invalid("supply a name for UUIDv5"));
    }
    Ok(Uuid::new_v5(&namespace, name.as_bytes()))
}

/// Fixed offsets used by the Geometal scheduling exercises.
#[derive(Debug, Clone, Copy)]
pub enum Zone {
    Utc,
    Vietnam,
}

impl Zone {
    pub fn time_zone(self) -> TimeZone {
        match self {
            Self::Utc => TimeZone::UTC,
            Self::Vietnam => TimeZone::fixed(offset(7)),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Unit {
    Seconds,
    Milliseconds,
    Auto,
}

/// Parse a signed integer millisecond value or seconds with up to three decimal places.
pub fn from_unix(raw: &str, unit: Unit, zone: Zone) -> Result<ZonedDateTime> {
    let invalid = || Error::invalid("expected Unix seconds or milliseconds within years 1–9999");
    let raw = raw.trim();
    let negative = raw.starts_with('-');
    let unsigned = raw.strip_prefix(['-', '+']).unwrap_or(raw);
    let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    if !whole.bytes().all(|n| n.is_ascii_digit())
        || (fraction.is_empty() && raw.contains('.'))
        || fraction.len() > 3
        || !fraction.bytes().all(|n| n.is_ascii_digit())
    {
        return Err(invalid());
    }
    let amount: i64 = whole.parse().map_err(|_| invalid())?;
    let seconds = match unit {
        Unit::Seconds => true,
        Unit::Milliseconds => false,
        Unit::Auto => !fraction.is_empty() || amount < 100_000_000_000,
    };
    let ms = if seconds {
        let part: i64 = format!("{fraction:0<3}").parse().map_err(|_| invalid())?;
        amount
            .checked_mul(1000)
            .and_then(|n| n.checked_add(part))
            .ok_or_else(invalid)?
    } else if fraction.is_empty() {
        amount
    } else {
        return Err(invalid());
    };
    let time =
        Timestamp::from_millisecond(if negative { -ms } else { ms }).map_err(|_| invalid())?;
    let local = time.to_zoned_datetime(zone.time_zone());
    if local.year() < 1 || time.to_zoned_datetime(TimeZone::UTC).year() < 1 {
        return Err(invalid());
    }
    Ok(local)
}

/// Convert local wall time back to Unix milliseconds.
pub fn to_unix_ms(time: DateTime, zone: Zone) -> Result<i64> {
    let utc = zone
        .time_zone()
        .to_timestamp(time)
        .map_err(|_| Error::invalid("invalid wall time"))?;
    if time.year() < 1 || utc.to_zoned_datetime(TimeZone::UTC).year() < 1 {
        return Err(Error::invalid("expected years 1–9999"));
    }
    Ok(utc.as_millisecond())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn version_bits_and_distinct_batches() {
        for (version, number) in [(Version::V4, 4), (Version::V6, 6), (Version::V7, 7)] {
            let ids = batch(version, 100).unwrap();
            assert!(ids.iter().all(|id| id.get_version_num() == number));
            assert_eq!(ids.iter().collect::<HashSet<_>>().len(), 100);
        }
        assert!(batch(Version::V7, 0).is_err());
        assert!(batch(Version::V7, 101).is_err());
    }

    #[test]
    fn signed_fraction_and_boundaries() {
        assert_eq!(
            from_unix("-0.001", Unit::Seconds, Zone::Utc)
                .unwrap()
                .timestamp()
                .as_millisecond(),
            -1
        );
        for bad in ["--2", "0.", "1.0005", ".5", "1e3", "9223372036854775807"] {
            assert!(from_unix(bad, Unit::Seconds, Zone::Utc).is_err());
        }
        assert!(from_unix("2.0", Unit::Milliseconds, Zone::Utc).is_err());
        assert_eq!(
            from_unix("1700000000000", Unit::Auto, Zone::Utc)
                .unwrap()
                .timestamp()
                .as_second(),
            1700000000
        );
    }
}
