//! The command line's adapter onto the shared pipeline (M4.1, M5).
//!
//! The pipeline itself lives in `contribmap_core::pipeline`, so `contribmap
//! serve` builds exactly the state the commands read and the two cannot
//! disagree about a year. What remains here is what is specific to being a
//! command line: turning global flags into pipeline options, mapping pipeline
//! errors onto exit codes, and the discovery and cache helpers that the
//! non-reporting commands use.

use std::path::PathBuf;
use std::time::Duration;

use chrono::NaiveDate;
use contribmap_core::config;
use contribmap_core::local::discover::{self, Clone, DiscoveryCache};
use contribmap_core::local::git::runner::GitRunner;
use contribmap_core::pipeline::{self, Error, Options};
use contribmap_core::redactor::Redactor;

use crate::args::Global;
use crate::Failure;

pub use contribmap_core::pipeline::{cache_root, Run};

/// Builds every layer the configuration asks for.
///
/// # Errors
///
/// [`Failure`] from the plan, GitHub, or the projection.
pub fn build(global: &Global, loaded: &config::Loaded, today: NaiveDate) -> Result<Run, Failure> {
    build_with(global, loaded, today, false)
}

/// Builds the pipeline, optionally fetching in every clone first (D3).
///
/// # Errors
///
/// As [`build`].
pub fn build_with(
    global: &Global,
    loaded: &config::Loaded,
    today: NaiveDate,
    fetch: bool,
) -> Result<Run, Failure> {
    Run::build(loaded, today, &options(global, fetch)).map_err(failure)
}

/// The pipeline options a command implies.
fn options(global: &Global, fetch: bool) -> Options {
    Options {
        refresh: global.refresh,
        no_cache: global.no_cache,
        jobs: global.jobs,
        fetch,
        rescan: false,
    }
}

/// A pipeline failure, as the exit-code table sees it (D23).
fn failure(error: Error) -> Failure {
    match error {
        Error::Plan(message) => Failure::Plan(message),
        Error::Github(error) => Failure::Github(error),
        // Same exit code and the same cause; the message carries the way out.
        Error::GithubUnavailable { error } => Failure::GithubUnavailable(error.to_string()),
        Error::Degraded(message) => Failure::Degraded(message),
    }
}

/// A redactor carrying `terms`, with the install's salt.
#[must_use]
pub fn simple_redactor(terms: impl IntoIterator<Item = String>) -> Redactor {
    pipeline::simple_redactor(terms)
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
