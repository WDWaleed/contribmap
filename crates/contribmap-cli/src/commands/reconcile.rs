//! `contribmap reconcile` — local commits against the API's counts, like for
//! like (M4.3).
//!
//! The three totals are never netted (D9): what the calendar counts, what the
//! API attributes to repositories, and the part no repository explains are
//! different quantities and are shown side by side.

use std::process::ExitCode;

use chrono::NaiveDate;
use comfy_table::{presets::UTF8_FULL, Table};
use contribmap_core::config;
use contribmap_core::reconcile::{self, DayClass};
use contribmap_core::report;
use owo_colors::OwoColorize;

use crate::args::Global;
use crate::commands::context::Run;
use crate::Failure;

/// Runs `contribmap reconcile`.
pub fn run(
    global: &Global,
    loaded: &config::Loaded,
    today: NaiveDate,
) -> Result<ExitCode, Failure> {
    let run = Run::build(global, loaded, today)?;
    let document = report::Reconciliation::build(&run.reconciliation);

    if global.json {
        println!(
            "{}",
            report::to_json(&document).unwrap_or_else(|_| "{}".to_string())
        );
        return Ok(ExitCode::SUCCESS);
    }

    let colour = crate::use_colour(global.no_color);

    println!("reconciliation · {}", run.year);
    println!();
    println!(
        "calendar       {}   what GitHub counts",
        document.totals.actual.value
    );
    println!(
        "api commits    {}   what the API attributes to repositories",
        document.totals.api_commits.value
    );
    println!(
        "not itemised   {}   the part no repository explains",
        document.totals.non_itemised.value
    );
    println!();
    println!(
        "repositories   api higher {} · local higher {} · unknown {}",
        document.counts.api_higher.value,
        document.counts.local_higher.value,
        document.counts.unknown.value
    );

    if let Some(note) = reconcile::not_cloned_note(&run.not_cloned_keys()) {
        println!("{note}");
    }

    let mismatches: Vec<_> = document
        .repos
        .iter()
        .filter(|repo| repo.class != DayClass::Equal.as_str())
        .collect();

    println!();
    if mismatches.is_empty() {
        println!("every compared repository agrees with the API");
        return Ok(ExitCode::SUCCESS);
    }

    let mut table = Table::new();
    table.load_style(UTF8_FULL);
    table.set_header(vec![
        "Date",
        "Repository",
        "Local",
        "API",
        "Delta",
        "Class",
        "Hints",
    ]);
    for repo in &mismatches {
        let class = match (colour, repo.class) {
            (true, "local_higher") => repo.class.yellow().to_string(),
            (true, "api_higher") => repo.class.cyan().to_string(),
            (true, "unknown") => repo.class.dimmed().to_string(),
            _ => repo.class.to_string(),
        };
        table.add_row(vec![
            repo.date.to_string(),
            run.show(&repo.repo),
            repo.local_on_default.value.to_string(),
            repo.api_commits
                .as_ref()
                .map_or_else(|| "—".to_string(), |stat| stat.value.to_string()),
            repo.raw_delta
                .as_ref()
                .map_or_else(|| "—".to_string(), |stat| stat.value.to_string()),
            class,
            repo.reason_hint.join(", "),
        ]);
    }
    println!("{table}");

    if !document.note.as_deref().unwrap_or("").is_empty() {
        println!("{}", document.note.as_deref().unwrap_or(""));
    }

    Ok(ExitCode::SUCCESS)
}

impl Run {
    /// The repositories the API counts that no clone holds.
    #[must_use]
    fn not_cloned_keys(&self) -> Vec<contribmap_core::model::RepoKey> {
        self.matching
            .as_ref()
            .map(|matching| matching.not_cloned.clone())
            .unwrap_or_default()
    }
}
