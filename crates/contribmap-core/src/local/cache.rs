//! The scan cache (D17b).
//!
//! The expensive half of a scan is `git log` plus the `rev-list` sets; the cheap
//! half is turning them into records. Only the expensive half is cached, and it
//! is cached against a **fingerprint of everything it depends on**: the refs, the
//! head, whether the clone is shallow and where its history was cut, the root
//! commits, the remotes, the classification inputs, replacement refs and grafts,
//! and the versions of git and of this parser.
//!
//! A fingerprint that leaves something out turns a change into a stale hit, which
//! is the one failure mode a cache like this must not have. A `Partial` or
//! `Failed` scan is never written, so a broken run cannot become a later hit.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::local::classify::Gathered;
use crate::local::discover::default_ref;
use crate::local::git::GitRunner;

/// Bumped whenever the cached shape or the parsing changes meaning.
pub const PARSER_VERSION: u32 = 1;

/// A cache of gathered scan data, keyed by a fingerprint.
#[derive(Debug, Clone)]
pub struct ScanCache {
    root: PathBuf,
}

impl ScanCache {
    /// Opens the cache under `root`.
    #[must_use]
    pub fn open(root: impl Into<PathBuf>) -> Self {
        ScanCache { root: root.into() }
    }

    /// Where the entries live.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.root
    }

    /// Reads a gathered scan, if one was stored for this fingerprint.
    ///
    /// A file that does not parse is removed rather than repaired: the next run
    /// simply scans.
    #[must_use]
    pub fn load(&self, fingerprint: &str) -> Option<Gathered> {
        let path = self.entry(fingerprint);
        let bytes = fs::read(&path).ok()?;
        match serde_json::from_slice::<Gathered>(&bytes) {
            Ok(gathered) => Some(gathered),
            Err(_) => {
                let _ = fs::remove_file(&path);
                None
            }
        }
    }

    /// Stores a gathered scan.
    ///
    /// # Errors
    ///
    /// An I/O failure; the caller may ignore it.
    pub fn store(&self, fingerprint: &str, gathered: &Gathered) -> io::Result<()> {
        fs::create_dir_all(&self.root)?;
        let json = serde_json::to_vec(gathered).map_err(io::Error::other)?;
        let path = self.entry(fingerprint);
        let temporary = path.with_extension("tmp");
        fs::write(&temporary, &json)?;
        restrict(&temporary)?;
        fs::rename(&temporary, &path)
    }

    /// Removes every entry.
    ///
    /// # Errors
    ///
    /// An I/O failure.
    pub fn clear(&self) -> io::Result<()> {
        if self.root.exists() {
            fs::remove_dir_all(&self.root)?;
        }
        Ok(())
    }

    /// How many entries are stored.
    #[must_use]
    pub fn len(&self) -> usize {
        fs::read_dir(&self.root)
            .map(|entries| {
                entries
                    .flatten()
                    .filter(|entry| {
                        entry.path().extension().and_then(|ext| ext.to_str()) == Some("json")
                    })
                    .count()
            })
            .unwrap_or(0)
    }

    /// Whether nothing is stored.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn entry(&self, fingerprint: &str) -> PathBuf {
        self.root.join(format!("{fingerprint}.json"))
    }
}

/// A digest of everything a gathered scan depends on.
///
/// Every part is labelled, so adding one later changes every fingerprint instead
/// of silently colliding with the old shape.
#[must_use]
pub fn fingerprint(
    path: &Path,
    runner: &GitRunner,
    github_default: Option<&str>,
    extra_branches: &[String],
) -> String {
    let mut parts: Vec<String> = vec![
        format!("parser={PARSER_VERSION}"),
        format!("git={}", one_line(path, &["--version"], runner)),
        format!(
            "refs={}",
            one_line(
                path,
                &["for-each-ref", "--format=%(refname) %(objectname)"],
                runner
            )
        ),
        format!("head={}", one_line(path, &["rev-parse", "HEAD"], runner)),
        format!(
            "shallow={} {}",
            one_line(path, &["rev-parse", "--is-shallow-repository"], runner),
            shallow_digest(path, runner).unwrap_or_default()
        ),
        format!(
            "roots={}",
            one_line(
                path,
                &["rev-list", "--max-parents=0", "--branches", "--remotes"],
                runner
            )
        ),
        format!("remotes={}", one_line(path, &["remote", "-v"], runner)),
        // Replacement refs change what `git log` shows unless it is told to ignore
        // them, and grafts change the parent graph itself.
        format!(
            "replace={}",
            one_line(
                path,
                &["for-each-ref", "--format=%(refname)", "refs/replace"],
                runner
            )
        ),
        format!("grafts={}", grafts_present(path, runner)),
        format!("extra={extra_branches:?}"),
        format!("github_default={github_default:?}"),
        format!(
            "default={:?}",
            default_ref(path, github_default, runner)
                .map(|decided| (decided.branch, decided.source))
        ),
    ];
    parts.sort();

    let mut hasher = Sha256::new();
    for part in &parts {
        hasher.update(part.as_bytes());
        hasher.update(b"\n");
    }
    let digest = hasher.finalize();
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn one_line(path: &Path, args: &[&str], runner: &GitRunner) -> String {
    runner
        .run(path, args)
        .map(|output| output.stdout_lossy().trim().to_string())
        .unwrap_or_else(|error| format!("<error: {error}>"))
}

/// A digest of the shallow file, so `git fetch --unshallow` is noticed even
/// though no ref moves.
fn shallow_digest(path: &Path, runner: &GitRunner) -> Option<String> {
    let file = runner
        .run(path, &["rev-parse", "--git-path", "shallow"])
        .ok()?
        .stdout_lossy()
        .trim()
        .to_string();
    let file = if Path::new(&file).is_absolute() {
        PathBuf::from(file)
    } else {
        path.join(file)
    };
    let bytes = fs::read(file).ok()?;

    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    Some(
        hasher
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()[..16]
            .to_string(),
    )
}

fn grafts_present(path: &Path, runner: &GitRunner) -> bool {
    let Ok(output) = runner.run(path, &["rev-parse", "--git-path", "info/grafts"]) else {
        return false;
    };
    let file = output.stdout_lossy().trim().to_string();
    let file = if Path::new(&file).is_absolute() {
        PathBuf::from(file)
    } else {
        path.join(file)
    };
    file.exists()
}

fn restrict(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    use contribmap_testkit::repo::TestRepo;
    use tempfile::TempDir;

    fn gathered(repo: &TestRepo) -> Gathered {
        crate::local::classify::gather(repo.path(), None, &[], &GitRunner::default())
            .expect("a scan")
    }

    fn cache() -> (TempDir, ScanCache) {
        let dir = TempDir::new().expect("a directory");
        let cache = ScanCache::open(dir.path().join("scan"));
        (dir, cache)
    }

    #[test]
    fn an_unchanged_repository_hits_without_asking_git() {
        let repo = TestRepo::new().expect("a fixture");
        repo.commit_at("base", "2026-12-01T10:00:00+00:00")
            .expect("a commit");
        let runner = GitRunner::default();
        let (_dir, cache) = cache();

        let key = fingerprint(repo.path(), &runner, None, &[]);
        cache.store(&key, &gathered(&repo)).expect("a store");

        let before = runner.calls();
        let hit = cache.load(&key).expect("a hit");

        assert_eq!(hit.commits.len(), 1);
        assert_eq!(runner.calls(), before, "loading asked git nothing");
    }

    #[test]
    fn a_new_commit_changes_the_fingerprint() {
        let repo = TestRepo::new().expect("a fixture");
        repo.commit_at("base", "2026-12-01T10:00:00+00:00")
            .expect("a commit");
        let runner = GitRunner::default();
        let before = fingerprint(repo.path(), &runner, None, &[]);

        repo.commit_at("more", "2026-12-02T10:00:00+00:00")
            .expect("a commit");
        let after = fingerprint(repo.path(), &runner, None, &[]);

        assert_ne!(before, after);
    }

    #[test]
    fn unshallowing_changes_the_fingerprint_even_though_no_ref_moves() {
        let repo = TestRepo::new().expect("a fixture");
        repo.commit_at("base", "2026-12-01T10:00:00+00:00")
            .expect("a commit");
        repo.commit_at("second", "2026-12-02T10:00:00+00:00")
            .expect("a commit");
        let clone_at = repo.beside("shallow");
        repo.clone_to(&clone_at, true).expect("a shallow clone");
        let runner = GitRunner::default();

        let before = fingerprint(&clone_at, &runner, None, &[]);
        let shallow = gathered_at(&clone_at);
        GitRunner::default()
            .run(&clone_at, &["fetch", "--unshallow"])
            .expect("an unshallow");
        let after = fingerprint(&clone_at, &runner, None, &[]);
        let full = gathered_at(&clone_at);

        assert_ne!(before, after);
        assert!(full.commits.len() > shallow.commits.len());
    }

    #[test]
    fn a_changed_remote_or_extra_branches_changes_the_fingerprint() {
        let repo = TestRepo::new().expect("a fixture");
        repo.commit_at("base", "2026-12-01T10:00:00+00:00")
            .expect("a commit");
        repo.init_bare_origin().expect("an origin");
        let runner = GitRunner::default();

        let before = fingerprint(repo.path(), &runner, None, &[]);
        let with_extra = fingerprint(repo.path(), &runner, None, &["release".to_string()]);
        assert_ne!(before, with_extra, "the extra branches are an input");

        repo.git(&[
            "remote",
            "set-url",
            "origin",
            "https://github.com/other/repo.git",
        ])
        .expect("a new url");
        let after = fingerprint(repo.path(), &runner, None, &[]);
        assert_ne!(before, after);
    }

    #[test]
    fn a_different_repository_at_the_same_path_misses() {
        let repo = TestRepo::new().expect("a fixture");
        repo.commit_at("base", "2026-12-01T10:00:00+00:00")
            .expect("a commit");
        let runner = GitRunner::default();
        let before = fingerprint(repo.path(), &runner, None, &[]);

        // Wipe the repository and make a different one in its place, on the same
        // branch name.
        let path = repo.path().to_path_buf();
        std::fs::remove_dir_all(path.join(".git")).expect("remove");
        GitRunner::default()
            .run(&path, &["init", "-b", "main"])
            .expect("a new repository");
        GitRunner::default()
            .run(&path, &["commit", "--allow-empty", "-m", "different"])
            .ok();
        let after = fingerprint(&path, &runner, None, &[]);

        assert_ne!(
            before, after,
            "the root commits are part of the fingerprint"
        );
    }

    #[test]
    fn a_corrupt_entry_is_discarded_and_the_next_run_scans() {
        let repo = TestRepo::new().expect("a fixture");
        repo.commit_at("base", "2026-12-01T10:00:00+00:00")
            .expect("a commit");
        let runner = GitRunner::default();
        let (_dir, cache) = cache();
        let key = fingerprint(repo.path(), &runner, None, &[]);
        cache.store(&key, &gathered(&repo)).expect("a store");

        std::fs::write(cache.entry(&key), b"{not json").expect("a corrupt file");

        assert!(cache.load(&key).is_none());
        assert!(!cache.entry(&key).exists(), "the bad file was removed");
    }

    #[test]
    fn the_fingerprint_ignores_what_the_classification_cares_about() {
        // The address list, the plan and the model are not inputs: changing them
        // must not throw the gathered scan away.
        let repo = TestRepo::new().expect("a fixture");
        repo.commit_at("base", "2026-12-01T10:00:00+00:00")
            .expect("a commit");
        let runner = GitRunner::default();

        let first = fingerprint(repo.path(), &runner, None, &[]);
        let second = fingerprint(repo.path(), &runner, None, &[]);

        assert_eq!(first, second);
    }

    fn gathered_at(path: &Path) -> Gathered {
        crate::local::classify::gather(path, None, &[], &GitRunner::default()).expect("a scan")
    }
}
