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

**Status:** found on 2027-01-19 while building the day drawer (M6.5), not fixed.
The 2027 plan does not depend on it — every real run uses `source = "both"` — but
a mode the GUI offers should not silently produce an empty report.
