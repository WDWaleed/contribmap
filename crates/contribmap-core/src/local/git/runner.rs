//! Running `git` (D3).
//!
//! One runner, one place where the environment is fixed: prompts off (a clone
//! must never block waiting for a password), the pager off, quoted paths off (so
//! a non-ASCII filename comes back as itself), and signature display off (so a
//! signed commit's log line is not padded with verification output).
//!
//! The program is injectable so a test can substitute a stub and prove the
//! timeout actually fires.

use std::ffi::OsString;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use super::parse_log::{self, ParseError, RawCommit};

/// How long a `git` invocation may take before it is killed (D3, D16).
pub const DEFAULT_TIMEOUT_SECS: u64 = 60;

/// The log format: fields separated by 0x1f, records by NUL (`-z`).
///
/// `%s` is last on purpose. It is the only field that can contain the field
/// separator, and putting it last means a stray 0x1f lands inside the subject
/// rather than shifting every field after it.
const LOG_FORMAT: &str = "--format=%H%x1f%P%x1f%an%x1f%ae%x1f%aI%x1f%cI%x1f%S%x1f%s";

/// The arguments that define what the scan looks at (D4).
///
/// Local branches and remote-tracking branches, and nothing else: tags, stashes,
/// notes and replacement objects are excluded, so the scan shows what a push of
/// those branches would send rather than everything that exists.
const LOG_ARGS: [&str; 7] = [
    "--no-replace-objects",
    "log",
    "--branches",
    "--exclude=refs/remotes/*/HEAD",
    "--remotes",
    "--source",
    "-z",
];

/// What a successful `git` run produced.
#[derive(Debug, Clone)]
pub struct Output {
    /// Standard output, undecoded: git may emit bytes that are not UTF-8.
    pub stdout: Vec<u8>,
    /// Standard error, trimmed and decoded lossily.
    pub stderr: String,
}

impl Output {
    /// Standard output as text, replacing anything that is not UTF-8.
    #[must_use]
    pub fn stdout_lossy(&self) -> String {
        String::from_utf8_lossy(&self.stdout).into_owned()
    }
}

/// Why a `git` run failed.
#[derive(Debug, thiserror::Error)]
pub enum GitError {
    /// The program could not be started.
    #[error("git could not be run: {0}")]
    Spawn(String),
    /// It did not finish in time.
    #[error("git did not answer within {0} s")]
    Timeout(u64),
    /// It ran and failed.
    #[error("git {command} failed ({}): {stderr}", code.map_or_else(|| "no status".to_string(), |code| code.to_string()))]
    Failed {
        /// The subcommand that failed.
        command: String,
        /// The exit code, when there was one.
        code: Option<i32>,
        /// What git said.
        stderr: String,
    },
    /// The output was not what the format asks for.
    #[error("the log could not be read: {0}")]
    Parse(#[from] ParseError),
}

impl From<crate::process::Error> for GitError {
    fn from(error: crate::process::Error) -> Self {
        match error {
            crate::process::Error::Timeout(seconds) => GitError::Timeout(seconds),
            other => GitError::Spawn(other.to_string()),
        }
    }
}

/// Runs `git` in a repository.
#[derive(Debug, Clone)]
pub struct GitRunner {
    program: OsString,
    prefix: Vec<OsString>,
    timeout: Duration,
    /// How many times `git` has been spawned, so a cache hit can be proved.
    calls: Arc<AtomicUsize>,
}

impl Default for GitRunner {
    fn default() -> Self {
        Self {
            program: OsString::from("git"),
            prefix: Vec::new(),
            timeout: Duration::from_secs(DEFAULT_TIMEOUT_SECS),
            calls: Arc::new(AtomicUsize::new(0)),
        }
    }
}

impl GitRunner {
    /// A runner for a different program, with arguments prepended to every call.
    ///
    /// Only tests use this: it is how a stub takes `git`'s place.
    #[must_use]
    pub fn with_command(
        program: impl Into<OsString>,
        prefix: impl IntoIterator<Item = impl Into<OsString>>,
    ) -> Self {
        Self {
            program: program.into(),
            prefix: prefix.into_iter().map(Into::into).collect(),
            timeout: Duration::from_secs(DEFAULT_TIMEOUT_SECS),
            calls: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// How many `git` processes this runner has started.
    #[must_use]
    pub fn calls(&self) -> usize {
        self.calls.load(Ordering::Relaxed)
    }

    /// Replaces the timeout.
    #[must_use]
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Runs `git` in `repo` with `args`.
    ///
    /// # Errors
    ///
    /// [`GitError`] when git cannot be run, times out, or exits non-zero.
    pub fn run(&self, repo: &Path, args: &[&str]) -> Result<Output, GitError> {
        let mut command = Command::new(&self.program);
        command
            .args(&self.prefix)
            .arg("-C")
            .arg(repo)
            .args(["-c", "core.quotepath=false"])
            .args(["-c", "log.showSignature=false"])
            .args(args)
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_PAGER", "cat");

        self.calls.fetch_add(1, Ordering::Relaxed);
        let output = crate::process::run(&mut command, self.timeout)?;

        if !output.status.success() {
            return Err(GitError::Failed {
                command: args.first().copied().unwrap_or("(no command)").to_string(),
                code: output.status.code(),
                stderr: output.stderr_lossy(),
            });
        }

        let stderr = output.stderr_lossy();
        Ok(Output {
            stdout: output.stdout,
            stderr,
        })
    }

    /// Reads every commit the scan should see (D4).
    ///
    /// # Errors
    ///
    /// [`GitError`] from git, or [`GitError::Parse`] when the log is malformed.
    pub fn log(&self, repo: &Path) -> Result<Vec<RawCommit>, GitError> {
        let mut args: Vec<&str> = LOG_ARGS.to_vec();
        args.push(LOG_FORMAT);

        let output = self.run(repo, &args)?;
        Ok(parse_log::parse(&output.stdout)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use contribmap_testkit::gh::GhStub;
    use contribmap_testkit::repo::TestRepo;
    use tempfile::TempDir;

    #[test]
    fn a_timeout_kills_the_program_and_says_so() {
        // The stub is a script that ignores its arguments and sleeps; git's own
        // arguments are harmless to it.
        let dir = TempDir::new().expect("temporary directory");
        let stub = GhStub::slow(dir.path(), 5, "ignored").expect("a stub");
        let runner = GitRunner::with_command(stub.program(), stub.args())
            .with_timeout(Duration::from_millis(200));

        let error = runner
            .run(dir.path(), &["status"])
            .expect_err("the stub never answers");

        assert!(matches!(error, GitError::Timeout(_)), "{error}");
    }

    #[test]
    fn a_non_zero_exit_carries_what_git_said() {
        let dir = TempDir::new().expect("temporary directory");
        let stub = GhStub::fails(dir.path(), "fatal: not a git repository").expect("a stub");
        let runner = GitRunner::with_command(stub.program(), stub.args());

        let error = runner
            .run(dir.path(), &["status"])
            .expect_err("the stub fails");

        match error {
            GitError::Failed { code, stderr, .. } => {
                assert_eq!(code, Some(1));
                assert!(stderr.contains("not a git repository"), "{stderr}");
            }
            other => panic!("expected a failure, got {other}"),
        }
    }

    #[test]
    fn an_empty_repository_has_no_commits() {
        let repo = TestRepo::new().expect("a fixture");
        let commits = GitRunner::default().log(repo.path()).expect("an empty log");

        assert!(commits.is_empty(), "{commits:?}");
    }

    #[test]
    fn a_commit_is_read_from_a_real_repository() {
        let repo = TestRepo::new().expect("a fixture");
        let sha = repo
            .commit_at("first commit", "2026-12-10T17:20:56+05:00")
            .expect("a commit");

        let commits = GitRunner::default().log(repo.path()).expect("a log");

        assert_eq!(commits.len(), 1);
        assert_eq!(commits[0].sha, sha);
        assert_eq!(commits[0].subject, "first commit");
        assert_eq!(commits[0].author_email, "test@example.com");
        assert_eq!(
            commits[0].authored_at.to_string(),
            "2026-12-10 17:20:56 +05:00"
        );
        assert_eq!(commits[0].source_ref, "main", "git abbreviates the ref");
    }

    #[test]
    fn a_merge_is_marked_and_a_rebase_merge_is_not() {
        let repo = TestRepo::new().expect("a fixture");
        repo.commit_at("base", "2026-12-01T10:00:00+00:00")
            .expect("a commit");
        repo.branch("side").expect("a branch");
        repo.commit_at("side work", "2026-12-02T10:00:00+00:00")
            .expect("a commit");
        repo.checkout("main").expect("main");
        repo.commit_at("main work", "2026-12-03T10:00:00+00:00")
            .expect("a commit");
        repo.merge("side", "2026-12-04T10:00:00+00:00", true)
            .expect("a merge");

        let commits = GitRunner::default().log(repo.path()).expect("a log");
        let merges: Vec<_> = commits.iter().filter(|commit| commit.is_merge()).collect();

        assert_eq!(merges.len(), 1);
        assert_eq!(merges[0].subject, "merge");
    }

    #[test]
    fn a_stash_a_tag_only_commit_and_notes_never_appear() {
        let repo = TestRepo::new().expect("a fixture");
        repo.commit_at("visible", "2026-12-01T10:00:00+00:00")
            .expect("a commit");

        // A commit reachable only from a tag.
        repo.branch("temp").expect("a branch");
        repo.commit_at("tag only", "2026-12-02T10:00:00+00:00")
            .expect("a commit");
        repo.git(&["tag", "v1"]).expect("a tag");
        repo.checkout("main").expect("main");
        repo.git(&["branch", "-D", "temp"])
            .expect("delete the branch");

        // A stash.
        std::fs::write(repo.path().join("activity-1.log"), "stashed change\n").expect("a change");
        repo.git(&["stash", "push", "-m", "wip"]).expect("a stash");

        // A note.
        repo.git(&["notes", "add", "-m", "a note"]).expect("a note");

        let commits = GitRunner::default().log(repo.path()).expect("a log");

        assert_eq!(
            commits.len(),
            1,
            "{:?}",
            commits.iter().map(|c| &c.subject).collect::<Vec<_>>()
        );
        assert_eq!(commits[0].subject, "visible");
    }

    #[test]
    fn a_replacement_object_does_not_change_what_the_log_says() {
        let repo = TestRepo::new().expect("a fixture");
        let original = repo
            .commit_at("original", "2026-12-01T10:00:00+00:00")
            .expect("a commit");
        let replacement = repo
            .commit_at("replacement", "2026-12-02T10:00:00+00:00")
            .expect("a commit");
        repo.git(&["replace", &original, &replacement])
            .expect("a replacement");

        let commits = GitRunner::default().log(repo.path()).expect("a log");
        let replaced = commits
            .iter()
            .find(|commit| commit.sha == original)
            .expect("the original commit");

        assert_eq!(replaced.subject, "original");
    }

    #[test]
    fn a_second_remote_tracking_branch_is_included() {
        let repo = TestRepo::new().expect("a fixture");
        repo.commit_at("base", "2026-12-01T10:00:00+00:00")
            .expect("a commit");
        repo.init_bare_remote("second").expect("a second remote");

        repo.branch("feature").expect("a branch");
        let feature = repo
            .commit_at("on the second remote", "2026-12-05T10:00:00+00:00")
            .expect("a commit");
        repo.git(&["push", "second", "feature"]).expect("a push");
        repo.checkout("main").expect("main");
        // The local branch has to go, or git reports the commit as reached from
        // `refs/heads/feature` and the remote-tracking ref is never named.
        repo.git(&["branch", "-D", "feature"])
            .expect("delete the branch");
        repo.git(&["fetch", "second"]).expect("a fetch");

        let commits = GitRunner::default().log(repo.path()).expect("a log");
        let found = commits
            .iter()
            .find(|commit| commit.sha == feature)
            .expect("the pushed commit");

        assert_eq!(found.source_ref, "second/feature");
    }

    #[test]
    fn a_missing_program_is_reported_not_panicked() {
        let runner = GitRunner::with_command("contribmap-no-such-git", Vec::<OsString>::new());
        let dir = TempDir::new().expect("temporary directory");

        let error = runner
            .run(dir.path(), &["status"])
            .expect_err("there is no such program");

        assert!(matches!(error, GitError::Spawn(_)), "{error}");
    }
}
