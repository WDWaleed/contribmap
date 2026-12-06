# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Project skeleton: a Cargo workspace with the `contribmap-core` library, the
  `contribmap` binary, the embedded web server and a development-only testkit,
  on a pinned Rust toolchain.
- `contribmap --version`.
- Layered configuration: a command-line flag beats a `CONTRIBMAP_*` environment
  variable, which beats `contribmap.toml`, which beats the built-in default.
  Unknown keys are rejected rather than ignored, and a file that contains a
  token is refused; `contribmap.example.toml` documents the whole schema.
- Command-line skeleton: every subcommand and every global flag is accepted and
  parsed; the commands themselves report "not implemented" and exit 1.
- Continuous integration on Windows, macOS and Linux: formatting, clippy and the
  test suite, plus a network-surface check that fails the build when a second
  HTTP client or a foreign host literal appears.

