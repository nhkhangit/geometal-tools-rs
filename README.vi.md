# Geometal Tools cho Rust

[English](README.md) · [Dùng trên trình duyệt](https://tools.geometal.store/) · [Kết quả kiểm thử](https://github.com/nhkhangit/geometal-tools-rs/actions/workflows/ci.yml)

Thư viện Rust gồm 17 công cụ Geometal Tools và 4 module thực hành tích hợp. Mỗi module có một ví dụ và một bài tự luyện Anh–Việt kèm lời giải đã kiểm thử. Năm bài thực hành ghép các module để kiểm tra quyết định kiến trúc.

## Đối tác báo giao hàng ba lần, làm sao chỉ cộng điểm một lần?

Đối tác gửi lại vì mất phản hồi. Lần thứ ba họ phát sinh mã sự kiện mới cho cùng đơn hàng. Cài [Rust stable](https://rustup.rs/) và chạy thử với dữ liệu mẫu trên máy.

```sh
git clone https://github.com/nhkhangit/geometal-tools-rs.git
cd geometal-tools-rs
cargo run --locked --example one_order
```

```text
d1  +10  Applied
d1  +10  Duplicate
d2  +10  Duplicate
d3  +15  Conflict
tea/42 earned 10 points
```

Hệ thống xác thực HMAC trên đúng chuỗi byte đã nhận. Cặp `(shop, event_id)` nhận diện thông báo. Cặp `(shop, order)` nhận diện lần cộng điểm. Lần thứ tư đối tác yêu cầu 15 điểm, hệ thống báo xung đột và giữ nguyên 10 điểm.

**Thử làm mất lịch sử.** Chuyển lệnh tạo `Ledger` vào trong vòng lặp. Lần gửi thứ hai sẽ làm kiểm thử thất bại. Khi nhiều tiến trình cùng xử lý, cần đặt ràng buộc duy nhất cho khóa nghiệp vụ trong cơ sở dữ liệu và ghi biên nhận, điểm thưởng, bản ghi outbox trong cùng giao dịch. Bên nhận sự kiện từ outbox cũng cần xử lý trường hợp nhận trùng. [Mã Rust](examples/one_order.rs) · [Bài System Design](https://geometal.store/system-design/webhook) · [Quyết định kiến trúc](https://github.com/nhkhangit/geometal-adr-vault/blob/main/docs/adr/0006-idempotent-event-driven-apis-with-outbox.md)

## Bốn bài thực hành tiếp theo

Từ thư mục gốc của repo, thay `NAME` bằng tên bài trong lệnh `cargo run --locked --example NAME`.

| Bài | Kết quả quan sát | Thử thay một giả định |
| --- | --- | --- |
| [`window_replay`](examples/window_replay.rs) | Một đơn đến muộn khiến số đơn trong một phút tăng từ 2 lên 3 khi đối soát cuối ngày. | Tăng độ trễ watermark từ 30 lên 60 giây. Chênh lệch nào biến mất? |
| [`capacity_plan`](examples/capacity_plan.rs) | Tải đỉnh 9.259 yêu cầu/giây cần 14 bản sao hoạt động. Chia đều 7 bản sao mỗi vùng để chịu được sự cố mất 1 trong 3 vùng. | Giảm năng lực mỗi bản sao và xem hàng chờ khi thao tác ghi bị khóa. |
| [`mcp_review`](examples/mcp_review.rs) | Bản mới cho phép đọc thêm giá nhập và thêm thao tác hoàn tiền. Cả hai lược đồ đều hợp lệ. | Bỏ thao tác hoàn tiền. Phần mô tả được sửa có cần xét duyệt nữa không? |
| [`diagram`](examples/diagram.rs) | Dựng sơ đồ tuần tự từ bài mẫu và xuất SVG. | Bổ sung bước kiểm tra mã đơn khi mã sự kiện thay đổi. |

```sh
cargo run --locked --example diagram -- webhook vi > diagram.svg
```

## Dùng trong dự án Rust

Thêm thư viện từ GitHub vào `Cargo.toml`. Lưu `Cargo.lock` của ứng dụng trong Git để các lần build sau dùng cùng phiên bản.

```toml
[dependencies]
geometal-tools = { git = "https://github.com/nhkhangit/geometal-tools-rs.git", branch = "master" }
```

Chép ví dụ vào `src/main.rs` rồi chạy `cargo run`. Chương trình giữ nguyên số 0 đầu mã hàng và chỉ ra hai dòng có mã trùng nhau.

```rust
use geometal_tools::csv_json::{Delimiter, Table};

fn main() -> geometal_tools::Result<()> {
    let csv = "sku,item\n001,\"Tea, green\"\n001,Coffee\n";
    let table = Table::from_csv(csv, Delimiter::detect(csv))?;
    assert_eq!(table.to_json()?[0]["sku"], "001");
    assert_eq!(table.profile("sku")?.repeats, [(1, 2)]);
    Ok(())
}
```

Mặc định Cargo bật cả ba nhóm tính năng. Thêm `default-features = false` để dùng 14 module cơ bản. Có thể chọn thêm từng nhóm, ví dụ `features = ["labs"]`.

| Tính năng Cargo | Module bổ sung |
| --- | --- |
| `crypto` | RSA và AES-GCM |
| `diagrams` | Bảng vẽ, kết xuất Mermaid và PNG |
| `labs` | RequestLab, PG Doctor, Webhook Chaos và MCP Shield |

## Tra cứu module

Chọn một module, chạy ví dụ đầu tiên rồi dự đoán kết quả bài tự luyện trước khi mở **Xem lời giải**. Mỗi khối mã Rust là một chương trình độc lập.

### Xử lý dữ liệu

| Module | Bài thực hành |
| --- | --- |
| [`csv_json`](src/csv_json/README.md) | Giữ nguyên mã `001`, dấu phẩy và xuống dòng trong ô. Tìm mã trống hoặc trùng. |
| [`csv_diff`](src/csv_diff/README.md) | Đối soát theo khóa khi thứ tự dòng và cột thay đổi. |
| [`json_formatter`](src/json_formatter/README.md) | Phát hiện khóa lặp và trích nhánh bằng JSON Pointer. |
| [`yaml_json`](src/yaml_json/README.md) | Đổi định dạng cấu hình và kiểm tra dữ liệu sau khi chuyển ngược. |
| [`text_diff`](src/text_diff/README.md) | So sánh dòng hoặc phân biệt trường bị xóa với giá trị `null`. |
| [`regex_tester`](src/regex_tester/README.md) | Trích trường trong log Unicode và tìm khoảng byte UTF-8. |

### API và mật mã

| Module | Bài thực hành |
| --- | --- |
| [`base64`](src/base64/README.md) | Mã hóa và giải mã byte theo bảng chuẩn hoặc URL-safe. |
| [`url_codec`](src/url_codec/README.md) | Xử lý từng thành phần URL và giữ đúng dấu cộng. |
| [`jwt_inspector`](src/jwt_inspector/README.md) | Đọc các claim chưa xác thực và kiểm tra thời điểm hết hạn. |
| [`hash_hmac`](src/hash_hmac/README.md) | Tính SHA-2, MD5 cho dữ liệu cũ và xác thực HMAC bằng khóa bí mật chung. |
| [`rsa_keypair`](src/rsa_keypair/README.md) | Tạo khóa PEM theo PKCS#8 và SPKI, mã hóa bằng OAEP và kiểm tra chữ ký PSS. |
| [`aes_gcm`](src/aes_gcm/README.md) | Mã hóa bản xuất và ràng buộc dữ liệu với mã bản ghi. |
| [`http_status`](src/http_status/README.md) | Tra mã phản hồi và cách xử lý bằng tiếng Việt hoặc tiếng Anh. |

### Thời gian, tải và sơ đồ

| Module | Bài thực hành |
| --- | --- |
| [`uuid_timestamp`](src/uuid_timestamp/README.md) | Tạo UUID v4, v5, v6 và v7. Đổi giây và mili giây Unix. |
| [`cron_parser`](src/cron_parser/README.md) | Tạo hoặc đọc lịch cron 5 trường và xem các lần chạy theo UTC hoặc UTC+7. |
| [`capacity_estimator`](src/capacity_estimator/README.md) | Ước tính tải đỉnh, băng thông, dung lượng ghi và số bản sao. |
| [`mermaid_sandbox`](src/mermaid_sandbox/README.md) | Chỉnh bảng vẽ JSON, xuất Mermaid, dựng SVG hoặc PNG từ 12 bài song ngữ. |

### Thực hành tích hợp cục bộ

| Module | Bài thực hành |
| --- | --- |
| [`request_lab`](src/request_lab/README.md) | Đọc một tập con cú pháp cURL và chạy lại các bước bằng hàm xử lý tự chọn. |
| [`pg_doctor`](src/pg_doctor/README.md) | Đọc EXPLAIN của PostgreSQL và tính hàng chờ khi kết nối bị giữ. |
| [`webhook_chaos`](src/webhook_chaos/README.md) | Xác thực đúng chuỗi byte, nhận diện lần gửi lại và báo xung đột điểm. |
| [`mcp_shield`](src/mcp_shield/README.md) | Đối chiếu mô tả và lược đồ công cụ MCP trước khi cho phép sử dụng. |

## Phạm vi thực hành

- Bài xử lý luồng dùng một phân vùng và mốc thời gian giả lập. Sổ điểm có một tiến trình ghi và lưu trong bộ nhớ. Bài tính tải dùng số liệu giả định. Khi áp dụng, hãy đo năng lực ở mức độ trễ mục tiêu.
- RequestLab chuyển yêu cầu cho hàm xử lý do bạn cung cấp. PG Doctor đọc kế hoạch truy vấn. MCP Shield đối chiếu mô tả cục bộ. Khi gọi công cụ thật, cần kiểm tra quyền và phê duyệt cho từng thao tác.
- JWT Inspector đọc nội dung chưa xác thực. Module AES-GCM dùng [định dạng `gm1`](src/aes_gcm/README.md) riêng. Công cụ AES trên trình duyệt dùng định dạng khác. Hai đầu cần thống nhất định dạng.
- Biểu thức chính quy theo cú pháp Rust. Bộ kết xuất hỗ trợ một phần cú pháp Mermaid và dùng phông chữ trên máy khi xuất PNG. Hãy dùng sơ đồ từ nguồn tin cậy.

## Kiểm tra sau khi sửa

Mỗi README của module cũng là tài liệu Rust. Cargo biên dịch và chạy từng ví dụ trong tài liệu. GitHub Actions kiểm tra định dạng, chạy Clippy và năm bài thực hành.

```sh
cargo test --locked --no-default-features
cargo test --locked --all-features
cargo test --locked --doc cron_parser
cargo doc --locked --all-features --no-deps --open
```

[MIT](LICENSE) · [Khang Nguyen](https://github.com/nhkhangit) · [Geometal](https://geometal.store/)
