//! The plan (D13, Appendix A).
//!
//! Two file formats, both the user's own: a CSV of dated rows with a glyph or a
//! background level, and a plain list of text days. Neither is trusted: a date
//! outside the plan year, a weekday that disagrees with its date, a duplicate or
//! an impossible background level is an error that names the file, the line and
//! the reason.
//!
//! The text target never comes from the file (D13). It is the number of
//! contributions the user wants on each text day, and it lives in the
//! configuration because it is a runtime setting, not a property of the chart.

use std::collections::BTreeMap;
use std::path::Path;

use chrono::{Datelike, NaiveDate, Weekday};

/// What a day is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// A text day, drawn with this glyph.
    Text {
        /// The character the day contributes to the picture.
        glyph: char,
    },
    /// A background day: part of the picture's background, with a planned level.
    Background {
        /// The level the background should sit at, 1–3.
        planned_level: u8,
    },
    /// A day the plan says nothing about.
    Unplanned,
}

impl Role {
    /// Whether this is a text day.
    #[must_use]
    pub fn is_text(self) -> bool {
        matches!(self, Role::Text { .. })
    }

    /// Whether this is a background day.
    #[must_use]
    pub fn is_background(self) -> bool {
        matches!(self, Role::Background { .. })
    }

    /// The glyph, when there is one.
    #[must_use]
    pub fn glyph(self) -> Option<char> {
        match self {
            Role::Text { glyph } => Some(glyph),
            _ => None,
        }
    }
}

/// A loaded plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// The year the plan is for.
    pub year: i32,
    /// The days the plan says something about.
    pub days: BTreeMap<NaiveDate, Role>,
    /// Contributions wanted on each text day (D13).
    pub target: u32,
}

impl Plan {
    /// What the plan says about a day.
    #[must_use]
    pub fn role(&self, date: NaiveDate) -> Role {
        self.days.get(&date).copied().unwrap_or(Role::Unplanned)
    }

    /// How many text days the plan has.
    #[must_use]
    pub fn text_days(&self) -> usize {
        self.days.values().filter(|role| role.is_text()).count()
    }

    /// How many background days the plan has.
    #[must_use]
    pub fn background_days(&self) -> usize {
        self.days
            .values()
            .filter(|role| role.is_background())
            .count()
    }

    /// The text days, in date order.
    pub fn text_days_iter(&self) -> impl Iterator<Item = (NaiveDate, char)> + '_ {
        self.days
            .iter()
            .filter_map(|(date, role)| role.glyph().map(|glyph| (*date, glyph)))
    }
}

/// Why a plan could not be read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PlanError {
    /// A line is wrong.
    #[error("{file}:{line}: {reason}")]
    Line {
        /// The file the line came from.
        file: String,
        /// The line number, counting from 1.
        line: usize,
        /// What is wrong with it.
        reason: String,
    },
    /// The file as a whole is wrong.
    #[error("{file}: {reason}")]
    File {
        /// The file.
        file: String,
        /// What is wrong with it.
        reason: String,
    },
}

/// Reads a plan from `path`, choosing the importer by extension.
///
/// # Errors
///
/// [`PlanError`] when the file cannot be read or does not parse.
pub fn load(path: &Path, year: i32, target: u32) -> Result<Plan, PlanError> {
    let file = path.display().to_string();
    let text = std::fs::read_to_string(path).map_err(|error| PlanError::File {
        file: file.clone(),
        reason: error.to_string(),
    })?;

    match path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("csv") => from_csv(&file, &text, year, target),
        Some("txt") => from_day_list(&file, &text, year, target),
        _ => Err(PlanError::File {
            file,
            reason: "the plan must be a .csv or a .txt file".to_string(),
        }),
    }
}

/// Reads the CSV form (A.1).
///
/// `date,weekday,type,level,commits`, where `type` is `text <glyph>` or
/// `background`. The `commits` column is informational and ignored, and so is the
/// `level` of a text row: the target comes from the configuration (D13).
///
/// # Errors
///
/// [`PlanError`] naming the file, the line and the reason.
pub fn from_csv(file: &str, text: &str, year: i32, target: u32) -> Result<Plan, PlanError> {
    let mut plan = Plan {
        year,
        days: BTreeMap::new(),
        target,
    };
    let mut seen_header = false;

    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if !seen_header {
            seen_header = true;
            if line
                .split(',')
                .next()
                .is_some_and(|first| first.trim().eq_ignore_ascii_case("date"))
            {
                continue;
            }
        }

        let fields: Vec<&str> = line.split(',').map(str::trim).collect();
        if fields.len() < 4 {
            return Err(line_error(
                file,
                number,
                "expected date,weekday,type,level,commits",
            ));
        }

        let date = parse_date(file, number, fields[0], year)?;
        check_weekday(file, number, fields[1], date)?;

        let role = match fields[2] {
            kind if kind.eq_ignore_ascii_case("background") => {
                let level = fields[3].parse::<u8>().map_err(|_| {
                    line_error(
                        file,
                        number,
                        &format!("background level {:?} is not a number", fields[3]),
                    )
                })?;
                if !(1..=3).contains(&level) {
                    return Err(line_error(
                        file,
                        number,
                        &format!("background level {level} is outside 1–3"),
                    ));
                }
                Role::Background {
                    planned_level: level,
                }
            }
            kind if kind.to_ascii_lowercase().starts_with("text") => {
                let glyph = kind
                    .split_whitespace()
                    .nth(1)
                    .and_then(|glyph| {
                        let mut characters = glyph.chars();
                        match (characters.next(), characters.next()) {
                            (Some(glyph), None) => Some(glyph),
                            _ => None,
                        }
                    })
                    .ok_or_else(|| {
                        line_error(
                            file,
                            number,
                            "a text day needs exactly one glyph, as in `text T`",
                        )
                    })?;
                Role::Text { glyph }
            }
            other => {
                return Err(line_error(
                    file,
                    number,
                    &format!("type {other:?} is neither `text <glyph>` nor `background`"),
                ))
            }
        };

        if plan.days.insert(date, role).is_some() {
            return Err(line_error(
                file,
                number,
                &format!("{date} appears more than once"),
            ));
        }
    }

    finish(file, plan)
}

/// Reads the day-list form (A.2).
///
/// `date  weekday  glyph`, with `#` comments. Every listed day is a text day.
///
/// # Errors
///
/// [`PlanError`] naming the file, the line and the reason.
pub fn from_day_list(file: &str, text: &str, year: i32, target: u32) -> Result<Plan, PlanError> {
    let mut plan = Plan {
        year,
        days: BTreeMap::new(),
        target,
    };

    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let mut parts = line.split_whitespace();
        let (Some(date_text), Some(weekday_text), Some(glyph_text)) =
            (parts.next(), parts.next(), parts.next())
        else {
            return Err(line_error(
                file,
                number,
                "expected a date, a weekday and a glyph",
            ));
        };

        let date = parse_date(file, number, date_text, year)?;
        check_weekday(file, number, weekday_text, date)?;

        let mut characters = glyph_text.chars();
        let glyph = match (characters.next(), characters.next()) {
            (Some(glyph), None) => glyph,
            _ => {
                return Err(line_error(
                    file,
                    number,
                    "the glyph must be exactly one character",
                ))
            }
        };

        if plan.days.insert(date, Role::Text { glyph }).is_some() {
            return Err(line_error(
                file,
                number,
                &format!("{date} appears more than once"),
            ));
        }
    }

    finish(file, plan)
}

fn finish(file: &str, plan: Plan) -> Result<Plan, PlanError> {
    if plan.text_days() == 0 {
        return Err(PlanError::File {
            file: file.to_string(),
            reason: "the plan has no text days".to_string(),
        });
    }
    Ok(plan)
}

fn parse_date(file: &str, line: usize, text: &str, year: i32) -> Result<NaiveDate, PlanError> {
    let date = NaiveDate::parse_from_str(text, "%Y-%m-%d")
        .map_err(|_| line_error(file, line, &format!("{text:?} is not a date as YYYY-MM-DD")))?;

    if date.year() != year {
        return Err(line_error(
            file,
            line,
            &format!("{date} is not in the plan year {year}"),
        ));
    }
    Ok(date)
}

fn check_weekday(file: &str, line: usize, text: &str, date: NaiveDate) -> Result<(), PlanError> {
    let stated = parse_weekday(text).ok_or_else(|| {
        line_error(
            file,
            line,
            &format!("{text:?} is not a weekday such as Sun or Mon"),
        )
    })?;

    if stated != date.weekday() {
        return Err(line_error(
            file,
            line,
            &format!("{date} is a {}, not a {text}", weekday_name(date.weekday())),
        ));
    }
    Ok(())
}

fn parse_weekday(text: &str) -> Option<Weekday> {
    match text.to_ascii_lowercase().as_str() {
        "sun" | "sunday" => Some(Weekday::Sun),
        "mon" | "monday" => Some(Weekday::Mon),
        "tue" | "tuesday" => Some(Weekday::Tue),
        "wed" | "wednesday" => Some(Weekday::Wed),
        "thu" | "thursday" => Some(Weekday::Thu),
        "fri" | "friday" => Some(Weekday::Fri),
        "sat" | "saturday" => Some(Weekday::Sat),
        _ => None,
    }
}

fn weekday_name(weekday: Weekday) -> &'static str {
    match weekday {
        Weekday::Sun => "Sunday",
        Weekday::Mon => "Monday",
        Weekday::Tue => "Tuesday",
        Weekday::Wed => "Wednesday",
        Weekday::Thu => "Thursday",
        Weekday::Fri => "Friday",
        Weekday::Sat => "Saturday",
    }
}

fn line_error(file: &str, line: usize, reason: &str) -> PlanError {
    PlanError::Line {
        file: file.to_string(),
        line,
        reason: reason.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CSV: &str = "\
date,weekday,type,level,commits
2027-01-03,Sun,text T,4,12
2027-01-17,Sun,background,2,4-6
2027-01-24,Sun,text X,4,12
";

    const DAY_LIST: &str = "\
# the plan's text days
2027-01-03  Sun  T
2027-01-10  Sun  X

# a second block
2027-01-17  Sun  T
";

    #[test]
    fn the_csv_form_is_read_as_written() {
        let plan = from_csv("plan.csv", CSV, 2027, 12).expect("a plan");

        assert_eq!(plan.year, 2027);
        assert_eq!(plan.target, 12, "the target is the configured one");
        assert_eq!(plan.text_days(), 2);
        assert_eq!(plan.background_days(), 1);
        assert_eq!(
            plan.role(NaiveDate::from_ymd_opt(2027, 1, 3).expect("a date")),
            Role::Text { glyph: 'T' }
        );
        assert_eq!(
            plan.role(NaiveDate::from_ymd_opt(2027, 1, 17).expect("a date")),
            Role::Background { planned_level: 2 }
        );
        assert_eq!(
            plan.role(NaiveDate::from_ymd_opt(2027, 1, 4).expect("a date")),
            Role::Unplanned
        );
    }

    #[test]
    fn the_day_list_form_is_read_as_written() {
        let plan = from_day_list("days.txt", DAY_LIST, 2027, 7).expect("a plan");

        assert_eq!(plan.text_days(), 3);
        assert_eq!(plan.background_days(), 0);
        assert_eq!(
            plan.text_days_iter().collect::<Vec<_>>(),
            vec![
                (NaiveDate::from_ymd_opt(2027, 1, 3).expect("a date"), 'T'),
                (NaiveDate::from_ymd_opt(2027, 1, 10).expect("a date"), 'X'),
                (NaiveDate::from_ymd_opt(2027, 1, 17).expect("a date"), 'T'),
            ]
        );
    }

    #[test]
    fn a_header_row_is_not_a_day() {
        let text = "Date,Weekday,Type,Level,Commits\n2027-01-03,Sun,text T,4,12\n";

        let plan = from_csv("plan.csv", text, 2027, 12).expect("a plan");

        assert_eq!(plan.text_days(), 1);
    }

    #[test]
    fn a_date_outside_the_year_is_refused_by_line() {
        let text = "2028-01-02,Sun,text T,4,12\n";

        let error = from_csv("plan.csv", text, 2027, 12).expect_err("the wrong year");

        assert_eq!(
            error,
            PlanError::Line {
                file: "plan.csv".to_string(),
                line: 1,
                reason: "2028-01-02 is not in the plan year 2027".to_string(),
            }
        );
    }

    #[test]
    fn a_weekday_that_disagrees_with_its_date_is_refused() {
        // 2027-01-03 is a Sunday.
        let text = "2027-01-03,Mon,text T,4,12\n";

        let error = from_csv("plan.csv", text, 2027, 12).expect_err("the wrong weekday");

        assert!(
            matches!(error, PlanError::Line { ref reason, .. } if reason.contains("is a Sunday, not a Mon")),
            "{error}"
        );
    }

    #[test]
    fn a_duplicate_date_is_refused() {
        let text = "2027-01-03,Sun,text T,4,12\n2027-01-03,Sun,text X,4,12\n";

        let error = from_csv("plan.csv", text, 2027, 12).expect_err("a duplicate");

        assert!(
            matches!(error, PlanError::Line { line: 2, ref reason, .. } if reason.contains("more than once")),
            "{error}"
        );
    }

    #[test]
    fn a_background_level_outside_one_to_three_is_refused() {
        for level in ["0", "4"] {
            let text = format!("2027-01-03,Sun,background,{level},4\n");

            let error = from_csv("plan.csv", &text, 2027, 12).expect_err("a bad level");

            assert!(
                matches!(error, PlanError::Line { ref reason, .. } if reason.contains("outside 1–3")),
                "{error}"
            );
        }
    }

    #[test]
    fn a_text_row_needs_exactly_one_glyph() {
        for kind in ["text", "text TX"] {
            let text = format!("2027-01-03,Sun,{kind},4,12\n");

            let error = from_csv("plan.csv", &text, 2027, 12).expect_err("a bad glyph");

            assert!(
                matches!(error, PlanError::Line { ref reason, .. } if reason.contains("exactly one glyph")),
                "{error}"
            );
        }
    }

    #[test]
    fn an_unknown_type_is_refused_by_name() {
        let text = "2027-01-03,Sun,foreground,4,12\n";

        let error = from_csv("plan.csv", text, 2027, 12).expect_err("an unknown type");

        assert!(
            matches!(error, PlanError::Line { ref reason, .. } if reason.contains("foreground")),
            "{error}"
        );
    }

    #[test]
    fn a_short_row_says_what_a_row_looks_like() {
        let text = "2027-01-03,Sun\n";

        let error = from_csv("plan.csv", text, 2027, 12).expect_err("a short row");

        assert!(
            matches!(error, PlanError::Line { ref reason, .. } if reason.contains("date,weekday,type,level,commits")),
            "{error}"
        );
    }

    #[test]
    fn a_plan_with_no_text_days_is_refused() {
        let text = "2027-01-03,Sun,background,2,4\n";

        let error = from_csv("plan.csv", text, 2027, 12).expect_err("nothing to draw");

        assert!(matches!(error, PlanError::File { .. }), "{error}");
    }

    #[test]
    fn comments_and_blank_lines_are_ignored_in_both_forms() {
        let csv = "# a note\n\n2027-01-03,Sun,text T,4,12\n\n";
        let list = "# a note\n\n2027-01-03  Sun  T\n\n";

        assert_eq!(
            from_csv("a.csv", csv, 2027, 12)
                .expect("a plan")
                .text_days(),
            1
        );
        assert_eq!(
            from_day_list("a.txt", list, 2027, 7)
                .expect("a plan")
                .text_days(),
            1
        );
    }

    #[test]
    fn a_day_list_line_without_a_glyph_is_refused() {
        let text = "2027-01-03  Sun\n";

        let error = from_day_list("days.txt", text, 2027, 7).expect_err("a short line");

        assert!(
            matches!(error, PlanError::Line { ref reason, .. } if reason.contains("a date, a weekday and a glyph")),
            "{error}"
        );
    }

    #[test]
    fn loading_chooses_the_importer_by_extension() {
        let dir = tempfile::TempDir::new().expect("a directory");
        let csv = dir.path().join("plan.csv");
        std::fs::write(&csv, CSV).expect("a file");
        let txt = dir.path().join("days.txt");
        std::fs::write(&txt, DAY_LIST).expect("a file");
        let other = dir.path().join("plan.json");
        std::fs::write(&other, "{}").expect("a file");

        assert_eq!(load(&csv, 2027, 12).expect("a plan").text_days(), 2);
        assert_eq!(load(&txt, 2027, 7).expect("a plan").text_days(), 3);
        assert!(matches!(
            load(&other, 2027, 12).expect_err("an unknown format"),
            PlanError::File { .. }
        ));
    }
}

/// What one plan date still needs, and what it would take to overflow it.
///
/// The four measured numbers are kept apart on purpose: `actual` is GitHub's,
/// `unpushed` and `pending` are the clones', and the derived figures never
/// silently mix them. `certain` is what will count once the work on the default
/// branch is pushed; `projected` adds the branches, which may never merge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Budget {
    /// The date.
    pub date: NaiveDate,
    /// The glyph the plan draws there, when it is a text day.
    pub glyph: Option<char>,
    /// What the plan wants.
    pub target: u32,
    /// What GitHub counts, or `None` when there is no calendar.
    pub actual: Option<u32>,
    /// Commits on the default branch that are not on the remote.
    pub unpushed: u32,
    /// Commits reachable only from other branches.
    pub pending: u32,
}

impl Budget {
    /// What will certainly count once this work is pushed.
    #[must_use]
    pub fn certain(&self) -> Option<u32> {
        self.actual
            .map(|actual| actual.saturating_add(self.unpushed))
    }

    /// What would count if every branch were merged.
    #[must_use]
    pub fn projected(&self) -> Option<u32> {
        self.certain()
            .map(|certain| certain.saturating_add(self.pending))
    }

    /// How many more can safely be generated. Negative when already over.
    #[must_use]
    pub fn remaining(&self) -> Option<i64> {
        self.certain()
            .map(|certain| i64::from(self.target) - i64::from(certain))
    }

    /// The remainder if the branches were merged too.
    #[must_use]
    pub fn remaining_if_merged(&self) -> Option<i64> {
        self.projected()
            .map(|projected| i64::from(self.target) - i64::from(projected))
    }

    /// Where the day stands, from `certain`.
    #[must_use]
    pub fn state(&self) -> BudgetState {
        match self.certain() {
            None => BudgetState::Unknown,
            Some(certain) if certain == self.target => BudgetState::Full,
            Some(certain) if certain < self.target => BudgetState::Short,
            Some(_) => BudgetState::Over,
        }
    }

    /// Whether the branches alone would overflow the day.
    #[must_use]
    pub fn at_risk(&self) -> bool {
        self.projected()
            .is_some_and(|projected| projected > self.target)
    }

    /// Whether anything is recorded for the day at all.
    #[must_use]
    pub fn has_activity(&self) -> bool {
        self.actual.unwrap_or(0) > 0 || self.unpushed > 0 || self.pending > 0
    }
}

/// Where a day stands against its target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BudgetState {
    /// No calendar, so nothing can be compared.
    Unknown,
    /// Exactly at the target.
    Full,
    /// Below the target.
    Short,
    /// Above the target.
    Over,
}

impl BudgetState {
    /// The name used in output.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            BudgetState::Unknown => "unknown",
            BudgetState::Full => "full",
            BudgetState::Short => "short",
            BudgetState::Over => "over",
        }
    }
}

/// The year in one line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BudgetSummary {
    /// How many text days the plan has.
    pub text_days: usize,
    /// How many are exactly at the target.
    pub full: usize,
    /// How many are below it.
    pub short: usize,
    /// How many are above it.
    pub over: usize,
    /// How many are short now but would overflow if their branches merged.
    pub at_risk: usize,
    /// Contributions still needed across every short day.
    pub remaining: i64,
    /// The first day, past or future, still owed contributions.
    pub first_owed: Option<NaiveDate>,
}

/// Totals over the text days of a set of budgets.
#[must_use]
pub fn summarise(budgets: &[Budget]) -> BudgetSummary {
    let mut summary = BudgetSummary::default();

    for budget in budgets {
        summary.text_days += 1;
        match budget.state() {
            BudgetState::Full => summary.full += 1,
            BudgetState::Over => summary.over += 1,
            BudgetState::Short => {
                summary.short += 1;
                summary.remaining += budget.remaining().unwrap_or(0).max(0);
                if summary.first_owed.is_none() {
                    summary.first_owed = Some(budget.date);
                }
            }
            BudgetState::Unknown => {}
        }
        // A day can be at risk while still full: twelve counted and seven on a
        // branch would overflow the moment it merged. Count it either way.
        if budget.at_risk() {
            summary.at_risk += 1;
        }
    }

    summary
}

#[cfg(test)]
mod budget_tests {
    use super::*;

    fn date(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2027, 3, day).expect("a date")
    }

    fn budget(day: u32, actual: Option<u32>, unpushed: u32, pending: u32) -> Budget {
        Budget {
            date: date(day),
            glyph: Some('T'),
            target: 12,
            actual,
            unpushed,
            pending,
        }
    }

    #[test]
    fn certain_is_what_the_push_will_count() {
        let day = budget(7, Some(10), 2, 5);
        assert_eq!(day.certain(), Some(12));
        assert_eq!(day.projected(), Some(17));
        assert_eq!(day.remaining(), Some(0));
        assert_eq!(day.remaining_if_merged(), Some(-5));
        assert_eq!(day.state(), BudgetState::Full);
        assert!(day.at_risk(), "the branches alone would overflow it");
    }

    #[test]
    fn a_day_without_a_calendar_compares_nothing() {
        let day = budget(7, None, 3, 0);
        assert_eq!(day.certain(), None);
        assert_eq!(day.remaining(), None);
        assert_eq!(day.state(), BudgetState::Unknown);
        assert!(!day.at_risk());
    }

    #[test]
    fn the_state_follows_certain_not_projected() {
        let short = budget(7, Some(5), 0, 9);
        assert_eq!(short.state(), BudgetState::Short);
        assert!(short.at_risk());

        let over = budget(8, Some(13), 0, 0);
        assert_eq!(over.state(), BudgetState::Over);
        assert_eq!(over.remaining(), Some(-1));
    }

    #[test]
    fn the_summary_picks_the_first_day_owed_and_totals_the_rest() {
        let budgets = vec![
            budget(1, Some(12), 0, 0),
            budget(2, Some(5), 0, 0),
            budget(3, Some(14), 0, 0),
            budget(4, Some(9), 0, 0),
            budget(5, None, 0, 0),
        ];
        let summary = summarise(&budgets);

        assert_eq!(summary.text_days, 5);
        assert_eq!(summary.full, 1);
        assert_eq!(summary.short, 2);
        assert_eq!(summary.over, 1);
        assert_eq!(summary.remaining, 7 + 3);
        assert_eq!(summary.first_owed, Some(date(2)));
    }

    #[test]
    fn nothing_is_owed_when_every_day_is_full() {
        let summary = summarise(&[budget(1, Some(12), 0, 0)]);
        assert_eq!(summary.first_owed, None);
        assert_eq!(summary.remaining, 0);
    }
}

/// What the plan file's header claims about itself.
///
/// The target lives in two places — `target_contributions` in the configuration
/// and the prose "N days, M commits each" at the top of the file — and only the
/// configuration is read. A header that says ten while the tool uses twelve is
/// the same drift as a stale annotation, in the one number the artwork depends
/// on, so it is worth checking rather than trusting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeaderClaim {
    /// How many days the header says the plan has.
    pub days: usize,
    /// How many commits it says each of them wants.
    pub per_day: u32,
    /// The total it states, when it states one.
    pub total: Option<u32>,
}

/// Reads the header claim from the text of a plan file, if it makes one.
#[must_use]
pub fn header_claim(text: &str) -> Option<HeaderClaim> {
    for line in text.lines() {
        let body = line.trim_start_matches('#').trim();
        if !body.contains("commits each") {
            continue;
        }

        let days = number_before(body, " days,")?;
        let per_day = number_before(body, " commits each")?;
        let total = body
            .find(" total)")
            .and_then(|_| number_before(body, " total)"))
            .and_then(|value| u32::try_from(value).ok());

        return Some(HeaderClaim {
            days,
            per_day: u32::try_from(per_day).ok()?,
            total,
        });
    }
    None
}

/// The integer immediately before `suffix`, if there is one.
fn number_before(body: &str, suffix: &str) -> Option<usize> {
    let end = body.find(suffix)?;
    let start = body[..end]
        .rfind(|character: char| !character.is_ascii_digit())
        .map_or(0, |index| index + 1);
    body[start..end].parse().ok()
}

#[cfg(test)]
mod header_tests {
    use super::*;

    #[test]
    fn the_header_of_the_real_file_is_read() {
        let text = "# THEO & CAS on the 2027 contribution chart: 135 days, 12 commits each (1620 total)\n\
                    # Chart column 0 = week starting Sunday 2027-01-03. Use 12:00 UTC on each date.\n\
                    2027-01-03  Sun  T\n";
        let claim = header_claim(text).expect("a claim");
        assert_eq!(
            claim,
            HeaderClaim {
                days: 135,
                per_day: 12,
                total: Some(1620)
            }
        );
    }

    #[test]
    fn a_header_without_numbers_makes_no_claim() {
        assert!(header_claim("# a plan\n2027-01-03  Sun  T\n").is_none());
    }
}

/// The plan is a file the user edits by hand, so it is the most likely input in
/// the tool to be malformed (M8.3). A panic here would be a crash on a typo; the
/// contract is a `PlanError` that names the file, the line and the reason.
#[cfg(test)]
mod properties {
    use super::*;

    use proptest::prelude::*;

    /// The weekday a date falls on, spelled the way the format wants.
    fn weekday_of(date: NaiveDate) -> &'static str {
        weekday_name(date.weekday())
    }

    proptest! {
    #[test]
    fn an_arbitrary_day_list_is_an_answer_not_a_panic(text in "[\\p{L}\\p{N} ,:;#\\-\\n]{0,400}") {
        let _ = from_day_list("plan.txt", &text, 2027, 12);
    }

    #[test]
    fn an_arbitrary_csv_is_an_answer_not_a_panic(text in "[\\p{L}\\p{N} ,:;#\\-\\n]{0,400}") {
        let _ = from_csv("plan.csv", &text, 2027, 12);
    }

    /// Whatever it accepts is inside the plan year: a date outside it is a
    /// configuration mistake the file must not be able to smuggle in.
    #[test]
    fn every_accepted_day_is_in_the_plan_year(
        days in prop::collection::vec(0u32..800, 1..20),
        glyph in "[A-Z]",
    ) {
        let start = NaiveDate::from_ymd_opt(2027, 1, 1).expect("a date");
        let mut text = String::new();
        for offset in &days {
            let date = start + chrono::Duration::days(i64::from(*offset));
            text.push_str(&format!("{date}  {}  {glyph}\n", weekday_of(date)));
        }

        // A duplicate date or a date past 31 December is a refusal, and that is
        // the right answer; what matters is that every accepted date is inside
        // the year.
        if let Ok(plan) = from_day_list("plan.txt", &text, 2027, 12) {
            for date in plan.days.keys() {
                prop_assert_eq!(date.year(), 2027, "{} slipped in", date);
            }
        }
    }

    /// A plan that parses keeps every date it was given, and only text days
    /// are counted as text days.
    #[test]
    fn a_generated_plan_reads_back_unchanged(days in prop::collection::vec(0u32..365, 1..12)) {
        let start = NaiveDate::from_ymd_opt(2027, 1, 1).expect("a date");
        let unique: std::collections::BTreeSet<u32> = days.into_iter().collect();
        let mut text = String::new();
        for offset in &unique {
            let date = start + chrono::Duration::days(i64::from(*offset));
            text.push_str(&format!("{date}  {}  T\n", weekday_of(date)));
        }

        let plan = from_day_list("plan.txt", &text, 2027, 12).expect("a generated plan");

        prop_assert_eq!(plan.text_days(), unique.len());
        prop_assert_eq!(plan.days.len(), unique.len());
    }

    /// A glyph is one character or the line is refused — never silently
    /// truncated to its first character.
    #[test]
    fn a_multi_character_glyph_is_refused(glyph in "[A-Z]{2,4}") {
        let text = format!("2027-01-03  Sun  {glyph}\n");

        prop_assert!(from_day_list("plan.txt", &text, 2027, 12).is_err());
    }
    }
}
