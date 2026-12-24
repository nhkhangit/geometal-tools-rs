#![doc = include_str!("README.md")]

use crate::{Error, Result, hash_hmac::HmacSha};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// One loyalty award request. A delivery ID identifies the message only.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Award {
    pub shop: String,
    pub order: String,
    pub event_id: String,
    pub points: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Applied,
    Duplicate,
    Conflict,
}

/// Single-writer simulation. Reconstructing a Ledger discards its history.
#[derive(Default)]
pub struct Ledger {
    awards: HashMap<(String, String), u32>,
    events: HashMap<(String, String), String>,
}

impl Ledger {
    /// Verify the partner's exact bytes before parsing and applying the event.
    /// The caller binds the secret to an authenticated shop outside the payload.
    pub fn receive(&mut self, shop: &str, key: &[u8], body: &[u8], tag: &[u8]) -> Result<Outcome> {
        if body.len() > 16_384 {
            return Err(Error::invalid("award body exceeds 16 KiB"));
        }
        HmacSha::Sha256.verify(key, body, tag)?;
        let event: Award = serde_json::from_slice(body)?;
        if event.shop != shop
            || event.points == 0
            || [&event.shop, &event.order, &event.event_id]
                .iter()
                .any(|s| s.trim().is_empty() || s.trim() != s.as_str())
        {
            return Err(Error::invalid(
                "expected the bound shop, canonical IDs and positive points",
            ));
        }
        let message = (event.shop.clone(), event.event_id);
        let business_key = (event.shop, event.order.clone());
        if self
            .events
            .get(&message)
            .is_some_and(|order| *order != event.order)
        {
            return Ok(Outcome::Conflict);
        }
        let outcome = match self.awards.get(&business_key) {
            Some(points) if *points != event.points => return Ok(Outcome::Conflict),
            Some(_) => Outcome::Duplicate,
            None => Outcome::Applied,
        };
        self.events.insert(message, event.order);
        self.awards.insert(business_key, event.points);
        Ok(outcome)
    }

    pub fn points(&self, shop: &str, order: &str) -> Option<u32> {
        self.awards
            .get(&(shop.to_owned(), order.to_owned()))
            .copied()
    }

    pub fn total(&self, shop: &str) -> u64 {
        self.awards
            .iter()
            .filter(|((tenant, _), _)| tenant == shop)
            .map(|(_, points)| u64::from(*points))
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn send(ledger: &mut Ledger, shop: &str, order: &str, id: &str, points: u32) -> Outcome {
        let award = Award {
            shop: shop.into(),
            order: order.into(),
            event_id: id.into(),
            points,
        };
        let body = serde_json::to_vec(&award).unwrap();
        let tag = HmacSha::Sha256.sign(b"test", &body).unwrap();
        ledger.receive(shop, b"test", &body, &tag).unwrap()
    }

    #[test]
    fn scope_by_tenant_and_reject_conflicts_without_mutating() {
        let mut ledger = Ledger::default();
        assert_eq!(send(&mut ledger, "A", "42", "a", 5), Outcome::Applied);
        assert_eq!(send(&mut ledger, "A", "42", "b", 5), Outcome::Duplicate);
        assert_eq!(send(&mut ledger, "A", "41", "b", 5), Outcome::Conflict);
        assert_eq!(send(&mut ledger, "A", "42", "c", 7), Outcome::Conflict);
        assert_eq!(send(&mut ledger, "A", "41", "c", 9), Outcome::Applied);
        assert_eq!(send(&mut ledger, "B", "42", "a", 7), Outcome::Applied);
        assert_eq!(ledger.total("A"), 14);
        assert_eq!(ledger.total("B"), 7);
    }

    #[test]
    fn invalid_tag_or_wrong_shop_cannot_reserve_a_key() {
        let mut ledger = Ledger::default();
        let body = br#"{"shop":"B","order":"42","event_id":"a","points":30}"#;
        let tag = HmacSha::Sha256.sign(b"fixture", body).unwrap();
        assert!(ledger.receive("A", b"fixture", body, &tag).is_err());
        assert!(ledger.receive("B", b"fixture", body, &[]).is_err());
        assert_eq!(ledger.points("B", "42"), None);
        assert_eq!(
            ledger.receive("B", b"fixture", body, &tag).unwrap(),
            Outcome::Applied
        );
    }
}
