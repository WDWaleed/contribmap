//! `contribmap repos` — what GitHub knows, what is cloned, and what is neither
//! (M4.1).

use std::collections::BTreeMap;
use std::process::ExitCode;

use chrono::NaiveDate;
use comfy_table::{presets::UTF8_FULL, Table};
use contribmap_core::config;
use contribmap_core::model::CommitState;
use serde_json::json;

use crate::args::Global;
use crate::commands::context;
use crate::Failure;

/// Runs `contribmap repos`.
pub fn run(
    global: &Global,
    loaded: &config::Loaded,
    today: NaiveDate,
) -> Result<ExitCode, Failure> {
    if loaded.config.source == contribmap_core::config::Source::Local {
        return Err(Failure::Degraded(
            "`repos` compares clones with GitHub; run it with --source both or github".to_string(),
        ));
    }

    let run = context::build(global, loaded, today)?;

    // Commits per clone, by state, so a row can show what was actually found.
    let mut by_clone: BTreeMap<String, BTreeMap<&'static str, usize>> = BTreeMap::new();
    for commit in &run.scan.commits {
        *by_clone
            .entry(commit.repo.display.clone())
            .or_default()
            .entry(commit.state.as_str())
            .or_default() += 1;
    }

    let matching = run.matching.as_ref();
    let mut rows: Vec<[String; 6]> = Vec::new();

    if let Some(matching) = matching {
        for entry in &matching.matched {
            let display = entry.clone.display();
            let states = by_clone.get(&display).cloned().unwrap_or_default();
            let counts = format!(
                "{} / {} / {}",
                states
                    .get(CommitState::OnRemoteDefaultBranch.as_str())
                    .copied()
                    .unwrap_or(0),
                states
                    .get(CommitState::Unpushed.as_str())
                    .copied()
                    .unwrap_or(0),
                states
                    .get(CommitState::Pending.as_str())
                    .copied()
                    .unwrap_or(0),
            );
            // A clone matched without a GitHub layer (`source = "local"`) has no
            // repository name to show and no confirmed default branch. Saying so
            // is better than printing a name nobody asked GitHub about.
            let (name, branch, layer) = match entry.repo.as_ref() {
                Some(repo) => (
                    repo.repo.name_with_owner.clone(),
                    repo.default_branch
                        .clone()
                        .unwrap_or_else(|| "—".to_string()),
                    "matched".to_string(),
                ),
                None => (
                    "no GitHub layer".to_string(),
                    "—".to_string(),
                    "local only".to_string(),
                ),
            };
            rows.push([
                display,
                name,
                branch,
                entry
                    .clone
                    .remote
                    .as_ref()
                    .map_or_else(|| "—".to_string(), |(name, _)| name.clone()),
                counts,
                layer,
            ]);
        }
        for clone in &matching.unmatched_local {
            let display = clone.display();
            let states = by_clone.get(&display).cloned().unwrap_or_default();
            let counts = format!(
                "{} / {} / {}",
                states
                    .get(CommitState::OnRemoteDefaultBranch.as_str())
                    .copied()
                    .unwrap_or(0),
                states
                    .get(CommitState::Unpushed.as_str())
                    .copied()
                    .unwrap_or(0),
                states
                    .get(CommitState::Pending.as_str())
                    .copied()
                    .unwrap_or(0),
            );
            rows.push([
                display,
                "not on GitHub".to_string(),
                "—".to_string(),
                clone
                    .remote
                    .as_ref()
                    .map_or_else(|| "—".to_string(), |(name, _)| name.clone()),
                counts,
                "unmatched".to_string(),
            ]);
        }
    }
    rows.sort_by(|left, right| left[0].cmp(&right[0]));

    let not_cloned: Vec<String> = matching
        .map(|matching| {
            matching
                .not_cloned
                .iter()
                .map(|key| key.0.clone())
                .collect()
        })
        .unwrap_or_default();

    if global.json {
        let value = json!({
            "schema_version": 1,
            "available": matching.is_some_and(|matching| matching.available),
            "repositories": rows.iter().map(|row| json!({
                "clone": row[0],
                "github": if row[1] == "not on GitHub" { serde_json::Value::Null } else { json!(row[1]) },
                "default_branch": row[2],
                "remote": row[3],
                "commits": row[4],
                "state": row[5],
            })).collect::<Vec<_>>(),
            "not_cloned": not_cloned,
            "scan_errors": run.scan.walk_errors,
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&run.redacted_json(&value)).unwrap_or_default()
        );
        return Ok(ExitCode::SUCCESS);
    }

    let mut table = Table::new();
    table.load_style(UTF8_FULL);
    table.set_header(vec![
        "Clone",
        "GitHub",
        "Default ref",
        "Remote",
        "on / unpushed / pending",
        "State",
    ]);
    for row in &rows {
        let shown: Vec<String> = row.iter().map(|cell| run.show(cell)).collect();
        table.add_row(shown);
    }
    println!("{table}");

    if !not_cloned.is_empty() {
        println!();
        println!("not cloned ({}):", not_cloned.len());
        for repo in &not_cloned {
            println!("  {}", run.show(repo));
        }
    }

    if !run.scan.walk_errors.is_empty() {
        println!();
        println!("scan errors ({}):", run.scan.walk_errors.len());
        for error in &run.scan.walk_errors {
            println!("  {}", run.show(error));
        }
    }

    Ok(ExitCode::SUCCESS)
}
