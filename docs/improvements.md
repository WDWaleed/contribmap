# Improvements

Changes worth making that are not in the milestone plan yet. Each entry says what
is wrong today, what fixing it buys, and how it would be built — enough to pick
up cold. Defects are in [`issues.md`](issues.md); planned work is in
[`../implementation.md`](../implementation.md).

---

## 1. `contribmap plan` — maintain the budget file from the real history

### The problem

`plans/commit_dates_2027.txt` is the record the artwork depends on, and it is
maintained by hand. It drifted twice in a single afternoon: it claimed
`2027-01-10: 5 of 12` after that day had reached 8, and `2027-01-17: 1 of 12`
after it had reached 5. Both were only noticed because someone asked.

Nothing checks it. A wrong number in that file is a wrong number in the plan the
next generation run reads, and the file is not even tracked, so no review sees it.

### The benefit

- The budget stops being a transcription. One command recomputes it from the
  calendar, the clones and the plan itself.
- It answers the question the project exists for — *which dates still need
  commits, and how many* — as data rather than prose.
- An agent can ask for `--json` instead of parsing a comment block, which is
  exactly the workflow the tool is used in.
- It removes the failure mode that has already happened twice.

### The proposed solution

`contribmap plan [--json] [--write] [--from <date>] [--to <date>]`

For every date in the plan, report the budget:

| field | meaning |
|---|---|
| `target` | contributions the plan wants (12) |
| `actual` | what GitHub counts today |
| `projected` | what it will count once the clones' pending and unpushed commits land |
| `remaining` | `target - projected`, negative when over |
| `state` | `full`, `short`, `over` |

Text output is a table; `--json` is the same rows. Only dates with activity are
listed, plus a one-line summary — 135 rows of `0 of 12` would bury the file.

`--write` rewrites a **generated block** in the plan file, between markers, and
leaves everything outside them untouched:

```
# >>> contribmap plan — generated, do not edit
# 2027-01-03  actual 12  projected 19  target 12  remaining 0   full
# 2027-01-10  actual 12  projected 12  target 12  remaining 0   full
# 2027-01-17  actual 5   projected 5   target 12  remaining 7   short
# <<< contribmap plan
```

`from_day_list` already skips any line beginning with `#`, so the block is inert
to the loader. Without `--write` the command prints the block it *would* write,
which makes the default a dry run.

### How it would be built

- `crates/contribmap-core/src/plan.rs`
  - `Budget { date, target, actual: Option<u32>, projected: u32 }` with
    `remaining()` and `state()`.
  - `render_block(&[Budget]) -> String` and `parse_block(&str) -> Option<Vec<Budget>>`.
  - `rewrite_block(path, &str) -> io::Result<bool>` — replaces between markers,
    inserts after the leading comment block when they are absent, returns whether
    anything changed so a no-op write can be skipped.
- `crates/contribmap-cli/src/commands/plan.rs` — build a `Run`, map
  `views.days` to budgets, print or write.
- Tests: render/parse round-trip; `rewrite_block` is idempotent (a second run
  reports no change); a file with no markers gains the block after its header.

### Risks

- **`projected` overstates.** It counts commits on branches that may never be
  merged — that is why 2027-01-03 projects to 19. Keep `actual` as the
  authoritative number and show `projected` only when it differs.
- **The file is hand-edited.** Markers plus a dry-run default are what keep
  `--write` from destroying prose; everything outside the markers is preserved
  byte for byte.
- **It is gitignored**, so nothing reviews the result. That is an argument for
  `check` reading it (below), not for leaving it alone.

---

## 2. `check` reads the budget — a stale plan fails the gate

### The problem

`check` decides whether the year is on track from the calendar and the clones. It
never looks at what the plan file *claims*, so a file that has drifted passes
silently, and the drift is found by eye or not at all.

### The benefit

- A stale budget fails before it is committed or pushed, so the artwork cannot
  drift unnoticed.
- It closes the loop: `plan --write` produces the block, `check` verifies it, and
  a pre-push hook runs both.
- It makes the file's numbers auditable without a human reading 135 lines.

### The proposed solution

`check` compares the generated block against the budgets it computes and, when
they disagree, reports one warning:

```
warning  plan_stale  2027-01-17  file says 1 of 12, history says 5
```

- **Severity: warning, not critical.** A stale file is a bookkeeping mismatch,
  not a broken plan; failing every run on it would be noise until `plan --write`
  is part of the workflow. `--strict` turns it into a failure, which is what a
  hook should use.
- **Never degraded.** The comparison is local — it does not depend on the
  calendar being fresh, the scan being complete or the breakdown being itemised,
  so it is a definite finding, not `unknown`.
- **One warning per run**, naming the first drifting date, rather than one per
  date; the fix is a single `plan --write`.

### How it would be built

- `crates/contribmap-core/src/analysis.rs`: `Inputs` gains
  `plan_drift: Option<PlanDrift>`; `analyse` emits a `plan_stale` warning when it
  is set. The warning carries `date = Some(first drifting date)` so `status` and
  `day` can point at it.
- `crates/contribmap-cli/src/commands/check.rs`: parse the block from the plan
  file, compare against the computed budgets, pass the drift into the analysis
  inputs. No new exit codes — `check` already maps warning-under-`--strict` to 3.
- Tests: a plan file with a wrong count exits 3 under `--strict` and 0 without;
  `plan --write` followed by `check --strict` exits 0; a file with no block at
  all is not treated as drift (nothing to compare).

### Risks

- **Comparison scope.** Only dates present in both the file and the computed
  budgets are compared; a date missing from the block is reported as drift only
  when it has activity, so a hand-trimmed block does not produce a wall of
  warnings.
- **Ordering.** `plan` must exist first; `check` reads what it writes.

---

## Where this fits

Both are small — the pair is roughly 200 lines of core plus two command
modules — and neither depends on the server. The natural place is a short
`M4.8` before M5, for one reason: `Budget` is the shape M5's API should serve and
M6's GUI should draw. Settling it now means one implementation rather than three.

The same type also lets `status` say, in one line, how many dates are short and
by how much — the number the whole project is aimed at.
