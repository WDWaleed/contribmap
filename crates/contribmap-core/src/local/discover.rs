//! Finding the clones (D8, D17c).
//!
//! The walk is the one operation that touches the whole disk, so it happens once
//! and its result is cached: which path is a clone, and what remote it points at.
//! Later runs re-validate the cached paths — still a repository? still the same
//! remote? — and walk again only when told to, when the configured roots change,
//! or when a cached path has disappeared.
//!
//! A clone is recognised by a `.git` directory *or* a `.git` file: the file is
//! what a worktree and a submodule have. Linked worktrees of the same repository
//! are collapsed with `git rev-parse --git-common-dir`, because scanning the same
//! commits twice would double every count.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use globset::{Glob, GlobSet, GlobSetBuilder};
use ignore::WalkBuilder;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::local::git::{GitError, GitRunner};
use crate::local::identity::{match_remote, normalise_remote};
use crate::model::RepoKey;

/// What to walk, and how.
#[derive(Debug, Clone)]
pub struct Request {
    /// The folders to walk.
    pub roots: Vec<PathBuf>,
    /// How deep to go below each root.
    pub max_depth: usize,
    /// Glob patterns pruned during the walk.
    pub exclude_globs: Vec<String>,
    /// Paths to include whether or not the walk finds them.
    pub explicit: Vec<PathBuf>,
}

/// What one walk found.
#[derive(Debug, Clone, Default)]
pub struct Walk {
    /// Every clone root, in the order it was found.
    pub paths: Vec<PathBuf>,
    /// How many directories were looked at.
    pub visited: usize,
    /// How many bare repositories were passed over.
    pub bare: usize,
    /// Directories that could not be read.
    pub errors: Vec<String>,
    /// How long it took.
    pub duration: Duration,
}

/// Walks `request` for clone roots.
#[must_use]
pub fn walk(request: &Request) -> Walk {
    let started = Instant::now();
    let exclusions = Arc::new(build_globset(&request.exclude_globs));

    // The walker's filter closure must be `Send + Sync + 'static`, so the
    // counters are atomic and the lists live behind a mutex in an `Arc` that each
    // root's closure clones.
    let found: Arc<Mutex<Vec<PathBuf>>> = Arc::new(Mutex::new(Vec::new()));
    let visited = Arc::new(AtomicUsize::new(0));
    let bare = Arc::new(AtomicUsize::new(0));
    let errors: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));

    for root in &request.roots {
        let found = Arc::clone(&found);
        let visited = Arc::clone(&visited);
        let bare = Arc::clone(&bare);
        let errors = Arc::clone(&errors);
        let exclusions = Arc::clone(&exclusions);

        let walker = WalkBuilder::new(root)
            .max_depth(Some(request.max_depth))
            // A symlink loop is a hang, not a discovery.
            .follow_links(false)
            // The repository's own ignore rules must not hide a clone from the
            // tool: `target/` being ignored says nothing about what is a repo.
            .git_ignore(false)
            .git_global(false)
            .git_exclude(false)
            .hidden(false)
            .filter_entry(move |entry| {
                if !entry.file_type().is_some_and(|kind| kind.is_dir()) {
                    return true;
                }
                visited.fetch_add(1, Ordering::Relaxed);

                let path = entry.path();
                if exclusions
                    .as_ref()
                    .as_ref()
                    .is_some_and(|set| set.is_match(path))
                {
                    return false;
                }
                if is_bare(path) {
                    bare.fetch_add(1, Ordering::Relaxed);
                    return false;
                }
                if is_clone(path) {
                    if let Ok(mut found) = found.lock() {
                        found.push(path.to_path_buf());
                    }
                    // Stop here: a repository inside a repository is a submodule
                    // or a vendored copy, and its commits belong to its own scan.
                    return false;
                }
                true
            })
            .build();

        for entry in walker {
            if let Err(error) = entry {
                if let Ok(mut errors) = errors.lock() {
                    errors.push(error.to_string());
                }
            }
        }
    }

    let mut paths = found
        .lock()
        .map(|mut found| std::mem::take(&mut *found))
        .unwrap_or_default();
    for explicit in &request.explicit {
        if is_clone(explicit) && !paths.iter().any(|path| path == explicit) {
            paths.push(explicit.clone());
        }
    }

    Walk {
        paths,
        visited: visited.load(Ordering::Relaxed),
        bare: bare.load(Ordering::Relaxed),
        errors: errors
            .lock()
            .map(|mut errors| std::mem::take(&mut *errors))
            .unwrap_or_default(),
        duration: started.elapsed(),
    }
}

/// Whether `path` is a clone: it has a `.git` directory or a `.git` file.
#[must_use]
pub fn is_clone(path: &Path) -> bool {
    path.join(".git").exists()
}

/// Whether `path` is a bare repository.
///
/// A bare repository has no working tree and no `.git`: it is the shape of a
/// server-side repository, and there is nothing to scan.
#[must_use]
pub fn is_bare(path: &Path) -> bool {
    path.join("HEAD").is_file()
        && path.join("objects").is_dir()
        && path.join("refs").is_dir()
        && !path.join(".git").exists()
}

/// A clone paired with the GitHub repository it names.
///
/// `repo` is `None` when there was no GitHub layer to match against — every
/// `source = "local"` run. The clone is still scanned; what it loses is the
/// default branch GitHub would have confirmed, so its commits come back with
/// `uncertain: relationship` and `uncertain: default_branch` rather than being
/// silently counted as pushed (D9, and `docs/issues.md` #2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Matched {
    /// The clone.
    pub clone: Clone,
    /// What GitHub says about the repository, when GitHub was consulted.
    pub repo: Option<crate::github::repos::RepoInfo>,
    /// Whether the clone serves a project site (from `[[local.repo]]`).
    pub pages_site: bool,
}

/// The three answers a match produces.
#[derive(Debug, Clone, Default)]
pub struct Matching {
    /// Clones that name a repository GitHub knows.
    pub matched: Vec<Matched>,
    /// Clones that name nothing GitHub knows: no remote, another host, or a
    /// repository that was deleted or renamed.
    pub unmatched_local: Vec<Clone>,
    /// Repositories that contributed in the window and have no clone.
    ///
    /// Empty *and* [`Matching::available`] false when GitHub data is absent: an
    /// unavailable answer is not an empty one.
    pub not_cloned: Vec<RepoKey>,
    /// Whether GitHub data was available to match against.
    pub available: bool,
}

/// Pairs clones with GitHub repositories (D8).
///
/// `contributing` is the set of repositories that made commit contributions in
/// the window; `not_cloned` is drawn from it rather than from the whole
/// repository list, because a repository that contributed nothing is not
/// interesting to the projection.
#[must_use]
pub fn match_clones(
    clones: &[Clone],
    list: Option<&crate::github::repos::RepoList>,
    contributing: Option<&std::collections::BTreeSet<RepoKey>>,
) -> Matching {
    let Some(list) = list else {
        // `source = "local"`: there is nothing to match against, so every clone
        // is scanned with no GitHub information. Reporting them as `matched`
        // rather than `unmatched_local` is what makes the mode work at all: the
        // scan is driven by `matched`, and skipping the match used to skip the
        // scan (`docs/issues.md` #2).
        return Matching {
            matched: clones
                .iter()
                .map(|clone| Matched {
                    clone: clone.clone(),
                    repo: None,
                    pages_site: false,
                })
                .collect(),
            unmatched_local: Vec::new(),
            not_cloned: Vec::new(),
            available: false,
        };
    };

    let mut matched = Vec::new();
    let mut unmatched_local = Vec::new();
    let mut cloned: std::collections::BTreeSet<RepoKey> = std::collections::BTreeSet::new();

    for clone in clones {
        let known = clone.key.as_ref().and_then(|key| {
            list.repos.iter().find(|info| {
                crate::model::RepoKey::parse(&info.repo.name_with_owner)
                    .is_some_and(|candidate| &candidate == key)
            })
        });

        match known {
            Some(repo) => {
                if let Some(key) = &clone.key {
                    cloned.insert(key.clone());
                }
                matched.push(Matched {
                    clone: clone.clone(),
                    repo: Some(repo.clone()),
                    pages_site: false,
                });
            }
            None => unmatched_local.push(clone.clone()),
        }
    }

    let not_cloned = contributing
        .map(|keys| {
            keys.iter()
                .filter(|key| !cloned.contains(*key))
                .cloned()
                .collect()
        })
        .unwrap_or_default();

    Matching {
        matched,
        unmatched_local,
        not_cloned,
        available: true,
    }
}

/// A clone the tool will scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clone {
    /// Where it is.
    pub path: PathBuf,
    /// The remote it was matched from, and its URL.
    pub remote: Option<(String, String)>,
    /// The GitHub repository it names, when it names one.
    pub key: Option<RepoKey>,
}

impl Clone {
    /// The name to show the user: the directory name.
    #[must_use]
    pub fn display(&self) -> String {
        self.path.file_name().map_or_else(
            || self.path.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        )
    }
}

/// Reads the remotes of every clone and collapses linked worktrees.
///
/// Two paths that share a git common directory are the same repository; the main
/// working tree (the one whose `.git` is a directory) wins.
///
/// Each path costs two `git` processes and the answers do not depend on each
/// other, so they are asked in parallel and folded in the order the walk found
/// them: a disk with two hundred clones used to spend nine seconds here, one
/// process at a time, before the scan it was preparing had started (M8.2).
#[must_use]
pub fn read_clones(paths: &[PathBuf], runner: &GitRunner) -> Vec<Clone> {
    let found: Vec<(String, Clone)> = paths
        .par_iter()
        .map(|path| {
            let common = common_dir(path, runner).unwrap_or_else(|| path.display().to_string());
            (common, describe(path, runner))
        })
        .collect();

    let mut by_common: BTreeMap<String, Clone> = BTreeMap::new();
    let mut order: Vec<String> = Vec::new();

    for (common, candidate) in found {
        if by_common
            .get(&common)
            .is_some_and(|existing| existing.path.join(".git").is_dir())
        {
            continue;
        }
        // Either nothing was kept for this common directory, or what was kept is
        // a linked worktree and this is the main tree: keep this one instead, in
        // the same place in the order.
        if !by_common.contains_key(&common) {
            order.push(common.clone());
        }
        by_common.insert(common, candidate);
    }

    order
        .into_iter()
        .filter_map(|common| by_common.remove(&common))
        .collect()
}

fn describe(path: &Path, runner: &GitRunner) -> Clone {
    let remotes = remotes(path, runner);
    let matched = match_remote(&remotes);

    // The remote is recorded even when it is not a GitHub one: the discovery
    // cache has to be able to notice that a clone's remote changed, and `None`
    // cannot be compared with anything.
    let remote = matched
        .as_ref()
        .and_then(|(name, _)| remotes.iter().find(|(candidate, _)| candidate == name))
        .or_else(|| {
            remotes
                .iter()
                .find(|(name, _)| name.eq_ignore_ascii_case("origin"))
        })
        .or_else(|| remotes.first())
        .cloned();

    Clone {
        path: path.to_path_buf(),
        remote,
        key: matched.map(|(_, key)| key),
    }
}

/// The remote names and URLs of a clone, in git's order.
#[must_use]
pub fn remotes(path: &Path, runner: &GitRunner) -> Vec<(String, String)> {
    let Ok(output) = runner.run(path, &["remote", "-v"]) else {
        return Vec::new();
    };

    let mut seen: Vec<(String, String)> = Vec::new();
    for line in output.stdout_lossy().lines() {
        // `origin\thttps://… (fetch)` — a tab separates the name from the URL,
        // which may itself contain spaces (a Windows path, for instance).
        let Some((name, rest)) = line.trim_end().split_once('\t') else {
            continue;
        };
        let Some(url) = rest.strip_suffix(" (fetch)") else {
            continue;
        };
        if seen.iter().any(|(existing, _)| existing == name) {
            continue;
        }
        seen.push((name.to_string(), url.to_string()));
    }
    seen
}

/// The git common directory, which is the same for every worktree of a repo.
fn common_dir(path: &Path, runner: &GitRunner) -> Option<String> {
    let output = runner.run(path, &["rev-parse", "--git-common-dir"]).ok()?;
    let text = output.stdout_lossy().trim().to_string();
    if text.is_empty() {
        return None;
    }
    let resolved = path.join(&text);
    Some(
        resolved
            .canonicalize()
            .unwrap_or(resolved)
            .display()
            .to_string(),
    )
}

/// The default branch of a clone, and how it was decided (D8).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DefaultRef {
    /// The branch name, without `refs/heads/` or `refs/remotes/origin/`.
    pub branch: String,
    /// How it was found.
    pub source: DefaultSource,
    /// Whether it is a guess that deserves a warning.
    pub guess: bool,
}

/// Where a [`DefaultRef`] came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DefaultSource {
    /// `refs/remotes/origin/HEAD`.
    OriginHead,
    /// The matched GitHub repository's `defaultBranchRef`.
    Github,
    /// `origin/main` exists.
    OriginMain,
    /// `origin/master` exists.
    OriginMaster,
    /// A local `main`.
    LocalMain,
    /// A local `master`.
    LocalMaster,
    /// Whatever `HEAD` points at.
    CurrentHead,
}

impl DefaultSource {
    /// The source as it appears in a report.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            DefaultSource::OriginHead => "origin_head",
            DefaultSource::Github => "github",
            DefaultSource::OriginMain => "origin_main",
            DefaultSource::OriginMaster => "origin_master",
            DefaultSource::LocalMain => "local_main",
            DefaultSource::LocalMaster => "local_master",
            DefaultSource::CurrentHead => "current_head",
        }
    }
}

/// A clone's refs, read in one `git` call (M8.2).
///
/// Whether a reference exists, which refs are symbolic and where `origin/HEAD`
/// points are all questions about one namespace, so they are answered together.
/// The default-branch search used to ask them one at a time — up to six
/// `git rev-parse` calls — and then the cache fingerprint asked them all over
/// again. One `git for-each-ref` answers the lot, and the answer is worth
/// keeping because the fingerprint needs exactly the same thing.
///
/// `%(symref)` is git 2.13 and later; anything older prints an empty field, and
/// the search then falls through to the next source instead of failing.
#[derive(Debug, Clone, Default)]
pub struct Refs {
    /// Each ref and the object it names, in git's own order.
    entries: Vec<(String, String)>,
    /// Symbolic refs and the ref they point at.
    symrefs: Vec<(String, String)>,
}

/// `%(refname)`, `%(objectname)` and `%(symref)`, tab-separated.
///
/// A refname cannot contain a space (`git check-ref-format`), but a tab is
/// impossible in one for certain, so tabs separate the fields.
const REF_FORMAT: &str = "--format=%(refname)%09%(objectname)%09%(symref)";

impl Refs {
    /// Reads every ref of the repository at `path`.
    ///
    /// `None` when git cannot read them at all, which the caller treats as "no
    /// evidence" rather than as an empty repository.
    #[must_use]
    pub fn read(path: &Path, runner: &GitRunner) -> Option<Self> {
        let output = runner.run(path, &["for-each-ref", REF_FORMAT]).ok()?;
        let text = output.stdout_lossy();
        let mut refs = Refs::default();

        for line in text.lines() {
            let mut fields = line.split('\t');
            let (Some(name), Some(object)) = (fields.next(), fields.next()) else {
                continue;
            };
            if name.is_empty() {
                continue;
            }
            refs.entries.push((name.to_string(), object.to_string()));
            if let Some(target) = fields.next().filter(|target| !target.is_empty()) {
                refs.symrefs.push((name.to_string(), target.to_string()));
            }
        }

        Some(refs)
    }

    /// Whether `reference` exists.
    #[must_use]
    pub fn exists(&self, reference: &str) -> bool {
        self.entries.iter().any(|(name, _)| name == reference)
    }

    /// Where a symbolic ref points, if it is one.
    #[must_use]
    pub fn symref(&self, reference: &str) -> Option<&str> {
        self.symrefs
            .iter()
            .find(|(name, _)| name == reference)
            .map(|(_, target)| target.as_str())
    }

    /// The refs as text, for the cache fingerprint.
    ///
    /// Sorted, so two runs over the same refs agree byte for byte. Symbolic
    /// targets are included: a `origin/HEAD` moved from `main` to `trunk` leaves
    /// every object name untouched but changes what a scan gathers.
    #[must_use]
    pub fn digest(&self) -> String {
        let mut parts: Vec<String> = self
            .entries
            .iter()
            .map(|(name, object)| format!("{name} {object}"))
            .collect();
        parts.extend(
            self.symrefs
                .iter()
                .map(|(name, target)| format!("{name} -> {target}")),
        );
        parts.sort();
        parts.join("\n")
    }
}

/// Decides a clone's default branch, in the order D8 fixes.
///
/// The last resort — whatever `HEAD` points at — is flagged as a guess, because
/// on a clone sitting on a feature branch it is simply wrong. It is the only
/// branch of this search that still runs `git`.
#[must_use]
pub fn decide_default(
    refs: &Refs,
    github_default: Option<&str>,
    path: &Path,
    runner: &GitRunner,
) -> Option<DefaultRef> {
    if let Some(branch) = refs
        .symref("refs/remotes/origin/HEAD")
        .and_then(|target| target.strip_prefix("refs/remotes/origin/"))
        .filter(|branch| !branch.is_empty())
    {
        return Some(DefaultRef {
            branch: branch.to_string(),
            source: DefaultSource::OriginHead,
            guess: false,
        });
    }

    if let Some(branch) = github_default {
        if refs.exists(&format!("refs/remotes/origin/{branch}")) {
            return Some(DefaultRef {
                branch: branch.to_string(),
                source: DefaultSource::Github,
                guess: false,
            });
        }
    }

    for (reference, source) in [
        ("refs/remotes/origin/main", DefaultSource::OriginMain),
        ("refs/remotes/origin/master", DefaultSource::OriginMaster),
        ("refs/heads/main", DefaultSource::LocalMain),
        ("refs/heads/master", DefaultSource::LocalMaster),
    ] {
        if refs.exists(reference) {
            let branch = reference
                .rsplit('/')
                .next()
                .unwrap_or(reference)
                .to_string();
            return Some(DefaultRef {
                branch,
                source,
                guess: false,
            });
        }
    }

    let head = runner
        .run(path, &["symbolic-ref", "--short", "HEAD"])
        .ok()?;
    let branch = head.stdout_lossy().trim().to_string();
    if branch.is_empty() {
        return None;
    }
    Some(DefaultRef {
        branch,
        source: DefaultSource::CurrentHead,
        guess: true,
    })
}

/// Decides a clone's default branch, reading its refs first.
///
/// The convenience form for callers that need nothing else; a scan reads the
/// refs once and calls [`decide_default`] directly, so it pays for them once.
#[must_use]
pub fn default_ref(
    path: &Path,
    github_default: Option<&str>,
    runner: &GitRunner,
) -> Option<DefaultRef> {
    let refs = Refs::read(path, runner)?;
    decide_default(&refs, github_default, path, runner)
}

/// The cached walk, so a second run does not touch the disk (D17c).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DiscoveryCache {
    /// The format version; a mismatch is a miss.
    #[serde(default)]
    pub schema: u32,
    /// The roots and depth the walk was made with.
    pub signature: String,
    /// Paths and the remote they had.
    pub clones: Vec<CachedClone>,
}

/// One remembered clone.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedClone {
    /// Where it is.
    pub path: String,
    /// The remote name it was matched from.
    pub remote_name: Option<String>,
    /// The remote URL.
    pub remote_url: Option<String>,
}

/// The cache format version.
pub const CACHE_SCHEMA: u32 = 1;

impl DiscoveryCache {
    /// Whether this cache was made for the same roots.
    #[must_use]
    pub fn matches(&self, signature: &str) -> bool {
        self.schema == CACHE_SCHEMA && self.signature == signature
    }

    /// Re-validates the cached paths against the disk and git.
    ///
    /// Returns `None` when the cache cannot be trusted: a path has gone, a path
    /// is no longer a clone, or a remote has changed.
    #[must_use]
    pub fn revalidate(&self, runner: &GitRunner) -> Option<Vec<Clone>> {
        if self.clones.is_empty() {
            return None;
        }

        let mut clones = Vec::with_capacity(self.clones.len());
        for cached in &self.clones {
            let path = PathBuf::from(&cached.path);
            if !is_clone(&path) {
                return None;
            }
            let current = remotes(&path, runner);
            let url = current
                .iter()
                .find(|(name, _)| Some(name) == cached.remote_name.as_ref())
                .map(|(_, url)| url.clone());

            if url.as_deref() != cached.remote_url.as_deref() {
                return None;
            }

            clones.push(Clone {
                key: url.as_deref().and_then(normalise_remote),
                remote: cached.remote_name.clone().zip(url),
                path,
            });
        }
        Some(clones)
    }

    /// Builds a cache from the clones a walk produced.
    #[must_use]
    pub fn from_clones(signature: String, clones: &[Clone]) -> Self {
        DiscoveryCache {
            schema: CACHE_SCHEMA,
            signature,
            clones: clones
                .iter()
                .map(|clone| CachedClone {
                    path: clone.path.display().to_string(),
                    remote_name: clone.remote.as_ref().map(|(name, _)| name.clone()),
                    remote_url: clone.remote.as_ref().map(|(_, url)| url.clone()),
                })
                .collect(),
        }
    }
}

/// A signature of the settings that change what a walk finds.
#[must_use]
pub fn signature(request: &Request) -> String {
    let mut parts = vec![format!("depth={}", request.max_depth)];
    for root in &request.roots {
        parts.push(format!("root={}", root.display()));
    }
    for glob in &request.exclude_globs {
        parts.push(format!("glob={glob}"));
    }
    for path in &request.explicit {
        parts.push(format!("explicit={}", path.display()));
    }
    parts.join("\n")
}

fn build_globset(patterns: &[String]) -> Option<GlobSet> {
    if patterns.is_empty() {
        return None;
    }
    let mut builder = GlobSetBuilder::new();
    let mut any = false;
    for pattern in patterns {
        if let Ok(glob) = Glob::new(pattern) {
            builder.add(glob);
            any = true;
        }
    }
    any.then(|| builder.build().ok()).flatten()
}

/// Why a discovery could not be made.
#[derive(Debug, thiserror::Error)]
pub enum DiscoveryError {
    /// Git refused.
    #[error("{0}")]
    Git(#[from] GitError),
}

#[cfg(test)]
mod tests {
    use super::*;

    use contribmap_testkit::repo::TestRepo;
    use tempfile::TempDir;

    fn request(roots: Vec<PathBuf>) -> Request {
        Request {
            roots,
            max_depth: 4,
            exclude_globs: Vec::new(),
            explicit: Vec::new(),
        }
    }

    #[test]
    fn a_nested_clone_is_found_and_its_children_are_not_walked() {
        let outer = TempDir::new().expect("a directory");
        let repo = TestRepo::new().expect("a fixture");
        let inner = repo.path().join("nested");
        std::fs::create_dir_all(&inner).expect("a directory");

        // Move the fixture under the outer root by cloning it there.
        let clone_at = outer.path().join("group").join("mine");
        std::fs::create_dir_all(clone_at.parent().expect("a parent")).expect("a directory");
        repo.clone_to(&clone_at, false).expect("a clone");

        let found = walk(&request(vec![outer.path().to_path_buf()]));

        assert_eq!(found.paths.len(), 1, "{:?}", found.paths);
        assert!(found.paths[0].ends_with("mine"));
        assert!(found.visited >= 2);
    }

    #[test]
    fn a_bare_repository_is_passed_over() {
        let root = TempDir::new().expect("a directory");
        let repo = TestRepo::new().expect("a fixture");
        repo.commit_at("base", "2026-12-01T10:00:00+00:00")
            .expect("a commit");
        let bare = repo.init_bare_origin().expect("a bare origin");
        // `init_bare_origin` puts the bare repository beside the fixture, so move
        // it under the root we walk.
        let target = root.path().join("server.git");
        std::fs::create_dir_all(&target).expect("a directory");
        for entry in std::fs::read_dir(&bare).expect("a bare repo") {
            let entry = entry.expect("an entry");
            let destination = target.join(entry.file_name());
            if entry.path().is_dir() {
                copy_dir(&entry.path(), &destination);
            } else {
                std::fs::copy(entry.path(), destination).expect("a file");
            }
        }

        let found = walk(&request(vec![root.path().to_path_buf()]));

        assert!(found.paths.is_empty(), "{:?}", found.paths);
        assert_eq!(found.bare, 1);
    }

    #[test]
    fn an_excluded_glob_prunes_a_directory() {
        let root = TempDir::new().expect("a directory");
        let repo = TestRepo::new().expect("a fixture");
        let clone_at = root.path().join("vendor").join("mine");
        std::fs::create_dir_all(clone_at.parent().expect("a parent")).expect("a directory");
        repo.clone_to(&clone_at, false).expect("a clone");

        let mut with_glob = request(vec![root.path().to_path_buf()]);
        with_glob.exclude_globs = vec!["**/vendor".to_string()];

        assert!(walk(&request(vec![root.path().to_path_buf()])).paths.len() == 1);
        assert!(walk(&with_glob).paths.is_empty());
    }

    #[test]
    fn a_linked_worktree_is_not_scanned_twice() {
        let repo = TestRepo::new().expect("a fixture");
        repo.commit_at("base", "2026-12-01T10:00:00+00:00")
            .expect("a commit");
        let worktree = repo.beside("wt");
        repo.add_worktree(&worktree, "side").expect("a worktree");

        let runner = GitRunner::default();
        let clones = read_clones(&[repo.path().to_path_buf(), worktree], &runner);

        assert_eq!(clones.len(), 1, "{clones:?}");
        assert_eq!(clones[0].path, repo.path());
    }

    #[test]
    fn the_remote_and_key_are_read_from_a_clone() {
        let repo = TestRepo::new().expect("a fixture");
        repo.commit_at("base", "2026-12-01T10:00:00+00:00")
            .expect("a commit");
        repo.init_bare_origin().expect("an origin");
        repo.git(&[
            "remote",
            "set-url",
            "origin",
            "https://github.com/owner/repo.git",
        ])
        .expect("a github url");

        let clones = read_clones(&[repo.path().to_path_buf()], &GitRunner::default());

        assert_eq!(clones.len(), 1);
        assert_eq!(
            clones[0].key.as_ref().map(|key| key.0.as_str()),
            Some("owner/repo")
        );
        assert_eq!(
            clones[0].remote.as_ref().map(|(name, _)| name.as_str()),
            Some("origin")
        );
    }

    #[test]
    fn origin_head_decides_the_default_branch_first() {
        let repo = TestRepo::new().expect("a fixture");
        repo.commit_at("base", "2026-12-01T10:00:00+00:00")
            .expect("a commit");
        repo.init_bare_origin().expect("an origin");
        repo.git(&["remote", "set-head", "origin", "main"])
            .expect("a head");

        let decided = default_ref(repo.path(), None, &GitRunner::default()).expect("a branch");

        assert_eq!(decided.branch, "main");
        assert_eq!(decided.source, DefaultSource::OriginHead);
        assert!(!decided.guess);
    }

    #[test]
    fn the_github_default_branch_is_the_second_choice() {
        let repo = TestRepo::new().expect("a fixture");
        repo.commit_at("base", "2026-12-01T10:00:00+00:00")
            .expect("a commit");
        repo.branch("trunk").expect("a branch");
        repo.commit_at("trunk work", "2026-12-02T10:00:00+00:00")
            .expect("a commit");
        repo.checkout("main").expect("main");
        repo.init_bare_origin().expect("an origin");
        repo.git(&["push", "origin", "trunk"]).expect("a push");
        repo.git(&["fetch", "origin"]).expect("a fetch");
        repo.git(&["symbolic-ref", "--delete", "refs/remotes/origin/HEAD"])
            .ok();

        let decided =
            default_ref(repo.path(), Some("trunk"), &GitRunner::default()).expect("a branch");

        assert_eq!(decided.branch, "trunk");
        assert_eq!(decided.source, DefaultSource::Github);
    }

    #[test]
    fn a_clone_with_nothing_but_a_branch_guesses_and_says_so() {
        let repo = TestRepo::new().expect("a fixture");
        repo.commit_at("base", "2026-12-01T10:00:00+00:00")
            .expect("a commit");
        // Rename rather than branch: `main` must not exist for the guess to be
        // the last resort.
        repo.git(&["branch", "-m", "main", "feature/one"])
            .expect("a rename");

        let decided = default_ref(repo.path(), None, &GitRunner::default()).expect("a branch");

        assert_eq!(decided.branch, "feature/one");
        assert_eq!(decided.source, DefaultSource::CurrentHead);
        assert!(decided.guess, "the caller must warn about this one");
    }

    #[test]
    fn a_cache_is_reused_only_for_the_same_roots() {
        let repo = TestRepo::new().expect("a fixture");
        repo.commit_at("base", "2026-12-01T10:00:00+00:00")
            .expect("a commit");
        let runner = GitRunner::default();
        let clones = read_clones(&[repo.path().to_path_buf()], &runner);

        let cache = DiscoveryCache::from_clones("roots=a".to_string(), &clones);

        assert!(cache.matches("roots=a"));
        assert!(!cache.matches("roots=b"));
        let revalidated = cache.revalidate(&runner).expect("still valid");
        assert_eq!(revalidated.len(), 1);
        assert_eq!(revalidated[0].path, repo.path());
    }

    #[test]
    fn a_cache_is_dropped_when_a_path_has_gone() {
        let repo = TestRepo::new().expect("a fixture");
        repo.commit_at("base", "2026-12-01T10:00:00+00:00")
            .expect("a commit");
        let runner = GitRunner::default();
        let clones = read_clones(&[repo.path().to_path_buf()], &runner);
        let cache = DiscoveryCache::from_clones("roots=a".to_string(), &clones);

        let vanished = DiscoveryCache {
            clones: vec![CachedClone {
                path: repo.beside("not-there").display().to_string(),
                remote_name: None,
                remote_url: None,
            }],
            ..cache.clone()
        };

        assert!(vanished.revalidate(&runner).is_none());
    }

    #[test]
    fn a_cache_is_dropped_when_the_remote_changed() {
        let repo = TestRepo::new().expect("a fixture");
        repo.commit_at("base", "2026-12-01T10:00:00+00:00")
            .expect("a commit");
        repo.init_bare_origin().expect("an origin");
        let runner = GitRunner::default();
        let clones = read_clones(&[repo.path().to_path_buf()], &runner);
        let cache = DiscoveryCache::from_clones("roots=a".to_string(), &clones);

        repo.git(&[
            "remote",
            "set-url",
            "origin",
            "https://github.com/other/repo.git",
        ])
        .expect("a new url");

        assert!(cache.revalidate(&runner).is_none());
    }

    fn repo_info(name: &str) -> crate::github::repos::RepoInfo {
        crate::github::repos::RepoInfo {
            repo: crate::github::repos::RepoRef {
                name_with_owner: name.to_string(),
                url: format!("https://example.invalid/{name}"),
                is_private: false,
                is_fork: false,
            },
            owner: name.split('/').next().unwrap_or("owner").to_string(),
            default_branch: Some("main".to_string()),
            viewer_permission: None,
            parent: None,
        }
    }

    fn clone_of(name: Option<&str>, path: &str) -> Clone {
        Clone {
            path: PathBuf::from(path),
            remote: name.map(|name| ("origin".to_string(), format!("git@github.com:{name}.git"))),
            key: name.and_then(RepoKey::parse),
        }
    }

    #[test]
    fn clones_are_matched_unmatched_and_counted_missing() {
        let list = crate::github::repos::RepoList {
            repos: vec![repo_info("owner/known"), repo_info("owner/missing")],
            complete: true,
        };
        let clones = vec![
            clone_of(Some("owner/known"), "/repos/known"),
            clone_of(Some("owner/renamed-away"), "/repos/old"),
            clone_of(None, "/repos/local-only"),
        ];
        let contributing: std::collections::BTreeSet<RepoKey> = [
            RepoKey::parse("owner/known").expect("a key"),
            RepoKey::parse("owner/missing").expect("a key"),
        ]
        .into_iter()
        .collect();

        let matching = match_clones(&clones, Some(&list), Some(&contributing));

        assert!(matching.available);
        assert_eq!(matching.matched.len(), 1);
        assert_eq!(
            matching.matched[0]
                .repo
                .as_ref()
                .expect("a matched clone knows its repository")
                .repo
                .name_with_owner,
            "owner/known"
        );
        assert_eq!(matching.unmatched_local.len(), 2);
        assert_eq!(
            matching.not_cloned,
            vec![RepoKey::parse("owner/missing").expect("a key")]
        );
    }

    #[test]
    fn without_github_data_every_clone_is_still_scanned() {
        // `source = "local"`: there is nothing to match against, but the clones
        // must still be scanned — with no GitHub information, so their commits
        // come back uncertain rather than silently counted. Returning them as
        // `unmatched_local` and scanning only `matched` made the whole mode
        // report zero commits (`docs/issues.md` #2).
        let clones = vec![
            clone_of(Some("owner/known"), "/repos/known"),
            clone_of(None, "/repos/unknown"),
        ];

        let matching = match_clones(&clones, None, None);

        assert!(!matching.available);
        assert_eq!(
            matching.matched.len(),
            2,
            "every clone is scanned, matched or not"
        );
        assert!(
            matching.matched.iter().all(|entry| entry.repo.is_none()),
            "no repository is invented for a clone nobody asked GitHub about"
        );
        assert!(
            matching.unmatched_local.is_empty(),
            "nothing is unmatched when nothing was matched against"
        );
        assert!(
            matching.not_cloned.is_empty(),
            "empty because unavailable, not because everything is cloned"
        );
    }

    #[test]
    fn a_signature_changes_with_the_roots() {
        let first = signature(&request(vec![PathBuf::from("a")]));
        let second = signature(&request(vec![PathBuf::from("b")]));

        assert_ne!(first, second);
        assert_eq!(first, signature(&request(vec![PathBuf::from("a")])));
    }

    fn copy_dir(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).expect("a directory");
        for entry in std::fs::read_dir(from).expect("a directory") {
            let entry = entry.expect("an entry");
            let destination = to.join(entry.file_name());
            if entry.path().is_dir() {
                copy_dir(&entry.path(), &destination);
            } else {
                std::fs::copy(entry.path(), destination).expect("a file");
            }
        }
    }
}
