# Draw and render an architecture diagram

Dựng sơ đồ bằng Rust, mở lại tệp JSON trong bảng vẽ Geometal và kết xuất Mermaid thành SVG hoặc PNG.

Sketch the boundary between an API and a durable queue. The editable board keeps the chosen positions. Its Mermaid export describes the connections and lets the renderer lay them out.

## Try it

```rust
use geometal_tools::mermaid_sandbox::{Board, Shape, svg};

fn main() -> geometal_tools::Result<()> {
    let mut board = Board::default();
    let api = board.add(Shape::Service, "Orders API", 0.0, 0.0)?;
    let outbox = board.add(Shape::Database, "Outbox", 240.0, 0.0)?;
    board.connect(&api, &outbox, "commit")?;
    let saved = board.to_json()?;
    let source = Board::from_json(&saved)?.mermaid()?;
    assert!(source.contains("commit"));
    assert!(svg(&source)?.contains("<svg"));
    Ok(())
}
```

## Practice with your own diagram

Use `lessons()` to choose one of twelve bilingual exercises. Try `streaming-ml` and add a branch for stale features. `svg` returns markup and `png` returns PNG bytes on a white background. PNG rendering requires an installed font. On minimal Linux images install a font with Vietnamese glyphs such as Noto Sans or DejaVu Sans. The renderer implements a subset of Mermaid. Use trusted diagram text for local rendering.

Select **Visual editor → Open JSON** in the browser to resume editing the exported board. The JSON model supports 150 blocks and 300 links. Labels are limited to 80 UTF-16 units. Saved positions are specific to the board. Mermaid export is one-way.

## Practice challenge · Bài tự luyện

Delete a queue between two services. Which links survive when the board is saved and reopened?

Xóa hàng đợi nằm giữa hai dịch vụ. Sau khi lưu rồi mở lại bảng vẽ, đường nối nào còn tồn tại?

<details>
<summary>Solution · Xem lời giải</summary>

Both incident links disappear. Reconnecting the services requires a new design choice.

Hai đường nối đi qua hàng đợi cùng bị xóa. Người thiết kế tự quyết định cách kết nối lại hai dịch vụ.

```rust
use geometal_tools::mermaid_sandbox::{Board, Shape};

fn main() -> geometal_tools::Result<()> {
    let mut board = Board::default();
    let api = board.add(Shape::Service, "API", 0.0, 0.0)?;
    let queue = board.add(Shape::Queue, "Events", 200.0, 0.0)?;
    let worker = board.add(Shape::Service, "Worker", 400.0, 0.0)?;
    board.connect(&api, &queue, "publish")?;
    board.connect(&queue, &worker, "consume")?;
    board.remove(&queue);
    let saved = Board::from_json(&board.to_json()?)?;
    assert_eq!(saved.nodes.len(), 2);
    assert!(saved.edges.is_empty());
    Ok(())
}
```

</details>

## Reproduce

```sh
cargo test --locked --doc mermaid_sandbox
```

Cargo feature `diagrams` (enabled by default). [Open the browser tool](https://tools.geometal.store/mermaid-sandbox) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/mermaid_sandbox/mod.rs)
