//! Day views: where the two layers meet (D9, M3.3).
//!
//! For every date of the plan year this builds one [`DayView`]: what GitHub
//! reports, what the clones contain, and what the projection therefore expects.
//! The rules that make it trustworthy:
//!
//! * **Actual figures are copied, never recomputed.** The count, level and colour
//!   are GitHub's, byte for byte, in every source mode.
//! * **`unknown` is not zero.** A day whose breakdown is not `Complete` has no
//!   `api_commits` and no remainder, and no derived number pretends otherwise.
//! * **`unreflected` is per repository, never netted over the day.** One
//!   repository's surplus cannot hide another's shortfall.
//! * **Raw numbers survive beside every derived one.**
//!
//! Levels are assigned in a second pass, because a level depends on the whole
//! year's population rather than on the day alone (D11).

use std::collections::{BTreeMap, BTreeSet};

use chrono::NaiveDate;

use crate::calendar::{ActualCalendar, ContributionDay, GhLevel, YearGrid};
use crate::config::Source;
use crate::github::repos::{CommitBreakdown, RepoRef};
use crate::levels::{ActiveDayQuartiles, LevelContext, LevelModel};
use crate::local::discover::Matched;
use crate::local::scan::{ScanCompleteness, ScanResult};
use crate::model::{CommitRecord, Eligibility, LevelValue, ProjectionInclude, RepoKey};
use crate::plan::{Plan, Role};

/// One repository's numbers on one day (D9).
///
/// Both raw values are kept beside the derived difference, always.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoDayComparison {
    /// The repository.
    pub repo: RepoRef,
    /// The day.
    pub date: NaiveDate,
    /// Commits on the local default branch that day.
    pub local_on_default: u32,
    /// The API's commit count, when the breakdown covers the day completely.
    pub api_commits: Option<u32>,
    /// `local_on_default − api_commits`, when both are known.
    pub raw_delta: Option<i64>,
    /// Whether the two numbers may be compared at all.
    pub comparable: bool,
    /// Why not, when they may not.
    pub blockers: Vec<&'static str>,
    /// How complete the repository's scan was.
    pub scan: ScanCompleteness,
}

/// The local layer's contribution to one day.
#[derive(Debug, Clone, Default)]
pub struct LocalDay {
    /// Commits already on the remote's default branch.
    pub on_remote_default_branch: u32,
    /// Commits ahead of it.
    pub unpushed: u32,
    /// Commits only on other branches.
    pub pending: u32,
    /// Commits whose eligibility is uncertain.
    pub uncertain: u32,
    /// Commits dated after today.
    pub future: u32,
    /// The sum of the per-repository `unreflected` values, when it can be known.
    pub unreflected: Option<u32>,
    /// Whether `unreflected` is a lower bound because a repository is missing.
    pub unreflected_partial: bool,
    /// Per-repository numbers, never replaced by the derived value.
    pub repos: Vec<RepoDayComparison>,
    /// Whether every repository with local activity that day was scannable.
    pub complete: bool,
    /// The commits themselves.
    pub commits: Vec<CommitRecord>,
}

/// One day, as the report shows it.
#[derive(Debug, Clone)]
pub struct DayView {
    /// The date.
    pub date: NaiveDate,
    /// What the plan says about it.
    pub role: Role,
    /// GitHub's own day, copied.
    pub actual: Option<ContributionDay>,
    /// The API's enumerated commits, when the breakdown is `Complete`.
    pub api_commits: Option<u32>,
    /// The part of the count no repository explains, when it can be known.
    pub not_itemised: Option<u32>,
    /// What the clones say.
    pub local: LocalDay,
    /// The expected count.
    pub projected_count: u32,
    /// How many of the counted commits are uncertain.
    pub uncertain_count: u32,
    /// Whether the projection rests on incomplete local data.
    pub incomplete: bool,
    /// Whether the projection is commit-only because the actual layer is absent.
    pub commits_only: bool,
    /// The level, and where it came from.
    pub level: LevelValue,
}

impl DayView {
    /// Whether the day has any activity, actual or projected.
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.projected_count > 0
    }
}

/// A year of views.
#[derive(Debug, Clone, Default)]
pub struct YearViews {
    /// One view per date of the plan year.
    pub days: BTreeMap<NaiveDate, DayView>,
    /// The largest projected count.
    pub observed_max: u32,
    /// Whether the projections are commit-only.
    pub commits_only: bool,
    /// Whether the actual layer was expected but unavailable, and the fallback
    /// was allowed (D16).
    pub actual_unavailable: bool,
}

/// Everything a projection needs.
pub struct Inputs<'a> {
    /// The plan.
    pub plan: &'a Plan,
    /// GitHub's calendar, when there is one.
    pub calendar: Option<&'a ActualCalendar>,
    /// The per-repository breakdown, when there is one.
    pub breakdown: Option<&'a CommitBreakdown>,
    /// The scan.
    pub scan: &'a ScanResult,
    /// The clones that matched a GitHub repository.
    pub matched: &'a [Matched],
    /// The day the run is for.
    pub today: NaiveDate,
    /// Which local-only terms the projection includes.
    pub include: ProjectionInclude,
    /// Which layers the user asked for.
    pub source: Source,
    /// Whether the configuration lets a missing GitHub layer degrade to local
    /// only (D16). Opt-in: without it a run that asked for both and cannot reach
    /// GitHub fails rather than quietly answering a different question.
    pub allow_local_fallback: bool,
    /// The model that turns a projected count into a level.
    pub model: &'a dyn LevelModel,
    /// The addresses linked to the account, for the identity blocker (D6).
    pub emails: &'a [String],
}

/// Why a projection could not be built.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ProjectionError {
    /// The user asked for both layers and there is no usable actual one.
    #[error(
        "the GitHub layer is unavailable and the local fallback was not allowed. \
         Run with a working token, or add `allow_local_fallback = true` to \
         contribmap.toml to see local commits only"
    )]
    ActualUnavailable,
}

/// Builds every day of the plan year.
///
/// # Errors
///
/// [`ProjectionError::ActualUnavailable`] when `source = "both"`, there is no
/// calendar, and the configuration does not allow the local fallback.
pub fn build_views(inputs: &Inputs<'_>) -> Result<YearViews, ProjectionError> {
    let (use_actual, commits_only, actual_unavailable) = match inputs.source {
        Source::Github => (true, false, false),
        Source::Local => (false, true, false),
        Source::Both => match inputs.calendar {
            Some(_) => (true, false, false),
            // D16: the fallback is opt-in, and every output says so.
            None if inputs.allow_local_fallback => (false, true, true),
            None => return Err(ProjectionError::ActualUnavailable),
        },
    };

    let grid = YearGrid::new(inputs.plan.year);
    let mut local_by_date: BTreeMap<NaiveDate, Vec<&CommitRecord>> = BTreeMap::new();
    for commit in &inputs.scan.commits {
        local_by_date
            .entry(commit.authored_at.date_naive())
            .or_default()
            .push(commit);
    }

    let api_by_date = api_index(inputs.breakdown);
    let scans = scan_states(inputs.scan);
    let matched_by_key = matched_index(inputs.matched);
    let identity_known = !inputs.emails.is_empty();

    let mut days = BTreeMap::new();
    let mut date = grid.first();
    while date <= grid.last() {
        let actual = if use_actual {
            inputs
                .calendar
                .and_then(|calendar| calendar.day(date))
                .cloned()
        } else {
            None
        };

        let commits: Vec<CommitRecord> = local_by_date
            .get(&date)
            .map(|commits| commits.iter().map(|commit| (*commit).clone()).collect())
            .unwrap_or_default();

        let local = local_day(
            date,
            &commits,
            &api_by_date,
            &scans,
            &matched_by_key,
            inputs.breakdown,
            identity_known,
        );

        let actual_count = actual.as_ref().map_or(0, |day| day.count);
        let api_commits = if local.complete {
            api_by_date.get(&date).map(|repos| repos.values().sum())
        } else {
            None
        };

        let uncertain_count = local.uncertain;
        let terms = match (use_actual, inputs.source) {
            (false, _) => Terms::Local,
            (true, Source::Github) => Terms::Actual,
            (true, _) => Terms::Both,
        };
        let projected_count = project(
            actual_count,
            &local,
            &inputs.include,
            date > inputs.today,
            terms,
        );
        let not_itemised = match (use_actual, api_commits) {
            (true, Some(api)) => Some(actual_count.saturating_sub(api)),
            _ => None,
        };

        days.insert(
            date,
            DayView {
                date,
                role: inputs.plan.role(date),
                actual,
                api_commits,
                not_itemised,
                incomplete: !local.complete || local.unreflected_partial,
                commits_only: commits_only || !use_actual,
                projected_count,
                uncertain_count,
                local,
                // Filled in by the second pass, which needs the whole year.
                level: LevelValue::Projected {
                    level: 0,
                    model: inputs.model.name(),
                    uncertain: false,
                },
            },
        );

        date += chrono::Duration::days(1);
    }

    // Second pass: the population is the projected count of every date, exactly
    // one entry each (D11).
    let context = LevelContext::new(
        days.iter()
            .map(|(date, view)| (*date, view.projected_count))
            .collect(),
    );
    let prepared = inputs.model.prepare(&context);
    let variants: Vec<_> = match inputs.model.name().starts_with("active_day_quartiles") {
        true => ActiveDayQuartiles::default()
            .variants()
            .into_iter()
            .map(|variant| variant.prepare(&context))
            .collect(),
        false => Vec::new(),
    };

    let mut observed_max = 0;
    for view in days.values_mut() {
        observed_max = observed_max.max(view.projected_count);

        let same_as_actual = use_actual
            && view
                .actual
                .as_ref()
                .is_some_and(|day| day.count == view.projected_count);
        if same_as_actual {
            if let Some(actual) = &view.actual {
                view.level = LevelValue::Github(actual.level);
                continue;
            }
        }

        let level = prepared.level(view.projected_count);
        // A level is ambiguous when another admissible rule would have drawn a
        // different one. Experiment 4 settled that ties resolve consistently, not
        // which side they fall on, so the variants still decide.
        let ambiguous = variants
            .iter()
            .any(|variant| variant.level(view.projected_count) != level);

        view.level = LevelValue::Projected {
            level,
            model: inputs.model.name(),
            uncertain: ambiguous || view.uncertain_count > 0,
        };
    }

    Ok(YearViews {
        days,
        observed_max,
        commits_only,
        actual_unavailable,
    })
}

/// Which layers a day's count is built from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Terms {
    /// GitHub only: the actual count, and nothing else.
    Actual,
    /// Both layers: the actual count plus the local-only terms.
    Both,
    /// Local only: every local commit counts, and there is no actual figure.
    Local,
}

/// The expected count for one day (D9).
fn project(
    actual: u32,
    local: &LocalDay,
    include: &ProjectionInclude,
    future: bool,
    terms: Terms,
) -> u32 {
    match terms {
        Terms::Actual => actual,
        Terms::Local => {
            let mut count = local.on_remote_default_branch;
            if include.unpushed {
                count = count.saturating_add(local.unpushed);
            }
            if include.pending {
                count = count.saturating_add(local.pending);
            }
            count
        }
        Terms::Both => {
            let mut count = actual;
            if include.unpushed {
                count = count.saturating_add(local.unpushed);
            }
            if include.pending {
                count = count.saturating_add(local.pending);
            }
            // `unreflected` is projected only for a day that has not happened; on a
            // past day the two layers disagreeing is a finding, not a summand (D9).
            if future && include.unreflected_future {
                count = count.saturating_add(local.unreflected.unwrap_or(0));
            }
            count
        }
    }
}

/// Counts the day's commits and builds the per-repository comparison.
fn local_day(
    date: NaiveDate,
    commits: &[CommitRecord],
    api_by_date: &BTreeMap<NaiveDate, BTreeMap<String, u32>>,
    scans: &BTreeMap<String, ScanCompleteness>,
    matched_by_key: &BTreeMap<RepoKey, RepoRef>,
    breakdown: Option<&CommitBreakdown>,
    identity_known: bool,
) -> LocalDay {
    let mut day = LocalDay {
        complete: true,
        ..LocalDay::default()
    };

    let api_today = api_by_date.get(&date);
    let breakdown_complete = breakdown.is_some_and(|breakdown| {
        breakdown.completeness_on(date) == crate::github::repos::BreakdownCompleteness::Complete
    });

    let mut per_repo: BTreeMap<String, (RepoRef, u32, u32)> = BTreeMap::new();

    for commit in commits {
        if !commit.eligibility.counts() {
            continue;
        }
        day.commits.push(commit.clone());
        if commit.eligibility.is_uncertain() {
            day.uncertain = day.uncertain.saturating_add(1);
        }
        if commit.future {
            day.future = day.future.saturating_add(1);
        }

        let key = commit.repo.display.clone();
        let entry = per_repo.entry(key).or_insert_with(|| {
            let repo = commit
                .repo
                .key
                .as_ref()
                .and_then(|key| matched_by_key.get(key))
                .cloned()
                .unwrap_or_else(|| RepoRef {
                    // The API speaks `owner/name`, so an unmatched clone is named
                    // by its key when it has one; the directory name is only a
                    // last resort and never matches an API row.
                    name_with_owner: commit
                        .repo
                        .key
                        .as_ref()
                        .map_or_else(|| commit.repo.display.clone(), |key| key.0.clone()),
                    url: String::new(),
                    is_private: false,
                    is_fork: false,
                });
            (repo, 0, 0)
        });

        match commit.state {
            crate::model::CommitState::OnRemoteDefaultBranch => {
                day.on_remote_default_branch = day.on_remote_default_branch.saturating_add(1);
                entry.1 = entry.1.saturating_add(1);
            }
            crate::model::CommitState::Unpushed => {
                day.unpushed = day.unpushed.saturating_add(1);
            }
            crate::model::CommitState::Pending => {
                day.pending = day.pending.saturating_add(1);
            }
        }
    }

    let mut unreflected = 0_u32;
    let mut partial = false;

    for (display, (repo, local_on_default, _)) in per_repo {
        let scan = scans
            .get(&display)
            .cloned()
            .unwrap_or(ScanCompleteness::Complete);
        let api_commits = if breakdown_complete {
            api_today
                .and_then(|repos| repos.get(&repo.name_with_owner).copied())
                .or(Some(0))
        } else {
            None
        };

        let mut blockers = Vec::new();
        if !breakdown_complete {
            blockers.push("breakdown_incomplete");
        }
        if !matches!(scan, ScanCompleteness::Complete) {
            blockers.push("scan_incomplete");
        }
        if !identity_known {
            blockers.push("identity_unknown");
        }
        let comparable = blockers.is_empty();

        let raw_delta = match (comparable, api_commits) {
            (true, Some(api)) => Some(i64::from(local_on_default) - i64::from(api)),
            _ => None,
        };

        if comparable {
            unreflected =
                unreflected.saturating_add(raw_delta.unwrap_or(0).max(0).try_into().unwrap_or(0));
        } else {
            // A repository we cannot compare leaves the sum a lower bound.
            partial = partial || local_on_default > 0;
            day.complete = false;
        }

        day.repos.push(RepoDayComparison {
            repo,
            date,
            local_on_default,
            api_commits,
            raw_delta,
            comparable,
            blockers,
            scan,
        });
    }

    day.unreflected = Some(unreflected);
    day.unreflected_partial = partial;
    day
}

/// The API's commit counts, by date and repository name.
fn api_index(breakdown: Option<&CommitBreakdown>) -> BTreeMap<NaiveDate, BTreeMap<String, u32>> {
    let mut index: BTreeMap<NaiveDate, BTreeMap<String, u32>> = BTreeMap::new();
    let Some(breakdown) = breakdown else {
        return index;
    };

    for row in &breakdown.days {
        *index
            .entry(row.date)
            .or_default()
            .entry(row.repo.name_with_owner.clone())
            .or_default() += row.commit_count;
    }
    index
}

/// Each clone's scan state, by display name.
fn scan_states(scan: &ScanResult) -> BTreeMap<String, ScanCompleteness> {
    scan.repos
        .iter()
        .map(|repo| (repo.repo.display.clone(), repo.completeness.clone()))
        .collect()
}

/// The GitHub repository behind each key.
///
/// A clone matched without GitHub information contributes no entry: there is no
/// repository to name, and inventing one would put a `RepoRef` in the report
/// that no API returned.
fn matched_index(matched: &[Matched]) -> BTreeMap<RepoKey, RepoRef> {
    matched
        .iter()
        .filter_map(|matched| {
            let repo = matched.repo.as_ref()?;
            matched
                .clone
                .key
                .as_ref()
                .map(|key| (key.clone(), repo.repo.clone()))
        })
        .collect()
}

/// The levels of the days a projection covers, for a report.
#[must_use]
pub fn projected_levels(views: &YearViews) -> BTreeSet<u8> {
    views
        .days
        .values()
        .filter(|view| view.level.is_projected() && view.projected_count > 0)
        .map(|view| view.level.level())
        .collect()
}

/// A day's GitHub level, when it has one.
#[must_use]
pub fn actual_level(day: &DayView) -> Option<GhLevel> {
    day.actual.as_ref().map(|actual| actual.level)
}

/// Whether a commit's eligibility would exclude it from a projection.
#[must_use]
pub fn excluded(commit: &CommitRecord) -> bool {
    matches!(commit.eligibility, Eligibility::Ineligible(_))
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::path::PathBuf;

    use crate::github::repos::{BreakdownCompleteness, BreakdownWindow};
    use crate::local::discover::Clone;
    use crate::local::scan::RepoScan;
    use crate::model::{CommitState, Relationship, RepoId};
    use crate::plan::Plan;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).expect("a date")
    }

    fn plan() -> Plan {
        let mut days = BTreeMap::new();
        days.insert(date(2027, 1, 3), Role::Text { glyph: 'T' });
        Plan {
            year: 2027,
            days,
            target: 12,
        }
    }

    fn calendar(count: u32, level: GhLevel) -> ActualCalendar {
        let mut days = BTreeMap::new();
        for offset in 0..365 {
            let date = date(2027, 1, 1) + chrono::Duration::days(offset);
            days.insert(
                date,
                ContributionDay {
                    date,
                    weekday: 0,
                    count: if offset == 2 { count } else { 0 },
                    level: if offset == 2 { level } else { GhLevel::None },
                    color: if offset == 2 {
                        "#9be9a8".to_string()
                    } else {
                        "#ebedf0".to_string()
                    },
                },
            );
        }
        ActualCalendar {
            viewer: crate::github::Viewer {
                login: "octocat".to_string(),
                node_id: "1".to_string(),
                organizations: None,
            },
            from: date(2027, 1, 1),
            to: date(2027, 12, 31),
            weeks: Vec::new(),
            days,
            total: count,
            fetched_at: chrono::DateTime::parse_from_rfc3339("2026-12-07T09:00:00Z")
                .expect("a timestamp")
                .to_utc(),
            stale: false,
            scopes: Vec::new(),
        }
    }

    fn commit(sha: &str, state: CommitState, day_of_month: u32, future: bool) -> CommitRecord {
        let stamp = chrono::DateTime::parse_from_rfc3339(&format!(
            "2027-01-{day_of_month:02}T10:00:00+00:00"
        ))
        .expect("a timestamp");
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
            future,
        }
    }

    fn scan(commits: Vec<CommitRecord>) -> ScanResult {
        ScanResult {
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
        }
    }

    fn breakdown(commits: &[(&str, u32)]) -> CommitBreakdown {
        let mut rows = Vec::new();
        for (repo, count) in commits {
            rows.push(crate::github::repos::RepoDayCommits {
                repo: RepoRef {
                    name_with_owner: (*repo).to_string(),
                    url: String::new(),
                    is_private: false,
                    is_fork: false,
                },
                date: date(2027, 1, 3),
                commit_count: *count,
            });
        }
        CommitBreakdown {
            days: rows,
            windows: vec![BreakdownWindow {
                from: date(2027, 1, 1),
                to: date(2027, 12, 31),
                completeness: BreakdownCompleteness::Complete,
                audit: Default::default(),
            }],
            notes: Vec::new(),
        }
    }

    fn matched() -> Vec<Matched> {
        vec![Matched {
            clone: Clone {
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
        }]
    }

    fn model() -> ActiveDayQuartiles {
        ActiveDayQuartiles::default()
    }

    /// Nine arguments is a lot, but every one of them is a distinct input of the
    /// function under test, and naming them at each call site would bury the
    /// values that differ between the cases.
    #[allow(clippy::too_many_arguments)]
    fn build<'a>(
        calendar: Option<&'a ActualCalendar>,
        breakdown: Option<&'a CommitBreakdown>,
        scan: &'a ScanResult,
        matched: &'a [Matched],
        emails: &'a [String],
        source: Source,
        include: ProjectionInclude,
        today: NaiveDate,
        model: &'a dyn LevelModel,
    ) -> YearViews {
        let plan = plan();
        build_views(&Inputs {
            plan: &plan,
            calendar,
            breakdown,
            scan,
            matched,
            today,
            include,
            source,
            allow_local_fallback: false,
            model,
            emails,
        })
        .expect("a projection")
    }

    fn the_day(views: &YearViews) -> &DayView {
        views.days.get(&date(2027, 1, 3)).expect("the day")
    }

    #[test]
    fn a_past_day_where_everything_agrees_keeps_githubs_level() {
        let calendar = calendar(5, GhLevel::SecondQuartile);
        let scan = scan(vec![commit(
            "a",
            CommitState::OnRemoteDefaultBranch,
            3,
            false,
        )]);
        let api = breakdown(&[("me/one", 3)]);
        let emails = vec!["test@example.com".to_string()];
        let model = model();

        let views = build(
            Some(&calendar),
            Some(&api),
            &scan,
            &matched(),
            &emails,
            Source::Both,
            ProjectionInclude::default(),
            date(2027, 6, 1),
            &model,
        );
        let day = the_day(&views);

        assert_eq!(day.projected_count, 5, "actual 5, and nothing local to add");
        assert_eq!(day.actual.as_ref().map(|actual| actual.count), Some(5));
        assert_eq!(day.api_commits, Some(3));
        assert_eq!(day.not_itemised, Some(2));
        assert_eq!(day.level, LevelValue::Github(GhLevel::SecondQuartile));
        assert_eq!(
            day.local.unreflected,
            Some(0),
            "3 local against 3 in the API"
        );
    }

    #[test]
    fn a_future_day_is_projected_from_the_local_side() {
        let calendar = calendar(0, GhLevel::None);
        let mut commit = commit("a", CommitState::OnRemoteDefaultBranch, 3, true);
        commit.authored_at =
            chrono::DateTime::parse_from_rfc3339("2027-01-03T10:00:00+00:00").expect("a timestamp");
        let scan = scan(vec![commit]);
        let api = breakdown(&[("me/one", 0)]);
        let emails = vec!["test@example.com".to_string()];
        let model = model();

        let views = build(
            Some(&calendar),
            Some(&api),
            &scan,
            &matched(),
            &emails,
            Source::Both,
            ProjectionInclude::default(),
            date(2026, 12, 7),
            &model,
        );
        let day = the_day(&views);

        assert_eq!(
            day.projected_count, 1,
            "actual 0 plus one unreflected commit"
        );
        assert!(day.level.is_projected());
        assert_eq!(day.local.future, 1);
    }

    #[test]
    fn unpushed_commits_are_added_to_the_actual_count() {
        let calendar = calendar(10, GhLevel::FourthQuartile);
        let scan = scan(vec![
            commit("a", CommitState::Unpushed, 3, false),
            commit("b", CommitState::Unpushed, 3, false),
        ]);
        let api = breakdown(&[("me/one", 10)]);
        let emails = vec!["test@example.com".to_string()];
        let model = model();

        let views = build(
            Some(&calendar),
            Some(&api),
            &scan,
            &matched(),
            &emails,
            Source::Both,
            ProjectionInclude::default(),
            date(2027, 6, 1),
            &model,
        );

        assert_eq!(the_day(&views).projected_count, 12);
        assert!(the_day(&views).level.is_projected(), "12 is not 10");
    }

    #[test]
    fn an_include_toggle_removes_a_term() {
        let calendar = calendar(10, GhLevel::FourthQuartile);
        let scan = scan(vec![commit("a", CommitState::Unpushed, 3, false)]);
        let api = breakdown(&[("me/one", 10)]);
        let emails = vec!["test@example.com".to_string()];
        let model = model();

        let views = build(
            Some(&calendar),
            Some(&api),
            &scan,
            &matched(),
            &emails,
            Source::Both,
            ProjectionInclude {
                unpushed: false,
                ..ProjectionInclude::default()
            },
            date(2027, 6, 1),
            &model,
        );

        assert_eq!(the_day(&views).projected_count, 10);
    }

    #[test]
    fn source_local_projects_commits_only() {
        let scan = scan(vec![
            commit("a", CommitState::OnRemoteDefaultBranch, 3, false),
            commit("b", CommitState::Unpushed, 3, false),
        ]);
        let emails = vec!["test@example.com".to_string()];
        let model = model();

        let views = build(
            None,
            None,
            &scan,
            &matched(),
            &emails,
            Source::Local,
            ProjectionInclude::default(),
            date(2027, 6, 1),
            &model,
        );
        let day = the_day(&views);

        assert!(day.actual.is_none());
        assert!(day.commits_only);
        assert_eq!(day.projected_count, 2);
        assert_eq!(day.api_commits, None);
        assert_eq!(day.not_itemised, None);
    }

    #[test]
    fn source_github_has_no_local_terms() {
        let calendar = calendar(5, GhLevel::SecondQuartile);
        let scan = scan(vec![commit("a", CommitState::Unpushed, 3, false)]);
        let emails = vec!["test@example.com".to_string()];
        let model = model();

        let views = build(
            Some(&calendar),
            None,
            &scan,
            &matched(),
            &emails,
            Source::Github,
            ProjectionInclude::default(),
            date(2027, 6, 1),
            &model,
        );

        assert_eq!(the_day(&views).projected_count, 5);
        assert!(!the_day(&views).commits_only);
    }

    #[test]
    fn both_without_a_calendar_is_an_error() {
        let scan = scan(Vec::new());
        let emails = vec!["test@example.com".to_string()];
        let model = model();
        let plan = plan();

        let error = build_views(&Inputs {
            plan: &plan,
            calendar: None,
            breakdown: None,
            scan: &scan,
            matched: &matched(),
            today: date(2027, 6, 1),
            include: ProjectionInclude::default(),
            source: Source::Both,
            allow_local_fallback: false,
            model: &model,
            emails: &emails,
        })
        .expect_err("no actual layer");

        assert_eq!(error, ProjectionError::ActualUnavailable);
    }

    #[test]
    fn both_without_a_calendar_degrades_when_the_fallback_is_allowed() {
        // D16: the fallback is opt-in. With it, a run that asked for both layers
        // and cannot reach GitHub answers from the local layer alone and marks
        // every view — rather than pretending the calendar was empty, or
        // refusing to answer at all.
        let scan = scan(vec![
            commit("a", CommitState::OnRemoteDefaultBranch, 3, false),
            commit("b", CommitState::Unpushed, 3, false),
        ]);
        let emails = vec!["test@example.com".to_string()];
        let model = model();
        let plan = plan();

        let views = build_views(&Inputs {
            plan: &plan,
            calendar: None,
            breakdown: None,
            scan: &scan,
            matched: &matched(),
            today: date(2027, 6, 1),
            include: ProjectionInclude::default(),
            source: Source::Both,
            allow_local_fallback: true,
            model: &model,
            emails: &emails,
        })
        .expect("a degraded projection");

        let day = the_day(&views);
        assert!(views.actual_unavailable);
        assert!(views.commits_only);
        assert!(day.actual.is_none());
        assert!(day.commits_only);
        assert_eq!(day.projected_count, 2);
    }

    #[test]
    fn a_forked_repository_never_enters_a_projection() {
        let calendar = calendar(5, GhLevel::SecondQuartile);
        let mut commit = commit("a", CommitState::Unpushed, 3, false);
        commit.eligibility = Eligibility::Ineligible("fork");
        let scan = scan(vec![commit]);
        let api = breakdown(&[("me/one", 5)]);
        let emails = vec!["test@example.com".to_string()];
        let model = model();

        let views = build(
            Some(&calendar),
            Some(&api),
            &scan,
            &matched(),
            &emails,
            Source::Both,
            ProjectionInclude::default(),
            date(2027, 6, 1),
            &model,
        );

        assert_eq!(the_day(&views).projected_count, 5);
        assert!(the_day(&views).local.commits.is_empty());
    }

    #[test]
    fn an_uncertain_commit_is_counted_and_marks_the_projection() {
        let calendar = calendar(0, GhLevel::None);
        let mut commit = commit("a", CommitState::Unpushed, 3, false);
        commit.eligibility = Eligibility::Uncertain(vec!["relationship"]);
        let scan = scan(vec![commit]);
        let api = breakdown(&[]);
        let emails = vec!["test@example.com".to_string()];
        let model = model();

        let views = build(
            Some(&calendar),
            Some(&api),
            &scan,
            &matched(),
            &emails,
            Source::Both,
            ProjectionInclude::default(),
            date(2027, 6, 1),
            &model,
        );
        let day = the_day(&views);

        assert_eq!(day.projected_count, 1);
        assert_eq!(day.uncertain_count, 1);
        match &day.level {
            LevelValue::Projected { uncertain, .. } => assert!(*uncertain),
            other => panic!("expected a projection, got {other:?}"),
        }
    }

    #[test]
    fn an_incomplete_breakdown_leaves_the_api_numbers_unknown() {
        let calendar = calendar(5, GhLevel::SecondQuartile);
        let scan = scan(vec![commit(
            "a",
            CommitState::OnRemoteDefaultBranch,
            3,
            false,
        )]);
        let mut api = breakdown(&[("me/one", 3)]);
        api.windows[0].completeness = BreakdownCompleteness::Truncated;
        let emails = vec!["test@example.com".to_string()];
        let model = model();

        let views = build(
            Some(&calendar),
            Some(&api),
            &scan,
            &matched(),
            &emails,
            Source::Both,
            ProjectionInclude::default(),
            date(2027, 6, 1),
            &model,
        );
        let day = the_day(&views);

        assert_eq!(day.api_commits, None);
        assert_eq!(day.not_itemised, None);
        assert!(!day.local.complete);
        assert_eq!(day.local.repos[0].raw_delta, None);
        assert!(day
            .local
            .repos
            .iter()
            .any(|repo| repo.blockers.contains(&"breakdown_incomplete")));
    }

    #[test]
    fn a_day_with_no_local_activity_still_has_a_view() {
        let calendar = calendar(0, GhLevel::None);
        let scan = scan(Vec::new());
        let api = breakdown(&[]);
        let emails = vec!["test@example.com".to_string()];
        let model = model();

        let views = build(
            Some(&calendar),
            Some(&api),
            &scan,
            &matched(),
            &emails,
            Source::Both,
            ProjectionInclude::default(),
            date(2027, 6, 1),
            &model,
        );

        assert_eq!(views.days.len(), 365, "one view per date, no exceptions");
        assert_eq!(the_day(&views).projected_count, 0);
    }

    #[test]
    fn the_actual_level_and_colour_are_copied_verbatim() {
        let calendar = calendar(7, GhLevel::ThirdQuartile);
        let scan = scan(Vec::new());
        let api = breakdown(&[]);
        let emails = vec!["test@example.com".to_string()];
        let model = model();

        let views = build(
            Some(&calendar),
            Some(&api),
            &scan,
            &matched(),
            &emails,
            Source::Both,
            ProjectionInclude::default(),
            date(2027, 6, 1),
            &model,
        );
        let actual = the_day(&views).actual.as_ref().expect("an actual day");

        assert_eq!(actual.level, GhLevel::ThirdQuartile);
        assert_eq!(actual.color, "#9be9a8");
        assert_eq!(
            the_day(&views).level,
            LevelValue::Github(GhLevel::ThirdQuartile)
        );
    }
}
