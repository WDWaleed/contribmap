//! `contribmap cache` — what is cached, and how to get rid of it (M4.1).
//!
//! The caches are disposable by construction: every entry can be rebuilt from
//! the disk or from GitHub. Clearing them is therefore always safe, and this
//! command says so rather than warning about data loss that cannot happen.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use chrono::NaiveDate;
use serde_json::json;

use crate::args::{CacheCommand, Global};
use crate::commands::context;
use crate::Failure;

/// Runs `contribmap cache`.
pub fn run(
    global: &Global,
    command: &CacheCommand,
    _today: NaiveDate,
) -> Result<ExitCode, Failure> {
    let root = context::cache_root().ok_or_else(|| {
        Failure::Degraded("no cache directory could be resolved on this system".to_string())
    })?;

    match command {
        CacheCommand::Info => info(global, &root),
        CacheCommand::Clear {
            api,
            scan,
            discovery,
        } => clear(global, &root, *api, *scan, *discovery),
    }
}

fn info(global: &Global, root: &Path) -> Result<ExitCode, Failure> {
    let api = directory_size(&root.join("api"));
    let discovery = directory_size(&root.join("discovery"));
    let scan = scan_entries(root);

    if global.json {
        let value = json!({
            "schema_version": 1,
            "root": root.display().to_string(),
            "api": { "files": api.0, "bytes": api.1 },
            "scan": { "files": scan.0, "bytes": scan.1 },
            "discovery": { "files": discovery.0, "bytes": discovery.1 },
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&value).unwrap_or_default()
        );
        return Ok(ExitCode::SUCCESS);
    }

    println!("cache root  {}", root.display());
    println!("api         {} files, {}", api.0, human(api.1));
    println!("scan        {} files, {}", scan.0, human(scan.1));
    println!("discovery   {} files, {}", discovery.0, human(discovery.1));
    println!();
    println!("Every entry is rebuilt on demand; clearing loses nothing.");

    Ok(ExitCode::SUCCESS)
}

fn clear(
    global: &Global,
    root: &Path,
    api: bool,
    scan: bool,
    discovery: bool,
) -> Result<ExitCode, Failure> {
    let all = !api && !scan && !discovery;

    if all || api {
        remove_dir(&root.join("api"))?;
    }
    if all || discovery {
        remove_dir(&root.join("discovery"))?;
    }
    if all || scan {
        remove_scan_entries(root)?;
    }

    if !global.json {
        let what = if all {
            "all caches".to_string()
        } else {
            let mut parts = Vec::new();
            if api {
                parts.push("api");
            }
            if scan {
                parts.push("scan");
            }
            if discovery {
                parts.push("discovery");
            }
            parts.join(", ")
        };
        println!("cleared {what}");
    }

    Ok(ExitCode::SUCCESS)
}

/// The scan cache writes one JSON file per fingerprint directly under the root.
fn scan_entries(root: &Path) -> (usize, u64) {
    let mut files = 0;
    let mut bytes = 0;
    if let Ok(entries) = std::fs::read_dir(root) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path
                .extension()
                .is_some_and(|extension| extension == "json")
                && path.is_file()
            {
                files += 1;
                bytes += entry.metadata().map(|meta| meta.len()).unwrap_or(0);
            }
        }
    }
    (files, bytes)
}

fn remove_scan_entries(root: &Path) -> Result<(), Failure> {
    let entries = std::fs::read_dir(root)
        .map_err(|error| Failure::Write(root.display().to_string(), error.to_string()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path
            .extension()
            .is_some_and(|extension| extension == "json")
            && path.is_file()
        {
            std::fs::remove_file(&path)
                .map_err(|error| Failure::Write(path.display().to_string(), error.to_string()))?;
        }
    }
    Ok(())
}

fn remove_dir(path: &PathBuf) -> Result<(), Failure> {
    if path.exists() {
        std::fs::remove_dir_all(path)
            .map_err(|error| Failure::Write(path.display().to_string(), error.to_string()))?;
    }
    Ok(())
}

fn directory_size(path: &Path) -> (usize, u64) {
    let mut files = 0;
    let mut bytes = 0;
    let Ok(entries) = std::fs::read_dir(path) else {
        return (0, 0);
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let (inner_files, inner_bytes) = directory_size(&path);
            files += inner_files;
            bytes += inner_bytes;
        } else if path.is_file() {
            files += 1;
            bytes += entry.metadata().map(|meta| meta.len()).unwrap_or(0);
        }
    }
    (files, bytes)
}

fn human(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KiB", "MiB", "GiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}
