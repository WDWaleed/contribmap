# Your own plan

This page answers one question — *is this only for one chart?* — and shows how
to build a plan from scratch: another year, another word, or no lettering at
all.

**On this page**

- [Nothing is tied to one chart](#nothing-is-tied-to-one-chart)
- [The two plan shapes side by side](#the-two-plan-shapes-side-by-side)
- [Glyphs](#glyphs)
- [Text days, background days and unplanned days](#text-days-background-days-and-unplanned-days)
- [Worked example: a weekly day-list plan for another year](#worked-example-a-weekly-day-list-plan-for-another-year)
- [Worked example: a CSV plan with lettering and background levels](#worked-example-a-csv-plan-with-lettering-and-background-levels)
- [Worked example: a schedule with no lettering](#worked-example-a-schedule-with-no-lettering)
- [Validation rules and the exact errors](#validation-rules-and-the-exact-errors)
- [Comments and annotations](#comments-and-annotations)
- [Validating before a run](#validating-before-a-run)
- [What the plan file never sets](#what-the-plan-file-never-sets)

## Nothing is tied to one chart

**Nothing in the tool is tied to a particular plan.** The three things a plan
needs are configuration:

| What | Key | Override |
|---|---|---|
| the year the plan is for | `year` | `--year <YEAR>`, `CONTRIBMAP_YEAR` |
| the plan file | `plan` | `CONTRIBMAP_PLAN` |
| the contributions a text day wants | `target_contributions` | `--target <N>`, `CONTRIBMAP_TARGET` |

The shipped example configuration's `plan = "plans/commit_dates_2027.txt"` is a
**placeholder path** — it names the repository owner's own plan — not a default
the binary knows about. The binary has no built-in plan at all: without a
`plan` key there are no text days to report against. The plan path has no
command-line flag; set `plan` in the configuration file or `CONTRIBMAP_PLAN`.

The plan file accepts any dates of the configured year, any glyphs and any
background days. A reader with a different chart — another year, another word,
another cadence — writes their own plan and validates it with the same commands.

## The two plan shapes side by side

The extension chooses the shape: `.txt` is a day list, `.csv` is the table, and
any other extension is refused.

| | Day list (`.txt`) | CSV (`.csv`) |
|---|---|---|
| What it expresses | text days only — every line is a text day | text days **and** background days |
| Line format | `YYYY-MM-DD  Weekday  glyph` | `date,weekday,type,level,commits` |
| Roles | text | `text <glyph>` or `background` |
| Planned level | not expressible | 1–3, on background rows |
| Header row | none | optional: a first line whose first field is `date` is skipped |
| Extras | anything after the third token is ignored | the `commits` column is ignored |

Both shapes share the same validation: a date in the plan year, a weekday that
agrees with the date, a single-character glyph, no duplicate date, at least one
text day.

## Glyphs

A glyph is exactly one character — a letter, a digit, a punctuation mark, any
character — and it is **the picture, not the count**. It is what the letters
overlay draws in a text day's cell (the `T` toggle in the web interface, and the
character beside the block in the terminal graph's `plan` and `projected` modes).
The count a text day wants is `target_contributions`, the same for every text
day, and it never comes from the glyph.

A glyph that is not exactly one character is an error (`the glyph must be
exactly one character`), never silently truncated to its first character. In a
CSV, a text row without a glyph is refused: ``a text day needs exactly one
glyph, as in `text T` ``.

## Text days, background days and unplanned days

- A **text day** draws its glyph and wants `target_contributions` contributions.
- A **background day** (CSV only) is part of the picture's background with a
  planned level of 1–3. The tool warns `background_mismatch` when the day's
  level differs from the planned one.
- An **unplanned day** is any day the plan does not mention. Activity there is a
  **stray day**: an `info` warning (`stray`), or a `warning` (`contrast`) when
  its level reaches `contrast_warn_level` — default 3, range 0–4 — because a
  busy background can change the cut-offs that decide the text days' levels.

## Worked example: a weekly day-list plan for another year

A plan for **2028**: every Sunday of the first quarter is a text day with the
glyph `S`. Thirteen lines, one per Sunday:

```text
# 2028, first quarter: every Sunday is a text day, glyph S.
2028-01-02  Sun  S
2028-01-09  Sun  S
2028-01-16  Sun  S
2028-01-23  Sun  S
2028-01-30  Sun  S
2028-02-06  Sun  S
2028-02-13  Sun  S
2028-02-20  Sun  S
2028-02-27  Sun  S
2028-03-05  Sun  S
2028-03-12  Sun  S
2028-03-19  Sun  S
2028-03-26  Sun  S
```

Save it as `plan-2028.txt` beside a configuration with `year = 2028` and
`plan = "plan-2028.txt"`. `contribmap plan` reads it as **13 text days** and
reports `no text day has any activity yet` until commits exist. The year matters:
the same file with `year = 2027` is refused at the first line, because
`2028-01-02 is not in the plan year 2027`.

## Worked example: a CSV plan with lettering and background levels

A plan that draws the word **HI** in the first two weeks of January 2028, with
background days at levels 1 and 2 around it. The header row names the columns;
the `level` of a text row and every `commits` value are informational:

```csv
date,weekday,type,level,commits
2028-01-02,Sun,background,2,1
2028-01-03,Mon,text H,4,12
2028-01-04,Tue,text H,4,12
2028-01-05,Wed,background,1,1
2028-01-06,Thu,text H,4,12
2028-01-07,Fri,text H,4,12
2028-01-08,Sat,background,2,1
2028-01-09,Sun,background,1,1
2028-01-10,Mon,text I,4,12
2028-01-11,Tue,text I,4,12
2028-01-12,Wed,text I,4,12
2028-01-13,Thu,text I,4,12
2028-01-14,Fri,text I,4,12
2028-01-15,Sat,background,2,1
2028-01-16,Sun,background,1,1
```

Saved as `plan-hi.csv`, `contribmap plan` reads it as **9 text days** (four `H`
days and five `I` days) and six background days. The background level is what
the `plan` view paints for those days; the text rows' `level` of 4 and
`commits` of 12 are ignored — the target is `target_contributions`.

## Worked example: a schedule with no lettering

A plan does not have to draw anything. This one marks every other day of
January 2028 with the same glyph, `*`:

```text
# January 2028: a text day every other day, no lettering.
2028-01-01  Sat  *
2028-01-03  Mon  *
2028-01-05  Wed  *
2028-01-07  Fri  *
2028-01-09  Sun  *
2028-01-11  Tue  *
2028-01-13  Thu  *
2028-01-15  Sat  *
2028-01-17  Mon  *
2028-01-19  Wed  *
2028-01-21  Fri  *
2028-01-23  Sun  *
2028-01-25  Tue  *
2028-01-27  Thu  *
2028-01-29  Sat  *
2028-01-31  Mon  *
```

`contribmap plan` reads it as **16 text days**. With no lettering, the glyph is
just a marker; the report treats it like any other glyph.

## Validation rules and the exact errors

A malformed plan stops the command with exit 2 before anything is read from
GitHub or the clones. Each error names the file, the line and the reason:

```text
error: plan.txt:2: 2027-01-10 is a Sunday, not a Mon
error: plan.txt:2: 2028-01-02 is not in the plan year 2027
error: plan.txt:2: 2027-01-03 appears more than once
error: plan.txt:1: the glyph must be exactly one character
error: plan.txt: the plan has no text days
error: plan.csv:3: background level 4 is outside 1–3
error: plan.csv:2: a text day needs exactly one glyph, as in `text T`
error: plan.csv:2: type "logo T" is neither `text <glyph>` nor `background`
error: plan.json: the plan must be a .csv or a .txt file
```

| Rule | What it means |
|---|---|
| Date in the plan year | the date must be in the year the configuration sets |
| Weekday agrees with the date | `Sun`…`Sat` or the full name, case-insensitively, and it must be that date's weekday |
| One glyph | exactly one character; never truncated |
| No duplicates | a date may appear once |
| Background level 1–3 | a background row's level must be 1, 2 or 3 |
| At least one text day | a plan with only background rows is refused |
| `.csv` or `.txt` | any other extension is refused |

## Comments and annotations

A `#` line is a comment and is skipped. On a day-list line the parser reads the
first three whitespace tokens and ignores the rest of the line, so a note can
sit beside the day:

```text
2027-01-03  Sun  T  filled by the release commits
```

A CSV row's `commits` column is ignored the same way. The plan file's prose is
not read, with one exception: a `#` line that says "N days, M commits each" is
compared with the plan, and a disagreement is raised as `plan_header_mismatch`
(a warning) — the configuration stays the target.

## Validating before a run

```sh
contribmap plan
```

```sh
contribmap text-days
```

`contribmap plan` prints one row per text day with activity (date, glyph,
actual, unpushed, pending, certain, projected, remaining, state) and the summary
line; `contribmap text-days` prints one row per text day whatever its activity.
Both read the plan through the same loader, so a plan that parses here is a plan
every command can read. Pass `--config <file>` or `--year <YEAR>` to try a plan
for another year without editing your default configuration, and `--json` for
the same figures as a document.

## What the plan file never sets

- **The target.** `target_contributions` is a count you choose in the
  configuration (or `--target` / `CONTRIBMAP_TARGET`); a CSV `level` and
  `commits` column are informational and ignored for text rows. The target is a
  count, never a GitHub level — see [Levels and palettes](../concepts/levels-and-palettes.md).
- **The year.** `year` in the configuration (or `--year` / `CONTRIBMAP_YEAR`);
  the plan's dates must lie inside it.
- **Anything about GitHub.** The plan says which days matter and what they draw;
  it never says what GitHub counted or will count.

## See also

- [Your first plan](../getting-started/first-plan.md) — the line format and a first worked plan.
- [Plan file syntax](../reference/plan-file.md) — the grammar, the CSV columns and every error.
- [Text days and the plan file](../concepts/text-days-and-plans.md) — roles, owed and contrast.
- [Configuration](../reference/configuration.md) — `plan`, `year`, `target_contributions`, `contrast_warn_level`.
- [Levels and palettes](../concepts/levels-and-palettes.md) — a count is not a level.
