# Convert configuration between YAML and JSON

Đối chiếu cấu hình triển khai và bảo toàn mã có số 0 ở đầu khi chuyển qua JSON.

An environment label is `"001"` while the replica count is an integer. Validate the distinction before passing a deployment manifest to another system.

## Try it

```rust
use geometal_tools::yaml_json::{from_json, to_json};

fn main() -> geometal_tools::Result<()> {
    let config = to_json("replicas: 3\nzone: '001'\n")?;
    assert_eq!(config["replicas"], 3);
    assert_eq!(config["zone"], "001");
    let yaml = from_json(&config.to_string())?;
    assert_eq!(to_json(&yaml)?, config);
    Ok(())
}
```

## Round trip

Use one data document with string keys. The reader rejects duplicate keys, aliases, merge directives and non-finite numbers. The writer quotes keys and strings, then parses the output again to check equality. Formatting and comments belong to the source document. Keep identifiers and precision-sensitive decimals in strings. [YAML 1.2](https://yaml.org/spec/1.2.2/)

## Practice challenge · Bài tự luyện

An environment variable must contain the text `true`. Preserve its type through YAML and reject a repeated key.

Một biến môi trường phải giữ giá trị chuỗi `true`. Hãy chuyển qua YAML, kiểm tra kiểu dữ liệu và thử lặp khóa.

<details>
<summary>Solution · Xem lời giải</summary>

Quoting preserves the string. A duplicate key would make the selected environment ambiguous.

Dấu nháy giữ nguyên kiểu chuỗi. Khóa trùng gây mơ hồ giữa môi trường thử nghiệm và môi trường thật nên trình đọc báo lỗi.

```rust
use geometal_tools::yaml_json::{from_json, to_json};

fn main() -> geometal_tools::Result<()> {
    let yaml = from_json(r#"{"env":"true","enabled":true}"#)?;
    let values = to_json(&yaml)?;
    assert_eq!(values["env"].as_str(), Some("true"));
    assert_eq!(values["enabled"].as_bool(), Some(true));
    assert!(to_json("env: dev\nenv: prod\n").is_err());
    Ok(())
}
```

</details>

## Reproduce

```sh
cargo test --locked --doc yaml_json
```

[Open the browser tool](https://tools.geometal.store/yaml-json) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/yaml_json/mod.rs)
