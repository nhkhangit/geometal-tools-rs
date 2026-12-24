# Geometal Tools for Rust

[Tiếng Việt](README.vi.md) · [Browser tools](https://tools.geometal.store/) · [CI](https://github.com/nhkhangit/geometal-tools-rs/actions/workflows/ci.yml)

A Rust library for engineers who want to reproduce a failure, inspect the data and test a design decision. Each of the 21 modules includes a working example and a bilingual challenge with a tested solution. Five examples connect the modules to architecture problems.

## Can three delivery notifications award points just once?

The courier loses an acknowledgement, retries the same event and then sends a new event ID for the same order. Run the case with [stable Rust](https://rustup.rs/). The examples use local fixtures and need no service credentials.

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

The ledger verifies the HMAC over the original bytes. It recognizes a message by `(shop, event_id)` and an award by `(shop, order)`. The fourth request asks for a different amount. The ledger flags the conflict and keeps the original award.

**Try a failure.** Recreate the ledger inside the loop. The second assertion fails because the receiver lost its history. Across processes, enforce a unique business key in durable storage and commit the receipt, award and outbox record in one transaction. Consumers still need a policy for redelivered messages. [Rust example](examples/one_order.rs) · [Design exercise](https://geometal.store/system-design/webhook) · [Outbox decision](https://github.com/nhkhangit/geometal-adr-vault/blob/main/docs/adr/0006-idempotent-event-driven-apis-with-outbox.md)

## Four more experiments

Run `cargo run --locked --example NAME` from the repository root.

| Example | What to observe | Change one assumption |
| --- | --- | --- |
| [`window_replay`](examples/window_replay.rs) | A late order changes a one-minute count from 2 to 3 during batch reconciliation. | Increase the watermark delay from 30 to 60 seconds. Which correction disappears? |
| [`capacity_plan`](examples/capacity_plan.rs) | At 9,259 peak requests/s the example needs 14 healthy replicas. Three equal zones need 7 each to survive losing one. | Reduce the measured rate per replica. Then check what happens when writes wait on a database lock. |
| [`mcp_review`](examples/mcp_review.rs) | A release expands inventory access and adds a refund action. Both schemas parse. | Remove the refund action. Does the description change still require review? |
| [`diagram`](examples/diagram.rs) | Render a sequence diagram from a bundled exercise. | Add a step for a repeated order with a new delivery ID. |

```sh
cargo run --locked --example diagram -- webhook vi > diagram.svg
```

## Use the library

Add the Git dependency to `Cargo.toml`. Commit your application's lockfile to keep the resolved revision.

```toml
[dependencies]
geometal-tools = { git = "https://github.com/nhkhangit/geometal-tools-rs.git", branch = "master" }
```

Paste this into `src/main.rs` and run `cargo run`. The CSV parser keeps the leading zeros and reports which data rows share a key.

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

All features are enabled by default. Add `default-features = false` to the dependency for the 14 core modules. Opt back in with `features = ["labs"]` or any combination below.

| Feature | Adds |
| --- | --- |
| `crypto` | RSA and AES-GCM |
| `diagrams` | Board editing, Mermaid rendering and PNG export |
| `labs` | RequestLab, PG Doctor, Webhook Chaos and MCP Shield |

## Module guide

Pick a module, run its first example and predict the result of the challenge before opening **Solution**. Each Rust block is a standalone program.

### Data pipelines

| Module | Exercise |
| --- | --- |
| [`csv_json`](src/csv_json/README.md) | Preserve `001`, quoted commas and line breaks. Profile blank and duplicate IDs. |
| [`csv_diff`](src/csv_diff/README.md) | Join two snapshots by key even when rows and columns move. |
| [`json_formatter`](src/json_formatter/README.md) | Reject duplicate keys and select a subtree by JSON Pointer. |
| [`yaml_json`](src/yaml_json/README.md) | Convert configuration data and check the round trip. |
| [`text_diff`](src/text_diff/README.md) | Compare lines or distinguish a missing field from JSON `null`. |
| [`regex_tester`](src/regex_tester/README.md) | Capture a Unicode log field and inspect its UTF-8 byte range. |

### API contracts and cryptography

| Module | Exercise |
| --- | --- |
| [`base64`](src/base64/README.md) | Encode bytes with the standard or URL-safe alphabet. |
| [`url_codec`](src/url_codec/README.md) | Escape a component while preserving literal `+` characters. |
| [`jwt_inspector`](src/jwt_inspector/README.md) | Read unverified claims and evaluate expiry at a supplied instant. |
| [`hash_hmac`](src/hash_hmac/README.md) | Compare SHA-2 and legacy MD5 checksums. Sign and verify HMAC with a shared key. |
| [`rsa_keypair`](src/rsa_keypair/README.md) | Generate PKCS#8 and SPKI PEM, wrap keys with OAEP and verify PSS signatures. |
| [`aes_gcm`](src/aes_gcm/README.md) | Encrypt an export and bind its authentication tag to a record ID. |
| [`http_status`](src/http_status/README.md) | Find a response code and read troubleshooting notes in English and Vietnamese. |

### Time, capacity and diagrams

| Module | Exercise |
| --- | --- |
| [`uuid_timestamp`](src/uuid_timestamp/README.md) | Generate UUID v4, v5, v6 and v7. Convert Unix seconds and milliseconds. |
| [`cron_parser`](src/cron_parser/README.md) | Build or read a five-field schedule and preview it in UTC or UTC+7. |
| [`capacity_estimator`](src/capacity_estimator/README.md) | Estimate peak traffic, bandwidth, write volume and replica count. |
| [`mermaid_sandbox`](src/mermaid_sandbox/README.md) | Edit board JSON, export Mermaid and render SVG or PNG from 12 bilingual exercises. |

### Offline integration labs

| Module | Exercise |
| --- | --- |
| [`request_lab`](src/request_lab/README.md) | Parse a cURL subset as data. Replay requests against a supplied handler. |
| [`pg_doctor`](src/pg_doctor/README.md) | Read PostgreSQL EXPLAIN output and model a blocked connection pool. |
| [`webhook_chaos`](src/webhook_chaos/README.md) | Authenticate exact bytes, detect retries and flag conflicting awards. |
| [`mcp_shield`](src/mcp_shield/README.md) | Compare MCP tool descriptions and schemas before enabling a catalog. |

## What the examples assume

- The stream uses one input partition and a synthetic watermark. The ledger has one writer and lives in memory. Capacity figures use assumed service rates. Replace them with measurements for your latency target.
- RequestLab hands requests to a callback. PG Doctor reads plan text. MCP Shield compares metadata locally. Enforce per-user access and approvals when invoking real tools.
- The JWT inspector decodes unverified claims. AES-GCM uses the versioned [`gm1` envelope](src/aes_gcm/README.md). The browser AES tool has a separate format. Use the same format at both ends.
- Regular expressions follow Rust syntax. The native renderer supports a subset of Mermaid and uses installed fonts for PNG text. Use trusted diagrams.

## Verify a change

Each module's README doubles as its Rust documentation. Cargo compiles and runs the code blocks as documentation tests. GitHub Actions also runs formatting, Clippy and the five examples.

```sh
cargo test --locked --no-default-features
cargo test --locked --all-features
cargo test --locked --doc cron_parser
cargo doc --locked --all-features --no-deps --open
```

[MIT](LICENSE) · [Khang Nguyen](https://github.com/nhkhangit) · [Geometal](https://geometal.store/)
