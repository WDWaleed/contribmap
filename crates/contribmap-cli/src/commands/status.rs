//! `contribmap status` — the at-a-glance answer (M4.2).
//!
//! One screen that says whether the plan is being met, what is about to go
//! wrong, and what to do next. Every projected figure is labelled as one; every
//! degraded input is named rather than averaged away.

use std::process::ExitCode;

use chrono::{NaiveDate, Utc};
use comfy_table::{presets::UTF8_FULL, Table};
use contribmap_core::analysis::{Severity, TargetStatus};
use contribmap_core::calendar::GhLevel;
use contribmap_core::config;
use contribmap_core::report;
use owo_colors::OwoColorize;
use serde_json::json;

use crate::args::Global;
use crate::commands::context::{self, Run};
use crate::Failure;

/// Runs `contribmap status`.
pub fn run(
    global: &Global,
    loaded: &config::Loaded,
    today: NaiveDate,
) -> Result<ExitCode, Failure> {
    let run = context::build(global, loaded, today)?;
    let colour = crate::use_colour(global.no_color);

    if global.json {
        let report = run.report();
        let value = json!({
            "schema_version": 1,
            "year": run.year,
            "source": run.config.source.as_str(),
            "target": run.config.target_contributions,
            "model": {
                "name": run.config.projection.model.as_str(),
                "historical_fit": run.calibration.as_ref().and_then(|c| c.historical_fit),
                "holdout_fit": run.calibration.as_ref().and_then(|c| c.holdout_fit),
                "estimate": true,
            },
            "summary": report.summary,
            "contribution_types": run.types.as_ref().map(|types| {
                let mut rows: Vec<serde_json::Value> =
                    contribmap_core::github::ContributionType::ALL
                        .iter()
                        .map(|kind| {
                            json!({
                                "kind": kind.key(),
                                "label": kind.label(),
                                "count": types.itemised_total(*kind),
                                "completeness": types.completeness(*kind).as_str(),
                            })
                        })
                        .collect();
                rows.push(json!({
                    "kind": "all_types",
                    "label": "all types",
                    "count": types.itemised_total_all(),
                    "completeness": if types.is_complete() { "complete" } else { "floor" },
                }));
                rows
            }),
            "warnings": report.warnings,
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&run.redacted_json(&value)).unwrap_or_default()
        );
        return Ok(ExitCode::SUCCESS);
    }

    header(&run, colour);
    progress(&run, colour);
    contribution_types(&run);
    warnings(&run, colour);
    next_steps(&run);
    footer(&run, colour);

    Ok(ExitCode::SUCCESS)
}

fn header(run: &Run, colour: bool) {
    let model = run.config.projection.model.as_str();
    let fit = run.calibration.as_ref().map_or_else(
        || "no calibration".to_string(),
        |calibration| {
            let historical = calibration
                .historical_fit
                .map_or_else(|| "—".to_string(), |fit| format!("{fit:.2}"));
            let holdout = calibration
                .holdout_fit
                .map_or_else(|| "—".to_string(), |fit| format!("{fit:.2}"));
            format!("historical {historical}, holdout {holdout}")
        },
    );

    let layers = match run.config.source {
        contribmap_core::config::Source::Both => "GitHub + local clones",
        contribmap_core::config::Source::Github => "GitHub only",
        contribmap_core::config::Source::Local => "local clones only (commit-only)",
    };

    let age = run.fetched_at.map_or_else(
        || "no GitHub data".to_string(),
        |fetched| {
            let minutes = (Utc::now() - fetched).num_minutes().max(0);
            if minutes < 1 {
                "fetched just now".to_string()
            } else {
                format!("fetched {minutes} min ago")
            }
        },
    );
    let stale = run.actual.as_ref().is_some_and(|actual| actual.stale);
    let age = if stale {
        if colour {
            format!("{} (stale)", age.yellow())
        } else {
            format!("{age} (stale)")
        }
    } else {
        age
    };

    println!(
        "{} · {} · {}",
        format!("contribmap {}", env!("CARGO_PKG_VERSION")).bold(),
        run.year,
        layers
    );
    println!(
        "target {} · model {model} (projected; {fit}) · {age}",
        run.config.target_contributions
    );
    println!();
}

fn progress(run: &Run, colour: bool) {
    let summary = &run.analysis.summary;
    let mut table = Table::new();
    table.load_style(UTF8_FULL);
    table.set_header(vec!["Text days", "Count"]);
    table.add_row(vec!["total".to_string(), summary.text_days.to_string()]);
    table.add_row(vec!["met".to_string(), summary.met.to_string()]);
    table.add_row(vec!["short".to_string(), summary.short.to_string()]);
    table.add_row(vec![
        "still needed".to_string(),
        summary.shortfall.to_string(),
    ]);

    // How many text days already sit at GitHub's own top level.
    let at_top = run
        .views
        .days
        .values()
        .filter(|view| {
            run.plan.role(view.date).is_text()
                && view
                    .actual
                    .as_ref()
                    .is_some_and(|actual| actual.level == GhLevel::FourthQuartile)
        })
        .count();
    table.add_row(vec![
        "at GitHub's top level".to_string(),
        at_top.to_string(),
    ]);
    table.add_row(vec![
        "stray days".to_string(),
        summary.stray_days.to_string(),
    ]);
    println!("{table}");

    if colour && summary.short > 0 {
        println!(
            "{}",
            format!(
                "{} text days still need {} contributions",
                summary.short, summary.shortfall
            )
            .yellow()
        );
    }
    println!();
}

/// The year's non-commit contributions, by type (M7.3).
///
/// `status` has no per-day rows to hang an "all types" column on, so the column
/// is a row here: one line per type, then the total across all of them. That
/// total is the sum of the per-type floors, so it is a floor too unless every
/// type came back complete — which is why its completeness column says so.
fn contribution_types(run: &Run) {
    let Some(types) = run.types.as_ref() else {
        return;
    };

    let mut table = Table::new();
    table.load_style(UTF8_FULL);
    table.set_header(vec!["Contribution type", "Itemised", "Completeness"]);
    for kind in contribmap_core::github::ContributionType::ALL {
        table.add_row(vec![
            kind.label().to_string(),
            types.itemised_total(kind).to_string(),
            types.completeness(kind).as_str().to_string(),
        ]);
    }
    table.add_row(vec![
        "all types".to_string(),
        types.itemised_total_all().to_string(),
        if types.is_complete() {
            "complete".to_string()
        } else {
            "floor".to_string()
        },
    ]);
    println!("{table}");
    println!();
}

fn warnings(run: &Run, colour: bool) {
    if run.analysis.warnings.is_empty() {
        println!("no warnings");
        println!();
        return;
    }

    let mut table = Table::new();
    table.load_style(UTF8_FULL);
    table.set_header(vec!["Severity", "Id", "Message"]);
    for warning in &run.analysis.warnings {
        let severity = warning.severity.as_str();
        let severity = match (colour, warning.severity) {
            (true, Severity::Critical) => severity.red().to_string(),
            (true, Severity::Warning) => severity.yellow().to_string(),
            _ => severity.to_string(),
        };
        table.add_row(vec![
            severity,
            warning.id.to_string(),
            warning.message.clone(),
        ]);
    }
    println!("{table}");

    if run.analysis.any_unreliable() {
        println!(
            "note: some of the above rest on stale data or an incomplete scan; \
             they are reported as unknown, not as a pass"
        );
    }
    println!();
}

fn next_steps(run: &Run) {
    let summary = &run.analysis.summary;

    match summary.latest_text_day {
        Some(date) => {
            let actual = run
                .views
                .days
                .get(&date)
                .and_then(|view| view.actual.as_ref())
                .map_or_else(|| "—".to_string(), |actual| actual.count.to_string());
            print!("latest text day with contributions  {date} ({actual} actual)");
            match run.views.days.get(&date).and_then(report::last_commit) {
                Some(commit) => {
                    println!(", last commit {} at {}", commit.repo, commit.authored_at);
                }
                None => {
                    println!(", API day-level only (no clone holds it)");
                }
            }
        }
        None => println!("latest text day with contributions  none"),
    }

    match summary.next_text_day {
        Some(date) => {
            let projected = run
                .views
                .days
                .get(&date)
                .map_or(0, |view| view.projected_count);
            println!(
                "first text day still owed commits    {date} ({projected} of {} projected)",
                run.config.target_contributions
            );
        }
        None => println!("first text day still owed commits    none"),
    }

    // The nearest short text day, if the summary's next day is not it.
    if let Some((date, needed)) = run
        .analysis
        .days
        .iter()
        .filter_map(|(date, status)| match status {
            contribmap_core::analysis::DayStatus::Text {
                target: TargetStatus::Short { needed } | TargetStatus::Missing { needed },
                ..
            } => Some((*date, *needed)),
            _ => None,
        })
        .next()
    {
        println!("next shortfall                        {date} needs {needed}");
    }
    println!();
}

fn footer(run: &Run, colour: bool) {
    let ignored: usize = run.scan.repos.iter().map(|repo| repo.ignored_email).sum();
    let future: usize = run
        .views
        .days
        .values()
        .map(|view| view.local.future as usize)
        .sum();
    let not_cloned = run
        .matching
        .as_ref()
        .map_or(0, |matching| matching.not_cloned.len());

    let mut line =
        format!("ignored by e-mail {ignored} · future-dated {future} · not cloned {not_cloned}");
    if not_cloned > 0 && colour {
        line.push_str(" · some days may be under-counted");
    }
    println!("{line}");
}
