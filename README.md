# contribmap

**Status: pre-release.** No command works yet; this milestone establishes the
workspace, the tooling and the gates.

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

## Build

Requires the toolchain pinned in `rust-toolchain.toml` (installed automatically
by `rustup`).

```sh
cargo build --workspace
cargo run -q -p contribmap-cli -- --help
```

The Rust gate, which must pass before every commit:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

The web gate, from the milestone that adds the UI:

```sh
npm --prefix web run lint
npm --prefix web test -- --run
npm --prefix web run build
```

## Documentation

- `docs/decisions.md` — every fixed decision, plus the recorded reasons for
  deviations.
- `docs/experiments.md` — the GitHub behaviour experiments the tool's
  assumptions depend on, and how to run them.
- `docs/github_verification.md` — the live API verification report.
- `docs/performance.md` — the measured numbers, how to reproduce them, and where
  the remaining time goes.

## Privacy

With the GitHub layer enabled the tool sends your token and GraphQL queries
(account identity, date ranges, repository and contribution fields) to
`api.github.com` and nothing else, nowhere else. Retrieved data is processed on
this machine and cached locally, including private repository names the token
can see; the cache can be cleared with `contribmap cache clear`. The tool
collects no analytics and makes no other external requests. With
`source = "local"` it makes no network requests at all. The token is never
stored or logged by the tool.
