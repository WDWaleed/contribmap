# contribmap

[![Documentation](https://img.shields.io/badge/docs-wdwaleed.github.io%2Fcontribmap-4c8dff)](https://wdwaleed.github.io/contribmap/)

`contribmap` compares two views of your GitHub contribution graph and tells you
whether a planned commit-art schedule is landing.

- **Actual layer (GitHub).** Your authenticated account's daily contribution
  totals, levels and colours exactly as GitHub's contribution calendar returns
  them, plus per-repository, per-day commit counts. This is the source of truth
  for what the graph shows. It needs no local clones.
- **Local layer (git).** A read-only scan of your local clones' branches and
  remote-tracking branches, which sees what GitHub cannot yet: unpushed commits,
  commits on unmerged branches, future-dated commits, exact timestamps. It
  produces a **projection** — an estimate, always labelled as one, never mixed
  into the actual figures.

Both layers are checked against your plan file, and the result is reported in
the terminal and in a local web UI served from `127.0.0.1`.

![The year graph in the local web interface](docs/site/src/images/graph.png)

*The year graph, with the projection drawn apart from GitHub's own counts and
every number carrying where it came from. Screenshot made with `--redact`.*

![The day drawer](docs/site/src/images/day.png)

*One day in full: GitHub's count, the clones' commits, the projection and the
reconciliation. Screenshot made with `--redact`.*

## Install

Requires the toolchain pinned in `rust-toolchain.toml` (installed automatically
by `rustup`) and `git` on `PATH`.

```sh
cargo build --release -p contribmap-cli
```

The binary is `target/release/contribmap` (`contribmap.exe` on Windows). The web
interface is embedded at build time: build it first with `npm --prefix web ci &&
npm --prefix web run build`, or the binary carries a placeholder page.

Release builds for Windows, macOS and Linux are attached to each tagged release
by the release workflow.

## Quick start

```sh
contribmap init
```

This writes `contribmap.toml` from the shipped example. Set `plan`, `emails`
and `roots`, then give the tool a GitHub token — it is read from
`CONTRIBMAP_GITHUB_TOKEN`, or from `gh auth token` with `token_source = "gh"`.

```sh
contribmap status
contribmap graph --mode projected
contribmap check
contribmap serve --open
```

`status` prints where the year stands, `graph` draws it, `check` exits non-zero
when the plan is not being met, and `serve` opens the local web interface.

## Documentation

The user documentation is a book in [`docs/site/`](docs/site/) built with
mdBook; its pages are plain Markdown under [`docs/site/src/`](docs/site/src/).
It is published at <https://wdwaleed.github.io/contribmap/>.

- [`docs/site/src/reference/cli.md`](docs/site/src/reference/cli.md) — every
  command, flag and value, generated from the binary; exit codes and
  environment variables.
- [`docs/site/src/reference/configuration.md`](docs/site/src/reference/configuration.md) —
  every configuration key, its default and an example.
- [`docs/site/src/guides/web-interface.md`](docs/site/src/guides/web-interface.md) —
  the web interface: the graph, the controls, the day drawer and the panels.
- [`docs/site/src/faq.md`](docs/site/src/faq.md) — how GitHub counts
  contributions, what "actual" and "projected" mean, eligibility, completeness
  states, the caches, calibration and a worked example.
- [`docs/site/src/reference/api.md`](docs/site/src/reference/api.md) — the local
  HTTP API.
- [`docs/site/src/guides/using-from-other-projects.md`](docs/site/src/guides/using-from-other-projects.md) —
  using the tool from other projects.
- [`docs/site/src/under-the-hood/performance.md`](docs/site/src/under-the-hood/performance.md) —
  the measured numbers and how to reproduce them.
- [`docs/site/src/under-the-hood/threat-model.md`](docs/site/src/under-the-hood/threat-model.md) —
  what the tool protects against and what it does not.
- [`docs/site/src/under-the-hood/github-verification.md`](docs/site/src/under-the-hood/github-verification.md) —
  the live API verification report.

Internal notes stay in [`docs/`](docs/):

- [`docs/release_checklist.md`](docs/release_checklist.md) — the order a
  release follows, from the version bump to publishing the draft.
- [`docs/decisions.md`](docs/decisions.md) — every fixed decision and the
  recorded reasons for deviations.
- [`docs/experiments.md`](docs/experiments.md) — the GitHub behaviour
  experiments the tool's assumptions depend on.

Shell completions live in [`completions/`](completions/) and the man page is
[`docs/contribmap.1`](docs/contribmap.1). To regenerate all of them after a
change to the command line:

```sh
CONTRIBMAP_BLESS=1 cargo test -p contribmap-cli --test reference
```

## Privacy

With the GitHub layer enabled the tool sends the user's token and GraphQL
queries (account identity, date ranges, repository and contribution fields) to
`api.github.com` and nothing else, nowhere else. Retrieved data is processed on
this machine and cached locally (D17), including private repository names the
token can see; the cache can be cleared with `contribmap cache clear`. The tool
collects no analytics and makes no other external requests. With
`source = "local"` it makes no network requests at all. The token is never
stored or logged by the tool.

## Development

The Rust gate, which must pass before every commit:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

The web gate:

```sh
npm --prefix web run lint
npm --prefix web test -- --run
npm --prefix web run build
```
