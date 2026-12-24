# RSA keys for a partner integration

Tạo cặp khóa, trao đổi khóa công khai dạng PEM và kiểm tra chữ ký trước khi nhận dữ liệu.

One team signs a release manifest. The receiving team only needs an SPKI public key. Use an ephemeral key to rehearse the exchange and verify the exact bytes.

## Try it

```rust
use geometal_tools::rsa_keypair::{Public, generate};

fn main() -> geometal_tools::Result<()> {
    let signing = generate(2048)?;
    let verifier = Public::from_spki(&signing.public().spki()?)?;
    let manifest = b"release-42";
    let signature = signing.sign(manifest)?;
    verifier.verify(manifest, &signature)?;
    assert!(verifier.verify(b"release-43", &signature).is_err());
    Ok(())
}
```

## Interoperability

| Purpose | Parameters |
| --- | --- |
| Signing | RSA-PSS, SHA-256, 32-byte salt |
| Encryption | RSA-OAEP, SHA-256, MGF1-SHA-256, empty label |
| Key exchange | Public SPKI, private PKCS#8, PEM text |

Generate 2048, 3072 or 4096 bits. OAEP accepts up to 190, 318 or 446 bytes respectively. Use a separate encryption key pair for wrapping short keys. Private PEM exports are unencrypted. The example keeps them out of logs. [RFC 8017](https://www.rfc-editor.org/rfc/rfc8017)

## Practice challenge · Bài tự luyện

Use a fresh encryption key to wrap a 32-byte fixture. Test the OAEP input limit for a 2048-bit key.

Dùng cặp khóa mã hóa mới để bọc 32 byte mẫu. Kiểm tra giới hạn đầu vào của OAEP với khóa 2048 bit.

<details>
<summary>Solution · Xem lời giải</summary>

With SHA-256 the limit is 190 bytes. The encrypted block occupies 256 bytes.

Với SHA-256, đầu vào tối đa là 190 byte. Khối đã mã hóa dài 256 byte.

```rust
use geometal_tools::rsa_keypair::generate;

fn main() -> geometal_tools::Result<()> {
    let private = generate(2048)?;
    let public = private.public();
    let sample = [42_u8; 32];
    let wrapped = public.encrypt(&sample)?;
    assert_eq!(wrapped.len(), 256);
    assert_eq!(private.decrypt(&wrapped)?, sample);
    assert!(public.encrypt(&[0; 191]).is_err());
    Ok(())
}
```

</details>

## Reproduce

```sh
cargo test --locked --doc rsa_keypair
```

Cargo feature `crypto` (enabled by default). [Open the browser tool](https://tools.geometal.store/rsa-keypair) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/rsa_keypair/mod.rs)
