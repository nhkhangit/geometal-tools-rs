//! Compare a fast, bounded-lateness result with an end-of-day recomputation.
use geometal_tools::{
    csv_diff::compare,
    csv_json::{Delimiter::Comma, Table},
    uuid_timestamp::{Unit, Zone, from_unix},
};
use std::{collections::BTreeMap, error::Error, fmt::Write};

type Counts = BTreeMap<(i64, &'static str), u32>;

fn snapshot(counts: &Counts) -> Result<Table, Box<dyn Error>> {
    let mut data = String::from("window_shop,orders\n");
    for ((start, shop), count) in counts {
        writeln!(data, "{start}/{shop},{count}")?;
    }
    Ok(Table::from_csv(&data, Comma)?)
}

fn main() -> Result<(), Box<dyn Error>> {
    // Arrival order in one partition. Timestamps are seconds since the Unix epoch.
    let events = [
        ("12", "tea"),
        ("62", "coffee"),
        ("45", "tea"), // Out of order but the first minute is still open.
        ("90", "tea"), // Watermark reaches 60, closing [0, 60).
        ("59", "tea"), // Too late for the fast result.
        ("60", "tea"), // Belongs to [60, 120).
    ];
    let mut online = Counts::new();
    let mut batch = Counts::new();
    let mut max_seen = i64::MIN;
    for (raw, shop) in events {
        let time = from_unix(raw, Unit::Seconds, Zone::Utc)?
            .timestamp()
            .as_second();
        max_seen = max_seen.max(time);
        let watermark = max_seen - 30;
        let start = time.div_euclid(60) * 60;
        *batch.entry((start, shop)).or_default() += 1;
        if start + 60 > watermark {
            *online.entry((start, shop)).or_default() += 1;
        }
    }

    // At end of input, flush all windows. Keep both snapshots for reconciliation.
    let fast = snapshot(&online)?;
    let final_counts = snapshot(&batch)?;
    let diff = compare(&fast, &final_counts, "window_shop")?;
    assert!(diff.added.is_empty() && diff.removed.is_empty());
    assert_eq!(diff.unchanged, 2);
    assert_eq!(diff.changed.len(), 1);
    let (early, corrected) = diff.changed["0/tea"].fields["orders"];
    assert_eq!((early, corrected), ("2", "3"));
    println!("Window [0, 60) for tea had {early} orders online and {corrected} after replay");
    Ok(())
}
