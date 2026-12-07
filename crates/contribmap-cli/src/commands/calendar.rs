//! `contribmap calendar` — the first vertical slice (M1.6).
//!
//! Shows what GitHub says, and nothing else: no projection, no local clone, no
//! arithmetic beyond counting days and months. Every figure is the API's own.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use chrono::{DateTime, Datelike, NaiveDate, Utc};
use comfy_table::{presets::UTF8_FULL, Table};
use contribmap_core::calendar::ActualCalendar;
use contribmap_core::config;
use contribmap_core::github::auth::{self, Token};
use contribmap_core::github::cache::{cached_query, ApiCache, CacheOptions, Freshness, Key};
use contribmap_core::github::client::VIEWER_QUERY;
use contribmap_core::github::repos::{self, BreakdownCompleteness};
use contribmap_core::github::{calendar, Client, GithubError, Viewer};
use owo_colors::OwoColorize;
use serde_json::json;

use crate::args::Global;
use crate::Failure;

/// The JSON schema version of the calendar export.
const SCHEMA_VERSION: u32 = 1;

/// The query-set version of the identity and calendar documents.
const QUERY_SET: u32 = 1;

/// Runs `contribmap calendar`.
pub fn run(
    global: &Global,
    loaded: &config::Loaded,
    today: NaiveDate,
    day: Option<NaiveDate>,
) -> Result<ExitCode, Failure> {
    let settings = &loaded.config.github;
    let now = Utc::now();

    let Token { secret, kind, .. } =
        auth::resolve_from_process(settings.token_source).map_err(Failure::Github)?;
    let cache = open_cache(&secret, global);
    let client = Client::new(secret, Duration::from_secs(settings.request_timeout_secs));

    let year = loaded.config.resolved_year(today);
    let ttl = ttl_for(year, now, settings);
    let cache = cache.as_ref();

    // The identity query goes through the cache like everything else, so an
    // offline run can still say who it is showing data for. The scopes come from
    // the entry, which is where the header was recorded when it was fetched.
    let identity = cached_query(
        &client,
        cache,
        &Key {
            name: "identity".to_string(),
            document: VIEWER_QUERY,
            variables: json!({}),
            query_set: QUERY_SET,
            kind,
            scopes: None,
        },
        ttl,
        now,
        global.refresh,
    )
    .map_err(Failure::Github)?;

    let login = identity
        .data
        .get("viewer")
        .and_then(|viewer| viewer.get("login"))
        .and_then(serde_json::Value::as_str)
        .map(str::to_string)
        .ok_or(Failure::Github(GithubError::SchemaMismatch {
            field: "login",
        }))?;
    let viewer = Viewer {
        login,
        node_id: identity
            .data
            .get("viewer")
            .and_then(|viewer| viewer.get("id"))
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string(),
        organizations: None,
    };
    let scopes = identity.scopes.clone();

    let options = CacheOptions {
        cache,
        now,
        refresh: global.refresh,
        ttl,
        scopes: &scopes,
    };

    let (calendar, freshness) =
        calendar::fetch_cached(&client, year, options).map_err(Failure::Github)?;

    let breakdown = match day {
        Some(date) => {
            let (from, to) = (date, date);
            Some(repos::breakdown_cached(&client, from, to, options).map_err(Failure::Github)?)
        }
        None => None,
    };

    let colour = crate::use_colour(global.no_color);
    let redact = global.redact;

    if global.json {
        let value = summary_json(
            &calendar,
            &viewer,
            year,
            freshness,
            breakdown.as_ref(),
            redact,
        );
        println!(
            "{}",
            serde_json::to_string_pretty(&value).unwrap_or_default()
        );
    } else {
        print_text(
            &calendar,
            &viewer,
            year,
            freshness,
            breakdown.as_ref(),
            colour,
            redact,
        );
    }

    if freshness.is_stale() {
        let label = if colour {
            "warning".yellow().to_string()
        } else {
            "warning".to_string()
        };
        eprintln!(
            "{label}: GitHub could not be reached; showing the response from {}",
            freshness.describe()
        );
    }

    Ok(ExitCode::SUCCESS)
}

/// The cache lifetime for a year (D16).
fn ttl_for(year: i32, now: DateTime<Utc>, settings: &config::GithubConfig) -> Duration {
    if year >= now.year() {
        Duration::from_secs(settings.api_cache_ttl_minutes.saturating_mul(60))
    } else {
        Duration::from_secs(settings.past_year_ttl_hours.saturating_mul(3600))
    }
}

/// Opens the cache, or returns `None` when it cannot be used or was turned off.
fn open_cache(secret: &auth::Secret, global: &Global) -> Option<ApiCache> {
    if global.no_cache {
        return None;
    }
    let root = cache_root()?;
    ApiCache::open(root, secret).ok()
}

/// Where the cache lives: `CONTRIBMAP_CACHE_DIR`, or the OS cache directory.
fn cache_root() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("CONTRIBMAP_CACHE_DIR") {
        return Some(PathBuf::from(dir));
    }
    directories::ProjectDirs::from("", "", "contribmap").map(|dirs| dirs.cache_dir().to_path_buf())
}

/// The JSON export.
fn summary_json(
    calendar: &ActualCalendar,
    viewer: &Viewer,
    year: i32,
    freshness: Freshness,
    breakdown: Option<&(repos::CommitBreakdown, Freshness)>,
    redact: bool,
) -> serde_json::Value {
    let months: Vec<serde_json::Value> = month_totals(calendar)
        .into_iter()
        .map(|(month, (active, total))| {
            json!({ "month": month, "active_days": active, "contributions": total })
        })
        .collect();

    let mut value = json!({
        "schema_version": SCHEMA_VERSION,
        "provenance": "github",
        "viewer": if redact { redacted(&viewer.login) } else { viewer.login.clone() },
        "year": year,
        "from": calendar.from.to_string(),
        "to": calendar.to.to_string(),
        "fetched_at": calendar.fetched_at.to_rfc3339(),
        "age_seconds": freshness.age().map(|age| age.as_secs()),
        "stale": freshness.is_stale(),
        "total": calendar.total,
        "active_days": calendar.days.values().filter(|day| day.count > 0).count(),
        "busiest": busiest(calendar).map(|(date, day)| json!({
            "date": date.to_string(),
            "count": day.count,
            "level": day.level.as_str(),
            "color": day.color,
        })),
        "months": months,
    });

    if let Some((breakdown, breakdown_freshness)) = breakdown {
        let date = breakdown
            .windows
            .first()
            .map(|window| window.from)
            .unwrap_or(calendar.from);
        let day = calendar.day(date);
        let completeness = breakdown.completeness_on(date);
        let rows: Vec<serde_json::Value> = breakdown
            .repos_on(date)
            .unwrap_or_default()
            .into_iter()
            .map(|row| {
                json!({
                    "repository": if redact { redacted(&row.repo.name_with_owner) } else { row.repo.name_with_owner.clone() },
                    "commits": row.commit_count,
                })
            })
            .collect();
        value["day"] = json!({
            "date": date.to_string(),
            "count": day.map(|day| day.count),
            "level": day.map(|day| day.level.as_str()),
            "color": day.map(|day| day.color.clone()),
            "breakdown": completeness.as_str(),
            "breakdown_stale": breakdown_freshness.is_stale(),
            "repositories": rows,
            "non_itemised": day.and_then(|day| breakdown.non_itemised(date, day.count)),
        });
    }

    value
}

/// The terminal rendering.
fn print_text(
    calendar: &ActualCalendar,
    viewer: &Viewer,
    year: i32,
    freshness: Freshness,
    breakdown: Option<&(repos::CommitBreakdown, Freshness)>,
    colour: bool,
    redact: bool,
) {
    let login = if redact {
        redacted(&viewer.login)
    } else {
        viewer.login.clone()
    };
    let age = freshness.describe();
    let header = if freshness.is_stale() {
        format!("GitHub · {login} · {year} · stale, fetched {age} · source: github")
    } else {
        format!("GitHub · {login} · {year} · fetched {age} · source: github")
    };
    println!(
        "{}",
        if colour {
            header.bold().to_string()
        } else {
            header
        }
    );
    println!();

    let active = calendar.days.values().filter(|day| day.count > 0).count();
    println!("contributions  {}", calendar.total);
    println!("active days    {active}");
    if let Some((date, day)) = busiest(calendar) {
        println!(
            "busiest day    {date} · {} · {}",
            day.count,
            day.level.as_str()
        );
    }
    println!();

    let mut table = Table::new();
    table.load_style(UTF8_FULL);
    table.set_header(vec!["Month", "Active days", "Contributions"]);
    for (month, (active, total)) in month_totals(calendar) {
        table.add_row(vec![
            month_name(month).to_string(),
            active.to_string(),
            total.to_string(),
        ]);
    }
    println!("{table}");

    if let Some((breakdown, breakdown_freshness)) = breakdown {
        println!();
        print_day(calendar, breakdown, *breakdown_freshness, colour, redact);
    }
}

fn print_day(
    calendar: &ActualCalendar,
    breakdown: &repos::CommitBreakdown,
    freshness: Freshness,
    colour: bool,
    redact: bool,
) {
    let Some(window) = breakdown.windows.first() else {
        println!("no breakdown was fetched");
        return;
    };
    let date = window.from;
    let Some(day) = calendar.day(date) else {
        println!("{date} is not in this calendar");
        return;
    };

    let title = format!("{date}");
    println!(
        "{}",
        if colour {
            title.bold().to_string()
        } else {
            title
        }
    );
    println!("count      {}", day.count);
    println!("level      {}", day.level.as_str());
    println!("colour     {}", day.color);
    println!("breakdown  {}", window.completeness.as_str());
    if freshness.is_stale() {
        println!("breakdown  stale ({})", freshness.describe());
    }
    println!();

    match breakdown.repos_on(date) {
        Some(rows) if !rows.is_empty() => {
            let mut table = Table::new();
            table.load_style(UTF8_FULL);
            table.set_header(vec!["Repository", "Commits"]);
            let mut sorted: Vec<_> = rows;
            sorted.sort_by(|left, right| {
                right
                    .commit_count
                    .cmp(&left.commit_count)
                    .then_with(|| left.repo.name_with_owner.cmp(&right.repo.name_with_owner))
            });
            for row in sorted {
                let name = if redact {
                    redacted(&row.repo.name_with_owner)
                } else {
                    row.repo.name_with_owner.clone()
                };
                table.add_row(vec![name, row.commit_count.to_string()]);
            }
            println!("{table}");
        }
        Some(_) => println!("no repository contributed a commit that day"),
        None => println!("the per-repository breakdown is not available for this day"),
    }

    match breakdown.non_itemised(date, day.count) {
        Some(remainder) => println!("\nnot itemised  {remainder}"),
        None => println!(
            "\nnot itemised  unknown ({})",
            if breakdown.completeness_on(date) == BreakdownCompleteness::Complete {
                "the two layers disagree"
            } else {
                "the breakdown is not complete"
            }
        ),
    }
}

fn busiest(
    calendar: &ActualCalendar,
) -> Option<(NaiveDate, &contribmap_core::calendar::ContributionDay)> {
    calendar
        .days
        .values()
        .filter(|day| day.count > 0)
        .max_by_key(|day| day.count)
        .map(|day| (day.date, day))
}

fn month_totals(calendar: &ActualCalendar) -> BTreeMap<u32, (u32, u32)> {
    let mut totals: BTreeMap<u32, (u32, u32)> = BTreeMap::new();
    for day in calendar.days.values() {
        let entry = totals.entry(day.date.month()).or_insert((0, 0));
        if day.count > 0 {
            entry.0 += 1;
        }
        entry.1 += day.count;
    }
    totals
}

fn month_name(month: u32) -> &'static str {
    const NAMES: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    NAMES
        .get(usize::try_from(month).unwrap_or(1).saturating_sub(1))
        .copied()
        .unwrap_or("?")
}

/// A stable stand-in for a name when `--redact` is on (D27).
fn redacted(name: &str) -> String {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(name.as_bytes());
    format!("{:x}", digest)[..8].to_string()
}
