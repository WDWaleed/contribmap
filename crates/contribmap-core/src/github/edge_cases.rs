//! GitHub responses that are not the happy path (M8.1).
//!
//! The local layer's edge cases live in `tests/edge_cases.rs`; these belong
//! inside the crate because the fake client is crate-private. The rule is the
//! same one the milestone states: **nothing crashes and nothing is silently
//! dropped**. A response the tool cannot read becomes a named error or a
//! warning — never a zero, and never a guess.
//!
//! The cases are grouped by what GitHub is doing: saying nothing, saying
//! something new, saying less than it promised, or refusing.

// Test-only module: declared `#[cfg(test)] mod edge_cases;` in github/mod.rs,
// and the inner attribute says so to the source scanner too (it skips files
// that carry it, the way it skips a `#[cfg(test)] mod` block).
#![cfg(test)]

use std::time::Duration;

use chrono::{NaiveDate, TimeZone, Utc};
use serde_json::json;

use super::repos::{self, BreakdownCompleteness};
use super::{calendar, Client, GithubError, Secret};
use contribmap_testkit::fake_github::{FakeGitHub, Reply};

const TOKEN: &str = "github_pat_11TESTTOKEN0abcdefghij_klmnopqrstuvwxyz0123456789";

fn client(server: &FakeGitHub) -> Client {
    Client::at(server.url(), Secret::new(TOKEN), Duration::from_secs(5))
}

fn at() -> chrono::DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 14, 9, 0, 0)
        .single()
        .expect("a fixed time")
}

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).expect("a valid date")
}

fn day(date: &str, count: u64, level: &str) -> serde_json::Value {
    let parsed = NaiveDate::parse_from_str(date, "%Y-%m-%d").expect("a date");
    json!({
        "date": date,
        "weekday": chrono::Datelike::weekday(&parsed).num_days_from_sunday(),
        "contributionCount": count,
        "contributionLevel": level,
        "color": "#40c463",
    })
}

/// A calendar reply with the given weeks and total.
fn calendar_reply(weeks: Vec<serde_json::Value>, total: u64) -> Reply {
    Reply::Data(json!({ "viewer": {
        "login": "octocat",
        "id": "MDQ6VXNlcjE=",
        "contributionsCollection": {
            "contributionCalendar": {
                "totalContributions": total,
                "weeks": weeks,
            }
        }
    } }))
}

// --- saying nothing --------------------------------------------------------

#[test]
fn an_account_with_no_contributions_is_an_empty_year_not_a_failure() {
    // A brand-new account, or a year it did not exist. GitHub answers with an
    // empty calendar and a total of zero; that is a fact about the account, not
    // a broken response.
    let server = FakeGitHub::start(vec![calendar_reply(Vec::new(), 0)]).expect("server");

    let actual = calendar::fetch(&client(&server), 2027, at()).expect("an empty year");

    assert_eq!(actual.total, 0);
    assert!(actual.days.is_empty(), "no day is invented");
    assert!(actual.weeks.is_empty());
}

#[test]
fn a_year_that_starts_and_ends_mid_week_is_still_a_whole_year() {
    // The first and last weeks of a calendar year are partial by nature. The
    // grid must still cover the requested span, or a day at the edge would read
    // as missing rather than as quiet.
    let server = FakeGitHub::start(vec![calendar_reply(
        vec![
            json!({ "contributionDays": [
                day("2027-01-01", 3, "SECOND_QUARTILE"),
                day("2027-01-02", 0, "NONE"),
            ]}),
            json!({ "contributionDays": [day("2027-12-31", 7, "THIRD_QUARTILE")] }),
        ],
        10,
    )])
    .expect("server");

    let actual = calendar::fetch(&client(&server), 2027, at()).expect("a year");

    assert_eq!(actual.from, date(2027, 1, 1));
    assert_eq!(actual.to, date(2027, 12, 31));
    assert_eq!(
        actual.days.len(),
        3,
        "the two days of the first week and the one of the last, and nothing invented"
    );
    assert_eq!(actual.day(date(2027, 1, 1)).map(|d| d.count), Some(3));
    assert_eq!(
        actual.day(date(2027, 1, 2)).map(|d| d.count),
        Some(0),
        "a quiet day GitHub sent is kept as quiet, not dropped"
    );
    assert_eq!(actual.day(date(2027, 12, 31)).map(|d| d.count), Some(7));
}

// --- saying something new -------------------------------------------------

#[test]
fn an_unknown_contribution_level_is_named_not_coerced() {
    // GitHub may add a level. Reading it as one of the five we know would
    // silently change what the graph means, so it is refused by name.
    let server = FakeGitHub::start(vec![calendar_reply(
        vec![json!({ "contributionDays": [day("2027-03-07", 4, "FIFTH_QUARTILE")] })],
        4,
    )])
    .expect("server");

    let error = calendar::fetch(&client(&server), 2027, at()).expect_err("an unknown level");

    assert!(
        matches!(error, GithubError::SchemaMismatch { .. }),
        "an unknown level is a schema mismatch, not a coercion: {error}"
    );
}

// --- saying less than promised --------------------------------------------

#[test]
fn a_calendar_that_disagrees_with_its_own_total_keeps_the_days() {
    // `totalContributions` is the window's total and the days are its parts;
    // GitHub has been known to disagree when contributions are restricted. The
    // days are what the graph draws, so they are kept, and the total is kept as
    // GitHub gave it rather than recomputed.
    let server = FakeGitHub::start(vec![calendar_reply(
        vec![json!({ "contributionDays": [day("2027-05-05", 3, "SECOND_QUARTILE")] })],
        9,
    )])
    .expect("server");

    let actual = calendar::fetch(&client(&server), 2027, at()).expect("a year");

    assert_eq!(actual.total, 9, "GitHub's own total, not a recomputation");
    assert_eq!(
        actual.day(date(2027, 5, 5)).map(|d| d.count),
        Some(3),
        "the day is kept as sent"
    );
}

#[test]
fn a_year_at_exactly_the_verified_span_is_one_request() {
    // 366 days is the most one window may ask for. A year is 365, so this is the
    // boundary where an off-by-one would split the request in two.
    let server = FakeGitHub::start(vec![calendar_reply(
        vec![json!({ "contributionDays": [day("2027-06-01", 2, "SECOND_QUARTILE")] })],
        2,
    )])
    .expect("server");

    let actual = calendar::fetch(&client(&server), 2027, at()).expect("a year");

    assert_eq!(actual.days.len(), 1);
    assert_eq!(
        server.requests(),
        1,
        "a year fits in one window, so one request is enough"
    );
}

#[test]
fn a_repository_renamed_since_the_contribution_is_just_a_name() {
    // The breakdown is keyed by `nameWithOwner`, which is whatever GitHub says
    // now. A rename shows up as a repository the clone no longer matches, which
    // is a reconciliation finding, not a parse failure.
    let server = FakeGitHub::start(vec![Reply::Data(json!({ "viewer": {
        "contributionsCollection": {
            "totalCommitContributions": 2,
            "totalRepositoriesWithContributedCommits": 1,
            "restrictedContributionsCount": 0,
            "hasAnyRestrictedContributions": false,
            "commitContributionsByRepository": [{
                "repository": {
                    "nameWithOwner": "me/renamed-last-week",
                    "url": "https://github.com/me/renamed-last-week",
                    "isPrivate": false,
                    "isFork": false
                },
                "contributions": {
                    "totalCount": 2,
                    "pageInfo": { "hasNextPage": false },
                    "nodes": [{ "occurredAt": "2027-04-04T10:00:00Z", "commitCount": 2 }]
                }
            }]
        }
    } }))])
    .expect("server");

    let breakdown = repos::breakdown(&client(&server), date(2027, 1, 1), date(2027, 12, 31))
        .expect("a renamed repository still parses");

    let rows = breakdown.repos_on(date(2027, 4, 4)).expect("the day");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].repo.name_with_owner, "me/renamed-last-week");
}

#[test]
fn a_truncated_breakdown_says_so_rather_than_under_counting() {
    // `maxRepositories` is a real limit: GitHub returns at most that many
    // repository groups. A breakdown that hit it must not read as complete, or
    // the missing repositories would look like repositories with no commits.
    let server = FakeGitHub::start(vec![Reply::Data(json!({ "viewer": {
        "contributionsCollection": {
            "totalCommitContributions": 50,
            "totalRepositoriesWithContributedCommits": 40,
            "restrictedContributionsCount": 0,
            "hasAnyRestrictedContributions": false,
            "commitContributionsByRepository": [{
                "repository": {
                    "nameWithOwner": "me/one",
                    "url": "https://github.com/me/one",
                    "isPrivate": false,
                    "isFork": false
                },
                "contributions": {
                    "totalCount": 2,
                    "pageInfo": { "hasNextPage": false },
                    "nodes": [{ "occurredAt": "2027-04-04T10:00:00Z", "commitCount": 2 }]
                }
            }]
        }
    } }))])
    .expect("server");

    let breakdown = repos::breakdown(&client(&server), date(2027, 1, 1), date(2027, 12, 31))
        .expect("a truncated breakdown is still a breakdown");

    assert_ne!(
        breakdown.windows[0].completeness,
        BreakdownCompleteness::Complete,
        "50 commits in 40 repositories cannot be explained by one repository"
    );
}

// --- refusing -------------------------------------------------------------

#[test]
fn a_revoked_token_mid_run_is_reported_as_unauthorised() {
    // The token worked for the identity query and is revoked before the
    // calendar. The failure must say the token is the problem, because that is
    // the only thing the user can act on.
    let server = FakeGitHub::start(vec![
        Reply::Data(json!({ "viewer": { "login": "octocat", "id": "1" } })),
        Reply::Unauthorized,
    ])
    .expect("server");

    let client = client(&server);
    client.viewer().expect("the identity is readable");
    let error = calendar::fetch(&client, 2027, at()).expect_err("the token is gone");

    assert!(matches!(error, GithubError::Unauthorized), "{error}");
}

// --- anything at all (M8.3) ------------------------------------------------
//
// The three response parsers read a document written by a service the tool does
// not control. "Nothing crashes" has to hold for documents nobody wrote on
// purpose, not only for the shapes above, so the payloads below are generated:
// a JSON tree whose keys are drawn from the real field names, so the parser is
// reached at every level rather than failing on the first lookup.
//
// The property is not "it parses". It is that every input produces an answer —
// data or a named error — and never a panic, and never a figure invented from a
// document that did not say it.

use proptest::prelude::*;

/// The field names these three documents actually use.
const KEYS: &[&str] = &[
    "viewer",
    "login",
    "id",
    "contributionsCollection",
    "contributionCalendar",
    "totalContributions",
    "weeks",
    "contributionDays",
    "date",
    "weekday",
    "contributionCount",
    "contributionLevel",
    "color",
    "commitContributionsByRepository",
    "contributions",
    "nodes",
    "pageInfo",
    "hasNextPage",
    "totalCount",
    "occurredAt",
    "repository",
    "nameWithOwner",
    "isFork",
    "isPrivate",
];

/// A key from the real vocabulary, or one nobody would write.
fn arbitrary_key() -> impl Strategy<Value = String> {
    prop_oneof![
        prop::sample::select(KEYS).prop_map(str::to_string),
        "[a-zA-Z]{1,10}".prop_map(String::from),
    ]
}

/// A JSON tree built from those names, so the parser is reached at every level
/// instead of failing on the first lookup.
fn arbitrary_json() -> impl Strategy<Value = serde_json::Value> {
    let leaf = prop_oneof![
        Just(serde_json::Value::Null),
        any::<bool>().prop_map(serde_json::Value::Bool),
        any::<i64>().prop_map(serde_json::Value::from),
        any::<u64>().prop_map(serde_json::Value::from),
        "[ -~]{0,12}".prop_map(serde_json::Value::from),
    ];

    leaf.prop_recursive(4, 24, 5, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..4).prop_map(serde_json::Value::Array),
            prop::collection::vec((arbitrary_key(), inner), 0..4)
                .prop_map(|pairs| { serde_json::Value::Object(pairs.into_iter().collect()) }),
        ]
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// The calendar parser, on a document nobody wrote on purpose.
    #[test]
    fn an_arbitrary_calendar_is_an_answer_not_a_panic(payload in arbitrary_json()) {
        let server = FakeGitHub::routed(vec![], Reply::Data(payload)).expect("server");

        match calendar::fetch(&client(&server), 2027, at()) {
            Ok(calendar) => {
                // A figure that was read must be the figure that was there:
                // every day is inside the year the request named.
                for day in calendar.days.values() {
                    prop_assert_eq!(chrono::Datelike::year(&day.date), 2027);
                }
            }
            Err(error) => {
                // Every refusal names a field or a status; none is a panic and
                // none is a silent zero.
                prop_assert!(!error.to_string().is_empty());
            }
        }
    }

    /// The per-repository breakdown parser.
    #[test]
    fn an_arbitrary_breakdown_is_an_answer_not_a_panic(payload in arbitrary_json()) {
        let server = FakeGitHub::routed(vec![], Reply::Data(payload)).expect("server");

        let _ = repos::breakdown(&client(&server), date(2027, 1, 1), date(2027, 12, 31));
    }

    /// The per-type breakdown parser.
    #[test]
    fn an_arbitrary_type_breakdown_is_an_answer_not_a_panic(payload in arbitrary_json()) {
        let server = FakeGitHub::routed(vec![], Reply::Data(payload)).expect("server");

        let _ = super::types::fetch(&client(&server), date(2027, 1, 1), date(2027, 12, 31));
    }
}
