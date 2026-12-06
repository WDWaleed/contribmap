//! Builds one experiment repository and prints what to push and inspect.
//!
//! ```text
//! cargo run -p contribmap-testkit --example make_experiment_repos -- \
//!     --experiment 4 --variant 12x30 --dates commit_dates_2027.txt \
//!     --out D:/contribmap-experiments/exp4-12x30 --email you@example.com
//! ```

use std::path::PathBuf;
use std::process::ExitCode;

use chrono::NaiveDate;
use clap::{Parser, ValueEnum};
use contribmap_testkit::experiment::{
    generate, parse_day_list, Experiment, Options, Summary, Variant,
};

#[derive(Debug, Clone, Copy, ValueEnum)]
enum ExperimentArg {
    /// One commit dated in the future.
    #[value(name = "1")]
    FutureDate,
    /// A side-branch commit plus a --no-ff merge.
    #[value(name = "2")]
    MergeCommit,
    /// A side-branch commit squash-merged onto the chosen day.
    #[value(name = "3")]
    SquashMerge,
    /// Uniform populations of tied days.
    #[value(name = "4")]
    Ties,
    /// Three commits that straddle the UTC date boundary.
    #[value(name = "5")]
    TimeZone,
}

#[derive(Debug, Parser)]
#[command(
    name = "make_experiment_repos",
    about = "Builds a throwaway repository for one of the GitHub behaviour experiments.",
    after_help = "Experiments:\n  \
        1  future-dated commit            needs --start\n  \
        2  merge commit                   needs --start\n  \
        3  squash merge                   needs --start\n  \
        4  uniform populations            needs --variant and --dates\n  \
        5  time zone                      needs --start\n\n\
        Nothing is pushed and no network is used. The output directory must be \
        empty, and it must sit outside the folders contribmap scans."
)]
struct Args {
    /// Which experiment to build.
    #[arg(long, value_enum)]
    experiment: ExperimentArg,

    /// Variant for experiment 4: 7x30, 12x30, 7x135, 12x135 or 1x230.
    #[arg(long, value_parser = parse_variant)]
    variant: Option<Variant>,

    /// Scratch directory; must be absent or empty.
    #[arg(long)]
    out: PathBuf,

    /// Author e-mail, linked to the account under test.
    #[arg(long)]
    email: String,

    /// Author name recorded on the commits.
    #[arg(long, default_value = "contribmap experiment")]
    name: String,

    /// Anchor day (YYYY-MM-DD) for experiments 1, 2, 3 and 5.
    #[arg(long)]
    start: Option<NaiveDate>,

    /// Day list in the plan's format, used by experiment 4.
    #[arg(long)]
    dates: Option<PathBuf>,
}

fn parse_variant(label: &str) -> Result<Variant, String> {
    Variant::from_label(label).ok_or_else(|| {
        format!("unknown variant {label:?}; expected one of 7x30, 12x30, 7x135, 12x135, 1x230")
    })
}

fn main() -> ExitCode {
    let args = Args::parse();
    match build(&args) {
        Ok(summary) => {
            println!("{}", summary.instructions());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn build(args: &Args) -> Result<Summary, Box<dyn std::error::Error>> {
    let experiment = match args.experiment {
        ExperimentArg::FutureDate => Experiment::FutureDate,
        ExperimentArg::MergeCommit => Experiment::MergeCommit,
        ExperimentArg::SquashMerge => Experiment::SquashMerge,
        ExperimentArg::Ties => {
            let variant = args
                .variant
                .ok_or("experiment 4 needs --variant <7x30|12x30|7x135|12x135|1x230>")?;
            Experiment::Ties(variant)
        }
        ExperimentArg::TimeZone => Experiment::TimeZone,
    };

    let mut options = Options::new(experiment, args.out.clone(), args.email.as_str())
        .with_name(args.name.as_str());
    if let Some(start) = args.start {
        options = options.with_start(start);
    }
    if let Some(path) = &args.dates {
        let text = std::fs::read_to_string(path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        options = options.with_dates(parse_day_list(&text)?);
    }

    Ok(generate(&options)?)
}
