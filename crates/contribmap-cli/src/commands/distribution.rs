//! `contribmap distribution` — commit contributions per repository on the text
//! days (M4.3).
//!
//! Commit-only by construction (D14): both layers attribute commits, and neither
//! counts issues or reviews. The title says so rather than leaving the reader to
//! infer it.

use std::process::ExitCode;

use chrono::NaiveDate;
use comfy_table::{presets::UTF8_FULL, Table};
use contribmap_core::config;
use contribmap_core::report::{self, RepoContribution};
use serde_json::json;

use crate::args::Global;
use crate::commands::context::Run;
use crate::Failure;

/// How wide the bar may grow.
const BAR_WIDTH: usize = 30;

/// Runs `contribmap distribution`.
pub fn run(
    global: &Global,
    loaded: &config::Loaded,
    today: NaiveDate,
) -> Result<ExitCode, Failure> {
    let run = Run::build(global, loaded, today)?;
    let rows = report::repo_distribution(&run.views, &run.plan, run.breakdown.as_ref());

    if global.json {
        let value = json!({
            "schema_version": 1,
            "year": run.year,
            "commit_only": true,
            "repositories": rows,
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&run.redacted_json(&value)).unwrap_or_default()
        );
        return Ok(ExitCode::SUCCESS);
    }

    println!(
        "commit contributions on text days · {} · commit-only (issues and reviews are not attributed to a repository)",
        run.year
    );
    println!();

    if rows.is_empty() {
        println!("no commit contributions found on text days");
        return Ok(ExitCode::SUCCESS);
    }

    let max = rows
        .iter()
        .map(|row| row.commit_contributions.value)
        .max()
        .unwrap_or(0)
        .max(1);

    let mut table = Table::new();
    table.load_style(UTF8_FULL);
    table.set_header(vec!["Repository", "Commits", "Share", "Bar", "Layer"]);
    for row in &rows {
        table.add_row(vec![
            run.show(&row.repo),
            row.commit_contributions.value.to_string(),
            format!("{:.1}%", row.share.value * 100.0),
            bar(row, max),
            row.commit_contributions.provenance.as_str().to_string(),
        ]);
    }
    println!("{table}");

    let total: u32 = rows.iter().map(|row| row.commit_contributions.value).sum();
    println!();
    println!(
        "total {total} commit contributions across {} repositories",
        rows.len()
    );

    Ok(ExitCode::SUCCESS)
}

fn bar(row: &RepoContribution, max: u32) -> String {
    let width =
        (row.commit_contributions.value as f64 / max as f64 * BAR_WIDTH as f64).round() as usize;
    "█".repeat(width.max(1))
}
