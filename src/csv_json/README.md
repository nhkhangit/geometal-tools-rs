# Move inventory between CSV and JSON

Giữ mã `001`, đọc tên sản phẩm có dấu phẩy và tìm dòng thiếu hoặc trùng mã.

Check a spreadsheet before importing a catalog. The first row defines the schema. Keep identifiers as strings and report data row positions separately from physical lines.

## Try it

```rust
use geometal_tools::csv_json::{Delimiter, Table};

fn main() -> geometal_tools::Result<()> {
    let raw = "sku,item\n001,\"Tea, green\"\n002,Coffee\n001,Tea\n,Water\n";
    let table = Table::from_csv(raw, Delimiter::detect(raw))?;
    assert_eq!(table.to_json()?[0]["sku"], "001");
    assert_eq!(table.rows()[0][1], "Tea, green");
    let profile = table.profile("sku")?;
    assert_eq!(profile.repeats, [(1, 3)]);
    assert_eq!(profile.blanks, [4]);
    let exported = table.to_csv(Delimiter::Tab)?;
    assert_eq!(Table::from_csv(&exported, Delimiter::Tab)?, table);
    Ok(())
}
```

## Data contract

Use a comma, tab or semicolon. Detection examines the header and prefers comma on a tie. CSV parsing follows the Rust `csv` crate. Empty or duplicate headers and unequal row widths fail. CSV → JSON keeps every cell as text. JSON → CSV takes the union of fields, converts null or missing fields to blanks and rejects nested objects. Use explicit schemas for typed pipelines.

These previews fit up to 200 columns, 50,000 rows and 100,000 cells. For larger feeds, stream complete records through `csv::Reader` and keep the key index outside the process. CSV quoting preserves data but spreadsheet programs may interpret formula prefixes.

## Practice challenge · Bài tự luyện

Convert two JSON records with different fields to CSV. Which values become empty cells?

Đổi hai bản ghi JSON có các trường khác nhau thành CSV. Giá trị nào sẽ thành ô trống?

<details>
<summary>Solution · Xem lời giải</summary>

Explicit null and an absent field both become empty cells. Keep the source JSON if you need the distinction.

Cả trường có giá trị null và trường bị thiếu đều thành ô trống. Hãy giữ JSON gốc nếu cần phân biệt hai trường hợp này.

```rust
use geometal_tools::csv_json::{Delimiter, Table};

fn main() -> geometal_tools::Result<()> {
    let records = r#"[{"sku":"001","count":null},{"sku":"002","warehouse":"HN"}]"#;
    let table = Table::from_json(records)?;
    let csv = table.to_csv(Delimiter::Comma)?;
    assert_eq!(csv, "sku,count,warehouse\n001,,\n002,,HN\n");
    assert_eq!(Table::from_csv(&csv, Delimiter::Comma)?, table);
    Ok(())
}
```

</details>

## Reproduce

```sh
cargo test --locked --doc csv_json
```

[Open the browser tool](https://tools.geometal.store/csv-json) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/csv_json/mod.rs)
