//! `contribmap check` — a gate that can be wired into a hook (M4.5).
//!
//! Exit codes follow D23 and the precedence in D13:
//!
//! * **3** when a critical warning is *definite* — it does not depend on stale
//!   data, an incomplete scan or an incomplete breakdown;
//! * **4** when any decision is *unknown*, because an answer that rests on a
//!   degraded input is neither a pass nor a failure;
//! * **0** otherwise.
//!
//! `--strict` also fails on warnings, and `--require-fresh` refuses to serve a
//! cached answer at all.

use std::process::ExitCode;

use chrono::NaiveDate;
use contribmap_core::analysis::Severity;
use contribmap_core::config;
use owo_colors::OwoColorize;

use crate::args::Global;
use crate::commands::context::Run;
use crate::Failure;

/// Runs `contribmap check`.
pub fn run(
    global: &Global,
    loaded: &config::Loaded,
    today: NaiveDate,
    strict: bool,
    require_fresh: bool,
) -> Result<ExitCode, Failure> {
    // `--require-fresh` bypasses the cache entirely; a failure to refetch is
    // itself exit 4, which `Failure::Github` already produces.
    let mut scoped = global.clone();
    if require_fresh {
        scoped.refresh = true;
        scoped.no_cache = true;
    }

    let run = Run::build(&scoped, loaded, today)?;
    let colour = crate::use_colour(global.no_color);

    let threshold = if strict {
        Severity::Warning
    } else {
        Severity::Critical
    };

    let mut definite_failure = false;
    let mut unknown = false;

    for warning in run.analysis.at_least(threshold) {
        let degraded = if warning.stale {
            Some("stale")
        } else if warning.local_incomplete {
            Some("scan_incomplete")
        } else if warning.breakdown_incomplete {
            Some("breakdown_incomplete")
        } else {
            None
        };

        match degraded {
            Some(reason) => {
                unknown = true;
                print_line(
                    colour,
                    "unknown",
                    &format!("{} ({reason})", warning.id),
                    &warning.message,
                );
            }
            None => {
                // Already filtered by the threshold: a critical finding, or a
                // warning under `--strict`. Either way it is definite.
                definite_failure = true;
                print_line(
                    colour,
                    warning.severity.as_str(),
                    warning.id,
                    &warning.message,
                );
            }
        }
    }

    if run.views.actual_unavailable {
        unknown = true;
        print_line(
            colour,
            "unknown",
            "actual_unavailable",
            "the GitHub layer is required and was not available",
        );
    }

    if definite_failure {
        return Ok(ExitCode::from(3));
    }
    if unknown {
        return Ok(ExitCode::from(4));
    }

    if !global.json {
        println!("ok — nothing critical");
    }
    Ok(ExitCode::SUCCESS)
}

fn print_line(colour: bool, label: &str, id: &str, message: &str) {
    let painted = match (colour, label) {
        (true, "critical") => label.red().to_string(),
        (true, "warning") => label.yellow().to_string(),
        (true, "unknown") => label.cyan().to_string(),
        _ => label.to_string(),
    };
    println!("{painted:<8} {id:<24} {message}");
}
