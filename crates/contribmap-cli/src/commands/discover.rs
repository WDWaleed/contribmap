//! `contribmap discover` — the one-time walk over the configured roots (M4.1).
//!
//! The walk is cached and re-validated, so a second run costs one stat per clone
//! rather than a full traversal (D17c). `--rediscover` ignores the cache.

use std::process::ExitCode;

use chrono::NaiveDate;
use contribmap_core::config;
use serde_json::json;

use crate::args::Global;
use crate::commands::context;
use crate::Failure;

/// Runs `contribmap discover`.
pub fn run(
    global: &Global,
    loaded: &config::Loaded,
    _today: NaiveDate,
    rediscover: bool,
) -> Result<ExitCode, Failure> {
    let walked = context::walked(global, &loaded.config, rediscover)?;

    if global.json {
        let mut value = json!({
            "schema_version": 1,
            "roots": loaded.config.local.roots.len(),
            "clones": walked.clones.len(),
            "directories_visited": walked.visited,
            "bare_skipped": walked.bare,
            "errors": walked.errors,
            "from_cache": walked.from_cache,
            "duration_ms": walked.duration.as_millis() as u64,
            "clones_detail": walked.clones.iter().map(|clone| json!({
                "path": clone.path.display().to_string(),
                "repository": clone.key.as_ref().map(|key| key.0.clone()),
                "remote": clone.remote.as_ref().map(|(_, url)| url.clone()),
            })).collect::<Vec<_>>(),
        });
        if global.redact {
            let terms = walked.clones.iter().flat_map(|clone| {
                let mut found = vec![clone.path.display().to_string()];
                if let Some(key) = &clone.key {
                    found.push(key.0.clone());
                }
                if let Some((_, url)) = &clone.remote {
                    found.push(url.clone());
                }
                found
            });
            context::simple_redactor(terms).redact_json(&mut value);
        }
        println!(
            "{}",
            serde_json::to_string_pretty(&value).unwrap_or_default()
        );
        return Ok(ExitCode::SUCCESS);
    }

    println!("roots          {}", loaded.config.local.roots.len());
    println!("clones         {}", walked.clones.len());
    if walked.from_cache {
        println!("directories    (cached)");
    } else {
        println!("directories    {}", walked.visited);
        println!("bare skipped   {}", walked.bare);
        println!("duration       {:.2}s", walked.duration.as_secs_f64());
        println!("cache          written");
    }

    if !walked.errors.is_empty() {
        eprintln!(
            "warning: {} directories could not be read:",
            walked.errors.len()
        );
        for error in walked.errors.iter().take(10) {
            eprintln!("  {error}");
        }
    }

    Ok(ExitCode::SUCCESS)
}
