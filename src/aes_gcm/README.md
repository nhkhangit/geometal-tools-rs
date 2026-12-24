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

## Practice challenge · Bài tự luyện

Store the same export twice under the same passphrase and record ID. Can both copies be recovered?

Lưu cùng bản xuất hai lần với cùng mật khẩu và mã bản ghi. Có thể đọc lại cả hai bản không?

<details>
<summary>Solution · Xem lời giải</summary>

Each envelope uses a fresh salt and nonce. Both recover the same bytes.

Mỗi lần mã hóa sinh salt và nonce mới. Cả hai bản đều giải mã ra cùng dữ liệu.

```rust
use geometal_tools::aes_gcm::{open, seal};

fn main() -> geometal_tools::Result<()> {
    let key = b"example passphrase";
    let id = b"tenant-4/report-9";
    let first = seal(key, b"report", id)?;
    let second = seal(key, b"report", id)?;
    assert_ne!(first, second);
    for value in [first, second] {
        assert_eq!(open(key, &value, id)?, b"report");
    }
    Ok(())
}
```

</details>

## Reproduce

```sh
cargo test --locked --doc aes_gcm
```

Cargo feature `crypto` (enabled by default). [Open the browser tool](https://tools.geometal.store/aes-gcm) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/aes_gcm/mod.rs)
