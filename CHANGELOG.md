# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.7.0] - 2027-01-22

The remainder. A text day's count has always split in two: the commits GitHub
itemises, and a `non_itemised` remainder that lumped together everything else
GitHub counts — issues, pull requests, reviews, repository creation. This release
asks the API for each type separately, so the remainder becomes a list of what it
is made of and shrinks to what GitHub genuinely will not say.

### Added

- Per-day itemisation of issues opened, pull requests opened, pull request
  reviews and repositories created, fetched per type and cached per type
  (`--refresh` applies). Each type carries its own completeness (D9), so a
  truncated type reads as truncated instead of as a total that looks whole.
- `day` prints the breakdown beneath `not itemised`, with each itemised
  contribution and the repository it belongs to; `day --json` and
  `/api/day/{date}` carry it as `by_type`; the GUI drawer shows it in its GitHub
  section, each contribution linking to its own url.
- An `all types` column in `text-days`, a contribution-type table in `status`,
  and an all-types table in `distribution`. The distribution table is a second
  table rather than extra columns, because the first one is commit-only by
  construction (D14) and adding a review to a commit total is exactly the
  confusion the separation exists to prevent.
- `contribmap github verify` probes the per-type schema — the four aggregates,
  the four connections, the union members behind each title, and whether forks
  and discussions are retrievable at all. They are not, so they stay in the
  remainder and are recorded as *not individually retrievable* in
  `docs/github_verification.md`.

### Changed

- The remainder is now reported twice, because there are two questions. `not
  itemised` is what no repository explains; `unattributed` is what no type
  explains. The second is absent — never zero — when a type could not be read in
  full or the itemisation claims more than the remainder holds, so "nothing left
  over" and "cannot say" stay different answers.
- A type that is incomplete is displayed as a **floor** with its state beside the
  count. Counts used for arithmetic still refuse to answer unless every type in
  the window is complete; only the display reads the partial counts.

### Security

- `day --json --redact` printed clone subjects, repository names, source refs and
  commit shas. The document was serialised straight out instead of through the
  redactor that every other `--json` path already used. Issue titles and urls in
  the same document would have made this worse, but it was not new — and no test
  noticed, because the redaction tests cover the year report.

## [0.6.0] - 2027-01-21

The browser. `contribmap serve` had an API and a placeholder page; it now has a
page: the year drawn as a contribution graph, with every projection hatched and
every number carrying where it came from. Nothing about what the numbers *mean*
changed — this release is about being able to look at them without a terminal.

### Added

- The web interface: a year contribution graph laid out the way GitHub draws it,
  with text days ringed, days the plan has lost or is about to lose ringed in
  their own strokes, and future-dated commits marked with a corner dot.
- Controls for the target, the layers, what the projection includes, the level
  model and the view mode (`actual`, `projected`, `plan`, `diff`). An override
  the server will not apply is refused with `unsupported_override` and the report
  stays on screen rather than disappearing.
- A day drawer with four separate sections — what GitHub counted, what the clones
  hold, what the model expects, and what the two layers could not reconcile —
  fetched per day so a day's evidence is not carried in the year report.
- Summary, warnings and distribution panels: the figures the command line prints,
  each with its provenance badge; every warning with a severity and a jump to the
  day it is about; and commit contributions per repository, labelled commit-only
  because neither layer attributes an issue or a review to a repository.
- Dark and light themes, following `prefers-color-scheme` on first load and
  remembered per tab afterwards.
- Keyboard access throughout: a roving tabindex across the graph, arrows to move
  by day and week, Home and End for the year's ends, Enter and Space to open a
  day, and focus returning to the cell a drawer was opened from.
- An end-to-end suite (Chromium, a real server, real git, a fake GitHub) and a
  contract test that pins the shapes the page reads against the goldens.

### Changed

- **Cells are painted from the level GitHub returned, through the palette for the
  current theme** (D12, amended). The API returns its *light* ramp whatever theme
  the page is in, so painting that string verbatim — which is what D12 said —
  put a near-white square on a quiet day and a dark green on a busy one in dark
  mode. The configured `[palette]` governs the dark theme and GitHub's light ramp
  the light one; the terminal already worked this way.

### Fixed

- `allow_local_fallback` now does what D16 says. It was read from the
  configuration and never used: `build_views` returned `ActualUnavailable`
  whenever `source = "both"` had no calendar, so the opt-in could not be reached,
  and a failure to *obtain* a token (the common case — `gh` not on `PATH`) exited
  before the fallback was even considered. A run that asks for both layers and
  cannot have them now degrades to commit-only local figures with the
  `actual_unavailable` banner when the flag is set, and still refuses — with the
  instruction that says how to continue — when it is not. `source = "github"` is
  unchanged: there is no local half to fall back to.
- The page said "No token in this URL" after a reload, and after a second
  `serve --open` on a port a tab was already showing. The fragment is cleared as
  soon as it is read, so a second load of the document had nothing to find, and a
  tab already on the origin does not reload when only the fragment changes.
- The page went blank against real data with three 200s in the network log:
  `api` and `local` on a repository row are omitted when a layer does not cover
  that repository, and the distribution panel read `.value` of `undefined`. A
  layer that is not covered is now left out rather than drawn as a zero.

### Security

- The per-run token is kept for the tab in `sessionStorage` instead of only in
  memory. It outlives the document so a reload works, and it still reaches no
  request line, no server log, no `Referer` and no address bar; it is per-origin,
  per-tab, and gone when the tab closes.

## [0.5.0] - 2027-01-18

The local server. Every number the library computes now has an HTTP face, so a
browser can draw the year without the command line being involved — and the
server holds one snapshot of the data, so two views of it cannot disagree.

### Added

- `contribmap serve [--port <n>] [--open]`: a loopback server that loads both
  layers once, prints its URL with the token in the fragment, and stops cleanly
  on Ctrl-C. Port 0 asks the operating system for a free one.
- The read API: `/api/health`, `/api/config`, `/api/year`, `/api/calendar`,
  `/api/day/{date}`, `/api/repos/text-days`, `/api/reconcile` and
  `/api/warnings`. Payloads are the documents the command line writes, byte for
  byte — a test asserts `/api/year` equals `export --json`.
- `POST /api/rescan` and `POST /api/refresh`, each touching one layer and one
  cache: a rescan never resolves a token or calls GitHub, and a refresh never
  walks a disk.
- `docs/api.md` (routes, parameters, error format, provenance) and
  `docs/threat_model.md` (what the server protects against and what it does not).
- Embedded web assets via `rust-embed`, with an app-shell fallback, content
  types, `immutable` caching for hashed names only, and a placeholder page that
  explains how to build the UI while `web/dist` is empty.

### Security

- Loopback only, asserted on the bound address.
- A per-run token of 256 bits from the OS source, printed in the URL fragment so
  it never reaches a request line, a server log or a `Referer` header, and
  compared in constant time.
- A `Host` allow-list (DNS-rebinding defence), an `Origin` check on every write,
  no CORS headers anywhere, and `Cache-Control: no-store` on the API.
- `Content-Security-Policy: default-src 'self'` and `nosniff` on assets, with
  path traversal refused before lookup in its raw and percent-encoded spellings.

### Changed

- The reporting pipeline moved from the CLI into `contribmap_core::pipeline`, so
  the server and the commands build the same state instead of two that could
  drift. `Run` now retains the plan header, the repository list and the viewer,
  which is what lets a rebuild of one layer keep the other.
- No subcommand is a stub: the not-implemented path is gone.

## [0.4.0] - 2027-01-17

The command line: every layer the library had been computing finally has a way
to be read, filtered and gated on. Nothing here changes what the numbers mean —
it puts them where a person can act on them, and labels the ones that are
projections every time they appear.

### Added

- The commands `init`, `discover`, `scan`, `repos`, `cache`, `status`, `day`,
  `text-days`, `distribution`, `reconcile`, `graph`, `export`, `check` and
  `calibrate`, all sharing one pipeline so two reports can never disagree about
  the same year.
- `init` writes a starter configuration and refuses to overwrite one that already
  exists; the token is never written to it.
- `discover` walks the configured roots once, caches the result and re-validates
  it before trusting it; `--rediscover` ignores the cache.
- `scan` with `--fetch`, which runs `git fetch --all --prune` in every clone and
  says that it is contacting the remotes.
- `status`: the year, which layers contributed, the target, the level model with
  its historical and holdout fits, the age of GitHub's data, text-day progress,
  warnings critical first, the latest text day with its last local commit, and
  the next day that needs contributions.
- `day`, `text-days`, `distribution` and `reconcile`, keeping the layers apart in
  the order they stack: GitHub's figures, then the API's per-repository split,
  then the clones' commits, then the projection when it disagrees.
- The terminal graph in four modes — `actual`, `projected`, `plan` and `diff` —
  with `--compact`, `--ascii`, month labels and a legend, and colour never the
  only signal.
- `export --format json|csv`, writing the `YearReport` or one row per day, and
  refusing to overwrite without `--force`.
- `check`, a gate for a hook: exit 3 when a critical finding is definite, 4 when
  a decision is unknown because it rests on stale data, an incomplete scan or an
  incomplete breakdown, and 0 otherwise. `--strict` raises the threshold to
  warnings; `--require-fresh` refuses a cached answer.
- `calibrate`, reporting each candidate's fit, the chosen model, the confusion
  table and an honest note when the holdout could not be measured.
- The global flags `--source`, `--target`, `--refresh`, `--allow-local-fallback`,
  `--no-cache`, `--today`, `--jobs` and `--verbose`, and `--json` on every
  reporting command.
- `--redact` across the new outputs: JSON payloads and every identifier string
  printed, with a stable salted pseudonym per term.

### Changed

- Without GitHub access the default `both` mode fails with exit 4 instead of
  quietly falling back to local commits. The fallback is opt-in through
  `allow_local_fallback`, and every output says when it is in use.

### Fixed

- `Analysis::at_least` compared severities the wrong way round, so every warning
  counted as "at least critical" and `check` would have failed on an info line.
  The comparison is now correct, with a regression test.

## [0.3.0] - 2027-01-10

The plan, the levels and the projection: what the year is meant to look like,
what GitHub's own levels imply about it, and what the clones add to a day GitHub
has not counted yet. Every projected number says that it is one.

### Added

- Plan import from a CSV of dates and roles, or a plain list of days, giving each
  date a text role with its glyph, a background role with its planned level, or no
  role at all, together with the daily target. Days the plan does not mention are
  still reported, so activity outside the plan stays visible rather than being
  silently dropped.
- Projection of every day over GitHub's actual calendar: the actual count where
  GitHub has one, plus the local commits it has not reflected — unpushed commits,
  commits reachable only from other branches, and commits dated after today — each
  included only when the run asked for it, and each labelled as a projection
  rather than as an actual figure.
- An active-day-quartile level model, calibrated against GitHub's real levels with
  the train/holdout split fixed before any model is scored, reporting an in-sample
  historical fit and a separate holdout fit with the number of days each was
  measured on. Exactly one population entry exists per calendar date, so a level is
  never computed from a population that disagrees with the calendar.
- Like-for-like reconciliation of each repository and day, keeping the local and
  API counts beside the difference instead of replacing them, and listing the
  blockers when the two may not be compared at all. One repository's surplus is
  never netted against another's shortfall, and the three totals — calendar,
  attributed commits, and the part no repository explains — stay separate.
- Projections flagged `uncertain` when another admissible rule would have decided
  differently, and `incomplete` when a matched repository could not be read in
  full, so a lower bound is never presented as a count.
- A provenance class for every numeric field of the report JSON — `github`,
  `local`, `projection`, `derived`, `config` or `meta` — carried by a wrapper for
  every summary statistic and by a registry for the rest, with a contract test
  that fails on an unclassified number and on a registry entry that matches
  nothing.
- Text-day statuses (`met`, `short`, `overshoot`, `upcoming`, `missing`), level
  statuses, and the warnings that follow from them, including
  `breakdown_incomplete`, `scan_incomplete`, `projection_extrapolated`,
  `projection_unreliable` and `eligibility_uncertain`. Every warning records which
  layers it depends on and whether those layers were degraded, so an answer that
  rests on stale data or an incomplete scan is reported as unknown rather than as
  a pass or a failure.
- Report JSON at `schema_version` 1 — the year report, the day detail and the
  reconciliation — with the layers nested under `actual`, `local` and `projected`,
  unknown figures absent rather than zero, and output byte-for-byte deterministic
  for equal inputs.
- The text-day queries: the commit-only repository distribution on text days with
  the API's and the clone's counts side by side, the last commit of a day from the
  local layer only, and the latest text day with contributions and the next one
  that still needs them.
- One redactor for every outgoing string class, replacing each registered term
  with a stable salted pseudonym in its plain, percent-encoded and path-separator
  forms, so two redacted reports can still be compared with each other.
- Golden JSON for a deterministic fixture, compared byte for byte on every run,
  and a leak test over a fixture of distinctive identifiers.

## [0.2.0] - 2027-01-03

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

[Unreleased]: https://github.com/WDWaleed/contribmap/compare/v0.7.0...HEAD
[0.7.0]: https://github.com/WDWaleed/contribmap/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/WDWaleed/contribmap/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/WDWaleed/contribmap/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/WDWaleed/contribmap/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/WDWaleed/contribmap/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/WDWaleed/contribmap/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/WDWaleed/contribmap/releases/tag/v0.1.0
