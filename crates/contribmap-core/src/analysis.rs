//! Statuses, shortfall and warnings (D13, D23, M3.5).
//!
//! This is the layer that turns day views into something a person can act on: is
//! this text day met, and if not, how many contributions is it short? Is its level
//! at the top? Is that stray day on an unplanned date a problem?
//!
//! Two rules run through everything:
//!
//! * **A degraded answer is `unknown`, never a pass.** A status that depends on
//!   stale data or an incomplete scan says so, and `check` treats it as
//!   unreliable rather than successful (D23).
//! * **Every warning records what it depends on**, so a report can say *why* it is
//!   not certain instead of hedging in prose.

use std::collections::BTreeMap;

use chrono::NaiveDate;

use crate::calibrate::Calibration;
use crate::model::{LevelValue, ProjectionInclude};
use crate::plan::{Budget, Plan, Role};
use crate::project::YearViews;

/// Whether a text day has what it should.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetStatus {
    /// At the target.
    Met,
    /// Above it.
    Overshoot {
        /// How many above.
        over: u32,
    },
    /// Below it, with days still to come.
    Short {
        /// How many are still needed.
        needed: u32,
    },
    /// Below it, and the day has gone.
    Missing {
        /// How many were missing.
        needed: u32,
    },
}

impl TargetStatus {
    /// The status as it appears in a report.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            TargetStatus::Met => "met",
            TargetStatus::Overshoot { .. } => "overshoot",
            TargetStatus::Short { .. } => "short",
            TargetStatus::Missing { .. } => "missing",
        }
    }

    /// Whether the day is satisfied.
    #[must_use]
    pub fn is_met(self) -> bool {
        matches!(self, TargetStatus::Met | TargetStatus::Overshoot { .. })
    }
}

/// Whether a day's level is the top one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LevelStatus {
    /// The top level.
    Top,
    /// Below it, with the level that was reached.
    BelowTop {
        /// The level, and where it came from.
        level: LevelValue,
    },
    /// Nothing is known about the day's level.
    Unknown,
}

impl LevelStatus {
    /// The status as it appears in a report.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            LevelStatus::Top => "top",
            LevelStatus::BelowTop { .. } => "below_top",
            LevelStatus::Unknown => "unknown",
        }
    }
}

/// What a day is, and how it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DayStatus {
    /// A text day.
    Text {
        /// Whether it has its target.
        target: TargetStatus,
        /// Whether its level is the top one.
        level: LevelStatus,
    },
    /// A background day sitting where the plan wanted it.
    BackgroundOk,
    /// A background day at another level.
    BackgroundMismatch {
        /// The level the plan asked for.
        planned: u8,
        /// The level the day reached.
        reached: u8,
    },
    /// An unplanned day with activity.
    Stray,
    /// An unplanned day with nothing.
    Quiet,
}

impl DayStatus {
    /// The status as it appears in a report.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            DayStatus::Text { .. } => "text",
            DayStatus::BackgroundOk => "background_ok",
            DayStatus::BackgroundMismatch { .. } => "background_mismatch",
            DayStatus::Stray => "stray",
            DayStatus::Quiet => "quiet",
        }
    }
}

/// How much a warning matters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    /// Something is wrong; `check` fails.
    Critical,
    /// Something deserves attention; `check` still passes.
    Warning,
    /// Worth knowing.
    Info,
}

impl Severity {
    /// The severity as it appears in a report.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Critical => "critical",
            Severity::Warning => "warning",
            Severity::Info => "info",
        }
    }
}

/// What a warning's answer rests on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Depends {
    /// GitHub's own figures.
    Actual,
    /// The scan.
    Local,
    /// The model.
    Projection,
}

impl Depends {
    /// The dependency as it appears in a report.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Depends::Actual => "actual",
            Depends::Local => "local",
            Depends::Projection => "projection",
        }
    }
}

/// One thing the report wants to say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warning {
    /// A stable identifier, used by tests and by `check`.
    pub id: &'static str,
    /// How much it matters.
    pub severity: Severity,
    /// The day it is about, when it is about one.
    pub date: Option<NaiveDate>,
    /// What it says.
    pub message: String,
    /// What it rests on.
    pub depends_on: Vec<Depends>,
    /// Whether the data it rests on is stale.
    pub stale: bool,
    /// Whether the scan behind it is incomplete.
    pub local_incomplete: bool,
    /// Whether the breakdown behind it is incomplete.
    pub breakdown_incomplete: bool,
}

impl Warning {
    fn new(id: &'static str, severity: Severity, message: impl Into<String>) -> Self {
        Warning {
            id,
            severity,
            date: None,
            message: message.into(),
            depends_on: Vec::new(),
            stale: false,
            local_incomplete: false,
            breakdown_incomplete: false,
        }
    }

    fn on(mut self, depends: Depends) -> Self {
        self.depends_on.push(depends);
        self
    }

    fn degraded(mut self, inputs: &Degraded) -> Self {
        self.stale = inputs.stale;
        self.local_incomplete = inputs.local_incomplete;
        self.breakdown_incomplete = inputs.breakdown_incomplete;
        self
    }

    /// Whether the answer behind this warning can be trusted.
    #[must_use]
    pub fn is_reliable(&self) -> bool {
        !(self.stale || self.local_incomplete || self.breakdown_incomplete)
    }
}

/// The degraded states that make an answer unreliable.
#[derive(Debug, Clone, Copy, Default)]
pub struct Degraded {
    /// GitHub's data came from a cache past its lifetime.
    pub stale: bool,
    /// The scan could not read everything.
    pub local_incomplete: bool,
    /// The breakdown is not `Complete` for some window.
    pub breakdown_incomplete: bool,
}

/// What the year looks like in one line per figure.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Summary {
    /// How many text days the plan has.
    pub text_days: usize,
    /// How many are met.
    pub met: usize,
    /// How many are short or missing.
    pub short: usize,
    /// How many contributions the short days need between them.
    pub shortfall: u32,
    /// How many unplanned days have activity.
    pub stray_days: usize,
    /// The most recent text day that has contributions.
    pub latest_text_day: Option<NaiveDate>,
    /// The first text day, past or future, still owed contributions.
    ///
    /// Past days are included on purpose: a commit can be dated backwards, so an
    /// unfinished day stays actionable and must not be hidden by a forward-only
    /// search.
    pub next_text_day: Option<NaiveDate>,
}

/// Everything analysis produced.
#[derive(Debug, Clone, Default)]
pub struct Analysis {
    /// One status per date of the plan year.
    pub days: BTreeMap<NaiveDate, DayStatus>,
    /// Everything worth saying.
    pub warnings: Vec<Warning>,
    /// The one-line figures.
    pub summary: Summary,
}

impl Analysis {
    /// The warnings at or above a severity.
    pub fn at_least(&self, severity: Severity) -> impl Iterator<Item = &Warning> {
        // `Severity` derives its ordering from the declaration order, so
        // `Critical` is the *smallest*: "at least this severe" is `<=`, not
        // `>=`. Comparing the other way made every warning critical.
        self.warnings
            .iter()
            .filter(move |warning| warning.severity <= severity)
    }

    /// Whether anything critical was found.
    #[must_use]
    pub fn has_critical(&self) -> bool {
        self.at_least(Severity::Critical).next().is_some()
    }

    /// Whether any warning rests on degraded input.
    #[must_use]
    pub fn any_unreliable(&self) -> bool {
        self.warnings.iter().any(|warning| !warning.is_reliable())
    }
}

/// Everything analysis needs.
pub struct Inputs<'a> {
    /// The day views.
    pub views: &'a YearViews,
    /// The plan.
    pub plan: &'a Plan,
    /// The day the run is for.
    pub today: NaiveDate,
    /// The calibration behind the projections, when there is one.
    pub calibration: Option<&'a Calibration>,
    /// The fit a projection must reach to be trusted.
    pub min_fit: f64,
    /// The level at which a stray or background day is a contrast problem.
    pub contrast_warn_level: u8,
    /// What is degraded about the inputs.
    pub degraded: Degraded,
    /// A token problem worth reporting, if any.
    pub token_issue: Option<String>,
    /// How many contributing repositories have no clone.
    pub not_cloned: usize,
    /// How many commits were ignored for their address.
    pub ignored_email: usize,
    /// Whether the actual layer was expected but missing.
    pub actual_unavailable: bool,
    /// Which local-only terms were included.
    pub include: ProjectionInclude,
    /// The budget for every text day, when one could be computed.
    pub budgets: &'a [Budget],
    /// What the plan file's header claims that the plan contradicts.
    pub plan_header: Option<String>,
}

/// Works out every status and every warning.
#[must_use]
pub fn analyse(inputs: &Inputs<'_>) -> Analysis {
    let mut days = BTreeMap::new();
    let mut summary = Summary::default();
    let mut warnings = Vec::new();

    for (date, view) in &inputs.views.days {
        let status = status_of(inputs, *date, view.projected_count, &view.level);
        if let DayStatus::Text { target, .. } = &status {
            summary.text_days += 1;
            match target {
                TargetStatus::Met | TargetStatus::Overshoot { .. } => summary.met += 1,
                TargetStatus::Short { needed } | TargetStatus::Missing { needed } => {
                    summary.short += 1;
                    summary.shortfall = summary.shortfall.saturating_add(*needed);
                }
            }
        }
        if status == DayStatus::Stray {
            summary.stray_days += 1;
        }
        days.insert(*date, status);
    }

    summary.latest_text_day = inputs
        .views
        .days
        .iter()
        .filter(|(date, view)| {
            **date <= inputs.today && inputs.plan.role(**date).is_text() && view.projected_count > 0
        })
        .map(|(date, _)| *date)
        .next_back();
    // No `date > today` here. Backdating is how a missed day is filled, so the
    // first day still owed commits is the one to act on whether it has passed or
    // not; a forward-only search hid every backlog.
    summary.next_text_day = inputs
        .views
        .days
        .iter()
        .filter(|(date, view)| {
            inputs.plan.role(**date).is_text() && view.projected_count < inputs.plan.target
        })
        .map(|(date, _)| *date)
        .next();

    warnings.extend(text_warnings(inputs, &days));
    warnings.extend(global_warnings(inputs));

    // A day whose *certain* count already exceeds the target will overflow on
    // the next push, and a push cannot be undone (D26). This is the one finding
    // with an irreversible consequence, so it is critical rather than advisory.
    for budget in inputs.budgets {
        let Some(certain) = budget.certain() else {
            continue;
        };
        if certain <= budget.target {
            continue;
        }
        let over = certain - budget.target;
        warnings.push(Warning {
            date: Some(budget.date),
            ..Warning::new(
                "budget_exceeded",
                Severity::Critical,
                format!(
                    "{date} would count {certain} contributions against a target of \
                     {target} ({over} over)",
                    date = budget.date,
                    target = budget.target
                ),
            )
        });
    }

    // The target lives in the configuration and in the file's prose; nothing
    // else compares them, and only the configuration is read.
    if let Some(mismatch) = &inputs.plan_header {
        warnings.push(Warning::new(
            "plan_header_mismatch",
            Severity::Warning,
            format!("the plan file's header disagrees with the plan: {mismatch}"),
        ));
    }

    Analysis {
        days,
        warnings,
        summary,
    }
}

fn status_of(
    inputs: &Inputs<'_>,
    date: NaiveDate,
    projected: u32,
    level: &LevelValue,
) -> DayStatus {
    let target = inputs.plan.target;

    match inputs.plan.role(date) {
        Role::Text { .. } => {
            let target_status = if projected > target {
                TargetStatus::Overshoot {
                    over: projected - target,
                }
            } else if projected >= target {
                TargetStatus::Met
            } else if date > inputs.today {
                TargetStatus::Short {
                    needed: target - projected,
                }
            } else {
                TargetStatus::Missing {
                    needed: target - projected,
                }
            };

            let level_status = if projected == 0 {
                LevelStatus::Unknown
            } else if level.level() >= 4 {
                LevelStatus::Top
            } else {
                LevelStatus::BelowTop {
                    level: level.clone(),
                }
            };

            DayStatus::Text {
                target: target_status,
                level: level_status,
            }
        }
        Role::Background { planned_level } => {
            if level.level() == planned_level {
                DayStatus::BackgroundOk
            } else {
                DayStatus::BackgroundMismatch {
                    planned: planned_level,
                    reached: level.level(),
                }
            }
        }
        Role::Unplanned => {
            if projected > 0 {
                DayStatus::Stray
            } else {
                DayStatus::Quiet
            }
        }
    }
}

fn text_warnings(inputs: &Inputs<'_>, days: &BTreeMap<NaiveDate, DayStatus>) -> Vec<Warning> {
    let mut warnings = Vec::new();
    let target = inputs.plan.target;

    for (date, status) in days {
        let view = match inputs.views.days.get(date) {
            Some(view) => view,
            None => continue,
        };
        // Everything raised in this iteration is about this date.
        let before = warnings.len();

        match status {
            DayStatus::Text {
                target: target_status,
                level,
            } => {
                if let TargetStatus::Overshoot { over } = target_status {
                    warnings.push(
                        Warning::new(
                            "above_target",
                            Severity::Info,
                            format!(
                                "{date} has {} contributions, {over} above the target of {target}",
                                view.projected_count
                            ),
                        )
                        .on(if *date > inputs.today {
                            Depends::Projection
                        } else {
                            Depends::Actual
                        })
                        .degraded(&inputs.degraded),
                    );
                }

                // A text day that has happened, met its target, and still did not
                // reach the top level: the picture lost a pixel.
                if *date <= inputs.today && target_status.is_met() {
                    if let LevelStatus::BelowTop { level } = level {
                        if !level.is_projected() {
                            warnings.push(
                                Warning::new(
                                    "text_level_lost",
                                    Severity::Critical,
                                    format!(
                                        "{date} reached level {} rather than the top level",
                                        level.level()
                                    ),
                                )
                                .on(Depends::Actual)
                                .degraded(&inputs.degraded),
                            );
                        }
                    }
                }

                // A future text day that the projection does not take to the top,
                // whether or not it reaches the target: the picture is at risk
                // either way.
                if *date > inputs.today {
                    if let LevelStatus::BelowTop { .. } = level {
                        warnings.push(
                            Warning::new(
                                "text_level_at_risk",
                                Severity::Warning,
                                format!(
                                    "{date} is projected at level {} rather than the top level",
                                    view.level.level()
                                ),
                            )
                            .on(Depends::Projection)
                            .degraded(&inputs.degraded),
                        );
                    }
                }
            }
            DayStatus::Stray => {
                if view.level.level() >= inputs.contrast_warn_level {
                    warnings.push(
                        Warning::new(
                            "contrast",
                            Severity::Warning,
                            format!(
                                "{date} is not in the plan but reached level {}",
                                view.level.level()
                            ),
                        )
                        .on(if *date > inputs.today {
                            Depends::Projection
                        } else {
                            Depends::Actual
                        })
                        .degraded(&inputs.degraded),
                    );
                } else {
                    warnings.push(
                        Warning::new(
                            "stray",
                            Severity::Info,
                            format!("{date} is not in the plan but has activity"),
                        )
                        .on(Depends::Local)
                        .degraded(&inputs.degraded),
                    );
                }
            }
            DayStatus::BackgroundMismatch { planned, reached } => {
                warnings.push(
                    Warning::new(
                        "background_mismatch",
                        Severity::Warning,
                        format!("{date} is at level {reached}, and the plan wanted {planned}"),
                    )
                    .on(if *date > inputs.today {
                        Depends::Projection
                    } else {
                        Depends::Actual
                    })
                    .degraded(&inputs.degraded),
                );
            }
            _ => {}
        }

        // A past day where the clone has more than GitHub counted.
        if *date <= inputs.today {
            let surplus = view
                .local
                .repos
                .iter()
                .filter(|repo| repo.raw_delta.is_some_and(|delta| delta > 0))
                .count();
            if surplus > 0 {
                warnings.push(
                    Warning::new(
                        "mismatch_past",
                        Severity::Warning,
                        format!(
                            "{date} has {surplus} repositories where the clone holds more commits than GitHub counted"
                        ),
                    )
                    .on(Depends::Local)
                    .on(Depends::Actual)
                    .degraded(&inputs.degraded),
                );
            }
        }

        if *date > inputs.today && view.local.future > 0 && inputs.include.unreflected_future {
            warnings.push(
                Warning::new(
                    "future_unreflected",
                    Severity::Info,
                    format!(
                        "{date} is in the future and has {} local commits GitHub has not counted",
                        view.local.future
                    ),
                )
                .on(Depends::Local)
                .degraded(&inputs.degraded),
            );
        }

        if view.uncertain_count > 0 {
            warnings.push(
                Warning::new(
                    "eligibility_uncertain",
                    Severity::Warning,
                    format!(
                        "{date} has {} commits whose eligibility is uncertain",
                        view.uncertain_count
                    ),
                )
                .on(Depends::Local)
                .degraded(&inputs.degraded),
            );
        }

        for warning in &mut warnings[before..] {
            if warning.date.is_none() {
                warning.date = Some(*date);
            }
        }
    }

    warnings
}

fn global_warnings(inputs: &Inputs<'_>) -> Vec<Warning> {
    let mut warnings = Vec::new();

    if inputs.degraded.stale {
        warnings.push(
            Warning::new(
                "stale_data",
                Severity::Warning,
                "GitHub could not be reached; the figures come from the cache",
            )
            .on(Depends::Actual)
            .degraded(&inputs.degraded),
        );
    }

    if inputs.actual_unavailable {
        warnings.push(
            Warning::new(
                "actual_unavailable",
                Severity::Warning,
                "the GitHub layer is unavailable; every projection is commit-only",
            )
            .on(Depends::Projection),
        );
    }

    if inputs.degraded.breakdown_incomplete {
        warnings.push(
            Warning::new(
                "breakdown_incomplete",
                Severity::Warning,
                "the per-repository breakdown is not complete, so the API's commit counts are unknown",
            )
            .on(Depends::Actual)
            .degraded(&inputs.degraded),
        );
    }

    if inputs.degraded.local_incomplete {
        warnings.push(
            Warning::new(
                "scan_incomplete",
                Severity::Warning,
                "the local scan could not read every repository, so local figures are lower bounds",
            )
            .on(Depends::Local)
            .degraded(&inputs.degraded),
        );
    }

    if inputs.not_cloned > 0 {
        warnings.push(
            Warning::new(
                "not_cloned",
                Severity::Info,
                format!(
                    "{} repositories with commit contributions have no clone",
                    inputs.not_cloned
                ),
            )
            .on(Depends::Actual),
        );
    }

    if inputs.ignored_email > 0 {
        warnings.push(
            Warning::new(
                "ignored_email",
                Severity::Warning,
                format!(
                    "{} commits were ignored because their address is not linked to the account",
                    inputs.ignored_email
                ),
            )
            .on(Depends::Local),
        );
    }

    if let Some(issue) = &inputs.token_issue {
        warnings.push(
            Warning::new("token_scope", Severity::Critical, issue.clone()).on(Depends::Actual),
        );
    }

    if let Some(calibration) = inputs.calibration {
        let historical = calibration.historical_fit.unwrap_or(1.0);
        let holdout = calibration.holdout_fit.unwrap_or(1.0);
        if historical < inputs.min_fit || holdout < inputs.min_fit {
            warnings.push(
                Warning::new(
                    "projection_unreliable",
                    Severity::Warning,
                    format!(
                        "the level model reproduces {:.0} % of past days, below the {:.0} % threshold",
                        historical.min(holdout) * 100.0,
                        inputs.min_fit * 100.0
                    ),
                )
                .on(Depends::Projection),
            );
        }

        if calibration.status != crate::calibrate::Status::Ok {
            warnings.push(
                Warning::new(
                    "insufficient_data",
                    Severity::Warning,
                    format!(
                        "calibration is {}: {} active days is not enough to trust a projection",
                        calibration.status.as_str(),
                        calibration.n_historical
                    ),
                )
                .on(Depends::Projection),
            );
        }
    }

    warnings
}

/// Whether the projected population is unlike the one calibration saw (D11).
///
/// Two things make it unlike: fewer than 40 calibration days, which cannot
/// describe a population at all, or a projected count above the highest one the
/// calibration ever saw.
#[must_use]
pub fn extrapolated(views: &YearViews, calibration: Option<&Calibration>) -> bool {
    let Some(calibration) = calibration else {
        return false;
    };
    if calibration.n_historical < 40 {
        return true;
    }
    views.observed_max > calibration.max_count
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::path::PathBuf;

    use crate::calendar::{ActualCalendar, ContributionDay, GhLevel};
    use crate::config::Source;
    use crate::github::repos::{BreakdownCompleteness, BreakdownWindow, CommitBreakdown};
    use crate::github::Viewer;
    use crate::levels::ActiveDayQuartiles;
    use crate::local::discover::{Clone, Matched};
    use crate::local::scan::{RepoScan, ScanCompleteness, ScanResult};
    use crate::model::{CommitRecord, CommitState, Eligibility, Relationship, RepoId, RepoKey};
    use crate::project::{build_views, Inputs as ProjectInputs};

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).expect("a date")
    }

    fn plan(days: &[(NaiveDate, Role)], target: u32) -> Plan {
        Plan {
            year: 2027,
            days: days.iter().copied().collect(),
            target,
        }
    }

    fn commit(state: CommitState, when: &str) -> CommitRecord {
        let stamp = chrono::DateTime::parse_from_rfc3339(when).expect("a timestamp");
        CommitRecord {
            repo: RepoId {
                path: PathBuf::from("/repos/one"),
                display: "one".to_string(),
                key: RepoKey::parse("me/one"),
            },
            sha: when.to_string(),
            is_merge: false,
            author_name: "Test".to_string(),
            author_email: "test@example.com".to_string(),
            authored_at: stamp,
            committed_at: stamp,
            subject: "a commit".to_string(),
            source_ref: "main".to_string(),
            state,
            eligibility: Eligibility::Eligible(Relationship::Owner),
            future: false,
        }
    }

    fn calendar(counts: &[(NaiveDate, u32, GhLevel)]) -> ActualCalendar {
        let mut days = BTreeMap::new();
        for offset in 0..365 {
            let day = date(2027, 1, 1) + chrono::Duration::days(offset);
            let found = counts.iter().find(|(date, _, _)| *date == day);
            days.insert(
                day,
                ContributionDay {
                    date: day,
                    weekday: 0,
                    count: found.map_or(0, |(_, count, _)| *count),
                    level: found.map_or(GhLevel::None, |(_, _, level)| *level),
                    color: "#ebedf0".to_string(),
                },
            );
        }
        ActualCalendar {
            viewer: Viewer {
                login: "me".to_string(),
                node_id: "1".to_string(),
                organizations: None,
            },
            from: date(2027, 1, 1),
            to: date(2027, 12, 31),
            weeks: Vec::new(),
            days,
            total: counts.iter().map(|(_, count, _)| count).sum(),
            fetched_at: chrono::DateTime::parse_from_rfc3339("2026-12-07T09:00:00Z")
                .expect("a timestamp")
                .to_utc(),
            stale: false,
            scopes: Vec::new(),
        }
    }

    fn empty_breakdown() -> CommitBreakdown {
        CommitBreakdown {
            days: Vec::new(),
            windows: vec![BreakdownWindow {
                from: date(2027, 1, 1),
                to: date(2027, 12, 31),
                completeness: BreakdownCompleteness::Complete,
                audit: Default::default(),
            }],
            notes: Vec::new(),
        }
    }

    fn views(
        plan: &Plan,
        calendar: &ActualCalendar,
        breakdown: &CommitBreakdown,
        commits: Vec<CommitRecord>,
        today: NaiveDate,
    ) -> YearViews {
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
            clone: Clone {
                path: PathBuf::from("/repos/one"),
                remote: None,
                key: RepoKey::parse("me/one"),
            },
            repo: Some(crate::github::repos::RepoInfo {
                repo: crate::github::repos::RepoRef {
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
        let emails = vec!["test@example.com".to_string()];
        let model = ActiveDayQuartiles::default();

        build_views(&ProjectInputs {
            plan,
            calendar: Some(calendar),
            breakdown: Some(breakdown),
            scan: &scan,
            matched: &matched,
            today,
            include: ProjectionInclude::default(),
            source: Source::Both,
            allow_local_fallback: false,
            model: &model,
            emails: &emails,
        })
        .expect("a projection")
    }

    fn inputs<'a>(views: &'a YearViews, plan: &'a Plan, today: NaiveDate) -> Inputs<'a> {
        Inputs {
            views,
            plan,
            today,
            calibration: None,
            min_fit: 0.9,
            contrast_warn_level: 3,
            degraded: Degraded::default(),
            token_issue: None,
            not_cloned: 0,
            ignored_email: 0,
            actual_unavailable: false,
            include: ProjectionInclude::default(),
            budgets: &[],
            plan_header: None,
        }
    }

    #[test]
    fn a_text_day_short_of_its_target_says_how_many_it_needs() {
        let day = date(2027, 3, 7);
        let plan = plan(&[(day, Role::Text { glyph: 'T' })], 12);
        let calendar = calendar(&[(day, 11, GhLevel::FourthQuartile)]);
        let views = views(
            &plan,
            &calendar,
            &empty_breakdown(),
            Vec::new(),
            date(2027, 1, 1),
        );

        let analysis = analyse(&inputs(&views, &plan, date(2027, 1, 1)));

        match &analysis.days[&day] {
            DayStatus::Text { target, level } => {
                assert_eq!(*target, TargetStatus::Short { needed: 1 });
                assert_eq!(*level, LevelStatus::Top);
            }
            other => panic!("expected a text day, got {other:?}"),
        }
        assert!(
            !analysis
                .warnings
                .iter()
                .any(|warning| warning.id == "text_level_lost"),
            "a day at the top level has not lost anything"
        );
    }

    #[test]
    fn a_past_text_day_below_the_top_level_loses_a_pixel() {
        let day = date(2027, 3, 7);
        let plan = plan(&[(day, Role::Text { glyph: 'T' })], 12);
        let calendar = calendar(&[(day, 12, GhLevel::SecondQuartile)]);
        let views = views(
            &plan,
            &calendar,
            &empty_breakdown(),
            Vec::new(),
            date(2027, 6, 1),
        );

        let analysis = analyse(&inputs(&views, &plan, date(2027, 6, 1)));

        let warning = analysis
            .warnings
            .iter()
            .find(|warning| warning.id == "text_level_lost")
            .expect("the lost level");
        assert_eq!(warning.severity, Severity::Critical);
        assert!(warning.is_reliable());
    }

    #[test]
    fn an_overshoot_is_reported_as_one() {
        let day = date(2027, 3, 7);
        let plan = plan(&[(day, Role::Text { glyph: 'T' })], 7);
        let calendar = calendar(&[(day, 12, GhLevel::FourthQuartile)]);
        let views = views(
            &plan,
            &calendar,
            &empty_breakdown(),
            Vec::new(),
            date(2027, 6, 1),
        );

        let analysis = analyse(&inputs(&views, &plan, date(2027, 6, 1)));

        match &analysis.days[&day] {
            DayStatus::Text { target, .. } => {
                assert_eq!(*target, TargetStatus::Overshoot { over: 5 });
            }
            other => panic!("expected a text day, got {other:?}"),
        }
        assert!(analysis
            .warnings
            .iter()
            .any(|warning| warning.id == "above_target"));
    }

    #[test]
    fn a_stray_day_at_the_contrast_level_warns() {
        let stray = date(2027, 3, 8);
        let text = date(2027, 3, 7);
        let plan = plan(&[(text, Role::Text { glyph: 'T' })], 12);
        let calendar = calendar(&[
            (text, 12, GhLevel::FourthQuartile),
            (stray, 9, GhLevel::ThirdQuartile),
        ]);
        let views = views(
            &plan,
            &calendar,
            &empty_breakdown(),
            Vec::new(),
            date(2027, 6, 1),
        );

        let analysis = analyse(&inputs(&views, &plan, date(2027, 6, 1)));

        assert_eq!(analysis.days[&stray], DayStatus::Stray);
        assert!(analysis
            .warnings
            .iter()
            .any(|warning| warning.id == "contrast" && warning.severity == Severity::Warning));
    }

    #[test]
    fn a_quiet_stray_day_is_only_info() {
        let stray = date(2027, 3, 8);
        let text = date(2027, 3, 7);
        let plan = plan(&[(text, Role::Text { glyph: 'T' })], 12);
        let calendar = calendar(&[
            (text, 12, GhLevel::FourthQuartile),
            (stray, 1, GhLevel::FirstQuartile),
        ]);
        let views = views(
            &plan,
            &calendar,
            &empty_breakdown(),
            Vec::new(),
            date(2027, 6, 1),
        );

        let analysis = analyse(&inputs(&views, &plan, date(2027, 6, 1)));

        assert!(analysis
            .warnings
            .iter()
            .any(|warning| warning.id == "stray" && warning.severity == Severity::Info));
        assert!(!analysis
            .warnings
            .iter()
            .any(|warning| warning.id == "contrast"));
    }

    #[test]
    fn stale_data_marks_the_warnings_that_rest_on_it() {
        let day = date(2027, 3, 7);
        let plan = plan(&[(day, Role::Text { glyph: 'T' })], 12);
        let calendar = calendar(&[(day, 12, GhLevel::SecondQuartile)]);
        let views = views(
            &plan,
            &calendar,
            &empty_breakdown(),
            Vec::new(),
            date(2027, 6, 1),
        );

        let mut with_stale = inputs(&views, &plan, date(2027, 6, 1));
        with_stale.degraded = Degraded {
            stale: true,
            ..Degraded::default()
        };
        let analysis = analyse(&with_stale);

        let lost = analysis
            .warnings
            .iter()
            .find(|warning| warning.id == "text_level_lost")
            .expect("the lost level");
        assert!(lost.stale);
        assert!(!lost.is_reliable(), "a stale answer is not a reliable one");
        assert!(analysis.any_unreliable());
    }

    #[test]
    fn an_incomplete_scan_marks_the_local_warnings() {
        let stray = date(2027, 3, 8);
        let text = date(2027, 3, 7);
        let plan = plan(&[(text, Role::Text { glyph: 'T' })], 12);
        let calendar = calendar(&[
            (text, 12, GhLevel::FourthQuartile),
            (stray, 9, GhLevel::ThirdQuartile),
        ]);
        let views = views(
            &plan,
            &calendar,
            &empty_breakdown(),
            Vec::new(),
            date(2027, 6, 1),
        );

        let mut incomplete = inputs(&views, &plan, date(2027, 6, 1));
        incomplete.degraded = Degraded {
            local_incomplete: true,
            ..Degraded::default()
        };
        let analysis = analyse(&incomplete);

        assert!(analysis
            .warnings
            .iter()
            .any(|warning| warning.id == "scan_incomplete"));
        let contrast = analysis
            .warnings
            .iter()
            .find(|warning| warning.id == "contrast")
            .expect("the contrast");
        assert!(contrast.local_incomplete);
    }

    #[test]
    fn the_summary_counts_what_matters() {
        let first = date(2027, 3, 7);
        let second = date(2027, 3, 14);
        let plan = plan(
            &[
                (first, Role::Text { glyph: 'T' }),
                (second, Role::Text { glyph: 'T' }),
            ],
            12,
        );
        let calendar = calendar(&[
            (first, 12, GhLevel::FourthQuartile),
            (second, 10, GhLevel::SecondQuartile),
        ]);
        let views = views(
            &plan,
            &calendar,
            &empty_breakdown(),
            Vec::new(),
            date(2027, 6, 1),
        );

        let analysis = analyse(&inputs(&views, &plan, date(2027, 6, 1)));

        assert_eq!(analysis.summary.text_days, 2);
        assert_eq!(analysis.summary.met, 1);
        assert_eq!(analysis.summary.short, 1);
        assert_eq!(analysis.summary.shortfall, 2);
        assert_eq!(
            analysis.summary.latest_text_day,
            Some(second),
            "the most recent text day with contributions"
        );
    }

    #[test]
    fn a_header_that_contradicts_the_plan_is_reported() {
        let day = date(2027, 3, 7);
        let plan = plan(&[(day, Role::Text { glyph: 'T' })], 12);
        let calendar = calendar(&[(day, 12, GhLevel::FourthQuartile)]);
        let views = views(
            &plan,
            &calendar,
            &empty_breakdown(),
            Vec::new(),
            date(2027, 6, 1),
        );

        let mut with_header = inputs(&views, &plan, date(2027, 6, 1));
        with_header.plan_header =
            Some("it says 10 commits each, the configuration wants 12".into());
        let analysis = analyse(&with_header);

        let warning = analysis
            .warnings
            .iter()
            .find(|warning| warning.id == "plan_header_mismatch")
            .expect("the mismatch");
        assert_eq!(warning.severity, Severity::Warning);
        assert!(warning.message.contains("10 commits each"));
        assert!(
            !analysis.has_critical(),
            "a bookkeeping mismatch is not a critical finding"
        );
    }

    #[test]
    fn a_day_that_would_overflow_on_the_next_push_is_critical() {
        let day = date(2027, 3, 7);
        let plan = plan(&[(day, Role::Text { glyph: 'T' })], 12);
        let calendar = calendar(&[(day, 12, GhLevel::FourthQuartile)]);
        let views = views(
            &plan,
            &calendar,
            &empty_breakdown(),
            Vec::new(),
            date(2027, 6, 1),
        );

        // Twelve counted and one more waiting on the default branch: the push
        // would make it thirteen, which no rewrite can undo.
        let budgets = vec![Budget {
            date: day,
            glyph: Some('T'),
            target: 12,
            actual: Some(12),
            unpushed: 1,
            pending: 0,
        }];
        let mut with_budget = inputs(&views, &plan, date(2027, 6, 1));
        with_budget.budgets = &budgets;
        let analysis = analyse(&with_budget);

        let warning = analysis
            .warnings
            .iter()
            .find(|warning| warning.id == "budget_exceeded")
            .expect("the overflow");
        assert_eq!(warning.severity, Severity::Critical);
        assert_eq!(warning.date, Some(day));
        assert!(analysis.has_critical());
    }

    #[test]
    fn commits_on_a_branch_alone_do_not_overflow_the_day() {
        // The same day, with the extra commit on a branch rather than ahead of
        // the remote: nothing will count it until it is merged, so the gate must
        // stay quiet rather than firing forever.
        let day = date(2027, 3, 7);
        let plan = plan(&[(day, Role::Text { glyph: 'T' })], 12);
        let calendar = calendar(&[(day, 12, GhLevel::FourthQuartile)]);
        let views = views(
            &plan,
            &calendar,
            &empty_breakdown(),
            Vec::new(),
            date(2027, 6, 1),
        );

        let budgets = vec![Budget {
            date: day,
            glyph: Some('T'),
            target: 12,
            actual: Some(12),
            unpushed: 0,
            pending: 7,
        }];
        let mut with_budget = inputs(&views, &plan, date(2027, 6, 1));
        with_budget.budgets = &budgets;
        let analysis = analyse(&with_budget);

        assert!(!analysis
            .warnings
            .iter()
            .any(|warning| warning.id == "budget_exceeded"));
        assert!(budgets[0].at_risk(), "but the day is still flagged at risk");
    }

    #[test]
    fn a_short_day_in_the_past_is_still_the_one_to_act_on() {
        // Backdating is how a missed day is filled, so the first day owed
        // commits must not be hidden because it has already passed.
        let past = date(2027, 3, 7);
        let future = date(2027, 3, 14);
        let plan = plan(
            &[
                (past, Role::Text { glyph: 'T' }),
                (future, Role::Text { glyph: 'T' }),
            ],
            12,
        );
        let calendar = calendar(&[
            (past, 8, GhLevel::SecondQuartile),
            (future, 0, GhLevel::None),
        ]);
        let views = views(
            &plan,
            &calendar,
            &empty_breakdown(),
            Vec::new(),
            date(2027, 3, 21),
        );

        let analysis = analyse(&inputs(&views, &plan, date(2027, 3, 21)));

        assert_eq!(
            analysis.summary.next_text_day,
            Some(past),
            "both days are short; the earlier one is the backlog"
        );
    }

    #[test]
    fn a_short_day_that_is_today_is_reported() {
        let today = date(2027, 3, 7);
        let plan = plan(&[(today, Role::Text { glyph: 'T' })], 12);
        let calendar = calendar(&[(today, 4, GhLevel::FirstQuartile)]);
        let views = views(&plan, &calendar, &empty_breakdown(), Vec::new(), today);

        let analysis = analyse(&inputs(&views, &plan, today));

        assert_eq!(analysis.summary.next_text_day, Some(today));
    }

    #[test]
    fn a_future_text_day_below_the_top_level_is_at_risk() {
        let day = date(2027, 3, 7);
        let plan = plan(&[(day, Role::Text { glyph: 'T' })], 12);
        let calendar = calendar(&[]);
        let commits = vec![
            commit(CommitState::OnRemoteDefaultBranch, "2027-03-07T09:00:00Z"),
            commit(CommitState::OnRemoteDefaultBranch, "2027-03-07T10:00:00Z"),
        ];
        let views = views(
            &plan,
            &calendar,
            &empty_breakdown(),
            commits,
            date(2027, 1, 1),
        );

        let analysis = analyse(&inputs(&views, &plan, date(2027, 1, 1)));

        assert!(analysis
            .warnings
            .iter()
            .any(|warning| warning.id == "text_level_at_risk"));
    }

    #[test]
    fn severities_order_critical_first() {
        assert!(Severity::Critical < Severity::Warning);
        assert!(Severity::Warning < Severity::Info);
    }

    #[test]
    fn an_info_warning_is_not_a_critical_finding() {
        // Regression: `at_least` compared with `>=`, and because `Critical` is
        // the smallest variant that returned every warning — so `has_critical`
        // was true whenever anything at all had been said.
        let analysis = Analysis {
            days: BTreeMap::new(),
            warnings: vec![Warning::new("stray", Severity::Info, "an info line")],
            summary: Summary::default(),
        };

        assert!(!analysis.has_critical());
        assert_eq!(analysis.at_least(Severity::Critical).count(), 0);
        assert_eq!(analysis.at_least(Severity::Info).count(), 1);
    }
}
