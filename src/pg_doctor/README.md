# Inspect a PostgreSQL plan and a blocked pool

Đọc số dòng trong EXPLAIN, tính sai lệch dự báo và ước lượng hàng chờ khi truy vấn bị khóa.

The planner expected 1,500 rows per pass and returned 84,000. Estimate how many rows the node emitted across repeated executions, then model the pressure of a blocked migration.

## Try it

```rust
use geometal_tools::pg_doctor::{explain, lock_queue};

fn main() -> geometal_tools::Result<()> {
    let plan = r#"[{"Plan":{"Node Type":"Seq Scan","Relation Name":"orders",
  "Plan Rows":1500,"Actual Rows":84000,"Actual Loops":2}}]"#;
    let nodes = explain(plan)?;
    assert_eq!(nodes[0].estimate_ratio(), Some(56.0));
    assert_eq!(nodes[0].produced_rows(), Some(168_000.0));

    let queue = lock_queue(120, 2500, 40);
    assert_eq!(queue.waiting_for_pool, 260);
    Ok(())
}
```

## Interpret the numbers

Prefer `EXPLAIN (ANALYZE, FORMAT JSON)` output from a controlled workload. ANALYZE runs the query. The reader also accepts common English text rows with cost fields. Compare actual rows per loop to estimated rows per loop. Multiplying by loops estimates total output. A sequential scan can be appropriate when most rows qualify.

The queue model assumes constant arrivals, one connection per blocked request, zero completions and no timeouts. At 120 requests/s for 2.5 s, 40 requests occupy available connections and 260 wait. Compare the model with an observed pool saturation event. [PostgreSQL EXPLAIN](https://www.postgresql.org/docs/current/using-explain.html)

## Reproduce

```sh
cargo test --locked --doc pg_doctor
```

Cargo feature `labs` (enabled by default). [Open the browser tool](https://pg.geometal.store/) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/pg_doctor/mod.rs)
