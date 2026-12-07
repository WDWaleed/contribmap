//! Token resolution and redaction (D21, A7).
//!
//! The token is resolved once per run and held in a [`Secret`], which has no
//! `Display` and a `Debug` that prints a placeholder. Text that comes from
//! outside the process — `gh`'s stderr now, a server response later — goes
//! through [`redact_token`] before it can reach a message.
//!
//! Resolution order is fixed: `CONTRIBMAP_GITHUB_TOKEN` first, then
//! `gh auth token` when `token_source = "gh"`. An exported token therefore wins
//! even for a `gh` configuration, which is what makes it possible to try one
//! token without editing the file.

use std::ffi::OsString;
use std::fmt;
use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use zeroize::Zeroize;

use crate::config::TokenSource;
use crate::github::GithubError;

/// The environment variable that holds the token.
pub const ENV_VAR: &str = "CONTRIBMAP_GITHUB_TOKEN";

/// How long `gh auth token` may take before it is killed.
///
/// It is a local process reading a file, so ten seconds is generous; the point
/// of the limit is that a wedged `gh` cannot hang the tool.
pub const GH_TIMEOUT: Duration = Duration::from_secs(10);

/// What a token-shaped run of characters is replaced with.
const REDACTED: &str = "[redacted]";

/// The prefixes GitHub puts in front of its tokens.
///
/// Only the first two name a kind ([`TokenKind`]); all of them are redacted.
const PREFIXES: [&str; 6] = ["github_pat_", "ghp_", "gho_", "ghu_", "ghs_", "ghr_"];

/// A token that cannot be printed.
///
/// Deliberately implements neither `Display` nor `Clone`: there is exactly one
/// copy inside the tool, `Debug` shows a placeholder, and the bytes are
/// overwritten when it is dropped. Copies made by the operating system (the
/// environment block, a child's pipe) are outside the tool's reach.
pub struct Secret(String);

impl Secret {
    /// Wraps a token.
    #[must_use]
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// The token itself.
    ///
    /// Every call is a place the token could leak, so there should be very few:
    /// the `Authorization` header at M1.2 and the tests.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(<redacted>)")
    }
}

impl Drop for Secret {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

/// The kind of token, inferred from its prefix.
///
/// For messages only (D21): the kind may be reported, no part of the token ever
/// is. Anything that is not one of the two documented prefixes is `Unknown`
/// rather than an error, because a token type GitHub adds tomorrow should still
/// work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    /// `github_pat_` — a fine-grained personal access token.
    FineGrained,
    /// `ghp_` — a classic personal access token.
    Classic,
    /// Anything else, including OAuth tokens from `gh`.
    Unknown,
}

impl TokenKind {
    /// Infers the kind from the token's prefix.
    #[must_use]
    pub fn from_token(token: &str) -> Self {
        if token.starts_with("github_pat_") {
            TokenKind::FineGrained
        } else if token.starts_with("ghp_") {
            TokenKind::Classic
        } else {
            TokenKind::Unknown
        }
    }

    /// How the kind is described in a message.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            TokenKind::FineGrained => "fine-grained personal access token",
            TokenKind::Classic => "classic personal access token",
            TokenKind::Unknown => "token of unknown kind",
        }
    }
}

/// A resolved token, with where it came from.
#[derive(Debug)]
pub struct Token {
    /// The token.
    pub secret: Secret,
    /// Its kind, for messages.
    pub kind: TokenKind,
    /// The source it was read from.
    pub origin: TokenSource,
}

impl Token {
    fn new(raw: &str, origin: TokenSource) -> Self {
        Self {
            secret: Secret::new(raw),
            kind: TokenKind::from_token(raw),
            origin,
        }
    }
}

/// Something that can answer `gh auth token`.
///
/// A trait rather than a function so that a test can supply a stub process
/// without a real `gh` being installed, and so that the timeout can be tested
/// in a few hundred milliseconds.
pub trait Gh {
    /// The token, as `gh auth token` prints it.
    ///
    /// Returns the raw output; [`resolve`] trims it. A failure must not put the
    /// token in the message.
    fn token(&self) -> Result<String, GithubError>;
}

/// `gh auth token`, run as a child process.
#[derive(Debug, Clone)]
pub struct ProcessGh {
    program: OsString,
    args: Vec<OsString>,
    timeout: Duration,
}

impl Default for ProcessGh {
    fn default() -> Self {
        Self {
            program: OsString::from("gh"),
            args: vec![OsString::from("auth"), OsString::from("token")],
            timeout: GH_TIMEOUT,
        }
    }
}

impl ProcessGh {
    /// A different program and arguments.
    ///
    /// Used by the tests, which run a stub script through the host's shell.
    #[must_use]
    pub fn with_command(
        program: impl Into<OsString>,
        args: impl IntoIterator<Item = impl Into<OsString>>,
    ) -> Self {
        Self {
            program: program.into(),
            args: args.into_iter().map(Into::into).collect(),
            timeout: GH_TIMEOUT,
        }
    }

    /// Replaces the timeout.
    #[must_use]
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }
}

impl Gh for ProcessGh {
    fn token(&self) -> Result<String, GithubError> {
        let mut child = Command::new(&self.program)
            .args(&self.args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| {
                GithubError::GhFailed(format!(
                    "could not be run ({}): {error}",
                    self.program.to_string_lossy()
                ))
            })?;

        // Both pipes are drained on their own threads: a child that fills one
        // would otherwise block before exiting, and the wait below would never
        // see it finish.
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        let out_reader = std::thread::spawn(move || read_all(stdout));
        let err_reader = std::thread::spawn(move || read_all(stderr));

        let deadline = Instant::now() + self.timeout;
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) => {
                    if Instant::now() >= deadline {
                        let _ = child.kill();
                        let _ = child.wait();
                        // The readers are left to finish on their own: a killed
                        // shell may leave a grandchild holding the pipe, and
                        // waiting for it would reintroduce the hang the timeout
                        // exists to prevent.
                        return Err(GithubError::GhFailed(format!(
                            "did not answer within {} s",
                            self.timeout.as_secs_f64()
                        )));
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(error) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(GithubError::GhFailed(format!(
                        "could not be waited for: {error}"
                    )));
                }
            }
        };

        let out = out_reader.join().unwrap_or_default();
        let err = err_reader.join().unwrap_or_default();

        if !status.success() {
            let stderr = String::from_utf8_lossy(&err);
            let message = redact_token(stderr.trim());
            return Err(GithubError::GhFailed(if message.is_empty() {
                format!("exited with {status}")
            } else {
                format!("exited with {status}: {message}")
            }));
        }

        Ok(String::from_utf8_lossy(&out).into_owned())
    }
}

/// Resolves the token from the injected environment and `gh`.
///
/// `env` is injected so that tests never touch the real environment, in the
/// same way as the configuration loader.
pub fn resolve(
    source: TokenSource,
    env: impl Fn(&str) -> Option<String>,
    gh: &dyn Gh,
) -> Result<Token, GithubError> {
    if let Some(raw) = env(ENV_VAR) {
        let token = raw.trim();
        if !token.is_empty() {
            return Ok(Token::new(token, TokenSource::Env));
        }
    }

    match source {
        TokenSource::Env => Err(GithubError::NoToken),
        TokenSource::Gh => {
            let raw = gh.token()?;
            let token = raw.trim();
            if token.is_empty() {
                return Err(GithubError::GhFailed("printed nothing".to_string()));
            }
            Ok(Token::new(token, TokenSource::Gh))
        }
    }
}

/// Resolves the token from the real environment and the real `gh`.
pub fn resolve_from_process(source: TokenSource) -> Result<Token, GithubError> {
    resolve(
        source,
        |name| std::env::var(name).ok(),
        &ProcessGh::default(),
    )
}

/// Replaces every token-shaped run in `text` with `[redacted]`.
///
/// Only prefixed tokens are matched. A bare 40-character hexadecimal string is
/// *not* treated as a token, because a git object id looks exactly the same and
/// redacting those would corrupt ordinary messages.
#[must_use]
pub fn redact_token(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut index = 0;

    while index < bytes.len() {
        if let Some(prefix) = PREFIXES
            .iter()
            .find(|prefix| text[index..].starts_with(**prefix))
        {
            let start = index + prefix.len();
            let mut end = start;
            while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
                end += 1;
            }
            if end > start {
                out.push_str(REDACTED);
                index = end;
                continue;
            }
        }

        // Copy one whole character so that multi-byte text survives.
        let character = text[index..]
            .chars()
            .next()
            .expect("index is always on a character boundary");
        out.push(character);
        index += character.len_utf8();
    }

    out
}

/// Reads a pipe to the end, replacing anything that is not UTF-8.
fn read_all(mut stream: Option<impl Read>) -> Vec<u8> {
    let mut buffer = Vec::new();
    if let Some(stream) = stream.as_mut() {
        let _ = stream.read_to_end(&mut buffer);
    }
    buffer
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::path::Path;

    use contribmap_testkit::gh::GhStub;
    use tempfile::TempDir;

    const FINE_GRAINED: &str =
        "github_pat_11ABCDEFG0abcdefghij_klmnopqrstuvwxyz0123456789ABCDEFGHIJ";
    const CLASSIC: &str = "ghp_0123456789abcdefghijABCDEFGHIJ012345";

    /// A `gh` that must not be consulted; it fails the test if it is.
    struct NeverGh;

    impl Gh for NeverGh {
        fn token(&self) -> Result<String, GithubError> {
            panic!("`gh` must not be consulted when the environment holds a token");
        }
    }

    fn environment(value: Option<&'static str>) -> impl Fn(&str) -> Option<String> {
        move |name| {
            if name == ENV_VAR {
                value.map(str::to_string)
            } else {
                None
            }
        }
    }

    fn process(stub: &GhStub) -> ProcessGh {
        ProcessGh::with_command(stub.program(), stub.args())
    }

    #[test]
    fn the_environment_wins_and_gh_is_not_run() {
        let token = resolve(TokenSource::Gh, environment(Some(CLASSIC)), &NeverGh)
            .expect("the environment token is used");

        assert_eq!(token.origin, TokenSource::Env);
        assert_eq!(token.kind, TokenKind::Classic);
        assert_eq!(token.secret.expose(), CLASSIC);
    }

    #[test]
    fn an_empty_environment_value_falls_through_to_gh() {
        let dir = TempDir::new().expect("temporary directory");
        let stub = GhStub::succeeds(dir.path(), FINE_GRAINED).expect("stub script");

        let token = resolve(TokenSource::Gh, environment(Some("   ")), &process(&stub))
            .expect("the stub answers");

        assert_eq!(token.origin, TokenSource::Gh);
        assert_eq!(token.kind, TokenKind::FineGrained);
        assert_eq!(token.secret.expose(), FINE_GRAINED);
    }

    #[test]
    fn the_gh_fallback_reads_the_stub_program() {
        let dir = TempDir::new().expect("temporary directory");
        // A trailing newline, as the real `gh` prints it.
        let stub = GhStub::succeeds(dir.path(), &format!("{CLASSIC}\n")).expect("stub script");

        let token =
            resolve(TokenSource::Gh, environment(None), &process(&stub)).expect("the stub answers");

        assert_eq!(token.origin, TokenSource::Gh);
        assert_eq!(token.secret.expose(), CLASSIC, "the output is trimmed");
    }

    #[test]
    fn gh_is_not_consulted_when_the_source_is_the_environment() {
        // `NeverGh` panics if called, so this asserts the order of resolution.
        let error =
            resolve(TokenSource::Env, environment(None), &NeverGh).expect_err("no token anywhere");

        assert!(matches!(error, GithubError::NoToken));
    }

    #[test]
    fn a_missing_token_explains_how_to_create_one() {
        let error =
            resolve(TokenSource::Env, environment(None), &NeverGh).expect_err("no token anywhere");

        let message = error.to_string();
        assert!(message.contains(ENV_VAR), "{message}");
        assert!(message.contains("fine-grained"), "{message}");
        assert!(message.contains("token_source = \"gh\""), "{message}");
    }

    #[test]
    fn a_failing_gh_is_reported_with_its_own_words() {
        let dir = TempDir::new().expect("temporary directory");
        let stub = GhStub::fails(
            dir.path(),
            "To get started with GitHub CLI, run: gh auth login",
        )
        .expect("stub script");

        let error = resolve(TokenSource::Gh, environment(None), &process(&stub))
            .expect_err("the stub fails");

        let message = error.to_string();
        assert!(message.contains("exited with"), "{message}");
        assert!(message.contains("gh auth login"), "{message}");
    }

    #[test]
    fn a_gh_that_hangs_is_killed_and_reported() {
        let dir = TempDir::new().expect("temporary directory");
        let stub = GhStub::slow(dir.path(), 5, CLASSIC).expect("stub script");

        let gh = process(&stub).with_timeout(Duration::from_millis(300));
        let error = resolve(TokenSource::Gh, environment(None), &gh).expect_err("it never answers");

        assert!(
            error.to_string().contains("did not answer within"),
            "{error}"
        );
    }

    #[test]
    fn a_gh_that_prints_nothing_is_not_a_token() {
        let dir = TempDir::new().expect("temporary directory");
        let stub = GhStub::succeeds(dir.path(), "\n").expect("stub script");

        let error =
            resolve(TokenSource::Gh, environment(None), &process(&stub)).expect_err("no token");

        assert!(error.to_string().contains("printed nothing"), "{error}");
    }

    #[test]
    fn an_error_message_never_contains_the_token() {
        // The worst case: `gh` echoes the token it was about to print and then
        // fails, so the token is inside the text the error wants to quote.
        let dir = TempDir::new().expect("temporary directory");
        let stub = GhStub::fails(dir.path(), &format!("bad token {CLASSIC} rejected"))
            .expect("stub script");

        let error = resolve(TokenSource::Gh, environment(None), &process(&stub))
            .expect_err("the stub fails");

        let message = error.to_string();
        assert!(!message.contains(CLASSIC), "the token leaked: {message}");
        assert!(!message.contains("ghp_"), "the token leaked: {message}");
        assert!(message.contains("[redacted]"), "{message}");
    }

    #[test]
    fn debug_never_contains_the_token() {
        let token = resolve(TokenSource::Env, environment(Some(FINE_GRAINED)), &NeverGh)
            .expect("the environment token is used");

        let rendered = format!("{token:?} and {:?}", token.secret);

        assert!(!rendered.contains(FINE_GRAINED), "{rendered}");
        assert!(rendered.contains("<redacted>"), "{rendered}");
    }

    #[test]
    fn token_kinds_follow_the_prefix() {
        assert_eq!(TokenKind::from_token(FINE_GRAINED), TokenKind::FineGrained);
        assert_eq!(TokenKind::from_token(CLASSIC), TokenKind::Classic);
        assert_eq!(TokenKind::from_token("gho_0123456789"), TokenKind::Unknown);
        assert_eq!(TokenKind::from_token("not-a-token"), TokenKind::Unknown);
    }

    #[test]
    fn redaction_covers_every_prefix() {
        for prefix in PREFIXES {
            let text = format!("value={prefix}abcdef0123456789 next");
            let redacted = redact_token(&text);
            assert_eq!(redacted, "value=[redacted] next", "prefix {prefix}");
        }
    }

    #[test]
    fn redaction_leaves_ordinary_text_alone() {
        // A git object id is 40 hexadecimal characters and is not a token.
        let text = "commit 3f786850e387550fdab836ed7e6dc881de23001b merged";
        assert_eq!(redact_token(text), text);

        let prose = "the ghp_ prefix marks a classic token";
        assert_eq!(redact_token(prose), prose, "a bare prefix is not a token");

        let unicode = "naïve — ünïcode stays";
        assert_eq!(redact_token(unicode), unicode);
    }

    #[test]
    fn redaction_is_idempotent() {
        let once = redact_token(&format!("a {CLASSIC} b"));
        assert_eq!(redact_token(&once), once);
    }

    #[test]
    fn the_stub_script_exists() {
        // A guard on the stub itself: the program is the host shell, which is
        // found on `PATH`, so the script is the part that can be missing.
        let dir = TempDir::new().expect("temporary directory");
        let stub = GhStub::succeeds(dir.path(), CLASSIC).expect("stub script");

        let script = stub.args().last().expect("the script argument");
        let script = Path::new(script);
        assert!(script.exists(), "{}", script.display());
    }
}
