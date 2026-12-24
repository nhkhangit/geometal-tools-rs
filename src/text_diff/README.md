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

## Practice challenge · Bài tự luyện

Reverse a two-item array and remove a property whose value was null. How many changes will the reviewer see?

Đảo thứ tự mảng gồm hai phần tử rồi xóa một thuộc tính có giá trị null. Kết quả có mấy thay đổi?

<details>
<summary>Solution · Xem lời giải</summary>

Each array position changed. The removed key contributes a third change.

Mỗi vị trí trong mảng tạo một thay đổi. Khóa bị xóa tạo thay đổi thứ ba.

```rust
use geometal_tools::text_diff::json;

fn main() -> geometal_tools::Result<()> {
    let before = r#"{"ids":[4,8],"note":null}"#;
    let after = r#"{"ids":[8,4]}"#;
    let edits = json(before, after)?;
    let paths: Vec<_> = edits.iter().map(|e| e.pointer.as_str()).collect();
    assert_eq!(paths, ["/ids/0", "/ids/1", "/note"]);
    assert!(edits[2].before.as_ref().unwrap().is_null());
    assert!(edits[2].after.is_none());
    Ok(())
}
```

</details>

## Reproduce

```sh
cargo test --locked --doc text_diff
```

[Open the browser tool](https://tools.geometal.store/text-diff) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/text_diff/mod.rs)
