# CLI reference

<!-- Generated from the clap definition by
     crates/contribmap-cli/tests/reference.rs. Do not edit by hand; regenerate with:
     CONTRIBMAP_BLESS=1 cargo test -p contribmap-cli --test reference -->

Every command, flag and value below is printed by the binary itself. The
same definition produces the shell completions in `completions/` and the
man page `docs/contribmap.1`, so all three agree with `--help`.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | success |
| 1 | runtime error |
| 2 | usage or configuration error |
| 3 | `check` found a critical finding (or a warning with `--strict`) |
| 4 | GitHub authentication, scope or network failure; or `check` when a decision rests on degraded input |

## Environment

| Variable | Effect |
|---|---|
| `CONTRIBMAP_GITHUB_TOKEN` | The GitHub token, when `token_source = "env"` (the default). |
| `CONTRIBMAP_SOURCE` | `both`, `github` or `local`; beats the file. |
| `CONTRIBMAP_YEAR` | The plan year; beats the file. |
| `CONTRIBMAP_PLAN` | Path to the plan file; beats the file. |
| `CONTRIBMAP_TARGET` | Contributions wanted per text day; beats the file. |
| `CONTRIBMAP_REDACT` | `1`/`true`/`yes` or `0`/`false`/`no`. |
| `CONTRIBMAP_CACHE_DIR` | Where the caches live, overriding the OS cache directory. |
| `NO_COLOR` | Any non-empty value disables ANSI colour. |

## Commands

### `contribmap`

```text
Check a commit-art plan against the GitHub contribution graph

Usage: contribmap [OPTIONS] [COMMAND]

Commands:
  init          Write a configuration file from the shipped example
  calendar      Print the contribution calendar as GitHub reports it
  github        Inspect GitHub access and the API surface
  scan          Scan the local clones
  discover      Find clones under the configured roots
  repos         List the repositories GitHub knows and whether they are cloned
  status        The at-a-glance summary
  plan          What every text day still needs, and what would overflow it
  day           One day in detail
  text-days     One row per text day
  distribution  Commit contributions per repository on text days
  reconcile     Compare local commits with the API's per-repository counts
  graph         The year as a grid
  export        Write the report as JSON or CSV
  check         Fail when the plan is not being met
  calibrate     Report how well the level model reproduces GitHub's levels
  cache         Inspect or clear the caches
  serve         Serve the local API and the embedded web interface
  completions   Print a shell completion script
  manpage       Print the manual page in roff format
  help          Print this message or the help of the given subcommand(s)

Options:
      --config <FILE>
          Configuration file to read instead of the default locations

      --year <YEAR>
          Plan year to report on

      --source <MODE>
          Which layers to use

          Possible values:
          - both:   GitHub and local clones
          - github: GitHub only
          - local:  Local clones only; no network

      --target <N>
          Contributions wanted on each text day; a count, not a level

      --include <TERMS>
          Local-only terms to include in the projection

          Possible values:
          - unpushed:           Unpushed commits on the default branch
          - pending:            Commits reachable only from other branches
          - unreflected_future: Future-dated commits GitHub has not counted

      --merges
          Count merge commits (the default)

      --no-merges
          Leave merge commits out

      --model <MODEL>
          Level model used for projections

          Possible values:
          - active_day_quartiles: Quartiles of the year's active days
          - quarters_of_max:      Fractions of the target. Legacy

      --json
          Machine-readable output on stdout

      --no-color
          Never emit ANSI colour, whatever the terminal supports

      --no-cache
          Ignore the caches for this run

      --refresh
          Refetch from GitHub even inside the cache lifetime

      --allow-local-fallback
          Fall back to local commits only when GitHub is unavailable

      --today <YYYY-MM-DD>
          Treat this date as today

      --redact
          Hash repository names, paths, logins and subjects in every output

      --jobs <N>
          Repositories to scan in parallel

      --verbose
          Explain what the tool resolved and where it read it from

  -h, --help
          Print help (see a summary with '-h')

  -V, --version
          Print version

With the GitHub layer enabled the tool sends the user's token and GraphQL queries (account identity, date ranges, repository and contribution fields) to api.github.com and nothing else, nowhere else. Retrieved data is processed on this machine and cached locally (D17), including private repository names the token can see; the cache can be cleared with `contribmap cache clear`. The tool collects no analytics and makes no other external requests. With `source = "local"` it makes no network requests at all. The token is never stored or logged by the tool.
```

### `contribmap init`

```text
Write a configuration file from the shipped example

Usage: contribmap init [OPTIONS]

Options:
      --config <FILE>
          Configuration file to read instead of the default locations

      --year <YEAR>
          Plan year to report on

      --source <MODE>
          Which layers to use

          Possible values:
          - both:   GitHub and local clones
          - github: GitHub only
          - local:  Local clones only; no network

      --target <N>
          Contributions wanted on each text day; a count, not a level

      --include <TERMS>
          Local-only terms to include in the projection

          Possible values:
          - unpushed:           Unpushed commits on the default branch
          - pending:            Commits reachable only from other branches
          - unreflected_future: Future-dated commits GitHub has not counted

      --merges
          Count merge commits (the default)

      --no-merges
          Leave merge commits out

      --model <MODEL>
          Level model used for projections

          Possible values:
          - active_day_quartiles: Quartiles of the year's active days
          - quarters_of_max:      Fractions of the target. Legacy

      --json
          Machine-readable output on stdout

      --no-color
          Never emit ANSI colour, whatever the terminal supports

      --no-cache
          Ignore the caches for this run

      --refresh
          Refetch from GitHub even inside the cache lifetime

      --allow-local-fallback
          Fall back to local commits only when GitHub is unavailable

      --today <YYYY-MM-DD>
          Treat this date as today

      --redact
          Hash repository names, paths, logins and subjects in every output

      --jobs <N>
          Repositories to scan in parallel

      --verbose
          Explain what the tool resolved and where it read it from

  -h, --help
          Print help (see a summary with '-h')
```

### `contribmap calendar`

```text
Print the contribution calendar as GitHub reports it

Usage: contribmap calendar [OPTIONS]

Options:
      --config <FILE>
          Configuration file to read instead of the default locations

      --day <YYYY-MM-DD>
          Explain this day in detail: its count, level and repositories

      --year <YEAR>
          Plan year to report on

      --source <MODE>
          Which layers to use

          Possible values:
          - both:   GitHub and local clones
          - github: GitHub only
          - local:  Local clones only; no network

      --target <N>
          Contributions wanted on each text day; a count, not a level

      --include <TERMS>
          Local-only terms to include in the projection

          Possible values:
          - unpushed:           Unpushed commits on the default branch
          - pending:            Commits reachable only from other branches
          - unreflected_future: Future-dated commits GitHub has not counted

      --merges
          Count merge commits (the default)

      --no-merges
          Leave merge commits out

      --model <MODEL>
          Level model used for projections

          Possible values:
          - active_day_quartiles: Quartiles of the year's active days
          - quarters_of_max:      Fractions of the target. Legacy

      --json
          Machine-readable output on stdout

      --no-color
          Never emit ANSI colour, whatever the terminal supports

      --no-cache
          Ignore the caches for this run

      --refresh
          Refetch from GitHub even inside the cache lifetime

      --allow-local-fallback
          Fall back to local commits only when GitHub is unavailable

      --today <YYYY-MM-DD>
          Treat this date as today

      --redact
          Hash repository names, paths, logins and subjects in every output

      --jobs <N>
          Repositories to scan in parallel

      --verbose
          Explain what the tool resolved and where it read it from

  -h, --help
          Print help (see a summary with '-h')
```

### `contribmap github`

```text
Inspect GitHub access and the API surface

Usage: contribmap github [OPTIONS] <COMMAND>

Commands:
  verify  Run a fixed battery of read-only probes and print a Markdown report
  help    Print this message or the help of the given subcommand(s)

Options:
      --config <FILE>
          Configuration file to read instead of the default locations

      --year <YEAR>
          Plan year to report on

      --source <MODE>
          Which layers to use

          Possible values:
          - both:   GitHub and local clones
          - github: GitHub only
          - local:  Local clones only; no network

      --target <N>
          Contributions wanted on each text day; a count, not a level

      --include <TERMS>
          Local-only terms to include in the projection

          Possible values:
          - unpushed:           Unpushed commits on the default branch
          - pending:            Commits reachable only from other branches
          - unreflected_future: Future-dated commits GitHub has not counted

      --merges
          Count merge commits (the default)

      --no-merges
          Leave merge commits out

      --model <MODEL>
          Level model used for projections

          Possible values:
          - active_day_quartiles: Quartiles of the year's active days
          - quarters_of_max:      Fractions of the target. Legacy

      --json
          Machine-readable output on stdout

      --no-color
          Never emit ANSI colour, whatever the terminal supports

      --no-cache
          Ignore the caches for this run

      --refresh
          Refetch from GitHub even inside the cache lifetime

      --allow-local-fallback
          Fall back to local commits only when GitHub is unavailable

      --today <YYYY-MM-DD>
          Treat this date as today

      --redact
          Hash repository names, paths, logins and subjects in every output

      --jobs <N>
          Repositories to scan in parallel

      --verbose
          Explain what the tool resolved and where it read it from

  -h, --help
          Print help (see a summary with '-h')
```

### `contribmap github verify`

```text
Run a fixed battery of read-only probes and print a Markdown report.

Nothing is inferred: every line is what the API answered. The report names no repository and prints private activity only as counts.

Usage: contribmap github verify [OPTIONS]

Options:
      --config <FILE>
          Configuration file to read instead of the default locations

      --out <FILE>
          Write the report to this file as well as to stdout

      --probe-day <YYYY-MM-DD>
          Also report this day's calendar count and `occurredAt` values.
          
          Repeatable. Used to settle how `occurredAt` relates to the calendar date.

      --year <YEAR>
          Plan year to report on

      --source <MODE>
          Which layers to use

          Possible values:
          - both:   GitHub and local clones
          - github: GitHub only
          - local:  Local clones only; no network

      --target <N>
          Contributions wanted on each text day; a count, not a level

      --include <TERMS>
          Local-only terms to include in the projection

          Possible values:
          - unpushed:           Unpushed commits on the default branch
          - pending:            Commits reachable only from other branches
          - unreflected_future: Future-dated commits GitHub has not counted

      --merges
          Count merge commits (the default)

      --no-merges
          Leave merge commits out

      --model <MODEL>
          Level model used for projections

          Possible values:
          - active_day_quartiles: Quartiles of the year's active days
          - quarters_of_max:      Fractions of the target. Legacy

      --json
          Machine-readable output on stdout

      --no-color
          Never emit ANSI colour, whatever the terminal supports

      --no-cache
          Ignore the caches for this run

      --refresh
          Refetch from GitHub even inside the cache lifetime

      --allow-local-fallback
          Fall back to local commits only when GitHub is unavailable

      --today <YYYY-MM-DD>
          Treat this date as today

      --redact
          Hash repository names, paths, logins and subjects in every output

      --jobs <N>
          Repositories to scan in parallel

      --verbose
          Explain what the tool resolved and where it read it from

  -h, --help
          Print help (see a summary with '-h')
```

### `contribmap scan`

```text
Scan the local clones

Usage: contribmap scan [OPTIONS]

Options:
      --config <FILE>
          Configuration file to read instead of the default locations

      --fetch
          Run `git fetch --all --prune` in every clone first

      --year <YEAR>
          Plan year to report on

      --source <MODE>
          Which layers to use

          Possible values:
          - both:   GitHub and local clones
          - github: GitHub only
          - local:  Local clones only; no network

      --target <N>
          Contributions wanted on each text day; a count, not a level

      --include <TERMS>
          Local-only terms to include in the projection

          Possible values:
          - unpushed:           Unpushed commits on the default branch
          - pending:            Commits reachable only from other branches
          - unreflected_future: Future-dated commits GitHub has not counted

      --merges
          Count merge commits (the default)

      --no-merges
          Leave merge commits out

      --model <MODEL>
          Level model used for projections

          Possible values:
          - active_day_quartiles: Quartiles of the year's active days
          - quarters_of_max:      Fractions of the target. Legacy

      --json
          Machine-readable output on stdout

      --no-color
          Never emit ANSI colour, whatever the terminal supports

      --no-cache
          Ignore the caches for this run

      --refresh
          Refetch from GitHub even inside the cache lifetime

      --allow-local-fallback
          Fall back to local commits only when GitHub is unavailable

      --today <YYYY-MM-DD>
          Treat this date as today

      --redact
          Hash repository names, paths, logins and subjects in every output

      --jobs <N>
          Repositories to scan in parallel

      --verbose
          Explain what the tool resolved and where it read it from

  -h, --help
          Print help (see a summary with '-h')
```

### `contribmap discover`

```text
Find clones under the configured roots

Usage: contribmap discover [OPTIONS]

Options:
      --config <FILE>
          Configuration file to read instead of the default locations

      --rediscover
          Ignore the cached walk and read the disk again

      --year <YEAR>
          Plan year to report on

      --source <MODE>
          Which layers to use

          Possible values:
          - both:   GitHub and local clones
          - github: GitHub only
          - local:  Local clones only; no network

      --target <N>
          Contributions wanted on each text day; a count, not a level

      --include <TERMS>
          Local-only terms to include in the projection

          Possible values:
          - unpushed:           Unpushed commits on the default branch
          - pending:            Commits reachable only from other branches
          - unreflected_future: Future-dated commits GitHub has not counted

      --merges
          Count merge commits (the default)

      --no-merges
          Leave merge commits out

      --model <MODEL>
          Level model used for projections

          Possible values:
          - active_day_quartiles: Quartiles of the year's active days
          - quarters_of_max:      Fractions of the target. Legacy

      --json
          Machine-readable output on stdout

      --no-color
          Never emit ANSI colour, whatever the terminal supports

      --no-cache
          Ignore the caches for this run

      --refresh
          Refetch from GitHub even inside the cache lifetime

      --allow-local-fallback
          Fall back to local commits only when GitHub is unavailable

      --today <YYYY-MM-DD>
          Treat this date as today

      --redact
          Hash repository names, paths, logins and subjects in every output

      --jobs <N>
          Repositories to scan in parallel

      --verbose
          Explain what the tool resolved and where it read it from

  -h, --help
          Print help (see a summary with '-h')
```

### `contribmap repos`

```text
List the repositories GitHub knows and whether they are cloned

Usage: contribmap repos [OPTIONS]

Options:
      --config <FILE>
          Configuration file to read instead of the default locations

      --year <YEAR>
          Plan year to report on

      --source <MODE>
          Which layers to use

          Possible values:
          - both:   GitHub and local clones
          - github: GitHub only
          - local:  Local clones only; no network

      --target <N>
          Contributions wanted on each text day; a count, not a level

      --include <TERMS>
          Local-only terms to include in the projection

          Possible values:
          - unpushed:           Unpushed commits on the default branch
          - pending:            Commits reachable only from other branches
          - unreflected_future: Future-dated commits GitHub has not counted

      --merges
          Count merge commits (the default)

      --no-merges
          Leave merge commits out

      --model <MODEL>
          Level model used for projections

          Possible values:
          - active_day_quartiles: Quartiles of the year's active days
          - quarters_of_max:      Fractions of the target. Legacy

      --json
          Machine-readable output on stdout

      --no-color
          Never emit ANSI colour, whatever the terminal supports

      --no-cache
          Ignore the caches for this run

      --refresh
          Refetch from GitHub even inside the cache lifetime

      --allow-local-fallback
          Fall back to local commits only when GitHub is unavailable

      --today <YYYY-MM-DD>
          Treat this date as today

      --redact
          Hash repository names, paths, logins and subjects in every output

      --jobs <N>
          Repositories to scan in parallel

      --verbose
          Explain what the tool resolved and where it read it from

  -h, --help
          Print help (see a summary with '-h')
```

### `contribmap status`

```text
The at-a-glance summary

Usage: contribmap status [OPTIONS]

Options:
      --config <FILE>
          Configuration file to read instead of the default locations

      --year <YEAR>
          Plan year to report on

      --source <MODE>
          Which layers to use

          Possible values:
          - both:   GitHub and local clones
          - github: GitHub only
          - local:  Local clones only; no network

      --target <N>
          Contributions wanted on each text day; a count, not a level

      --include <TERMS>
          Local-only terms to include in the projection

          Possible values:
          - unpushed:           Unpushed commits on the default branch
          - pending:            Commits reachable only from other branches
          - unreflected_future: Future-dated commits GitHub has not counted

      --merges
          Count merge commits (the default)

      --no-merges
          Leave merge commits out

      --model <MODEL>
          Level model used for projections

          Possible values:
          - active_day_quartiles: Quartiles of the year's active days
          - quarters_of_max:      Fractions of the target. Legacy

      --json
          Machine-readable output on stdout

      --no-color
          Never emit ANSI colour, whatever the terminal supports

      --no-cache
          Ignore the caches for this run

      --refresh
          Refetch from GitHub even inside the cache lifetime

      --allow-local-fallback
          Fall back to local commits only when GitHub is unavailable

      --today <YYYY-MM-DD>
          Treat this date as today

      --redact
          Hash repository names, paths, logins and subjects in every output

      --jobs <N>
          Repositories to scan in parallel

      --verbose
          Explain what the tool resolved and where it read it from

  -h, --help
          Print help (see a summary with '-h')
```

### `contribmap plan`

```text
What every text day still needs, and what would overflow it

Usage: contribmap plan [OPTIONS]

Options:
      --config <FILE>
          Configuration file to read instead of the default locations

      --date <YYYY-MM-DD>
          One day in full

      --year <YEAR>
          Plan year to report on

      --source <MODE>
          Which layers to use

          Possible values:
          - both:   GitHub and local clones
          - github: GitHub only
          - local:  Local clones only; no network

      --target <N>
          Contributions wanted on each text day; a count, not a level

      --include <TERMS>
          Local-only terms to include in the projection

          Possible values:
          - unpushed:           Unpushed commits on the default branch
          - pending:            Commits reachable only from other branches
          - unreflected_future: Future-dated commits GitHub has not counted

      --merges
          Count merge commits (the default)

      --no-merges
          Leave merge commits out

      --model <MODEL>
          Level model used for projections

          Possible values:
          - active_day_quartiles: Quartiles of the year's active days
          - quarters_of_max:      Fractions of the target. Legacy

      --json
          Machine-readable output on stdout

      --no-color
          Never emit ANSI colour, whatever the terminal supports

      --no-cache
          Ignore the caches for this run

      --refresh
          Refetch from GitHub even inside the cache lifetime

      --allow-local-fallback
          Fall back to local commits only when GitHub is unavailable

      --today <YYYY-MM-DD>
          Treat this date as today

      --redact
          Hash repository names, paths, logins and subjects in every output

      --jobs <N>
          Repositories to scan in parallel

      --verbose
          Explain what the tool resolved and where it read it from

  -h, --help
          Print help (see a summary with '-h')
```

### `contribmap day`

```text
One day in detail

Usage: contribmap day [OPTIONS] <DATE>

Arguments:
  <DATE>
          The day to show, as YYYY-MM-DD

Options:
      --config <FILE>
          Configuration file to read instead of the default locations

      --year <YEAR>
          Plan year to report on

      --source <MODE>
          Which layers to use

          Possible values:
          - both:   GitHub and local clones
          - github: GitHub only
          - local:  Local clones only; no network

      --target <N>
          Contributions wanted on each text day; a count, not a level

      --include <TERMS>
          Local-only terms to include in the projection

          Possible values:
          - unpushed:           Unpushed commits on the default branch
          - pending:            Commits reachable only from other branches
          - unreflected_future: Future-dated commits GitHub has not counted

      --merges
          Count merge commits (the default)

      --no-merges
          Leave merge commits out

      --model <MODEL>
          Level model used for projections

          Possible values:
          - active_day_quartiles: Quartiles of the year's active days
          - quarters_of_max:      Fractions of the target. Legacy

      --json
          Machine-readable output on stdout

      --no-color
          Never emit ANSI colour, whatever the terminal supports

      --no-cache
          Ignore the caches for this run

      --refresh
          Refetch from GitHub even inside the cache lifetime

      --allow-local-fallback
          Fall back to local commits only when GitHub is unavailable

      --today <YYYY-MM-DD>
          Treat this date as today

      --redact
          Hash repository names, paths, logins and subjects in every output

      --jobs <N>
          Repositories to scan in parallel

      --verbose
          Explain what the tool resolved and where it read it from

  -h, --help
          Print help (see a summary with '-h')
```

### `contribmap text-days`

```text
One row per text day

Usage: contribmap text-days [OPTIONS]

Options:
      --config <FILE>
          Configuration file to read instead of the default locations

      --year <YEAR>
          Plan year to report on

      --source <MODE>
          Which layers to use

          Possible values:
          - both:   GitHub and local clones
          - github: GitHub only
          - local:  Local clones only; no network

      --target <N>
          Contributions wanted on each text day; a count, not a level

      --include <TERMS>
          Local-only terms to include in the projection

          Possible values:
          - unpushed:           Unpushed commits on the default branch
          - pending:            Commits reachable only from other branches
          - unreflected_future: Future-dated commits GitHub has not counted

      --merges
          Count merge commits (the default)

      --no-merges
          Leave merge commits out

      --model <MODEL>
          Level model used for projections

          Possible values:
          - active_day_quartiles: Quartiles of the year's active days
          - quarters_of_max:      Fractions of the target. Legacy

      --json
          Machine-readable output on stdout

      --no-color
          Never emit ANSI colour, whatever the terminal supports

      --no-cache
          Ignore the caches for this run

      --refresh
          Refetch from GitHub even inside the cache lifetime

      --allow-local-fallback
          Fall back to local commits only when GitHub is unavailable

      --today <YYYY-MM-DD>
          Treat this date as today

      --redact
          Hash repository names, paths, logins and subjects in every output

      --jobs <N>
          Repositories to scan in parallel

      --verbose
          Explain what the tool resolved and where it read it from

  -h, --help
          Print help (see a summary with '-h')
```

### `contribmap distribution`

```text
Commit contributions per repository on text days

Usage: contribmap distribution [OPTIONS]

Options:
      --config <FILE>
          Configuration file to read instead of the default locations

      --year <YEAR>
          Plan year to report on

      --source <MODE>
          Which layers to use

          Possible values:
          - both:   GitHub and local clones
          - github: GitHub only
          - local:  Local clones only; no network

      --target <N>
          Contributions wanted on each text day; a count, not a level

      --include <TERMS>
          Local-only terms to include in the projection

          Possible values:
          - unpushed:           Unpushed commits on the default branch
          - pending:            Commits reachable only from other branches
          - unreflected_future: Future-dated commits GitHub has not counted

      --merges
          Count merge commits (the default)

      --no-merges
          Leave merge commits out

      --model <MODEL>
          Level model used for projections

          Possible values:
          - active_day_quartiles: Quartiles of the year's active days
          - quarters_of_max:      Fractions of the target. Legacy

      --json
          Machine-readable output on stdout

      --no-color
          Never emit ANSI colour, whatever the terminal supports

      --no-cache
          Ignore the caches for this run

      --refresh
          Refetch from GitHub even inside the cache lifetime

      --allow-local-fallback
          Fall back to local commits only when GitHub is unavailable

      --today <YYYY-MM-DD>
          Treat this date as today

      --redact
          Hash repository names, paths, logins and subjects in every output

      --jobs <N>
          Repositories to scan in parallel

      --verbose
          Explain what the tool resolved and where it read it from

  -h, --help
          Print help (see a summary with '-h')
```

### `contribmap reconcile`

```text
Compare local commits with the API's per-repository counts

Usage: contribmap reconcile [OPTIONS]

Options:
      --config <FILE>
          Configuration file to read instead of the default locations

      --year <YEAR>
          Plan year to report on

      --source <MODE>
          Which layers to use

          Possible values:
          - both:   GitHub and local clones
          - github: GitHub only
          - local:  Local clones only; no network

      --target <N>
          Contributions wanted on each text day; a count, not a level

      --include <TERMS>
          Local-only terms to include in the projection

          Possible values:
          - unpushed:           Unpushed commits on the default branch
          - pending:            Commits reachable only from other branches
          - unreflected_future: Future-dated commits GitHub has not counted

      --merges
          Count merge commits (the default)

      --no-merges
          Leave merge commits out

      --model <MODEL>
          Level model used for projections

          Possible values:
          - active_day_quartiles: Quartiles of the year's active days
          - quarters_of_max:      Fractions of the target. Legacy

      --json
          Machine-readable output on stdout

      --no-color
          Never emit ANSI colour, whatever the terminal supports

      --no-cache
          Ignore the caches for this run

      --refresh
          Refetch from GitHub even inside the cache lifetime

      --allow-local-fallback
          Fall back to local commits only when GitHub is unavailable

      --today <YYYY-MM-DD>
          Treat this date as today

      --redact
          Hash repository names, paths, logins and subjects in every output

      --jobs <N>
          Repositories to scan in parallel

      --verbose
          Explain what the tool resolved and where it read it from

  -h, --help
          Print help (see a summary with '-h')
```

### `contribmap graph`

```text
The year as a grid

Usage: contribmap graph [OPTIONS]

Options:
      --config <FILE>
          Configuration file to read instead of the default locations

      --mode <MODE>
          What the cells show

          Possible values:
          - actual:    What GitHub shows
          - projected: The same, plus what the clones add
          - plan:      What the plan intends
          - diff:      Where the plan and the data disagree
          
          [default: actual]

      --compact
          One character per day instead of two

      --year <YEAR>
          Plan year to report on

      --ascii
          Digits instead of blocks, for terminals without colour

      --source <MODE>
          Which layers to use

          Possible values:
          - both:   GitHub and local clones
          - github: GitHub only
          - local:  Local clones only; no network

      --target <N>
          Contributions wanted on each text day; a count, not a level

      --include <TERMS>
          Local-only terms to include in the projection

          Possible values:
          - unpushed:           Unpushed commits on the default branch
          - pending:            Commits reachable only from other branches
          - unreflected_future: Future-dated commits GitHub has not counted

      --merges
          Count merge commits (the default)

      --no-merges
          Leave merge commits out

      --model <MODEL>
          Level model used for projections

          Possible values:
          - active_day_quartiles: Quartiles of the year's active days
          - quarters_of_max:      Fractions of the target. Legacy

      --json
          Machine-readable output on stdout

      --no-color
          Never emit ANSI colour, whatever the terminal supports

      --no-cache
          Ignore the caches for this run

      --refresh
          Refetch from GitHub even inside the cache lifetime

      --allow-local-fallback
          Fall back to local commits only when GitHub is unavailable

      --today <YYYY-MM-DD>
          Treat this date as today

      --redact
          Hash repository names, paths, logins and subjects in every output

      --jobs <N>
          Repositories to scan in parallel

      --verbose
          Explain what the tool resolved and where it read it from

  -h, --help
          Print help (see a summary with '-h')
```

### `contribmap export`

```text
Write the report as JSON or CSV

Usage: contribmap export [OPTIONS]

Options:
      --config <FILE>
          Configuration file to read instead of the default locations

      --format <FORMAT>
          The file format

          Possible values:
          - json: The `YearReport` document
          - csv:  One row per day
          
          [default: json]

      --out <FILE>
          Write to this file instead of stdout

      --year <YEAR>
          Plan year to report on

      --force
          Overwrite `--out` if it already exists

      --source <MODE>
          Which layers to use

          Possible values:
          - both:   GitHub and local clones
          - github: GitHub only
          - local:  Local clones only; no network

      --target <N>
          Contributions wanted on each text day; a count, not a level

      --include <TERMS>
          Local-only terms to include in the projection

          Possible values:
          - unpushed:           Unpushed commits on the default branch
          - pending:            Commits reachable only from other branches
          - unreflected_future: Future-dated commits GitHub has not counted

      --merges
          Count merge commits (the default)

      --no-merges
          Leave merge commits out

      --model <MODEL>
          Level model used for projections

          Possible values:
          - active_day_quartiles: Quartiles of the year's active days
          - quarters_of_max:      Fractions of the target. Legacy

      --json
          Machine-readable output on stdout

      --no-color
          Never emit ANSI colour, whatever the terminal supports

      --no-cache
          Ignore the caches for this run

      --refresh
          Refetch from GitHub even inside the cache lifetime

      --allow-local-fallback
          Fall back to local commits only when GitHub is unavailable

      --today <YYYY-MM-DD>
          Treat this date as today

      --redact
          Hash repository names, paths, logins and subjects in every output

      --jobs <N>
          Repositories to scan in parallel

      --verbose
          Explain what the tool resolved and where it read it from

  -h, --help
          Print help (see a summary with '-h')
```

### `contribmap check`

```text
Fail when the plan is not being met

Usage: contribmap check [OPTIONS]

Options:
      --config <FILE>
          Configuration file to read instead of the default locations

      --strict
          Fail on warnings as well as on critical findings

      --require-fresh
          Refuse a cached answer; refetch even inside the cache lifetime

      --year <YEAR>
          Plan year to report on

      --source <MODE>
          Which layers to use

          Possible values:
          - both:   GitHub and local clones
          - github: GitHub only
          - local:  Local clones only; no network

      --target <N>
          Contributions wanted on each text day; a count, not a level

      --include <TERMS>
          Local-only terms to include in the projection

          Possible values:
          - unpushed:           Unpushed commits on the default branch
          - pending:            Commits reachable only from other branches
          - unreflected_future: Future-dated commits GitHub has not counted

      --merges
          Count merge commits (the default)

      --no-merges
          Leave merge commits out

      --model <MODEL>
          Level model used for projections

          Possible values:
          - active_day_quartiles: Quartiles of the year's active days
          - quarters_of_max:      Fractions of the target. Legacy

      --json
          Machine-readable output on stdout

      --no-color
          Never emit ANSI colour, whatever the terminal supports

      --no-cache
          Ignore the caches for this run

      --refresh
          Refetch from GitHub even inside the cache lifetime

      --allow-local-fallback
          Fall back to local commits only when GitHub is unavailable

      --today <YYYY-MM-DD>
          Treat this date as today

      --redact
          Hash repository names, paths, logins and subjects in every output

      --jobs <N>
          Repositories to scan in parallel

      --verbose
          Explain what the tool resolved and where it read it from

  -h, --help
          Print help (see a summary with '-h')
```

### `contribmap calibrate`

```text
Report how well the level model reproduces GitHub's levels

Usage: contribmap calibrate [OPTIONS]

Options:
      --config <FILE>
          Configuration file to read instead of the default locations

      --year <YEAR>
          Plan year to report on

      --source <MODE>
          Which layers to use

          Possible values:
          - both:   GitHub and local clones
          - github: GitHub only
          - local:  Local clones only; no network

      --target <N>
          Contributions wanted on each text day; a count, not a level

      --include <TERMS>
          Local-only terms to include in the projection

          Possible values:
          - unpushed:           Unpushed commits on the default branch
          - pending:            Commits reachable only from other branches
          - unreflected_future: Future-dated commits GitHub has not counted

      --merges
          Count merge commits (the default)

      --no-merges
          Leave merge commits out

      --model <MODEL>
          Level model used for projections

          Possible values:
          - active_day_quartiles: Quartiles of the year's active days
          - quarters_of_max:      Fractions of the target. Legacy

      --json
          Machine-readable output on stdout

      --no-color
          Never emit ANSI colour, whatever the terminal supports

      --no-cache
          Ignore the caches for this run

      --refresh
          Refetch from GitHub even inside the cache lifetime

      --allow-local-fallback
          Fall back to local commits only when GitHub is unavailable

      --today <YYYY-MM-DD>
          Treat this date as today

      --redact
          Hash repository names, paths, logins and subjects in every output

      --jobs <N>
          Repositories to scan in parallel

      --verbose
          Explain what the tool resolved and where it read it from

  -h, --help
          Print help (see a summary with '-h')
```

### `contribmap cache`

```text
Inspect or clear the caches

Usage: contribmap cache [OPTIONS] <COMMAND>

Commands:
  info   Show what the caches hold and where they live
  clear  Remove cache entries
  help   Print this message or the help of the given subcommand(s)

Options:
      --config <FILE>
          Configuration file to read instead of the default locations

      --year <YEAR>
          Plan year to report on

      --source <MODE>
          Which layers to use

          Possible values:
          - both:   GitHub and local clones
          - github: GitHub only
          - local:  Local clones only; no network

      --target <N>
          Contributions wanted on each text day; a count, not a level

      --include <TERMS>
          Local-only terms to include in the projection

          Possible values:
          - unpushed:           Unpushed commits on the default branch
          - pending:            Commits reachable only from other branches
          - unreflected_future: Future-dated commits GitHub has not counted

      --merges
          Count merge commits (the default)

      --no-merges
          Leave merge commits out

      --model <MODEL>
          Level model used for projections

          Possible values:
          - active_day_quartiles: Quartiles of the year's active days
          - quarters_of_max:      Fractions of the target. Legacy

      --json
          Machine-readable output on stdout

      --no-color
          Never emit ANSI colour, whatever the terminal supports

      --no-cache
          Ignore the caches for this run

      --refresh
          Refetch from GitHub even inside the cache lifetime

      --allow-local-fallback
          Fall back to local commits only when GitHub is unavailable

      --today <YYYY-MM-DD>
          Treat this date as today

      --redact
          Hash repository names, paths, logins and subjects in every output

      --jobs <N>
          Repositories to scan in parallel

      --verbose
          Explain what the tool resolved and where it read it from

  -h, --help
          Print help (see a summary with '-h')
```

### `contribmap cache info`

```text
Show what the caches hold and where they live

Usage: contribmap cache info [OPTIONS]

Options:
      --config <FILE>
          Configuration file to read instead of the default locations

      --year <YEAR>
          Plan year to report on

      --source <MODE>
          Which layers to use

          Possible values:
          - both:   GitHub and local clones
          - github: GitHub only
          - local:  Local clones only; no network

      --target <N>
          Contributions wanted on each text day; a count, not a level

      --include <TERMS>
          Local-only terms to include in the projection

          Possible values:
          - unpushed:           Unpushed commits on the default branch
          - pending:            Commits reachable only from other branches
          - unreflected_future: Future-dated commits GitHub has not counted

      --merges
          Count merge commits (the default)

      --no-merges
          Leave merge commits out

      --model <MODEL>
          Level model used for projections

          Possible values:
          - active_day_quartiles: Quartiles of the year's active days
          - quarters_of_max:      Fractions of the target. Legacy

      --json
          Machine-readable output on stdout

      --no-color
          Never emit ANSI colour, whatever the terminal supports

      --no-cache
          Ignore the caches for this run

      --refresh
          Refetch from GitHub even inside the cache lifetime

      --allow-local-fallback
          Fall back to local commits only when GitHub is unavailable

      --today <YYYY-MM-DD>
          Treat this date as today

      --redact
          Hash repository names, paths, logins and subjects in every output

      --jobs <N>
          Repositories to scan in parallel

      --verbose
          Explain what the tool resolved and where it read it from

  -h, --help
          Print help (see a summary with '-h')
```

### `contribmap cache clear`

```text
Remove cache entries

Usage: contribmap cache clear [OPTIONS]

Options:
      --api
          Clear the API cache

      --config <FILE>
          Configuration file to read instead of the default locations

      --scan
          Clear the local scan cache

      --year <YEAR>
          Plan year to report on

      --discovery
          Clear the cached discovery walk

      --source <MODE>
          Which layers to use

          Possible values:
          - both:   GitHub and local clones
          - github: GitHub only
          - local:  Local clones only; no network

      --target <N>
          Contributions wanted on each text day; a count, not a level

      --include <TERMS>
          Local-only terms to include in the projection

          Possible values:
          - unpushed:           Unpushed commits on the default branch
          - pending:            Commits reachable only from other branches
          - unreflected_future: Future-dated commits GitHub has not counted

      --merges
          Count merge commits (the default)

      --no-merges
          Leave merge commits out

      --model <MODEL>
          Level model used for projections

          Possible values:
          - active_day_quartiles: Quartiles of the year's active days
          - quarters_of_max:      Fractions of the target. Legacy

      --json
          Machine-readable output on stdout

      --no-color
          Never emit ANSI colour, whatever the terminal supports

      --no-cache
          Ignore the caches for this run

      --refresh
          Refetch from GitHub even inside the cache lifetime

      --allow-local-fallback
          Fall back to local commits only when GitHub is unavailable

      --today <YYYY-MM-DD>
          Treat this date as today

      --redact
          Hash repository names, paths, logins and subjects in every output

      --jobs <N>
          Repositories to scan in parallel

      --verbose
          Explain what the tool resolved and where it read it from

  -h, --help
          Print help (see a summary with '-h')
```

### `contribmap serve`

```text
Serve the local API and the embedded web interface

Usage: contribmap serve [OPTIONS]

Options:
      --config <FILE>
          Configuration file to read instead of the default locations

      --port <PORT>
          Port to bind; 0 picks a free one

      --open
          Open a browser on start

      --year <YEAR>
          Plan year to report on

      --source <MODE>
          Which layers to use

          Possible values:
          - both:   GitHub and local clones
          - github: GitHub only
          - local:  Local clones only; no network

      --target <N>
          Contributions wanted on each text day; a count, not a level

      --include <TERMS>
          Local-only terms to include in the projection

          Possible values:
          - unpushed:           Unpushed commits on the default branch
          - pending:            Commits reachable only from other branches
          - unreflected_future: Future-dated commits GitHub has not counted

      --merges
          Count merge commits (the default)

      --no-merges
          Leave merge commits out

      --model <MODEL>
          Level model used for projections

          Possible values:
          - active_day_quartiles: Quartiles of the year's active days
          - quarters_of_max:      Fractions of the target. Legacy

      --json
          Machine-readable output on stdout

      --no-color
          Never emit ANSI colour, whatever the terminal supports

      --no-cache
          Ignore the caches for this run

      --refresh
          Refetch from GitHub even inside the cache lifetime

      --allow-local-fallback
          Fall back to local commits only when GitHub is unavailable

      --today <YYYY-MM-DD>
          Treat this date as today

      --redact
          Hash repository names, paths, logins and subjects in every output

      --jobs <N>
          Repositories to scan in parallel

      --verbose
          Explain what the tool resolved and where it read it from

  -h, --help
          Print help (see a summary with '-h')
```

### `contribmap completions`

```text
Print a shell completion script

Usage: contribmap completions [OPTIONS] <SHELL>

Arguments:
  <SHELL>
          The shell to write the completion script for
          
          [possible values: bash, elvish, fish, powershell, zsh]

Options:
      --config <FILE>
          Configuration file to read instead of the default locations

      --year <YEAR>
          Plan year to report on

      --source <MODE>
          Which layers to use

          Possible values:
          - both:   GitHub and local clones
          - github: GitHub only
          - local:  Local clones only; no network

      --target <N>
          Contributions wanted on each text day; a count, not a level

      --include <TERMS>
          Local-only terms to include in the projection

          Possible values:
          - unpushed:           Unpushed commits on the default branch
          - pending:            Commits reachable only from other branches
          - unreflected_future: Future-dated commits GitHub has not counted

      --merges
          Count merge commits (the default)

      --no-merges
          Leave merge commits out

      --model <MODEL>
          Level model used for projections

          Possible values:
          - active_day_quartiles: Quartiles of the year's active days
          - quarters_of_max:      Fractions of the target. Legacy

      --json
          Machine-readable output on stdout

      --no-color
          Never emit ANSI colour, whatever the terminal supports

      --no-cache
          Ignore the caches for this run

      --refresh
          Refetch from GitHub even inside the cache lifetime

      --allow-local-fallback
          Fall back to local commits only when GitHub is unavailable

      --today <YYYY-MM-DD>
          Treat this date as today

      --redact
          Hash repository names, paths, logins and subjects in every output

      --jobs <N>
          Repositories to scan in parallel

      --verbose
          Explain what the tool resolved and where it read it from

  -h, --help
          Print help (see a summary with '-h')
```

### `contribmap manpage`

```text
Print the manual page in roff format

Usage: contribmap manpage [OPTIONS]

Options:
      --config <FILE>
          Configuration file to read instead of the default locations

      --year <YEAR>
          Plan year to report on

      --source <MODE>
          Which layers to use

          Possible values:
          - both:   GitHub and local clones
          - github: GitHub only
          - local:  Local clones only; no network

      --target <N>
          Contributions wanted on each text day; a count, not a level

      --include <TERMS>
          Local-only terms to include in the projection

          Possible values:
          - unpushed:           Unpushed commits on the default branch
          - pending:            Commits reachable only from other branches
          - unreflected_future: Future-dated commits GitHub has not counted

      --merges
          Count merge commits (the default)

      --no-merges
          Leave merge commits out

      --model <MODEL>
          Level model used for projections

          Possible values:
          - active_day_quartiles: Quartiles of the year's active days
          - quarters_of_max:      Fractions of the target. Legacy

      --json
          Machine-readable output on stdout

      --no-color
          Never emit ANSI colour, whatever the terminal supports

      --no-cache
          Ignore the caches for this run

      --refresh
          Refetch from GitHub even inside the cache lifetime

      --allow-local-fallback
          Fall back to local commits only when GitHub is unavailable

      --today <YYYY-MM-DD>
          Treat this date as today

      --redact
          Hash repository names, paths, logins and subjects in every output

      --jobs <N>
          Repositories to scan in parallel

      --verbose
          Explain what the tool resolved and where it read it from

  -h, --help
          Print help (see a summary with '-h')
```

