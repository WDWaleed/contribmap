# Using contribmap from another project

The tool is **account-scoped, not project-scoped**: one calendar, one plan, one
budget of 12 contributions a day across every repository. That is what makes it
usable from anywhere — a project does not need its own copy, only access to the
binary and the shared configuration.

This is the setup once, then the loop for each project.

---

## One-time setup

### 1. Put the binary on `PATH`

From this repository:

```bash
cargo install --path crates/contribmap-cli --locked
```

That installs to `~/.cargo/bin/contribmap`, which is normally already on `PATH`.
Check with:

```bash
contribmap --version        # contribmap 0.4.0
```

Without installing, the build output works too, but only by absolute path:

```bash
export PATH="/d/Web Dev Projects/28_contribmap/target/debug:$PATH"
```

### 2. Make `gh` reachable, if the token comes from it

With `token_source = "gh"`, `gh` must be on `PATH`. Installing GitHub CLI adds it
to the *machine* `PATH`, which only reaches processes started afterwards — a shell
opened before the install reports ``` `gh auth token` could not be run ```.

```bash
export PATH="/c/Program Files/GitHub CLI:$PATH"
gh auth status
```

Alternatively export a token directly and skip `gh` entirely:

```bash
export CONTRIBMAP_GITHUB_TOKEN=github_pat_...
```

### 3. Decide where the shared configuration lives

There are three places the tool looks, in order:

1. `--config <file>`, if given;
2. `./contribmap.toml` in the current directory;
3. the OS configuration directory — `%APPDATA%\contribmap\config\contribmap.toml`
   on Windows, `~/.config/contribmap/contribmap.toml` on Linux,
   `~/Library/Application Support/contribmap/contribmap.toml` on macOS.

   Run the tool with no configuration to have it print the exact path it looked
   at.

**Recommended:** copy this repository's `contribmap.toml` to the OS configuration
directory. Every project then picks it up with no flags at all.

```bash
mkdir -p "$APPDATA/contribmap/config"
cp "/d/Web Dev Projects/28_contribmap/contribmap.toml" "$APPDATA/contribmap/config/"
```

Or keep it where it is and pass it each time:

```bash
contribmap plan --config "/d/Web Dev Projects/28_contribmap/contribmap.toml" --json
```

**Relative paths inside the configuration resolve beside the configuration file**,
not beside the directory you run from. `plan = "plans/commit_dates_2027.txt"`
means that file next to the `contribmap.toml` it is written in.

So a configuration copied to the OS directory must point at the plan
**absolutely**, because the plan stays where it is and is not copied:

```toml
plan = "D:/Web Dev Projects/28_contribmap/plans/commit_dates_2027.txt"
```

One plan file, one artwork — copying it beside each configuration would let the
copies drift, which is the failure the tool exists to prevent.

### 4. Check the setup

```bash
cd /any/directory
contribmap plan --json | head -20
```

If that prints a summary, everything below works from any project.

---

## The loop, in each project

The budget only breaks at one moment — the push. Everything here happens before
it.

### 1. Ask what the day still needs

```bash
contribmap plan --json
```

The two fields that matter:

```json
"first_text_day_owed_commits": "2027-01-18",
"summary": { "remaining": 1584, ... }
```

`first_text_day_owed_commits` is the earliest plan date, past or future, still
below its target. **Past days are included on purpose**: a commit can be dated
backwards, so a missed day is still fillable.

For one date in full:

```bash
contribmap plan --date 2027-01-18 --json
```

### 2. Generate exactly `remaining` commits, dated at noon UTC

The plan says 12:00 UTC on the target date, and the reason is timezones: at noon
UTC the offset date and the UTC date agree for any offset within ±12 hours, so
the commit cannot land on a neighbouring day.

```bash
GIT_AUTHOR_DATE="2027-01-18T12:00:00+00:00" \
GIT_COMMITTER_DATE="2027-01-18T12:00:00+00:00" \
git commit -m "..."
```

Space several commits a minute apart (`12:00`, `12:01`, …) so ordering is
deterministic; the day is unaffected.

### 3. Gate the push

```bash
contribmap check
```

| exit | meaning |
|---|---|
| 0 | nothing critical |
| 3 | a day's *certain* count already exceeds its target — pushing would break the artwork |
| 4 | a decision is unknown: stale data, an incomplete scan, or no GitHub access |

Exit 3 is the one that matters, and it is still reversible — drop or amend the
commits before pushing. After the push it is not: a rewritten commit stays
counted, and only deleting the repository clears it.

To make it automatic:

```bash
# .git/hooks/pre-push
contribmap check >/dev/null || exit 1
```

### 4. Update the central file

`plans/commit_dates_2027.txt` is the human record. The numbers belong to the
tool — read them from `plan --json` rather than counting commits by hand — but
the annotation explaining *why* a date is full belongs to whoever knows.

---

## What the tool does and does not see

- **Account-wide calendar.** Every repository's contributions, not just this
  project's.
- **Unpushed and branch commits.** The point of the tool: a day can be broken by
  commits in a repository nobody remembered.
- **Commits only, per repository.** Issues, pull requests and reviews count
  toward GitHub's daily total but are not attributed to a repository, so
  `distribution` is commit-only and the local scan cannot predict them.
- **No reservation.** It reports the budget; it does not hold it. With one
  project at a time that is enough. Two agents deciding simultaneously would both
  see the same `remaining`.

---

## Troubleshooting

| Symptom | Cause |
|---|---|
| `contribmap: command not found` | not installed, or `~/.cargo/bin` not on `PATH` |
| `` `gh auth token` could not be run `` | `gh` not on this shell's `PATH`; open a new terminal or export it |
| `no GitHub token` from another directory | no configuration was found, so the defaults apply and they do not read `gh`. The `note:` line above the error names the paths searched — put the shared configuration there |
| `no GitHub token` in this repository | neither `CONTRIBMAP_GITHUB_TOKEN` nor `token_source = "gh"` |
| `cannot find plans/...` | configuration is older than the rebasing fix; use an absolute path or update |
| first `plan` takes ~30 s | the scan covers every configured root; later runs use the cache until a branch moves |
| `plan` reports nothing owed | `--source local` has no calendar, so nothing can be compared; it says `unknown` rather than guessing |
