# Your first plan

This page explains what a plan file is, writes a small one by hand, and shows
what the tool says about it before you run anything against GitHub.

**On this page**

- [What a plan file is](#what-a-plan-file-is)
- [The line format](#the-line-format)
- [A worked plan: five Sundays in January 2027](#a-worked-plan-five-sundays-in-january-2027)
- [The target lives in the configuration](#the-target-lives-in-the-configuration)
- [Comments and annotations](#comments-and-annotations)
- [Validate before a run](#validate-before-a-run)
- [What `check` does with the plan](#what-check-does-with-the-plan)
- [Where to go next](#where-to-go-next)

## What a plan file is

A plan file is a plain text file that names the days of a year and what each day
is for. It is the one thing every reader writes by hand, so the format is
small: a line per day, or a CSV that also names background days.

The `plan` key in the configuration names the file. The extension chooses the
format: `.txt` is a day list, `.csv` is the CSV form, and any other extension is
refused (`the plan must be a .csv or a .txt file`). Without a `plan` key there
are no text days to report against.

- **A day list** — every listed day is a [text day](../concepts/text-days-and-plans.md)
  with the given glyph.
- **A CSV** — rows are `date,weekday,type,level,commits`, where `type` is
  `text <glyph>` or `background`. The CSV form is for plans that also draw
  background days; it is described in [Plan file syntax](../reference/plan-file.md).

## The line format

A day-list line has three fields separated by whitespace:

```text
2027-01-03  Sun  T
```

- **`2027-01-03`** — the date, `YYYY-MM-DD`. It must be in the plan year
  (`year` in the configuration): a date outside it is an error, so a plan cannot
  smuggle in a day from another year.
- **`Sun`** — the weekday. Three-letter and full names are accepted
  (`Sun`…`Sat`, `Sunday`…`Saturday`), case-insensitively, and the name must
  agree with the date.
- **`T`** — the glyph: exactly one character, whatever you want the cell to
  show. The glyph is the picture, not the count.

Blank lines and lines starting with `#` are ignored. A date may appear only
once. A line that breaks any of these rules is reported with the file, the line
number and the reason, and the command exits 2:

```text
error: plan.txt:2: 2027-01-10 is a Sunday, not a Mon
error: plan.txt:2: 2028-01-02 is not in the plan year 2027
error: plan.txt:2: 2027-01-03 appears more than once
error: plan.txt:1: the glyph must be exactly one character
error: plan.txt: the plan has no text days
```

## A worked plan: five Sundays in January 2027

A weekly plan lists every Sunday of the year the same way. Here is a short one —
the five Sundays of January 2027 — so the output fits on one screen:

```text
# Five Sundays in January 2027: one glyph per day.
# The target is not in this file; it comes from the configuration.
2027-01-03  Sun  T
2027-01-10  Sun  T
2027-01-17  Sun  T
2027-01-24  Sun  T
2027-01-31  Sun  T
```

Save it as `plan.txt` beside your `contribmap.toml`, and set `plan = "plan.txt"`
there. A relative `plan` path is resolved against the directory the
configuration file is in, not the directory you run the command from.

## The target lives in the configuration

The number of contributions a text day wants is `target_contributions` — 12 in
the shipped example, and a count, never a GitHub level. It is read from the
configuration, or from `--target <N>` / `CONTRIBMAP_TARGET`, and never from the
plan file: a CSV row's `level` and `commits` columns are informational and
ignored for text rows. A `target_contributions = 0` is a usage error (exit 2).

The plan file's own prose is not read either, with one exception: a `#` line
that says "N days, M commits each" is compared with the plan, and a
disagreement is raised as the `plan_header_mismatch` warning. The configuration
is the target; the header is only checked.

## Comments and annotations

A `#` line is a comment and is skipped. On a day-list line, the parser reads the
first three whitespace tokens and ignores the rest of the line, so a note can
sit beside the day:

```text
2027-01-03  Sun  T  filled by the release commits
```

The line is still the text day `2027-01-03`, glyph `T`. A CSV row's `commits`
column is ignored the same way.

## Validate before a run

`contribmap plan` reads the plan and reports every text day against its target:

```sh
contribmap plan
```

```text
plan · 2027 · target 12 · 5 text days

┌────────────┬───────┬────────┬──────────┬─────────┬─────────┬───────────┬───────────┬─────────┐
│ Date       ┆ Glyph ┆ Actual ┆ Unpushed ┆ Pending ┆ Certain ┆ Projected ┆ Remaining ┆ State   │
╞════════════╪═══════╪════════╪══════════╪═════════╪═════════╪═══════════╪═══════════╪═════════╡
│ 2027-01-03 ┆ T     ┆ —      ┆ 1        ┆ 0       ┆ —       ┆ —         ┆ —         ┆ unknown │
└────────────┴───────┴────────┴──────────┴─────────┴─────────┴───────────┴───────────┴─────────┘

0 full · 0 short · 0 over · 0 at risk · 0 still needed
first text day owed commits  none
```

The table lists only text days that have some activity recorded — GitHub's
count, unpushed commits or pending commits — so it is short early in the year.
The columns keep the measured numbers apart:

| Column | Meaning |
|---|---|
| `Actual` | What GitHub counts for the day, or `—` when there is no calendar. |
| `Unpushed` | Commits on the default branch that are not on the remote. |
| `Pending` | Commits reachable only from other branches. |
| `Certain` | `Actual + Unpushed`: what will count once the work on the default branch is pushed. |
| `Projected` | `Certain + Pending`: what would count if every branch were merged. |
| `Remaining` | `target − Certain`, negative when the day is already over. |
| `State` | `full` (`Certain` equals the target), `short` (below), `over` (above), or `unknown` when there is no calendar. `(at risk)` is added when `Projected` alone would overflow the day. |

The summary line counts the states across the year; `still needed` is the sum of
the shortfalls, and `first text day owed commits` is the first short day, past
or future — `none` when no day is short. Because this run used
`source = "local"`, there is no GitHub calendar: `Actual` and `Certain` are
unknown and the state stays `unknown` rather than assuming a count. With the
GitHub layer enabled, `Actual` is GitHub's count and the states are filled in.

For one day in full, pass `--date`:

```sh
contribmap plan --date 2027-01-24
```

```text
2027-01-24
glyph        T
target       12
actual       unknown
unpushed     0
pending      0
certain      unknown
projected    unknown
remaining    unknown
state        unknown
at risk      no
```

A date that is not a text day of the plan is refused: `2027-01-04 is not a text
day of the 2027 plan; use --year to change the year`. `contribmap text-days`
prints the same information as one row per text day.

## What `check` does with the plan

```sh
contribmap check
```

```text
ok — nothing critical
```

`check` is the same report reduced to an exit code:

| Exit | Meaning |
|---|---|
| `0` | Nothing critical. |
| `2` | A usage or configuration error — a malformed plan file, an unknown key, a missing `roots`. |
| `3` | A definite critical finding: `budget_exceeded` (a day whose certain count is over its target), `text_level_lost` (a past text day met its target but not the top level), `token_scope`, or any warning when `--strict` is given. |
| `4` | A decision that rests on degraded input: stale GitHub data, an incomplete local scan, an incomplete breakdown, or a GitHub layer that was required and not available. |

Exit 3 takes precedence over exit 4: a definite failure is reported as one.
`--strict` raises the threshold to warnings, and `--require-fresh` refuses a
cached answer. The states a degraded input can be in are explained in
[Completeness](../concepts/completeness.md).

## Where to go next

The plan above is a plain schedule of days. A plan that draws lettering, uses
background days, or belongs to another year works the same way — nothing in the
tool is tied to a particular chart. [Your own plan](../guides/your-own-plan.md)
walks through building one from scratch, and
[Text days and the plan file](../concepts/text-days-and-plans.md) explains the
roles a day can have.

## See also

- [Quick start](quick-start.md) — the first configuration and the first four commands.
- [Plan file syntax](../reference/plan-file.md) — the grammar, the CSV columns and every error.
- [Configuration](../reference/configuration.md) — `plan`, `year`, `target_contributions`.
- [Automation and check](../guides/automation.md) — wiring `check` into a hook or CI.
