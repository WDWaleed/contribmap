//! Command-line entry point.
//!
//! Responsibilities here are narrow on purpose: parse, load configuration,
//! resolve the clock, report what was resolved, and dispatch. Every subcommand
//! is a stub until its milestone, and a stub exits 1 rather than pretending to
//! have worked.

mod args;
mod commands;

use std::io::IsTerminal;
use std::process::ExitCode;

use clap::{CommandFactory, Parser};
use contribmap_core::clock;
use contribmap_core::config::{self, ConfigError};
use contribmap_core::github::GithubError;

use crate::args::{Cli, Command};

/// Why a run stopped before doing anything.
enum Failure {
    /// The configuration could not be read, parsed or accepted.
    Config(ConfigError),
    /// GitHub could not be reached, or refused the token.
    Github(GithubError),
    /// GitHub could not be reached and the local fallback is not allowed (exit
    /// 4). The message carries the instruction; this is the "and instructions"
    /// half of D16.
    GithubUnavailable(String),
    /// A file the run was asked to write could not be written.
    Write(String, String),
    /// The plan could not be read (exit 2).
    Plan(String),
    /// The server could not start or stopped badly (exit 1).
    Server(String),
    /// The run completed but cannot do its job (D23, exit 4).
    Degraded(String),
}

impl Failure {
    /// The exit code from D23.
    fn exit_code(&self) -> u8 {
        match self {
            Failure::Config(_) | Failure::Plan(_) => 2,
            Failure::Github(_) | Failure::GithubUnavailable(_) | Failure::Degraded(_) => 4,
            Failure::Write(..) | Failure::Server(_) => 1,
        }
    }
}

impl std::fmt::Display for Failure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Failure::Config(error) => write!(formatter, "{error}"),
            Failure::Plan(error) => write!(formatter, "{error}"),
            Failure::Server(error) => write!(formatter, "{error}"),
            Failure::Github(error) => write!(formatter, "{error}"),
            Failure::GithubUnavailable(error) => write!(
                formatter,
                "{error}\n\
                 the run asked for both layers and got neither answer in full. \
                 Run with a working token, or add `allow_local_fallback = true` \
                 to contribmap.toml to report local commits only"
            ),
            Failure::Write(path, error) => write!(formatter, "cannot write {path}: {error}"),
            Failure::Degraded(message) => write!(formatter, "{message}"),
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli) {
        Ok(code) => code,
        Err(failure) => {
            let label = if use_colour(cli.global.no_color) {
                "\u{1b}[1;31merror\u{1b}[0m"
            } else {
                "error"
            };
            eprintln!("{label}: {failure}");
            ExitCode::from(failure.exit_code())
        }
    }
}

fn run(cli: &Cli) -> Result<ExitCode, Failure> {
    // These two describe the binary rather than a run, so they are answered
    // before the loader reads a configuration file: a broken contribmap.toml
    // must not stop `completions` or `manpage` from working.
    match &cli.command {
        Some(Command::Completions { shell }) => return commands::reference::completions(*shell),
        Some(Command::Manpage) => return commands::reference::manpage(),
        _ => {}
    }

    let loaded = config::load(&cli.global.overrides(), |name| std::env::var(name).ok())
        .map_err(Failure::Config)?;

    let today = clock::resolve(cli.global.today).today();

    for note in &loaded.notes {
        eprintln!("note: {note}");
    }

    if cli.global.verbose {
        report(&loaded, today);
    }

    match &cli.command {
        Some(Command::Github { command }) => commands::github::run(command, &loaded, today),
        Some(Command::Calendar { day }) => {
            commands::calendar::run(&cli.global, &loaded, today, *day)
        }
        Some(Command::Init) => commands::init::run(&cli.global, &loaded),
        Some(Command::Discover { rediscover }) => {
            commands::discover::run(&cli.global, &loaded, today, *rediscover)
        }
        Some(Command::Scan { fetch }) => commands::scan::run(&cli.global, &loaded, today, *fetch),
        Some(Command::Repos) => commands::repos::run(&cli.global, &loaded, today),
        Some(Command::Cache { command }) => commands::cache::run(&cli.global, command, today),
        Some(Command::Status) => commands::status::run(&cli.global, &loaded, today),
        Some(Command::Plan { date }) => commands::plan::run(&cli.global, &loaded, today, *date),
        Some(Command::Day { date }) => commands::day::run(&cli.global, &loaded, today, *date),
        Some(Command::TextDays) => commands::text_days::run(&cli.global, &loaded, today),
        Some(Command::Distribution) => commands::distribution::run(&cli.global, &loaded, today),
        Some(Command::Reconcile) => commands::reconcile::run(&cli.global, &loaded, today),
        Some(Command::Graph {
            mode,
            compact,
            ascii,
        }) => commands::graph::run(&cli.global, &loaded, today, *mode, *compact, *ascii),
        Some(Command::Export { format, out, force }) => {
            commands::export::run(&cli.global, &loaded, today, *format, out.clone(), *force)
        }
        Some(Command::Serve { port, open }) => {
            commands::serve::run(&cli.global, &loaded, today, *port, *open)
        }
        Some(Command::Check {
            strict,
            require_fresh,
        }) => commands::check::run(&cli.global, &loaded, today, *strict, *require_fresh),
        Some(Command::Calibrate) => commands::calibrate::run(&cli.global, &loaded, today),
        // Answered before the loader ran, above.
        Some(Command::Completions { .. } | Command::Manpage) => unreachable!("answered above"),
        None => {
            // No subcommand is not an error; show what is available.
            Cli::command()
                .print_help()
                .map_err(|error| Failure::Write("help".to_string(), error.to_string()))?;
            println!();
            Ok(ExitCode::SUCCESS)
        }
    }
}

/// Everything the run resolved, on stderr, so stdout stays clean for data.
fn report(loaded: &config::Loaded, today: chrono::NaiveDate) {
    let settings = &loaded.config;
    let path = loaded.path.as_ref().map_or_else(
        || "(built-in defaults)".to_owned(),
        |path| path.display().to_string(),
    );
    let include: Vec<&str> = settings
        .projection
        .include
        .iter()
        .map(|term| match term {
            config::Include::Unpushed => "unpushed",
            config::Include::Pending => "pending",
            config::Include::UnreflectedFuture => "unreflected_future",
        })
        .collect();

    eprintln!("contribmap {}", env!("CARGO_PKG_VERSION"));
    eprintln!("config: {path}");
    eprintln!("today: {today}");
    eprintln!("source: {}", settings.source.as_str());
    eprintln!("year: {}", settings.resolved_year(today));
    eprintln!("target: {}", settings.target_contributions);
    eprintln!("merges: {}", settings.local.count_merge_commits);
    eprintln!("model: {}", settings.projection.model.as_str());
    eprintln!("include: {}", include.join(","));
}

/// Whether ANSI colour may be used: not when asked off, not when `NO_COLOR` is
/// set to any non-empty value, and not when stderr is not a terminal.
pub fn use_colour(no_color_flag: bool) -> bool {
    if no_color_flag {
        return false;
    }
    if std::env::var_os("NO_COLOR").is_some_and(|value| !value.is_empty()) {
        return false;
    }
    std::io::stderr().is_terminal()
}
