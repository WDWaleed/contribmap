# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0] - 2026-12-11

The local layer: what the clones on disk contain, and what of it GitHub has not
counted yet. Every local figure is labelled as local, and nothing here is ever
presented as the actual calendar.

### Added

- Local repository discovery: one walk of the configured roots, cached, that
  recognises a clone by its `.git` directory or file, skips bare repositories,
  collapses linked worktrees, honours exclusion globs, and includes explicitly
  configured clones whether or not the walk reaches them.
- Matching of each clone to a GitHub repository by its remote — every URL form
  git accepts, with credentials stripped and case ignored — producing matched
  clones, clones GitHub does not know, and repositories that contributed but have
  no clone.
- Scanning of the branches and remote-tracking branches present in each clone
  (never tags, stashes, notes or replacement objects), with each commit classified
  as on the remote default branch, unpushed, or pending by reachability rather
  than by the label git printed.
- Per-commit eligibility from four separately evidenced conditions — linked
  e-mail, standalone repository, branch, and relationship — where one failure
  makes a commit ineligible, one unknown makes it uncertain with every reason
  listed, and only positive evidence ever establishes anything. An organisation
  appearing in a repository list, a `READ` permission and visibility are never
  evidence; `gh-pages` commits and extra projection branches stay uncertain.
- Identity filtering by e-mail, with the commits it excludes still listed and
  their reason shown.
- Future-dated commits flagged from their own offset, so a preview of a year that
  has not started does not depend on the machine's time zone.
- Per-repository scan completeness: a shallow clone is partial from the date its
  history was cut, an unreadable or timed-out repository is failed with its
  reason, and directories the walk could not read are reported rather than
  silently skipped.
- A scan cache validated against the refs, the head, shallow state, root commits,
  remotes, the classification inputs, replacement refs, grafts and the versions of
  git and of the parser — and never filled by a failed or partial scan.
- The default branch is decided in a fixed order, and a clone whose default can
  only be guessed says so instead of pretending.

## [0.1.0] - 2026-12-07

The GitHub actual layer: what GitHub itself says each day, with authentication,
an auditable completeness state, a cache that never presents stale data as fresh,
and two commands that let the user check the tool against their own profile.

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
  parsed; commands report "not implemented" and exit 1 until their milestone.
- Continuous integration on Windows, macOS and Linux: formatting, clippy and the
  test suite, plus a network-surface check that fails the build when a second
  HTTP client or a foreign host literal appears.
- Authenticated contribution calendar retrieval: GitHub's own counts, levels and
  colours for every day of a year, with window planning inside the span GitHub
  actually accepts (366 days, measured rather than assumed).
- Per-repository, per-day commit counts with an auditable completeness state —
  `complete`, `truncated`, `visibility_limited`, `mismatch` or `unknown` —
  checked against GitHub's own commit totals, so a window that cannot be fully
  enumerated says so instead of reporting a missing repository as a zero.
- Repository relationship evidence: the viewer's permission on each repository,
  its owner, its parent when it is a fork, and the organisations the viewer
  belongs to — each recorded as `None` when the token cannot read it, never
  defaulted to a guess.
- `contribmap calendar [--year] [--day] [--json]`: the year's totals, active
  days, busiest day and a per-month table, and with `--day` that day's level,
  colour, repositories and the part of the count that no repository explains.
  `--json` emits the same data with `schema_version: 1` and `provenance: github`.
- `contribmap github verify [--out] [--probe-day]`: a fixed battery of read-only
  probes that measures what the token can actually see — calendar access, the
  maximum accepted date span, private contribution visibility, attribution
  completeness and relationship evidence — and prints separate verdicts rather
  than one optimistic summary.
- A response cache with real freshness rules: a hit only inside its lifetime, a
  refetch beyond it, and the previous answer served marked `stale` with its age
  when the network fails. Authentication failures never fall back to the cache.

### Security

- The GitHub token is never written to a configuration file, a cache, a log or an
  export. It is held in a type that cannot be printed, is zeroised when dropped,
  and is redacted out of any text that reaches a message.
- Cache entries live in a namespace derived from a per-install random salt and
  the token, so the directory reveals nothing about the credential, and a rotated
  token starts a new namespace instead of reading the old one.
- The client sends only GraphQL `query` documents and refuses anything else
  before it reaches the network, because a classic token would carry write
  access.

[Unreleased]: https://github.com/WDWaleed/contribmap/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/WDWaleed/contribmap/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/WDWaleed/contribmap/releases/tag/v0.1.0
