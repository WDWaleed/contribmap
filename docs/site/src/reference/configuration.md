# Configuration reference

`contribmap` reads one TOML file. Every key is listed here with its type, its
default and an example. Unknown keys are an error that names the key, so a typo
cannot be silently ignored, and there is **no token key**: a file that contains
`token` or `github.token` is refused.

## Where the file comes from

In this order:

1. `--config <FILE>`, if given.
2. `./contribmap.toml`, if it exists.
3. The OS configuration directory for `contribmap` — on Windows
   `%APPDATA%\contribmap\config\contribmap.toml`, on Linux
   `~/.config/contribmap/contribmap.toml`, on macOS
   `~/Library/Application Support/contribmap/contribmap.toml`.

If none exists, the built-in defaults apply. `contribmap init` writes the
shipped example (`contribmap.example.toml`) as `./contribmap.toml` and refuses
to overwrite an existing one.

## Precedence

A command-line flag beats an environment variable (`CONTRIBMAP_*`), which beats
the file, which beats the built-in default.

| Variable | Equivalent |
|---|---|
| `CONTRIBMAP_GITHUB_TOKEN` | The token when `token_source = "env"` |
| `CONTRIBMAP_SOURCE` | `source` |
| `CONTRIBMAP_YEAR` | `year` |
| `CONTRIBMAP_PLAN` | `plan` |
| `CONTRIBMAP_TARGET` | `target_contributions` |
| `CONTRIBMAP_REDACT` | `redact` (`1`/`true`/`yes` or `0`/`false`/`no`) |
| `CONTRIBMAP_CACHE_DIR` | Where the caches live (not a file key) |

## Paths

A relative `plan`, `roots` or `[[local.repo]] path` is resolved against the
directory the configuration file is in, not the directory you run the command
from. A leading `~` is expanded to your home directory.

## A complete annotated example

Every key in one file, with its meaning beside it. `contribmap init` writes the
same example, without the comments, as `./contribmap.toml`.

```toml
source = "both"                  # "both" (default), "github" (no clones), "local" (no network)
year = 2027                      # the plan year to report on; defaults to the year of today
plan = "plans/commit_dates_2027.txt"   # your plan file; relative to this file
target_contributions = 12        # contributions wanted on each text day; a count, not a level
contrast_warn_level = 3          # warn when a non-text day reaches this GitHub level (0–4)
redact = false                   # hash names, paths, logins and subjects in every output

[github]
login = "your-login"             # checked against the account the token belongs to
token_source = "env"             # "env" (CONTRIBMAP_GITHUB_TOKEN) or "gh" (gh auth token)
allow_local_fallback = false     # true: local commits only when GitHub is unreachable
api_cache_ttl_minutes = 30       # lifetime of cached API responses for the current year
past_year_ttl_hours = 24         # lifetime for a year that is already over
request_timeout_secs = 20        # per-request timeout against the API

[local]
emails = ["you@example.com", "00000000+your-login@users.noreply.github.com"]
roots = ["~/code"]               # folders walked once for clones
max_depth = 4                    # how deep the walk goes below each root
exclude_globs = ["**/node_modules/**", "**/target/**"]
count_merge_commits = true       # --no-merges opts out
extra_projection_branches = []   # classification aid only; never establishes eligibility
git_timeout_secs = 60            # per-git-invocation timeout
# jobs = 8                       # default: min(CPU cores, 8)

[[local.repo]]                   # repeatable: a clone outside the roots, or an exclusion
path = "~/code/a-fork"
exclude = true

[projection]
model = "active_day_quartiles"   # or the legacy "quarters_of_max"
include = ["unpushed", "pending", "unreflected_future"]
min_fit = 0.9                    # below this fit a projection is labelled unreliable

[palette]                        # projected, plan and diff cells only
l0 = "#151b23"
l1 = "#033a16"
l2 = "#196c2e"
l3 = "#2ea043"
l4 = "#56d364"

[server]
port = 0                         # 0 picks a free port
open = true                      # open the browser when the server starts
```

## Top level

| Key | Type | Default | Meaning |
|---|---|---|---|
| `source` | `"both"` \| `"github"` \| `"local"` | `"both"` | Which layers to use. See [source modes](#source-modes). |
| `year` | integer | the year of today | The plan year to report on. |
| `plan` | path | none | The plan file. Without one there are no text days to report against. |
| `target_contributions` | integer ≥ 1 | `12` | Contributions wanted on each text day. A count, never a GitHub level (D13). |
| `contrast_warn_level` | 0–4 | `3` | Warn when a non-text day reaches this GitHub level. |
| `redact` | boolean | `false` | Hash repository names, paths, logins and commit subjects in every output (D24). |

```toml
source = "both"
year = 2027
plan = "plans/commit_dates_2027.txt"
target_contributions = 12
contrast_warn_level = 3
redact = false
```

## `[github]`

| Key | Type | Default | Meaning |
|---|---|---|---|
| `login` | string | none | The GitHub login the token must belong to. A token for another account is refused. |
| `token_source` | `"env"` \| `"gh"` | `"env"` | Read `CONTRIBMAP_GITHUB_TOKEN` (the default), or run `gh auth token`. |
| `allow_local_fallback` | boolean | `false` | When GitHub is unavailable, fall back to local commits only instead of failing with exit 4. Every output then carries the `actual_unavailable` banner and `commits_only` labelling. |
| `api_cache_ttl_minutes` | integer | `30` | Lifetime of cached API responses for the current year. |
| `past_year_ttl_hours` | integer | `24` | Lifetime of cached API responses for a year that is already over. |
| `request_timeout_secs` | integer | `20` | Per-request timeout against the API. |

```toml
[github]
login = "your-login"
token_source = "env"
allow_local_fallback = false
api_cache_ttl_minutes = 30
past_year_ttl_hours = 24
request_timeout_secs = 20
```

The token itself is never a configuration value: it comes from
`CONTRIBMAP_GITHUB_TOKEN` or from `gh auth token`, and is never written to a
configuration file, a cache, a log or an export.

## `[local]`

| Key | Type | Default | Meaning |
|---|---|---|---|
| `emails` | list of strings | `[]` | Author addresses that are you (D6). Commits with another address go to the `ignored.email` bucket, listed with counts. |
| `roots` | list of paths | `[]` | Folders walked once to find clones. The walk is cached; `contribmap discover --rediscover` reads the disk again. |
| `max_depth` | integer | `4` | How deep the walk goes below each root. |
| `exclude_globs` | list of globs | `[]` | Paths pruned during the walk, e.g. `"**/node_modules/**"`. |
| `count_merge_commits` | boolean | `true` | Count merge commits. Verified by experiment 2 (2026-12-07): GitHub credits a merge commit once, like any other commit. `--no-merges` opts out. |
| `extra_projection_branches` | list of strings | `[]` | Branches whose commits are classified rather than counted twice. A classification aid only — it never establishes eligibility (D4). |
| `git_timeout_secs` | integer | `60` | Per-`git` invocation timeout. A repository that times out is reported and skipped, never fatal. |
| `jobs` | integer | `min(CPU cores, 8)` | Repositories scanned in parallel. `--jobs` overrides it. |

```toml
[local]
emails = ["you@example.com", "00000000+your-login@users.noreply.github.com"]
roots = ["~/code"]
max_depth = 4
exclude_globs = ["**/node_modules/**", "**/target/**"]
count_merge_commits = true
extra_projection_branches = []
git_timeout_secs = 60
# jobs = 8
```

### `[[local.repo]]`

Repeatable. Adds a clone outside the roots, or excludes one the walk found.

| Key | Type | Default | Meaning |
|---|---|---|---|
| `path` | path | required | The clone's directory. |
| `exclude` | boolean | `false` | Leave this clone out of the scan. |
| `pages_site` | boolean | `false` | Your assertion that this repository has a project site, which is the only way `gh-pages` commits can be treated as eligible (D4). |

```toml
[[local.repo]]
path = "~/code/a-fork"
exclude = true

[[local.repo]]
path = "~/code/docs-site"
pages_site = true
```

## `[projection]`

| Key | Type | Default | Meaning |
|---|---|---|---|
| `model` | `"active_day_quartiles"` \| `"quarters_of_max"` | `"active_day_quartiles"` | The level model used for projections. `quarters_of_max` is the legacy model, kept for comparison in `calibrate`. |
| `include` | list of `unpushed`, `pending`, `unreflected_future` | all three | Which local-only terms enter the projection (D9). |
| `min_fit` | 0–1 | `0.9` | Below this fit a projection is labelled `unreliable`. |

```toml
[projection]
model = "active_day_quartiles"
include = ["unpushed", "pending", "unreflected_future"]
min_fit = 0.9
```

## `[palette]`

Used for projected, plan and diff cells only. Actual cells keep the colour
GitHub returned (D12). The dark defaults are unverified.

| Key | Type | Default | Meaning |
|---|---|---|---|
| `l0` | colour | `"#151b23"` | No contributions. |
| `l1` | colour | `"#033a16"` | First quartile. |
| `l2` | colour | `"#196c2e"` | Second quartile. |
| `l3` | colour | `"#2ea043"` | Third quartile. |
| `l4` | colour | `"#56d364"` | Fourth quartile. |

```toml
[palette]
l0 = "#151b23"
l1 = "#033a16"
l2 = "#196c2e"
l3 = "#2ea043"
l4 = "#56d364"
```

## `[server]`

| Key | Type | Default | Meaning |
|---|---|---|---|
| `port` | 0–65535 | `0` | Port for `contribmap serve`; `0` picks a free one. |
| `open` | boolean | `true` | Open a browser when the server starts. |

```toml
[server]
port = 0
open = true
```

## Source modes

| `source` | Network | Needs a token | Needs clones | Shows |
|---|---|---|---|---|
| `both` | `api.github.com` | yes (exit 4 if absent; falls back to local only with `allow_local_fallback`) | optional | actual + projection + reconciliation |
| `github` | `api.github.com` | yes | no | actual; repository-wise commit counts from the API; no projection |
| `local` | none (tested) | no | yes | commits only, `commits_only` projection |

`source = "local"` needs somewhere to look: a non-empty `roots`, or a
`[[local.repo]]` entry that is not excluded. Without one the run stops with a
usage error (exit 2).

## The plan file

`plan` names one file in either of two shapes.

**A CSV** of dates and roles:

```csv
date,weekday,type,level,commits
2027-01-03,Sun,text T,4,12
2027-01-17,Sun,background,2,4-6
```

`type` is `text <glyph>` or `background`; for `background` rows `level` is the
planned level (1–3). The `commits` column is informational and ignored. Text
targets always come from `target_contributions`, never from the file. Blank
lines and lines starting with `#` are ignored.

**A day list** — every listed day is a text day with the given glyph:

```text
# comment lines start with #
2027-01-03  Sun  T
```

## Validation

| Condition | Result |
|---|---|
| `target_contributions = 0` | usage error (exit 2) |
| `contrast_warn_level` outside 0–4 | usage error (exit 2) |
| `source = "local"` with no `roots` and no included `[[local.repo]]` | usage error (exit 2) |
| `token` or `github.token` present | refused: the token is never a configuration value |
| an unknown key | error naming the key |
| `source = "github"` with a `[local]` section | the section is ignored, with a note on stderr |
