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

## Command-line interface (M4.6)

Run against the owner's account (`WDWaleed`), one root under
`D:/Web Dev Projects`, with the token read from `gh auth token`
(`token_source = "gh"`). Everything below was executed; the numbers are what the
run printed on 2027-01-10.

### Getting the binary

The checklist calls `contribmap` directly, so it has to be on `PATH` first. From
a checkout, either add the build output for this shell:

```bash
export PATH="$PWD/target/debug:$PATH"
```

or install it once, which puts it in `~/.cargo/bin`:

```bash
cargo install --path crates/contribmap-cli --locked
```

Without either, `cargo run -q -p contribmap-cli -- <command>` reaches the same
binary, at the cost of a build check on every invocation.

`init` writes `contribmap.toml` into the *current* directory, so run it in an
empty one — in this repository it correctly refuses, because a configuration is
already there.

With `token_source = "gh"`, `gh` must be on `PATH` as well. Installing GitHub CLI
adds it to the *machine* `PATH`, which only reaches processes started afterwards:
a shell opened before the install reports `` `gh auth token` could not be run ``.
Either open a new terminal or, for the current one:

```bash
export PATH="/c/Program Files/GitHub CLI:$PATH"
gh auth status
```

### Commands

```bash
contribmap init                      # in an empty directory: writes and refuses to clobber
contribmap discover                  # 47 clones, 1460 directories, 0.71 s, cache written
contribmap scan                      # 24 repositories, 714 commits, 28.21 s
contribmap repos                     # clones against GitHub, plus the not-cloned list
contribmap status                    # the at-a-glance report
contribmap text-days                 # one row per text day
contribmap day 2027-01-03            # a day the owner knows
contribmap reconcile                 # local against the API, like for like
contribmap distribution              # commit contributions per repository
contribmap graph --mode actual       # and projected, plan, diff
contribmap graph --ascii --mode plan --compact
contribmap calibrate                 # both fits, or why they are unavailable
contribmap export --format csv --out /tmp/report.csv
contribmap check                     # exit 0; --strict exits 3
contribmap status --redact           # safe to screenshot
contribmap status                    # again: the cache is used, age shown
```

### What to check

- actual counts equal the profile page for the same day;
- local counts for a known day equal `git log` on that day;
- the right e-mail filtering, and branch-only commits shown as `pending`;
- `not cloned` matches reality;
- the historical and holdout fits are believable and not read as a guarantee;
- colours legible on this terminal, and the graph fits its width.

### What the run found

**The scan and the API agree.** `day 2027-01-03` reported 12 actual, 12 API
commits, 12 local on the default branch and a reconciliation of `equal`.
`reconcile` totalled 17 / 17 / 0 across the year with no mismatches, and
`distribution` attributed all 17 to one repository.

**`status` correctly flagged work in progress that is not on GitHub.**
`2027-01-03` reads *overshoot* with a projected 19 rather than 12, because two
backup branches in the clone hold seven commits dated that day. They are
`pending`, not on the default branch, and contribmap counts them as the plan
would if they were merged. This is the failure mode the tool exists to catch,
found on the first real run.

**Calibration is honest about having nothing to calibrate.** With the plan year
in the future, there are no active days in it, so `calibrate` reports
`insufficient_data` and `status` prints `historical —, holdout —` rather than a
number.

**Redaction holds.** `status --redact` contains no occurrence of the login,
repository names, paths or subjects; the dates and counts are unchanged, so the
report is still readable.

**Exit codes behave.** `check` exits 0 with only warnings present, and 3 under
`--strict`. An offline run (`--source local`) needs no token and exits 0.

### Still needs the owner's eyes

Colour legibility and whether the full-width graph fits the terminal used. Both
are visual, and neither can be judged from a captured run.

### Notes for the next run

- The first `scan` costs ~28 s for 24 repositories; the second is cached.
- `graph` compacts automatically when `COLUMNS` says the terminal is narrower
  than the full grid, and says so on stderr.
- `export` refuses to overwrite without `--force`, by design.
