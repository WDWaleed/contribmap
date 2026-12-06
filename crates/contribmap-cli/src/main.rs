//! Command-line entry point for `contribmap`.
//!
//! This milestone only establishes the binary, its name and its version; the
//! subcommands arrive at M0.4 and are filled in milestone by milestone.

use clap::Parser;

/// Check a commit-art plan against the GitHub contribution graph.
///
/// Reports what GitHub shows (the actual layer) next to what your local clones
/// contain but GitHub has not counted yet (the projection), always labelled so
/// the two can never be confused.
#[derive(Debug, Parser)]
#[command(name = "contribmap", version, about, long_about = None)]
struct Cli {}

fn main() -> std::process::ExitCode {
    Cli::parse();
    std::process::ExitCode::SUCCESS
}
