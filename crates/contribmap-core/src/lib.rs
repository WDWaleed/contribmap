//! Core library for `contribmap`.
//!
//! The crate holds everything that is not presentation: configuration, GitHub
//! access, local git scanning, the plan, level models, projection,
//! reconciliation and the report types. The command-line interface, the local
//! server and the tests all drive it through this API, so a rule stated here
//! (for example "actual figures are never recomputed", §0 rule 11) holds for
//! every surface.
//!
//! Modules are added milestone by milestone.

pub mod analysis;
pub mod calendar;
pub mod calibrate;
pub mod clock;
pub mod config;
pub mod github;
pub mod levels;
pub mod local;
pub mod model;
pub mod pipeline;
pub mod plan;
pub mod process;
pub mod project;
pub mod provenance;
pub mod reconcile;
pub mod redactor;
pub mod report;

/// Measured numbers for the hot paths (M8.2).
///
/// Test-only, and `#[ignore]`d: it builds a large fixture and takes minutes.
#[cfg(test)]
mod bench;

/// Hooks that exist only in test builds.
///
/// Release builds do not compile this module, so nothing in them can point the
/// GitHub client at another host (§0 rule 11, D21).
#[cfg(feature = "test-support")]
pub mod test_support {
    /// Marker proving the crate was built with the test-only feature.
    pub const ENABLED: bool = true;
}
