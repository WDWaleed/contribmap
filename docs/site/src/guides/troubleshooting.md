# Troubleshooting

This page maps the symptoms you are most likely to meet to their cause and the
fix: token errors, empty graphs, plan mismatches, stale figures and the
placeholder page.

**On this page**

- [Token and access errors](#token-and-access-errors)
- [Nothing to report, but the graph is empty](#nothing-to-report-but-the-graph-is-empty)
- [Plan errors](#plan-errors)
- [Stale figures and degraded input](#stale-figures-and-degraded-input)
- [The web interface](#the-web-interface)
- [The graph shows no GitHub figures](#the-graph-shows-no-github-figures)

## Token and access errors

| Symptom | Cause | Fix |
|---|---|---|
| `no GitHub token. Create a read-only fine-grained personal access token …` | neither `CONTRIBMAP_GITHUB_TOKEN` nor `token_source = "gh"` is set, or the configuration was not found | export the token, or set `token_source = "gh"`; put the configuration where the tool looks |
| `` `gh auth token` could not be run `` | `token_source = "gh"` but `gh` is not on this shell's `PATH` | open a new terminal after installing `gh`, or add its folder to `PATH` |
| `` `gh auth token` exited with … `` | `gh` is installed but not logged in | run `gh auth login`, or export `CONTRIBMAP_GITHUB_TOKEN` instead |
| `GitHub rejected the token (401). It may have expired, been revoked …` | the token is wrong, expired or revoked, or belongs to another account than `[github] login` | create a new read-only fine-grained token and export it; check `login` |
| `GitHub refused the request (403): the token lacks a permission this query needs …` | the token cannot read what the query asks for — a fine-grained token without access to all repositories or without `Contents: read`, or an organisation that has not approved it | widen the token's access, approve it for the organisation, or use `token_source = "gh"` |
| `token_scope` warning | GitHub refused a field for want of permission, or a classic token is missing `repo` / `read:user` | check the token's scopes; the FAQ lists what each token kind allows |
| `error: source = "local" needs somewhere to look …` | `source = "local"` with an empty `roots` and no included `[[local.repo]]` | set `[local] roots` or add `[[local.repo]]` entries; use `source = "github"` to skip the local layer |

`contribmap github verify` runs a fixed battery of read-only probes and ends
with a verdict (`token sufficient: yes | partial | no`) — it is the quickest way
to see what a token can and cannot read. It needs the GitHub layer.

## Nothing to report, but the graph is empty

`contribmap plan` prints `no text day has any activity yet` and the graph is all
`·`. The report is working; it found nothing. In order of likelihood:

1. **No commits on the text days yet** — the plan is ahead of the work. That is
   the normal state at the start of a year.
2. **The clones were not found** — `contribmap discover` reports how many
   clones it found (`clones 0` means the walk found none). Check that `roots`
   points at the folder that holds your clones and that `max_depth` reaches them;
   `contribmap discover --rediscover` walks again.
3. **The commits' author address is not in `local.emails`** — `status` shows
   `ignored by e-mail N` in its footer and raises `ignored_email`. Add the
   address (and its `users.noreply.github.com` form) to `local.emails`.
4. **The commits are not on a scanned ref** — the scan reads local branches and
   remote-tracking branches as last fetched; a branch that exists only on the
   remote is not in the scan until it is fetched (`contribmap scan --fetch`).
5. **The year is wrong** — `year` in the configuration (or `--year`) must be the
   year of the plan; a plan for 2028 read with `year = 2027` is refused before
   any scan runs.

## Plan errors

| Symptom | Cause | Fix |
|---|---|---|
| `error: plan.txt:2: 2028-01-02 is not in the plan year 2027` | the plan's dates and the configured `year` disagree | set `year` to the plan's year, or `--year` |
| `error: plan.txt:2: 2027-01-10 is a Sunday, not a Mon` | the weekday on the line disagrees with the date | correct the weekday (or the date) |
| `error: plan.txt:2: 2027-01-03 appears more than once` | a date is listed twice | remove the duplicate |
| `error: plan.txt:1: the glyph must be exactly one character` | the glyph is two or more characters | use one character |
| `error: plan.txt: the plan has no text days` | the file lists no text day | add at least one text day, or check the extension |
| `error: plan.csv:3: background level 4 is outside 1–3` | a background row's level is not 1–3 | use 1, 2 or 3 |
| ``error: plan.csv:2: a text day needs exactly one glyph, as in `text T` `` | a CSV text row has no glyph | write `text <glyph>` |
| `error: plan.json: the plan must be a .csv or a .txt file` | the plan's extension is neither `.csv` nor `.txt` | rename it |
| `error: 2027-01-04 is not a text day of the 2027 plan; use --year to change the year` | `plan --date` was given a date the plan does not list | use `contribmap text-days` to see the listed days |
| `plan_header_mismatch` warning | the plan file's `#` prose ("N days, M commits each") disagrees with the plan | update the prose or the configuration; the configuration is the target |

## Stale figures and degraded input

| Symptom | Cause | Fix |
|---|---|---|
| `status` shows `(stale)` beside the age of the data; `stale_data` warning | GitHub could not be reached and the last response was served from the cache | retry when GitHub is reachable, or `--refresh`; `check --require-fresh` refuses a cached answer |
| `check` exits 4 with `unknown (<reason>)` | a finding rests on stale data, an incomplete scan or an incomplete breakdown | fix the input — refetch, rescan, or wait for the breakdown — before treating the result as a pass or a failure |
| `scan_incomplete` warning | a repository timed out, failed or is a shallow clone, or the walk could not read a directory | check `scan_errors`; unshallow the clone or raise `git_timeout_secs` |
| `breakdown_incomplete` warning | a fetch window hit a GitHub limit or the aggregates did not match | the tool bisects the window; a window it still cannot narrow stays unknown |
| `actual_unavailable` warning, `commits_only` labels | the GitHub layer is unavailable: `source = "local"`, or `allow_local_fallback` with no usable GitHub connection | export a token, or accept the commit-only view |
| `projection_unreliable` or `insufficient_data` warning | the level model cannot be trusted on this population | see [Calibrating the model](calibrating.md) |

## The web interface

| Symptom | Cause | Fix |
|---|---|---|
| the page says it is a placeholder and how to build the UI | the binary was built without `npm --prefix web run build`, so it embeds the placeholder page | build the web UI first, then rebuild the binary; release builds always carry the real page |
| `401 unauthorized` from an API call | the request has no token, or another tab's token | reload the URL the server printed — the token is in its fragment |
| `403 host_not_allowed` or `origin_not_allowed` | the `Host` or `Origin` header is not this server | open the printed URL rather than a bookmarked host name |
| `400 unsupported_override` | a request asked for a value that differs from the configuration the server loaded | restart the server with the setting you want; the server holds one pipeline |
| `502 github_unreachable` on `/api/calendar` | the server started without GitHub data (local-only, or a degraded start) | there is no calendar to show; the figures are the local ones, marked so |
| the page shows the real interface but no data | the server is still building the pipeline, or the request failed | wait for the first load; check the browser's network tab for the status code |

## The graph shows no GitHub figures

The header line says it: `local clones only (commit-only)` or `no GitHub data`.
That is not a failure — it is the report being honest about which layers ran:

- `source = "local"` in the configuration (or `--source local`), or
  `CONTRIBMAP_SOURCE=local` — the GitHub layer is off by request.
- `source = "both"` with `allow_local_fallback` and no usable token or no
  reachable GitHub — the run fell back to local commits only and marks every
  output `commits_only`.
- A degraded start of `serve`: the page loads, the banner says
  `actual_unavailable`, and `/api/calendar` answers `502` rather than an empty
  calendar.

With a token in place and `source = "both"`, the header reads
`GitHub + local clones` and the actual counts fill in.

## See also

- [Completeness](../concepts/completeness.md) — the degraded-input states in full.
- [Caches and staleness](../concepts/caches-and-staleness.md) — stale data and the caches.
- [The web interface](web-interface.md) — the page and its errors.
- [Plan file syntax](../reference/plan-file.md) — every plan error.
- [FAQ](../faq.md) — token kinds and what each allows.
