//! The command-line contract: which commands exist, how the layers of
//! configuration rank, and which mistakes are refused.

use std::path::{Path, PathBuf};
use std::process::Output;

use assert_cmd::Command;
use tempfile::TempDir;

fn contribmap() -> Command {
    Command::cargo_bin("contribmap").expect("the binary builds")
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn write_config(dir: &Path, body: &str) -> PathBuf {
    let path = dir.join("contribmap.toml");
    std::fs::write(&path, body).expect("the test can write its configuration");
    path
}

/// Runs with the given arguments in `dir`, with every `CONTRIBMAP_*` variable
/// cleared unless the caller sets it.
fn run_in(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut command = contribmap();
    command.current_dir(dir).args(args);
    for name in [
        "CONTRIBMAP_SOURCE",
        "CONTRIBMAP_YEAR",
        "CONTRIBMAP_PLAN",
        "CONTRIBMAP_TARGET",
        "CONTRIBMAP_REDACT",
        "NO_COLOR",
    ] {
        command.env_remove(name);
    }
    for (name, value) in env {
        command.env(name, value);
    }
    command.output().expect("the binary runs")
}

#[test]
fn help_lists_every_subcommand() {
    let dir = TempDir::new().expect("temporary directory");
    let output = run_in(dir.path(), &["--help"], &[]);
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);

    for name in [
        "init",
        "calendar",
        "github",
        "scan",
        "discover",
        "repos",
        "status",
        "day",
        "text-days",
        "distribution",
        "reconcile",
        "graph",
        "export",
        "check",
        "calibrate",
        "cache",
        "serve",
    ] {
        assert!(text.contains(name), "`--help` never mentions `{name}`");
    }
}

#[test]
fn version_is_reported() {
    let dir = TempDir::new().expect("temporary directory");
    let output = run_in(dir.path(), &["--version"], &[]);
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        text.trim().starts_with("contribmap "),
        "unexpected version line: {text:?}"
    );
}

#[test]
fn precedence_is_flag_then_environment_then_file_then_default() {
    let dir = TempDir::new().expect("temporary directory");
    let path = write_config(dir.path(), "target_contributions = 7\n");
    let config = path.to_string_lossy().into_owned();

    let flag = run_in(
        dir.path(),
        &["--config", &config, "--target", "12", "--verbose"],
        &[("CONTRIBMAP_TARGET", "9")],
    );
    assert!(stderr(&flag).contains("target: 12"), "the flag must win");

    let environment = run_in(
        dir.path(),
        &["--config", &config, "--verbose"],
        &[("CONTRIBMAP_TARGET", "9")],
    );
    assert!(
        stderr(&environment).contains("target: 9"),
        "the environment must beat the file"
    );

    let file = run_in(dir.path(), &["--config", &config, "--verbose"], &[]);
    assert!(
        stderr(&file).contains("target: 7"),
        "the file must beat the default"
    );

    // A directory with no configuration file at all, so discovery finds nothing.
    let empty = TempDir::new().expect("temporary directory");
    let defaults = run_in(empty.path(), &["--verbose"], &[]);
    assert!(
        stderr(&defaults).contains("target: 12"),
        "the default must apply when nothing else does: {}",
        stderr(&defaults)
    );
}

#[test]
fn an_unknown_key_is_refused_by_name() {
    let dir = TempDir::new().expect("temporary directory");
    let path = write_config(dir.path(), "nonsense = true\n");
    let output = run_in(
        dir.path(),
        &["--config", path.to_str().expect("utf-8")],
        &[],
    );

    assert_eq!(
        output.status.code(),
        Some(2),
        "a bad config is a usage error"
    );
    assert!(
        stderr(&output).contains("nonsense"),
        "the error must name the key: {}",
        stderr(&output)
    );
}

#[test]
fn a_token_in_the_file_is_refused_with_an_explanation() {
    let dir = TempDir::new().expect("temporary directory");
    let path = write_config(dir.path(), "[github]\ntoken = \"ghp_example\"\n");
    let output = run_in(
        dir.path(),
        &["--config", path.to_str().expect("utf-8")],
        &[],
    );

    assert_eq!(output.status.code(), Some(2));
    let text = stderr(&output);
    assert!(text.contains("never a configuration value"), "{text}");
    assert!(text.contains("CONTRIBMAP_GITHUB_TOKEN"), "{text}");
}

#[test]
fn local_source_without_roots_or_repos_is_a_usage_error() {
    let dir = TempDir::new().expect("temporary directory");
    let path = write_config(dir.path(), "source = \"local\"\n");
    let output = run_in(
        dir.path(),
        &["--config", path.to_str().expect("utf-8")],
        &[],
    );

    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("needs somewhere to look"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn github_source_says_that_the_local_section_is_ignored() {
    let dir = TempDir::new().expect("temporary directory");
    let path = write_config(
        dir.path(),
        "source = \"github\"\n[local]\nemails = [\"a@example.invalid\"]\n",
    );
    let output = run_in(
        dir.path(),
        &["--config", path.to_str().expect("utf-8")],
        &[],
    );

    assert!(
        stderr(&output).contains("ignored"),
        "the note must be visible: {}",
        stderr(&output)
    );
}

#[test]
fn the_today_flag_drives_the_clock() {
    let dir = TempDir::new().expect("temporary directory");
    let output = run_in(dir.path(), &["--today", "2027-03-30", "--verbose"], &[]);

    assert!(
        stderr(&output).contains("today: 2027-03-30"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn the_shipped_example_parses() {
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contribmap.example.toml");
    let dir = TempDir::new().expect("temporary directory");
    let output = run_in(
        dir.path(),
        &["--config", example.to_str().expect("utf-8"), "--verbose"],
        &[],
    );

    assert!(
        output.status.success(),
        "the example must load: {}",
        stderr(&output)
    );
    assert!(stderr(&output).contains("target: 12"));
}

#[test]
fn include_accepts_a_comma_separated_list() {
    let dir = TempDir::new().expect("temporary directory");
    let output = run_in(
        dir.path(),
        &["--include", "unpushed,unreflected_future", "--verbose"],
        &[],
    );

    assert!(
        stderr(&output).contains("include: unpushed,unreflected_future"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn every_subcommand_is_implemented() {
    // Until M5.1 `serve` was the last stub, and this test proved a stub said so
    // and exited 1. There is no stub left, so what is worth pinning is that the
    // command surface is real: `--help` for the one that was missing, without a
    // configuration, a token or a socket.
    let dir = TempDir::new().expect("temporary directory");
    let output = run_in(dir.path(), &["serve", "--help"], &[]);

    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("--port"), "expected the port flag: {text}");
    assert!(text.contains("--open"), "expected the open flag: {text}");
}

#[test]
fn piped_output_carries_no_escape_codes() {
    let dir = TempDir::new().expect("temporary directory");
    let output = run_in(dir.path(), &["status"], &[]);
    let text = stderr(&output);

    assert!(
        !text.contains('\u{1b}'),
        "colour must not appear when stderr is not a terminal"
    );
}
