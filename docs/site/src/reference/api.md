# The local API

`contribmap serve` starts a server on `127.0.0.1` and prints one line:

```
http://127.0.0.1:51701/#t=e47325b3881f77688de35eb7e66103f0a07b4d87193bf9827ccc2244a96e2f0e
```

That URL is the interface. The token after `#` is a fragment, so the browser
never sends it in a request; the page reads it, keeps it in memory and presents
it as `Authorization: Bearer <token>` on every `/api` call. Anything else — a
`curl` in another terminal — needs the token copied out of that line.

```bash
TOKEN=…; PORT=51701
curl -s -H "Authorization: Bearer $TOKEN" "http://127.0.0.1:$PORT/api/health"
```

Every route below needs the token. Static assets do not: they are the page that
reads it.

## Routes at a glance

| Method | Route | Returns | Changes the snapshot |
|---|---|---|---|
| `GET` | `/api/health` | version, `schema_version`, `source`, `year`, `degraded`, `startup_error`, uptime | no |
| `GET` | `/api/config` | the effective settings, without paths, e-mail addresses, login or token | no |
| `GET` | `/api/year` | the whole year — the same document `export --json` writes | no |
| `GET` | `/api/calendar` | GitHub's calendar with `fetched_at` and `stale` | no |
| `GET` | `/api/day/{YYYY-MM-DD}` | one day in detail — the same document `contribmap day` prints | no |
| `GET` | `/api/repos/text-days` | commit contributions per repository on the text days | no |
| `GET` | `/api/reconcile` | the like-for-like comparison | no |
| `GET` | `/api/warnings` | every warning with its id, severity, day and what it rests on | no |
| `POST` | `/api/rescan` | `scanned`, `errors`, `duration_ms` | the local scan and the scan cache |
| `POST` | `/api/refresh` | `fetched_at`, `requests`, `stale` | GitHub's figures and the API cache |

## The token header

The printed URL carries the token as a fragment
(`http://127.0.0.1:<port>/#t=<token>`). The page reads it from `location.hash`,
keeps it in memory for the tab (and in `sessionStorage` so a reload works), and
sends it on every API call:

```text
Authorization: Bearer <token>
```

A request without the header, or with a token this server did not generate, is
answered `401 unauthorized`. The server never sees the fragment itself — a
browser does not send it — so the token never appears in a request line, a
server log or a `Referer`. A closed tab forgets it.

## What the server holds

The server builds the pipeline **once**, at start-up, and answers from that
snapshot. It is not a query engine over a live repository: a `GET` never scans a
disk or calls GitHub, which is why a page load is instant and why the numbers in
two responses always agree.

Two routes change it, and each touches one layer:

| Route | Refreshes | Writes | Costs |
|---|---|---|---|
| `POST /api/rescan` | the local scan | the scan cache | as long as a scan (tens of seconds) |
| `POST /api/refresh` | GitHub's figures | the API cache | as long as a fetch (cached: instant) |

A rescan keeps GitHub's figures and a refresh keeps the local scan, so neither
can quietly change the other half. Concurrent calls are serialised, and a failed
refresh leaves the previous figures in place.

## Routes

### `GET /api/health`

```json
{ "version": "0.5.0", "schema_version": 1, "source": "both", "year": 2027,
  "degraded": false, "startup_error": null, "uptime_seconds": 20 }
```

`degraded` is `true` when GitHub could not be reached at start-up and the server
fell back to the local layer; `startup_error` carries the reason.

### `GET /api/config`

The effective settings, with nothing that identifies the machine: `source`,
`year`, `target`, `redact`, the projection settings with the fitted model, and
the palette. No paths, no e-mail addresses, no login, no token.

### `GET /api/year`

The whole year: the same document `contribmap export --json` writes, byte for
byte. `tests/api.rs` asserts that equality, so a route cannot reshape what the
command line produces.

Each day carries `actual` (GitHub's own count, level and colour), `api_commits`,
`local` (on the default branch, unpushed, pending, future), `projected` with its
level and uncertainty, the two statuses and the warnings that touch it. Every
numeric field is either inside a layer container or a `Stat` carrying its
provenance (D15).

### `GET /api/calendar`

GitHub's calendar with its freshness:

```json
{ "schema_version": 1, "year": 2027, "from": "2027-01-01", "to": "2027-12-31",
  "total": { "value": 17, "provenance": "github" },
  "fetched_at": "2027-01-18T12:04:00Z", "stale": false,
  "days": [ { "date": "2027-01-03", "count": 12, "level": "FOURTH_QUARTILE",
              "color": "#216e39", "provenance": "github" } ] }
```

A server started with `--source local` answers **502** here rather than an empty
calendar: no figures is not the same as no contributions.

### `GET /api/day/{YYYY-MM-DD}`

The day detail — the same document `contribmap day` prints. `404` for a date
outside the plan year, `400` for a date that does not parse.

### `GET /api/repos/text-days`

Commit contributions per repository on the text days, with each share's
provenance. Commit-only by definition, and labelled as such.

### `GET /api/reconcile`

The like-for-like comparison, in the shape `contribmap reconcile --json` writes.

### `GET /api/warnings`

Every warning, with its id, severity, the day it is about and what it rests on
(`stale`, `local_incomplete`, `breakdown_incomplete`).

### `POST /api/rescan`

```json
{ "schema_version": 1, "scanned": 24, "errors": 0, "duration_ms": 16652 }
```

Refused with `400 no_local_layer` when the server was started with
`--source github`.

### `POST /api/refresh`

```json
{ "schema_version": 1, "fetched_at": "2027-01-18T12:30:00Z", "requests": 4, "stale": false }
```

`requests` counts the API documents the run needed, cached or fetched. Refused
with `400 no_github_layer` when the server was started with `--source local`, and
`502` with the previous figures intact when GitHub cannot be reached.

## Query parameters

`/api/year`, `/api/calendar`, `/api/day/{date}`, `/api/repos/text-days`,
`/api/reconcile` and `/api/warnings` accept the same parameters as the command
line: `year`, `target`, `source`, `include`, `merges`, `model`, and `mode`
(`actual`, `projected`, `plan` or `diff`).

They are **checked, not applied**. The server holds one pipeline built from one
configuration, so honouring `target=3` on a request would mean a full rebuild
behind a page load. A value that matches what the server loaded is accepted; a
value that differs is refused:

```json
{ "error": { "code": "unsupported_override",
             "message": "`target=3` differs from the configuration this server loaded; start it again with the setting you want" } }
```

`mode` is the exception: it is a rendering hint, so any of the four is accepted
and the payload is the same.

## Errors

Every failure is the same shape:

```json
{ "error": { "code": "bad_date", "message": "`not-a-date` is not a date; expected YYYY-MM-DD" } }
```

| Status | When | Codes |
|---|---|---|
| 400 | the query cannot be understood or honoured | `bad_query`, `bad_date`, `bad_mode`, `bad_source`, `bad_model`, `bad_include`, `unsupported_override`, `no_local_layer`, `no_github_layer` |
| 401 | no token, or the wrong one | `unauthorized` |
| 403 | `Host` or `Origin` is not this server | `host_not_allowed`, `origin_not_allowed` |
| 404 | no such day, route or asset | `not_found` |
| 502 | GitHub is unreachable or refused the token | `github_unreachable`, with `stale` |
| 500 | the server's own failure | `internal` |

## Format

Payloads are pretty-printed with a trailing newline, exactly as `export --json`
writes them, so a response and a file can be compared byte for byte. Maps are
`BTreeMap` and lists are sorted, so the same input always produces the same
bytes.

Every payload carries `schema_version: 1`. A client should read it and refuse a
document it does not know: breaking a JSON shape after 1.0.0 requires a
`schema_version` bump, and `tests/api.rs` asserts that `/api/year` equals
`export --json` byte for byte, so a route cannot reshape what the command line
produces.

With `redact = true` every payload goes through the same `Redactor` the command
line uses (D24): identifiers become stable salted pseudonyms. Redaction walks the
parsed value, so a redacted payload carries its keys in name order while an
unredacted one keeps the order the struct declares — both are valid JSON, and a
client should not depend on key order either way.

## Security

The server is loopback only, with a per-run token, a `Host` allow-list, an
`Origin` check on writes and no CORS headers. The reasoning, and what it does
not protect against, is in [`threat-model.md`](../under-the-hood/threat-model.md).
