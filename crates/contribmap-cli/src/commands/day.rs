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
use crate::commands::context::Run;
use crate::Failure;

/// Runs `contribmap day`.
pub fn run(
    global: &Global,
    loaded: &config::Loaded,
    today: NaiveDate,
    date: NaiveDate,
) -> Result<ExitCode, Failure> {
    let run = Run::build(global, loaded, today)?;
    let view = run.view(date).ok_or_else(|| {
        Failure::Degraded(format!(
            "{date} is outside the {year} plan; use --year to change the year",
            year = run.year
        ))
    })?;
    let detail = DayDetail::build(view, run.breakdown.as_ref(), &run.reconciliation);

    if global.json {
        println!(
            "{}",
            report::to_json(&detail).unwrap_or_else(|_| "{}".to_string())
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
        if projected.incomplete {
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
