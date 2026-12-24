//! A courier loses the first HTTP response. Can another delivery add points twice?
use geometal_tools::{
    Result,
    hash_hmac::HmacSha,
    serde_json,
    webhook_chaos::{Award, Ledger, Outcome},
};

fn main() -> Result<()> {
    let mut ledger = Ledger::default();
    let key = b"synthetic courier key";
    let deliveries = [
        ("d1", 10, Outcome::Applied), // The partner misses this acknowledgement.
        ("d1", 10, Outcome::Duplicate), // Retry of the same message.
        ("d2", 10, Outcome::Duplicate), // Same business operation, new message ID.
        ("d3", 15, Outcome::Conflict), // Send to reconciliation.
    ];

    for (id, points, expected) in deliveries {
        let award = Award {
            shop: "tea".into(),
            order: "42".into(),
            event_id: id.into(),
            points,
        };
        let body = serde_json::to_vec(&award)?;
        let tag = HmacSha::Sha256.sign(key, &body)?;

        // The receiver knows which shop owns the key before reading the payload.
        let actual = ledger.receive("tea", key, &body, &tag)?;
        assert_eq!(actual, expected);
        println!("{id}  +{points}  {actual:?}");
    }

    assert_eq!(ledger.points("tea", "42"), Some(10));
    assert_eq!(ledger.total("tea"), 10);
    println!("tea/42 earned 10 points");
    Ok(())
}
