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
pub mod assets;
pub mod error;
pub mod security;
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
    Router::new()
        .nest("/api", api::routes())
        .fallback(assets::serve)
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            security::guard,
        ))
        .with_state(state)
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

    let token = security::new_token();
    let state = std::sync::Arc::new(State::new(
        run,
        token.clone(),
        address.port(),
        today,
        options.pipeline,
        degraded,
    ));

    let url = page_url(address.port(), &token);
    println!("{url}");
    if options.open {
        // The same string, not a second one: opening a bare URL sent the browser
        // to a page with no token, which said so and looked like a broken server.
        open_browser(&url);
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
        Err(pipeline::Error::Github(error) | pipeline::Error::GithubUnavailable { error }) => {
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

/// Resolves on Ctrl-C.
async fn shutdown() {
    if tokio::signal::ctrl_c().await.is_ok() {
        eprintln!("stopping");
    }
}

/// The one URL this server ever hands out.
///
/// The token is a fragment, so it never reaches a request line, a server log or a
/// `Referer` header (D18). Printing and opening share this string because they
/// once did not: `--open` launched a browser at a bare `/`, which arrived with no
/// token and said so.
#[must_use]
pub fn page_url(port: u16, token: &str) -> String {
    format!("http://127.0.0.1:{port}/#t={token}")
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

#[cfg(test)]
mod tests {
    use super::page_url;

    #[test]
    fn the_page_url_carries_the_token_in_the_fragment() {
        // Regression: `--open` used to build its own URL without the fragment, so
        // the browser arrived with no token and the page said so.
        let url = page_url(43117, "abc123");
        assert_eq!(url, "http://127.0.0.1:43117/#t=abc123");

        let (_, fragment) = url.split_once('#').expect("a fragment");
        assert_eq!(fragment, "t=abc123");
        // A token in the path or the query would be sent on every request and
        // recorded by anything that logs request lines (D18).
        assert!(!url.contains('?'));
    }

    #[test]
    fn the_page_url_stays_on_the_loopback_interface() {
        assert!(page_url(1, "t").starts_with("http://127.0.0.1:"));
    }
}
