//! The subcommands that exist.
//!
//! Each module owns one command's behaviour and returns an exit code; the
//! argument shapes live in `args.rs` so the whole command line can be read in
//! one place.

pub mod cache;
pub mod calendar;
pub mod context;
pub mod discover;
pub mod github;
pub mod init;
pub mod repos;
pub mod scan;
pub mod status;
