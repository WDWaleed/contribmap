//! The command surface added by M4.1–M4.3.
//!
//! These tests never reach the network: every one either runs offline or asserts
//! that the run refuses before it would have to. The point is the contract of
//! the interface — that `init` refuses to clobber, that `--source local` needs no
//! token, and that every command is actually wired rather than a stub.

use std::path::Path;
use std::process::Command;

use assert_cmd::prelude::*;
use predicates::prelude::*;
use tempfile::TempDir;

/// The binary, with a cache directory of its own and no token.
fn contribmap(dir: &Path) -> Command {
    let mut command = Command::cargo_bin("contribmap").expect("the binary builds");
    command
        .env("CONTRIBMAP_CACHE_DIR", dir.join("cache"))
        .env_remove("CONTRIBMAP_GITHUB_TOKEN")
        .env("NO_COLOR", "1")
        .current_dir(dir);
    command
}

/// A configuration that needs no network: it walks the temp directory, which
/// holds no clones, so the scan finds nothing and nothing is fetched.
fn local_config(dir: &Path) -> std::path::PathBuf {
    let path = dir.join("contribmap.toml");
    let root = dir.display().to_string().replace('\\', "/");
    std::fs::write(
        &path,
        format!(
            "source = \"local\"\nyear = 2027\ntarget_contributions = 12\n\n[local]\nroots = [\"{root}\"]\nemails = []\n"
        ),
    )
    .expect("a config");
    path
}

#[test]
fn a_local_run_needs_no_github_token() {
    // Regression: `--source local` used to resolve the token before it looked at
    // the source, so an offline run demanded a credential it never used.
    let dir = TempDir::new().expect("a temp dir");
    let config = local_config(dir.path());

    contribmap(dir.path())
        .arg("status")
        .arg("--config")
        .arg(&config)
        .assert()
        .success();
}

#[test]
fn init_writes_a_config_and_refuses_to_overwrite_it() {
    let dir = TempDir::new().expect("a temp dir");

    contribmap(dir.path())
        .arg("init")
        .assert()
        .success()
        .stdout(predicate::str::contains("wrote contribmap.toml"));

    let written = std::fs::read_to_string(dir.path().join("contribmap.toml")).expect("a file");
    assert!(
        written.contains("token_source"),
        "the starter config explains where the token comes from"
    );

    // A second run must not touch the user's file.
    contribmap(dir.path())
        .arg("init")
        .assert()
        .failure()
        .stderr(predicate::str::contains("refusing to overwrite"));
}

#[test]
fn cache_info_needs_no_token() {
    let dir = TempDir::new().expect("a temp dir");

    contribmap(dir.path())
        .args(["cache", "info"])
        .assert()
        .success()
        .stdout(predicate::str::contains("cache root"));
}

#[test]
fn every_new_command_is_wired() {
    let dir = TempDir::new().expect("a temp dir");

    for (args, expected) in [
        (vec!["cache", "info"], "cache root"),
        (vec!["discover"], "clones"),
    ] {
        contribmap(dir.path())
            .args(&args)
            .assert()
            .success()
            .stdout(predicate::str::contains(expected));
    }
}

#[test]
fn the_help_lists_the_commands_this_milestone_added() {
    let dir = TempDir::new().expect("a temp dir");

    let output = contribmap(dir.path())
        .arg("--help")
        .output()
        .expect("help runs");
    let text = String::from_utf8_lossy(&output.stdout);

    for command in [
        "init",
        "discover",
        "scan",
        "repos",
        "status",
        "day",
        "text-days",
        "distribution",
        "reconcile",
        "cache",
    ] {
        assert!(
            text.contains(command),
            "`{command}` is missing from the help"
        );
    }
}

#[test]
fn repos_refuses_a_local_only_run_rather_than_pretending() {
    let dir = TempDir::new().expect("a temp dir");
    let config = local_config(dir.path());

    contribmap(dir.path())
        .args(["repos", "--config"])
        .arg(&config)
        .assert()
        .failure()
        .stderr(predicate::str::contains("--source both or github"));
}

#[test]
fn a_day_outside_the_plan_is_refused_with_a_way_forward() {
    let dir = TempDir::new().expect("a temp dir");
    let config = local_config(dir.path());

    contribmap(dir.path())
        .args(["day", "2030-06-01", "--config"])
        .arg(&config)
        .assert()
        .failure()
        .stderr(predicate::str::contains("outside the"));
}

#[test]
fn export_writes_csv_and_refuses_to_overwrite_without_force() {
    let dir = TempDir::new().expect("a temp dir");
    let config = local_config(dir.path());
    let out = dir.path().join("report.csv");

    contribmap(dir.path())
        .args(["export", "--format", "csv", "--out"])
        .arg(&out)
        .arg("--config")
        .arg(&config)
        .assert()
        .success();

    let body = std::fs::read_to_string(&out).expect("the file");
    assert!(body.starts_with("date,role,actual,actual_level"));

    contribmap(dir.path())
        .args(["export", "--format", "csv", "--out"])
        .arg(&out)
        .arg("--config")
        .arg(&config)
        .assert()
        .failure()
        .stderr(predicate::str::contains("--force"));

    contribmap(dir.path())
        .args(["export", "--format", "csv", "--out"])
        .arg(&out)
        .arg("--force")
        .arg("--config")
        .arg(&config)
        .assert()
        .success();
}

#[test]
fn export_json_keeps_the_report_order_rather_than_alphabetical_order() {
    // Regression (M9.3): `export --json` round-tripped the report through a
    // `serde_json::Value`, whose map sorts the keys. `/api/year` and the golden
    // `year_report.json` carry the order the struct declares, so the exported
    // file and the server's document disagreed byte for byte.
    let dir = TempDir::new().expect("a temp dir");
    let config = local_config(dir.path());
    let output = contribmap(dir.path())
        .args(["export", "--format", "json", "--config"])
        .arg(&config)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(output).expect("the export is UTF-8");

    let at = |key: &str| {
        text.lines()
            .position(|line| line.starts_with(&format!("  \"{key}\":")))
            .unwrap_or_else(|| panic!("the export has no top-level {key}"))
    };
    let order = [
        "schema_version",
        "year",
        "source",
        "generated_at",
        "stale",
        "viewer",
        "breakdown",
        "local_scan",
        "grid",
        "model",
        "target",
        "days",
        "summary",
        "repos_on_text_days",
        "warnings",
        "not_cloned",
        "ignored",
        "scan_errors",
    ];
    for pair in order.windows(2) {
        assert!(
            at(pair[0]) < at(pair[1]),
            "{} should come before {} in the exported document",
            pair[0],
            pair[1]
        );
    }
}

#[test]
fn check_passes_when_nothing_is_critical() {
    let dir = TempDir::new().expect("a temp dir");
    let config = local_config(dir.path());

    contribmap(dir.path())
        .args(["check", "--config"])
        .arg(&config)
        .assert()
        .code(0);
}

#[test]
fn calibrate_needs_github_rather_than_inventing_a_fit() {
    let dir = TempDir::new().expect("a temp dir");
    let config = local_config(dir.path());

    contribmap(dir.path())
        .args(["calibrate", "--config"])
        .arg(&config)
        .assert()
        .failure()
        .stderr(predicate::str::contains("needs GitHub's calendar"));
}

/// A local configuration with a plan file, so `plan` has text days to report.
fn config_with_plan(dir: &Path) -> std::path::PathBuf {
    let root = dir.display().to_string().replace('\\', "/");
    std::fs::write(
        dir.join("plan.txt"),
        "2027-03-07  Sun  T\n2027-03-14  Sun  T\n",
    )
    .expect("a plan");
    let path = dir.join("contribmap.toml");
    std::fs::write(
        &path,
        format!(
            "source = \"local\"\nyear = 2027\ntarget_contributions = 12\nplan = \"plan.txt\"\n\n[local]\nroots = [\"{root}\"]\nemails = []\n"
        ),
    )
    .expect("a config");
    path
}

#[test]
fn plan_without_a_calendar_compares_nothing_rather_than_assuming_zero() {
    // `--source local` has no GitHub figures, so a day cannot be called short:
    // the honest answer is that it is unknown, not that twelve are owed.
    let dir = TempDir::new().expect("a temp dir");
    let config = config_with_plan(dir.path());

    contribmap(dir.path())
        .arg("plan")
        .arg("--config")
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("2 text days"))
        .stdout(predicate::str::contains(
            "first text day owed commits  none",
        ));
}

#[test]
fn plan_json_carries_the_summary_and_the_first_owed_day() {
    let dir = TempDir::new().expect("a temp dir");
    let config = config_with_plan(dir.path());

    let output = contribmap(dir.path())
        .args(["plan", "--json", "--config"])
        .arg(&config)
        .output()
        .expect("the run");

    assert!(output.status.success());
    let document: serde_json::Value = serde_json::from_slice(&output.stdout).expect("valid json");
    let summary = &document["summary"];
    assert_eq!(summary["text_days"], 2);
    // No calendar, so no day can be compared against a target and none is owed.
    assert_eq!(summary["short"], 0);
    assert_eq!(summary["remaining"], 0);
    assert!(summary["first_text_day_owed_commits"].is_null());
    assert_eq!(document["days"], serde_json::json!([]));
}

#[test]
fn plan_refuses_a_day_that_is_not_a_text_day() {
    let dir = TempDir::new().expect("a temp dir");
    let config = config_with_plan(dir.path());

    contribmap(dir.path())
        .args(["plan", "--date", "2027-04-01", "--config"])
        .arg(&config)
        .assert()
        .failure()
        .stderr(predicate::str::contains("not a text day"));
}

#[test]
fn a_local_only_run_counts_the_commits_it_finds() {
    // Regression for `docs/issues.md` #2. `--source local` had no GitHub list to
    // match clones against, `match_clones` put every clone in `unmatched_local`,
    // and the scan read only `matched` — so the mode the GUI offers reported a
    // complete scan of nothing. The scan must read every clone; what it loses
    // without GitHub is the confirmed default branch, not the commits.
    let dir = TempDir::new().expect("a temp dir");
    let repo = contribmap_testkit::repo::TestRepo::new().expect("a fixture");
    repo.commit_at(
        "the commit a local run must find",
        "2027-03-07T10:00:00+00:00",
    )
    .expect("a commit");

    std::fs::write(dir.path().join("plan.txt"), "2027-03-07  Sun  T\n").expect("a plan");
    // The walk starts *inside* a root, so the root is the folder that holds the
    // clone, not the clone itself.
    let root = repo
        .path()
        .parent()
        .expect("a parent")
        .display()
        .to_string()
        .replace('\\', "/");
    let config = dir.path().join("contribmap.toml");
    std::fs::write(
        &config,
        format!(
            "source = \"local\"\nyear = 2027\ntarget_contributions = 12\nplan = \"plan.txt\"\n\n\
             [local]\nroots = [\"{root}\"]\nemails = [\"{}\"]\nmax_depth = 2\n",
            contribmap_testkit::repo::TEST_EMAIL
        ),
    )
    .expect("a config");

    contribmap(dir.path())
        .args(["day", "2027-03-07", "--config"])
        .arg(&config)
        .assert()
        .success()
        .stdout(predicate::str::contains("the commit a local run must find"))
        .stdout(predicate::str::contains("local ·"));
}

#[test]
fn a_local_only_run_says_what_it_could_not_confirm() {
    // The other half of the same fix: without GitHub there is no confirmed
    // default branch and no confirmed ownership, so the commits are uncertain
    // rather than presented as counted.
    let dir = TempDir::new().expect("a temp dir");
    let repo = contribmap_testkit::repo::TestRepo::new().expect("a fixture");
    repo.commit_at("a commit with no GitHub layer", "2027-03-07T10:00:00+00:00")
        .expect("a commit");

    std::fs::write(dir.path().join("plan.txt"), "2027-03-07  Sun  T\n").expect("a plan");
    // The walk starts *inside* a root, so the root is the folder that holds the
    // clone, not the clone itself.
    let root = repo
        .path()
        .parent()
        .expect("a parent")
        .display()
        .to_string()
        .replace('\\', "/");
    let config = dir.path().join("contribmap.toml");
    std::fs::write(
        &config,
        format!(
            "source = \"local\"\nyear = 2027\ntarget_contributions = 12\nplan = \"plan.txt\"\n\n\
             [local]\nroots = [\"{root}\"]\nemails = [\"{}\"]\nmax_depth = 2\n",
            contribmap_testkit::repo::TEST_EMAIL
        ),
    )
    .expect("a config");

    contribmap(dir.path())
        .args(["day", "2027-03-07", "--config"])
        .arg(&config)
        .assert()
        .success()
        // The commit is listed, and its eligibility says why it cannot be
        // counted: no GitHub layer means no confirmed relationship.
        .stdout(predicate::str::contains("a commit with no GitHub layer"))
        .stdout(predicate::str::contains(
            "uncertain(unmatched,default_branch,relationship)",
        ))
        .stdout(predicate::str::contains("commit-only"))
        // Nothing failed to read: a commit-only run must not blame a repository.
        .stdout(predicate::str::contains("could not be read in full").not());
}
