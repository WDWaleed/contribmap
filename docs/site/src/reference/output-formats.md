# Output formats

This page is the shape of every machine-readable output: the JSON report, the
`Stat` and provenance wrapper, the CSV columns in order, and what `--redact`
changes in each.

**On this page**

- [The JSON report](#the-json-report)
- [A day](#a-day)
- [Stat and provenance](#stat-and-provenance)
- [The summary](#the-summary)
- [The grid](#the-grid)
- [Warnings](#warnings)
- [The CSV](#the-csv)
- [The other `--json` documents](#the-other---json-documents)
- [Redaction in each format](#redaction-in-each-format)

## The JSON report

```sh
contribmap export --format json
```

JSON is the `YearReport` document verbatim — the same document `GET /api/year`
returns. Every document carries `schema_version: 1`; breaking a JSON shape after
1.0.0 requires a `schema_version` bump.

| Key | Type | Holds |
|---|---|---|
| `schema_version` | number | `1` |
| `year` | number | the plan year |
| `source` | string | `both`, `github` or `local` |
| `generated_at` | timestamp | when the report was produced |
| `actual_fetched_at` | timestamp, omitted without GitHub | when GitHub's figures were fetched |
| `stale` | boolean | GitHub's figures are past their lifetime |
| `viewer` | object | `login` (empty without the GitHub layer) |
| `breakdown` | object | `windows[]`: each fetch window's `from`, `to`, `completeness` and `audit` |
| `local_scan` | object | `complete`, `repos[]` (`repo`, `completeness`, `errors`), `walk_errors[]` |
| `grid` | object | `columns`, `first_column_date`, `from_api` |
| `model` | object | `name`, `historical_fit`, `holdout_fit`, `n_train`, `n_holdout`, `n_historical`, `estimate` |
| `target` | number | `target_contributions` |
| `days` | array | one object per day of the year, in date order |
| `summary` | object | the one-line figures, each a `Stat` |
| `repos_on_text_days` | array | commit contributions per repository on the text days |
| `warnings` | array | every warning |
| `not_cloned` | array | repositories GitHub counts that no clone holds |
| `ignored` | object | commits left out for their address, with counts |
| `scan_errors` | array | directories the discovery walk could not read |

The document is deterministic: maps are ordered (`BTreeMap`) and lists are
sorted, so equal inputs give equal bytes.

## A day

```json
{
  "date": "2027-01-03",
  "role": "text",
  "local": { "on_remote_default_branch": 0, "unpushed": 1, "pending": 0,
             "unreflected": { "value": 0, "partial": false }, "uncertain": 1,
             "future": 0, "complete": false, "provenance": "local" },
  "projected": { "count": 1, "level": 1, "provenance": "projection",
                 "uncertain": 1, "incomplete": true, "commits_only": true },
  "target_status": "missing",
  "level_status": "below_top",
  "warnings": ["eligibility_uncertain"]
}
```

| Field | Holds |
|---|---|
| `date` | the day |
| `role` | `text`, `background` or `unplanned` |
| `actual` | GitHub's day — `count`, `level` (`NONE` … `FOURTH_QUARTILE`), `color`, `provenance: "github"`. Omitted without the GitHub layer |
| `api_commits`, `not_itemised` | the API's enumerated commits and the part no repository explains. Omitted when the breakdown is not complete or there is no GitHub layer |
| `local` | `on_remote_default_branch`, `unpushed`, `pending`, `unreflected` (`value`, `partial`), `uncertain`, `future`, `complete`, `provenance: "local"` |
| `projected` | `count`, `level`, `provenance: "projection"`, `uncertain`, `incomplete`, `commits_only` |
| `target_status` | `met`, `overshoot`, `short` or `missing`; omitted for a non-text day |
| `level_status` | `top`, `below_top` or `unknown` |
| `warnings` | the ids of the warnings about this day |

The day above is from a local-only run; with the GitHub layer `actual` is present
and `commits_only` is `false`.

## Stat and provenance

Every number carries its provenance — see [Provenance](../concepts/provenance.md).
Numbers inside the layer containers (`actual`, `api`, `local`, `projected`) take
the container's class. Every other number is either a `Stat`:

```json
{ "value": 59, "provenance": "projection", "from": ["meta", "github", "projection"] }
```

or listed in the registry of fixed paths (the schema version, the year, the
target, the grid's columns, the model's day counts and fits, the API's audit
numbers, the per-repository API counts). A contract test fails on a numeric path
with no class and on a registry entry that matches nothing.

## The summary

`summary` holds `Stat` wrappers:

| Key | Value |
|---|---|
| `text_days_total` | how many text days the plan has |
| `text_days_met` | how many are met |
| `text_days_short` | how many are short or missing |
| `shortfall` | how many contributions the short days need between them |
| `stray_days` | how many unplanned days have activity |
| `latest_text_day_with_contributions` | the most recent text day with contributions (omitted when none) |
| `next_text_day_needing_contributions` | the next text day that still needs them (omitted when none) |

## The grid

`grid` tells a client how to lay the year out: `columns` (how many week
columns), `first_column_date` (the Sunday the first column starts on) and
`from_api` (whether the shape came from GitHub's weeks rather than the fallback
grid). The fallback grid is Sunday-first, column 0 is the week containing 1
January, and cells before 1 January are blank.

## Warnings

Each warning is `{ "id", "severity", "date"?, "message", "depends_on", "stale"?,
"local_incomplete"?, "breakdown_incomplete"? }`:

```json
{ "id": "eligibility_uncertain", "severity": "warning", "date": "2027-01-03",
  "message": "2027-01-03 has 1 commits whose eligibility is uncertain",
  "depends_on": ["local"] }
```

`depends_on` lists the layers it rests on (`actual`, `local`, `projection`); the
three boolean flags are present only when true. The ids and their severities are
listed in [Automation and check](../guides/automation.md).

## The CSV

```sh
contribmap export --format csv
```

One row per day of the year, thirteen columns in this order:

```text
date,role,actual,actual_level,api_commits,on_remote_default_branch,unpushed,pending,unreflected,uncertain,projected,projected_level,provenance
```

`actual` and `actual_level` are empty without the GitHub layer; `api_commits` is
empty when the breakdown is not complete; `provenance` is the class of the row's
projected figures (`projection`). See [Exporting reports](../guides/exporting.md)
for what each column means.

## The other `--json` documents

Every command that has machine-readable output prints a JSON document with
`schema_version: 1`:

| Command | Top-level keys |
|---|---|
| `status --json` | `schema_version`, `year`, `source`, `target`, `model`, `summary`, `contribution_types`, `warnings` |
| `plan --json` | `schema_version`, `year`, `target`, `days`, `summary` (`text_days`, `full`, `short`, `over`, `at_risk`, `remaining`, `first_text_day_owed_commits`) |
| `plan --date <date> --json` | one day: `date`, `glyph`, `actual`, `unpushed`, `pending`, `certain`, `projected`, `remaining`, `remaining_if_merged`, `state`, `at_risk` |
| `text-days --json` | `schema_version`, `year`, `target`, `text_days[]` |
| `day <date> --json` | `schema_version`, `date`, `role`, `local`, `projected`, `repos_api`, `reconciliation` |
| `distribution --json` | `schema_version`, `year`, `commit_only`, `repositories` |
| `reconcile --json` | `schema_version`, `totals`, `counts`, `day_boundary`, `repos` |
| `discover --json` | `schema_version`, `roots`, `clones`, `clones_detail`, `directories_visited`, `bare_skipped`, `duration_ms`, `errors`, `from_cache` |
| `scan --json` | `schema_version`, `repositories`, `repositories_detail`, `commits`, `by_state`, `ignored_email`, `ignored_merge`, `incomplete_repositories`, `walk_errors`, `duration_ms` |
| `cache info --json` | `schema_version`, `root`, `api`, `scan`, `discovery` (each `files`, `bytes`) |
| `repos --json` | `schema_version`, `available`, `repositories[]`, `not_cloned`, `scan_errors` |
| `calibrate --json` | `schema_version`, `year`, `chosen`, `historical_fit`, `holdout_fit`, `n_historical`, `n_train`, `n_holdout`, `status`, `max_count`, `candidates[]`, `confusion[]` |
| `check --json` | findings are printed the same way as in text mode; a clean run prints nothing |

## Redaction in each format

- **JSON**: `--redact` walks the parsed document and replaces every registered
  identifier with a pseudonym. A redacted document carries its keys in name
  order while an unredacted one keeps the order the struct declares — both are
  valid JSON, and a client should not depend on key order either way.
- **CSV**: the CSV has no repository names, commit subjects or paths, so
  `--redact` changes nothing in it.

## See also

- [Exporting reports](../guides/exporting.md) — the `export` command.
- [Provenance](../concepts/provenance.md) — what each class means.
- [The local API](api.md) — the same documents over HTTP.
- [Redaction](../guides/redaction.md) — what `--redact` hides.
