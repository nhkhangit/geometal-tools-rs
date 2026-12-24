# Trace events with UUIDs and Unix time

Chọn UUID phù hợp cho sự kiện hoặc khóa nghiệp vụ rồi đối chiếu thời gian giữa UTC và giờ Việt Nam.

A retry gets a fresh trace ID but refers to the same business operation. Use a name-based identifier for that operation and keep time units explicit in logs.

## Try it

```rust
use geometal_tools::uuid_timestamp::{
    Unit, Uuid, Version, Zone, batch, from_unix, named, to_unix_ms,
};

fn main() -> geometal_tools::Result<()> {
    let dns = named(Uuid::NAMESPACE_DNS, "www.example.com")?;
    assert_eq!(dns.to_string(), "2ed6657d-e927-568b-95e1-2665a8aea6a2");
    assert_eq!(batch(Version::V7, 5)?.len(), 5);
    let time = from_unix("0.125", Unit::Seconds, Zone::Vietnam)?;
    assert_eq!(time.datetime().to_string(), "1970-01-01T07:00:00.125");
    assert_eq!(to_unix_ms(time.datetime(), Zone::Vietnam)?, 125);
    Ok(())
}
```

## Choose a version

| Version | Use |
| --- | --- |
| v4 | Random independent identifiers |
| v5 | Stable names inside a DNS, URL or custom UUID namespace |
| v6 | Reordered Gregorian timestamp with a random node ID |
| v7 | Millisecond Unix time in the leading bits |

Time ordering across machines depends on their clocks. Automatic time parsing treats magnitudes below 100 billion as seconds and larger integers as milliseconds. Choose explicit units near the epoch. The two zones are UTC and fixed UTC+7. [RFC 9562](https://www.rfc-editor.org/rfc/rfc9562)

## Practice challenge · Bài tự luyện

Generate two order identifiers in the same namespace. Does changing only the shop change the UUID?

Tạo mã đơn trong cùng namespace. Nếu chỉ thay tên cửa hàng thì UUID có đổi không?

<details>
<summary>Solution · Xem lời giải</summary>

The name includes the shop. Only retries of the exact same name reproduce this v5 identifier in that namespace.

Tên có chứa cửa hàng. Cùng namespace và cùng chuỗi tên sẽ sinh lại UUID v5 cũ.

```rust
use geometal_tools::uuid_timestamp::{Uuid, named};

fn main() -> geometal_tools::Result<()> {
    let ns = Uuid::NAMESPACE_URL;
    let id = named(ns, "https://tea.example/orders/42")?;
    assert_eq!(id, named(ns, "https://tea.example/orders/42")?);
    assert_ne!(id, named(ns, "https://coffee.example/orders/42")?);
    assert_eq!(id.get_version_num(), 5);
    Ok(())
}
```

</details>

## Reproduce

```sh
cargo test --locked --doc uuid_timestamp
```

[Open the browser tool](https://tools.geometal.store/uuid-timestamp) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/uuid_timestamp/mod.rs)
