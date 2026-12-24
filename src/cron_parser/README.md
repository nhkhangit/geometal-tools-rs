# Build a cron expression and preview its runs

Chọn ngày giờ chạy theo UTC hoặc UTC+7 và kiểm tra lần chạy kế tiếp trước khi cấu hình lịch.

The settlement job runs at 00:05 on Mondays and Fridays in Vietnam. The first execution falls on the previous UTC date. Compare both clocks before changing the server.

## Try it

```rust
use geometal_tools::jiff::civil::{Weekday, time};
use geometal_tools::cron_parser::{Repeat, Schedule, Zone};

fn main() -> geometal_tools::Result<()> {
    let weekdays = Repeat::Weekly(vec![Weekday::Friday, Weekday::Monday]);
    let time = time(0, 5, 0, 0);
    let schedule = Schedule::build(weekdays, time, Zone::Vietnam)?;
    assert_eq!(schedule.expression(), "5 0 * * 1,5");
    let now = "2026-12-27T12:00:00Z".parse().unwrap();
    let next = schedule.next(now, 2)?;
    assert_eq!(next[0].datetime().to_string(), "2026-12-28T00:05:00");
    assert_eq!(
        next[0].timestamp().to_string(),
        "2026-12-27T17:05:00Z"
    );
    Ok(())
}
```

## Calendar rules

`Schedule::parse` accepts five fields with the [croner](https://docs.rs/croner/) grammar. Call `describe` for an English explanation. `next` starts strictly after the supplied instant and returns 1–1,000 occurrences.

Hourly uses the minute only. Weekly removes duplicate weekdays. Monthly skips absent dates. Yearly uses month and day from a valid date, including February 29. A five-field expression carries neither year nor time zone. Configure the scheduler in the chosen zone. When both day fields are restricted, matching either one triggers a run.

## Practice challenge · Bài tự luyện

Schedule a job for February 29 at 06:30 UTC. Find its first two runs after January 1, 2027.

Lập lịch chạy lúc 06:30 UTC ngày 29/2. Tìm hai lần chạy đầu tiên sau ngày 1/1/2027.

<details>
<summary>Solution · Xem lời giải</summary>

Five-field cron carries only the month and day for this annual rule. The scheduler skips years without February 29.

Lịch năm dùng tháng và ngày trong biểu thức cron 5 trường. Bộ lập lịch bỏ qua những năm không có ngày 29/2.

```rust
use geometal_tools::{
    cron_parser::{Repeat, Schedule, Zone},
    jiff::civil::{date, time},
};

fn main() -> geometal_tools::Result<()> {
    let repeat = Repeat::Yearly(date(2028, 2, 29));
    let job = Schedule::build(repeat, time(6, 30, 0, 0), Zone::Utc)?;
    assert_eq!(job.expression(), "30 6 29 2 *");
    let runs = job.next("2027-01-01T00:00:00Z".parse().unwrap(), 2)?;
    assert_eq!(runs[0].year(), 2028);
    assert_eq!(runs[1].year(), 2032);
    Ok(())
}
```

</details>

## Reproduce

```sh
cargo test --locked --doc cron_parser
```

[Open the browser tool](https://tools.geometal.store/cron-parser) · [Rust source](https://github.com/nhkhangit/geometal-tools-rs/blob/master/src/cron_parser/mod.rs)
