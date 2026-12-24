# Triage an HTTP response

Tra cứu mã phản hồi và hướng xử lý bằng tiếng Việt hoặc tiếng Anh khi kiểm thử API.

Two requests failed. A `409` suggests a state conflict. A `429` asks the client to slow down. Put a bilingual note next to the status code when reviewing a replay.

## Try it

```rust
use geometal_tools::http_status::{lookup, search};

fn main() {
    let limited = lookup(429).unwrap();
    assert_eq!(limited.name, "Too Many Requests");
    assert!(limited.vi.contains("Retry-After"));
    assert!(search("conflict").iter().any(|s| s.code == 409));
    assert!(lookup(799).is_none());
}
```

## Scope

The embedded catalog covers 46 common responses and makes no network requests. Unknown codes return `None`. Retry policy still depends on the method, the provider contract and whether a write can be repeated safely. [IANA HTTP status code registry](https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml)

## Reproduce

```sh
cargo test --locked --doc http_status
```

[Open the browser tool](https://tools.geometal.store/http-status) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/http_status/mod.rs)
