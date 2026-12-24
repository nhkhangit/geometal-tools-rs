# Checksums and authenticated messages

Kiểm tra tệp bằng mã băm và xác thực webhook bằng khóa bí mật dùng chung.

A vendor sends a checksum for a catalog export and an HMAC for a delivery event. A digest identifies the bytes. HMAC verification also requires the shared secret. The type of the algorithm determines which operations are available.

## Try it

```rust
use geometal_tools::{
    base64::Alphabet,
    hash_hmac::{Hash, HmacSha},
};

fn main() -> geometal_tools::Result<()> {
    let body = br#"{"order":42}"#;
    let digest = Hash::Sha256.hex(body);
    assert_eq!(digest.len(), 64);

    let key = b"fixture-only shared secret";
    let mac = HmacSha::Sha256;
    let tag = mac.sign(key, body)?;
    let wire = Alphabet::Standard.encode(&tag);
    mac.verify(key, body, &Alphabet::Standard.decode(&wire)?)?;
    assert!(mac.verify(key, b"changed", &tag).is_err());
    assert!(mac.sign(b"", body).is_err());
    Ok(())
}
```

## Integration rule

Sign the original bytes, including whitespace. Parse the message after verification. Decode hex keys to bytes before calling `sign`. A valid tag can be replayed, so deduplicate by the business operation. Use MD5 only to match a legacy file format. [RFC 4231 test vectors](https://www.rfc-editor.org/rfc/rfc4231)

## Practice challenge · Bài tự luyện

A gateway reformats a JSON body after signing. Check the tag before and after the change.

Cổng API định dạng lại JSON sau khi ký. Thử xác thực HMAC trên dữ liệu trước và sau khi đổi.

<details>
<summary>Solution · Xem lời giải</summary>

Whitespace changes the signed bytes even when the parsed values agree.

Thêm dấu cách làm thay đổi chuỗi byte đã ký dù giá trị JSON vẫn giống nhau.

```rust
use geometal_tools::hash_hmac::HmacSha;

fn main() -> geometal_tools::Result<()> {
    let key = b"practice key";
    let original = br#"{"id":42}"#;
    let formatted = br#"{ "id": 42 }"#;
    let mac = HmacSha::Sha256;
    let tag = mac.sign(key, original)?;
    mac.verify(key, original, &tag)?;
    assert!(mac.verify(key, formatted, &tag).is_err());
    Ok(())
}
```

</details>

## Reproduce

```sh
cargo test --locked --doc hash_hmac
```

[Open the browser tool](https://tools.geometal.store/hash-hmac) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/hash_hmac/mod.rs)
