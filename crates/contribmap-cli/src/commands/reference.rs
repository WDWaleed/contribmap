//! The reference commands: shell completions and the man page (M9.1).
//!
//! Both are generated from the same clap definition the binary parses, so the
//! completion script and the manual page cannot drift from the command line.
//! Neither needs a configuration file: they describe the binary, not a run, so
//! `main` dispatches them before the loader reads anything.
//!
//! The committed copies live in `completions/` and `docs/contribmap.1`; the
//! commands to regenerate them are in `docs/site/src/reference/cli.md`.

use std::io::Write;
use std::process::ExitCode;

use clap::CommandFactory;
use clap_complete::Shell;
use clap_mangen::Man;

use crate::args::Cli;
use crate::Failure;

/// `contribmap completions <shell>`: the completion script on stdout.
pub fn completions(shell: Shell) -> Result<ExitCode, Failure> {
    let mut command = Cli::command();
    let name = command.get_name().to_owned();
    let mut stdout = std::io::stdout();
    clap_complete::generate(shell, &mut command, name, &mut stdout);
    stdout
        .flush()
        .map_err(|error| Failure::Write("completions".to_string(), error.to_string()))?;
    Ok(ExitCode::SUCCESS)
}

/// `contribmap manpage`: the roff manual page on stdout.
pub fn manpage() -> Result<ExitCode, Failure> {
    let command = Cli::command();
    let mut stdout = std::io::stdout();
    Man::new(command)
        .render(&mut stdout)
        .map_err(|error| Failure::Write("manpage".to_string(), error.to_string()))?;
    stdout
        .flush()
        .map_err(|error| Failure::Write("manpage".to_string(), error.to_string()))?;
    Ok(ExitCode::SUCCESS)
}
