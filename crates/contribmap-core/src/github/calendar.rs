//! Fetching the contribution calendar (M1.3).
//!
//! One query per window. A calendar year always fits in one window — the
//! verified maximum span is 366 days (D21, measured 2026-12-07) and a year spans
//! at most 366 — but [`plan`] splits anyway, so a future milestone that asks for
//! more than a year does not have to reinvent it.
//!
//! Nothing is coerced: an unknown `contributionLevel`, a missing field or a
//! `weekday` that disagrees with its own date is a
//! [`GithubError::SchemaMismatch`] naming the field, because a silently wrong
//! calendar is worse than a loud failure.

use std::collections::BTreeMap;

use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use serde_json::{json, Value};

use crate::calendar::{ActualCalendar, ContributionDay, GhLevel, YearGrid};
use crate::github::cache::{cached_query, CacheOptions, Freshness, Key};
use crate::github::{Client, GithubError, TokenKind, Viewer};

/// The largest `from`–`to` difference GitHub accepted (D21, measured 2026-12-07:
/// 366 days accepted, 400 rejected with *"must not exceed 1 year"*).
pub const MAX_SPAN_DAYS: i64 = 366;

const CALENDAR_QUERY: &str = r#"query Calendar($from: DateTime!, $to: DateTime!) {
  viewer {
    login
    id
    contributionsCollection(from: $from, to: $to) {
      contributionCalendar {
        totalContributions
        weeks {
          contributionDays {
            date
            weekday
            contributionCount
            contributionLevel
            color
          }
        }
      }
    }
  }
}"#;

/// Fetches `year`'s calendar.
///
/// `fetched_at` is passed in rather than read from the clock here, so the stamp
/// on a cached response can be the time it was actually fetched (§6.1).
///
/// # Errors
///
/// [`GithubError`] from the request, or a `SchemaMismatch` naming the field that
/// was not what §7 expects.
pub fn fetch(
    client: &Client,
    year: i32,
    fetched_at: DateTime<Utc>,
) -> Result<ActualCalendar, GithubError> {
    run(
        |document, variables| {
            client
                .graphql(document, variables)
                .map(|response| (response.data, response.scopes))
        },
        year,
        fetched_at,
        MAX_SPAN_DAYS,
        Vec::new(),
    )
}

/// Fetches `year`'s calendar through the cache, reporting how fresh it is.
///
/// # Errors
///
/// [`GithubError`] when there is no answer and no usable cached one.
pub fn fetch_cached(
    client: &Client,
    year: i32,
    options: CacheOptions<'_>,
) -> Result<(ActualCalendar, Freshness), GithubError> {
    let CacheOptions {
        cache,
        now,
        refresh,
        ttl,
        scopes,
    } = options;
    let mut freshness = Freshness::Fresh;
    // A cache hit keeps the moment the data was actually fetched: `fetched_at`
    // is "when the data was fetched" (calendar.rs), and re-stamping it with
    // `now` made a cached report claim to be seconds old. The oldest window
    // wins, so the age shown is never younger than the data (M9.3).
    let mut fetched_at = now;
    let mut calendar = run(
        |document, variables| {
            let key = Key {
                name: "calendar".to_string(),
                document,
                variables,
                query_set: QUERY_SET,
                kind: TokenKind::Unknown,
                scopes: Some(scopes.to_vec()),
            };
            let cached = cached_query(client, cache, &key, ttl, now, refresh)?;
            freshness = worst(freshness, cached.freshness);
            fetched_at = fetched_at.min(cached.fetched_at);
            Ok((cached.data, None))
        },
        year,
        now,
        MAX_SPAN_DAYS,
        scopes.to_vec(),
    )?;
    calendar.fetched_at = fetched_at;
    calendar.stale = freshness.is_stale();
    Ok((calendar, freshness))
}

/// The query-set version: bump it when a document changes meaning.
const QUERY_SET: u32 = 1;

fn worst(left: Freshness, right: Freshness) -> Freshness {
    match (left, right) {
        (Freshness::Stale(age), _) | (_, Freshness::Stale(age)) => Freshness::Stale(age),
        (Freshness::Cached(age), _) | (_, Freshness::Cached(age)) => Freshness::Cached(age),
        _ => Freshness::Fresh,
    }
}

/// [`fetch`] with the window length made explicit.
///
/// A year needs one window, so the splitting path would otherwise never run in a
/// test. This is the seam that lets it run.
#[cfg(test)]
pub(crate) fn fetch_with_span(
    client: &Client,
    year: i32,
    fetched_at: DateTime<Utc>,
    max_span: i64,
) -> Result<ActualCalendar, GithubError> {
    run(
        |document, variables| {
            client
                .graphql(document, variables)
                .map(|response| (response.data, response.scopes))
        },
        year,
        fetched_at,
        max_span,
        Vec::new(),
    )
}

fn run<F>(
    mut query: F,
    year: i32,
    fetched_at: DateTime<Utc>,
    max_span: i64,
    scopes_fallback: Vec<String>,
) -> Result<ActualCalendar, GithubError>
where
    F: FnMut(&'static str, Value) -> Result<(Value, Option<String>), GithubError>,
{
    let grid = YearGrid::new(year);
    let windows = plan(grid.first(), grid.last(), max_span);

    let mut days: BTreeMap<NaiveDate, ContributionDay> = BTreeMap::new();
    let mut weeks = Vec::new();
    let mut total = 0_u32;
    let mut viewer: Option<Viewer> = None;
    let mut scopes = Vec::new();

    for (from, to) in &windows {
        let (data, header) = query(
            CALENDAR_QUERY,
            json!({ "from": stamp(*from), "to": stamp(*to) }),
        )?;
        let window = parse(&data)?;

        if viewer.is_none() {
            viewer = Some(window.viewer);
            scopes = header.map_or_else(|| scopes_fallback.clone(), |text| split_scopes(&text));
        }

        total = total.saturating_add(window.total);
        for day in window.days {
            days.insert(day.date, day);
        }
        if windows.len() == 1 {
            weeks = window.weeks;
        }
    }

    Ok(ActualCalendar {
        viewer: viewer.ok_or(GithubError::SchemaMismatch { field: "viewer" })?,
        from: grid.first(),
        to: grid.last(),
        weeks,
        days,
        total,
        fetched_at,
        stale: false,
        scopes,
    })
}

/// Splits `from`..=`to` into windows no longer than `max_span` days apart.
///
/// The span is measured as `to - from`, which is how D21 records the limit: a
/// window from 2025-12-06 to 2026-12-07 is 366 days and was accepted. The windows
/// do not overlap and leave no gap.
#[must_use]
pub fn plan(from: NaiveDate, to: NaiveDate, max_span: i64) -> Vec<(NaiveDate, NaiveDate)> {
    let max_span = max_span.max(0);
    let mut windows = Vec::new();
    let mut start = from;

    while start <= to {
        let end = start
            .checked_add_signed(Duration::days(max_span))
            .map_or(to, |end| end.min(to));
        windows.push((start, end));
        match end.checked_add_signed(Duration::days(1)) {
            Some(next) => start = next,
            None => break,
        }
    }

    windows
}

/// One window's parsed response.
struct Window {
    viewer: Viewer,
    weeks: Vec<Vec<NaiveDate>>,
    days: Vec<ContributionDay>,
    total: u32,
}

fn parse(data: &Value) -> Result<Window, GithubError> {
    let viewer = data
        .get("viewer")
        .ok_or(GithubError::SchemaMismatch { field: "viewer" })?;
    let collection = viewer
        .get("contributionsCollection")
        .ok_or(GithubError::SchemaMismatch {
            field: "contributionsCollection",
        })?;
    let calendar = collection
        .get("contributionCalendar")
        .ok_or(GithubError::SchemaMismatch {
            field: "contributionCalendar",
        })?;

    let total = calendar
        .get("totalContributions")
        .and_then(Value::as_u64)
        .and_then(|total| u32::try_from(total).ok())
        .ok_or(GithubError::SchemaMismatch {
            field: "totalContributions",
        })?;

    let mut weeks = Vec::new();
    let mut days = Vec::new();

    let returned = calendar
        .get("weeks")
        .and_then(Value::as_array)
        .ok_or(GithubError::SchemaMismatch { field: "weeks" })?;

    for week in returned {
        let entries = week
            .get("contributionDays")
            .and_then(Value::as_array)
            .ok_or(GithubError::SchemaMismatch {
                field: "contributionDays",
            })?;

        let mut dates = Vec::with_capacity(entries.len());
        for entry in entries {
            let day = parse_day(entry)?;
            dates.push(day.date);
            days.push(day);
        }
        weeks.push(dates);
    }

    Ok(Window {
        viewer: Viewer {
            login: text(viewer, "login")?,
            node_id: text(viewer, "id")?,
            organizations: None,
        },
        weeks,
        days,
        total,
    })
}

fn parse_day(entry: &Value) -> Result<ContributionDay, GithubError> {
    let date = entry
        .get("date")
        .and_then(Value::as_str)
        .and_then(|text| NaiveDate::parse_from_str(text, "%Y-%m-%d").ok())
        .ok_or(GithubError::SchemaMismatch { field: "date" })?;

    let weekday = entry
        .get("weekday")
        .and_then(Value::as_u64)
        .and_then(|weekday| u8::try_from(weekday).ok())
        .filter(|weekday| *weekday < 7)
        .ok_or(GithubError::SchemaMismatch { field: "weekday" })?;

    // The date decides the row. If GitHub's `weekday` disagrees with it, one of
    // the two is wrong and guessing which would draw a wrong grid.
    if u32::from(weekday) != date.weekday().num_days_from_sunday() {
        return Err(GithubError::SchemaMismatch { field: "weekday" });
    }

    let count = entry
        .get("contributionCount")
        .and_then(Value::as_u64)
        .and_then(|count| u32::try_from(count).ok())
        .ok_or(GithubError::SchemaMismatch {
            field: "contributionCount",
        })?;

    let level = entry
        .get("contributionLevel")
        .and_then(Value::as_str)
        .and_then(GhLevel::from_api)
        .ok_or(GithubError::SchemaMismatch {
            field: "contributionLevel",
        })?;

    let color = entry
        .get("color")
        .and_then(Value::as_str)
        .ok_or(GithubError::SchemaMismatch { field: "color" })?
        .to_string();

    Ok(ContributionDay {
        date,
        weekday,
        count,
        level,
        color,
    })
}

fn text(value: &Value, field: &'static str) -> Result<String, GithubError> {
    value
        .get(field)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or(GithubError::SchemaMismatch { field })
}

fn split_scopes(text: &str) -> Vec<String> {
    text.split(',')
        .map(str::trim)
        .filter(|scope| !scope.is_empty())
        .map(str::to_string)
        .collect()
}

/// A `DateTime` argument at midnight UTC.
///
/// Midnight includes that whole day: the M1.2 verification run asked for a `to`
/// 30 days ahead at midnight and received that day's square among the 30.
fn stamp(date: NaiveDate) -> String {
    format!("{}T00:00:00Z", date.format("%Y-%m-%d"))
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::time::Duration as Wait;

    use contribmap_testkit::fake_github::{FakeGitHub, Reply};

    use crate::github::Secret;

    const TOKEN: &str = "github_pat_11TESTTOKEN0abcdefghij_klmnopqrstuvwxyz0123456789";

    fn day(date: &str, count: u64, level: &str, color: &str) -> Value {
        let parsed = NaiveDate::parse_from_str(date, "%Y-%m-%d").expect("a date");
        json!({
            "date": date,
            "weekday": parsed.weekday().num_days_from_sunday(),
            "contributionCount": count,
            "contributionLevel": level,
            "color": color,
        })
    }

    fn calendar(weeks: Vec<Value>, total: u64) -> Reply {
        Reply::Data(json!({
            "viewer": {
                "login": "octocat",
                "id": "MDQ6VXNlcjE=",
                "contributionsCollection": {
                    "contributionCalendar": {
                        "totalContributions": total,
                        "weeks": weeks.into_iter().map(|days| json!({ "contributionDays": days })).collect::<Vec<_>>(),
                    }
                }
            }
        }))
    }

    fn client(server: &FakeGitHub) -> Client {
        Client::at(server.url(), Secret::new(TOKEN), Wait::from_secs(5))
    }

    fn now() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2026-12-07T09:00:00Z")
            .expect("a timestamp")
            .to_utc()
    }

    /// A year-aligned fixture: 2027's first week and last week.
    fn year_ends() -> Reply {
        calendar(
            vec![
                json!([
                    day("2027-01-01", 0, "NONE", "#ebedf0"),
                    day("2027-01-02", 0, "NONE", "#ebedf0"),
                ]),
                json!([
                    day("2027-01-03", 1, "FIRST_QUARTILE", "#9be9a8"),
                    day("2027-01-04", 4, "SECOND_QUARTILE", "#40c463"),
                    day("2027-01-05", 12, "FOURTH_QUARTILE", "#216e39"),
                    day("2027-01-06", 0, "NONE", "#ebedf0"),
                    day("2027-01-07", 0, "NONE", "#ebedf0"),
                    day("2027-01-08", 0, "NONE", "#ebedf0"),
                    day("2027-01-09", 0, "NONE", "#ebedf0"),
                ]),
            ],
            17,
        )
    }

    #[test]
    fn a_calendar_is_parsed_as_returned() {
        let server = FakeGitHub::start(vec![year_ends()]).expect("server");
        let calendar = fetch(&client(&server), 2027, now()).expect("a calendar");

        assert_eq!(calendar.viewer.login, "octocat");
        assert_eq!(calendar.total, 17);
        assert_eq!(
            calendar.from,
            NaiveDate::from_ymd_opt(2027, 1, 1).expect("a date")
        );
        assert_eq!(calendar.days.len(), 9);
        assert_eq!(calendar.weeks.len(), 2);
        assert_eq!(calendar.weeks[0].len(), 2, "the structure is kept as sent");
        assert!(!calendar.stale);

        let first = calendar
            .day(NaiveDate::from_ymd_opt(2027, 1, 3).expect("a date"))
            .expect("a day");
        assert_eq!(first.count, 1);
        assert_eq!(first.level, GhLevel::FirstQuartile);
        assert_eq!(first.color, "#9be9a8");
        assert_eq!(first.weekday, 0);
    }

    #[test]
    fn the_api_weeks_agree_with_the_fallback_grid() {
        let server = FakeGitHub::start(vec![year_ends()]).expect("server");
        let calendar = fetch(&client(&server), 2027, now()).expect("a calendar");
        let grid = YearGrid::new(2027);

        for (column, week) in calendar.weeks.iter().enumerate() {
            for date in week {
                assert_eq!(grid.cell(*date).0, column, "{date} sits in column {column}");
            }
        }

        // And the row matches the weekday GitHub sent.
        for (date, day) in &calendar.days {
            assert_eq!(grid.cell(*date).1, usize::from(day.weekday), "{date}");
        }
    }

    #[test]
    fn a_year_is_one_window() {
        let grid = YearGrid::new(2027);
        let windows = plan(grid.first(), grid.last(), MAX_SPAN_DAYS);

        assert_eq!(windows.len(), 1);
        assert_eq!(windows[0], (grid.first(), grid.last()));
    }

    #[test]
    fn a_long_range_is_split_without_overlap_or_gap() {
        let from = NaiveDate::from_ymd_opt(2027, 1, 1).expect("a date");
        let to = NaiveDate::from_ymd_opt(2027, 12, 31).expect("a date");
        let windows = plan(from, to, 100);

        assert!(windows.len() > 1);
        assert_eq!(windows[0].0, from);
        assert_eq!(windows[windows.len() - 1].1, to);
        for pair in windows.windows(2) {
            assert_eq!(
                pair[0].1.checked_add_signed(Duration::days(1)),
                Some(pair[1].0)
            );
            assert!((pair[0].1 - pair[0].0).num_days() <= 100);
        }
    }

    #[test]
    fn windows_are_merged_into_one_calendar() {
        // Four windows of 100 days, each answering with one day. The queue is
        // consumed in order, so each window sees its own reply.
        let server = FakeGitHub::start(vec![
            calendar(
                vec![json!([day("2027-01-01", 2, "SECOND_QUARTILE", "#40c463")])],
                2,
            ),
            calendar(
                vec![json!([day("2027-04-12", 3, "THIRD_QUARTILE", "#30a14e")])],
                3,
            ),
            calendar(
                vec![json!([day("2027-07-22", 5, "FOURTH_QUARTILE", "#216e39")])],
                5,
            ),
            calendar(
                vec![json!([day("2027-10-31", 7, "FOURTH_QUARTILE", "#216e39")])],
                7,
            ),
        ])
        .expect("server");

        let calendar = fetch_with_span(&client(&server), 2027, now(), 100).expect("a calendar");

        assert_eq!(server.requests(), 4, "the year was split");
        assert_eq!(calendar.days.len(), 4, "and merged without overlap");
        assert_eq!(calendar.total, 17, "the totals are summed");
        assert!(
            calendar.weeks.is_empty(),
            "windows cannot be spliced into one week structure"
        );
        assert_eq!(
            calendar.from,
            NaiveDate::from_ymd_opt(2027, 1, 1).expect("a date")
        );
        assert_eq!(
            calendar.to,
            NaiveDate::from_ymd_opt(2027, 12, 31).expect("a date")
        );
    }

    #[test]
    fn an_unknown_level_is_a_schema_mismatch() {
        let mut entry = day("2027-01-03", 1, "NONE", "#ebedf0");
        entry["contributionLevel"] = json!("FIFTH_QUARTILE");
        let server = FakeGitHub::start(vec![calendar(vec![json!([entry])], 1)]).expect("server");

        let error = fetch(&client(&server), 2027, now()).expect_err("an unknown level");

        assert!(
            matches!(
                error,
                GithubError::SchemaMismatch {
                    field: "contributionLevel"
                }
            ),
            "{error}"
        );
    }

    #[test]
    fn a_missing_field_is_a_schema_mismatch() {
        let mut entry = day("2027-01-03", 1, "NONE", "#ebedf0");
        entry.as_object_mut().expect("an object").remove("color");
        let server = FakeGitHub::start(vec![calendar(vec![json!([entry])], 1)]).expect("server");

        let error = fetch(&client(&server), 2027, now()).expect_err("a missing colour");

        assert!(
            matches!(error, GithubError::SchemaMismatch { field: "color" }),
            "{error}"
        );
    }

    #[test]
    fn a_weekday_that_disagrees_with_its_date_is_refused() {
        let mut entry = day("2027-01-03", 1, "NONE", "#ebedf0");
        entry["weekday"] = json!(3);
        let server = FakeGitHub::start(vec![calendar(vec![json!([entry])], 1)]).expect("server");

        let error = fetch(&client(&server), 2027, now()).expect_err("a lying weekday");

        assert!(
            matches!(error, GithubError::SchemaMismatch { field: "weekday" }),
            "{error}"
        );
    }

    #[test]
    fn an_empty_calendar_is_valid_and_empty() {
        let server = FakeGitHub::start(vec![calendar(Vec::new(), 0)]).expect("server");
        let calendar = fetch(&client(&server), 2027, now()).expect("a calendar");

        assert!(calendar.days.is_empty());
        assert!(calendar.weeks.is_empty());
        assert_eq!(calendar.total, 0);
    }

    #[test]
    fn a_future_day_is_zero_rather_than_absent() {
        // The M1.2 run established that future days come back with a count of 0.
        let server = FakeGitHub::start(vec![calendar(
            vec![json!([
                day("2027-12-30", 0, "NONE", "#ebedf0"),
                day("2027-12-31", 0, "NONE", "#ebedf0"),
            ])],
            0,
        )])
        .expect("server");

        let calendar = fetch(&client(&server), 2027, now()).expect("a calendar");
        let last = calendar
            .day(NaiveDate::from_ymd_opt(2027, 12, 31).expect("a date"))
            .expect("the day is present");

        assert_eq!(last.count, 0);
        assert_eq!(last.level, GhLevel::None);
    }

    #[test]
    fn scopes_are_split_when_github_sends_them() {
        let server = FakeGitHub::start(vec![Reply::Status {
            code: 200,
            headers: vec![("x-oauth-scopes".to_string(), "read:user, repo".to_string())],
            body: json!({
                "data": {
                    "viewer": {
                        "login": "octocat",
                        "id": "1",
                        "contributionsCollection": {
                            "contributionCalendar": { "totalContributions": 0, "weeks": [] }
                        }
                    }
                }
            })
            .to_string(),
        }])
        .expect("server");

        let calendar = fetch(&client(&server), 2027, now()).expect("a calendar");

        assert_eq!(calendar.scopes, vec!["read:user", "repo"]);
    }

    #[test]
    fn a_cache_hit_keeps_the_moment_the_data_was_fetched() {
        // Regression (M9.3): `fetch_cached` stamped `now` on a hit, so a cached
        // report claimed its GitHub figures were seconds old, and two runs that
        // shared a cache disagreed on `generated_at` — `export --json` and
        // `/api/year` were no longer the same document byte for byte.
        use crate::github::cache::ApiCache;

        let dir = tempfile::TempDir::new().expect("a temp dir");
        let server = FakeGitHub::start(vec![year_ends()]).expect("server");
        let cache = ApiCache::open(dir.path(), &Secret::new(TOKEN)).expect("a cache");

        let earlier = DateTime::parse_from_rfc3339("2026-12-07T09:00:00Z")
            .expect("a timestamp")
            .to_utc();
        let later = DateTime::parse_from_rfc3339("2026-12-07T09:05:00Z")
            .expect("a timestamp")
            .to_utc();

        let (first, freshness) = fetch_cached(
            &client(&server),
            2027,
            CacheOptions {
                cache: Some(&cache),
                now: earlier,
                refresh: false,
                ttl: Wait::from_secs(3_600),
                scopes: &[],
            },
        )
        .expect("a calendar");
        assert_eq!(first.fetched_at, earlier);
        assert!(!freshness.is_stale());

        let (second, freshness) = fetch_cached(
            &client(&server),
            2027,
            CacheOptions {
                cache: Some(&cache),
                now: later,
                refresh: false,
                ttl: Wait::from_secs(3_600),
                scopes: &[],
            },
        )
        .expect("a calendar");

        assert_eq!(
            second.fetched_at, earlier,
            "a cache hit must keep the time the data was fetched, not the time of this run"
        );
        assert_eq!(second.total, first.total);
        assert!(!freshness.is_stale());
    }
}
