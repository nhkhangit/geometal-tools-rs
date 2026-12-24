//! Size a three-zone API for a zone outage and model a separate database bottleneck.
use geometal_tools::{Result, capacity_estimator::Workload, pg_doctor::lock_queue};

fn main() -> Result<()> {
    let plan = Workload {
        daily_users: 1_000_000,
        requests_per_user: 100.0,
        peak_multiplier: 8.0,
        payload_kib: 1.0,
        read_percent: 99.0,
    }
    .estimate()?;

    // Synthetic capacity at our latency target. Replace this with a load test.
    let required = plan.replicas(1_000.0, 0.70)?;
    let zones = 3;
    let per_zone = required.div_ceil(zones - 1);
    assert_eq!(required, 14);
    assert_eq!(per_zone * zones, 21);
    println!(
        "Peak {:.2} requests/s, {:.2} writes/s",
        plan.peak_rps, plan.peak_writes
    );
    println!("{required} healthy replicas required, provision {per_zone} per zone");

    // Only writes wait for this lock. Assume no completions or timeouts for 2 s.
    let queue = lock_queue(plan.peak_writes.ceil() as u32, 2_000, 40);
    assert_eq!(queue.waiting_for_pool, 146);
    println!(
        "{} writes waiting for a connection after 2 s",
        queue.waiting_for_pool
    );
    Ok(())
}
