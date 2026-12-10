//! Running `git` and reading its log (D3).
//!
//! The tool shells out to the user's own `git` rather than linking a library, so
//! what it sees is exactly what the user's git sees. Every spawn uses an argument
//! array — never a shell string — with prompts disabled and both pipes drained.

pub mod parse_log;
pub mod runner;

pub use parse_log::{parse, ParseError, RawCommit};
pub use runner::{GitError, GitRunner};
