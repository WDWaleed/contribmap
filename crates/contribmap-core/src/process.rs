//! Running a child process with a timeout.
//!
//! Two callers need this — `gh auth token` and every `git` invocation — and both
//! need the same three things: both pipes drained (a child that fills one blocks
//! forever), a deadline that actually kills the child, and a status that is data
//! rather than an error so the caller can decide what a non-zero exit means.
//!
//! The subtlety is the timeout path: a killed shell may leave a grandchild
//! holding the pipe, so the reader threads are left to finish on their own. Joining
//! them there would reintroduce the hang the timeout exists to prevent.

use std::io::Read;
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

/// What a finished child produced.
#[derive(Debug)]
pub struct Output {
    /// Standard output, undecoded.
    pub stdout: Vec<u8>,
    /// Standard error, undecoded.
    pub stderr: Vec<u8>,
    /// How it exited.
    pub status: ExitStatus,
}

impl Output {
    /// Standard output as text, replacing anything that is not UTF-8.
    #[must_use]
    pub fn stdout_lossy(&self) -> String {
        String::from_utf8_lossy(&self.stdout).into_owned()
    }

    /// Standard error as text, trimmed and lossily decoded.
    #[must_use]
    pub fn stderr_lossy(&self) -> String {
        String::from_utf8_lossy(&self.stderr).trim().to_string()
    }
}

/// Why a child could not be run to completion.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The program could not be started.
    #[error("could not be run: {0}")]
    Spawn(String),
    /// It did not finish in time and was killed.
    #[error("did not answer within {0} s")]
    Timeout(u64),
    /// Waiting for it failed.
    #[error("could not be waited for: {0}")]
    Wait(String),
}

/// Runs `command` with both pipes captured and a deadline.
///
/// The caller configures the command — arguments, environment, working
/// directory — because those differ per call site; this function owns only the
/// parts that must not be got wrong twice.
///
/// # Errors
///
/// [`Error::Spawn`] when the program is not there, [`Error::Timeout`] when the
/// deadline passes, [`Error::Wait`] when waiting fails. A non-zero exit is *not*
/// an error: it comes back in [`Output::status`].
pub fn run(command: &mut Command, timeout: Duration) -> Result<Output, Error> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| Error::Spawn(error.to_string()))?;

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let out_reader = std::thread::spawn(move || read_all(stdout));
    let err_reader = std::thread::spawn(move || read_all(stderr));

    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(Error::Timeout(timeout.as_secs()));
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Error::Wait(error.to_string()));
            }
        }
    };

    Ok(Output {
        stdout: out_reader.join().unwrap_or_default(),
        stderr: err_reader.join().unwrap_or_default(),
        status,
    })
}

/// Reads a pipe to the end, replacing anything that is not UTF-8.
fn read_all(mut stream: Option<impl Read>) -> Vec<u8> {
    let mut buffer = Vec::new();
    if let Some(stream) = stream.as_mut() {
        let _ = stream.read_to_end(&mut buffer);
    }
    buffer
}
