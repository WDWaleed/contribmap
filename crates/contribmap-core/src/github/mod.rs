//! GitHub access.
//!
//! M1.1 puts the credential path here: a token is resolved once, wrapped in a
//! [`Secret`] that cannot be printed, and handed to the client that arrives at
//! M1.2. Nothing in this module talks to the network.

pub mod auth;

pub use auth::{redact_token, Gh, ProcessGh, Secret, Token, TokenKind};

/// Everything that can stop a GitHub-backed run.
///
/// Only the credential failures exist today. The taxonomy of D21 —
/// `Unauthorized`, `MissingScope`, `RateLimited`, `Network`, `SchemaMismatch`,
/// `PartialData` — is added with the client at M1.2, which is also the first
/// milestone that can observe them.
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
}
