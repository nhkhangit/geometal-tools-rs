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

## Practice challenge · Bài tự luyện

A second authenticated message changes the points for a credited order. Should the ledger apply the difference?

Thông báo thứ hai có chữ ký hợp lệ nhưng đổi điểm của đơn đã ghi nhận. Sổ điểm có tự cộng phần chênh lệch không?

<details>
<summary>Solution · Xem lời giải</summary>

The ledger flags the conflicting amount and preserves the original 10 points. A correction needs its own authorized operation.

Sổ điểm báo xung đột và giữ nguyên 10 điểm. Việc điều chỉnh cần một thao tác riêng có phân quyền.

```rust
use geometal_tools::{
    hash_hmac::HmacSha,
    webhook_chaos::{Ledger, Outcome},
};

fn main() -> geometal_tools::Result<()> {
    let mut ledger = Ledger::default();
    let key = b"fixture for shop tea";
    let first = br#"{"shop":"tea","order":"42","event_id":"d1","points":10}"#;
    let changed = br#"{"shop":"tea","order":"42","event_id":"d2","points":15}"#;
    for (body, expected) in [
        (first.as_slice(), Outcome::Applied),
        (changed.as_slice(), Outcome::Conflict),
    ] {
        let tag = HmacSha::Sha256.sign(key, body)?;
        assert_eq!(ledger.receive("tea", key, body, &tag)?, expected);
    }
    assert_eq!(ledger.total("tea"), 10);
    Ok(())
}
```

</details>

## Reproduce

```sh
cargo test --locked --doc webhook_chaos
```

Cargo feature `labs` (enabled by default). [Open the browser tool](https://webhook.geometal.store/) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/webhook_chaos/mod.rs)
