//! What the server holds between requests.
//!
//! One `Run` — the same value every command builds — behind a read-write lock.
//! Reads are short and frequent, so the lock is a `std` one; the expensive part
//! of a rescan happens *outside* the lock and is swapped in at the end, so a
//! thirty-second scan never blocks a page load.

use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use chrono::NaiveDate;
use contribmap_core::pipeline::{self, Run};

/// The server's shared value.
pub type Shared = Arc<State>;

/// Everything a handler needs.
pub struct State {
    run: RwLock<Arc<Run>>,
    /// The per-run token, printed in the URL fragment (D18).
    pub token: String,
    /// The port actually bound, which the `Host` allow-list needs.
    pub port: u16,
    /// The day the run was built for.
    today: NaiveDate,
    /// What a rebuild is allowed to do.
    options: pipeline::Options,
    /// Why the start-up load is degraded, when it is.
    pub degraded: Option<String>,
    /// When the server started.
    pub started: Instant,
}

/// Which half a rebuild touches.
#[derive(Debug, Clone, Copy)]
pub enum Rebuild {
    /// The clones, and only the scan cache.
    Rescan,
    /// GitHub's figures, and only the API cache.
    Refresh,
}

/// What a rebuild did.
#[derive(Debug, Clone, Copy)]
pub struct Rebuilt {
    /// Repositories scanned.
    pub scanned: usize,
    /// Repositories that could not be read completely.
    pub errors: usize,
    /// How long it took.
    pub duration: Duration,
    /// API documents the run needed.
    pub requests: usize,
    /// Whether GitHub's figures are stale.
    pub stale: bool,
    /// When they were fetched.
    pub fetched_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl State {
    /// Wraps a run.
    #[must_use]
    pub fn new(
        run: Run,
        token: String,
        port: u16,
        today: NaiveDate,
        options: pipeline::Options,
        degraded: Option<String>,
    ) -> Self {
        Self {
            run: RwLock::new(Arc::new(run)),
            token,
            port,
            today,
            options,
            degraded,
            started: Instant::now(),
        }
    }

    /// The current run.
    ///
    /// The lock is held only long enough to clone the `Arc`, so a handler can
    /// serialise a large payload without keeping a rebuild waiting, and a
    /// rebuild can work on the run it started from without holding the lock at
    /// all.
    ///
    /// A poisoned lock means a handler panicked while reading; the data is
    /// still consistent, so it is taken anyway rather than taking the server
    /// down with it.
    #[must_use]
    pub fn run(&self) -> Arc<Run> {
        Arc::clone(
            &self
                .run
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        )
    }

    /// Rebuilds the pipeline, optionally refetching or rescanning, and swaps the
    /// result in.
    ///
    /// Concurrent callers are serialised by the write lock, and the build itself
    /// runs off the async workers: a rescan is a disk-and-subprocess job, not
    /// something to hold a reactor thread for.
    ///
    /// # Errors
    ///
    /// Whatever the pipeline reports; the previous run stays in place.
    pub async fn rebuild(&self, kind: Rebuild) -> Result<Rebuilt, pipeline::Error> {
        let current = self.run();
        let today = self.today;
        let options = match kind {
            Rebuild::Rescan => self.rescan_options(),
            Rebuild::Refresh => self.refresh_options(),
        };

        let built = tokio::task::spawn_blocking(move || match kind {
            Rebuild::Rescan => current.rescan(today, &options),
            Rebuild::Refresh => current.refresh(today, &options),
        })
        .await
        .map_err(|error| pipeline::Error::Degraded(error.to_string()))??;

        let rebuilt = summarise(&built);

        let mut guard = self
            .run
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *guard = Arc::new(built);
        Ok(rebuilt)
    }

    /// The options a rebuild of this kind implies.
    #[must_use]
    pub fn rescan_options(&self) -> pipeline::Options {
        pipeline::Options {
            rescan: true,
            ..self.options
        }
    }

    /// The options a GitHub refetch implies.
    #[must_use]
    pub fn refresh_options(&self) -> pipeline::Options {
        pipeline::Options {
            refresh: true,
            rescan: false,
            ..self.options
        }
    }
}

/// What a finished rebuild is worth reporting.
fn summarise(run: &Run) -> Rebuilt {
    Rebuilt {
        scanned: run.scan.repos.len(),
        errors: run.scan.walk_errors.len()
            + run
                .scan
                .repos
                .iter()
                .filter(|repo| !repo.errors.is_empty())
                .count(),
        duration: run.scan.duration,
        requests: run.api_requests,
        stale: run.actual.as_ref().is_some_and(|actual| actual.stale),
        fetched_at: run.fetched_at,
    }
}
