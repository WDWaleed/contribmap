//! The reference artifacts (M9.1): `docs/site/src/reference/cli.md`, the man page
//! and the shell completions.
//!
//! Every one of them is generated from the same clap definition the binary
//! parses, so none can drift from the command line. The test compares what the
//! binary prints with what is committed, and fails on a difference — the same
//! contract the golden reports use.
//!
//! Regenerate after changing a command or a flag:
//!
//! ```text
//! CONTRIBMAP_BLESS=1 cargo test -p contribmap-cli --test reference
//! ```

use std::path::{Path, PathBuf};
use std::process::Command;

use assert_cmd::prelude::*;

/// The repository root: two levels above `crates/contribmap-cli`.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// Whether this run writes the artifacts instead of comparing them.
fn bless() -> bool {
    std::env::var("CONTRIBMAP_BLESS").is_ok_and(|value| value == "1")
}

/// Runs the binary and returns stdout, failing loudly on anything else.
fn run(args: &[&str]) -> String {
    let output = Command::cargo_bin("contribmap")
        .expect("the binary builds")
        .args(args)
        .env("NO_COLOR", "1")
        .output()
        .expect("the binary runs");
    assert!(
        output.status.success(),
        "contribmap {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("stdout is UTF-8")
}

/// Compares one committed artifact with what the binary produces now.
fn check(path: &str, generated: &str) {
    let full = root().join(path);
    if bless() {
        std::fs::write(&full, generated).unwrap_or_else(|error| panic!("write {path}: {error}"));
        return;
    }
    let committed =
        std::fs::read_to_string(&full).unwrap_or_else(|error| panic!("read {path}: {error}"));
    assert_eq!(
        committed, generated,
        "{path} is out of date; regenerate with \
         `CONTRIBMAP_BLESS=1 cargo test -p contribmap-cli --test reference`"
    );
}

/// Every page of the CLI reference, in the order it is rendered.
///
/// The list is explicit rather than discovered: a new subcommand must be added
/// here on purpose, so the reference cannot silently omit it.
const PAGES: &[&[&str]] = &[
    &[],
    &["init"],
    &["calendar"],
    &["github"],
    &["github", "verify"],
    &["scan"],
    &["discover"],
    &["repos"],
    &["status"],
    &["plan"],
    &["day"],
    &["text-days"],
    &["distribution"],
    &["reconcile"],
    &["graph"],
    &["export"],
    &["check"],
    &["calibrate"],
    &["cache"],
    &["cache", "info"],
    &["cache", "clear"],
    &["serve"],
    &["completions"],
    &["manpage"],
];

/// The heading for one page.
fn heading(page: &[&str]) -> String {
    if page.is_empty() {
        "contribmap".to_owned()
    } else {
        format!("contribmap {}", page.join(" "))
    }
}

/// Renders `docs/site/src/reference/cli.md` from the help output clap prints.
fn render_cli_md() -> String {
    let mut out = String::new();
    out.push_str("# CLI reference\n\n");
    out.push_str(
        "<!-- Generated from the clap definition by\n     \
         crates/contribmap-cli/tests/reference.rs. Do not edit by hand; regenerate with:\n     \
         CONTRIBMAP_BLESS=1 cargo test -p contribmap-cli --test reference -->\n\n",
    );
    out.push_str(
        "Every command, flag and value below is printed by the binary itself. The\n\
         same definition produces the shell completions in `completions/` and the\n\
         man page `docs/contribmap.1`, so all three agree with `--help`.\n\n",
    );
    out.push_str("## Exit codes\n\n");
    out.push_str(
        "| Code | Meaning |\n|---|---|\n\
         | 0 | success |\n\
         | 1 | runtime error |\n\
         | 2 | usage or configuration error |\n\
         | 3 | `check` found a critical finding (or a warning with `--strict`) |\n\
         | 4 | GitHub authentication, scope or network failure; or `check` when a decision rests on degraded input |\n\n",
    );
    out.push_str("## Environment\n\n");
    out.push_str(
        "| Variable | Effect |\n|---|---|\n\
         | `CONTRIBMAP_GITHUB_TOKEN` | The GitHub token, when `token_source = \"env\"` (the default). |\n\
         | `CONTRIBMAP_SOURCE` | `both`, `github` or `local`; beats the file. |\n\
         | `CONTRIBMAP_YEAR` | The plan year; beats the file. |\n\
         | `CONTRIBMAP_PLAN` | Path to the plan file; beats the file. |\n\
         | `CONTRIBMAP_TARGET` | Contributions wanted per text day; beats the file. |\n\
         | `CONTRIBMAP_REDACT` | `1`/`true`/`yes` or `0`/`false`/`no`. |\n\
         | `CONTRIBMAP_CACHE_DIR` | Where the caches live, overriding the OS cache directory. |\n\
         | `NO_COLOR` | Any non-empty value disables ANSI colour. |\n\n",
    );
    out.push_str("## Commands\n\n");

    for page in PAGES {
        let mut args: Vec<&str> = page.to_vec();
        args.push("--help");
        let text = run(&args);
        out.push_str(&format!("### `{}`\n\n", heading(page)));
        out.push_str("```text\n");
        out.push_str(text.trim_end());
        out.push('\n');
        out.push_str("```\n\n");
    }

    out
}

#[test]
fn the_cli_reference_matches_the_binary() {
    check("docs/site/src/reference/cli.md", &render_cli_md());
}

#[test]
fn the_man_page_matches_the_binary() {
    check("docs/contribmap.1", &run(&["manpage"]));
}

#[test]
fn the_completions_match_the_binary() {
    // The PowerShell script is generated through the same command as the
    // others; the test does not care what the shell is called.
    for (shell, file) in [
        ("bash", "completions/contribmap.bash"),
        ("zsh", "completions/contribmap.zsh"),
        ("fish", "completions/contribmap.fish"),
        ("powershell", "completions/contribmap.ps1"),
        ("elvish", "completions/contribmap.elvish"),
    ] {
        check(file, &run(&["completions", shell]));
    }
}
