# Protect an export with AES-256-GCM

Ràng buộc bản mã với mã khách hàng để phát hiện khi một bản ghi bị chuyển nhầm sang khách khác.

Bind an exported note to its record ID. The ID stays outside the envelope. Opening the same envelope against a different ID must fail authentication.

## Try it

```rust
use geometal_tools::aes_gcm::{open, seal};

fn main() -> geometal_tools::Result<()> {
    let password = b"demo only, replace before use";
    let encrypted = seal(password, b"tea", b"shop-17/item-4")?;
    assert_eq!(open(password, &encrypted, b"shop-17/item-4")?, b"tea");
    assert!(open(password, &encrypted, b"shop-18/item-4").is_err());
    Ok(())
}
```

## Wire format

This crate defines `gm1.` followed by standard Base64 of `salt[16] || nonce[12] || ciphertext || tag[16]`. PBKDF2-HMAC-SHA256 derives 32 bytes with 600,000 iterations. Each seal obtains fresh salt and nonce bytes from the operating system. Treat the context as public associated data.

The browser tool uses a separate wire format. Use `seal` and `open` together. A real service should bound password derivation work per caller and manage secrets separately. [RustCrypto AES-GCM](https://docs.rs/aes-gcm/0.11.1/aes_gcm/)

## Reproduce

```sh
cargo test --locked --doc aes_gcm
```

Cargo feature `crypto` (enabled by default). [Open the browser tool](https://tools.geometal.store/aes-gcm) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/aes_gcm/mod.rs)
