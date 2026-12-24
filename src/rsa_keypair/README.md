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

## Reproduce

```sh
cargo test --locked --doc rsa_keypair
```

Cargo feature `crypto` (enabled by default). [Open the browser tool](https://tools.geometal.store/rsa-keypair) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/rsa_keypair/mod.rs)
