//! `contribmap day` — one day in full (M4.3).
//!
//! GitHub's figures first, then the API's per-repository split, then the clone's
//! commits, then the projection if it disagrees. The order is the point: the
//! layers never mix, so a projected number is never read as an actual one.

use std::process::ExitCode;

use chrono::NaiveDate;
use comfy_table::{presets::UTF8_FULL, Table};
use contribmap_core::config;
use contribmap_core::report::{self, DayDetail};
use owo_colors::OwoColorize;

use crate::args::Global;
use crate::commands::context;
use crate::Failure;

/// Runs `contribmap day`.
pub fn run(
    global: &Global,
    loaded: &config::Loaded,
    today: NaiveDate,
    date: NaiveDate,
) -> Result<ExitCode, Failure> {
    let run = context::build(global, loaded, today)?;
    let view = run.view(date).ok_or_else(|| {
        Failure::Degraded(format!(
            "{date} is outside the {year} plan; use --year to change the year",
            year = run.year
        ))
    })?;
    let detail = DayDetail::build(
        view,
        run.breakdown.as_ref(),
        run.types.as_ref(),
        &run.reconciliation,
    );

    if global.json {
        // The itemisation puts issue and pull-request titles and urls in this
        // document, so it goes through the redactor like every other --json
        // path (M7.3).
        let value = serde_json::to_value(&detail).unwrap_or_default();
        println!(
            "{}",
            report::to_json(&run.redacted_json(&value)).unwrap_or_else(|_| "{}".to_string())
        );
        return Ok(ExitCode::SUCCESS);
    }

    let colour = crate::use_colour(global.no_color);
    println!("{}", date);
    println!("role         {}", detail.role);

    match &detail.actual {
        Some(actual) => {
            println!(
                "actual       {} · {} · {}  (provenance github)",
                actual.count, actual.level, actual.color
            );
        }
        None => println!("actual       unknown (no GitHub data for this day)"),
    }
    if let Some(count) = detail.api_commits {
        println!("api commits  {count}");
    }
    if let Some(remainder) = detail.not_itemised {
        println!("not itemised {remainder}  (contributions no repository explains)");
    }
    by_type(&run, &detail);

    if !detail.repos_api.is_empty() {
        println!();
        let mut table = Table::new();
        table.load_style(UTF8_FULL);
        table.set_header(vec!["Repository (API)", "Commits"]);
        for repo in &detail.repos_api {
            table.add_row(vec![repo.repo.clone(), repo.commit_count.to_string()]);
        }
        println!("{table}");
    }

    println!();
    if detail.local.repos.is_empty() {
        println!("local        no commits found in any clone");
    } else {
        for repo in &detail.local.repos {
            println!("local · {}", run.show(&repo.repo));
            for commit in &repo.commits {
                let mut markers = Vec::new();
                if commit.state != "on_remote_default_branch" {
                    markers.push(commit.state.to_string());
                }
                if commit.eligibility != "eligible" {
                    markers.push(format!(
                        "{}({})",
                        commit.eligibility,
                        commit.eligibility_reasons.join(",")
                    ));
                }
                if commit.future {
                    markers.push("future".to_string());
                }
                let marker = if markers.is_empty() {
                    String::new()
                } else {
                    format!(" [{}]", markers.join(" "))
                };
                let line = format!(
                    "  {} {} {} {} {}",
                    &commit.authored_at[11..19],
                    &commit.sha[..7],
                    run.show(&commit.source_ref),
                    run.show(&crate::commands::context::clip(&commit.subject, 60)),
                    marker
                );
                println!(
                    "{}",
                    if colour {
                        line.dimmed().to_string()
                    } else {
                        line
                    }
                );
            }
        }
    }

    if let Some(last) = &detail.local.last_commit {
        println!();
        println!(
            "last commit  {} {} {}",
            run.show(&last.repo),
            &last.sha[..7],
            last.authored_at
        );
    } else {
        println!();
        println!("last commit  none — API day-level only");
    }

    println!();
    let projected = &detail.projected;
    if detail
        .actual
        .as_ref()
        .is_none_or(|actual| actual.count != projected.count)
    {
        println!(
            "projected    {} · level {}  (provenance projection; uncertain {})",
            projected.count, projected.level, projected.uncertain
        );
        // A commit-only run has no GitHub layer at all, so "could not be read in
        // full" would describe a failure that did not happen; the line below
        // says the true reason instead.
        if projected.incomplete && !projected.commits_only {
            println!("             incomplete: a matched repository could not be read in full");
        }
        if projected.commits_only {
            println!("             commit-only: no GitHub layer in this run");
        }
    } else {
        println!("projected    agrees with the actual count");
    }

    println!();
    println!(
        "reconciliation  {} ({} repositories compared)",
        detail.reconciliation.day_class,
        detail.reconciliation.repos.len()
    );
    for repo in &detail.reconciliation.repos {
        println!(
            "  {} local {} · api {} · delta {} · {}",
            run.show(&repo.repo),
            repo.local_on_default.value,
            repo.api_commits
                .as_ref()
                .map_or_else(|| "—".to_string(), |stat| stat.value.to_string()),
            repo.raw_delta
                .as_ref()
                .map_or_else(|| "—".to_string(), |stat| stat.value.to_string()),
            repo.class
        );
    }

    Ok(ExitCode::SUCCESS)
}

/// The day's non-commit contributions, by type (M7.3).
///
/// A type that is not complete prints its count as a floor with the state in
/// brackets, because a floor read as a total is exactly the mistake the
/// completeness model exists to prevent. The remainder prints only when the
/// itemisation can speak for the whole day; otherwise it says it cannot, rather
/// than printing a number that looks like one.
fn by_type(run: &context::Run, detail: &DayDetail) {
    let Some(by_type) = &detail.by_type else {
        return;
    };

    println!();
    let mut summary = Vec::new();
    for row in &by_type.counts {
        let note = if row.completeness == "complete" {
            String::new()
        } else {
            format!(" [{}]", row.completeness)
        };
        summary.push(format!("{} {}{note}", row.label, row.count));
    }
    println!("by type      {}", summary.join(" · "));

    if detail.not_itemised.is_some() {
        match by_type.unattributed {
            Some(unattributed) => println!(
                "             unattributed {unattributed}  (contributions no type explains)"
            ),
            None => println!(
                "             unattributed unknown  (a type is incomplete, or the itemisation over-counts)"
            ),
        }
    }

    if !by_type.items.is_empty() {
        println!();
        let mut table = Table::new();
        table.load_style(UTF8_FULL);
        table.set_header(vec!["Type", "Repository", "Title"]);
        for item in &by_type.items {
            let label = by_type
                .counts
                .iter()
                .find(|row| row.kind == item.kind)
                .map_or(item.kind, |row| row.label);
            table.add_row(vec![
                label.to_string(),
                run.show(&item.repo),
                run.show(&item.title),
            ]);
        }
        println!("{table}");
    }
}
