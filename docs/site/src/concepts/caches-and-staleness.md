# Caches and staleness

This page explains the three caches the tool keeps, where they live, how long
they last, what "stale" means, and how to inspect or clear them.

**On this page**

- [The three caches](#the-three-caches)
- [Where they live](#where-they-live)
- [Lifetimes and bypasses](#lifetimes-and-bypasses)
- [What "stale" means](#what-stale-means)
- [Inspecting and clearing](#inspecting-and-clearing)
- [Privacy](#privacy)

## The three caches

| Cache | Holds | Keyed by |
|---|---|---|
| **API responses** | the raw GraphQL response, `fetched_at`, request count | viewer, date range, query-set version, credential fingerprint, token kind and observed scopes |
| **Local scan** | parsed, unfiltered commit records per repository | repository path and a validation fingerprint |
| **Discovery** | the map of normalised remote URL to local paths | the walk's roots |

The **API cache** exists so a run does not refetch what GitHub already answered.
The **scan cache** stores what the scan read before any filter, plan or model is
applied — filters, plan and models are applied after the cache, so changing your
plan or your e-mail list never invalidates a scan. Its fingerprint covers
everything the stored records depend on: the scanned refs and their symbolic
targets, the shallow state, grafts, the default branch that was decided, the
classification inputs, and the git and parser versions.

The **discovery cache** is the one-time walk of `local.roots`: the walk records
where each clone is, and later runs re-check only those paths until you run
`contribmap discover --rediscover`.

## Where they live

All three live under the OS cache directory — `~/.cache/contribmap` on Linux,
`~/Library/Caches/contribmap` on macOS, `%LOCALAPPDATA%\contribmap\cache` on
Windows — as three subdirectories, `api`, `scan` and `discovery`. The
`CONTRIBMAP_CACHE_DIR` environment variable overrides the root, and
`contribmap cache info` prints the path it resolved.

## Lifetimes and bypasses

| Setting | Default | Applies to |
|---|---|---|
| `github.api_cache_ttl_minutes` | 30 | API responses for the current year |
| `github.past_year_ttl_hours` | 24 | API responses for a year that is already over |

- **`--refresh`** (and `POST /api/refresh`) refetches from GitHub even inside the
  cache lifetime. It writes only the API cache.
- **`--no-cache`** bypasses the API and scan caches for one run.
- **`--rediscover`** on `discover` ignores the discovery cache and reads the
  disk again.
- **`--require-fresh`** on `check` refuses a cached answer entirely: it refetches
  inside the lifetime, and a failure to refetch is exit 4.
- A cache that fails to parse is discarded, never fatal.

## What "stale" means

When GitHub cannot be reached — a network error, a rate limit — the last
response is served **marked `stale` with its age** and a `stale_data` warning,
never silently. Every figure that depends on it is then reported as unknown
rather than as a reliable number: `check` prints it as `unknown (stale)` and
exits 4, `status` says `(stale)` beside the age of the data, and the report
carries `stale: true`.

On an **authentication** failure nothing stale is served for another viewer: the
cache namespace is tied to the credential, so a different token never sees
another token's entries.

## Inspecting and clearing

```sh
contribmap cache info
```

`cache info` prints the cache root and, for each of the three caches, how many
files it holds and how many bytes — followed by the line that matters: *every
entry is rebuilt on demand; clearing loses nothing*. `--json` gives the same as
a document.

```sh
contribmap cache clear
```

`cache clear` removes all three; `--api`, `--scan` or `--discovery` removes one.
Clearing is always safe: every entry can be rebuilt from the disk or from
GitHub.

## Privacy

The caches are local files with user-only permissions, and they can contain
what the tool read:

- the API cache may contain **private repository names** the token can see;
- the scan cache holds **commit subjects and e-mail addresses** from your
  clones;
- the discovery cache holds **repository paths**.

The token itself is never in a cache. The API cache's namespace is derived from
a per-install random salt and a hash of the token, so the directory reveals
nothing about the credential and two different tokens never share entries. The
full statement is in the [Threat model](../under-the-hood/threat-model.md); the
short version is: with `source = "local"` no cache of API data exists, and
`contribmap cache clear` removes what does.

## See also

- [Completeness](completeness.md) — what a stale figure changes.
- [Provenance](provenance.md) — how a cached figure is classified.
- [Refreshing and caching](../guides/refreshing-and-caching.md) — the commands in practice.
- [Configuration](../reference/configuration.md) — `api_cache_ttl_minutes`, `past_year_ttl_hours`, `CONTRIBMAP_CACHE_DIR`.
- [Threat model](../under-the-hood/threat-model.md) — what the caches hold and what they protect.
