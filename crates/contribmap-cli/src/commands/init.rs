//! `contribmap init` — write a starter configuration (M4.1).
//!
//! The file is the shipped example, verbatim, so what the user gets is exactly
//! what the documentation describes. It refuses to overwrite: a configuration
//! holds the user's own roots, addresses and target, and losing it to a typo is
//! not recoverable.

use std::path::PathBuf;
use std::process::ExitCode;

use contribmap_core::config;

use crate::args::Global;
use crate::Failure;

/// The example configuration, compiled in so `init` works from any directory.
const EXAMPLE: &str = include_str!("../../../../contribmap.example.toml");

/// Runs `contribmap init`.
pub fn run(_global: &Global, _loaded: &config::Loaded) -> Result<ExitCode, Failure> {
    let target = PathBuf::from("contribmap.toml");
    if target.exists() {
        return Err(Failure::Write(
            target.display().to_string(),
            "already exists; refusing to overwrite it".to_string(),
        ));
    }

    std::fs::write(&target, EXAMPLE)
        .map_err(|error| Failure::Write(target.display().to_string(), error.to_string()))?;

    println!("wrote {}", target.display());
    eprintln!(
        "note: edit `roots` and `emails`, then set the token. It is read from \
         CONTRIBMAP_GITHUB_TOKEN, or from `gh auth token` with token_source = \"gh\"; \
         it is never written to this file."
    );

    Ok(ExitCode::SUCCESS)
}
