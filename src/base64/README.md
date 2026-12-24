# Base64 for bytes and URL tokens

Giữ nguyên byte khi chuyển dữ liệu qua JSON, kể cả ký tự tiếng Việt và tệp nhị phân.

An event envelope needs standard Base64. A cursor in a link uses the URL-safe alphabet without padding. Choose the alphabet at the boundary and keep it consistent on the way back.

## Try it

```rust
use geometal_tools::base64::Alphabet::{Standard, UrlSafe};

fn main() -> geometal_tools::Result<()> {
    let note = "Đã nhận";
    assert_eq!(Standard.decode_text(&Standard.encode(note))?, note);
    assert_eq!(UrlSafe.encode([251, 255]), "-_8");
    assert!(UrlSafe.decode("+/8=").is_err());
    Ok(())
}
```

## What to check

Use `decode` for arbitrary bytes. `decode_text` also checks UTF-8. Encoding is reversible and provides no confidentiality. [RFC 4648](https://www.rfc-editor.org/rfc/rfc4648)

## Reproduce

```sh
cargo test --locked --doc base64
```

[Open the browser tool](https://tools.geometal.store/base64) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/base64/mod.rs)
