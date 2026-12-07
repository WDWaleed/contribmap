//! The only place that reads the real date.
//!
//! Everything that needs "today" or "now" takes a [`Clock`], so tests can pin it
//! and a report can be reproduced from a past date (§6.1). `Utc::now` and
//! `Local::now` appear nowhere else in the workspace.

use chrono::{DateTime, Local, NaiveDate, Utc};

/// Supplies the current date, and the instant it was read.
pub trait Clock: std::fmt::Debug + Send + Sync {
    /// The date the tool should treat as today, in the user's own zone.
    fn today(&self) -> NaiveDate;

    /// The instant to stamp a fetch with.
    ///
    /// Separate from [`Clock::today`] because they answer different questions:
    /// "which day is it for the user" is local, "when did this arrive" is UTC.
    fn now(&self) -> DateTime<Utc>;
}

/// Reads the machine clock. The default in every non-test path.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn today(&self) -> NaiveDate {
        Local::now().date_naive()
    }

    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

/// A clock pinned to one date, for `--today` and for tests.
#[derive(Debug, Clone, Copy)]
pub struct FixedClock {
    today: NaiveDate,
    now: DateTime<Utc>,
}

impl FixedClock {
    /// Pins the clock to `today`, with the instant at midnight UTC that day.
    #[must_use]
    pub fn new(today: NaiveDate) -> Self {
        let now = today
            .and_hms_opt(0, 0, 0)
            .expect("midnight exists on every day")
            .and_utc();
        FixedClock { today, now }
    }

    /// Pins the clock to `today` and a particular instant.
    #[must_use]
    pub fn at(today: NaiveDate, now: DateTime<Utc>) -> Self {
        FixedClock { today, now }
    }
}

impl Clock for FixedClock {
    fn today(&self) -> NaiveDate {
        self.today
    }

    fn now(&self) -> DateTime<Utc> {
        self.now
    }
}

/// Returns the pinned clock when a date was given, the system clock otherwise.
#[must_use]
pub fn resolve(today: Option<NaiveDate>) -> Box<dyn Clock> {
    match today {
        Some(date) => Box::new(FixedClock::new(date)),
        None => Box::new(SystemClock),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_clock_returns_the_date_it_was_given() {
        let date = NaiveDate::from_ymd_opt(2027, 3, 30).expect("valid date");
        assert_eq!(FixedClock::new(date).today(), date);
    }

    #[test]
    fn fixed_clock_stamps_midnight_unless_told_otherwise() {
        let date = NaiveDate::from_ymd_opt(2027, 3, 30).expect("valid date");
        let clock = FixedClock::new(date);

        assert_eq!(clock.now().to_string(), "2027-03-30 00:00:00 UTC");

        let later = DateTime::parse_from_rfc3339("2027-03-30T09:15:00Z")
            .expect("a timestamp")
            .to_utc();
        assert_eq!(FixedClock::at(date, later).now(), later);
    }

    #[test]
    fn resolve_prefers_the_pinned_date() {
        let date = NaiveDate::from_ymd_opt(2027, 1, 3).expect("valid date");
        assert_eq!(resolve(Some(date)).today(), date);
    }
}
