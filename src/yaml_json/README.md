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

## Reproduce

```sh
cargo test --locked --doc yaml_json
```

[Open the browser tool](https://tools.geometal.store/yaml-json) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/yaml_json/mod.rs)
