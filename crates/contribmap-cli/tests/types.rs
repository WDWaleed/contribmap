//! The per-type breakdown, end to end (M7.3).
//!
//! The core's own tests pin the query and the arithmetic; this one pins the
//! path a user actually takes — GraphQL, parse, report, redact, render — because
//! a query that no longer matches its parser fails *softly*: the itemisation is
//! best-effort, so a broken response costs the run its type detail and nothing
//! else. That is the right behaviour, and it is exactly why the only way to know
//! the path works is to watch it work.

#![cfg(feature = "test-support")]

use std::path::Path;

use assert_cmd::Command;
use contribmap_testkit::fake_github::{FakeGitHub, Reply};
use serde_json::json;
use tempfile::TempDir;

const TOKEN: &str = "github_pat_11TESTTOKEN0abcdefghij_klmnopqrstuvwxyz0123456789";
const REPO: &str = "octocat/busy";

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

/// Six contributions on the third of January.
fn calendar() -> Reply {
    Reply::Data(json!({ "viewer": {
        "login": "octocat",
        "id": "MDQ6VXNlcjE=",
        "contributionsCollection": {
            "contributionCalendar": {
                "totalContributions": 6,
                "weeks": [
                    { "contributionDays": [
                        day("2027-01-03", 6, "THIRD_QUARTILE", "#40c463")
                    ]}
                ]
            }
        }
    } }))
}

/// One of the six is a commit, so five are explained by no repository.
fn breakdown() -> Reply {
    Reply::Data(json!({ "viewer": { "contributionsCollection": {
        "totalCommitContributions": 1,
        "totalRepositoriesWithContributedCommits": 1,
        "restrictedContributionsCount": 0,
        "hasAnyRestrictedContributions": false,
        "commitContributionsByRepository": [
            {
                "repository": {
                    "nameWithOwner": REPO,
                    "url": "https://github.com/octocat/busy",
                    "isPrivate": false,
                    "isFork": false
                },
                "contributions": {
                    "totalCount": 1,
                    "pageInfo": { "hasNextPage": false },
                    "nodes": [{ "occurredAt": "2027-01-03T10:00:00Z", "commitCount": 1 }]
                }
            }
        ]
    } } }))
}

/// Four of the five: two issues, a pull request and a review.
fn types() -> Reply {
    let issue = |number: u32, title: &str| {
        json!({
            "occurredAt": "2027-01-03T09:00:00Z",
            "issue": {
                "title": title,
                "url": format!("https://github.com/{REPO}/issues/{number}")
            }
        })
    };
    Reply::Data(json!({ "viewer": { "contributionsCollection": {
        "totalIssueContributions": 2,
        "totalPullRequestContributions": 1,
        "totalPullRequestReviewContributions": 1,
        "totalRepositoryContributions": 0,
        "restrictedContributionsCount": 0,
        "hasAnyRestrictedContributions": false,
        "issueContributionsByRepository": [
            {
                "repository": { "nameWithOwner": REPO },
                "contributions": {
                    "totalCount": 2,
                    "pageInfo": { "hasNextPage": false },
                    "nodes": [
                        issue(7, "Flaky level model on tied days"),
                        issue(8, "Document the noon-UTC rule")
                    ]
                }
            }
        ],
        "pullRequestContributionsByRepository": [
            {
                "repository": { "nameWithOwner": REPO },
                "contributions": {
                    "totalCount": 1,
                    "pageInfo": { "hasNextPage": false },
                    "nodes": [{
                        "occurredAt": "2027-01-03T11:00:00Z",
                        "pullRequest": {
                            "title": "Optional per-type detail",
                            "url": format!("https://github.com/{REPO}/pull/9")
                        }
                    }]
                }
            }
        ],
        "pullRequestReviewContributionsByRepository": [
            {
                "repository": { "nameWithOwner": REPO },
                "contributions": {
                    "totalCount": 1,
                    "pageInfo": { "hasNextPage": false },
                    "nodes": [{
                        "occurredAt": "2027-01-03T12:00:00Z",
                        "pullRequest": {
                            "title": "Review of #9",
                            "url": format!("https://github.com/{REPO}/pull/9")
                        }
                    }]
                }
            }
        ],
        "repositoryContributions": {
            "totalCount": 0,
            "pageInfo": { "hasNextPage": false },
            "nodes": []
        }
    } } }))
}

/// The repository list the run fetches after the itemisation.
fn repositories() -> Reply {
    Reply::Data(json!({ "viewer": {
        "repositories": {
            "totalCount": 1,
            "pageInfo": { "hasNextPage": false, "endCursor": null },
            "nodes": [{
                "nameWithOwner": REPO,
                "url": "https://github.com/octocat/busy",
                "isPrivate": false,
                "isFork": false,
                "viewerPermission": "ADMIN",
                "defaultBranchRef": { "name": "main" },
                "parent": null,
                "owner": { "login": "octocat" }
            }]
        }
    } }))
}

/// No organisations, so the list does not page further.
fn organizations() -> Reply {
    Reply::Data(json!({ "viewer": {
        "organizations": {
            "totalCount": 0,
            "pageInfo": { "hasNextPage": false, "endCursor": null },
            "nodes": []
        }
    } }))
}

fn server() -> FakeGitHub {
    FakeGitHub::routed(
        vec![
            ("query Viewer", identity()),
            ("query Calendar", calendar()),
            ("query Breakdown", breakdown()),
            ("query Types", types()),
            ("query Repositories", repositories()),
            ("query Organizations", organizations()),
        ],
        Reply::Forbidden,
    )
    .expect("server")
}

/// A configuration with a plan, wired to a GraphQL endpoint and a private cache.
///
/// No subcommand: each test picks its own, and the global flags have to come
/// first for clap to accept them.
fn command(dir: &Path, url: &str, cache: &TempDir) -> Command {
    let root = dir.display().to_string().replace('\\', "/");
    std::fs::write(dir.join("plan.txt"), "2027-01-03  Sun  T\n").expect("a plan");
    std::fs::write(
        dir.join("contribmap.toml"),
        format!(
            "source = \"github\"\nyear = 2027\ntarget_contributions = 12\nplan = \"plan.txt\"\n\n[local]\nroots = [\"{root}\"]\nemails = []\n"
        ),
    )
    .expect("a config");

    let mut command = Command::cargo_bin("contribmap").expect("the binary");
    command
        .current_dir(dir)
        .env("CONTRIBMAP_GITHUB_TOKEN", TOKEN)
        .env("CONTRIBMAP_TEST_GRAPHQL_URL", url)
        .env("CONTRIBMAP_CACHE_DIR", cache.path())
        .env("NO_COLOR", "1")
        .args(["--year", "2027", "--no-color"])
        .arg("--config")
        .arg(dir.join("contribmap.toml"));
    command
}

/// The `day` invocation every test here starts from.
fn day_command(dir: &Path, url: &str, cache: &TempDir) -> Command {
    let mut command = command(dir, url, cache);
    command.args(["day", "2027-01-03"]);
    command
}

#[test]
fn the_day_names_every_contribution_type_and_what_none_of_them_explains() {
    let dir = TempDir::new().expect("a temp dir");
    let cache = TempDir::new().expect("a cache dir");
    let server = server();

    let assert = day_command(dir.path(), server.url(), &cache)
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&assert.get_output().stdout).into_owned();

    // One line per type, in report order, with the count beside the label.
    assert!(
        stdout.contains(
            "by type      issues opened 2 · pull requests opened 1 · \
             pull request reviews 1 · repositories created 0"
        ),
        "{stdout}"
    );
    // Five with no repository, four of them itemised: one is left over, and the
    // line says so rather than leaving the reader to subtract.
    assert!(stdout.contains("not itemised 5"), "{stdout}");
    assert!(stdout.contains("unattributed 1"), "{stdout}");
    assert!(
        stdout.contains("contributions no type explains"),
        "{stdout}"
    );

    // The items themselves, with the repository they belong to.
    assert!(
        stdout.contains("Flaky level model on tied days"),
        "{stdout}"
    );
    assert!(stdout.contains("Optional per-type detail"), "{stdout}");
    assert!(stdout.contains("Review of #9"), "{stdout}");
}

#[test]
fn status_and_distribution_show_all_contribution_types() {
    let dir = TempDir::new().expect("a temp dir");
    let cache = TempDir::new().expect("a cache dir");
    let server = server();

    // `status` has no per-day rows to hang an all-types column on, so the total
    // is a row of its own — and it is a floor unless every type came back whole.
    let assert = command(dir.path(), server.url(), &cache)
        .arg("status")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&assert.get_output().stdout).into_owned();
    assert!(stdout.contains("Contribution type"), "{stdout}");
    assert!(stdout.contains("all types"), "{stdout}");
    assert!(stdout.contains("issues opened"), "{stdout}");

    // The distribution stays commit-only in its first table and adds the types
    // as a second one, clearly labelled, rather than mixing the two layers.
    let cache = TempDir::new().expect("a cache dir");
    let assert = command(dir.path(), server.url(), &cache)
        .arg("distribution")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&assert.get_output().stdout).into_owned();
    assert!(
        stdout.contains("all contribution types by repository · itemised only"),
        "{stdout}"
    );
    assert!(
        stdout.contains("total 4 itemised contributions"),
        "{stdout}"
    );
}

#[test]
fn the_json_carries_the_breakdown_and_the_redacted_form_hides_it() {
    let dir = TempDir::new().expect("a temp dir");
    let cache = TempDir::new().expect("a cache dir");
    let server = server();

    let output = day_command(dir.path(), server.url(), &cache)
        .arg("--json")
        .output()
        .expect("the run");
    assert!(output.status.success());
    let document: serde_json::Value = serde_json::from_slice(&output.stdout).expect("valid json");

    let by_type = &document["by_type"];
    assert_eq!(by_type["counts"][0]["kind"], "issues");
    assert_eq!(by_type["counts"][0]["count"], 2);
    assert_eq!(by_type["counts"][2]["label"], "pull request reviews");
    assert_eq!(by_type["unattributed"], 1);
    assert_eq!(by_type["items"].as_array().map(Vec::len), Some(4));
    assert_eq!(
        by_type["items"][0]["title"], "Flaky level model on tied days",
        "the unredacted document names the contribution"
    );

    // The same run, redacted: the titles, urls and repositories are the very
    // things `--redact` exists for, and they reach this document (M7.3).
    let cache = TempDir::new().expect("a cache dir");
    let output = day_command(dir.path(), server.url(), &cache)
        .args(["--json", "--redact"])
        .output()
        .expect("the run");
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout).into_owned();

    assert!(!text.contains("Flaky level model on tied days"), "{text}");
    assert!(!text.contains("octocat/busy"), "{text}");
    assert!(!text.contains("issues/7"), "{text}");
    assert!(text.contains("redacted-"), "{text}");
}
