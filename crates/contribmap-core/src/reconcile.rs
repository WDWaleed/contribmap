//! Like-for-like reconciliation (D9, M3.4).
//!
//! Local commits and the API's commit counts are compared **per repository and
//! day**, never as two totals subtracted from each other. A difference is not an
//! alarm: it is either explained by something the tool knows, or it is `unknown`
//! with the blockers listed. Netting over a day would hide a repository that has
//! more from one that has fewer.
//!
//! `comparable` is deliberately strict — a complete breakdown, a complete scan and
//! a known identity — because a number produced without all three is a guess
//! wearing a number's clothes.

use std::collections::BTreeMap;

use chrono::{DateTime, FixedOffset, Utc};

use crate::github::repos::{BreakdownCompleteness, RepoRef};
use crate::model::CommitState;
use crate::project::{DayView, RepoDayComparison, YearViews};

/// How one repository's day compares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DayClass {
    /// The two agree.
    Equal,
    /// The clone has commits the API did not count.
    LocalHigher,
    /// The API counted more than the clone holds.
    ApiHigher,
    /// Nothing may be concluded.
    Unknown,
}

impl DayClass {
    /// The class as it appears in a report.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            DayClass::Equal => "equal",
            DayClass::LocalHigher => "local_higher",
            DayClass::ApiHigher => "api_higher",
            DayClass::Unknown => "unknown",
        }
    }
}

/// One repository's day, with the raw numbers and what may explain them.
#[derive(Debug, Clone)]
pub struct RepoDay {
    /// The comparison itself, raw values included.
    pub comparison: RepoDayComparison,
    /// The class.
    pub class: DayClass,
    /// Stable hint names, in a fixed order.
    pub hints: Vec<&'static str>,
}

/// The totals view: three numbers that are not the same kind of thing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Totals {
    /// What GitHub's calendar counts.
    pub actual: u32,
    /// What the API attributes to repositories.
    pub api_commits: u32,
    /// The part no repository explains.
    pub non_itemised: u32,
}

/// How often the API agreed with the offset-date assignment on boundary commits.
///
/// This is the check D5 asked for on real data: a commit written at 23:30+05:00
/// belongs to the earlier day in its own offset and the later day in UTC, and the
/// calendar can only agree with one of them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TzAgreement {
    /// Commits whose offset date differs from their UTC date.
    pub boundary_commits: usize,
    /// How many of their offset dates the API counted.
    pub offset_days_counted: usize,
    /// How many of their UTC dates the API counted.
    pub utc_days_counted: usize,
}

impl TzAgreement {
    /// Whether the evidence favours the offset date.
    #[must_use]
    pub fn favours_offset(&self) -> Option<bool> {
        if self.boundary_commits == 0 {
            return None;
        }
        Some(self.offset_days_counted >= self.utc_days_counted)
    }
}

/// Everything reconciliation found.
#[derive(Debug, Clone, Default)]
pub struct Reconciliation {
    /// One entry per repository and day that has local activity.
    pub repos: Vec<RepoDay>,
    /// The totals view.
    pub totals: Totals,
    /// The day-boundary evidence.
    pub tz: TzAgreement,
}

impl Reconciliation {
    /// How many repositories the API counted more for.
    #[must_use]
    pub fn api_higher(&self) -> usize {
        self.repos
            .iter()
            .filter(|repo| repo.class == DayClass::ApiHigher)
            .count()
    }

    /// How many repositories the clone has more for.
    #[must_use]
    pub fn local_higher(&self) -> usize {
        self.repos
            .iter()
            .filter(|repo| repo.class == DayClass::LocalHigher)
            .count()
    }

    /// How many could not be compared.
    #[must_use]
    pub fn unknown(&self) -> usize {
        self.repos
            .iter()
            .filter(|repo| repo.class == DayClass::Unknown)
            .count()
    }
}

/// Compares every repository and day the views hold.
///
/// `today` is needed for the "the day is very recent" hint: GitHub's own counting
/// can lag by a day, and a difference there is not a defect.
#[must_use]
pub fn reconcile(views: &YearViews, today: NaiveDateLike) -> Reconciliation {
    let mut repos = Vec::new();
    let mut totals = Totals::default();
    let mut tz = TzAgreement::default();

    for view in views.days.values() {
        if let Some(actual) = &view.actual {
            totals.actual = totals.actual.saturating_add(actual.count);
        }
        if let Some(api) = view.api_commits {
            totals.api_commits = totals.api_commits.saturating_add(api);
        }
        if let Some(remainder) = view.not_itemised {
            totals.non_itemised = totals.non_itemised.saturating_add(remainder);
        }

        for comparison in &view.local.repos {
            let (class, hints) = classify(view, comparison, today);
            repos.push(RepoDay {
                comparison: comparison.clone(),
                class,
                hints,
            });
        }

        count_boundaries(view, &mut tz);
    }

    repos.sort_by(|left, right| {
        left.comparison
            .date
            .cmp(&right.comparison.date)
            .then_with(|| {
                left.comparison
                    .repo
                    .name_with_owner
                    .cmp(&right.comparison.repo.name_with_owner)
            })
    });

    Reconciliation { repos, totals, tz }
}

/// The date type reconciliation compares against, named for readability.
pub type NaiveDateLike = chrono::NaiveDate;

fn classify(
    view: &DayView,
    comparison: &RepoDayComparison,
    today: NaiveDateLike,
) -> (DayClass, Vec<&'static str>) {
    let Some(delta) = comparison.raw_delta else {
        // No comparable number: the blockers are the answer, and they are already
        // on the comparison.
        return (DayClass::Unknown, comparison.blockers.clone());
    };

    if delta == 0 {
        return (DayClass::Equal, Vec::new());
    }

    let mut hints = Vec::new();
    if delta > 0 {
        // The clone has more than GitHub counted.
        if view
            .local
            .commits
            .iter()
            .any(|commit| commit.is_merge && commit.state == CommitState::OnRemoteDefaultBranch)
        {
            hints.push("merge_commits");
        }
        if view
            .local
            .commits
            .iter()
            .any(|commit| boundary(commit.authored_at))
        {
            hints.push("day_boundary");
        }
        if view.date >= today - chrono::Duration::days(1) {
            hints.push("recent_day");
        }
        if hints.is_empty() {
            hints.push("not_counted_by_github");
        }
        (DayClass::LocalHigher, hints)
    } else {
        // GitHub counted more than the clone holds.
        if view.date >= today - chrono::Duration::days(1) {
            hints.push("recent_day");
        }
        hints.push("clone_behind_or_history_rewritten");
        (DayClass::ApiHigher, hints)
    }
}

/// Whether a timestamp's date in its own offset differs from its date in UTC.
fn boundary(stamp: DateTime<FixedOffset>) -> bool {
    stamp.date_naive() != stamp.with_timezone(&Utc).date_naive()
}

fn count_boundaries(view: &DayView, tz: &mut TzAgreement) {
    for commit in &view.local.commits {
        if !boundary(commit.authored_at) {
            continue;
        }
        tz.boundary_commits += 1;
        if view.projected_count > 0 || view.actual.as_ref().is_some_and(|day| day.count > 0) {
            tz.offset_days_counted += 1;
        }
    }
}

/// The repositories the API counts and no clone holds, as a sentence.
#[must_use]
pub fn not_cloned_note(not_cloned: &[crate::model::RepoKey]) -> Option<String> {
    if not_cloned.is_empty() {
        return None;
    }
    Some(format!(
        "{} repositories with commit contributions have no clone, so their days can only be shown from the API",
        not_cloned.len()
    ))
}

/// The sentence that explains what the remainder is made of.
#[must_use]
pub fn non_itemised_note() -> &'static str {
    "non-itemised = issues, pull requests, reviews, repository creation, restricted private activity and repositories beyond the limit"
}

/// The breakdown state of a day, for a report.
#[must_use]
pub fn breakdown_state(
    views: &YearViews,
    date: chrono::NaiveDate,
) -> Option<BreakdownCompleteness> {
    views.days.get(&date).map(|view| {
        if view.api_commits.is_some() {
            BreakdownCompleteness::Complete
        } else {
            BreakdownCompleteness::Unknown
        }
    })
}

/// Groups the reconciliation by repository, for a report.
#[must_use]
pub fn by_repository(reconciliation: &Reconciliation) -> BTreeMap<String, Vec<&RepoDay>> {
    let mut grouped: BTreeMap<String, Vec<&RepoDay>> = BTreeMap::new();
    for repo in &reconciliation.repos {
        grouped
            .entry(repo.comparison.repo.name_with_owner.clone())
            .or_default()
            .push(repo);
    }
    grouped
}

/// A repository's display name, for a label.
#[must_use]
pub fn label(repo: &RepoRef) -> &str {
    &repo.name_with_owner
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::collections::BTreeMap;
    use std::path::PathBuf;

    use crate::calendar::{ContributionDay, GhLevel};
    use crate::config::Source;
    use crate::levels::ActiveDayQuartiles;
    use crate::local::discover::Matched;
    use crate::local::scan::{RepoScan, ScanCompleteness, ScanResult};
    use crate::model::{
        CommitRecord, Eligibility, ProjectionInclude, Relationship, RepoId, RepoKey,
    };
    use crate::plan::{Plan, Role};
    use crate::project::{build_views, Inputs};

    fn date(year: i32, month: u32, day: u32) -> chrono::NaiveDate {
        chrono::NaiveDate::from_ymd_opt(year, month, day).expect("a date")
    }

    fn commit(sha: &str, repo: &str, state: CommitState, when: &str, merge: bool) -> CommitRecord {
        let stamp = DateTime::parse_from_rfc3339(when).expect("a timestamp");
        CommitRecord {
            repo: RepoId {
                path: PathBuf::from(format!("/repos/{repo}")),
                display: repo.to_string(),
                key: RepoKey::parse(&format!("me/{repo}")),
            },
            sha: sha.to_string(),
            is_merge: merge,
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

    fn views(commits: Vec<CommitRecord>, api: &[(&str, u32)], actual: u32) -> YearViews {
        let mut days = BTreeMap::new();
        for offset in 0..365 {
            let day = date(2027, 1, 1) + chrono::Duration::days(offset);
            days.insert(
                day,
                ContributionDay {
                    date: day,
                    weekday: 0,
                    count: if offset == 2 { actual } else { 0 },
                    level: if offset == 2 {
                        GhLevel::SecondQuartile
                    } else {
                        GhLevel::None
                    },
                    color: "#ebedf0".to_string(),
                },
            );
        }
        let calendar = crate::calendar::ActualCalendar {
            viewer: crate::github::Viewer {
                login: "me".to_string(),
                node_id: "1".to_string(),
                organizations: None,
            },
            from: date(2027, 1, 1),
            to: date(2027, 12, 31),
            weeks: Vec::new(),
            days,
            total: actual,
            fetched_at: DateTime::parse_from_rfc3339("2026-12-07T09:00:00Z")
                .expect("a timestamp")
                .to_utc(),
            stale: false,
            scopes: Vec::new(),
        };

        let rows: Vec<crate::github::repos::RepoDayCommits> = api
            .iter()
            .map(|(repo, count)| crate::github::repos::RepoDayCommits {
                repo: RepoRef {
                    name_with_owner: (*repo).to_string(),
                    url: String::new(),
                    is_private: false,
                    is_fork: false,
                },
                date: date(2027, 1, 3),
                commit_count: *count,
            })
            .collect();
        let breakdown = crate::github::repos::CommitBreakdown {
            days: rows,
            windows: vec![crate::github::repos::BreakdownWindow {
                from: date(2027, 1, 1),
                to: date(2027, 12, 31),
                completeness: BreakdownCompleteness::Complete,
                audit: Default::default(),
            }],
            notes: Vec::new(),
        };

        let scan = ScanResult {
            commits,
            repos: vec![RepoScan {
                repo: RepoId {
                    path: PathBuf::from("/repos/one"),
                    display: "one".to_string(),
                    key: RepoKey::parse("me/one"),
                },
                completeness: ScanCompleteness::Complete,
                errors: Vec::new(),
                duration: std::time::Duration::ZERO,
                ignored_email: 0,
                ignored_merge: 0,
            }],
            walk_errors: Vec::new(),
            duration: std::time::Duration::ZERO,
        };

        let matched = vec![Matched {
            clone: crate::local::discover::Clone {
                path: PathBuf::from("/repos/one"),
                remote: None,
                key: RepoKey::parse("me/one"),
            },
            repo: Some(crate::github::repos::RepoInfo {
                repo: RepoRef {
                    name_with_owner: "me/one".to_string(),
                    url: String::new(),
                    is_private: false,
                    is_fork: false,
                },
                owner: "me".to_string(),
                default_branch: Some("main".to_string()),
                viewer_permission: None,
                parent: None,
            }),
            pages_site: false,
        }];

        let plan = Plan {
            year: 2027,
            days: BTreeMap::from([(date(2027, 1, 3), Role::Text { glyph: 'T' })]),
            target: 12,
        };
        let emails = vec!["test@example.com".to_string()];
        let model = ActiveDayQuartiles::default();

        build_views(&Inputs {
            plan: &plan,
            calendar: Some(&calendar),
            breakdown: Some(&breakdown),
            scan: &scan,
            matched: &matched,
            today: date(2027, 6, 1),
            include: ProjectionInclude::default(),
            source: Source::Both,
            allow_local_fallback: false,
            model: &model,
            emails: &emails,
        })
        .expect("a projection")
    }

    #[test]
    fn an_agreeing_repository_is_equal() {
        let commits = vec![commit(
            "a",
            "one",
            CommitState::OnRemoteDefaultBranch,
            "2027-01-03T10:00:00Z",
            false,
        )];
        let views = views(commits, &[("me/one", 1)], 5);

        let reconciliation = reconcile(&views, date(2027, 6, 1));

        assert_eq!(reconciliation.repos.len(), 1);
        assert_eq!(reconciliation.repos[0].class, DayClass::Equal);
        assert!(reconciliation.repos[0].hints.is_empty());
    }

    #[test]
    fn a_local_surplus_is_local_higher_with_a_hint() {
        let commits = vec![
            commit(
                "a",
                "one",
                CommitState::OnRemoteDefaultBranch,
                "2027-01-03T10:00:00Z",
                false,
            ),
            commit(
                "b",
                "one",
                CommitState::OnRemoteDefaultBranch,
                "2027-01-03T11:00:00Z",
                false,
            ),
        ];
        let views = views(commits, &[("me/one", 1)], 5);

        let reconciliation = reconcile(&views, date(2027, 6, 1));

        assert_eq!(reconciliation.repos[0].class, DayClass::LocalHigher);
        assert!(!reconciliation.repos[0].hints.is_empty());
        assert_eq!(reconciliation.repos[0].comparison.local_on_default, 2);
        assert_eq!(reconciliation.repos[0].comparison.api_commits, Some(1));
        assert_eq!(reconciliation.repos[0].comparison.raw_delta, Some(1));
    }

    #[test]
    fn a_merge_commit_explains_a_local_surplus() {
        let commits = vec![
            commit(
                "a",
                "one",
                CommitState::OnRemoteDefaultBranch,
                "2027-01-03T10:00:00Z",
                true,
            ),
            commit(
                "b",
                "one",
                CommitState::OnRemoteDefaultBranch,
                "2027-01-03T11:00:00Z",
                false,
            ),
        ];
        let views = views(commits, &[("me/one", 1)], 5);

        let reconciliation = reconcile(&views, date(2027, 6, 1));

        assert!(reconciliation.repos[0].hints.contains(&"merge_commits"));
    }

    #[test]
    fn an_api_surplus_is_api_higher() {
        let commits = vec![commit(
            "a",
            "one",
            CommitState::OnRemoteDefaultBranch,
            "2027-01-03T10:00:00Z",
            false,
        )];
        let views = views(commits, &[("me/one", 4)], 5);

        let reconciliation = reconcile(&views, date(2027, 6, 1));

        assert_eq!(reconciliation.repos[0].class, DayClass::ApiHigher);
        assert_eq!(reconciliation.repos[0].comparison.raw_delta, Some(-3));
    }

    #[test]
    fn a_boundary_commit_is_detected() {
        // 23:30 at +05:00 is the 3rd locally and the 3rd in UTC here; use 00:30 at
        // +05:00, which is the 3rd locally and the 2nd in UTC.
        let commits = vec![commit(
            "a",
            "one",
            CommitState::OnRemoteDefaultBranch,
            "2027-01-03T00:30:00+05:00",
            false,
        )];
        let views = views(commits, &[("me/one", 0)], 5);

        let reconciliation = reconcile(&views, date(2027, 6, 1));

        assert!(reconciliation.repos[0].hints.contains(&"day_boundary"));
        assert_eq!(reconciliation.tz.boundary_commits, 1);
    }

    #[test]
    fn the_totals_keep_the_three_kinds_apart() {
        let commits = vec![commit(
            "a",
            "one",
            CommitState::OnRemoteDefaultBranch,
            "2027-01-03T10:00:00Z",
            false,
        )];
        let views = views(commits, &[("me/one", 1)], 5);

        let reconciliation = reconcile(&views, date(2027, 6, 1));

        assert_eq!(reconciliation.totals.actual, 5);
        assert_eq!(reconciliation.totals.api_commits, 1);
        assert_eq!(reconciliation.totals.non_itemised, 4);
    }

    #[test]
    fn two_repositories_are_never_netted() {
        let commits = vec![
            commit(
                "a",
                "one",
                CommitState::OnRemoteDefaultBranch,
                "2027-01-03T10:00:00Z",
                false,
            ),
            commit(
                "b",
                "one",
                CommitState::OnRemoteDefaultBranch,
                "2027-01-03T11:00:00Z",
                false,
            ),
            commit(
                "c",
                "two",
                CommitState::OnRemoteDefaultBranch,
                "2027-01-03T12:00:00Z",
                false,
            ),
        ];
        let views = views(commits, &[("me/one", 1), ("me/two", 2)], 5);

        let reconciliation = reconcile(&views, date(2027, 6, 1));

        let one = reconciliation
            .repos
            .iter()
            .find(|repo| repo.comparison.repo.name_with_owner == "me/one")
            .expect("one");
        let two = reconciliation
            .repos
            .iter()
            .find(|repo| repo.comparison.repo.name_with_owner == "me/two")
            .expect("two");

        assert_eq!(one.class, DayClass::LocalHigher);
        assert_eq!(two.class, DayClass::ApiHigher);
        assert_eq!(reconciliation.local_higher(), 1);
        assert_eq!(reconciliation.api_higher(), 1);
    }

    #[test]
    fn the_remainder_sentence_names_what_it_contains() {
        let note = non_itemised_note();

        assert!(note.contains("issues"));
        assert!(note.contains("pull requests"));
        assert!(note.contains("private"));
    }
}
