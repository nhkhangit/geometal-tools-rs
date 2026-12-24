#![doc = include_str!("README.md")]

use crate::{Error, Result};

/// Daily workload. KiB is 1024 bytes and the read percentage is in 0..=100.
#[derive(Clone, Copy, Debug)]
pub struct Workload {
    pub daily_users: u64,
    pub requests_per_user: f64,
    pub peak_multiplier: f64,
    pub payload_kib: f64,
    pub read_percent: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Topology {
    SingleNode,
    StatelessReplicas,
    Partitioned,
}

#[derive(Debug, Clone, Copy)]
pub struct Estimate {
    pub average_rps: f64,
    pub peak_rps: f64,
    pub peak_reads: f64,
    pub peak_writes: f64,
    pub peak_egress_mibit_s: f64,
    pub writes_gib_per_day: f64,
    pub topology: Topology,
    pub suggested_pool: u16,
}

impl Workload {
    /// Match the interactive estimator's units, bounds and illustrative tiers.
    pub fn estimate(self) -> Result<Estimate> {
        if !(1..=10_000_000_000).contains(&self.daily_users)
            || !(1.0..=1_000_000.0).contains(&self.requests_per_user)
            || !(1.0..=20.0).contains(&self.peak_multiplier)
            || !(0.1..=10_000_000.0).contains(&self.payload_kib)
            || !(0.0..=100.0).contains(&self.read_percent)
        {
            return Err(Error::invalid(
                "invalid workload, check users, requests, peak, KiB and read percentage",
            ));
        }
        let daily_requests = self.daily_users as f64 * self.requests_per_user;
        let average_rps = daily_requests / 86_400.0;
        let peak_rps = average_rps * self.peak_multiplier;
        let writes = (100.0 - self.read_percent) / 100.0;
        let (topology, suggested_pool) = if peak_rps < 500.0 {
            (Topology::SingleNode, 15)
        } else if peak_rps < 5000.0 {
            (Topology::StatelessReplicas, 40)
        } else {
            (Topology::Partitioned, 100)
        };
        Ok(Estimate {
            average_rps,
            peak_rps,
            peak_reads: peak_rps * (1.0 - writes),
            peak_writes: peak_rps * writes,
            peak_egress_mibit_s: peak_rps * self.payload_kib * 8.0 / 1024.0,
            writes_gib_per_day: daily_requests * writes * self.payload_kib / (1024.0 * 1024.0),
            topology,
            suggested_pool,
        })
    }
}

impl Estimate {
    /// Compare against a prior run with the same units.
    pub fn peak_change_percent(&self, baseline: &Self) -> f64 {
        (self.peak_rps - baseline.peak_rps) * 100.0 / baseline.peak_rps
    }

    /// Capacity per replica should come from a sustained load test at the target latency.
    pub fn replicas(&self, measured_rps: f64, target_utilization: f64) -> Result<u32> {
        let effective = measured_rps * target_utilization;
        if !measured_rps.is_finite()
            || effective <= 0.0
            || !(0.0..=1.0).contains(&target_utilization)
        {
            return Err(Error::invalid(
                "expected positive RPS and utilization in (0,1]",
            ));
        }
        let count = (self.peak_rps / effective).ceil();
        if !(1.0..=u32::MAX as f64).contains(&count) {
            return Err(Error::invalid("replica count outside supported range"));
        }
        Ok(count as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SMALL: Workload = Workload {
        daily_users: 50_000,
        requests_per_user: 30.0,
        peak_multiplier: 4.0,
        payload_kib: 12.0,
        read_percent: 85.0,
    };

    #[test]
    fn browser_golden_values_and_planning_limits() {
        let e = SMALL.estimate().unwrap();
        assert_eq!(format!("{:.2}", e.peak_rps), "69.44");
        assert_eq!(format!("{:.3}", e.writes_gib_per_day), "2.575");
        assert_eq!(format!("{:.2}", e.peak_egress_mibit_s), "6.51");
        assert!(e.replicas(f64::NAN, 0.5).is_err());
        assert!(e.replicas(50.0, 0.0).is_err());
        assert!(
            Workload {
                read_percent: f64::NAN,
                ..SMALL
            }
            .estimate()
            .is_err()
        );
        for (requests, expected) in [(499, 15), (500, 40), (4999, 40), (5000, 100)] {
            let w = Workload {
                daily_users: 86_400,
                requests_per_user: requests as f64,
                peak_multiplier: 1.0,
                ..SMALL
            };
            assert_eq!(w.estimate().unwrap().suggested_pool, expected);
        }
    }
}
