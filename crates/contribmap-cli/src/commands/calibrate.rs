//! `contribmap calibrate` — how well each model reproduces GitHub's levels
//! (M4.5).
//!
//! The two fits answer different questions and are never merged: the historical
//! fit says how well the chosen model does on the days it was chosen from, and
//! the holdout fit says how well the *procedure* does on days it never saw. The
//! second is the one that means anything about next year.

use std::process::ExitCode;

use chrono::NaiveDate;
use comfy_table::{presets::UTF8_FULL, Table};
use contribmap_core::calibrate::Status;
use contribmap_core::config;
use serde_json::json;

use crate::args::Global;
use crate::commands::context::Run;
use crate::Failure;

/// Runs `contribmap calibrate`.
pub fn run(
    global: &Global,
    loaded: &config::Loaded,
    today: NaiveDate,
) -> Result<ExitCode, Failure> {
    let run = Run::build(global, loaded, today)?;

    let Some(calibration) = run.calibration.as_ref() else {
        return Err(Failure::Degraded(
            "calibration needs GitHub's calendar; run with --source both or github".to_string(),
        ));
    };

    if global.json {
        let value = json!({
            "schema_version": 1,
            "year": run.year,
            "chosen": calibration.model_name,
            "historical_fit": calibration.historical_fit,
            "holdout_fit": calibration.holdout_fit,
            "n_historical": calibration.n_historical,
            "n_train": calibration.n_train,
            "n_holdout": calibration.n_holdout,
            "status": calibration.status.as_str(),
            "max_count": calibration.max_count,
            "candidates": calibration.candidates.iter().map(|candidate| json!({
                "name": candidate.name,
                "fit": candidate.fit,
                "days": candidate.days,
            })).collect::<Vec<_>>(),
            "confusion": calibration.confusion.iter().map(|row| json!({
                "github": row.github,
                "model": row.model,
                "days": row.days,
            })).collect::<Vec<_>>(),
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&run.redacted_json(&value)).unwrap_or_default()
        );
        return Ok(ExitCode::SUCCESS);
    }

    println!("calibration · {}", run.year);
    println!();
    println!("chosen        {}", run.show(&calibration.model_name));
    println!(
        "historical    {}  ({} active days)",
        fit(calibration.historical_fit),
        calibration.n_historical
    );
    println!(
        "holdout       {}  ({} train / {} held back)",
        fit(calibration.holdout_fit),
        calibration.n_train,
        calibration.n_holdout
    );
    println!("highest count {}", calibration.max_count);

    match calibration.status {
        Status::Ok => {}
        Status::HoldoutUnavailable => {
            println!();
            println!(
                "note: too few active days to hold any back, so the holdout fit is not \
                 available and the historical fit is the only one — it is an in-sample \
                 number and flatters the model"
            );
        }
        Status::InsufficientData => {
            println!();
            println!("note: too few active days to calibrate anything");
        }
    }

    if !calibration.candidates.is_empty() {
        println!();
        let mut table = Table::new();
        table.load_style(UTF8_FULL);
        table.set_header(vec!["Model", "Fit", "Days"]);
        for candidate in &calibration.candidates {
            table.add_row(vec![
                run.show(&candidate.name),
                format!("{:.3}", candidate.fit),
                candidate.days.to_string(),
            ]);
        }
        println!("{table}");
    }

    if !calibration.confusion.is_empty() {
        println!();
        let mut table = Table::new();
        table.load_style(UTF8_FULL);
        table.set_header(vec!["GitHub", "Model", "Days"]);
        for row in &calibration.confusion {
            table.add_row(vec![
                row.github.to_string(),
                row.model.to_string(),
                row.days.to_string(),
            ]);
        }
        println!("{table}");
    }

    Ok(ExitCode::SUCCESS)
}

fn fit(value: Option<f64>) -> String {
    value.map_or_else(|| "—".to_string(), |fit| format!("{fit:.3}"))
}
