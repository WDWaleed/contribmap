//! Behaviour of the experiment-repo generator: the commit shapes, the dates it
//! writes and its refusal to overwrite a directory that is already in use.

use std::path::Path;
use std::process::Command;

use chrono::NaiveDate;
use contribmap_testkit::experiment::{
    generate, parse_day_list, Error, Experiment, Options, Variant,
};
use tempfile::TempDir;

const EMAIL: &str = "experiment@example.invalid";

fn day(text: &str) -> NaiveDate {
    NaiveDate::parse_from_str(text, "%Y-%m-%d").expect("test date is valid")
}

/// Runs git in `repo` and returns its standard output lines.
fn git_lines(repo: &Path, args: &[&str]) -> Vec<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .expect("git is installed and runnable");
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::to_owned)
        .collect()
}

fn author_dates(repo: &Path) -> Vec<String> {
    git_lines(repo, &["log", "--reverse", "--format=%aI", "HEAD"])
}

#[test]
fn future_date_experiment_writes_one_commit_on_the_chosen_day() {
    let out = TempDir::new().expect("temporary directory");
    let start = day("2027-06-13");
    let options =
        Options::new(Experiment::FutureDate, out.path().to_path_buf(), EMAIL).with_start(start);

    let summary = generate(&options).expect("generator succeeds");

    assert_eq!(summary.commits, 1);
    assert_eq!(summary.days, vec![start]);
    assert_eq!(author_dates(out.path()), vec!["2027-06-13T12:00:00+05:00"]);
    assert_eq!(
        git_lines(out.path(), &["rev-parse", "--abbrev-ref", "HEAD"]),
        vec!["main"]
    );
}

#[test]
fn merge_commit_experiment_merges_on_the_chosen_day() {
    let out = TempDir::new().expect("temporary directory");
    let start = day("2027-06-13");
    let options =
        Options::new(Experiment::MergeCommit, out.path().to_path_buf(), EMAIL).with_start(start);

    generate(&options).expect("generator succeeds");

    // Base (invisible), the side-branch commit, and the merge itself.
    assert_eq!(
        author_dates(out.path()),
        vec![
            "2000-01-01T00:00:00Z",
            "2027-06-10T12:00:00+05:00",
            "2027-06-13T12:00:00+05:00",
        ]
    );
    let parents = git_lines(out.path(), &["log", "-1", "--format=%P", "HEAD"]);
    assert_eq!(
        parents[0].split_whitespace().count(),
        2,
        "HEAD must be a merge commit"
    );
}

#[test]
fn squash_merge_experiment_collapses_the_branch_into_one_commit() {
    let out = TempDir::new().expect("temporary directory");
    let start = day("2027-06-13");
    let options =
        Options::new(Experiment::SquashMerge, out.path().to_path_buf(), EMAIL).with_start(start);

    generate(&options).expect("generator succeeds");

    assert_eq!(
        author_dates(out.path()),
        vec!["2000-01-01T00:00:00Z", "2027-06-13T12:00:00+05:00"]
    );
    assert_eq!(
        git_lines(out.path(), &["rev-list", "--count", "--all"]),
        vec!["3"]
    );
}

#[test]
fn uniform_population_writes_the_expected_number_of_commits_per_day() {
    let out = TempDir::new().expect("temporary directory");
    let dates: Vec<NaiveDate> = (0..30)
        .map(|offset| day("2027-01-03") + chrono::TimeDelta::days(offset))
        .collect();
    let options = Options::new(
        Experiment::Ties(Variant::Seven30),
        out.path().to_path_buf(),
        EMAIL,
    )
    .with_dates(dates.clone());

    let summary = generate(&options).expect("generator succeeds");

    assert_eq!(summary.commits, 210);
    assert_eq!(summary.days, dates);
    assert_eq!(
        git_lines(out.path(), &["rev-list", "--count", "HEAD"]),
        vec!["210"]
    );
    let written = author_dates(out.path());
    assert_eq!(written.len(), 210);
    assert!(written[0].starts_with("2027-01-03T12:00:00Z"));
    assert!(written[209].starts_with("2027-02-01T12:06:00Z"));
}

#[test]
fn time_zone_experiment_uses_the_three_intended_offsets() {
    let out = TempDir::new().expect("temporary directory");
    let options = Options::new(Experiment::TimeZone, out.path().to_path_buf(), EMAIL)
        .with_start(day("2027-02-03"));

    generate(&options).expect("generator succeeds");

    assert_eq!(
        author_dates(out.path()),
        vec![
            "2027-02-03T23:30:00+05:00",
            "2027-02-04T00:30:00+05:00",
            "2027-02-05T20:00:00-08:00",
        ]
    );
}

#[test]
fn generator_refuses_a_directory_that_is_not_empty() {
    let out = TempDir::new().expect("temporary directory");
    std::fs::write(out.path().join("already-here.txt"), "x").expect("write a file");
    let options = Options::new(Experiment::FutureDate, out.path().to_path_buf(), EMAIL)
        .with_start(day("2027-06-13"));

    let error = generate(&options).expect_err("a non-empty directory must be refused");

    assert!(matches!(error, Error::OutNotEmpty(_)), "got {error:?}");
    assert!(out.path().join("already-here.txt").exists());
}

#[test]
fn generator_reports_a_day_list_that_is_too_short() {
    let out = TempDir::new().expect("temporary directory");
    let options = Options::new(
        Experiment::Ties(Variant::Twelve135),
        out.path().to_path_buf(),
        EMAIL,
    )
    .with_dates(vec![day("2027-01-03")]);

    let error = generate(&options).expect_err("a short day list must be refused");

    assert!(
        matches!(
            error,
            Error::TooFewDates {
                needed: 135,
                found: 1
            }
        ),
        "got {error:?}"
    );
}

#[test]
fn day_list_parsing_ignores_comments_and_sorts_the_dates() {
    let text = "# THEo & CAS on the 2027 contribution chart\n\
                2027-01-10  Sun  T\n\
                \n\
                2027-01-03  Sun  T\n";

    let dates = parse_day_list(text).expect("day list parses");

    assert_eq!(dates, vec![day("2027-01-03"), day("2027-01-10")]);
}

#[test]
fn day_list_parsing_names_the_offending_line() {
    let error = parse_day_list("2027-01-03  Sun  T\nnot-a-date  Mon  T\n")
        .expect_err("a malformed line must fail");

    assert!(
        matches!(error, Error::BadDate { line: 2, .. }),
        "got {error:?}"
    );
}

#[test]
fn variants_report_their_own_shape() {
    for (variant, per_day, days) in [
        (Variant::Seven30, 7, 30),
        (Variant::Twelve30, 12, 30),
        (Variant::Seven135, 7, 135),
        (Variant::Twelve135, 12, 135),
        (Variant::One230, 1, 230),
    ] {
        assert_eq!(variant.per_day(), per_day);
        assert_eq!(variant.days(), days);
        assert_eq!(variant.commits(), per_day as usize * days);
        assert_eq!(Variant::from_label(variant.label()), Some(variant));
    }
    assert_eq!(Variant::from_label("9x40"), None);
}
