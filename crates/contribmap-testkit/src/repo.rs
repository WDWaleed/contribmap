//! A throwaway repository for tests (§6.3).
//!
//! Every later milestone needs repositories with awkward shapes: merges of both
//! kinds, unpushed commits, future dates, offsets that disagree with UTC, a
//! detached head, a shallow clone, a worktree. Building them by hand in each test
//! is how a suite becomes unreadable, so they are built here once.
//!
//! The environment is isolated from the host on purpose: no system config, an
//! empty global config, `HOME` pointed at a temporary directory and prompts
//! disabled. A test must not read — or write — the developer's own git settings.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use tempfile::TempDir;

/// The identity every fixture commit is written with, unless a test changes it.
pub const TEST_NAME: &str = "Contribmap Test";
/// The address every fixture commit is written with.
pub const TEST_EMAIL: &str = "test@example.com";

/// A fixture repository.
#[derive(Debug)]
pub struct TestRepo {
    root: TempDir,
    path: PathBuf,
    home: TempDir,
    global_config: PathBuf,
    /// Counts commits, so each one writes its own file.
    ///
    /// A single shared file would make every branch that commits conflict with
    /// every other, and a fixture that cannot merge is not much of a fixture.
    commits: std::cell::Cell<u32>,
}

impl TestRepo {
    /// Creates an empty repository on `main`.
    ///
    /// # Errors
    ///
    /// [`Error`] when git cannot be run.
    pub fn new() -> Result<Self, Error> {
        let root = TempDir::new().map_err(Error::io)?;
        let home = TempDir::new().map_err(Error::io)?;
        let global_config = home.path().join("gitconfig");
        fs::write(&global_config, b"").map_err(Error::io)?;

        let path = root.path().join("repo");
        fs::create_dir(&path).map_err(Error::io)?;

        let repo = TestRepo {
            root,
            path,
            home,
            global_config,
            commits: std::cell::Cell::new(0),
        };
        repo.git(&["init", "-b", "main"])?;
        repo.git(&["config", "user.name", TEST_NAME])?;
        repo.git(&["config", "user.email", TEST_EMAIL])?;
        Ok(repo)
    }

    /// Where the working tree is.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// A path inside the fixture's root, beside the repository.
    #[must_use]
    pub fn beside(&self, name: &str) -> PathBuf {
        self.root.path().join(name)
    }

    /// Runs git in the repository and returns its standard output.
    ///
    /// # Errors
    ///
    /// [`Error::Git`] when git exits non-zero, carrying what it said.
    pub fn git(&self, args: &[&str]) -> Result<String, Error> {
        self.git_with(args, &[])
    }

    /// Runs git with extra environment variables.
    ///
    /// # Errors
    ///
    /// [`Error::Git`] when git exits non-zero.
    pub fn git_with(&self, args: &[&str], env: &[(&str, &str)]) -> Result<String, Error> {
        let mut command = self.command();
        command.args(args);
        for (name, value) in env {
            command.env(name, value);
        }

        let output = command.output().map_err(Error::io)?;
        if !output.status.success() {
            return Err(Error::Git {
                args: args.join(" "),
                stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
            });
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    /// Writes a file and commits it, dated now.
    ///
    /// # Errors
    ///
    /// [`Error`] when git cannot be run.
    pub fn commit(&self, subject: &str) -> Result<String, Error> {
        self.commit_at(subject, "2026-01-01T12:00:00+00:00")
    }

    /// Runs git with raw bytes on standard input (M8.1).
    ///
    /// Needed for the cases a `&str` cannot express: a commit whose message or
    /// author name is not UTF-8, written as a real object rather than a
    /// replacement character. Returns the raw standard output, because the
    /// answer may be a hash of bytes that are not text.
    ///
    /// # Errors
    ///
    /// [`Error::Git`] when git exits non-zero.
    pub fn git_stdin(&self, args: &[&str], stdin: &[u8]) -> Result<Vec<u8>, Error> {
        use std::io::Write as _;

        let mut child = self
            .command()
            .args(args)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .map_err(Error::io)?;

        child
            .stdin
            .take()
            .ok_or_else(|| Error::Io("git took no stdin".to_string()))?
            .write_all(stdin)
            .map_err(Error::io)?;

        let output = child.wait_with_output().map_err(Error::io)?;
        if !output.status.success() {
            return Err(Error::Git {
                args: args.join(" "),
                stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
            });
        }
        Ok(output.stdout)
    }

    /// Adds a commit whose message and author name are arbitrary bytes (M8.1).
    ///
    /// The commit is built as an object with `hash-object -t commit` and then
    /// pointed at by the current branch, so nothing in the path decodes the
    /// bytes as text. `when` must be the git raw date format
    /// (`<unix seconds> <+hhmm>`).
    ///
    /// # Errors
    ///
    /// [`Error`] when git cannot be run.
    pub fn commit_bytes(
        &self,
        message: &[u8],
        author_name: &[u8],
        when: &str,
    ) -> Result<String, Error> {
        let tree = self.git(&["write-tree"])?.trim().to_string();
        let parent = self.git(&["rev-parse", "HEAD"]).ok();
        let parent = parent.map(|sha| sha.trim().to_string());

        let mut object = Vec::new();
        object.extend_from_slice(b"tree ");
        object.extend_from_slice(tree.as_bytes());
        object.push(b'\n');
        if let Some(parent) = &parent {
            object.extend_from_slice(b"parent ");
            object.extend_from_slice(parent.as_bytes());
            object.push(b'\n');
        }
        object.extend_from_slice(b"author ");
        object.extend_from_slice(author_name);
        object.extend_from_slice(b" <");
        object.extend_from_slice(TEST_EMAIL.as_bytes());
        object.extend_from_slice(b"> ");
        object.extend_from_slice(when.as_bytes());
        object.push(b'\n');
        object.extend_from_slice(b"committer ");
        object.extend_from_slice(TEST_NAME.as_bytes());
        object.extend_from_slice(b" <");
        object.extend_from_slice(TEST_EMAIL.as_bytes());
        object.extend_from_slice(b"> ");
        object.extend_from_slice(when.as_bytes());
        object.extend_from_slice(b"\n\n");
        object.extend_from_slice(message);
        object.push(b'\n');

        let written = self.git_stdin(&["hash-object", "-w", "-t", "commit", "--stdin"], &object)?;
        let sha = String::from_utf8_lossy(&written).trim().to_string();
        self.git(&["update-ref", "refs/heads/main", &sha])?;
        self.git(&["reset", "--hard", &sha])?;
        Ok(sha)
    }

    /// Writes a file and commits it with a chosen author and committer date.
    ///
    /// `when` is anything git accepts, for example `2026-12-10T17:20:56+05:00`.
    ///
    /// # Errors
    ///
    /// [`Error`] when git cannot be run.
    pub fn commit_at(&self, subject: &str, when: &str) -> Result<String, Error> {
        let index = self.commits.get() + 1;
        self.commits.set(index);
        let name = format!("activity-{index}.log");
        fs::write(self.path.join(&name), format!("{subject}\n")).map_err(Error::io)?;

        self.git(&["add", &name])?;
        self.git_with(
            &["commit", "-m", subject],
            &[("GIT_AUTHOR_DATE", when), ("GIT_COMMITTER_DATE", when)],
        )?;
        self.head()
    }

    /// The current commit hash.
    ///
    /// # Errors
    ///
    /// [`Error`] when git cannot be run.
    pub fn head(&self) -> Result<String, Error> {
        Ok(self.git(&["rev-parse", "HEAD"])?.trim().to_string())
    }

    /// Creates and checks out a branch.
    ///
    /// # Errors
    ///
    /// [`Error`] when git cannot be run.
    pub fn branch(&self, name: &str) -> Result<(), Error> {
        self.git(&["checkout", "-b", name])?;
        Ok(())
    }

    /// Checks out an existing ref.
    ///
    /// # Errors
    ///
    /// [`Error`] when git cannot be run.
    pub fn checkout(&self, name: &str) -> Result<(), Error> {
        self.git(&["checkout", name])?;
        Ok(())
    }

    /// Merges `branch` into the current one.
    ///
    /// `no_ff` forces a merge commit; otherwise git may fast-forward.
    ///
    /// # Errors
    ///
    /// [`Error`] when git cannot be run.
    pub fn merge(&self, branch: &str, when: &str, no_ff: bool) -> Result<String, Error> {
        let args = if no_ff {
            vec!["merge", "--no-ff", "-m", "merge", branch]
        } else {
            vec!["merge", branch]
        };
        self.git_with(
            &args,
            &[("GIT_AUTHOR_DATE", when), ("GIT_COMMITTER_DATE", when)],
        )?;
        self.head()
    }

    /// Merges `branch` and then rewrites history so the result looks rebased.
    ///
    /// A rebase-style merge leaves one linear history, which is what a
    /// squash-and-rebase workflow produces.
    ///
    /// # Errors
    ///
    /// [`Error`] when git cannot be run.
    pub fn rebase_style_merge(&self, branch: &str, when: &str) -> Result<String, Error> {
        self.git_with(
            &["rebase", branch],
            &[("GIT_AUTHOR_DATE", when), ("GIT_COMMITTER_DATE", when)],
        )?;
        self.head()
    }

    /// Adds a remote pointing at a local path.
    ///
    /// # Errors
    ///
    /// [`Error`] when git cannot be run.
    pub fn add_remote(&self, name: &str, url: &Path) -> Result<(), Error> {
        self.git(&["remote", "add", name, &url.to_string_lossy()])?;
        Ok(())
    }

    /// Creates a bare repository beside this one and makes it `origin`.
    ///
    /// The bare repository gets `origin/HEAD` after the first push, which is what
    /// makes the default branch discoverable without guessing.
    ///
    /// # Errors
    ///
    /// [`Error`] when git cannot be run.
    pub fn init_bare_origin(&self) -> Result<PathBuf, Error> {
        let bare = self.beside("origin.git");
        run_plain(&["init", "--bare", "-b", "main", &bare.to_string_lossy()])?;
        self.add_remote("origin", &bare)?;
        self.git(&["push", "-u", "origin", "main"])?;
        self.git(&["remote", "set-head", "origin", "main"])?;
        Ok(bare)
    }

    /// Creates a second bare repository beside this one.
    ///
    /// # Errors
    ///
    /// [`Error`] when git cannot be run.
    pub fn init_bare_remote(&self, name: &str) -> Result<PathBuf, Error> {
        let bare = self.beside(&format!("{name}.git"));
        run_plain(&["init", "--bare", "-b", "main", &bare.to_string_lossy()])?;
        self.add_remote(name, &bare)?;
        Ok(bare)
    }

    /// Pushes the current branch to `origin`.
    ///
    /// # Errors
    ///
    /// [`Error`] when git cannot be run.
    pub fn push(&self) -> Result<(), Error> {
        self.git(&["push", "origin", "HEAD"])?;
        Ok(())
    }

    /// Detaches the head at the current commit.
    ///
    /// # Errors
    ///
    /// [`Error`] when git cannot be run.
    pub fn detach(&self) -> Result<(), Error> {
        self.git(&["checkout", "--detach"])?;
        Ok(())
    }

    /// Clones this repository into `into`, optionally shallow.
    ///
    /// # Errors
    ///
    /// [`Error`] when git cannot be run.
    pub fn clone_to(&self, into: &Path, shallow: bool) -> Result<(), Error> {
        let source = self.path.to_string_lossy().to_string();
        let target = into.to_string_lossy().to_string();
        let mut args: Vec<&str> = vec!["clone"];
        if shallow {
            // A local clone hardlinks and ignores `--depth` unless `--no-local`
            // is given, so the shallow clone would quietly be a full one.
            args.extend(["--depth", "1", "--no-local"]);
        }
        args.push(&source);
        args.push(&target);
        run_plain(&args)?;
        Ok(())
    }

    /// Adds a worktree for `branch` at `into`.
    ///
    /// # Errors
    ///
    /// [`Error`] when git cannot be run.
    pub fn add_worktree(&self, into: &Path, branch: &str) -> Result<(), Error> {
        self.git(&["worktree", "add", "-b", branch, &into.to_string_lossy()])?;
        Ok(())
    }

    fn command(&self) -> Command {
        let mut command = Command::new("git");
        command
            .arg("-C")
            .arg(&self.path)
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", &self.global_config)
            .env("HOME", self.home.path())
            .env("USERPROFILE", self.home.path())
            .env("GIT_AUTHOR_NAME", TEST_NAME)
            .env("GIT_AUTHOR_EMAIL", TEST_EMAIL)
            .env("GIT_COMMITTER_NAME", TEST_NAME)
            .env("GIT_COMMITTER_EMAIL", TEST_EMAIL);
        command
    }
}

/// Runs git outside any repository.
fn run_plain(args: &[&str]) -> Result<String, Error> {
    let output = Command::new("git")
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .map_err(Error::io)?;
    if !output.status.success() {
        return Err(Error::Git {
            args: args.join(" "),
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        });
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Why a fixture could not be built.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The filesystem refused.
    #[error("{0}")]
    Io(String),
    /// Git refused.
    #[error("git {args} failed: {stderr}")]
    Git {
        /// What was run.
        args: String,
        /// What it said.
        stderr: String,
    },
}

impl Error {
    pub(crate) fn io(error: std::io::Error) -> Self {
        Error::Io(error.to_string())
    }
}

/// Whether `git` is on this machine, for a test that must skip rather than fail.
#[must_use]
pub fn git_is_available() -> bool {
    Command::new("git")
        .arg("--version")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}
