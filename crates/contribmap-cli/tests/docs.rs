//! Every command the documentation shows, run against a fixture (M9.1).
//!
//! The docs are the promise; this test keeps it. It reads the user-facing
//! documents, takes every line in a fenced code block that starts with
//! `contribmap `, and runs it against a fixture built here — a local clone, a
//! plan and a configuration, with `source = "local"` so no token is needed and
//! nothing leaves the machine.
//!
//! A few commands cannot run this way. They are skipped **by name** with the
//! reason beside them, and the test fails if the skipped count grows without
//! that list growing too: a documented command must either run or be listed.

use std::path::{Path, PathBuf};
use std::process::Command;

use assert_cmd::prelude::*;
use tempfile::TempDir;

/// The user-facing documents whose examples are run.
const DOCS: &[&str] = &[
    "README.md",
    "docs/site/src/introduction.md",
    "docs/site/src/getting-started/install.md",
    "docs/site/src/getting-started/quick-start.md",
    "docs/site/src/getting-started/first-plan.md",
    "docs/site/src/concepts/text-days-and-plans.md",
    "docs/site/src/concepts/projection-model.md",
    "docs/site/src/concepts/provenance.md",
    "docs/site/src/concepts/levels-and-palettes.md",
    "docs/site/src/concepts/caches-and-staleness.md",
    "docs/site/src/reference/configuration.md",
    "docs/site/src/reference/plan-file.md",
    "docs/site/src/reference/output-formats.md",
    "docs/site/src/reference/man-and-completions.md",
    "docs/site/src/guides/web-interface.md",
    "docs/site/src/guides/using-from-other-projects.md",
    "docs/site/src/guides/your-own-plan.md",
    "docs/site/src/guides/many-repositories.md",
    "docs/site/src/guides/redaction.md",
    "docs/site/src/guides/automation.md",
    "docs/site/src/guides/exporting.md",
    "docs/site/src/guides/refreshing-and-caching.md",
    "docs/site/src/faq.md",
];

/// The first word after `contribmap` for commands that cannot run here, and why.
const SKIPPED: &[(&str, &str)] = &[(
    "serve",
    "blocks until killed; the clean-clone test starts it and makes a request",
)];

/// The repository root: two levels above `crates/contribmap-cli`.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// Every `contribmap ...` line inside a fenced code block.
fn documented_commands(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut in_block = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_block = !in_block;
            continue;
        }
        if !in_block {
            continue;
        }
        let line = trimmed.strip_prefix("$ ").unwrap_or(trimmed);
        if line.starts_with("contribmap ") {
            found.push(line.to_owned());
        }
    }
    found
}

/// A line that shows a shape rather than a command to run.
fn is_placeholder(command: &str) -> bool {
    command.contains('<') || command.contains('[') || command.contains("...")
}

/// Writes a clone with one commit, a plan and a local-only configuration.
fn fixture(dir: &Path) -> PathBuf {
    let repos = dir.join("repos");
    let work = repos.join("work");
    std::fs::create_dir_all(&work).expect("a directory");
    let git = |args: &[&str]| {
        let status = Command::new("git")
            .args(args)
            .current_dir(&work)
            .env("GIT_AUTHOR_NAME", "Test")
            .env("GIT_AUTHOR_EMAIL", "test@example.com")
            .env("GIT_AUTHOR_DATE", "2027-01-03T12:00:00+00:00")
            .env("GIT_COMMITTER_NAME", "Test")
            .env("GIT_COMMITTER_EMAIL", "test@example.com")
            .env("GIT_COMMITTER_DATE", "2027-01-03T12:00:00+00:00")
            .env("GIT_TERMINAL_PROMPT", "0")
            .status()
            .expect("git runs");
        assert!(status.success(), "git {args:?} failed");
    };
    git(&["init", "-q", "-b", "main"]);
    std::fs::write(work.join("a.txt"), "hello\n").expect("a file");
    git(&["add", "a.txt"]);
    git(&["commit", "-q", "-m", "one"]);

    // The five Sundays of January 2027: the worked plan on the "Your first
    // plan" page, so that page's outputs are what this fixture prints.
    std::fs::write(
        dir.join("plan.txt"),
        "2027-01-03  Sun  T\n2027-01-10  Sun  T\n2027-01-17  Sun  T\n2027-01-24  Sun  T\n2027-01-31  Sun  T\n",
    )
    .expect("a plan");
    let root = dir.display().to_string().replace('\\', "/");
    let config = dir.join("contribmap.toml");
    std::fs::write(
        &config,
        format!(
            "source = \"local\"\nyear = 2027\ntarget_contributions = 12\nplan = \"plan.txt\"\n\n\
             [local]\nroots = [\"{root}/repos\"]\nemails = [\"test@example.com\"]\nmax_depth = 2\n"
        ),
    )
    .expect("a config");
    config
}

#[test]
fn every_command_in_the_docs_runs_against_the_fixture() {
    let dir = TempDir::new().expect("a temp dir");
    let config = fixture(dir.path());

    let mut ran = 0;
    let mut skipped = 0;
    for doc in DOCS {
        let path = root().join(doc);
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {doc}: {e}"));
        for line in documented_commands(&text) {
            if is_placeholder(&line) {
                skipped += 1;
                continue;
            }
            let words: Vec<&str> = line.split_whitespace().collect();
            let subcommand = words.get(1).copied().unwrap_or("");
            if SKIPPED.iter().any(|(name, _)| *name == subcommand) {
                skipped += 1;
                continue;
            }

            // Each command gets a scratch directory of its own, so `init` and
            // `export --out` cannot collide with the next one.
            let scratch = TempDir::new().expect("a scratch dir");
            let mut command = Command::cargo_bin("contribmap").expect("the binary builds");
            command
                .current_dir(scratch.path())
                .env("CONTRIBMAP_CACHE_DIR", dir.path().join("cache"))
                .env_remove("CONTRIBMAP_GITHUB_TOKEN")
                .env_remove("CONTRIBMAP_TEST_GRAPHQL_URL")
                .env("NO_COLOR", "1")
                .arg("--config")
                .arg(&config)
                // Pinned so a past text day is past and `check` is deterministic.
                .arg("--today")
                .arg("2027-01-04")
                .args(&words[1..]);
            let output = command.output().expect("the command runs");
            assert!(
                output.status.success(),
                "`{line}` (in {doc}) failed with {}\nstdout: {}\nstderr: {}",
                output.status,
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            ran += 1;
        }
    }

    // A test that extracted nothing would pass on an empty directory.
    assert!(
        ran >= 10,
        "only {ran} documented commands were run; the extractor found too little"
    );
    assert!(
        skipped <= SKIPPED.len() + 2,
        "{skipped} commands were skipped; add the new one to SKIPPED with its reason"
    );
}

#[test]
fn the_docs_keep_the_privacy_statement_word_for_word() {
    // D27 says the statement is reproduced in the README, `--help` and the GUI
    // About. This checks the README copy; the other two have their own tests.
    const STATEMENT: &str =
        "With the GitHub layer enabled the tool sends the user's token and GraphQL \
queries (account identity, date ranges, repository and contribution fields) to \
`api.github.com` and nothing else, nowhere else. Retrieved data is processed on this \
machine and cached locally (D17), including private repository names the token can \
see; the cache can be cleared with `contribmap cache clear`. The tool collects no \
analytics and makes no other external requests. With `source = \"local\"` it makes no \
network requests at all. The token is never stored or logged by the tool.";

    let readme = std::fs::read_to_string(root().join("README.md")).expect("README.md");
    let flat = readme.split_whitespace().collect::<Vec<_>>().join(" ");
    let wanted = STATEMENT.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        flat.contains(&wanted),
        "README.md no longer carries D27's privacy statement word for word"
    );
}
