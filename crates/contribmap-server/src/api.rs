//! The read API, plus the two writes that only refill a cache (§7).
//!
//! Every payload is the document the core already builds — `/api/year` is
//! `export --json`, `/api/day/{date}` is the day detail — so a client cannot
//! receive a number the command line would print differently. Redaction is
//! applied at serialisation, once, by the same `Redactor` the CLI uses (D24).

use axum::extract::{FromRequestParts, Path, State};
use axum::http::request::Parts;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::Router;
use chrono::NaiveDate;
use contribmap_core::config::{Include, Model, Source};
use contribmap_core::model::ProjectionInclude;
use contribmap_core::pipeline::Run;
use contribmap_core::provenance::{Provenance, Stat};
use contribmap_core::report::{DayDetail, Reconciliation as ReconciliationReport};
use serde::Deserialize;
use serde_json::{json, Value};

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
    Router::new()
        .route("/health", get(health))
        .route("/config", get(config))
        .route("/year", get(year))
        .route("/calendar", get(calendar))
        .route("/day/{date}", get(day))
        .route("/repos/text-days", get(repos_text_days))
        .route("/reconcile", get(reconcile))
        .route("/warnings", get(warnings))
        .route("/rescan", post(rescan))
        .route("/refresh", post(refresh))
}

/// The query parameters the routes accept.
#[derive(Debug, Default, Deserialize)]
pub struct Scope {
    year: Option<i32>,
    target: Option<u32>,
    source: Option<String>,
    include: Option<String>,
    merges: Option<bool>,
    model: Option<String>,
    mode: Option<String>,
}

impl Scope {
    /// Checks the parameters against what the server was started with.
    ///
    /// The server holds one pipeline, built once, so a parameter that would
    /// change the answer cannot be honoured per request: honouring it would
    /// mean a full rescan behind a page load. They are accepted and checked
    /// rather than ignored, so a client asking for something else is told why.
    fn check(&self, state: &Shared) -> Result<(), ApiError> {
        let run = state.run();
        let config = &run.config;

        if let Some(mode) = &self.mode {
            if !matches!(mode.as_str(), "actual" | "projected" | "plan" | "diff") {
                return Err(ApiError::bad_request(
                    "bad_mode",
                    format!("`mode={mode}`; expected actual, projected, plan or diff"),
                ));
            }
        }
        if let Some(source) = &self.source {
            let wanted = match source.as_str() {
                "both" => Source::Both,
                "github" => Source::Github,
                "local" => Source::Local,
                other => {
                    return Err(ApiError::bad_request(
                        "bad_source",
                        format!("`source={other}`; expected both, github or local"),
                    ))
                }
            };
            if wanted != config.source {
                return Err(mismatch("source", source));
            }
        }
        if let Some(model) = &self.model {
            let Some(wanted) = Model::parse(model) else {
                return Err(ApiError::bad_request(
                    "bad_model",
                    format!("`model={model}`; expected active_day_quartiles or quarters_of_max"),
                ));
            };
            if wanted != config.projection.model {
                return Err(mismatch("model", model));
            }
        }
        if let Some(year) = self.year {
            if year != run.year {
                return Err(mismatch("year", &year.to_string()));
            }
        }
        if let Some(target) = self.target {
            if target != config.target_contributions {
                return Err(mismatch("target", &target.to_string()));
            }
        }
        if let Some(include) = &self.include {
            let wanted = parse_include(include)?;
            if wanted != run_include(state) {
                return Err(mismatch("include", include));
            }
        }
        if let Some(merges) = self.merges {
            if merges != config.local.count_merge_commits {
                return Err(mismatch("merges", &merges.to_string()));
            }
        }
        Ok(())
    }
}

/// A parameter the server cannot honour without rebuilding.
fn mismatch(name: &str, value: &str) -> ApiError {
    ApiError::bad_request(
        "unsupported_override",
        format!(
            "`{name}={value}` differs from the configuration this server loaded; \
             start it again with the setting you want"
        ),
    )
}

/// The include terms the running pipeline uses.
fn run_include(state: &Shared) -> ProjectionInclude {
    let run = state.run();
    let config = &run.config;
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

/// Parses `include=unpushed,pending`.
fn parse_include(text: &str) -> Result<ProjectionInclude, ApiError> {
    let mut include = ProjectionInclude::default();
    for term in text
        .split(',')
        .map(str::trim)
        .filter(|term| !term.is_empty())
    {
        match term {
            "unpushed" => include.unpushed = true,
            "pending" => include.pending = true,
            "unreflected_future" => include.unreflected_future = true,
            "merges" => include.merges = true,
            other => {
                return Err(ApiError::bad_request(
                    "bad_include",
                    format!(
                        "`include={other}`; expected any of unpushed, pending, \
                         unreflected_future, merges"
                    ),
                ))
            }
        }
    }
    Ok(include)
}

/// Extracts and validates [`Scope`], answering in the §7 error format.
pub struct Params(pub Scope);

impl FromRequestParts<Shared> for Params {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        _state: &Shared,
    ) -> Result<Self, Self::Rejection> {
        let query = axum::extract::Query::<Scope>::try_from_uri(&parts.uri)
            .map_err(|error| ApiError::bad_request("bad_query", error.body_text()))?;
        Ok(Params(query.0))
    }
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

/// `GET /api/config` — the settings, with nothing that identifies the machine.
async fn config(State(state): State<Shared>) -> Result<Response, ApiError> {
    let run = state.run();
    let config = &run.config;
    let report = run.report();

    let mut projection = json!({
        "model": config.projection.model.as_str(),
        "include": config
            .projection
            .include
            .iter()
            .map(|term| match term {
                Include::Unpushed => "unpushed",
                Include::Pending => "pending",
                Include::UnreflectedFuture => "unreflected_future",
            })
            .collect::<Vec<_>>(),
        "min_fit": config.projection.min_fit,
        "count_merge_commits": config.local.count_merge_commits,
    });
    projection["fit"] = serde_json::to_value(&report.model).unwrap_or(Value::Null);

    let document_value = json!({
        "schema_version": SCHEMA_VERSION,
        "source": config.source.as_str(),
        "year": run.year,
        "target": config.target_contributions,
        "redact": config.redact,
        "projection": projection,
        "palette": {
            "l0": config.palette.l0,
            "l1": config.palette.l1,
            "l2": config.palette.l2,
            "l3": config.palette.l3,
            "l4": config.palette.l4,
        },
        "server": { "port": state.port },
    });
    document(&run, &document_value)
}

/// `GET /api/year`
async fn year(State(state): State<Shared>, Params(scope): Params) -> Result<Response, ApiError> {
    scope.check(&state)?;
    let run = state.run();
    document(&run, &run.report())
}

/// `GET /api/calendar` — GitHub's own figures, with their freshness.
async fn calendar(
    State(state): State<Shared>,
    Params(scope): Params,
) -> Result<Response, ApiError> {
    scope.check(&state)?;
    let run = state.run();
    let Some(actual) = run.actual.as_ref() else {
        return Err(ApiError::bad_gateway(
            "no calendar: the source does not include GitHub, or the fetch failed",
            false,
        ));
    };

    let days: Vec<Value> = actual
        .days
        .values()
        .map(|day| {
            json!({
                "date": day.date,
                "weekday": day.weekday,
                "count": day.count,
                "level": day.level.as_str(),
                "color": day.color,
                "provenance": Provenance::Github,
            })
        })
        .collect();

    let calendar_document = json!({
        "schema_version": SCHEMA_VERSION,
        "year": run.year,
        "from": actual.from,
        "to": actual.to,
        "total": Stat::new(actual.total, Provenance::Github),
        "fetched_at": actual.fetched_at,
        "stale": actual.stale,
        "scopes": actual.scopes,
        "days": days,
    });
    document(&run, &calendar_document)
}

/// `GET /api/day/{YYYY-MM-DD}`
async fn day(
    State(state): State<Shared>,
    Path(date): Path<String>,
    Params(scope): Params,
) -> Result<Response, ApiError> {
    scope.check(&state)?;
    let date = NaiveDate::parse_from_str(&date, "%Y-%m-%d").map_err(|_| {
        ApiError::bad_request(
            "bad_date",
            format!("`{date}` is not a date; expected YYYY-MM-DD"),
        )
    })?;

    let run = state.run();
    let Some(view) = run.view(date) else {
        return Err(ApiError::not_found(format!(
            "{date} is outside the {} plan year",
            run.year
        )));
    };

    let detail = DayDetail::build(
        view,
        run.breakdown.as_ref(),
        run.types.as_ref(),
        &run.reconciliation,
    );
    document(&run, &detail)
}

/// `GET /api/repos/text-days` — commit contributions per repository.
async fn repos_text_days(
    State(state): State<Shared>,
    Params(scope): Params,
) -> Result<Response, ApiError> {
    scope.check(&state)?;
    let run = state.run();
    let report = run.report();
    let repos_document = json!({
        "schema_version": SCHEMA_VERSION,
        "year": run.year,
        "repos": report.repos_on_text_days,
    });
    document(&run, &repos_document)
}

/// `GET /api/reconcile`
async fn reconcile(
    State(state): State<Shared>,
    Params(scope): Params,
) -> Result<Response, ApiError> {
    scope.check(&state)?;
    let run = state.run();
    document(&run, &ReconciliationReport::build(&run.reconciliation))
}

/// `GET /api/warnings`
async fn warnings(
    State(state): State<Shared>,
    Params(scope): Params,
) -> Result<Response, ApiError> {
    scope.check(&state)?;
    let run = state.run();
    let report = run.report();
    let warnings_document = json!({
        "schema_version": SCHEMA_VERSION,
        "year": run.year,
        "warnings": report.warnings,
    });
    document(&run, &warnings_document)
}

/// `POST /api/rescan` — the local layer only; writes only the scan cache.
async fn rescan(State(state): State<Shared>) -> Result<Response, ApiError> {
    if state.run().config.source == Source::Github {
        return Err(ApiError::bad_request(
            "no_local_layer",
            "this server was started with `--source github`, so there are no clones to rescan",
        ));
    }
    let rebuilt = state
        .rebuild(crate::state::Rebuild::Rescan)
        .await
        .map_err(|error| ApiError::internal(format!("the rescan failed: {error}")))?;

    let run = state.run();
    document(
        &run,
        &json!({
            "schema_version": SCHEMA_VERSION,
            "scanned": rebuilt.scanned,
            "errors": rebuilt.errors,
            "duration_ms": u64::try_from(rebuilt.duration.as_millis()).unwrap_or(u64::MAX),
        }),
    )
}

/// `POST /api/refresh` — the GitHub layer only; writes only the API cache.
async fn refresh(State(state): State<Shared>) -> Result<Response, ApiError> {
    if state.run().config.source == Source::Local {
        return Err(ApiError::bad_request(
            "no_github_layer",
            "this server was started with `--source local`, so there are no GitHub figures to refetch",
        ));
    }
    let result = state.rebuild(crate::state::Rebuild::Refresh).await;
    match result {
        Ok(rebuilt) => {
            let run = state.run();
            document(
                &run,
                &json!({
                    "schema_version": SCHEMA_VERSION,
                    "fetched_at": rebuilt.fetched_at,
                    "requests": rebuilt.requests,
                    "stale": rebuilt.stale,
                }),
            )
        }
        Err(error) => Err(ApiError::bad_gateway(
            format!("GitHub could not be reached, so the figures are unchanged: {error}"),
            state
                .run()
                .actual
                .as_ref()
                .is_some_and(|actual| actual.stale),
        )),
    }
}
