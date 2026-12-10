//! Positive evidence that GitHub would credit a repository (D4).
//!
//! GitHub's own words are "collaborator, organisation member, fork, or opened an
//! issue or pull request". Anything else — visibility, being in a list, a
//! permission of `READ` — is not evidence, and the difference matters: a missing
//! piece of evidence makes a commit *uncertain*, never counted and never refused.

use std::collections::BTreeSet;

use crate::github::repos::RepoInfo;
use crate::model::{Relationship, RepoKey, RepositoryPermission};

/// What is known about a repository and the viewer.
#[derive(Debug, Clone, Copy)]
pub struct Evidence<'a> {
    /// What GitHub says about the repository.
    pub repo: &'a RepoInfo,
    /// The viewer's login.
    pub viewer_login: &'a str,
    /// The organisations the viewer belongs to, or `None` when unreadable.
    pub organizations: Option<&'a [String]>,
    /// Repositories the viewer owns that are forks.
    pub user_owned_forks: &'a BTreeSet<RepoKey>,
    /// Repositories the viewer has opened an issue or pull request in.
    pub issue_pr_repos: &'a BTreeSet<RepoKey>,
}

/// The first positive evidence, in the order D4 fixes.
///
/// `None` means "no evidence found", which is not the same as "evidence that it
/// does not count": the caller turns it into `unknown(relationship)`.
#[must_use]
pub fn relationship(evidence: &Evidence<'_>) -> Option<Relationship> {
    let repo = evidence.repo;
    let key = RepoKey::parse(&repo.repo.name_with_owner);

    if let Some(permission) = repo.viewer_permission {
        if permission != RepositoryPermission::Read {
            return Some(Relationship::Permission(permission));
        }
    }

    if repo.owner.eq_ignore_ascii_case(evidence.viewer_login) {
        return Some(Relationship::Owner);
    }

    if let Some(organizations) = evidence.organizations {
        if organizations
            .iter()
            .any(|organization| organization.eq_ignore_ascii_case(&repo.owner))
        {
            return Some(Relationship::OrgMember);
        }
    }

    if let Some(key) = &key {
        if evidence.user_owned_forks.contains(key) {
            return Some(Relationship::Forked);
        }
        if evidence.issue_pr_repos.contains(key) {
            return Some(Relationship::OpenedIssueOrPr);
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::github::repos::RepoRef;

    fn repo(owner: &str, permission: Option<RepositoryPermission>, fork: bool) -> RepoInfo {
        RepoInfo {
            repo: RepoRef {
                name_with_owner: format!("{owner}/thing"),
                url: "https://example.invalid/thing".to_string(),
                is_private: false,
                is_fork: fork,
            },
            owner: owner.to_string(),
            default_branch: Some("main".to_string()),
            viewer_permission: permission,
            parent: None,
        }
    }

    fn key(text: &str) -> RepoKey {
        RepoKey::parse(text).expect("a key")
    }

    fn evidence<'a>(
        repo: &'a RepoInfo,
        forks: &'a BTreeSet<RepoKey>,
        issues: &'a BTreeSet<RepoKey>,
    ) -> Evidence<'a> {
        Evidence {
            repo,
            viewer_login: "me",
            organizations: None,
            user_owned_forks: forks,
            issue_pr_repos: issues,
        }
    }

    #[test]
    fn a_write_permission_is_evidence() {
        let forks = BTreeSet::new();
        let issues = BTreeSet::new();
        let info = repo("someone", Some(RepositoryPermission::Write), false);

        assert_eq!(
            relationship(&evidence(&info, &forks, &issues)),
            Some(Relationship::Permission(RepositoryPermission::Write))
        );
    }

    #[test]
    fn a_read_permission_is_never_evidence() {
        let forks = BTreeSet::new();
        let issues = BTreeSet::new();
        let info = repo("someone", Some(RepositoryPermission::Read), false);

        assert_eq!(relationship(&evidence(&info, &forks, &issues)), None);
    }

    #[test]
    fn owning_it_is_evidence_even_with_read_only() {
        let forks = BTreeSet::new();
        let issues = BTreeSet::new();
        let info = repo("me", Some(RepositoryPermission::Read), false);

        assert_eq!(
            relationship(&evidence(&info, &forks, &issues)),
            Some(Relationship::Owner)
        );
    }

    #[test]
    fn organisation_membership_is_evidence_only_when_the_list_is_readable() {
        let forks = BTreeSet::new();
        let issues = BTreeSet::new();
        let info = repo("acme", Some(RepositoryPermission::Read), false);
        let organizations = vec!["ACME".to_string()];

        let readable = Evidence {
            organizations: Some(&organizations),
            ..evidence(&info, &forks, &issues)
        };
        assert_eq!(relationship(&readable), Some(Relationship::OrgMember));

        let unreadable = Evidence {
            organizations: None,
            ..evidence(&info, &forks, &issues)
        };
        assert_eq!(relationship(&unreadable), None, "unreadable is not absent");
    }

    #[test]
    fn a_fork_the_viewer_owns_is_evidence() {
        let forks: BTreeSet<RepoKey> = [key("me/thing")].into_iter().collect();
        let issues = BTreeSet::new();
        let info = repo("me", Some(RepositoryPermission::Read), true);

        assert_eq!(
            relationship(&evidence(&info, &forks, &issues)),
            Some(Relationship::Owner),
            "the owner check comes first"
        );

        let someone_elses = repo("someone", Some(RepositoryPermission::Read), true);
        let forks: BTreeSet<RepoKey> = [key("someone/thing")].into_iter().collect();
        assert_eq!(
            relationship(&evidence(&someone_elses, &forks, &issues)),
            Some(Relationship::Forked)
        );
    }

    #[test]
    fn an_issue_or_pull_request_is_the_last_resort() {
        let forks = BTreeSet::new();
        let issues: BTreeSet<RepoKey> = [key("someone/thing")].into_iter().collect();
        let info = repo("someone", Some(RepositoryPermission::Read), false);

        assert_eq!(
            relationship(&evidence(&info, &forks, &issues)),
            Some(Relationship::OpenedIssueOrPr)
        );
    }

    #[test]
    fn nothing_at_all_is_none() {
        let forks = BTreeSet::new();
        let issues = BTreeSet::new();
        let info = repo("someone", None, false);

        assert_eq!(relationship(&evidence(&info, &forks, &issues)), None);
    }
}
