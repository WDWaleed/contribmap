# Plan file syntax

This page is the grammar of the plan file: both shapes, every field, every
validation rule and the exact error each one produces.

**On this page**

- [Choosing the shape](#choosing-the-shape)
- [The day list (.txt)](#the-day-list-txt)
- [The CSV table (.csv)](#the-csv-table-csv)
- [Validation rules](#validation-rules)
- [The header claim](#the-header-claim)
- [Where the plan file is read from](#where-the-plan-file-is-read-from)

## Choosing the shape

The extension decides: `.txt` is a day list, `.csv` is the table, and anything
else is refused with `the plan must be a .csv or a .txt file`. A plan must
contain at least one text day.

## The day list (.txt)

One text day per line, three whitespace-separated fields:

```text
2027-01-03  Sun  T
```

| Field | Rule |
|---|---|
| date | `YYYY-MM-DD`, inside the plan year (`year` in the configuration) |
| weekday | `Sun` … `Sat` or `Sunday` … `Saturday`, case-insensitive; must be that date's weekday |
| glyph | exactly one character — a letter, digit, punctuation mark or any other character |

- **Blank lines** are skipped.
- **`#` lines** are comments and are skipped.
- **Annotations**: the parser reads the first three whitespace tokens of a line
  and ignores the rest, so a note may follow the glyph:

  ```text
  2027-01-03  Sun  T  filled by the release commits
  ```

- **Every listed day is a text day.** The day list has no syntax for background
  days.
- **Duplicates** are an error: a date may appear only once.
- **Order** does not matter: the plan is a map from date to role and is reported
  in date order.

## The CSV table (.csv)

One row per day, comma-separated:

```csv
date,weekday,type,level,commits
2027-01-03,Sun,text T,4,12
2027-01-17,Sun,background,2,4-6
```

| Column | Rule |
|---|---|
| `date` | `YYYY-MM-DD`, inside the plan year |
| `weekday` | as in the day list; must agree with the date |
| `type` | `text <glyph>` or `background` (case-insensitive) |
| `level` | for `background`: the planned level, an integer 1–3. For `text`: ignored |
| `commits` | ignored (informational) |

- A **header row** is optional: the first non-comment line is skipped when its
  first field is `date` (case-insensitive).
- A row needs **at least four fields** (`date,weekday,type,level`); the fifth is
  optional and ignored. A row with fewer is refused with `expected
  date,weekday,type,level,commits`.
- `text` needs **exactly one glyph**: `text` alone, or `text TT`, is refused with
  ``a text day needs exactly one glyph, as in `text T` ``.
- An unknown type is refused: ``type "logo T" is neither `text <glyph>` nor
  `background` ``.
- Blank lines and lines starting with `#` are skipped; duplicate dates are an
  error.
- The `level` of a text row and every `commits` value are informational and
  ignored: the target is `target_contributions` from the configuration.

## Validation rules

A malformed plan stops the command with **exit 2** before anything is read from
GitHub or the clones. Every error names the file, the line (counting from 1) and
the reason:

```text
error: plan.txt:2: 2027-01-10 is a Sunday, not a Mon
error: plan.txt:2: 2028-01-02 is not in the plan year 2027
error: plan.txt:2: 2027-01-03 appears more than once
error: plan.txt:1: the glyph must be exactly one character
error: plan.txt: the plan has no text days
error: plan.csv:3: background level 4 is outside 1–3
error: plan.csv:2: a text day needs exactly one glyph, as in `text T`
error: plan.csv:2: type "logo T" is neither `text <glyph>` nor `background`
error: plan.csv:2: expected date,weekday,type,level,commits
error: plan.json: the plan must be a .csv or a .txt file
```

| Rule | Error message |
|---|---|
| date is `YYYY-MM-DD` | `"<text>" is not a date as YYYY-MM-DD` |
| date is in the plan year | `<date> is not in the plan year <year>` |
| weekday name is valid | `"<text>" is not a weekday such as Sun or Mon` |
| weekday agrees with the date | `<date> is a <Weekday>, not a <text>` |
| glyph is one character | `the glyph must be exactly one character` |
| CSV text row has a glyph | ``a text day needs exactly one glyph, as in `text T` `` |
| CSV row has at least four fields | `expected date,weekday,type,level,commits` |
| CSV type is known | ``type "<other>" is neither `text <glyph>` nor `background` `` |
| background level is a number | `background level "<text>" is not a number` |
| background level is 1–3 | `background level <n> is outside 1–3` |
| no duplicate date | `<date> appears more than once` |
| at least one text day | `the plan has no text days` |
| extension is `.csv` or `.txt` | `the plan must be a .csv or a .txt file` |

A file that cannot be read is reported as `<file>: <error>`.

## The header claim

The plan file's prose is not read, with one exception: a `#` line that says
"N days, M commits each" (and optionally "(T total)") is parsed and compared
with the plan. A disagreement raises the `plan_header_mismatch` warning:

- it says N days, the file lists M;
- it says M commits each, the configuration wants T;
- it says T in total, N × M is what its own figures give.

The configuration is the target; the header is only checked.

## Where the plan file is read from

`plan` in the configuration names the file; a relative path resolves against the
directory the configuration file is in, not the directory you run the command
from, and a leading `~` is expanded. `CONTRIBMAP_PLAN` overrides the
configuration; there is no `--plan` flag. Without a `plan` key there are no text
days to report against.

```sh
contribmap plan --date 2027-01-24
```

`plan --date` refuses a date the plan does not list: `<date> is not a text day of
the <year> plan; use --year to change the year`.

## See also

- [Your first plan](../getting-started/first-plan.md) — a first plan and what `plan` prints.
- [Your own plan](../guides/your-own-plan.md) — worked plans for another year, lettering and schedules.
- [Text days and the plan file](../concepts/text-days-and-plans.md) — roles, owed and contrast.
- [Configuration](configuration.md) — `plan`, `year`, `target_contributions`.
