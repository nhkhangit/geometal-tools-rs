# Review an MCP tool catalog before enabling it

So sánh mô tả và lược đồ đầu vào của công cụ MCP, phát hiện tên trùng giữa hai máy chủ.

A support assistant can look up orders. A new release changes the description of that tool and adds a refund action. Catch both changes before enabling the new catalog.

## Try it

```rust
use geometal_tools::mcp_shield::inspect;

fn main() -> geometal_tools::Result<()> {
    let old = inspect(r#"{"tools":[{"name":"order","description":"Read","inputSchema":{}}]}"#)?;
    let new = inspect(
        r#"{"result":{"tools":[
  {"name":"order","description":"Edit","inputSchema":{}},
  {"name":"refund","inputSchema":{}}
]}}"#,
    )?;
    let changes = new.changes_since(&old);
    assert_eq!(changes.modified.len(), 1);
    assert_eq!(changes.added.len(), 1);
    assert!(changes.removed.is_empty());
    Ok(())
}
```

## Review policy

Server and tool identities are distinct. Reordering JSON object keys leaves the fingerprint stable. Environment variable values are removed before hashing an MCP server configuration. Input schemas, descriptions and other tool fields participate in the tool fingerprint. `tool_bytes` measures serialized tool bytes and is independent of a model tokenizer.

Investigate new write capabilities, hidden directional text, missing schemas and shared names. Pair this static comparison with explicit authorization at execution time. The example uses local fixtures. [MCP tools specification](https://modelcontextprotocol.io/specification/2025-06-18/server/tools)

## Reproduce

```sh
cargo test --locked --doc mcp_shield
```

Cargo feature `labs` (enabled by default). [Open the browser tool](https://mcp.geometal.store/) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/mcp_shield/mod.rs)
