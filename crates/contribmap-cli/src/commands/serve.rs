//! `contribmap serve` — the local API and UI (M5.1).
//!
//! The server does the loading, so this command only decides what it may do and
//! what to say when it cannot start. The URL is printed by the server itself,
//! once, with the token in the fragment (D18): a fragment never leaves the
//! browser, so the token is in no request line, log or `Referer`.

use std::process::ExitCode;

use chrono::NaiveDate;
use contribmap_core::config;
use contribmap_core::pipeline;

use crate::args::Global;
use crate::Failure;

/// Runs the server until it stops.
///
/// # Errors
///
/// [`Failure::Server`] when the port cannot be bound or the first load fails.
pub fn run(
    global: &Global,
    loaded: &config::Loaded,
    today: NaiveDate,
    port: Option<u16>,
    open: bool,
) -> Result<ExitCode, Failure> {
    let options = contribmap_server::Options {
        port: port.unwrap_or(loaded.config.server.port),
        open: open || loaded.config.server.open,
        progress: global.verbose,
        pipeline: pipeline::Options {
            refresh: global.refresh,
            no_cache: global.no_cache,
            jobs: global.jobs,
            fetch: false,
            rescan: false,
        },
    };

    contribmap_server::serve(loaded.clone(), today, options)
        .map_err(|error| Failure::Server(error.to_string()))?;

    Ok(ExitCode::SUCCESS)
}
