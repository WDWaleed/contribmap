//! Report types and queries (D14, D15, M3.6).
//!
//! This is the only place where the domain becomes JSON. Everything here is
//! shaped so that a reader — or a contract test — can tell where a number came
//! from without knowing the code:
//!
//! * **The layers stay nested.** A day's `actual`, `local` and `projected`
//!   figures live in containers of their own, so a projection can never be
//!   mistaken for something GitHub said.
//! * **Every summary figure is a [`Stat`].** The number travels with its class
//!   and, when it was computed, with the classes it was computed from.
//! * **Unknown is `null`, not zero.** A figure that could not be known is
//!   absent, and no derived number quietly fills the gap.
//! * **The output is deterministic.** Maps are `BTreeMap`s, lists are sorted,
//!   and the only timestamp is the one the caller passes in.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Datelike, NaiveDate, SecondsFormat, Utc};
use serde::Serialize;

use crate::analysis::{Analysis, DayStatus, LevelStatus, Summary};
use crate::calendar::ActualCalendar;
use crate::calibrate::Calibration;
use crate::config::Source;
use crate::github::repos::{BreakdownCompleteness, CommitBreakdown};
use crate::levels::{ActiveDayQuartiles, LevelModel};
use crate::local::scan::{ScanCompleteness, ScanResult};
use crate::model::{CommitRecord, Eligibility, LevelValue};
use crate::plan::{Plan, Role};
use crate::project::{DayView, YearViews};
use crate::provenance::{Provenance, Stat};
use crate::reconcile::{DayClass, RepoDay};

/// The shape this module emits (D15). A breaking change bumps it.
pub const SCHEMA_VERSION: u32 = 1;

/// Everything a report needs.
pub struct Inputs<'a> {
    /// The day views.
    pub views: &'a YearViews,
    /// The plan.
    pub plan: &'a Plan,
    /// What analysis concluded.
    pub analysis: &'a Analysis,
    /// GitHub's calendar, when it was fetched.
    pub actual: Option<&'a ActualCalendar>,
    /// The API's per-repository breakdown, when it was fetched.
    pub breakdown: Option<&'a CommitBreakdown>,
    /// The local scan, when it ran.
    pub scan: Option<&'a ScanResult>,
    /// The calibration behind the projections, when there is one.
    pub calibration: Option<&'a Calibration>,
    /// Which layers the run used.
    pub source: Source,
    /// When the report was made. Passed in, never read from the clock here.
    pub generated_at: DateTime<Utc>,
}

// ---------------------------------------------------------------------------
// YearReport
// ---------------------------------------------------------------------------

/// A year, as the JSON contract describes it.
#[derive(Debug, Clone, Serialize)]
pub struct YearReport {
    /// The contract version.
    pub schema_version: u32,
    /// The plan year.
    pub year: i32,
    /// Which layers were used.
    pub source: &'static str,
    /// When this report was produced.
    pub generated_at: String,
    /// When GitHub's figures were fetched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actual_fetched_at: Option<String>,
    /// Whether GitHub's figures are past their lifetime.
    pub stale: bool,
    /// Whose calendar it is.
    pub viewer: ViewerReport,
    /// The API's own audit of what it returned.
    pub breakdown: BreakdownReport,
    /// What the local scan covered.
    pub local_scan: LocalScanReport,
    /// How to lay the year out.
    pub grid: GridReport,
    /// The model behind every projected number.
    pub model: ModelReport,
    /// The target, in contributions.
    pub target: u32,
    /// One entry per day of the year, in date order.
    pub days: Vec<DayReport>,
    /// The one-line figures.
    pub summary: SummaryReport,
    /// Commit contributions per repository on the text days (D14).
    pub repos_on_text_days: Vec<RepoContribution>,
    /// Everything worth saying.
    pub warnings: Vec<WarningReport>,
    /// Repositories GitHub counts that no clone holds.
    pub not_cloned: Vec<String>,
    /// Commits left out for their address.
    pub ignored: IgnoredReport,
    /// Directories the discovery walk could not read.
    pub scan_errors: Vec<String>,
}

/// Who the calendar belongs to.
#[derive(Debug, Clone, Serialize)]
pub struct ViewerReport {
    /// The GitHub login.
    pub login: String,
}

/// The API's audit of the fetch windows.
#[derive(Debug, Clone, Serialize)]
pub struct BreakdownReport {
    /// One entry per window.
    pub windows: Vec<WindowReport>,
}

/// One fetch window and what the API said about it.
#[derive(Debug, Clone, Serialize)]
pub struct WindowReport {
    /// The first day.
    pub from: NaiveDate,
    /// The last day.
    pub to: NaiveDate,
    /// How much of the window could be enumerated.
    pub completeness: &'static str,
    /// The raw numbers behind that verdict.
    pub audit: AuditReport,
}

/// The raw numbers behind a completeness verdict.
#[derive(Debug, Clone, Serialize)]
pub struct AuditReport {
    /// `totalCommitContributions`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aggregate_commits: Option<u32>,
    /// `totalRepositoriesWithContributedCommits`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aggregate_repos: Option<u32>,
    /// `restrictedContributionsCount`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restricted_contributions: Option<u32>,
    /// Whether GitHub said restricted contributions exist.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_restricted: Option<bool>,
    /// What the enumerated contributions add up to.
    pub enumerated_commits: u32,
    /// How many repositories were enumerated.
    pub enumerated_repos: u32,
    /// The limits that were hit.
    pub limits_hit: Vec<String>,
    /// Why the verdict is what it is.
    pub reason: String,
}

/// What the local scan covered.
#[derive(Debug, Clone, Serialize)]
pub struct LocalScanReport {
    /// Whether every matched repository was readable in full.
    pub complete: bool,
    /// One entry per repository.
    pub repos: Vec<RepoScanReport>,
    /// Directories the walk could not read.
    pub walk_errors: Vec<String>,
}

/// One repository's scan.
#[derive(Debug, Clone, Serialize)]
pub struct RepoScanReport {
    /// The repository.
    pub repo: String,
    /// `complete`, `partial` or `failed`.
    pub completeness: &'static str,
    /// Where a partial history begins.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub complete_from: Option<NaiveDate>,
    /// What went wrong.
    pub errors: Vec<String>,
}

/// How to lay the year out.
#[derive(Debug, Clone, Serialize)]
pub struct GridReport {
    /// How many week columns.
    pub columns: usize,
    /// The Sunday the first column starts on.
    pub first_column_date: NaiveDate,
    /// Whether the shape came from the API rather than the fallback.
    pub from_api: bool,
}

/// The model behind every projected number.
#[derive(Debug, Clone, Serialize)]
pub struct ModelReport {
    /// Its name, with its parameters.
    pub name: String,
    /// The in-sample fit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub historical_fit: Option<f64>,
    /// The fit on days the selection never saw.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holdout_fit: Option<f64>,
    /// Active days used to choose the model.
    pub n_train: usize,
    /// Active days held back.
    pub n_holdout: usize,
    /// Active days the historical fit was measured on.
    pub n_historical: usize,
    /// Always true: a level this tool assigns is an estimate, never GitHub's.
    pub estimate: bool,
}

/// One day, as the report shows it.
#[derive(Debug, Clone, Serialize)]
pub struct DayReport {
    /// The date.
    pub date: NaiveDate,
    /// `text`, `background` or `unplanned`.
    pub role: &'static str,
    /// GitHub's own day, copied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actual: Option<ActualDayReport>,
    /// The API's enumerated commits, when the breakdown is `Complete`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_commits: Option<u32>,
    /// The part of the count no repository explains.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_itemised: Option<u32>,
    /// What the clones say.
    pub local: LocalDayReport,
    /// The expected count.
    pub projected: ProjectedReport,
    /// How the day stands against the target.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_status: Option<&'static str>,
    /// How the day stands against the top level.
    pub level_status: &'static str,
    /// The warnings about this day.
    pub warnings: Vec<&'static str>,
}

/// GitHub's day, verbatim.
#[derive(Debug, Clone, Serialize)]
pub struct ActualDayReport {
    /// Contributions of every counted type.
    pub count: u32,
    /// GitHub's level, in GitHub's spelling.
    pub level: &'static str,
    /// GitHub's colour.
    pub color: String,
    /// Always `github`.
    pub provenance: Provenance,
}

/// The local layer's contribution to a day.
#[derive(Debug, Clone, Serialize)]
pub struct LocalDayReport {
    /// Commits already on the remote's default branch.
    pub on_remote_default_branch: u32,
    /// Commits ahead of it.
    pub unpushed: u32,
    /// Commits only on other branches.
    pub pending: u32,
    /// The part GitHub has not reflected, when it can be known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unreflected: Option<UnreflectedReport>,
    /// Commits whose eligibility is uncertain.
    pub uncertain: u32,
    /// Commits dated after today.
    pub future: u32,
    /// Whether every repository with activity that day was readable.
    pub complete: bool,
    /// Always `local`.
    pub provenance: Provenance,
}

/// The part of a day's activity GitHub has not reflected.
#[derive(Debug, Clone, Serialize)]
pub struct UnreflectedReport {
    /// The count.
    pub value: u32,
    /// Whether it is a lower bound because a repository is missing.
    pub partial: bool,
}

/// The expected count.
#[derive(Debug, Clone, Serialize)]
pub struct ProjectedReport {
    /// The count.
    pub count: u32,
    /// The level, 0–4.
    pub level: u8,
    /// Always `projection`.
    pub provenance: Provenance,
    /// How many of the counted commits are uncertain.
    pub uncertain: u32,
    /// Whether the projection rests on incomplete local data.
    pub incomplete: bool,
    /// Whether the projection is commit-only.
    pub commits_only: bool,
}

/// The one-line figures.
#[derive(Debug, Clone, Serialize)]
pub struct SummaryReport {
    /// How many text days the plan has.
    pub text_days_total: Stat<usize>,
    /// How many are met.
    pub text_days_met: Stat<usize>,
    /// How many are short or missing.
    pub text_days_short: Stat<usize>,
    /// How many contributions the short days need between them.
    pub shortfall: Stat<u32>,
    /// How many unplanned days have activity.
    pub stray_days: Stat<usize>,
    /// The most recent text day that has contributions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_text_day_with_contributions: Option<NaiveDate>,
    /// The next text day that still needs them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_text_day_needing_contributions: Option<NaiveDate>,
}

/// One repository's commit contributions on the text days (D14).
#[derive(Debug, Clone, Serialize)]
pub struct RepoContribution {
    /// The repository.
    pub repo: String,
    /// The figure the report leads with: the API's when it is known, the
    /// clone's otherwise.
    pub commit_contributions: Stat<u32>,
    /// Its share of the text days' commit contributions.
    pub share: Stat<f64>,
    /// The API's own count, when the breakdown covers it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api: Option<Stat<u32>>,
    /// The clone's count, when a clone covers it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local: Option<Stat<u32>>,
}

/// One thing the report wants to say.
#[derive(Debug, Clone, Serialize)]
pub struct WarningReport {
    /// The stable identifier.
    pub id: &'static str,
    /// `critical`, `warning` or `info`.
    pub severity: &'static str,
    /// The day it is about.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<NaiveDate>,
    /// What it says.
    pub message: String,
    /// What it rests on.
    pub depends_on: Vec<&'static str>,
    /// Whether the data behind it is stale.
    #[serde(skip_serializing_if = "is_false")]
    pub stale: bool,
    /// Whether the scan behind it is incomplete.
    #[serde(skip_serializing_if = "is_false")]
    pub local_incomplete: bool,
    /// Whether the breakdown behind it is incomplete.
    #[serde(skip_serializing_if = "is_false")]
    pub breakdown_incomplete: bool,
}

/// Commits left out for their address.
#[derive(Debug, Clone, Serialize)]
pub struct IgnoredReport {
    /// One entry per repository with ignored commits.
    pub email: Vec<IgnoredEmailReport>,
}

/// One repository's ignored commits.
#[derive(Debug, Clone, Serialize)]
pub struct IgnoredEmailReport {
    /// The repository.
    pub repo: String,
    /// How many commits were left out.
    pub count: usize,
}

fn is_false(value: &bool) -> bool {
    !*value
}

impl Inputs<'_> {
    /// Every string this report would print that identifies a person, a
    /// repository or a machine (D24).
    ///
    /// The redactor is fed from here rather than from the finished document:
    /// the document is what has to be protected, so the list of things to
    /// protect must come from the data, not from the output.
    #[must_use]
    pub fn identifiers(&self) -> Vec<String> {
        let mut terms: BTreeSet<String> = BTreeSet::new();

        if let Some(actual) = self.actual {
            terms.insert(actual.viewer.login.clone());
        }

        if let Some(breakdown) = self.breakdown {
            for row in &breakdown.days {
                terms.insert(row.repo.name_with_owner.clone());
                terms.insert(row.repo.url.clone());
                if let Some((owner, _)) = row.repo.name_with_owner.split_once('/') {
                    terms.insert(owner.to_string());
                }
            }
        }

        if let Some(scan) = self.scan {
            for repo in &scan.repos {
                terms.insert(repo.repo.display.clone());
                terms.insert(repo.repo.path.to_string_lossy().into_owned());
                if let Some(key) = &repo.repo.key {
                    terms.insert(key.owner().to_string());
                    terms.insert(key.0.clone());
                }
            }
            for commit in &scan.commits {
                terms.insert(commit.author_name.clone());
                terms.insert(commit.author_email.clone());
                terms.insert(commit.subject.clone());
                terms.insert(commit.source_ref.clone());
                terms.insert(commit.repo.display.clone());
                terms.insert(commit.repo.path.to_string_lossy().into_owned());
            }
        }

        for view in self.views.days.values() {
            for comparison in &view.local.repos {
                terms.insert(comparison.repo.name_with_owner.clone());
                terms.insert(comparison.repo.url.clone());
            }
            for commit in &view.local.commits {
                terms.insert(commit.author_name.clone());
                terms.insert(commit.author_email.clone());
                terms.insert(commit.subject.clone());
                terms.insert(commit.source_ref.clone());
            }
        }

        terms.into_iter().filter(|term| !term.is_empty()).collect()
    }
}

impl YearReport {
    /// Builds the report.
    #[must_use]
    pub fn build(inputs: &Inputs<'_>) -> Self {
        let days: Vec<DayReport> = inputs
            .views
            .days
            .values()
            .map(|view| DayReport::build(inputs.analysis, view))
            .collect();

        YearReport {
            schema_version: SCHEMA_VERSION,
            year: inputs.plan.year,
            source: inputs.source.as_str(),
            generated_at: stamp(&inputs.generated_at),
            actual_fetched_at: inputs.actual.map(|actual| stamp(&actual.fetched_at)),
            stale: inputs.actual.is_some_and(|actual| actual.stale),
            viewer: ViewerReport {
                login: inputs
                    .actual
                    .map(|actual| actual.viewer.login.clone())
                    .unwrap_or_default(),
            },
            breakdown: breakdown_report(inputs.breakdown),
            local_scan: local_scan_report(inputs.scan),
            grid: grid_report(inputs.actual, inputs.plan.year),
            model: model_report(inputs.calibration),
            target: inputs.plan.target,
            days,
            summary: summary_report(&inputs.analysis.summary),
            repos_on_text_days: repo_distribution(inputs.views, inputs.plan, inputs.breakdown),
            warnings: inputs
                .analysis
                .warnings
                .iter()
                .map(WarningReport::from)
                .collect(),
            not_cloned: not_cloned(inputs.views, inputs.breakdown),
            ignored: ignored_report(inputs.scan),
            scan_errors: inputs
                .scan
                .map(|scan| scan.walk_errors.clone())
                .unwrap_or_default(),
        }
    }
}

impl DayReport {
    fn build(analysis: &Analysis, view: &DayView) -> Self {
        let status = analysis
            .days
            .get(&view.date)
            .cloned()
            .unwrap_or(DayStatus::Quiet);

        let target_status = match &status {
            DayStatus::Text { target, .. } => Some(target.as_str()),
            _ => None,
        };
        let level_status = match &status {
            DayStatus::Text { level, .. } => level.as_str(),
            _ => level_status_of(view),
        };

        DayReport {
            date: view.date,
            role: role_str(view.role),
            actual: view.actual.as_ref().map(|day| ActualDayReport {
                count: day.count,
                level: day.level.as_str(),
                color: day.color.clone(),
                provenance: Provenance::Github,
            }),
            api_commits: view.api_commits,
            not_itemised: view.not_itemised,
            local: LocalDayReport {
                on_remote_default_branch: view.local.on_remote_default_branch,
                unpushed: view.local.unpushed,
                pending: view.local.pending,
                unreflected: view.local.unreflected.map(|value| UnreflectedReport {
                    value,
                    partial: view.local.unreflected_partial,
                }),
                uncertain: view.local.uncertain,
                future: view.local.future,
                complete: view.local.complete,
                provenance: Provenance::Local,
            },
            projected: ProjectedReport {
                count: view.projected_count,
                level: view.level.level(),
                provenance: Provenance::Projection,
                uncertain: view.uncertain_count,
                incomplete: view.incomplete,
                commits_only: view.commits_only,
            },
            target_status,
            level_status,
            warnings: analysis
                .warnings
                .iter()
                .filter(|warning| warning.date == Some(view.date))
                .map(|warning| warning.id)
                .collect(),
        }
    }
}

impl From<&crate::analysis::Warning> for WarningReport {
    fn from(warning: &crate::analysis::Warning) -> Self {
        WarningReport {
            id: warning.id,
            severity: warning.severity.as_str(),
            date: warning.date,
            message: warning.message.clone(),
            depends_on: warning
                .depends_on
                .iter()
                .map(|depends| depends.as_str())
                .collect(),
            stale: warning.stale,
            local_incomplete: warning.local_incomplete,
            breakdown_incomplete: warning.breakdown_incomplete,
        }
    }
}

// ---------------------------------------------------------------------------
// DayDetail
// ---------------------------------------------------------------------------

/// One day, in full.
#[derive(Debug, Clone, Serialize)]
pub struct DayDetail {
    /// The contract version.
    pub schema_version: u32,
    /// The date.
    pub date: NaiveDate,
    /// `text`, `background` or `unplanned`.
    pub role: &'static str,
    /// GitHub's own day.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actual: Option<ActualDayReport>,
    /// The API's enumerated commits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_commits: Option<u32>,
    /// The part no repository explains.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_itemised: Option<u32>,
    /// The API's per-repository counts for the day.
    pub repos_api: Vec<RepoApiCommit>,
    /// What the day's non-commit contributions were made of (M7.2).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_type: Option<DayByType>,
    /// The clones' contribution.
    pub local: DayDetailLocal,
    /// The expected count.
    pub projected: ProjectedReport,
    /// How the two layers compare, like for like.
    pub reconciliation: DayReconciliation,
}

/// One repository's API count on a day.
#[derive(Debug, Clone, Serialize)]
pub struct RepoApiCommit {
    /// The repository.
    pub repo: String,
    /// Commits GitHub attributes to it.
    pub commit_count: u32,
}

/// What a day's non-commit contributions were made of (M7.2, M7.3).
///
/// Every type carries its own completeness, so a partial type reads as partial
/// rather than as a total that looks whole. `unattributed` is the part of the
/// day's `not_itemised` that the itemisation does not explain, and it is absent
/// — never zero — when a type is incomplete or the itemisation over-claims.
#[derive(Debug, Clone, Serialize)]
pub struct DayByType {
    /// One entry per contribution type, in report order.
    pub counts: Vec<TypeCountReport>,
    /// What the itemisation does not explain of `not_itemised`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unattributed: Option<u32>,
    /// The individual contributions, so the drawer can name them.
    pub items: Vec<TypeItemReport>,
}

/// One type's count on a day.
#[derive(Debug, Clone, Serialize)]
pub struct TypeCountReport {
    /// The stable identifier: `issues`, `pull_requests`, `reviews`, `repositories`.
    pub kind: &'static str,
    /// How the type reads in a sentence.
    pub label: &'static str,
    /// How many were itemised — a floor when `completeness` is not `complete`.
    pub count: u32,
    /// The D9 completeness for this type.
    pub completeness: &'static str,
}

/// One itemised contribution.
#[derive(Debug, Clone, Serialize)]
pub struct TypeItemReport {
    /// The stable identifier of its type.
    pub kind: &'static str,
    /// The repository it belongs to.
    pub repo: String,
    /// Its title.
    pub title: String,
    /// Its url.
    pub url: String,
}

/// The local layer on one day.
#[derive(Debug, Clone, Serialize)]
pub struct DayDetailLocal {
    /// The last commit of the day, when a clone holds it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_commit: Option<LastCommit>,
    /// One entry per repository with local activity.
    pub repos: Vec<RepoCommits>,
}

/// The last commit of a day (D14: local layer only).
#[derive(Debug, Clone, Serialize)]
pub struct LastCommit {
    /// The repository.
    pub repo: String,
    /// When it was authored, with its own offset.
    pub authored_at: String,
    /// Its SHA.
    pub sha: String,
}

/// One repository's commits on a day.
#[derive(Debug, Clone, Serialize)]
pub struct RepoCommits {
    /// The repository.
    pub repo: String,
    /// The commits.
    pub commits: Vec<CommitReport>,
}

/// One commit, as the detail view shows it.
#[derive(Debug, Clone, Serialize)]
pub struct CommitReport {
    /// Its SHA.
    pub sha: String,
    /// When it was authored, with its own offset.
    pub authored_at: String,
    /// Its subject.
    pub subject: String,
    /// The ref it was found on.
    pub source_ref: String,
    /// `on_remote_default_branch`, `unpushed` or `pending`.
    pub state: &'static str,
    /// `eligible`, `ineligible` or `uncertain`.
    pub eligibility: &'static str,
    /// Why.
    pub eligibility_reasons: Vec<&'static str>,
    /// Whether it is dated after today.
    pub future: bool,
    /// Whether it is a merge.
    pub is_merge: bool,
}

/// How a day's two layers compare.
#[derive(Debug, Clone, Serialize)]
pub struct DayReconciliation {
    /// One entry per repository and day with local activity.
    pub repos: Vec<RepoDayReport>,
    /// The day as a whole.
    pub day_class: &'static str,
}

impl DayDetail {
    /// Builds the detail view for one day.
    ///
    /// `reconciliation` is the year's comparison; only this day's entries are
    /// kept, so the detail view and the year view can never disagree.
    #[must_use]
    pub fn build(
        view: &DayView,
        breakdown: Option<&CommitBreakdown>,
        types: Option<&crate::github::types::TypeBreakdown>,
        reconciliation: &crate::reconcile::Reconciliation,
    ) -> Self {
        let mut repos_api: Vec<RepoApiCommit> = breakdown
            .map(|breakdown| {
                breakdown
                    .days
                    .iter()
                    .filter(|row| row.date == view.date)
                    .map(|row| RepoApiCommit {
                        repo: row.repo.name_with_owner.clone(),
                        commit_count: row.commit_count,
                    })
                    .collect()
            })
            .unwrap_or_default();
        repos_api.sort_by(|left, right| left.repo.cmp(&right.repo));

        let mut repos: BTreeMap<String, Vec<CommitReport>> = BTreeMap::new();
        for commit in &view.local.commits {
            repos
                .entry(commit.repo.display.clone())
                .or_default()
                .push(CommitReport::from(commit));
        }
        let repos: Vec<RepoCommits> = repos
            .into_iter()
            .map(|(repo, commits)| RepoCommits { repo, commits })
            .collect();

        let mut day_repos: Vec<RepoDayReport> = reconciliation
            .repos
            .iter()
            .filter(|entry| entry.comparison.date == view.date)
            .map(RepoDayReport::from)
            .collect();
        day_repos.sort_by(|left, right| left.repo.cmp(&right.repo));

        DayDetail {
            schema_version: SCHEMA_VERSION,
            date: view.date,
            role: role_str(view.role),
            actual: view.actual.as_ref().map(|day| ActualDayReport {
                count: day.count,
                level: day.level.as_str(),
                color: day.color.clone(),
                provenance: Provenance::Github,
            }),
            api_commits: view.api_commits,
            not_itemised: view.not_itemised,
            repos_api,
            by_type: types.map(|types| by_type_of(view, types)),
            local: DayDetailLocal {
                last_commit: last_commit(view),
                repos,
            },
            projected: ProjectedReport {
                count: view.projected_count,
                level: view.level.level(),
                provenance: Provenance::Projection,
                uncertain: view.uncertain_count,
                incomplete: view.incomplete,
                commits_only: view.commits_only,
            },
            reconciliation: DayReconciliation {
                day_class: day_class_of(&day_repos),
                repos: day_repos,
            },
        }
    }
}

/// The per-type itemisation of one day (M7.3).
///
/// Counts come from `partial_counts_on`, so a type that is not complete still
/// shows what was itemised — as a floor, which its `completeness` says out
/// loud. The remainder comes from `unattributed`, which refuses to answer
/// unless every type is complete and the arithmetic is allowed to mean
/// something; an over-count yields no number rather than a negative one.
fn by_type_of(view: &DayView, types: &crate::github::types::TypeBreakdown) -> DayByType {
    use crate::github::types::{ContributionType, Unattributed};

    let counts = types.partial_counts_on(view.date);
    let rows = ContributionType::ALL
        .iter()
        .map(|kind| TypeCountReport {
            kind: kind.key(),
            label: kind.label(),
            count: counts.map_or(0, |counts| counts[kind.slot()]),
            completeness: types.completeness(*kind).as_str(),
        })
        .collect();

    let unattributed = view
        .not_itemised
        .and_then(|non_itemised| types.unattributed(view.date, non_itemised))
        .and_then(|outcome| match outcome {
            Unattributed::Remainder { unattributed, .. } => Some(unattributed),
            Unattributed::Exceeds { .. } => None,
        });

    let items = types
        .contributions
        .iter()
        .filter(|item| item.date == view.date)
        .map(|item| TypeItemReport {
            kind: item.kind.key(),
            repo: item.repo.clone(),
            title: item.title.clone(),
            url: item.url.clone(),
        })
        .collect();

    DayByType {
        counts: rows,
        unattributed,
        items,
    }
}

impl From<&CommitRecord> for CommitReport {
    fn from(commit: &CommitRecord) -> Self {
        let (eligibility, eligibility_reasons) = eligibility_of(&commit.eligibility);
        CommitReport {
            sha: commit.sha.clone(),
            authored_at: commit
                .authored_at
                .to_rfc3339_opts(SecondsFormat::Secs, false),
            subject: commit.subject.clone(),
            source_ref: commit.source_ref.clone(),
            state: commit.state.as_str(),
            eligibility,
            eligibility_reasons,
            future: commit.future,
            is_merge: commit.is_merge,
        }
    }
}

/// The last commit of a day (D14).
///
/// Only a clone can answer this: GitHub's calendar has no timestamps. A day
/// without a clone therefore has no last commit rather than a guessed one.
#[must_use]
pub fn last_commit(view: &DayView) -> Option<LastCommit> {
    view.local
        .commits
        .iter()
        .max_by(|left, right| {
            left.authored_at
                .cmp(&right.authored_at)
                .then_with(|| left.sha.cmp(&right.sha))
        })
        .map(|commit| LastCommit {
            repo: commit.repo.display.clone(),
            authored_at: commit
                .authored_at
                .to_rfc3339_opts(SecondsFormat::Secs, false),
            sha: commit.sha.clone(),
        })
}

fn day_class_of(repos: &[RepoDayReport]) -> &'static str {
    if repos.is_empty() {
        return DayClass::Equal.as_str();
    }
    if repos
        .iter()
        .any(|repo| repo.class == DayClass::Unknown.as_str())
    {
        return DayClass::Unknown.as_str();
    }
    if repos
        .iter()
        .any(|repo| repo.class == DayClass::LocalHigher.as_str())
    {
        return DayClass::LocalHigher.as_str();
    }
    if repos
        .iter()
        .any(|repo| repo.class == DayClass::ApiHigher.as_str())
    {
        return DayClass::ApiHigher.as_str();
    }
    DayClass::Equal.as_str()
}

// ---------------------------------------------------------------------------
// Reconciliation
// ---------------------------------------------------------------------------

/// The like-for-like comparison, as a document (D9).
#[derive(Debug, Clone, Serialize)]
pub struct Reconciliation {
    /// The contract version.
    pub schema_version: u32,
    /// The three totals, which are not the same kind of thing.
    pub totals: TotalsReport,
    /// How many repositories fell each way.
    pub counts: CountsReport,
    /// What the boundary commits say about which date GitHub counts.
    pub day_boundary: TzReport,
    /// One entry per repository and day with local activity.
    pub repos: Vec<RepoDayReport>,
    /// A sentence about the remainder, when there is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// Three totals that must never be netted.
#[derive(Debug, Clone, Serialize)]
pub struct TotalsReport {
    /// What GitHub's calendar counts.
    pub actual: Stat<u32>,
    /// What the API attributes to repositories.
    pub api_commits: Stat<u32>,
    /// The part no repository explains.
    pub non_itemised: Stat<u32>,
}

/// How many repositories fell each way.
#[derive(Debug, Clone, Serialize)]
pub struct CountsReport {
    /// The API counted more.
    pub api_higher: Stat<usize>,
    /// The clone holds more.
    pub local_higher: Stat<usize>,
    /// Nothing may be concluded.
    pub unknown: Stat<usize>,
}

/// The boundary-commit evidence.
#[derive(Debug, Clone, Serialize)]
pub struct TzReport {
    /// Commits whose offset date differs from their UTC date.
    pub boundary_commits: Stat<usize>,
    /// How many of their offset dates the API counted.
    pub offset_days_counted: Stat<usize>,
    /// How many of their UTC dates the API counted.
    pub utc_days_counted: Stat<usize>,
    /// Which date GitHub appears to use.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub favours_offset: Option<bool>,
}

/// One repository's day, with raw values kept.
#[derive(Debug, Clone, Serialize)]
pub struct RepoDayReport {
    /// The repository.
    pub repo: String,
    /// The day.
    pub date: NaiveDate,
    /// Commits on the local default branch that day.
    pub local_on_default: Stat<u32>,
    /// The API's count, when the breakdown covers the day.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_commits: Option<Stat<u32>>,
    /// `local_on_default − api_commits`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw_delta: Option<Stat<i64>>,
    /// Whether the two numbers may be compared at all.
    pub comparable: bool,
    /// Why not, when they may not.
    pub blockers: Vec<&'static str>,
    /// How complete the repository's scan was.
    pub scan: &'static str,
    /// `equal`, `local_higher`, `api_higher` or `unknown`.
    pub class: &'static str,
    /// Stable hints at what could explain a difference.
    pub reason_hint: Vec<&'static str>,
}

impl From<&RepoDay> for RepoDayReport {
    fn from(entry: &RepoDay) -> Self {
        let comparison = &entry.comparison;
        RepoDayReport {
            repo: comparison.repo.name_with_owner.clone(),
            date: comparison.date,
            local_on_default: Stat::new(comparison.local_on_default, Provenance::Local),
            api_commits: comparison
                .api_commits
                .map(|count| Stat::new(count, Provenance::Github)),
            raw_delta: comparison
                .raw_delta
                .map(|delta| Stat::derived(delta, [Provenance::Local, Provenance::Github])),
            comparable: comparison.comparable,
            blockers: comparison.blockers.clone(),
            scan: comparison.scan.as_str(),
            class: entry.class.as_str(),
            reason_hint: entry.hints.clone(),
        }
    }
}

impl Reconciliation {
    /// Builds the document.
    #[must_use]
    pub fn build(reconciliation: &crate::reconcile::Reconciliation) -> Self {
        let totals = reconciliation.totals;
        let mut repos: Vec<RepoDayReport> = reconciliation
            .repos
            .iter()
            .map(RepoDayReport::from)
            .collect();
        repos.sort_by(|left, right| {
            left.date
                .cmp(&right.date)
                .then_with(|| left.repo.cmp(&right.repo))
        });

        Reconciliation {
            schema_version: SCHEMA_VERSION,
            totals: TotalsReport {
                actual: Stat::new(totals.actual, Provenance::Github),
                api_commits: Stat::new(totals.api_commits, Provenance::Github),
                non_itemised: Stat::derived(totals.non_itemised, [Provenance::Github]),
            },
            counts: CountsReport {
                api_higher: Stat::derived(
                    reconciliation.api_higher(),
                    [Provenance::Github, Provenance::Local],
                ),
                local_higher: Stat::derived(
                    reconciliation.local_higher(),
                    [Provenance::Github, Provenance::Local],
                ),
                unknown: Stat::derived(
                    reconciliation.unknown(),
                    [Provenance::Github, Provenance::Local],
                ),
            },
            day_boundary: TzReport {
                boundary_commits: Stat::new(reconciliation.tz.boundary_commits, Provenance::Local),
                offset_days_counted: Stat::new(
                    reconciliation.tz.offset_days_counted,
                    Provenance::Local,
                ),
                utc_days_counted: Stat::new(reconciliation.tz.utc_days_counted, Provenance::Local),
                favours_offset: reconciliation.tz.favours_offset(),
            },
            repos,
            note: None,
        }
    }
}

// ---------------------------------------------------------------------------
// Queries (D14)
// ---------------------------------------------------------------------------

/// Commit contributions per repository on the text days.
///
/// Commit-only by construction (D14): both layers attribute commits, and neither
/// counts issues or reviews. The API's figure leads when it is known, and the
/// clone's is kept beside it rather than merged into it.
#[must_use]
pub fn repo_distribution(
    views: &YearViews,
    plan: &Plan,
    breakdown: Option<&CommitBreakdown>,
) -> Vec<RepoContribution> {
    let mut api: BTreeMap<String, u32> = BTreeMap::new();
    if let Some(breakdown) = breakdown {
        for row in &breakdown.days {
            if plan.role(row.date).is_text() {
                *api.entry(row.repo.name_with_owner.clone()).or_default() += row.commit_count;
            }
        }
    }

    let mut local: BTreeMap<String, u32> = BTreeMap::new();
    for view in views.days.values() {
        if !plan.role(view.date).is_text() {
            continue;
        }
        for comparison in &view.local.repos {
            *local
                .entry(comparison.repo.name_with_owner.clone())
                .or_default() += comparison.local_on_default;
        }
    }

    let mut names: BTreeSet<&String> = BTreeSet::new();
    names.extend(api.keys());
    names.extend(local.keys());

    let mut rows: Vec<RepoContribution> = names
        .into_iter()
        .map(|name| {
            let api_value = api.get(name).copied();
            let local_value = local.get(name).copied();
            let (leading, leading_from) = match (api_value, local_value) {
                (Some(count), _) => (count, Provenance::Github),
                (None, Some(count)) => (count, Provenance::Local),
                (None, None) => (0, Provenance::Local),
            };
            RepoContribution {
                repo: name.clone(),
                commit_contributions: Stat::new(leading, leading_from),
                share: Stat::derived(0.0, [leading_from]),
                api: api_value.map(|count| Stat::new(count, Provenance::Github)),
                local: local_value.map(|count| Stat::new(count, Provenance::Local)),
            }
        })
        .collect();

    let total: u32 = rows.iter().map(|row| row.commit_contributions.value).sum();
    for row in &mut rows {
        let share = if total == 0 {
            0.0
        } else {
            f64::from(row.commit_contributions.value) / f64::from(total)
        };
        row.share = Stat::derived(share, [row.commit_contributions.provenance]);
    }

    rows.sort_by(|left, right| {
        right
            .commit_contributions
            .value
            .cmp(&left.commit_contributions.value)
            .then_with(|| left.repo.cmp(&right.repo))
    });
    rows
}

/// Repositories GitHub counts that no clone holds.
fn not_cloned(views: &YearViews, breakdown: Option<&CommitBreakdown>) -> Vec<String> {
    let breakdown = match breakdown {
        Some(breakdown) => breakdown,
        None => return Vec::new(),
    };
    let mut known: BTreeSet<&str> = BTreeSet::new();
    for view in views.days.values() {
        for comparison in &view.local.repos {
            known.insert(comparison.repo.name_with_owner.as_str());
        }
    }
    let mut missing: BTreeSet<String> = BTreeSet::new();
    for row in &breakdown.days {
        if row.commit_count > 0 && !known.contains(row.repo.name_with_owner.as_str()) {
            missing.insert(row.repo.name_with_owner.clone());
        }
    }
    missing.into_iter().collect()
}

// ---------------------------------------------------------------------------
// Small conversions
// ---------------------------------------------------------------------------

fn stamp(at: &DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::Secs, true)
}

fn role_str(role: Role) -> &'static str {
    match role {
        Role::Text { .. } => "text",
        Role::Background { .. } => "background",
        Role::Unplanned => "unplanned",
    }
}

fn level_status_of(view: &DayView) -> &'static str {
    if view.projected_count == 0 {
        return LevelStatus::Unknown.as_str();
    }
    if view.level.level() >= 4 {
        LevelStatus::Top.as_str()
    } else {
        LevelStatus::BelowTop {
            level: LevelValue::Projected {
                level: view.level.level(),
                model: String::new(),
                uncertain: false,
            },
        }
        .as_str()
    }
}

fn eligibility_of(eligibility: &Eligibility) -> (&'static str, Vec<&'static str>) {
    match eligibility {
        Eligibility::Eligible(relationship) => ("eligible", vec![relationship.as_str()]),
        Eligibility::Ineligible(reason) => ("ineligible", vec![*reason]),
        Eligibility::Uncertain(reasons) => ("uncertain", reasons.clone()),
    }
}

fn breakdown_report(breakdown: Option<&CommitBreakdown>) -> BreakdownReport {
    let windows = breakdown
        .map(|breakdown| {
            breakdown
                .windows
                .iter()
                .map(|window| WindowReport {
                    from: window.from,
                    to: window.to,
                    completeness: completeness_str(window.completeness),
                    audit: AuditReport {
                        aggregate_commits: window.audit.aggregate_commits,
                        aggregate_repos: window.audit.aggregate_repos,
                        restricted_contributions: window.audit.restricted_contributions,
                        has_restricted: window.audit.has_restricted,
                        enumerated_commits: window.audit.enumerated_commits,
                        enumerated_repos: window.audit.enumerated_repos,
                        limits_hit: window.audit.limits_hit.clone(),
                        reason: window.audit.reason.clone(),
                    },
                })
                .collect()
        })
        .unwrap_or_default();
    BreakdownReport { windows }
}

fn completeness_str(completeness: BreakdownCompleteness) -> &'static str {
    match completeness {
        BreakdownCompleteness::Complete => "complete",
        BreakdownCompleteness::Truncated => "truncated",
        BreakdownCompleteness::VisibilityLimited => "visibility_limited",
        BreakdownCompleteness::Mismatch => "mismatch",
        BreakdownCompleteness::Unknown => "unknown",
    }
}

fn local_scan_report(scan: Option<&ScanResult>) -> LocalScanReport {
    let repos = scan
        .map(|scan| {
            scan.repos
                .iter()
                .map(|repo| RepoScanReport {
                    repo: repo.repo.display.clone(),
                    completeness: repo.completeness.as_str(),
                    complete_from: match repo.completeness {
                        ScanCompleteness::Partial { complete_from, .. } => Some(complete_from),
                        _ => None,
                    },
                    errors: repo.errors.clone(),
                })
                .collect()
        })
        .unwrap_or_default();
    let complete = scan.is_some_and(|scan| {
        scan.repos
            .iter()
            .all(|repo| matches!(repo.completeness, ScanCompleteness::Complete))
            && scan.walk_errors.is_empty()
    });
    LocalScanReport {
        complete,
        repos,
        walk_errors: scan
            .map(|scan| scan.walk_errors.clone())
            .unwrap_or_default(),
    }
}

fn ignored_report(scan: Option<&ScanResult>) -> IgnoredReport {
    let email = scan
        .map(|scan| {
            scan.repos
                .iter()
                .filter(|repo| repo.ignored_email > 0)
                .map(|repo| IgnoredEmailReport {
                    repo: repo.repo.display.clone(),
                    count: repo.ignored_email,
                })
                .collect()
        })
        .unwrap_or_default();
    IgnoredReport { email }
}

fn grid_report(actual: Option<&ActualCalendar>, year: i32) -> GridReport {
    let first_of_year = NaiveDate::from_ymd_opt(year, 1, 1).unwrap_or_default();
    let offset = i64::from(first_of_year.weekday().num_days_from_sunday());
    let days = if first_of_year.leap_year() { 366 } else { 365 };
    let needed = usize::try_from((offset + days + 6) / 7).unwrap_or(53);

    if let Some(actual) = actual {
        if let Some(first) = actual.weeks.first().and_then(|week| week.first()) {
            // Rows mean weekdays (D10), so the column date must be a Sunday. For
            // a year that has already begun GitHub's first week starts on the
            // Sunday before 1 January and this changes nothing; for a year that
            // has not begun there are no days before 1 January, so the calendar
            // starts on 1 January whatever weekday that is — and taking that
            // date as the column origin put 2027-01-01 (a Friday) in the Sunday
            // row and drew the whole year two rows out of place.
            let lead = i64::from(first.weekday().num_days_from_sunday());
            return GridReport {
                // Never fewer columns than the year needs: a calendar that
                // begins mid-week is short by one week at the far end.
                columns: actual.weeks.len().max(needed),
                first_column_date: *first - chrono::Duration::days(lead),
                from_api: true,
            };
        }
    }

    let first_column_date = first_of_year - chrono::Duration::days(offset);
    GridReport {
        columns: needed,
        first_column_date,
        from_api: false,
    }
}

fn model_report(calibration: Option<&Calibration>) -> ModelReport {
    match calibration {
        Some(calibration) => ModelReport {
            name: calibration.model_name.clone(),
            historical_fit: calibration.historical_fit,
            holdout_fit: calibration.holdout_fit,
            n_train: calibration.n_train,
            n_holdout: calibration.n_holdout,
            n_historical: calibration.n_historical,
            estimate: true,
        },
        None => ModelReport {
            name: ActiveDayQuartiles::default().name(),
            historical_fit: None,
            holdout_fit: None,
            n_train: 0,
            n_holdout: 0,
            n_historical: 0,
            estimate: true,
        },
    }
}

fn summary_report(summary: &Summary) -> SummaryReport {
    // The met and short figures are counts over the plan, and each one is only
    // as good as the weakest input that decided it: GitHub's figures for a day
    // that has happened, the projection for one that has not.
    let counted = [Provenance::Meta, Provenance::Github, Provenance::Projection];

    SummaryReport {
        text_days_total: Stat::new(summary.text_days, Provenance::Meta),
        text_days_met: Stat::derived(summary.met, counted),
        text_days_short: Stat::derived(summary.short, counted),
        shortfall: Stat::derived(summary.shortfall, counted),
        stray_days: Stat::derived(
            summary.stray_days,
            [Provenance::Meta, Provenance::Github, Provenance::Local],
        ),
        latest_text_day_with_contributions: summary.latest_text_day,
        next_text_day_needing_contributions: summary.next_text_day,
    }
}

/// Serialises a document the way every consumer reads it: pretty, sorted, with a
/// final newline, so two runs of the same input are byte-identical.
pub fn to_json<T: Serialize>(document: &T) -> Result<String, serde_json::Error> {
    let mut text = serde_json::to_string_pretty(document)?;
    text.push('\n');
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::path::PathBuf;

    use crate::analysis::{self, Degraded};
    use crate::calendar::{ContributionDay, GhLevel};
    use crate::calibrate::{Calibration, Status};
    use crate::github::repos::{
        BreakdownAudit, BreakdownWindow, RepoDayCommits, RepoInfo, RepoRef,
    };
    use crate::local::discover::{Clone, Matched};
    use crate::local::scan::RepoScan;
    use crate::model::{CommitState, ProjectionInclude, Relationship, RepoId, RepoKey};
    use crate::redactor::Redactor;

    // A fixture whose every string is a distinctive identifier, so the leak
    // test can look for it and find nothing.
    const LOGIN: &str = "octo-secret-login";
    const OWNER: &str = "acme-secret-owner";
    const REPO: &str = "acme-secret-owner/secret-project-alpha";
    const REPO_URL: &str = "https://github.com/acme-secret-owner/secret-project-alpha";
    const CLONE_PATH: &str = "/very/secret/workspace/alpha";
    const AUTHOR: &str = "Ada Secretlovelace";
    const EMAIL: &str = "ada.secret@example-private.test";
    const SUBJECT: &str = "fix secret-handshake regression";
    const BRANCH: &str = "secret-feature-branch";

    const SALT: [u8; 16] = [
        0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef, 0xfe, 0xdc, 0xba, 0x98, 0x76, 0x54, 0x32,
        0x10,
    ];

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).expect("a date")
    }

    fn today() -> NaiveDate {
        date(2027, 1, 5)
    }

    fn generated_at() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2026-12-07T09:00:00Z")
            .expect("a timestamp")
            .to_utc()
    }

    fn plan() -> Plan {
        let mut days = BTreeMap::new();
        days.insert(date(2027, 1, 3), Role::Text { glyph: '#' });
        days.insert(date(2027, 1, 4), Role::Background { planned_level: 2 });
        days.insert(date(2027, 1, 10), Role::Text { glyph: '#' });
        Plan {
            year: 2027,
            days,
            target: 12,
        }
    }

    fn calendar() -> ActualCalendar {
        let mut days = BTreeMap::new();
        let mut weeks = Vec::new();
        let first = date(2026, 12, 27); // the Sunday before 1 January 2027
        for column in 0..53 {
            let mut week = Vec::new();
            for row in 0..7 {
                let day = first + chrono::Duration::days(column * 7 + row);
                week.push(day);
                let (count, level, color) = match day {
                    d if d == date(2027, 1, 3) => (11, GhLevel::ThirdQuartile, "#40c463"),
                    d if d == date(2027, 1, 4) => (5, GhLevel::SecondQuartile, "#9be9a8"),
                    _ => (0, GhLevel::None, "#ebedf0"),
                };
                days.insert(
                    day,
                    ContributionDay {
                        date: day,
                        weekday: u8::try_from(row).unwrap_or(0),
                        count,
                        level,
                        color: color.to_string(),
                    },
                );
            }
            weeks.push(week);
        }

        ActualCalendar {
            viewer: crate::github::Viewer {
                login: LOGIN.to_string(),
                node_id: "node-1".to_string(),
                organizations: None,
            },
            from: date(2027, 1, 1),
            to: date(2027, 12, 31),
            weeks,
            days,
            total: 16,
            fetched_at: DateTime::parse_from_rfc3339("2026-12-07T08:30:00Z")
                .expect("a timestamp")
                .to_utc(),
            stale: false,
            scopes: Vec::new(),
        }
    }

    fn repo_key() -> RepoKey {
        RepoKey::parse(REPO).expect("a key")
    }

    fn repo_id() -> RepoId {
        RepoId {
            path: PathBuf::from(CLONE_PATH),
            display: "alpha".to_string(),
            key: Some(repo_key()),
        }
    }

    fn commit(sha: &str, day: NaiveDate, state: CommitState, future: bool) -> CommitRecord {
        let stamp = chrono::DateTime::parse_from_rfc3339(&format!(
            "{}T10:15:00+05:30",
            day.format("%Y-%m-%d")
        ))
        .expect("a timestamp");
        CommitRecord {
            repo: repo_id(),
            sha: sha.to_string(),
            is_merge: false,
            author_name: AUTHOR.to_string(),
            author_email: EMAIL.to_string(),
            authored_at: stamp,
            committed_at: stamp,
            subject: SUBJECT.to_string(),
            source_ref: BRANCH.to_string(),
            state,
            eligibility: Eligibility::Eligible(Relationship::Owner),
            future,
        }
    }

    fn scan() -> ScanResult {
        ScanResult {
            commits: vec![
                commit(
                    "a".repeat(40).as_str(),
                    date(2027, 1, 3),
                    CommitState::OnRemoteDefaultBranch,
                    false,
                ),
                commit(
                    "b".repeat(40).as_str(),
                    date(2027, 1, 4),
                    CommitState::Unpushed,
                    false,
                ),
                commit(
                    "c".repeat(40).as_str(),
                    date(2027, 1, 20),
                    CommitState::Unpushed,
                    true,
                ),
            ],
            repos: vec![RepoScan {
                repo: repo_id(),
                completeness: ScanCompleteness::Complete,
                errors: Vec::new(),
                duration: std::time::Duration::ZERO,
                ignored_email: 2,
                ignored_merge: 0,
            }],
            walk_errors: Vec::new(),
            duration: std::time::Duration::ZERO,
        }
    }

    fn breakdown() -> CommitBreakdown {
        CommitBreakdown {
            days: vec![
                RepoDayCommits {
                    repo: RepoRef {
                        name_with_owner: REPO.to_string(),
                        url: REPO_URL.to_string(),
                        is_private: false,
                        is_fork: false,
                    },
                    date: date(2027, 1, 3),
                    commit_count: 3,
                },
                RepoDayCommits {
                    repo: RepoRef {
                        name_with_owner: REPO.to_string(),
                        url: REPO_URL.to_string(),
                        is_private: false,
                        is_fork: false,
                    },
                    date: date(2027, 1, 4),
                    commit_count: 1,
                },
            ],
            windows: vec![BreakdownWindow {
                from: date(2027, 1, 1),
                to: date(2027, 12, 31),
                completeness: BreakdownCompleteness::Complete,
                audit: BreakdownAudit {
                    aggregate_commits: Some(4),
                    aggregate_repos: Some(1),
                    restricted_contributions: Some(0),
                    has_restricted: Some(false),
                    enumerated_commits: 4,
                    enumerated_repos: 1,
                    limits_hit: Vec::new(),
                    reason: "every contribution was enumerated".to_string(),
                },
            }],
            notes: Vec::new(),
        }
    }

    fn matched() -> Vec<Matched> {
        vec![Matched {
            clone: Clone {
                path: PathBuf::from(CLONE_PATH),
                remote: Some(("origin".to_string(), REPO_URL.to_string())),
                key: Some(repo_key()),
            },
            repo: Some(RepoInfo {
                repo: RepoRef {
                    name_with_owner: REPO.to_string(),
                    url: REPO_URL.to_string(),
                    is_private: false,
                    is_fork: false,
                },
                owner: OWNER.to_string(),
                default_branch: Some("main".to_string()),
                viewer_permission: None,
                parent: None,
            }),
            pages_site: false,
        }]
    }

    fn calibration() -> Calibration {
        let mut calibration = Calibration::unavailable(10, Status::Ok);
        calibration.historical_fit = Some(0.91);
        calibration.holdout_fit = Some(0.84);
        calibration.n_train = 6;
        calibration.n_holdout = 4;
        calibration.n_historical = 10;
        calibration
    }

    fn views_of(plan: &Plan) -> YearViews {
        let model = ActiveDayQuartiles::default();
        let emails = vec![EMAIL.to_string()];
        let scan = scan();
        let matched = matched();
        crate::project::build_views(&crate::project::Inputs {
            plan,
            calendar: Some(&calendar()),
            breakdown: Some(&breakdown()),
            scan: &scan,
            matched: &matched,
            today: today(),
            include: ProjectionInclude::default(),
            source: Source::Both,
            allow_local_fallback: false,
            model: &model,
            emails: &emails,
        })
        .expect("views")
    }

    fn analysis_of(plan: &Plan, views: &YearViews) -> Analysis {
        let calibration = calibration();
        let include = ProjectionInclude::default();
        analysis::analyse(&analysis::Inputs {
            views,
            plan,
            today: today(),
            calibration: Some(&calibration),
            min_fit: 0.7,
            contrast_warn_level: 3,
            degraded: Degraded::default(),
            token_issue: None,
            not_cloned: 0,
            ignored_email: 2,
            actual_unavailable: false,
            include,
            budgets: &[],
            plan_header: None,
        })
    }

    struct Fixture {
        plan: Plan,
        views: YearViews,
        analysis: Analysis,
        actual: ActualCalendar,
        breakdown: CommitBreakdown,
        scan: ScanResult,
        calibration: Calibration,
    }

    fn fixture() -> Fixture {
        let plan = plan();
        let views = views_of(&plan);
        let analysis = analysis_of(&plan, &views);
        Fixture {
            plan,
            views,
            analysis,
            actual: calendar(),
            breakdown: breakdown(),
            scan: scan(),
            calibration: calibration(),
        }
    }

    impl Fixture {
        fn inputs(&self) -> Inputs<'_> {
            Inputs {
                views: &self.views,
                plan: &self.plan,
                analysis: &self.analysis,
                actual: Some(&self.actual),
                breakdown: Some(&self.breakdown),
                scan: Some(&self.scan),
                calibration: Some(&self.calibration),
                source: Source::Both,
                generated_at: generated_at(),
            }
        }

        fn year(&self) -> YearReport {
            YearReport::build(&self.inputs())
        }

        fn day(&self) -> DayDetail {
            let reconciliation = crate::reconcile::reconcile(&self.views, today());
            let view = self
                .views
                .days
                .get(&date(2027, 1, 3))
                .expect("the third of January");
            DayDetail::build(view, Some(&self.breakdown), None, &reconciliation)
        }

        /// The same day, with a per-type itemisation (M7.3).
        fn day_with_types(&self, types: &crate::github::types::TypeBreakdown) -> DayDetail {
            let reconciliation = crate::reconcile::reconcile(&self.views, today());
            let view = self
                .views
                .days
                .get(&date(2027, 1, 3))
                .expect("the third of January");
            DayDetail::build(view, Some(&self.breakdown), Some(types), &reconciliation)
        }

        fn reconciliation(&self) -> Reconciliation {
            Reconciliation::build(&crate::reconcile::reconcile(&self.views, today()))
        }
    }

    fn golden_path(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("golden")
            .join(name)
    }

    /// A type-rich itemisation for the third of January (M7.3).
    ///
    /// Two issues, a pull request, three reviews and a created repository on the
    /// day — seven against a `not_itemised` of eight, so the remainder is one —
    /// plus a pull request on another day, which the day's own detail must not
    /// pick up.
    fn types_fixture() -> crate::github::types::TypeBreakdown {
        use crate::github::repos::BreakdownCompleteness;
        use crate::github::types::{ContributionType, TypeBreakdown, TypeContribution, TypeWindow};

        let alpha = "acme-secret-owner/secret-project-alpha";
        let contribution =
            |date: NaiveDate, kind, repo: &str, title: &str, url: &str| TypeContribution {
                date,
                kind,
                repo: repo.to_string(),
                title: title.to_string(),
                url: url.to_string(),
            };
        TypeBreakdown {
            contributions: vec![
                contribution(
                    date(2027, 1, 3),
                    ContributionType::Issue,
                    alpha,
                    "Flaky level model on tied days",
                    "https://github.com/acme-secret-owner/secret-project-alpha/issues/12",
                ),
                contribution(
                    date(2027, 1, 3),
                    ContributionType::Issue,
                    alpha,
                    "Document the noon-UTC rule",
                    "https://github.com/acme-secret-owner/secret-project-alpha/issues/13",
                ),
                contribution(
                    date(2027, 1, 3),
                    ContributionType::PullRequest,
                    alpha,
                    "Optional per-type detail",
                    "https://github.com/acme-secret-owner/secret-project-alpha/pull/14",
                ),
                contribution(
                    date(2027, 1, 3),
                    ContributionType::Review,
                    alpha,
                    "Review of #14",
                    "https://github.com/acme-secret-owner/secret-project-alpha/pull/14#pullrequestreview-1",
                ),
                contribution(
                    date(2027, 1, 3),
                    ContributionType::Review,
                    alpha,
                    "Review of #14",
                    "https://github.com/acme-secret-owner/secret-project-alpha/pull/14#pullrequestreview-2",
                ),
                contribution(
                    date(2027, 1, 3),
                    ContributionType::Review,
                    alpha,
                    "Review of #13",
                    "https://github.com/acme-secret-owner/secret-project-alpha/pull/13#pullrequestreview-3",
                ),
                contribution(
                    date(2027, 1, 3),
                    ContributionType::Repository,
                    "acme-secret-owner/secret-project-beta",
                    "secret-project-beta",
                    "https://github.com/acme-secret-owner/secret-project-beta",
                ),
                contribution(
                    date(2027, 1, 10),
                    ContributionType::PullRequest,
                    alpha,
                    "Budget annotations",
                    "https://github.com/acme-secret-owner/secret-project-alpha/pull/15",
                ),
            ],
            windows: vec![TypeWindow {
                from: date(2027, 1, 1),
                to: date(2027, 1, 31),
                totals: [2, 2, 3, 1],
                enumerated: [2, 2, 3, 1],
                completeness: [BreakdownCompleteness::Complete; 4],
                restricted: 0,
                has_restricted: false,
                limits: Vec::new(),
            }],
            notes: Vec::new(),
        }
    }

    /// Compares a document with its golden, writing the golden when asked.
    fn assert_golden(name: &str, document: &str) {
        let path = golden_path(name);
        if std::env::var_os("UPDATE_GOLDEN").is_some() {
            std::fs::create_dir_all(path.parent().expect("a parent")).expect("a directory");
            std::fs::write(&path, document).expect("a golden");
            return;
        }
        let golden = std::fs::read_to_string(&path).unwrap_or_else(|error| {
            panic!(
                "{} is missing ({error}); run with UPDATE_GOLDEN=1 to write it",
                path.display()
            )
        });
        assert_eq!(golden, document, "{} changed", path.display());
    }

    #[test]
    fn the_year_report_matches_its_golden() {
        let fixture = fixture();
        let json = to_json(&fixture.year()).expect("json");
        assert_golden("year_report.json", &json);
    }

    #[test]
    fn the_day_detail_matches_its_golden() {
        let fixture = fixture();
        let json = to_json(&fixture.day()).expect("json");
        assert_golden("day_detail.json", &json);
    }

    #[test]
    fn the_day_detail_with_types_matches_its_golden() {
        let fixture = fixture();
        let json = to_json(&fixture.day_with_types(&types_fixture())).expect("json");
        assert_golden("day_detail_by_type.json", &json);
    }

    #[test]
    fn a_day_without_an_itemisation_omits_the_key() {
        // The drawer reads the absence as "nothing to say", so the field must
        // not appear at all rather than appear as null (M7.3).
        let json = to_json(&fixture().day()).expect("json");
        assert!(
            !json.contains("by_type"),
            "a commit-only run must not carry an empty type breakdown"
        );
    }

    #[test]
    fn the_itemisation_counts_each_type_and_leaves_the_rest_unattributed() {
        let fixture = fixture();
        let detail = fixture.day_with_types(&types_fixture());
        let by_type = detail.by_type.as_ref().expect("a type breakdown");

        let counts: Vec<u32> = by_type.counts.iter().map(|row| row.count).collect();
        assert_eq!(
            counts,
            vec![2, 1, 3, 1],
            "issues, pulls, reviews, repositories"
        );
        assert!(
            by_type
                .counts
                .iter()
                .all(|row| row.completeness == "complete"),
            "every type was enumerated in full"
        );

        // Seven itemised against a `not_itemised` of eight.
        assert_eq!(detail.not_itemised, Some(8));
        assert_eq!(by_type.unattributed, Some(1));

        // Only the day's own contributions, never the tenth's.
        assert_eq!(by_type.items.len(), 7);
        assert!(by_type.items.iter().all(|item| item.kind != "repository"
            || item.repo == "acme-secret-owner/secret-project-beta"));
        assert!(
            by_type
                .items
                .iter()
                .all(|item| !item.title.contains("Budget annotations")),
            "a contribution from another day leaked into this one"
        );
    }

    #[test]
    fn an_incomplete_type_shows_a_floor_and_refuses_a_remainder() {
        use crate::github::repos::BreakdownCompleteness;

        let mut types = types_fixture();
        types.windows[0].completeness[1] = BreakdownCompleteness::Truncated;
        let detail = fixture().day_with_types(&types);
        let by_type = detail.by_type.as_ref().expect("a type breakdown");

        assert_eq!(by_type.counts[1].completeness, "truncated");
        assert_eq!(by_type.counts[1].count, 1, "the floor is still shown");
        assert_eq!(
            by_type.unattributed, None,
            "a truncated type cannot support a remainder"
        );
    }

    #[test]
    fn an_over_count_prints_no_remainder_rather_than_a_negative_one() {
        use crate::github::types::{ContributionType, TypeContribution};

        let mut types = types_fixture();
        for _ in 0..20 {
            types.contributions.push(TypeContribution {
                date: date(2027, 1, 3),
                kind: ContributionType::Review,
                repo: "acme-secret-owner/secret-project-alpha".to_string(),
                title: "Review of #14".to_string(),
                url: "https://github.com/acme-secret-owner/secret-project-alpha/pull/14"
                    .to_string(),
            });
        }
        // The window still reports itself complete, so the remainder is refused
        // by the arithmetic alone: 27 itemised against a `not_itemised` of 8 is
        // an over-count, and the only honest answer is no answer.
        let detail = fixture().day_with_types(&types);
        let by_type = detail.by_type.as_ref().expect("a type breakdown");

        assert_eq!(by_type.unattributed, None);
        assert_eq!(
            by_type.counts[2].count, 23,
            "the itemised count is what it is"
        );
    }

    #[test]
    fn the_reconciliation_matches_its_golden() {
        let fixture = fixture();
        let json = to_json(&fixture.reconciliation()).expect("json");
        assert_golden("reconciliation.json", &json);
    }

    #[test]
    fn a_second_run_is_byte_identical() {
        let first = fixture();
        let second = fixture();

        assert_eq!(
            to_json(&first.year()).expect("json"),
            to_json(&second.year()).expect("json")
        );
        assert_eq!(
            to_json(&first.day()).expect("json"),
            to_json(&second.day()).expect("json")
        );
        assert_eq!(
            to_json(&first.reconciliation()).expect("json"),
            to_json(&second.reconciliation()).expect("json")
        );
    }

    #[test]
    fn a_text_day_below_the_target_is_short_and_missing() {
        let fixture = fixture();
        let report = fixture.year();
        let day = report
            .days
            .iter()
            .find(|day| day.date == date(2027, 1, 3))
            .expect("the third");

        // 11 against a target of 12, on a day that has gone.
        assert_eq!(day.target_status, Some("missing"));
        // GitHub said THIRD_QUARTILE, so the level is below the top.
        assert_eq!(day.level_status, "below_top");
        assert_eq!(day.actual.as_ref().map(|actual| actual.count), Some(11));
    }

    #[test]
    fn the_summary_counts_the_shortfall() {
        let report = fixture().year();

        assert_eq!(report.summary.text_days_total.value, 2);
        assert_eq!(report.summary.text_days_short.value, 2);
        // 1 missing on the third, 12 on the tenth.
        assert_eq!(report.summary.shortfall.value, 13);
        assert_eq!(report.summary.shortfall.provenance, Provenance::Projection);
    }

    #[test]
    fn the_grid_starts_on_a_sunday_even_when_the_year_has_not_begun() {
        // A year that has not started has no days before 1 January, so GitHub's
        // calendar begins on 1 January whatever weekday that is. Rows mean
        // weekdays (D10), so the column origin still has to be a Sunday — with
        // the raw first date, 2027-01-01 (a Friday) sat in the Sunday row and the
        // whole year was drawn two rows out of place.
        let mut calendar = calendar();
        let unstarted: Vec<Vec<NaiveDate>> = calendar
            .weeks
            .iter()
            .map(|week| {
                week.iter()
                    .copied()
                    .filter(|day| *day >= date(2027, 1, 1))
                    .collect()
            })
            .filter(|week: &Vec<NaiveDate>| !week.is_empty())
            .collect();
        assert_eq!(
            unstarted[0][0],
            date(2027, 1, 1),
            "the first week starts on 1 January"
        );
        calendar.weeks = unstarted;

        let grid = grid_report(Some(&calendar), 2027);

        assert_eq!(grid.first_column_date, date(2026, 12, 27));
        assert!(grid.from_api);
        // 1 January is a Friday: five days after the Sunday that starts its week.
        assert_eq!(grid.columns, 53);
    }

    #[test]
    fn a_started_year_keeps_the_first_week_github_returned() {
        let calendar = calendar();
        let grid = grid_report(Some(&calendar), 2027);

        // The calendar already begins on a Sunday, so nothing moves.
        assert_eq!(grid.first_column_date, date(2026, 12, 27));
        assert_eq!(grid.columns, 53);
    }

    #[test]
    fn without_a_calendar_the_grid_is_laid_out_from_the_year() {
        let grid = grid_report(None, 2027);

        assert_eq!(grid.first_column_date, date(2026, 12, 27));
        assert_eq!(grid.columns, 53);
        assert!(!grid.from_api);
    }

    #[test]
    fn the_distribution_is_commit_only_and_names_its_layer() {
        let fixture = fixture();
        let report = fixture.year();
        let entry = report
            .repos_on_text_days
            .iter()
            .find(|entry| entry.repo == REPO)
            .expect("the repository");

        assert_eq!(entry.commit_contributions.value, 3);
        assert_eq!(entry.commit_contributions.provenance, Provenance::Github);
        assert_eq!(entry.api.as_ref().map(|stat| stat.value), Some(3));
        assert_eq!(entry.local.as_ref().map(|stat| stat.value), Some(1));
        assert_eq!(entry.share.value, 1.0);
    }

    #[test]
    fn the_last_commit_of_a_day_is_the_latest_one_a_clone_holds() {
        let fixture = fixture();
        let detail = fixture.day();
        let last = detail.local.last_commit.expect("a last commit");

        assert_eq!(last.repo, "alpha");
        assert!(last.authored_at.starts_with("2027-01-03T10:15:00+05:30"));
    }

    #[test]
    fn a_day_without_a_clone_has_no_last_commit() {
        let fixture = fixture();
        let view = fixture
            .views
            .days
            .get(&date(2027, 1, 10))
            .expect("the tenth");
        let reconciliation = crate::reconcile::reconcile(&fixture.views, today());
        let detail = DayDetail::build(view, Some(&fixture.breakdown), None, &reconciliation);

        assert!(detail.local.last_commit.is_none());
        assert!(detail.repos_api.is_empty());
    }

    // -----------------------------------------------------------------------
    // The provenance contract (D15)
    // -----------------------------------------------------------------------

    mod provenance {
        use super::*;
        use crate::provenance::{check_contract, FIELD_PROVENANCE};

        fn documents() -> Vec<(&'static str, serde_json::Value)> {
            let fixture = fixture();
            vec![
                (
                    "year_report",
                    serde_json::to_value(fixture.year()).expect("json"),
                ),
                (
                    "day_detail",
                    serde_json::to_value(fixture.day()).expect("json"),
                ),
                (
                    "reconciliation",
                    serde_json::to_value(fixture.reconciliation()).expect("json"),
                ),
            ]
        }

        #[test]
        fn every_number_says_where_it_came_from() {
            for (name, document) in documents() {
                let contract = check_contract(&document);
                assert!(
                    contract.unclassified.is_empty(),
                    "{name} has numbers with no class: {:?}",
                    contract.unclassified
                );
            }
        }

        #[test]
        fn every_registry_entry_is_used_by_some_document() {
            let documents = documents();
            let contracts: Vec<_> = documents
                .iter()
                .map(|(_, document)| check_contract(document))
                .collect();

            // An entry that matches nothing in *any* document has outlived the
            // field it described.
            let unused: Vec<&&'static str> = FIELD_PROVENANCE
                .iter()
                .map(|(pattern, _)| pattern)
                .filter(|pattern| {
                    contracts
                        .iter()
                        .all(|contract| contract.dead_entries.contains(pattern))
                })
                .collect();

            assert!(
                unused.is_empty(),
                "registry entries matched nothing: {unused:?}"
            );
        }

        #[test]
        fn a_projection_inside_a_derived_value_makes_it_a_projection() {
            let stat = Stat::derived(3_u32, [Provenance::Github, Provenance::Projection]);

            assert_eq!(stat.provenance, Provenance::Projection);
        }
    }

    // -----------------------------------------------------------------------
    // Redaction (D24)
    // -----------------------------------------------------------------------

    mod redaction {
        use super::*;

        fn redacted_documents() -> Vec<(&'static str, String)> {
            let fixture = fixture();
            let inputs = fixture.inputs();
            let mut redactor = Redactor::new(SALT);
            redactor.learn_all(inputs.identifiers());

            let mut documents = Vec::new();
            let year = serde_json::to_value(fixture.year()).expect("json");
            let day = serde_json::to_value(fixture.day()).expect("json");
            let reconciliation = serde_json::to_value(fixture.reconciliation()).expect("json");
            for (name, mut document) in [
                ("year_report", year),
                ("day_detail", day),
                ("reconciliation", reconciliation),
            ] {
                redactor.redact_json(&mut document);
                documents.push((name, serde_json::to_string(&document).expect("json")));
            }
            documents
        }

        /// Everything the redactor must be able to remove, whether or not this
        /// particular fixture prints it.
        fn registered() -> Vec<&'static str> {
            vec![
                LOGIN, OWNER, REPO, REPO_URL, CLONE_PATH, AUTHOR, EMAIL, SUBJECT, BRANCH,
            ]
        }

        /// The identifiers these three documents actually contain. Asserting
        /// presence for a string the report never prints would prove nothing.
        fn visible() -> Vec<&'static str> {
            vec![LOGIN, REPO, SUBJECT, BRANCH, "alpha"]
        }

        #[test]
        fn no_identifier_survives_in_a_redacted_document() {
            for (name, document) in redacted_documents() {
                let lowered = document.to_lowercase();
                for identifier in registered() {
                    assert!(
                        !lowered.contains(&identifier.to_lowercase()),
                        "{name} still contains `{identifier}`"
                    );
                }
            }
        }

        #[test]
        fn the_unredacted_document_does_contain_them() {
            // Without this, the leak test could pass by testing nothing. The
            // three documents are taken together: a commit subject only appears
            // in the day detail, a login only in the year report.
            let fixture = fixture();
            let mut document = serde_json::to_string(&fixture.year()).expect("json");
            document.push_str(&serde_json::to_string(&fixture.day()).expect("json"));
            document.push_str(&serde_json::to_string(&fixture.reconciliation()).expect("json"));
            let lowered = document.to_lowercase();

            for identifier in visible() {
                assert!(
                    lowered.contains(&identifier.to_lowercase()),
                    "the fixture no longer contains `{identifier}`"
                );
            }
        }

        #[test]
        fn a_pseudonym_is_stable_and_salted() {
            let mut first = Redactor::new(SALT);
            first.learn(REPO);
            let mut second = Redactor::new([0_u8; 16]);
            second.learn(REPO);

            assert_eq!(first.redact(REPO), first.redact(REPO));
            assert_ne!(first.redact(REPO), second.redact(REPO));
        }

        #[test]
        fn a_path_separator_variant_is_redacted_too() {
            let mut redactor = Redactor::new(SALT);
            redactor.learn("C:/workspace/alpha");

            let redacted = redactor.redact(r"C:/workspace/alpha");

            assert!(!redacted.to_lowercase().contains("workspace"));
        }

        #[test]
        fn an_error_message_is_redacted_too() {
            let mut redactor = Redactor::new(SALT);
            redactor.learn(REPO);
            redactor.learn(CLONE_PATH);

            let message = format!("cannot read the clone of {REPO} at {CLONE_PATH}");

            let redacted = redactor.redact(&message);
            assert!(!redacted.to_lowercase().contains("secret-project"));
            assert!(!redacted.to_lowercase().contains("workspace"));
            assert!(redacted.starts_with("cannot read the clone of "));
        }

        #[test]
        fn a_url_encoded_variant_is_redacted_too() {
            let mut redactor = Redactor::new(SALT);
            redactor.learn("acme/secret repo");

            let redacted = redactor.redact("https://example.test/acme%2Fsecret%20repo");

            assert!(!redacted.to_lowercase().contains("secret"));
        }
    }
}
