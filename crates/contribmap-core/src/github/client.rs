//! The GraphQL client (D21).
//!
//! One `ureq` agent, one endpoint, one token. Every document is checked to be a
//! `query` before it is sent, because a classic token would carry write access
//! and a client that can only query cannot be talked into a mutation by a bug
//! elsewhere.
//!
//! Retries are bounded: three attempts, exponential backoff, and `Retry-After`
//! honoured when GitHub sends one. Nothing retries a `401` or a `403`: those are
//! answers, not accidents.

use std::time::Duration;

use chrono::DateTime;
use serde_json::{json, Value};

use crate::github::auth::redact_token;
use crate::github::{GithubError, Secret};

/// The one endpoint the tool talks to (D21).
pub const GRAPHQL_URL: &str = "https://api.github.com/graphql";

/// Identifies the tool to GitHub, as their API guidelines ask.
const USER_AGENT: &str = concat!("contribmap/", env!("CARGO_PKG_VERSION"));

/// How many times a request is attempted in total.
const MAX_ATTEMPTS: u32 = 3;

/// The first backoff step; each further attempt doubles it.
pub const DEFAULT_BACKOFF: Duration = Duration::from_millis(200);

/// The longest wait a `Retry-After` can impose.
///
/// A rate limit that resets in an hour is a report, not a wait: the tool says so
/// and stops rather than sitting silent for an hour.
const MAX_WAIT: Duration = Duration::from_secs(30);

/// The viewer behind the token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Viewer {
    /// The login.
    pub login: String,
    /// The node id, stable across renames.
    pub node_id: String,
    /// The organisations the viewer belongs to, when they could be read.
    ///
    /// `None` means "not readable with this token", which D4 treats as unknown
    /// evidence rather than as "belongs to none". [`Client::viewer`] does not
    /// query them; [`crate::github::repos::organizations`] does, because the
    /// list needs its own pagination.
    pub organizations: Option<Vec<String>>,
}

/// A GraphQL response that carried data.
#[derive(Debug, Clone)]
pub struct Response {
    /// The `data` object.
    pub data: Value,
    /// The `X-OAuth-Scopes` header, when GitHub sent one.
    ///
    /// Fine-grained tokens are not expected to send it, so `None` means "not
    /// sent", never "no scopes" (D21).
    pub scopes: Option<String>,
}

impl Response {
    /// A field of `data` as text.
    ///
    /// # Errors
    ///
    /// [`GithubError::SchemaMismatch`] when the field is absent or not a string.
    pub fn text(&self, path: &[&str], field: &'static str) -> Result<String, GithubError> {
        let mut cursor = &self.data;
        for step in path {
            cursor = cursor
                .get(step)
                .ok_or(GithubError::SchemaMismatch { field })?;
        }
        cursor
            .get(field)
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or(GithubError::SchemaMismatch { field })
    }
}

/// A GraphQL client for one token.
#[derive(Debug)]
pub struct Client {
    agent: ureq::Agent,
    url: String,
    token: Secret,
    backoff: Duration,
}

impl Client {
    /// A client for the real API.
    ///
    /// In a test build the endpoint can be redirected with
    /// `CONTRIBMAP_TEST_GRAPHQL_URL`; in a release build that variable does not
    /// exist (D21).
    #[must_use]
    pub fn new(token: Secret, timeout: Duration) -> Self {
        #[cfg(feature = "test-support")]
        let url = std::env::var("CONTRIBMAP_TEST_GRAPHQL_URL")
            .unwrap_or_else(|_| GRAPHQL_URL.to_string());
        #[cfg(not(feature = "test-support"))]
        let url = GRAPHQL_URL.to_string();

        Self::at(url, token, timeout)
    }

    /// A client for an arbitrary endpoint.
    ///
    /// Crate-private on purpose: the only supported way to leave `api.github.com`
    /// is the test-only variable above, and tests inside the crate use this
    /// directly.
    #[must_use]
    pub(crate) fn at(url: impl Into<String>, token: Secret, timeout: Duration) -> Self {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            // Statuses are handled here, not by the transport: a 403 body is how
            // GitHub says *why* it refused, and `Error::StatusCode` would throw
            // it away.
            .http_status_as_error(false)
            .timeout_global(Some(timeout))
            .build()
            .into();

        Self {
            agent,
            url: url.into(),
            token,
            backoff: DEFAULT_BACKOFF,
        }
    }

    /// Replaces the first backoff step. Tests use a millisecond.
    #[must_use]
    pub fn with_backoff(mut self, backoff: Duration) -> Self {
        self.backoff = backoff;
        self
    }

    /// The endpoint in use.
    #[must_use]
    pub fn url(&self) -> &str {
        &self.url
    }

    /// The viewer behind the token.
    ///
    /// # Errors
    ///
    /// Any [`GithubError`].
    pub fn viewer(&self) -> Result<Viewer, GithubError> {
        let response = self.graphql(VIEWER_QUERY, json!({}))?;
        Ok(Viewer {
            login: response.text(&["viewer"], "login")?,
            node_id: response.text(&["viewer"], "id")?,
            organizations: None,
        })
    }

    /// Runs one query.
    ///
    /// # Errors
    ///
    /// [`GithubError::NotAQuery`] when `document` is not a query, and any other
    /// [`GithubError`] the request can produce.
    pub fn graphql(&self, document: &str, variables: Value) -> Result<Response, GithubError> {
        ensure_query(document)?;
        let body = json!({ "query": document, "variables": variables }).to_string();

        let mut last = None;
        for attempt in 1..=MAX_ATTEMPTS {
            match self.send(&body) {
                Ok(response) => return Ok(response),
                Err(Attempt::Fatal(error)) => return Err(error),
                Err(Attempt::Retry { error, after }) => {
                    last = Some(error);
                    if attempt < MAX_ATTEMPTS {
                        let wait = after
                            .unwrap_or_else(|| self.backoff.saturating_mul(2_u32.pow(attempt - 1)));
                        std::thread::sleep(wait.min(MAX_WAIT));
                    }
                }
            }
        }

        Err(last.unwrap_or_else(|| GithubError::Network("no attempt was made".to_string())))
    }

    fn send(&self, body: &str) -> Result<Response, Attempt> {
        let sent = self
            .agent
            .post(&self.url)
            .header("authorization", format!("Bearer {}", self.token.expose()))
            .header("content-type", "application/json")
            .header("accept", "application/json")
            .header("user-agent", USER_AGENT)
            .send(body);

        let mut response = match sent {
            Ok(response) => response,
            Err(error) => return Err(Attempt::Fatal(GithubError::Network(describe(error)))),
        };

        let status = response.status().as_u16();
        // Header values are copied out first: the body needs the response
        // mutably, and these are the only headers worth keeping.
        let header = |name: &str| {
            response
                .headers()
                .get(name)
                .and_then(|value| value.to_str().ok())
                .map(str::to_string)
        };
        let scopes = header("x-oauth-scopes");
        let retry_after = header("retry-after")
            .and_then(|text| text.trim().parse::<u64>().ok())
            .map(Duration::from_secs);
        let reset = header("x-ratelimit-reset")
            .and_then(|text| text.trim().parse::<i64>().ok())
            .and_then(|seconds| DateTime::from_timestamp(seconds, 0));
        let exhausted = header("x-ratelimit-remaining").is_some_and(|text| text.trim() == "0");

        let text = match response.body_mut().read_to_string() {
            Ok(text) => text,
            Err(error) => return Err(Attempt::Fatal(GithubError::Network(describe(error)))),
        };

        match status {
            200 => parse(&text, scopes),
            401 => Err(Attempt::Fatal(GithubError::Unauthorized)),
            403 if retry_after.is_some() || exhausted => Err(Attempt::Retry {
                error: GithubError::RateLimited { reset },
                after: retry_after,
            }),
            403 => Err(Attempt::Fatal(GithubError::MissingScope)),
            429 => Err(Attempt::Retry {
                error: GithubError::RateLimited { reset },
                after: retry_after,
            }),
            500..=599 => Err(Attempt::Retry {
                error: GithubError::Network(format!("HTTP {status} after {MAX_ATTEMPTS} attempts")),
                after: retry_after,
            }),
            other => Err(Attempt::Fatal(GithubError::Network(format!(
                "HTTP {other}"
            )))),
        }
    }
}

/// The identity query: two fields, so a `verify` run fails cheaply when the
/// token is wrong.
pub const VIEWER_QUERY: &str = "query Viewer { viewer { login id } }";

/// Rejects anything that is not a `query` operation.
///
/// The check is deliberately shallow — it looks at the first word after any
/// comments — because its job is to stop a mistake, not to parse GraphQL. A
/// document that begins with `query` cannot be a mutation; a document that
/// begins with `mutation`, `subscription` or a bare `{` is refused.
///
/// # Errors
///
/// [`GithubError::NotAQuery`].
pub fn ensure_query(document: &str) -> Result<(), GithubError> {
    let mut rest = document;
    loop {
        rest = rest.trim_start();
        match rest.strip_prefix('#') {
            Some(after) => {
                rest = after.split_once('\n').map_or("", |(_, rest)| rest);
            }
            None => break,
        }
    }

    let word: String = rest
        .chars()
        .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
        .collect();

    if word.eq_ignore_ascii_case("query") {
        Ok(())
    } else {
        Err(GithubError::NotAQuery)
    }
}

/// What one attempt produced.
enum Attempt {
    /// The answer, whatever it was.
    Fatal(GithubError),
    /// A failure worth another attempt, with the wait GitHub asked for.
    Retry {
        error: GithubError,
        after: Option<Duration>,
    },
}

fn parse(text: &str, scopes: Option<String>) -> Result<Response, Attempt> {
    let body: Value = serde_json::from_str(text)
        .map_err(|_| Attempt::Fatal(GithubError::SchemaMismatch { field: "response" }))?;

    let errors = body.get("errors").and_then(Value::as_array).cloned();
    let data = body.get("data").filter(|value| !value.is_null());

    match (errors, data) {
        (None, Some(data)) => Ok(Response {
            data: data.clone(),
            scopes,
        }),
        (None, None) => Err(Attempt::Fatal(GithubError::SchemaMismatch {
            field: "data",
        })),
        (Some(errors), Some(_data)) => {
            let messages = messages(&errors);
            // A partial answer that also names a limit or a permission is more
            // useful reported as that limit than as "partial".
            match classify(&errors) {
                Some(error) => Err(Attempt::Retry { error, after: None }),
                None => Err(Attempt::Fatal(GithubError::PartialData(messages))),
            }
        }
        (Some(errors), None) => Err(Attempt::Fatal(
            classify(&errors).unwrap_or_else(|| GithubError::GraphQl(messages(&errors))),
        )),
    }
}

/// A retryable reading of a GraphQL `errors` array, when there is one.
fn classify(errors: &[Value]) -> Option<GithubError> {
    let kinds: Vec<&str> = errors
        .iter()
        .filter_map(|error| error.get("type").and_then(Value::as_str))
        .collect();

    if kinds.contains(&"RATE_LIMITED") {
        return Some(GithubError::RateLimited { reset: None });
    }
    if kinds.contains(&"FORBIDDEN") {
        return Some(GithubError::MissingScope);
    }
    None
}

fn messages(errors: &[Value]) -> Vec<String> {
    errors
        .iter()
        .map(|error| {
            let text = error
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("(no message)");
            redact_token(text)
        })
        .collect()
}

/// A transport failure as text, with any token-shaped run removed.
fn describe(error: ureq::Error) -> String {
    let text = match error {
        ureq::Error::Timeout(_) => "timed out".to_string(),
        ureq::Error::HostNotFound => "the host was not found".to_string(),
        ureq::Error::ConnectionFailed => "the connection failed".to_string(),
        other => other.to_string(),
    };
    redact_token(&text)
}

#[cfg(test)]
mod tests {
    use super::*;

    use contribmap_testkit::fake_github::{FakeGitHub, Reply};
    use serde_json::json;

    const TOKEN: &str = "github_pat_11TESTTOKEN0abcdefghij_klmnopqrstuvwxyz0123456789";

    fn client(server: &FakeGitHub) -> Client {
        Client::at(server.url(), Secret::new(TOKEN), Duration::from_secs(5))
            .with_backoff(Duration::from_millis(1))
    }

    fn data(value: Value) -> Reply {
        Reply::Data(value)
    }

    /// D21, proved rather than asserted.
    ///
    /// The test-only variable can point the client anywhere, and a build that
    /// did not ask for `test-support` must not be redirectable at all. This test
    /// exists only in such a build — the `cfg` is the point, not a convenience —
    /// and it sets the variable to prove that setting it changes nothing.
    #[cfg(not(feature = "test-support"))]
    #[test]
    fn a_release_build_cannot_be_pointed_at_another_host() {
        std::env::set_var("CONTRIBMAP_TEST_GRAPHQL_URL", "http://127.0.0.1:1/graphql");

        let client = Client::new(Secret::new(TOKEN), Duration::from_secs(1));

        assert_eq!(
            client.url, GRAPHQL_URL,
            "a build without test-support must always talk to the real API"
        );
        std::env::remove_var("CONTRIBMAP_TEST_GRAPHQL_URL");
    }

    #[test]
    fn a_viewer_is_parsed() {
        let server = FakeGitHub::start(vec![Reply::viewer("octocat")]).expect("server");
        let viewer = client(&server).viewer().expect("a viewer");

        assert_eq!(viewer.login, "octocat");
        assert_eq!(viewer.node_id, "MDQ6VXNlcjE=");
        assert_eq!(server.requests(), 1);
    }

    #[test]
    fn the_query_travels_in_the_body_and_the_token_does_not() {
        // The stub answers, and the test proves the client sent something the
        // server accepted; the header itself is checked by the fact that a
        // token-less client would be indistinguishable here, so assert the body.
        let server = FakeGitHub::start(vec![Reply::viewer("octocat")]).expect("server");
        client(&server).viewer().expect("a viewer");

        let bodies = server.bodies();
        assert_eq!(bodies.len(), 1);
        assert!(bodies[0].contains("query Viewer"), "{}", bodies[0]);
        assert!(
            !bodies[0].contains(TOKEN),
            "the token belongs in a header, not the body"
        );
    }

    #[test]
    fn a_401_is_reported_and_not_retried() {
        let server = FakeGitHub::start(vec![Reply::Unauthorized]).expect("server");
        let error = client(&server).viewer().expect_err("a rejection");

        assert!(matches!(error, GithubError::Unauthorized), "{error}");
        assert_eq!(server.requests(), 1, "a rejection is an answer");
    }

    #[test]
    fn a_403_without_rate_limit_headers_is_a_scope_problem() {
        let server = FakeGitHub::start(vec![Reply::Forbidden]).expect("server");
        let error = client(&server).viewer().expect_err("a refusal");

        assert!(matches!(error, GithubError::MissingScope), "{error}");
        assert_eq!(server.requests(), 1);
    }

    #[test]
    fn a_rate_limit_honours_retry_after_and_then_succeeds() {
        let server = FakeGitHub::start(vec![
            Reply::RateLimited {
                retry_after: Some(0),
            },
            Reply::viewer("octocat"),
        ])
        .expect("server");

        let viewer = client(&server).viewer().expect("the second attempt works");

        assert_eq!(viewer.login, "octocat");
        assert_eq!(server.requests(), 2);
    }

    #[test]
    fn a_rate_limit_that_never_lifts_is_reported_with_its_reset() {
        let server = FakeGitHub::start(vec![Reply::RateLimited {
            retry_after: Some(0),
        }])
        .expect("server");

        let error = client(&server).viewer().expect_err("the limit stays spent");

        assert!(matches!(error, GithubError::RateLimited { .. }), "{error}");
        assert_eq!(server.requests(), MAX_ATTEMPTS as usize);
    }

    #[test]
    fn a_server_error_that_recovers_succeeds() {
        let server = FakeGitHub::start(vec![
            Reply::ServerError { retry_after: None },
            Reply::viewer("octocat"),
        ])
        .expect("server");

        client(&server).viewer().expect("the retry works");
        assert_eq!(server.requests(), 2);
    }

    #[test]
    fn a_server_error_stops_after_three_attempts() {
        let server =
            FakeGitHub::start(vec![Reply::ServerError { retry_after: None }]).expect("server");

        let error = client(&server).viewer().expect_err("it never recovers");

        assert!(matches!(error, GithubError::Network(_)), "{error}");
        assert_eq!(server.requests(), MAX_ATTEMPTS as usize);
    }

    #[test]
    fn a_timeout_is_reported() {
        let server = FakeGitHub::start(vec![Reply::Slow {
            millis: 2_000,
            data: json!({ "viewer": { "login": "octocat", "id": "1" } }),
        }])
        .expect("server");

        let client = Client::at(server.url(), Secret::new(TOKEN), Duration::from_millis(200));
        let error = client.viewer().expect_err("the server never answers");

        assert!(error.to_string().contains("timed out"), "{error}");
    }

    #[test]
    fn graphql_errors_without_data_are_reported() {
        let server = FakeGitHub::start(vec![Reply::Errors {
            data: None,
            errors: json!([{ "message": "Field 'nope' doesn't exist", "type": "UNKNOWN" }]),
        }])
        .expect("server");

        let error = client(&server).viewer().expect_err("the query is wrong");

        assert!(matches!(error, GithubError::GraphQl(_)), "{error}");
        assert!(error.to_string().contains("Field 'nope'"), "{error}");
    }

    #[test]
    fn a_forbidden_graphql_error_is_a_scope_problem() {
        let server = FakeGitHub::start(vec![Reply::Errors {
            data: None,
            errors: json!([{ "message": "Resource not accessible", "type": "FORBIDDEN" }]),
        }])
        .expect("server");

        let error = client(&server).viewer().expect_err("it is refused");

        assert!(matches!(error, GithubError::MissingScope), "{error}");
    }

    #[test]
    fn data_with_errors_is_partial() {
        let server = FakeGitHub::start(vec![Reply::Errors {
            data: Some(json!({ "viewer": { "login": "octocat", "id": "1" } })),
            errors: json!([{ "message": "something was skipped", "type": "UNKNOWN" }]),
        }])
        .expect("server");

        let error = client(&server).viewer().expect_err("partial is an error");

        assert!(matches!(error, GithubError::PartialData(_)), "{error}");
        assert!(
            error.to_string().contains("something was skipped"),
            "{error}"
        );
    }

    #[test]
    fn a_missing_field_is_a_schema_mismatch() {
        let server = FakeGitHub::start(vec![data(json!({ "viewer": { "login": "octocat" } }))])
            .expect("server");

        let error = client(&server).viewer().expect_err("the id is missing");

        assert!(
            matches!(error, GithubError::SchemaMismatch { field: "id" }),
            "{error}"
        );
    }

    #[test]
    fn a_mutation_is_never_sent() {
        let server = FakeGitHub::start(vec![Reply::viewer("octocat")]).expect("server");
        let client = client(&server);

        for document in [
            "mutation { addStar(input: {}) { clientMutationId } }",
            "subscription { viewer { login } }",
            "{ viewer { login } }",
            "",
        ] {
            let error = client
                .graphql(document, json!({}))
                .expect_err("not a query");
            assert!(matches!(error, GithubError::NotAQuery), "{document}");
        }

        assert_eq!(server.requests(), 0, "nothing reached the network");
    }

    #[test]
    fn a_leading_comment_does_not_hide_the_operation() {
        assert!(ensure_query("# a note\nquery Viewer { viewer { login } }").is_ok());
        assert!(ensure_query("  \n\t query Q { viewer { login } }").is_ok());
        assert!(ensure_query("# a note\nmutation M { x }").is_err());
    }

    #[test]
    fn the_scopes_header_is_captured_when_present() {
        let server = FakeGitHub::start(vec![Reply::Status {
            code: 200,
            headers: vec![("x-oauth-scopes".to_string(), "read:user, repo".to_string())],
            body: json!({ "data": { "viewer": { "login": "octocat", "id": "1" } } }).to_string(),
        }])
        .expect("server");

        let response = client(&server)
            .graphql(VIEWER_QUERY, json!({}))
            .expect("a response");

        assert_eq!(response.scopes.as_deref(), Some("read:user, repo"));
    }

    #[test]
    fn a_token_echoed_in_a_graphql_error_is_redacted() {
        let server = FakeGitHub::start(vec![Reply::Errors {
            data: None,
            errors: json!([{ "message": format!("bad token {TOKEN}") }]),
        }])
        .expect("server");

        let error = client(&server).viewer().expect_err("the query fails");
        let message = error.to_string();

        assert!(!message.contains(TOKEN), "the token leaked: {message}");
        assert!(message.contains("[redacted]"), "{message}");
    }
}
