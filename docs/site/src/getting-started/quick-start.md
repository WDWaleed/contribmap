# Quick start

This page is the shortest path from an installed binary to a first report: one
configuration, a token, and four commands.

**On this page**

- [Write a configuration](#write-a-configuration)
- [Set the plan, your e-mails and your roots](#set-the-plan-your-e-mails-and-your-roots)
- [Give the tool a GitHub token](#give-the-tool-a-github-token)
- [See where the year stands](#see-where-the-year-stands)
- [Draw the year](#draw-the-year)
- [Gate on it](#gate-on-it)
- [Open the web interface](#open-the-web-interface)
- [What just happened](#what-just-happened)

## Write a configuration

```sh
contribmap init
```

```text
wrote contribmap.toml
note: edit `roots` and `emails`, then set the token. It is read from CONTRIBMAP_GITHUB_TOKEN, or from `gh auth token` with token_source = "gh"; it is never written to this file.
```

`init` writes the shipped example (`contribmap.example.toml`) verbatim as
`./contribmap.toml` in the current directory, and refuses to overwrite an
existing one. Every command reads the configuration from `--config <FILE>`,
else `./contribmap.toml`, else the OS configuration directory (`~/.config/contribmap/contribmap.toml`
on Linux, `~/Library/Application Support/contribmap/contribmap.toml` on macOS,
`%APPDATA%\contribmap\config\contribmap.toml` on Windows). An unknown key is an
error that names the key, so a typo cannot be ignored silently.

## Set the plan, your e-mails and your roots

The example is a template: replace every placeholder. The keys that matter
first:

```toml
source = "both"
year = 2027
plan = "plans/commit_dates_2027.txt"
target_contributions = 12

[github]
login = "your-login"
token_source = "env"

[local]
emails = ["you@example.com", "00000000+your-login@users.noreply.github.com"]
roots = ["~/code"]
```

- `plan` names your plan file — see [Your first plan](first-plan.md). A relative
  path is resolved against the directory the configuration file is in, not the
  directory you run the command from, and a leading `~` is expanded.
- `emails` are the author addresses that count as you for the local layer.
  Commits with any other address go to the `ignored.email` bucket and are listed
  with counts, never silently dropped.
- `roots` are the folders walked once to find clones (`max_depth` defaults to
  4). `contribmap discover --rediscover` reads the disk again.
- `target_contributions` is the number of contributions you want on each
  [text day](../concepts/text-days-and-plans.md) — a count, never a GitHub level.
- `source = "both"` is the default: GitHub and local clones. `"github"` reads
  GitHub only and needs no clones; `"local"` reads the clones only and makes no
  network requests.
- `year` defaults to the current year.

There is no token key: a file that contains `token` or `github.token` is
refused. Every key, its default and its validation rule is in
[Configuration](../reference/configuration.md); precedence is command-line flag,
then `CONTRIBMAP_*` environment variable, then the file, then the default.

## Give the tool a GitHub token

With `token_source = "env"` — the default — the token is read from
`CONTRIBMAP_GITHUB_TOKEN`:

```sh
export CONTRIBMAP_GITHUB_TOKEN=github_pat_...
```

Or set `token_source = "gh"` and the tool runs `gh auth token` instead:

```sh
gh auth token
```

A fine-grained personal access token with read-only permissions (Metadata read,
Contents read) is enough. A classic token needs `read:user` and `repo`; the
`repo` scope can write to private repositories, which is why the docs recommend
the fine-grained kind. `[github] login` must be the account the token belongs
to — a token for another account is refused. The tool sends GraphQL queries
only, never stores or logs the token, and with `source = "local"` makes no
network request at all. The details are in the [FAQ](../faq.md) and in
[GitHub verification](../under-the-hood/github-verification.md).

## See where the year stands

```sh
contribmap status
```

The output below was produced with `source = "local"` against a small fixture —
a plan of five Sundays in January 2027, one clone, one commit — so the first
line reads `contribmap 1.0.0 · 2027 · local clones only (commit-only)`. With
the GitHub layer enabled it reads `GitHub + local clones`, and the remaining
lines are the same:

```text
target 12 · model active_day_quartiles (projected; no calibration) · no GitHub data

┌───────────────────────┬───────┐
│ Text days             ┆ Count │
╞═══════════════════════╪═══════╡
│ total                 ┆ 5     │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌┤
│ met                   ┆ 0     │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌┤
│ short                 ┆ 5     │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌┤
│ still needed          ┆ 59    │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌┤
│ at GitHub's top level ┆ 0     │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌┤
│ stray days            ┆ 0     │
└───────────────────────┴───────┘

┌──────────┬───────────────────────┬─────────────────────────────────────────────────────────┐
│ Severity ┆ Id                    ┆ Message                                                 │
╞══════════╪═══════════════════════╪═════════════════════════════════════════════════════════╡
│ warning  ┆ eligibility_uncertain ┆ 2027-01-03 has 1 commits whose eligibility is uncertain │
└──────────┴───────────────────────┴─────────────────────────────────────────────────────────┘

latest text day with contributions  2027-01-03 (— actual), last commit work at 2027-01-03T12:00:00+00:00
first text day still owed commits    2027-01-03 (1 of 12 projected)
next shortfall                        2027-01-03 needs 11

ignored by e-mail 0 · future-dated 0 · not cloned 0
```

What the lines mean:

- **The header** — the second line names the target, the level model used for
  projections, the calibration fit (`no calibration` until the GitHub layer has
  past days to measure), and the age of GitHub's figures: `fetched N min ago`,
  `(stale)` when they come from the cache, or `no GitHub data` without the
  layer.
- **Text days** — `met` and `short` are measured on the projected count, not on
  GitHub's count alone; `still needed` sums the shortfall over the short days;
  `at GitHub's top level` counts text days whose actual level is the fourth
  quartile; `stray days` are days the plan does not mention that have activity.
  See [Text days and the plan file](../concepts/text-days-and-plans.md) and
  [Levels and palettes](../concepts/levels-and-palettes.md).
- **Warnings** — severity, a stable id and the report's own message. Here the
  clone's commit cannot be matched to a GitHub repository in a local-only run,
  so its eligibility is `uncertain` rather than assumed; see
  [What counts as a contribution](../concepts/what-counts.md) and
  [Completeness](../concepts/completeness.md).
- **Next steps** — the latest text day with contributions and its last commit,
  the first text day still owed commits, and the nearest shortfall.
- **Footer** — commits ignored because their author address is not one of
  yours, future-dated commits, and repositories GitHub knows that have no
  clone.

When the GitHub layer is on, a table of contribution types (issues, pull
requests, reviews, repositories created) appears between the two tables, with
each type's completeness; `all types` is a floor unless every type is complete.

## Draw the year

```sh
contribmap graph --mode projected
```

```text
      Jan       Feb     Mar     Apr     May       Jun     Jul     Aug       Sep     Oct       Nov     Dec
      █p·T·T·T·T· · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · 
Mon   · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · 
      · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · 
Wed   · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · 
      · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · 
Fri · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · 
    · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · ·   
0 = none, 4 = top level, p = projected
```

Seven rows, Sunday at the top, one column per week with the month labels above.
Each day is two characters: the block (`·` for level 0, `█` for levels 1–4,
coloured from `[palette]` when the terminal has colour), then the plan's glyph
for a text day (`T`), or `p` for a projected day — one GitHub has not counted
and the clones add to. `--ascii` prints digits `0`–`4` instead of blocks, and
`--compact` uses one character per day for narrow terminals. The four modes
answer four questions: `actual` (GitHub only), `projected` (plus what the
clones add), `plan` (what the plan intends), `diff` (where the two disagree).
The terminal grid is described in [CLI reference](../reference/cli.md); the
graphical version is in [The web interface](../guides/web-interface.md).

## Gate on it

```sh
contribmap check
```

```text
ok — nothing critical
```

The exit code is the answer: **0** nothing critical, **3** a definite critical
finding — for example `budget_exceeded`, a day whose certain count is already
over its target — and **4** a decision that rests on degraded input: stale data,
an incomplete scan, an incomplete breakdown, or a required GitHub layer that was
not available. `--strict` also fails on warnings; `--require-fresh` refuses a
cached answer. Exit 3 takes precedence over exit 4. The rules are spelled out in
[Automation and check](../guides/automation.md) and in
[Your first plan](first-plan.md#what-check-does-with-the-plan).

## Open the web interface

`contribmap serve --open` starts a server on `127.0.0.1`, prints its URL with a
per-run token in the URL fragment, and opens the browser (`[server] open`
defaults to `true`; `--port 0`, the default, picks a free port). The page draws
the same report: the year graph with a legend, the view and data controls, the
day drawer and the summary, warnings, distribution and notices panels. See
[The web interface](../guides/web-interface.md).

## What just happened

- `init` wrote `contribmap.toml` from the shipped example.
- `status` built one report — GitHub's calendar plus a scan of your clones — and
  summarised it against the plan.
- `graph --mode projected` drew the same report as a year grid.
- `check` applied the exit-code rule to that report.
- `serve` handed the same report to the browser, from `127.0.0.1` only.

Nothing is written except the caches (API responses, the local scan and the
discovery walk). `contribmap cache info` prints where they are and what they
hold; `contribmap cache clear` removes them; see
[Caches and staleness](../concepts/caches-and-staleness.md).

## See also

- [Install](install.md) — build the binary and put it on `PATH`.
- [Your first plan](first-plan.md) — the plan file, the target and what `check` exits with.
- [Configuration](../reference/configuration.md) — every key, default and validation rule.
- [The web interface](../guides/web-interface.md) — the page `serve` opens.
- [FAQ](../faq.md) — GitHub's counting rules, the caches and a worked example.
