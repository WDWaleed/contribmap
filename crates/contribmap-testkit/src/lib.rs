//! Test and experiment support for `contribmap`.
//!
//! Fixture repositories, a fake GitHub server and the generator that builds the
//! repositories used to measure GitHub's undocumented contribution behaviour.
//!
//! This crate is never a dependency of the shipped binary.

pub mod experiment;
pub mod fake_github;
pub mod gh;
pub mod repo;
pub mod scale;
