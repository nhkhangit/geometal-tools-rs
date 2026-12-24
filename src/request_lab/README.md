# Replay a small API contract

Đọc lệnh cURL thành yêu cầu HTTP và tìm bước đầu tiên trả sai mã trạng thái bằng dịch vụ giả lập.

A mobile team reports that order creation succeeds but lookup fails. Represent the expected contract as request and status pairs. Inject a local handler that reproduces the failure.

## Try it

```rust
use geometal_tools::http::{Method, StatusCode};
use geometal_tools::request_lab::replay;

fn main() -> geometal_tools::Result<()> {
    let cases = [
        (
            r#"curl https://shop.example/orders --json '{"sku":"A"}'"#,
            201,
        ),
        ("curl https://shop.example/orders/1", 200),
        ("curl https://shop.example/orders/1/receipt", 200),
    ];
    let history = replay(&cases, |request| {
        Ok(match *request.method() {
            Method::POST => StatusCode::CREATED,
            _ => StatusCode::NOT_FOUND,
        })
    })?;
    assert_eq!(history.len(), 2);
    assert_eq!(history[1].index, 1);
    assert_eq!(history[1].actual, 404);
    Ok(())
}
```

## Supported subset

`parse` consumes one HTTP(S) URL, `-X`, `-H`, `--url` and one inline `-d`, `--data`, `--data-raw`, `--data-binary` or `--json` body. Shell quoting is tokenized as data. Unsupported flags and file references cause an error. The parser builds an `http::Request<Vec<u8>>` and opens no sockets.

`replay` parses all steps before dispatching to your callback. Indexes start at zero. A status mismatch stops the sequence and returns the history. An adapter error is propagated. Choose a trusted transport and destination policy if you connect a real handler.

## Practice challenge · Bài tự luyện

A script contains one valid request followed by an unsupported file upload. How many requests reach the handler?

Yêu cầu đầu hợp lệ, yêu cầu sau tham chiếu đến tệp trên máy. Có bao nhiêu yêu cầu đến hàm xử lý?

<details>
<summary>Solution · Xem lời giải</summary>

The entire script is parsed first. A malformed step prevents the first callback from running.

Trình đọc kiểm tra toàn bộ kịch bản trước khi chạy. Một bước sai khiến hàm xử lý chưa được gọi lần nào.

```rust
use geometal_tools::{http::StatusCode, request_lab::replay};

fn main() {
    let cases = [
        ("curl https://shop.example/health", 200),
        ("curl https://shop.example/import -d @products.csv", 201),
    ];
    let mut calls = 0;
    let result = replay(&cases, |_| {
        calls += 1;
        Ok(StatusCode::OK)
    });
    assert!(result.is_err());
    assert_eq!(calls, 0);
}
```

</details>

## Reproduce

```sh
cargo test --locked --doc request_lab
```

Cargo feature `labs` (enabled by default). [Open the browser tool](https://requestlab.geometal.store/) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/request_lab/mod.rs)
