# Text days and the plan file

This page explains the three roles a day can have in a plan, what a text day's
target means, and how the plan file is read and validated.

**On this page**

- [Three roles a day can have](#three-roles-a-day-can-have)
- [The target is a count, not a level](#the-target-is-a-count-not-a-level)
- [What "owed" means](#what-owed-means)
- [Stray days and contrast](#stray-days-and-contrast)
- [The two statuses of a text day](#the-two-statuses-of-a-text-day)
- [The plan file's precedence and validation](#the-plan-files-precedence-and-validation)

## Three roles a day can have

The plan names days; every other day of the year is unplanned.

| Role | What it is | Drawn as | In the plan file |
|---|---|---|---|
| **text** | a day that draws a glyph and wants contributions | the glyph, at the top level in the plan view | a line in a `.txt` day list, or a CSV row with `type` `text <glyph>` |
| **background** | a day that is part of the picture's background, with a planned level | its planned level, 1–3 | a CSV row with `type` `background` and a `level` of 1–3 |
| **unplanned** | a day the plan says nothing about | empty | not listed |

A text day is the unit the whole report is built around: the text-day table,
the plan budget, the status counts, the graph's rings and glyphs. A plan with no
text days is refused (`the plan has no text days`).

The plan file has two shapes, chosen by extension: a `.txt` **day list** (every
line is a text day) and a `.csv` table (text and background rows). Both are
described in [Plan file syntax](../reference/plan-file.md), and the worked
walkthrough is [Your first plan](../getting-started/first-plan.md).

## The target is a count, not a level

`target_contributions` is the number of contributions you want on each text
day — 12 in the shipped example. It is a **count**, and it lives in the
configuration: the plan file never sets it. A CSV row's `level` and `commits`
columns are informational and ignored for text rows, and `--target` or
`CONTRIBMAP_TARGET` overrides the configuration for one run.

GitHub's **level** is a separate, relative quantity: a quartile of the year's
active days. Every report shows both — a target status (count against target)
and a level status (level against `FOURTH_QUARTILE`) — and the tool never claims
that reaching the target guarantees the level. A high-count day can still be
below the top level in a busy year, and a low-count day can reach it in a quiet
one. See [Levels and palettes](levels-and-palettes.md).

## What "owed" means

A text day is **owed** contributions while its count is below the target. The
count it is measured against is the projected count — GitHub's count plus the
local-only terms — so work that exists in your clones but has not been pushed
already counts towards the day.

`contribmap plan` reports, for each text day with activity:

| Field | Meaning |
|---|---|
| `certain` | `actual + unpushed` — what will count once the work on the default branch is pushed |
| `projected` | `certain + pending` — what would count if every branch were merged |
| `remaining` | `target − certain`; negative when the day is already over |
| `remaining_if_merged` | `target − projected` (in JSON) |
| `state` | `full`, `short`, `over`, or `unknown` when there is no calendar |
| `at risk` | true when `projected` alone would overflow the day |

`state` follows `certain`, never `projected`: a day that is full today but has
enough pending commits on a branch to overflow is `full (at risk)`. The summary
counts the states across the year, sums the shortfalls into `still needed`, and
names the **first text day owed commits** — the earliest short day, past or
future. Past days are included on purpose: a commit can be dated backwards, so
a missed day is still fillable.

```sh
contribmap plan
```

```sh
contribmap text-days
```

`contribmap text-days` prints one row per text day — date, glyph, actual,
projected, target, level, target status, level status, all contribution types
and the top repository — and `--json` gives the same rows as a document.

## Stray days and contrast

An unplanned day that has activity is a **stray day**. It gets an `info` warning
(`stray`), and when its level reaches `contrast_warn_level` — default 3, range
0–4 — it gets a `warning` instead (`contrast`): a busy background can change
the cut-offs that decide the levels of the text days. `status` counts stray
days; the graph's `diff` mode marks them `+`.

A background day whose level differs from its planned level raises
`background_mismatch`. A text day above its target raises the `info` warning
`above_target` — extra contributions are not wrong, but they can change the
cut-offs.

## The two statuses of a text day

Every text day carries two independent statuses:

- **Target status** — `met` (projected count equals the target), `overshoot`
  (above it), `short` (below it and the day is in the future) or `missing`
  (below it and the day is today or past).
- **Level status** — `top` (level 4), `below_top` (a level below 4, with the
  level), or `unknown` when the projected count is 0.

The warnings follow from them: a past day that met its target but is not at the
top level is `text_level_lost` (critical — the picture lost a pixel); a future
day projected below the top level is `text_level_at_risk` (warning). See
[Levels and palettes](levels-and-palettes.md) and
[Completeness](completeness.md).

## The plan file's precedence and validation

- The **configuration** is the target. The plan file's prose is not read, with
  one exception: a `#` line that says "N days, M commits each" is compared with
  the plan, and a disagreement raises `plan_header_mismatch` (a warning).
- The **extension** chooses the format: `.txt` day list, `.csv` table; any
  other extension is refused.
- The **year** is the configuration's `year`: a date outside it is an error, so
  a plan cannot smuggle in a day from another year.
- **Validation** is strict and names the file, the line and the reason: a
  weekday that disagrees with its date, a duplicate date, a glyph that is not
  exactly one character, a background level outside 1–3, a plan with no text
  days. A malformed plan stops the command with exit 2 before anything is read
  from GitHub or the clones.
- **Annotations** are ignored: on a day-list line the parser reads the first
  three whitespace tokens and ignores the rest; a CSV `commits` column is
  ignored; `#` lines are comments.

```json
{
  "actual": null,
  "at_risk": false,
  "certain": null,
  "date": "2027-01-24",
  "glyph": "T",
  "pending": 0,
  "projected": null,
  "remaining": null,
  "remaining_if_merged": null,
  "state": "unknown",
  "unpushed": 0
}
```

The object above is `contribmap plan --date 2027-01-24 --json` against a
local-only fixture: `actual` and everything derived from it is `null` because
there is no calendar, and `state` is `unknown` rather than `short`.

## See also

- [Your first plan](../getting-started/first-plan.md) — write a plan and read the output.
- [Your own plan](../guides/your-own-plan.md) — a plan that is not the example's.
- [Plan file syntax](../reference/plan-file.md) — the grammar, the CSV columns and every error.
- [Levels and palettes](levels-and-palettes.md) — why a count is not a level.
- [The projection model](projection-model.md) — how the projected count is turned into a level.
