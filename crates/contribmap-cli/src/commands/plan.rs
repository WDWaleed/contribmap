//! `contribmap plan` — what every text day still needs (M4.8).
//!
//! A report, never a write: the numbers belong to the tool, the explanation in
//! the plan file belongs to whoever knows why a date is full.
//!
//! The distinction that matters is `certain` against `projected`. `certain` is
//! what will count once the work on the default branch is pushed, and it is the
//! number to generate from; `projected` adds commits on branches, which may
//! never merge, and only warns that a day is at risk of overflowing.

use std::process::ExitCode;

use chrono::NaiveDate;
use comfy_table::{presets::UTF8_FULL, Table};
use contribmap_core::config;
use contribmap_core::plan::{self, Budget};
use owo_colors::OwoColorize;
use serde_json::json;

use crate::args::Global;
use crate::commands::context::Run;
use crate::Failure;

/// Runs `contribmap plan`.
pub fn run(
    global: &Global,
    loaded: &config::Loaded,
    today: NaiveDate,
    date: Option<NaiveDate>,
) -> Result<ExitCode, Failure> {
    let run = Run::build(global, loaded, today)?;
    let summary = plan::summarise(&run.budgets);

    if let Some(date) = date {
        let budget = run
            .budgets
            .iter()
            .find(|budget| budget.date == date)
            .ok_or_else(|| {
                Failure::Degraded(format!(
                    "{date} is not a text day of the {year} plan; use --year to change the year",
                    year = run.year
                ))
            })?;

        if global.json {
            println!(
                "{}",
                serde_json::to_string_pretty(&run.redacted_json(&day_json(budget)))
                    .unwrap_or_default()
            );
        } else {
            detail(budget);
        }
        return Ok(ExitCode::SUCCESS);
    }

    let with_activity: Vec<&Budget> = run
        .budgets
        .iter()
        .filter(|budget| budget.has_activity())
        .collect();

    if global.json {
        let value = json!({
            "schema_version": 1,
            "year": run.year,
            "target": run.config.target_contributions,
            "days": with_activity.iter().map(|budget| day_json(budget)).collect::<Vec<_>>(),
            "summary": {
                "text_days": summary.text_days,
                "full": summary.full,
                "short": summary.short,
                "over": summary.over,
                "at_risk": summary.at_risk,
                "remaining": summary.remaining,
                "first_text_day_owed_commits": summary.first_owed,
            },
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&run.redacted_json(&value)).unwrap_or_default()
        );
        return Ok(ExitCode::SUCCESS);
    }

    let colour = crate::use_colour(global.no_color);

    println!(
        "plan · {} · target {} · {} text days",
        run.year, run.config.target_contributions, summary.text_days
    );
    println!();

    if with_activity.is_empty() {
        println!("no text day has any activity yet");
    } else {
        let mut table = Table::new();
        table.load_style(UTF8_FULL);
        table.set_header(vec![
            "Date",
            "Glyph",
            "Actual",
            "Unpushed",
            "Pending",
            "Certain",
            "Projected",
            "Remaining",
            "State",
        ]);
        for budget in &with_activity {
            let remaining = budget
                .remaining()
                .map_or_else(|| "—".to_string(), |value| value.to_string());
            let state = budget.state().as_str();
            let state = match (colour, budget.state()) {
                (true, plan::BudgetState::Over) => state.red().to_string(),
                (true, plan::BudgetState::Short) => state.yellow().to_string(),
                (true, plan::BudgetState::Full) => state.green().to_string(),
                _ => state.to_string(),
            };
            let state = if budget.at_risk() {
                format!("{state} (at risk)")
            } else {
                state
            };

            table.add_row(vec![
                budget.date.to_string(),
                budget
                    .glyph
                    .map_or_else(String::new, |glyph| glyph.to_string()),
                budget
                    .actual
                    .map_or_else(|| "—".to_string(), |value| value.to_string()),
                budget.unpushed.to_string(),
                budget.pending.to_string(),
                budget
                    .certain()
                    .map_or_else(|| "—".to_string(), |value| value.to_string()),
                budget
                    .projected()
                    .map_or_else(|| "—".to_string(), |value| value.to_string()),
                remaining,
                state,
            ]);
        }
        println!("{table}");
    }

    println!();
    println!(
        "{} full · {} short · {} over · {} at risk · {} still needed",
        summary.full, summary.short, summary.over, summary.at_risk, summary.remaining
    );
    match summary.first_owed {
        Some(date) => println!("first text day owed commits  {date}"),
        None => println!("first text day owed commits  none"),
    }

    Ok(ExitCode::SUCCESS)
}

/// One day as the JSON contract describes it.
fn day_json(budget: &Budget) -> serde_json::Value {
    json!({
        "date": budget.date,
        "glyph": budget.glyph.map(|glyph| glyph.to_string()),
        "actual": budget.actual,
        "unpushed": budget.unpushed,
        "pending": budget.pending,
        "certain": budget.certain(),
        "projected": budget.projected(),
        "remaining": budget.remaining(),
        "remaining_if_merged": budget.remaining_if_merged(),
        "state": budget.state().as_str(),
        "at_risk": budget.at_risk(),
    })
}

/// One day, in full.
fn detail(budget: &Budget) {
    println!("{}", budget.date);
    println!(
        "glyph        {}",
        budget
            .glyph
            .map_or_else(|| "—".to_string(), |glyph| glyph.to_string())
    );
    println!("target       {}", budget.target);
    println!(
        "actual       {}",
        budget
            .actual
            .map_or_else(|| "unknown".to_string(), |value| value.to_string())
    );
    println!("unpushed     {}", budget.unpushed);
    println!("pending      {}", budget.pending);
    println!(
        "certain      {}",
        budget
            .certain()
            .map_or_else(|| "unknown".to_string(), |value| value.to_string())
    );
    println!(
        "projected    {}",
        budget
            .projected()
            .map_or_else(|| "unknown".to_string(), |value| value.to_string())
    );
    println!(
        "remaining    {}",
        budget
            .remaining()
            .map_or_else(|| "unknown".to_string(), |value| value.to_string())
    );
    println!("state        {}", budget.state().as_str());
    println!(
        "at risk      {}",
        if budget.at_risk() { "yes" } else { "no" }
    );
}
