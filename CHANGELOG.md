# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.0.0] - 2027-01-24

The release. The tool has done what it does since 0.7; what this release adds is
everything a 1.0 has to carry around it: a guide and a reference for every
command, configuration key and screen; shell completions and a manual page
generated from the same clap definition as the binary; and a release workflow
that builds the UI into the binary for five targets on a pushed tag, refuses to
run unless the tag is the version in `Cargo.toml`, and opens a draft release
whose notes are the matching changelog section. From this release on, SemVer
covers the CLI flags, exit codes, config keys, API routes and `schema_version`
(D22).

### Added

- The user guide and reference. `README.md` has install, quick start and two
  screenshots made with `--redact`; `docs/configuration.md` documents every key
  with its type, default, example and the validation rules; `docs/gui.md`
  describes the graph, the controls — and which of them are requests the server
  checks rather than applies — the day drawer and the panels; `docs/faq.md`
  answers how GitHub counts contributions, what eligibility needs, why unpushed
  and pending commits are separate, what the scan covers, completeness states,
  calibration fits, provenance classes, the caches, tokens and a worked example.
  Every GitHub-behaviour statement is tagged *documented by GitHub*, *verified by
  experiment* with its date, or *estimate*, and links the experiment and
  verification records.
- `contribmap completions <shell>` and `contribmap manpage`, generated from the
  clap definition. Committed completions for bash, zsh, fish, PowerShell and
  elvish live in `completions/`, the manual page is `docs/contribmap.1`, and
  `docs/cli.md` is rendered from the same help output. `tests/reference.rs`
  fails when any of them drifts from `--help`; `CONTRIBMAP_BLESS=1` regenerates
  them.
- `.github/workflows/release.yml`: a `guard` job that refuses the run unless the
  tag equals the version in `Cargo.toml` (`scripts/check-release-tag.sh`), a
  `build` job over five targets — Linux x86_64 and aarch64, macOS x86_64 and
  aarch64, Windows x86_64 — that builds the UI first and packages the binary
  with the licences, and a `release` job that writes `SHA256SUMS`, takes its
  notes from the matching `CHANGELOG.md` section (`scripts/release-notes.sh`)
  and opens a draft GitHub release. A `-rc.N` tag is marked as a pre-release.
- `docs/release_checklist.md`: the exact order a release follows — bump,
  closeout, tag, push the commits then the tag, verify the draft, publish — with
  the commands and what to look at.
- `tests/clean_clone.rs`: a clone of the committed tree into a temp directory,
  `npm ci`, the UI build, the release binary, the fixture and the fake GitHub
  server; it runs `status --json`, `graph --ascii`, `export --json` against the
  golden's shape, one `/api/year` request against the server, and asserts that
  a `source = "local"` run makes zero requests.
- D27's privacy statement is now reproduced word for word in `--help` and in
  the GUI's About section, as the decision always asked; it was already in the
  README, paraphrased.
- `tests/docs.rs`: every `contribmap ...` line in a fenced block of the README,
  configuration, GUI and FAQ documents is extracted and run against a local
  fixture; a non-zero exit fails the test.

### Fixed

- `export --json` round-tripped the report through a `serde_json::Value`, whose
  map sorts the keys, while `/api/year` and the golden `year_report.json` keep
  the order the struct declares. The two documents disagreed byte for byte,
  which `docs/api.md` says they must not. An unredacted export is now the
  report as declared; a redacted one still walks the parsed value and is in
  name order.
- A cache hit re-stamped the calendar's `fetched_at` with the time of the run,
  so a cached report claimed its GitHub figures were seconds old and two runs
  sharing a cache produced different `generated_at` values. A hit now keeps the
  entry's `fetched_at` (the oldest window wins), and the calendar's `stale` flag
  follows the freshness instead of staying false — which is what makes the
  `stale_data` warning reach a report built from a stale cache.

## [1.0.0-rc.1] - 2027-01-23

The release candidate. Nothing new to look at, which is the point: this release is
the tool asked the questions its author did not think of — a shallow clone, a
worktree, an empty repository, a calendar whose total disagrees with its own days,
a token revoked halfway through a run — and answering with data or a named error
instead of a guess. Most of those already behaved correctly, so most of what is
here is proof rather than repair. The rest is speed: a scan that asks git each
question once is four times faster than one that asked twice, and the default
scan is no longer serial.

### Added

- `docs/performance.md` and the benchmark behind it
  (`crates/contribmap-core/src/bench.rs`): the discovery walk, reading the
  clones, a cold and a warm scan, the whole run, projection and analysis, report
  and serialisation, an API refresh and resident memory, measured on a
  deterministic 50-repository, 10 000-commit fixture. The benchmark is the only
  source these figures may come from.
- `contribmap-testkit::scale`: a fixture builder that writes the 10 000 commits
  through `git fast-import` deterministically, so a performance claim can be
  re-measured instead of remembered.
- Sixteen edge-case shapes in `crates/contribmap-core/tests/edge_cases.rs`: an
  empty repository, a tag-only clone, a shallow clone and its unshallowing, a
  detached head, a worktree, a submodule, a non-UTF-8 message, a pre-epoch stamp,
  a future-dated commit, a clock-skewed commit, a 4000-character subject, a
  replace ref, a clone that never answers, a directory that is not a repository,
  and one broken clone among good ones.
- Eight GitHub shapes in `github::edge_cases`: an account with no contributions,
  a year whose first and last weeks are partial, an unknown `contributionLevel`, a
  calendar whose total disagrees with its days, a year at exactly the 366-day span
  limit, a repository renamed since the contribution, a breakdown truncated by
  `maxRepositories`, and a token revoked between the identity query and the
  calendar.
- A `release` job in continuous integration on all three platforms. It builds the
  UI, then the binary with `--locked`, then *runs* it and asserts the embedded
  shell is the real one — `web/dist/index.html` must carry a script tag and the
  binary must be over a megabyte. A release build that compiles but does not
  start, or that ships the placeholder page, is not a release.
- A `Goldens unchanged` step after the suite: `git diff --exit-code` over the
  goldens and the web sources, so a report that changed shape without anyone
  saying so fails there. On Windows the same step is the proof that
  `.gitattributes` held the goldens at LF, because the comparison is byte for
  byte.
- A cross-platform section in `docs/manual_test.md` (A8): what each platform
  needs, the commands, what to look at, and which of the claims are still
  unverified.

### Changed

- Scanning asks git each question once. The refs are read once with
  `%(symref)` and the default branch is decided from that snapshot, so the cache
  key and the scan share one decision instead of computing it twice; the shallow
  file answers "is this shallow", "from when" and "has it been unshallowed"
  together; the shallow and grafts paths come from one `rev-parse --git-path`
  with two arguments; `git --version` is asked once per scan rather than once per
  repository; and `read_clones` asks its two questions per path in parallel,
  folding the answers in walk order. On the fixture: a cold scan 20.5 s and 1000
  git calls becomes 3.38 s and 201, a warm scan 33.9 s and 700 becomes 1.30 s and
  101, the whole run 47.1 s becomes 4.67 s, and reading the clones 4.4 s becomes
  1.59 s.
- The scan-cache fingerprint is a pure function of what the scan has already
  read, so it no longer asks git anything. Four parts left it because they were
  never inputs: the root commits (a function of the refs), the replacement refs
  (already in the refs listing), `HEAD`'s object (nothing reads it) and the remote
  URL (matching decides the repository on every run).
- The default parallelism is the `min(cores, 8)` D25 always said it was. It had
  been one thread, because `jobs.unwrap_or(0).max(1)` turned rayon's "one per
  core" into a single worker.
- A warm scan cache used to cost more than the cold scan it replaced. It now
  saves time as well as calls, and the two numbers are in `docs/performance.md`
  rather than assumed.

### Fixed

- `--source local` reported a complete scan of nothing —
  `local_scan: { "complete": true, "repos": [] }` — because with no repository
  list every clone came back unmatched and only matched clones were scanned. A
  clone with no repository to match is now scanned as itself, and its eligibility
  reads `uncertain(unmatched, default_branch, relationship)` instead of claiming a
  default branch nobody confirmed; `repos` labels it "local only".
- A commit-only run printed `incomplete: a matched repository could not be read
  in full` when nothing had failed to read, because the comparison was unknown
  rather than the scan incomplete. The line is suppressed when the run is
  commit-only, and the `commit-only` line states the real reason.
- Shallow clones, worktrees, empty repositories, partial GitHub responses, rate
  limits and access errors: all six already returned data or a named error, and
  the work was proving it. What was missing was the proof and a place for the
  next "git or GitHub did something odd" test to go.

### Security

- `docs/threat_model.md` now covers the whole tool rather than only the server:
  untrusted inputs, what happens to the token, the network, subprocesses,
  self-denial-of-service, and the things it deliberately does not protect
  against — with the test commands that verify each claim.
- Every parser the tool does not control has a property test: the git log
  (arbitrary bytes, the record count, a wrong field count), the two plan
  importers (arbitrary text, dates inside the plan year, a generated plan reading
  back unchanged, a multi-character glyph refused), and the three GraphQL
  response parsers, driven through the real entry points with generated JSON
  whose keys come from the field vocabulary the queries actually use. The
  property is not "it parses" but "it produces data or a named error, never a
  panic and never a figure invented from a document that did not say it".
- `crates/contribmap-cli/tests/secrets.rs` runs every command, with and without
  `--verbose`, and asserts the token and a distinctive substring of it appear in
  neither stream, that a refusal does not echo it back, and that it was never
  written to the cache. It also pins which commands must not touch the network:
  `source = "local"` makes no request for eleven of them, and does for
  `calendar`, `repos`, `reconcile` and `calibrate`, because GitHub is their
  subject.
- A release build cannot be pointed at another API host. The override exists only
  under `test-support`, and the `cfg` is the argument: the test that sets it is
  not compiled into a release at all.
- The dependency audit found no vulnerabilities in 251 crates. `serde` 1.0.229
  had been yanked and is now 1.0.230; `chrono`'s RUSTSEC-2026-0543 (unmaintained,
  no fixed upgrade) is accepted with its reason recorded in
  `docs/decisions.md`; `npm audit` reports nothing.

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

[Unreleased]: https://github.com/WDWaleed/contribmap/compare/v1.0.0...HEAD
[1.0.0]: https://github.com/WDWaleed/contribmap/compare/v1.0.0-rc.1...v1.0.0
[1.0.0-rc.1]: https://github.com/WDWaleed/contribmap/compare/v0.7.0...v1.0.0-rc.1
[0.7.0]: https://github.com/WDWaleed/contribmap/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/WDWaleed/contribmap/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/WDWaleed/contribmap/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/WDWaleed/contribmap/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/WDWaleed/contribmap/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/WDWaleed/contribmap/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/WDWaleed/contribmap/releases/tag/v0.1.0
