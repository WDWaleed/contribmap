# Architecture

This page describes how `contribmap` is put together: the crates, the pipeline
every command runs, the one report every surface renders, and the embedded web
interface.

**On this page**

- [The crates](#the-crates)
- [The pipeline](#the-pipeline)
- [One report, every surface](#one-report-every-surface)
- [The embedded web interface](#the-embedded-web-interface)
- [Where the rules are enforced](#where-the-rules-are-enforced)
- [The test crates](#the-test-crates)

## The crates

A Cargo workspace, Rust edition 2021, the toolchain pinned in
`rust-toolchain.toml`. `unsafe` is forbidden workspace-wide.

| Crate | Role |
|---|---|
| `contribmap-core` | the library: configuration, GitHub access (`github/`), local git scanning (`local/`), the plan, level models, projection, analysis, reconciliation, the report, provenance, redaction, the shared pipeline |
| `contribmap-cli` | the `contribmap` binary: argument parsing, the commands, the generated completions and man page |
| `contribmap-server` | the local HTTP API (axum) and the embedded web UI: routing, security checks, assets, state |
| `contribmap-testkit` | dev-only: fixture git repositories, a fake GitHub server, the experiment-repo generator, the scale fixture |
| `web/` | the single-page interface: Vite, React, TypeScript, Tailwind |

`contribmap-core` holds everything that is not presentation. The CLI, the server
and the tests all drive it through the same API, so a rule stated there — for
example "actual figures are never recomputed" — holds for every surface.

## The pipeline

Every command and every route builds one `Run` through the shared pipeline
(`contribmap-core/src/pipeline.rs`):

```text
config (contribmap.toml) ──► settings
plan file ─────────────────► text days, glyphs, background days

GitHub layer (when the source asks for it)
  token ──► GraphQL client ──► API cache
        ──► calendar (actual counts, levels, colours)
        ──► per-repository breakdown + audit
        ──► itemised contribution types
        ──► repository list + relationship evidence

local layer (when the source asks for it)
  discovery walk ──► discovery cache ──► clone paths
  git scan ──► scan cache ──► commits, states, eligibility
  matching ──► clones ↔ GitHub repositories, not-cloned list

projection ──► projected counts and levels for every day
analysis ──► statuses, warnings, summary
report ──► YearReport
```

Two rules are enforced at the seam between the layers:

- **A layer is only touched if the source asks for it.** `source = "local"`
  resolves no token and makes no request; `source = "github"` walks no disk.
- **An absent layer is absent, not empty.** With no calendar there are no actual
  figures, and the projection says it is commit-only.

The pipeline is built once per run. The server builds it once at start-up and
answers every route from that snapshot, which is why a page load is instant and
two panels cannot disagree.

## One report, every surface

`YearReport` (`contribmap-core/src/report.rs`) is the single JSON document
behind every output:

- `status`, `plan`, `text-days`, `day`, `graph`, `distribution`, `reconcile`,
  `check` and `export` render it — as a table, a grid, a line of text or JSON;
- `export --format json` writes it verbatim, and `GET /api/year` returns the
  same bytes (a test asserts the equality);
- the web interface draws it.

Nothing recomputes a number on the way out: a renderer formats the report, it
does not derive new figures. Provenance is part of the document, so a projected
number is labelled as projected in the terminal, in JSON, in CSV and in the
browser from the same data.

## The embedded web interface

`web/` is a Vite + React + TypeScript single-page app. `npm --prefix web run
build` produces `web/dist`, which is embedded into the binary at build time
(`rust-embed`); `web/dist` is not committed, so a binary built without the web
build carries a placeholder page instead. The server serves the compiled assets
and the API from the same loopback listener:

- **API** (`api.rs`) — the routes in the [HTTP API](../reference/api.md), each
  answering from the one `Run`;
- **security** (`security.rs`) — loopback bind, per-run token, `Host` allow-list,
  `Origin` check on writes, no CORS headers;
- **assets** (`assets.rs`) — the embedded page;
- **state** (`state.rs`) — the shared snapshot and the serialisation of refresh
  and rescan requests.

## Where the rules are enforced

| Rule | Where |
|---|---|
| actual figures are never recomputed | the report copies GitHub's day verbatim; a day's level is GitHub's when its projected count equals GitHub's |
| a projection is always labelled | the `projected` container and the `projection` provenance class; the `p` marker in the graph; the badges in the UI |
| an absent layer is absent, not empty | the pipeline's source rules; `unknown` instead of 0 |
| a missing figure is unknown, never zero | the completeness states and the degraded flags |
| the target is a count, not a level | `target_contributions` and the two statuses |
| read-only by default | the local layer only reads (and `scan --fetch` only fetches); the GitHub layer only sends GraphQL queries |
| no third-party requests from the page | the app is self-contained; `Content-Security-Policy: default-src 'self'` |

## The test crates

`contribmap-testkit` is never shipped. It provides the fixtures the tests run
against: git repositories with controlled dates and authors, a fake GitHub
server that answers GraphQL with what a test scripts, the generator used for the
GitHub behaviour experiments, and the 50-repository scale fixture behind
[Performance](performance.md). The test suites themselves are described in
[Contributing](../contributing.md).

## See also

- [The two layers](../concepts/the-two-layers.md) — what the pipeline reads.
- [Provenance](../concepts/provenance.md) — how the report labels every number.
- [Performance](performance.md) — the measured numbers.
- [Contributing](../contributing.md) — the gates and the test suites.
