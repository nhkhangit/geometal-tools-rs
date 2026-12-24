# Test a log parser with named captures

Trích mã đơn từ log và kiểm tra đúng vị trí byte khi trước mã có ký tự tiếng Việt.

Preview a bounded number of matches before wiring a pattern into an ingestion job. Set flags inline and inspect unmatched groups explicitly.

## Try it

```rust
use geometal_tools::regex_tester::find;

fn main() -> geometal_tools::Result<()> {
    let sample = "Đơn ORD-001, ord-002";
    let parsed = find(r"(?i)ord-(?<id>\d+)", sample, 1)?;
    let first = &parsed.hits[0];
    assert_eq!(&sample[first.span.clone()], "ORD-001");
    assert_eq!(first.groups[1], Some("001"));
    assert!(parsed.truncated);
    Ok(())
}
```

## Reading a result

Offsets are UTF-8 byte positions. The range can slice the original input directly. Each group is borrowed, and an unmatched optional group is `None`. This lab uses the [Rust regex dialect](https://docs.rs/regex/latest/regex/#syntax). JavaScript look-around and backreferences require rewriting before migration.

## Reproduce

```sh
cargo test --locked --doc regex_tester
```

[Open the browser tool](https://tools.geometal.store/regex-tester) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/regex_tester/mod.rs)
