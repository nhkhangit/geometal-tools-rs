# Compare release notes and JSON responses

Đối chiếu nội dung theo dòng hoặc tìm trường JSON đã đổi, kể cả khi thứ tự khóa thay đổi.

A response still includes the same fields, but one field changes from `null` to a number. Keep the path so that a reviewer can locate the difference in the payload.

## Try it

```rust
use geometal_tools::serde_json::Value;
use geometal_tools::text_diff::{json, lines};

fn main() -> geometal_tools::Result<()> {
    let edits = json(r#"{"stock":null,"sku":"A"}"#, r#"{"sku":"A","stock":3}"#)?;
    assert_eq!(edits.len(), 1);
    assert_eq!(edits[0].pointer, "/stock");
    assert_eq!(edits[0].before, Some(Value::Null));
    assert!(lines("stock=0\n", "stock=3\n").contains("+stock=3"));
    Ok(())
}
```

## Interpretation

Use `lines` for a unified patch. `json` compares keys independent of order and arrays by index. An added subtree is one change. The root path is the empty string. Select a narrower branch if a comparison exceeds 5,000 edits or a pointer exceeds 4,096 bytes. For reordered inventory rows, match by primary key in the [CSV diff module](https://github.com/nhkhangit/geometal-tools-rs/tree/master/src/csv_diff).

## Reproduce

```sh
cargo test --locked --doc text_diff
```

[Open the browser tool](https://tools.geometal.store/text-diff) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/text_diff/mod.rs)
