//! Per-day buckets (M2.6).
//!
//! The day a commit belongs to is the date in **its own** offset (D5, experiment
//! 5): a commit written at `2027-03-28T01:00:00+05:00` is the 28th, even though
//! UTC still says the 27th. Everything here keys on that date, so a time zone
//! never moves a commit to another square.
//!
//! What is counted depends on the projection's terms (D9). The scan keeps every
//! commit; this is where the user's choices — include unpushed work, include
//! pending work, include future-dated work, count merges — are applied.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, FixedOffset, NaiveDate};

use crate::model::{CommitRecord, CommitState, ProjectionInclude};

/// One repository's contribution to a day.
#[derive(Debug, Clone, Default)]
pub struct RepoDay {
    /// The commits, oldest first.
    pub commits: Vec<CommitRecord>,
    /// How many are already on the remote's default branch.
    pub on_remote_default_branch: u32,
    /// How many are ahead of it.
    pub unpushed: u32,
    /// How many are only on other branches.
    pub pending: u32,
}

impl RepoDay {
    /// How many commits this repository contributed that day.
    #[must_use]
    pub fn count(&self) -> u32 {
        u32::try_from(self.commits.len()).unwrap_or(u32::MAX)
    }
}

/// One day's local activity.
#[derive(Debug, Clone, Default)]
pub struct DayAgg {
    /// How many commits were counted.
    pub count: u32,
    /// How many are on the remote's default branch.
    pub on_remote_default_branch: u32,
    /// How many are ahead of it.
    pub unpushed: u32,
    /// How many are only on other branches.
    pub pending: u32,
    /// How many counted commits are dated after today.
    pub future_count: u32,
    /// The commits per repository, keyed by the clone's display name.
    pub by_repo: BTreeMap<String, RepoDay>,
    /// The latest commit timestamp that day, with its offset (D5).
    pub last_commit: Option<DateTime<FixedOffset>>,
}

/// The year's aggregation.
#[derive(Debug, Clone, Default)]
pub struct Aggregation {
    /// One entry per day that has at least one counted commit.
    pub days: BTreeMap<NaiveDate, DayAgg>,
    /// The largest daily count, which a level model needs to scale against.
    pub observed_max: u32,
}

impl Aggregation {
    /// The day, if it has anything.
    #[must_use]
    pub fn day(&self, date: NaiveDate) -> Option<&DayAgg> {
        self.days.get(&date)
    }

    /// How many commits were counted in total.
    #[must_use]
    pub fn total(&self) -> u32 {
        self.days.values().map(|day| day.count).sum()
    }
}

/// Buckets the included commits by day and repository.
///
/// A commit is counted when it is eligible or uncertain, its state is one the
/// projection includes, and it is not a merge the policy leaves out. A future
/// date is counted only when `unreflected_future` is on, because a future-dated
/// commit is not something GitHub has counted yet.
#[must_use]
pub fn aggregate(commits: &[CommitRecord], include: &ProjectionInclude) -> Aggregation {
    let mut days: BTreeMap<NaiveDate, DayAgg> = BTreeMap::new();
    // The same commit can appear twice — the same clone scanned twice, or two
    // clones of one repository — and must not be counted twice.
    let mut seen: BTreeSet<(String, String)> = BTreeSet::new();

    for commit in commits {
        if !commit.eligibility.counts() {
            continue;
        }
        if !include.merges && commit.is_merge {
            continue;
        }
        if commit.future && !include.unreflected_future {
            continue;
        }
        let state_included = match commit.state {
            CommitState::OnRemoteDefaultBranch => true,
            CommitState::Unpushed => include.unpushed,
            CommitState::Pending => include.pending,
        };
        if !state_included {
            continue;
        }
        if !seen.insert((commit.repo.path.display().to_string(), commit.sha.clone())) {
            continue;
        }

        // D5: the date in the commit's own offset.
        let date = commit.authored_at.date_naive();
        let day = days.entry(date).or_default();
        let repo = day.by_repo.entry(commit.repo.display.clone()).or_default();

        day.count = day.count.saturating_add(1);
        if commit.future {
            day.future_count = day.future_count.saturating_add(1);
        }
        match commit.state {
            CommitState::OnRemoteDefaultBranch => {
                day.on_remote_default_branch = day.on_remote_default_branch.saturating_add(1);
                repo.on_remote_default_branch = repo.on_remote_default_branch.saturating_add(1);
            }
            CommitState::Unpushed => {
                day.unpushed = day.unpushed.saturating_add(1);
                repo.unpushed = repo.unpushed.saturating_add(1);
            }
            CommitState::Pending => {
                day.pending = day.pending.saturating_add(1);
                repo.pending = repo.pending.saturating_add(1);
            }
        }

        day.last_commit = Some(match day.last_commit {
            Some(current) if current >= commit.committed_at => current,
            _ => commit.committed_at,
        });

        repo.commits.push(commit.clone());
    }

    for day in days.values_mut() {
        for repo in day.by_repo.values_mut() {
            repo.commits.sort_by_key(|commit| commit.authored_at);
        }
    }

    let observed_max = days.values().map(|day| day.count).max().unwrap_or(0);

    Aggregation { days, observed_max }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::path::PathBuf;

    use crate::model::{Eligibility, Relationship, RepoId, RepoKey};

    fn commit(sha: &str, when: &str, state: CommitState) -> CommitRecord {
        let stamp = DateTime::parse_from_rfc3339(when).expect("a timestamp");
        CommitRecord {
            repo: RepoId {
                path: PathBuf::from("/repos/one"),
                display: "one".to_string(),
                key: RepoKey::parse("me/one"),
            },
            sha: sha.to_string(),
            is_merge: false,
            author_name: "Test".to_string(),
            author_email: "test@example.com".to_string(),
            authored_at: stamp,
            committed_at: stamp,
            subject: sha.to_string(),
            source_ref: "main".to_string(),
            state,
            eligibility: Eligibility::Eligible(Relationship::Owner),
            future: false,
        }
    }

    fn everything() -> ProjectionInclude {
        ProjectionInclude::default()
    }

    #[test]
    fn a_commit_belongs_to_the_date_in_its_own_offset() {
        // 2027-03-28 01:00 at +05:00 is 2027-03-27 20:00 UTC.
        let commits = vec![commit(
            "a",
            "2027-03-28T01:00:00+05:00",
            CommitState::OnRemoteDefaultBranch,
        )];

        let aggregation = aggregate(&commits, &everything());

        assert!(aggregation
            .days
            .contains_key(&NaiveDate::from_ymd_opt(2027, 3, 28).unwrap()));
        assert!(!aggregation
            .days
            .contains_key(&NaiveDate::from_ymd_opt(2027, 3, 27).unwrap()));
    }

    #[test]
    fn the_last_commit_is_the_latest_one_with_its_offset() {
        let commits = vec![
            commit("a", "2026-12-01T09:00:00+05:00", CommitState::Unpushed),
            commit("b", "2026-12-01T22:00:00-08:00", CommitState::Unpushed),
            commit("c", "2026-12-01T12:00:00+05:00", CommitState::Unpushed),
        ];

        let aggregation = aggregate(&commits, &everything());
        let day = aggregation
            .day(NaiveDate::from_ymd_opt(2026, 12, 1).unwrap())
            .expect("a day");

        assert_eq!(day.count, 3);
        assert_eq!(
            day.last_commit.expect("a last commit").to_string(),
            "2026-12-01 22:00:00 -08:00"
        );
    }

    #[test]
    fn the_same_commit_twice_counts_once() {
        let one = commit("a", "2026-12-01T09:00:00+00:00", CommitState::Unpushed);
        let commits = vec![one.clone(), one];

        let aggregation = aggregate(&commits, &everything());

        assert_eq!(aggregation.total(), 1);
    }

    #[test]
    fn each_include_term_changes_the_count() {
        let commits = vec![
            commit(
                "a",
                "2026-12-01T09:00:00+00:00",
                CommitState::OnRemoteDefaultBranch,
            ),
            commit("b", "2026-12-01T10:00:00+00:00", CommitState::Unpushed),
            commit("c", "2026-12-01T11:00:00+00:00", CommitState::Pending),
        ];

        let all = aggregate(&commits, &everything());
        assert_eq!(all.total(), 3);

        let no_unpushed = aggregate(
            &commits,
            &ProjectionInclude {
                unpushed: false,
                ..everything()
            },
        );
        assert_eq!(no_unpushed.total(), 2);

        let neither = aggregate(
            &commits,
            &ProjectionInclude {
                unpushed: false,
                pending: false,
                ..everything()
            },
        );
        assert_eq!(neither.total(), 1, "only what GitHub already has");
    }

    #[test]
    fn future_commits_are_counted_only_when_asked_for() {
        let mut future = commit("a", "2027-03-01T09:00:00+00:00", CommitState::Unpushed);
        future.future = true;
        let commits = vec![future];

        let with = aggregate(&commits, &everything());
        let without = aggregate(
            &commits,
            &ProjectionInclude {
                unreflected_future: false,
                ..everything()
            },
        );

        assert_eq!(with.total(), 1);
        assert_eq!(with.days.values().next().unwrap().future_count, 1);
        assert_eq!(without.total(), 0);
    }

    #[test]
    fn ineligible_commits_are_never_counted() {
        let mut ignored = commit("a", "2026-12-01T09:00:00+00:00", CommitState::Unpushed);
        ignored.eligibility = Eligibility::Ineligible("email_not_linked");

        let aggregation = aggregate(&[ignored], &everything());

        assert!(aggregation.days.is_empty());
        assert_eq!(aggregation.observed_max, 0);
    }

    #[test]
    fn merges_follow_the_policy() {
        let mut merge = commit("a", "2026-12-01T09:00:00+00:00", CommitState::Unpushed);
        merge.is_merge = true;

        let with = aggregate(&[merge.clone()], &everything());
        let without = aggregate(
            &[merge],
            &ProjectionInclude {
                merges: false,
                ..everything()
            },
        );

        assert_eq!(with.total(), 1);
        assert_eq!(without.total(), 0);
    }

    #[test]
    fn repositories_are_kept_apart_within_a_day() {
        let mut second = commit("b", "2026-12-01T10:00:00+00:00", CommitState::Unpushed);
        second.repo = RepoId {
            path: PathBuf::from("/repos/two"),
            display: "two".to_string(),
            key: RepoKey::parse("me/two"),
        };
        let commits = vec![
            commit("a", "2026-12-01T09:00:00+00:00", CommitState::Unpushed),
            second,
        ];

        let aggregation = aggregate(&commits, &everything());
        let day = aggregation
            .day(NaiveDate::from_ymd_opt(2026, 12, 1).unwrap())
            .expect("a day");

        assert_eq!(day.count, 2);
        assert_eq!(day.by_repo.len(), 2);
        assert_eq!(day.by_repo["one"].unpushed, 1);
        assert_eq!(day.by_repo["two"].unpushed, 1);
        assert_eq!(aggregation.observed_max, 2);
    }

    #[test]
    fn empty_input_is_an_empty_year() {
        let aggregation = aggregate(&[], &everything());

        assert!(aggregation.days.is_empty());
        assert_eq!(aggregation.total(), 0);
        assert_eq!(aggregation.observed_max, 0);
    }
}
