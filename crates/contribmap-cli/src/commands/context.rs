//! The shared pipeline behind the reporting commands (M4.1–M4.3).
//!
//! Every command that needs more than one layer builds the same thing: fetch
//! what GitHub says, scan what the clones hold, turn both into day views, and
//! analyse them. Doing that once here keeps the commands from drifting apart —
//! `status`, `day` and `reconcile` must never disagree about the same year.
//!
//! Two rules from the rest of the tool are enforced at this seam:
//!
//! * **A layer is only touched if the source asks for it.** `--source local`
//!   resolves no token and makes no request; `--source github` walks no disk.
//! * **An absent layer is absent, not empty.** With no calendar there are no
//!   actual figures, and the projection says it is commit-only (D16).

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Duration;

use chrono::{DateTime, Datelike, NaiveDate, Utc};
use contribmap_core::analysis::{self, Analysis, Degraded};
use contribmap_core::calendar::ActualCalendar;
use contribmap_core::calibrate::{self, Calibration};
use contribmap_core::config::{self, Include, Model, Source};
use contribmap_core::github::auth::{self, Secret, Token};
use contribmap_core::github::cache::{cached_query, ApiCache, CacheOptions, Key};
use contribmap_core::github::client::VIEWER_QUERY;
use contribmap_core::github::repos::{self, CommitBreakdown, RepoList};
use contribmap_core::github::{calendar, Client, GithubError, Viewer};
use contribmap_core::levels::{ActiveDayQuartiles, LevelModel, QuartersOfMax};
use contribmap_core::local::cache::ScanCache;
use contribmap_core::local::discover::Clone;
use contribmap_core::local::discover::{self, DiscoveryCache, Matching};
use contribmap_core::local::git::runner::GitRunner;
use contribmap_core::local::scan::{self, ScanRequest, ScanResult};
use contribmap_core::model::{ProjectionInclude, RepoKey};
use contribmap_core::plan::{self, Budget, Plan};
use contribmap_core::project::{self, YearViews};
use contribmap_core::reconcile::{self, Reconciliation};
use contribmap_core::redactor::Redactor;
use contribmap_core::report::{Inputs, YearReport};
use serde_json::json;

use crate::args::Global;
use crate::Failure;

/// The query-set version of the identity document, as in `calendar`.
const QUERY_SET: u32 = 1;

/// Everything a reporting command needs, built once.
pub struct Run {
    /// The effective configuration.
    pub config: config::Config,
    /// The plan year.
    pub year: i32,
    /// The plan.
    pub plan: Plan,
    /// What every text day still needs.
    pub budgets: Vec<Budget>,
    /// GitHub's calendar, when the source includes it.
    pub actual: Option<ActualCalendar>,
    /// The API's per-repository breakdown, when the source includes it.
    pub breakdown: Option<CommitBreakdown>,
    /// The local scan; empty for `--source github`.
    pub scan: ScanResult,
    /// How clones matched GitHub, when the walk ran.
    pub matching: Option<Matching>,
    /// The day views.
    pub views: YearViews,
    /// What analysis concluded.
    pub analysis: Analysis,
    /// The like-for-like comparison.
    pub reconciliation: Reconciliation,
    /// The calibration behind the projections, when there is a calendar.
    pub calibration: Option<Calibration>,
    /// When GitHub's figures were fetched.
    pub fetched_at: Option<DateTime<Utc>>,
    /// The redactor, when the run asked for one (D24).
    redactor: Option<Redactor>,
}

impl Run {
    /// Builds every layer the configuration asks for.
    ///
    /// # Errors
    ///
    /// [`Failure`] from the plan, GitHub, or the projection.
    pub fn build(
        global: &Global,
        loaded: &config::Loaded,
        today: NaiveDate,
    ) -> Result<Self, Failure> {
        Self::build_with(global, loaded, today, false)
    }

    /// Builds the pipeline, optionally fetching in every clone first (D3).
    ///
    /// # Errors
    ///
    /// As [`Run::build`].
    pub fn build_with(
        global: &Global,
        loaded: &config::Loaded,
        today: NaiveDate,
        fetch: bool,
    ) -> Result<Self, Failure> {
        let config = loaded.config.clone();
        let year = config.resolved_year(today);
        let (plan, plan_header) = load_plan(&config, year)?;

        let needs_github = config.source != Source::Local;
        let needs_local = config.source != Source::Github;

        let mut actual = None;
        let mut breakdown = None;
        let mut repos = None;
        let mut viewer = None;
        let mut fetched_at = None;

        if needs_github {
            let Token { secret, kind, .. } =
                auth::resolve_from_process(config.github.token_source).map_err(Failure::Github)?;
            let now = Utc::now();
            let cache = open_api_cache(&secret, global);
            let client = Client::new(
                secret,
                Duration::from_secs(config.github.request_timeout_secs),
            );
            let ttl = ttl_for(year, now, &config.github);
            let options = CacheOptions {
                cache: cache.as_ref(),
                now,
                refresh: global.refresh,
                ttl,
                scopes: &[],
            };

            let (identity, scopes) = fetch_identity(&client, &options, kind)?;
            viewer = Some(identity);
            let options = CacheOptions {
                scopes: &scopes,
                ..options
            };

            let (calendar, _freshness) =
                calendar::fetch_cached(&client, year, options).map_err(Failure::Github)?;
            fetched_at = Some(calendar.fetched_at);
            actual = Some(calendar);

            let from = NaiveDate::from_ymd_opt(year, 1, 1).unwrap_or_default();
            let to = NaiveDate::from_ymd_opt(year, 12, 31).unwrap_or_default();
            let (fetched, _freshness) =
                repos::breakdown_cached(&client, from, to, options).map_err(Failure::Github)?;
            breakdown = Some(fetched);
            repos = Some(repos::list(&client).map_err(Failure::Github)?);
        }

        let runner =
            GitRunner::default().with_timeout(Duration::from_secs(config.local.git_timeout_secs));
        let mut matching = None;
        let scan_result = if needs_local {
            let request = discover::Request {
                roots: config.local.roots.clone(),
                max_depth: config.local.max_depth,
                exclude_globs: config.local.exclude_globs.clone(),
                explicit: config
                    .local
                    .repo
                    .iter()
                    .map(|entry| entry.path.clone())
                    .collect(),
            };
            let walk = discover::walk(&request);
            let clones = discover::read_clones(&walk.paths, &runner);
            let contributing = contributing_repos(breakdown.as_ref());
            let found = discover::match_clones(&clones, repos.as_ref(), contributing.as_ref());

            let scan_cache = open_scan_cache(global);
            let forks = owned_forks(repos.as_ref(), viewer.as_ref());
            let issues = BTreeSet::new();
            let login = viewer
                .as_ref()
                .map(|viewer| viewer.login.clone())
                .or_else(|| config.github.login.clone())
                .unwrap_or_default();
            let organizations = viewer
                .as_ref()
                .and_then(|viewer| viewer.organizations.clone());

            let scanned = scan::scan(
                &ScanRequest {
                    clones: &found.matched,
                    emails: &config.local.emails,
                    count_merge_commits: config.local.count_merge_commits,
                    extra_branches: &config.local.extra_projection_branches,
                    jobs: global.jobs.or(config.local.jobs),
                    viewer_login: &login,
                    organizations: organizations.as_deref(),
                    user_owned_forks: &forks,
                    issue_pr_repos: &issues,
                    today,
                    fetch,
                    timeout: Duration::from_secs(config.local.git_timeout_secs),
                    walk_errors: &walk.errors,
                    cache: scan_cache.as_ref(),
                },
                &runner,
                None,
            );
            matching = Some(found);
            scanned
        } else {
            ScanResult::default()
        };

        let calibration = actual
            .as_ref()
            .map(|calendar| calibrate::calibrate(calendar, config.target_contributions, today));
        let model = model_for(&config, &calibration);
        let include = include_terms(&config);

        let matched = matching
            .as_ref()
            .map(|found| found.matched.as_slice())
            .unwrap_or(&[]);

        let views = project::build_views(&project::Inputs {
            plan: &plan,
            calendar: actual.as_ref(),
            breakdown: breakdown.as_ref(),
            scan: &scan_result,
            matched,
            today,
            include,
            source: config.source,
            model: model.as_ref(),
            emails: &config.local.emails,
        })
        .map_err(|error| Failure::Degraded(error.to_string()))?;

        let budgets = budgets_of(&plan, &views);

        let not_cloned = matching.as_ref().map_or(0, |found| found.not_cloned.len());
        let ignored_email = scan_result
            .repos
            .iter()
            .map(|repo| repo.ignored_email)
            .sum();
        let degraded = degraded_of(&actual, &scan_result, &breakdown);
        let analysis = analysis::analyse(&analysis::Inputs {
            views: &views,
            plan: &plan,
            today,
            calibration: calibration.as_ref(),
            min_fit: config.projection.min_fit,
            contrast_warn_level: config.contrast_warn_level,
            degraded,
            token_issue: None,
            not_cloned,
            ignored_email,
            actual_unavailable: views.actual_unavailable,
            include,
            budgets: &budgets,
            plan_header,
        });
        let reconciliation = reconcile::reconcile(&views, today);

        let mut run = Run {
            config,
            year,
            plan,
            budgets,
            actual,
            breakdown,
            scan: scan_result,
            matching,
            views,
            analysis,
            reconciliation,
            calibration,
            fetched_at,
            redactor: None,
        };

        if run.config.redact {
            run.redactor = Some(build_redactor(&run));
        }

        Ok(run)
    }

    /// A string as it should be printed: redacted when the run asked for it.
    #[must_use]
    pub fn show(&self, text: &str) -> String {
        match &self.redactor {
            Some(redactor) => redactor.redact(text),
            None => text.to_string(),
        }
    }

    /// A JSON document with every registered identifier replaced.
    #[must_use]
    pub fn redacted_json(&self, value: &serde_json::Value) -> serde_json::Value {
        match &self.redactor {
            Some(redactor) => {
                let mut copy = value.clone();
                redactor.redact_json(&mut copy);
                copy
            }
            None => value.clone(),
        }
    }

    /// The report inputs, for the JSON contract.
    #[must_use]
    pub fn inputs(&self) -> Inputs<'_> {
        Inputs {
            views: &self.views,
            plan: &self.plan,
            analysis: &self.analysis,
            actual: self.actual.as_ref(),
            breakdown: self.breakdown.as_ref(),
            scan: Some(&self.scan),
            calibration: self.calibration.as_ref(),
            source: self.config.source,
            generated_at: self.fetched_at.unwrap_or_else(Utc::now),
        }
    }

    /// The year report.
    #[must_use]
    pub fn report(&self) -> YearReport {
        YearReport::build(&self.inputs())
    }

    /// The day view for a date.
    #[must_use]
    pub fn view(&self, date: NaiveDate) -> Option<&project::DayView> {
        self.views.days.get(&date)
    }
}

fn load_plan(config: &config::Config, year: i32) -> Result<(Plan, Option<String>), Failure> {
    match &config.plan {
        Some(path) => {
            let plan = plan::load(path, year, config.target_contributions)
                .map_err(|error| Failure::Plan(error.to_string()))?;
            let header = std::fs::read_to_string(path)
                .ok()
                .and_then(|text| plan::header_claim(&text))
                .and_then(|claim| header_mismatch(&plan, claim));
            Ok((plan, header))
        }
        None => Ok((
            Plan {
                year,
                days: std::collections::BTreeMap::new(),
                target: config.target_contributions,
            },
            None,
        )),
    }
}

/// What the header claims that the plan contradicts, if anything.
fn header_mismatch(plan: &Plan, claim: plan::HeaderClaim) -> Option<String> {
    let mut problems = Vec::new();

    if claim.days != plan.days.len() {
        problems.push(format!(
            "it says {} days, the file lists {}",
            claim.days,
            plan.days.len()
        ));
    }
    if claim.per_day != plan.target {
        problems.push(format!(
            "it says {} commits each, the configuration wants {}",
            claim.per_day, plan.target
        ));
    }
    if let Some(total) = claim.total {
        let expected = u32::try_from(claim.days)
            .unwrap_or(u32::MAX)
            .saturating_mul(claim.per_day);
        if total != expected {
            problems.push(format!(
                "it says {total} in total, {expected} is what its own figures give"
            ));
        }
    }

    (!problems.is_empty()).then(|| problems.join("; "))
}

/// A model instance for the configured choice.
fn model_for(config: &config::Config, calibration: &Option<Calibration>) -> Box<dyn LevelModel> {
    match config.projection.model {
        Model::ActiveDayQuartiles => Box::new(ActiveDayQuartiles::default()),
        Model::QuartersOfMax => Box::new(QuartersOfMax {
            target: calibration
                .as_ref()
                .map_or(config.target_contributions, |_| config.target_contributions),
        }),
    }
}

/// Which local-only terms the projection includes (D9).
fn include_terms(config: &config::Config) -> ProjectionInclude {
    ProjectionInclude {
        unpushed: config.projection.include.contains(&Include::Unpushed),
        pending: config.projection.include.contains(&Include::Pending),
        unreflected_future: config
            .projection
            .include
            .contains(&Include::UnreflectedFuture),
        merges: config.local.count_merge_commits,
    }
}

/// Which inputs are degraded, for the warnings that depend on them (D13).
fn degraded_of(
    actual: &Option<ActualCalendar>,
    scan: &ScanResult,
    breakdown: &Option<CommitBreakdown>,
) -> Degraded {
    let stale = actual.as_ref().is_some_and(|calendar| calendar.stale);
    let local_incomplete = scan
        .repos
        .iter()
        .any(|repo| !matches!(repo.completeness, scan::ScanCompleteness::Complete))
        || !scan.walk_errors.is_empty();
    let breakdown_incomplete = breakdown.as_ref().is_some_and(|breakdown| {
        breakdown
            .windows
            .iter()
            .any(|window| !matches!(window.completeness, repos::BreakdownCompleteness::Complete))
    });

    Degraded {
        stale,
        local_incomplete,
        breakdown_incomplete,
    }
}

/// The repositories that contributed in the year, for the "not cloned" list.
fn contributing_repos(breakdown: Option<&CommitBreakdown>) -> Option<BTreeSet<RepoKey>> {
    let breakdown = breakdown?;
    let mut keys = BTreeSet::new();
    for row in &breakdown.days {
        if row.commit_count > 0 {
            if let Some(key) = RepoKey::parse(&row.repo.name_with_owner) {
                keys.insert(key);
            }
        }
    }
    Some(keys)
}

/// Repositories the viewer owns that are forks (D4 evidence).
fn owned_forks(repos: Option<&RepoList>, viewer: Option<&Viewer>) -> BTreeSet<RepoKey> {
    let (Some(repos), Some(viewer)) = (repos, viewer) else {
        return BTreeSet::new();
    };
    repos
        .repos
        .iter()
        .filter(|info| info.repo.is_fork && info.owner == viewer.login)
        .filter_map(|info| RepoKey::parse(&info.repo.name_with_owner))
        .collect()
}

/// Fetches who the token belongs to, and the scopes it carries.
fn fetch_identity(
    client: &Client,
    options: &CacheOptions<'_>,
    kind: contribmap_core::github::TokenKind,
) -> Result<(Viewer, Vec<String>), Failure> {
    let answer = cached_query(
        client,
        options.cache,
        &Key {
            name: "identity".to_string(),
            document: VIEWER_QUERY,
            variables: json!({}),
            query_set: QUERY_SET,
            kind,
            scopes: None,
        },
        options.ttl,
        options.now,
        options.refresh,
    )
    .map_err(Failure::Github)?;

    let viewer = answer
        .data
        .get("viewer")
        .ok_or(Failure::Github(GithubError::SchemaMismatch {
            field: "viewer",
        }))?;
    let login = viewer
        .get("login")
        .and_then(serde_json::Value::as_str)
        .ok_or(Failure::Github(GithubError::SchemaMismatch {
            field: "login",
        }))?
        .to_string();

    Ok((
        Viewer {
            login,
            node_id: viewer
                .get("id")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_string(),
            organizations: None,
        },
        answer.scopes.clone(),
    ))
}

/// The API cache lifetime for a year (D17a).
fn ttl_for(year: i32, now: DateTime<Utc>, settings: &config::GithubConfig) -> Duration {
    if year < now.date_naive().year() {
        Duration::from_secs(settings.past_year_ttl_hours * 3_600)
    } else {
        Duration::from_secs(settings.api_cache_ttl_minutes * 60)
    }
}

/// Opens the API cache, or returns `None` when it cannot be used or was turned
/// off. A cache that cannot be opened is not a reason to fail a read-only run.
pub fn open_api_cache(secret: &Secret, global: &Global) -> Option<ApiCache> {
    if global.no_cache {
        return None;
    }
    let root = cache_root()?;
    ApiCache::open(root, secret).ok()
}

/// Opens the local scan cache, unless the run asked for none.
pub fn open_scan_cache(global: &Global) -> Option<ScanCache> {
    if global.no_cache {
        return None;
    }
    cache_root().map(ScanCache::open)
}

/// Where the caches live: `CONTRIBMAP_CACHE_DIR`, or the OS cache directory.
#[must_use]
pub fn cache_root() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("CONTRIBMAP_CACHE_DIR") {
        return Some(PathBuf::from(dir));
    }
    directories::ProjectDirs::from("", "", "contribmap").map(|dirs| dirs.cache_dir().to_path_buf())
}

/// Truncates a subject for a table cell.
#[must_use]
pub fn clip(text: &str, width: usize) -> String {
    if text.chars().count() <= width {
        return text.to_string();
    }
    let mut out: String = text.chars().take(width.saturating_sub(1)).collect();
    out.push('…');
    out
}

/// What the discovery walk found, and whether it was cached.
pub struct Walked {
    /// The clones.
    pub clones: Vec<Clone>,
    /// Directories looked at.
    pub visited: usize,
    /// Bare repositories passed over.
    pub bare: usize,
    /// Directories that could not be read.
    pub errors: Vec<String>,
    /// How long it took.
    pub duration: Duration,
    /// Whether the answer came from the cache.
    pub from_cache: bool,
}

/// Walks the configured roots, reusing the cached result when it still holds.
///
/// The cache is keyed by the roots, depth and exclusions, and re-validated
/// against the disk: a clone that moved or lost its remote invalidates it
/// rather than being reported as still present (D17c).
pub fn walked(
    global: &Global,
    config: &config::Config,
    rediscover: bool,
) -> Result<Walked, Failure> {
    let request = discover::Request {
        roots: config.local.roots.clone(),
        max_depth: config.local.max_depth,
        exclude_globs: config.local.exclude_globs.clone(),
        explicit: config
            .local
            .repo
            .iter()
            .map(|entry| entry.path.clone())
            .collect(),
    };
    let signature = discover::signature(&request);
    let runner =
        GitRunner::default().with_timeout(Duration::from_secs(config.local.git_timeout_secs));

    if !rediscover && !global.no_cache {
        if let Some(cache) = load_discovery() {
            if cache.matches(&signature) {
                if let Some(clones) = cache.revalidate(&runner) {
                    let visited = clones.len();
                    return Ok(Walked {
                        clones,
                        visited,
                        bare: 0,
                        errors: Vec::new(),
                        duration: Duration::ZERO,
                        from_cache: true,
                    });
                }
            }
        }
    }

    let walk = discover::walk(&request);
    let clones = discover::read_clones(&walk.paths, &runner);
    if !global.no_cache {
        let cache = DiscoveryCache::from_clones(signature, &clones);
        store_discovery(&cache);
    }

    Ok(Walked {
        clones,
        visited: walk.visited,
        bare: walk.bare,
        errors: walk.errors,
        duration: walk.duration,
        from_cache: false,
    })
}

fn discovery_path() -> Option<PathBuf> {
    cache_root().map(|root| root.join("discovery").join("cache.json"))
}

fn load_discovery() -> Option<DiscoveryCache> {
    let path = discovery_path()?;
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

fn store_discovery(cache: &DiscoveryCache) {
    let Some(path) = discovery_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(text) = serde_json::to_string(cache) {
        let _ = std::fs::write(path, text);
    }
}

/// Builds the redactor from every identifier the report would print (D24).
///
/// The salt lives beside the caches so pseudonyms stay stable between runs and
/// differ between machines; without one the run still redacts, just less stably.
fn build_redactor(run: &Run) -> Redactor {
    simple_redactor(run.inputs().identifiers())
}

/// A redactor carrying `terms`, with the install's salt.
#[must_use]
pub fn simple_redactor(terms: impl IntoIterator<Item = String>) -> Redactor {
    let mut redactor = cache_root()
        .map(|root| root.join("redaction.salt"))
        .and_then(|path| Redactor::install(&path).ok())
        .unwrap_or_else(|| Redactor::new([0_u8; 16]));
    redactor.learn_all(terms);
    redactor
}

/// The budget for every text day of the plan.
fn budgets_of(plan: &Plan, views: &YearViews) -> Vec<Budget> {
    views
        .days
        .iter()
        .filter(|(date, _)| plan.role(**date).is_text())
        .map(|(date, view)| Budget {
            date: *date,
            glyph: plan.role(*date).glyph(),
            target: plan.target,
            actual: view.actual.as_ref().map(|actual| actual.count),
            unpushed: view.local.unpushed,
            pending: view.local.pending,
        })
        .collect()
}
