//! `contribmap text-days` — one row per text day (M4.3).

use std::process::ExitCode;

use chrono::NaiveDate;
use comfy_table::{presets::UTF8_FULL, Table};
use contribmap_core::analysis::DayStatus;
use contribmap_core::config;
use serde_json::json;

use crate::args::Global;
use crate::commands::context::Run;
use crate::Failure;

/// Runs `contribmap text-days`.
pub fn run(
    global: &Global,
    loaded: &config::Loaded,
    today: NaiveDate,
) -> Result<ExitCode, Failure> {
    let run = Run::build(global, loaded, today)?;

    let mut rows = Vec::new();
    for view in run.views.days.values() {
        if !run.plan.role(view.date).is_text() {
            continue;
        }
        let glyph = run.plan.role(view.date).glyph().unwrap_or(' ');
        let status = run
            .analysis
            .days
            .get(&view.date)
            .cloned()
            .unwrap_or(DayStatus::Quiet);
        let target_status = match &status {
            DayStatus::Text { target, .. } => target.as_str(),
            _ => "—",
        };
        let level_status = match &status {
            DayStatus::Text { level, .. } => level.as_str(),
            _ => "—",
        };
        let actual = view
            .actual
            .as_ref()
            .map_or_else(|| "—".to_string(), |actual| actual.count.to_string());
        let top_repo = run
            .breakdown
            .as_ref()
            .and_then(|breakdown| breakdown.repos_on(view.date))
            .and_then(|repos| {
                repos
                    .iter()
                    .max_by_key(|row| row.commit_count)
                    .map(|row| format!("{} ({})", row.repo.name_with_owner, row.commit_count))
            })
            .unwrap_or_else(|| "—".to_string());

        rows.push(json!({
            "date": view.date,
            "glyph": glyph.to_string(),
            "actual": view.actual.as_ref().map(|actual| actual.count),
            "projected": view.projected_count,
            "target": run.config.target_contributions,
            "level": view.level.level(),
            "target_status": target_status,
            "level_status": level_status,
            "top_repository": if top_repo == "—" { serde_json::Value::Null } else { json!(top_repo) },
            "warnings": run.analysis.warnings.iter()
                .filter(|warning| warning.date == Some(view.date))
                .map(|warning| warning.id)
                .collect::<Vec<_>>(),
            "actual_text": actual,
        }));
    }

    if global.json {
        let value = json!({
            "schema_version": 1,
            "year": run.year,
            "target": run.config.target_contributions,
            "text_days": rows,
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
        "Date",
        "Glyph",
        "Actual",
        "Projected",
        "Target",
        "Level",
        "Target status",
        "Level status",
        "Top repository",
    ]);
    for row in &rows {
        table.add_row(vec![
            row["date"].as_str().unwrap_or("").to_string(),
            row["glyph"].as_str().unwrap_or("").to_string(),
            row["actual_text"].as_str().unwrap_or("—").to_string(),
            row["projected"].as_u64().unwrap_or(0).to_string(),
            row["target"].as_u64().unwrap_or(0).to_string(),
            row["level"].as_u64().unwrap_or(0).to_string(),
            row["target_status"].as_str().unwrap_or("—").to_string(),
            row["level_status"].as_str().unwrap_or("—").to_string(),
            run.show(row["top_repository"].as_str().unwrap_or("—")),
        ]);
    }
    println!("{table}");

    Ok(ExitCode::SUCCESS)
}
