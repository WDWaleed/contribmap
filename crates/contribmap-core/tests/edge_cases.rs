//! Real-world repositories the scanner has to survive (M8.1).
//!
//! Every case here is something that exists on a real disk: an empty repository,
//! a shallow clone, a detached head, a worktree, a submodule, a commit written
//! before 1970 or in a message that is not UTF-8, a clone on a drive that never
//! answers. The assertion in each test is the same one the milestone asks for:
//! **nothing crashes and nothing is silently dropped** — whatever the scan cannot
//! use is named in `errors`, and whatever it can use still counts.

use std::collections::BTreeSet;
use std::time::Duration;

use chrono::NaiveDate;
use contribmap_core::github::repos::{RepoInfo, RepoRef};
use contribmap_core::local::discover::Clone;
use contribmap_core::local::discover::Matched;
use contribmap_core::local::git::GitRunner;
use contribmap_core::local::scan::{scan, ScanCompleteness, ScanRequest};
use contribmap_core::model::{RepoKey, RepositoryPermission};
use contribmap_testkit::gh::GhStub;
use contribmap_testkit::repo::TestRepo;

const EMAIL: &str = "test@example.com";

/// A `Matched` for whatever clone is at `path`.
fn matched_at(path: &std::path::Path) -> Matched {
    Matched {
        clone: Clone {
            path: path.to_path_buf(),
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

fn matched(repo: &TestRepo) -> Matched {
    matched_at(repo.path())
}

/// A scan with everything default and no cache.
fn scan_of(clones: &[Matched]) -> contribmap_core::local::scan::ScanResult {
    scan_of_with(clones, &GitRunner::default())
}

fn scan_of_with(
    clones: &[Matched],
    runner: &GitRunner,
) -> contribmap_core::local::scan::ScanResult {
    scan_of_with_timeout(clones, runner, Duration::from_secs(60))
}

/// A scan with a chosen git deadline.
///
/// The deadline comes from the *request*, not the runner: `scan` replaces the
/// runner's timeout with `request.timeout`, which is the `git_timeout_secs`
/// knob. A test that sets only the runner's is silently ignored.
fn scan_of_with_timeout(
    clones: &[Matched],
    runner: &GitRunner,
    timeout: Duration,
) -> contribmap_core::local::scan::ScanResult {
    let emails = vec![EMAIL.to_string()];
    let forks = BTreeSet::new();
    let issues = BTreeSet::new();
    let request = ScanRequest {
        clones,
        emails: &emails,
        count_merge_commits: true,
        extra_branches: &[],
        jobs: Some(1),
        viewer_login: "me",
        organizations: None,
        user_owned_forks: &forks,
        issue_pr_repos: &issues,
        today: NaiveDate::from_ymd_opt(2027, 1, 10).expect("a date"),
        fetch: false,
        timeout,
        walk_errors: &[],
        cache: None,
    };
    scan(&request, runner, None)
}

/// A repository with one pushed commit on `main`.
fn pushed() -> (TestRepo, Matched) {
    let repo = TestRepo::new().expect("a fixture");
    repo.commit_at("base", "2026-12-01T10:00:00+00:00")
        .expect("a commit");
    repo.init_bare_origin().expect("an origin");
    let matched = matched(&repo);
    (repo, matched)
}

// --- empty and unborn repositories -----------------------------------------

#[test]
fn a_repository_with_no_commits_is_complete_and_empty_not_failed() {
    // `git log` on an unborn head exits non-zero on some versions and prints
    // nothing on others. Either way the honest answer is "no commits", not
    // "this repository could not be read": a fresh `git init` is a real
    // directory the walk will find.
    let repo = TestRepo::new().expect("a fixture");
    let clones = vec![matched(&repo)];

    let result = scan_of(&clones);

    assert_eq!(
        result.repos.len(),
        1,
        "the repository is reported even when it holds nothing"
    );
    assert_eq!(
        result.repos[0].completeness,
        ScanCompleteness::Complete,
        "an empty repository is readable, not broken: {:?}",
        result.repos[0].errors
    );
    assert!(result.commits.is_empty());
    assert!(
        result.repos[0].errors.is_empty(),
        "nothing went wrong, so nothing is reported: {:?}",
        result.repos[0].errors
    );
}

#[test]
fn a_repository_whose_only_ref_is_a_tag_is_empty_for_our_purposes() {
    // The scan looks at branches (D4), so a commit reachable only from a tag is
    // not a contribution source. It must not become a failure either: the clone
    // is readable, it simply has nothing the scan counts.
    let repo = TestRepo::new().expect("a fixture");
    repo.commit_at("tagged only", "2026-12-01T10:00:00+00:00")
        .expect("a commit");
    repo.git(&["tag", "v1"]).expect("a tag");
    repo.git(&["update-ref", "-d", "refs/heads/main"])
        .expect("the branch is gone, the tag is not");

    let clones = vec![matched(&repo)];

    let result = scan_of(&clones);

    assert_eq!(
        result.repos[0].completeness,
        ScanCompleteness::Complete,
        "a tag-only clone is readable: {:?}",
        result.repos[0].errors
    );
    assert!(
        result.commits.is_empty(),
        "tags are excluded by D4, so nothing is counted: {:?}",
        result
            .commits
            .iter()
            .map(|commit| &commit.subject)
            .collect::<Vec<_>>()
    );
}

// --- shallow clones --------------------------------------------------------

#[test]
fn a_shallow_clone_is_partial_and_says_from_when() {
    let repo = TestRepo::new().expect("a fixture");
    repo.commit_at("first", "2026-01-01T10:00:00+00:00")
        .expect("a commit");
    repo.commit_at("second", "2026-06-01T10:00:00+00:00")
        .expect("a commit");
    repo.commit_at("third", "2026-12-01T10:00:00+00:00")
        .expect("a commit");
    repo.init_bare_origin().expect("an origin");

    let clone_at = repo.beside("shallow");
    repo.clone_to(&clone_at, true).expect("a shallow clone");

    let result = scan_of(&[matched_at(&clone_at)]);

    match &result.repos[0].completeness {
        ScanCompleteness::Partial { complete_from } => {
            // The boundary is the oldest commit the shallow clone has. It must
            // be a real date, not the epoch: the epoch is the fallback for when
            // the boundary cannot be dated at all.
            assert!(
                *complete_from > NaiveDate::from_ymd_opt(2026, 1, 1).expect("a date"),
                "the boundary should be the cut, not the first commit ever: {complete_from}"
            );
        }
        other => panic!("a shallow clone is partial, not {other:?}"),
    }
    assert!(
        !result.commits.is_empty(),
        "a partial scan still reports what it can see"
    );
}

#[test]
fn unshallowing_the_same_clone_makes_it_complete_again() {
    let repo = TestRepo::new().expect("a fixture");
    repo.commit_at("first", "2026-01-01T10:00:00+00:00")
        .expect("a commit");
    repo.commit_at("second", "2026-06-01T10:00:00+00:00")
        .expect("a commit");
    repo.commit_at("third", "2026-12-01T10:00:00+00:00")
        .expect("a commit");
    repo.init_bare_origin().expect("an origin");

    let clone_at = repo.beside("unshallow");
    repo.clone_to(&clone_at, true).expect("a shallow clone");

    let shallow = scan_of(&[matched_at(&clone_at)]);
    assert!(matches!(
        shallow.repos[0].completeness,
        ScanCompleteness::Partial { .. }
    ));

    GitRunner::default()
        .run(&clone_at, &["fetch", "--unshallow"])
        .expect("an unshallow");

    let full = scan_of(&[matched_at(&clone_at)]);
    assert_eq!(full.repos[0].completeness, ScanCompleteness::Complete);
    assert!(
        full.commits.len() > shallow.commits.len(),
        "the unshallowed clone has history the shallow one could not see"
    );
}

// --- odd working-tree shapes ----------------------------------------------

#[test]
fn a_detached_head_still_scans_the_branch_it_was_detached_from() {
    let (repo, matched) = pushed();
    repo.commit_at("second", "2026-12-02T10:00:00+00:00")
        .expect("a commit");
    repo.detach().expect("a detached head");

    let result = scan_of(&[matched]);

    assert_eq!(result.repos[0].completeness, ScanCompleteness::Complete);
    assert_eq!(
        result.commits.len(),
        2,
        "detaching moves HEAD, not the branches"
    );
}

#[test]
fn a_linked_worktree_scans_as_the_same_repository() {
    // The worktree shares its object database and refs with the main clone, so
    // a scan of the worktree path sees the same commits. Discovery is what
    // collapses the two; the scan itself must not fail on a `.git` file.
    let (repo, _matched) = pushed();
    let worktree = repo.beside("wt");
    repo.add_worktree(&worktree, "side").expect("a worktree");

    let result = scan_of(&[matched_at(&worktree)]);

    assert_eq!(result.repos[0].completeness, ScanCompleteness::Complete);
    assert_eq!(
        result.commits.len(),
        1,
        "the base commit is visible here too"
    );
}

#[test]
fn a_submodule_inside_a_clone_does_not_break_the_parent() {
    let inner = TestRepo::new().expect("an inner fixture");
    inner
        .commit_at("inner", "2026-11-01T10:00:00+00:00")
        .expect("a commit");

    let (outer, matched) = pushed();
    outer
        .git_with(
            &[
                "-c",
                "protocol.file.allow=always",
                "submodule",
                "add",
                &inner.path().display().to_string(),
                "vendor",
            ],
            &[],
        )
        .expect("a submodule");
    outer
        .commit_at("add the submodule", "2026-12-03T10:00:00+00:00")
        .expect("a commit");

    let result = scan_of(&[matched]);

    assert_eq!(
        result.repos[0].completeness,
        ScanCompleteness::Complete,
        "a submodule is a gitlink, not a reason to fail: {:?}",
        result.repos[0].errors
    );
    assert_eq!(
        result.commits.len(),
        2,
        "the parent's own commits, and not the submodule's"
    );
    assert!(
        !result
            .commits
            .iter()
            .any(|commit| commit.subject == "inner"),
        "the submodule's history belongs to the submodule"
    );
}

// --- awkward commit contents ----------------------------------------------

#[test]
fn a_commit_message_that_is_not_utf8_survives_as_a_replacement() {
    // Git stores bytes; a commit written on a machine with a legacy encoding is
    // perfectly valid. It must be listed, counted, and readable — the lossy
    // decode is the tool's own limit and it must not cost the commit.
    let repo = TestRepo::new().expect("a fixture");
    repo.commit_at("base", "2026-12-01T10:00:00+00:00")
        .expect("a commit");

    let sha = repo
        .commit_bytes(
            b"caf\xe9 na\xefve \xff\xfe broken",
            b"Jos\xe9",
            "1796119200 +0000",
        )
        .expect("a commit with bytes");

    let result = scan_of(&[matched(&repo)]);

    assert_eq!(result.repos[0].completeness, ScanCompleteness::Complete);
    let found = result
        .commits
        .iter()
        .find(|commit| commit.sha == sha)
        .unwrap_or_else(|| {
            panic!(
                "the commit with a non-UTF-8 message was dropped; kept: {:?}",
                result
                    .commits
                    .iter()
                    .map(|commit| &commit.subject)
                    .collect::<Vec<_>>()
            )
        });
    assert!(
        found.subject.contains('\u{fffd}'),
        "the undecodable bytes are marked, not guessed: {:?}",
        found.subject
    );
    assert!(result.countable().count() >= 1, "it still counts");
}

#[test]
fn a_pre_epoch_timestamp_is_read_as_its_own_date() {
    // Git will not *write* a commit dated before 1970 — `hash-object` rejects
    // the author line with `badDate` — so there is no repository fixture for
    // this. The parser is where such a stamp would arrive, so it is tested
    // there: a negative epoch must not become the epoch, and must not be
    // rejected as unreadable.
    let record = b"abc123\x1f\x1fAuthor\x1fauthor@example.com\x1f\
1969-12-31T00:00:00+00:00\x1f1969-12-31T00:00:00+00:00\x1fmain\x1f\
an old one\0";

    let commits = contribmap_core::local::git::parse(record).expect("the record parses");

    assert_eq!(commits.len(), 1);
    assert_eq!(
        commits[0].authored_at.date_naive(),
        NaiveDate::from_ymd_opt(1969, 12, 31).expect("a date")
    );
    assert_eq!(
        commits[0].authored_at.timestamp(),
        -86_400,
        "the negative epoch survives as itself"
    );
}

#[test]
fn a_commit_dated_far_in_the_future_is_flagged_not_dropped() {
    let (repo, matched) = pushed();
    repo.commit_at("from the future", "2099-06-01T10:00:00+00:00")
        .expect("a commit");

    let result = scan_of(&[matched]);

    let future = result
        .commits
        .iter()
        .find(|commit| commit.subject == "from the future")
        .expect("the future commit is listed");
    assert!(
        future.future,
        "a commit dated after today is marked, so the projection can exclude it"
    );
}

#[test]
fn a_commit_dated_before_its_parent_is_counted_on_its_own_day() {
    // Clock skew: the author's machine was behind. The commit is real and its
    // date is what it says, so it counts on that day rather than being moved to
    // its parent's.
    let (repo, matched) = pushed();
    repo.commit_at("skewed", "2026-11-20T10:00:00+00:00")
        .expect("a commit older than its parent");

    let result = scan_of(&[matched]);

    let skewed = result
        .commits
        .iter()
        .find(|commit| commit.subject == "skewed")
        .expect("the skewed commit is listed");
    assert_eq!(
        skewed.authored_at.date_naive(),
        NaiveDate::from_ymd_opt(2026, 11, 20).expect("a date"),
        "the date is the commit's own, not its parent's"
    );
}

#[test]
fn a_very_long_subject_is_kept_whole() {
    // The command line clips it for display; the record must not be clipped,
    // because the redactor and the JSON output work on the whole string.
    let long = "x".repeat(4_000);
    let (repo, matched) = pushed();
    repo.commit_at(&long, "2026-12-04T10:00:00+00:00")
        .expect("a commit");

    let result = scan_of(&[matched]);

    let found = result
        .commits
        .iter()
        .find(|commit| commit.subject.len() > 1_000)
        .expect("the long subject is listed");
    assert_eq!(found.subject.len(), 4_000, "nothing truncated it");
}

// --- repositories that cannot be read ------------------------------------

#[test]
fn a_clone_that_never_answers_becomes_a_timeout_and_the_scan_returns() {
    // A clone on a network drive that has gone away. The deadline is the
    // request's (`git_timeout_secs`), and it must be enforced: a scan that waits
    // for a dead share is worse than one that reports it.
    let dir = tempfile::TempDir::new().expect("a temporary directory");
    let stub = GhStub::slow(dir.path(), 30, "ignored").expect("a stub");
    let runner = GitRunner::with_command(stub.program(), stub.args());

    let dead = dir.path().join("dead");
    std::fs::create_dir(&dead).expect("a directory");

    let started = std::time::Instant::now();
    let result = scan_of_with_timeout(&[matched_at(&dead)], &runner, Duration::from_millis(300));
    let elapsed = started.elapsed();

    match &result.repos[0].completeness {
        ScanCompleteness::Failed(reason) => {
            assert!(
                reason.contains("did not answer") || reason.contains("timeout"),
                "the failure names the deadline, not a parse error: {reason}"
            );
        }
        other => panic!("a clone that never answers is a failure, not {other:?}"),
    }
    assert!(
        elapsed < Duration::from_secs(20),
        "the deadline is enforced rather than waited out: {elapsed:?}"
    );
}

#[test]
fn a_broken_clone_does_not_stop_the_others() {
    // The whole reason the scan keeps failures to themselves: one unreadable
    // directory must not cost the run every other repository.
    let (_good, good_matched) = pushed();
    let dir = tempfile::TempDir::new().expect("a temporary directory");
    let broken = dir.path().join("broken");
    std::fs::create_dir(&broken).expect("a directory");

    let clones = vec![matched_at(&broken), good_matched];
    let result = scan_of(&clones);

    assert_eq!(result.repos.len(), 2);
    assert!(
        matches!(result.repos[0].completeness, ScanCompleteness::Failed(_)),
        "the unreadable one is reported: {:?}",
        result.repos[0].completeness
    );
    assert!(
        result.repos[1].errors.is_empty(),
        "the readable one reports nothing wrong: {:?}",
        result.repos[1].errors
    );
    assert!(
        result.commits.iter().any(|commit| commit.subject == "base"),
        "the readable clone's commit is still in the scan"
    );
}
#[test]
fn a_directory_that_is_not_a_repository_is_a_failure_with_a_reason() {
    let dir = tempfile::TempDir::new().expect("a temporary directory");
    let clones = vec![matched_at(dir.path())];

    let result = scan_of(&clones);

    match &result.repos[0].completeness {
        ScanCompleteness::Failed(reason) => {
            assert!(!reason.is_empty(), "a failure carries its reason");
        }
        other => panic!("a plain directory is not scannable, not {other:?}"),
    }
}

// --- replace refs and grafts ---------------------------------------------

#[test]
fn a_replace_ref_does_not_change_what_the_scan_reports() {
    // `--no-replace-objects` means the scan sees the real history rather than a
    // rewritten one, so a repository with a replace ref reads the same as one
    // without. The cache fingerprint records the refs separately, which is what
    // notices when they appear.
    let (repo, matched) = pushed();
    repo.commit_at("second", "2026-12-02T10:00:00+00:00")
        .expect("a commit");
    let head = repo.head().expect("a head");

    let before = scan_of(std::slice::from_ref(&matched));

    repo.git(&["replace", &head, &head]).expect("a replace ref");

    let after = scan_of(&[matched]);

    assert_eq!(
        before.commits.len(),
        after.commits.len(),
        "a replace ref pointing at itself changes nothing"
    );
    assert_eq!(after.repos[0].completeness, ScanCompleteness::Complete);
}
