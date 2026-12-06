//! The only place that reads the real date.
//!
//! Everything that needs "today" takes a [`Clock`], so tests can pin it and a
//! report can be reproduced from a past date (§6.1). `Utc::now`/`Local::now`
//! appear nowhere else in the workspace.

use chrono::{Local, NaiveDate};

/// Supplies the current local date.
pub trait Clock: std::fmt::Debug + Send + Sync {
    /// The date the tool should treat as today, in the user's own zone.
    fn today(&self) -> NaiveDate;
}

/// Reads the machine clock. The default in every non-test path.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn today(&self) -> NaiveDate {
        Local::now().date_naive()
    }
}

/// A clock pinned to one date, for `--today` and for tests.
#[derive(Debug, Clone, Copy)]
pub struct FixedClock {
    today: NaiveDate,
}

impl FixedClock {
    /// Pins the clock to `today`.
    #[must_use]
    pub fn new(today: NaiveDate) -> Self {
        FixedClock { today }
    }
}

impl Clock for FixedClock {
    fn today(&self) -> NaiveDate {
        self.today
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
    fn resolve_prefers_the_pinned_date() {
        let date = NaiveDate::from_ymd_opt(2027, 1, 3).expect("valid date");
        assert_eq!(resolve(Some(date)).today(), date);
    }
}
