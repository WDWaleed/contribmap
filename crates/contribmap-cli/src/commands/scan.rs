//! `contribmap scan` — the local layer (M4.1).
//!
//! Progress goes to stderr and the summary to stdout, so `--json` stays clean.
//! `--fetch` runs `git fetch --all --prune` in every clone first (D3), which is
//! a network operation and is labelled as one.

use std::collections::BTreeMap;
use std::process::ExitCode;

use chrono::NaiveDate;
use comfy_table::{presets::UTF8_FULL, Table};
use contribmap_core::config;
use contribmap_core::local::scan::ScanCompleteness;
use contribmap_core::model::CommitState;
use serde_json::json;

use crate::args::Global;
use crate::commands::context::Run;
use crate::Failure;

/// Runs `contribmap scan`.
pub fn run(
    global: &Global,
    loaded: &config::Loaded,
    today: NaiveDate,
    fetch: bool,
) -> Result<ExitCode, Failure> {
    if loaded.config.source == contribmap_core::config::Source::Github {
        println!("source = \"github\": no clones are scanned. Use --source both or local.");
        return Ok(ExitCode::SUCCESS);
    }
    if fetch {
        eprintln!(
            "note: --fetch runs `git fetch --all --prune` in every clone; this contacts \
             the remotes"
        );
    }

    let run = Run::build_with(global, loaded, today, fetch)?;
    let colour = crate::use_colour(global.no_color);

    let mut by_state: BTreeMap<&'static str, usize> = BTreeMap::new();
    for commit in &run.scan.commits {
        *by_state.entry(commit.state.as_str()).or_default() += 1;
    }
    let ignored_email: usize = run.scan.repos.iter().map(|repo| repo.ignored_email).sum();
    let ignored_merge: usize = run.scan.repos.iter().map(|repo| repo.ignored_merge).sum();
    let failed = run
        .scan
        .repos
        .iter()
        .filter(|repo| !matches!(repo.completeness, ScanCompleteness::Complete))
        .count();

    if global.json {
        let value = json!({
            "schema_version": 1,
            "repositories": run.scan.repos.len(),
            "commits": run.scan.commits.len(),
            "by_state": by_state,
            "ignored_email": ignored_email,
            "ignored_merge": ignored_merge,
            "incomplete_repositories": failed,
            "walk_errors": run.scan.walk_errors,
            "duration_ms": run.scan.duration.as_millis() as u64,
            "repositories_detail": run.scan.repos.iter().map(|repo| json!({
                "repository": repo.repo.display,
                "completeness": repo.completeness.as_str(),
                "errors": repo.errors,
                "ignored_email": repo.ignored_email,
            })).collect::<Vec<_>>(),
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&run.redacted_json(&value)).unwrap_or_default()
        );
        return Ok(ExitCode::SUCCESS);
    }

    let mut table = Table::new();
    table.load_style(UTF8_FULL);
    table.set_header(vec!["Measure", "Value"]);
    table.add_row(vec![
        "repositories".to_string(),
        run.scan.repos.len().to_string(),
    ]);
    table.add_row(vec![
        "commits".to_string(),
        run.scan.commits.len().to_string(),
    ]);
    for state in [
        CommitState::OnRemoteDefaultBranch,
        CommitState::Unpushed,
        CommitState::Pending,
    ] {
        table.add_row(vec![
            state.as_str().to_string(),
            by_state
                .get(state.as_str())
                .copied()
                .unwrap_or(0)
                .to_string(),
        ]);
    }
    table.add_row(vec![
        "ignored (e-mail)".to_string(),
        ignored_email.to_string(),
    ]);
    table.add_row(vec![
        "ignored (merge)".to_string(),
        ignored_merge.to_string(),
    ]);
    table.add_row(vec!["incomplete".to_string(), failed.to_string()]);
    table.add_row(vec![
        "duration".to_string(),
        format!("{:.2}s", run.scan.duration.as_secs_f64()),
    ]);
    println!("{table}");

    if colour && failed > 0 {
        eprintln!("warning: {failed} repositories could not be read in full");
    }

    Ok(ExitCode::SUCCESS)
}
