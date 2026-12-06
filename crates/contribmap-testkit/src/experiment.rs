//! Deterministic generator for the GitHub-behaviour experiment repositories.
//!
//! These repositories exist to measure how GitHub counts contributions, because
//! GitHub does not document the five behaviours the tool depends on. Each
//! experiment needs a commit shape that cannot be produced by hand — an
//! otherwise empty day, an exact author timestamp, a `--no-ff` merge — so the
//! generator writes them into a scratch directory and prints what to push and
//! what to inspect.
//!
//! This is the only code in the project, besides test fixtures, that sets commit
//! dates (§0 rule 11). It refuses to write into a directory that is not empty
//! and never touches the network.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use chrono::{FixedOffset, NaiveDate, SecondsFormat, TimeDelta, TimeZone};

/// Which experiment to build.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Experiment {
    /// One commit dated in the future, pushed to the default branch.
    FutureDate,
    /// A commit on a side branch dated earlier, plus a `--no-ff` merge dated on
    /// the day under test.
    MergeCommit,
    /// The same side-branch commit, squash-merged onto the day under test.
    SquashMerge,
    /// A uniform population: every day carries the same number of commits.
    Ties(Variant),
    /// Three commits on three days whose local times straddle the UTC date
    /// boundary.
    TimeZone,
}

/// The four uniform populations of experiment 4.
///
/// Variant [`Variant::Twelve135`] is the exact shape of the planned 2027 art, so
/// on a real account that push *is* the artwork rather than a rehearsal of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variant {
    /// 7 commits on each of 30 days.
    Seven30,
    /// 12 commits on each of 30 days.
    Twelve30,
    /// 7 commits on each of 135 days.
    Seven135,
    /// 12 commits on each of 135 days.
    Twelve135,
    /// One commit on each of 230 days: every day of 2026 that is not a text
    /// day (365 − 135). Measures how a full background year changes the levels
    /// of the text days.
    One230,
}

impl Variant {
    /// The art variants in the order the plan recommends running them, followed
    /// by the background variant used for the visual comparison.
    pub const ALL: [Variant; 5] = [
        Variant::Seven30,
        Variant::Twelve30,
        Variant::Twelve135,
        Variant::Seven135,
        Variant::One230,
    ];

    /// Commits per day.
    #[must_use]
    pub fn per_day(self) -> u32 {
        match self {
            Variant::Seven30 | Variant::Seven135 => 7,
            Variant::Twelve30 | Variant::Twelve135 => 12,
            Variant::One230 => 1,
        }
    }

    /// Number of days covered.
    #[must_use]
    pub fn days(self) -> usize {
        match self {
            Variant::Seven30 | Variant::Twelve30 => 30,
            Variant::Seven135 | Variant::Twelve135 => 135,
            Variant::One230 => 230,
        }
    }

    /// Total commits produced.
    #[must_use]
    pub fn commits(self) -> usize {
        self.per_day() as usize * self.days()
    }

    /// The label used on the command line and in generated commit messages.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Variant::Seven30 => "7x30",
            Variant::Twelve30 => "12x30",
            Variant::Seven135 => "7x135",
            Variant::Twelve135 => "12x135",
            Variant::One230 => "1x230",
        }
    }

    /// Parses a label such as `12x30`.
    #[must_use]
    pub fn from_label(label: &str) -> Option<Variant> {
        Variant::ALL.into_iter().find(|v| v.label() == label)
    }
}

impl fmt::Display for Variant {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

/// Everything the generator needs.
#[derive(Debug, Clone)]
pub struct Options {
    /// Which experiment to build.
    pub experiment: Experiment,
    /// Scratch directory. Must be empty or absent.
    pub out: PathBuf,
    /// Author e-mail; must be an address GitHub links to the account under test.
    pub email: String,
    /// Author name recorded on the generated commits.
    pub name: String,
    /// Anchor day for experiments 1, 2, 3 and 5.
    pub start: Option<NaiveDate>,
    /// Day list for experiment 4, ascending, at least `Variant::days()` long.
    pub dates: Option<Vec<NaiveDate>>,
}

impl Options {
    /// Options for one experiment, with the default author name.
    #[must_use]
    pub fn new(experiment: Experiment, out: PathBuf, email: impl Into<String>) -> Self {
        Options {
            experiment,
            out,
            email: email.into(),
            name: "contribmap experiment".to_owned(),
            start: None,
            dates: None,
        }
    }

    /// Sets the anchor day.
    #[must_use]
    pub fn with_start(mut self, start: NaiveDate) -> Self {
        self.start = Some(start);
        self
    }

    /// Sets the day list used by experiment 4.
    #[must_use]
    pub fn with_dates(mut self, dates: Vec<NaiveDate>) -> Self {
        self.dates = Some(dates);
        self
    }

    /// Sets the author name.
    #[must_use]
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }
}

/// What the generator produced, and what to inspect.
#[derive(Debug, Clone)]
pub struct Summary {
    /// The repository that was created.
    pub out: PathBuf,
    /// Number of commits written.
    pub commits: usize,
    /// Days that carry at least one commit, ascending.
    pub days: Vec<NaiveDate>,
    /// What to look at on the contribution graph.
    pub notes: Vec<String>,
}

impl Summary {
    /// A short report with the exact commands to run and the days to inspect.
    #[must_use]
    pub fn instructions(&self) -> String {
        let mut text = String::new();
        text.push_str(&format!("repository: {}\n", self.out.display()));
        text.push_str(&format!(
            "commits:    {} across {} day(s)\n",
            self.commits,
            self.days.len()
        ));
        if let (Some(first), Some(last)) = (self.days.first(), self.days.last()) {
            text.push_str(&format!("dates:      {first} … {last}\n"));
        }
        text.push_str("\nNext, from a disposable PUBLIC repository you own:\n");
        text.push_str(&format!(
            "  git -C \"{}\" remote add origin <url>\n",
            self.out.display()
        ));
        text.push_str(&format!(
            "  git -C \"{}\" push -u origin main\n",
            self.out.display()
        ));
        if !self.notes.is_empty() {
            text.push_str("\nWhat to look at:\n");
            for note in &self.notes {
                text.push_str(&format!("  - {note}\n"));
            }
        }
        text
    }
}

/// Everything that can go wrong while generating.
#[derive(Debug)]
pub enum Error {
    /// The output directory already holds something.
    OutNotEmpty(PathBuf),
    /// An experiment that needs an anchor day did not get one.
    MissingStart(&'static str),
    /// Experiment 4 was started without a day list.
    MissingDates,
    /// The day list is shorter than the variant needs.
    TooFewDates {
        /// Days the variant needs.
        needed: usize,
        /// Days that were supplied.
        found: usize,
    },
    /// A line of the day list is not a `YYYY-MM-DD` date.
    BadDate {
        /// One-based line number.
        line: usize,
        /// The offending text.
        text: String,
    },
    /// A filesystem operation failed.
    Io {
        /// Path involved.
        path: PathBuf,
        /// Underlying error.
        source: io::Error,
    },
    /// `git` could not be started.
    Spawn {
        /// Underlying error.
        source: io::Error,
    },
    /// `git` ran and failed.
    Git {
        /// Arguments passed after the global options.
        args: Vec<String>,
        /// Exit status, if the process reported one.
        status: Option<i32>,
        /// Captured standard error.
        stderr: String,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::OutNotEmpty(path) => write!(
                formatter,
                "refusing to write into {}: the directory is not empty",
                path.display()
            ),
            Error::MissingStart(flag) => {
                write!(formatter, "this experiment needs {flag} <YYYY-MM-DD>")
            }
            Error::MissingDates => formatter
                .write_str("experiment 4 needs --dates <file> in the plan's day-list format"),
            Error::TooFewDates { needed, found } => write!(
                formatter,
                "the day list has {found} day(s); this variant needs {needed}"
            ),
            Error::BadDate { line, text } => {
                write!(formatter, "line {line}: {text:?} is not a YYYY-MM-DD date")
            }
            Error::Io { path, source } => write!(formatter, "{}: {source}", path.display()),
            Error::Spawn { source } => {
                write!(formatter, "could not run git (is it on PATH?): {source}")
            }
            Error::Git {
                args,
                status,
                stderr,
            } => write!(
                formatter,
                "git {} failed (status {}): {stderr}",
                args.join(" "),
                status.map_or_else(|| "signal".to_owned(), |code| code.to_string())
            ),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io { source, .. } | Error::Spawn { source } => Some(source),
            _ => None,
        }
    }
}

/// Parses the plan's day-list format (Appendix A.2).
///
/// Blank lines and lines starting with `#` are ignored; every other line starts
/// with a `YYYY-MM-DD` date, followed by optional columns that are not read
/// here. The result is sorted and de-duplicated.
pub fn parse_day_list(text: &str) -> Result<Vec<NaiveDate>, Error> {
    let mut days = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let field = line.split_whitespace().next().unwrap_or_default();
        let date = NaiveDate::parse_from_str(field, "%Y-%m-%d").map_err(|_| Error::BadDate {
            line: index + 1,
            text: field.to_owned(),
        })?;
        days.push(date);
    }
    days.sort_unstable();
    days.dedup();
    Ok(days)
}

/// Builds the experiment repository described by `options`.
pub fn generate(options: &Options) -> Result<Summary, Error> {
    prepare_out(&options.out)?;

    let mut repo = Repo {
        path: options.out.clone(),
        name: options.name.clone(),
        email: options.email.clone(),
        started: false,
    };
    repo.run(&["init", "-q", "-b", "main"], None)?;
    repo.run(&["config", "user.name", &repo.name], None)?;
    repo.run(&["config", "user.email", &repo.email], None)?;

    let mut summary = Summary {
        out: options.out.clone(),
        commits: 0,
        days: Vec::new(),
        notes: Vec::new(),
    };

    match options.experiment {
        Experiment::FutureDate => {
            let start = options.start.ok_or(Error::MissingStart("--start"))?;
            summary.commits += 1;
            repo.commit(
                summary.commits,
                &stamp(start, 12, 0, 300),
                "experiment 1: future-dated commit",
            )?;
            summary.days.push(start);
            summary.notes.push(format!(
                "{start}: does it already show a contribution, before the day arrives?"
            ));
            summary.notes.push(
                "check again on the following days; also confirm the commit is listed in the repository"
                    .to_owned(),
            );
        }
        Experiment::MergeCommit | Experiment::SquashMerge => {
            let start = options.start.ok_or(Error::MissingStart("--start"))?;
            let earlier = start - TimeDelta::days(3);
            let base = NaiveDate::from_ymd_opt(2000, 1, 1).expect("2000-01-01 is a valid date");

            summary.commits += 1;
            repo.commit(summary.commits, &stamp(base, 0, 0, 0), "base commit")?;
            repo.run(&["checkout", "-q", "-b", "side"], None)?;
            summary.commits += 1;
            repo.commit(
                summary.commits,
                &stamp(earlier, 12, 0, 300),
                "experiment: commit on a side branch",
            )?;
            repo.run(&["checkout", "-q", "main"], None)?;

            let merge_date = stamp(start, 12, 0, 300);
            if options.experiment == Experiment::MergeCommit {
                repo.run(
                    &[
                        "merge",
                        "-q",
                        "--no-ff",
                        "-m",
                        "experiment: merge side",
                        "side",
                    ],
                    Some(&merge_date),
                )?;
            } else {
                repo.run(&["merge", "-q", "--squash", "side"], None)?;
                repo.run(
                    &["commit", "-q", "-m", "experiment: squash side"],
                    Some(&merge_date),
                )?;
            }
            summary.commits += 1;
            summary.days.push(earlier);
            summary.days.push(start);

            summary.notes.push(
                "the base commit is dated 2000-01-01, before any account existed; it does not appear on the graph"
                    .to_owned(),
            );
            summary.notes.push(format!(
                "{start}: does the merge commit alone light this square?"
            ));
            summary.notes.push(format!(
                "{earlier}: does the side-branch commit appear even though it was never on the default branch directly?"
            ));
        }
        Experiment::Ties(variant) => {
            let dates = options.dates.as_deref().ok_or(Error::MissingDates)?;
            let needed = variant.days();
            if dates.len() < needed {
                return Err(Error::TooFewDates {
                    needed,
                    found: dates.len(),
                });
            }
            let per_day = variant.per_day();
            for (day_index, date) in dates.iter().take(needed).enumerate() {
                for per_day_index in 0..per_day {
                    summary.commits += 1;
                    let message = format!(
                        "experiment 4 {variant}: day {}/{needed} commit {}/{per_day}",
                        day_index + 1,
                        per_day_index + 1
                    );
                    repo.commit(
                        summary.commits,
                        &stamp(*date, 12, per_day_index, 0),
                        &message,
                    )?;
                }
                summary.days.push(*date);
            }
            summary.notes.push(format!(
                "every one of the {needed} days carries exactly {per_day} commits; record the level (colour or tooltip) of each distinct day"
            ));
            summary.notes.push(
                "if all days share one level, ties resolve consistently; if they differ, the cut-off comparison is not uniform"
                    .to_owned(),
            );
        }
        Experiment::TimeZone => {
            let first = options.start.ok_or(Error::MissingStart("--start"))?;
            let second = first + TimeDelta::days(1);
            let third = first + TimeDelta::days(2);

            summary.commits += 1;
            repo.commit(
                summary.commits,
                &stamp(first, 23, 30, 300),
                "experiment 5: 23:30 +05:00",
            )?;
            summary.commits += 1;
            repo.commit(
                summary.commits,
                &stamp(second, 0, 30, 300),
                "experiment 5: 00:30 +05:00",
            )?;
            summary.commits += 1;
            repo.commit(
                summary.commits,
                &stamp(third, 20, 0, -480),
                "experiment 5: 20:00 -08:00",
            )?;
            summary.days.extend([first, second, third]);

            summary.notes.push(format!(
                "{first} 23:30 +05:00 = {} 18:30 UTC — the control: both readings agree",
                first
            ));
            summary.notes.push(format!(
                "{second} 00:30 +05:00 = {} 19:30 UTC — local date says {second}, UTC says {}",
                second - TimeDelta::days(1),
                second - TimeDelta::days(1)
            ));
            summary.notes.push(format!(
                "{third} 20:00 -08:00 = {} 04:00 UTC — local date says {third}, UTC says {}",
                third + TimeDelta::days(1),
                third + TimeDelta::days(1)
            ));
        }
    }

    Ok(summary)
}

/// Fails unless `out` is absent or empty, creating it when absent.
fn prepare_out(out: &Path) -> Result<(), Error> {
    if out.exists() {
        let mut entries = fs::read_dir(out).map_err(|source| Error::Io {
            path: out.to_path_buf(),
            source,
        })?;
        if entries.next().is_some() {
            return Err(Error::OutNotEmpty(out.to_path_buf()));
        }
    } else {
        fs::create_dir_all(out).map_err(|source| Error::Io {
            path: out.to_path_buf(),
            source,
        })?;
    }
    Ok(())
}

/// Formats `date` plus a time of day and a UTC offset the way git wants it.
fn stamp(date: NaiveDate, hour: u32, minute: u32, offset_minutes: i32) -> String {
    let offset = FixedOffset::east_opt(offset_minutes * 60).expect("UTC offsets are within ±24 h");
    let naive = date
        .and_hms_opt(hour, minute, 0)
        .expect("the generator only uses valid times of day");
    offset
        .from_local_datetime(&naive)
        .single()
        .expect("a fixed offset is never ambiguous")
        .to_rfc3339_opts(SecondsFormat::Secs, false)
}

/// A repository being written.
struct Repo {
    path: PathBuf,
    name: String,
    email: String,
    /// Whether `activity.log` is already in the index.
    started: bool,
}

impl Repo {
    fn run(&self, args: &[&str], date: Option<&str>) -> Result<(), Error> {
        let mut command = Command::new("git");
        command
            .arg("-C")
            .arg(&self.path)
            .arg("-c")
            .arg("core.quotepath=false")
            .arg("-c")
            .arg("log.showSignature=false")
            .args(args)
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_PAGER", "cat");
        if let Some(date) = date {
            command.env("GIT_AUTHOR_DATE", date);
            command.env("GIT_COMMITTER_DATE", date);
        }
        let output = command.output().map_err(|source| Error::Spawn { source })?;
        if !output.status.success() {
            return Err(Error::Git {
                args: args.iter().map(|arg| (*arg).to_owned()).collect(),
                status: output.status.code(),
                stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            });
        }
        Ok(())
    }

    /// Appends one line to `activity.log` and commits it with the given author
    /// date.
    ///
    /// A real file change is used rather than `--allow-empty` so the generated
    /// history looks like ordinary work to GitHub. One tracked file keeps the
    /// generator to a single `git` process per commit, which matters at 1,620
    /// commits.
    fn commit(&mut self, number: usize, date: &str, message: &str) -> Result<(), Error> {
        let path = self.path.join("activity.log");
        let mut text = if path.exists() {
            fs::read_to_string(&path).map_err(|source| Error::Io {
                path: path.clone(),
                source,
            })?
        } else {
            String::new()
        };
        text.push_str(&format!("{number:05} {date} {message}\n"));
        fs::write(&path, text).map_err(|source| Error::Io {
            path: path.clone(),
            source,
        })?;

        if self.started {
            self.run(&["commit", "-q", "-a", "-m", message], Some(date))
        } else {
            self.run(&["add", "--", "activity.log"], None)?;
            self.started = true;
            self.run(&["commit", "-q", "-m", message], Some(date))
        }
    }
}
