//! `contribmap github verify` against the fake GitHub server (M1.2).
//!
//! The binary can only be pointed away from `api.github.com` in a test build
//! (D21), so this file compiles to nothing without `--features test-support`.
//! Run it with:
//!
//! ```text
//! cargo test -p contribmap-cli --features test-support
//! ```

#![cfg(feature = "test-support")]

use assert_cmd::Command;
use contribmap_testkit::fake_github::{FakeGitHub, Reply};
use serde_json::json;
use tempfile::TempDir;

const TOKEN: &str = "github_pat_11TESTTOKEN0abcdefghij_klmnopqrstuvwxyz0123456789";

fn routes() -> Vec<(&'static str, Reply)> {
    vec![
        (
            "VerifyIdentity",
            Reply::Data(json!({
                "viewer": { "login": "octocat", "id": "MDQ6VXNlcjE=", "organizations": { "totalCount": 1 } },
                "rateLimit": { "limit": 5000, "cost": 1, "remaining": 4999, "resetAt": "2026-12-07T09:00:00Z" }
            })),
        ),
        (
            "VerifyCalendar",
            Reply::Data(json!({ "viewer": { "contributionsCollection": {
                "totalCommitContributions": 100,
                "totalRepositoriesWithContributedCommits": 1,
                "restrictedContributionsCount": 3,
                "contributionCalendar": { "totalContributions": 120, "weeks": [{ "contributionDays": [
                    { "date": "2026-12-06", "contributionCount": 2, "contributionLevel": "FIRST_QUARTILE", "color": "#9be9a8" }
                ]}]}
            } } })),
        ),
        (
            "VerifyBreakdown",
            Reply::Data(
                json!({ "viewer": { "contributionsCollection": { "commitContributionsByRepository": [
                {
                    "repository": {
                        "nameWithOwner": "octocat/secret-thing",
                        "isPrivate": true,
                        "isFork": false,
                        "viewerPermission": "ADMIN",
                        "defaultBranchRef": { "name": "main" },
                        "parent": null
                    },
                    "contributions": { "totalCount": 100 }
                }
            ] } } }),
            ),
        ),
        (
            "VerifyRepositoryFields",
            Reply::Data(json!({ "__type": { "fields": [{ "name": "nameWithOwner" }] } })),
        ),
        (
            "VerifyRepositories",
            Reply::Data(
                json!({ "viewer": { "repositories": { "totalCount": 1, "nodes": [
                { "nameWithOwner": "octocat/secret-thing", "isPrivate": true, "defaultBranchRef": { "name": "main" }, "viewerPermission": "ADMIN" }
            ] } } }),
            ),
        ),
        (
            "VerifyOrganizations",
            Reply::Data(
                json!({ "viewer": { "organizations": { "totalCount": 1, "nodes": [{ "login": "acme", "viewerIsAMember": true }] } } }),
            ),
        ),
        (
            "VerifyIssuePr",
            Reply::Data(json!({ "viewer": { "contributionsCollection": {
                "issueContributionsByRepository": [],
                "pullRequestContributionsByRepository": []
            } } })),
        ),
        (
            "VerifyOccurred",
            Reply::Data(
                json!({ "viewer": { "contributionsCollection": { "commitContributionsByRepository": [
                { "contributions": { "totalCount": 2, "nodes": [
                    { "occurredAt": "2026-12-06T10:00:00Z", "commitCount": 2, "isRestricted": false }
                ] } }
            ] } } }),
            ),
        ),
    ]
}

#[test]
fn verify_prints_a_report_and_writes_the_file() {
    let server = FakeGitHub::routed(routes(), Reply::Forbidden).expect("server");
    let dir = TempDir::new().expect("temporary directory");
    let out = dir.path().join("github_verify.md");

    let assert = Command::cargo_bin("contribmap")
        .expect("the binary")
        .current_dir(dir.path())
        .env("CONTRIBMAP_GITHUB_TOKEN", TOKEN)
        .env("CONTRIBMAP_TEST_GRAPHQL_URL", server.url())
        .env_remove("CONTRIBMAP_GITHUB_LOGIN")
        .args(["github", "verify", "--out"])
        .arg(&out)
        .args(["--probe-day", "2026-12-06"])
        .assert()
        .success();

    let stdout = String::from_utf8_lossy(&assert.get_output().stdout).into_owned();

    assert!(stdout.contains("# GitHub API verification"), "{stdout}");
    assert!(stdout.contains("**calendar access: yes**"), "{stdout}");
    assert!(stdout.contains("### 2026-12-06"), "{stdout}");
    assert!(stdout.contains("calendar count: 2"), "{stdout}");
    assert!(!stdout.contains(TOKEN), "the token leaked: {stdout}");
    assert!(!stdout.contains("secret-thing"), "{stdout}");

    let written = std::fs::read_to_string(&out).expect("the report file");
    assert!(written.contains("**token sufficient:"), "{written}");
}

#[test]
fn a_missing_token_exits_four_with_instructions() {
    let dir = TempDir::new().expect("temporary directory");

    // A config in the working directory, so the run cannot pick up a developer's
    // own configuration from the OS config directory — which is what makes this
    // test pass on a clean machine and fail on one where `gh` happens to be
    // logged in. `token_source = "env"` with the variable removed is the only
    // state that must fail.
    std::fs::write(
        dir.path().join("contribmap.toml"),
        "source = \"github\"\nyear = 2027\n\n[github]\ntoken_source = \"env\"\n",
    )
    .expect("a config");

    let assert = Command::cargo_bin("contribmap")
        .expect("the binary")
        .current_dir(dir.path())
        .env_remove("CONTRIBMAP_GITHUB_TOKEN")
        .env("CONTRIBMAP_GITHUB_TOKEN", "")
        .args(["github", "verify"])
        .assert()
        .code(4);

    let stderr = String::from_utf8_lossy(&assert.get_output().stderr).into_owned();
    assert!(stderr.contains("CONTRIBMAP_GITHUB_TOKEN"), "{stderr}");
    assert!(stderr.contains("fine-grained"), "{stderr}");
}

#[test]
fn a_rejected_token_exits_four() {
    let server = FakeGitHub::routed(
        vec![("VerifyIdentity", Reply::Unauthorized)],
        Reply::Forbidden,
    )
    .expect("server");
    let dir = TempDir::new().expect("temporary directory");

    let assert = Command::cargo_bin("contribmap")
        .expect("the binary")
        .current_dir(dir.path())
        .env("CONTRIBMAP_GITHUB_TOKEN", TOKEN)
        .env("CONTRIBMAP_TEST_GRAPHQL_URL", server.url())
        .args(["github", "verify"])
        .assert()
        .code(4);

    let stderr = String::from_utf8_lossy(&assert.get_output().stderr).into_owned();
    assert!(stderr.contains("401"), "{stderr}");
}
