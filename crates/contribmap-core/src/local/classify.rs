//! Commit states and eligibility (D4, D6).
//!
//! Two separate questions, answered separately:
//!
//! * **Where is the commit?** Reachable from the remote's default ref
//!   (`on_remote_default_branch`), from the local default branch only
//!   (`unpushed`), or from some other branch (`pending`). Reachability is read
//!   from `git rev-list`, not from the label git printed.
//! * **Would GitHub count it?** Four conditions, each `established`, `failed` or
//!   `unknown`, and only positive evidence establishes one. One failure makes the
//!   commit ineligible; otherwise one unknown makes it uncertain.
//!
//! A projection never promises that a commit will be counted — only that nothing
//! known rules it out.

use std::collections::BTreeSet;
use std::path::Path;

use chrono::NaiveDate;

use crate::github::repos::RepoInfo;
use crate::local::discover::{default_ref, Clone, DefaultRef, DefaultSource};
use crate::local::git::{GitError, GitRunner};
use crate::local::relationship::{relationship, Evidence};
use crate::model::{CommitRecord, CommitState, Eligibility, Relationship, RepoId, RepoKey};

/// Everything one repository's scan needs to know.
#[derive(Debug, Clone, Copy)]
pub struct ScanInput<'a> {
    /// The clone to scan.
    pub clone: &'a Clone,
    /// What GitHub says about it, when it matched something.
    pub repo: Option<&'a RepoInfo>,
    /// The viewer's login.
    pub viewer_login: &'a str,
    /// The viewer's organisations, or `None` when unreadable.
    pub organizations: Option<&'a [String]>,
    /// Repositories the viewer owns that are forks.
    pub user_owned_forks: &'a BTreeSet<RepoKey>,
    /// Repositories the viewer opened an issue or pull request in.
    pub issue_pr_repos: &'a BTreeSet<RepoKey>,
    /// The addresses linked to the account (D6).
    pub emails: &'a [String],
    /// Whether the clone serves a project site (`[[local.repo]] pages_site`).
    pub pages_site: bool,
    /// Branches whose commits are classified rather than counted twice.
    pub extra_branches: &'a [String],
    /// The day the run is for.
    pub today: NaiveDate,
}

/// Scans one clone: every commit, with its state and its eligibility.
///
/// # Errors
///
/// [`GitError`] when the log or a `rev-list` cannot be read.
pub fn scan(input: &ScanInput<'_>, runner: &GitRunner) -> Result<Vec<CommitRecord>, GitError> {
    let github_default = input.repo.and_then(|repo| repo.default_branch.as_deref());
    let decided = default_ref(&input.clone.path, github_default, runner);
    let gathered = gather(&input.clone.path, input.extra_branches, runner, decided)?;
    Ok(assemble(input, gathered))
}

/// Everything a scan has to ask `git` for: the log and the reachability sets.
///
/// Kept apart from [`assemble`] because this is the expensive half and the only
/// half worth caching: the classification below depends on inputs — the address
/// list, the matched repository, the viewer's evidence — that change without the
/// repository changing.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Gathered {
    /// Every commit the log returned.
    pub commits: Vec<crate::local::git::RawCommit>,
    /// The default ref that was decided, and how.
    pub default: Option<crate::local::discover::DefaultRef>,
    /// Commits reachable from the remote's default ref.
    pub remote: BTreeSet<String>,
    /// Commits reachable from the local default branch.
    pub local: BTreeSet<String>,
    /// Commits reachable from each extra projection branch.
    pub extra: Vec<BTreeSet<String>>,
}

/// Asks `git` for the log and the reachability sets.
///
/// The default ref is a parameter rather than something this asks for again: the
/// caller has already needed it — for the cache fingerprint, or for the probe
/// that also answers the shallow question — and computing it twice was the
/// single largest cost of a warm scan (M8.2).
///
/// # Errors
///
/// [`GitError`] when the log or a `rev-list` cannot be read.
pub fn gather(
    path: &Path,
    extra_branches: &[String],
    runner: &GitRunner,
    default: Option<DefaultRef>,
) -> Result<Gathered, GitError> {
    let commits = runner.log(path)?;

    let remote_ref = default.as_ref().and_then(|decided| match decided.source {
        DefaultSource::OriginHead
        | DefaultSource::Github
        | DefaultSource::OriginMain
        | DefaultSource::OriginMaster => Some(format!("refs/remotes/origin/{}", decided.branch)),
        DefaultSource::LocalMain | DefaultSource::LocalMaster | DefaultSource::CurrentHead => None,
    });
    let local_ref = default
        .as_ref()
        .map(|decided| format!("refs/heads/{}", decided.branch));

    let remote = remote_ref
        .as_deref()
        .map(|reference| rev_list(path, reference, runner))
        .unwrap_or_default();
    let local = local_ref
        .as_deref()
        .map(|reference| rev_list(path, reference, runner))
        .unwrap_or_default();
    let extra = extra_branches
        .iter()
        .map(|branch| rev_list(path, &format!("refs/remotes/origin/{branch}"), runner))
        .collect();

    Ok(Gathered {
        commits,
        default,
        remote,
        local,
        extra,
    })
}

/// Turns the gathered parts into records, applying the four conditions.
#[must_use]
pub fn assemble(input: &ScanInput<'_>, gathered: Gathered) -> Vec<CommitRecord> {
    if gathered.commits.is_empty() {
        return Vec::new();
    }

    let github_default = input.repo.and_then(|repo| repo.default_branch.as_deref());
    let default = gathered.default;

    // A default branch that is only a local guess, or that disagrees with
    // GitHub's own answer, is not evidence of anything.
    let default_is_uncertain = default.as_ref().is_none_or(|decided| {
        decided.guess
            || matches!(
                decided.source,
                DefaultSource::LocalMain | DefaultSource::LocalMaster
            )
            || github_default.is_some_and(|expected| expected != decided.branch)
    });

    let mut records = Vec::with_capacity(gathered.commits.len());

    for commit in gathered.commits {
        let in_extra = gathered.extra.iter().any(|set| set.contains(&commit.sha));
        let state = if gathered.remote.contains(&commit.sha) || in_extra {
            CommitState::OnRemoteDefaultBranch
        } else if gathered.local.contains(&commit.sha) {
            CommitState::Unpushed
        } else {
            CommitState::Pending
        };

        let on_gh_pages = commit.source_ref.ends_with("gh-pages");

        let eligibility = eligibility(
            input,
            &commit.author_email,
            in_extra,
            on_gh_pages,
            default_is_uncertain,
        );

        records.push(CommitRecord {
            repo: RepoId {
                path: input.clone.path.clone(),
                display: input.clone.display(),
                key: input.clone.key.clone(),
            },
            sha: commit.sha,
            is_merge: commit.parents.len() > 1,
            author_name: commit.author_name,
            author_email: commit.author_email,
            future: commit.authored_at.date_naive() > input.today,
            authored_at: commit.authored_at,
            committed_at: commit.committed_at,
            subject: commit.subject,
            source_ref: commit.source_ref,
            state,
            eligibility,
        });
    }

    records
}

/// One condition's verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Condition {
    /// Positive evidence.
    Established,
    /// Evidence that it does not count.
    Failed(&'static str),
    /// No evidence either way.
    Unknown(&'static str),
}

/// Evaluates the four conditions of D4 and combines them.
///
/// A failure beats an unknown, and the reasons are emitted in a fixed order so
/// two runs over the same repository never disagree about why.
fn eligibility(
    input: &ScanInput<'_>,
    author_email: &str,
    in_extra: bool,
    on_gh_pages: bool,
    default_is_uncertain: bool,
) -> Eligibility {
    // 1. Identity: the address must be one the account is linked to.
    let identity = if input.emails.is_empty() {
        Condition::Unknown("identity_unknown")
    } else if input
        .emails
        .iter()
        .any(|email| email.eq_ignore_ascii_case(author_email))
    {
        Condition::Established
    } else {
        Condition::Failed("email_not_linked")
    };

    // 2. Standalone: a fork is never credited.
    let standalone = match input.repo {
        None => Condition::Unknown("unmatched"),
        Some(repo) if repo.repo.is_fork => Condition::Failed("fork"),
        Some(_) => Condition::Established,
    };

    // 3. Branch: on the default branch, or on `gh-pages` for a project site.
    let branch = if on_gh_pages && !input.pages_site {
        Condition::Unknown("gh_pages")
    } else if in_extra {
        Condition::Unknown("extra_branch")
    } else if default_is_uncertain {
        Condition::Unknown("default_branch")
    } else {
        Condition::Established
    };

    // 4. Relationship: positive evidence, or nothing.
    let basis: Option<Relationship> = input.repo.and_then(|repo| {
        relationship(&Evidence {
            repo,
            viewer_login: input.viewer_login,
            organizations: input.organizations,
            user_owned_forks: input.user_owned_forks,
            issue_pr_repos: input.issue_pr_repos,
        })
    });
    let relationship = match basis {
        Some(_) => Condition::Established,
        None => Condition::Unknown("relationship"),
    };

    let conditions = [identity, standalone, branch, relationship];

    // `fork` before `email_not_linked`: the order is part of the contract.
    let failed: Vec<&'static str> = [conditions[1], conditions[0], conditions[2], conditions[3]]
        .into_iter()
        .filter_map(|condition| match condition {
            Condition::Failed(reason) => Some(reason),
            _ => None,
        })
        .collect();
    if let Some(reason) = failed.first() {
        return Eligibility::Ineligible(reason);
    }

    let unknown: Vec<&'static str> = conditions
        .into_iter()
        .filter_map(|condition| match condition {
            Condition::Unknown(reason) => Some(reason),
            _ => None,
        })
        .collect();
    if !unknown.is_empty() {
        return Eligibility::Uncertain(unknown);
    }

    match basis {
        Some(basis) => Eligibility::Eligible(basis),
        // Unreachable: an established relationship condition implies a basis.
        None => Eligibility::Uncertain(vec!["relationship"]),
    }
}

/// The set of commits reachable from `reference`, or nothing when it is absent.
fn rev_list(path: &Path, reference: &str, runner: &GitRunner) -> BTreeSet<String> {
    runner
        .run(path, &["rev-list", reference])
        .map(|output| {
            output
                .stdout_lossy()
                .lines()
                .map(|line| line.trim().to_string())
                .filter(|line| !line.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::github::repos::RepoRef;
    use crate::model::CommitState as State;
    use crate::model::RepositoryPermission;
    use contribmap_testkit::repo::TestRepo;

    const EMAIL: &str = "test@example.com";

    fn make_info(owner: &str, permission: Option<RepositoryPermission>, fork: bool) -> RepoInfo {
        RepoInfo {
            repo: RepoRef {
                name_with_owner: format!("{owner}/repo"),
                url: "https://example.invalid/repo".to_string(),
                is_private: false,
                is_fork: fork,
            },
            owner: owner.to_string(),
            default_branch: Some("main".to_string()),
            viewer_permission: permission,
            parent: None,
        }
    }

    fn clone_of(repo: &TestRepo) -> Clone {
        Clone {
            path: repo.path().to_path_buf(),
            remote: Some((
                "origin".to_string(),
                "git@github.com:me/repo.git".to_string(),
            )),
            key: RepoKey::parse("me/repo"),
        }
    }

    /// A repository with an origin and one pushed commit.
    fn pushed_repo() -> (TestRepo, Clone) {
        let repo = TestRepo::new().expect("a fixture");
        repo.commit_at("base", "2026-12-01T10:00:00+00:00")
            .expect("a commit");
        repo.init_bare_origin().expect("an origin");
        let clone = clone_of(&repo);
        (repo, clone)
    }

    fn scan_with<'a>(
        clone: &'a Clone,
        repo: Option<&'a RepoInfo>,
        pages_site: bool,
        emails: &'a [String],
        extra: &'a [String],
    ) -> Vec<CommitRecord> {
        let forks = BTreeSet::new();
        let issues = BTreeSet::new();
        let input = ScanInput {
            clone,
            repo,
            viewer_login: "me",
            organizations: None,
            user_owned_forks: &forks,
            issue_pr_repos: &issues,
            emails,
            pages_site,
            extra_branches: extra,
            today: NaiveDate::from_ymd_opt(2026, 12, 7).expect("a date"),
        };
        scan(&input, &GitRunner::default()).expect("a scan")
    }

    fn emails() -> Vec<String> {
        vec![EMAIL.to_string()]
    }

    #[test]
    fn a_pushed_commit_is_on_the_remote_default_branch() {
        let (repo, clone) = pushed_repo();
        let info = make_info("me", None, false);
        let list = emails();

        let commits = scan_with(&clone, Some(&info), false, &list, &[]);

        assert_eq!(commits.len(), 1);
        assert_eq!(commits[0].state, State::OnRemoteDefaultBranch);
        assert_eq!(
            commits[0].eligibility,
            Eligibility::Eligible(Relationship::Owner)
        );
        assert_eq!(
            commits[0].repo.display,
            repo.path().file_name().unwrap().to_string_lossy()
        );
    }

    #[test]
    fn a_local_commit_ahead_of_origin_is_unpushed() {
        let (repo, clone) = pushed_repo();
        repo.commit_at("not pushed", "2026-12-02T10:00:00+00:00")
            .expect("a commit");
        let info = make_info("me", None, false);
        let list = emails();

        let commits = scan_with(&clone, Some(&info), false, &list, &[]);
        let unpushed = commits
            .iter()
            .find(|commit| commit.subject == "not pushed")
            .expect("the local commit");

        assert_eq!(unpushed.state, State::Unpushed);
    }

    #[test]
    fn a_branch_only_commit_is_pending() {
        let (repo, clone) = pushed_repo();
        repo.branch("feature").expect("a branch");
        repo.commit_at("branch work", "2026-12-02T10:00:00+00:00")
            .expect("a commit");
        repo.checkout("main").expect("main");
        let info = make_info("me", None, false);
        let list = emails();

        let commits = scan_with(&clone, Some(&info), false, &list, &[]);
        let branch_commit = commits
            .iter()
            .find(|commit| commit.subject == "branch work")
            .expect("the branch commit");

        assert_eq!(branch_commit.state, State::Pending);
    }

    #[test]
    fn a_merge_becomes_on_the_remote_default_branch_only_after_it_is_pushed() {
        let (repo, clone) = pushed_repo();
        repo.branch("side").expect("a branch");
        repo.commit_at("side work", "2026-12-02T10:00:00+00:00")
            .expect("a commit");
        repo.checkout("main").expect("main");
        repo.commit_at("main work", "2026-12-03T10:00:00+00:00")
            .expect("a commit");
        repo.merge("side", "2026-12-04T10:00:00+00:00", true)
            .expect("a merge");
        let info = make_info("me", None, false);
        let list = emails();

        let before = scan_with(&clone, Some(&info), false, &list, &[]);
        let merge = before
            .iter()
            .find(|commit| commit.subject == "merge")
            .expect("the merge");
        assert_eq!(merge.state, State::Unpushed, "the merge is not pushed yet");

        repo.push().expect("a push");
        let after = scan_with(&clone, Some(&info), false, &list, &[]);
        let merge = after
            .iter()
            .find(|commit| commit.subject == "merge")
            .expect("the merge");
        assert_eq!(merge.state, State::OnRemoteDefaultBranch);
    }

    #[test]
    fn a_fork_clone_is_ineligible() {
        let (repo, clone) = pushed_repo();
        let info = make_info("me", Some(RepositoryPermission::Write), true);
        let list = emails();

        let commits = scan_with(&clone, Some(&info), false, &list, &[]);

        assert_eq!(commits.len(), 1);
        assert_eq!(commits[0].eligibility, Eligibility::Ineligible("fork"));
        let _ = repo;
    }

    #[test]
    fn read_permission_is_uncertain_while_write_is_eligible() {
        let (_repo, clone) = pushed_repo();
        let list = emails();

        let read = make_info("someone", Some(RepositoryPermission::Read), false);
        let uncertain = scan_with(&clone, Some(&read), false, &list, &[]);
        assert_eq!(
            uncertain[0].eligibility,
            Eligibility::Uncertain(vec!["relationship"])
        );

        let write = make_info("someone", Some(RepositoryPermission::Write), false);
        let eligible = scan_with(&clone, Some(&write), false, &list, &[]);
        assert_eq!(
            eligible[0].eligibility,
            Eligibility::Eligible(Relationship::Permission(RepositoryPermission::Write))
        );
    }

    #[test]
    fn a_forked_repository_is_eligible_by_the_fork() {
        let (_repo, clone) = pushed_repo();
        let info = make_info("someone", Some(RepositoryPermission::Read), true);
        let list = emails();
        let forks: BTreeSet<RepoKey> = [RepoKey::parse("someone/repo").expect("a key")]
            .into_iter()
            .collect();
        let issues = BTreeSet::new();
        let input = ScanInput {
            clone: &clone,
            repo: Some(&info),
            viewer_login: "me",
            organizations: None,
            user_owned_forks: &forks,
            issue_pr_repos: &issues,
            emails: &list,
            pages_site: false,
            extra_branches: &[],
            today: NaiveDate::from_ymd_opt(2026, 12, 7).expect("a date"),
        };

        let commits = scan(&input, &GitRunner::default()).expect("a scan");

        // `info` says it is a fork, so the standalone condition fails first.
        assert_eq!(commits[0].eligibility, Eligibility::Ineligible("fork"));

        let not_a_fork = make_info("someone", Some(RepositoryPermission::Read), false);
        let input = ScanInput {
            repo: Some(&not_a_fork),
            ..input
        };
        let commits = scan(&input, &GitRunner::default()).expect("a scan");
        assert_eq!(
            commits[0].eligibility,
            Eligibility::Eligible(Relationship::Forked)
        );
    }

    #[test]
    fn an_unmatched_clone_is_uncertain_and_so_is_source_local() {
        let (_repo, clone) = pushed_repo();
        let list = emails();

        let commits = scan_with(&clone, None, false, &list, &[]);

        assert_eq!(
            commits[0].eligibility,
            Eligibility::Uncertain(vec!["unmatched", "relationship"])
        );
    }

    #[test]
    fn an_empty_address_list_makes_everything_uncertain() {
        let (_repo, clone) = pushed_repo();
        let info = make_info("me", None, false);
        let empty: Vec<String> = Vec::new();

        let commits = scan_with(&clone, Some(&info), false, &empty, &[]);

        assert_eq!(
            commits[0].eligibility,
            Eligibility::Uncertain(vec!["identity_unknown"])
        );
    }

    #[test]
    fn an_address_that_is_not_linked_makes_the_commit_ineligible() {
        let (_repo, clone) = pushed_repo();
        let info = make_info("me", None, false);
        let other = vec!["someone@else.invalid".to_string()];

        let commits = scan_with(&clone, Some(&info), false, &other, &[]);

        assert_eq!(
            commits[0].eligibility,
            Eligibility::Ineligible("email_not_linked")
        );
    }

    #[test]
    fn a_disagreeing_default_branch_is_uncertain() {
        let (_repo, clone) = pushed_repo();
        let mut info = make_info("me", None, false);
        info.default_branch = Some("trunk".to_string());
        let list = emails();

        let commits = scan_with(&clone, Some(&info), false, &list, &[]);

        assert_eq!(
            commits[0].eligibility,
            Eligibility::Uncertain(vec!["default_branch"])
        );
    }

    #[test]
    fn a_commit_only_on_gh_pages_needs_a_project_site() {
        let (repo, clone) = pushed_repo();
        repo.branch("gh-pages").expect("a branch");
        repo.commit_at("site", "2026-12-02T10:00:00+00:00")
            .expect("a commit");
        repo.git(&["push", "origin", "gh-pages"]).expect("a push");
        repo.checkout("main").expect("main");
        repo.git(&["branch", "-D", "gh-pages"]).expect("delete");
        repo.git(&["fetch", "origin"]).expect("a fetch");
        let info = make_info("me", None, false);
        let list = emails();

        let without = scan_with(&clone, Some(&info), false, &list, &[]);
        let site = without
            .iter()
            .find(|commit| commit.subject == "site")
            .expect("the site commit");
        assert_eq!(site.state, State::Pending);
        assert_eq!(site.eligibility, Eligibility::Uncertain(vec!["gh_pages"]));

        let with = scan_with(&clone, Some(&info), true, &list, &[]);
        let site = with
            .iter()
            .find(|commit| commit.subject == "site")
            .expect("the site commit");
        assert_eq!(site.eligibility, Eligibility::Eligible(Relationship::Owner));
    }

    #[test]
    fn an_extra_projection_branch_is_classified_but_not_established() {
        let (repo, clone) = pushed_repo();
        repo.branch("release").expect("a branch");
        repo.commit_at("release work", "2026-12-02T10:00:00+00:00")
            .expect("a commit");
        repo.git(&["push", "origin", "release"]).expect("a push");
        repo.checkout("main").expect("main");
        repo.git(&["branch", "-D", "release"]).expect("delete");
        repo.git(&["fetch", "origin"]).expect("a fetch");
        let info = make_info("me", None, false);
        let list = emails();
        let extra = vec!["release".to_string()];

        let commits = scan_with(&clone, Some(&info), false, &list, &extra);
        let release = commits
            .iter()
            .find(|commit| commit.subject == "release work")
            .expect("the release commit");

        assert_eq!(release.state, State::OnRemoteDefaultBranch);
        assert_eq!(
            release.eligibility,
            Eligibility::Uncertain(vec!["extra_branch"])
        );
    }

    #[test]
    fn a_future_dated_commit_is_flagged() {
        let (repo, clone) = pushed_repo();
        repo.commit_at("from the future", "2027-03-01T10:00:00+00:00")
            .expect("a commit");
        let info = make_info("me", None, false);
        let list = emails();

        let commits = scan_with(&clone, Some(&info), false, &list, &[]);
        let future = commits
            .iter()
            .find(|commit| commit.subject == "from the future")
            .expect("the future commit");

        assert!(future.future);
        assert!(!commits
            .iter()
            .filter(|c| c.subject == "base")
            .any(|c| c.future));
    }

    #[test]
    fn a_repository_with_no_remote_has_unpushed_commits() {
        let repo = TestRepo::new().expect("a fixture");
        repo.commit_at("local only", "2026-12-01T10:00:00+00:00")
            .expect("a commit");
        let clone = Clone {
            path: repo.path().to_path_buf(),
            remote: None,
            key: None,
        };
        let info = make_info("me", None, false);
        let list = emails();

        let commits = scan_with(&clone, Some(&info), false, &list, &[]);

        assert_eq!(commits.len(), 1);
        assert_eq!(commits[0].state, State::Unpushed);
    }
}
