# Design principles

This page is the short, user-facing statement of what `contribmap` promises:
the honesty rules, the read-only and local-first stance, the privacy statement,
and the fixed decisions the whole tool rests on.

**On this page**

- [The honesty rules](#the-honesty-rules)
- [Read-only by default](#read-only-by-default)
- [Local-first](#local-first)
- [Privacy](#privacy)
- [The fixed decisions](#the-fixed-decisions)

## The honesty rules

Every output of the tool follows from three rules:

- **A projection never reads as a count.** GitHub's figures are copied as
  returned and never repainted. A projected figure is always labelled as a
  projection — in the terminal, in JSON and CSV (a provenance class on every
  number), and as a badge in the web interface. A derived statistic names the
  classes it was computed from, and a derived value with a projected input is
  itself a projection.
- **A refusal is shown, never swallowed.** When the tool cannot say something,
  it says so: a level model that cannot be trusted raises `projection_unreliable`
  or `insufficient_data`; a window GitHub could not enumerate is `truncated`,
  not complete; a figure resting on stale data, an incomplete scan or an
  incomplete breakdown is reported as `unknown`, and `check` exits 4 rather than
  passing or failing it.
- **A missing layer is named, not zeroed.** Without the GitHub layer there are
  no actual figures: the report says `no GitHub data` and marks every projection
  `commits_only`; a repository GitHub knows with no clone is `not_cloned`, never
  assumed to have zero commits; an absent eligibility signal is `unknown`, never
  `failed`.

## Read-only by default

`contribmap` never creates, rewrites or pushes a commit and never edits the plan
file. The local layer reads your clones with the `git` binary; the one command
that writes to a clone is `contribmap scan --fetch`, which runs `git fetch --all
--prune` and nothing else. The GitHub layer sends GraphQL queries only — never a
mutation — and the token is never stored or logged.

## Local-first

Everything runs on your machine. With `source = "local"` the tool makes no
network requests at all; with the GitHub layer enabled it talks to
`api.github.com` and nowhere else. The web interface is served from
`127.0.0.1`, binds the loopback interface only, and loads no third-party
resource — no CDN fonts, no analytics, no embedded widgets.

## Privacy

> With the GitHub layer enabled the tool sends the user's token and GraphQL
> queries (account identity, date ranges, repository and contribution fields) to
> `api.github.com` and nothing else, nowhere else. Retrieved data is processed on
> this machine and cached locally (D17), including private repository names the
> token can see; the cache can be cleared with `contribmap cache clear`. The tool
> collects no analytics and makes no other external requests. With
> `source = "local"` it makes no network requests at all. The token is never
> stored or logged by the tool.

The same statement appears in the README, in `--help` and in the web interface's
*About and privacy*. The reasoning behind it, and what the tool deliberately
does not protect against, is in the [Threat model](threat-model.md).

## The fixed decisions

The full record, with the reasoning and the dated amendments, is
[`docs/decisions.md`](https://github.com/WDWaleed/contribmap/blob/main/docs/decisions.md).
In one line each:

| Id | Decision |
|---|---|
| D1 | Cargo workspace, Rust pinned in `rust-toolchain.toml`; crates core, cli, server, testkit; the web UI in Vite + React + TypeScript + Tailwind; GitHub access is core, not an optional feature. |
| D2 | Third-party crates are suggested and pinned through `Cargo.lock`; substituting one needs a recorded decision. |
| D3 | The local layer spawns the `git` binary with argument arrays (no git library), with a timeout on every call. |
| D4 | *Actual* = GitHub's calendar; *local* = the scan; *projected* = an estimate of what the calendar will show, never a guarantee. Eligibility is established only by positive evidence. |
| D5 | A local commit belongs to the date in its own UTC offset; an actual day is the date GitHub returns, never recomputed. |
| D6 | A local commit is yours only if its author e-mail is in `local.emails`; others are listed with counts, never dropped silently. |
| D7 | Merge commits count by default (verified by experiment); `--no-merges` opts out; squash merges break "pending commits count after the merge". |
| D8 | Clones come from explicit paths and a one-time cached walk of `roots`; GitHub's repository list matches clones and names the `not_cloned` ones. |
| D9 | The projection rules are the only place actual and local combine: per repository, only when comparable, with the blockers named otherwise. |
| D10 | The year grid follows GitHub's weeks when available and a Sunday-first fallback grid otherwise. |
| D11 | Actual levels are GitHub's; projected levels come from a level model, calibrated on past days, with its fit shown beside the number. |
| D12 | Actual cells keep GitHub's colour; projected, plan and diff cells use the configured palette and are visually distinct. |
| D13 | `target_contributions` is a count, never a level; every text day reports both a target status and a level status. |
| D14 | The definitions of *text day*, *latest text day with contributions*, *next text day needing contributions* and the commit-only repository distribution. |
| D15 | Every machine-readable output carries `schema_version` and a provenance class on every numeric field, enforced by a contract test. |
| D16 | Configuration is TOML; lookup order and precedence flag > `CONTRIBMAP_*` > file > default; the token is never a configuration value. |
| D17 | Three caches — API responses, the local scan, the discovery walk — each keyed so the token is never stored and the cache reveals nothing about the credential. |
| D18 | The server binds `127.0.0.1` only, with a per-run token in the URL fragment, a `Host` allow-list, an `Origin` check on writes and no CORS. |
| D19 | The interface is a local web app served by `contribmap serve`, not a hosted site and not a desktop shell; the server computes, the page renders. |
| D20 | The web UI is embedded at build time; `web/dist` is not committed, so a binary built without the web build carries a placeholder page; release builds build it first. |
| D21 | GitHub access is GraphQL only, to `api.github.com`; the token comes from the environment or `gh auth token`; a read-only fine-grained token is the recommended kind. |
| D22 | SemVer: one version in the workspace; a tag, `Cargo.toml`, `--version` and the changelog heading agree; from 1.0.0 SemVer covers flags, exit codes, config keys, API routes and `schema_version`. |
| D23 | Exit codes 0, 1, 2, 3 and 4; for `check`, a definite critical finding (3) takes precedence over an unknown answer (4). |
| D24 | `--redact` runs one redactor over every outgoing string, replacing identifiers with stable salted pseudonyms; verified by a leak test. |
| D25 | Repositories are scanned in parallel (`min(cores, 8)` by default); a repository that fails is reported and skipped, never fatal; GitHub windows are fetched sequentially. |
| D26 | Three source modes — `both`, `github`, `local`; a GitHub failure falls back to local only with `allow_local_fallback`, and every output then says `commits_only`. |
| D27 | The privacy statement, reproduced in the README, in `--help` and in the web interface. |
| D28 | The discrepancies and cautions recorded at the start: the unverified behaviours, the interpretations, the squash-merge limitation and the token plan. |

## See also

- [Threat model](threat-model.md) — what the tool protects against and what it does not.
- [Provenance](../concepts/provenance.md) — the honesty rules in the JSON.
- [Completeness](../concepts/completeness.md) — what a degraded input changes.
- [FAQ](../faq.md) — the same rules in question-and-answer form.
