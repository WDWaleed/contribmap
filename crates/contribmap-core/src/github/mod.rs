//! GitHub access.
//!
//! M1.1 puts the credential path here; M1.2 adds the GraphQL client that uses
//! it. Nothing in this module reads a local clone.

pub mod auth;
pub mod cache;
pub mod calendar;
pub mod client;
pub mod repos;
pub mod types;
pub mod verify;

/// GitHub responses that are not the happy path (M8.1).
///
/// Test-only: it exists to hold the cases that need the fake client, which is
/// crate-private, and it is where a new "GitHub did something odd" test goes.
#[cfg(test)]
mod edge_cases;

pub use auth::{redact_token, Gh, ProcessGh, Secret, Token, TokenKind};
pub use calendar::{fetch as fetch_calendar, MAX_SPAN_DAYS};
pub use client::{Client, Response, Viewer};
pub use types::{ContributionType, TypeBreakdown, TypeContribution, Unattributed};
pub use verify::{run as verify, Report, Verdict};

use chrono::{DateTime, Utc};

/// Everything that can stop a GitHub-backed run.
///
/// The taxonomy of D21: each variant names a different thing for the user to do,
/// so they are kept apart even where the HTTP status is the same.
#[derive(Debug, thiserror::Error)]
pub enum GithubError {
    /// No token was found in any configured place.
    #[error(
        "no GitHub token. Create a read-only fine-grained personal access token \
         (resource owner: your account; all repositories; Contents: read; with an \
         expiry) and export it:\n  \
         export CONTRIBMAP_GITHUB_TOKEN=github_pat_...\n\
         Or set `token_source = \"gh\"` in contribmap.toml to read `gh auth token`."
    )]
    NoToken,
    /// The token source was `gh`, and `gh` did not deliver a token.
    ///
    /// The detail is already redacted: it may quote `gh`'s own output.
    #[error("`gh auth token` {0}")]
    GhFailed(String),
    /// GitHub rejected the token.
    #[error(
        "GitHub rejected the token (401). It may have expired, been revoked or been \
         copied with a character missing; create a new read-only fine-grained token \
         and export it."
    )]
    Unauthorized,
    /// GitHub refused the query for want of permission.
    #[error(
        "GitHub refused the request (403): the token lacks a permission this query \
         needs. Check that it is a fine-grained token with access to all repositories \
         and `Contents: read`, and that an organisation it belongs to has approved it."
    )]
    MissingScope,
    /// The rate limit is spent.
    #[error("{}", rate_limit_message(*reset))]
    RateLimited {
        /// When the limit resets, if GitHub said.
        reset: Option<DateTime<Utc>>,
    },
    /// GitHub could not be reached, or answered with something that is not a
    /// GraphQL response.
    #[error("could not reach GitHub: {0}")]
    Network(String),
    /// A field the query asked for is missing or has an unexpected type.
    #[error(
        "GitHub's response did not contain `{field}` as expected; the API may have \
         changed since this version was written (§7)"
    )]
    SchemaMismatch {
        /// The field that was expected.
        field: &'static str,
    },
    /// The response carried data and errors together.
    #[error("GitHub returned partial data: {}", join(.0))]
    PartialData(Vec<String>),
    /// GitHub rejected the query itself.
    #[error("GitHub rejected the query: {}", join(.0))]
    GraphQl(Vec<String>),
    /// A document that is not a query was about to be sent.
    ///
    /// A classic token would carry write access, so the client refuses anything
    /// that is not a `query` before it reaches the network (D21).
    #[error("refusing to send a document that is not a GraphQL query (D21)")]
    NotAQuery,
}

fn rate_limit_message(reset: Option<DateTime<Utc>>) -> String {
    match reset {
        Some(reset) => format!("GitHub's API rate limit is spent; it resets at {reset}."),
        None => "GitHub's API rate limit is spent; try again later.".to_string(),
    }
}

fn join(messages: &[String]) -> String {
    if messages.is_empty() {
        "no message".to_string()
    } else {
        messages.join("; ")
    }
}
