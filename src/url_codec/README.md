# Encode a URL component

Mã hóa một tham số chứa dấu cách, dấu cộng hoặc tiếng Việt mà vẫn giữ đúng cấu trúc URL.

A catalog search for `A+B / Đỏ` must arrive as one value. Encode the value before you append it to the query string.

## Try it

```rust
use geometal_tools::url_codec::{decode, encode};

fn main() -> geometal_tools::Result<()> {
    let value = encode("A+B / Đỏ");
    assert_eq!(value, "A%2BB%20%2F%20%C4%90%E1%BB%8F");
    assert_eq!(decode(&value)?, "A+B / Đỏ");
    assert_eq!(decode("A+B")?, "A+B");
    assert!(decode("bad%2").is_err());
    Ok(())
}
```

## Boundary

Encode each value separately. Decoding twice changes `%252F` into a path separator. Form encoding has a different convention for `+`. [URI syntax](https://www.rfc-editor.org/rfc/rfc3986#section-2.1)

## Practice challenge · Bài tự luyện

Preserve a product code that literally contains `%2F`. Decode the transmitted value once and then twice.

Giữ nguyên mã sản phẩm có chứa đúng ba ký tự `%2F`. Thử giải mã một lần rồi hai lần.

<details>
<summary>Solution · Xem lời giải</summary>

The first pass restores the code. The second introduces a slash and changes the identifier.

Lần đầu khôi phục mã sản phẩm. Lần thứ hai tạo dấu gạch chéo làm thay đổi mã.

```rust
use geometal_tools::url_codec::{decode, encode};

fn main() -> geometal_tools::Result<()> {
    let wire = encode("SKU%2F42");
    assert_eq!(wire, "SKU%252F42");
    let code = decode(&wire)?;
    assert_eq!(code, "SKU%2F42");
    assert_eq!(decode(&code)?, "SKU/42");
    Ok(())
}
```

</details>

## Reproduce

```sh
cargo test --locked --doc url_codec
```

[Open the browser tool](https://tools.geometal.store/url-codec) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/url_codec/mod.rs)
