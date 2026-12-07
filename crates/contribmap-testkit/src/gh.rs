//! A stand-in for the `gh` command-line tool.
//!
//! The token fallback in `contribmap_core::github::auth` spawns a real child
//! process, so it cannot be faked with a closure: the test needs a program that
//! behaves like `gh auth token`. These helpers write one — a short script plus a
//! payload file it prints — and report how to run it on the host, which is
//! `/bin/sh <script>` on Unix and `cmd /C <script>` on Windows.
//!
//! The payload is a separate file rather than text quoted into the script, so
//! that no test string has to survive shell quoting on two platforms.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// What the stub does when it is run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Behaviour {
    /// Print the payload on stdout and exit 0.
    Succeeds,
    /// Print the payload on stderr and exit 1.
    Fails,
    /// Wait, then print the payload on stdout and exit 0.
    Slow(u32),
}

/// A script that stands in for `gh auth token`.
#[derive(Debug)]
pub struct GhStub {
    program: PathBuf,
    args: Vec<OsString>,
}

impl GhStub {
    /// A stub that prints `output` on stdout and exits successfully.
    ///
    /// `dir` must exist and be empty enough to hold `payload.txt` and the
    /// script; a `TempDir` is the usual choice.
    pub fn succeeds(dir: &Path, output: &str) -> io::Result<Self> {
        Self::write(dir, output, Behaviour::Succeeds)
    }

    /// A stub that prints `message` on stderr and exits with status 1.
    pub fn fails(dir: &Path, message: &str) -> io::Result<Self> {
        Self::write(dir, message, Behaviour::Fails)
    }

    /// A stub that waits roughly `seconds`, then prints `output`.
    ///
    /// "Roughly" is deliberate: the wait is `sleep` on Unix and `ping` on
    /// Windows, both whole seconds. Callers assert on the timeout error, not on
    /// the elapsed time.
    pub fn slow(dir: &Path, seconds: u32, output: &str) -> io::Result<Self> {
        Self::write(dir, output, Behaviour::Slow(seconds))
    }

    /// The program to spawn: the host shell.
    #[must_use]
    pub fn program(&self) -> &Path {
        &self.program
    }

    /// The arguments to pass it: the script.
    #[must_use]
    pub fn args(&self) -> &[OsString] {
        &self.args
    }

    fn write(dir: &Path, payload: &str, behaviour: Behaviour) -> io::Result<Self> {
        let payload_path = dir.join("payload.txt");
        fs::write(&payload_path, payload)?;

        let (program, script_name, body) = if cfg!(windows) {
            (PathBuf::from("cmd"), "stub.cmd", windows_script(behaviour))
        } else {
            (PathBuf::from("/bin/sh"), "stub.sh", unix_script(behaviour))
        };
        let script = dir.join(script_name);
        fs::write(&script, body)?;

        // Windows needs its shell to be told to run the script and stop; Unix
        // takes the script as the shell's single argument.
        let args = if cfg!(windows) {
            vec![OsString::from("/C"), script.into_os_string()]
        } else {
            vec![script.into_os_string()]
        };

        Ok(Self { program, args })
    }
}

/// The script body for Unix hosts.
///
/// `$0` is the script's own path, so `"$0.payload"` is the payload beside it.
fn unix_script(behaviour: Behaviour) -> String {
    match behaviour {
        Behaviour::Succeeds => "#!/bin/sh\ncat \"$0.payload\"\n".to_string(),
        Behaviour::Fails => "#!/bin/sh\ncat \"$0.payload\" >&2\nexit 1\n".to_string(),
        Behaviour::Slow(seconds) => {
            format!("#!/bin/sh\nsleep {seconds}\ncat \"$0.payload\"\n")
        }
    }
}

/// The script body for Windows hosts.
///
/// `%~dp0` is the script's own directory, with a trailing backslash. `ping` is
/// the wait: `timeout` refuses to run when its input is not a console, which is
/// exactly the situation here.
fn windows_script(behaviour: Behaviour) -> String {
    match behaviour {
        Behaviour::Succeeds => "@echo off\r\ntype \"%~dp0payload.txt\"\r\n".to_string(),
        Behaviour::Fails => {
            "@echo off\r\ntype \"%~dp0payload.txt\" 1>&2\r\nexit /b 1\r\n".to_string()
        }
        Behaviour::Slow(seconds) => format!(
            "@echo off\r\nping -n {} 127.0.0.1 >nul\r\ntype \"%~dp0payload.txt\"\r\n",
            seconds + 1
        ),
    }
}
