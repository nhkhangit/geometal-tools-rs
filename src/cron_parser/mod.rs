#![doc = include_str!("README.md")]

pub use crate::uuid_timestamp::Zone;
use crate::{Error, Result};
use croner::Cron;
use jiff::{
    Timestamp, ZonedDateTime,
    civil::{Date, Time, Weekday},
};
use std::collections::BTreeSet;
use std::str::FromStr;

#[derive(Clone, Debug)]
pub enum Repeat {
    /// Only the minute of the supplied time is used.
    Hourly,
    Daily,
    Weekly(Vec<Weekday>),
    Monthly(u8),
    /// Cron uses the month and day, repeating in every applicable year.
    Yearly(Date),
}

#[derive(Debug)]
pub struct Schedule {
    expression: String,
    cron: Cron,
    zone: Zone,
}

impl Schedule {
    /// Parse a five-field expression in its scheduler's fixed time zone.
    pub fn parse(expression: &str, zone: Zone) -> Result<Self> {
        if expression.len() > 512 || expression.split_whitespace().count() != 5 {
            return Err(Error::invalid("expected minute hour day month weekday"));
        }
        let cron = Cron::from_str(expression)
            .map_err(|error| Error::invalid(format!("invalid cron: {error}")))?;
        Ok(Self {
            expression: expression.trim().to_owned(),
            cron,
            zone,
        })
    }

    pub fn build(repeat: Repeat, time: Time, zone: Zone) -> Result<Self> {
        if time.second() != 0 || time.subsec_nanosecond() != 0 {
            return Err(Error::invalid("five-field cron requires minute precision"));
        }
        let minute = time.minute();
        let hour = time.hour();
        let expression = match repeat {
            Repeat::Hourly => format!("{minute} * * * *"),
            Repeat::Daily => format!("{minute} {hour} * * *"),
            Repeat::Weekly(days) => {
                let unique: BTreeSet<_> =
                    days.iter().map(|day| day.to_sunday_zero_offset()).collect();
                let weekdays = match unique.len() {
                    0 => return Err(Error::invalid("select a weekday")),
                    7 => "*".to_owned(),
                    _ => unique
                        .iter()
                        .map(i8::to_string)
                        .collect::<Vec<_>>()
                        .join(","),
                };
                format!("{minute} {hour} * * {weekdays}")
            }
            Repeat::Monthly(day) if (1..=31).contains(&day) => format!("{minute} {hour} {day} * *"),
            Repeat::Monthly(_) => return Err(Error::invalid("day must be between 1 and 31")),
            Repeat::Yearly(date) => format!("{minute} {hour} {} {} *", date.day(), date.month()),
        };
        Self::parse(&expression, zone)
    }

    pub fn expression(&self) -> &str {
        &self.expression
    }

    pub fn describe(&self) -> String {
        self.cron.describe()
    }

    /// Return local wall-clock times strictly after the given UTC instant.
    pub fn next(&self, after: Timestamp, count: usize) -> Result<Vec<ZonedDateTime>> {
        if !(1..=1000).contains(&count) {
            return Err(Error::invalid("preview between 1 and 1000 runs"));
        }
        let start = after.to_zoned_datetime(self.zone.time_zone());
        let mut times = Vec::with_capacity(count);
        for _ in 0..count {
            let cursor = times.last().unwrap_or(&start);
            let next = self
                .cron
                .find_next_occurrence(cursor, false)
                .map_err(|e| Error::invalid(format!("no matching date: {e}")))?;
            times.push(next);
        }
        Ok(times)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn leap_day_month_end_and_sunday() {
        let now = "2026-01-31T00:00:00Z".parse().unwrap();
        let date = date(2028, 2, 29);
        let yearly = Schedule::build(Repeat::Yearly(date), Time::MIN, Zone::Utc).unwrap();
        assert_eq!(yearly.expression(), "0 0 29 2 *");
        assert_eq!(yearly.next(now, 2).unwrap()[1].year(), 2032);
        let monthly = Schedule::build(Repeat::Monthly(31), Time::MIN, Zone::Utc).unwrap();
        assert_eq!(monthly.next(now, 1).unwrap()[0].month(), 3);
        let sunday = Schedule::parse("*/15 0-3 * * SUN", Zone::Utc).unwrap();
        assert_eq!(sunday.next(now, 1).unwrap()[0].weekday(), Weekday::Sunday);
        assert!(!sunday.describe().is_empty());
    }

    #[test]
    fn day_fields_are_alternatives_and_invalid_dates_do_not_match() {
        let now = "2026-02-01T00:00:00Z".parse().unwrap();
        let s = Schedule::parse("0 0 3 * MON", Zone::Utc).unwrap();
        let times = s.next(now, 2).unwrap();
        assert_eq!((times[0].day(), times[1].day()), (2, 3));
        assert!(
            Schedule::parse("0 0 31 2 *", Zone::Utc)
                .and_then(|s| s.next(now, 1))
                .is_err()
        );
        assert!(Schedule::parse("60 * * * *", Zone::Utc).is_err());
        assert!(Schedule::parse("0 0 10 * * *", Zone::Utc).is_err());
        assert!(Schedule::build(Repeat::Weekly(vec![]), Time::MIN, Zone::Utc).is_err());
    }
}
