# Known issues

Things found while using the tool that are not yet fixed. Each entry says what
was seen, why it happens, and what a fix would touch — so it can be picked up
without re-deriving the analysis. Planned work is in
[`improvements.md`](improvements.md).

## 1. `graph --compact` is unreadable

**Seen:** `contribmap graph --compact` (and the automatic fallback on a narrow
terminal) prints one character per day with no spacing at all, so a row reads as
an unbroken block of `█` and `·` and the week boundaries disappear.

**Why:** in compact mode `render()` returns a single painted block per day with
no separator, and `month_row` spaces its labels by `cell_width = 1`. A day's
position can only be recovered by counting characters, which the eye cannot do
reliably at 53 columns.

**What a fix would touch:** `crates/contribmap-cli/src/commands/graph.rs` —
`cell()` and `month_row()` for the spacing, and the `FULL_WIDTH` constant if the
compact width changes. Options worth weighing:

- keep one character per day but insert a thin separator every week, or
- alternate the background of adjacent weeks so columns group visually, or
- drop `--compact` entirely and let a narrow terminal wrap with a note.

**Status:** reported by the owner on 2027-01-17, not fixed. `--ascii` is a
readable alternative in the meantime because the digits are distinguishable
without colour.

## 2. `--source local` scans nothing

**Seen:** `contribmap day 2027-01-03 --source local` reports
`"local": { "repos": [] }` and `"projected": { "count": 0 }`, while the same day
under the default `source = "both"` lists twelve commits in `28_contribmap`
including `last_commit`. `contribmap scan` (which does not go through the
projection) finds all 734 commits, so the scanner itself is fine. The GUI's
source selector offers "local only", and a server started with
`contribmap serve --source local` reports
`local_scan: { "complete": true, "repos": [] }` — complete, and empty.

**Why:** `discover::match_clones` returns `matched: Vec::new()` and puts every
clone in `unmatched_local` when there is no GitHub repository list to match
against (`list == None`, which is exactly `source = "local"`). Its comment says
matching is skipped and the report will say so — but `pipeline::assemble` scans
`found.matched` only, so skipping the match skips the scan. Nothing is scanned,
`ScanResult::default()` comes back, and `complete: true` is technically true of
a scan that read no repository.

**What a fix would touch:** `Matched.repo` is a `RepoInfo`, and
`ScanRequest::input` already passes `repo: Some(&matched.repo)` into a
`ScanInput` whose field is `Option<&RepoInfo>` — `classify` already has the
"relationship unknown" path for `None`. So the shape of the fix is to make
`Matched.repo` optional, have `match_clones` return the clones as matched with
`repo: None` when the list is absent, and let eligibility come back as
`uncertain: relationship` (D9) rather than pretending to know. `scan.rs`
(`input`, `github_default`), `report.rs`/`analysis.rs` where `matching.matched`
is read, and the goldens that carry a local-only run.

**Status:** **fixed in M8.1 (2027-01-23)** by exactly the shape sketched above.
`Matched.repo` is now `Option<RepoInfo>`; `match_clones` with no list returns
every clone as matched with `repo: None`; `scan` passes `repo.as_ref()` into the
`ScanInput` that was already optional, so eligibility comes back
`uncertain(unmatched,default_branch,relationship)` rather than pretending to
know. `repos` labels such a clone "local only" instead of "matched".

Two things came out of the fix:

- The `day` command printed `incomplete: a matched repository could not be read
  in full` for a local-only run, because `local.complete` is false when the
  comparison is unknown. Nothing had failed to read, so that line is now
  suppressed when `commits_only` is set — in the CLI and in the drawer — and the
  `commit-only` line says the true reason.
- The walk starts *inside* a root, so a root that **is** a clone discovers
  nothing. A config must point at the folder holding the clone, or name the
  clone in `[[local.repo]]`. Found while writing the regression test; not
  changed, because `explicit` exists for that case and widening the walk would
  make `roots` mean two different things.

Regression tests: `a_local_only_run_counts_the_commits_it_finds` and
`a_local_only_run_says_what_it_could_not_confirm` in
`crates/contribmap-cli/tests/commands.rs`, plus
`without_github_data_every_clone_is_still_scanned` in `discover.rs`.


## 3. The scan cache saved calls but not time

**Seen:** with a warm scan cache, a scan of 50 repositories still cost 700 `git`
calls against 1000 for a cold one — and took *longer* (33.9 s against 20.5 s in
the same session). The cache was hitting; it was simply not saving what mattered.

**Why:** the fingerprint hashed fourteen `git` calls per repository, of which
eleven re-asked questions the scan had already answered, and the default branch
was decided twice — once for the fingerprint, once for the scan. `git log`, the
one call worth avoiding, was a single call of twenty. On top of that,
`num_threads(jobs.unwrap_or(0).max(1))` turned rayon's "one per core" into one
thread, so every scan was serial, against D25's stated `min(cores, 8)`.

**What a fix would touch:** `local/cache.rs` (the fingerprint),
`local/discover.rs` (`Refs`, `decide_default`, `read_clones`), `local/scan.rs`
(`Probe`, `threads`).

**Status:** **fixed in M8.2 (2027-01-23)**. The fingerprint is now a pure function
of data the scan has already read and makes no `git` call; the refs are read once
with `%(symref)` and the default branch decided from that snapshot; the shallow
file is read once and answers completeness and the fingerprint together; the
clones are read in parallel; `git --version` is asked once per scan. A cold scan
is 4 calls per repository and a hit is 2, and the whole run went from 47.1 s to
4.67 s on the benchmark fixture. The measurements and the reasoning are in
[`performance.md`](site/src/under-the-hood/performance.md).

One test changed meaning rather than speed: the remote URL is **not** part of the
fingerprint, because `gather` reads ref names and matching decides the repository
on every run. `extra_branches_are_an_input_and_the_remote_url_is_not` says so.
