# Exporting reports

This page explains how to write the report to a file — as JSON or CSV — what
each format contains, and when to use which.

**On this page**

- [The command](#the-command)
- [JSON: the YearReport document](#json-the-yearreport-document)
- [CSV: one row per day](#csv-one-row-per-day)
- [When to use which](#when-to-use-which)
- [Redaction and overwriting](#redaction-and-overwriting)

## The command

```sh
contribmap export --format json
```

```sh
contribmap export --format csv
```

`export` writes the report to standard output by default, or to a file with
`--out`:

```sh
contribmap export --format json --out report.json
```

`--format` is `json` (the default) or `csv`. With `--out`, the file is written
and `wrote <path>` is printed to stderr; an existing file is never overwritten
without `--force` (`already exists; pass --force to overwrite it`, exit 1).

```sh
contribmap export --format json --out report.json --force
```

## JSON: the YearReport document

JSON is the `YearReport` verbatim — the same document `GET /api/year` returns
and the same one every command renders. Its top-level keys:

| Key | What it holds |
|---|---|
| `schema_version` | `1` — the contract version |
| `year`, `source`, `target` | the settings the run used |
| `generated_at`, `actual_fetched_at`, `stale` | when the report was produced, when GitHub's figures were fetched, whether they are stale |
| `viewer` | the GitHub login (empty without the GitHub layer) |
| `breakdown` | the API's audit of each fetch window: its completeness state and the raw aggregates behind it |
| `local_scan` | whether the local scan was complete, each repository's state and errors, and the walk errors |
| `grid` | how to lay the year out: `columns`, `first_column_date`, `from_api` |
| `model` | the level model's name, its day counts (`n_train`, `n_holdout`, `n_historical`), its fits and `estimate: true` |
| `days` | one entry per day of the year, in date order |
| `summary` | the one-line figures, each a `Stat` with its provenance |
| `repos_on_text_days` | commit contributions per repository on the text days |
| `warnings` | every warning: `id`, `severity`, `date`, `message`, `depends_on` and the degraded flags |
| `not_cloned` | repositories GitHub counts that no clone holds |
| `ignored` | commits left out for their address, with counts |
| `scan_errors` | directories the discovery walk could not read |

A day carries `date`, `role` (`text`, `background` or `unplanned`), `local`
(commits by state, `unreflected`, `uncertain`, `future`, `complete`), `projected`
(count, level, `uncertain`, `incomplete`, `commits_only`), `target_status`,
`level_status` and the ids of the warnings about it. `actual`, `api_commits` and
`not_itemised` are present only when the GitHub layer supplied them.

Every number carries its provenance — inside a layer container, as a `Stat`, or
through the registry — as described in [Provenance](../concepts/provenance.md).
The document is deterministic: maps are ordered and lists are sorted, so equal
inputs give equal bytes.

## CSV: one row per day

CSV is one row per day of the year, wide rather than nested, for a spreadsheet.
The header is always these thirteen columns, in this order:

```text
date,role,actual,actual_level,api_commits,on_remote_default_branch,unpushed,pending,unreflected,uncertain,projected,projected_level,provenance
```

| Column | Meaning |
|---|---|
| `date` | the day, `YYYY-MM-DD` |
| `role` | `text`, `background` or `unplanned` |
| `actual` | GitHub's count for the day, empty without the GitHub layer |
| `actual_level` | GitHub's level (`NONE` … `FOURTH_QUARTILE`), empty without it |
| `api_commits` | the API's enumerated commits, empty when the breakdown is not complete |
| `on_remote_default_branch`, `unpushed`, `pending` | local commits by reachability |
| `unreflected` | local commits GitHub has not counted, on a future day |
| `uncertain` | commits in the day's count whose eligibility is uncertain |
| `projected`, `projected_level` | the projected count and its level |
| `provenance` | the class of the row's projected figures |

The first rows of a local-only run:

```text
date,role,actual,actual_level,api_commits,on_remote_default_branch,unpushed,pending,unreflected,uncertain,projected,projected_level,provenance
2027-01-01,unplanned,,,,0,0,0,0,0,0,0,projection
2027-01-02,unplanned,,,,0,0,0,0,0,0,0,projection
2027-01-03,text,,,,0,1,0,0,1,1,1,projection
```

The CSV has no repository names, commit subjects or paths, so `--redact`
changes nothing in it; the JSON keeps everything and redacts it.

## When to use which

- **JSON** when another program reads the report, or when you want the full
  shape: the breakdown audit, the model's fits, the per-repository figures, the
  warnings with their dependencies, and a provenance class on every number.
- **CSV** when a spreadsheet reads it: one row per day, flat, easy to filter and
  chart.
- **Neither** when you want to look at the year: `contribmap graph`, `status`,
  `plan`, `text-days` and the web interface render the same report for a human.

## Redaction and overwriting

- `--redact` applies to `export` like to every other command: identifiers
  become pseudonyms. Redaction walks the parsed value, so a redacted JSON
  document carries its keys in name order while an unredacted one keeps the
  order the struct declares — both are valid JSON, and a client should not
  depend on key order either way.
- `--out` never overwrites an existing file without `--force`.
- `--redact` in the configuration (`redact = true`) applies too.

## See also

- [Output formats](../reference/output-formats.md) — the full JSON and CSV shapes.
- [Provenance](../concepts/provenance.md) — what the `provenance` fields mean.
- [The local API](../reference/api.md) — the same document over HTTP.
- [Redaction](redaction.md) — what `--redact` hides.
