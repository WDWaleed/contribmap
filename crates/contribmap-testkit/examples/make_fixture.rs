//! Builds the fixture the GUI's end-to-end tests run against (M6.7).
//!
//! A shell script could not do this: the fixture needs repositories with a real
//! remote-tracking ref (so a commit can be "on the remote default branch" rather
//! than merely local), a plan file, a configuration, and a GitHub that answers
//! the same four queries the real one does. All of that is already in
//! `contribmap-testkit`, so this is a program rather than a pile of `git`
//! invocations in a `globalSetup`.
//!
//! Two shapes, because the fake GitHub has to outlive this process's work:
//!
//! * `make_fixture --dir <path>` builds the tree and exits.
//! * `make_fixture --dir <path> --serve-github` builds it, prints one JSON line
//!   naming the tree and the endpoint, and then serves the fake GitHub until it
//!   is killed.
//!
//! The second shape is what Playwright starts. The endpoint only exists inside
//! the test build (`CONTRIBMAP_TEST_GRAPHQL_URL`, D21), which is why the harness
//! runs `cargo build --features test-support` and not an installed binary.
//!
//! The fixture is deliberately small and exact, so the tests can assert on
//! numbers rather than on shapes:
//!
//! | date | GitHub | local | what it exercises |
//! |---|---|---|---|
//! | 2027-01-03 | 12 | 12 pushed | a text day that is met, reconciled equal |
//! | 2027-01-05 | 2 | 2 pushed | activity on a day the plan does not use |
//! | 2027-01-10 | 5 | 5 pushed + 3 unpushed | a short text day with a projection |
//! | 2027-01-17 | 0 | none | a text day with nothing yet |
//! | 2027-01-24 | 0 | none | a text day with nothing yet |

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::Duration;

use contribmap_testkit::fake_github::{FakeGitHub, Reply};
use contribmap_testkit::repo::TestRepo;
use serde_json::json;

/// The login the fixture reports as the viewer.
const LOGIN: &str = "octocat";
/// The name every fixture commit is written with.
const NAME: &str = "Contribmap Test";
/// The address every fixture commit is written with, and the one address the
/// configuration lists as the user's (D6).
const EMAIL: &str = "test@example.com";
/// The token the server is given. It never reaches GitHub: the endpoint is the
/// fake server above.
const TOKEN: &str = "github_pat_e2e_fixture_only";

fn main() -> Result<(), Box<dyn Error>> {
    let mut dir: Option<PathBuf> = None;
    let mut serve = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--dir" => dir = args.next().map(PathBuf::from),
            "--serve-github" => serve = true,
            other => return Err(format!("unknown argument: {other}").into()),
        }
    }
    let dir = dir.ok_or("--dir is required")?;
    fs::create_dir_all(&dir)?;

    build_repos(&dir)?;
    write_plan(&dir)?;
    write_config(&dir)?;

    if !serve {
        println!("{}", json!({ "dir": dir }));
        return Ok(());
    }

    let github = FakeGitHub::routed(
        vec![
            (
                "query Viewer",
                Reply::Data(json!({ "viewer": { "login": LOGIN, "id": "MDQ6VXNlcjE=" } })),
            ),
            ("query Calendar", calendar()),
            ("query Breakdown", breakdown()),
            ("query Repositories", repositories()),
            ("query Organizations", organizations()),
        ],
        // Anything else is a query this fixture was not written for. Answering
        // with a refusal makes that visible as a degraded report rather than as
        // a plausible zero.
        Reply::Forbidden,
    )?;

    // One line, before the wait: the harness reads it and nothing else from
    // stdout, so a log line added later cannot break the parse. The token is
    // handed over here rather than repeated in the harness, so the two cannot
    // disagree about what the fake server was started with.
    println!(
        "{}",
        json!({ "dir": dir, "github": github.url(), "token": TOKEN })
    );
    // Hold the server open until the harness kills this process. `FakeGitHub`
    // stops on drop, and dropping it here would take the endpoint away from the
    // server the harness starts next.
    loop {
        thread::sleep(Duration::from_secs(3600));
    }
}

/// Two clones, each with a bare origin, then re-pointed at a GitHub URL.
///
/// The clone is made *from* the bare repository, so it has
/// `refs/remotes/origin/main` and its commits can be classified as on the remote
/// default branch. Its configured remote URL is then changed to the GitHub one,
/// which is what the discovery step matches clones by (D8).
fn build_repos(dir: &Path) -> Result<(), Box<dyn Error>> {
    let repos = dir.join("repos");
    fs::create_dir_all(&repos)?;

    let alpha = TestRepo::new()?;
    for minute in 0..12 {
        alpha.commit_at(
            &format!("draw the letter {minute}"),
            &format!("2027-01-03T12:{minute:02}:00+00:00"),
        )?;
    }
    for minute in 0..5 {
        alpha.commit_at(
            &format!("second pass {minute}"),
            &format!("2027-01-10T12:{minute:02}:00+00:00"),
        )?;
    }
    alpha.init_bare_origin()?;
    let alpha_clone = repos.join("alpha");
    alpha.clone_to(&alpha_clone, false)?;
    // Three commits that exist only in the clone: unpushed, and therefore in the
    // projection but not in GitHub's count.
    for minute in 5..8 {
        commit_in(
            &alpha_clone,
            &format!("unpushed {minute}"),
            &format!("2027-01-10T12:{minute:02}:00+00:00"),
        )?;
    }
    set_origin(&alpha_clone, "https://github.com/octocat/alpha")?;

    let beta = TestRepo::new()?;
    for minute in 0..2 {
        beta.commit_at(
            &format!("stray {minute}"),
            &format!("2027-01-05T12:{minute:02}:00+00:00"),
        )?;
    }
    beta.init_bare_origin()?;
    let beta_clone = repos.join("beta");
    beta.clone_to(&beta_clone, false)?;
    set_origin(&beta_clone, "https://github.com/octocat/beta")?;

    Ok(())
}

/// Commits in a clone that already exists.
///
/// The identity is passed as environment rather than taken from the machine's
/// git config: a clone does not inherit the repository-local `user.email` the
/// fixture set, and a commit authored by whoever happens to own the machine
/// would be ignored by the identity filter (D6) — which is a test of nothing.
fn commit_in(clone: &Path, subject: &str, when: &str) -> Result<(), Box<dyn Error>> {
    let index = subject.replace(' ', "-");
    fs::write(clone.join(format!("{index}.log")), format!("{subject}\n"))?;
    git(clone, &["add", &format!("{index}.log")])?;
    let output = Command::new("git")
        .current_dir(clone)
        .args(["commit", "-m", subject])
        .env("GIT_AUTHOR_DATE", when)
        .env("GIT_COMMITTER_DATE", when)
        .env("GIT_AUTHOR_NAME", NAME)
        .env("GIT_AUTHOR_EMAIL", EMAIL)
        .env("GIT_COMMITTER_NAME", NAME)
        .env("GIT_COMMITTER_EMAIL", EMAIL)
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()?;
    if !output.status.success() {
        return Err(format!(
            "git commit failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(())
}

/// Points a clone's `origin` at GitHub, keeping its remote-tracking refs.
fn set_origin(clone: &Path, url: &str) -> Result<(), Box<dyn Error>> {
    git(clone, &["remote", "set-url", "origin", url])
}

fn git(dir: &Path, args: &[&str]) -> Result<(), Box<dyn Error>> {
    let output = Command::new("git")
        .current_dir(dir)
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()?;
    if !output.status.success() {
        return Err(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(())
}

/// Four text days, all Sundays in January, so the graph has a column each.
fn write_plan(dir: &Path) -> Result<(), Box<dyn Error>> {
    let plan = "# The fixture's plan: four text days, twelve commits each.\n\
                #\n\
                2027-01-03  Sun  T\n\
                2027-01-10  Sun  T\n\
                2027-01-17  Sun  T\n\
                2027-01-24  Sun  T\n";
    fs::write(dir.join("plan.txt"), plan)?;
    Ok(())
}

/// Two configurations that read this directory and nothing else.
///
/// The second is the first plus `allow_local_fallback`, which is how a run with
/// no GitHub layer is made to degrade instead of exiting (D16). It is written
/// here rather than patched by the harness so that the one file describes
/// everything the fixture is.
fn write_config(dir: &Path) -> Result<(), Box<dyn Error>> {
    // TOML takes forward slashes on Windows, and a relative `plan` resolves
    // against this file's directory — both stated so the fixture does not
    // depend on the working directory the harness happens to use.
    let root = dir.display().to_string().replace('\\', "/");
    let base = format!(
        "source = \"both\"\n\
         year = 2027\n\
         target_contributions = 12\n\
         plan = \"plan.txt\"\n\
         \n\
         [github]\n\
         token_source = \"env\"\n\
         request_timeout_secs = 5\n\
         \n\
         [local]\n\
         roots = [\"{root}/repos\"]\n\
         emails = [\"{EMAIL}\"]\n"
    );
    fs::write(dir.join("contribmap.toml"), &base)?;
    let degraded = base.replace(
        "request_timeout_secs = 5\n",
        "request_timeout_secs = 5\nallow_local_fallback = true\n",
    );
    fs::write(dir.join("contribmap-degraded.toml"), degraded)?;
    Ok(())
}

fn calendar() -> Reply {
    // The whole year, in Sunday-starting weeks, exactly as GitHub returns it:
    // the first week begins on 2026-12-27 and the last ends on 2027-12-31. The
    // leading days belong to the previous year and are still part of the first
    // week — that is what puts column 0 where D10 says it is, and a fixture that
    // returned only the days with activity would lay the year out three columns
    // wide and draw the rest of the plan off the edge of the graph.
    let start = chrono::NaiveDate::from_ymd_opt(2026, 12, 27).expect("a date");
    let end = chrono::NaiveDate::from_ymd_opt(2027, 12, 31).expect("a date");
    let mut weeks = Vec::new();
    let mut day_index = 0;
    while start + chrono::Duration::days(day_index) <= end {
        let mut days = Vec::new();
        for offset in 0..7 {
            let date = start + chrono::Duration::days(day_index + offset);
            if date > end {
                break;
            }
            let (count, level, color) = match date.to_string().as_str() {
                "2027-01-03" => (12, "FOURTH_QUARTILE", "#216e39"),
                "2027-01-05" => (2, "FIRST_QUARTILE", "#9be9a8"),
                "2027-01-10" => (5, "SECOND_QUARTILE", "#40c463"),
                _ => (0, "NONE", "#ebedf0"),
            };
            days.push(json!({
                "date": date.to_string(),
                "weekday": chrono::Datelike::weekday(&date).num_days_from_sunday(),
                "contributionCount": count,
                "contributionLevel": level,
                "color": color,
            }));
        }
        weeks.push(json!({ "contributionDays": days }));
        day_index += 7;
    }
    Reply::Data(json!({ "viewer": {
        "login": LOGIN,
        "id": "MDQ6VXNlcjE=",
        "contributionsCollection": {
            "contributionCalendar": {
                "totalContributions": 19,
                "weeks": weeks
            }
        }
    } }))
}

fn breakdown() -> Reply {
    Reply::Data(json!({ "viewer": { "contributionsCollection": {
        "totalCommitContributions": 19,
        "totalRepositoriesWithContributedCommits": 2,
        "restrictedContributionsCount": 0,
        "hasAnyRestrictedContributions": false,
        "commitContributionsByRepository": [
            {
                "repository": {
                    "nameWithOwner": "octocat/alpha",
                    "url": "https://github.com/octocat/alpha",
                    "isPrivate": false,
                    "isFork": false,
                    "viewerPermission": "ADMIN",
                    "defaultBranchRef": { "name": "main" },
                    "parent": null,
                    "owner": { "login": LOGIN }
                },
                "contributions": {
                    "totalCount": 2,
                    "pageInfo": { "hasNextPage": false },
                    "nodes": [
                        { "occurredAt": "2027-01-03T10:00:00Z", "commitCount": 12 },
                        { "occurredAt": "2027-01-10T10:00:00Z", "commitCount": 5 }
                    ]
                }
            },
            {
                "repository": {
                    "nameWithOwner": "octocat/beta",
                    "url": "https://github.com/octocat/beta",
                    "isPrivate": false,
                    "isFork": false,
                    "viewerPermission": "ADMIN",
                    "defaultBranchRef": { "name": "main" },
                    "parent": null,
                    "owner": { "login": LOGIN }
                },
                "contributions": {
                    "totalCount": 1,
                    "pageInfo": { "hasNextPage": false },
                    "nodes": [{ "occurredAt": "2027-01-05T10:00:00Z", "commitCount": 2 }]
                }
            }
        ]
    } } }))
}

fn repositories() -> Reply {
    let node = |name: &str| {
        json!({
            "nameWithOwner": format!("{LOGIN}/{name}"),
            "url": format!("https://github.com/{LOGIN}/{name}"),
            "isPrivate": false,
            "isFork": false,
            "viewerPermission": "ADMIN",
            "defaultBranchRef": { "name": "main" },
            "parent": null,
            "owner": { "login": LOGIN }
        })
    };
    Reply::Data(json!({ "viewer": { "repositories": {
        "totalCount": 2,
        "pageInfo": { "hasNextPage": false, "endCursor": null },
        "nodes": [node("alpha"), node("beta")]
    } } }))
}

fn organizations() -> Reply {
    Reply::Data(json!({ "viewer": { "organizations": {
        "totalCount": 0,
        "pageInfo": { "hasNextPage": false, "endCursor": null },
        "nodes": []
    } } }))
}
