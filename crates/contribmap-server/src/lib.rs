//! Local HTTP API and embedded web UI host for `contribmap`.
//!
//! The server binds loopback only, authenticates every `/api` request with a
//! per-run token and serves the compiled single-page app from inside the binary
//! (D18). It holds one `Run` — the same value every command builds — so a route
//! cannot report a number the command line would print differently.
//!
//! The entry point is [`serve`], which blocks: it owns the runtime, prints the
//! URL and returns when the listener stops. [`app`] is the router on its own,
//! so tests can drive it in-process without a socket.

pub mod api;
pub mod error;
pub mod state;

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use axum::Router;
use chrono::NaiveDate;
use contribmap_core::config;
use contribmap_core::pipeline::{self, Run};

pub use error::ApiError;
pub use state::{Shared, State};

/// How a server run is configured.
#[derive(Debug, Clone, Copy, Default)]
pub struct Options {
    /// Port to bind; 0 asks the OS for a free one.
    pub port: u16,
    /// Open a browser on start.
    pub open: bool,
    /// Say what the initial load is doing on stderr.
    pub progress: bool,
    /// What the pipeline may do.
    pub pipeline: pipeline::Options,
}

/// Why a server run could not start.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The address could not be bound.
    #[error("cannot listen on 127.0.0.1:{port}: {source}")]
    Bind {
        /// The port that was asked for.
        port: u16,
        /// The operating system's reason.
        source: std::io::Error,
    },
    /// The first load failed and there was nothing to fall back to.
    #[error("{0}")]
    Pipeline(#[from] pipeline::Error),
    /// The listener stopped with an error.
    #[error("the server stopped: {0}")]
    Runtime(std::io::Error),
}

/// The router, with its guard, ready to serve.
pub fn app(state: Shared) -> Router {
    Router::new().nest("/api", api::routes()).with_state(state)
}

/// Builds the state, serves it, and blocks until the listener stops.
///
/// # Errors
///
/// [`Error::Bind`] when the port is taken, [`Error::Pipeline`] when the first
/// load fails in a way that leaves nothing to serve.
pub fn serve(loaded: config::Loaded, today: NaiveDate, options: Options) -> Result<(), Error> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(Error::Runtime)?;
    runtime.block_on(serve_async(loaded, today, options))
}

async fn serve_async(
    loaded: config::Loaded,
    today: NaiveDate,
    options: Options,
) -> Result<(), Error> {
    let (run, degraded) = initial_load(&loaded, today, &options).await?;

    let listener = tokio::net::TcpListener::bind(SocketAddr::new(
        IpAddr::V4(Ipv4Addr::LOCALHOST),
        options.port,
    ))
    .await
    .map_err(|source| Error::Bind {
        port: options.port,
        source,
    })?;

    // D18: the listener is loopback only, and that is asserted rather than
    // assumed — a change that moved the bind address would show here.
    let address = listener.local_addr().map_err(|source| Error::Bind {
        port: options.port,
        source,
    })?;
    debug_assert!(address.ip().is_loopback());

    let token = new_token();
    let state = std::sync::Arc::new(State::new(
        run,
        token.clone(),
        address.port(),
        today,
        options.pipeline,
        degraded,
    ));

    println!("http://127.0.0.1:{}/#t={token}", address.port());
    if options.open {
        open_browser(&format!("http://127.0.0.1:{}/", address.port()));
    }

    match axum::serve(listener, app(state))
        .with_graceful_shutdown(shutdown())
        .await
    {
        Ok(()) => Ok(()),
        Err(error) => Err(Error::Runtime(error)),
    }
}

/// Loads both layers once, degrading rather than refusing when GitHub is down.
///
/// The page is more useful with local commits and a warning than with a stack
/// trace: `actual_unavailable` reaches every payload, so nothing silently
/// pretends the figures are there.
async fn initial_load(
    loaded: &config::Loaded,
    today: NaiveDate,
    options: &Options,
) -> Result<(Run, Option<String>), Error> {
    let first = loaded.clone();
    let pipeline_options = options.pipeline;
    let attempt =
        tokio::task::spawn_blocking(move || Run::build(&first, today, &pipeline_options)).await;

    let attempt = match attempt {
        Ok(result) => result,
        Err(error) => {
            return Err(Error::Pipeline(pipeline::Error::Degraded(format!(
                "the first load did not finish: {error}"
            ))))
        }
    };

    match attempt {
        Ok(run) => Ok((run, None)),
        Err(pipeline::Error::Github(error)) => {
            // Only the GitHub layer failed: serve the local one, and say so.
            let mut fallback = loaded.clone();
            fallback.config.source = config::Source::Local;
            let note = format!("GitHub is unavailable, so only the local layer is loaded: {error}");
            if options.progress {
                eprintln!("note: {note}");
            }
            let built = tokio::task::spawn_blocking(move || {
                Run::build(&fallback, today, &pipeline_options)
            })
            .await
            .map_err(|error| {
                Error::Pipeline(pipeline::Error::Degraded(format!(
                    "the fallback load did not finish: {error}"
                )))
            })??;
            Ok((built, Some(note)))
        }
        Err(error) => Err(Error::Pipeline(error)),
    }
}

/// A fresh token: 32 bytes from the OS source, hex encoded (D18).
#[must_use]
pub fn new_token() -> String {
    let mut bytes = [0_u8; 32];
    if getrandom::fill(&mut bytes).is_err() {
        panic!("the OS random source is unavailable, so no token can be made");
    }
    let mut out = String::with_capacity(64);
    for byte in bytes {
        out.push(char::from_digit(u32::from(byte >> 4), 16).unwrap_or('0'));
        out.push(char::from_digit(u32::from(byte & 0x0f), 16).unwrap_or('0'));
    }
    out
}

/// Resolves on Ctrl-C.
async fn shutdown() {
    if tokio::signal::ctrl_c().await.is_ok() {
        eprintln!("stopping");
    }
}

/// Opens `url` in the default browser, best effort.
fn open_browser(url: &str) {
    let result = if cfg!(target_os = "windows") {
        std::process::Command::new("cmd")
            .args(["/C", "start", ""])
            .arg(url)
            .spawn()
    } else if cfg!(target_os = "macos") {
        std::process::Command::new("open").arg(url).spawn()
    } else {
        std::process::Command::new("xdg-open").arg(url).spawn()
    };
    if let Err(error) = result {
        eprintln!("note: could not open a browser ({error}); the URL above works");
    }
}
