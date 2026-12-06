//! Local HTTP API and embedded web UI host for `contribmap`.
//!
//! The server binds loopback only, authenticates every `/api` request with a
//! per-run token and serves the compiled single-page app from inside the
//! binary (D18). It is populated from M5 onwards; this milestone only creates
//! the crate so the workspace layout is final from the first commit.
