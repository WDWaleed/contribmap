# Manual tests

The checks that cannot be automated because they need a real account, a real
network or a human's eyes. Each section lists the exact commands, what to look
for, and what was actually observed.

---

## GitHub actual layer (M1.7)

Run against the owner's own account on **2026-12-07**, with a read-only
fine-grained token. The login is not repeated here.

### Commands

```bash
export CONTRIBMAP_GITHUB_TOKEN=github_pat_...

# The year as GitHub reports it.
cargo run -q -p contribmap-cli -- --year 2026 calendar

# The same year, forcing a refetch instead of a cache hit.
cargo run -q -p contribmap-cli -- --year 2026 calendar --refresh

# One day in detail: count, level, colour, repositories, remainder.
cargo run -q -p contribmap-cli -- --year 2026 calendar --day 2026-12-07

# The report the token's capabilities are judged from.
cargo run -q -p contribmap-cli -- github verify
```

`--json` prints the same data as JSON (`schema_version: 1`, provenance
`github`); `--redact` replaces the login and every repository name with a stable
hash. Colour is off when stdout is not a terminal, when `--no-color` is given, or
when `NO_COLOR` is set.

> Cargo prints `warning: error deleting lock file for incremental compilation …`
> on Windows between runs. That is cargo's own housekeeping, not contribmap;
> `CARGO_INCREMENTAL=0` silences it.

### What to check

| Check | Expected | Observed | Verdict |
|---|---|---|---|
| The year total | equals the profile's "N contributions in 2026" | 679 | pass — the owner confirmed it matches |
| Active days | equals the profile's active-day count | 84 | pass |
| Month table adds up | the 12 rows sum to the year total and to the active days | 84 days and 679 contributions | pass |
| Busiest day | the profile's darkest day, with a plausible count | 2026-11-21 · 57 · `FOURTH_QUARTILE` | pass |
| A known day's count and level | matches the profile's tooltip | 2026-12-07 · 7 · `FIRST_QUARTILE` · `#9be9a8`; 2026-12-01 · 31 · `FOURTH_QUARTILE` | pass |
| Per-repository counts for that day | the repositories the owner knows they committed to | one repository, 7 commits | pass |
| `not itemised` on that day | plausible; `0` when every contribution was a commit in a listed repository | 0 | pass |
| 1 January and 31 December | present with their real counts | not run | **pending** |
| A day with private work | `not itemised` above zero (see below) | 2026-12-01: 31 counted, 29 enumerated, **2 not itemised** | pass |
| Repeat run | served from the cache, with its age in the header | "fetched 4 s ago", identical figures | pass |
| Offline run | the cached year, marked `stale`, with a warning, exit 0 | automated in `crates/contribmap-cli/tests/calendar.rs` | pass (automated) |
| Which time zone the dates follow | the commit's own offset (experiment 5, D5) | not re-run here | pass (from experiment 5) |

### What the run did not settle

**`not itemised` was 0 on the first day examined** — 2026-12-07, where all 7
contributions were commits in one public repository, so the remainder had nothing
to explain. It was **2** on 2026-12-01, a day the owner knows included private
work: 31 counted by the calendar, 29 enumerated in one public repository. That
confirms the inference — `totalCommitContributions` excludes restricted
contributions rather than under-counting them — and confirms that this token does
not itemise private repositories. See `docs/decisions.md`.

**The year total is the calendar's `totalContributions`**, which includes issues,
pull requests, reviews and private contributions. It is not comparable with a sum
of commits, and nothing in the report pretends otherwise.

### Notes for the next run

- `--refresh` costs one request per window; the cache is written either way.
- A `401` exits 4 and never falls back to the cache: a rejected credential must
  not be served its own old data.
- `--day` on a day outside the year prints that the day is not in the calendar.
