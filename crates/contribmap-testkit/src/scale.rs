//! A deterministic large fixture, for measuring rather than guessing (M8.2).
//!
//! Building a hundred repositories by calling `git commit` a hundred times each
//! would spend the benchmark's time in process spawns instead of in the code
//! being measured. This writes each repository with one `git fast-import` run,
//! so a fixture that would take minutes takes seconds — and the commits are real
//! commits, in a real repository, which is the point: a benchmark against a
//! synthetic in-memory model would measure the model.
//!
//! Everything is derived from a seed, so two runs produce the same fixture and
//! two measurements can be compared.
//!
//! Nothing here is compiled into the shipped binary; this crate is test-only.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use chrono::{Datelike, Duration as Span, NaiveDate};
use tempfile::TempDir;

use crate::repo::{Error, TEST_EMAIL, TEST_NAME};

/// What to build.
#[derive(Debug, Clone)]
pub struct Options {
    /// How many repositories.
    pub repos: usize,
    /// How many commits in each.
    pub commits_per_repo: usize,
    /// The first day commits are spread from.
    pub first: NaiveDate,
    /// How many days the commits are spread over.
    pub span_days: u32,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            repos: 50,
            commits_per_repo: 200,
            first: NaiveDate::from_ymd_opt(2027, 1, 3).expect("a date"),
            span_days: 364,
        }
    }
}

/// A built fixture: repositories on disk, and how many commits they hold.
#[derive(Debug)]
pub struct Fixture {
    root: TempDir,
    repos: Vec<PathBuf>,
    commits: usize,
}

impl Fixture {
    /// Builds the fixture under a fresh temporary directory.
    ///
    /// # Errors
    ///
    /// [`Error`] when git cannot be run or the filesystem refuses.
    pub fn build(options: &Options) -> Result<Self, Error> {
        let root = TempDir::new().map_err(Error::io)?;
        let mut repos = Vec::with_capacity(options.repos);

        for index in 0..options.repos {
            let path = root.path().join(format!("repo-{index:03}"));
            fs::create_dir(&path).map_err(Error::io)?;
            build_repo(&path, index, options)?;
            repos.push(path);
        }

        Ok(Self {
            root,
            repos,
            commits: options.repos * options.commits_per_repo,
        })
    }

    /// Where the repositories are.
    #[must_use]
    pub fn root(&self) -> &Path {
        self.root.path()
    }

    /// Every repository path.
    #[must_use]
    pub fn repos(&self) -> &[PathBuf] {
        &self.repos
    }

    /// How many commits the fixture holds in total.
    #[must_use]
    pub fn commits(&self) -> usize {
        self.commits
    }
}

/// The environment every git call in the fixture runs with.
///
/// The developer's own configuration is kept out of the way: a global
/// `commit.gpgsign` or a `core.autocrlf` would change what is measured.
fn command(dir: &Path, config: &Path) -> Command {
    let mut command = Command::new("git");
    command
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", config)
        .env("GIT_CONFIG_SYSTEM", config)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_AUTHOR_NAME", TEST_NAME)
        .env("GIT_AUTHOR_EMAIL", TEST_EMAIL)
        .env("GIT_COMMITTER_NAME", TEST_NAME)
        .env("GIT_COMMITTER_EMAIL", TEST_EMAIL);
    command
}

fn run(dir: &Path, config: &Path, args: &[&str]) -> Result<(), Error> {
    let output = command(dir, config)
        .args(args)
        .output()
        .map_err(Error::io)?;
    if !output.status.success() {
        return Err(Error::Git {
            args: args.join(" "),
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        });
    }
    Ok(())
}

fn build_repo(path: &Path, index: usize, options: &Options) -> Result<(), Error> {
    let config = path.join("empty-gitconfig");
    fs::write(&config, b"").map_err(Error::io)?;

    run(path, &config, &["init", "-b", "main"])?;
    run(
        path,
        &config,
        &[
            "remote",
            "add",
            "origin",
            &format!("git@github.com:scale/repo-{index:03}.git"),
        ],
    )?;

    let stream = fast_import_stream(index, options);
    let stream_path = path.join("stream.fi");
    fs::write(&stream_path, stream.as_bytes()).map_err(Error::io)?;

    let input = fs::File::open(&stream_path).map_err(Error::io)?;
    let output = command(path, &config)
        .arg("fast-import")
        .arg("--quiet")
        .stdin(Stdio::from(input))
        .output()
        .map_err(Error::io)?;
    if !output.status.success() {
        return Err(Error::Git {
            args: "fast-import".to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        });
    }

    // The stream file is fixture scaffolding, not part of the repository; leaving
    // it behind would put it in the working tree the scan walks.
    let _ = fs::remove_file(&stream_path);
    let _ = fs::remove_file(&config);
    Ok(())
}

/// One `fast-import` document describing every commit in a repository.
///
/// The dates are spread deterministically across the span, and the message
/// carries the repository and the index so a failure names the commit it is
/// about.
fn fast_import_stream(index: usize, options: &Options) -> String {
    let mut out = String::with_capacity(options.commits_per_repo * 200);

    for commit in 0..options.commits_per_repo {
        let ordinal = index * options.commits_per_repo + commit;
        let offset = (ordinal as u32) % options.span_days.max(1);
        let date = options.first + Span::days(i64::from(offset));
        let seconds = date
            .and_hms_opt(12, 0, 0)
            .expect("a valid time")
            .and_utc()
            .timestamp();
        let subject = format!("repo {index:03} commit {commit:04} on {date}");
        // `data` takes a byte count, not a terminator, so the length has to be
        // the message's own — including the newline fast-import expects.
        let message = format!("{subject}\n");

        out.push_str("commit refs/heads/main\n");
        out.push_str(&format!("mark :{ordinal}\n"));
        out.push_str(&format!(
            "author {TEST_NAME} <{TEST_EMAIL}> {seconds} +0000\n"
        ));
        out.push_str(&format!(
            "committer {TEST_NAME} <{TEST_EMAIL}> {seconds} +0000\n"
        ));
        out.push_str(&format!("data {}\n{message}", message.len()));
        out.push('\n');
    }

    out
}

/// The calendar year the fixture is spread over, as a title for the benchmark.
#[must_use]
pub fn describe(options: &Options) -> String {
    format!(
        "{} repositories × {} commits ({} commits over {} days)",
        options.repos,
        options.commits_per_repo,
        options.repos * options.commits_per_repo,
        options.span_days
    )
}

/// The first and last day the fixture's commits fall on.
#[must_use]
pub fn window(options: &Options) -> (NaiveDate, NaiveDate) {
    (
        options.first,
        options.first + Span::days(i64::from(options.span_days.saturating_sub(1))),
    )
}

/// The weekdays the fixture's commits fall on, for a sanity check that the
/// spread really is a spread.
#[must_use]
pub fn weekday_of(options: &Options, ordinal: usize) -> u32 {
    let offset = (ordinal as u32) % options.span_days.max(1);
    (options.first + Span::days(i64::from(offset)))
        .weekday()
        .num_days_from_sunday()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stream_describes_one_commit_per_expected_commit() {
        let options = Options {
            repos: 2,
            commits_per_repo: 3,
            ..Options::default()
        };

        let stream = fast_import_stream(1, &options);

        assert_eq!(stream.matches("commit refs/heads/main").count(), 3);
        assert_eq!(stream.matches("mark :").count(), 3);
    }

    #[test]
    fn the_message_length_matches_the_bytes_written() {
        let options = Options {
            repos: 1,
            commits_per_repo: 1,
            ..Options::default()
        };

        let stream = fast_import_stream(0, &options);

        // `data <n>` is followed by exactly n bytes and a newline.
        let (header, rest) = stream.split_once("data ").expect("a data header");
        let (count, rest) = rest.split_once('\n').expect("a count");
        let count: usize = count.parse().expect("a number");
        assert_eq!(
            &rest.as_bytes()[..count],
            b"repo 000 commit 0000 on 2027-01-03\n"
        );

        // The timestamp is the date at noon UTC, computed rather than written
        // out, so the assertion cannot rot into a different epoch.
        let noon = options
            .first
            .and_hms_opt(12, 0, 0)
            .expect("a valid time")
            .and_utc()
            .timestamp();
        assert_eq!(
            header.lines().last(),
            Some(format!("committer {TEST_NAME} <{TEST_EMAIL}> {noon} +0000").as_str())
        );
    }

    #[test]
    fn two_runs_describe_the_same_fixture() {
        let options = Options::default();

        assert_eq!(
            fast_import_stream(3, &options),
            fast_import_stream(3, &options)
        );
        assert_eq!(describe(&options), describe(&options));
    }

    #[test]
    fn the_window_covers_the_span() {
        let options = Options {
            first: NaiveDate::from_ymd_opt(2027, 1, 3).expect("a date"),
            span_days: 7,
            ..Options::default()
        };

        let (from, to) = window(&options);

        assert_eq!(from, NaiveDate::from_ymd_opt(2027, 1, 3).expect("a date"));
        assert_eq!(to, NaiveDate::from_ymd_opt(2027, 1, 9).expect("a date"));
    }
}
