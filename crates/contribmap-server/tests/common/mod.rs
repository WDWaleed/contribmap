//! Shared fixtures for the server's integration tests.
//!
//! Every test drives the router in-process with `oneshot`, so nothing here
//! binds a socket: the security checks are about headers and the API checks are
//! about payloads, and neither needs a network stack to be true.

use std::path::PathBuf;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, Response};
use axum::Router;
use chrono::NaiveDate;
use contribmap_core::config::{self, Config, Source};
use contribmap_core::pipeline::{self, Run};
use contribmap_server::{app, Shared, State};
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;

/// The port the fixture claims to be on; the `Host` allow-list compares it.
pub const PORT: u16 = 43117;

/// The fixture's token.
pub const TOKEN: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

/// The day the fixture is built for.
#[must_use]
pub fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2027, 3, 21).expect("a date")
}

/// A state with a local-only pipeline over an empty directory.
///
/// `--source local` keeps every test offline: no token is resolved, no request
/// is made, and the scan finds nothing, so the payloads are small and stable.
pub fn state() -> Shared {
    let (loaded, dir) = loaded();
    // The plan file lives in the directory, so it has to outlive the state; a
    // `TempDir` bound to `_dir` would still drop at the end of this function.
    std::mem::forget(dir);
    let run = Run::build(&loaded, today(), &pipeline::Options::default()).expect("a run");
    Arc::new(State::new(
        run,
        TOKEN.to_string(),
        PORT,
        today(),
        pipeline::Options::default(),
        None,
    ))
}

/// A configuration with a plan and no clones, and the directory holding it.
///
/// The directory is returned so the caller keeps it alive; a `TempDir` dropped
/// early would take the plan file with it.
#[must_use]
pub fn loaded() -> (config::Loaded, tempfile::TempDir) {
    let dir = tempfile::TempDir::new().expect("a temp dir");
    let plan = dir.path().join("plan.txt");
    std::fs::write(&plan, "2027-03-07  Sun  T\n2027-03-14  Sun  T\n").expect("a plan");

    let mut settings = Config {
        source: Source::Local,
        year: Some(2027),
        plan: Some(plan),
        target_contributions: 12,
        ..Config::default()
    };
    settings.local.roots = vec![PathBuf::from(dir.path())];
    settings.local.emails = Vec::new();

    (
        config::Loaded {
            config: settings,
            path: None,
            notes: Vec::new(),
        },
        dir,
    )
}

/// The router for the fixture.
pub fn router() -> Router {
    app(state())
}

/// A request with the fixture's token and a valid `Host`.
#[must_use]
pub fn request(method: &str, uri: &str) -> axum::http::request::Builder {
    Request::builder()
        .method(method)
        .uri(uri)
        .header("host", format!("127.0.0.1:{PORT}"))
        .header("authorization", format!("Bearer {TOKEN}"))
}

/// Sends a request and returns the response.
pub async fn send(router: Router, request: Request<Body>) -> Response<Body> {
    router.oneshot(request).await.expect("a response")
}

/// Reads a body as text.
pub async fn text(response: Response<Body>) -> String {
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("a body")
        .to_bytes();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Reads a body as JSON.
pub async fn json(response: Response<Body>) -> Value {
    let body = text(response).await;
    serde_json::from_str(&body).unwrap_or_else(|error| panic!("{error}: {body}"))
}
