# Contributing

This page is what a change to `contribmap` has to pass: the gates, the test
suites and what each one protects, how to regenerate the generated files, and
the rules the documentation test enforces.

**On this page**

- [The gates](#the-gates)
- [The test suites](#the-test-suites)
- [Regenerating generated files](#regenerating-generated-files)
- [The documentation test's rules](#the-documentation-tests-rules)
- [The release checklist in brief](#the-release-checklist-in-brief)

## The gates

**The Rust gate**, before every commit:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

**The web gate**, when `web/` changes:

```sh
npm --prefix web run lint
npm --prefix web test -- --run
npm --prefix web run build
```

**The docs gate**, when `docs/site/` changes:

```sh
mdbook build docs/site
cargo test -p contribmap-cli --test docs
cargo test -p contribmap-cli --test reference
```

CI runs the same gates: the `test` job on three operating systems, `release`,
`web`, `docs` (which installs the pinned mdBook and builds the book) and
`network-surface` (the network allow/deny check).

## The test suites

| Suite | What it protects |
|---|---|
| `crates/contribmap-cli/tests/docs.rs` | every `contribmap …` command in the documentation runs against a local fixture; the README keeps the privacy statement word for word |
| `crates/contribmap-cli/tests/reference.rs` | `docs/site/src/reference/cli.md`, `docs/contribmap.1` and `completions/*` match the binary |
| `crates/contribmap-cli/tests/commands.rs` | the command surface — offline, or asserting what it refuses |
| `crates/contribmap-cli/tests/config_cli.rs` | the command-line contract: which commands exist, how configuration layers rank, which mistakes are refused |
| `crates/contribmap-cli/tests/calendar.rs`, `github_verify.rs`, `types.rs`, `fallback.rs` | the GitHub-backed commands against a fake GitHub server, and the opt-in local fallback |
| `crates/contribmap-cli/tests/secrets.rs` | what the tool must never do with the token |
| `crates/contribmap-cli/tests/clean_clone.rs` | a fresh clone can build the UI and the release binary and get a report |
| `crates/contribmap-cli/tests/release_consistency.rs` | `CHANGELOG.md` and the crate version agree at a tag point |
| `crates/contribmap-core/tests/edge_cases.rs` | real-world repositories the scanner has to survive: empty, shallow, detached head, worktree, submodule, pre-1970 dates, non-UTF-8 messages |
| `crates/contribmap-core/tests/golden/` | the golden report documents |
| `crates/contribmap-server/tests/api.rs`, `security.rs`, `assets.rs` | the read API's payloads and errors, D18's security rules, the embedded assets and path traversal |
| unit and property tests in `contribmap-core` | parsing, levels, calibration, projection, provenance contract, redaction leak tests |
| `web/src/**/*.test.ts(x)` | the page's logic, components, palette contrast and API contract |
| `web/e2e/` | the end-to-end page against a real server |

The tests are the specification: a claim in the documentation that a test
guards is only as true as the test.

## Regenerating generated files

- **The reference artifacts** — after any change to the command line:

  ```sh
  CONTRIBMAP_BLESS=1 cargo test -p contribmap-cli --test reference
  ```

  rewrites `docs/site/src/reference/cli.md`, `docs/contribmap.1` and the five
  completion scripts.

- **The screenshots** — from the repository root, with a debug binary built and
  Playwright's Chromium installed:

  ```sh
  node web/scripts/screenshot.mjs
  ```

  The script builds the fixture, starts the server with `--redact` on, and
  writes the images into `docs/site/src/images/`.

- **The book** — `mdbook build docs/site`; the output goes to `docs/site/book/`,
  which is gitignored.

## The documentation test's rules

`tests/docs.rs` reads every document in its `DOCS` list and runs every line in a
fenced code block that starts with `contribmap ` (after an optional `$ `)
against a fixture: a local-only configuration, a plan of five Sundays in January
2027 and one clone. The rules a new page has to follow:

- **A runnable command is a plain argument list.** The test spawns the binary
  without a shell, so a fenced `contribmap …` line must not contain `>`, `|`,
  `&&`, a quoted path with spaces or a trailing comment. Put shell syntax inline
  in prose instead.
- **A shape is a placeholder.** A line that shows a form rather than a command
  must contain `<`, `[` or `...`; placeholders are skipped and counted.
- **`serve` is the one named skip.** The skip list is `SKIPPED` in `tests/docs.rs`;
  the test fails if the skipped count grows past `SKIPPED.len() + 2`.
- **A page that gains commands joins `DOCS`.** Add its path to the list in
  `tests/docs.rs`.
- **Commands must pass against the fixture.** A command that needs GitHub exits
  4 against a local-only fixture — keep it inline in prose, not in a fenced
  block. `check --strict` exits 3 on the fixture for the same reason.
- **Outputs are copied from the binary.** A `text` block that shows output must
  match what the binary prints; a line of output must not itself start with
  `contribmap `, or the extractor will try to run it.
- **Screenshots come from the fixture with `--redact`.**

## The release checklist in brief

The full order is in
[`docs/release_checklist.md`](https://github.com/WDWaleed/contribmap/blob/main/docs/release_checklist.md).
In short:

1. **Version bump** — one value in `[workspace.package].version` and
   `web/package.json`, then the gates, then regenerate the reference artifacts
   (the man page carries the version).
2. **Changelog closeout** — move `Unreleased` entries into the new version's
   section, maintain the compare links.
3. **Tag** — `git tag -a vX.Y.Z`; the tag must equal the version in
   `Cargo.toml`, checked by `scripts/check-release-tag.sh`.
4. **Push** — commits first, then the tag.
5. **The release workflow** builds the UI and the binary for five targets,
   writes `SHA256SUMS`, takes the notes from `CHANGELOG.md` with
   `scripts/release-notes.sh`, and opens a draft release to inspect before
   publishing.
6. **The dependency audit** — `cargo audit` and `npm --prefix web audit`; a
   finding that cannot be fixed by updating is written down rather than left in a
   build log.

## See also

- [Architecture](under-the-hood/architecture.md) — the crates and the pipeline.
- [Man page and completions](reference/man-and-completions.md) — the generated artifacts.
- [Install](getting-started/install.md) — building the binary and the UI.
- [Changelog](changelog.md) — every release.
