//! The API, starting with the one route that says the server is alive (§7).
//!
//! Every payload is the document the core already builds, so a client cannot
//! receive a number the command line would print differently. Redaction is
//! applied at serialisation, once, by the same `Redactor` the CLI uses (D24).

use axum::extract::State;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use contribmap_core::pipeline::Run;
use serde_json::json;

use crate::error::ApiError;
use crate::state::Shared;

/// The contract version every payload carries (D15).
const SCHEMA_VERSION: u32 = 1;

/// A document, serialised the way every other output is.
///
/// Pretty-printed with a trailing newline, exactly like `export --json`, so a
/// client can compare a route's body with a file byte for byte. Redaction is
/// applied at this one point (D24); it walks the value, so a redacted payload
/// carries its keys in name order while an unredacted one keeps the order the
/// struct declares.
fn document<T: serde::Serialize + ?Sized>(run: &Run, value: &T) -> Result<Response, ApiError> {
    let mut text = if run.config.redact {
        let plain = serde_json::to_value(value).map_err(serialise)?;
        let redacted = run.redacted_json(&plain);
        serde_json::to_string_pretty(&redacted).map_err(serialise)?
    } else {
        serde_json::to_string_pretty(value).map_err(serialise)?
    };
    text.push('\n');
    Ok((
        [(axum::http::header::CONTENT_TYPE, "application/json")],
        text,
    )
        .into_response())
}

/// The serialisation failure, as a 500.
fn serialise(error: serde_json::Error) -> ApiError {
    ApiError::internal(format!("the payload could not be serialised: {error}"))
}

/// The API, without its `/api` prefix.
pub fn routes() -> Router<Shared> {
    Router::new().route("/health", get(health))
}

/// `GET /api/health`
async fn health(State(state): State<Shared>) -> Result<Response, ApiError> {
    let run = state.run();
    document(
        &run,
        &json!({
            "version": env!("CARGO_PKG_VERSION"),
            "schema_version": SCHEMA_VERSION,
            "source": run.config.source.as_str(),
            "year": run.year,
            "degraded": state.degraded.is_some(),
            "startup_error": state.degraded,
            "uptime_seconds": state.started.elapsed().as_secs(),
        }),
    )
}
