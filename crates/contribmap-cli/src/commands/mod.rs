//! The subcommands that exist.
//!
//! Each module owns one command's behaviour and returns an exit code; the
//! argument shapes live in `args.rs` so the whole command line can be read in
//! one place.

pub mod cache;
pub mod calendar;
pub mod calibrate;
pub mod check;
pub mod context;
pub mod day;
pub mod discover;
pub mod distribution;
pub mod export;
pub mod github;
pub mod graph;
pub mod init;
pub mod plan;
pub mod reconcile;
pub mod reference;
pub mod repos;
pub mod scan;
pub mod serve;
pub mod status;
pub mod text_days;
