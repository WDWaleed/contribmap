//! Domain types shared by the GitHub and local layers (§7).
//!
//! These are the shapes both sides speak: a repository key, the permission the
//! viewer holds on one, and a local commit with everything the projection needs
//! to decide whether it counts. Nothing here talks to a network or a disk.

use std::path::PathBuf;

use chrono::{DateTime, FixedOffset};

/// A repository's identity, as `owner/name`.
///
/// Always lower-case: GitHub treats owner and repository names case-insensitively,
/// and comparing `Owner/Repo` with `owner/repo` as different would be a bug that
/// only shows up on somebody else's account. The original spelling is kept in
/// [`RepoId::display`] for anything the user reads.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RepoKey(pub String);

impl RepoKey {
    /// The key for `owner/name`, lower-cased.
    #[must_use]
    pub fn new(owner: &str, name: &str) -> Self {
        RepoKey(format!("{}/{}", owner.to_lowercase(), name.to_lowercase()))
    }

    /// Parses an `owner/name` string, lower-casing it.
    ///
    /// `None` when the text is not exactly two non-empty parts.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (owner, name) = text.split_once('/')?;
        if owner.is_empty() || name.is_empty() || name.contains('/') {
            return None;
        }
        Some(RepoKey::new(owner, name))
    }

    /// The owner part.
    #[must_use]
    pub fn owner(&self) -> &str {
        self.0.split_once('/').map_or("", |(owner, _)| owner)
    }

    /// The repository name.
    #[must_use]
    pub fn name(&self) -> &str {
        self.0.split_once('/').map_or("", |(_, name)| name)
    }
}

impl std::fmt::Display for RepoKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// The viewer's permission on a repository.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepositoryPermission {
    /// Admin.
    Admin,
    /// Maintain.
    Maintain,
    /// Write.
    Write,
    /// Triage.
    Triage,
    /// Read.
    Read,
}

impl RepositoryPermission {
    /// Parses the value GitHub returns.
    #[must_use]
    pub fn from_api(text: &str) -> Option<Self> {
        match text {
            "ADMIN" => Some(RepositoryPermission::Admin),
            "MAINTAIN" => Some(RepositoryPermission::Maintain),
            "WRITE" => Some(RepositoryPermission::Write),
            "TRIAGE" => Some(RepositoryPermission::Triage),
            "READ" => Some(RepositoryPermission::Read),
            _ => None,
        }
    }

    /// The spelling GitHub uses.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            RepositoryPermission::Admin => "ADMIN",
            RepositoryPermission::Maintain => "MAINTAIN",
            RepositoryPermission::Write => "WRITE",
            RepositoryPermission::Triage => "TRIAGE",
            RepositoryPermission::Read => "READ",
        }
    }
}

/// Where a local commit stands relative to the remote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitState {
    /// Reachable from the remote's default branch: GitHub has it.
    OnRemoteDefaultBranch,
    /// On the default branch locally, but not on the remote's.
    Unpushed,
    /// Reachable only from some other branch.
    Pending,
}

impl CommitState {
    /// The state as it appears in a report.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            CommitState::OnRemoteDefaultBranch => "on_remote_default_branch",
            CommitState::Unpushed => "unpushed",
            CommitState::Pending => "pending",
        }
    }
}

/// The positive evidence that GitHub would credit a repository's commits (D4).
///
/// Only evidence is listed. The absence of evidence is
/// [`Eligibility::Uncertain`], never a guess.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Relationship {
    /// The viewer holds a permission on the repository.
    Permission(RepositoryPermission),
    /// The viewer owns it.
    Owner,
    /// The viewer is a member of the owning organisation.
    OrgMember,
    /// It is a fork of something the viewer can reach.
    Forked,
    /// The viewer opened an issue or pull request there.
    OpenedIssueOrPr,
}

impl Relationship {
    /// The relationship as it appears in a report.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Relationship::Permission(permission) => match permission {
                RepositoryPermission::Admin => "permission_admin",
                RepositoryPermission::Maintain => "permission_maintain",
                RepositoryPermission::Write => "permission_write",
                RepositoryPermission::Triage => "permission_triage",
                RepositoryPermission::Read => "permission_read",
            },
            Relationship::Owner => "owner",
            Relationship::OrgMember => "org_member",
            Relationship::Forked => "forked",
            Relationship::OpenedIssueOrPr => "opened_issue_or_pr",
        }
    }
}

/// Whether a commit may count towards a projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Eligibility {
    /// Positive evidence that GitHub would credit it.
    Eligible(Relationship),
    /// A stable reason why it cannot count.
    Ineligible(&'static str),
    /// The evidence is missing, and the commit is counted as uncertain.
    Uncertain(Vec<&'static str>),
}

impl Eligibility {
    /// Whether the commit is counted at all.
    #[must_use]
    pub fn counts(&self) -> bool {
        !matches!(self, Eligibility::Ineligible(_))
    }

    /// Whether the count is uncertain.
    #[must_use]
    pub fn is_uncertain(&self) -> bool {
        matches!(self, Eligibility::Uncertain(_))
    }
}

/// A local clone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoId {
    /// Where the clone is on disk.
    pub path: PathBuf,
    /// The name shown to the user: the directory name, not the remote.
    pub display: String,
    /// The GitHub repository it matches, when it matches one.
    ///
    /// `None` for a clone with no GitHub remote, or one that points somewhere
    /// else: such a clone is still scanned, it simply has no identity to compare
    /// against.
    pub key: Option<RepoKey>,
}

/// One commit, as read from a local clone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitRecord {
    /// The clone it came from.
    pub repo: RepoId,
    /// The full hash.
    pub sha: String,
    /// Whether it has more than one parent.
    pub is_merge: bool,
    /// The author's name.
    pub author_name: String,
    /// The author's address.
    pub author_email: String,
    /// The author timestamp, with the offset it was written in.
    pub authored_at: DateTime<FixedOffset>,
    /// The committer timestamp, with its offset.
    pub committed_at: DateTime<FixedOffset>,
    /// The first line of the message.
    pub subject: String,
    /// The ref it was found on.
    pub source_ref: String,
    /// Where it stands relative to the remote.
    pub state: CommitState,
    /// Whether it may count.
    pub eligibility: Eligibility,
    /// Whether its day is after today.
    pub future: bool,
}

/// Where a day's level came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LevelValue {
    /// GitHub's own level, copied verbatim.
    Github(crate::calendar::GhLevel),
    /// A model's answer, always labelled as a projection.
    Projected {
        /// The level, 0–4.
        level: u8,
        /// The model that produced it, with its parameters.
        model: String,
        /// Whether another admissible rule would have said otherwise.
        uncertain: bool,
    },
}

impl LevelValue {
    /// The level as 0–4.
    #[must_use]
    pub fn level(&self) -> u8 {
        match self {
            LevelValue::Github(level) => level.value(),
            LevelValue::Projected { level, .. } => *level,
        }
    }

    /// Whether this is a projection.
    #[must_use]
    pub fn is_projected(&self) -> bool {
        matches!(self, LevelValue::Projected { .. })
    }
}

/// Which local-only terms a projection includes (D9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProjectionInclude {
    /// Commits on the default branch that are not on the remote.
    pub unpushed: bool,
    /// Commits reachable only from other branches.
    pub pending: bool,
    /// Future-dated commits GitHub has not counted.
    pub unreflected_future: bool,
    /// Merge commits.
    pub merges: bool,
}

impl Default for ProjectionInclude {
    fn default() -> Self {
        ProjectionInclude {
            unpushed: true,
            pending: true,
            unreflected_future: true,
            merges: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_is_case_insensitive_but_keeps_its_parts() {
        let key = RepoKey::new("WDWaleed", "ContribMap");

        assert_eq!(key.0, "wdwaleed/contribmap");
        assert_eq!(key.owner(), "wdwaleed");
        assert_eq!(key.name(), "contribmap");
        assert_eq!(key.to_string(), "wdwaleed/contribmap");
        assert_eq!(key, RepoKey("wdwaleed/contribmap".to_string()));
    }

    #[test]
    fn a_key_parses_from_api_text() {
        assert_eq!(
            RepoKey::parse("WDWaleed/ContribMap"),
            Some(RepoKey("wdwaleed/contribmap".to_string()))
        );
        assert_eq!(RepoKey::parse("owner"), None);
        assert_eq!(RepoKey::parse("owner/"), None);
        assert_eq!(RepoKey::parse("a/b/c"), None);
    }

    #[test]
    fn eligibility_distinguishes_counted_from_certain() {
        let eligible = Eligibility::Eligible(Relationship::Owner);
        assert!(eligible.counts());
        assert!(!eligible.is_uncertain());

        let uncertain = Eligibility::Uncertain(vec!["no_clone"]);
        assert!(uncertain.counts());
        assert!(uncertain.is_uncertain());

        let ineligible = Eligibility::Ineligible("not_the_author");
        assert!(!ineligible.counts());
        assert!(!ineligible.is_uncertain());
    }

    #[test]
    fn relationships_have_stable_names() {
        assert_eq!(
            Relationship::Permission(RepositoryPermission::Read).as_str(),
            "permission_read"
        );
        assert_eq!(Relationship::Owner.as_str(), "owner");
        assert_eq!(Relationship::OrgMember.as_str(), "org_member");
    }

    #[test]
    fn the_projection_includes_everything_by_default() {
        let include = ProjectionInclude::default();

        assert!(include.unpushed);
        assert!(include.pending);
        assert!(include.unreflected_future);
        assert!(include.merges);
    }

    #[test]
    fn commit_states_have_stable_names() {
        assert_eq!(
            CommitState::OnRemoteDefaultBranch.as_str(),
            "on_remote_default_branch"
        );
        assert_eq!(CommitState::Unpushed.as_str(), "unpushed");
        assert_eq!(CommitState::Pending.as_str(), "pending");
    }
}
