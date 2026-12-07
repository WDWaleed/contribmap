//! `contribmap calendar` against the fake GitHub server (M1.6).
//!
//! The binary can only be pointed away from `api.github.com` in a test build
//! (D21), so this file compiles to nothing without `--features test-support`.
//! Colour is off in every assertion: the goldens are plain text.

#![cfg(feature = "test-support")]

use assert_cmd::Command;
use contribmap_testkit::fake_github::{FakeGitHub, Reply};
use serde_json::json;
use tempfile::TempDir;

const TOKEN: &str = "github_pat_11TESTTOKEN0abcdefghij_klmnopqrstuvwxyz0123456789";

fn day(date: &str, count: u64, level: &str, color: &str) -> serde_json::Value {
    let parsed = chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").expect("a date");
    json!({
        "date": date,
        "weekday": chrono::Datelike::weekday(&parsed).num_days_from_sunday(),
        "contributionCount": count,
        "contributionLevel": level,
        "color": color,
    })
}

fn identity() -> Reply {
    Reply::Data(json!({
        "viewer": { "login": "octocat", "id": "MDQ6VXNlcjE=" }
    }))
}

fn calendar() -> Reply {
    Reply::Data(json!({ "viewer": {
        "login": "octocat",
        "id": "MDQ6VXNlcjE=",
        "contributionsCollection": {
            "contributionCalendar": {
                "totalContributions": 18,
                "weeks": [
                    { "contributionDays": [
                        day("2027-01-03", 4, "FOURTH_QUARTILE", "#216e39"),
                        day("2027-01-04", 2, "SECOND_QUARTILE", "#40c463")
                    ]},
                    { "contributionDays": [
                        day("2027-03-14", 12, "FOURTH_QUARTILE", "#216e39")
                    ]}
                ]
            }
        }
    } }))
}

fn breakdown() -> Reply {
    Reply::Data(json!({ "viewer": { "contributionsCollection": {
        "totalCommitContributions": 4,
        "totalRepositoriesWithContributedCommits": 2,
        "restrictedContributionsCount": 0,
        "hasAnyRestrictedContributions": false,
        "commitContributionsByRepository": [
            {
                "repository": {
                    "nameWithOwner": "octocat/busy",
                    "url": "https://github.com/octocat/busy",
                    "isPrivate": false,
                    "isFork": false
                },
                "contributions": {
                    "totalCount": 2,
                    "pageInfo": { "hasNextPage": false },
                    "nodes": [{ "occurredAt": "2027-01-03T10:00:00Z", "commitCount": 3 }]
                }
            },
            {
                "repository": {
                    "nameWithOwner": "octocat/quiet",
                    "url": "https://github.com/octocat/quiet",
                    "isPrivate": true,
                    "isFork": false
                },
                "contributions": {
                    "totalCount": 1,
                    "pageInfo": { "hasNextPage": false },
                    "nodes": [{ "occurredAt": "2027-01-03T12:00:00Z", "commitCount": 1 }]
                }
            }
        ]
    } } }))
}

fn server() -> FakeGitHub {
    FakeGitHub::routed(
        vec![
            ("query Viewer", identity()),
            ("query Calendar", calendar()),
            ("query Breakdown", breakdown()),
        ],
        Reply::Forbidden,
    )
    .expect("server")
}

/// A command wired to a GraphQL endpoint and a private cache directory.
fn command(url: &str, cache: &TempDir) -> Command {
    let mut command = Command::cargo_bin("contribmap").expect("the binary");
    command
        .env("CONTRIBMAP_GITHUB_TOKEN", TOKEN)
        .env("CONTRIBMAP_TEST_GRAPHQL_URL", url)
        .env("CONTRIBMAP_CACHE_DIR", cache.path())
        .env("NO_COLOR", "1")
        .args(["--year", "2027", "--no-color", "calendar"]);
    command
}

#[test]
fn the_year_is_printed_with_totals_and_months() {
    let server = server();
    let cache = TempDir::new().expect("temporary directory");
    let assert = command(server.url(), &cache).assert().success();
    let stdout = String::from_utf8_lossy(&assert.get_output().stdout).into_owned();

    assert!(stdout.contains("GitHub · octocat · 2027"), "{stdout}");
    assert!(stdout.contains("source: github"), "{stdout}");
    assert!(stdout.contains("contributions  18"), "{stdout}");
    assert!(stdout.contains("active days    3"), "{stdout}");
    assert!(
        stdout.contains("busiest day    2027-03-14 · 12"),
        "{stdout}"
    );
    assert!(stdout.contains("January"), "{stdout}");
    assert!(stdout.contains("March"), "{stdout}");
    assert!(!stdout.contains("\u{1b}["), "no colour was asked for");
}

#[test]
fn a_day_shows_its_repositories_and_the_remainder() {
    let server = server();
    let cache = TempDir::new().expect("temporary directory");
    let assert = command(server.url(), &cache)
        .args(["--day", "2027-01-03"])
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&assert.get_output().stdout).into_owned();

    assert!(stdout.contains("2027-01-03"), "{stdout}");
    assert!(stdout.contains("count      4"), "{stdout}");
    assert!(stdout.contains("level      FOURTH_QUARTILE"), "{stdout}");
    assert!(stdout.contains("colour     #216e39"), "{stdout}");
    assert!(stdout.contains("octocat/busy"), "{stdout}");
    assert!(stdout.contains("octocat/quiet"), "{stdout}");
    assert!(stdout.contains("not itemised  0"), "{stdout}");
    assert!(stdout.contains("breakdown  complete"), "{stdout}");
}

#[test]
fn the_json_export_has_the_contract_shape() {
    let server = server();
    let cache = TempDir::new().expect("temporary directory");
    let assert = command(server.url(), &cache)
        .args(["--json", "--day", "2027-01-03"])
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&assert.get_output().stdout).into_owned();
    let value: serde_json::Value = serde_json::from_str(&stdout).expect("valid JSON");

    assert_eq!(value["schema_version"], 1);
    assert_eq!(value["provenance"], "github");
    assert_eq!(value["viewer"], "octocat");
    assert_eq!(value["year"], 2027);
    assert_eq!(value["total"], 18);
    assert_eq!(value["active_days"], 3);
    assert_eq!(value["busiest"]["date"], "2027-03-14");
    assert_eq!(value["busiest"]["count"], 12);
    assert_eq!(value["stale"], false);
    assert_eq!(value["months"][0]["month"], 1);
    assert_eq!(value["months"][0]["active_days"], 2);
    assert_eq!(value["day"]["date"], "2027-01-03");
    assert_eq!(value["day"]["count"], 4);
    assert_eq!(value["day"]["breakdown"], "complete");
    assert_eq!(value["day"]["non_itemised"], 0);
    assert_eq!(
        value["day"]["repositories"][0]["repository"],
        "octocat/busy"
    );
}

#[test]
fn redact_hides_the_login_and_the_repository_names() {
    let server = server();
    let cache = TempDir::new().expect("temporary directory");
    let assert = command(server.url(), &cache)
        .args(["--redact", "--day", "2027-01-03"])
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&assert.get_output().stdout).into_owned();

    assert!(!stdout.contains("octocat"), "{stdout}");
    assert!(!stdout.contains("busy"), "{stdout}");
}

#[test]
fn a_rejected_token_exits_four() {
    let server = FakeGitHub::routed(
        vec![("query Viewer", Reply::Unauthorized)],
        Reply::Forbidden,
    )
    .expect("server");
    let cache = TempDir::new().expect("temporary directory");

    let assert = command(server.url(), &cache).assert().code(4);
    let stderr = String::from_utf8_lossy(&assert.get_output().stderr).into_owned();

    assert!(stderr.contains("401"), "{stderr}");
}

#[test]
fn a_second_run_is_served_from_the_cache() {
    let server = server();
    let cache = TempDir::new().expect("temporary directory");

    command(server.url(), &cache).assert().success();
    let first = server.requests();
    let assert = command(server.url(), &cache).assert().success();
    let second = server.requests();

    assert_eq!(first, 2, "the identity query and the calendar");
    assert_eq!(second, 2, "the second run asked nothing at all");

    let stdout = String::from_utf8_lossy(&assert.get_output().stdout).into_owned();
    assert!(stdout.contains("fetched "), "{stdout}");
    assert!(!stdout.contains("stale"), "{stdout}");
}

#[test]
fn an_offline_run_shows_the_cached_year_marked_stale() {
    let server = server();
    let url = server.url().to_string();
    let cache = TempDir::new().expect("temporary directory");

    command(&url, &cache).assert().success();
    // The network goes away: the server is dropped, so its port refuses.
    drop(server);

    // A zero lifetime makes the cache unusable as a *hit*, which is the only way
    // to reach the stale path without waiting half an hour.
    let config = cache.path().join("stale.toml");
    std::fs::write(&config, "[github]\napi_cache_ttl_minutes = 0\n").expect("a config");

    let assert = command(&url, &cache)
        .arg("--config")
        .arg(&config)
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&assert.get_output().stdout).into_owned();
    let stderr = String::from_utf8_lossy(&assert.get_output().stderr).into_owned();

    assert!(stdout.contains("stale, fetched"), "{stdout}");
    assert!(stdout.contains("contributions  18"), "{stdout}");
    assert!(stderr.contains("warning"), "{stderr}");
}
