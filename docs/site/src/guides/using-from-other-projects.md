# Using contribmap from another project

This page shows how to run `contribmap` from any repository you work in: one
shared configuration, then a short loop around every push.

The tool is **account-scoped, not project-scoped**: one calendar, one plan, one
budget of 12 contributions a day across every repository. That is what makes it
usable from anywhere — a project does not need its own copy, only access to the
binary and the shared configuration.

**On this page**

- [One-time setup](#one-time-setup)
- [The loop, in each project](#the-loop-in-each-project)
- [What the tool does and does not see](#what-the-tool-does-and-does-not-see)
- [Troubleshooting](#troubleshooting)

## One-time setup

### 1. Put the binary on `PATH`

From the repository:

```sh
cargo install --path crates/contribmap-cli --locked
```

That installs to `~/.cargo/bin/contribmap`, which is normally already on `PATH`.
Check with:

```sh
contribmap --version
```

It prints the version it was built from, and exits 0. Without installing, the
build output works too, by absolute path — put `target/debug` or `target/release`
of the repository on `PATH`. The release archives and the full install
instructions are in [Install](../getting-started/install.md).

### 2. Make `gh` reachable, if the token comes from it

With `token_source = "gh"`, `gh` must be on `PATH`. Installing GitHub CLI adds it
to the *machine* `PATH`, which only reaches processes started afterwards — a shell
opened before the install reports that `gh auth token` could not be run.

```sh
gh auth status
```

Alternatively export a token directly and skip `gh` entirely:

```sh
export CONTRIBMAP_GITHUB_TOKEN=github_pat_...
```

### 3. Decide where the shared configuration lives

There are three places the tool looks, in order:

1. `--config <file>`, if given;
2. `./contribmap.toml` in the current directory;
3. the OS configuration directory — `%APPDATA%\contribmap\config\contribmap.toml`
   on Windows, `~/.config/contribmap/contribmap.toml` on Linux,
   `~/Library/Application Support/contribmap/contribmap.toml` on macOS.

**Recommended:** copy this repository's `contribmap.toml` to the OS configuration
directory. Every project then picks it up with no flags at all. Keep the plan
file where it is and point the configuration at it with an absolute path — a
relative `plan` resolves beside the configuration file, not beside the directory
you run from, and copying the plan beside each configuration would let the
copies drift.

```toml
plan = "/absolute/path/to/plans/commit_dates_2027.txt"
```

Or keep the configuration where it is and pass it each time with `--config` —
see [Configuration](../reference/configuration.md) for the lookup order and the
precedence of flags, `CONTRIBMAP_*` variables and the file.

### 4. Check the setup

From any directory:

```sh
contribmap plan --json
```

If that prints the summary below, everything works from any project:

```json
"summary": {
  "at_risk": 0,
  "first_text_day_owed_commits": null,
  "full": 0,
  "over": 0,
  "remaining": 0,
  "short": 0,
  "text_days": 5
}
```

## The loop, in each project

The budget only breaks at one moment — the push. Everything here happens before
it.

### 1. Ask what the day still needs

```sh
contribmap plan --json
```

The summary's `first_text_day_owed_commits` is the earliest plan date, past or
future, still below its target; `remaining` is the sum of the shortfalls across
the short days. **Past days are included on purpose**: a commit can be dated
backwards, so a missed day is still fillable.

For one date in full:

```sh
contribmap plan --date 2027-01-24 --json
```

### 2. Generate exactly `remaining` commits, dated at noon UTC

The plan says 12:00 UTC on the target date, and the reason is timezones: at noon
UTC the offset date and the UTC date agree for any offset within ±12 hours, so
the commit cannot land on a neighbouring day.

```sh
GIT_AUTHOR_DATE="2027-01-18T12:00:00+00:00" \
GIT_COMMITTER_DATE="2027-01-18T12:00:00+00:00" \
git commit -m "..."
```

Space several commits a minute apart (`12:00`, `12:01`, …) so ordering is
deterministic; the day is unaffected.

### 3. Gate the push

```sh
contribmap check
```

| Exit | Meaning |
|---|---|
| 0 | nothing critical |
| 3 | a day's *certain* count already exceeds its target — pushing would break the artwork |
| 4 | a decision is unknown: stale data, an incomplete scan, or no GitHub access |

Exit 3 is the one that matters, and it is still reversible — drop or amend the
commits before pushing. After the push it is not: a rewritten commit stays
counted, and only deleting the repository clears it. The exit codes in full are
in [Automation and check](automation.md).

To make it automatic, add a pre-push hook:

```sh
#!/bin/sh
# .git/hooks/pre-push — refuse the push when the day would overflow
if ! contribmap check; then
  echo "contribmap check failed; not pushing" >&2
  exit 1
fi
```

### 4. Update the central file

The plan file is the human record. The numbers belong to the tool — read them
from `plan --json` rather than counting commits by hand — but the annotation
explaining *why* a date is full belongs to whoever knows.

## What the tool does and does not see

- **Account-wide calendar.** Every repository's contributions, not just this
  project's.
- **Unpushed and branch commits.** The point of the tool: a day can be broken by
  commits in a repository nobody remembered.
- **Commits only, per repository.** Issues, pull requests and reviews count
  toward GitHub's daily total but are not attributed to a repository, so the
  distribution is commit-only and the local scan cannot predict them.
- **No reservation.** It reports the budget; it does not hold it. With one
  project at a time that is enough. Two agents deciding simultaneously would both
  see the same `remaining`.
- **No write.** It never commits, pushes or edits the plan file; `scan --fetch`
  runs `git fetch --all --prune` and nothing else.

## Troubleshooting

| Symptom | Cause and fix |
|---|---|
| `contribmap: command not found` | not installed, or `~/.cargo/bin` is not on `PATH` — run `cargo install --path crates/contribmap-cli --locked` or add the build output to `PATH` |
| `` `gh auth token` could not be run `` | `gh` is not on this shell's `PATH`; open a new terminal or add the GitHub CLI folder to `PATH` |
| `no GitHub token` from another directory | no configuration was found, so the defaults apply and they do not read `gh`. Put the shared configuration in the OS configuration directory or pass `--config` |
| `no GitHub token` in this repository | neither `CONTRIBMAP_GITHUB_TOKEN` nor `token_source = "gh"` is set |
| `... is not in the plan year 2027` | the plan file's dates and the configured `year` disagree — set `year` or pass `--year` |
| `... is not a text day of the 2027 plan` | `plan --date` was given a date the plan does not list; use `contribmap text-days` to see the listed days |
| the first `plan` takes a while | the scan covers every configured root; later runs use the cache until a branch moves |
| `plan` reports nothing owed, state `unknown` | `--source local` has no calendar, so nothing can be compared; it says `unknown` rather than guessing |
| `contribmap repos` refuses to run | `repos` compares clones with GitHub; run it with `--source both` or `--source github` |

The full symptom-to-fix table, including token scopes and the placeholder page,
is in [Troubleshooting](troubleshooting.md).

## See also

- [Install](../getting-started/install.md) — building the binary and putting it on `PATH`.
- [Configuration](../reference/configuration.md) — the lookup order and every key.
- [Automation and check](automation.md) — the exit codes and a hook script.
- [Your own plan](your-own-plan.md) — writing a plan that is not the example's.
