# Improvements

Changes worth making that are not in the milestone plan yet. Each entry says what
is wrong today, what fixing it buys, and how it would be built — enough to pick
up cold. Defects are in [`issues.md`](issues.md); planned work is in
[`../implementation.md`](../implementation.md).

**Status:** complete. Both entries below were built as M4.8 in `96eed61`; neither
is outstanding. The text is kept as the design record — why `certain` rather than
`projected`, and why the plan never writes — because those reasons are not
visible in the code alone.

---

## The shape of the problem

The artwork breaks when a plan day ends up with more contributions than its
target. That can only happen at one moment:

```
generate  →  commit  →  push  →  GitHub counts  →  irreversible
                                   ↑
                        the one-way door (proved on 2027-01-03:
                        force-pushing the commits away left them counted)
```

Everything before the push is reversible, so every useful check sits before it.
A check *after* the push is a post-mortem: the pixel is already wrong, and
nothing short of deleting the repository clears it.

Two things are therefore worth building: a way to ask what a date still needs
**before** generating commits, and a gate that refuses a push which would take a
day over its target.

---

## 1. `contribmap plan` — report the budget, read-only — ✅ done

> Implemented in `96eed61`: `contribmap plan [--json] [--date]`, with `Budget`
> and `summarise` in `crates/contribmap-core/src/plan.rs`.

### The problem

`plans/commit_dates_2027.txt` is the record the artwork depends on, and the
numbers in it are maintained by hand. They drifted four times in one afternoon:
`2027-01-10` claimed 5 of 12 after it had reached 8, and `2027-01-17` claimed 1
of 12 after it had reached 5, then 5 when it had reached 6, then 7 when it had
reached 8. Each was noticed only because someone asked.

Reading a prose file and doing arithmetic is the wrong way to answer *how many
commits does this date still need*. It is exactly what a tool should answer.

### The benefit

- One computation answers the question the project exists for, across every
  repository, including commits that are unpushed or on branches.
- An agent can ask for numbers instead of parsing a comment block, which is the
  workflow the tool is actually used in.
- Nothing is written, so there is no destructive path and no new failure mode in
  a file that is not tracked by git.

### The proposed solution

`contribmap plan [--json] [--date <YYYY-MM-DD>]`

For each date in the plan, four measured numbers and three derived ones:

| field | meaning |
|---|---|
| `actual` | what GitHub counts today |
| `unpushed` | commits on the default branch that are not on the remote |
| `pending` | commits reachable only from other branches |
| `certain` | `actual + unpushed` — what will certainly count once this work is pushed |
| `projected` | `certain + pending` — what would count if every branch were merged |
| `remaining` | `target - certain` — how many more can safely be generated |
| `remaining_if_merged` | `target - projected` — negative when the branches alone would overflow |

`certain` is the number to plan from, because it does not depend on branches that
may never merge. `projected` is the advisory figure: it is what makes
`2027-01-03` `at_risk`, since seven commits sit on branches dated that day while
the default branch is already at 12.

`state` is `full`, `short` or `over`, computed from `certain`; `at_risk` is a
separate boolean from `projected > target`.

The summary also carries `first_text_day_owed_commits`: the earliest plan date,
past or future, whose `certain` is below the target. It is the single value to
act on — the day you fill next, whether by backdating or by planning ahead — and
it is what makes the document usable without reading the `days` array.

It is deliberately **not** the same number as the report's
`next_text_day_needing_contributions`, which is computed from `projected`. The
two diverge on a day whose branches would fill it: `certain` 8 with 6 pending is
still owed four commits if the branch never merges, while `projected` 14 says it
is already full. The plan answers "what must I still commit", so it uses
`certain`; the report answers "what will GitHub count", so it uses `projected`.
Both are right, and the field names say which is which.

Text output is a table of the dates with activity, plus a summary line. `--json`
is the same rows, for an agent or a generator to consume:

```json
{
  "schema_version": 1,
  "year": 2027,
  "target": 12,
  "days": [
    {"date":"2027-01-03","glyph":"T","actual":12,"unpushed":0,"pending":7,
     "certain":12,"projected":19,"remaining":0,"remaining_if_merged":-7,
     "state":"full","at_risk":true},
    {"date":"2027-01-10","glyph":"T","actual":12,"unpushed":0,"pending":0,
     "certain":12,"projected":12,"remaining":0,"remaining_if_merged":0,
     "state":"full","at_risk":false},
    {"date":"2027-01-17","glyph":"T","actual":8,"unpushed":0,"pending":0,
     "certain":8,"projected":8,"remaining":4,"remaining_if_merged":4,
     "state":"short","at_risk":false}
  ],
  "summary": {"text_days":135,"full":2,"short":133,"over":0,
              "at_risk":1,"remaining":1588,
              "first_text_day_owed_commits":"2027-01-17"}
}
```

### How it would be built

- `crates/contribmap-core/src/plan.rs`: `Budget { date, glyph, target, actual,
  unpushed, pending }` with `certain()`, `projected()`, `remaining()`, `state()`
  and `at_risk()`. Pure arithmetic over values the views already hold.
- `crates/contribmap-cli/src/commands/plan.rs`: build a `Run`, map `views.days` to
  budgets, print the table or the JSON.
- Tests: the derived numbers on a hand-built day; `remaining` never goes negative
  without `state` becoming `over`; a date with no activity is omitted from the
  table but counted in the summary; `first_text_day_owed_commits` picks a past day
  over a later one, and is absent when every date is filled.

### Why there is no `--write`

Rewriting the annotation block was the first version of this proposal and it is
the weak half. The content destruction is confined to a marked region, but the
*write* is a new failure mode on a file git does not track, and what it saves is a
sentence. The numbers belong to the tool; the explanation — "filled by
M2.2–M3.5" — is judgement, and belongs to whoever knows why.

So `plan` reports, and a human or an agent writes the annotation from it. The file
stays a document, not a database.

---

## 2. `check` — refuse a push that takes a day over its target — ✅ done

> Implemented in `96eed61`: `budget_exceeded` is emitted from `analyse` and
> flows through the existing exit-code precedence, so it exits 3 without
> `--strict`.

### The problem

`check` decides whether the year is on track from the calendar and the clones, but
it never asks the question the artwork cares about: *would this push take a day
past its target?* Nothing does, until the day is already wrong.

### The benefit

- The last reversible moment is guarded. A push that would make a day 13 fails
  before it happens, and the commits can still be dropped or amended.
- It is the only check whose failure has a real consequence, rather than a
  bookkeeping one.

### The proposed solution

A new finding, `budget_exceeded`, raised for any plan date where

```
certain = actual + unpushed  >  target
```

**`certain`, not `projected`, and this is the whole design.** Counting `pending`
would fire on `2027-01-03` on every run — twelve actual plus seven on branches
that will never merge — and a gate that is permanently red gets ignored and then
disabled. Counting only what the push will actually make GitHub count keeps it
honest: it fires when you are about to break a pixel, and stays quiet when a
branch merely exists.

- **Severity: critical.** This is the one finding with an irreversible
  consequence, so it fails without `--strict` (exit 3).
- **Never degraded.** `actual` comes from the calendar and `unpushed` from the
  scan; if either is unavailable the comparison cannot be made, and the finding is
  `unknown` (exit 4) rather than a pass.
- **One finding per offending date**, naming the date, the count and the target.

### How it would be built

- `crates/contribmap-core/src/analysis.rs`: `Inputs` gains `budgets: &[Budget]`;
  `analyse` emits `budget_exceeded` for each plan date whose `certain` exceeds its
  target.
- `crates/contribmap-cli/src/commands/check.rs`: nothing new — the finding flows
  through the existing exit-code precedence, which already maps a definite
  critical to 3.
- A documented hook example (the tool installs nothing):

  ```bash
  # .git/hooks/pre-push
  contribmap check >/dev/null || exit 1
  ```

- Tests: a day at target plus one unpushed commit exits 3; the same commits on a
  branch only exit 0; an unavailable calendar exits 4, not 0.

### Why there is no `plan_stale`

Comparing the file's prose against reality needs a machine-readable block to
parse, which means a writer to keep it in step — the thing this proposal just
removed. And the comparison stops being necessary once `plan` exists: nobody has
to read the numbers out of prose, because the tool will tell them.

The annotation can then be as explanatory as it likes, and if it goes stale
nothing depends on it.

---

## Where this fits

Both were small — `Budget` is arithmetic over values the views already hold, and
the check is one rule over it — and neither depends on the server. They landed as
M4.8, before M5.

That placement still matters: `Budget` is the shape M5's API should serve and M6's
GUI should draw. Having it settled means one implementation rather than three, and
the GUI inherits a correct notion of "how much room is left on this day" instead
of re-deriving one.
