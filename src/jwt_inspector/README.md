# Read JWT claims offline

Đọc header, payload và thời hạn UTC khi kiểm tra đồng hồ của dịch vụ đăng nhập.

A staging client stops accepting an access token on the exact second of expiry. Reproduce that boundary with a synthetic token and a clock you supply.

## Try it

```rust
use geometal_tools::jiff::Timestamp;
use geometal_tools::{base64::Alphabet::UrlSafe, jwt_inspector::inspect};

fn main() -> geometal_tools::Result<()> {
    let header = UrlSafe.encode(r#"{"alg":"none"}"#);
    let payload = UrlSafe.encode(r#"{"sub":"demo","nbf":50,"exp":100}"#);
    let token = inspect(&format!("{header}.{payload}."))?;
    assert!(!token.signature_present);
    assert_eq!(
        token.expired_at(Timestamp::from_second(100).unwrap()),
        Some(true)
    );
    Ok(())
}
```

## Trust boundary

The inspector reads unverified claims. `signature_present` reports a segment, never a verification result. Supply compact three-part tokens up to 128 KiB. This exercise supports whole-second `exp` and `nbf` values. A service handling access decisions must verify the signature and apply its own issuer, audience and time policies. [JWT Best Current Practices](https://www.rfc-editor.org/rfc/rfc8725)

## Practice challenge · Bài tự luyện

Compare a token with no `exp` claim to one that expires at the Unix epoch.

So sánh token thiếu trường `exp` với token hết hạn đúng mốc Unix.

<details>
<summary>Solution · Xem lời giải</summary>

Missing expiry means the check is indeterminate. The inspector reads unverified data.

Thiếu thời hạn thì chưa thể kết luận. Công cụ chỉ đọc dữ liệu chưa xác thực chữ ký.

```rust
use geometal_tools::{base64::Alphabet::UrlSafe, jiff::Timestamp, jwt_inspector::inspect};

fn main() -> geometal_tools::Result<()> {
    let header = UrlSafe.encode(r#"{"alg":"none"}"#);
    let absent = inspect(&format!("{header}.e30."))?;
    let claims = UrlSafe.encode(r#"{"exp":0}"#);
    let expired = inspect(&format!("{header}.{claims}."))?;
    assert_eq!(absent.expired_at(Timestamp::UNIX_EPOCH), None);
    assert_eq!(expired.expired_at(Timestamp::UNIX_EPOCH), Some(true));
    Ok(())
}
```

</details>

## Reproduce

```sh
cargo test --locked --doc jwt_inspector
```

[Open the browser tool](https://tools.geometal.store/jwt-inspector) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/jwt_inspector/mod.rs)
