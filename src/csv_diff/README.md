# Reconcile snapshots by a business key

Ghép hai bảng bằng mã sản phẩm, nhận ra giá trị đã sửa ngay cả khi cột và dòng đổi vị trí.

A supplier shuffles the export and moves the stock column. Decide whether to update a product, create a new one or investigate a missing one.

## Try it

```rust
use geometal_tools::{
    csv_diff::compare,
    csv_json::{Delimiter::Comma, Table},
};

fn main() -> geometal_tools::Result<()> {
    let old = Table::from_csv("sku,stock\n001,12\n002,5\n003,8", Comma)?;
    let new = Table::from_csv("stock,sku\n5,002\n9,001\n6,004", Comma)?;
    let delta = compare(&old, &new, "sku")?;
    assert_eq!(delta.unchanged, 1);
    assert_eq!(delta.changed["001"].fields["stock"], ("12", "9"));
    assert_eq!(delta.removed["003"], 3);
    assert_eq!(delta.added["004"], 3);
    Ok(())
}
```

## Why the key matters

The two tables need exactly the same header names. Empty and repeated keys are ambiguous and fail the comparison. A header-only snapshot is valid. Keys compare as exact strings. `"1"` and `"001"` are separate products. Sorted indexes make report ordering reproducible and result fields borrow existing strings.

**Practice** — Change `004` to `002` in the new snapshot. Which two rows would be competing for the same stock value?

## Reproduce

```sh
cargo test --locked --doc csv_diff
```

[Open the browser tool](https://tools.geometal.store/csv-diff) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/csv_diff/mod.rs)
