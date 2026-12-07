//! The year grid and the calendar model (D10, §7).
//!
//! Two grids exist and they must agree. GitHub returns the weeks it wants to
//! return; when the tool has to draw a day GitHub did not send — a future day, or
//! a run with `source = "local"` — it falls back to [`YearGrid`]. D10 fixes that
//! fallback: Sunday-first rows, column 0 is the week containing 1 January, cells
//! before 1 January are blank, at most 53 columns.
//!
//! The consequence the plan warns about: 2027 starts on a Friday, so column 0
//! holds only 1 and 2 January and the plan's text begins in **column 1**, not
//! column 0.

use std::collections::BTreeMap;

use chrono::{Datelike, Duration, NaiveDate, Weekday};

/// GitHub's level for a day.
///
/// Stored exactly as returned. Nothing here maps a level to a colour: the actual
/// colour is GitHub's, and projections have their own palette (D12).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum GhLevel {
    /// No contributions.
    None,
    /// Lowest level above none.
    FirstQuartile,
    /// Second level.
    SecondQuartile,
    /// Third level.
    ThirdQuartile,
    /// Highest level.
    FourthQuartile,
}

impl GhLevel {
    /// Parses the value GitHub returns.
    ///
    /// `None` for anything else — the caller turns that into a
    /// [`crate::github::GithubError::SchemaMismatch`] rather than guessing, so a
    /// new level cannot be silently drawn as `NONE`.
    #[must_use]
    pub fn from_api(text: &str) -> Option<Self> {
        match text {
            "NONE" => Some(GhLevel::None),
            "FIRST_QUARTILE" => Some(GhLevel::FirstQuartile),
            "SECOND_QUARTILE" => Some(GhLevel::SecondQuartile),
            "THIRD_QUARTILE" => Some(GhLevel::ThirdQuartile),
            "FOURTH_QUARTILE" => Some(GhLevel::FourthQuartile),
            _ => None,
        }
    }

    /// The spelling GitHub uses.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            GhLevel::None => "NONE",
            GhLevel::FirstQuartile => "FIRST_QUARTILE",
            GhLevel::SecondQuartile => "SECOND_QUARTILE",
            GhLevel::ThirdQuartile => "THIRD_QUARTILE",
            GhLevel::FourthQuartile => "FOURTH_QUARTILE",
        }
    }

    /// The level as 0–4, for comparisons and for the terminal.
    #[must_use]
    pub fn value(self) -> u8 {
        match self {
            GhLevel::None => 0,
            GhLevel::FirstQuartile => 1,
            GhLevel::SecondQuartile => 2,
            GhLevel::ThirdQuartile => 3,
            GhLevel::FourthQuartile => 4,
        }
    }
}

/// One day, as GitHub reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContributionDay {
    /// The date.
    pub date: NaiveDate,
    /// Sunday = 0, as GitHub numbers it.
    pub weekday: u8,
    /// Contributions of every counted type.
    pub count: u32,
    /// GitHub's level.
    pub level: GhLevel,
    /// GitHub's colour for the level, verbatim.
    pub color: String,
}

/// A year's calendar, exactly as it came back.
#[derive(Debug, Clone)]
pub struct ActualCalendar {
    /// Who the calendar belongs to.
    pub viewer: crate::github::Viewer,
    /// The first day requested.
    pub from: NaiveDate,
    /// The last day requested.
    pub to: NaiveDate,
    /// The week structure GitHub returned, as dates.
    ///
    /// Kept because D10 lays actual days out from it rather than from the
    /// fallback. Empty when the year had to be fetched in more than one window,
    /// since the windows' partial weeks cannot be spliced without inventing a
    /// shape GitHub did not send; [`ActualCalendar::days`] is complete either
    /// way, and the fallback grid then decides the layout.
    pub weeks: Vec<Vec<NaiveDate>>,
    /// Every day, by date.
    pub days: BTreeMap<NaiveDate, ContributionDay>,
    /// `totalContributions` for the window.
    pub total: u32,
    /// When the data was fetched.
    pub fetched_at: chrono::DateTime<chrono::Utc>,
    /// Whether the data came from a cache past its lifetime (M1.5).
    pub stale: bool,
    /// The scopes GitHub reported, when it reported any.
    pub scopes: Vec<String>,
}

impl ActualCalendar {
    /// The day, if the calendar covers it.
    #[must_use]
    pub fn day(&self, date: NaiveDate) -> Option<&ContributionDay> {
        self.days.get(&date)
    }
}

/// The fallback grid for a year (D10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YearGrid {
    year: i32,
    first: NaiveDate,
    last: NaiveDate,
    start: NaiveDate,
    columns: usize,
}

impl YearGrid {
    /// Builds the grid for `year`.
    ///
    /// # Panics
    ///
    /// Panics when `year` is not a representable calendar year. The year comes
    /// from validated configuration, so this is a programming error rather than
    /// user input.
    #[must_use]
    pub fn new(year: i32) -> Self {
        let first = NaiveDate::from_ymd_opt(year, 1, 1).expect("a representable year");
        let last = NaiveDate::from_ymd_opt(year, 12, 31).expect("a representable year");
        let start = first_sunday(year) - Duration::days(7);
        let span = (last - start).num_days();
        let columns = usize::try_from(span.div_euclid(7) + 1).expect("a small number of columns");

        YearGrid {
            year,
            first,
            last,
            start,
            columns,
        }
    }

    /// The year.
    #[must_use]
    pub fn year(&self) -> i32 {
        self.year
    }

    /// 1 January.
    #[must_use]
    pub fn first(&self) -> NaiveDate {
        self.first
    }

    /// 31 December.
    #[must_use]
    pub fn last(&self) -> NaiveDate {
        self.last
    }

    /// The Sunday that opens column 0 — on or before 1 January.
    #[must_use]
    pub fn start(&self) -> NaiveDate {
        self.start
    }

    /// How many columns the year needs.
    #[must_use]
    pub fn columns(&self) -> usize {
        self.columns
    }

    /// Where `date` sits.
    ///
    /// # Panics
    ///
    /// Panics when `date` is not in this grid's year.
    #[must_use]
    pub fn cell(&self, date: NaiveDate) -> (usize, usize) {
        assert!(
            date >= self.first && date <= self.last,
            "{date} is not in {}",
            self.year
        );
        let offset = (date - self.start).num_days();
        let offset = usize::try_from(offset).expect("a positive offset inside the grid");
        (offset / 7, offset % 7)
    }

    /// The date at a cell, if the cell holds one.
    ///
    /// Cells before 1 January and after 31 December are blank, which is `None`.
    #[must_use]
    pub fn date(&self, column: usize, row: usize) -> Option<NaiveDate> {
        if column >= self.columns || row >= 7 {
            return None;
        }
        let offset = i64::try_from(column)
            .ok()?
            .checked_mul(7)?
            .checked_add(i64::try_from(row).ok()?)?;
        let date = self.start.checked_add_signed(Duration::days(offset))?;
        (date >= self.first && date <= self.last).then_some(date)
    }

    /// The column each month starts in, for month labels.
    #[must_use]
    pub fn month_label_columns(&self) -> Vec<(u32, usize)> {
        (1..=12)
            .filter_map(|month| {
                let first = NaiveDate::from_ymd_opt(self.year, month, 1)?;
                Some((month, self.cell(first).0))
            })
            .collect()
    }
}

/// The first Sunday on or after 1 January of `year`.
///
/// This is where the plan's text begins (2027-01-03), which is why the text sits
/// in column 1 rather than column 0 (D10).
///
/// # Panics
///
/// Panics when `year` is not representable.
#[must_use]
pub fn first_sunday(year: i32) -> NaiveDate {
    let mut date = NaiveDate::from_ymd_opt(year, 1, 1).expect("a representable year");
    while date.weekday() != Weekday::Sun {
        date += Duration::days(1);
    }
    date
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).expect("a valid date")
    }

    #[test]
    fn the_plan_starts_in_column_one_not_column_zero() {
        let grid = YearGrid::new(2027);

        assert_eq!(grid.cell(date(2027, 1, 1)), (0, 5), "1 January is a Friday");
        assert_eq!(
            grid.cell(date(2027, 1, 2)),
            (0, 6),
            "2 January is a Saturday"
        );
        assert_eq!(
            grid.cell(date(2027, 1, 3)),
            (1, 0),
            "3 January is the first Sunday"
        );
    }

    #[test]
    fn a_year_needs_as_many_columns_as_it_actually_spans() {
        assert_eq!(YearGrid::new(2026).columns(), 53);
        assert_eq!(YearGrid::new(2027).columns(), 53);

        // 2028 is a leap year that starts on a Saturday: column 0 holds only
        // 1 January, so the remaining 365 days need 53 more columns. D10 said
        // "≤ 53" until this test measured 54; the plan was corrected rather than
        // the test (see `docs/decisions.md`).
        assert_eq!(YearGrid::new(2028).columns(), 54);
    }

    #[test]
    fn the_last_day_sits_in_the_last_column() {
        let grid = YearGrid::new(2027);
        let (column, row) = grid.cell(date(2027, 12, 31));

        assert_eq!(column, grid.columns() - 1);
        assert_eq!(row, 5, "31 December 2027 is a Friday");
    }

    #[test]
    fn column_zero_holds_only_the_days_before_the_first_sunday() {
        let grid = YearGrid::new(2027);

        assert_eq!(grid.start(), date(2026, 12, 27));
        assert_eq!(grid.date(0, 0), None, "27 December is not in 2027");
        assert_eq!(grid.date(0, 4), None);
        assert_eq!(grid.date(0, 5), Some(date(2027, 1, 1)));
        assert_eq!(grid.date(0, 6), Some(date(2027, 1, 2)));
    }

    #[test]
    fn a_leap_day_exists_and_sits_where_it_should() {
        let grid = YearGrid::new(2028);
        let leap = date(2028, 2, 29);

        let (column, row) = grid.cell(leap);
        assert_eq!(grid.date(column, row), Some(leap));
        assert_eq!(leap.weekday(), Weekday::Tue);
        assert_eq!(row, 2);
    }

    #[test]
    fn every_day_round_trips_through_its_cell() {
        for year in [2026, 2027, 2028] {
            let grid = YearGrid::new(year);
            let mut day = grid.first();
            while day <= grid.last() {
                let (column, row) = grid.cell(day);
                assert_eq!(grid.date(column, row), Some(day), "{day}");
                assert!(column < grid.columns());
                day += Duration::days(1);
            }
        }
    }

    #[test]
    fn the_grid_agrees_with_an_independent_computation() {
        for year in 2024..=2030 {
            let grid = YearGrid::new(year);

            // Independent: count the Sundays from the Sunday before 1 January to
            // 31 December, which is the number of week starts the year needs.
            let first = date(year, 1, 1);
            let last = date(year, 12, 31);
            let mut sunday =
                first - Duration::days(i64::from(first.weekday().num_days_from_sunday()));
            let mut columns = 0;
            while sunday <= last {
                columns += 1;
                sunday += Duration::days(7);
            }

            assert_eq!(grid.columns(), columns, "{year}");
            assert_eq!(grid.start().weekday(), Weekday::Sun, "{year}");
            assert!(grid.start() <= first, "{year}");
            assert!(first - grid.start() < Duration::days(7), "{year}");
        }
    }

    #[test]
    fn month_labels_sit_in_the_column_of_the_first() {
        let grid = YearGrid::new(2027);
        let labels = grid.month_label_columns();

        assert_eq!(labels.len(), 12);
        assert_eq!(labels[0], (1, 0), "January starts in column 0");
        for (month, column) in &labels {
            let first = date(2027, *month, 1);
            assert_eq!(grid.cell(first).0, *column);
        }
    }

    #[test]
    fn cells_outside_the_grid_are_blank() {
        let grid = YearGrid::new(2027);

        assert_eq!(grid.date(grid.columns(), 0), None);
        assert_eq!(grid.date(0, 7), None);
        assert_eq!(grid.date(usize::MAX, 0), None);
    }

    #[test]
    fn levels_parse_only_what_github_returns() {
        assert_eq!(GhLevel::from_api("NONE"), Some(GhLevel::None));
        assert_eq!(
            GhLevel::from_api("FOURTH_QUARTILE"),
            Some(GhLevel::FourthQuartile)
        );
        assert_eq!(GhLevel::from_api("none"), None, "the spelling is exact");
        assert_eq!(GhLevel::from_api("FIFTH_QUARTILE"), None);
        assert_eq!(GhLevel::None.value(), 0);
        assert_eq!(GhLevel::FourthQuartile.value(), 4);
        assert_eq!(GhLevel::ThirdQuartile.as_str(), "THIRD_QUARTILE");
    }
}
