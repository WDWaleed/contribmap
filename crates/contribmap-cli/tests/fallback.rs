//! D16's opt-in fallback, end to end.
//!
//! The GitHub half is made to fail without touching the network: the endpoint is
//! redirected to a port nothing listens on (D21), so the run behaves like an
//! offline machine. That is more faithful than deleting `gh` from `PATH`,
//! because the point of the fallback is an unavailable *layer*, not one
//! particular way of losing it.
//!
//! `CONTRIBMAP_TEST_GRAPHQL_URL` only exists in a test build (D21), so this file
//! compiles to nothing without `--features test-support`.

#![cfg(feature = "test-support")]

use std::path::{Path, PathBuf};
use std::process::Command;

use assert_cmd::prelude::*;
use predicates::prelude::*;
use tempfile::TempDir;

/// A token that never reaches GitHub; the endpoint refuses the connection.
const TOKEN: &str = "github_pat_fallback_test_only";
/// Port 1 is never a listening GraphQL endpoint, and a refused connection fails
/// immediately rather than waiting out a timeout.
const DEAD_ENDPOINT: &str = "http://127.0.0.1:1/graphql";

/// The binary, pointed at a dead endpoint with a token already in hand.
fn contribmap(dir: &Path) -> Command {
    let mut command = Command::cargo_bin("contribmap").expect("the binary builds");
    command
        .env("CONTRIBMAP_CACHE_DIR", dir.join("cache"))
        .env("CONTRIBMAP_GITHUB_TOKEN", TOKEN)
        .env("CONTRIBMAP_TEST_GRAPHQL_URL", DEAD_ENDPOINT)
        .env("NO_COLOR", "1")
        .current_dir(dir);
    command
}

/// A configuration asking for both layers, walking a temp directory that holds
/// no clones.
fn config(dir: &Path, fallback: bool) -> PathBuf {
    let path = dir.join("contribmap.toml");
    let root = dir.display().to_string().replace('\\', "/");
    std::fs::write(
        &path,
        format!(
            "source = \"both\"\nyear = 2027\ntarget_contributions = 12\n\n\
             [github]\ntoken_source = \"env\"\nallow_local_fallback = {fallback}\n\
             request_timeout_secs = 2\n\n\
             [local]\nroots = [\"{root}\"]\nemails = []\n"
        ),
    )
    .expect("a config");
    path
}

#[test]
fn without_the_fallback_an_unreachable_github_is_a_failure() {
    // The default. A run that asked for both layers must not answer from one of
    // them without being told it may — and it says how to allow it.
    let dir = TempDir::new().expect("a temp dir");
    let config = config(dir.path(), false);

    contribmap(dir.path())
        .arg("status")
        .arg("--config")
        .arg(&config)
        .assert()
        .code(4)
        .stderr(predicate::str::contains("allow_local_fallback"));
}

#[test]
fn with_the_fallback_an_unreachable_github_still_reports() {
    let dir = TempDir::new().expect("a temp dir");
    let config = config(dir.path(), true);

    let stdout = contribmap(dir.path())
        .arg("status")
        .arg("--config")
        .arg(&config)
        .arg("--json")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let value: serde_json::Value = serde_json::from_slice(&stdout).expect("json on stdout");
    let ids: Vec<&str> = value["warnings"]
        .as_array()
        .expect("a warnings array")
        .iter()
        .filter_map(|warning| warning["id"].as_str())
        .collect();

    // The banner is the whole point: a degraded report must never be mistakable
    // for a complete one.
    assert!(
        ids.contains(&"actual_unavailable"),
        "expected the degraded banner, got {ids:?}"
    );
}

#[test]
fn the_fallback_does_not_rescue_a_github_only_run() {
    // `source = "github"` has no local half, so there is nothing to degrade to;
    // allowing the fallback must not turn a failure into an empty success.
    let dir = TempDir::new().expect("a temp dir");
    let config = config(dir.path(), true);

    contribmap(dir.path())
        .arg("status")
        .arg("--config")
        .arg(&config)
        .args(["--source", "github"])
        .assert()
        .code(4);
}
