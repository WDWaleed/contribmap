//! The whole local scan (M2.5).
//!
//! Every matched clone is scanned in parallel, each one's failures kept to itself:
//! a repository that times out or cannot be read becomes a `Failed` entry with
//! its reason, and the rest of the scan carries on. That is the difference
//! between a report that says "this repository could not be read" and a tool that
//! refuses to run because one clone is broken.
//!
//! The scan only reads. Nothing here writes to a repository, and a test asserts
//! that the refs and the working tree are exactly as they were.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use chrono::{DateTime, NaiveDate};
use rayon::prelude::*;

use crate::local::cache::{digest_bytes, fingerprint, FingerprintInput, ScanCache};
use crate::local::classify::{assemble, gather, ScanInput};
use crate::local::discover::{decide_default, DefaultRef, Matched, Refs};
use crate::local::git::{GitError, GitRunner};
use crate::model::{CommitRecord, RepoId, RepoKey};

/// How complete one repository's scan is (D25a).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScanCompleteness {
    /// Every commit in the repository was available.
    Complete,
    /// The clone is shallow: history before this date is missing.
    Partial {
        /// The earliest date the scan can speak for.
        complete_from: NaiveDate,
    },
    /// The repository could not be scanned.
    Failed(String),
}

impl ScanCompleteness {
    /// The state as it appears in a report.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            ScanCompleteness::Complete => "complete",
            ScanCompleteness::Partial { .. } => "partial",
            ScanCompleteness::Failed(_) => "failed",
        }
    }
}

/// One repository's outcome.
#[derive(Debug, Clone)]
pub struct RepoScan {
    /// Which clone.
    pub repo: RepoId,
    /// How much of it was readable.
    pub completeness: ScanCompleteness,
    /// What went wrong, if anything did.
    pub errors: Vec<String>,
    /// How long it took.
    pub duration: Duration,
    /// Commits whose author address is not linked to the account (D6).
    pub ignored_email: usize,
    /// Merge commits left out because the policy says so (D7).
    pub ignored_merge: usize,
}

/// Everything one scan produced.
#[derive(Debug, Clone, Default)]
pub struct ScanResult {
    /// Every commit kept, from every repository that could be read.
    pub commits: Vec<CommitRecord>,
    /// One entry per repository, in the order the clones were given.
    pub repos: Vec<RepoScan>,
    /// Directories the discovery walk could not read.
    pub walk_errors: Vec<String>,
    /// How long the whole scan took.
    pub duration: Duration,
}

impl ScanResult {
    /// The commits a projection may count: eligible or uncertain, never
    /// ineligible.
    pub fn countable(&self) -> impl Iterator<Item = &CommitRecord> {
        self.commits
            .iter()
            .filter(|commit| commit.eligibility.counts())
    }

    /// How many commits were kept.
    #[must_use]
    pub fn len(&self) -> usize {
        self.commits.len()
    }

    /// Whether nothing was found.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.commits.is_empty()
    }

    /// The repositories that could not be scanned at all.
    pub fn failed_repos(&self) -> impl Iterator<Item = &RepoScan> {
        self.repos
            .iter()
            .filter(|scan| matches!(scan.completeness, ScanCompleteness::Failed(_)))
    }
}

/// Called once per finished repository with its name and how many are done.
pub type Progress<'a> = &'a (dyn Fn(&str, usize, usize) + Sync);

/// What a scan asks a clone before it reads the log (M8.2).
///
/// Three cheap questions, asked once and shared by everything that needs the
/// answer: the refs (which decide the default branch and the cache key), the
/// shallow file (which decides completeness and the cache key), and the grafts
/// file. Asking them twice — once to build the fingerprint, once to scan — cost
/// more than the scan they were protecting.
#[derive(Debug, Clone, Default)]
pub struct Probe {
    /// The clone's refs, or `None` when git could not read them.
    pub refs: Option<Refs>,
    /// The default branch the refs imply.
    pub default: Option<DefaultRef>,
    /// Branches whose commits are classified rather than counted twice, kept so
    /// the key can name them without the caller repeating itself.
    extra_branches: Vec<String>,
    /// The shallow file, when the clone has one.
    shallow: Shallow,
}

/// A clone's shallow file, read once.
#[derive(Debug, Clone, Default)]
struct Shallow {
    /// The digest of the file; `None` when the clone is not shallow.
    digest: Option<String>,
    /// The earliest date among the commits at the boundary.
    earliest: Option<NaiveDate>,
    /// Whether `<git-dir>/info/grafts` exists, which rewrites the parent graph.
    grafts: bool,
}

impl Probe {
    /// Asks the three questions.
    ///
    /// The shallow file is found with `git rev-parse --git-path` twice in **one**
    /// invocation, and whether the clone is shallow is decided by that file
    /// rather than by `--is-shallow-repository`: git decides it the same way, so
    /// the extra process was spent asking git to read a file that is already open.
    #[must_use]
    pub fn read(
        path: &std::path::Path,
        github_default: Option<&str>,
        extra_branches: &[String],
        runner: &GitRunner,
    ) -> Self {
        let refs = Refs::read(path, runner);
        let default = refs
            .as_ref()
            .and_then(|refs| decide_default(refs, github_default, path, runner));
        Probe {
            refs,
            default,
            extra_branches: extra_branches.to_vec(),
            shallow: Shallow::read(path, runner),
        }
    }

    /// How much of the clone is readable (D25a).
    #[must_use]
    pub fn completeness(&self) -> ScanCompleteness {
        if self.shallow.digest.is_none() {
            return ScanCompleteness::Complete;
        }
        // Shallow but the boundary cannot be dated: the honest answer is the
        // epoch, which says "trust nothing before the data you have".
        ScanCompleteness::Partial {
            complete_from: self.shallow.earliest.unwrap_or(NaiveDate::MIN),
        }
    }

    /// The cache key for this probe, or `None` when it must not be cached.
    ///
    /// Unreadable refs produce no key: a scan that cannot see the refs cannot
    /// know whether the entry it would read is still true, and a wrong hit is
    /// the one failure a cache like this must not have.
    #[must_use]
    pub fn key(&self, git_version: &str, github_default: Option<&str>) -> Option<String> {
        Some(fingerprint(&FingerprintInput {
            git_version,
            refs: self.refs.as_ref()?,
            shallow: self.shallow.digest.as_deref(),
            grafts: self.shallow.grafts,
            default: self.default.as_ref(),
            github_default,
            extra_branches: &self.extra_branches,
        }))
    }
}

impl Shallow {
    fn read(path: &std::path::Path, runner: &GitRunner) -> Self {
        let Ok(output) = runner.run(
            path,
            &[
                "rev-parse",
                "--git-path",
                "shallow",
                "--git-path",
                "info/grafts",
            ],
        ) else {
            return Shallow::default();
        };

        let text = output.stdout_lossy();
        let mut lines = text.lines().map(str::trim);
        let shallow_file = lines.next().filter(|line| !line.is_empty());
        let grafts_file = lines.next().filter(|line| !line.is_empty());

        let grafts = grafts_file.is_some_and(|file| resolve(path, file).exists());
        let empty = Shallow {
            grafts,
            ..Shallow::default()
        };

        let Some(file) = shallow_file else {
            return empty;
        };
        let Ok(bytes) = std::fs::read(resolve(path, file)) else {
            return empty;
        };
        let boundary: Vec<String> = String::from_utf8_lossy(&bytes)
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect();
        if boundary.is_empty() {
            return empty;
        }

        Shallow {
            digest: Some(digest_bytes(&bytes)),
            earliest: earliest_boundary(path, &boundary, runner),
            grafts,
        }
    }
}

/// `git rev-parse --git-path` answers relative to the working directory when the
/// repository was named relatively.
fn resolve(path: &std::path::Path, file: &str) -> std::path::PathBuf {
    let file = std::path::Path::new(file);
    if file.is_absolute() {
        file.to_path_buf()
    } else {
        path.join(file)
    }
}

/// The earliest date among the commits at the shallow boundary.
fn earliest_boundary(
    path: &std::path::Path,
    boundary: &[String],
    runner: &GitRunner,
) -> Option<NaiveDate> {
    let mut earliest: Option<NaiveDate> = None;

    for sha in boundary {
        let Ok(output) = runner.run(path, &["show", "-s", "--format=%aI", sha]) else {
            continue;
        };
        let Ok(stamp) = DateTime::parse_from_rfc3339(output.stdout_lossy().trim()) else {
            continue;
        };
        let date = stamp.date_naive();
        earliest = Some(earliest.map_or(date, |current| current.min(date)));
    }

    earliest
}

/// What to scan and how.
pub struct ScanRequest<'a> {
    /// The clones to scan, already matched against GitHub.
    pub clones: &'a [Matched],
    /// The addresses linked to the account (D6).
    pub emails: &'a [String],
    /// Whether merge commits count (D7).
    pub count_merge_commits: bool,
    /// Branches classified rather than counted twice.
    pub extra_branches: &'a [String],
    /// How many repositories to scan at once; `None` (or `0`) uses D25's
    /// default, `min(cores, 8)`.
    pub jobs: Option<usize>,
    /// The viewer's login.
    pub viewer_login: &'a str,
    /// The viewer's organisations, or `None` when unreadable.
    pub organizations: Option<&'a [String]>,
    /// Repositories the viewer owns that are forks.
    pub user_owned_forks: &'a BTreeSet<RepoKey>,
    /// Repositories the viewer opened an issue or pull request in.
    pub issue_pr_repos: &'a BTreeSet<RepoKey>,
    /// The day the run is for.
    pub today: NaiveDate,
    /// Whether to run `git fetch --all --prune` first (D3).
    pub fetch: bool,
    /// How long one `git` call may take.
    pub timeout: Duration,
    /// Directories the walk could not read.
    pub walk_errors: &'a [String],
    /// The scan cache, or `None` for `--no-cache`.
    pub cache: Option<&'a ScanCache>,
}

impl ScanRequest<'_> {
    fn input<'a>(&'a self, matched: &'a Matched) -> ScanInput<'a> {
        ScanInput {
            clone: &matched.clone,
            repo: matched.repo.as_ref(),
            viewer_login: self.viewer_login,
            organizations: self.organizations,
            user_owned_forks: self.user_owned_forks,
            issue_pr_repos: self.issue_pr_repos,
            emails: self.emails,
            pages_site: matched.pages_site,
            extra_branches: self.extra_branches,
            today: self.today,
        }
    }
}

/// Scans every clone, in parallel.
///
/// `progress` is called once per finished repository with its display name and
/// how many are done.
#[must_use]
pub fn scan(
    request: &ScanRequest<'_>,
    runner: &GitRunner,
    progress: Option<Progress<'_>>,
) -> ScanResult {
    let started = Instant::now();
    let total = request.clones.len();
    let done = AtomicUsize::new(0);

    let runner = runner.clone().with_timeout(request.timeout);

    // One version, not one per repository: the fingerprint hashes it, and it
    // cannot change during a run (M8.2).
    let git_version = git_version(&runner);

    // `--jobs` is documented as repositories scanned *in parallel*, and D25
    // fixes the default at `min(cores, 8)`. The old code passed
    // `jobs.unwrap_or(0).max(1)`, which turned the default into one thread: every
    // scan before M8.2 was serial (M8.2).
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads(request.jobs))
        .build();

    let scan_one = |matched: &Matched| -> (Vec<CommitRecord>, RepoScan) {
        let outcome = scan_repository(request, matched, &runner, &git_version);
        let finished = done.fetch_add(1, Ordering::Relaxed) + 1;
        if let Some(progress) = progress {
            progress(&matched.clone.display(), finished, total);
        }
        outcome
    };

    let results: Vec<(Vec<CommitRecord>, RepoScan)> = match pool {
        Ok(pool) => pool.install(|| request.clones.par_iter().map(scan_one).collect()),
        // A pool that cannot be built is not a reason to fail the scan.
        Err(_) => request.clones.iter().map(scan_one).collect(),
    };

    let mut commits = Vec::new();
    let mut repos = Vec::new();
    for (mut found, scan) in results {
        commits.append(&mut found);
        repos.push(scan);
    }

    ScanResult {
        commits,
        repos,
        walk_errors: request.walk_errors.to_vec(),
        duration: started.elapsed(),
    }
}

fn scan_repository(
    request: &ScanRequest<'_>,
    matched: &Matched,
    runner: &GitRunner,
    git_version: &str,
) -> (Vec<CommitRecord>, RepoScan) {
    let started = Instant::now();
    let repo = RepoId {
        path: matched.clone.path.clone(),
        display: matched.clone.display(),
        key: matched.clone.key.clone(),
    };

    let mut errors = Vec::new();

    if request.fetch {
        if let Err(error) = runner.run(&matched.clone.path, &["fetch", "--all", "--prune"]) {
            errors.push(format!("fetch: {error}"));
        }
    }

    // Everything cheap is asked once here: the refs, the default branch they
    // imply, the shallow file and the grafts. The cache key and the scan need the
    // same answers, and asking for them twice was the largest cost of a warm run.
    let github_default = matched
        .repo
        .as_ref()
        .and_then(|repo| repo.default_branch.as_deref());
    let probe = Probe::read(
        &matched.clone.path,
        github_default,
        request.extra_branches,
        runner,
    );
    let completeness = probe.completeness();
    let key = request
        .cache
        .and_then(|_| probe.key(git_version, github_default));

    let gathered = match key.as_ref().and_then(|key| request.cache?.load(key)) {
        Some(cached) => cached,
        None => match gather(
            &matched.clone.path,
            request.extra_branches,
            runner,
            probe.default.clone(),
        ) {
            Ok(gathered) => {
                // A partial or failed scan is never stored: a broken run must not
                // become a later hit.
                if completeness == ScanCompleteness::Complete {
                    if let (Some(cache), Some(key)) = (request.cache, key.as_ref()) {
                        let _ = cache.store(key, &gathered);
                    }
                }
                gathered
            }
            Err(error) => {
                errors.push(error.to_string());
                return (
                    Vec::new(),
                    RepoScan {
                        repo,
                        completeness: ScanCompleteness::Failed(error.to_string()),
                        errors,
                        duration: started.elapsed(),
                        ignored_email: 0,
                        ignored_merge: 0,
                    },
                );
            }
        },
    };

    let commits = assemble(&request.input(matched), gathered);

    let mut kept = Vec::with_capacity(commits.len());
    let mut ignored_email = 0;
    let mut ignored_merge = 0;

    for commit in commits {
        if !request.count_merge_commits && commit.is_merge {
            ignored_merge += 1;
            continue;
        }
        if matches!(
            commit.eligibility,
            crate::model::Eligibility::Ineligible("email_not_linked")
        ) {
            ignored_email += 1;
        }
        kept.push(commit);
    }

    (
        kept,
        RepoScan {
            repo,
            completeness,
            errors,
            duration: started.elapsed(),
            ignored_email,
            ignored_merge,
        },
    )
}

/// How many repositories to scan at once (D25).
///
/// `jobs` when the user named one, otherwise `min(cores, 8)`: the cap keeps a
/// machine with many cores from starting a hundred `git` processes at once,
/// where the gain flattens and the memory does not.
fn threads(requested: Option<usize>) -> usize {
    match requested {
        Some(count) if count > 0 => count,
        _ => std::thread::available_parallelism().map_or(1, |count| count.get().min(8)),
    }
}

/// `git --version`, asked once per scan.
///
/// A version that cannot be read is recorded as such rather than left empty: two
/// different unreadable versions must not share a fingerprint by accident.
fn git_version(runner: &GitRunner) -> String {
    runner
        .run(std::path::Path::new("."), &["--version"])
        .map(|output| output.stdout_lossy().trim().to_string())
        .unwrap_or_else(|error| format!("<unreadable: {error}>"))
}

/// A `git` failure that stopped one repository, for tests and reports.
impl From<GitError> for ScanCompleteness {
    fn from(error: GitError) -> Self {
        ScanCompleteness::Failed(error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::github::repos::{RepoInfo, RepoRef};
    use crate::local::discover::Clone;
    use crate::model::RepositoryPermission;
    use contribmap_testkit::repo::TestRepo;

    const EMAIL: &str = "test@example.com";

    fn matched(repo: &TestRepo) -> Matched {
        Matched {
            clone: Clone {
                path: repo.path().to_path_buf(),
                remote: Some((
                    "origin".to_string(),
                    "git@github.com:me/repo.git".to_string(),
                )),
                key: RepoKey::parse("me/repo"),
            },
            repo: Some(RepoInfo {
                repo: RepoRef {
                    name_with_owner: "me/repo".to_string(),
                    url: "https://example.invalid/repo".to_string(),
                    is_private: false,
                    is_fork: false,
                },
                owner: "me".to_string(),
                default_branch: Some("main".to_string()),
                viewer_permission: Some(RepositoryPermission::Admin),
                parent: None,
            }),
            pages_site: false,
        }
    }

    fn request<'a>(
        clones: &'a [Matched],
        emails: &'a [String],
        forks: &'a BTreeSet<RepoKey>,
        issues: &'a BTreeSet<RepoKey>,
    ) -> ScanRequest<'a> {
        ScanRequest {
            clones,
            emails,
            count_merge_commits: true,
            extra_branches: &[],
            jobs: Some(2),
            viewer_login: "me",
            organizations: None,
            user_owned_forks: forks,
            issue_pr_repos: issues,
            today: NaiveDate::from_ymd_opt(2026, 12, 7).expect("a date"),
            fetch: false,
            timeout: Duration::from_secs(60),
            walk_errors: &[],
            cache: None,
        }
    }

    fn pushed() -> (TestRepo, Matched) {
        let repo = TestRepo::new().expect("a fixture");
        repo.commit_at("base", "2026-12-01T10:00:00+00:00")
            .expect("a commit");
        repo.init_bare_origin().expect("an origin");
        let matched = matched(&repo);
        (repo, matched)
    }

    #[test]
    fn a_commit_from_another_address_is_ignored_but_listed() {
        let (repo, matched) = pushed();
        repo.git_with(
            &["commit", "--allow-empty", "-m", "someone else"],
            &[
                ("GIT_AUTHOR_EMAIL", "stranger@example.invalid"),
                ("GIT_AUTHOR_DATE", "2026-12-02T10:00:00+00:00"),
                ("GIT_COMMITTER_DATE", "2026-12-02T10:00:00+00:00"),
            ],
        )
        .expect("a commit");
        let clones = vec![matched];
        let emails = vec![EMAIL.to_string()];
        let forks = BTreeSet::new();
        let issues = BTreeSet::new();

        let result = scan(
            &request(&clones, &emails, &forks, &issues),
            &GitRunner::default(),
            None,
        );

        assert_eq!(result.repos[0].ignored_email, 1);
        let stranger = result
            .commits
            .iter()
            .find(|commit| commit.subject == "someone else")
            .expect("the ignored commit is still listed");
        assert_eq!(
            stranger.eligibility,
            crate::model::Eligibility::Ineligible("email_not_linked")
        );
        assert_eq!(
            result.countable().count(),
            1,
            "only the linked commit counts"
        );
    }

    #[test]
    fn the_address_match_ignores_case() {
        let (repo, matched) = pushed();
        repo.git_with(
            &["commit", "--allow-empty", "-m", "upper case"],
            &[
                ("GIT_AUTHOR_EMAIL", "TEST@Example.COM"),
                ("GIT_AUTHOR_DATE", "2026-12-02T10:00:00+00:00"),
                ("GIT_COMMITTER_DATE", "2026-12-02T10:00:00+00:00"),
            ],
        )
        .expect("a commit");
        let clones = vec![matched];
        let emails = vec![EMAIL.to_string()];
        let forks = BTreeSet::new();
        let issues = BTreeSet::new();

        let result = scan(
            &request(&clones, &emails, &forks, &issues),
            &GitRunner::default(),
            None,
        );

        assert_eq!(result.repos[0].ignored_email, 0);
        assert_eq!(result.countable().count(), 2);
    }

    #[test]
    fn one_broken_repository_does_not_fail_the_scan() {
        let (_repo, good) = pushed();
        let broken = Matched {
            clone: Clone {
                path: std::path::PathBuf::from("this-path-does-not-exist"),
                remote: None,
                key: None,
            },
            ..good.clone()
        };
        let clones = vec![good, broken];
        let emails = vec![EMAIL.to_string()];
        let forks = BTreeSet::new();
        let issues = BTreeSet::new();

        let result = scan(
            &request(&clones, &emails, &forks, &issues),
            &GitRunner::default(),
            None,
        );

        assert_eq!(result.repos.len(), 2);
        assert_eq!(result.failed_repos().count(), 1);
        assert_eq!(result.countable().count(), 1, "the good one was scanned");
        assert!(!result.repos[1].errors.is_empty());
    }

    #[test]
    fn the_default_parallelism_is_decision_25s() {
        // `--jobs` absent used to mean one thread, so every scan was serial
        // however many cores the machine had.
        let cores = std::thread::available_parallelism().map_or(1, |count| count.get());
        assert_eq!(threads(None), cores.min(8));
        assert_eq!(threads(Some(0)), cores.min(8), "zero is not a thread count");
        assert_eq!(threads(Some(3)), 3, "a named count is used as given");
        assert!(threads(None) >= 1);
    }

    #[test]
    fn a_shallow_clone_is_partial_from_its_boundary() {
        let (repo, _matched) = pushed();
        repo.commit_at("second", "2026-12-02T10:00:00+00:00")
            .expect("a commit");
        repo.commit_at("third", "2026-12-03T10:00:00+00:00")
            .expect("a commit");
        let clone_at = repo.beside("shallow");
        repo.clone_to(&clone_at, true).expect("a shallow clone");

        let shallow = Matched {
            clone: Clone {
                path: clone_at,
                remote: Some((
                    "origin".to_string(),
                    "git@github.com:me/repo.git".to_string(),
                )),
                key: RepoKey::parse("me/repo"),
            },
            ..matched(&repo)
        };
        let clones = vec![shallow];
        let emails = vec![EMAIL.to_string()];
        let forks = BTreeSet::new();
        let issues = BTreeSet::new();

        let result = scan(
            &request(&clones, &emails, &forks, &issues),
            &GitRunner::default(),
            None,
        );

        match &result.repos[0].completeness {
            ScanCompleteness::Partial { complete_from } => {
                assert_eq!(
                    *complete_from,
                    NaiveDate::from_ymd_opt(2026, 12, 3).expect("a date")
                );
            }
            other => panic!("expected partial, got {other:?}"),
        }
    }

    #[test]
    fn merge_commits_can_be_left_out() {
        let (repo, matched) = pushed();
        repo.branch("side").expect("a branch");
        repo.commit_at("side work", "2026-12-02T10:00:00+00:00")
            .expect("a commit");
        repo.checkout("main").expect("main");
        repo.commit_at("main work", "2026-12-03T10:00:00+00:00")
            .expect("a commit");
        repo.merge("side", "2026-12-04T10:00:00+00:00", true)
            .expect("a merge");
        let clones = vec![matched];
        let emails = vec![EMAIL.to_string()];
        let forks = BTreeSet::new();
        let issues = BTreeSet::new();

        let with = scan(
            &request(&clones, &emails, &forks, &issues),
            &GitRunner::default(),
            None,
        );
        let mut without_request = request(&clones, &emails, &forks, &issues);
        without_request.count_merge_commits = false;
        let without = scan(&without_request, &GitRunner::default(), None);

        assert!(with.commits.iter().any(|commit| commit.is_merge));
        assert!(!without.commits.iter().any(|commit| commit.is_merge));
        assert_eq!(without.repos[0].ignored_merge, 1);
    }

    #[test]
    fn a_second_scan_of_an_unchanged_repository_uses_the_cache() {
        let (repo, matched) = pushed();
        repo.commit_at("more", "2026-12-02T10:00:00+00:00")
            .expect("a commit");
        let clones = vec![matched];
        let emails = vec![EMAIL.to_string()];
        let forks = BTreeSet::new();
        let issues = BTreeSet::new();
        let dir = tempfile::TempDir::new().expect("a directory");
        let cache = ScanCache::open(dir.path().join("scan"));
        let runner = GitRunner::default();

        let mut with_cache = request(&clones, &emails, &forks, &issues);
        with_cache.cache = Some(&cache);

        let first = scan(&with_cache, &runner, None);
        let first_calls = runner.calls();
        let second = scan(&with_cache, &runner, None);
        let second_calls = runner.calls() - first_calls;

        assert_eq!(first.commits.len(), second.commits.len());
        assert_eq!(cache.len(), 1, "one entry per repository");
        assert!(
            second_calls < first_calls,
            "the cached scan asked git {second_calls} times against {first_calls} for the full one"
        );
    }

    #[test]
    fn a_failed_scan_is_never_cached() {
        let (_repo, good) = pushed();
        let broken = Matched {
            clone: Clone {
                path: std::path::PathBuf::from("this-path-does-not-exist"),
                remote: None,
                key: None,
            },
            ..good.clone()
        };
        let clones = vec![broken];
        let emails = vec![EMAIL.to_string()];
        let forks = BTreeSet::new();
        let issues = BTreeSet::new();
        let dir = tempfile::TempDir::new().expect("a directory");
        let cache = ScanCache::open(dir.path().join("scan"));

        let mut with_cache = request(&clones, &emails, &forks, &issues);
        with_cache.cache = Some(&cache);
        let result = scan(&with_cache, &GitRunner::default(), None);

        assert_eq!(result.failed_repos().count(), 1);
        assert!(cache.is_empty(), "a failure must not become a hit");
    }

    #[test]
    fn walk_errors_are_carried_through() {
        let (_repo, matched) = pushed();
        let clones = vec![matched];
        let emails = vec![EMAIL.to_string()];
        let forks = BTreeSet::new();
        let issues = BTreeSet::new();
        let walk_errors = vec!["permission denied: /somewhere".to_string()];

        let mut with_errors = request(&clones, &emails, &forks, &issues);
        with_errors.walk_errors = &walk_errors;
        let result = scan(&with_errors, &GitRunner::default(), None);

        assert_eq!(result.walk_errors, walk_errors);
    }

    #[test]
    fn a_scan_writes_nothing() {
        let (repo, matched) = pushed();
        repo.commit_at("more", "2026-12-02T10:00:00+00:00")
            .expect("a commit");
        let before = snapshot(&repo);

        let clones = vec![matched];
        let emails = vec![EMAIL.to_string()];
        let forks = BTreeSet::new();
        let issues = BTreeSet::new();
        let _ = scan(
            &request(&clones, &emails, &forks, &issues),
            &GitRunner::default(),
            None,
        );

        assert_eq!(snapshot(&repo), before, "the scan changed the repository");
    }

    #[test]
    fn progress_is_reported_for_every_repository() {
        let (_repo, matched) = pushed();
        let clones = vec![matched];
        let emails = vec![EMAIL.to_string()];
        let forks = BTreeSet::new();
        let issues = BTreeSet::new();
        let seen = std::sync::Mutex::new(Vec::new());
        let progress = |name: &str, done: usize, total: usize| {
            if let Ok(mut seen) = seen.lock() {
                seen.push((name.to_string(), done, total));
            }
        };

        let _ = scan(
            &request(&clones, &emails, &forks, &issues),
            &GitRunner::default(),
            Some(&progress),
        );

        let seen = seen.lock().expect("the list").clone();
        assert_eq!(seen.len(), 1);
        assert_eq!(seen[0].1, 1);
        assert_eq!(seen[0].2, 1);
    }

    /// Everything a read-only scan must not change.
    fn snapshot(repo: &TestRepo) -> String {
        let refs = repo.git(&["for-each-ref"]).expect("refs");
        let status = repo.git(&["status", "--porcelain"]).expect("status");
        let head = repo.head().expect("head");
        format!("{head}\n{refs}\n{status}")
    }
}
