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
use crate::commands::context;
use crate::Failure;

/// How wide the bar may grow.
const BAR_WIDTH: usize = 30;

/// Runs `contribmap distribution`.
pub fn run(
    global: &Global,
    loaded: &config::Loaded,
    today: NaiveDate,
) -> Result<ExitCode, Failure> {
    let run = context::build(global, loaded, today)?;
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

    all_types(&run);

    Ok(ExitCode::SUCCESS)
}

/// Contributions per repository across every type, not just commits (M7.3).
///
/// Deliberately a second table rather than extra columns: the first one is
/// commit-only by construction (D14) and mixing the layers would let a reader
/// add a review to a commit total. This table is itemised-only, so its numbers
/// are floors wherever a type could not be read in full, and the header line
/// says which types those are.
fn all_types(run: &context::Run) {
    use std::collections::BTreeMap;

    use contribmap_core::github::repos::BreakdownCompleteness;
    use contribmap_core::github::ContributionType;

    let Some(types) = run.types.as_ref() else {
        return;
    };
    if types.contributions.is_empty() {
        return;
    }

    let mut by_repo: BTreeMap<&str, [u32; 4]> = BTreeMap::new();
    for item in &types.contributions {
        let slot = item.kind.slot();
        let counts = by_repo.entry(item.repo.as_str()).or_insert([0_u32; 4]);
        counts[slot] = counts[slot].saturating_add(1);
    }

    let mut rows: Vec<(&str, [u32; 4], u32)> = by_repo
        .into_iter()
        .map(|(repo, counts)| (repo, counts, counts.iter().copied().sum()))
        .collect();
    rows.sort_by(|left, right| right.2.cmp(&left.2).then_with(|| left.0.cmp(right.0)));

    let states = ContributionType::ALL
        .iter()
        .map(|kind| {
            let state = types.completeness(*kind);
            if state == BreakdownCompleteness::Complete {
                kind.label().to_string()
            } else {
                format!("{} [{}]", kind.label(), state.as_str())
            }
        })
        .collect::<Vec<_>>()
        .join(" · ");

    println!();
    println!("all contribution types by repository · itemised only · {states}");
    println!();

    let mut table = Table::new();
    table.load_style(UTF8_FULL);
    table.set_header(vec![
        "Repository",
        "Issues",
        "Pull requests",
        "Reviews",
        "Repositories",
        "All types",
    ]);
    for (repo, counts, total) in &rows {
        table.add_row(vec![
            run.show(repo),
            counts[0].to_string(),
            counts[1].to_string(),
            counts[2].to_string(),
            counts[3].to_string(),
            total.to_string(),
        ]);
    }
    println!("{table}");

    let total: u32 = rows.iter().map(|row| row.2).sum();
    println!();
    println!(
        "total {total} itemised contributions across {} repositories",
        rows.len()
    );
}

fn bar(row: &RepoContribution, max: u32) -> String {
    let width =
        (row.commit_contributions.value as f64 / max as f64 * BAR_WIDTH as f64).round() as usize;
    "█".repeat(width.max(1))
}
