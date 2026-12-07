//! `contribmap github verify` (M1.2).
//!
//! The command is thin on purpose: resolve the token, build the client, run the
//! battery, print what it found. All the measuring lives in
//! `contribmap_core::github::verify` so it can be tested without a terminal.

use std::process::ExitCode;
use std::time::Duration;

use chrono::NaiveDate;
use contribmap_core::config;
use contribmap_core::github::auth::{self, Token};
use contribmap_core::github::verify::{self, State};
use contribmap_core::github::Client;

use crate::args::GithubCommand;
use crate::Failure;

/// Runs one `github` subcommand.
pub fn run(
    command: &GithubCommand,
    loaded: &config::Loaded,
    today: NaiveDate,
) -> Result<ExitCode, Failure> {
    match command {
        GithubCommand::Verify { out, probe_days } => {
            verify(loaded, today, out.as_deref(), probe_days)
        }
    }
}

fn verify(
    loaded: &config::Loaded,
    today: NaiveDate,
    out: Option<&std::path::Path>,
    probe_days: &[NaiveDate],
) -> Result<ExitCode, Failure> {
    let settings = &loaded.config.github;

    let Token { secret, kind, .. } =
        auth::resolve_from_process(settings.token_source).map_err(Failure::Github)?;

    let client = Client::new(secret, Duration::from_secs(settings.request_timeout_secs));

    let report = verify::run(&client, kind, today, probe_days).map_err(Failure::Github)?;

    if let Some(expected) = &settings.login {
        if !expected.eq_ignore_ascii_case(&report.viewer.login) {
            eprintln!(
                "note: the configuration names `{expected}` but the token belongs to \
                 `{}`; the token is used as it is",
                report.viewer.login
            );
        }
    }

    let markdown = report.markdown();
    print!("{markdown}");

    if let Some(path) = out {
        std::fs::write(path, &markdown)
            .map_err(|error| Failure::Write(path.display().to_string(), error.to_string()))?;
        eprintln!("note: report written to {}", path.display());
    }

    // A token that cannot read the calendar cannot do the tool's job at all, so
    // the run reports degraded (D23, exit 4) rather than success.
    if report.calendar.state == State::No {
        return Err(Failure::Degraded(
            "the calendar could not be read; see the report above".to_string(),
        ));
    }

    Ok(ExitCode::SUCCESS)
}
