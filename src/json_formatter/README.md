# Format JSON and isolate a field

Xác định một nhánh JSON qua đường dẫn, giữ thứ tự trường và mã định danh dài.

A partner uses a slash in a key and sends a large order ID. Extract the value with JSON Pointer. Reject duplicate keys before any field can silently overwrite an earlier one.

## Try it

```rust
use geometal_tools::json_formatter::{Layout, format};

fn main() -> geometal_tools::Result<()> {
    let input = r#"{"order/v2":[{"id":123456789012345678901}]}"#;
    let selected = format(input, "/order~1v2/0/id", Layout::Compact)?;
    assert_eq!(selected, "123456789012345678901");
    assert!(format(r#"{"id":1,"id":2}"#, "", Layout::TwoSpaces).is_err());
    Ok(())
}
```

## Input contract

An empty pointer selects the root. Escape `~` as `~0` and `/` as `~1`. Missing paths return an error, while a present `null` is a valid result. Input is bounded to 8 MB and 64 levels. Indented output is capped at 32 MB. Formatting may normalize escapes and exponent spelling. Sign the original bytes when a webhook contract requires them. [JSON Pointer](https://www.rfc-editor.org/rfc/rfc6901)

## Practice challenge · Bài tự luyện

Select a literal key named `a~b/c`. Compare JSON null with a missing path.

Trích trường có tên `a~b/c`. So sánh kết quả khi trường có giá trị null và khi đường dẫn bị thiếu.

<details>
<summary>Solution · Xem lời giải</summary>

The pointer escapes a tilde as `~0` and a slash as `~1`. A missing path returns an error.

Trong JSON Pointer, dấu ngã viết thành `~0`, dấu gạch chéo thành `~1`. Đường dẫn bị thiếu trả về lỗi.

```rust
use geometal_tools::json_formatter::{Layout, format};

fn main() -> geometal_tools::Result<()> {
    let input = r#"{"a~b/c":null}"#;
    assert_eq!(format(input, "/a~0b~1c", Layout::Compact)?, "null");
    assert!(format(input, "/missing", Layout::Compact).is_err());
    Ok(())
}
```

</details>

## Reproduce

```sh
cargo test --locked --doc json_formatter
```

[Open the browser tool](https://tools.geometal.store/json-formatter) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/json_formatter/mod.rs)
