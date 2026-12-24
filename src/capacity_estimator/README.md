# Plan peak traffic and storage

Từ người dùng hằng ngày, ước lượng tải đỉnh, băng thông và số bản sao theo năng lực đã đo.

For a URL shortener, estimate whether an 8× traffic spike will exhaust a fleet. Replace the example service rate with a load test at the required latency.

## Try it

```rust
use geometal_tools::capacity_estimator::Workload;

fn main() -> geometal_tools::Result<()> {
    let workload = Workload {
        daily_users: 1_000_000,
        requests_per_user: 100.0,
        peak_multiplier: 8.0,
        payload_kib: 1.0,
        read_percent: 99.0,
    };
    let baseline = workload.estimate()?;
    assert_eq!(format!("{:.2}", baseline.peak_rps), "9259.26");
    assert_eq!(baseline.replicas(1_000.0, 0.7)?, 14);
    let higher = Workload {
        peak_multiplier: 12.0,
        ..workload
    }
    .estimate()?;
    assert!((higher.peak_change_percent(&baseline) - 50.0).abs() < 1e-8);
    Ok(())
}
```

## Assumptions

Divide requests per day by 86,400, then apply the peak factor. The example yields 9,166.67 reads/s and 92.59 writes/s at peak. A 1 KiB response per request gives 72.34 Mibit/s. Counting only writes at the same payload size gives 0.954 GiB/day before retention, replicas and indexes.

The browser presets use 500 and 5,000 peak requests/s as teaching thresholds. Measure connection occupancy, cache behavior and failover capacity before choosing a topology. `replicas` divides peak load by the measured per-instance rate times a utilization fraction, rounding up.

## Reproduce

```sh
cargo test --locked --doc capacity_estimator
```

[Open the browser tool](https://tools.geometal.store/capacity-estimator) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/capacity_estimator/mod.rs)
