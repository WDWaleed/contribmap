//! `contribmap export` — the report as a file (M4.5).
//!
//! JSON is the `YearReport` verbatim, so it is the same document every other
//! consumer reads (D15). CSV is one row per day, wide rather than nested, for a
//! spreadsheet. Neither overwrites an existing file without `--force`.

use std::process::ExitCode;

use chrono::NaiveDate;
use contribmap_core::config;

use crate::args::{ExportFormat, Global};
use crate::commands::context::{self, Run};
use crate::Failure;

/// The CSV header, in the order the plan asks for.
const HEADER: &str = "date,role,actual,actual_level,api_commits,on_remote_default_branch,\
unpushed,pending,unreflected,uncertain,projected,projected_level,provenance";

/// Runs `contribmap export`.
pub fn run(
    global: &Global,
    loaded: &config::Loaded,
    today: NaiveDate,
    format: ExportFormat,
    out: Option<std::path::PathBuf>,
    force: bool,
) -> Result<ExitCode, Failure> {
    let run = context::build(global, loaded, today)?;

    let body = match format {
        ExportFormat::Json => {
            // Unredacted, the document is the `YearReport` exactly as declared —
            // the order the golden and `/api/year` carry. Redaction walks the
            // parsed value, which puts the keys in name order (docs/site/src/reference/api.md).
            if run.config.redact {
                let document =
                    run.redacted_json(&serde_json::to_value(run.report()).unwrap_or_default());
                serde_json::to_string_pretty(&document).unwrap_or_default() + "\n"
            } else {
                contribmap_core::report::to_json(&run.report()).unwrap_or_default()
            }
        }
        ExportFormat::Csv => csv(&run),
    };

    match out {
        Some(path) => {
            if path.exists() && !force {
                return Err(Failure::Write(
                    path.display().to_string(),
                    "already exists; pass --force to overwrite it".to_string(),
                ));
            }
            std::fs::write(&path, body)
                .map_err(|error| Failure::Write(path.display().to_string(), error.to_string()))?;
            eprintln!("wrote {}", path.display());
        }
        None => print!("{body}"),
    }

    Ok(ExitCode::SUCCESS)
}

fn csv(run: &Run) -> String {
    let mut out = String::from(HEADER);
    out.push('\n');

    for view in run.views.days.values() {
        let role = match run.plan.role(view.date) {
            contribmap_core::plan::Role::Text { .. } => "text",
            contribmap_core::plan::Role::Background { .. } => "background",
            contribmap_core::plan::Role::Unplanned => "unplanned",
        };
        let (actual, level) = view
            .actual
            .as_ref()
            .map_or(("".to_string(), "".to_string()), |day| {
                (day.count.to_string(), day.level.as_str().to_string())
            });
        out.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{},{},{},projection\n",
            view.date,
            role,
            actual,
            level,
            view.api_commits
                .map_or_else(String::new, |value| value.to_string()),
            view.local.on_remote_default_branch,
            view.local.unpushed,
            view.local.pending,
            view.local
                .unreflected
                .map_or_else(String::new, |value| value.to_string()),
            view.uncertain_count,
            view.projected_count,
            view.level.level(),
        ));
    }

    out
}

/// The CSV body, for tests.
#[cfg(test)]
#[must_use]
pub fn header() -> &'static str {
    HEADER
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_header_names_every_column_it_writes() {
        let columns: Vec<&str> = header().split(',').collect();
        assert_eq!(columns.len(), 13);
        assert_eq!(columns[0], "date");
        assert_eq!(columns[12], "provenance");
    }
}
