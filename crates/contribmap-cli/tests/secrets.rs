//! What the tool must never do with the token (M8.3).
//!
//! Two claims, both of which are cheap to state and expensive to lose:
//!
//! 1. A run that does not ask for GitHub makes **no request at all**, even when
//!    a token is present and the endpoint is reachable.
//! 2. No command prints the token, on any path — success, failure, `--verbose`,
//!    or a server that refuses it.
//!
//! The endpoint is redirected with `CONTRIBMAP_TEST_GRAPHQL_URL`, which only
//! exists in a test build (D21), so this file compiles to nothing without
//! `--features test-support`.

#![cfg(feature = "test-support")]

use std::path::{Path, PathBuf};
use std::process::Command;

use assert_cmd::prelude::*;
use contribmap_testkit::fake_github::{FakeGitHub, Reply};
use tempfile::TempDir;

/// A token shaped like a real one, so a leak is visible rather than plausible.
const TOKEN: &str = "github_pat_11SECRETSWEEP0abcdefghij_klmnopqrstuvwxyz012345";

/// The binary, with the token in the environment and the endpoint redirected.
fn contribmap(dir: &Path, endpoint: &str) -> Command {
    let mut command = Command::cargo_bin("contribmap").expect("the binary builds");
    command
        .env("CONTRIBMAP_CACHE_DIR", dir.join("cache"))
        .env("CONTRIBMAP_GITHUB_TOKEN", TOKEN)
        .env("CONTRIBMAP_TEST_GRAPHQL_URL", endpoint)
        .env("NO_COLOR", "1")
        .current_dir(dir);
    command
}

/// A configuration with the given source, walking a directory with one clone.
fn config(dir: &Path, source: &str) -> PathBuf {
    let root = dir.display().to_string().replace('\\', "/");
    let path = dir.join("contribmap.toml");
    std::fs::write(
        &path,
        format!(
            "source = \"{source}\"\nyear = 2027\ntarget_contributions = 12\n\
             plan = \"plan.txt\"\n\n\
             [github]\ntoken_source = \"env\"\nrequest_timeout_secs = 2\n\n\
             [local]\nroots = [\"{root}\"]\nemails = [\"test@example.com\"]\nmax_depth = 2\n"
        ),
    )
    .expect("a config");
    std::fs::write(dir.join("plan.txt"), "2027-01-03  Sun  T\n").expect("a plan");
    path
}

/// A repository with one commit, so the local layer has something to report.
fn fixture(dir: &Path) -> PathBuf {
    let repo = dir.join("work");
    std::fs::create_dir_all(&repo).expect("a directory");
    for args in [
        vec!["init", "-q", "-b", "main"],
        vec!["commit", "-q", "--allow-empty", "-m", "one"],
    ] {
        let status = Command::new("git")
            .args(&args)
            .current_dir(&repo)
            .env("GIT_AUTHOR_NAME", "Test")
            .env("GIT_AUTHOR_EMAIL", "test@example.com")
            .env("GIT_AUTHOR_DATE", "2027-01-03T12:00:00+00:00")
            .env("GIT_COMMITTER_NAME", "Test")
            .env("GIT_COMMITTER_EMAIL", "test@example.com")
            .env("GIT_COMMITTER_DATE", "2027-01-03T12:00:00+00:00")
            .status()
            .expect("git runs");
        assert!(status.success(), "git {args:?} failed");
    }
    repo
}

/// Every command that takes no positional arguments and does not open a port.
///
/// `serve` is excluded on purpose: it blocks. It is covered by
/// `contribmap-server/tests/security.rs`, which walks every route and asserts
/// the token is in no body and no header.
const COMMANDS: &[&[&str]] = &[
    &["status"],
    &["plan"],
    &["scan"],
    &["discover"],
    &["repos"],
    &["day", "2027-01-03"],
    &["text-days"],
    &["distribution"],
    &["graph"],
    &["check"],
    &["calibrate"],
    &["reconcile"],
    &["calendar"],
    &["export", "--format", "json"],
    &["cache", "path"],
];

/// The commands whose answer is the local layer, and which therefore must not
/// ask GitHub anything when `source = "local"`.
///
/// `calendar`, `repos`, `reconcile` and `calibrate` are deliberately absent:
/// their subject *is* the API — GitHub's own calendar, GitHub's repository list,
/// a comparison against GitHub's numbers, GitHub's levels — so they ask even
/// when the source is local, and refusing to would make them lie.
const LOCAL_COMMANDS: &[&[&str]] = &[
    &["status"],
    &["plan"],
    &["scan"],
    &["discover"],
    &["day", "2027-01-03"],
    &["text-days"],
    &["distribution"],
    &["graph"],
    &["check"],
    &["export", "--format", "json"],
];

/// Runs a command and returns everything it printed.
fn output_of(dir: &Path, endpoint: &str, args: &[&str]) -> String {
    let output = contribmap(dir, endpoint)
        .args(args)
        .output()
        .expect("the command runs");
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

#[test]
fn a_local_run_makes_no_request_at_all() {
    let dir = TempDir::new().expect("a directory");
    fixture(dir.path());
    config(dir.path(), "local");
    let server = FakeGitHub::routed(vec![], Reply::viewer("octocat")).expect("a server");

    let printed = output_of(dir.path(), server.url(), &["day", "2027-01-03"]);

    assert_eq!(
        server.requests(),
        0,
        "source = \"local\" must not ask GitHub anything, even with a token in hand: {printed}"
    );
    assert!(
        printed.contains("2027-01-03"),
        "the command still answers: {printed}"
    );
}

#[test]
fn a_local_run_makes_no_request_for_every_command() {
    let dir = TempDir::new().expect("a directory");
    fixture(dir.path());
    config(dir.path(), "local");

    // A fresh server per command, so a failure names the command that asked
    // rather than a total that says only that something did.
    for args in LOCAL_COMMANDS {
        let server = FakeGitHub::routed(vec![], Reply::viewer("octocat")).expect("a server");
        let _ = output_of(dir.path(), server.url(), args);
        assert_eq!(
            server.requests(),
            0,
            "`contribmap {}` asked GitHub despite source = \"local\"",
            args.join(" ")
        );
    }
}

#[test]
fn no_command_prints_the_token() {
    let dir = TempDir::new().expect("a directory");
    fixture(dir.path());
    config(dir.path(), "both");
    let server = FakeGitHub::routed(vec![], Reply::viewer("octocat")).expect("a server");

    for args in COMMANDS {
        let printed = output_of(dir.path(), server.url(), args);
        assert!(
            !printed.contains(TOKEN),
            "`contribmap {}` printed the token: {printed}",
            args.join(" ")
        );
        // A prefix would be almost as bad: half a token is still half a token.
        assert!(
            !printed.contains("11SECRETSWEEP"),
            "`contribmap {}` printed part of the token: {printed}",
            args.join(" ")
        );
    }
}

#[test]
fn verbose_does_not_print_the_token() {
    // `--verbose` explains where every value came from, which is exactly the
    // place a token would slip out.
    let dir = TempDir::new().expect("a directory");
    fixture(dir.path());
    config(dir.path(), "both");
    let server = FakeGitHub::routed(vec![], Reply::viewer("octocat")).expect("a server");

    for args in COMMANDS {
        let mut with = args.to_vec();
        with.push("--verbose");
        let printed = output_of(dir.path(), server.url(), &with);
        assert!(
            !printed.contains(TOKEN) && !printed.contains("11SECRETSWEEP"),
            "`contribmap {}` printed the token: {printed}",
            with.join(" ")
        );
    }
}

#[test]
fn a_refused_token_is_not_echoed_back() {
    // The likeliest leak is an error path: "401 for token github_pat_…".
    let dir = TempDir::new().expect("a directory");
    fixture(dir.path());
    config(dir.path(), "both");
    let server = FakeGitHub::routed(vec![], Reply::Unauthorized).expect("a server");

    let printed = output_of(dir.path(), server.url(), &["status"]);

    assert!(
        !printed.contains(TOKEN) && !printed.contains("11SECRETSWEEP"),
        "the refusal echoed the token: {printed}"
    );
    assert!(
        printed.to_lowercase().contains("token") || printed.to_lowercase().contains("401"),
        "the failure is still explained: {printed}"
    );
}

#[test]
fn the_token_never_reaches_the_cache() {
    // The cache holds GitHub's answers. A token in it would outlive the run.
    let dir = TempDir::new().expect("a directory");
    fixture(dir.path());
    config(dir.path(), "both");
    let server = FakeGitHub::routed(vec![], Reply::viewer("octocat")).expect("a server");

    let _ = output_of(dir.path(), server.url(), &["calendar"]);
    let _ = output_of(dir.path(), server.url(), &["status"]);

    let cache = dir.path().join("cache");
    for entry in walk(&cache) {
        let text = std::fs::read(&entry).unwrap_or_default();
        let text = String::from_utf8_lossy(&text);
        assert!(
            !text.contains(TOKEN) && !text.contains("11SECRETSWEEP"),
            "{} contains the token",
            entry.display()
        );
    }
}

/// Every file under `root`, recursively.
fn walk(root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let Ok(entries) = std::fs::read_dir(root) else {
        return found;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(walk(&path));
        } else {
            found.push(path);
        }
    }
    found
}
