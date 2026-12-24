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

## Reproduce

```sh
cargo test --locked --doc jwt_inspector
```

[Open the browser tool](https://tools.geometal.store/jwt-inspector) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/jwt_inspector/mod.rs)
