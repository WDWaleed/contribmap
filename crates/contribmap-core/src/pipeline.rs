//! The shared pipeline behind every reader of the data (M4.1, M5).
//!
//! The CLI and the local server must never disagree about the same year, so both
//! build their state here rather than each assembling the layers themselves.
//! Every command and every route reads one `Run`.
//!
//! Two rules from the rest of the tool are enforced at this seam:
//!
//! * **A layer is only touched if the source asks for it.** `Source::Local`
//!   resolves no token and makes no request; `Source::Github` walks no disk.
//! * **An absent layer is absent, not empty.** With no calendar there are no
//!   actual figures, and the projection says it is commit-only (D16).

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Duration;

use chrono::{DateTime, Datelike, NaiveDate, Utc};
use serde_json::json;

use crate::analysis::{self, Analysis, Degraded};
use crate::calendar::ActualCalendar;
use crate::calibrate::{self, Calibration};
use crate::config::{self, Include, Model, Source};
use crate::github::auth::{self, Secret, Token};
use crate::github::cache::{cached_query, ApiCache, CacheOptions, Key};
use crate::github::client::VIEWER_QUERY;
use crate::github::repos::{self, CommitBreakdown, RepoList};
use crate::github::types::{self, TypeBreakdown};
use crate::github::{calendar, Client, GithubError, TokenKind, Viewer};
use crate::levels::{ActiveDayQuartiles, LevelModel, QuartersOfMax};
use crate::local::cache::ScanCache;
use crate::local::discover::{self, Matching};
use crate::local::git::runner::GitRunner;
use crate::local::scan::{self, ScanRequest, ScanResult};
use crate::model::{ProjectionInclude, RepoKey};
use crate::plan::{self, Budget, Plan};
use crate::project::{self, YearViews};
use crate::reconcile::{self, Reconciliation};
use crate::redactor::Redactor;
use crate::report::{Inputs, YearReport};

/// The query-set version of the identity document, as in `calendar`.
const QUERY_SET: u32 = 1;

/// What a run is allowed to do, independent of how it was asked for.
#[derive(Debug, Clone, Copy, Default)]
pub struct Options {
    /// Ignore the cache lifetime and refetch from GitHub.
    pub refresh: bool,
    /// Use no cache at all.
    pub no_cache: bool,
    /// How many scans to run at once; the configuration's value when unset.
    pub jobs: Option<usize>,
    /// Run `git fetch --all --prune` in every clone first (D3).
    pub fetch: bool,
    /// Ignore the scan cache, so a rescan really scans.
    pub rescan: bool,
}

/// Why the pipeline could not produce a run.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The plan file could not be read or parsed.
    #[error("{0}")]
    Plan(String),
    /// GitHub could not be reached, or refused the token.
    #[error("{0}")]
    Github(#[from] GithubError),
    /// GitHub could not be reached and the configuration does not allow the
    /// local fallback (D16). Distinct from [`Error::Github`] only so a caller can
    /// add the instruction — what to do next — without having to guess why the
    /// run stopped. It carries the same exit code.
    #[error("{error}")]
    GithubUnavailable { error: GithubError },
    /// The run completed but cannot do its job (D23).
    #[error("{0}")]
    Degraded(String),
}

/// Everything a reporting command needs, built once.
pub struct Run {
    /// The effective configuration.
    pub config: config::Config,
    /// The plan year.
    pub year: i32,
    /// The plan.
    pub plan: Plan,
    /// What the plan file's header claims that the plan contradicts.
    pub plan_header: Option<String>,
    /// What every text day still needs.
    pub budgets: Vec<Budget>,
    /// GitHub's calendar, when the source includes it.
    pub actual: Option<ActualCalendar>,
    /// The API's per-repository breakdown, when the source includes it.
    pub breakdown: Option<CommitBreakdown>,
    /// The per-type itemisation, when the source includes it (M7.2).
    pub types: Option<TypeBreakdown>,
    /// The repositories GitHub knows, when the source includes it.
    pub repos: Option<RepoList>,
    /// Who the calendar belongs to, when it was fetched.
    pub viewer: Option<Viewer>,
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
    /// When this run was built.
    ///
    /// The report's `generated_at` describes the snapshot, not the moment
    /// somebody asked for it. It used to be `self.fetched_at.unwrap_or_else(Utc::now)`
    /// evaluated inside `inputs()`, so a run with no GitHub layer — every
    /// local-only run — stamped a fresh time on *every* call: two calls a second
    /// apart disagreed, which made the API's byte-for-byte contract with
    /// `export --json` a race that happened to pass on a fast machine. The
    /// timestamp is captured once, here, when the data is actually gathered.
    pub built_at: DateTime<Utc>,
    /// How many API documents this run needed, cached or fetched.
    pub api_requests: usize,
    /// The redactor, when the run asked for one (D24).
    redactor: Option<Redactor>,
}

/// What the GitHub half produced.
struct Layers {
    actual: Option<ActualCalendar>,
    breakdown: Option<CommitBreakdown>,
    /// The per-type itemisation (M7.2).
    types: Option<TypeBreakdown>,
    repos: Option<RepoList>,
    viewer: Option<Viewer>,
    fetched_at: Option<DateTime<Utc>>,
    api_requests: usize,
}

impl Layers {
    /// No GitHub figures at all — the state a degraded run keeps.
    fn empty() -> Self {
        Self {
            actual: None,
            breakdown: None,
            types: None,
            repos: None,
            viewer: None,
            fetched_at: None,
            api_requests: 0,
        }
    }

    /// The layers a run already holds, for a rebuild of the other half.
    fn of(run: &Run) -> Self {
        Self {
            actual: run.actual.clone(),
            breakdown: run.breakdown.clone(),
            types: run.types.clone(),
            repos: run.repos.clone(),
            viewer: run.viewer.clone(),
            fetched_at: run.fetched_at,
            api_requests: run.api_requests,
        }
    }
}

/// Fetches every layer the source asks for.
///
/// # Errors
///
/// [`Error::Github`] when a layer the source asks for cannot be fetched and the
/// configuration does not allow the local fallback (D16).
fn fetch_layers(config: &config::Config, year: i32, options: &Options) -> Result<Layers, Error> {
    if config.source == Source::Local {
        return Ok(Layers::empty());
    }
    match fetch_github(config, year, options) {
        Ok(layers) => Ok(layers),
        // D16: the fallback is opt-in, and it is only offered when there is a
        // local half to fall back to. `source = "github"` has none, so a failure
        // there is still the end of the run. Only a GitHub failure degrades —
        // a plan or projection error still propagates.
        Err(Error::Github(_))
            if config.source == Source::Both && config.github.allow_local_fallback =>
        {
            Ok(Layers::empty())
        }
        // Asked for both, could not have both, not allowed to answer from one:
        // the caller is told which, so it can say what to do about it.
        Err(Error::Github(error)) if config.source == Source::Both => {
            Err(Error::GithubUnavailable { error })
        }
        Err(error) => Err(error),
    }
}

/// The GitHub half: the token, then the calendar, breakdown and repository list.
fn fetch_github(config: &config::Config, year: i32, options: &Options) -> Result<Layers, Error> {
    let Token { secret, kind, .. } = auth::resolve_from_process(config.github.token_source)?;
    let now = Utc::now();
    let cache = open_api_cache(&secret, options);
    let client = Client::new(
        secret,
        Duration::from_secs(config.github.request_timeout_secs),
    );
    let ttl = ttl_for(year, now, &config.github);
    let mut cache_options = CacheOptions {
        cache: cache.as_ref(),
        now,
        refresh: options.refresh,
        ttl,
        scopes: &[],
    };

    let mut api_requests = 1;
    let (identity, scopes) = fetch_identity(&client, &cache_options, kind)?;
    cache_options = CacheOptions {
        scopes: &scopes,
        ..cache_options
    };

    api_requests += 1;
    let (calendar, _freshness) = calendar::fetch_cached(&client, year, cache_options)?;
    let fetched_at = Some(calendar.fetched_at);

    let from = NaiveDate::from_ymd_opt(year, 1, 1).unwrap_or_default();
    let to = NaiveDate::from_ymd_opt(year, 12, 31).unwrap_or_default();
    api_requests += 1;
    let (fetched, _freshness) = repos::breakdown_cached(&client, from, to, cache_options)?;
    api_requests += 1;
    // The itemisation is best-effort: a failure here must not cost the run its
    // calendar and breakdown, which are what the totals are made of. A run that
    // cannot itemise says so and keeps the remainder unknown (M7.2).
    let types = match types::fetch_cached(&client, from, to, cache_options) {
        Ok((fetched, _freshness)) => {
            api_requests += 1;
            Some(fetched)
        }
        Err(_) => None,
    };
    let repos = repos::list(&client)?;

    Ok(Layers {
        actual: Some(calendar),
        breakdown: Some(fetched),
        types,
        repos: Some(repos),
        viewer: Some(identity),
        fetched_at,
        api_requests,
    })
}

impl Run {
    /// Builds every layer the configuration asks for.
    ///
    /// # Errors
    ///
    /// [`Error::Plan`] when the plan cannot be read, [`Error::Github`] when a
    /// layer the source asks for cannot be fetched, and [`Error::Degraded`] when
    /// the projection cannot be computed.
    pub fn build(
        loaded: &config::Loaded,
        today: NaiveDate,
        options: &Options,
    ) -> Result<Self, Error> {
        let config = loaded.config.clone();
        let year = config.resolved_year(today);
        let (plan, plan_header) = load_plan(&config, year)?;
        let layers = fetch_layers(&config, year, options)?;
        Self::assemble(
            config,
            year,
            plan,
            plan_header,
            layers,
            None,
            today,
            options,
        )
    }

    /// Rebuilds the local layer and keeps GitHub's figures exactly as they are.
    ///
    /// `POST /api/rescan` means the clones, not the network: re-reading GitHub
    /// would need a token, would spend requests and would change the very
    /// figures the rescan is meant to be compared against.
    ///
    /// # Errors
    ///
    /// As [`Run::build`], except that no request is made.
    pub fn rescan(&self, today: NaiveDate, options: &Options) -> Result<Self, Error> {
        Self::assemble(
            self.config.clone(),
            self.year,
            self.plan.clone(),
            self.plan_header.clone(),
            Layers::of(self),
            None,
            today,
            options,
        )
    }

    /// Refetches GitHub's figures and keeps the local scan as it is.
    ///
    /// `POST /api/refresh` means the network, not the disk: rescanning every
    /// clone would cost thirty seconds and change nothing this route is about.
    ///
    /// # Errors
    ///
    /// As [`Run::build`].
    pub fn refresh(&self, today: NaiveDate, options: &Options) -> Result<Self, Error> {
        let layers = fetch_layers(&self.config, self.year, options)?;
        Self::assemble(
            self.config.clone(),
            self.year,
            self.plan.clone(),
            self.plan_header.clone(),
            layers,
            Some((self.scan.clone(), self.matching.clone())),
            today,
            options,
        )
    }

    /// Turns fetched layers and a scan into a run.
    ///
    /// `reuse` short-circuits the scan: a refresh keeps the local half it
    /// already has, so the two writes each touch one layer and nothing else.
    #[allow(clippy::too_many_arguments)]
    fn assemble(
        config: config::Config,
        year: i32,
        plan: Plan,
        plan_header: Option<String>,
        layers: Layers,
        reuse: Option<(ScanResult, Option<Matching>)>,
        today: NaiveDate,
        options: &Options,
    ) -> Result<Self, Error> {
        let Layers {
            actual,
            breakdown,
            types,
            repos,
            viewer,
            fetched_at,
            api_requests,
        } = layers;
        let needs_local = config.source != Source::Github;

        let (scan_result, matching) = match reuse {
            Some((scan, matching)) => (scan, matching),
            None => {
                let runner = GitRunner::default()
                    .with_timeout(Duration::from_secs(config.local.git_timeout_secs));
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
                    let found =
                        discover::match_clones(&clones, repos.as_ref(), contributing.as_ref());

                    let scan_cache = if options.rescan {
                        None
                    } else {
                        open_scan_cache(options)
                    };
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
                            jobs: options.jobs.or(config.local.jobs),
                            viewer_login: &login,
                            organizations: organizations.as_deref(),
                            user_owned_forks: &forks,
                            issue_pr_repos: &issues,
                            today,
                            fetch: options.fetch,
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

                (scan_result, matching)
            }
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
            allow_local_fallback: config.github.allow_local_fallback,
            model: model.as_ref(),
            emails: &config.local.emails,
        })
        .map_err(|error| Error::Degraded(error.to_string()))?;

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
            plan_header: plan_header.clone(),
        });
        let reconciliation = reconcile::reconcile(&views, today);

        let mut run = Run {
            config,
            year,
            plan,
            plan_header,
            budgets,
            actual,
            breakdown,
            types,
            repos,
            viewer,
            scan: scan_result,
            matching,
            views,
            analysis,
            reconciliation,
            calibration,
            fetched_at,
            built_at: Utc::now(),
            api_requests,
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
            // A property of the snapshot: `fetched_at` when GitHub's figures are
            // in it, otherwise when the run was built. Never "now".
            generated_at: self.fetched_at.unwrap_or(self.built_at),
        }
    }

    /// The year report.
    #[must_use]
    pub fn report(&self) -> YearReport {
        YearReport::build(&self.inputs())
    }

    /// The repositories the API counts that no clone holds.
    #[must_use]
    pub fn not_cloned_keys(&self) -> Vec<RepoKey> {
        self.matching
            .as_ref()
            .map(|matching| matching.not_cloned.clone())
            .unwrap_or_default()
    }

    /// The day view for a date.
    #[must_use]
    pub fn view(&self, date: NaiveDate) -> Option<&project::DayView> {
        self.views.days.get(&date)
    }
}

fn load_plan(config: &config::Config, year: i32) -> Result<(Plan, Option<String>), Error> {
    match &config.plan {
        Some(path) => {
            let plan = plan::load(path, year, config.target_contributions)
                .map_err(|error| Error::Plan(error.to_string()))?;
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
    kind: TokenKind,
) -> Result<(Viewer, Vec<String>), Error> {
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
    .map_err(Error::Github)?;

    let viewer = answer
        .data
        .get("viewer")
        .ok_or(Error::Github(GithubError::SchemaMismatch {
            field: "viewer",
        }))?;
    let login = viewer
        .get("login")
        .and_then(serde_json::Value::as_str)
        .ok_or(Error::Github(GithubError::SchemaMismatch {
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
pub fn open_api_cache(secret: &Secret, options: &Options) -> Option<ApiCache> {
    if options.no_cache {
        return None;
    }
    let root = cache_root()?;
    ApiCache::open(root, secret).ok()
}

/// Opens the local scan cache, unless the run asked for none.
pub fn open_scan_cache(options: &Options) -> Option<ScanCache> {
    if options.no_cache {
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

/// Builds the redactor from every identifier the report would print (D24).
///
/// The salt lives beside the caches so pseudonyms stay stable between runs and
/// differ between machines; without one the run still redacts, just less stably.
fn build_redactor(run: &Run) -> Redactor {
    let mut terms = run.inputs().identifiers();
    terms.extend(type_identifiers(run.types.as_ref()));
    simple_redactor(terms)
}

/// The titles, urls and repositories the itemisation would print (M7.3).
///
/// These are not part of the year report, so `Inputs::identifiers` cannot know
/// them: a redacted run would otherwise print every issue title and url in the
/// day drawer and in `day --json`.
fn type_identifiers(types: Option<&TypeBreakdown>) -> Vec<String> {
    let Some(types) = types else {
        return Vec::new();
    };
    let mut terms: BTreeSet<String> = BTreeSet::new();
    for item in &types.contributions {
        terms.insert(item.repo.clone());
        terms.insert(item.title.clone());
        terms.insert(item.url.clone());
        if let Some((owner, _)) = item.repo.split_once('/') {
            terms.insert(owner.to_string());
        }
    }
    terms.into_iter().collect()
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
