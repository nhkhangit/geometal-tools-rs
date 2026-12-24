# Rehearse duplicate webhook delivery

Nhận cùng một sự kiện ba lần, xác minh chữ ký và kiểm tra tổng điểm thực tế của từng cửa hàng.

The order was delivered once. A lost acknowledgment prompts two retries. Measure the resulting loyalty balance as well as the responses. The ledger keys an award by shop and order, even if a later attempt gets a new event ID.

## Try it

```rust
use geometal_tools::{
    hash_hmac::HmacSha,
    webhook_chaos::{Ledger, Outcome},
};

fn main() -> geometal_tools::Result<()> {
    let body = br#"{"shop":"tea","order":"42","event_id":"d1","points":10}"#;
    let key = b"local demo secret";
    let tag = HmacSha::Sha256.sign(key, body)?;
    let mut ledger = Ledger::default();
    for expected in [Outcome::Applied, Outcome::Duplicate, Outcome::Duplicate] {
        assert_eq!(ledger.receive("tea", key, body, &tag)?, expected);
    }
    assert_eq!(ledger.total("tea"), 10);
    Ok(())
}
```

## Failure model

| Delivery | Result |
| --- | --- |
| First valid award for an order | Apply once |
| Same order and points with any fresh delivery ID | Duplicate |
| Same order with different points or reused ID for another order | Conflict, preserve the first award |
| Wrong shop, malformed data or failed authentication | Error before mutation |

The simulation has a single writer and volatile history. In a distributed system enforce a unique business key in the database. Commit the award, inbox receipt and outbox entry together. Define replay windows and retention per provider. [Geometal exercise](https://geometal.store/system-design/webhook) · [Architecture decision](https://github.com/nhkhangit/geometal-adr-vault/blob/main/docs/adr/0006-idempotent-event-driven-apis-with-outbox.md)

## Reproduce

```sh
cargo test --locked --doc webhook_chaos
```

Cargo feature `labs` (enabled by default). [Open the browser tool](https://webhook.geometal.store/) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/webhook_chaos/mod.rs)
