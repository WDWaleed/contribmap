//! The command-line surface.
//!
//! The shape is final from M0.4 even though most subcommands are stubs: later
//! milestones fill them in, and a flag that exists now keeps its meaning.
//! `--target` is a count the user picks, never a GitHub level (D13).

use std::path::PathBuf;

use chrono::NaiveDate;
use clap::{Args, Parser, Subcommand, ValueEnum};
use contribmap_core::config::{Include, Model, Overrides, Source};

/// D27's privacy statement, reproduced word for word in README, `--help` and
/// the GUI's About section.
///
/// The backticks are the decision's Markdown; a plain-text surface prints the
/// same sentence without them. `docs/site/src/faq.md` carries the full
/// statement and the test in `tests/docs.rs` asserts the README still has it.
pub const PRIVACY: &str = "\
With the GitHub layer enabled the tool sends the user's token and GraphQL queries \
(account identity, date ranges, repository and contribution fields) to api.github.com \
and nothing else, nowhere else. Retrieved data is processed on this machine and cached \
locally (D17), including private repository names the token can see; the cache can be \
cleared with `contribmap cache clear`. The tool collects no analytics and makes no other \
external requests. With `source = \"local\"` it makes no network requests at all. The \
token is never stored or logged by the tool.";

/// Check a commit-art plan against the GitHub contribution graph.
///
/// Reports what GitHub shows (the actual layer) next to what your local clones
/// contain but GitHub has not counted yet (the projection), always labelled so
/// the two can never be confused.
#[derive(Debug, Parser)]
#[command(
    name = "contribmap",
    bin_name = "contribmap",
    version,
    long_about = None,
    after_long_help = PRIVACY
)]
pub struct Cli {
    /// Options that apply to every subcommand.
    #[command(flatten)]
    pub global: Global,

    /// What to do. Run without one to see this list.
    #[command(subcommand)]
    pub command: Option<Command>,
}

/// Flags accepted before or after the subcommand.
#[derive(Debug, Clone, Args)]
pub struct Global {
    /// Configuration file to read instead of the default locations.
    #[arg(long, global = true, value_name = "FILE")]
    pub config: Option<PathBuf>,

    /// Plan year to report on.
    #[arg(long, global = true, value_name = "YEAR")]
    pub year: Option<i32>,

    /// Which layers to use.
    #[arg(long, global = true, value_enum, value_name = "MODE")]
    pub source: Option<SourceArg>,

    /// Contributions wanted on each text day; a count, not a level.
    #[arg(long, global = true, value_name = "N")]
    pub target: Option<u32>,

    /// Local-only terms to include in the projection.
    #[arg(
        long,
        global = true,
        value_delimiter = ',',
        value_enum,
        value_name = "TERMS"
    )]
    pub include: Option<Vec<IncludeArg>>,

    /// Count merge commits (the default).
    #[arg(long, global = true, conflicts_with = "no_merges")]
    pub merges: bool,

    /// Leave merge commits out.
    #[arg(long = "no-merges", global = true, conflicts_with = "merges")]
    pub no_merges: bool,

    /// Level model used for projections.
    #[arg(long, global = true, value_enum, value_name = "MODEL")]
    pub model: Option<ModelArg>,

    /// Machine-readable output on stdout.
    #[arg(long, global = true)]
    pub json: bool,

    /// Never emit ANSI colour, whatever the terminal supports.
    #[arg(long = "no-color", global = true)]
    pub no_color: bool,

    /// Ignore the caches for this run.
    #[arg(long = "no-cache", global = true)]
    pub no_cache: bool,

    /// Refetch from GitHub even inside the cache lifetime.
    #[arg(long, global = true)]
    pub refresh: bool,

    /// Fall back to local commits only when GitHub is unavailable.
    #[arg(long = "allow-local-fallback", global = true)]
    pub allow_local_fallback: bool,

    /// Treat this date as today.
    #[arg(long, global = true, value_name = "YYYY-MM-DD")]
    pub today: Option<NaiveDate>,

    /// Hash repository names, paths, logins and subjects in every output.
    #[arg(long, global = true)]
    pub redact: bool,

    /// Repositories to scan in parallel.
    #[arg(long, global = true, value_name = "N")]
    pub jobs: Option<usize>,

    /// Explain what the tool resolved and where it read it from.
    #[arg(long, global = true)]
    pub verbose: bool,
}

impl Global {
    /// Translates the flags into the overrides the loader understands.
    #[must_use]
    pub fn overrides(&self) -> Overrides {
        Overrides {
            config: self.config.clone(),
            year: self.year,
            source: self.source.map(Source::from),
            target: self.target,
            include: self
                .include
                .as_ref()
                .map(|terms| terms.iter().copied().map(Include::from).collect()),
            merges: if self.no_merges {
                Some(false)
            } else if self.merges {
                Some(true)
            } else {
                None
            },
            model: self.model.map(Model::from),
            redact: self.redact.then_some(true),
            jobs: self.jobs,
            allow_local_fallback: self.allow_local_fallback.then_some(true),
        }
    }
}

/// `--source`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum SourceArg {
    /// GitHub and local clones.
    Both,
    /// GitHub only.
    Github,
    /// Local clones only; no network.
    Local,
}

impl From<SourceArg> for Source {
    fn from(value: SourceArg) -> Self {
        match value {
            SourceArg::Both => Source::Both,
            SourceArg::Github => Source::Github,
            SourceArg::Local => Source::Local,
        }
    }
}

/// `--model`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ModelArg {
    /// Quartiles of the year's active days.
    #[value(name = "active_day_quartiles")]
    ActiveDayQuartiles,
    /// Fractions of the target. Legacy.
    #[value(name = "quarters_of_max")]
    QuartersOfMax,
}

impl From<ModelArg> for Model {
    fn from(value: ModelArg) -> Self {
        match value {
            ModelArg::ActiveDayQuartiles => Model::ActiveDayQuartiles,
            ModelArg::QuartersOfMax => Model::QuartersOfMax,
        }
    }
}

/// `--include`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum IncludeArg {
    /// Unpushed commits on the default branch.
    Unpushed,
    /// Commits reachable only from other branches.
    Pending,
    /// Future-dated commits GitHub has not counted.
    #[value(name = "unreflected_future")]
    UnreflectedFuture,
}

impl From<IncludeArg> for Include {
    fn from(value: IncludeArg) -> Self {
        match value {
            IncludeArg::Unpushed => Include::Unpushed,
            IncludeArg::Pending => Include::Pending,
            IncludeArg::UnreflectedFuture => Include::UnreflectedFuture,
        }
    }
}

/// Everything the tool will eventually do.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Write a configuration file from the shipped example.
    Init,

    /// Print the contribution calendar as GitHub reports it.
    Calendar {
        /// Explain this day in detail: its count, level and repositories.
        #[arg(long, value_name = "YYYY-MM-DD")]
        day: Option<NaiveDate>,
    },

    /// Inspect GitHub access and the API surface.
    Github {
        /// What to inspect.
        #[command(subcommand)]
        command: GithubCommand,
    },

    /// Scan the local clones.
    Scan {
        /// Run `git fetch --all --prune` in every clone first.
        #[arg(long)]
        fetch: bool,
    },

    /// Find clones under the configured roots.
    Discover {
        /// Ignore the cached walk and read the disk again.
        #[arg(long)]
        rediscover: bool,
    },

    /// List the repositories GitHub knows and whether they are cloned.
    Repos,

    /// The at-a-glance summary.
    Status,

    /// What every text day still needs, and what would overflow it.
    Plan {
        /// One day in full.
        #[arg(long, value_name = "YYYY-MM-DD")]
        date: Option<NaiveDate>,
    },

    /// One day in detail.
    Day {
        /// The day to show, as YYYY-MM-DD.
        date: NaiveDate,
    },

    /// One row per text day.
    #[command(name = "text-days")]
    TextDays,

    /// Commit contributions per repository on text days.
    Distribution,

    /// Compare local commits with the API's per-repository counts.
    Reconcile,

    /// The year as a grid.
    Graph {
        /// What the cells show.
        #[arg(long, value_enum, default_value = "actual")]
        mode: GraphMode,
        /// One character per day instead of two.
        #[arg(long)]
        compact: bool,
        /// Digits instead of blocks, for terminals without colour.
        #[arg(long)]
        ascii: bool,
    },

    /// Write the report as JSON or CSV.
    Export {
        /// The file format.
        #[arg(long, value_enum, default_value = "json")]
        format: ExportFormat,
        /// Write to this file instead of stdout.
        #[arg(long, value_name = "FILE")]
        out: Option<PathBuf>,
        /// Overwrite `--out` if it already exists.
        #[arg(long)]
        force: bool,
    },

    /// Fail when the plan is not being met.
    Check {
        /// Fail on warnings as well as on critical findings.
        #[arg(long)]
        strict: bool,
        /// Refuse a cached answer; refetch even inside the cache lifetime.
        #[arg(long = "require-fresh")]
        require_fresh: bool,
    },

    /// Report how well the level model reproduces GitHub's levels.
    Calibrate,

    /// Inspect or clear the caches.
    Cache {
        /// What to do.
        #[command(subcommand)]
        command: CacheCommand,
    },

    /// Serve the local API and the embedded web interface.
    Serve {
        /// Port to bind; 0 picks a free one.
        #[arg(long)]
        port: Option<u16>,
        /// Open a browser on start.
        #[arg(long)]
        open: bool,
    },

    /// Print a shell completion script.
    Completions {
        /// The shell to write the completion script for.
        #[arg(value_enum)]
        shell: clap_complete::Shell,
    },

    /// Print the manual page in roff format.
    Manpage,
}

/// `export --format`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ExportFormat {
    /// The `YearReport` document.
    Json,
    /// One row per day.
    Csv,
}

/// `graph --mode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum GraphMode {
    /// What GitHub shows.
    Actual,
    /// The same, plus what the clones add.
    Projected,
    /// What the plan intends.
    Plan,
    /// Where the plan and the data disagree.
    Diff,
}

/// The `cache` subcommands.
#[derive(Debug, Subcommand)]
pub enum CacheCommand {
    /// Show what the caches hold and where they live.
    Info,
    /// Remove cache entries.
    Clear {
        /// Clear the API cache.
        #[arg(long)]
        api: bool,
        /// Clear the local scan cache.
        #[arg(long)]
        scan: bool,
        /// Clear the cached discovery walk.
        #[arg(long)]
        discovery: bool,
    },
}

/// The `github` subcommands.
#[derive(Debug, Subcommand)]
pub enum GithubCommand {
    /// Run a fixed battery of read-only probes and print a Markdown report.
    ///
    /// Nothing is inferred: every line is what the API answered. The report
    /// names no repository and prints private activity only as counts.
    Verify {
        /// Write the report to this file as well as to stdout.
        #[arg(long, value_name = "FILE")]
        out: Option<PathBuf>,

        /// Also report this day's calendar count and `occurredAt` values.
        ///
        /// Repeatable. Used to settle how `occurredAt` relates to the calendar
        /// date.
        #[arg(long = "probe-day", value_name = "YYYY-MM-DD")]
        probe_days: Vec<NaiveDate>,
    },
}
