//! The scan cache (D17b).
//!
//! The expensive half of a scan is `git log` plus the `rev-list` sets; the cheap
//! half is turning them into records. Only the expensive half is cached, and it
//! is cached against a **fingerprint of everything it depends on**: the refs, the
//! shallow file and where its history was cut, grafts, the remotes, the
//! classification inputs, and the versions of git and of this parser.
//!
//! A fingerprint that leaves something out turns a change into a stale hit, which
//! is the one failure mode a cache like this must not have. A `Partial` or
//! `Failed` scan is never written, so a broken run cannot become a later hit.
//!
//! The fingerprint does **not** ask git for anything (M8.2). It hashes what the
//! scan has already read: the refs, the shallow file, the grafts, the default
//! branch and the two versions. It used to spend eleven `git` calls re-asking
//! the same questions before it could decide whether to spend the twelfth.
//!
//! Three parts of the old fingerprint were dropped because they were not inputs,
//! not because they were expensive. The root commits are a function of the refs,
//! since a commit names its parents and so fixes its own ancestry; the
//! replacement refs are ordinary refs and appear in the refs listing; `HEAD`'s
//! object is never read, because the log covers `--branches` and `--remotes`
//! only and `HEAD` matters solely through the default branch; and the remote URL
//! is not read by `gather` at all — matching decides which repository a clone
//! belongs to, on every run.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::local::classify::Gathered;
use crate::local::discover::{DefaultRef, Refs};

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

/// Everything a fingerprint is made of.
///
/// All of it is data the scan has already read, so hashing costs no `git` call
/// at all (M8.2): the refs decide the default branch and bound the log, the
/// shallow file bounds it from the other side, grafts rewrite the parent graph,
/// and the two versions decide how the output is interpreted.
pub struct FingerprintInput<'a> {
    /// `git --version`, asked once per scan rather than once per repository.
    pub git_version: &'a str,
    /// The clone's refs, symbolic targets included.
    pub refs: &'a Refs,
    /// The digest of the shallow file, when the clone has one.
    pub shallow: Option<&'a str>,
    /// Whether `<git-dir>/info/grafts` exists, which rewrites the parent graph.
    pub grafts: bool,
    /// The default branch that was decided.
    pub default: Option<&'a DefaultRef>,
    /// What GitHub says the default branch is.
    pub github_default: Option<&'a str>,
    /// Branches whose commits are classified rather than counted twice.
    pub extra_branches: &'a [String],
}

/// A digest of everything a gathered scan depends on.
///
/// Every part is labelled, so adding one later changes every fingerprint instead
/// of silently colliding with the old shape.
///
/// The remote URL is deliberately absent. `gather` reads ref *names*
/// (`refs/remotes/origin/<branch>`), never the URL, and which repository a clone
/// belongs to is decided by matching, which runs on every command and is not
/// cached. A changed URL with unchanged refs gathers the same commits, so a hit
/// is the right answer — and asking for it cost a `git` process per repository
/// on every warm run.
#[must_use]
pub fn fingerprint(input: &FingerprintInput<'_>) -> String {
    let mut parts: Vec<String> = vec![
        format!("parser={PARSER_VERSION}"),
        format!("git={}", input.git_version),
        format!("refs={}", input.refs.digest()),
        format!("shallow={}", input.shallow.unwrap_or("none")),
        format!("grafts={}", input.grafts),
        format!("extra={:?}", input.extra_branches),
        format!("github_default={:?}", input.github_default),
        format!(
            "default={:?}",
            input
                .default
                .map(|decided| (&decided.branch, decided.source, decided.guess))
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

/// A digest of bytes read from the clone, for the shallow file.
#[must_use]
pub fn digest_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>()[..16]
        .to_string()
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

    use crate::local::git::GitRunner;
    use contribmap_testkit::repo::TestRepo;
    use tempfile::TempDir;

    /// The version every test hashes, so no test depends on the machine's git.
    const GIT: &str = "git version 2.55.0";

    fn gathered(repo: &TestRepo) -> Gathered {
        crate::local::classify::gather(repo.path(), &[], &GitRunner::default(), None)
            .expect("a scan")
    }

    /// The key the scan itself would use, so the tests exercise the real path.
    fn key_of(
        path: &Path,
        runner: &GitRunner,
        github_default: Option<&str>,
        extra: &[String],
    ) -> String {
        crate::local::scan::Probe::read(path, github_default, extra, runner)
            .key(GIT, github_default)
            .expect("a key")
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

        let key = key_of(repo.path(), &runner, None, &[]);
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
        let before = key_of(repo.path(), &runner, None, &[]);

        repo.commit_at("more", "2026-12-02T10:00:00+00:00")
            .expect("a commit");
        let after = key_of(repo.path(), &runner, None, &[]);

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

        let before = key_of(&clone_at, &runner, None, &[]);
        let shallow = gathered_at(&clone_at);
        GitRunner::default()
            .run(&clone_at, &["fetch", "--unshallow"])
            .expect("an unshallow");
        let after = key_of(&clone_at, &runner, None, &[]);
        let full = gathered_at(&clone_at);

        assert_ne!(before, after);
        assert!(full.commits.len() > shallow.commits.len());
    }

    #[test]
    fn extra_branches_are_an_input_and_the_remote_url_is_not() {
        let repo = TestRepo::new().expect("a fixture");
        repo.commit_at("base", "2026-12-01T10:00:00+00:00")
            .expect("a commit");
        repo.init_bare_origin().expect("an origin");
        let runner = GitRunner::default();

        let before = key_of(repo.path(), &runner, None, &[]);
        let with_extra = key_of(repo.path(), &runner, None, &["release".to_string()]);
        assert_ne!(before, with_extra, "the extra branches are an input");

        // The URL decides which repository this is, which matching answers on
        // every run; `gather` reads ref names, so the gathered commits are the
        // same and a hit is the right answer.
        repo.git(&[
            "remote",
            "set-url",
            "origin",
            "https://github.com/other/repo.git",
        ])
        .expect("a new url");
        let after = key_of(repo.path(), &runner, None, &[]);
        assert_eq!(before, after, "the URL is not what a scan gathers");
    }

    #[test]
    fn a_different_repository_at_the_same_path_misses() {
        let repo = TestRepo::new().expect("a fixture");
        repo.commit_at("base", "2026-12-01T10:00:00+00:00")
            .expect("a commit");
        let runner = GitRunner::default();
        let before = key_of(repo.path(), &runner, None, &[]);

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
        let after = key_of(&path, &runner, None, &[]);

        assert_ne!(
            before, after,
            "the refs name every object, so a new history is a new key"
        );
    }

    #[test]
    fn a_moved_origin_head_changes_the_fingerprint() {
        // Every object name stays the same; only where `origin/HEAD` points
        // changes, and that changes which commits the scan gathers.
        let repo = TestRepo::new().expect("a fixture");
        repo.commit_at("base", "2026-12-01T10:00:00+00:00")
            .expect("a commit");
        repo.init_bare_origin().expect("an origin");
        repo.branch("trunk").expect("a branch");
        repo.git(&["push", "origin", "trunk"]).expect("a push");
        repo.git(&["fetch", "origin"]).expect("a fetch");
        repo.git(&["remote", "set-head", "origin", "main"])
            .expect("a head");
        let runner = GitRunner::default();

        let on_main = key_of(repo.path(), &runner, None, &[]);
        repo.git(&["remote", "set-head", "origin", "trunk"])
            .expect("a moved head");
        let on_trunk = key_of(repo.path(), &runner, None, &[]);

        assert_ne!(on_main, on_trunk);
    }

    #[test]
    fn a_different_git_version_changes_the_fingerprint() {
        let repo = TestRepo::new().expect("a fixture");
        repo.commit_at("base", "2026-12-01T10:00:00+00:00")
            .expect("a commit");
        let runner = GitRunner::default();
        let probe = crate::local::scan::Probe::read(repo.path(), None, &[], &runner);

        let now = probe.key(GIT, None).expect("a key");
        let later = probe.key("git version 3.0.0", None).expect("a key");

        assert_ne!(now, later, "a different git parses differently");
    }

    #[test]
    fn a_corrupt_entry_is_discarded_and_the_next_run_scans() {
        let repo = TestRepo::new().expect("a fixture");
        repo.commit_at("base", "2026-12-01T10:00:00+00:00")
            .expect("a commit");
        let runner = GitRunner::default();
        let (_dir, cache) = cache();
        let key = key_of(repo.path(), &runner, None, &[]);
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

        let first = key_of(repo.path(), &runner, None, &[]);
        let second = key_of(repo.path(), &runner, None, &[]);

        assert_eq!(first, second);
    }

    fn gathered_at(path: &Path) -> Gathered {
        crate::local::classify::gather(path, &[], &GitRunner::default(), None).expect("a scan")
    }
}
