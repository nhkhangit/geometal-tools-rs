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

## Practice challenge · Bài tự luyện

Compare HTTP 204 with 304. Which response lets the client reuse a cached representation?

So sánh HTTP 204 với 304. Phản hồi nào cho phép ứng dụng dùng lại nội dung trong bộ nhớ đệm?

<details>
<summary>Solution · Xem lời giải</summary>

A 204 has no response body. A 304 tells the client to reuse the validated cached representation.

Mã 204 báo thành công và không có phần thân. Với 304, ứng dụng dùng lại nội dung đã lưu sau khi xác thực cache.

```rust
use geometal_tools::http_status::lookup;

fn main() {
    let empty = lookup(204).unwrap();
    let cached = lookup(304).unwrap();
    assert_eq!(empty.name, "No Content");
    assert!(empty.en.contains("Skip JSON"));
    assert_eq!(cached.name, "Not Modified");
    assert!(cached.vi.contains("bộ nhớ đệm"));
}
```

</details>

## Reproduce

```sh
cargo test --locked --doc http_status
```

[Open the browser tool](https://tools.geometal.store/http-status) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/http_status/mod.rs)
