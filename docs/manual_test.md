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

## Web interface (M6.8)

The last milestone a machine can only half-check: whether the picture is the
right picture. The end-to-end suite (`npm --prefix web run e2e`) already drives
a real server, real clones, a fake GitHub and Chromium through ten scenarios —
loading, drawing, the drawer, the keyboard, the warnings, the target switch, a
refused override, a report with no GitHub layer, and the token. What it cannot
judge is whether the graph matches *your* 2027 view.

### Commands

```bash
npm --prefix web ci
npm --prefix web run build
cargo run -p contribmap-cli -- serve --open     # the browser opens on the token URL
```

Add `--redact` for a screenshot you would be willing to share, and `--port 0` if
the default port is taken.

### What to check

- **The layout, against your own 2027 view on GitHub.** Column 0 is the week
  starting Sunday 2026-12-27, so 1 and 2 January sit at the top of column 0 and
  the plan's first Sunday (2027-01-03) starts column 1. Month labels sit over the
  first column of each month.
- **A day you know.** Click it. The drawer's GitHub count should equal the
  number on your profile for that date, and its local commits should equal
  `git log --since --until` on the clone.
- **Counted versus projected.** Counted cells carry GitHub's own colour;
  projected ones are hatched *and* say `projected` in the legend. No counted cell
  may ever look hatched.
- **The target.** Press `7`, then `12`. The projections move; no counted cell
  changes colour. (The server checks overrides rather than applying them, so the
  page will refuse a target it was not started with — start a second server with
  `--target 7` to see the difference. Both behaviours are correct; the refusal is
  D19.)
- **The layers and includes.** Turning a layer off must change the projections
  and the warnings, never a counted number.
- **The panels.** *Where the year stands* should agree with `contribmap status`;
  the warnings list should agree with `contribmap check`; the distribution should
  agree with `contribmap distribution`.
- **Light and dark.** Toggle with the button in the header. Both must be
  readable; the graph must stay legible in both.
- **Keyboard only.** Tab to the graph, arrows to move, Enter to open, Escape to
  close, Tab inside the drawer without leaving it. Closing must return you to the
  cell you opened, not to the top of the page.
- **A narrow window.** The graph scrolls sideways rather than squashing; the
  panels stack.
- **Refresh.** Press *refresh from GitHub*: the age badge should go to `just now`
  and the figures should stay the same. Kill the network and press it again: the
  page should say the figures are stale rather than pretend they are new.

### What the run found

**The grid was two rows out of place, and the fix is in `grid_report`.** For a
year that has not begun there are no days before 1 January, so GitHub's calendar
starts on 1 January — a Friday in 2027 — and the report took that date as the
column origin. Rows then stopped meaning weekdays: 2027-01-01 landed in the
Sunday row and every plan day was drawn two rows and one column away from where
GitHub will put it. The origin is now snapped back to the Sunday of that week,
which changes nothing for a year that has started.

Verified against the live server after the fix:

| date | column | row |
|---|---|---|
| 2027-01-01 (Friday) | 0 | 5 |
| 2027-01-03 (Sunday) | 1 | 0 |
| 2027-01-10 (Sunday) | 2 | 0 |
| 2027-12-31 (Friday) | 52 | 5 |

`grid` reports 53 columns from the API with `first_column_date` 2026-12-27, and
the terminal graph now draws the inscription starting in column 1.

**Everything else the suite covers passed**, including the token leaving the
address bar, a refused override leaving the report intact, and a report with no
GitHub layer saying so instead of looking empty.

**The owner's own run then found two more, both invisible to every test here.**
Running the three commands below on the real project gave "No token in this URL"
and then a blank page. Neither was reachable from a fixture: one is about how the
browser reuses a document, the other about a field the report *omits*.

| what happened | why | fixed by |
|---|---|---|
| a reload, or a second `--open` on the same port, said "No token in this URL" | the fragment is cleared once read, so a second document load found nothing, and a fragment-only navigation does not reload at all | keeping the token in `sessionStorage` for the tab, and adopting a `hashchange` that carries one |
| the page was blank with three 200s in the log | `api` and `local` on a repository row are `Option<…>` and absent when a layer does not cover it; the component read `.value` regardless | typing both optional and rendering only the layers a row has |

Both were reproduced in Chromium against the real binary first, and both are now
pinned by an e2e test (`a reload keeps the report…`, `a token arriving in the
fragment of an open tab is adopted`) and by `Panels.test.tsx`.

**What this says about the rest of the checklist.** Every test in this repository
up to here either stops before the browser or feeds the browser a payload built
for the test. Both of the defects above lived in the gap. When adding a panel,
run it once against the real server before believing the suite.

### Still needs the owner's eyes

- The layout against the real GitHub 2027 page, which only you can compare.
- **Colour, settled 2027-01-21 but worth a look.** The owner reported that empty
  days drew near-white and busy days dark green in dark mode. Both were GitHub's
  *light* ramp being painted verbatim; cells are now painted from the level
  through the theme's ramp (D12, amended). Verified in a browser at `#0d1117`:
  an empty day is `#151b23` and a twelve-contribution day is `#56d364`, and the
  light theme is unchanged to look at. What still wants your eye is whether the
  ramp reads well on your own display, and whether you would rather the
  configured `[palette]` governed light mode too — it does not, because a light
  page needs GitHub's light colours.
- Whether the *refresh* button and the stale state behave as described above
  with the network actually off.
- A narrow window on your own display, and a keyboard-only pass at your own
  speed.

### Notes for the next run

- `contribmap serve --open` opens the URL it printed, fragment included. That was
  broken twice: once as a bare URL, and once because a second open on the same
  port is a fragment-only navigation that no document reload follows. Both are
  fixed, and both have an e2e test — re-check them anyway, since a browser is
  involved.
- The installed binary must be rebuilt after `npm run build`: the release build
  embeds `web/dist` at compile time, and a debug build reads it from disk.
- The e2e run takes about 30 s once the binary and the browser are built, and
  builds the fixture from scratch each time (~25 s of `git`).

---

## Cross-platform (M8.4, A8)

The CI matrix builds and tests on Ubuntu, Windows and macOS. What it cannot do is
notice that the *terminal* looks wrong, that a path is rendered with the wrong
separator, or that a dialog is unreadable — so this section is the part a person
runs, once per platform, against the same repository.

### What each platform needs

| | Linux | Windows | macOS |
|---|---|---|---|
| `git` | any recent; the tool runs whatever is on `PATH` | Git for Windows, and `git.exe` reachable from the shell that starts the tool | the Xcode command-line tools' `git`, or a Homebrew one |
| Rust | 1.99, from `rust-toolchain.toml` | same, with the MSVC toolchain (the workspace forbids `unsafe`, so nothing needs a C compiler of its own) | same |
| Node | the version in `web/.nvmrc` | same | same |
| Terminal | any UTF-8 terminal | Windows Terminal, **not** the legacy console: the grid uses block characters and box drawing | any UTF-8 terminal |

The tool never shells out to a POSIX utility, so nothing here needs `bash` except
the two `scripts/*.sh` helpers, which are development-only.

### Commands

```bash
# Build with the real UI embedded, then use that binary for everything below.
npm --prefix web ci && npm --prefix web run build
cargo build --release -p contribmap-cli

contribmap --version
contribmap --help
contribmap discover
contribmap status
contribmap plan
contribmap day <a plan date>
contribmap graph
contribmap text-days
contribmap export --format csv > /tmp/report.csv
contribmap serve --open
```

### What to check

- **`--version`** matches `Cargo.toml` and the newest `CHANGELOG.md` heading.
- **`discover`** finds the clones and reports how many, plus how many directories
  it visited. The count is the check; no command prints a clone's path in a
  report, so a path only appears in an error message (`permission denied: …`) —
  and there it is spelled the way the platform spells it, not normalised to
  forward slashes. A redacted run replaces it with a pseudonym.
- **`status`, `plan`, `day`, `graph`, `text-days`** line up: the box drawing is
  unbroken, columns do not wrap, and no glyph is replaced by `?`. On Windows this
  is the check that the console can render UTF-8 — the legacy console often
  cannot, which is why Windows Terminal is the recommendation above rather than a
  preference.
- **`graph`** colour: red for the days that count, and legible in both terminal
  themes. `--ascii` is the fallback if a font has no block characters.
- **`export --format csv`** opens in a spreadsheet with the columns in the right
  place — the file is written with LF endings on every platform, and a
  spreadsheet that guesses wrong is a bug worth reporting.
- **`serve --open`** opens a browser, the page loads, and the URL in the address
  bar has no `#t=` fragment left after the page settles.
- **Commit dates are local, not shifted.** A commit made at noon UTC appears on
  the same date in a timezone east or west of UTC. The automated tests run under
  `TZ=UTC` and `TZ=Asia/Karachi`; a third zone west of UTC is worth a manual look
  because no test uses one.

### What was found on Windows

Recorded because each of these cost real time and none is obvious from the code:

- **`tasklist /FO LIST /NH` is rejected** — `/NH` is allowed only for `TABLE` and
  `CSV`. The benchmark reads the resident set from the `Mem Usage:` label
  instead, and `CSV` is unusable because it splits `12,345 K` on the comma.
- **Line endings.** The goldens are compared byte for byte, so `.gitattributes`
  pins `eol=lf` for them; a checkout with CRLF would fail
  `the_year_report_matches_its_golden` on Windows only. The `Goldens unchanged`
  CI step is the same check from the other side.
- **A Python-written file is not a Rust-written file.** Writing JSON from a
  script that opens in text mode produced CRLF and broke `prettier --check` on
  `package.json`. Everything that writes a file the tool or the UI reads opens it
  in binary mode.
- **A file the process still holds cannot be deleted**, so `cargo clean` fails
  with `Access is denied (os error 5)` while a binary from that directory is
  running. The incremental-compilation warnings cargo prints between runs are its
  own housekeeping; `CARGO_INCREMENTAL=0` silences them.
- **`git rev-parse --git-path` returns absolute paths under a worktree** and
  relative ones otherwise; the code resolves both against the repository path
  rather than assuming either.
- **A spawn costs ~14 ms** on this machine, which is why the scan is measured in
  `git` calls rather than bytes (`performance.md`). That figure is Windows'; no
  Linux figure has been taken, so a change that adds a call may be invisible in
  CI and obvious to you.

### Still needs the owner's eyes

- A run on **macOS**, which no test has ever executed: the matrix will do it on
  the next push, and this section should be filled in from that run.
- A run on **Linux** against a real repository set rather than the fixture.
- Whether the grid is legible on each platform's default terminal font.
